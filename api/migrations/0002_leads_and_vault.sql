-- 0002_leads_and_vault.sql
-- Admissions CRM leads, tasks, consent, and separately protected student_pii vault (DATABASE.md)

CREATE TABLE leads (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    team_id UUID REFERENCES teams(id) ON DELETE SET NULL,
    owner_id UUID REFERENCES users(id) ON DELETE SET NULL,
    display_name TEXT NOT NULL,
    programme TEXT NOT NULL,
    source TEXT NOT NULL,
    stage TEXT NOT NULL CHECK (
        stage IN (
            'new',
            'contacted',
            'qualified',
            'counselling_scheduled',
            'application_started',
            'enrolled',
            'closed_lost'
        )
    ),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Separately permissioned contact vault table.
-- Raw contact identifiers must never be stored in plaintext or exposed to staff routes.
CREATE TABLE student_pii (
    lead_id UUID PRIMARY KEY REFERENCES leads(id) ON DELETE CASCADE,
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    encrypted_phone BYTEA,
    phone_nonce BYTEA,
    masked_phone TEXT,
    encrypted_email BYTEA,
    email_nonce BYTEA,
    masked_email TEXT,
    match_tokens JSONB NOT NULL DEFAULT '[]'::jsonb,
    key_version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE consent (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    lead_id UUID NOT NULL REFERENCES leads(id) ON DELETE CASCADE,
    purpose TEXT NOT NULL,
    channel TEXT NOT NULL CHECK (
        channel IN ('call', 'whatsapp', 'sms', 'email', 'web_chat', 'video', 'walk_in')
    ),
    status TEXT NOT NULL CHECK (status IN ('granted', 'withdrawn', 'pending')),
    captured_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (lead_id, purpose, channel)
);

CREATE TABLE tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    lead_id UUID NOT NULL REFERENCES leads(id) ON DELETE CASCADE,
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    due_at TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('open', 'completed', 'cancelled')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at TIMESTAMPTZ
);

CREATE INDEX idx_leads_tenant_owner_stage ON leads(tenant_id, owner_id, stage);
CREATE INDEX idx_leads_tenant_team ON leads(tenant_id, team_id);
CREATE INDEX idx_student_pii_match_tokens ON student_pii USING GIN (match_tokens);
CREATE INDEX idx_consent_lead_channel ON consent(lead_id, channel);
CREATE INDEX idx_tasks_owner_due ON tasks(owner_id, due_at) WHERE status = 'open';
