# Three-Minute Demo Script & Q&A Prep (`PRAGYA CRM`)

Aligned with [`CANONICAL_BUILD_SEQUENCE.md`](../../PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md) (`P0-SEQ-1`, canonical Phase 8 Delivery) and [`ARCHITECTURE_DECISIONS.md`](../../PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) (`P0-ARCH-1`).  
**Rule**: Demonstrate **only** independently verified working features and measured evidence from the current source build (`Phase 0` currently `BLOCKED`; Phases 1–8 `NOT REVIEWED`); state local-only simulation boundaries (`AD-12`), optional Phase 6 AI status (`AD-14`), and open gaps explicitly. Do not claim external carrier delivery or production compliance.

## Timed Walkthrough (3:00)

| Window | Route / Screen | Talking Points & Actions |
|---|---|---|
| **0:00 – 0:20** | Context / Title | Explain admissions PII leakage (counsellors copying phone/email off laptops) and fragmented 7-channel outreach across calls, WhatsApp, SMS, email, web chat, video, and walk-ins. |
| **0:20 – 0:55** | `/intake` -> `/` (`Counsellor`) | Capture a synthetic enquiry (`@example.edu`, `+91-00000-001xx`), show raw inputs clear immediately, show auto-allocation and masked confirmation (`******01xx`), then advance pipeline stage on `/` via keyboard quick-transition. |
| **0:55 – 1:30** | `/` (`TimelineComposer`) | Open `Masked Contact Card` (no raw identifiers, no export button). Send/log interactions in the 7-channel composer (including Walk-in Desk) and filter the chronological timeline, explicitly noting `Simulated` vs `Local Sandbox` / `Native Local` / `Manual Form` badges. |
| **1:30 – 2:05** | `/access` & `/manager` | Show deny-by-default `401`/`403` access boundary when unauthenticated or on an unregistered/revoked device or wrong network, then show Manager's `Enrolled Device Approvals` and `Record-Level Audit Ledger`. |
| **2:05 – 2:30** | `/manager` (`RiskReviewPanel`) | Show `Advisory Session Risk Review` queue, observed feature deviations (`record_view_count`, `denied_export_attempts`, etc.), human disposition (`Acknowledge` / `Mark Benign` / `Escalate`), and held-out synthetic evaluation summary (only actual measured metrics). |
| **2:30 – 3:00** | Cost & Limitations | Present monthly INR per-counsellor cost formula `(F + O + U)/N + L` across 10/25/50/100 seats, and state limitations honestly: simulated carriers, screenshots/manual transcription not eliminated by software alone, and production KMS/anchoring as next milestones. |

## Anticipated Judging Q&A
- **Q: Can a counsellor still photograph the screen or memorize a masked suffix?**  
  A: The UI never renders the full phone or email (`+91-******0101`, `a***@example.edu`), so staff cannot copy reusable contact identifiers. Screenshots/manual transcription of display names cannot be eliminated by software alone and are disclosed as a residual limitation in `SECURITY.md`.
- **Q: Are all seven channels live carrier integrations today?**  
  A: No. Call, WhatsApp, and SMS are simulated; Email and Video use local sandboxes; Web Chat is native local; Walk-in is a manual campus form. Every channel is explicitly badged in the UI so simulated events are never misrepresented as live delivery.
- **Q: Does the AI automatically punish staff or score students?**  
  A: No. There is zero student scoring and zero automated disciplinary action. The Isolation Forest flags unusual session behavior for human manager review only.
