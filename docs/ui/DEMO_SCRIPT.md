# PRAGYA three-minute production demonstration

Production URLs: https://pragya-web-seven.vercel.app/ and https://pragya-api.vercel.app/. The private screen recording at .local/secrets/PRAGYA-production-demo.webm is 3:12.32, 1280x720, 25 fps, video-only. Codex 2 verified the file metadata but did not create or inspect the screen contents. Owner content review is pending; do not publish until that review is complete. Independent audit remains PENDING.

## Walkthrough

| Time | Screen | Demonstration and disclosure |
|---|---|---|
| 0:00–0:20 | Intro | Frame the admissions privacy problem and identify the running production URLs. State that the demo uses synthetic records. |
| 0:20–0:55 | Intake and counsellor workspace | Show the public intake and masked confirmation, then open a synthetic lead. Do not show raw identifiers. The live public intake tests reported 2/2 pass. |
| 0:55–1:30 | Lead timeline | Show the timeline and the consent-authorized simulated walk-in event. Explain that a no-consent action returned 403. The API action is recorded as simulated_sent; no provider message is sent. Other channels are simulated, local, sandbox or manual as labeled. |
| 1:30–2:05 | Access and manager | Show real manager session, masked CRM, analytics and audit view. Only state network/device denial results that were tested and reported; do not imply browser UI enforces server controls. |
| 2:05–2:30 | Advisory risk panel | Show a live rules-only risk event only after it is present in the deployed manager view. Explain the 80-view synthetic window and event/audit/deduplication checks. State that inference is advisory, not calibrated and never scores students. |
| 2:30–3:00 | Cost and limitations | Present the estimated INR per-seat values in COST_ANALYSIS.md; say actual account invoices are unknown. Disclose simulation boundaries, incomplete exhaustive security review and pending independent audit. |

## Verified live evidence for narration

- Production health and readiness: HTTP 200, database connected.
- Authenticated manager CRM browser test: 1/1 passed; included masked lead detail, analytics, timeline read, task create/complete, logout and Access rendering.
- Live risk test: 1/1 passed in 27.8 minutes; authenticated 80-view telemetry, advisory explanation, audit linkage, dedupe and cross-tenant absence.
- Consent-authorized walk-in action: HTTP 202, explicitly simulated, replayed with same ID and visible in timeline.
- Rust/Python parity is verified separately; synthetic offline metrics are not production model performance.
- Independent audit: PENDING.

The existing WebM has no narration audio and still requires owner review. Do not represent it as independently approved or publish it without the owner's approval.