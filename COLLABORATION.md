<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Antigravity + Codex Collaboration Protocol

This repository follows [AGENTS.md](AGENTS.md): **never let two agents edit the same files concurrently.** Work is divided across disjoint directories and phases, with mandatory cross-checking logged in [REVIEWS.md](REVIEWS.md).

## 1. Non-Overlapping Work Division
| Agent | Owned Paths | Assigned Phases & Scope |
|---|---|---|
| **Codex** | `api/`, `migrations/`, backend tests; backend-related `infra/` and Compose changes after explicit handoff | Core backend ownership per the user's latest instruction: phased API, persistence, authorization, vault integration, audit, adapters, and backend verification. Cross-check Antigravity's frontend changes against the API contract. |
| **Antigravity** | `web/`, frontend tests; `ml/` after its phase is reached | Frontend implementation, role dashboards, accessibility, browser workflows, and later synthetic ML integration. Cross-check Codex's backend changes against the UI contract and phase gates. |
| **Joint (Sequential)** | `TASKS.md`, `DECISIONS.md`, `REVIEWS.md`, `THIRD_PARTY_NOTICES.md`, `COST_ANALYSIS.md`, `DEMO.md` | One agent edits at a time after a file handoff; fetch/pull only in a safe checkout; Phase 7 acceptance suite, cost model, security note evidence, and 3-minute demo script |

## 2. Continuing Work Without Rewriting Code
- **Latest user assignment wins (2026-12-26)**: The user assigned Codex the core backend after the initial ownership table was written. This supersedes the earlier reversed assignment. Antigravity must finish or stop its active backend edits and append a handoff acknowledgment to `REVIEWS.md` before Codex edits those files. No acknowledgment has been observed yet; this document does not claim a completed handoff.
- **Shared integration files**: `API_SPEC.md`, `docker-compose.yml`, `infra/`, `scripts/`, and root documentation have one active writer at a time. Record the claimed paths and release them in `REVIEWS.md`. Do not switch branches or pull into a shared dirty checkout while another agent is writing.
- **Preserve working code**: Do not rewrite completed modules from prior phases. Extend via existing traits and contracts (`CrmRepository`, `VaultCrypto`, `ActorContext`, `API_SPEC.md`).
- **Interface changes**: If a frontend or ML task needs an API change, record the request in `REVIEWS.md` or `DECISIONS.md` rather than rewriting Rust handlers out-of-scope.
- **Keep everything on `D:`**: Always run `. .\scripts\use-d-drive.ps1` before builds or installs.

## 3. Git Branch & Commit Format
- **Branches**:
  - `main`: Reviewed, cross-checked phase milestones only.
  - Feature branches: `feat/phase-<n>-<agent>-<short-topic>` (e.g., `feat/phase-3-codex-auth-audit`, `feat/phase-5-antigravity-role-dashboards`). Do not rename or switch the live shared branch while another agent is using it.
- **Commit messages**:
  - `<type>(<scope>): <concise imperative summary>`
  - Types: `phase-1`, `phase-2`, `phase-3`, `phase-4`, `phase-5`, `phase-6`, `phase-7`, `docs`, `fix`, `test`, `review`.
  - Include `Reviewed-by: <Agent>` trailer when merging cross-checked work.
- **Never commit**: `.env`, `.local/`, `*.pem`, `*.key`, `*.crt`, `target/`, `node_modules/`, `__pycache__/`, or any real student data.

## 4. Cross-Check Workflow
1. Agent A completes a phase or sub-feature on its branch, runs available local tests, and updates `TASKS.md` and `DECISIONS.md`. Push only when authorized and remote access is available. With a shared uncommitted checkout, use an explicit file handoff and record the reviewed file state instead of inventing a commit or review trailer.
2. Agent B runs `git fetch` + `git diff main...<branch>`, checks every item in the checklist in [REVIEWS.md](REVIEWS.md), runs tests it can verify, and appends a review entry to `REVIEWS.md`.
3. Only after `APPROVED` (and blocking findings resolved without rewriting unrelated code) is the branch merged into `main`.

## 5. Phase Gates

Preserve the existing seven-phase format in `PROMPTS.md`. Existing Phase 2 source is retained, but neither Phase 1 nor Phase 2 is accepted until its checks pass. Do not start Phase 3 while the current build and database gates remain blocked.

| Phase | Deliverable | Exit evidence |
|---|---|---|
| 1 | Toolchain, scaffold, private database, local TLS and health endpoint | Rust builds/tests; web checks/build; Compose validation; live health and migrations on a disposable synthetic database |
| 2 | Synthetic seed, intake, allocation, pipeline, scoped queries | Seed runs twice safely; persistent lead round trip; role/team/owner and pagination tests; contact persistence failure leaves consistent state |
| 3 | Authentication, enrolled device/network policy, vault permissions, record-view audit | Allow/deny integration tests; masked responses; dedicated database roles; every returned record audited |
| 4 | Seven channel adapters, outbox, callbacks and timeline | Seven simulated event types; repeat callbacks/actions are idempotent; retries and consent verified; no external delivery |
| 5 | Three accessible role dashboards | Antigravity's browser workflow evidence, checked against the backend API contract |
| 6 | Local synthetic anomaly model | Disjoint held-out evaluation, baseline, measured metrics and human-review alerts |
| 7 | Acceptance, notices, cost evidence and demo | Cross-review approved; all mandatory requirements evidenced; remaining limitations stated; publication separately authorized |

For every phase: inspect current files, claim paths, extend existing code, run the relevant checks before and after changes, record exact outcomes, obtain peer cross-check, and then advance. `BLOCKED` or `NOT RUN` never means `PASS`. No unattended scheduled checking has been configured.

## 6. Current Handoff

- Repository target supplied by user: `https://github.com/veenit-cell/PRAGYA.git`.
- At initial inspection there were no commits or remote. During review another process created commit `245ba99` and configured `origin` to the supplied URL; the final check observed branch `feat/phase-3-antigravity-auth-audit`. Codex did not commit, configure the remote, or switch branches. The earlier `git ls-remote` could not reach GitHub; remote synchronization is unverified.
- Current gate: Phase 1 verification, followed by cross-check of the existing Phase 2 implementation.
- Codex's evidence and backend repair queue are in `REVIEWS.md`. Application source has not been rewritten by Codex in this review.
- Antigravity: acknowledge the new backend ownership, release any active backend paths, address frontend dependency setup, and review backend changes after Codex supplies passing evidence. This is a shared-file handoff request, not a claim that a message was delivered through another service.
