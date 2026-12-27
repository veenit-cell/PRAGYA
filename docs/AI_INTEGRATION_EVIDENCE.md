# AI integration and release evidence

Updated 2026-12-28. This records source and test status; it is not a release certification. Independent audit remains **PENDING**.

## Implemented candidate

- The offline Python evaluation uses synthetic staff-session windows only. It retains the normal-only training split, validation selection and held-out report. Its measured metrics are not production performance.
- Rust inference candidate is in `api/src/risk/inference.rs` and delegates rule thresholds to `api/src/risk_rules.rs`. It validates aligned UTC 15-minute windows, emits flagged advisory events, records rule names and feature deviations, and hashes tenant/session/window/model identity for deduplication.
- Shared parity cases and tests are in `ml/fixtures/risk_rules_parity.json`, `ml/tests/test_rust_rules_parity.py`, and `api/tests/risk_rules_parity.rs`.
- Backend-owned telemetry extraction, restricted-role risk persistence and audit code exists in the separate shared deployment checkout. It has not been merged with this branch or verified against the database.
- The existing risk UI renders the backend `RiskEvent` shape and arbitrary explanation fields. No frontend source change was needed for the agreed risk response fields.

## Evidence

| Check | Result | Evidence boundary |
|---|---|---|
| Python reference on shared feature/explanation fixture | PASS, 1 test | Local Python environment; does not execute Rust or backend integration |
| Rust parity test | NOT RUN | Offline Cargo cannot resolve `axum`; Linux workflow is prepared but has not run |
| Linux parity workflow | PREPARED, NOT EXECUTED | `.github/workflows/risk-parity.yml`; push could not authenticate from this environment |
| Live risk producer Playwright test | PREPARED, NOT EXECUTED | Authenticated synthetic read traffic, closed quarter-hour and two manager tenants required |
| Existing production frontend root | HTTP 200 | Returned HTML; this does not verify API-backed workflows |
| Production API `/health`, `/ready` | HTTP 500, HTTP 500 | Live probe on 2026-12-28; production is not ready |
| Production promotion | NOT DONE | No unverified frontend was promoted |
| Three-minute video | NOT RECORDED | Script is prepared; capture requires a passing integrated live release |

The opt-in live fixture in `web/tests/live/risk-telemetry.spec.ts` logs into two configured synthetic manager accounts through the normal authentication route, obtains the primary session id from its signed cookie for test assertions, records 80 authenticated lead-detail views within one UTC quarter-hour, waits for that window to close, then verifies the advisory event, audit linkage, stable event IDs after a repeated producer call, and absence of that event/session in the other tenant. It changes no lead fields and sends no channel action. It can take up to 15 minutes for the synthetic bucket to close.

## Integration blockers

The backend snapshot currently exports flat `risk_inference`, `risk_telemetry` and `risk_store` modules while the agreed isolated adapter path is `api/src/risk/inference.rs`. Its inference explanation currently omits `source` and triggered `rules`; its manager risk read invokes batch publication as a side effect. The live test checks these contract points. Resolve the module/interface and response shape with the backend owner before treating AI integration as complete.

The production API health endpoints returned HTTP 500 during this check. The Linux workflow is committed locally but cannot run until the branch is pushed from an authenticated GitHub environment. The exact action is `git push origin feat/frontend-ai-completion` in that environment; the workflow then downloads Cargo and Python dependencies and runs both parity suites. Live integration additionally needs these environment variables set to authorized synthetic values: `PRAGYA_LIVE_MUTATIONS=true`, `PRAGYA_TEST_WEB_ORIGIN`, `PRAGYA_TEST_TENANT`, `PRAGYA_TEST_EMAIL`, `PRAGYA_TEST_PASSWORD`, `PRAGYA_TEST_DEVICE_TOKEN`, `PRAGYA_TEST_LEAD_ID`, `PRAGYA_CROSS_TENANT`, `PRAGYA_CROSS_TENANT_EMAIL`, `PRAGYA_CROSS_TENANT_PASSWORD`, and `PRAGYA_CROSS_TENANT_DEVICE_TOKEN`. Do not place their values in Git or this report.
