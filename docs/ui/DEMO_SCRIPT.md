# PRAGYA three-minute production demonstration

Production URLs: https://pragya-web-seven.vercel.app/ and https://pragya-api.vercel.app/. The private verified screen recording at .local/secrets/PRAGYA-production-demo-verified-3min.webm is 2:59.92, 1280x720, 25 fps, video-only. Codex 1 reports sampled-frame review at 0:05 and 2:55; Codex 2 independently verified the file metadata. Owner content review is pending. Do not publish without the owner approval. Independent audit remains PENDING.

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

The recording has no narration audio and remains a private owner-review artifact. Codex 1 reports sampled-frame review only; it does not narrate the walkthrough or show every workflow. Do not represent it as independently approved or publish it without the owner approval.