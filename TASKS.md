<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Build checklist
- [x] Verify toolchain and disk space (2026-12-26: `C:\` 1.38 GB free, `D:\` 113.27 GB free; `python` 3.15.2, `node` v24.22.2, `npm` 11.19.1, `git` 2.53.0 present; `cargo`, `docker`, `psql`, `caddy` missing)
- [ ] Initialize repo and local health check (Phase 1 skeleton files, git repo, migrations, Compose/Caddy, `/health` endpoint, SvelteKit & ML stubs created; awaiting `cargo` and `docker` approval/install to build and execute `/health` + migrations live)
- [ ] Migrations and synthetic seed (Migrations `0001`–`0004` and deterministic Rust seeder `pragya-api --seed` implemented; awaiting PostgreSQL + `cargo` to execute live)
- [ ] Lead capture, allocation, pipeline (Phase 2 code & unit/router tests implemented for `POST /intake`, `GET /leads`, `GET /leads/{id}`, `PATCH /leads/{id}/stage`, `POST /leads/{id}/assign` with masking, least-loaded allocation, pipeline rules, and role scoping; `cargo test` blocked until Rust toolchain is installed)
- [ ] Auth, device and network checks
- [ ] Vault, masking and access audit
- [ ] Seven adapters and unified timeline
- [ ] Three role dashboards (SvelteKit UI implemented in `web/` for Counsellor, Team Lead, Manager, Public Intake, and Access/Health with masked contact cards, 7-stage pipeline, 7-channel composer/timeline, client-only preview toggle, and usability timing/error metrics; `svelte-check` 0 errors/0 warnings, `vite build`, and 3/3 `ui-contracts.test.mjs` pass; Playwright E2E against live backend API pending Phases 1–4 backend verification and Codex cross-check)
- [ ] Local AI evaluation
- [ ] Acceptance tests and fixes
- [ ] Cost sheet with dated sources
- [ ] Security note and third-party notices
- [ ] Three-minute video and final review

## Blockers & Notes (2026-12-26)
- **Missing global tools**: `cargo`/`rustc`, `docker`, `psql`, and `caddy` are not installed on this machine. Per `PROMPTS.md` Phase 1, no global tools were installed without user approval.
- **Low space on `C:\`**: Only 1.38 GB free on `C:\`; install Rust (`RUSTUP_HOME`/`CARGO_HOME`) and Docker Desktop disk images on `D:\` (113.27 GB free).
- **Verified in Phase 1**: Python ML skeleton unit tests (`python -m unittest discover -s tests`) and config/SQL structural checks; Rust `cargo test`, `npm install`/`npm run check`, and `docker compose` remain unverified until missing tools and network/package install are approved.

Update only after actual verification. Record blockers and decisions here.

## 2026-12-26 — Phased backend handoff and cross-check

- [x] Codex inspected current files and ran available baseline checks; exact commands, failures and scope are in `REVIEWS.md`.
- [x] Preserve the existing seven-phase format; update `COLLABORATION.md` for the user's latest core-backend assignment to Codex.
- [x] Antigravity acknowledges release of active backend files (`api/`, `migrations/`, `infra/`, `docker-compose.yml`); frontend (`web/`) ownership moves to Antigravity (2026-12-26).
- [ ] Phase 1 gate: `web/` dependencies locked (`web/package-lock.json`), `npm.cmd run check` (0 errors) and `npm.cmd run build` PASS; Rust/Docker prerequisites and `BE-01`/`BE-02` still pending Codex verification (`cargo test`, live `/health`, migrations).
- [ ] Phase 2 gate: resolve/retest persistence and seed findings BE-03/BE-04; run real PostgreSQL role and synthetic workflow checks.
- [ ] Resolve initialization (`BE-05`) and remaining lockfile (`api/Cargo.lock`, `BUILD-01`) findings before baseline approval (`REPO-01` `.gitignore` fix applied).
- [ ] Peer cross-check approves the current phase before advancing. Missing tools, unrun tests and static inspection are not passing runtime evidence.

Repeat relevant checks before and after each phase change. Current verdict: **BLOCKED**, not production ready. Backend application files were preserved during this cross-check.

## Phase 1 backend foundation and shared contract

- [x] Read the master plan, project Markdown and original EduCRM case.
- [x] Publish OpenAPI 0.1.0 and masked fixture in `contracts/`. Add migration job, runtime vault settings and database readiness route to the existing backend.
- [x] Record static checks and frontend handoff in `docs/handoffs/phase-1.md` and skill discovery in `docs/SKILL_REGISTER.md`.
- [ ] Generate and verify `api/Cargo.lock`. Run Cargo tests, Compose validation, migrations and live health/readiness using a disposable synthetic database when prerequisites are approved and available.
- [ ] Antigravity cross-checks contract and fixture. Phase 1 requires peer review and successful runtime checks before Phase 2.

## Phase 2 seed and persistence
- [x] Record the passing isolated Phase 1 Compose run and Antigravity contract cross-check in the Phase 1 handoff.
- [x] Resolve BE-03 and BE-04 and verify both against disposable PostgreSQL. See `docs/handoffs/phase-2.md`.
- [x] Implement and verify same-tenant duplicate review with manager-only clearance on a fresh synthetic database.
- [x] Prepare and locally test scoped follow-up creation and completion; audit Phase 0 remains blocked, so this is not phase acceptance.
- [ ] Complete aggregate coverage, frontend acceptance and peer cross-check for Phase 2 after gate approval.

## 2026-12-27 — Canonical Phase 1 backend foundation

- [x] Use dedicated `phase1/backend-foundation` branch based directly on approved `124827d`; preserve both original dirty checkouts and Antigravity files.
- [x] Verify Docker Engine and fresh API/web builds from the approved revision; run locked Rust tests and disposable PostgreSQL/Caddy/API smoke as builder evidence. Independent Phase 1 acceptance is still required.
- [x] Pin Linux shell scripts to LF after a Windows CRLF checkout prevented fresh PostgreSQL role initialization.
- [x] Implement explicit seeded 1,000-lead/10,000-audit-fixture generator with synthetic device and employee links, weighted pipeline stages and 2,000 simulated interactions.
- [x] Add automated two-fresh-database integrity, privacy, timestamp, relationship and reproducibility checks.
- [ ] Obtain Codex 2 independent retest of the submitted Phase 1 commit and source-matched outputs.
- [ ] Complete Antigravity browser-through-Caddy test on the accepted integration revision; only the auditor may accept Phase 1.

## 2026-12-27 — Demo and stress dataset separation

- [x] Keep the development `--seed` fixture and 1,000/10,000 stress fixture distinct from explicit `--seed-demo`.
- [x] Require the demo purpose flag and `pragya_demo` database name; reject development and stress seed commands there.
- [x] Run two-fresh-database demo checks; submit the isolated follow-up commit for independent review.

## 2026-12-27 — Phase 1 remediation pickup (P1-009, P1-010, P1-011)

- [x] Assume temporary backend ownership from Codex 1 and preserve `dc47cc7` approved scale dataset untouched.
- [x] Resolve P1-010 (`api/src/crm/seed.rs`, `api/src/main.rs`): verify full 12-lead fixture snapshot (including tenant, teams, users, leads, masked/unsealed vault PII, consent, tasks, and zero device/interaction/audit counts) before accepting repeat `--seed-demo`; reject altered sentinel databases without mutation.
- [x] Resolve P1-011 (`scripts/test/phase1-demo-smoke.py`): fix raw regex escapes (`\.`, `\+`), add `--test-regex` self-test, and add tampered-12-lead sentinel rejection check against live PostgreSQL.
- [x] Document recovered authoritative dataset criteria (`docs/P1-009_DATASET_REQUIREMENTS_RECOVERY.md`) from existing repo/audit docs while accurately noting `AUDITOR_REVIEW_PROMPT.md` was absent from Git history and workspace.
- [ ] Complete independent Codex 2 retest of backend, frontend (`P1-008`), and combined Caddy/API/PostgreSQL/browser integration (`P1-001`, `P1-004`).

## 2026-12-28 — Codex 2 frontend and advisory ML execution

- [x] Prepare isolated anomaly inference/risk publication contract in `ml/src/live_producer.py`: validates exact feature set and ranges, scores a completed session window with the pinned selected artifact, emits tenant/session-bound advisory event, hashes a stable dedupe key, and requires one atomic backend sink operation for risk insert plus audit append. This is an interface only; no live DB or telemetry consumer is claimed.
- [x] Add isolated producer boundary tests in `ml/tests/test_live_producer.py`: malformed feature rejection and tenant/session/advisory/dedupe checks with in-memory sink. Full ML suite had 5 tests with 1 skipped because first candidate row was not flagged; targeted rerun after deterministic flagged-row fix passed 2/2. Commands and environment are in `AI_RISK_PRODUCER_HANDOFF.md`.
- [x] Correct `docs/ui/DEMO_SCRIPT.md` to mark video unrecorded, gate live steps on verified health/tests, and describe AI as synthetic offline evidence while no producer exists.
- [ ] Integrate the producer after Codex 1 confirms owned API adapter paths, read-only session feature query, exact dedupe schema, audit-role transaction and manager response contract. No auth or migration files edited.
- [ ] Record the 3-minute video only after live production-like flows pass; no video artifact exists yet.

- [x] Create isolated `feat/frontend-ai-completion` worktree from deployment baseline `d8a1d7e`; copy and preserve three uncommitted frontend auth/proxy edits from the shared checkout.
- [x] Confirm frontend baseline: Svelte check 0 errors/warnings, Node unit suite 24 pass, production build pass, browser desktop/mobile suite 12 pass before later additions.
- [x] Correct live partial-funnel labeling, risk error state, follow-up date validation, and trusted proxy client-IP source. Keep preview fixtures clearly separate from live API calls.
- [x] Build and test reproducible synthetic staff-session anomaly dataset and Isolation Forest evaluation with disjoint actors/time, rules baseline, observed feature deviations and rules fallback.
- [x] Re-run final frontend suite: `npm.cmd run check` (0 errors, 0 warnings), `npm.cmd run build` (exit 0), `node --test tests/*.test.mjs` (24/24), and `npx.cmd playwright test --config=playwright.config.ts` with `PLAYWRIGHT_BROWSERS_PATH=D:\PRAGYA\PRAGYA\.local\playwright` (14/14 desktop/mobile).
- [x] Run ML phase checks from `ml/`: `.\.venv\Scripts\python.exe -B -m unittest discover -s tests -v` (3/3) and `.\.venv\Scripts\python.exe -B -m src.worker --train-synthetic --seed 20261228 --artifact-dir artifacts/final-20261228` (exit 0; selected rules fallback; measured results in `docs/ML_EVALUATION.md`).
- [x] Deploy Vercel-auth protected previews to the existing `pragya-web` project: `vercel.cmd deploy --yes` returned READY for initial `dpl_7ipJmZbrNk3MJAUpuZxxJtT2Z3DN` and final `dpl_9Ec69resfci8YoLGnZgc777VArXD`. Production alias unchanged.
- [x] Check public production ingress: web `/` HTTP 200, web `/api/health` 503, web `/api/ready` 500; API `/health` and `/ready` 500. Backend runtime logs identify migration 7 applied in database but absent from deployed API binary. This is recorded in the shared frontend integration addendum.
- [x] Improve live team allocation with suggestions from loaded team owners and explicit UUID feedback. The first targeted Playwright run (`--grep 'Team Lead queue|Phase 2 UI admissions'`) failed 2/4 because native `pattern` validation prevented form submission for the synthetic test UUID. Replaced native pattern handling with explicit UI validation; the rerun passed 4/4, and a follow-up invalid/valid UUID browser check passed 2/2.
- [x] Wire Codex 1's new source contract: `GET /auth/me` restores role after reload, `GET /counsellors` fills active team allocation choices, and `GET /manager/analytics` drives complete server funnel totals. The frontend keeps explicit fallback/error states. `npm.cmd run check` found 0 errors, `npm.cmd run build` passed, and `node --test tests/*.test.mjs` passed 24/24. First full Chromium run passed 14/16; two existing directory-unavailable fallback tests found the owner input was cleared. After preserving the existing owner on directory failure, targeted desktop/mobile retest passed 4/4. A further targeted 2/2 test verified the aggregate remains usable when the separate lead list fails.
- [x] Deploy updated protected Vercel preview `dpl_8p8CtBJX4M65s3LTjdMghzkHBsuU` (READY) from frontend integration commit `32d719d`; production alias unchanged.
- [x] Reconcile the new source timeline/action wire shape at the frontend boundary: map backend `simulated` and `summary` to the UI interaction fields, retain the published OpenAPI interaction shape as accepted input, and label simulated responses as having no external delivery. `npm.cmd run check` found 0 errors/warnings; `npm.cmd run build` passed; `node --test --test-isolation=none tests/*.test.mjs` passed 25/25; desktop/mobile `npx.cmd playwright test --config=playwright.config.ts` passed 16/16. The default isolated Node test attempt and sandboxed Playwright attempt failed with `spawn EPERM`; rerunning Node without process isolation and Playwright with approved local process access passed. The shared frontend queue records the backend/OpenAPI mismatch for Codex 1.
- [x] Deploy the tested channel-wire revision `1e4225d` as Vercel-auth protected preview `dpl_8n5Fetofkd1dvRWir3fp8P7eZB75` (READY) to the existing `pragya-web` project. The production alias remains unchanged; the public backend `/health` still returned function HTTP 500 on the latest check.
- [x] Extend route-stubbed browser coverage to the backend-shaped timeline read and HTTP 202 simulated action response. The first desktop/mobile targeted run failed 2/2 because the test asked for a nonexistent `Dispatch` button label; corrected to the rendered `Send via WhatsApp` label. Rerun `npx.cmd playwright test --config=playwright.config.ts --grep 'Live UI API wiring'` passed 2/2. Rechecked `npm.cmd run check` (0/0), `npm.cmd run build` (exit 0), and `node --test --test-isolation=none tests/*.test.mjs` (25/25) after the UI copy change.
- [x] Deploy revised protected preview `dpl_H8i3wH9w9W2LmDyNaezDiDzQkL6B` (READY) from tested code commit `f18971f` to the existing `pragya-web` project. Production alias unchanged.
- [x] Recheck ML unit suite after frontend completion: sandboxed `.\\.venv\\Scripts\\python.exe -B -m unittest discover -s tests -v` failed 1/3 because Python's temporary directory became inaccessible; setting `TEMP` inside the worktree reproduced the sandbox denial. Rerunning the same suite with approved local filesystem access passed 3/3. No ML source changed. Latest public API `/health` remained HTTP 500.
- [ ] Verify the new auth/directory/analytics routes against a running current-source backend. Source and route-stubbed browser success do not establish live integration.
- [ ] Complete live seven-channel timeline/action, audit and risk workflows when Codex 1's endpoints and event producer are available. Requests are in the shared `FRONTEND_INTEGRATION_QUEUE.md`.
- [ ] Run browser tests against live coordinated API, then deploy verified frontend to existing `pragya-web` Vercel project and verify the preserved production URL.

## 2026-12-28 — Final frontend/AI release preparation

- [x] Preserve parity evidence for `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`: GitHub Actions `52183769933`, Rust parity 2/2, Python reference 1/1, committed-lock metadata validation PASS.
- [x] Re-run candidate frontend regression checks: `npm.cmd run check` PASS (0 errors/warnings); `npm.cmd run build` PASS; `node --test --test-isolation=none tests/*.test.mjs` PASS (25/25); desktop/mobile Playwright PASS (16/16). Browser suite uses preview fixtures and route stubs, not the backend.
- [x] Update official R-001–R-012 traceability with source references, exact test evidence and remaining status; keep AI parity separate from production validation.
- [x] Update the security note, documented cost estimate, three-minute script and live-test setup instructions. Independent audit remains PENDING; video remains unrecorded.
- [x] Increase telemetry browser-test timeout to 35 minutes because waiting for the next quarter-hour and its close can take nearly 30 minutes plus overhead.
- [ ] Backend recovery and exact merged contract remain with Codex 1. Latest direct production probe returned website `/` HTTP 200, API `/health` HTTP 500 and `/ready` HTTP 500.
- [ ] Run `web/tests/live/` only after both API endpoints are HTTP 200 and authorized synthetic manager/lead credentials are set in the shell. Test setup is documented in `web/tests/live/README.md`; it performs additive synthetic writes and does not delete data.
- [ ] Promote only the tested integrated revision to the existing Vercel projects, preserve `https://pragya-web-seven.vercel.app/` and `https://pragya-api.vercel.app/`, preserve the existing Neon database/environment, and verify production after promotion. No promotion was made in this candidate.
- [ ] Record the three-minute local-review video only after live workflows pass. No video artifact exists yet.

Observed local check caveat: ordinary Playwright launch first failed with sandbox `spawn EPERM`; the same command rerun with authorized local process access passed 16/16. Local Rust metadata execution was not repeated; Linux CI already validated the committed lock and parity tests.
## 2026-12-28 — Production API recovery and live public-flow result

- [x] Rechecked the preserved production endpoints after Codex 1 deployment `dpl_927qcxSkPfMX1u3ooNnbUjujRppq`: API `/health` and `/ready` returned HTTP 200 with `database: connected`; frontend `/api/health` and `/api/ready` returned HTTP 200; frontend `/` returned HTTP 200.
- [x] Ran real browser intake tests against `https://pragya-web-seven.vercel.app/` using `web/tests/live/playwright.config.ts`, Chromium on the existing D: browser cache, and only reserved synthetic contacts. `admissions.spec.ts` plus `ingress.spec.ts`: 2/2 passed. Three synthetic submissions were exercised; no database query or deletion was performed.
- [x] Added the dedicated live Playwright config and documented protected synthetic environment setup. All four live specs are discovered; live spec TypeScript check passes. Telemetry test timeout is 35 minutes for the boundary-plus-close wait.
- [ ] Authenticated live test blocker: the protected manager login through the production frontend from this runner returned HTTP 403 `approved source network required`. This is the existing security control; do not add this runner's IP to `APPROVED_OFFICE_CIDRS` or bypass the proxy. Run the documented suite from an already approved office-network and registered-device runner.
- [ ] AI risk/tenant-isolation blocker: the protected credential file contains one synthetic tenant's manager and counsellor only. The risk test requires a second synthetic manager in a distinct tenant, plus a synthetic lead. Owner/Codex 1 must provision or provide those synthetic test credentials through a protected path.
- [ ] After the two prerequisites above, run the four live tests once with `npx.cmd playwright test --config=tests/live/playwright.config.ts` and `PRAGYA_E2E_EXTERNAL=1`; save a redacted report. Do not rerun public intake unnecessarily; its additive synthetic submissions remain in the existing Neon database for review.
- [ ] No frontend production deployment was made. Promote only after authenticated CRM/timeline/analytics/risk, tenant isolation, deduplication and audit checks pass on the integrated candidate; preserve the existing production domains, Vercel projects, Neon data and rollback deployment.
- [ ] Three-minute video remains unrecorded until the integrated live workflow passes.
## 2026-12-28 — Final live integration and submission evidence

- [x] Verified the preserved production frontend root, same-origin health/readiness, and API health/readiness return HTTP 200; health/readiness report database connected.
- [x] Ran authenticated live CRM Playwright against the existing frontend: 1/1 passed in 53.8s with bounded 120s test timeout. Includes manager auth, masked detail, analytics/audit/risk reads, timeline read, task create/complete, logout invalidation and Access page.
- [x] Ran authenticated live telemetry test with two protected synthetic managers: 1/1 passed in 27.8m. Verified closed-window risk event, rules-only advisory explanation, audit linkage per event, stable dedupe IDs and cross-tenant absence. Synthetic audit/risk rows are retained in Neon.
- [x] Verified consent-gated timeline action: no-consent action was correctly denied; a reserved synthetic intake explicitly granting walk_in consent returned HTTP 202 with is_simulated=true and simulated_sent, replay returned the same ID, and timeline contained the persisted event. No external message was sent.
- [x] Updated official 12-row traceability matrix, security note, AI integration evidence and three-minute demo script with evidence and limitations. Cost estimates remain labeled as estimates because account invoices/plans are unavailable.
- [x] Confirmed private WebM metadata: 3:12.32, 1280x720, 25 fps, silent. Owner content review remains pending.
- [ ] Promote frontend status-badge commit 3153a94 only after integration and authorized Vercel deployment context is available. Existing integrated production revision remains live; this runner's Vercel CLI returned login_required.
- [ ] Independent audit remains PENDING. Requirement gaps/exhaustiveness limits are documented in REQUIREMENTS_TRACEABILITY.md.
## 2026-12-28 — Current integrated-release superseding update

This section supersedes preceding historical unchecked items about API recovery, runner access, second-tenant provisioning, production promotion and demo recording.

- [x] Codex 1 reports integrated application source a57e5a1822763b8fb230e49fdecb521b332dee9e deployed as API dpl_4hrFhxG6AHJU4YdfasfHaYUu4FZM and web dpl_EsZYjfPDTpC1s7LWPkWPmN21KoA1 in the existing Vercel projects. Release branch tip ebda26d adds documentation-only changes after that source.
- [x] Codex 2 rechecked existing public URLs: frontend root, same-origin API health/readiness, API health/readiness all returned 200; health/readiness reported database connected.
- [x] The final application source includes the live/pending/preview risk status badge from frontend change 3153a94. The earlier Vercel CLI login blocker is superseded by Codex 1's deployment.
- [x] Codex 1 reports current authorized-runner Core 1/1 and Risk 1/1; Codex 2 also ran authenticated production Core 1/1, Risk 1/1 and a consented simulated action/replay/timeline contract check.
- [x] Verified production demonstration recording is at the protected local path .local/secrets/PRAGYA-production-demo-verified-3min.webm; metadata is 2:59.92, 1280x720, silent. Owner content review remains pending.
- [ ] Independent audit remains PENDING. Requirement-specific limitations and partial statuses are in REQUIREMENTS_TRACEABILITY.md.
## 2026-12-28 — Frontend browser usability recovery (preview branch)

- [x] Create isolated `feat/frontend-ux-recovery` worktree from pushed release commit `6503c54`.
- [x] Capture fresh production screenshots for `/`, `/access`, `/team-lead`, `/manager`, `/intake`, plus authenticated synthetic manager and counsellor states. Private baseline captures are outside Git in `.local/frontend-ux-evidence`.
- [x] Confirm normal-browser synthetic manager login HTTP 200, session after reload, manager analytics HTTP 200, audit/risk sections, and sign-out HTTP 204. Synthetic counsellor login HTTP 200 reached the workspace; the lead queue was still loading at capture, so its completed read remains to verify in preview.
- [x] Add a dedicated `/login`, guard protected routes before rendering CRM data, route users to their role dashboard, clarify administrator-issued device token and approved-network requirements, improve 401/403 feedback, and retain a valid session after route-level 403.
- [x] Refresh neutral design tokens, sidebar icons, analytics funnel presentation and readable risk explanations without changing API contracts or AI values.
- [x] Local build PASS; worktree-local Svelte check PASS (0 errors/warnings); Node frontend tests PASS (28/28). Browser regression had 12/20 pass before adapting old tests to the new guard; the 10 affected workflow cases then passed 10/10. Run one final full suite after all edits.
- [ ] Capture final after screenshots and validate the preview in a normal browser from the approved network and enrolled device.
- [ ] Deploy preview to the existing `pragya-web` project; Vercel CLI on this runner is logged out. Git-based preview or approved Vercel access is required. Do not promote to production before owner review.
- [ ] Administrator device provisioning remains outside the browser because the backend exposes no enrollment endpoint. See shared `FRONTEND_AUTH_ONBOARDING_HANDOFF.md` for Codex 1 confirmation request.

## 2026-12-28 — Functional route reconstruction (current branch)

- [x] Audit route/component/API mapping in `docs/ui/ROUTE_API_MATRIX.md`; identify legacy hash links, combined manager page and guest workspace rendering.
- [x] Add distinct canonical routes for dashboard, leads/detail, pipeline, tasks, communications, team, analytics, risk, audit, settings and login; redirect legacy combined routes.
- [x] Remove visible UI Preview control and make preview state immutable false. API failures continue to show errors; no automatic fixture substitution.
- [x] Fail closed on unknown or pending channel consent. Backend does not return consent status in lead detail, so live communication writes remain blocked in this UI pending the scoped consent contract in the shared handoff.
- [x] Build PASS; Svelte diagnostics 0 errors/0 warnings; full Node tests 28/28; route/auth browser tests 8/8 with isolated API stubs. These are local checks, not live CRM acceptance.
- [x] Preserve obsolete preview E2E test as a historical fixture under `web/tests/legacy/`; it is excluded from the current browser suite.
- [ ] Run normal-browser end-to-end acceptance for each canonical route using the approved synthetic account and live backend through a preview deployment. Record persistence, 401/403 and role behavior in `docs/ui/ACCEPTANCE_MATRIX.md`.
- [x] Push commit `7772aaad023597d4033dd21849a9ff7330f3eef3` to `feat/frontend-ux-recovery`; draft PR #2 targets the integrated release. Existing `pragya-web` Vercel Git preview deployment `7t2eyUXfdXApvjnD28gRL4HqyXtk` reports success. Production remains unchanged.
- [ ] Preview browser acceptance is blocked because the preview redirects this runner to Vercel SSO on every path. Obtain authorized project access for this runner or have the owner test the protected preview. GitHub authentication alone is insufficient.

## 2026-12-28 — Stitch risk design adaptation

- [x] Inspect supplied `stitch_pragya_education_crm_platform/code.html` and `screen.png` (the supplied item is an extracted directory; no ZIP archive is present in this checkout).
- [x] Extend Stitch's navy/indigo, compact header, card, table, field and spacing language across the shared SvelteKit shell and CRM surfaces.
- [x] Redesign AI Risk Intelligence around existing risk events, rule counts, model version, explanations and dispositions. Omit the Stitch's sample staff identities, severity bands, 24-hour chart, audit ID and unprovided session/global totals.
- [x] Restrict manager page requests to each page's displayed backend resource. Risk requests risk events; Audit requests audit events; Analytics requests funnel aggregate and bounded leads.
- [x] Fresh checks on this revision: `npm.cmd run build` PASS; `svelte-check --tsconfig .svelte-kit/tsconfig.local.json` 0 errors/0 warnings; Node tests 28/28; Edge Playwright desktop/mobile route/auth suite 8/8. Local Playwright API responses are isolated fixtures.
- [ ] Ordinary-browser test against the existing Vercel preview remains blocked by Vercel SSO. Production and backend deployments remain untouched.
- [ ] Communications composer awaits a tenant-scoped backend channel-consent read contract; until then the UI blocks actions whose consent cannot be verified.
