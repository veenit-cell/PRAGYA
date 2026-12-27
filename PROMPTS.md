<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Antigravity / Codex phase prompts
Paste one prompt at a time after opening the project folder. For every phase: read AGENTS.md, inspect current files, implement only the stated scope, run relevant local tests, update TASKS.md, report blockers and stop for review.

1. Initialize Rust/Axum, SvelteKit, PostgreSQL and Compose skeleton. Check installed tools and disk space; create health endpoint, migrations and local setup instructions. Do not install global tools without approval.
2. Implement synthetic lead capture, deterministic seed, allocation, pipeline and role-scoped queries according to DATABASE.md.
3. Implement authentication, enrolled-device and approved-network policy, masked contact vault and audit logging according to SECURITY.md. Verify denial and masking in local integration tests.
4. Implement common channel adapter interface, transactional outbox, seven event types and timeline. Use local simulations unless explicitly approved credentials exist.
5. Implement role dashboards and accessible UI; verify workflows using Playwright.
6. Train local Isolation Forest on synthetic activity and evaluate on separate held-out sessions; show measured metrics and human-review alerts.
7. Run full local acceptance suite; document limitations, dependency licenses, cost assumptions and demo script. Do not publish or send messages.

