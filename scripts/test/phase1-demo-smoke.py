"""Two fresh, isolated 12-lead demo seed checks. No external provider traffic."""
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
CONTACT_LEAK_RE = re.compile(r"[a-z0-9._]+@example\.(?:org|edu)|\+91-00000-[0-9]{5}", re.I)

def verify_contact_leak_regex():
    assert CONTACT_LEAK_RE.search("Leaked contact: person@example.org")
    assert CONTACT_LEAK_RE.search("Leaked edu contact: applicant.01@example.edu")
    assert CONTACT_LEAK_RE.search("Leaked synthetic phone: +91-00000-00123")
    assert not CONTACT_LEAK_RE.search("Deterministic synthetic seed completed")
    assert not CONTACT_LEAK_RE.search("Masked contact p***@example.org +91-******0123")

def call(args, check=True):
    result = subprocess.run(args, cwd=ROOT, text=True, capture_output=True, check=False)
    if check and result.returncode:
        raise RuntimeError(f"command exited {result.returncode}: {args[1:4]}\n{result.stderr[-1000:]}")
    return result

def query(docker, container, sql):
    return call([docker, "exec", container, "psql", "-U", "pragya_migrator",
                 "-d", "pragya_demo", "-At", "-F", "|", "-c", sql]).stdout.strip()

def prepare(directory, project, image):
    directory.mkdir(parents=True)
    passwords = {name: secrets.token_hex(24) for name in ("migrator", "crm", "vault", "audit")}
    keys = {name: base64.b64encode(secrets.token_bytes(32)).decode()
            for name in ("VAULT_AEAD_KEY_V1", "VAULT_HMAC_KEY_V1")}
    base = "postgres:5432/pragya_demo"
    migration_url = f"postgres://pragya_migrator:{passwords['migrator']}@{base}"
    env = [
        "POSTGRES_DB=pragya_demo",
        "POSTGRES_MIGRATOR_USER=pragya_migrator",
        "POSTGRES_CRM_USER=pragya_crm",
        "POSTGRES_VAULT_USER=pragya_vault",
        "POSTGRES_AUDIT_USER=pragya_audit",
        *(f"POSTGRES_{key.upper()}_PASSWORD={value}" for key, value in passwords.items()),
        f"MIGRATION_DATABASE_URL={migration_url}",
        f"DATABASE_URL=postgres://pragya_crm:{passwords['crm']}@{base}",
        f"VAULT_DATABASE_URL=postgres://pragya_vault:{passwords['vault']}@{base}",
        *(f"{key}={value}" for key, value in keys.items()),
        "PRAGYA_BIND_HOST=127.0.0.1",
    ]
    (directory / "synthetic.env").write_text("\n".join(env) + "\n", encoding="utf-8")
    (directory / "demo.env").write_text(
        f"SEED_DATABASE_URL={migration_url}\nPRAGYA_DATASET_PURPOSE=demo\n", encoding="utf-8"
    )
    (directory / "dev.env").write_text(
        f"SEED_DATABASE_URL={migration_url}\n", encoding="utf-8"
    )
    (directory / "stress.env").write_text(
        f"SEED_DATABASE_URL={migration_url}\nPRAGYA_SYNTHETIC_DATASET=1\nPRAGYA_SYNTHETIC_SEED=2026\n",
        encoding="utf-8"
    )
    override = f"""services:
  postgres:
    container_name: {project}-postgres
    volumes: !override
      - demo_pgdata:/var/lib/postgresql/data
      - ./infra/postgres/init:/docker-entrypoint-initdb.d:ro
  migrate:
    image: {image}
  api:
    image: {image}
    container_name: {project}-api
volumes:
  demo_pgdata:
"""
    (directory / "compose.yml").write_text(override, encoding="utf-8")

def fresh_run(docker, image, project, directory):
    prepare(directory, project, image)
    base = [docker, "compose", "-p", project, "--env-file", str(directory / "synthetic.env"),
            "-f", str(ROOT / "docker-compose.yml"), "-f", str(directory / "compose.yml")]
    container = project + "-postgres"
    try:
        call(base + ["config", "--quiet"])
        call(base + ["up", "-d", "--no-build", "postgres", "migrate"])
        migration = project + "-migrate-1"
        status = ""
        for _ in range(60):
            status = call([docker, "inspect", migration, "--format",
                           "{{.State.Status}} {{.State.ExitCode}}"]).stdout.strip()
            if status.startswith("exited "):
                break
            time.sleep(0.5)
        assert status == "exited 0", status
        outputs = []
        for _ in range(2):
            result = call(base + ["run", "--rm", "--no-deps", "--env-from-file",
                                  str(directory / "demo.env"), "api", "pragya-api", "--seed-demo"])
            assert result.stdout.strip() == "Deterministic synthetic seed completed"
            assert not CONTACT_LEAK_RE.search(result.stdout + result.stderr)
            outputs.append(result.stdout)
        assert outputs[0] == outputs[1]
        for env_file, operation, expected in (
            ("dev.env", "--seed", "use --seed-demo"),
            ("stress.env", "--seed-scale", "cannot target the demo database"),
            ("dev.env", "--seed-demo", "PRAGYA_DATASET_PURPOSE=demo"),
        ):
            rejected = call(base + ["run", "--rm", "--no-deps", "--env-from-file",
                                    str(directory / env_file), "api", "pragya-api", operation],
                            check=False)
            assert rejected.returncode != 0 and expected in rejected.stderr
        counts = query(docker, container, """
SELECT (SELECT count(*) FROM tenants),(SELECT count(*) FROM teams),
       (SELECT count(*) FROM users),(SELECT count(*) FROM leads),
       (SELECT count(*) FROM student_pii),(SELECT count(*) FROM consent),
       (SELECT count(*) FROM tasks),(SELECT count(*) FROM devices),
       (SELECT count(*) FROM interactions),(SELECT count(*) FROM audit_events);
""")
        assert counts == "1|2|6|12|12|12|12|0|0|0", counts
        invalid = query(docker, container, """
SELECT count(*) FROM student_pii p JOIN leads l ON l.id=p.lead_id
WHERE p.tenant_id <> l.tenant_id OR p.encrypted_phone IS NULL
   OR p.encrypted_email IS NULL OR position('*' in p.masked_phone)=0
   OR position('*' in p.masked_email)=0
   OR l.created_at < '2026-12-01' OR l.created_at >= '2026-12-03';
""")
        assert invalid == "0", invalid
        digest = query(docker, container, """
SELECT encode(digest(string_agg(id::text||'|'||display_name||'|'||stage||'|'||owner_id::text,
       E'\\n' ORDER BY id),'sha256'),'hex') FROM leads;
""")
        assert len(digest) == 64
        # Tamper a single sentinel lead in the 12-lead demo database and assert --seed-demo rejects it without mutation.
        original_name = query(
            docker,
            container,
            "SELECT display_name FROM leads WHERE id = '20260003-0000-0000-0000-000000000001';",
        )
        query(docker, container, """
UPDATE leads SET display_name = 'Tampered Synthetic Sentinel'
WHERE id = '20260003-0000-0000-0000-000000000001';
""")
        tampered_reject = call(
            base + ["run", "--rm", "--no-deps", "--env-from-file",
                    str(directory / "demo.env"), "api", "pragya-api", "--seed-demo"],
            check=False,
        )
        assert tampered_reject.returncode != 0
        assert "unmodified 12-lead synthetic demo fixture" in tampered_reject.stderr
        assert query(
            docker,
            container,
            "SELECT display_name FROM leads WHERE id = '20260003-0000-0000-0000-000000000001';",
        ) == "Tampered Synthetic Sentinel"
        # Restore lead name, then tamper student_pii.match_tokens and assert rejection without mutation.
        safe_name = original_name.replace("'", "''")
        original_tokens = query(
            docker,
            container,
            "SELECT match_tokens::text FROM student_pii WHERE lead_id = '20260003-0000-0000-0000-000000000001';",
        ).replace("'", "''")
        query(docker, container, f"""
UPDATE leads SET display_name = '{safe_name}'
WHERE id = '20260003-0000-0000-0000-000000000001';
UPDATE student_pii SET match_tokens = '[]'::jsonb
WHERE lead_id = '20260003-0000-0000-0000-000000000001';
""")
        tampered_tokens_reject = call(
            base + ["run", "--rm", "--no-deps", "--env-from-file",
                    str(directory / "demo.env"), "api", "pragya-api", "--seed-demo"],
            check=False,
        )
        assert tampered_tokens_reject.returncode != 0
        assert "unmodified 12-lead synthetic demo fixture" in tampered_tokens_reject.stderr
        assert query(
            docker,
            container,
            "SELECT jsonb_array_length(match_tokens) FROM student_pii WHERE lead_id = '20260003-0000-0000-0000-000000000001';",
        ) == "0"
        # Restore match_tokens, then tamper synthetic user password_hash and assert rejection without mutation.
        query(docker, container, f"""
UPDATE student_pii SET match_tokens = '{original_tokens}'::jsonb
WHERE lead_id = '20260003-0000-0000-0000-000000000001';
UPDATE users SET password_hash = '$argon2id$v=19$m=19456,t=2,p=1$TAMPERED_HASH'
WHERE id = '20260002-0000-0000-0000-000000000001';
""")
        tampered_pw_reject = call(
            base + ["run", "--rm", "--no-deps", "--env-from-file",
                    str(directory / "demo.env"), "api", "pragya-api", "--seed-demo"],
            check=False,
        )
        assert tampered_pw_reject.returncode != 0
        assert "unmodified 12-lead synthetic demo fixture" in tampered_pw_reject.stderr
        assert query(
            docker,
            container,
            "SELECT password_hash FROM users WHERE id = '20260002-0000-0000-0000-000000000001';",
        ) == "$argon2id$v=19$m=19456,t=2,p=1$TAMPERED_HASH"
        result = {"project": project, "counts": counts, "invalid_rows": int(invalid),
                  "logical_leads_sha256": digest, "separation_rejections": 3,
                  "tampered_sentinel_rejected": True, "tampered_match_tokens_rejected": True,
                  "tampered_password_hash_rejected": True}
        (directory / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        return result
    finally:
        call(base + ["down"], check=False)  # Own containers only; keep own volume for audit.

def main():
    verify_contact_leak_regex()
    parser = argparse.ArgumentParser()
    parser.add_argument("--docker", default="docker")
    parser.add_argument("--image", required=False)
    parser.add_argument("--test-regex", action="store_true")
    args = parser.parse_args()
    if args.test_regex:
        print(json.dumps({"result": "PASS", "regex_self_test": True}))
        return
    if not args.image:
        raise SystemExit("--image is required unless --test-regex is specified")
    image_id = call([args.docker, "image", "inspect", args.image, "--format", "{{.Id}}"]).stdout.strip()
    token = uuid.uuid4().hex[:8]
    first = fresh_run(args.docker, args.image, f"pragya-demo-{token}-a",
                      LOCAL / f"phase1-demo-{token}-a")
    second = fresh_run(args.docker, args.image, f"pragya-demo-{token}-b",
                       LOCAL / f"phase1-demo-{token}-b")
    assert first["logical_leads_sha256"] == second["logical_leads_sha256"]
    report = {"source_revision": call(["git", "rev-parse", "HEAD"]).stdout.strip(),
              "source_dirty": bool(call(["git", "status", "--porcelain"]).stdout.strip()),
              "image_id": image_id, "fresh_runs": [first, second]}
    path = LOCAL / f"phase1-demo-{token}-report.json"
    path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"result": "PASS", "report": str(path),
                      "counts": first["counts"], "fresh_database_digests_identical": True}))

if __name__ == "__main__":
    main()