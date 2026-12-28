# UI Architecture & Design System (`web/`)

> **Authoritative Baseline (`P0-ARCH-1` / `P0-SEQ-1`)**: Governed by [`ARCHITECTURE_DECISIONS.md`](../../PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md), [`CANONICAL_BUILD_SEQUENCE.md`](../../PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), [`PHASE_APPROVALS.md`](../../PRAGYA_AUDIT_V2/audit/PHASE_APPROVALS.md), and [`TASK_QUEUE.md`](../../PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md). Phase 0 remains `BLOCKED` pending independent verification; Phases 1–8 remain `NOT REVIEWED`. References below to legacy Phase 2–5 labels reflect historical commit/branch aliases (`P0-SEQ-1` places UI integration at canonical Phase 5 and optional advisory AI at conditional Phase 6).

## 1. Workspace Layout & Path Note
- **Active frontend directory**: [`web/`](../../web) (referenced by `docker-compose.yml` and `infra/caddy/Caddyfile`; kept as `web/` rather than creating a duplicate `frontend/` folder).
- **Stack**: SvelteKit `3.7.0`, Svelte `5.63.0`, Vite `8.4.6`, TypeScript `6.0.3`, `@sveltejs/adapter-node` `6.0.7` (pinned in `web/package.json` & `web/package-lock.json`), using `#lib/*` subpath imports.

## 2. Design Tokens & Accessibility ([`web/src/app.css`](../../web/src/app.css))
- **Visual tone**: Clean desktop-first admissions workspace (`#f4f6f9` background, `#ffffff` cards, `#16202a` primary text, `#1d4ed8` primary accent) — not a dark SOC console.
- **Contrast & Focus**: High-contrast text/surface pairs and explicit `2px solid var(--accent)` `:focus-visible` outlines on links, buttons, inputs, selects, and textareas, plus a skip-to-content link in `+layout.svelte`.
- **Reduced Motion**: `@media (prefers-reduced-motion: reduce)` disables animations/transitions across all elements.
- **Responsive Breakpoints**: Desktop multi-column grids collapse cleanly at `<= 900px` and `<= 600px`; tables wrap in `.table-responsive`.

## 3. Role Views & Reusable Components (`web/src/lib/components/`)
- **Layout & Navigation**: `+layout.svelte` (`/` Counsellor, `/team-lead` Team Lead, `/manager` Manager, `/intake` Lead Intake, `/access` Access & Health) with `aria-current="page"`, in-memory session status pill, and expired/revoked session alert banner.
- **Role Workspaces**: `CounsellorView.svelte` (assigned leads, masked contact card, pipeline, follow-up task form, 7-channel composer/timeline), `TeamLeadView.svelte` (team queue summary, counsellor reassignment), `ManagerView.svelte` (aggregate funnel from fetched records, enrolled device status table, audit ledger, optional advisory risk queue — CRM works independently of AI).
- **State Handling**: `StatusState.svelte` renders explicit `loading`, `empty`, `error`, and `denied` (`401`/`403`) states with appropriate `role="status"` / `role="alert"`.
- **Tables, Lists & AI Panel**: `DataTable.svelte` (accessible `<caption class="sr-only">` & `<th scope="col">`), `LeadListPanel.svelte` (search, stage filter, bounded pagination `<= 50`), `RiskReviewPanel.svelte` (optional Phase 6 advisory risk queue, observed feature deviations, human disposition controls, non-fabricated evaluation summary).
- **Forms, Cards & Timeline**: `IntakeForm.svelte`, `AccessPanel.svelte`, `MaskedContactCard.svelte`, `PipelineBoard.svelte` (dropdown + keyboard quick-transition buttons), `TimelineComposer.svelte` (7 channels explicitly labeled local-only `Simulated` vs `Local Sandbox` / `Native Local` / `Manual Form` with zero external provider delivery claims, consent availability, walk-in form, timeline filters, idempotent retry).

## 4. Proxy, Privacy & Verification (`web/tests/`)
- All views default to live server-side `/api/*` proxy calls (`web/src/routes/api/[...path]/+server.ts` -> `API_INTERNAL_URL`) with `credentials: 'same-origin'` and `x-csrf-token` forwarding from `pragya_csrf` (forwarding only `accept`, `content-type`, `cookie`, `x-csrf-token`, `x-idempotency-key` — never identity, proxy, or certificate headers).
- Client-side synthetic fixtures (`web/src/lib/preview/synthetic.ts`) activate **only** when the user toggles `"UI Preview: On"`, displaying an explicit warning banner. Preview fixtures are memory-only (reset on full reload) and do not constitute backend integration or external channel delivery proof.
- Raw contact identifiers are never stored in `localStorage`/`sessionStorage`, URLs, or logs; `IntakeForm.svelte` clears raw phone/email inputs immediately on submit.
- Automated suites: `web/tests/ui-contracts.test.mjs`, `web/tests/ssr-and-a11y.test.mjs`, `web/tests/unit-logic.test.mjs`, and `web/tests/e2e/workflows.spec.ts` (`@playwright/test@1.66.1`, browser binaries under `.local/playwright`). Live ingress/Caddy and backend contract parity (`P0-007-UI`, `P0-009-UI`, `P0-020-UI`) await backend integration and independent audit retest.
