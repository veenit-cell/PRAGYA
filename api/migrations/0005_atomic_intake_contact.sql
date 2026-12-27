-- Keep intake atomic without granting CRM access to the contact vault table.
CREATE FUNCTION public.store_intake_contact(
    p_lead_id uuid, p_tenant_id uuid,
    p_encrypted_phone bytea, p_phone_nonce bytea, p_masked_phone text,
    p_encrypted_email bytea, p_email_nonce bytea, p_masked_email text,
    p_match_tokens jsonb, p_key_version integer, p_created_at timestamptz
) RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, pg_temp
AS $$
BEGIN
    IF p_tenant_id IS NULL
        OR p_tenant_id IS DISTINCT FROM NULLIF(current_setting('app.current_tenant_id', true), '')::uuid
        OR NOT EXISTS (
            SELECT 1 FROM public.leads
            WHERE id = p_lead_id AND tenant_id = p_tenant_id
        )
    THEN
        RAISE EXCEPTION 'Contact outside intake tenant scope' USING ERRCODE = 'insufficient_privilege';
    END IF;

    INSERT INTO public.student_pii (
        lead_id, tenant_id, encrypted_phone, phone_nonce, masked_phone,
        encrypted_email, email_nonce, masked_email, match_tokens, key_version,
        created_at, updated_at
    ) VALUES (
        p_lead_id, p_tenant_id, p_encrypted_phone, p_phone_nonce, p_masked_phone,
        p_encrypted_email, p_email_nonce, p_masked_email, p_match_tokens,
        p_key_version, p_created_at, p_created_at
    );
END;
$$;

REVOKE ALL ON FUNCTION public.store_intake_contact(
    uuid, uuid, bytea, bytea, text, bytea, bytea, text, jsonb, integer, timestamptz
) FROM PUBLIC;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_vault') THEN
        ALTER FUNCTION public.store_intake_contact(
            uuid, uuid, bytea, bytea, text, bytea, bytea, text, jsonb, integer, timestamptz
        ) OWNER TO pragya_vault;
    END IF;

    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_crm') THEN
        GRANT EXECUTE ON FUNCTION public.store_intake_contact(
            uuid, uuid, bytea, bytea, text, bytea, bytea, text, jsonb, integer, timestamptz
        ) TO pragya_crm;
    END IF;
END
$$;
