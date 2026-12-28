# PRAGYA three-minute demonstration script

**Recording state:** A silent 2:59.92 production screen capture is available for owner review at the ignored local path `.local/secrets/PRAGYA-production-demo-verified-3min.webm`. It shows the authenticated manager risk and audit panels, public intake page, and Access page with live API readiness. Sampled frames at 0:05 and 2:55 were visually checked; the manager session remained active during capture. The recording does not narrate this full script, demonstrate a new intake submission, or show a provider delivery. Keep it local until owner review. The preserved frontend is `https://pragya-web-seven.vercel.app/` and API is `https://pragya-api.vercel.app/`. Independent audit status is PENDING.

## Timed walkthrough

| Time | Screen | Demonstration |
|---|---|---|
| 0:00–0:20 | Intro | Explain the admissions workflow problem: contact data is copied across fragmented tools. PRAGYA keeps staff views masked and puts communication history with the lead. |
| 0:20–0:55 | `/intake`, then counsellor dashboard | Submit a synthetic enquiry. Show input clearing, masked receipt, allocation and a pipeline stage update, only if these are passing against the live API at recording time. |
| 0:55–1:30 | Lead timeline | Show one lead's seven channel choices, timeline filters and status labels. State clearly that call, WhatsApp and SMS are simulated; no provider delivery occurs. Web chat is local, walk-in is a manual entry, and email/video remain sandbox workflows. |
| 1:30–2:05 | `/access`, then `/manager` | Show verified staff session and manager audit view. Demonstrate denial for an unregistered device or wrong network only if that specific live test passed. Never imply the browser enforces the boundary. |
| 2:05–2:30 | Manager risk panel | Show operational risk events only if the integrated telemetry-to-risk workflow has passed on this release. Otherwise label the panel unavailable; state that Rust/Python rules parity passed CI while live telemetry-to-risk production remains unverified. Synthetic evaluation remains offline evidence; include the selected fallback's held-out recall of 0.40 only with its synthetic-only limitation. |
| 2:30–3:00 | Cost and limitations | Present the lower-bound Vercel/Neon estimate in [`COST_ANALYSIS.md`](../../COST_ANALYSIS.md), state that the actual account bills remain unknown, and disclose simulated/local channel behavior, any still-unverified AI integration, screenshot/manual transcription risk, and pending independent verification. |

## Q&A

- **Can staff copy full student contacts?** Staff UI/API surfaces masked contacts. Screenshots and manual transcription remain possible; masking is not a complete exfiltration defense.
- **Are all channels live?** No. Channel badges distinguish simulated, local, sandbox and manual workflows. No carrier delivery claim is made.
- **Does AI score students or punish staff?** No. The optional model evaluates synthetic staff-session anomaly scenarios; it does not score students or make disciplinary/access decisions. Live telemetry integration must be described as pending until verified.
- **What is independently accepted?** State exactly what the current release tested. Independent audit remains pending until the auditor records a result.

## Before recording

1. Verify the preserved production API `/health` and `/ready` are HTTP 200 and the production website returns HTTP 200. Keep the existing Vercel project names, domains, Neon database and environment configuration; retain the prior production deployment for rollback.
2. Verify both synthetic manager accounts on the configured approved device/network; prepare a flagged closed telemetry window using the live test's authenticated read workflow.
3. Run real database-backed browser flows and the telemetry dedupe/audit/tenant-isolation test; save the release commit and actual test report.
4. Remove any workflow from the walkthrough that did not pass. Keep the recording local for owner review.
