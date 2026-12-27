# Historical Phase 6–8 Frontend QA & Readiness Handoff (`Antigravity`)

- **Date**: 2026-12-27
- **Authoritative Mapping Notice**: Under approved [`CANONICAL_BUILD_SEQUENCE.md`](../../PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md) (`P0-SEQ-1`) and [`PHASE_APPROVALS.md`](../../PRAGYA_AUDIT_V2/audit/PHASE_APPROVALS.md), the filename `phase-6-and-7-ui.md` is a **historical alias** (UI integration belongs to canonical Phase 5, optional AI to conditional Phase 6, verification to Phase 7, delivery to Phase 8). Live gate approvals remain `BLOCKED` (Phase 0) / `NOT REVIEWED` (Phases 1–8); current verification status is tracked in [`TASK_QUEUE.md`](../../PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md) and [`BUILDER_RESPONSES.md`](../../PRAGYA_AUDIT_V2/audit/BUILDER_RESPONSES.md).
- **Owner**: Antigravity (Frontend lane)
- **Written Scope**: `web/tests/ssr-and-a11y.test.mjs`, `web/tests/e2e/workflows.spec.ts`, `web/playwright.config.ts`, `docs/ui/DEMO_SCRIPT.md`, `docs/handoffs/phase-6-and-7-ui.md` (zero edits to `api/`, `migrations/`, `infra/`, `docker-compose.yml`, or shared root docs).

## Historical Snapshot Note (Preserved Results Below)
The test counts recorded below (`10/10` and `11/11`) are historical 2026-12-27 snapshots prior to subsequent fixes; see [`BUILDER_RESPONSES.md`](../../PRAGYA_AUDIT_V2/audit/BUILDER_RESPONSES.md) for current-source test outputs and file SHA-256 digests.

## Implemented Frontend QA & Demo Prep Deliverables
1. **Automated SSR & Accessibility Verification (`web/tests/ssr-and-a11y.test.mjs`)**:
   - Spawns built `web/build/index.js` on `127.0.0.1:4179` and verifies all 5 SSR routes (`/`, `/team-lead`, `/manager`, `/intake`, `/access`) return `HTTP 200`, render skip links (`#main-workspace`), `<main>`, `<nav aria-label="Workspace navigation">`, `aria-current="page"`, and expected page headings, contain zero raw synthetic contacts, and return structured JSON `503` (`api_unavailable`) on `/api/health` and `/api/leads` when the backend is offline.
2. **Playwright E2E Suite Specification (`web/playwright.config.ts`, `web/tests/e2e/workflows.spec.ts`)**:
   - Covers desktop (`1280x800`) and mobile (`390x844`) viewports for Counsellor search/keyboard transition/follow-up/walk-in, Intake raw-input clearing & masking, Team Lead queue/assignment, Manager funnel/device/risk disposition, and zero `localStorage`/`sessionStorage` keys.
3. **Three-Minute Demo Script & Q&A (`docs/ui/DEMO_SCRIPT.md`)**:
   - Prepared timed `0:00–3:00` walkthrough and judging Q&A aligned with `DEMO.md` and `PRAGYA_MASTER_BUILD.md` Phase 8.

## Verification Commands & Observed Results (2026-12-27)
- `npm.cmd run check` (`svelte-kit sync && svelte-check --tsconfig ./tsconfig.json` in `web/`):
  - **PASS** (`0 errors and 0 warnings`, exit code 0).
- `npm.cmd run build` (`vite build` + `@sveltejs/adapter-node` in `web/`):
  - **PASS** (exit code 0).
- `node --test tests/ui-contracts.test.mjs tests/ssr-and-a11y.test.mjs` (in `web/`):
  - **PASS** (`10/10` tests passing across contract, privacy, reduced motion, OpenAPI alignment, and live SSR/accessibility/proxy probes).
- **Chrome DevTools (`browser` subagent)**: **BLOCKED** — `DevToolsActivePort` missing (`chrome://inspect/#remote-debugging` not enabled on host Chrome).
- **Playwright CLI (`web/tests/e2e/workflows.spec.ts`)**: **NOT RUN** — `@playwright/test` and Chromium browser binaries not installed yet (awaiting approval to install on `D:\PRAGYA\PRAGYA\.local\playwright`).

## Open Blockers Before Closing Phases 6–8
1. **Codex Backend Phases 1–5**: Backend `api/` build (`C:\MinGW\bin` 32-bit `dlltool.exe` error), Docker Compose, PostgreSQL migrations/seed, `/auth/login`, `/leads/{id}/timeline`, `/leads/{id}/actions`, `/manager/audit`, and `/manager/risk` remain pending before live end-to-end UI integration can pass.
2. **Browser Visual Screenshots & E2E Execution**: Pending either Chrome remote debugging (`chrome://inspect/#remote-debugging`) or approval to install `@playwright/test` into `web/` + browsers on `D:`.
3. **Submission Artifacts (Phase 8)**: Final `docs/EVIDENCE.md`, cost quotes, security note evidence, and 3-minute recording depend on live backend + browser runs.

## Subsequent Cleanup & Config Alignment (2026-12-27)
- **Removed institution-specific branding references from `web/`**: Updated `web/src/routes/+layout.svelte` subtitle (`Privacy-First Admissions Workspace`) and `web/src/lib/components/AccessPanel.svelte` email placeholder (`counsellor.n1@demo.example.org`), plus added a test guard in `web/tests/ui-contracts.test.mjs` covering `web/src/` and `docs/`.
- **Migrated `$lib` alias to SvelteKit 3 `#lib/*` subpath imports**: Configured `"imports": { "#lib/*": "./src/lib/*" }` in `web/package.json`, removed deprecated `alias` from `web/vite.config.ts`, and updated imports across `web/src/`.
- **Re-verified (after final edit)**:
  - `npm.cmd run check`: **PASS** (`0 errors and 0 warnings`, zero `config_option_deprecated_alias` / `tsconfig_invalid` notices).
  - `npm.cmd run build`: **PASS** (exit code 0).
  - `node --test tests/ui-contracts.test.mjs tests/ssr-and-a11y.test.mjs`: **PASS** (`11/11` tests passing).
