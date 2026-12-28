# Live integration test setup

These Playwright specs call real API routes through a deployed or local frontend. They are separate from `web/tests/e2e`, whose preview and route-stubbed tests do not verify backend persistence. Live tests are **not run** until both API health and readiness return HTTP 200 and the owner has configured authorized synthetic accounts/records. Do not use real student data.

## Existing production URL and mode

For production verification, keep the owner's existing URLs exactly as configured:

- Frontend: `https://pragya-web-seven.vercel.app/`
- Backend: `https://pragya-api.vercel.app/` (the frontend uses its existing same-origin `/api` proxy).

Do not point tests at or promote a temporary preview as the final release. Preview deployments can be used for testing only. Before setting live mutations, require both `https://pragya-api.vercel.app/health` and `/ready` to return HTTP 200 and confirm the same origin has the reviewed integrated release. Run authenticated tests from an already approved office-network egress and registered-device context. A `403 approved source network required` response means stop and use an authorized runner; do not add a new CIDR or bypass the proxy to make the test pass.

## Required synthetic configuration

Set environment variables only in the current shell or a protected secret store. Do not save values in this file, Git, CI artifacts or test output.

```powershell
$env:PRAGYA_E2E_EXTERNAL = '1'
$env:PRAGYA_WEB_URL = 'https://pragya-web-seven.vercel.app'
$env:PRAGYA_TEST_WEB_ORIGIN = $env:PRAGYA_WEB_URL
$env:PRAGYA_LIVE_MUTATIONS = 'true'

# Primary synthetic staff manager and an existing synthetic lead in that tenant.
$env:PRAGYA_TEST_TENANT = '<synthetic-tenant-slug>'
$env:PRAGYA_TEST_EMAIL = '<synthetic-manager-email>'
$env:PRAGYA_TEST_PASSWORD = '<secret-from-protected-store>'
$env:PRAGYA_TEST_DEVICE_TOKEN = '<authorized-synthetic-device-token>'
$env:PRAGYA_TEST_LEAD_ID = '<synthetic-lead-uuid>'

# A second synthetic manager in a different tenant is mandatory for the risk
# telemetry test's cross-tenant isolation assertion.
$env:PRAGYA_CROSS_TENANT = '<second-synthetic-tenant-slug>'
$env:PRAGYA_CROSS_TENANT_EMAIL = '<second-synthetic-manager-email>'
$env:PRAGYA_CROSS_TENANT_PASSWORD = '<secret-from-protected-store>'
$env:PRAGYA_CROSS_TENANT_DEVICE_TOKEN = '<authorized-second-device-token>'

# Optional full-integration assertions. Set only for the exact synthetic event
# and explicit walk-in consent/action check you intend to exercise.
# $env:PRAGYA_TEST_RISK_SESSION_ID = '<active-synthetic-session-uuid>'
# $env:PRAGYA_TEST_RISK_EVENT_ID = '<synthetic-risk-event-uuid>'
# $env:PRAGYA_TEST_CHANNEL_CONSENT = 'granted'
```

`PRAGYA_TEST_TEAM_ID` is currently read but not used by `full-integration.spec.ts`; it is not needed. `PRAGYA_CROSS_TENANT_WEB_ORIGIN` is optional for the full integration test; the telemetry test uses the same `PRAGYA_TEST_WEB_ORIGIN` for both tenants. Credentials must be real synthetic test accounts accepted by the production authentication flow, not guessed demo values.

## Commands

From `web/`, after the health/readiness precheck and protected environment setup:

```powershell
npx.cmd playwright test --config=tests/live/playwright.config.ts
```

`tests/live/playwright.config.ts` scopes discovery to the live suite and uses one Chromium project, avoiding duplicate data-writing runs at a second viewport. `PRAGYA_E2E_EXTERNAL=1` prevents Playwright from starting a local server; `PRAGYA_WEB_URL` selects the existing production frontend. The live risk test can take close to 30 minutes because it waits for a bucket boundary and close, plus overhead; its timeout is 35 minutes.

## What the live suite does

- `ingress.spec.ts` and `admissions.spec.ts` submit only reserved synthetic example values and create lead rows. They do not delete rows.
- `full-integration.spec.ts` authenticates, reads masked CRM/timeline/analytics/audit/risk data, creates then completes a synthetic follow-up task, logs out, and optionally writes one idempotent simulated walk-in when explicitly enabled. These database records are retained for review.
- `risk-telemetry.spec.ts` authenticates two synthetic managers, records 80 reads of the configured synthetic lead in one new UTC 15-minute bucket, waits for close, and verifies the advisory event, feature explanation, one linked audit entry after replay, stable dedupe and cross-tenant absence. This adds synthetic access telemetry and a risk event; it does not modify leads or send channel messages.

The tests preserve existing data and do not run a cleanup/delete query. They are opt-in because they make persistent synthetic records. Stop immediately on an unexpected API response or an account that is not an explicitly designated synthetic test account. Save the Playwright report privately and redact authentication headers/cookies before sharing logs.
