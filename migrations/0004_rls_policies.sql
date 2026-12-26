-- 0004_rls_policies.sql
-- Row-Level Security (RLS) and least-privilege table permissions per DATABASE.md & ARCHITECTURE.md.
-- Application roles (pragya_crm, pragya_vault, pragya_audit) must be NOSUPERUSER NOBYPASSRLS.

DO $$
DECLARE
    tbl TEXT;
    tenant_tables TEXT[] := ARRAY[
        'teams',
        'users',
        'devices',
        'sessions',
        'leads',
        'student_pii',
        'consent',
        'tasks',
        'interactions',
        'outbox',
        'audit_events',
        'risk_events'
    ];
BEGIN
    FOREACH tbl IN ARRAY tenant_tables LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', tbl);
        EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', tbl);
        EXECUTE format(
            'CREATE POLICY tenant_isolation_%I ON %I USING (tenant_id = NULLIF(current_setting(''app.current_tenant_id'', true), '''')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting(''app.current_tenant_id'', true), '''')::uuid)',
            tbl,
            tbl
        );
    END LOOP;
END
$$;

-- Least-privilege grants (applied when roles exist)
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_crm') THEN
        GRANT USAGE ON SCHEMA public TO pragya_crm;
        GRANT SELECT ON tenants TO pragya_crm;
        GRANT SELECT, INSERT, UPDATE ON teams, users, devices, sessions, leads, consent, tasks, interactions, outbox TO pragya_crm;
        -- pragya_crm is intentionally denied access to student_pii
        REVOKE ALL ON student_pii FROM pragya_crm;
    END IF;

    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_vault') THEN
        GRANT USAGE ON SCHEMA public TO pragya_vault;
        GRANT SELECT, INSERT, UPDATE ON student_pii TO pragya_vault;
        GRANT SELECT (id, tenant_id) ON leads TO pragya_vault;
    END IF;

    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_audit') THEN
        GRANT USAGE ON SCHEMA public TO pragya_audit;
        GRANT SELECT, INSERT ON audit_events TO pragya_audit;
        GRANT SELECT, INSERT, UPDATE ON risk_events TO pragya_audit;
        -- Append-only enforcement at role level for audit_events
        REVOKE UPDATE, DELETE, TRUNCATE ON audit_events FROM pragya_audit;
    END IF;
END
$$;
