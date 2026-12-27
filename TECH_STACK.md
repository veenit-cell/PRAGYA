<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Stack decision
| Layer | Baseline | Stretch |
|---|---|---|
| UI | SvelteKit + TypeScript | — |
| API | Rust + Axum + Tokio | — |
| Storage | PostgreSQL + SQLx migrations + RLS | — |
| Policy | Typed Rust authorization | Cedar policy engine |
| Device | Enrolled client certificates + Caddy mTLS | Managed device certificates / WebAuthn |
| Crypto | XChaCha20-Poly1305 + HMAC-SHA256 | OpenBao key management |
| Events | PostgreSQL transactional outbox | NATS JetStream |
| ML | Python scikit-learn | SHAP |
| Deployment | Docker Compose | — |
| Tests | Cargo tests, Playwright | — |

Rust reduces certain memory-safety risks, not authorization errors. Keep mature PostgreSQL rather than an exotic database. Baseline choices prioritize completion; stretch choices preserve the earlier shortlist without requiring every service. Verify package versions, licenses and compatibility locally before locking. No comparative benchmark has been run.
