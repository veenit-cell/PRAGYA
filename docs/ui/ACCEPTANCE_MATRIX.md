# Frontend recovery acceptance matrix

Candidate: `feat/frontend-ux-recovery` commit `7772aaad023597d4033dd21849a9ff7330f3eef3` from integrated release `6503c54`. Draft PR #2 and the existing `pragya-web` Git preview deployment `7t2eyUXfdXApvjnD28gRL4HqyXtk` are available for review. This runner is redirected to Vercel SSO on the preview, so ordinary-browser live acceptance is pending authorized preview access. Production remains at the accepted release. Current browser tests use isolated API stubs; they verify route wiring and rendering, not production persistence or security behavior.

| Route | Distinct UI | API integration | Working actions | Authentication | Test result |
| --- | --- | --- | --- | --- | --- |
| `/login` | Dedicated sign-in form | `GET /auth/me`, `POST /auth/login` | Field validation and 403 error shown; live login on this branch pending preview | Public entry, redirects signed-in users by role | Local stubbed desktop/mobile browser PASS; live preview pending |
| `/dashboard` | Role overview with server-derived counts | `GET /leads` or manager analytics | Navigation; no mutation | Staff guard | Local stubbed route PASS; live preview pending |
| `/leads` | Searchable scoped queue | `GET /leads` | Search, stage filter, paging, open detail | Staff guard | Local stubbed route PASS; live persistence pending |
| `/leads/[id]` | Masked lead, stage, tasks and timeline | `GET /leads/{id}`, timeline; stage/task/action mutations | Open detail via list tested; mutations unverified on branch | Staff guard and backend scope | Local stubbed navigation PASS; live actions pending |
| `/pipeline` | Lead selection and stage board | Scoped leads/detail, stage mutation | Stage action wired; persistence pending | Staff guard and backend scope | Local stubbed route PASS; live action pending |
| `/tasks` | Per-lead follow-up workspace | Scoped leads/detail, task create/complete | Forms wired; persistence pending | Staff guard and backend scope | Local stubbed route PASS; live action pending |
| `/communications` | Per-lead timeline/composer | Scoped leads, timeline, simulated action | Timeline read wired. Action disabled while consent cannot be verified from API | Staff guard and backend consent | Local stubbed route PASS; backend consent read contract pending |
| `/team` | Team queue and assignment | Scoped leads, counsellor directory, assign mutation | Assignment wired; persistence pending | Manager/team lead only | Route exists; live action pending |
| `/analytics` | Manager aggregate funnel | Manager analytics and bounded leads | Refresh | Manager only | Local stubbed desktop/mobile route PASS; live pending |
| `/risk` | Explainable advisory events | Manager risk and disposition mutation | Disposition wired; persistence pending | Manager only | Local stubbed desktop/mobile route PASS; live pending |
| `/audit` | Bounded audit ledger | Manager audit | Read/refresh | Manager only | Local stubbed desktop/mobile route PASS; live pending |
| `/settings` | Session/access state and sign-out | Auth logout, health, readiness | Logout wired; live cookie invalidation pending | Staff guard | Local stubbed route PASS; live preview pending |
| `/intake` | Public inquiry form | `POST /intake` | Existing production live intake was previously verified; branch regression pending | Public | Current branch build PASS; live preview pending |

Legacy `/access`, `/manager` and `/team-lead` redirect to canonical routes. Local production build passed; Svelte diagnostics reported 0 errors and 0 warnings; full Node tests passed 28/28; stubbed desktop/mobile route/auth browser tests passed 8/8. No route is marked live-complete in this branch. The existing production URLs and database have not been changed.
