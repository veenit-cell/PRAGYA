-- Cap cumulative lead-record reads per authenticated session.
CREATE TABLE session_read_budgets (
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    session_id UUID PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
    record_count INTEGER NOT NULL DEFAULT 0 CHECK (record_count BETWEEN 0 AND 200),
    window_started_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE session_read_budgets ENABLE ROW LEVEL SECURITY;
ALTER TABLE session_read_budgets FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_session_read_budgets
    ON session_read_budgets
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_crm') THEN
        GRANT SELECT, INSERT, UPDATE ON session_read_budgets TO pragya_crm;
    END IF;
END
$$;
