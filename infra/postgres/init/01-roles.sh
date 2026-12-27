#!/bin/sh
# Creates fixed privilege roles and configurable login roles on first initialization.
# Migrations grant to pragya_crm, pragya_vault and pragya_audit. Custom login
# names inherit only their corresponding fixed role.
set -eu

for role_name in "${POSTGRES_CRM_USER}" "${POSTGRES_VAULT_USER}" "${POSTGRES_AUDIT_USER}"; do
    case "$role_name" in
        ""|*[!a-z0-9_]*)
            echo "Role names must contain only lowercase letters, digits and underscores" >&2
            exit 1
            ;;
    esac
    if [ "${#role_name}" -gt 63 ]; then
        echo "Role names must be at most 63 characters" >&2
        exit 1
    fi
done

if [ "$POSTGRES_CRM_USER" = "$POSTGRES_VAULT_USER" ] ||
   [ "$POSTGRES_CRM_USER" = "$POSTGRES_AUDIT_USER" ] ||
   [ "$POSTGRES_VAULT_USER" = "$POSTGRES_AUDIT_USER" ]; then
    echo "CRM, Vault and Audit login roles must be distinct" >&2
    exit 1
fi
if { [ "$POSTGRES_CRM_USER" != pragya_crm ] &&
     { [ "$POSTGRES_CRM_USER" = pragya_vault ] || [ "$POSTGRES_CRM_USER" = pragya_audit ]; }; } ||
   { [ "$POSTGRES_VAULT_USER" != pragya_vault ] &&
     { [ "$POSTGRES_VAULT_USER" = pragya_crm ] || [ "$POSTGRES_VAULT_USER" = pragya_audit ]; }; } ||
   { [ "$POSTGRES_AUDIT_USER" != pragya_audit ] &&
     { [ "$POSTGRES_AUDIT_USER" = pragya_crm ] || [ "$POSTGRES_AUDIT_USER" = pragya_vault ]; }; }; then
    echo "A custom login name cannot reuse another fixed privilege role" >&2
    exit 1
fi

psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" <<'EOSQL'
\getenv crm_user POSTGRES_CRM_USER
\getenv crm_password POSTGRES_CRM_PASSWORD
\getenv vault_user POSTGRES_VAULT_USER
\getenv vault_password POSTGRES_VAULT_PASSWORD
\getenv audit_user POSTGRES_AUDIT_USER
\getenv audit_password POSTGRES_AUDIT_PASSWORD

SELECT format('CREATE ROLE %I LOGIN PASSWORD %L NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS', :'crm_user', :'crm_password')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'crm_user')
\gexec
SELECT format('CREATE ROLE %I LOGIN PASSWORD %L NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS', :'vault_user', :'vault_password')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'vault_user')
\gexec
SELECT format('CREATE ROLE %I LOGIN PASSWORD %L NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS', :'audit_user', :'audit_password')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'audit_user')
\gexec

SELECT format('CREATE ROLE %I NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS', base_role)
FROM (VALUES ('pragya_crm'), ('pragya_vault'), ('pragya_audit')) AS roles(base_role)
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = base_role)
\gexec

SELECT format('GRANT %I TO %I', 'pragya_crm', :'crm_user')
WHERE :'crm_user' <> 'pragya_crm'
\gexec
SELECT format('GRANT %I TO %I', 'pragya_vault', :'vault_user')
WHERE :'vault_user' <> 'pragya_vault'
\gexec
SELECT format('GRANT %I TO %I', 'pragya_audit', :'audit_user')
WHERE :'audit_user' <> 'pragya_audit'
\gexec
EOSQL
