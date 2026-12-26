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
