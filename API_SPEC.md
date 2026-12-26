# API contract
All staff routes require authenticated, authorized device/network context. Return structured errors without sensitive values.
| Method | Route | Purpose |
|---|---|---|
| POST | /auth/login | Establish staff session |
| POST | /intake | Restricted public lead creation |
| GET | /leads | Scoped, bounded masked list |
| GET | /leads/{id} | Masked detail and audit |
| PATCH | /leads/{id}/stage | Authorized pipeline update |
| POST | /leads/{id}/assign | Team lead/manager assignment |
| GET | /leads/{id}/timeline | Redacted interactions |
| POST | /leads/{id}/actions | Authorized channel action |
| POST | /callbacks/{channel} | Authenticated provider event |
| GET | /manager/audit | Scoped audit view |
| GET | /manager/risk | Human-review alerts |

Use request validation, bounded pagination, idempotency for delivery actions and explicit simulation status. No plaintext contact read or bulk export route.
