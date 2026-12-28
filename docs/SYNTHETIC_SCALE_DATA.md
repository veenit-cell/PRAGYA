# Phase 1 synthetic scale fixture

This is a local test dataset for the approved Rust/Axum and PostgreSQL foundation. It is not a source of real student information, actual staff access events, provider delivery or AI evaluation data. The generator is `pragya-scale-v2` in `api/src/crm/scale_seed.rs`; the command is `pragya-api --seed-scale`. It requires `SEED_DATABASE_URL`, persistent vault keys, `PRAGYA_SYNTHETIC_DATASET=1` and an explicit unsigned integer `PRAGYA_SYNTHETIC_SEED`. The existing `--seed` command remains the small 12-lead fixture.

## Generation rules

- The existing NOVA synthetic tenant represents one institution. Six existing synthetic employees belong to its manager, team lead and counsellor roles. The scale command adds one **pending** synthetic device per employee. Device fingerprints are labeled synthetic hashes, not valid enrollment certificates.
- The existing 12 leads plus 988 generated leads make exactly 1,000 fixture leads on a fresh database. Generated names are `Synthetic Applicant NNNN`; emails use reserved `@example.org`; phone values use the non-routable `+91-00000-` pattern. Contacts enter `student_pii` only through the existing vault sealing helper. Random XChaCha20-Poly1305 nonces make ciphertext intentionally non-repeatable; IDs, masked fields and logical records remain repeatable.
- SHA-256 of `generator|seed|domain|record number` supplies stable pseudorandom choices under the locked dependency set. Generated stages use weights of 25% new, 20% contacted, 18% qualified, 15% counselling scheduled, 10% application started, 7% enrolled and 5% closed lost. Source, programme, team/owner and seconds within the fixed UTC date are also seeded. The manifest records observed stage counts.
- Each lead has two local-only **simulated** communication history rows, for 2,000 rows total. The seven channel names are distributed across the fixture. No provider reference or external traffic is generated, and summaries contain no contact identifiers.
- The command adds 10,000 **simulated audit fixtures**, not actual access audit events. About 5% are labeled anomalous cross-team probes with denied outcomes; the remainder represent normal scoped views. Actor, pending device, institution and lead references are internally consistent. An explicit fixture-only SHA-256 link chain and logical digest are stable for the same seed. They do not establish the later Phase 3 audit writer or security controls.
- The seed transaction refuses a non-fixture database or a prior fixture with a different seed. Running it twice with the same seed does not duplicate rows. Use only a fresh disposable database for comparisons between seeds.

## Reproduce on Windows with local Docker Desktop

From the clean Phase 1 backend checkout, using the installed D-drive Docker CLI:

```powershell
$docker = 'D:\codex\PRAGYA\.local\docker-desktop\resources\bin\docker.exe'
& $docker version --format '{{.Server.Version}}'
& $docker build -t pragya-phase1-scale-api:local api
python -B scripts/test/phase1-scale-smoke.py --docker $docker --image pragya-phase1-scale-api:local --seed 2026
```

The Python script uses only the standard library. It creates two new project-scoped PostgreSQL volumes and random local test credentials under ignored `.local/`, runs migrations, executes the scale command twice per database, checks exact counts, foreign-key and tenant relationships, valid event/interaction timestamps, seven channels, normal/anomalous labels, masked output, log/contact leakage and hash-link continuity. It compares both returned manifests and four independent PostgreSQL logical row digests across the fresh databases. It stops only its own containers and preserves the volumes and a JSON report under `.local/` for review. Do not commit ignored credentials or volumes. The report records source revision, whether the worktree was dirty, seed and image ID; an auditor should independently rerun it from the submitted clean commit.

Rust unit checks can be run in the pinned Linux builder stage with `docker build --target builder` and `docker run ... cargo test --locked`. The OpenAPI contract remains `P0-009-2026-12-27-1` and is unchanged by this fixture. Phase 1 acceptance remains with the independent auditor.

## Dataset separation

The scale checker creates uniquely named Docker Compose projects and volumes and never targets the separate `pragya_demo` database. The explicit demo command and its small fixture are documented in [DEMO_SEED.md](DEMO_SEED.md). The ordinary `--seed` command is retained for development and historical test compatibility. Do not point any seed URL at a shared, production or real-student database.
