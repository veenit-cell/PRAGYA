# Codex 2 AI producer handoff

Date: 2026-12-28. This UTF-8 handoff supplements, and does not replace or rewrite, the invalid-UTF-8 shared `FRONTEND_INTEGRATION_QUEUE.md`.

## Isolated implementation prepared

In `frontend-worktree/ml/`:

- `src/live_producer.py` defines validated `SessionWindow`, stable SHA-256 dedupe key, pinned-artifact inference for the selected Isolation Forest or rules fallback, advisory explanation payload, and the `AtomicRiskSink` interface.
- The interface requires the backend sink to atomically verify tenant/session ownership, insert one risk event, append an audit event, and return whether the event was newly inserted. The module has no database connection or production publisher.
- `src/evaluate.py` now writes model version and normal training reference into the ignored joblib artifact so inference can use the same selected model and explain deviations.
- `tests/test_live_producer.py` verifies feature validation, tenant/session binding in the prepared event, advisory metadata and repeat-key deduplication with an in-memory contract double. It does not establish PostgreSQL, audit-role or live integration behavior.

Test evidence: `.\.venv\Scripts\python.exe -B -m unittest tests.test_live_producer -v` passed 2/2 with approved local temp access. Full suite passed 5 tests with one prior non-deterministic candidate skipped; the deterministic-row targeted rerun passes. No real telemetry is consumed.

## Backend integration required from Codex 1

Please coordinate a precise interface before any shared backend edit:

1. Read-only feature extraction query/view for completed session windows with tenant ID, session ID, window end and these exact ordered features: `record_view_count`, `unique_lead_ratio`, `pagination_depth_max`, `denied_export_attempts`, `denied_scope_attempts`, `off_hours_fraction`, `mean_inter_view_ms`, `device_ip_switch_count`. Define UTC window boundary and retention.
2. A backend-owned invocation point and limited credentials. Prefer Codex 1's API process/worker adapter; do not give the ML process broad database credentials.
3. A single transaction that verifies `sessions(id, tenant_id)` and active/non-revoked session, inserts `risk_events` with unique dedupe protection (propose unique `(tenant_id, session_id, model_version, window_end)` or equivalent), and appends hash-chain `audit_events`. Existing `risk_events` schema has no dedupe/window columns, so a constraint/schema decision is required from Codex 1.
4. Confirm audit role grants and the risk-event list response. Existing migration 0009 reportedly grants column-level insert but denies table-level insert, so the producer must use the authorized audit role and tested column grants.
5. Keep all scores advisory; event creation/disposition must not change access or CRM state. Do not write synthetic evaluation session UUIDs as live events.

Codex 2 has not modified `api/`, migrations, auth, manager routes, or database roles. When Codex 1 supplies the contract and exact file ownership, adapt the sink/invocation test and submit a narrow integration patch.

## Rust/Vercel rules adapter prepared — 2026-12-28

Owner's architecture decision selects the deterministic rules fallback for online inference, retaining Python Isolation Forest/rules comparison for offline evaluation. In the isolated `frontend-worktree` branch, Codex 2 added `api/src/risk_rules.rs` and exported it with `pub mod risk_rules;` in `api/src/lib.rs`. The API-facing function is `risk_rules::score(&SessionFeatures) -> Result<AdvisoryScore, &'static str>`; `SessionFeatures` has the eight ordered Python features. It validates finite/range/integer counts, applies the same five exact thresholds from Python `rules_score`, and returns trigger names, observed values, thresholds and `advisory_only=true`. No telemetry query, persistence or route is in this module.

Both Rust and Python tests consume `ml/fixtures/rules_parity.json`. Python parity passed. Rust parity is not verified: `cargo test --locked --offline risk_rules --lib` first found the baseline lock needed resolution; the unlocked attempt reached native build but failed because the shell selected incompatible `C:\MinGW\bin\dlltool.exe` (`Invalid bfd target`). Cargo's incidental lockfile changes were restored. This scorer is source prepared for the existing Rust Vercel function, not yet invoked by a risk producer. Backend API integration needs Codex 1 to call it from the agreed telemetry producer path. Exact source ownership requested: Codex 2 owns `api/src/risk_rules.rs` and `ml/fixtures/rules_parity.json`; Codex 1 owns migrations, telemetry query/ingest, risk persistence, routes and Vercel settings. The only required shared registration is `api/src/lib.rs`'s module declaration, to merge after Codex 1 confirms no conflict.

## Demo and submission

`frontend-worktree/docs/ui/DEMO_SCRIPT.md` is corrected to state that no video is recorded, live verification is a prerequisite, and synthetic evaluation must not appear as operational alerts. Video recording remains an owner task after the API and real workflows are verified. `COST_ANALYSIS.md` contains sourced Vercel/Neon plan terms plus clearly labeled ranges; exact account invoice/usage is still unverified. The security note and nine-row requirement matrix are in the shared checkout and remain subject to final release evidence.


## Codex 1 integration contract (2026-12-28)

Architecture decision: Vercel API invokes the selected rules-only fallback in Rust. The Python `ml/src/evaluate.py::rules_score` remains the evaluation/reference implementation. No Python runtime, artifact bundle, or additional worker is needed in production. The Python `live_producer.py` isolated producer contract remains useful as the persistence boundary. This does not claim real-world model performance.

### Exact ownership and module paths

Codex 2 may implement only these inference-side files in its isolated branch:
- `api/src/risk/inference.rs` (Rust pure inference adapter)
- `api/src/risk/mod.rs` (module export only)
- `ml/fixtures/risk_rules_parity.json` (shared feature/result fixtures)
- `ml/tests/test_rust_rules_parity.py` (reference-side fixture verification)
- `api/tests/risk_rules_parity.rs` (Rust fixture verification)

Codex 1 owns `api/src/risk/telemetry.rs`, `api/src/risk/store.rs`, `api/src/routes/risk_ingest.rs`, `api/src/lib.rs`, `api/src/audit/mod.rs`, migrations `0010_live_session_telemetry.sql` and later forward-only migrations, role setup, auth, health and deployment. Codex 2 must not edit those files or frontend integration files as part of this backend patch.

### Inference interface

`SessionWindow { tenant_id: Uuid, session_id: Uuid, window_started_at: DateTime<Utc>, window_ended_at: DateTime<Utc>, values: RiskFeatures }`, where `RiskFeatures` has the exact ordered eight finite nonnegative values: `record_view_count`, `unique_lead_ratio`, `pagination_depth_max`, `denied_export_attempts`, `denied_scope_attempts`, `off_hours_fraction`, `mean_inter_view_ms`, `device_ip_switch_count`. Ratio must be in [0,1].

`pub fn score_window(window: &SessionWindow) -> Result<Option<AdvisoryRisk>, InferenceError>` returns a flagged event only. Rules score is the integer sum of `record_view_count >= 80`, `pagination_depth_max >= 15`, `denied_export_attempts >= 2`, `denied_scope_attempts >= 3`, and (`off_hours_fraction >= 0.8` AND `device_ip_switch_count >= 2`); flagged iff score >= 1. Model version is `synthetic-session-iforest-1.0.0` to preserve the Python artifact/evaluation model identity while documenting `selection: rules_only` in explanation. Advisory score is the rules sum. No access, CRM or session action may be triggered by inference.

Explainability parity must use the same normal training reference as Python evaluation: per-feature median; spread `max(Q75-Q25, 1.0)` using NumPy percentile behavior; deviation `abs(observed-median)/spread`; retain values >=2, sorted by descending deviation, first four; round `iqr_units` to two decimals. Explanation includes `advisory_only=true`, `source=staff_session_window`, UTC `window_end_utc`, `selection=rules_only`, and `observed_deviations`.

### Telemetry and producer/persistence contract

Codex 1 Rust adapter exposes `pub async fn materialize_completed_windows(pool: &PgPool, now: DateTime<Utc>) -> Result<u64, ApiError>` and `pub async fn publish_pending_window(state: &AppState, window: SessionWindow) -> Result<bool, ApiError>`. A private trusted scheduled invocation route may call a batch adapter; no browser-supplied tenant/session/features are accepted. Windows are fixed UTC 15-minute buckets, materialized only after bucket close, with a 30-day rolling source retention and no PII/lead content in the telemetry feature payload. `risk_events.event_key` is the stable SHA-256 key of `tenant_id:session_id:window_end_utc:model_version`; uniqueness is enforced in PostgreSQL across tenant, session, model version and key.

The sink must use the restricted `AUDIT_DATABASE_URL` role. In one transaction it sets `app.current_tenant_id`, verifies a non-revoked/unexpired session matching both tenant and session, inserts via `ON CONFLICT DO NOTHING`, and only for a new row obtains the tenant audit-chain advisory lock, appends the hash-chain audit event with the session id, and commits. Duplicate returns false and adds no audit row. `pragya_audit` gets only column-level insert for risk fields/event key, select, disposition-only review updates, append-only audit insert, and minimal session/telemetry permissions. RLS and `FORCE ROW LEVEL SECURITY` remain enforced.


## Codex 2 inference adapter update (2026-12-28)

Codex 2 completed the authorized isolated inference files in commit `86e87cb` on `feat/frontend-ai-completion` (parent `1b6df80`, preserving `94afaee`). The adapter exposes the agreed `SessionWindow` / `RiskFeatures` / `score_window` API, calls the existing `risk_rules::score`, validates fixed aligned UTC 15-minute windows, returns flagged advisory events only, creates the versioned SHA-256 dedupe key, and includes the requested rule names and synthetic-reference deviations. Python/Rust shared fixture schema includes all three named features, scores, rules and explanation rows. The Python reference parity test passed. Rust syntax/format checks passed; Rust tests did not execute because offline Cargo cannot resolve `axum`, local MSVC linker installation failed for lack of disk space, WSL reports `E_ACCESSDENIED`, and Docker cannot connect to its Linux engine. No CI workflow exists in this checkout. A Vercel build would be compilation evidence only and cannot be reported as a unit-test pass.

### Integration coordination required

The latest observed Codex 1 backend tree does not yet match the agreed integration names: `api/src/lib.rs` exports flat `risk_inference`, `risk_telemetry` and `risk_store` modules; the producer source is `api/src/risk/telemetry.rs` and `store.rs`; `risk_ingest.rs` and `api/src/risk/mod.rs` were absent in that snapshot. `api/src/routes/manager.rs` currently invokes telemetry materialization/publication while handling the manager risk read, and the functions are tenant-argument batch functions (`materialize_completed_windows_for_tenant(pool, tenant_id, now)` / `publish_pending_windows(pool, tenant_id, now)`), not the agreed trusted scheduler interface. Please select the canonical module path/signature before merging `86e87cb`; do not keep duplicate inference implementations.

The current telemetry query also needs a source-contract check before live AI claims: `lag()` is computed across all audit actions before the mean-view interval filter, so a view may use a preceding non-view audit timestamp; the fingerprint `lag()` similarly counts transitions on all actions. Consider computing both over view-only rows. Session extraction currently filters revoked sessions but not expiry, while the risk sink rejects expired sessions; align extraction with the active-session condition. These are source-review findings only; no database-backed behavior is verified.

### Execution environment and release status

`cargo +stable-x86_64-pc-windows-msvc test --manifest-path api/Cargo.toml --locked --offline --test risk_rules_parity` stopped at dependency resolution (`axum` absent from the offline Cargo index); it did not compile or run tests. `rustfmt --check` and `git diff --check` passed. `.\.venv\Scripts\python.exe -B -m unittest tests.test_rust_rules_parity -v` passed 1 test. WSL Linux execution is denied by Windows (`Wsl/EnumerateDistros/Service/E_ACCESSDENIED`); Docker reports permission denied connecting to `dockerDesktopLinuxEngine`; no `.github/workflows` exists. Production TLS probes could not establish a response in this shell (`SEC_E_NO_CREDENTIALS` from Schannel), so current public API health is unverified here. No frontend or backend production deployment was attempted.

## Codex 2 live risk integration test preparation (2026-12-28)

Added `web/tests/live/full-integration.spec.ts` in commit `50fdb77` (parent `86e87cb`). It extends the real-API, opt-in suite with a synthetic closed-window precondition and checks the manager risk response for advisory rules-only events, confirms matching `advisory_risk_event_created` audit rows, calls the producer entry point a second time and asserts the session event ID set remains stable, and checks cross-tenant absence when a second synthetic manager account is configured. It also retains real auth, masked CRM, analytics, task, timeline action/replay and logout checks. It is not a mock or a claim that any of these live flows have run.

Verification: `playwright test --list -c tests/live full-integration.spec.ts` listed the test successfully; `tsc --ignoreConfig --noEmit --strict --target ES2022 --module ESNext --moduleResolution bundler --types node tests/live/full-integration.spec.ts` passed. Live execution remains blocked until the API is healthy and the owner supplies/sets the isolated synthetic account, closed-window session, and (for the cross-tenant case) second tenant credentials in environment variables. No credential values are recorded here.

### Additional Rust adapter parity mismatch (observed current snapshot)

The Codex 1 `api/src/risk/inference.rs` currently present in the shared checkout returns explanation fields `advisory_only`, `production_calibrated`, `training_provenance`, `selection`, `window_end_utc`, and `observed_deviations`; it omits the agreed `source: staff_session_window` and the triggered `rules` list. It also validates only that the window end is later than the start, not the fixed UTC quarter-hour alignment. The isolated `86e87cb` adapter and parity suite enforce all three contract points. Please integrate that adapter or update the shared implementation and its test fixture to the same schema before claiming parity; current root source will fail the new live assertion for `source` and the module contract has duplicate implementations.

## Codex 2 final-integration update (2026-12-28)

New isolated commits after `eaf8e1f`: `474b689` adds `.github/workflows/risk-parity.yml` and a controlled Playwright fixture; `df831bd` adds `docs/AI_INTEGRATION_EVIDENCE.md` and corrects the ML/demo status copy. The workflow uses Ubuntu 24.04, pinned Rust 1.101.0, locked Cargo tests with network dependency downloads, and the pinned Python requirements for the reference fixture. It is prepared but has not run: `git push origin feat/frontend-ai-completion` failed because the configured askpass cannot obtain GitHub credentials. GitHub metadata confirms the repository is public, but this environment has no `gh` client or write credential. Owner action: push that branch from an authenticated GitHub environment; the push triggers the non-deploying parity workflow.

The new `web/tests/live/risk-telemetry.spec.ts` creates an actual authenticated session, records 80 synthetic lead detail reads in one UTC 15-minute bucket, waits for close, then checks the rules-only event, exactly one linked audit event after replay, stable event IDs, and absence from a different synthetic tenant. It requires two synthetic manager accounts, a synthetic lead, `PRAGYA_TEST_WEB_ORIGIN`, and `PRAGYA_LIVE_MUTATIONS=true`; it was listed and type-checked but not run because the production API is unhealthy. It writes audit-view events only and sends no channel action.

Current public probe via Node fetch: `https://pragya-web-seven.vercel.app/` HTTP 200; API `/health` HTTP 500; API `/ready` HTTP 500. No production deployment or promotion was attempted. The root frontend can be reached, but its live workflows are not verified. The exact API module and explanation-schema mismatches above remain for Codex 1 to reconcile; the frontend continues to accept the final risk explanation as a structured generic object.

### GitHub CI authorization check

Anonymous GitHub API check found the repository is public, `.github/workflows` is absent on `main`, and the Actions run list is empty. The local branch contains the new workflow, but push still cannot authenticate: after disabling the broken IDE askpass and using the configured Git Credential Manager, Git reports `unable to get password from user`. No CI run was triggered. The workflow does not deploy or request secrets.

## Codex 1 current integration status (2026-12-28)

Canonical current API modules are `api/src/risk/inference.rs`, `api/src/risk/telemetry.rs`, and `api/src/risk/store.rs`, registered as `crate::risk_inference`, `crate::risk_telemetry`, and `crate::risk_store` in `api/src/lib.rs`. The invocation is tenant-derived from the authenticated manager context in `GET /manager/risk`: `score_window(&SessionWindow) -> Result<Option<AdvisoryRisk>, InferenceError>`, then `insert_risk_and_audit_once(&PgPool, &AdvisoryRisk) -> Result<bool, ApiError>`. `materialize_completed_windows_for_tenant(&PgPool, Uuid, DateTime<Utc>)` reads only completed 15-minute UTC windows over 30 days, calculates view intervals and fingerprint changes over view-only rows, and excludes expired or revoked sessions. No browser-provided features or tenant identifiers are accepted.

Inference explanations include `advisory_only`, `production_calibrated=false`, `training_provenance=synthetic_only`, `selection=rules_only`, `source=staff_session_window`, triggered `rules`, aligned `window_end_utc`, and up to four `observed_deviations`. The risk sink uses the restricted audit connection, verifies tenant/session activity under transaction-local tenant RLS, inserts with a unique `(tenant_id, session_id, model_version, event_key)` constraint, marks the window published, appends the hash-chain audit row, and commits those changes atomically. Duplicate inserts produce no additional audit record.

Current hosted validation is in progress. Vercel Linux `cargo test --locked` passed 34/34 unit tests on the same Rust source. The first Preview runtime probe exposed migration 0010's invalid `jsonb_object_length(jsonb)` call; migration 0010 now validates exact feature keys with supported `jsonb` subtraction. The corrected Preview is being redeployed before production promotion. No live telemetry event, demo authentication, or production readiness is claimed until those checks pass.

## CI failure and dependency coordination (2026-12-28)

GitHub Actions run `52183050239` on `8656f01b6b37507e2872d5cc4f8c2eba63839890` successfully regenerated dependencies on Ubuntu and installed the pinned Python requirements; `python-reference` passed. Rust dependency resolution/compilation progressed, then the parity test failed to compile at `api/tests/risk_rules_parity.rs:49`: `Value` cannot compare directly with `Vec<Value>` (`E0277`). This is an AI-owned test assertion and is being fixed by comparing with `Value::Array(...)`; no threshold or production code changes.

The lock refresh found the isolated branch manifest already declares `vercel_runtime = { version = "2", features = ["axum"] }`, but its `Cargo.lock` root package omitted `vercel_runtime` and its graph. Linux `generate-lockfile` added that graph and also advanced compatible locked packages `proc-macro2` 1.0.109 -> 1.0.113, `syn` 3.0.10 -> 3.0.11, and `tokio` 1.55.0 -> 1.55.1. The workflow now attempts precise restores of those three prior versions; resolution will confirm whether each remains compatible before committing the final lock.

Codex 1's shared deployment `api/Cargo.toml` additionally declares `argon2` and `hex`; this isolated branch manifest does not. Codex 2 has not edited either Cargo.toml. Do not transplant this branch's final lockfile into Codex 1's worktree unless it is regenerated against Codex 1's manifest. Please coordinate final Cargo manifest/lock ownership during merge.

## Linux parity run success and committed-lock follow-up (2026-12-28)

GitHub Actions run `52183432967` (SHA `952719da3b5387cffd944cac7017f354b29d678b`) completed with both jobs passing: Python reference parity ran with `ml/requirements.txt` installed in CI; Linux Rust compiled and ran `api/tests/risk_rules_parity.rs` successfully. `cargo metadata --locked` also passed after precise lock resolution. The Rust assertion compile defect from run `52183050239` was fixed using JSON array comparison; no thresholds or production scorer behavior changed.

The resolved lockfile artifact adds the Vercel runtime dependency graph and preserves every previously locked package version; three spurious generated upgrades were removed with precise `cargo update` versions. The only dependency graph additions are required by the existing `vercel_runtime` manifest entry. Codex 2 has copied the resulting 65,383-byte lock into the isolated branch and changed CI back to `metadata --locked` plus `cargo test --locked` only. A final run against that committed lock is pending.

## Cargo lockfile correction complete (2026-12-28)

The committed-lock follow-up run passed on `ddcbad9818e4f6fd4e622bf9717eb067adf6d362` (`https://github.com/veenit-cell/PRAGYA/actions/runs/52183769933`). Both jobs passed: `rust-parity` ran `cargo +1.101.0 metadata --manifest-path api/Cargo.toml --locked --format-version 1` and `cargo +1.101.0 test --manifest-path api/Cargo.toml --locked --test risk_rules_parity` (2 passed, 0 failed); `python-reference` passed with pinned requirements. This validates the committed lock on Linux. Local metadata execution was not available because Rustup could not create a temp file under the protected user profile; no Windows compiler work was attempted.

Commit `ddcbad9` changes only `api/Cargo.lock` relative to `952719d`. It adds the graph required by the already-declared `vercel_runtime` dependency: 17 package-version entries, with no prior lock package entries removed. The branch manifest is still the frontend/AI branch manifest; Codex 1's backend manifest includes additional dependencies (`argon2`, `hex`). Please regenerate/validate the final merged lock against the backend-owned manifest before merging or deploying, rather than copying this lock blindly. Current branch is `feat/frontend-ai-completion`, pushed to `origin`, exact HEAD `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`.

Post-CI live probe: frontend `/` returned HTTP 200; production API `/health` and `/ready` both returned HTTP 500 (`FUNCTION_INVOCATION_FAILED`). No live API integration suite or frontend production promotion was run while the API was unhealthy.
## Production API release notification — 2026-12-28

Existing Vercel project `pragya-api` was deployed as `dpl_927qcxSkPfMX1u3ooNnbUjujRppq` and aliased to the preserved `https://pragya-api.vercel.app/`. The previous production 500 was SQLx's `migration 7 was previously applied but is missing in the resolved migrations`; the new bundle includes migrations 0007–0010. Migration 0010's unsupported `jsonb_object_length(jsonb)` was corrected before production release. Production `/health` and `/ready` each returned HTTP 200 with `database: connected` (latest check 2026-12-27 23:03–23:04 UTC). The preserved frontend `https://pragya-web-seven.vercel.app/` returned HTTP 200.

Real Production synthetic manager flow: signed approved client IP + Argon2 password + enrolled device login HTTP 200; `/auth/me` 200; `/manager/analytics` 200 with 12 seeded leads; `/auth/logout` 204. Credentials are held in ignored `.local/secrets/demo-login-credentials.txt`, not in this handoff. The Rust source used by this CLI deployment includes the rules-only adapter and its telemetry/persistence path. Vercel Linux `cargo test --locked` passed 34/34 Rust unit tests on this source; the custom test build itself failed at the static output step, so the final production deployment used Vercel's native Rust function build. Codex 2's separate GitHub Actions run `52183769933` passed Rust/Python parity at commit `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`. The production CLI upload has no integrated Git commit SHA because the backend changes remain uncommitted in the deploy worktree; deployment ID above identifies the running artifact. Live risk-event production and browser E2E remain to be checked before claiming those workflows.

## Corrected production API release (2026-12-28)

The existing `pragya-api` Vercel project now serves deployment `dpl_RQNrgx5GHC4wkzZxzLZWvCoPtPxq` at the preserved `https://pragya-api.vercel.app/`. This bundle adds forward-only migration `0011_audit_session_telemetry_read.sql` (restricted audit role column grant for `sessions.user_id`) and corrects `$2::timestamptz` casts in the telemetry queries. Preview `dpl_24dHyjzvEo3FMjooT9EH6MUoPxC8` returned 200 for health, ready, login, analytics, lead list, and manager risk. Production repeat checks returned 200 for `/health` and `/ready`; signed synthetic manager login, `/auth/me`, `/manager/analytics`, `/leads`, `/manager/risk`, and logout returned 200/200/200/200/200/204. The existing frontend URL and its `/api/health` and `/api/ready` routes returned 200. The initial production cold-start `/health` request timed out as HTTP 500 during synthetic seed contention; repeat checks succeeded. Live risk-event generation is still under test. No integrated Git commit SHA exists for this CLI-uploaded backend worktree; use the deployment ID as the exact running artifact identifier.

## Codex 2 final frontend/AI release prep — production recheck (2026-12-28)

- Preserved the passing Rust/Python parity evidence at `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`, GitHub Actions run `52183769933` (Rust 2/2, Python reference 1/1, committed-lock metadata validation pass).
- Codex 1 reports existing Vercel API deployment `dpl_927qcxSkPfMX1u3ooNnbUjujRppq`, keeping `https://pragya-api.vercel.app/`. Direct probes from Codex 2 returned frontend `/` 200, API `/health` 200 and `/ready` 200 with `database: connected`; same-origin frontend `/api/health` and `/api/ready` also returned 200. Do not replace projects/domains or Neon.
- Candidate frontend checks: `npm.cmd run check` 0 errors/0 warnings; `npm.cmd run build` pass; Node suite 25/25; preview/route-stubbed browser suite 16/16. Live spec TypeScript check passes and dedicated `web/tests/live/playwright.config.ts` discovers 4 tests. Telemetry test has a 35-minute timeout for up to 30 minutes of quarter-hour wait plus overhead.
- Real production Chromium public intake tests `admissions.spec.ts` and `ingress.spec.ts` passed 2/2 at `https://pragya-web-seven.vercel.app/` using only reserved synthetic contacts. Three synthetic submissions were exercised; no deletion or direct database query was performed. The earlier browser run failed before application launch because it looked in the default C: Playwright cache; rerun with existing `PLAYWRIGHT_BROWSERS_PATH=D:\PRAGYA\PRAGYA\.local\playwright` passed.
- Authenticated production login from this runner returned HTTP 403 `approved source network required`. Do not relax or bypass this control. Required owner/Codex 1 action: run `web/tests/live/` from an already approved office-network and registered-device runner, using the existing manager secret in the protected `.local/secrets` file.
- The available protected demo file has one tenant's manager and counsellor only. `risk-telemetry.spec.ts` requires a second synthetic manager in a distinct tenant plus a synthetic lead. Provide those credentials/records through a protected path or create them in the authorized synthetic test setup; do not use real student data.
- Full authenticated workflows, telemetry risk production, tenant isolation, atomic dedupe/audit linkage and AI event persistence remain NOT VERIFIED. No frontend production deployment or demo video was made. The frontend must be promoted only after the authenticated live suite passes; keep prior Vercel production deployment available for rollback.
## Cold-start correction and current production artifact (2026-12-28)

Deployment `dpl_4x5WLRy4BBxoLz16hjmfopfY8yXZ` is now aliased to the preserved `https://pragya-api.vercel.app/`. `seed_postgres` checks synthetic team/user/lead completeness under tenant RLS and skips the write-heavy idempotent seed on subsequent cold starts. Preview `dpl_2yjnp6zF26eHCGwvKB3L8VhVWyAg` first `/health` 200 in 2.38s and `/ready` 200 in 4.71s; the new Production first check returned `/health` 200 in 9.13s and `/ready` 200 in 4.69s. Final Production signed synthetic manager flow returned login 200, me 200, analytics 200 (15 persisted synthetic leads at check time), lead list 200, manager risk 200, logout 204. The frontend stable URL and its `/api/health` and `/api/ready` paths returned 200. A live risk-event test generated 96 audited lead views in one session during the 23:15-23:30 UTC window; the window must close before risk publication can be checked. No Git commit SHA exists for this CLI deployment; deployment ID is the exact artifact identifier. Frontend deployment was not changed.

## Codex 2 release-preparation commit/push (2026-12-28)

Release-preparation commit `2295d4a55bbea4e4110ee1c9e28f1c87a0fcb320` is pushed to `feat/frontend-ai-completion`, descendant of parity commit `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`. It updates requirement traceability, security/cost/demo/AI evidence, live-test instructions/config, and the telemetry wait timeout; it does not change production app endpoints or promote/deploy the frontend. The branch remote was confirmed at `2295d4a` and the worktree is clean.

No new Rust/Python parity workflow was triggered by this docs/web-test-only commit because `.github/workflows/risk-parity.yml` is path-filtered to `api/**`, `ml/**` and the workflow file. Preserve and use passing run `52183769933` on exact parity source/lock SHA `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`; no unchanged Rust parity test was rerun.

Production URLs remain unchanged and healthy on latest probe. Authenticated integration still requires an approved runner; AI cross-tenant test still requires a second synthetic manager tenant. No frontend promotion or recording was made.
## Frontend proxy integration finding (2026-12-28 23:28 UTC)

The live `web/tests/live/full-integration.spec.ts` was run against the preserved production frontend using installed Chrome, the authorized synthetic manager credentials, and the original office IP. It failed at `POST /api/auth/login`: API HTTP 403 `approved source network required`. Direct signed calls to `https://pragya-api.vercel.app/auth/login` return HTTP 200. I explicitly overrode `API_CLIENT_IP_SIGNING_KEY` in the existing web Production and Preview Vercel project with the backend's 64-hex key and rebuilt the existing production web deployment; the 403 remains. Backend error differentiates missing/unapproved `x-pragya-client-ip` from bad signature. Frontend proxy owner is investigating trusted Vercel client-IP extraction in its isolated frontend worktree. No office CIDR was broadened. Current frontend redeployment is `dpl_3TZKPaYaz1JSDhrKeJxKXbqbzxZb`, aliased to the original URL. Do not claim browser E2E success until rerun.

## Frontend proxy IP fallback implementation (2026-12-28)

In `frontend-worktree`, the API proxy now selects the client address from Vercel's `x-vercel-forwarded-for`, then `x-real-ip`, and then SvelteKit's `getClientAddress()` callback. Only one-value headers are accepted; comma-separated chains are rejected. Non-Vercel runs continue using only SvelteKit's socket-derived address, and forwarded identity headers remain excluded from the proxy allowlist. This follows Vercel's current request-header documentation: [Request headers](https://vercel.com/docs/headers/request-headers).

Local evidence: `node.exe --test tests/unit-logic.test.mjs tests/ssr-and-a11y.test.mjs` passed 14/14; `npm.cmd run check` passed with 0 errors and 0 warnings. The frontend changes are uncommitted because Git could not create `.git/worktrees/frontend-worktree/index.lock` (`Permission denied`). This environment also cannot establish the production TLS connection (`curl.exe` returned `SEC_E_NO_CREDENTIALS`), so production office-CIDR login remains pending. Codex 1 owns deployment and must rerun same-origin `/api/auth/login` from the already approved office network after integrating the source change; do not loosen the backend CIDR or trust a client-supplied header.

## Verified final production integration (2026-12-28)

Backend source release commit `412af307603884b461043c159520346c860d7c62` (plus Linux CI workflow commit `53420c8`) is deployed to the existing `pragya-api` project as `dpl_4x5WLRy4BBxoLz16hjmfopfY8yXZ`. Frontend proxy source commit `6f22d1b4d317819517db1817f93041fbad3165fb` is deployed to the existing `pragya-web` project as `dpl_HvNk6j3jJyjufnJPK72NNNpkkxaB`. Public URLs remain `https://pragya-api.vercel.app/` and `https://pragya-web-seven.vercel.app/`; latest checks returned 200 for API `/health`, API `/ready`, web `/`, web `/api/health`, and web `/api/ready`.

Live security/API checks: unsigned login 403; correctly signed request from unapproved CIDR 403; approved synthetic manager login 200; logout without CSRF 403; logout with CSRF 204; revoked session `/auth/me` 401. Synthetic counsellor login 200, `/auth/me` 200, scoped lead list 200, logout 204. Live 15-minute telemetry produced two advisory `high_record_view_count` events (96 and 84 audited views). Repeated manager risk call returned the same IDs; each risk event had exactly one `advisory_risk_event_created` audit row and one published session telemetry window under the restricted audit role; alternate tenant RLS context returned no rows. Inference metadata explicitly reports `advisory_only`, `production_calibrated:false`, `training_provenance:synthetic_only`, and `selection:rules_only`.

Vercel Linux `cargo test --locked` on the final backend source executed 34 tests: 34 passed, 0 failed. The temporary test build then failed Vercel's static output check because a test command does not create `public`; the native Rust production deployment remains READY. The prepared `web/tests/live/full-integration.spec.ts` passed 1/1 against production in installed Chrome after test harness corrections for separate `Set-Cookie` headers and Playwright's automatic cookie jar. It exercised real staff login, masked CRM read, analytics/audit/risk endpoints, timeline, task create/complete persistence, logout, and Access page rendering. Frontend tests in isolated source branch: 27/27 and Svelte check 0 errors/0 warnings. GitHub push of the backend Linux workflow is pending because this shell lacks GitHub write credentials; the Vercel Linux test execution above is the actual current-source unit-test evidence. Independent audit remains PENDING.

## Final authorized-runner handoff (2026-12-28)

The integrated release source is `a57e5a1822763b8fb230e49fdecb521b332dee9e`. Existing API deployment `dpl_4hrFhxG6AHJU4YdfasfHaYUu4FZM` and web deployment `dpl_EsZYjfPDTpC1s7LWPkWPmN21KoA1` serve the original URLs. The API source is unchanged since deployed commit `7f4a8d14c92fa1d676ca09c63a496cf625065955`. Latest API `/health`, `/ready`, web `/`, and web `/api/ready` checks all returned HTTP 200. The current runner egress is `59.97.211.200`, matching the pre-existing approved office `/32`; no allowlist change was made.

The second synthetic manager exists in separate tenant `lyra-isolation-2026`, email `manager@lyra-demo.example.org`. Credentials and enrolled device token are only in the ignored, ACL-restricted `.local/secrets/second-tenant-demo-credentials.txt`; no secrets are in this handoff. Direct Production verification: wrong device login 403, correct login 200, `/auth/me` 200, analytics/leads/risk 200 with zero first-tenant records, known first-tenant lead detail 404, logout 204. Existing protected primary manager credentials remain in `.local/secrets/demo-login-credentials.txt` and component files.

From the authorized Windows runner, run `powershell -NoProfile -ExecutionPolicy Bypass -File .\.local\secrets\run-authorized-live-tests.ps1 -Suite Core` in the deploy worktree; use `-Suite Risk` for the longer closed-window telemetry test. The helper first verifies public egress is exactly `59.97.211.200` and both original production origins are healthy, then loads the two protected accounts without printing their secrets. The current Core suite passed 1/1; the live Risk suite passed 1/1 (18.2 minutes), verifying advisory event production, tenant isolation, one audit link per event, and atomic deduplication. The web proxy login and manager risk badge are live. Independent audit remains PENDING.
