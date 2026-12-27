# PRAGYA three-minute demonstration script

**Recording state:** Script prepared; no video has been recorded. Record only after the integrated API is healthy and the live workflow has passed. Use synthetic data, record locally for owner review, and do not publish without the owner's action. Independent audit status is PENDING.

## Timed walkthrough

| Time | Screen | Demonstration |
|---|---|---|
| 0:00–0:20 | Intro | Explain the admissions workflow problem: contact data is copied across fragmented tools. PRAGYA keeps staff views masked and puts communication history with the lead. |
| 0:20–0:55 | `/intake`, then counsellor dashboard | Submit a synthetic enquiry. Show input clearing, masked receipt, allocation and a pipeline stage update, only if these are passing against the live API at recording time. |
| 0:55–1:30 | Lead timeline | Show one lead's seven channel choices, timeline filters and status labels. State clearly that call, WhatsApp and SMS are simulated; no provider delivery occurs. Web chat is local, walk-in is a manual entry, and email/video remain sandbox workflows. |
| 1:30–2:05 | `/access`, then `/manager` | Show verified staff session and manager audit view. Demonstrate denial for an unregistered device or wrong network only if that specific live test passed. Never imply the browser enforces the boundary. |
| 2:05–2:30 | Manager risk panel | Current live telemetry consumer and risk-event producer are not integrated. If still absent, show the synthetic evaluation report only and explicitly call it offline synthetic evidence. Include the selected rules fallback's held-out recall of 0.40 and its limitation; do not present fixture alerts as operational. |
| 2:30–3:00 | Cost and limitations | Present the estimate in [`COST_ANALYSIS.md`](../../COST_ANALYSIS.md), its Vercel/Neon assumptions, and limitations: channel simulation, live AI producer gap if unresolved, screenshot/manual transcription risk, and pending independent verification. |

## Q&A

- **Can staff copy full student contacts?** Staff UI/API surfaces masked contacts. Screenshots and manual transcription remain possible; masking is not a complete exfiltration defense.
- **Are all channels live?** No. Channel badges distinguish simulated, local, sandbox and manual workflows. No carrier delivery claim is made.
- **Does AI score students or punish staff?** No. The optional model evaluates synthetic staff-session anomaly scenarios; it does not score students or make disciplinary/access decisions. Live telemetry integration must be described as pending until verified.
- **What is independently accepted?** State exactly what the current release tested. Independent audit remains pending until the auditor records a result.

## Before recording

1. Verify API `/health` and `/ready` are HTTP 200.
2. Verify the synthetic demo account on the configured approved device/network.
3. Run real database-backed browser flows and save the release commit and test report.
4. Remove any workflow from the walkthrough that did not pass. Keep the recording local for owner review.
