use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

// The isolated branch does not change lib.rs, which is Codex 1-owned. These
// aliases exercise the exact module against the crate's existing rules scorer.
mod risk_rules {
    pub use pragya_api::risk_rules::*;
}
#[path = "../src/risk/mod.rs"]
mod risk;

#[derive(Deserialize)]
struct Case {
    name: String,
    features: risk::RiskFeatures,
    score: u8,
    flagged: bool,
    rules: Vec<String>,
    explanation: Vec<Value>,
}

#[test]
fn python_fixture_matches_rust_rules_and_explainability() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../ml/fixtures/risk_rules_parity.json")).unwrap();
    for case in cases {
        let window = risk::SessionWindow {
            tenant_id: Uuid::from_u128(1),
            session_id: Uuid::from_u128(2),
            window_started_at: "2026-01-01T10:00:00Z".parse::<DateTime<Utc>>().unwrap(),
            window_ended_at: "2026-01-01T10:15:00Z".parse::<DateTime<Utc>>().unwrap(),
            values: case.features,
        };
        let result = risk::score_window(&window).unwrap();
        assert_eq!(result.is_some(), case.flagged, "{}", case.name);
        if let Some(result) = result {
            assert_eq!(result.score, f64::from(case.score), "{}", case.name);
            assert_eq!(result.model_version, risk::MODEL_VERSION);
            assert_eq!(result.tenant_id, window.tenant_id);
            assert_eq!(result.session_id, window.session_id);
            assert_eq!(result.explanation["advisory_only"], true);
            assert_eq!(result.explanation["selection"], "rules_only");
            assert_eq!(result.explanation["source"], "staff_session_window");
            let rules: Vec<String> =
                serde_json::from_value(result.explanation["rules"].clone()).unwrap();
            assert_eq!(rules, case.rules, "{}", case.name);
            assert_eq!(
                result.explanation["observed_deviations"],
                Value::Array(case.explanation)
            );
        }
    }
}

#[test]
fn invalid_input_and_window_fail_closed_and_dedupe_key_is_stable() {
    let window_start = "2026-01-01T10:00:00Z".parse::<DateTime<Utc>>().unwrap();
    let mut window = risk::SessionWindow {
        tenant_id: Uuid::from_u128(11),
        session_id: Uuid::from_u128(22),
        window_started_at: window_start,
        window_ended_at: window_start,
        values: risk::RiskFeatures {
            record_view_count: 80.0,
            unique_lead_ratio: 0.5,
            pagination_depth_max: 1.0,
            denied_export_attempts: 0.0,
            denied_scope_attempts: 0.0,
            off_hours_fraction: 0.0,
            mean_inter_view_ms: 1000.0,
            device_ip_switch_count: 0.0,
        },
    };
    assert!(matches!(
        risk::score_window(&window),
        Err(risk::InferenceError::InvalidWindow)
    ));
    window.window_started_at = "2026-01-01T10:01:00Z".parse().unwrap();
    window.window_ended_at = "2026-01-01T10:16:00Z".parse().unwrap();
    assert!(matches!(
        risk::score_window(&window),
        Err(risk::InferenceError::InvalidWindow)
    ));
    window.window_started_at = "2026-01-01T10:00:00Z".parse().unwrap();
    window.window_ended_at = "2026-01-01T10:15:00Z".parse().unwrap();
    let first = risk::score_window(&window).unwrap().unwrap();
    let second = risk::score_window(&window).unwrap().unwrap();
    assert_eq!(first.event_key, second.event_key);
    assert_eq!(first.event_key, risk::event_key(&window));
}
