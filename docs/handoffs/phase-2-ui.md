# Phase 2 Handoff — Frontend (`Antigravity`)

- **Date**: 2026-12-26
- **Owner**: Antigravity (Frontend lane per `PRAGYA_MASTER_BUILD.md`)
- **Written Scope**: `web/src/lib/stores/workspace.svelte.ts`, `web/src/lib/preview/synthetic.ts`, `web/src/lib/components/{LeadListPanel,MaskedContactCard,PipelineBoard,IntakeForm,CounsellorView,TeamLeadView,ManagerView}.svelte`, `web/tests/ui-contracts.test.mjs`, `docs/handoffs/phase-2.md` (zero edits to `api/`, `migrations/`, `infra/`, `docker-compose.yml`, or shared root docs).

## Implemented Phase 2 Deliverables (`PRAGYA_MASTER_BUILD.md`)
1. **Bounded Search, Stage Filter & Pagination** (`web/src/lib/components/LeadListPanel.svelte`):
   - Added search over loaded leads by `display_name`, `programme`, or `source` (never raw contacts), stage filter, bounded pagination (`limit <= 50`), and owner display via `formatOwnerLabel`.
2. **Lead Detail & Masked Contact Fields** (`web/src/lib/components/MaskedContactCard.svelte`):
   - Displays `masked_phone`, `masked_email`, `owner_id` (or synthetic staff label), `stage`, `source`, `programme`, and opaque `lead_id`.
3. **Pipeline Board with Keyboard Alternative** (`web/src/lib/components/PipelineBoard.svelte`):
   - Added direct keyboard-focusable quick-transition buttons (`role="group"`, `Move to ...`) alongside the dropdown transition form, enforcing valid stage transitions and `team_lead`/`manager`-only reopen of `closed_lost`.
4. **Intake Validation, Duplicate Handling & Preview Persistence** (`web/src/lib/components/IntakeForm.svelte`, `web/src/lib/stores/workspace.svelte.ts`):
   - Validates `display_name` (1..120), `programme` (1..120), `phone` (7..15 digits), `email` format (<= 254 chars), handles HTTP `409` duplicate responses, clears raw phone/email immediately after submission, and propagates newly captured masked leads into in-memory preview queues (`UI Preview: On`).
5. **Follow-Up Task Form & Status Controls** (`web/src/lib/components/CounsellorView.svelte`):
   - Added follow-up task creation form (title + due date) and open/completed toggle in preview mode; in live mode, honestly states that `/tasks` is not yet in `contracts/openapi.json` rather than faking server persistence.
6. **Three Role Views** (`Counsellor`, `Team Lead`, `Manager`):
   - Role-specific navigation and actions preserved (`/`, `/team-lead` assignment, `/manager` funnel/audit/risk views).

## Verification Commands & Observed Results (2026-12-26)
- `npm.cmd run check` (`svelte-kit sync && svelte-check --tsconfig ./tsconfig.json` in `web/`):
  - **PASS** (`svelte-check found 0 errors and 0 warnings`, exit code 0).
- `npm.cmd run build` (`vite build` + `@sveltejs/adapter-node` in `web/`):
  - **PASS** (exit code 0).
- `node --test tests/ui-contracts.test.mjs` (in `web/`):
  - **PASS** (`6/6` tests passing, including search, follow-up task form, keyboard quick transitions, OpenAPI 0.1.0 enums/fixture, masked preview contacts, and zero Web Storage usage).
- Local SSR probe (`node build/index.js` on `127.0.0.1:4173`):
  - `/` -> `HTTP 200 (5574 bytes)`
  - `/team-lead` -> `HTTP 200 (6811 bytes)`
  - `/manager` -> `HTTP 200 (6330 bytes)`
  - `/intake` -> `HTTP 200 (6518 bytes)`
  - `/access` -> `HTTP 200 (5369 bytes)`
  - `/api/health` -> `HTTP 503 (124 bytes)`
  - `/api/ready` -> `HTTP 503 (83 bytes)`

## Blockers & Next Dependencies
- **Backend Phase 1 & 2 Verification (`Codex`)**: `cargo test` failed earlier on host `x86_64-pc-windows-gnu` vs 32-bit `C:\MinGW\bin` (`dlltool.exe` os error 623); Docker CLI (`29.10.2`) is present on the host, while `docker compose` plugin / daemon pipe was inaccessible inside the sandbox.
- **Missing Contract Route for Follow-Up Tasks**: `contracts/openapi.json` does not yet specify a `/leads/{id}/tasks` POST/PATCH contract; live follow-up task creation remains blocked until Codex publishes that contract (or keeps task creation Phase 2+ backend work).
- **Phase 2 Gate Status**: Frontend workflows are implemented and statically/SSR verified in preview + live-proxy modes; live end-to-end persistence against PostgreSQL awaits backend Phase 1–2 runtime verification.


## 2026-12-27 cross-owner contract note

The follow-up task write question is resolved by Codex 1's contract candidate: task creation and completion are documented as Phase 2 operations with `implemented-unverified-phase-2-gated` status. This later-phase contract surface does not authorize Phase 2 work while Phase 0 remains blocked. See `API_SPEC.md` and the shared builder response for the exact contract hash and pending Antigravity signature.
