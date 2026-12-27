<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# API contract
The [OpenAPI 3.1 contract](contracts/openapi.json) is contract revision `P0-009-2026-12-27-1` (candidate SHA-256 `312edddeacc48e102c96e383eebaa8d2449f048e91874a4a64ea283abe173f4a`) for cross-owner review. It documents Phase 1 through Phase 6 operations while preserving planned/unverified status; it is not evidence that every route is implemented. Antigravity can use the [masked lead list fixture](contracts/fixtures/masked-lead-list.json) with its explicit preview mode. `x-pragya-readiness` records whether an operation is planned or present in source and awaiting runtime verification. Browser calls use the same-origin `/api` prefix.

All staff routes require authenticated, authorized device/network context. Return structured errors without sensitive values.
| Method | Route | Purpose |
|---|---|---|
| GET | /health | Service status and optional database connectivity |
| GET | /ready | Check the configured CRM database and presence of the core schema |
| POST | /auth/login | Establish staff session (planned Phase 3) |
| POST | /auth/logout | Invalidate server-side session (planned Phase 3) |
| POST | /intake | Restricted public lead creation |
| GET | /leads | Scoped, bounded masked list |
| GET | /leads/{id} | Masked detail and audit |
| PATCH | /leads/{id}/stage | Authorized pipeline update |
| POST | /leads/{id}/assign | Team lead/manager assignment |
| POST | /leads/{id}/duplicate-review | Same-tenant manager clears a possible duplicate flag; no merge or delete |
| POST | /leads/{id}/tasks | Create a due-dated follow-up assigned to the lead owner |
| POST | /leads/{id}/tasks/{task_id}/complete | Complete a scoped follow-up idempotently |
| GET | /leads/{id}/timeline | Redacted interactions |
| POST | /leads/{id}/actions | Authorized channel action |
| POST | /callbacks/{channel} | Authenticated provider event |
| GET | /manager/audit | Scoped audit view |
| GET | /manager/risk | Human-review alerts |
| PATCH | /manager/risk/{id} | Manager disposition of an advisory event (planned conditional Phase 6) |

Use request validation, bounded pagination, idempotency for delivery actions and explicit simulation status. No plaintext contact read or bulk export route.

Staff CRM handlers are in source and deny access by default pending Phase 3 session and device enforcement. Login, audit, risk, timeline, actions and callbacks are planned contracts. A preview interaction cannot confirm delivery to a provider. The server defaults to 20 leads per page and accepts limits from 1 through 50. Application errors have `error` and `message` fields. Framework-level input rejections can use plain text, which the current frontend client surfaces as an HTTP error. Staff mutations require the `pragya_session` cookie and session-bound `x-csrf-token`; the browser proxy exposes backend paths under `/api`. Caddy validates browser Origin before proxying. Session cookie/CSRF enforcement is planned Phase 3 work; this contract is not a runtime claim.

Phase 2 duplicate review: the incoming lead is flagged when its sealed contact tokens match an existing contact in the same tenant. Public intake still returns only a masked lead. `GET /leads/{id}` includes the optional `duplicate_review_pending` boolean for managers; it is omitted for other staff. Manager clearance is idempotent and returns 204. Development actor headers remain isolated to explicit local test runs until Phase 3 authentication is implemented.

Phase 2 follow-ups: `POST /leads/{id}/tasks` accepts a nonblank title (at most 120 characters) and future `due_at` timestamp. The lead must have an owner. Accessible staff may create and complete tasks under the lead; current lead scope is checked on every action. Open tasks transfer to a new owner when the lead is reassigned. Completion returns 204 and is idempotent for already completed tasks; a cancelled task returns 422. The lead detail `open_tasks` list omits completed tasks. These staff handlers still require Phase 3 session and device enforcement before use outside the isolated development context.


The Phase 2 task-write decision is explicit: `POST /leads/{id}/tasks` and `POST /leads/{id}/tasks/{task_id}/complete` are included as Phase 2 contract surface. Their current source status is `implemented-unverified-phase-2-gated`; Phase 2 is not approved or underway. The login/logout and risk-disposition routes are planned later-phase operations. All contract areas remain subject to Antigravity sign-off of the exact hash and Codex 2 independent verification.
