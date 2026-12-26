# Antigravity / Codex phase prompts
Paste one prompt at a time after opening the project folder. For every phase: read AGENTS.md, inspect current files, implement only the stated scope, run relevant local tests, update TASKS.md, report blockers and stop for review.

1. Initialize Rust/Axum, SvelteKit, PostgreSQL and Compose skeleton. Check installed tools and disk space; create health endpoint, migrations and local setup instructions. Do not install global tools without approval.
2. Implement synthetic lead capture, deterministic seed, allocation, pipeline and role-scoped queries according to DATABASE.md.
3. Implement authentication, enrolled-device and approved-network policy, masked contact vault and audit logging according to SECURITY.md. Verify denial and masking in local integration tests.
4. Implement common channel adapter interface, transactional outbox, seven event types and timeline. Use local simulations unless explicitly approved credentials exist.
5. Implement role dashboards and accessible UI; verify workflows using Playwright.
6. Train local Isolation Forest on synthetic activity and evaluate on separate held-out sessions; show measured metrics and human-review alerts.
7. Run full local acceptance suite; document limitations, dependency licenses, cost assumptions and demo script. Do not publish or send messages.

