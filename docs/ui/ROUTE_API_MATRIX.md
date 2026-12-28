# Route-to-component-to-API audit — frontend recovery

Baseline inspected at integrated release `6503c54` and production `https://pragya-web-seven.vercel.app/` in a fresh browser.

| Existing route/link | Rendered component | Live API calls | Finding |
| --- | --- | --- | --- |
| `/` Dashboard, Leads, Pipeline, Tasks, Communications | `CounsellorView`, `LeadListPanel`, `PipelineBoard`, task form, `TimelineComposer` | `/auth/me`, `/leads`, `/leads/{id}`, `/leads/{id}/timeline`, stage/task/action mutations | Five sidebar items are anchors into one page; guest sees zero metrics and 401. |
| `/team-lead` Team | `TeamLeadView` | `/leads`, `/counsellors`, `/leads/{id}/assign` | Functional team queue, role denied without session. |
| `/manager` Reports | `ManagerView`, `RiskReviewPanel` | `/manager/analytics`, `/manager/risk`, `/manager/audit`, `/leads`, disposition mutation | Funnel, risk and audit share one long page. Device directory shown as pending because no browser enrollment API exists. |
| `/access` Settings | `AccessPanel` | `/auth/login`, `/auth/logout`, `/health`, `/ready` | Login hidden behind settings/health rather than normal landing. |
| `/intake` | `IntakeForm` | `/intake` | Public route, synthetic-only guard and masked response. |
| `/login` (recovery branch) | `AccessPanel` with login-only shell | `/auth/me`, `/auth/login` | Dedicated route added; not yet deployed. |

Production browser evidence: approved synthetic manager and counsellor login returned HTTP 200 through the ordinary site. Manager session survived reload, analytics returned HTTP 200, audit/risk rendered, and sign-out returned HTTP 204. The unauthenticated root rendered zero/401; no prominent login was present. A counsellor queue was still loading at the three-second capture, so that specific completed read is unverified in the fresh-browser session. Private screenshots are in `.local/frontend-ux-evidence`.

## Target route contracts

| Route | Component | Existing backend contract | Supported action |
| --- | --- | --- | --- |
| `/login` | `AccessPanel` | `/auth/me`, `/auth/login` | Sign in with tenant, staff, password and enrolled device token. |
| `/dashboard` | role-aware overview | `/leads`, `/manager/analytics` where authorized | Navigate to authorized modules; no fabricated totals. |
| `/leads` | scoped lead list | `/leads` | Search and stage filter loaded results, paging, open lead. |
| `/leads/[id]` | lead detail | `/leads/{id}`, `/leads/{id}/timeline` | Masked detail, tasks, stage and simulated actions as role/consent allow. |
| `/pipeline` | stage workspace | `/leads`, `/leads/{id}`, stage mutation | Valid transitions on selected scoped lead. |
| `/tasks` | follow-up workspace | `/leads`, `/leads/{id}`, task create/complete | Per-lead tasks only; no global tasks endpoint exists. |
| `/communications` | timeline workspace | `/leads`, timeline/action endpoints | Consent-gated, explicitly simulated action logging. |
| `/team` | `TeamLeadView` | `/leads`, `/counsellors`, assign mutation | Team lead/manager scope only. |
| `/analytics` | manager funnel | `/manager/analytics`, `/leads` | Server aggregate; partial fallback labeled. |
| `/risk` | `RiskReviewPanel` | `/manager/risk`, disposition mutation | Advisory event review. |
| `/audit` | manager audit view | `/manager/audit` | Bounded audit read. |
| `/settings` | session and access | `/auth/me`, `/auth/logout`, `/health`, `/ready` | Session status and logout. Device provisioning remains administrator-managed. |
| `/intake` | `IntakeForm` | `/intake` | Public synthetic inquiry form with masked result. |

The existing production-only preview toggle and preview branches must not be exposed by the release candidate. Tests may retain synthetic fixtures, but a live request failure must render an error or empty state, never fixture data.
