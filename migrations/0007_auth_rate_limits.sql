-- Persistent login throttling shared by all serverless instances.
CREATE TABLE login_rate_limits (
    key_hash TEXT PRIMARY KEY,
    attempts INTEGER NOT NULL CHECK (attempts > 0),
    window_started_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_login_rate_limits_window ON login_rate_limits(window_started_at);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_crm') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON login_rate_limits TO pragya_crm;
    END IF;
END
$$;
