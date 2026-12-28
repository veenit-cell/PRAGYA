# PRAGYA — Master build orchestration

Privacy-Respecting Admissions Governance with Yield Analytics

**Target:** NOVA ’26 IIM Bangalore / TAWG Creatology EduCRM, individual 36-hour hackathon. **Workspace:** `D:\PRAGYA`. This is a build specification, not evidence of implementation. Antigravity owns frontend; Codex owns backend. The participant remains responsible for decisions, verification and submission. Confirm competition rules permit agent assistance.

## 0. Mandatory reading and operating contract
Both agents read all 20 existing Markdown files, the official EduCRM case, and this file before editing. Preserve original source materials. Official case overrides design preferences; this file overrides the earlier single-agent editing convention only by assigning disjoint ownership. Do not invent requirements, metrics, working integrations or completed tasks. Use synthetic data only. No external delivery, paid services, public deployment, destructive changes, global installations or changes to host/browser security without explicit approval. Keep large artifacts on D: where feasible; inspect disk and Docker storage first. Never expose secrets to the frontend, logs, Git or external AI. Test only the owned local environment. Record blockers rather than bypassing controls.

### Skill discovery (both agents, before implementation)
Inspect actual installed skills and MCP capabilities using the agent's native skill discovery and local configuration. Read relevant SKILL.md instructions before invocation. Check for gstack (user referred to GTACK; exact name and installation unverified). If present, use its available planning, architecture review, design review, code review, browser QA and release-readiness workflows where applicable; use actual discovered names, not guessed slash commands. Also discover relevant accessibility, frontend design, Rust, database, testing, security review, documentation and cost-analysis skills. Maintain `docs/SKILL_REGISTER.md` with name, version/source, scope, invocation and output. Do not execute unrelated skills merely to maximize count; do not install or run unreviewed remote scripts. If missing, use normal local engineering workflow and record the gap. No automatic publishing or offensive security workflows.

### Ownership and handoff
| Owner | Exclusive write scope |
|---|---|
| Codex | `backend/`, `db/`, `ml/`, `infra/`, `contracts/`, backend tests |
| Antigravity | `frontend/`, frontend tests, `docs/ui/` |
| Participant / designated integrator (Codex by default) | root Compose, README, TASKS.md, submission, integration tests, shared decision log |

Use separate branches or worktrees if supported; do not edit the same files concurrently. Codex publishes versioned OpenAPI/schema, sample masked fixtures, error/status definitions and endpoint readiness. Antigravity builds against fixtures until real endpoints pass. Contract changes require explicit handoff; frontend must not silently substitute mocks for live backend. Each phase ends with a commit or recorded diff, test evidence and a handoff in `docs/handoffs/phase-N.md`. Include owner, paths, commands, expected/actual results, blockers, next dependency. Integrator merges only after review. If Git is unavailable, record snapshots without claiming commits.

### Architecture and scope
Baseline: SvelteKit + TypeScript, Rust Axum/Tokio, PostgreSQL/SQLx/RLS, Caddy TLS and enrolled client certificates, reviewed AEAD XChaCha20-Poly1305 and keyed HMAC-SHA256, transactional outbox, local Python scikit-learn Isolation Forest, Docker Compose, Playwright. Optional only after baseline: Cedar, WebAuthn, OpenBao, NATS JetStream, SHAP. Verify versions, licenses and compatibility. Keep the database private. No custom crypto. Separate restricted public intake/callbacks from staff access. No raw contact read/export endpoint. Provider delivery necessarily discloses necessary destination data to authorized providers; do not claim absolute prevention of data leakage.

## Frozen architecture and current gate

The project lead approved and froze `P0-ARCH-1` and `P0-SEQ-1` in the shared audit record. The approved stack is SvelteKit, Rust/Axum, PostgreSQL and Caddy. The canonical order is 0 requirements/design; 1 foundation/contracts; 2 admissions; 3 security; 4 communications; 5 role integration; 6 optional advisory AI; 7 verification; 8 delivery. **Phase 0 remains BLOCKED pending independent acceptance. Do not start Phase 1 or later phase development until the auditor records explicit Phase 0 approval.** This master build's former AI/UI order is historical and superseded by P0-SEQ-1.

## Phase 0 - Requirements and design (current; BLOCKED)

Preserve all twelve official requirements, the approved architecture and ten lead conditions. Codex 1 and Antigravity must resolve current owned queue items, sign one hash-identified API contract, reconcile both dirty checkouts without losing work, and submit one narrow source revision with provenance and reproducible instructions. The auditor independently verifies snapshot integrity and fresh API/web containers, PostgreSQL, Caddy, API and browser integration. Existing preview tests remain preview evidence only. Phase 0 passes only when the auditor records approval.

## Phase 1 — Foundation and contract (hours 0–2)
**Codex prompt:** Inspect repository, disk, installed Rust/Node/Python/Docker/Git, available skills and ports. Create minimal modular backend, migration runner, health/readiness endpoints, private database and local Compose configuration. Publish OpenAPI for all routes in API_SPEC.md, typed errors, role/channel/stage enums, masked examples, pagination, session and simulation semantics. Provide .env.example without secrets, lockfiles, reproducible commands and architecture draft. Establish separate database roles and migration owner. No public DB binding.

**Antigravity prompt:** Read contract and UI_UX.md. Create SvelteKit shell, accessible design tokens, responsive navigation, reusable form/table/timeline/status components and local fixture adapter. Design a professional admissions workspace, not a security dashboard. Provide desktop and mobile layout, loading/empty/error/denied states, keyboard focus, contrast and reduced motion. Mark fixture mode visibly. Do not implement security in UI as substitute for server checks.

**Gate:** Local health and migration pass; frontend typecheck/build passes; contract and fixture review complete; no secrets tracked. Record exact commands and actual results.

## Phase 2 — Admissions core (hours 2–6)
**Codex prompt:** Implement versioned migrations and synthetic seed for users, devices, sessions, leads, student_pii, interactions, outbox, audit_events, risk_events, consent and tasks. Implement restricted lead intake, validation, duplicate review, deterministic allocation, role/tenant/team ownership, counselling stages and transitions, follow-up tasks and scoped aggregates. Use transactional writes and UTC timestamps. Provide bounded list/detail, stage and assignment APIs. Never expose raw contacts even in temporary fixtures. Keep unfinished staff routes inaccessible until security gate.

**Antigravity prompt:** Build intake, assigned lead list, search/filter/pagination, lead detail, pipeline board with keyboard alternative, assignment and follow-up forms. Show masked contacts, source, programme, stage, owner and task status. Build counsellor, team lead and manager navigation with role-specific actions. Use contract fixtures only until authorized APIs are ready.

**Gate:** Synthetic lead persists, allocation and transition rules work, duplicate/invalid inputs handled, role scoping verified, UI workflows demonstrated without fake production claims.

## Phase 3 — Privacy and access boundary (hours 6–12)
**Codex prompt:** Implement the defensive controls in SECURITY.md and CRYPTOGRAPHY.md using maintained libraries and documented configuration: authenticated sessions, enrolled/revocable device credentials, approved office network checks at trusted ingress, deny-by-default authorization for every staff request, RLS as defense in depth, secure cookies and CSRF protection. Keep vault access separate from CRM reads; encrypt contact fields, protect keys outside Git/database, version keys and use keyed matching tokens. Return masked fields only. Audit each returned record including lists, protect audit storage and verify tamper-evident chain. Bound pagination and aggregate read volume; omit bulk export. Review error/log/cache handling and backup/key recovery design. Test approved and denied cases using local synthetic fixtures only. Clearly distinguish actual network/device enforcement from simulation; never treat a browser flag as device attestation.

**Antigravity prompt:** Implement login, access-denied and expired-session states, masked contact cards, authorized action affordances, manager device status and audit views. Do not store sensitive data in browser storage, URLs or analytics. Do not expose raw destination fields or copy/export controls. Handle server denial and revocation gracefully. Verify UI behavior against backend contract.

**Gate:** Registered device + approved network allowed; unregistered/revoked or wrong network denied; unauthorized ownership/team/tenant denied; contacts masked across responses and logs; every returned record audited; bulk export unavailable. Record actual local evidence. Do not claim screenshots/manual transcription impossible or legal compliance certified.

## Phase 4 — Unified communications (hours 12–22)
**Codex prompt:** Implement one gateway and normalized interaction model with lead ID, channel, direction, timestamp, status, provider reference and redacted summary. Authorized outbound actions resolve destination internally, check applicable consent, use transactional outbox, bounded retries and idempotency. Restrict callbacks, validate authenticity for configured providers, handle duplicates and ambiguous matches. Implement all seven adapters below; default to local simulations/sandbox. No real messages or calls without approval. Record each adapter's actual capability and provider prerequisites.

| Channel | Required local demonstration |
|---|---|
| Call | simulated initiation and lifecycle/status |
| WhatsApp | simulated inbound/outbound and delivery status |
| SMS | simulated inbound/outbound and delivery status |
| Email | local sandbox send/receive events |
| Web chat | native local conversation and timeline event |
| Video | local meeting/event/link workflow, label simulated if not live |
| Walk-in | manual interaction entry with notes |

**Antigravity prompt:** Build a single communication composer, seven channel selectors, consent/availability states, status feedback, chronological timeline, channel filters, inbound/outbound distinction, retry/error states and walk-in form. Use explicit simulation badges and never imply delivery when only a local event exists. Provide one coherent lead journey without switching tools.

**Gate:** Seven channels converge on one synthetic lead timeline; duplicates do not duplicate events; unauthorized actions denied; raw contacts absent from staff responses; status and failures correctly displayed. Live provider gaps remain visible and are potential judging limitations.

## Phase 5 - Role integration (after Phase 4)
**Antigravity prompt:** Replace fixtures with verified APIs, retain fixture mode only as explicit demo fallback. Finish counsellor dashboard (assigned leads, tasks, pipeline, composer), team lead dashboard (queue, allocation, team follow-ups), manager dashboard (funnel, devices, audit, risk). Implement meaningful analytics from actual seeded records. Review consistency, accessibility, responsive layouts, error recovery, keyboard navigation and usability. Use discovered design/browser QA skills. Capture actual screenshots of working UI.

**Codex prompt:** Stabilize contracts, validate aggregates and authorization, resolve integration errors, verify health/readiness and local deployment. Review performance of bounded queries and audit writes using synthetic data. Keep optional infrastructure out unless all mandatory gates pass.

**Gate:** All three roles complete end-to-end workflows using real local backend; no silent mocks; record task completion time and errors for capture, communication and follow-up; UI screenshots and limitations recorded.


## Phase 6 - Optional advisory AI (conditional; only after P0-018 acceptance)
**Codex prompt:** Build local synthetic activity generator and Isolation Forest workflow as specified in AI_ENGINE.md. Use record-view counts, denied actions, failed access, off-hours and new-device signals; avoid raw student identifiers. Separate training/validation/held-out sessions, fit on normal training examples, tune only on validation, compare with simple rules. Record seed, model version, threshold, sample counts, precision, recall and false-positive rate from actual runs. Produce feature-deviation explanations and advisory alerts; SHAP optional if validated. No automatic punishment or student scoring. Publish manager risk API and disposition workflow.

**Antigravity prompt:** Build manager risk queue, explanation panel, event context, model/version labels, review/disposition controls and measured evaluation summary. Avoid alarmist language and invented charts. Distinguish synthetic evaluation from production effectiveness.

**Gate:** This optional phase remains blocked until the independent auditor accepts the synthetic dataset, privacy, DB integrity and reproducibility prerequisites in P0-018. Keep essential CRM independent of the model. If later authorized and retained, require reproducible held-out evaluation, actual metrics, explainable alerts, human review and scoped access. If the model fails, show rules-only fallback honestly.


## Phase 7 — Verification and hardening (hours 28–32)
Both agents run relevant local test suites and discovered review skills. Codex owns server and integration checks; Antigravity owns Playwright and accessibility. Integrator records commit/date/command/expected/actual/pass/fail and retest in `docs/EVIDENCE.md`. Review dependency licenses, lockfiles, secret handling, backup/restore and clean setup. No external targets or unapproved deployment.

| Acceptance case | Evidence owner |
|---|---|
| Approved device/network; denied unregistered/revoked/wrong network | Codex |
| Counsellor ownership, team scope, manager scope, tenant isolation | Codex |
| Masking across API, timeline, errors, logs and browser storage | Both |
| No bulk export; bounded lists and read limits | Codex |
| Record-level audit for detail and list; local tamper fixture detected | Codex |
| Seven channels, consent, statuses, duplicate event handling | Both |
| Intake, allocation, stage transition, follow-up | Both |
| Three role views and denied/expired sessions | Both |
| AI held-out metrics and review disposition | Both |
| Keyboard, contrast, responsive, empty/loading/error states | Antigravity |
| Reproducible seed, migration, restart, backup/restore | Codex |
| Usability task timings and cost assumptions | Both |

Use failure results to prioritize fixes; rerun affected tests. Do not mark unexecuted tests passed. Do not weaken access controls to make demos work. Hash chains are tamper-evident, not immutable; external anchoring and production device lifecycle remain limitations unless actually implemented.

## Phase 8 — Submission and judging (hours 32–36)
**Codex prompt:** Prepare repository README with exact verified setup, architecture diagram with trust boundaries, synthetic seed instructions, one-page security note with controls/evidence/limitations, third-party notices, and cost-per-counsellor-seat monthly INR sheet. Model fixed infrastructure, operations, licenses, usage (voice, SMS, WhatsApp, email), storage, backups, taxes and 10/25/50/100 seat scenarios. Formula `(F + O + U)/N + L`; cite dated actual quotes where available and label estimates. Local demo cost is not production cost. Official cost score `15 × lowest comparable cost / ours`; do not invent competitor cost or score. Record unverified TAWG comparison and ownership terms.

**Antigravity prompt:** Prepare polished demo flow and actual UI captures. Record or help participant record a three-minute video using working features: 0:00–0:20 problem; 0:20–0:55 intake/allocation/pipeline; 0:55–1:30 masked communication and seven-channel timeline; 1:30–2:05 device/network denial and audit; 2:05–2:30 AI alert and measured metrics; 2:30–3:00 cost and limitations. Prepare local fallback recording and Q&A. Do not publish without approval.

**Final rubric:** security 30; unified communications 25; UI 15; ease of use 15; cost 15. Compare against TAWG demo only if actually available. Finalists demo Dec 28, 2026, 6–8:30 PM IST on Microsoft Teams per case. All submitted code becomes TAWG property per case; review third-party licensing and submission terms before submitting.

## Final release checklist (participant approval required)
- [ ] Git repo with README, architecture diagram, reproducible synthetic seed
- [ ] Office device and office network enforcement, masking, no bulk export, every view logged
- [ ] Calls, WhatsApp, SMS, email, web chat, video, walk-ins in one timeline/gateway; simulation limitations disclosed
- [ ] Lead capture, allocation, counselling pipeline, three role views
- [ ] One-page security note, monthly INR per-seat cost sheet, three-minute video
- [ ] Actual test evidence, skill register, handoffs, decision log, dependency/license notices
- [ ] AI evaluation and advisory review; no fabricated results
- [ ] Clean local setup, no real student data/secrets, no unauthorized external delivery
- [ ] Participant reviewed all gaps and approved submission

## Execution prompts to start now
**Paste into Codex:** Read PRAGYA_MASTER_BUILD.md and all existing project Markdown files. Follow the current shared audit queue. Phase 0 is BLOCKED; do not begin Phase 1 or later development before explicit auditor approval.

**Paste into Antigravity:** Read PRAGYA_MASTER_BUILD.md and all existing project Markdown files. Follow the current shared audit queue. Phase 0 is BLOCKED; do not begin Phase 1 or later development before explicit auditor approval.

**After each gate:** Only the auditor records acceptance for the current phase. Builders must not proceed past a blocked gate; the lead explicitly approves any material architecture change. If behind schedule, drop optional Cedar/NATS/OpenBao/SHAP first; reserve final four hours for submission. Mandatory gaps must be reported, not hidden. This plan covers the supplied case requirements but cannot guarantee implementation success, live provider availability, or competition outcome.
