-- Tighten the post-bootstrap audit role without changing existing application data.
-- The migration owner applies this only after `pragya_audit_live_20261228` has been provisioned.
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_audit_live_20261228')
       OR NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_vault') THEN
        RAISE EXCEPTION 'pragya_audit_live_20261228 and pragya_vault must be provisioned before migration 0009';
    END IF;
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_audit_live_20261228') THEN
        IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_audit_live_20261228'
                   AND (rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole OR rolinherit)) THEN
            RAISE EXCEPTION 'pragya_audit_live_20261228 must be NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE NOINHERIT';
        END IF;
        EXECUTE format('GRANT CONNECT ON DATABASE %I TO pragya_audit_live_20261228', current_database());
        GRANT USAGE ON SCHEMA public TO pragya_audit_live_20261228;

        REVOKE ALL ON audit_events FROM PUBLIC;
        REVOKE ALL ON risk_events FROM PUBLIC;
        GRANT SELECT, INSERT ON audit_events TO pragya_audit_live_20261228;
        REVOKE UPDATE, DELETE, TRUNCATE ON audit_events FROM pragya_audit_live_20261228;

        GRANT SELECT ON risk_events TO pragya_audit_live_20261228;
        REVOKE INSERT ON risk_events FROM pragya_audit_live_20261228;
        GRANT INSERT (id, tenant_id, session_id, score, model_version, explanation, disposition)
            ON risk_events TO pragya_audit_live_20261228;
        REVOKE UPDATE, DELETE, TRUNCATE ON risk_events FROM pragya_audit_live_20261228;
        GRANT UPDATE (disposition, reviewed_by, reviewed_at) ON risk_events TO pragya_audit_live_20261228;
    END IF;

    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_vault'
               AND (rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole OR rolinherit)) THEN
        RAISE EXCEPTION 'pragya_vault must be NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE NOINHERIT';
    END IF;
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_vault') THEN
        EXECUTE format('GRANT CONNECT ON DATABASE %I TO pragya_vault', current_database());
        GRANT USAGE ON SCHEMA public TO pragya_vault;
        REVOKE ALL ON student_pii FROM PUBLIC, pragya_vault;
        GRANT SELECT, INSERT, UPDATE ON student_pii TO pragya_vault;
        REVOKE ALL ON leads FROM pragya_vault;
        GRANT SELECT (id, tenant_id) ON leads TO pragya_vault;
    END IF;
END
$$;
