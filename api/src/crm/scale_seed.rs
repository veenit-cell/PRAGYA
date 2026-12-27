//! Synthetic-only, reproducible scale fixture for disposable PostgreSQL runs.
//! Stable logical rows use a caller-supplied seed. Vault ciphertext uses random nonces.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::crm::seed::{
    seed_base_timestamp, seed_leads, seed_postgres, COUNSELLOR_N1_ID, COUNSELLOR_N2_ID,
    COUNSELLOR_S1_ID, LEAD_NORTH_ID, LEAD_SOUTH_ID, MANAGER_ID, TEAM_NORTH_ID, TEAM_SOUTH_ID,
    TENANT_ID,
};
use crate::vault::VaultCrypto;

pub const TARGET_LEADS: u32 = 1_000;
pub const TARGET_AUDIT_EVENTS: u32 = 10_000;
pub const TARGET_INTERACTIONS: u32 = TARGET_LEADS * 2;
const BASE_LEADS: u32 = 12;
const LEAD_ID_BASE: u128 = 0x2026_0003_0000_0000_0000_0000_0000_0000;
const EVENT_ID_BASE: u128 = 0x2026_0006_0000_0000_0000_0000_0000_0000;
const DEVICE_ID_BASE: u128 = 0x2026_0007_0000_0000_0000_0000_0000_0000;
const INTERACTION_ID_BASE: u128 = 0x2026_0008_0000_0000_0000_0000_0000_0000;
const GENERATOR: &str = "pragya-scale-v2";
const ACTION: &str = "synthetic_fixture_view";
const EMPLOYEES: [Uuid; 6] = [
    MANAGER_ID,
    LEAD_NORTH_ID,
    LEAD_SOUTH_ID,
    COUNSELLOR_N1_ID,
    COUNSELLOR_N2_ID,
    COUNSELLOR_S1_ID,
];
const CHANNELS: [&str; 7] = [
    "call", "whatsapp", "sms", "email", "web_chat", "video", "walk_in",
];

#[derive(Debug, Serialize)]
pub struct ScaleManifest {
    pub generator: &'static str,
    pub seed: u64,
    pub institution: &'static str,
    pub employees: usize,
    pub devices: usize,
    pub leads: u32,
    pub interactions: u32,
    pub audit_events: u32,
    pub normal_events: u32,
    pub anomalous_events: u32,
    pub stage_counts: BTreeMap<&'static str, u32>,
    pub final_event_hash: String,
    pub logical_sha256: String,
    pub ciphertext_deterministic: bool,
}

struct FixtureLead {
    id: Uuid,
    team_id: Uuid,
    owner_id: Uuid,
    display_name: String,
    phone: String,
    email: String,
    programme: &'static str,
    source: &'static str,
    stage: &'static str,
    created_at: DateTime<Utc>,
}

struct FixtureEvent {
    id: Uuid,
    actor_id: Uuid,
    device_id: Uuid,
    lead_id: Uuid,
    timestamp: DateTime<Utc>,
    outcome: &'static str,
    metadata: serde_json::Value,
    event_hash: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sample(seed: u64, domain: &str, number: u32) -> u64 {
    let text = format!("{GENERATOR}|{seed}|{domain}|{number}");
    let digest = Sha256::digest(text.as_bytes());
    u64::from_be_bytes(digest[..8].try_into().expect("SHA-256 has eight bytes"))
}

fn lead_id(number: u32) -> Uuid {
    Uuid::from_u128(LEAD_ID_BASE + u128::from(number))
}

fn device_id(employee_index: usize) -> Uuid {
    Uuid::from_u128(DEVICE_ID_BASE + employee_index as u128 + 1)
}

fn employee_index(id: Uuid) -> usize {
    EMPLOYEES
        .iter()
        .position(|employee| *employee == id)
        .expect("fixture employee")
}

fn stage_for(value: u64) -> &'static str {
    match value % 100 {
        0..=24 => "new",
        25..=44 => "contacted",
        45..=62 => "qualified",
        63..=77 => "counselling_scheduled",
        78..=87 => "application_started",
        88..=94 => "enrolled",
        _ => "closed_lost",
    }
}

fn fixture_lead(seed: u64, number: u32) -> FixtureLead {
    let owner_index = (sample(seed, "owner", number) % 3) as usize;
    let (team_id, owner_id) = match owner_index {
        0 => (TEAM_NORTH_ID, COUNSELLOR_N1_ID),
        1 => (TEAM_NORTH_ID, COUNSELLOR_N2_ID),
        _ => (TEAM_SOUTH_ID, COUNSELLOR_S1_ID),
    };
    let source = match sample(seed, "source", number) % 4 {
        0 => "web_form",
        1 => "campus_fair",
        2 => "walk_in",
        _ => "referral",
    };
    let programme = match sample(seed, "programme", number) % 4 {
        0 => "Synthetic Engineering",
        1 => "Synthetic Design",
        2 => "Synthetic Management",
        _ => "Synthetic Sciences",
    };
    FixtureLead {
        id: lead_id(number),
        team_id,
        owner_id,
        display_name: format!("Synthetic Applicant {number:04}"),
        phone: format!("+91-00000-{number:05}"),
        email: format!("applicant{number:04}@example.org"),
        programme,
        source,
        stage: stage_for(sample(seed, "stage", number)),
        created_at: seed_base_timestamp()
            + Duration::minutes(i64::from(number))
            + Duration::seconds((sample(seed, "second", number) % 60) as i64),
    }
}

fn assignment(seed: u64, number: u32) -> (Uuid, Uuid) {
    if number <= BASE_LEADS {
        let base = seed_leads();
        let lead = &base[(number - 1) as usize];
        (lead.team_id, lead.owner_id)
    } else {
        let lead = fixture_lead(seed, number);
        (lead.team_id, lead.owner_id)
    }
}

fn fixture_event(seed: u64, number: u32, prev_hash: &str) -> FixtureEvent {
    let lead_number = ((number - 1) % TARGET_LEADS) + 1;
    let (team_id, owner_id) = assignment(seed, lead_number);
    let anomalous = sample(seed, "anomaly", number) % 20 == 0;
    let actor_id = if anomalous {
        if team_id == TEAM_NORTH_ID {
            COUNSELLOR_S1_ID
        } else {
            COUNSELLOR_N1_ID
        }
    } else {
        match sample(seed, "actor_role", number) % 10 {
            0 => MANAGER_ID,
            1..=2 => {
                if team_id == TEAM_NORTH_ID {
                    LEAD_NORTH_ID
                } else {
                    LEAD_SOUTH_ID
                }
            }
            _ => owner_id,
        }
    };
    let device = device_id(employee_index(actor_id));
    let outcome = if anomalous { "deny" } else { "allow" };
    let activity_kind = if anomalous {
        "anomalous_cross_team_probe"
    } else {
        "normal_scoped_view"
    };
    let metadata = serde_json::json!({
        "synthetic_fixture": true,
        "generator": GENERATOR,
        "seed": seed,
        "device_id": device,
        "activity_kind": activity_kind
    });
    let id = Uuid::from_u128(EVENT_ID_BASE + u128::from(number));
    let resource_id = lead_id(lead_number);
    let timestamp =
        seed_base_timestamp() + Duration::days(4) + Duration::seconds(i64::from(number));
    let canonical = format!(
        "{GENERATOR}|{seed}|{number}|{id}|{TENANT_ID}|{actor_id}|{device}|{resource_id}|{ACTION}|{outcome}|{}|{}|{prev_hash}",
        timestamp.to_rfc3339(), metadata
    );
    FixtureEvent {
        id,
        actor_id,
        device_id: device,
        lead_id: resource_id,
        timestamp,
        outcome,
        metadata,
        event_hash: hex(Sha256::digest(canonical.as_bytes()).as_ref()),
    }
}

/// Populates the fixed tenant with 1,000 total leads, two local-only simulated
/// interactions per lead, six pending synthetic devices, and 10,000 simulated
/// employee-activity rows. This is not actual access-audit execution.
pub async fn seed_scale_postgres(
    pool: &PgPool,
    vault: &VaultCrypto,
    seed: u64,
) -> Result<ScaleManifest, sqlx::Error> {
    seed_postgres(pool, vault).await?;
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(TENANT_ID.to_string())
        .execute(&mut *tx)
        .await?;

    // Refuse to mix a different seed or live workflow records into this fixture.
    let existing_leads: i64 = sqlx::query_scalar("SELECT count(*) FROM leads WHERE tenant_id = $1")
        .bind(TENANT_ID)
        .fetch_one(&mut *tx)
        .await?;
    let existing_events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_events WHERE tenant_id = $1")
            .bind(TENANT_ID)
            .fetch_one(&mut *tx)
            .await?;
    let prior_seed: Option<String> = sqlx::query_scalar(
        "SELECT metadata->>'seed' FROM audit_events WHERE tenant_id = $1 AND action = $2 LIMIT 1",
    )
    .bind(TENANT_ID)
    .bind(ACTION)
    .fetch_optional(&mut *tx)
    .await?;
    let seed_text = seed.to_string();
    if !matches!(existing_leads, 12 | 1000)
        || !matches!(existing_events, 0 | 10000)
        || (existing_events > 0 && prior_seed.as_deref() != Some(seed_text.as_str()))
    {
        return Err(sqlx::Error::Protocol(
            "synthetic scale seed requires a fresh fixture DB or the same seed".into(),
        ));
    }

    let mut logical = Sha256::new();
    logical.update(format!("{GENERATOR}|{seed}|{TENANT_ID}\n").as_bytes());
    for (index, employee) in EMPLOYEES.iter().enumerate() {
        let device = device_id(index);
        let fingerprint = hex(Sha256::digest(
            format!("{GENERATOR}|{seed}|device|{employee}").as_bytes(),
        )
        .as_ref());
        logical.update(format!("device|{device}|{employee}|{fingerprint}\n").as_bytes());
        sqlx::query(
            "INSERT INTO devices
             (id, tenant_id, user_id, certificate_fingerprint, device_label, status, created_at)
             VALUES ($1, $2, $3, $4, $5, 'pending', $6)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(device)
        .bind(TENANT_ID)
        .bind(employee)
        .bind(format!("synthetic-{fingerprint}"))
        .bind(format!("Synthetic Device {}", index + 1))
        .bind(seed_base_timestamp())
        .execute(&mut *tx)
        .await?;
    }

    let mut stage_counts = BTreeMap::new();
    for base in seed_leads() {
        *stage_counts.entry(base.stage.as_str()).or_insert(0) += 1;
        logical.update(
            format!(
                "lead|{}|{}|{}|{}\n",
                base.id,
                base.team_id,
                base.owner_id,
                base.stage.as_str()
            )
            .as_bytes(),
        );
    }
    for number in (BASE_LEADS + 1)..=TARGET_LEADS {
        let lead = fixture_lead(seed, number);
        *stage_counts.entry(lead.stage).or_insert(0) += 1;
        logical.update(
            format!(
                "lead|{}|{}|{}|{}|{}|{}\n",
                lead.id, lead.team_id, lead.owner_id, lead.stage, lead.source, lead.email
            )
            .as_bytes(),
        );
        sqlx::query(
            "INSERT INTO leads
             (id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(lead.id)
        .bind(TENANT_ID)
        .bind(lead.team_id)
        .bind(lead.owner_id)
        .bind(&lead.display_name)
        .bind(lead.programme)
        .bind(lead.source)
        .bind(lead.stage)
        .bind(lead.created_at)
        .execute(&mut *tx)
        .await?;

        let sealed = vault
            .seal_contact(TENANT_ID, lead.id, Some(&lead.phone), Some(&lead.email))
            .expect("fixed synthetic contact can be sealed");
        sqlx::query(
            "INSERT INTO student_pii
             (lead_id, tenant_id, encrypted_phone, phone_nonce, masked_phone,
              encrypted_email, email_nonce, masked_email, match_tokens, key_version, created_at, updated_at)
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
        .bind(serde_json::json!(sealed.match_tokens))
        .bind(sealed.key_version)
        .bind(lead.created_at)
        .execute(&mut *tx)
        .await?;
    }

    for number in 1..=TARGET_INTERACTIONS {
        let lead_number = ((number - 1) / 2) + 1;
        let (_, owner_id) = assignment(seed, lead_number);
        let channel = CHANNELS[(sample(seed, "channel", number) % CHANNELS.len() as u64) as usize];
        let inbound = number % 2 == 0;
        let direction = if inbound { "inbound" } else { "outbound" };
        let status = if inbound {
            "received"
        } else {
            "simulated_sent"
        };
        let id = Uuid::from_u128(INTERACTION_ID_BASE + u128::from(number));
        let timestamp =
            seed_base_timestamp() + Duration::days(2) + Duration::seconds(i64::from(number));
        logical.update(
            format!("interaction|{id}|{lead_number}|{owner_id}|{channel}|{direction}|{status}\n")
                .as_bytes(),
        );
        sqlx::query(
            "INSERT INTO interactions
             (id, tenant_id, lead_id, actor_id, channel, direction, status,
              is_simulated, redacted_summary, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, true, $8, $9)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(id)
        .bind(TENANT_ID)
        .bind(lead_id(lead_number))
        .bind(owner_id)
        .bind(channel)
        .bind(direction)
        .bind(status)
        .bind("Synthetic admissions contact; no personal identifiers or provider delivery.")
        .bind(timestamp)
        .execute(&mut *tx)
        .await?;
    }

    let mut normal_events = 0;
    let mut anomalous_events = 0;
    let mut prev_hash = "0".repeat(64);
    for number in 1..=TARGET_AUDIT_EVENTS {
        let event = fixture_event(seed, number, &prev_hash);
        if event.outcome == "deny" {
            anomalous_events += 1;
        } else {
            normal_events += 1;
        }
        logical.update(
            format!(
                "audit|{}|{}|{}|{}|{}\n",
                event.id, event.actor_id, event.device_id, prev_hash, event.event_hash
            )
            .as_bytes(),
        );
        sqlx::query(
            "INSERT INTO audit_events
             (id, tenant_id, actor_id, resource_type, resource_id, action, outcome,
              metadata, timestamp, prev_hash, event_hash)
             VALUES ($1, $2, $3, 'lead', $4, $5, $6, $7, $8, $9, $10)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(event.id)
        .bind(TENANT_ID)
        .bind(event.actor_id)
        .bind(event.lead_id)
        .bind(ACTION)
        .bind(event.outcome)
        .bind(event.metadata)
        .bind(event.timestamp)
        .bind(&prev_hash)
        .bind(&event.event_hash)
        .execute(&mut *tx)
        .await?;
        prev_hash = event.event_hash;
    }

    tx.commit().await?;
    Ok(ScaleManifest {
        generator: GENERATOR,
        seed,
        institution: "NOVA 2026 Synthetic Admissions",
        employees: EMPLOYEES.len(),
        devices: EMPLOYEES.len(),
        leads: TARGET_LEADS,
        interactions: TARGET_INTERACTIONS,
        audit_events: TARGET_AUDIT_EVENTS,
        normal_events,
        anomalous_events,
        stage_counts,
        final_event_hash: prev_hash,
        logical_sha256: hex(logical.finalize().as_ref()),
        ciphertext_deterministic: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_leads_are_stable_reserved_and_distributed() {
        let a = fixture_lead(2026, 13);
        let b = fixture_lead(2026, 13);
        assert_eq!(a.id, b.id);
        assert_eq!(a.stage, b.stage);
        assert!(a.email.ends_with("@example.org"));
        assert!(a.phone.starts_with("+91-00000-"));
        let stages: std::collections::BTreeSet<_> = (13..=TARGET_LEADS)
            .map(|n| fixture_lead(2026, n).stage)
            .collect();
        assert_eq!(stages.len(), 7);
    }

    #[test]
    fn simulated_activity_has_stable_device_and_hash_links() {
        let genesis = "0".repeat(64);
        let first = fixture_event(2026, 1, &genesis);
        let repeat = fixture_event(2026, 1, &genesis);
        let second = fixture_event(2026, 2, &first.event_hash);
        assert_eq!(first.event_hash, repeat.event_hash);
        assert_ne!(first.event_hash, second.event_hash);
        assert_eq!(first.event_hash.len(), 64);
        assert_eq!(
            first.metadata["device_id"].as_str().unwrap(),
            first.device_id.to_string()
        );
        assert!(first.timestamp > seed_base_timestamp() + Duration::days(2));
    }

    #[test]
    fn configurable_seed_changes_logical_activity() {
        let genesis = "0".repeat(64);
        assert_ne!(
            fixture_event(2026, 42, &genesis).event_hash,
            fixture_event(2027, 42, &genesis).event_hash
        );
    }
}
