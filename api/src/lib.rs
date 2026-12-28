pub mod audit;
pub mod auth;
pub mod comms;
pub mod config;
pub mod crm;
pub mod error;
pub mod policy;
pub mod risk_rules;
#[path = "risk/inference.rs"]
pub mod risk_inference;
#[path = "risk/store.rs"]
pub mod risk_store;
#[path = "risk/telemetry.rs"]
pub mod risk_telemetry;
pub mod routes;
pub mod vault;

use std::sync::Arc;

use axum::{
    routing::{get, patch, post},
    Router,
};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

use crate::crm::store::CrmRepository;

#[derive(Clone)]
pub struct AppState {
    pub db: Option<PgPool>,
    pub vault_db: Option<PgPool>,
    pub audit_db: Option<PgPool>,
    pub crm: Arc<dyn CrmRepository>,
    pub allow_dev_actor_headers: bool,
    pub session_signing_key: [u8; 32],
    pub ml_hmac_key: Option<[u8; 32]>,
}

/// Constructs the Axum application router for PRAGYA CRM.
/// Note: No bulk export or plaintext PII route exists by design.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::health::health_check))
        .route("/ready", get(routes::health::readiness_check))
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/logout", post(routes::auth::logout))
        .route("/auth/me", get(routes::auth::current_session))
        .route("/intake", post(routes::leads::create_intake))
        .route("/leads", get(routes::leads::list_leads))
        .route("/counsellors", get(routes::leads::list_counsellors))
        .route("/manager/analytics", get(routes::leads::manager_analytics))
        .route("/manager/audit", get(routes::manager::list_audit))
        .route("/manager/risk", get(routes::manager::list_risk))
        .route("/manager/risk/{id}", patch(routes::manager::update_risk_disposition))
        .route("/leads/{id}", get(routes::leads::get_lead))
        .route("/leads/{id}/timeline", get(routes::leads::get_timeline))
        .route("/leads/{id}/actions", post(routes::leads::queue_channel_action))
        .route("/leads/{id}/stage", patch(routes::leads::update_lead_stage))
        .route("/leads/{id}/assign", post(routes::leads::assign_lead))
        .route("/leads/{id}/tasks", post(routes::leads::create_task))
        .route("/leads/{id}/tasks/{task_id}/complete", post(routes::leads::complete_task))
        .route(
            "/leads/{id}/duplicate-review",
            post(routes::leads::clear_duplicate_review),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
    };
    use serde_json::{json, Value};
    use tower::ServiceExt;

    use crate::{
        crm::{
            mem_store::MemCrmStore,
            seed::{
                COUNSELLOR_N1_ID, COUNSELLOR_N2_ID, COUNSELLOR_S1_ID, LEAD_NORTH_ID, MANAGER_ID,
                TEAM_NORTH_ID, TENANT_ID,
            },
        },
        vault::VaultCrypto,
    };

    fn test_state(allow_dev_actor_headers: bool) -> AppState {
        let vault = VaultCrypto::new([0x31; 32], [0x42; 32], 1);
        AppState {
            db: None,
            vault_db: None,
            audit_db: None,
            crm: Arc::new(MemCrmStore::new_seeded(vault)),
            allow_dev_actor_headers,
            session_signing_key: [0x53; 32],
            ml_hmac_key: None,
        }
    }

    async fn json_body(resp: axum::response::Response) -> (StatusCode, Value) {
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .expect("body bytes");
        let val: Value = serde_json::from_slice(&bytes).expect("json body");
        (status, val)
    }

    #[tokio::test]
    async fn health_returns_ok_without_db() {
        let app = build_router(test_state(false));
        let (status, body) = json_body(
            app.oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn readiness_requires_a_database() {
        let response = build_router(test_state(false))
            .oneshot(Request::builder().uri("/ready").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let (status, body) = json_body(response).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["status"], "not_ready");
        assert_eq!(body["database"], "not_configured");
    }

    #[tokio::test]
    async fn staff_routes_deny_by_default_without_auth_context() {
        let app = build_router(test_state(false));
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/leads")
                    .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                    .header("x-pragya-dev-user", MANAGER_ID.to_string())
                    .header("x-pragya-dev-role", "manager")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn intake_allocates_and_masks_raw_contact_fields() {
        let app = build_router(test_state(true));
        let raw_phone = "+91-00000-00987";
        let raw_email = "naina.test@example.edu";

        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/intake")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "display_name": "Naina Kulkarni",
                            "programme": "B.Tech Computer Science",
                            "source": "web_form",
                            "phone": raw_phone,
                            "email": raw_email,
                            "consent_channels": ["email"]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        let (status, body) = json_body(resp).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["stage"], "new");
        assert_eq!(body["masked_phone"], "+91-******0987");
        assert_eq!(body["masked_email"], "n***@example.edu");
        assert!(body["owner_id"].as_str().is_some());

        let serialized = body.to_string();
        assert!(!serialized.contains("00987"));
        assert!(!serialized.contains("naina.test@example.edu"));
    }

    #[tokio::test]
    async fn follow_up_tasks_follow_lead_scope_and_completion() {
        use crate::crm::models::{CreateTaskRequest, IntakeRequest};
        use crate::policy::{ActorContext, Role};
        use chrono::{Duration, Utc};

        let state = test_state(true);
        let lead = state.crm.intake_lead(IntakeRequest {
            tenant_slug: None,
            display_name: "Synthetic Follow Up".to_string(),
            programme: "Sample".to_string(),
            source: "test".to_string(),
            phone: None,
            email: Some("followup.synthetic@example.org".to_string()),
            team_id: None,
            consent_channels: vec![],
        }).await.unwrap();
        let manager = ActorContext {
            tenant_id: TENANT_ID, user_id: MANAGER_ID, team_id: None, role: Role::Manager,
            session_id: None, device_ip_fingerprint: None,
        };
        let task = state.crm.create_task(&manager, lead.id, CreateTaskRequest {
            title: " Call back ".to_string(),
            due_at: Utc::now() + Duration::days(1),
        }).await.unwrap();
        assert_eq!(task.title, "Call back");
        assert_eq!(state.crm.get_lead(&manager, lead.id).await.unwrap().open_tasks.len(), 1);
        let outsider = ActorContext {
            tenant_id: uuid::Uuid::new_v4(), ..manager.clone()
        };
        assert!(matches!(state.crm.complete_task(&outsider, lead.id, task.id).await, Err(crate::error::ApiError::NotFound)));
        state.crm.complete_task(&manager, lead.id, task.id).await.unwrap();
        state.crm.complete_task(&manager, lead.id, task.id).await.unwrap();
        assert!(state.crm.get_lead(&manager, lead.id).await.unwrap().open_tasks.is_empty());
    }

    #[tokio::test]
    async fn role_scoped_queries_and_bounded_list_enforced() {
        let app = build_router(test_state(true));

        // Counsellor N1 gets only 4 seeded leads
        let (status, body) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/leads")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", COUNSELLOR_N1_ID.to_string())
                        .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                        .header("x-pragya-dev-role", "counsellor")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total_in_scope"], 4);

        // Team Lead North gets 7 seeded North leads
        let (status, body) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/leads")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", LEAD_NORTH_ID.to_string())
                        .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                        .header("x-pragya-dev-role", "team_lead")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total_in_scope"], 7);

        // Manager gets all 12 seeded leads
        let (status, body) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/leads")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", MANAGER_ID.to_string())
                        .header("x-pragya-dev-role", "manager")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total_in_scope"], 12);

        // Limit above 50 rejected to block bulk export
        let (status, _) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/leads?limit=51")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", MANAGER_ID.to_string())
                        .header("x-pragya-dev-role", "manager")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // Counsellor N1 cannot view Lead 5 (owned by N2)
        let n2_lead = uuid::Uuid::from_u128(0x2026_0003_0000_0000_0000_0000_0000_0005);
        let (status, _) = json_body(
            app.oneshot(
                Request::builder()
                    .uri(format!("/leads/{n2_lead}"))
                    .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                    .header("x-pragya-dev-user", COUNSELLOR_N1_ID.to_string())
                    .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                    .header("x-pragya-dev-role", "counsellor")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn pipeline_transition_and_team_assignment_rules_enforced() {
        let app = build_router(test_state(true));
        let n1_lead = uuid::Uuid::from_u128(0x2026_0003_0000_0000_0000_0000_0000_0001);

        // Counsellor N1 advances their own lead from new -> contacted
        let (status, body) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("PATCH")
                        .uri(format!("/leads/{n1_lead}/stage"))
                        .header("content-type", "application/json")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", COUNSELLOR_N1_ID.to_string())
                        .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                        .header("x-pragya-dev-role", "counsellor")
                        .body(Body::from(json!({ "stage": "contacted" }).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["stage"], "contacted");

        // Counsellor cannot reassign leads
        let (status, _) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!("/leads/{n1_lead}/assign"))
                        .header("content-type", "application/json")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", COUNSELLOR_N1_ID.to_string())
                        .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                        .header("x-pragya-dev-role", "counsellor")
                        .body(Body::from(
                            json!({ "owner_id": COUNSELLOR_N2_ID }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        // Team Lead North cannot assign North lead to South counsellor
        let (status, _) = json_body(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!("/leads/{n1_lead}/assign"))
                        .header("content-type", "application/json")
                        .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                        .header("x-pragya-dev-user", LEAD_NORTH_ID.to_string())
                        .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                        .header("x-pragya-dev-role", "team_lead")
                        .body(Body::from(
                            json!({ "owner_id": COUNSELLOR_S1_ID }).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        // Team Lead North can assign North lead to North counsellor N2
        let (status, body) = json_body(
            app.oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/leads/{n1_lead}/assign"))
                    .header("content-type", "application/json")
                    .header("x-pragya-dev-tenant", TENANT_ID.to_string())
                    .header("x-pragya-dev-user", LEAD_NORTH_ID.to_string())
                    .header("x-pragya-dev-team", TEAM_NORTH_ID.to_string())
                    .header("x-pragya-dev-role", "team_lead")
                    .body(Body::from(
                        json!({ "owner_id": COUNSELLOR_N2_ID }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["owner_id"], COUNSELLOR_N2_ID.to_string());
    }
}
