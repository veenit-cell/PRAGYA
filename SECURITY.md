# PRAGYA security note — integrated release

Scope: deployed integrated application source a57e5a1822763b8fb230e49fdecb521b332dee9e, with documentation-only commits through release branch tip ebda26def27c19640ee99f7a3d06cf95f00b049b, checked 2026-12-28. This is an implementation/evidence note, not an independent security assessment, production certification or legal opinion. Independent audit status is PENDING. Production URLs remain https://pragya-web-seven.vercel.app/ and https://pragya-api.vercel.app/.

## Implemented controls and observed evidence

- Staff authentication uses password verification, enrolled device tokens, signed proxy-derived client IP, short-lived session cookies and CSRF checks. Codex 1 reports: approved synthetic manager login 200, unsigned login 403, signed unapproved-source login 403, wrong-device login 403, logout without CSRF 403, logout with CSRF 204, and revoked session /auth/me 401. Codex 2 ran authenticated manager workflows through the existing frontend proxy from the already-approved office egress.
- Lead detail responses expose masked phone/email values. Codex 2's authenticated live CRM test passed the response non-disclosure assertion. Public intake browser tests reported 2/2 passing with reserved synthetic contacts; no real student data was used.
- Lead pages are bounded and the UI has no bulk-export control. Live tests exercised normal manager reads; this does not prove every export alias or cumulative read limit.
- Tenant scoping is enforced server-side and by database RLS. Codex 1 reports a second synthetic tenant manager saw zero leads/risk events and received 404 for a lead in the first tenant. Codex 2's telemetry test authenticated both tenants and verified that the first tenant's generated risk event/session was absent from the other tenant's risk list.
- The live telemetry test recorded 80 synthetic lead views, produced a rules-only advisory risk event after the UTC window closed, and verified one event-audit link per generated event after repeat publication with stable IDs. This verifies the tested risk publication path, not every record-view audit branch or audit-chain tamper response.
- Timeline actions require existing channel consent. The live no-consent action was denied with 403. A synthetic intake explicitly granting walk_in consent then accepted a simulated action (202), retained idempotency on replay, and showed the event in the timeline. It did not send a message to a person or provider.
- Risk inference is advisory, uses the selected rules-only implementation, and does not score students, enforce access or automate discipline. Synthetic offline evaluation is not live model-quality validation. Production metadata reports non-calibrated, synthetic-only provenance.

## Data, hosting and operational boundaries

The owner requires the existing Vercel projects, domains and Neon database to remain. Codex 1 reports final deployments in the existing pragya-web and pragya-api projects; Codex 2 directly confirmed the preserved public URLs and health/readiness responses return 200 with database connected. Existing rollback deployments are retained per the shared release handoff. No additional hosting or database was introduced.

The UI's no-export control and page-size bounds are defense in depth, not a guarantee against screenshots, transcription, privileged operators, provider processing or all exfiltration. The hash chain is tamper-evident, not immutable. Do not claim DPDP compliance without legal and operational review. Do not use real student records in demos or tests.

## Remaining limitations

- Independent security audit is PENDING.
- Full exhaustive verification of every role, device lifecycle, cumulative-read policy, view-audit path, audit-chain tamper handling, seed reproducibility and all channel consent states remains open.
- Call, WhatsApp, SMS, email, web-chat, video and walk-in UI actions are labeled simulated, local, sandbox or manual as applicable. No external delivery is claimed.
- Cost figures in COST_ANALYSIS.md are estimates from public list prices; the owner's actual Vercel/Neon plans, usage, tax, backups and operations costs are unknown.
- The live/pending/preview risk-status badge from frontend change 3153a94 is included in deployed application source a57e5a1. Codex 1 reports that source on the existing pragya-web project; Codex 2 directly confirmed both preserved URLs and all health/readiness probes return HTTP 200. No additional deployment was attempted by Codex 2.

This note accurately records observed/test-reported behavior and should not be presented as independent approval.