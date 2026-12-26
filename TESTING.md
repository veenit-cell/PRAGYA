# Acceptance tests
Run only against owned local synthetic environment. Record date, commit, command, expected result and observed result.
- Registered device and approved network: permitted scoped access.
- Unregistered/revoked device or unapproved network: denied.
- Counsellor cannot access another owner's lead; team lead limited to team.
- Masked API responses, timeline, logs and browser storage contain no raw contacts.
- Bulk export unavailable; bounded list policy enforced; every returned record audited.
- Seven channel event types converge on one lead; duplicate callbacks do not duplicate events.
- Lead capture, allocation, stage changes and three role views work.
- Audit verifier detects modification of a local test fixture; document chain limitations.
- ML held-out metrics and baseline recorded; no invented results.
- Playwright verifies main workflows; record failures and retest.

No tests have been executed yet.
