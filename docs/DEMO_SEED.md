# Phase 1 isolated demo seed

The existing `--seed` command remains the development-only 12-lead fixture. The explicit `pragya-api --seed-demo` command uses the same deterministic synthetic content but requires both `PRAGYA_DATASET_PURPOSE=demo` and a database actually named `pragya_demo`. It refuses other database names. The stress command `--seed-scale` and the development command `--seed` refuse `pragya_demo`. The demo command can run twice without duplicating rows. No real student data or provider delivery is involved.

The demo database is a separate disposable Docker Compose project and PostgreSQL volume. It is not the development database or either stress-test database. The six employees and twelve leads belong to the existing synthetic NOVA tenant; contacts are stored through the existing encrypted vault writer. This command creates no scale audit or communication rows and does not imply actual staff access auditing.

From the clean backend branch, with the installed Docker Desktop CLI on D:

```powershell
$docker = 'D:\codex\PRAGYA\.local\docker-desktop\resources\bin\docker.exe'
& $docker build -t pragya-phase1-demo-api:local api
python -B scripts/test/phase1-demo-smoke.py --docker $docker --image pragya-phase1-demo-api:local
```

The standard-library-only checker creates two fresh `pragya_demo` volumes with random local credentials under ignored `.local/`. It applies the existing migrations, runs `--seed-demo` twice per volume, confirms exactly 12 leads and 12 sealed contact rows, verifies tenant/masking/timestamp integrity, checks that development and stress seed commands are rejected against the demo database, and compares logical lead digests across both fresh runs. It stops only its own containers and retains its volumes and JSON report for independent review. Never commit generated credentials.

This is a CLI-only seed mechanism. The approved OpenAPI revision `P0-009-2026-12-27-1` and PostgreSQL migration schema are unchanged. The scale fixture and its separate disposable stress projects are documented in [SYNTHETIC_SCALE_DATA.md](SYNTHETIC_SCALE_DATA.md). No full stress dataset regeneration is needed for this demo-only addition; its previously recorded source-bound results remain separate evidence.