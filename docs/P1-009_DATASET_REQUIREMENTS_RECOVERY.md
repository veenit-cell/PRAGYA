# P1-009 Dataset Requirements Traceability & Recovery Note

Date: 2026-12-27

## Provenance check for `AUDITOR_REVIEW_PROMPT.md`

- Checked workspace tree, shared `PRAGYA_AUDIT_V2/audit/` directory, preserved review worktrees, and full repository Git history (`git log --all -G "AUDITOR_REVIEW_PROMPT"`).
- Finding: `AUDITOR_REVIEW_PROMPT.md` was never committed to the Git repository or stored in `PRAGYA_AUDIT_V2/audit/`. No hidden or external prompt criteria are invented or inferred here.

## Authoritative dataset criteria recovered from approved project documents

All enforceable dataset, privacy, schema, and reproducibility requirements governing Phase 1 synthetic data live in existing approved repository and audit documents:

| Requirement domain | Authoritative source | Documented criteria mapped to Phase 1 artifacts |
|---|---|---|
| No real student data & reserved synthetic domains | `DATABASE.md:17`, `AGENTS.md`, Lead Condition 7 | Fictional names, `@example.org` / `@example.edu` (or `.invalid` in UI preview), non-routable `+91-00000-` numbers (`api/src/crm/seed.rs`, `api/src/crm/scale_seed.rs`). |
| Encrypted contact vault & masked staff fields | `DATABASE.md:8-17`, `REQUIREMENTS_TRACEABILITY.md` (`R-002`) | Raw contacts enter `student_pii` only through `VaultCrypto::seal_contact` (`XChaCha20-Poly1305` 24-byte nonces + tenant HMAC tokens); staff/log surfaces retain only masked identifiers and reject leakage (`scripts/test/phase1-scale-smoke.py`, `scripts/test/phase1-demo-smoke.py`). |
| PostgreSQL schema, RLS & least-privilege roles | `DATABASE.md:17`, `migrations/0001..0006` | `FORCE ROW LEVEL SECURITY` across 12 tenant tables; non-superuser roles (`pragya_crm`, `pragya_vault`, `pragya_audit`); `pragya_crm` denied `student_pii`; `pragya_audit` append-only on `audit_events`. |
| Reproducible synthetic scale fixture (`dc47cc7`) | `PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md` (`AD-17`), `TASK_QUEUE.md` (`P1-005`), `docs/SYNTHETIC_SCALE_DATA.md` | Deterministic `pragya-scale-v2` with explicit `PRAGYA_SYNTHETIC_SEED`, 1,000 leads, 1,000 sealed PII rows, 2,000 simulated interactions, 10,000 labeled simulated audit fixtures, identical logical digests across two fresh disposable PostgreSQL volumes. (`dc47cc7` component remains approved and unchanged.) |
| Separate isolated demo fixture (`P1-010`, `P1-011`) | `docs/DEMO_SEED.md`, `TASK_QUEUE.md` (`P1-010`, `P1-011`) | `--seed-demo` requires `PRAGYA_DATASET_PURPOSE=demo` and `pragya_demo`; rejects empty/foreign/tampered populated databases without mutation; regex scan detects literal `@example.org`/`@example.edu` and `+91-00000-xxxxx` strings. |
| AI provenance gate prerequisite (`P0-003` / `P0-018`) | `PRAGYA_AUDIT_V2/audit/DATASET_REVIEW.md`, `ARCHITECTURE_DECISIONS.md` Condition 7 | Records source, license, collection method, schema, version, checksum, synthetic classification, actor/time split rules before conditional Phase 6 ML development (`docs/ui/ML_DATASET_PROVENANCE_PLAN.md`; no ML dataset/model yet). |
