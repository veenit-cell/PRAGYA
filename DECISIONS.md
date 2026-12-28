<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Decision Log

## 2026-12-28 — Codex 2 frontend and advisory ML execution

- The owner's latest instruction authorizes implementation of remaining phases and defers independent auditing. Existing historical gate text remains as history; no audit approval or production readiness is claimed.
- Keep Codex 1's uncommitted frontend auth shape in an isolated frontend worktree and hand API requests through `FRONTEND_INTEGRATION_QUEUE.md`. Codex 1 owns backend and security files.
- Vercel's platform-set `x-vercel-forwarded-for` supplies the signed client IP in Vercel functions; SvelteKit's socket address supplies it in local Node runs. Browser-submitted forwarding headers are never signed. Both deployments require the same HMAC key.
- A manager lead list is capped at 50. Label stage counts as a loaded-page funnel when `total_in_scope` exceeds the loaded rows; request a server aggregate endpoint for complete counts.
- The optional AI scope is staff-session anomaly detection only. The original `AI_ENGINE.md` expressly excludes student scoring. Train on generated, contact-free synthetic sessions; select model or rules on validation only; record held-out metrics without live alert claims.
- After development with seed 2026, freeze a fresh seed 20261228 for final held-out reporting. Its validation false-positive guard selects the rules fallback. Artifacts remain ignored and can be regenerated from source and seed.
- Deploy the frontend revision to a protected Vercel preview first. Keep `pragya-web-seven.vercel.app` on its current production deployment while the deployed API fails startup because its migration set lacks database-applied migration 7. Production promotion requires a source-matched backend deployment and live route/browser verification.
- Codex 1's current OpenAPI source adds `/auth/me`, `/counsellors`, and `/manager/analytics`. Restore the browser's role from `/auth/me` after navigation, use the active scoped directory for allocation, and use tenant-wide server stage counts for the manager funnel. Preserve a labeled loaded-page fallback when those endpoints fail. Do not treat these source routes as runtime-verified until the API deployment starts successfully.

## 2026-12-26 — Phase 1: Project Structure & Toolchain Audit
- **Disk & Drive Placement**: Host check showed `C:\` has only **1.38 GB** free while `D:\` has **113.27 GB** free. All project files live in `D:\PRAGYA\PRAGYA`, `.env.example` and `docker-compose.yml` store local Postgres and Caddy state under `./.local/` on `D:\`, `web/.npmrc` pins npm cache to `D:/PRAGYA/PRAGYA/.local/npm-cache`, and `scripts/use-d-drive.ps1` configures session paths (`CARGO_HOME`, `RUSTUP_HOME`, `PIP_CACHE_DIR`, `PLAYWRIGHT_BROWSERS_PATH`, `TEMP`, `TMP`) on `D:\` without altering global Windows settings.
- **No Unapproved Global Installs**: Toolchain inspection found `python` 3.15.2, `node` v24.22.2, `npm` 11.19.1, and `git` 2.53.0, while `cargo`/`rustc`, `docker`, `psql` (PostgreSQL), and `caddy` are not installed. Per `PROMPTS.md` ("Do not install global tools without approval"), no global installers were executed; missing tools are recorded as blockers in `TASKS.md`.
- **PostgreSQL Schema & Role Isolation**: Implemented four versioned migrations (`migrations/0001`–`0004`) matching `DATABASE.md`, separating `pragya_migrator`, `pragya_crm`, `pragya_vault`, and `pragya_audit` (`NOSUPERUSER NOBYPASSRLS`) with `FORCE ROW LEVEL SECURITY` on all tenant-scoped tables. `pragya_crm` has `student_pii` revoked; `pragya_audit` has `UPDATE`/`DELETE`/`TRUNCATE` revoked on `audit_events`.
- **SvelteKit 3 Configuration**: Adopted SvelteKit 3 (`@sveltejs/kit` `3.7.0`, `svelte` `5.63.0`, `vite` `8.4.6`, `@sveltejs/adapter-node` `6.0.7`), which configures the adapter directly inside `web/vite.config.ts` instead of `svelte.config.js`.
- **API Health Endpoint Behaviour**: `GET /health` in `api/src/routes/health.rs` reports `database: "not_configured"` with HTTP 200 when `DATABASE_URL` is omitted (allowing standalone skeleton verification) and returns HTTP 200 (`connected`) or HTTP 503 (`unavailable`) when `DATABASE_URL` is configured.
- **Dependency Pinning Status**: Direct versions are specified in `api/Cargo.toml`, `web/package.json`, and `ml/requirements.txt`/`ml/pyproject.toml`; lockfiles (`Cargo.lock`, `package-lock.json`) and full license audits remain pending until `cargo` and `npm install` run in an approved local environment.

## 2026-12-26 — Phase 2: Lead Capture, Deterministic Seed, Allocation & Pipeline
- **Early Vault Sealing**: Added `chacha20poly1305`, `hmac`, `sha2`, `rand`, and `base64` in `api/src/vault/mod.rs` so `POST /intake` and `pragya-api --seed` never store plaintext contacts in `student_pii` or return raw contacts in API responses, even before Phase 3 auth/mTLS.
- **Role Scoping & Anti-Bulk-Export**: `GET /leads` enforces `MAX_PAGE_LIMIT = 50` (rejecting `limit > 50` with `400 Bad Request`) and scopes rows by `Role::Counsellor` (`owner_id`), `Role::TeamLead` (`team_id`), and `Role::Manager` (`tenant_id`), matching `DATABASE.md` and `TESTING.md`.
- **Temporary Dev Actor Context (Fail-Closed)**: Until Phase 3 session + mTLS device middleware is implemented, `ActorContext` extraction in `api/src/policy/mod.rs` denies by default (`401 Unauthorized`) unless `PRAGYA_DEV_CONTEXT=true` is explicitly set for local/test runs.
- **Pipeline State Machine**: `api/src/crm/pipeline.rs` validates forward stage transitions (`new` -> `contacted` -> `qualified` -> `counselling_scheduled` -> `application_started` -> `enrolled` / `closed_lost`) and restricts reopening `closed_lost` leads to `TeamLead` or `Manager`.
- **Deterministic Synthetic Seed**: `api/src/crm/seed.rs` seeds 1 synthetic tenant, 2 teams, 6 staff users, and 12 fictional leads using reserved `@example.edu` / `@example.org` domains and non-routable `+91-00000-00101`..`00112` phone numbers.
- **Antigravity + Codex Collaboration**: Added `COLLABORATION.md` and `REVIEWS.md` defining non-overlapping ownership (`api/` + `migrations/` + `infra/` for Antigravity; `web/` + `ml/` + Playwright E2E for Codex), append-only review logging, and branch/commit conventions to honor `AGENTS.md` single-writer rules.

## 2026-12-26 — User-directed backend ownership and phase gates

- **Supersedes the preceding ownership assignment**: The user subsequently assigned Codex the core backend. Codex owns backend review and incremental implementation; Antigravity's proposed lane is frontend/browser work and later ML. `COLLABORATION.md` records exact boundaries and the pending active-file handoff. No claim is made that Antigravity has acknowledged it yet.
- **One phase at a time**: Preserve the seven phases in `PROMPTS.md`. Retain existing Phase 2 source, verify Phase 1 first, then cross-check Phase 2; do not advance to Phase 3 on blocked or unexecuted checks.
- **Preserve existing work**: No application rewrites were made during Codex's baseline review. Backend corrections must be targeted, tested, and peer-reviewed after ownership is released. Shared documentation is updated sequentially and prior review entries remain intact.
- **Evidence before completion**: Record PASS, FAIL, BLOCKED and NOT RUN accurately in `REVIEWS.md`. Global installs still require approval under `PROMPTS.md`; no changes to host security settings. Use `npm.cmd` in the current PowerShell environment. The regular check cadence is before/after phase changes; no background schedule has been configured.
- **Frontend TypeScript 6.0.3 & SvelteKit 3 Alignment**: Pinned `typescript` to `6.0.3` in `web/package.json` (within `@sveltejs/kit` peer range `^6.0.0 || ^7.1.0`) because TypeScript 7 (`tsgo`) uses Windows named pipes blocked in sandboxed runs, updated `web/tsconfig.json` to extend `$app/tsconfig`, and verified `npm.cmd run check` and `npm.cmd run build` pass with 0 errors.

## 2026-12-26 — Whole UI Design & Implementation (Antigravity `web/` lane)
- **Full Admissions Workspace UI (`web/`)**: Built desktop-first, accessible SvelteKit 3 + Svelte 5 UI across `/` (Counsellor workspace), `/team-lead` (Team Queue & Allocation), `/manager` (Aggregate Funnel, Device Approvals status, Audit Ledger, Advisory Risk Alerts), `/intake` (Restricted Public Intake), and `/access` (Staff Sign-In, `/api/health`, and in-session usability metrics).
- **Privacy & Simulation Safeguards**: UI displays only masked contact identifiers (`masked_phone`, `masked_email`), bounds list pagination to `<= 50` (no bulk export control), forbids `localStorage`/`sessionStorage` contact persistence, explicitly badges `Simulated` vs `Local Sandbox` / `Native Local` / `Manual Form` channels, and isolates offline visual preview behind an explicit `"UI Preview"` toggle rather than fabricating live API/analytics results.
- **API Proxy Boundary**: Added `web/src/routes/api/[...path]/+server.ts` to proxy `/api/*` requests server-side to `API_INTERNAL_URL` while forwarding cookies/CSRF/idempotency headers.

## Phase 1 master build adoption

- Keep the existing `api/`, `migrations/` and `web/` directories. Use `contracts/` for the versioned interface and masked fixtures. Follow the master plan's phase order while retaining the older notes as history.
- Run SQLx migrations as a separate Compose job. Give the API runtime its CRM and vault connections. Keep the migration credential inside the migration job and keep PostgreSQL private. The existing development bootstrap role remains privileged and must stay out of the API runtime.
- Preserve `/health` for existing clients and use `/ready` to require a configured database and core tables. Record the live test gate separately from the static contract check.
- Mark routes by implementation readiness in OpenAPI. Antigravity can use the shared masked fixture for preview and will review the contract before integration. The proposed staff cookie and future operation shapes are subject to their phase handoffs.

## Phase 2 seed and atomic intake
- Keep the fixture writer separate from runtime. The explicit seed command uses `SEED_DATABASE_URL` and persistent vault keys.
- Keep PostgreSQL lead, consent and contact writes atomic through a vault-owned function with explicit tenant checks. CRM retains direct denial on the contact table. Verify rollback on a disposable database without exposing actor headers in the running Phase 1 demo.


## 2026-12-28 — Timeline wire compatibility

- Normalize the current backend timeline/action entry shape (`simulated`, `summary`) at the API client boundary to the existing UI interaction shape (`is_simulated`, `redacted_summary`). Also accept the published OpenAPI shape so either server revision renders correctly. The backend contract mismatch is recorded in the shared frontend integration queue for Codex 1 to reconcile.
- Show queued channel actions as simulated events with no external delivery. Keep server consent enforcement authoritative because live lead detail does not expose per-channel consent to the browser.

## 2026-12-27 ? Phase 2 possible duplicate review

- **Flag only the incoming lead:** A match on existing tenant-scoped sealed phone or email tokens marks the new lead for human review. Keep both leads; no automatic merge, deletion or contact disclosure. Public intake response shape stays masked.
- **Tenant and role boundary:** The vault-owned matching function requires the current transaction tenant and has a fixed search path. CRM has execute permission but no direct vault table read. Only a same-tenant manager sees and clears the flag through the staff API. The existing development actor header mechanism is used only in isolated local tests until Phase 3.
- **Deterministic concurrent decision:** Serialize same-tenant intake transactions with a transaction-scoped PostgreSQL advisory lock, so two simultaneous matching submissions do not both appear as first contacts. This does not add a uniqueness constraint because intake must preserve each submission.


## 2026-12-27 ? Phase 2 follow-up task preparation and audit pause

- Use the existing tenant-scoped tasks table. Authorized staff create a future-dated task on an accessible, assigned lead; the task belongs to the current lead owner. Completion uses the current lead scope, is repeatable after success, and rejects cancelled tasks.
- Reassignment transfers open task ownership inside the lead update transaction. Completed tasks retain historical ownership. The staff routes remain denied by default outside explicit local development actor mode.
- The independent Phase 0 audit at `D:/PRAGYA/PRAGYA/PRAGYA_AUDIT_V2/audit/` is BLOCKED. The follow-up slice was prepared before its queue was brought to this session; no further phase advancement or approval is claimed. Audit remediation is tracked in `BUILDER_RESPONSES.md`.

## 2026-12-27 — Phase 1 synthetic foundation fixture

- Keep the approved stack and OpenAPI revision unchanged. Add an explicit synthetic-only `--seed-scale` command to the existing Rust backend rather than a second runtime or a new dependency.
- Use the existing tenant as the synthetic institution and existing six employee identities. New device rows remain pending and cannot authorize real staff access. Communications and audit-activity rows are labeled simulated fixtures.
- Derive logical choices from an explicit numeric seed using SHA-256 with domain separation; keep identifiers and logical digests stable. Preserve randomized vault encryption nonces, so ciphertext bytes are intentionally excluded from reproducibility claims.
- Pin shell scripts to LF via `.gitattributes` because a Windows CRLF checkout broke the PostgreSQL init-role script in a fresh Linux container. Verify against two fresh disposable volumes before seeking auditor acceptance.

## 2026-12-27 — Demo seed isolation

- Use a separate `pragya_demo` database and disposable project-scoped volume for the small, repeatable demo fixture. Gate its CLI command with `PRAGYA_DATASET_PURPOSE=demo`; reject development and scale seed commands in that database.
- Preserve the existing small development seed, previously verified stress generator, PostgreSQL schema and agreed OpenAPI contract. Demo isolation is a CLI/database boundary and adds no dependency or public API surface.

## 2026-12-27 — Strict demo-fixture verification & regex remediation (P1-010, P1-011)

- Replace count-only demo inspection with `validate_demo_snapshot` / `verify_demo_database_before_seed` in `api/src/crm/seed.rs`. `--seed-demo` now permits only an empty database or an exact match across tenant, teams, users, 12 leads, sealed `student_pii` (including masked and decrypted synthetic contact verification), consent, tasks, and zero runtime/audit rows. Any tampered or foreign populated DB aborts before writes.
- Fix double-escaped raw regex in `scripts/test/phase1-demo-smoke.py` and keep the `dc47cc7` 1,000/10,000 scale dataset untouched per audit gate.

## 2026-12-28 — Final release guardrails and evidence decisions

- Preserve production frontend `https://pragya-web-seven.vercel.app/` and API `https://pragya-api.vercel.app/`; deploy only to their existing Vercel projects. Keep the existing Neon database and production environment values unchanged unless a verified correction is required. Keep prior production deployments available for rollback. Do not promote while `/health` or `/ready` is non-200 or live integration checks are incomplete.
- Keep the Rust/Python parity result attached to exact commit `ddcbad9818e4f6fd4e622bf9717eb067adf6d362` and CI run `52183769933`. The evidence establishes rules parity and locked Linux dependency resolution only; it is not backend runtime, security or production model validation.
- Live integration fixtures use only explicitly authorized synthetic tenants and reserved example contact values. Tests may append synthetic leads, tasks, views and risk events in the configured Neon database; they do not delete existing data. Do not run while production health is failing or without confirmed synthetic credentials.
- Cost sheet uses a dated public-price lower-bound estimate because the existing account plans/invoices are unavailable. It does not authorize an upgrade or represent actual project spend.
## 2026-12-28 — Final production verification decisions

- Keep the existing Vercel projects, original public URLs and Neon database. Codex 2 did not create a Vercel project, change domains, or deploy a follow-up revision.
- Production action requests remain consent-gated. A 403 for a synthetic lead with no walk_in consent is correct; only the separate synthetic intake with explicit walk_in consent was used for the 202 simulated action/replay test.
- Treat wire fields is_simulated and redacted_summary as the backend contract. The frontend client normalizes these to the UI's simulated/summary names; do not alter backend consent validation to satisfy the UI.
- Do not call synthetic-only rules output calibrated production AI. Live telemetry-to-advisory-event, audit linkage, dedupe and tenant isolation passed the production test; independent security audit remains PENDING.
- The integrated production frontend is revision 7f4a8d1 per Codex 1's handoff. Frontend commit 3153a94 improves live/pending/preview risk status and passes local checks, but remains unpromoted because the current Vercel CLI session is expired. Keep the working release and its rollback available until authorized deployment access is restored.
- The 3:12 silent WebM is a private recording artifact; owner must review its contents before submission or publication.
## 2026-12-28 — Current integrated release supersedes earlier frontend blocker

- Current deployed application source is a57e5a1822763b8fb230e49fdecb521b332dee9e, including the risk status badge change. Release branch tip ebda26d adds docs only after application source. Codex 1 reports the original Vercel projects/deployments; Codex 2 directly rechecked the preserved URLs and health/readiness.
- The local Vercel CLI login expiry does not block current release verification; Codex 1 deployed the verified source using the approved Vercel context. Do not create or relink projects.
- Use the owner-review demo artifact PRAGYA-production-demo-verified-3min.webm (2:59.92, silent) as the final recording; the earlier 3:12 raw capture is not the selected submission artifact.
- Keep independent audit PENDING and retain stated limits on exhaustive security evidence and production model calibration.
## 2026-12-28 — Browser entry and preview design decision

- Route guests to a dedicated `/login` after the existing `/auth/me` check. Protected pages render only a neutral access-check state until a valid server session is confirmed. Public intake and system access remain reachable without a staff session.
- Keep password, enrolled-device token, signed client IP, HttpOnly session cookie and CSRF behavior on existing APIs. No browser self-enrollment or synthetic credentials are added. Administrator enrollment instructions are explicit while Codex 1 confirms the supported provisioning process.
- Treat a route-level 403 as a permission denial, preserving a valid staff session; continue to treat revoked device or network denial as access loss. Preview fixtures stay explicit, in memory and visibly labeled.
- New visuals use neutral surfaces, restrained blue accents, accessible focus styles, compact navigation icons, a server-derived funnel and formatted explanation values. No analytics or AI values are synthesized for live mode.
- Production stays at the accepted release until a preview is tested and the owner approves promotion.

## 2026-12-28 — Canonical CRM routes and consent decision

- Use separate URLs and scoped components for each module. Retire the legacy combined `/manager`, `/team-lead` and `/access` views through redirects. Keep `/intake` public and all other CRM modules behind the real `/auth/me` session check.
- Remove the runtime UI Preview setter and switch. Historical fixtures remain under tests and unreachable legacy branches; they must not replace failed API responses.
- The Rust action endpoint requires a granted admissions counselling consent row even for `walk_in`, while the lead detail response exposes no consent. Disable action submission whenever consent is unverified rather than encourage requests that fail with 403. Ask Codex 1 for a tenant-scoped read contract in the shared handoff; do not weaken the backend rule.
- Treat current local stubbed Playwright checks as route and UI evidence only. Live functionality and visual acceptance require the approved ordinary browser against a deployed preview; production remains untouched until owner approval.

## 2026-12-28 — Stitch design integration

- Extend the supplied AI Risk screen's navy sidebar, indigo selection/action color, neutral content surface, compact typography, bordered cards and table rhythm through the existing SvelteKit shell and component styles. Do not import the HTML/Tailwind runtime or add dependencies.
- Preserve actual API boundaries. Build only loaded-event counts and display server-provided rule counts, version, explanation and disposition. Do not draw the sample trend, invent severity categories or expose example staff names/audit references that the API does not return.
- Give each manager module only its own request set. Keep team, lead, pipeline, task, communication and authentication adapters on their existing contracts. Unknown consent stays blocked until a tenant-scoped backend contract exposes it.
- Keep the preview explicit and test-only. An unavailable API renders its existing loading/error/empty state; demo/sample fixture metrics are not substituted silently.
