-- Tenant-scoped, label-free completed staff-session telemetry and risk-event deduplication.
ALTER TABLE audit_events
    ADD COLUMN session_id UUID REFERENCES sessions(id) ON DELETE SET NULL;
CREATE INDEX idx_audit_events_tenant_session_time
    ON audit_events(tenant_id, session_id, timestamp)
    WHERE session_id IS NOT NULL;

ALTER TABLE risk_events ADD COLUMN event_key TEXT;
UPDATE risk_events SET event_key = 'legacy:' || id::text WHERE event_key IS NULL;
ALTER TABLE risk_events ALTER COLUMN event_key SET NOT NULL;
ALTER TABLE risk_events ADD CONSTRAINT risk_events_event_key_length
    CHECK (length(event_key) BETWEEN 1 AND 160);
CREATE UNIQUE INDEX idx_risk_events_dedupe
    ON risk_events(tenant_id, session_id, model_version, event_key);

CREATE TABLE session_telemetry_windows (
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    window_started_at TIMESTAMPTZ NOT NULL,
    window_ended_at TIMESTAMPTZ NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('counsellor', 'team_lead', 'manager')),
    features JSONB NOT NULL CHECK (
        jsonb_typeof(features) = 'object'
        AND features - ARRAY[
            'record_view_count', 'unique_lead_ratio', 'pagination_depth_max',
            'denied_export_attempts', 'denied_scope_attempts', 'off_hours_fraction',
            'mean_inter_view_ms', 'device_ip_switch_count'
        ] = '{}'::jsonb
        AND features ?& ARRAY[
            'record_view_count', 'unique_lead_ratio', 'pagination_depth_max',
            'denied_export_attempts', 'denied_scope_attempts', 'off_hours_fraction',
            'mean_inter_view_ms', 'device_ip_switch_count'
        ]
        AND jsonb_typeof(features->'record_view_count') = 'number'
        AND jsonb_typeof(features->'unique_lead_ratio') = 'number'
        AND jsonb_typeof(features->'pagination_depth_max') = 'number'
        AND jsonb_typeof(features->'denied_export_attempts') = 'number'
        AND jsonb_typeof(features->'denied_scope_attempts') = 'number'
        AND jsonb_typeof(features->'off_hours_fraction') = 'number'
        AND jsonb_typeof(features->'mean_inter_view_ms') = 'number'
        AND jsonb_typeof(features->'device_ip_switch_count') = 'number'
    ),
    event_key TEXT NOT NULL CHECK (length(event_key) BETWEEN 1 AND 160),
    completed_at TIMESTAMPTZ NOT NULL,
    published_at TIMESTAMPTZ,
    published_model_version TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, session_id, event_key),
    CHECK (window_started_at < window_ended_at),
    CHECK ((published_at IS NULL) = (published_model_version IS NULL))
);

ALTER TABLE session_telemetry_windows ENABLE ROW LEVEL SECURITY;
ALTER TABLE session_telemetry_windows FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_session_telemetry_windows
    ON session_telemetry_windows
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

CREATE INDEX idx_session_telemetry_pending
    ON session_telemetry_windows(tenant_id, completed_at, session_id)
    WHERE published_at IS NULL;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_crm') THEN
        GRANT SELECT, INSERT, UPDATE ON session_telemetry_windows TO pragya_crm;
    END IF;
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_audit_live_20261228') THEN
        -- The risk publisher uses only a separate, forced-RLS audit connection.
        -- It may read minimal session state and completed feature windows, mark only
        -- publication metadata, and supply the stable dedupe key on risk insert.
        GRANT SELECT (id) ON tenants TO pragya_audit_live_20261228;
        GRANT SELECT (id, tenant_id, role) ON users TO pragya_audit_live_20261228;
        GRANT SELECT (id, tenant_id, expiry, revoked_at) ON sessions TO pragya_audit_live_20261228;
        GRANT SELECT ON session_telemetry_windows TO pragya_audit_live_20261228;
        GRANT INSERT (tenant_id, session_id, window_started_at, window_ended_at,
                      role, features, event_key, completed_at)
            ON session_telemetry_windows TO pragya_audit_live_20261228;
        GRANT UPDATE (published_at, published_model_version)
            ON session_telemetry_windows TO pragya_audit_live_20261228;
        GRANT INSERT (event_key) ON risk_events TO pragya_audit_live_20261228;
    END IF;
END
$$;
