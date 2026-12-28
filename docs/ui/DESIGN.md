# `PRAGYA CRM` Design System Specification (`DESIGN.md`)

## 2026-12-28 frontend recovery revision

The Stitch risk screen is the visual reference for this recovery branch: midnight navy navigation (`#0F172A`), indigo actions (`#4338CA`), a cool off-white workspace, white bordered surfaces, compact typography, and restrained spacing. These tokens apply across the SvelteKit shell, forms, tables, lead/task cards, analytics, team and risk pages. Keep the interface an admissions workspace rather than a security console. Stitch's named staff, trend, severity and session totals are not backend fields and are omitted. Risk summaries use only the returned event page, the score is displayed as a count of triggered rules, and rule explanations are read from the event payload. A dedicated responsive `/login` remains the staff entry; protected routes keep server authentication and role checks. No synthetic metric is substituted for a failed live request. The production release remains unchanged until owner preview review.

Synthesized for Svelte 5 + SvelteKit 2 + vanilla CSS (`web/src/app.css`) following `UI_UX.md`, `ARCHITECTURE.md`, and `AGENTS.md` (calm desktop-first admissions workspace, WCAG AA `>= 4.5:1` contrast, zero raw PII exposure).

---

## 1. Layout Shell & Navigation

- **Sidebar (`240px` fixed-rail on desktop, collapsible to `72px`)**: Dark Slate (`#0F172A`) background with `#CBD5E1` navigation items, active Indigo (`#6366F1`) pill, `PRAGYA` logo lockup, links (`Dashboard`, `Leads`, `Pipeline`, `Tasks`, `Communications`, `Team`, `Reports · Manager`, `Settings · Access & Health`), and bottom user/session footer card. Collapses below `900px` with drawer trigger and fixed mobile bottom nav (`Dashboard`, `Team`, `Manager`, `Intake`, `Access & Health`).
- **Top Bar**: Displays current workspace title, session boundary pill, quick-filter search input (`Quick filter loaded leads`), real `Notices` popover (no fake alerts), `UI Preview: Off/On` toggle, and one primary `+ New Lead` CTA (`#6366F1`).
- **Main Content**: Centered container capped at `max-width: 1440px` on `#F8FAFC` background with white (`#FFFFFF`) `rounded-2xl` (`16px` radius) soft-shadow cards (`--shadow-sm`) and `1px solid #E2E8F0` borders. No glassmorphism or decorative gradients.

---

## 2. Color & Contrast Tokens (`web/src/app.css`)

| Token | Hex | Semantic Role |
|---|---|---|
| `--primary` | `#6366F1` | Primary CTAs, active sidebar pill, selected cards, focus ring accent |
| `--primary-hover` | `#4F46E5` | Primary button hover state |
| `--accent` | `#06B6D4` | Secondary cyan highlights and badge accent (`--cyan-soft`) |
| `--bg` | `#F8FAFC` | Workspace page ground |
| `--card` | `#FFFFFF` | Card, table, modal, and top bar surfaces |
| `--sidebar` | `#0F172A` | Navigation sidebar surface |
| `--sidebar-text` | `#CBD5E1` | Default sidebar link text |
| `--text` | `#0F172A` | Primary body copy and headings |
| `--muted` | `#64748B` | Captions, metadata, helper labels |
| `--border` | `#E2E8F0` | Card edges, dividers, input borders |
| `--success` | `#22C55E` | Positive status (`--ok` `#15803D` on `--ok-soft` `#DCFCE7` for WCAG AA text contrast) |
| `--warning` | `#F59E0B` | Pending / preview notice (`--warn` `#92400E` on `--warn-soft` `#FEF3C7`) |
| `--danger` | `#EF4444` | Denials / errors (`--err` `#B91C1C` on `--err-soft` `#FEE2E2`) |

**Rule**: Status chips use soft tinted backgrounds (`--ok-soft`, `--warn-soft`, `--err-soft`, `--primary-soft`, `--cyan-soft`) paired with dark legible text — never neon fills or color-only indicators.

---

## 3. Typography & Component Primitives

- **Font Family**: `'Inter', system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif` (plus `ui-monospace` + `tabular-nums` for opaque UUIDs, masked phone/email strings, timestamps, and hashes).
- **Hierarchy**:
  - Page `h1`: `24px` (`1.5rem`), weight `600`, tight tracking (`-0.02em`).
  - Body text: `14px` (`0.875rem`), `line-height: 1.5`.
  - Small / muted text (`.small-muted`): `12px` (`0.75rem`), `#64748B`.
- **Controls**: Buttons (`min-height: 40px`, `border-radius: 12px` `rounded-xl`) and form inputs/selects (`height: 40px`, `border-radius: 10px`, indigo `0 0 0 3px rgba(99, 102, 241, 0.2)` focus ring) with labels placed consistently above inputs.
- **Tables & States**: Sticky table headers (`thead th`) + `#F8FAFC` row hover (`DataTable.svelte`, `ManagerView.svelte`), loading skeletons and error retry actions (`StatusState.svelte`), toast stack (`workspace.svelte.ts` / `+layout.svelte`), and accessible `alertdialog` confirmation modal (`ConfirmModal.svelte`) on `Closed Lost` and `Sign Out`.

---

## 4. Motion & Reduced-Motion Safety

- Transitions and loading skeleton pulse animations remain minimal and honor `@media (prefers-reduced-motion: reduce)` (`animation: none; transition: none; transform: none;`).

---

## 5. Screen Verification Status
- `/` (`Dashboard & Counsellor`), `/team-lead` (`Team Queue`), `/manager` (`Reports & Manager`), `/intake` (`Public Lead Intake`), `/access` (`Settings & Access Gate`): Redesigned on the `#6366F1` light workspace + `#0F172A` sidebar system without altering `web/src/lib/api/client.ts` backend contracts or Phase 0–5 API boundaries. Live API/Caddy integration remains gated on Phase 0 `P0-020-BE` / `PHASE_0_INTEGRATION_SCOPE.md`.
