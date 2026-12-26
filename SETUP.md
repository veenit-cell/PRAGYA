# Local Setup Instructions (Windows 11, D: Drive)

## 1. Prerequisites & Disk Space Check
Verified on 2026-12-26:
- `D:\` free space: **113.27 GB** (recommended for all toolchains, Docker images, and `.local/` data).
- `C:\` free space: **1.38 GB** (avoid installing Rust toolchains, Docker VM disks, or npm/cargo caches on `C:\`).

Before running local installs or builds in a PowerShell session, load the D-drive session script so `CARGO_HOME`, `RUSTUP_HOME`, `npm_config_cache`, `PIP_CACHE_DIR`, `PLAYWRIGHT_BROWSERS_PATH`, `TEMP`, and `TMP` all point to `D:\`:
```powershell
. .\scripts\use-d-drive.ps1
```
[`web/.npmrc`](file:///d:/PRAGYA/PRAGYA/web/.npmrc) also pins the npm cache for `web/` to `D:/PRAGYA/PRAGYA/.local/npm-cache` (update if the repository folder is moved).

Current local tool status:
- Installed: `git` (`2.53.0`), `node` (`v24.22.2`), `npm` (`11.19.1`), `python` (`3.15.2`).
- Missing (require user approval before installing):
  1. **Rust toolchain (`rustup` / `cargo` / `rustc`)** — install with `RUSTUP_HOME=D:\PRAGYA\PRAGYA\.local\rustup` and `CARGO_HOME=D:\PRAGYA\PRAGYA\.local\cargo` (set automatically by `. .\scripts\use-d-drive.ps1`).
  2. **Docker Desktop** (for Compose stack: PostgreSQL 16, Caddy, API, Web, optional ML) — configure Docker Desktop disk image location on `D:\` before pulling images.
  3. **Optional local PostgreSQL / SQLx CLI** (`cargo install sqlx-cli --no-default-features --features postgres`) if running `api/` directly on the host without Docker.

## 2. Environment Configuration
1. Copy `.env.example` to `.env`:
   ```powershell
   Copy-Item .env.example .env
   ```
2. Replace every `CHANGE_ME_*` value in `.env` with unique local development credentials (never commit `.env`).

## 3. Running with Docker Compose (once Docker Desktop is installed on D:)
```powershell
# Start PostgreSQL, API, SvelteKit Web, and Caddy (bound to 127.0.0.1 only)
docker compose up -d --build

# Run SQLx migrations (from host with sqlx-cli or inside a one-off container)
# Example with sqlx-cli when DATABASE_URL points to migrator user inside compose/local DB:
sqlx migrate run --source ./migrations

# Verify API health through Caddy (local self-signed cert) or directly inside container
curl.exe -k https://localhost:8443/health
```
To include the optional Python ML worker skeleton:
```powershell
docker compose --profile ml up -d --build
```
To stop services:
```powershell
docker compose down
```

## 4. Running Components Directly on Host (after installing Rust on D:)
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
