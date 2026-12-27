-- 0003_interactions_outbox_audit_risk.sql
-- Unified seven-channel timeline, transactional outbox, tamper-evident audit ledger, and risk alerts

CREATE TABLE interactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    lead_id UUID NOT NULL REFERENCES leads(id) ON DELETE CASCADE,
    actor_id UUID REFERENCES users(id) ON DELETE SET NULL,
    channel TEXT NOT NULL CHECK (
        channel IN ('call', 'whatsapp', 'sms', 'email', 'web_chat', 'video', 'walk_in')
    ),
    direction TEXT NOT NULL CHECK (direction IN ('inbound', 'outbound', 'internal')),
    status TEXT NOT NULL CHECK (
        status IN ('queued', 'simulated_sent', 'sent', 'delivered', 'received', 'failed', 'ambiguous')
    ),
    is_simulated BOOLEAN NOT NULL DEFAULT true,
    redacted_summary TEXT NOT NULL,
    provider_ref TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, channel, provider_ref)
);

CREATE TABLE outbox (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    interaction_id UUID NOT NULL REFERENCES interactions(id) ON DELETE CASCADE,
    idempotency_key TEXT NOT NULL UNIQUE,
    state TEXT NOT NULL CHECK (state IN ('pending', 'processing', 'dispatched', 'failed', 'dead_letter')),
    attempts INTEGER NOT NULL DEFAULT 0,
    next_attempt TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE audit_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    actor_id UUID REFERENCES users(id) ON DELETE SET NULL,
    resource_type TEXT NOT NULL,
    resource_id UUID,
    action TEXT NOT NULL,
    outcome TEXT NOT NULL CHECK (outcome IN ('allow', 'deny', 'error')),
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT now(),
    prev_hash TEXT NOT NULL,
    event_hash TEXT NOT NULL
);

CREATE TABLE risk_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    score DOUBLE PRECISION NOT NULL,
    model_version TEXT NOT NULL,
    explanation JSONB NOT NULL DEFAULT '{}'::jsonb,
    disposition TEXT NOT NULL CHECK (disposition IN ('open', 'acknowledged', 'benign', 'escalated')),
    reviewed_by UUID REFERENCES users(id) ON DELETE SET NULL,
    reviewed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_interactions_lead_created ON interactions(lead_id, created_at DESC);
CREATE INDEX idx_outbox_pending ON outbox(next_attempt) WHERE state IN ('pending', 'failed');
CREATE INDEX idx_audit_events_tenant_ts ON audit_events(tenant_id, timestamp DESC);
CREATE INDEX idx_risk_events_tenant_disp ON risk_events(tenant_id, disposition, created_at DESC);
