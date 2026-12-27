"""Fresh two-database synthetic scale check. Uses only Python stdlib and local Docker."""
import argparse
import base64
import json
import pathlib
import re
import secrets
import subprocess
import time
import uuid

ROOT = pathlib.Path(__file__).resolve().parents[2]
LOCAL = ROOT / ".local"

def command(args, cwd=ROOT, check=True):
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True, check=False)
    if check and result.returncode:
        raise RuntimeError(f"command exited {result.returncode}: {args[1:4]}\n{result.stderr[-1200:]}")
    return result

def scalar(docker, container, sql):
    result = command([docker, "exec", container, "psql", "-U", "pragya_migrator",
                      "-d", "pragya_crm", "-At", "-F", "|", "-c", sql])
    return result.stdout.strip()

def prepare(run_dir, project, image, seed):
    run_dir.mkdir(parents=True)
    passwords = {name: secrets.token_hex(24) for name in ("migrator", "crm", "vault", "audit")}
    keys = {name: base64.b64encode(secrets.token_bytes(32)).decode()
            for name in ("VAULT_AEAD_KEY_V1", "VAULT_HMAC_KEY_V1")}
    migrate_url = f"postgres://pragya_migrator:{passwords['migrator']}@postgres:5432/pragya_crm"
    env = [
        "POSTGRES_DB=pragya_crm",
        "POSTGRES_MIGRATOR_USER=pragya_migrator",
        "POSTGRES_CRM_USER=pragya_crm",
        "POSTGRES_VAULT_USER=pragya_vault",
        "POSTGRES_AUDIT_USER=pragya_audit",
        *(f"POSTGRES_{name.upper()}_PASSWORD={value}" for name, value in passwords.items()),
        f"MIGRATION_DATABASE_URL={migrate_url}",
        f"DATABASE_URL=postgres://pragya_crm:{passwords['crm']}@postgres:5432/pragya_crm",
        f"VAULT_DATABASE_URL=postgres://pragya_vault:{passwords['vault']}@postgres:5432/pragya_crm",
        *(f"{name}={value}" for name, value in keys.items()),
        "PRAGYA_BIND_HOST=127.0.0.1",
    ]
    (run_dir / "synthetic.env").write_text("\n".join(env) + "\n", encoding="utf-8")
    (run_dir / "seed.env").write_text(
        f"SEED_DATABASE_URL={migrate_url}\nPRAGYA_SYNTHETIC_DATASET=1\nPRAGYA_SYNTHETIC_SEED={seed}\n",
        encoding="utf-8",
    )
    override = f"""services:
  postgres:
    container_name: {project}-postgres
    volumes: !override
      - scale_pgdata:/var/lib/postgresql/data
      - ./infra/postgres/init:/docker-entrypoint-initdb.d:ro
  migrate:
    image: {image}
  api:
    image: {image}
    container_name: {project}-api
volumes:
  scale_pgdata:
"""
    (run_dir / "compose.yml").write_text(override, encoding="utf-8")

def verify(docker, container, seed, manifest):
    totals = scalar(docker, container, """
SELECT (SELECT count(*) FROM tenants),
       (SELECT count(*) FROM users),
       (SELECT count(*) FROM devices),
       (SELECT count(*) FROM leads),
       (SELECT count(*) FROM student_pii),
       (SELECT count(*) FROM interactions),
       (SELECT count(*) FROM audit_events);
""")
    assert totals == "1|6|6|1000|1000|2000|10000", totals
    failures = scalar(docker, container, r"""
SELECT
 (SELECT count(*) FROM leads l LEFT JOIN users u ON u.id=l.owner_id AND u.tenant_id=l.tenant_id
  LEFT JOIN teams t ON t.id=l.team_id AND t.tenant_id=l.tenant_id WHERE u.id IS NULL OR t.id IS NULL),
 (SELECT count(*) FROM devices d LEFT JOIN users u ON u.id=d.user_id AND u.tenant_id=d.tenant_id
  WHERE u.id IS NULL OR d.status <> 'pending'),
 (SELECT count(*) FROM student_pii p LEFT JOIN leads l ON l.id=p.lead_id AND l.tenant_id=p.tenant_id
  WHERE l.id IS NULL OR p.encrypted_phone IS NULL OR p.encrypted_email IS NULL
     OR octet_length(p.phone_nonce) <> 24 OR octet_length(p.email_nonce) <> 24
     OR position('*' in p.masked_phone)=0 OR position('*' in p.masked_email)=0),
 (SELECT count(*) FROM interactions i LEFT JOIN leads l ON l.id=i.lead_id AND l.tenant_id=i.tenant_id
  WHERE l.id IS NULL OR i.actor_id IS DISTINCT FROM l.owner_id OR NOT i.is_simulated
     OR i.created_at < l.created_at),
 (SELECT count(*) FROM audit_events a LEFT JOIN leads l ON l.id=a.resource_id AND l.tenant_id=a.tenant_id
  LEFT JOIN devices d ON d.id=(a.metadata->>'device_id')::uuid
    AND d.user_id=a.actor_id AND d.tenant_id=a.tenant_id
  WHERE l.id IS NULL OR d.id IS NULL OR a.timestamp < l.created_at
     OR a.metadata->>'synthetic_fixture' <> 'true'),
 (SELECT count(*) FROM audit_events WHERE metadata::text ~* 'example\.(org|edu)|\+91-|applicant[0-9]'),
 (SELECT count(*) FROM interactions WHERE redacted_summary ~* 'example\.(org|edu)|\+91-|applicant[0-9]'),
 (SELECT count(*) FROM audit_events WHERE metadata->>'seed' <> 'SEED_TOKEN'),
 (SELECT count(*) FROM student_pii WHERE masked_email ~* '^applicant[0-9]{4}@example\.org$'
    OR masked_phone ~ '^\+91-00000-[0-9]{5}$'),
 (SELECT count(*) FROM leads WHERE display_name ~* '@example\.(org|edu)|\+91-'
    OR programme ~* '@example\.(org|edu)|\+91-'),
 (SELECT count(*) FROM audit_events a JOIN leads l ON l.id=a.resource_id
    JOIN users u ON u.id=a.actor_id
  WHERE a.metadata->>'activity_kind'='anomalous_cross_team_probe'
    AND u.team_id IS NOT DISTINCT FROM l.team_id),
 (SELECT count(*) FROM audit_events a JOIN leads l ON l.id=a.resource_id
    JOIN users u ON u.id=a.actor_id
  WHERE a.metadata->>'activity_kind'='normal_scoped_view'
    AND NOT (a.actor_id=l.owner_id OR u.role='manager'
      OR (u.role='team_lead' AND u.team_id=l.team_id)));
""".replace("SEED_TOKEN", str(seed)))
    assert failures == "0|0|0|0|0|0|0|0|0|0|0|0", failures
    exported = scalar(docker, container, """
SELECT l.display_name||'|'||coalesce(p.masked_phone,'')||'|'||coalesce(p.masked_email,'')
FROM leads l JOIN student_pii p ON p.lead_id=l.id ORDER BY l.id;
""")
    assert len(exported.splitlines()) == 1000
    assert not re.search(r"[a-z0-9._]+@example\.(?:org|edu)|\+91-00000-[0-9]{5}", exported, re.I)
    chain = scalar(docker, container, """
WITH ordered AS (
 SELECT prev_hash,event_hash,lag(event_hash) OVER (ORDER BY timestamp,id) AS prior
 FROM audit_events WHERE action='synthetic_fixture_view'
)
SELECT count(*) FROM ordered
WHERE prev_hash <> coalesce(prior,repeat('0',64))
   OR prev_hash !~ '^[0-9a-f]{64}$' OR event_hash !~ '^[0-9a-f]{64}$';
""")
    assert chain == "0", chain
    stage_rows = scalar(docker, container, "SELECT stage,count(*) FROM leads GROUP BY stage ORDER BY stage;")
    stages = dict(line.split("|") for line in stage_rows.splitlines())
    assert {key: int(value) for key, value in stages.items()} == manifest["stage_counts"], stages
    assert len(stages) == 7
    channels = scalar(docker, container, "SELECT count(DISTINCT channel) FROM interactions;")
    assert channels == "7", channels
    activity = scalar(docker, container, """
SELECT count(*) FILTER (WHERE outcome='allow' AND metadata->>'activity_kind'='normal_scoped_view'),
       count(*) FILTER (WHERE outcome='deny' AND metadata->>'activity_kind'='anomalous_cross_team_probe')
FROM audit_events;
""")
    assert activity == f"{manifest['normal_events']}|{manifest['anomalous_events']}", activity
    assert manifest["normal_events"] > 0 and manifest["anomalous_events"] > 0
    digests = scalar(docker, container, """
SELECT
 (SELECT encode(digest(string_agg(id::text||'|'||stage||'|'||owner_id::text||'|'||team_id::text,
   E'\\n' ORDER BY id),'sha256'),'hex') FROM leads),
 (SELECT encode(digest(string_agg(id::text||'|'||channel||'|'||actor_id::text||'|'||status,
   E'\\n' ORDER BY id),'sha256'),'hex') FROM interactions),
 (SELECT encode(digest(string_agg(id::text||'|'||actor_id::text||'|'||outcome||'|'||event_hash,
   E'\\n' ORDER BY id),'sha256'),'hex') FROM audit_events),
 (SELECT encode(digest(string_agg(id::text||'|'||user_id::text||'|'||certificate_fingerprint,
   E'\\n' ORDER BY id),'sha256'),'hex') FROM devices);
""")
    assert len(digests.split("|")) == 4 and all(len(value) == 64 for value in digests.split("|"))
    return {"counts": totals, "failures": failures, "broken_hash_links": int(chain),
            "stages": manifest["stage_counts"], "channels": int(channels),
            "activity": activity, "db_digests": digests.split("|")}

def fresh_run(docker, image, seed, label, token):
    project = f"pragya-scale-{token}-{label}"
    run_dir = LOCAL / f"phase1-scale-{token}-{label}"
    prepare(run_dir, project, image, seed)
    base = [docker, "compose", "-p", project, "--env-file", str(run_dir / "synthetic.env"),
            "-f", str(ROOT / "docker-compose.yml"), "-f", str(run_dir / "compose.yml")]
    postgres = project + "-postgres"
    try:
        command(base + ["config", "--quiet"])
        command(base + ["up", "-d", "--no-build", "postgres", "migrate"])
        migrate = project + "-migrate-1"
        for _ in range(60):
            status = command([docker, "inspect", migrate, "--format",
                              "{{.State.Status}} {{.State.ExitCode}}"]).stdout.strip()
            if status.startswith("exited "):
                break
            time.sleep(0.5)
        assert status == "exited 0", status
        manifests = []
        for repeat in range(2):
            output = command(base + ["run", "--rm", "--no-deps", "--env-from-file",
                                     str(run_dir / "seed.env"), "api", "pragya-api", "--seed-scale"])
            assert not re.search(r"[a-z0-9._]+@example\.(?:org|edu)|\+91-00000-[0-9]{5}",
                                 output.stdout + output.stderr, re.I)
            manifest = json.loads(output.stdout)
            assert manifest["seed"] == seed
            manifests.append(manifest)
            (run_dir / f"manifest-{repeat + 1}.json").write_text(
                json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
            )
        assert manifests[0] == manifests[1], "same-volume manifest changed"
        mismatch_seed = seed + 1 if seed < 2**64 - 1 else seed - 1
        mismatch_env = run_dir / "different-seed.env"
        mismatch_env.write_text(
            (run_dir / "seed.env").read_text(encoding="utf-8").replace(
                f"PRAGYA_SYNTHETIC_SEED={seed}", f"PRAGYA_SYNTHETIC_SEED={mismatch_seed}"
            ), encoding="utf-8"
        )
        rejected = command(base + ["run", "--rm", "--no-deps", "--env-from-file",
                                   str(mismatch_env), "api", "pragya-api", "--seed-scale"], check=False)
        assert rejected.returncode != 0 and "same seed" in rejected.stderr
        checks = verify(docker, postgres, seed, manifests[0])
        result = {"project": project, "manifest": manifests[0], "checks": checks}
        (run_dir / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        return result
    finally:
        command(base + ["down"], check=False)  # Preserve only this test's volume for independent inspection.

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--docker", required=True, help="Path to the installed docker CLI")
    parser.add_argument("--image", required=True, help="Fresh API image tag built from this source")
    parser.add_argument("--seed", required=True, type=int)
    args = parser.parse_args()
    assert 0 <= args.seed < 2**64, "seed must be an unsigned 64-bit integer"
    assert (ROOT / "infra/postgres/init/01-roles.sh").read_bytes().startswith(b"#!/bin/sh\n")
    image_id = command([args.docker, "image", "inspect", args.image, "--format", "{{.Id}}"]).stdout.strip()
    token = uuid.uuid4().hex[:8]
    first = fresh_run(args.docker, args.image, args.seed, "a", token)
    second = fresh_run(args.docker, args.image, args.seed, "b", token)
    assert first["manifest"] == second["manifest"], "fresh-run manifest mismatch"
    assert first["checks"]["db_digests"] == second["checks"]["db_digests"], "fresh DB rows differ"
    report = {"source_revision": command(["git", "rev-parse", "HEAD"]).stdout.strip(),
              "source_dirty": bool(command(["git", "status", "--porcelain"]).stdout.strip()),
              "image_id": image_id, "seed": args.seed,
              "fresh_runs": [first["project"], second["project"]],
              "manifest": first["manifest"], "checks": first["checks"],
              "fresh_database_digests_identical": True}
    path = LOCAL / f"phase1-scale-{token}-report.json"
    path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"result": "PASS", "report": str(path), "counts": first["checks"]["counts"],
                      "logical_sha256": first["manifest"]["logical_sha256"],
                      "fresh_database_digests_identical": True}))

if __name__ == "__main__":
    main()