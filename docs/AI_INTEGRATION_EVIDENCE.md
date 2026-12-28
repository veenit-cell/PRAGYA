# AI integration and release evidence

Scope: deployed integrated application source a57e5a1822763b8fb230e49fdecb521b332dee9e on the preserved production URLs. The current release branch tip ebda26def27c19640ee99f7a3d06cf95f00b049b adds documentation-only commits. Independent audit remains PENDING. Production model calibration/performance is not claimed.

## Architecture

The Rust adapter in api/src/risk/inference.rs implements the selected rules-based staff-session anomaly detector. Python remains the reference/evaluation implementation. Shared parity fixtures are in ml/fixtures/risk_rules_parity.json and tests are in ml/tests/test_rust_rules_parity.py and api/tests/risk_rules_parity.rs. Features are staff-session operational telemetry, not student attributes. The event is explainable and advisory-only; it cannot grant/deny access or trigger discipline.

The integrated backend extracts a UTC-aligned 15-minute session window, validates features, invokes rules-only inference, persists tenant-scoped risk events with an atomic tenant/session/window/model dedupe key and writes audit linkage. These interfaces are in the integrated backend release and deployment handoff, not the frontend-only candidate API placeholder.

## Verified results

- GitHub Actions run 52183769933 on parity source ddcbad9818e4f6fd4e622bf9717eb067adf6d362 passed Rust parity 2/2, Python reference 1/1 and locked metadata validation.
- Codex 1 reports Vercel Linux locked Rust tests passed: 34 unit plus 6 parity integration tests on integrated backend source. This is reported evidence from the shared handoff.
- Codex 2 directly ran the live production Playwright telemetry spec from the already-approved office egress:
  npx.cmd playwright test --config=tests/live/playwright.config.ts risk-telemetry.spec.ts --workers=1 --timeout=2100000
  Result: 1 passed in 27.8m. Two synthetic manager tenants authenticated. Eighty lead views were recorded within one UTC 15-minute bucket. After close, the test observed a risk event with model version synthetic-session-iforest-1.0.0, rules-only selection, advisory flag, staff-session-window source and high_record_view_count explanation. It then verified one advisory_risk_event_created audit link per produced event after replay, stable IDs on repeated risk listing and absence of the first tenant's event/session in the second tenant. Persistent synthetic audit/risk rows remain in existing Neon.
- Separate live timeline action verification used a synthetic lead with explicitly granted walk_in consent. Backend returned 202 with is_simulated=true and status=simulated_sent; replay reused the same event ID; GET timeline contained the action with is_simulated and redacted_summary. A no-consent action correctly returned 403. No message was sent.
- Production health/readiness and the same-origin frontend proxy checks returned HTTP 200 with database connected. Authenticated full CRM integration passed 1/1 in 53.8s; that test read the manager risk API but did not create the telemetry risk event itself.

## Boundaries and pending work

The selected production inference is rules-only and not calibrated. Synthetic held-out metrics in ML_EVALUATION.md are offline evaluation only, not production performance. Training provenance remains synthetic-only. Do not score students or present a risk event as a finding of misconduct; the panel is for human review.

The frontend client normalizes the live backend interaction wire fields is_simulated/redacted_summary to the UI shape simulated/summary. That mapping has a passing unit test and the live action is visible in the timeline. Frontend change 3153a94 adds an explicit live/pending/preview risk API status badge; its Svelte check, 14 logic tests and production build passed, and the change is included in deployed application source a57e5a1.

Independent audit remains PENDING. Further calibration, threshold changes, automatic actions and non-synthetic training are outside this release.