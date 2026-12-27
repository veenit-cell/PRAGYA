<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# Local Setup Instructions (Windows 11, D: Drive)

## 1. Prerequisites & Disk Space Check
The 2026-12-26 planning check recorded 113.27 GB free on D: and 1.38 GB free on C:. Those figures are historical, not current capacity measurements. Keep toolchains, caches and test data on D: where feasible; check current free space before large builds.

Before running local installs or builds in a PowerShell session, load the D-drive session script so `CARGO_HOME`, `RUSTUP_HOME`, `npm_config_cache`, `PIP_CACHE_DIR`, `PLAYWRIGHT_BROWSERS_PATH`, `TEMP`, and `TMP` all point to `D:\`:
```powershell
. .\scripts\use-d-drive.ps1
```
`web/.npmrc` pins the npm cache for this checkout to `D:/codex/PRAGYA/.local/npm-cache`; update that file if the checkout moves again.

Local verification status as of 2026-12-27 in `D:/codex/PRAGYA`:
- Portable Rust 1.101 GNU toolchain and build cache live under `.local/` on D:. `cargo fmt` is not installed in that toolchain.
- Docker Desktop 29.10.2 CLI is available to the local user, with its WSL data on D:. The Docker Desktop executable can remain on C: as approved by the user.
- Portable PostgreSQL 16.16 binaries and the D-drive Rust/GNU toolchain are used for isolated synthetic tests. The isolated Phase 1 Compose demo has also run.
- Node, npm, Python and Git are installed. See `docs/EVIDENCE.md` for commands and the current audit gate. Tool availability in a sandboxed shell may differ from the local user session.

## 2. Environment Configuration
1. Copy `.env.example` to `.env`:
   ```powershell
   Copy-Item .env.example .env
   ```
2. Replace every `CHANGE_ME_*` value in `.env` with unique local development credentials (never commit `.env`).

## 3. Running with Docker Compose

The base Compose file without local test overrides has not passed the current audit gate. The following is a setup procedure, not an approved-phase result; see `docs/EVIDENCE.md` for the isolated verified configuration.
```powershell
# Start private PostgreSQL, run migrations, then start the API, Web and Caddy
docker compose config --quiet
docker compose up -d --build

# Inspect migration completion
docker compose logs migrate

# Verify the database-backed API health and readiness inside the container
docker compose exec api wget -qO- http://127.0.0.1:8080/health
docker compose exec api wget -qO- http://127.0.0.1:8080/ready
```

Supply the four PostgreSQL role passwords, the matching connection URLs, and two different base64-encoded 32-byte vault keys in the ignored local environment file. URL-encode special characters in URL credentials and keep the role passwords themselves as their original values. The Compose migration job reads `MIGRATION_DATABASE_URL`, while the API receives the CRM and vault credentials. The current Docker bootstrap uses the migrator as the initial PostgreSQL administrator. Do not use that account for API traffic. The role bootstrap runs only on a fresh database directory. Keep existing database directories intact when testing a fresh setup. Custom CRM/Vault/Audit login names in `.env` are supported on fresh initialization. They must be distinct, at most 63 lowercase letters/digits/underscores, and cannot borrow another role's fixed name. The bootstrap creates fixed `pragya_crm`, `pragya_vault` and `pragya_audit` privilege roles and grants each configured login only its corresponding role. Existing database directories are not migrated by changing these names in `.env`; test name changes against a fresh isolated directory.

With a local PostgreSQL instance and Rust available, run `cargo run --manifest-path api/Cargo.toml -- --migrate` from the repository root after setting `MIGRATIONS_DIR=migrations` and `MIGRATION_DATABASE_URL` in the current shell. A standalone API can report `/health` as OK without PostgreSQL. `/ready` requires a connection and the core tables and does not prove vault permissions or RLS behavior.
To include the optional Python ML worker skeleton:
```powershell
docker compose --profile ml up -d --build
```
To stop services:
```powershell
docker compose down
```

## 4. Running Components Directly on Host
### Rust/Axum API (`api/`)
```powershell
cd api
cargo test
cargo run
# Health check (defaults to http://127.0.0.1:8080/health):
Invoke-RestMethod http://127.0.0.1:8080/health
```

### SvelteKit Web UI (`web/`)
```powershell
cd web
npm install
npm run check
npm run dev
```

### Optional Python ML Worker (`ml/`)
```powershell
cd ml
python -m unittest discover -s tests
python -m src.worker --check
```
