# Backend startup and synthetic seed — draft

Source scope: Phase 1 PASS at `534e7a8`; Phase 2 backend `15dad69` has independently verified PostgreSQL service checks. Phase 2 as a whole remains unapproved. Run from a clean checkout on the D: drive. Commands below use PowerShell and Docker Compose.

## Local stack

1. Copy `.env.example` to ignored `.env`. Replace every `CHANGE_ME` value. Generate distinct 32-byte random base64 values for `VAULT_AEAD_KEY_V1` and `VAULT_HMAC_KEY_V1`; retain them securely for the lifetime of the local database. Use unique database passwords and update all matching connection URLs. Keep `PRAGYA_BIND_HOST=127.0.0.1` and `PRAGYA_PGDATA_PATH=./.local/pgdata`. This default bind mount is persistent development data across restarts. Never commit `.env` or use real student data.
2. Check the effective configuration and build from current source:

   ```powershell
   docker compose --env-file .env config --quiet
   docker compose --env-file .env build --no-cache api web
   docker compose --env-file .env up -d postgres migrate
   docker compose --env-file .env ps -a
   docker compose --env-file .env logs migrate
   ```

   `migrate` must exit 0 before proceeding. It applies the six numbered SQL migrations; rerunning it is supported. PostgreSQL has no host port mapping. Stopping and restarting Compose retains `.local/pgdata`. This guide runs no reset or deletion; use the separate fresh test harnesses below for disposable data.
3. Start the API, web service and Caddy only after migration succeeds:

   ```powershell
   docker compose --env-file .env up -d api web caddy
   curl.exe -k https://localhost:8443/health
   curl.exe -k https://localhost:8443/ready
   ```

   Replace the HTTPS port if `.env` sets another `PRAGYA_HTTPS_PORT`. `curl.exe -k` bypasses certificate verification and checks only local HTTP reachability; it does not prove trust in Caddy's internal CA or client-certificate identity. A certificate-trust test must use a separately trusted local CA and omit `-k`. A healthy response does not establish Phase 3 staff authentication.

## Choose one synthetic dataset purpose

- **Development fixture:** Use only a known synthetic `pragya_crm` database and set `SEED_DATABASE_URL` to the same private migrator URL used by `MIGRATION_DATABASE_URL` in `.env`. Then run `docker compose --env-file .env run --rm --no-deps -e SEED_DATABASE_URL api pragya-api --seed`. The default `.local/pgdata` retains these 12 leads across restarts. Repeating the fixture is supported; this command does not reset a database. Never point it at a shared or real-student database.
- **Demo fixture:** Use only the separate `pragya_demo` database and volume. The reproducible `python -B scripts/test/phase1-demo-smoke.py --docker docker --image <current-api-image>` checker creates two fresh isolated demo databases, migrates and seeds each twice, checks 12 sealed leads and rejects tampered fixtures. Build `<current-api-image>` from the same clean source with `docker build -t <current-api-image> api`. Its random credentials and reports remain under ignored `.local/`. The checker stops containers but retains its project-scoped volumes for audit; it does not erase them. See `docs/DEMO_SEED.md`.
- **Scale/stress fixture:** Keep it separate from development and demo. `python -B scripts/test/phase1-scale-smoke.py --docker docker --image <current-api-image> --seed 2026` creates two fresh isolated databases and checks 1,000 leads, 2,000 simulated communications and 10,000 simulated audit fixtures. The seed is configurable. These rows are simulations, not actual provider deliveries or access audits. See `docs/SYNTHETIC_SCALE_DATA.md`. The already approved scale dataset need not be regenerated without a material defect.

For Phase 2 **service/PostgreSQL** evidence, `python -B scripts/test/phase0-custom-roles-smoke.py` uses the documented local Windows PostgreSQL/Rust toolchain, fresh temporary data and explicit development actor headers. Its `15dad69` revision was independently retested for forced intake rollback, duplicate review, allocation, stages, tasks and two populated tenant scopes. Local `c58b6d6` adds an invalid-stage/no-mutation assertion awaiting independent retest. The harness stops its temporary API and PostgreSQL services and retains ignored artifacts. Development headers are test-only and are not staff authentication; normal protected staff HTTP remains denied until Phase 3.

## Evidence and limits

Record the Git commit, Docker image ID or binary hash, database volume identity, exact commands, exit codes and redacted logs for each run. Independent evidence is in `PRAGYA_AUDIT_V2/audit/evidence/P1_FINAL_GATE_534E7A_20261227.md` and `P2_15DAD69_TWO_TENANT_RETEST_20261227.md`. Those Phase 2 checks ran at the service/PostgreSQL boundary. Revision-matched Phase 2 Caddy/Chromium integration remains pending; synthetic preview and test-only actor headers are not live staff authentication or browser integration evidence.
