# Unified communication
Normalize events to lead_id, channel, direction, status, timestamp, provider_ref and redacted summary. Resolve contact matches through the vault. Ambiguous matches require review. Outbound actions require authorization and applicable consent. Use outbox, idempotency and authenticated callbacks.
| Channel | Initial implementation |
|---|---|
| Call | Simulated lifecycle |
| WhatsApp | Simulated delivery |
| SMS | Simulated delivery |
| Email | Local sandbox |
| Web chat | Native local chat |
| Video | Local event/link demo; actual meeting optional |
| Walk-in | Manual event form |

Provider credentials, approvals and actual delivery are unverified. Label every adapter clearly; never send to synthetic phone numbers. Production providers necessarily process some contact data.
