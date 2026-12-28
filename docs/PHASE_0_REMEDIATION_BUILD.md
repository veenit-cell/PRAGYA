# Phase 0 remediation build instructions

This file records the dependency and command baseline for the cross-checkout remediation. It is a build recipe, not Phase 0 acceptance. The exact Git commit SHA, parent and source-to-evidence mapping must be recorded in the shared `BUILDER_RESPONSES.md` after Codex 1 and Antigravity agree on the tree. Phase 0 remains blocked until Codex 2 independently verifies it.

## Dependency versions

- API: `api/Cargo.lock` is authoritative; use `--locked`. Direct locked versions include Axum 0.8.9, SQLx 0.8.6, Tokio 1.55.0, Serde 1.0.230 and UUID 1.30.0. The complete transitive graph is in the lockfile.
- Web: use `web/package-lock.json` with `npm ci`. Direct versions: Node container `node:24-slim`; SvelteKit 3.7.0; Svelte 5.63.0; adapter-node 6.0.7; Vite 8.4.6; TypeScript 6.0.3; svelte-check 4.8.2; Playwright 1.66.1.
- Database and ingress images in Compose: PostgreSQL `16.6-alpine`; Caddy `2.8.4-alpine`. API build image is `rust:1.100.1-slim-bookworm` and runtime is `debian:bookworm-slim`.

## Local source checks (PowerShell, from repository root)

```powershell
. .\scripts\use-d-drive.ps1
cargo test --manifest-path api\Cargo.toml --locked
cargo build --manifest-path api\Cargo.toml --locked --release
Push-Location web
npm.cmd ci
npm.cmd run check
npm.cmd run build
node --test --test-isolation=none tests\ui-contracts.test.mjs tests\ssr-and-a11y.test.mjs tests\unit-logic.test.mjs
.\node_modules\.bin\playwright.cmd test --workers=1
Pop-Location
docker compose config --quiet
```

Browser tests above run the explicitly labeled synthetic-preview UI workflows. They do not prove live API, PostgreSQL or Caddy integration.

## Fresh container and integration review (auditor-owned)

From a clean checkout/export of the exact submitted commit, with an isolated synthetic-only environment and fresh disposable database volume:

```powershell
docker compose config --quiet
docker compose build --no-cache api web
docker compose up --detach --wait
# Run the independent auditor's PostgreSQL, Caddy/API route, access-denial,
# masked intake persistence, browser-through-Caddy and evidence-integrity matrix.
docker compose down --volumes
```

Do not use real student data, provider destinations or cached application images as current-source proof. Preserve logs and image/source hashes in auditor-owned evidence. A failed or unavailable command remains FAIL or BLOCKED with its exact reason; no builder may close its finding.
