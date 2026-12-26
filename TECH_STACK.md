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
