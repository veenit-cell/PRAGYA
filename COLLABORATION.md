# Antigravity + Codex Collaboration Protocol

This repository follows [AGENTS.md](AGENTS.md): **never let two agents edit the same files concurrently.** Work is divided across disjoint directories and phases, with mandatory cross-checking logged in [REVIEWS.md](REVIEWS.md).

## 1. Non-Overlapping Work Division
| Agent | Owned Paths | Assigned Phases & Scope |
|---|---|---|
| **Antigravity** | `api/`, `migrations/`, `infra/`, `docker-compose.yml`, `scripts/` | **Phases 1–2** (skeleton, migrations, seed, intake, allocation, pipeline, role scoping); **Phase 3** (auth, enrolled-device mTLS, approved-network policy, vault decryption gateway, tamper-evident audit hash-chain); **Phase 4** (seven channel adapters, transactional outbox, callbacks, unified timeline) |
| **Codex** | `web/`, `ml/`, `tests/` (Playwright E2E) | **Phase 5** (Counsellor, Team Lead, Manager dashboards in SvelteKit + Playwright E2E workflows consuming `API_SPEC.md`); **Phase 6** (synthetic session generator, Isolation Forest training/evaluation, rule baseline, advisory manager alerts in `ml/`) |
| **Joint (Sequential)** | `TASKS.md`, `DECISIONS.md`, `REVIEWS.md`, `THIRD_PARTY_NOTICES.md`, `COST_ANALYSIS.md`, `DEMO.md` | One agent edits at a time after `git pull`; Phase 7 acceptance suite, cost model, security note evidence, and 3-minute demo script |

## 2. Continuing Work Without Rewriting Code
- **Preserve working code**: Do not rewrite completed modules from prior phases. Extend via existing traits and contracts (`CrmRepository`, `VaultCrypto`, `ActorContext`, `API_SPEC.md`).
- **Interface changes**: If a frontend or ML task needs an API change, record the request in `REVIEWS.md` or `DECISIONS.md` rather than rewriting Rust handlers out-of-scope.
- **Keep everything on `D:`**: Always run `. .\scripts\use-d-drive.ps1` before builds or installs.

## 3. Git Branch & Commit Format
- **Branches**:
  - `main`: Reviewed, cross-checked phase milestones only.
  - Feature branches: `feat/phase-<n>-<agent>-<short-topic>` (e.g., `feat/phase-3-antigravity-auth-audit`, `feat/phase-5-codex-role-dashboards`).
- **Commit messages**:
  - `<type>(<scope>): <concise imperative summary>`
  - Types: `phase-1`, `phase-2`, `phase-3`, `phase-4`, `phase-5`, `phase-6`, `phase-7`, `docs`, `fix`, `test`, `review`.
  - Include `Reviewed-by: <Agent>` trailer when merging cross-checked work.
- **Never commit**: `.env`, `.local/`, `*.pem`, `*.key`, `*.crt`, `target/`, `node_modules/`, `__pycache__/`, or any real student data.

## 4. Cross-Check Workflow
1. Agent A completes a phase or sub-feature on its branch, runs available local tests, updates `TASKS.md` and `DECISIONS.md`, and pushes the branch.
2. Agent B runs `git fetch` + `git diff main...<branch>`, checks every item in the checklist in [REVIEWS.md](REVIEWS.md), runs tests it can verify, and appends a review entry to `REVIEWS.md`.
3. Only after `APPROVED` (and blocking findings resolved without rewriting unrelated code) is the branch merged into `main`.
