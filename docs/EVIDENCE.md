# Builder evidence ledger - 2026-12-27

This ledger covers the **D:/codex/PRAGYA** builder checkout at Git HEAD `59d12b2cc3c9558e51926a2572604f7293929b5d` plus uncommitted files. The independent auditor's **D:/PRAGYA/PRAGYA** checkout has a different dirty tree. No remediation commit, auditor approval or production-readiness claim is made. The current audit queue is `D:/PRAGYA/PRAGYA/PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md`; Phase 0 is **BLOCKED**.

## Stable local snapshot

The current immutable review copy is `.local/audit-snapshot-20261227-v2.zip`, with its digest in `.local/audit-snapshot-20261227-v2.zip.sha256`. `docs/EVIDENCE_FILES_V2.csv` lists the source path, byte length and SHA256 for each archived file except the manifest itself. The archive contains only Git tracked files plus nonignored source files; it excludes `.git/`, `.local/`, local credentials, caches and test databases. It also includes the exact source of the synthetic integration harnesses in `scripts/test/`. The auditor can extract this archive into a separate directory and compare hashes with the manifest; it is a content snapshot, not a Git commit. Do not mix files from the other checkout when reproducing it.

## Current builder checks against this checkout

| Requirement or finding | Exact command or probe | Observed result | Scope and limit |
|---|---|---|---|
| Rust backend compile, lead scope, masking, follow-up | `cargo test --manifest-path api/Cargo.toml --locked --offline -j 3` then `cargo build --manifest-path api/Cargo.toml --locked --offline -j 3` | PASS: 10 tests, build exit 0 | Windows GNU Rust 1.101 portable toolchain under `.local/rustup`; `cargo fmt` unavailable |
| Contract and frontend fixture boundary | `node --test web/tests/ui-contracts.test.mjs` | PASS: 5 tests | Current builder checkout only; the auditor separately retested its own checkout |
| OpenAPI parse and whitespace | `python -B -m json.tool contracts/openapi.json`; `git diff --check` | PASS | JSON parse and diff whitespace only, not full schema validation |
| Atomic intake, duplicate review, tasks | `python -B scripts/test/phase2-integration-smoke.py` | PASS: six migrations twice; seed twice; rollback, scoped reads, duplicates, concurrent intake, follow-up validation and completion | Fresh loopback-only PostgreSQL 16.16; test artifacts `.local/phase2-pg-vn4xy0o8/` stopped; explicit development actor context only |
| P0-008 default role names | Same default-role synthetic test above | PASS: CRM lacked direct contact read/write, vault function permission stayed scoped | Fresh native PostgreSQL setup |
| P0-008 nondefault role names | `python -B scripts/test/phase0-custom-roles-smoke.py` | PASS: custom CRM/Vault/Audit logins inherited only their designated fixed privilege roles; six migrations and synthetic workflow passed | Fresh loopback-only PostgreSQL 16.16; artifacts `.local/phase2-pg-5f57cvzg/` stopped |
| P0-007-BE public route and staff denial | `python -B scripts/test/phase0-ingress-check.py` against isolated Compose project `pragya-phase0-ingress` | PASS: verified local Caddy CA; GET `/intake` 200 HTML, POST `/intake` 201 with masked assigned synthetic lead, GET `/api/leads` 401 | Cached API/web images from Phase 1, current Caddyfile mounted; separate PostgreSQL volume and localhost port 9443; test stack stopped. This tests ingress ownership, not current backend image |
| Existing local demo isolation | `docker compose ... ps --status running` on `pragya-phase1-compose-lxm3grzg` | API, web and PostgreSQL remained healthy, Caddy running | Demo database was not seeded or modified for the P0-007 test |

The Rust command used `CARGO_HOME=.local/cargo`, `RUSTUP_HOME=.local/rustup`, `CARGO_TARGET_DIR=.local/target`, `CARGO_PROFILE_DEV_DEBUG=0`, the local stable `x86_64-pc-windows-gnu` Rust toolchain, local `w64devkit` compiler/ar, and that toolchain's self-contained GNU linker. `TEMP`/`TMP` pointed to `.local/tmp`. Tests used only generated synthetic credentials, reserved example addresses and local ports.

### Isolated Caddy reproduction

From this repository root, with the cached Phase 1 API/web/migrate images and Docker Desktop running:

```powershell
python -B scripts/test/prepare-phase0-ingress.py
$t = '.local/phase0-ingress-smoke'
$opts = @('-p','pragya-phase0-ingress','--env-file',"$t/synthetic.env",'-f','docker-compose.yml','-f',"$t/compose.yml")
docker compose @opts config --quiet
docker compose @opts up -d postgres migrate
docker compose @opts ps -a  # migrate must show Exited (0)
docker compose @opts run --rm --no-deps --env-from-file "$t/seed.env" api pragya-api --seed
docker compose @opts up -d --wait api web caddy
python -B scripts/test/phase0-ingress-check.py
docker compose @opts down
```

The test credentials and Caddy local CA remain ignored under `.local/phase0-ingress-smoke/`. The seed uses a separate temporary database and the cached older API image, whose `--seed` command expects `DATABASE_URL`. The first isolated startup failed because a Windows CRLF shebang prevented Docker from executing `01-roles.sh`; the script was saved with LF and the retry used a new named volume. On retry, `docker compose up -d --wait postgres migrate` returned exit 1 because the one-shot migrator exited 0 rather than remaining healthy; `ps -a` and logs confirmed migration success. The separate Caddy acceptance test then passed. The failed volume was preserved for diagnosis. No staff authentication or real delivery was tested.

## Requirement-to-test links and open work

| Official-case requirement, as mapped by the independent audit | Current direct evidence | Still required |
|---|---|---|
| Lead capture and deterministic allocation | Synthetic PostgreSQL intake returns a masked assigned lead; Caddy POST returns 201 | Auditor retest on snapshot and full UI/browser path |
| Masked contacts and export restriction | API responses inspected for no raw contact; bounded list test | Record-level audit, cumulative read limits, full log/browser inspection |
| Counselling pipeline and follow-up | Stage transition and task creation/completion integration probes | Role dashboard and browser acceptance |
| Office device and network control | Staff route returns 401 by default | Phase 3 authorized allow/deny flow; no phase approval |
| Every view logged | None | Phase 3 audit implementation and independent verification |
| Seven channels and unified timeline | Frontend enum contract only | Phase 4 adapters and event/timeline integration |
| Three role views | Frontend source and fixture tests | Browser workflows with live backend |
| Submission artifacts | Local source snapshot and this ledger | Approved architecture, complete cost/security evidence and final review |

Historical handoffs in `docs/handoffs/` report earlier checks under earlier file states. Those counts should not be treated as current results without the snapshot, command and environment above. The auditor's own Phase 0 decision and closure states remain authoritative.

The earlier `.local/audit-snapshot-20261227.zip` is retained as a superseded historical snapshot. The v2 archive includes the documentation corrections above.
