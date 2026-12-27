"""Prepare ignored credentials and Compose override for an isolated ingress test."""
import base64
import pathlib
import secrets

repo = pathlib.Path.cwd()
test = repo / ".local/phase0-ingress-smoke"
test.mkdir(parents=True, exist_ok=True)
targets = [test / "synthetic.env", test / "seed.env", test / "compose.yml"]
if all(target.exists() for target in targets):
    print("Existing isolated ingress configuration preserved at .local/phase0-ingress-smoke")
    raise SystemExit(0)
if any(target.exists() for target in targets):
    raise SystemExit("Partial test configuration exists; inspect it before retrying")

passwords = {name: secrets.token_hex(24) for name in ("migrator", "crm", "vault", "audit")}
keys = {
    name: base64.b64encode(secrets.token_bytes(32)).decode()
    for name in ("VAULT_AEAD_KEY_V1", "VAULT_HMAC_KEY_V1")
}
migration_url = (
    f"postgres://pragya_migrator:{passwords['migrator']}@postgres:5432/pragya_crm"
)
lines = [
    "POSTGRES_DB=pragya_crm",
    "POSTGRES_MIGRATOR_USER=pragya_migrator",
    "POSTGRES_CRM_USER=pragya_crm",
    "POSTGRES_VAULT_USER=pragya_vault",
    "POSTGRES_AUDIT_USER=pragya_audit",
    *(f"POSTGRES_{name.upper()}_PASSWORD={value}" for name, value in passwords.items()),
    f"MIGRATION_DATABASE_URL={migration_url}",
    f"DATABASE_URL=postgres://pragya_crm:{passwords['crm']}@postgres:5432/pragya_crm",
    f"VAULT_DATABASE_URL=postgres://pragya_vault:{passwords['vault']}@postgres:5432/pragya_crm",
    *(f"{name}={value}" for name, value in keys.items()),
    "PRAGYA_BIND_HOST=127.0.0.1",
    "PRAGYA_HTTP_PORT=9088",
    "PRAGYA_HTTPS_PORT=9443",
    "ORIGIN=https://localhost:9443",
]
targets[0].write_text("\n".join(lines) + "\n", encoding="utf-8")
targets[1].write_text("DATABASE_URL=" + migration_url + "\n", encoding="utf-8")
override = f"""services:
  postgres:
    container_name: pragya-phase0-ingress-postgres
    volumes: !override
      - phase0_ingress_pgdata:/var/lib/postgresql/data
      - ./infra/postgres/init:/docker-entrypoint-initdb.d:ro
  migrate:
    image: pragya-phase1-compose-lxm3grzg-migrate:latest
  api:
    image: pragya-phase1-compose-lxm3grzg-api:latest
    container_name: pragya-phase0-ingress-api
  web:
    image: pragya-phase1-compose-lxm3grzg-web:latest
    container_name: pragya-phase0-ingress-web
  caddy:
    container_name: pragya-phase0-ingress-caddy
    ports: !override
      - "127.0.0.1:9088:80"
      - "127.0.0.1:9443:443"
    volumes: !override
      - ./infra/caddy/Caddyfile:/etc/caddy/Caddyfile:ro
      - "{(test / 'caddy-data').as_posix()}:/data"
      - "{(test / 'caddy-config').as_posix()}:/config"
volumes:
  phase0_ingress_pgdata:
"""
targets[2].write_text(override, encoding="utf-8")
print("Prepared isolated ingress configuration at .local/phase0-ingress-smoke")
