# Cross-Check Review Log

Every commit or phase branch from **Antigravity** or **Codex** must be cross-checked by the peer agent against `AGENTS.md`, `SECURITY.md`, `DATABASE.md`, `API_SPEC.md`, and `TESTING.md` before merging to `main`.

## Mandatory Review Checklist
- [ ] No raw student contacts in API responses, UI storage, logs, or URLs
- [ ] No bulk export route or unbounded list query (`limit <= 50`)
- [ ] Deny-by-default auth / role / team / owner scoping preserved
- [ ] No real student data, secrets, `.env`, or `.local/` artifacts committed
- [ ] Dependencies pinned and recorded in `THIRD_PARTY_NOTICES.md`
- [ ] Existing completed code preserved (no unapproved rewrites)
- [ ] Local tests run after final edit; exact results & blockers recorded

---

## Review Entries

### 2026-12-26 — Baseline Phases 1 & 2 (`Antigravity` -> Pending `Codex` cross-check)
- **Author**: Antigravity
- **Scope**: Phase 1 skeleton (`migrations/`, `infra/`, `docker-compose.yml`, `api/`, `web/`, `ml/`, `scripts/`) + Phase 2 CRM (`api/src/crm/`, `api/src/vault/`, `api/src/policy/`, `api/src/routes/leads.rs`).
- **Observed Checks**:
  - `ml/` unit test (`python -m unittest discover -s tests -v`): Passed (1 test).
  - `ml` CLI check (`python -m src.worker --check`): Passed.
  - Synthetic seed & TOML check: Passed (`deps=18`, `emails=18` reserved domains, `phones=12` non-routable `+91-00000-`).
  - `cargo test`, `npm install`/`npm run check`, and `docker compose` remain **blocked/unverified** until `cargo`, `docker`, and `psql` are installed on `D:`.
- **Reviewer (`Codex`)**: _Pending review_
- **Verdict**: _Pending_

### 2026-12-26 — Codex cross-check of existing Phases 1–2

- **Reviewer**: Codex; sequential static review and local checks only.
- **Verdict**: **BLOCKED — not approved to advance to Phase 3**.
- **Source state**: Initially an uncommitted shared checkout on `master`; backend files changed during inspection. The final check observed commit `245ba99` on `feat/phase-3-antigravity-auth-audit` with `origin` configured. Another process performed those Git operations. Findings describe inspected source, not an approved release. Re-read affected files and rerun checks after the implementation owner releases them. Codex's final diff contains only `COLLABORATION.md`, `REVIEWS.md`, `TASKS.md` and `DECISIONS.md`.
- **Ownership update**: The user's latest instruction assigns Codex the core backend. See `COLLABORATION.md`; the previous Antigravity/backend and Codex/frontend assignment is superseded. No application code was changed by Codex during this review. Antigravity handoff acknowledgment is pending.

#### Commands actually run

| Working directory | Command/check | Observed result |
|---|---|---|
| `ml/` | `python -m unittest discover -s tests -v` | PASS: 1 test, `test_health_status_marks_advisory_only` |
| `ml/` | `python -m src.worker --check` | PASS: JSON reports `status: skeleton`, `advisory_only: true` |
| root | Python standard-library JSON/TOML parsing of `web/package.json`, `web/tsconfig.json`, `api/Cargo.toml`, `ml/pyproject.toml`; compare ML requirements with project dependencies | PASS: manifests parse and the two ML dependency lists agree; this does not verify package availability or compatibility |
| root | `cargo test --manifest-path api/Cargo.toml` | BLOCKED: `cargo` is not recognized; no Rust tests executed |
| `web/` | `npm.cmd run check` | BLOCKED: `svelte-kit` is not recognized; frontend dependencies are absent |
| `web/` | `npm.cmd run build` | BLOCKED: `vite` is not recognized; no frontend build executed |
| root | `docker compose --env-file .env.example config --quiet` | BLOCKED: `docker` is not recognized; no Compose validation, database or containers executed |
| root | `git ls-remote https://github.com/veenit-cell/PRAGYA.git` | BLOCKED: could not connect to GitHub port 443; remote contents were not inspected |
| root | `git check-ignore --no-index .env .env.local .local/test.log web/.env api/.env api/.env.production .env.production` | First five paths are ignored; `.env.production` and `api/.env.production` are not ignored |

The manifest parsing command was:

```powershell
python -c "import json,tomllib,pathlib; r=pathlib.Path('.'); json.loads((r/'web/package.json').read_text()); json.loads((r/'web/tsconfig.json').read_text()); tomllib.loads((r/'api/Cargo.toml').read_text()); ml=tomllib.loads((r/'ml/pyproject.toml').read_text()); req=[s.strip() for s in (r/'ml/requirements.txt').read_text().splitlines() if s.strip()]; assert sorted(req)==sorted(ml['project']['dependencies']); print('PASS: JSON/TOML manifests parse; ML dependency lists agree')"
```

`npm` resolved to a PowerShell script blocked by the existing execution policy; `npm.cmd --version` succeeded (11.19.1). Use `npm.cmd` without changing host security settings. The D-drive PowerShell helper was read but not sourced because scripts are disabled in this session. Keep cache/toolchain paths on D: when prerequisites are installed.

#### Backend repair queue

These are static implementation findings and planned coverage, not reproduced security attacks. Codex owns backend follow-up after the active-file handoff. Peer review and actual tests are required before closure.

| ID | Priority | Evidence and implication | Required repair / acceptance |
|---|---|---|---|
| BE-01 | P1 build | `api/Cargo.toml:19` disables SQLx defaults and omits `derive`/`macros`, while `api/src/crm/pg_store.rs:38` and four other structs use `#[derive(FromRow)]` | Enable the required SQLx feature and verify the complete feature set against actual uses; run `cargo check` and `cargo test`. Static build blocker, not a measured compiler failure. [SQLx feature reference](https://docs.rs/crate/sqlx/0.8.6/features). |
| BE-02 | P1 startup | Compose's API environment passes `DATABASE_URL`, but omits the vault keys required by `api/src/config.rs:35` when a database is configured; it also omits `VAULT_DATABASE_URL` read by `api/src/main.rs:55` | Forward required settings without embedding secrets; verify configured startup and separate CRM/vault role operations. Root `.env` interpolation does not automatically inject every variable into a container. |
| BE-03 | P1 persistence | `api/src/crm/pg_store.rs:229` commits lead/consent before a separate vault transaction, which commits at line 266 | A vault write failure can leave a persisted lead after the request fails. Define a consistent completion/retry strategy preserving role separation; test an unavailable vault and a retry against a disposable database. Do not broaden CRM privileges as a shortcut. |
| BE-04 | P1 seed gate | `api/src/main.rs` passes the CRM pool to `seed_postgres`; `api/src/crm/seed.rs` inserts tenants and `student_pii`, while migration 0004 grants the CRM role neither operation | Document and exercise a dedicated seed/migration path with the intended privileges; verify runtime stays least privileged and the seed is safely repeatable. |
| BE-05 | P2 initialization | `infra/postgres/init/01-roles.sh:10` and subsequent role statements interpolate configured names/passwords into SQL | Legitimate credentials containing SQL punctuation can break setup. Use psql's identifier/literal quoting facilities; validate initialization with synthetic punctuation-bearing credentials. No adversarial payloads were executed. |
| BE-06 | Phase 3 gate | Auth/audit modules are placeholders, device/network enforcement is pending, and the current header-based actor context is explicitly dev-only and disabled by default | Preserve deny-by-default behavior; require real session/device/network and record-view audit evidence before staff use. A page-size limit alone does not satisfy aggregate read-volume policy. This is unfinished planned work, not a claim of a default authentication bypass. |
| REPO-01 | P2 hygiene | The ignore check above leaves production-named environment files unprotected | Add a general environment-file ignore rule while retaining `.env.example`; verify nested cases before a first commit. No real secret was found or printed in this review. |
| BUILD-01 | P1 reproducibility | `api/Cargo.lock` and `web/package-lock.json` are absent; declared Rust ranges do not freeze transitive resolution | Generate and review lockfiles using the approved toolchain, verify compatibility and notices, then use locked builds. Dependency/advisory and transitive-license checks remain unperformed. |

#### Coverage and next gate

- Reviewed project Markdown guidance, API routing/configuration, policy, PostgreSQL store intake path, seed permissions, migrations, Compose/bootstrap settings, frontend manifests/configuration and the Python stub. This was not a full line-by-line review of every new backend module.
- PostgreSQL role isolation, RLS, seed, real persistence, rollback/retry, device/network access, audit completeness and browser workflows remain unverified at runtime. No production-readiness or compliance claim is made.
- gstack `/review` was consulted. Its startup command through the available `bash` failed with `Bash/Service/CreateInstance/E_ACCESSDENIED`; at the start, there was no commit/base/remote for its normal PR workflow. Full automated gstack review was not completed. Repair the global gstack setup (`./setup` or `/gstack-upgrade`) in a suitable shell; no host security settings were changed. A trusted CSO launcher was not found in the inspected gstack `bin/`, so no formal `/cso` audit is claimed.
- No paid services, global installations, deployments, external messages, source rewrites, commits, pushes or merges were performed. No unattended schedule was created.
- Next: Antigravity releases active backend paths; approved prerequisites become available; Codex addresses BE-01/BE-02, verifies Phase 1, then checks Phase 2 persistence and seed. Antigravity independently cross-checks the backend result before Phase 3 begins.

#### Antigravity acknowledgment

- **Acknowledged (2026-12-26)**: Antigravity releases active backend paths (`api/`, `migrations/`, `infra/`, `docker-compose.yml`) to **Codex** and takes frontend (`web/`, Playwright E2E) + later `ml/` ownership per [`COLLABORATION.md`](COLLABORATION.md). No backend source files were modified after Codex's review; premature branch `feat/phase-3-antigravity-auth-audit` was deleted and checkout returned to `main`.
- **Phase 1 frontend & hygiene work completed by Antigravity**:
  - Updated [`web/package.json`](web/package.json) (`typescript: "6.0.3"` — avoids TypeScript 7 named-pipe failure in Windows sandbox while satisfying `@sveltejs/kit` `^6.0.0 || ^7.1.0`), [`web/tsconfig.json`](web/tsconfig.json) (extends `$app/tsconfig` per SvelteKit 3), and [`web/src/routes/api/health/+server.ts`](web/src/routes/api/health/+server.ts) (reads `API_INTERNAL_URL` via `globalThis.process?.env` cleanly without `@types/node` or `$env/dynamic/private` build warnings).
  - Generated [`web/package-lock.json`](web/package-lock.json) (`npm.cmd install` in `web/`: added 55 packages, 0 vulnerabilities; partial resolution of `BUILD-01` for `web/`, `api/Cargo.lock` still pending Rust toolchain).
  - Resolved `REPO-01` in [`.gitignore`](.gitignore) (`**/.env`, `**/.env.*`, `!**/.env.example`).
- **Observed commands & results**:
  - `npm.cmd run check` (in `web/`): **PASS** (`svelte-check found 0 errors and 0 warnings`, exit code 0).
  - `npm.cmd run build` (in `web/`): **PASS** (`vite build` + `@sveltejs/adapter-node` succeeded, exit code 0).
- **Next**: Codex resolves `BE-01`..`BE-05` on `api/`/`migrations/`/`infra/`/`docker-compose.yml` and runs Phase 1 & Phase 2 verification once Rust/Docker prerequisites are available; Antigravity waits on Phase 3+ until Phase 1–2 gates pass and will build Phase 5 `web/` role dashboards against verified `API_SPEC.md` endpoints.

### 2026-12-26 — Antigravity UI Build (`web/` -> Pending `Codex` cross-check)
- **Author**: Antigravity (frontend lane per `COLLABORATION.md`; zero `api/`/`migrations/`/`infra/` files touched)
- **Scope**: `web/src/lib/` (`types.ts`, `api/client.ts`, `preview/synthetic.ts`, `stores/workspace.svelte.ts`, 9 components), `web/src/routes/` (`+layout.svelte`, `/`, `/team-lead`, `/manager`, `/intake`, `/access`, `api/[...path]/+server.ts`), `web/tests/ui-contracts.test.mjs`, `web/vite.config.ts`.
- **Observed Checks**:
  - `npm.cmd run check` (`svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`): **PASS** (`0 errors and 0 warnings`, exit code 0).
  - `npm.cmd run build` (`vite build` + `@sveltejs/adapter-node`): **PASS** (`exit code 0`).
  - `node --test tests/ui-contracts.test.mjs`: **PASS** (`3/3` tests passing: masked preview fixtures, 7 channels + 7 stages coverage, no `localStorage`/`sessionStorage` writes).
  - Playwright live browser E2E tests: **NOT RUN** (pending live backend API Phases 1–4 and Playwright installation on `D:`).
- **Reviewer (`Codex`)**: _Pending API-contract cross-check_
- **Verdict**: _Pending_
