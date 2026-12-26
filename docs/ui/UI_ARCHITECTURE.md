# UI Architecture & Phase 1 Design System (`web/`)

## 1. Workspace Layout & Path Note
- **Active frontend directory**: [`web/`](../../web) (referenced by `docker-compose.yml` and pre-existing Phase 1 commits; `PRAGYA_MASTER_BUILD.md` refers to `frontend/`, preserved as `web/` to avoid breaking existing Compose/lockfile setup and prevent duplicate code).
- **Stack**: SvelteKit `3.7.0`, Svelte `5.63.0`, Vite `8.4.6`, TypeScript `6.0.3`, `@sveltejs/adapter-node` `6.0.7` (pinned in `web/package.json` & `web/package-lock.json`).

## 2. Design Tokens & Accessibility ([`web/src/app.css`](../../web/src/app.css))
- **Visual tone**: Clean desktop-first admissions workspace (`#f4f6f9` background, `#ffffff` cards, `#16202a` primary text, `#1d4ed8` primary accent) — not a dark SOC console.
- **Contrast & Focus**: High-contrast text/surface pairs and explicit `2px solid var(--accent)` `:focus-visible` outlines on links, buttons, inputs, selects, and textareas, plus a skip-to-content link in `+layout.svelte`.
- **Reduced Motion**: `@media (prefers-reduced-motion: reduce)` disables animations/transitions across all elements.
- **Responsive Breakpoints**: Desktop multi-column grids collapse cleanly at `<= 900px` and `<= 600px`; tables wrap in `.table-responsive`.

## 3. Reusable Components (`web/src/lib/components/`)
- **Layout & Navigation**: `+layout.svelte` (`/` Counsellor, `/team-lead` Team Lead, `/manager` Manager, `/intake` Lead Intake, `/access` Access & Health) with `aria-current="page"`.
- **State Handling**: `StatusState.svelte` renders explicit `loading`, `empty`, `error`, and `denied` (`401`/`403`) states with appropriate `role="status"` / `role="alert"`.
- **Tables & Lists**: `DataTable.svelte` (accessible `<caption class="sr-only">` & `<th scope="col">`), `LeadListPanel.svelte` (bounded pagination `<= 50`, stage filter, keyboard-selectable items).
- **Forms, Cards & Timeline**: `IntakeForm.svelte`, `AccessPanel.svelte`, `MaskedContactCard.svelte`, `PipelineBoard.svelte`, `TimelineComposer.svelte` (7 channels labeled `Simulated` vs `Local Sandbox` / `Native Local` / `Manual Form`).

## 4. Fixture Adapter & Privacy Safeguards
- All views default to live server-side `/api/*` proxy calls (`web/src/routes/api/[...path]/+server.ts` -> `API_INTERNAL_URL`).
- Client-side synthetic fixtures (`web/src/lib/preview/synthetic.ts`) activate **only** when the user toggles `"UI Preview: On"`, displaying an explicit warning banner.
- Raw contact identifiers are never stored in `localStorage`/`sessionStorage`, URLs, or logs; `IntakeForm.svelte` clears raw phone/email inputs immediately on submit.
