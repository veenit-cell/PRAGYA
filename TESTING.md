<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Acceptance tests
Run only against owned local synthetic environment. Record date, commit, command, expected result and observed result.
- Registered device and approved network: permitted scoped access.
- Unregistered/revoked device or unapproved network: denied.
- Counsellor cannot access another owner's lead; team lead limited to team.
- Masked API responses, timeline, logs and browser storage contain no raw contacts.
- Bulk export unavailable; bounded list policy enforced; every returned record audited.
- Seven channel event types converge on one lead; duplicate callbacks do not duplicate events.
- Lead capture, allocation, stage changes and three role views work.
- Audit verifier detects modification of a local test fixture; document chain limitations.
- ML held-out metrics and baseline recorded; no invented results.
- Playwright verifies main workflows; record failures and retest.

The original planning statement that no tests had run is superseded. In the current `D:/codex/PRAGYA` working checkout on 2026-12-27, `cargo test --manifest-path api/Cargo.toml --locked --offline -j 3` passed 10 Rust tests, `cargo build --manifest-path api/Cargo.toml --locked --offline -j 3` passed, `node --test web/tests/ui-contracts.test.mjs` passed 5 tests, and `python -B scripts/test/phase2-integration-smoke.py` passed on fresh disposable PostgreSQL 16.16 with default roles. The same synthetic workflow with custom role names passed via `python -B scripts/test/phase0-custom-roles-smoke.py`. Both database runs stopped their temporary services. The tests use the local D-drive portable toolchain described in [the evidence ledger](docs/EVIDENCE.md).

The auditor's first UI suite result in `D:/PRAGYA/PRAGYA` had 9 passes and 1 failure; that is historical. Its later [independent retest](../../PRAGYA/PRAGYA/PRAGYA_AUDIT_V2/audit/PHASE_0_RETEST.md) passed 14 tests and closed P0-004, while P0-001 closed after the official case was recovered. The auditor also [verified the P0-007-BE routing component](../../PRAGYA/PRAGYA/PRAGYA_AUDIT_V2/audit/INTAKE_ROUTING_VERIFICATION.md) at its recorded source hash. The builder and audit working trees differ. Consult the current [task queue](../../PRAGYA/PRAGYA/PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md) and [phase approvals](../../PRAGYA/PRAGYA/PRAGYA_AUDIT_V2/audit/PHASE_APPROVALS.md) for authoritative live status. Phase 0 remains blocked and later phases are unreviewed. Browser acceptance, base Compose without test overrides, staff authentication/device controls and production readiness remain unverified.
