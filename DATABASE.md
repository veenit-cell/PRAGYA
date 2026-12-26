# Data model
Use UUID primary keys, timestamps in UTC, foreign keys and tenant scope. Migrations are versioned.
| Table | Core fields |
|---|---|
| users | id, tenant_id, team_id, role, password_hash, active |
| devices | id, user_id, certificate_fingerprint, status, enrolled_at |
| sessions | id, user_id, device_id, expiry, revoked_at |
| leads | id, tenant_id, owner_id, display_name, programme, source, stage |
| student_pii | lead_id, encrypted_phone, encrypted_email, match_tokens, key_version |
| interactions | id, lead_id, channel, direction, status, redacted_summary, provider_ref |
| outbox | id, interaction_id, state, attempts, next_attempt |
| audit_events | id, actor_id, resource_id, action, timestamp, prev_hash, event_hash |
| risk_events | id, session_id, score, explanation, disposition |
| consent | lead_id, purpose, channel, status, captured_at |
| tasks | id, lead_id, owner_id, due_at, status |

RLS complements application authorization; application roles must not bypass RLS. Use separate migration owner. Seed fictional leads and reserved example domains; no real destinations or external delivery.
