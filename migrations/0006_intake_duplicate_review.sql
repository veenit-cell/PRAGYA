ALTER TABLE public.leads
    ADD COLUMN duplicate_review_pending boolean NOT NULL DEFAULT false;

-- CRM may ask whether this tenant has a matching contact without reading the vault.
CREATE FUNCTION public.intake_contact_matches(p_tenant_id uuid, p_tokens text[])
RETURNS boolean
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, pg_temp
AS $$
BEGIN
    IF p_tenant_id IS NULL
        OR p_tenant_id IS DISTINCT FROM NULLIF(current_setting('app.current_tenant_id', true), '')::uuid
    THEN
        RAISE EXCEPTION 'Contact outside intake tenant scope' USING ERRCODE = 'insufficient_privilege';
    END IF;

    RETURN EXISTS (
        SELECT 1 FROM public.student_pii
        WHERE tenant_id = p_tenant_id AND match_tokens ?| p_tokens
    );
END;
$$;

REVOKE ALL ON FUNCTION public.intake_contact_matches(uuid, text[]) FROM PUBLIC;
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_vault') THEN
        ALTER FUNCTION public.intake_contact_matches(uuid, text[]) OWNER TO pragya_vault;
    END IF;

    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pragya_crm') THEN
        GRANT EXECUTE ON FUNCTION public.intake_contact_matches(uuid, text[]) TO pragya_crm;
    END IF;
END
$$;
