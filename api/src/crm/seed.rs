//! Deterministic synthetic seed dataset for NOVA 2026 Admissions.
//!
//! Uses strictly fictional names, reserved `@example.edu` / `@example.org` domains,
//! and non-routable synthetic phone numbers (`+91-00000-001xx`).

use chrono::{DateTime, Duration, TimeZone, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    crm::models::{Channel, LeadStage},
    policy::Role,
    vault::{mask_email, mask_phone, normalize_email, normalize_phone, VaultCrypto},
};

pub const TENANT_ID: Uuid = Uuid::from_u128(0x2026_0000_0000_0000_0000_0000_0000_0001);
pub const TENANT_SLUG: &str = "nova-2026";
pub const TENANT_NAME: &str = "NOVA 2026 Synthetic Admissions";
const SEED_DISABLED_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$SEED_DISABLED_LOGIN";

pub const TEAM_NORTH_ID: Uuid = Uuid::from_u128(0x2026_0001_0000_0000_0000_0000_0000_0001);
pub const TEAM_SOUTH_ID: Uuid = Uuid::from_u128(0x2026_0001_0000_0000_0000_0000_0000_0002);

pub const MANAGER_ID: Uuid = Uuid::from_u128(0x2026_0002_0000_0000_0000_0000_0000_0001);
pub const LEAD_NORTH_ID: Uuid = Uuid::from_u128(0x2026_0002_0000_0000_0000_0000_0000_0002);
pub const LEAD_SOUTH_ID: Uuid = Uuid::from_u128(0x2026_0002_0000_0000_0000_0000_0000_0003);
pub const COUNSELLOR_N1_ID: Uuid = Uuid::from_u128(0x2026_0002_0000_0000_0000_0000_0000_0004);
pub const COUNSELLOR_N2_ID: Uuid = Uuid::from_u128(0x2026_0002_0000_0000_0000_0000_0000_0005);
pub const COUNSELLOR_S1_ID: Uuid = Uuid::from_u128(0x2026_0002_0000_0000_0000_0000_0000_0006);

#[derive(Clone, Debug)]
pub struct SeedTeam {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct SeedUser {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub team_id: Option<Uuid>,
    pub email: &'static str,
    pub display_name: &'static str,
    pub role: Role,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct SeedLeadSpec {
    pub id: Uuid,
    pub team_id: Uuid,
    pub owner_id: Uuid,
    pub display_name: &'static str,
    pub programme: &'static str,
    pub source: &'static str,
    pub stage: LeadStage,
    pub phone: &'static str,
    pub email: &'static str,
}

pub fn seed_teams() -> Vec<SeedTeam> {
    vec![
        SeedTeam {
            id: TEAM_NORTH_ID,
            tenant_id: TENANT_ID,
            name: "North Admissions",
        },
        SeedTeam {
            id: TEAM_SOUTH_ID,
            tenant_id: TENANT_ID,
            name: "South Admissions",
        },
    ]
}

pub fn seed_users() -> Vec<SeedUser> {
    vec![
        SeedUser {
            id: MANAGER_ID,
            tenant_id: TENANT_ID,
            team_id: None,
            email: "manager@nova-demo.example.org",
            display_name: "Meera Nair (Manager)",
            role: Role::Manager,
            active: true,
        },
        SeedUser {
            id: LEAD_NORTH_ID,
            tenant_id: TENANT_ID,
            team_id: Some(TEAM_NORTH_ID),
            email: "lead.north@nova-demo.example.org",
            display_name: "Rohan Verma (North Lead)",
            role: Role::TeamLead,
            active: true,
        },
        SeedUser {
            id: LEAD_SOUTH_ID,
            tenant_id: TENANT_ID,
            team_id: Some(TEAM_SOUTH_ID),
            email: "lead.south@nova-demo.example.org",
            display_name: "Ananya Rao (South Lead)",
            role: Role::TeamLead,
            active: true,
        },
        SeedUser {
            id: COUNSELLOR_N1_ID,
            tenant_id: TENANT_ID,
            team_id: Some(TEAM_NORTH_ID),
            email: "counsellor.n1@nova-demo.example.org",
            display_name: "Kavya Menon",
            role: Role::Counsellor,
            active: true,
        },
        SeedUser {
            id: COUNSELLOR_N2_ID,
            tenant_id: TENANT_ID,
            team_id: Some(TEAM_NORTH_ID),
            email: "counsellor.n2@nova-demo.example.org",
            display_name: "Devansh Kulkarni",
            role: Role::Counsellor,
            active: true,
        },
        SeedUser {
            id: COUNSELLOR_S1_ID,
            tenant_id: TENANT_ID,
            team_id: Some(TEAM_SOUTH_ID),
            email: "counsellor.s1@nova-demo.example.org",
            display_name: "Priya Subramanian",
            role: Role::Counsellor,
            active: true,
        },
    ]
}

pub fn seed_leads() -> Vec<SeedLeadSpec> {
    let lead_id = |n: u128| Uuid::from_u128(0x2026_0003_0000_0000_0000_0000_0000_0000 + n);

    vec![
        SeedLeadSpec {
            id: lead_id(1),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N1_ID,
            display_name: "Aarav Deshmukh",
            programme: "B.Tech Computer Science",
            source: "web_form",
            stage: LeadStage::New,
            phone: "+91-00000-00101",
            email: "aarav.deshmukh@example.edu",
        },
        SeedLeadSpec {
            id: lead_id(2),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N1_ID,
            display_name: "Ishita Chatterjee",
            programme: "MBA Analytics",
            source: "campus_fair",
            stage: LeadStage::Contacted,
            phone: "+91-00000-00102",
            email: "ishita.chatterjee@example.edu",
        },
        SeedLeadSpec {
            id: lead_id(3),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N1_ID,
            display_name: "Kabir Malhotra",
            programme: "B.Des Product Design",
            source: "referral",
            stage: LeadStage::Qualified,
            phone: "+91-00000-00103",
            email: "kabir.malhotra@example.org",
        },
        SeedLeadSpec {
            id: lead_id(4),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N1_ID,
            display_name: "Sanya Kapoor",
            programme: "M.Sc Data Science",
            source: "web_form",
            stage: LeadStage::CounsellingScheduled,
            phone: "+91-00000-00104",
            email: "sanya.kapoor@example.edu",
        },
        SeedLeadSpec {
            id: lead_id(5),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N2_ID,
            display_name: "Vivaan Joshi",
            programme: "B.Tech Computer Science",
            source: "walk_in",
            stage: LeadStage::ApplicationStarted,
            phone: "+91-00000-00105",
            email: "vivaan.joshi@example.org",
        },
        SeedLeadSpec {
            id: lead_id(6),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N2_ID,
            display_name: "Niharika Bansal",
            programme: "MBA Finance",
            source: "web_form",
            stage: LeadStage::Enrolled,
            phone: "+91-00000-00106",
            email: "niharika.bansal@example.edu",
        },
        SeedLeadSpec {
            id: lead_id(7),
            team_id: TEAM_NORTH_ID,
            owner_id: COUNSELLOR_N2_ID,
            display_name: "Aditya Sengupta",
            programme: "B.Tech Electronics",
            source: "campus_fair",
            stage: LeadStage::ClosedLost,
            phone: "+91-00000-00107",
            email: "aditya.sengupta@example.org",
        },
        SeedLeadSpec {
            id: lead_id(8),
            team_id: TEAM_SOUTH_ID,
            owner_id: COUNSELLOR_S1_ID,
            display_name: "Diya Krishnan",
            programme: "M.Sc Data Science",
            source: "web_form",
            stage: LeadStage::New,
            phone: "+91-00000-00108",
            email: "diya.krishnan@example.edu",
        },
        SeedLeadSpec {
            id: lead_id(9),
            team_id: TEAM_SOUTH_ID,
            owner_id: COUNSELLOR_S1_ID,
            display_name: "Siddharth Reddy",
            programme: "B.Tech Computer Science",
            source: "referral",
            stage: LeadStage::Contacted,
            phone: "+91-00000-00109",
            email: "siddharth.reddy@example.org",
        },
        SeedLeadSpec {
            id: lead_id(10),
            team_id: TEAM_SOUTH_ID,
            owner_id: COUNSELLOR_S1_ID,
            display_name: "Meghna Iyer",
            programme: "B.Des Product Design",
            source: "web_form",
            stage: LeadStage::CounsellingScheduled,
            phone: "+91-00000-00110",
            email: "meghna.iyer@example.edu",
        },
        SeedLeadSpec {
            id: lead_id(11),
            team_id: TEAM_SOUTH_ID,
            owner_id: COUNSELLOR_S1_ID,
            display_name: "Pranav Hegde",
            programme: "MBA Analytics",
            source: "walk_in",
            stage: LeadStage::Qualified,
            phone: "+91-00000-00111",
            email: "pranav.hegde@example.org",
        },
        SeedLeadSpec {
            id: lead_id(12),
            team_id: TEAM_SOUTH_ID,
            owner_id: COUNSELLOR_S1_ID,
            display_name: "Tanvi Shetty",
            programme: "B.Tech Computer Science",
            source: "campus_fair",
            stage: LeadStage::ApplicationStarted,
            phone: "+91-00000-00112",
            email: "tanvi.shetty@example.edu",
        },
    ]
}

/// Fixed UTC baseline timestamp so deterministic seeding produces identical timestamps.
pub fn seed_base_timestamp() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
        .single()
        .expect("valid fixed seed timestamp")
}

/// Idempotently seeds PostgreSQL with synthetic tenant, teams, users, leads, masked/encrypted PII,
/// consent, and initial follow-up tasks.
pub async fn seed_postgres(pool: &PgPool, vault: &VaultCrypto) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    // Vercel may start several instances at once. Avoid re-running the write-heavy
    // idempotent seed on every cold start once the synthetic dataset is complete.
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(TENANT_ID.to_string())
        .execute(&mut *tx)
        .await?;
    let (team_count, user_count, lead_count): (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM teams WHERE tenant_id = $1),
                (SELECT count(*) FROM users WHERE tenant_id = $1),
                (SELECT count(*) FROM leads WHERE tenant_id = $1)",
    )
    .bind(TENANT_ID)
    .fetch_one(&mut *tx)
    .await?;
    if team_count >= seed_teams().len() as i64
        && user_count >= seed_users().len() as i64
        && lead_count >= seed_leads().len() as i64
    {
        return Ok(());
    }

    sqlx::query(
        "INSERT INTO tenants (id, slug, name) VALUES ($1, $2, $3) ON CONFLICT (id) DO NOTHING",
    )
    .bind(TENANT_ID)
    .bind(TENANT_SLUG)
    .bind(TENANT_NAME)
    .execute(&mut *tx)
    .await?;

    // Satisfy tenant RLS policy during seed transaction
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(TENANT_ID.to_string())
        .execute(&mut *tx)
        .await?;

    for team in seed_teams() {
        sqlx::query(
            "INSERT INTO teams (id, tenant_id, name) VALUES ($1, $2, $3) ON CONFLICT (id) DO NOTHING",
        )
        .bind(team.id)
        .bind(team.tenant_id)
        .bind(team.name)
        .execute(&mut *tx)
        .await?;
    }

    for user in seed_users() {
        // Placeholder non-login hash for synthetic seed (real password hashes added in Phase 3)
        sqlx::query(
            "INSERT INTO users (id, tenant_id, team_id, email, display_name, role, password_hash, active)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(user.id)
        .bind(user.tenant_id)
        .bind(user.team_id)
        .bind(user.email)
        .bind(user.display_name)
        .bind(user.role.as_str())
        .bind(SEED_DISABLED_PASSWORD_HASH)
        .bind(user.active)
        .execute(&mut *tx)
        .await?;
    }

    for (password_var, token_var, user_id, device_id, label) in [
        (
            "DEMO_MANAGER_PASSWORD",
            "DEMO_MANAGER_DEVICE_TOKEN",
            MANAGER_ID,
            Uuid::from_u128(0x2026_0004_0000_0000_0000_0000_0000_0001),
            "Demo Manager Workstation",
        ),
        (
            "DEMO_COUNSELLOR_PASSWORD",
            "DEMO_COUNSELLOR_DEVICE_TOKEN",
            COUNSELLOR_N1_ID,
            Uuid::from_u128(0x2026_0004_0000_0000_0000_0000_0000_0002),
            "Demo Counsellor Workstation",
        ),
    ] {
        if let (Ok(raw_pw), Ok(device_token)) =
            (std::env::var(password_var), std::env::var(token_var))
        {
            let trimmed = raw_pw.trim();
            let token = device_token.trim();
            if trimmed.len() >= 16 && token.len() >= 32 {
                let hash = crate::auth::hash_password(trimmed)
                    .map_err(|e| sqlx::Error::Protocol(e))?;
                let fp = format!("sha256:{}", hex::encode(Sha256::digest(token.as_bytes())));
                sqlx::query(
                    "UPDATE users SET password_hash = $1, updated_at = now()
                     WHERE id = $2 AND tenant_id = $3",
                )
                .bind(hash)
                .bind(user_id)
                .bind(TENANT_ID)
                .execute(&mut *tx)
                .await?;

                sqlx::query(
                    "UPDATE devices SET status = 'revoked', revoked_at = now()
                     WHERE tenant_id = $1 AND user_id = $2 AND device_label = $3
                       AND status = 'enrolled'",
                )
                .bind(TENANT_ID)
                .bind(user_id)
                .bind(label)
                .execute(&mut *tx)
                .await?;

                sqlx::query(
                    "INSERT INTO devices (id, tenant_id, user_id, certificate_fingerprint, device_label, status, enrolled_at)
                     VALUES ($1, $2, $3, $4, $5, 'enrolled', now())
                     ON CONFLICT (id) DO UPDATE SET
                       tenant_id = EXCLUDED.tenant_id, user_id = EXCLUDED.user_id,
                       certificate_fingerprint = EXCLUDED.certificate_fingerprint,
                       device_label = EXCLUDED.device_label, status = 'enrolled',
                       enrolled_at = now(), revoked_at = NULL",
                )
                .bind(device_id)
                .bind(TENANT_ID)
                .bind(user_id)
                .bind(fp)
                .bind(label)
                .execute(&mut *tx)
                .await?;
            }
        }
    }

    let base_ts = seed_base_timestamp();
    for (idx, lead) in seed_leads().into_iter().enumerate() {
        let created_at = base_ts + Duration::hours(idx as i64);
        sqlx::query(
            "INSERT INTO leads (id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(lead.id)
        .bind(TENANT_ID)
        .bind(lead.team_id)
        .bind(lead.owner_id)
        .bind(lead.display_name)
        .bind(lead.programme)
        .bind(lead.source)
        .bind(lead.stage.as_str())
        .bind(created_at)
        .execute(&mut *tx)
        .await?;

        let sealed = vault
            .seal_contact(TENANT_ID, lead.id, Some(lead.phone), Some(lead.email))
            .expect("valid synthetic contact");
        let tokens_json = serde_json::to_value(&sealed.match_tokens).expect("json array");

        sqlx::query(
            "INSERT INTO student_pii (lead_id, tenant_id, encrypted_phone, phone_nonce, masked_phone, encrypted_email, email_nonce, masked_email, match_tokens, key_version, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)
             ON CONFLICT (lead_id) DO NOTHING",
        )
        .bind(lead.id)
        .bind(TENANT_ID)
        .bind(sealed.encrypted_phone)
        .bind(sealed.phone_nonce)
        .bind(sealed.masked_phone)
        .bind(sealed.encrypted_email)
        .bind(sealed.email_nonce)
        .bind(sealed.masked_email)
        .bind(tokens_json)
        .bind(sealed.key_version)
        .bind(created_at)
        .execute(&mut *tx)
        .await?;

        let consent_id = Uuid::from_u128(0x2026_0004_0000_0000_0000_0000_0000_0000 + (idx as u128 + 1));
        sqlx::query(
            "INSERT INTO consent (id, tenant_id, lead_id, purpose, channel, status, captured_at)
             VALUES ($1, $2, $3, 'admissions_counselling', $4, 'granted', $5)
             ON CONFLICT (lead_id, purpose, channel) DO NOTHING",
        )
        .bind(consent_id)
        .bind(TENANT_ID)
        .bind(lead.id)
        .bind(Channel::Email.as_str())
        .bind(created_at)
        .execute(&mut *tx)
        .await?;

        let task_id = Uuid::from_u128(0x2026_0005_0000_0000_0000_0000_0000_0000 + (idx as u128 + 1));
        sqlx::query(
            "INSERT INTO tasks (id, tenant_id, lead_id, owner_id, title, due_at, status, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, 'open', $7)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(task_id)
        .bind(TENANT_ID)
        .bind(lead.id)
        .bind(lead.owner_id)
        .bind("Initial admissions follow-up")
        .bind(created_at + Duration::days(1))
        .bind(created_at)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoTenantRow {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoTeamRow {
    pub id: Uuid,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoUserRow {
    pub id: Uuid,
    pub team_id: Option<Uuid>,
    pub email: String,
    pub display_name: String,
    pub role: String,
    pub password_hash: String,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoLeadRow {
    pub id: Uuid,
    pub team_id: Option<Uuid>,
    pub owner_id: Option<Uuid>,
    pub display_name: String,
    pub programme: String,
    pub source: String,
    pub stage: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoPiiRow {
    pub lead_id: Uuid,
    pub masked_phone: Option<String>,
    pub masked_email: Option<String>,
    pub encrypted_phone: Option<Vec<u8>>,
    pub phone_nonce: Option<Vec<u8>>,
    pub encrypted_email: Option<Vec<u8>>,
    pub email_nonce: Option<Vec<u8>>,
    pub match_tokens: serde_json::Value,
    pub key_version: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoConsentRow {
    pub id: Uuid,
    pub lead_id: Uuid,
    pub purpose: String,
    pub channel: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoTaskRow {
    pub id: Uuid,
    pub lead_id: Uuid,
    pub owner_id: Uuid,
    pub title: String,
    pub due_at: DateTime<Utc>,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct DemoDatabaseSnapshot {
    pub tenants: Vec<DemoTenantRow>,
    pub teams: Vec<DemoTeamRow>,
    pub users: Vec<DemoUserRow>,
    pub leads: Vec<DemoLeadRow>,
    pub student_pii: Vec<DemoPiiRow>,
    pub consent: Vec<DemoConsentRow>,
    pub tasks: Vec<DemoTaskRow>,
    pub devices_count: i64,
    pub sessions_count: i64,
    pub interactions_count: i64,
    pub outbox_count: i64,
    pub audit_events_count: i64,
    pub risk_events_count: i64,
}

pub fn expected_demo_snapshot(vault: &VaultCrypto) -> DemoDatabaseSnapshot {
    let base_ts = seed_base_timestamp();
    let mut teams: Vec<DemoTeamRow> = seed_teams()
        .into_iter()
        .map(|team| DemoTeamRow {
            id: team.id,
            name: team.name.to_string(),
        })
        .collect();
    teams.sort_by_key(|row| row.id);

    let mut users: Vec<DemoUserRow> = seed_users()
        .into_iter()
        .map(|user| DemoUserRow {
            id: user.id,
            team_id: user.team_id,
            email: user.email.to_string(),
            display_name: user.display_name.to_string(),
            role: user.role.as_str().to_string(),
            password_hash: SEED_DISABLED_PASSWORD_HASH.to_string(),
            active: user.active,
        })
        .collect();
    users.sort_by_key(|row| row.id);

    let mut leads = Vec::new();
    let mut student_pii = Vec::new();
    let mut consent = Vec::new();
    let mut tasks = Vec::new();

    for (idx, lead) in seed_leads().into_iter().enumerate() {
        let created_at = base_ts + Duration::hours(idx as i64);
        leads.push(DemoLeadRow {
            id: lead.id,
            team_id: Some(lead.team_id),
            owner_id: Some(lead.owner_id),
            display_name: lead.display_name.to_string(),
            programme: lead.programme.to_string(),
            source: lead.source.to_string(),
            stage: lead.stage.as_str().to_string(),
            created_at,
        });
        let sealed = vault
            .seal_contact(TENANT_ID, lead.id, Some(lead.phone), Some(lead.email))
            .expect("valid synthetic contact");
        student_pii.push(DemoPiiRow {
            lead_id: lead.id,
            masked_phone: sealed.masked_phone,
            masked_email: sealed.masked_email,
            encrypted_phone: sealed.encrypted_phone,
            phone_nonce: sealed.phone_nonce,
            encrypted_email: sealed.encrypted_email,
            email_nonce: sealed.email_nonce,
            match_tokens: serde_json::to_value(&sealed.match_tokens).expect("json array"),
            key_version: sealed.key_version,
        });
        consent.push(DemoConsentRow {
            id: Uuid::from_u128(0x2026_0004_0000_0000_0000_0000_0000_0000 + (idx as u128 + 1)),
            lead_id: lead.id,
            purpose: "admissions_counselling".to_string(),
            channel: Channel::Email.as_str().to_string(),
            status: "granted".to_string(),
        });
        tasks.push(DemoTaskRow {
            id: Uuid::from_u128(0x2026_0005_0000_0000_0000_0000_0000_0000 + (idx as u128 + 1)),
            lead_id: lead.id,
            owner_id: lead.owner_id,
            title: "Initial admissions follow-up".to_string(),
            due_at: created_at + Duration::days(1),
            status: "open".to_string(),
        });
    }

    leads.sort_by_key(|row| row.id);
    student_pii.sort_by_key(|row| row.lead_id);
    consent.sort_by_key(|row| row.id);
    tasks.sort_by_key(|row| row.id);

    let devices_count = [
        ("DEMO_MANAGER_PASSWORD", "DEMO_MANAGER_DEVICE_TOKEN"),
        ("DEMO_COUNSELLOR_PASSWORD", "DEMO_COUNSELLOR_DEVICE_TOKEN"),
    ]
    .iter()
    .filter(|(password, device)| {
        std::env::var(password).map(|v| v.trim().len() >= 16).unwrap_or(false)
            && std::env::var(device).map(|v| v.trim().len() >= 32).unwrap_or(false)
    })
    .count() as i64;

    DemoDatabaseSnapshot {
        tenants: vec![DemoTenantRow {
            id: TENANT_ID,
            slug: TENANT_SLUG.to_string(),
            name: TENANT_NAME.to_string(),
        }],
        teams,
        users,
        leads,
        student_pii,
        consent,
        tasks,
        devices_count,
        sessions_count: 0,
        interactions_count: 0,
        outbox_count: 0,
        audit_events_count: 0,
        risk_events_count: 0,
    }
}

/// Validates that a demo database is either completely empty or an exact, unmodified
/// 12-lead synthetic demo fixture before allowing `--seed-demo` to proceed.
pub fn validate_demo_snapshot(
    snapshot: &DemoDatabaseSnapshot,
    vault: &VaultCrypto,
) -> Result<(), String> {
    if snapshot.tenants.is_empty()
        && snapshot.teams.is_empty()
        && snapshot.users.is_empty()
        && snapshot.leads.is_empty()
        && snapshot.student_pii.is_empty()
        && snapshot.consent.is_empty()
        && snapshot.tasks.is_empty()
        && snapshot.devices_count == 0
        && snapshot.sessions_count == 0
        && snapshot.interactions_count == 0
        && snapshot.outbox_count == 0
        && snapshot.audit_events_count == 0
        && snapshot.risk_events_count == 0
    {
        return Ok(());
    }

    let expected = expected_demo_snapshot(vault);
    let reject = || {
        "--seed-demo requires an empty database or an unmodified 12-lead synthetic demo fixture"
            .to_string()
    };

    let users_match = snapshot.users.len() == expected.users.len()
        && snapshot.users.iter().zip(expected.users.iter()).all(|(actual, expected)| {
            let configured_password = match actual.id {
                MANAGER_ID => std::env::var("DEMO_MANAGER_PASSWORD").ok(),
                COUNSELLOR_N1_ID => std::env::var("DEMO_COUNSELLOR_PASSWORD").ok(),
                _ => None,
            }
            .filter(|password| password.trim().len() >= 16);
            actual.id == expected.id
                && actual.team_id == expected.team_id
                && actual.email == expected.email
                && actual.display_name == expected.display_name
                && actual.role == expected.role
                && actual.active == expected.active
                && configured_password.map_or(
                    actual.password_hash == expected.password_hash,
                    |password| crate::auth::verify_password(password.trim(), &actual.password_hash),
                )
        });

    if snapshot.tenants != expected.tenants
        || snapshot.teams != expected.teams
        || !users_match
        || snapshot.leads != expected.leads
        || snapshot.consent != expected.consent
        || snapshot.tasks != expected.tasks
        || snapshot.devices_count != expected.devices_count
        || snapshot.sessions_count != 0
        || snapshot.interactions_count != 0
        || snapshot.outbox_count != 0
        || snapshot.audit_events_count != 0
        || snapshot.risk_events_count != 0
    {
        return Err(reject());
    }

    if snapshot.student_pii.len() != expected.student_pii.len() {
        return Err(reject());
    }

    let mut specs = seed_leads();
    specs.sort_by_key(|spec| spec.id);
    for ((row, exp), spec) in snapshot
        .student_pii
        .iter()
        .zip(expected.student_pii.iter())
        .zip(specs.iter())
    {
        if row.lead_id != spec.id
            || row.key_version != exp.key_version
            || row.match_tokens != exp.match_tokens
        {
            return Err(reject());
        }
        let expected_phone = normalize_phone(spec.phone);
        let expected_email = normalize_email(spec.email);
        if row.masked_phone.as_deref() != Some(mask_phone(&expected_phone).as_str())
            || row.masked_email.as_deref() != Some(mask_email(&expected_email).as_str())
        {
            return Err(reject());
        }
        let (Some(enc_phone), Some(phone_nonce), Some(enc_email), Some(email_nonce)) = (
            row.encrypted_phone.as_deref(),
            row.phone_nonce.as_deref(),
            row.encrypted_email.as_deref(),
            row.email_nonce.as_deref(),
        ) else {
            return Err(reject());
        };
        let plain_phone = vault
            .unseal_field(TENANT_ID, spec.id, "phone", enc_phone, phone_nonce)
            .map_err(|_| reject())?;
        let plain_email = vault
            .unseal_field(TENANT_ID, spec.id, "email", enc_email, email_nonce)
            .map_err(|_| reject())?;
        if plain_phone != expected_phone || plain_email != expected_email {
            return Err(reject());
        }
    }

    Ok(())
}

/// Inspects `pragya_demo` prior to seeding so modified or unrecognized rows fail cleanly without mutation.
pub async fn verify_demo_database_before_seed(
    pool: &PgPool,
    vault: &VaultCrypto,
) -> Result<(), String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| "could not inspect demo database".to_string())?;

    let tenant_rows: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT id, slug, name FROM tenants ORDER BY id")
            .fetch_all(&mut *tx)
            .await
            .map_err(|_| "demo database requires applied migrations".to_string())?;

    let tenants: Vec<DemoTenantRow> = tenant_rows
        .into_iter()
        .map(|(id, slug, name)| DemoTenantRow { id, slug, name })
        .collect();

    if tenants.is_empty() {
        tx.rollback()
            .await
            .map_err(|_| "could not close demo inspection".to_string())?;
        return Ok(());
    }

    if tenants.len() != 1 || tenants[0].id != TENANT_ID {
        let _ = tx.rollback().await;
        return Err(
            "--seed-demo requires an empty database or an unmodified 12-lead synthetic demo fixture"
                .to_string(),
        );
    }

    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(TENANT_ID.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| "could not scope demo database inspection".to_string())?;

    let teams = sqlx::query_as::<_, (Uuid, String)>("SELECT id, name FROM teams ORDER BY id")
        .fetch_all(&mut *tx)
        .await
        .map_err(|_| "demo database requires applied migrations".to_string())?
        .into_iter()
        .map(|(id, name)| DemoTeamRow { id, name })
        .collect();

    let users = sqlx::query_as::<_, (Uuid, Option<Uuid>, String, String, String, String, bool)>(
        "SELECT id, team_id, email, display_name, role, password_hash, active FROM users ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| "demo database requires applied migrations".to_string())?
    .into_iter()
    .map(|(id, team_id, email, display_name, role, password_hash, active)| DemoUserRow {
        id,
        team_id,
        email,
        display_name,
        role,
        password_hash,
        active,
    })
    .collect();

    let leads = sqlx::query_as::<_, (Uuid, Option<Uuid>, Option<Uuid>, String, String, String, String, DateTime<Utc>)>(
        "SELECT id, team_id, owner_id, display_name, programme, source, stage, created_at FROM leads ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| "demo database requires applied migrations".to_string())?
    .into_iter()
    .map(|(id, team_id, owner_id, display_name, programme, source, stage, created_at)| DemoLeadRow {
        id,
        team_id,
        owner_id,
        display_name,
        programme,
        source,
        stage,
        created_at,
    })
    .collect();

    let student_pii = sqlx::query_as::<
        _,
        (
            Uuid,
            Option<String>,
            Option<String>,
            Option<Vec<u8>>,
            Option<Vec<u8>>,
            Option<Vec<u8>>,
            Option<Vec<u8>>,
            serde_json::Value,
            i32,
        ),
    >(
        "SELECT lead_id, masked_phone, masked_email, encrypted_phone, phone_nonce, encrypted_email, email_nonce, match_tokens, key_version
         FROM student_pii ORDER BY lead_id",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| "demo database requires applied migrations".to_string())?
    .into_iter()
    .map(
        |(
            lead_id,
            masked_phone,
            masked_email,
            encrypted_phone,
            phone_nonce,
            encrypted_email,
            email_nonce,
            match_tokens,
            key_version,
        )| DemoPiiRow {
            lead_id,
            masked_phone,
            masked_email,
            encrypted_phone,
            phone_nonce,
            encrypted_email,
            email_nonce,
            match_tokens,
            key_version,
        },
    )
    .collect();

    let consent = sqlx::query_as::<_, (Uuid, Uuid, String, String, String)>(
        "SELECT id, lead_id, purpose, channel, status FROM consent ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| "demo database requires applied migrations".to_string())?
    .into_iter()
    .map(|(id, lead_id, purpose, channel, status)| DemoConsentRow {
        id,
        lead_id,
        purpose,
        channel,
        status,
    })
    .collect();

    let tasks = sqlx::query_as::<_, (Uuid, Uuid, Uuid, String, DateTime<Utc>, String)>(
        "SELECT id, lead_id, owner_id, title, due_at, status FROM tasks ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| "demo database requires applied migrations".to_string())?
    .into_iter()
    .map(|(id, lead_id, owner_id, title, due_at, status)| DemoTaskRow {
        id,
        lead_id,
        owner_id,
        title,
        due_at,
        status,
    })
    .collect();

    let (
        devices_count,
        sessions_count,
        interactions_count,
        outbox_count,
        audit_events_count,
        risk_events_count,
    ): (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM devices), (SELECT count(*) FROM sessions),
                (SELECT count(*) FROM interactions), (SELECT count(*) FROM outbox),
                (SELECT count(*) FROM audit_events), (SELECT count(*) FROM risk_events)",
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| "demo database requires applied migrations".to_string())?;

    tx.rollback()
        .await
        .map_err(|_| "could not close demo inspection".to_string())?;

    validate_demo_snapshot(
        &DemoDatabaseSnapshot {
            tenants,
            teams,
            users,
            leads,
            student_pii,
            consent,
            tasks,
            devices_count,
            sessions_count,
            interactions_count,
            outbox_count,
            audit_events_count,
            risk_events_count,
        },
        vault,
    )
}

#[cfg(test)]
mod demo_fixture_tests {
    use super::*;
    use std::{ffi::OsString, sync::Mutex};

    static DEMO_ENV_LOCK: Mutex<()> = Mutex::new(());

    struct DemoPasswordEnvGuard {
        manager: Option<OsString>,
        counsellor: Option<OsString>,
    }

    impl DemoPasswordEnvGuard {
        fn clear() -> Self {
            let manager = std::env::var_os("DEMO_MANAGER_PASSWORD");
            let counsellor = std::env::var_os("DEMO_COUNSELLOR_PASSWORD");
            std::env::remove_var("DEMO_MANAGER_PASSWORD");
            std::env::remove_var("DEMO_COUNSELLOR_PASSWORD");
            Self { manager, counsellor }
        }
    }

    impl Drop for DemoPasswordEnvGuard {
        fn drop(&mut self) {
            if let Some(value) = self.manager.take() {
                std::env::set_var("DEMO_MANAGER_PASSWORD", value);
            } else {
                std::env::remove_var("DEMO_MANAGER_PASSWORD");
            }
            if let Some(value) = self.counsellor.take() {
                std::env::set_var("DEMO_COUNSELLOR_PASSWORD", value);
            } else {
                std::env::remove_var("DEMO_COUNSELLOR_PASSWORD");
            }
        }
    }

    fn test_vault() -> VaultCrypto {
        VaultCrypto::new([0x31; 32], [0x42; 32], 1)
    }

    #[test]
    fn empty_and_unmodified_demo_snapshots_are_accepted() {
        let _lock = DEMO_ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let _env = DemoPasswordEnvGuard::clear();
        let vault = test_vault();
        assert!(validate_demo_snapshot(&DemoDatabaseSnapshot::default(), &vault).is_ok());

        let populated = expected_demo_snapshot(&vault);
        assert_eq!(populated.leads.len(), 12);
        assert!(validate_demo_snapshot(&populated, &vault).is_ok());
    }

    #[test]
    fn tampered_sentinel_lead_or_pii_or_extra_rows_are_rejected() {
        let _lock = DEMO_ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let _env = DemoPasswordEnvGuard::clear();
        let vault = test_vault();

        let mut tampered_lead = expected_demo_snapshot(&vault);
        tampered_lead.leads[0].display_name = "Tampered Synthetic Sentinel".to_string();
        assert!(validate_demo_snapshot(&tampered_lead, &vault).is_err());

        let mut tampered_mask = expected_demo_snapshot(&vault);
        tampered_mask.student_pii[0].masked_email = Some("tampered@example.org".to_string());
        assert!(validate_demo_snapshot(&tampered_mask, &vault).is_err());

        let mut tampered_tokens = expected_demo_snapshot(&vault);
        tampered_tokens.student_pii[0].match_tokens = serde_json::json!([]);
        assert!(validate_demo_snapshot(&tampered_tokens, &vault).is_err());

        let mut tampered_key_version = expected_demo_snapshot(&vault);
        tampered_key_version.student_pii[0].key_version = 99;
        assert!(validate_demo_snapshot(&tampered_key_version, &vault).is_err());

        let mut tampered_password_hash = expected_demo_snapshot(&vault);
        tampered_password_hash.users[0].password_hash =
            "$argon2id$v=19$m=19456,t=2,p=1$TAMPERED_HASH".to_string();
        assert!(validate_demo_snapshot(&tampered_password_hash, &vault).is_err());

        let wrong_key_vault = VaultCrypto::new([0x99; 32], [0x42; 32], 1);
        assert!(validate_demo_snapshot(&expected_demo_snapshot(&vault), &wrong_key_vault).is_err());

        let mut populated_audit = expected_demo_snapshot(&vault);
        populated_audit.audit_events_count = 1;
        assert!(validate_demo_snapshot(&populated_audit, &vault).is_err());
    }
}
