//! Deterministic synthetic seed dataset for NOVA 2026 Admissions.
//!
//! Uses strictly fictional names, reserved `@example.edu` / `@example.org` domains,
//! and non-routable synthetic phone numbers (`+91-00000-001xx`).

use chrono::{Duration, TimeZone, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    crm::models::{Channel, LeadStage},
    policy::Role,
    vault::VaultCrypto,
};

pub const TENANT_ID: Uuid = Uuid::from_u128(0x2026_0000_0000_0000_0000_0000_0000_0001);
pub const TENANT_SLUG: &str = "nova-2026";
pub const TENANT_NAME: &str = "NOVA 2026 Synthetic Admissions";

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
        let placeholder_hash = "$argon2id$v=19$m=19456,t=2,p=1$SEED_DISABLED_LOGIN";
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
        .bind(placeholder_hash)
        .bind(user.active)
        .execute(&mut *tx)
        .await?;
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
