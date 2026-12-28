# Phase 1 Handoff — Frontend (`Antigravity`)

- **Date**: 2026-12-26
- **Owner**: Antigravity (Frontend lane)
- **Written Scope**: `web/`, `docs/ui/UI_ARCHITECTURE.md`, `docs/SKILL_REGISTER.md`, `docs/handoffs/phase-1.md` (zero edits to `api/`, `migrations/`, `infra/`, `docker-compose.yml`, or shared root docs per `PRAGYA_MASTER_BUILD.md` Phase 1).
- **Path Alignment Note**: Existing repository uses `web/` (wired to `docker-compose.yml`) rather than `frontend/` named in `PRAGYA_MASTER_BUILD.md`; kept `web/` to preserve existing lockfile and avoid duplicating code.

## Implemented Phase 1 Deliverables
1. SvelteKit 3 + Svelte 5 + TypeScript shell and multi-route responsive navigation (`+layout.svelte`, `/`, `/team-lead`, `/manager`, `/intake`, `/access`).
2. Accessible design tokens (`web/src/app.css`), high-contrast colors, keyboard focus indicators, skip link, and `@media (prefers-reduced-motion: reduce)`.
3. Reusable form, table (`DataTable.svelte`), timeline (`TimelineComposer.svelte`), status (`StatusState.svelte` covering `loading` / `empty` / `error` / `denied`), and masked card (`MaskedContactCard.svelte`) components.
4. Explicit client-only synthetic fixture adapter (`web/src/lib/preview/synthetic.ts`, visibly badged `"UI Preview: On"`) and server-side proxy (`web/src/routes/api/[...path]/+server.ts`, `web/src/routes/api/health/+server.ts`).
5. Skill discovery register (`docs/SKILL_REGISTER.md`) and UI architecture note (`docs/ui/UI_ARCHITECTURE.md`).

## Verification Commands & Observed Results (2026-12-26)
- `npm.cmd run check` (`svelte-kit sync && svelte-check --tsconfig ./tsconfig.json` in `web/`):
  - **PASS** (`svelte-check found 0 errors and 0 warnings`, exit code 0).
- `npm.cmd run build` (`vite build` + `@sveltejs/adapter-node` in `web/`):
  - **PASS** (exit code 0, server + client bundles built).
- `node --test tests/ui-contracts.test.mjs` (in `web/`):
  - **PASS** (`4/4` tests passing: masked synthetic fixtures, 7 channels + 7 stages defined, zero `localStorage`/`sessionStorage` API usage, `prefers-reduced-motion` + core state/table components present).
- Local SSR runtime probe against `node build/index.js` (`HOST=127.0.0.1 PORT=4173 ORIGIN=http://127.0.0.1:4173`, via Node `fetch` in same command):
  - `/` -> `HTTP 200 (5363 bytes)`
  - `/team-lead` -> `HTTP 200 (6600 bytes)`
  - `/manager` -> `HTTP 200 (6330 bytes)`
  - `/intake` -> `HTTP 200 (6518 bytes)`
  - `/access` -> `HTTP 200 (5369 bytes)`
  - `/api/health` -> `HTTP 503 (124 bytes)` (expected unreachable fallback while `pragya-api` is not running).

## Blockers & Next Dependencies
- **Waiting on Codex (`contracts/` & `api/`)**: `contracts/` OpenAPI schema and Phase 1 live backend health/migration verification (`BE-01`–`BE-05`, `cargo test`, `docker compose`) are pending Codex execution.
- **Browser QA (`Playwright` / `browser` subagent)**: Live end-to-end browser verification against the backend awaits live API + database startup and Playwright installation on `D:`.
- **Skill Gap**: `gstack` was not found in `.agents/skills`, `.gemini/config/skills`, or `.claude/skills` (recorded in `docs/SKILL_REGISTER.md`).

## Codex backend handoff

- **Baseline**: `59d12b2` plus the backend, contract and documentation working-tree diff. Antigravity owns `web/`. Codex used the existing `api/` and `migrations/` layout.
- **Paths**: `api/Cargo.toml`, `api/src/{main,lib}.rs`, `api/src/routes/health.rs`, Compose, Caddy, `.env.example`, `contracts/` and shared Phase 1 documentation.
- **Contract for Antigravity**: Review [OpenAPI 0.1.0](../../contracts/openapi.json) and the [masked lead-list fixture](../../contracts/fixtures/masked-lead-list.json). Confirm pagination, typed JSON application errors, handling of plain-text framework errors, role and channel enums, and planned endpoint states. Keep using explicit preview mode for planned operations. Staff sessions and device/network checks remain Phase 3 work.
- **Foundation**: The one-shot Compose migration job uses the migration URL. The API starts after that job succeeds, uses the separate CRM and vault URLs, and reports DB/schema status at `/ready`. PostgreSQL has no host port. The database bootstrap account still has administrator privileges and is confined to local bootstrap/migration use.
- **Official case**: Read the one-page `D:/Downloads/EduCRM - Hackathon Case.pdf`. The case aligns with the recorded access, masking, audit, channel, role and submission requirements. The case text does not resolve the master plan's question about agent-assistance rules.

| Directory | Command or probe | Expected | Actual |
|---|---|---|---|
| `web/` | `node --test tests/ui-contracts.test.mjs` | Masked fixtures, enum coverage, no Web Storage calls, core UI states | Pass, 4 tests |
| `ml/` | `python -B -m unittest discover -s tests -v` | Advisory-only skeleton response | Pass, 1 test |
| `ml/` | `python -B -m src.worker --check` | Skeleton status with advisory flag | Pass |
| root | Inline `python -B -` using `json`, `re` and `tomllib` | Compare OpenAPI paths with API_SPEC and registered Rust routes, resolve internal references, compare the frontend enums, check masked fixture fields and parse Cargo TOML | Pass, 13 paths. Checked Compose DB port and migration ordering patterns by reading source. An initial substring assertion counted both the URL key and its interpolation. An anchored YAML-key match passed on rerun. |
| root | `git ls-files -- '*.env' '*.env.*' '*.key' '*.pem' '*.p12'` | Only the tracked template | Pass, returned `.env.example`. Filename check only. |
| root | `cargo test --manifest-path api/Cargo.toml` | API compiles and router tests pass | Blocked, Cargo unavailable. Readiness test added but unexecuted. |
| root | `docker compose config --quiet`, `docker compose up -d --build` | Compose renders, migrations run and live health/readiness respond | Blocked, Docker unavailable. |

Antigravity's recorded typecheck and build evidence above is for the existing frontend. Codex did not rerun these artifact-writing commands. The static contract check does not replace a full OpenAPI schema validator or the peer review.

**Phase 1 gate remains open.** Rust lockfile generation and locked build verification, live migrations, local health/readiness, and Antigravity's contract cross-check are pending. The new readiness endpoint checks database connectivity and core table existence. It does not demonstrate database role permissions, RLS, vault connectivity or staff authorization. Review those controls with the relevant integration tests before their phase gates close.

## Antigravity Phase 1 Contract Cross-Check (2026-12-26)

- **Reviewer**: Antigravity (Frontend lane)
- **Reviewed Artifacts**: [`contracts/openapi.json`](../../contracts/openapi.json), [`contracts/fixtures/masked-lead-list.json`](../../contracts/fixtures/masked-lead-list.json), [`API_SPEC.md`](../../API_SPEC.md).
- **Contract Alignment Verified**:
  - **Pagination & Bounds**: `web/src/lib/types.ts` & `web/src/lib/api/client.ts` clamp `limit` to `1..=50` (default `20`), matching `/leads` and `/manager/audit` OpenAPI parameters.
  - **Enums & Masked Fixture**: `Role` (`counsellor`, `team_lead`, `manager`), `Channel` (all 7 channels), `LeadStage` (all 7 stages), and `MaskedLead` / `LeadList` schemas match `contracts/openapi.json` and `contracts/fixtures/masked-lead-list.json`.
  - **Readiness & Errors Updated in `web/`**:
    - Added `fetchReadiness()` (`/api/ready`) in `web/src/lib/api/client.ts` and wired `/api/ready` alongside `/api/health` in `web/src/lib/components/AccessPanel.svelte`.
    - Updated `requestJson()` in `web/src/lib/api/client.ts` to preserve `text/plain` framework error messages (e.g., Axum `400`/`422` rejections) as fallback when JSON `{ error, message }` is absent.
    - Added OpenAPI enum + masked fixture assertions to `web/tests/ui-contracts.test.mjs`.
  - **Planned Endpoints**: `/auth/login`, `/leads/{id}/timeline`, `/leads/{id}/actions`, `/callbacks/{channel}`, `/manager/audit`, `/manager/risk` remain explicitly separated from live calls via `"UI Preview: On"` or graceful HTTP `404`/`501`/`401`/`503` handling.
- **Re-Verified Frontend Commands (after final `web/` edit)**:
  - `npm.cmd run check` (in `web/`): **PASS** (`0 errors and 0 warnings`, exit code 0).
  - `npm.cmd run build` (in `web/`): **PASS** (exit code 0).
  - `node --test tests/ui-contracts.test.mjs` (in `web/`): **PASS** (`5/5` tests passing).
- **Remaining Gate Blockers (Backend)**: Phase 1 gate remains open until `cargo test`, `docker compose config --quiet`, live migrations, and `/health` + `/ready` execute against Rust & Docker once available.


## Codex follow-up: native PostgreSQL verification

The active workspace is now `D:/codex/PRAGYA`. The official case PDF is beside the repository at `D:/codex/EduCRM - Hackathon Case.pdf`.

| Command or probe | Observed result |
|---|---|
| `cargo test --manifest-path api/Cargo.toml --locked --offline -j 3` and `cargo build --manifest-path api/Cargo.toml --locked --offline -j 3` | Passed on Windows GNU with Rust 1.101.0 and the portable x64 GCC and assembler on D:. Nine Rust tests passed. |
| `npm.cmd run check`, `npm.cmd run build`, and `node --test tests/ui-contracts.test.mjs` in `web/` | Passed from the relocated workspace. Five contract tests passed. SvelteKit emitted warnings about deprecated aliases and the TypeScript paths override. |
| `docker-compose.exe --env-file .env.example config --quiet` | Passed with Compose v5.3.1. The Docker engine was unavailable. |
| Vendor-checksummed PostgreSQL 16.16 binaries, `initdb`, and the existing `infra/postgres/init/01-roles.sh` | Passed in a fresh cluster bound to a random loopback port. The initial harness timed out while waiting on `pg_ctl start` output even though PostgreSQL had started. Stopped that instance and retried with direct `postgres.exe` process handling. |
| `pragya-api.exe --migrate` with a disposable migration URL and the repository's `migrations/` folder | Passed twice. `_sqlx_migrations` showed four successful migrations after the repeat. |
| Loopback HTTP probes against the same API and database | `/ready` returned 503 with `schema_missing` before migrations. `/health` and `/ready` returned 200 with `connected` after migrations. `/leads` returned 401 with development actor headers disabled. |
| PostgreSQL role and synthetic tenant probes | CRM read leads without permission to read the contact vault. Vault could read the vault table and had no whole-table read on leads. Audit could insert audit events and lacked update and delete privileges. A CRM session with no tenant context saw zero leads. With one tenant set, it saw only that tenant's synthetic lead. |

The temporary PostgreSQL and API processes were stopped. The successful run kept its synthetic artifacts under `.local/phase1-pg-6qzpfa1l/`. The API Dockerfile now pins the official `rust:1.100.1-slim-bookworm` builder and requires `Cargo.lock` with `cargo build --release --locked`, keeping the builder and runtime on Debian Bookworm.

**Phase 1 gate at the time of the native test:** Build and start the complete Compose stack and repeat the live container probes. Docker Desktop 4.103 is registered on C: and its engine was stopped. The installer refused an in-place relocation to D:. Native PostgreSQL verification covers the migrations and API behavior without establishing container startup, Docker networking or image build compatibility.

## Compose startup and HTTPS verification

Docker Desktop is running with its WSL disk on D:. Compose built the frontend and locked Rust release images, with the Rust 1.100.1 Bookworm builder. The first attempt was stopped as C: ran low. After Docker was moved, the resumed build completed. The interrupted PostgreSQL initialization had left partial state in the original test bind mount. A fresh Docker-managed test volume allowed startup and preserved the original test directory.

Run from the repo root with the isolated files under `.local/phase1-compose-lxm3grzg`. The untracked `synthetic.env` contains disposable credentials and stays local. The overrides select a frontend build context without Windows-generated artifacts and use the fresh Docker volume on D:.

```powershell
$test = '.local/phase1-compose-lxm3grzg'
$opts = @('-p', 'pragya-phase1-compose-lxm3grzg', '--env-file', "$test/synthetic.env", '-f', 'docker-compose.yml', '-f', "$test/compose.test.yml", '-f', "$test/compose.volume.yml")
docker compose @opts config --quiet
docker compose @opts up --detach --wait
docker compose @opts ps -a
```

- PostgreSQL, API and web became healthy. Caddy started and served requests. The one-shot migration container exited 0, and PostgreSQL recorded four successful SQLx migrations.
- Verified HTTPS using the local Caddy root certificate scoped to the test process. GET `/`, `/access`, and `/intake` returned 200 HTML. GET `/health`, `/ready`, `/api/health`, and `/api/ready` returned 200 with PostgreSQL connected.
- Caddy originally routed GET `/intake` to the POST-only API and returned 405. A method-specific matcher fixed the route. POST `/intake` and POST `/api/intake` still reached the API and rejected incomplete input with 422. No fixture records were created in those HTTP checks.
- GET `/api/leads` returned 401 without staff authentication. PostgreSQL had no published host port, and HTTPS was bound to `127.0.0.1:8443`.

**Phase 1 Compose evidence passed with the isolated test configuration.** The stack remains running at `https://localhost:8443`. The native PostgreSQL run independently verified migration replay, role grants and synthetic tenant isolation. The test overrides are local. A fresh run using the base Compose file alone still requires verification on this Windows host. Antigravity's earlier contract review is recorded above.

## 2026-12-27 Phase 0 contract review update

The shared API candidate is OpenAPI `P0-009-2026-12-27-1`, SHA-256 `312edddeacc48e102c96e383eebaa8d2449f048e91874a4a64ea283abe173f4a`. It adds the planned logout and conditional manager risk-disposition operations, records cookie/CSRF requirements, and includes task create/complete as explicitly Phase 2 gated operations. The candidate has passed local structural JSON assertions only. Antigravity's exact-hash signature and auditor fresh-container/PostgreSQL/Caddy/API/browser integration remain pending. This update does not accept Phase 1 or unblock it.
