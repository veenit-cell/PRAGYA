# AI integration and release evidence

Updated 2026-12-28 for frontend/AI candidate `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`. This is source/test evidence, not a release certification. Independent audit remains **PENDING**.

## Implemented AI candidate

- `api/src/risk/inference.rs` is the Rust rules inference adapter. It validates finite, nonnegative session-window features, enforces a UTC-aligned 15-minute window, delegates thresholds to the existing Rust rules, emits flagged events only, provides advisory/explainability fields and creates a stable tenant/session/window/model deduplication key.
- The shared fixture is `ml/fixtures/risk_rules_parity.json`; Python reference test is `ml/tests/test_rust_rules_parity.py`; Rust parity test is `api/tests/risk_rules_parity.rs`.
- The offline evaluation uses generated staff-session behavior only. Its metrics in [`ML_EVALUATION.md`](ML_EVALUATION.md) are synthetic held-out measurements, not live production quality. No student scoring is performed. Alerts are advisory and must not trigger access or disciplinary actions.
- Backend owner reports telemetry extraction and atomic risk/audit persistence in a separate integration worktree. Those files and interfaces have not been merged into this candidate. The shared handoff records the owner-reported contract; production behavior remains unverified.

## Verified evidence

| Check | Result | Evidence boundary |
|---|---|---|
| Rust and Python rules/explanation parity | PASS: Rust 2 tests; Python reference 1 test | [GitHub Actions run 52183769933](https://github.com/veenit-cell/PRAGYA/actions/runs/52183769933), exact head `ddcbad9818e4f6fd4e622bf9717eb067adf6d362`; Linux also passed committed-lock `cargo metadata --locked`. |
| Svelte diagnostics | PASS: 0 errors, 0 warnings | `cd web; npm.cmd run check` on the candidate. |
| Frontend production build | PASS | `cd web; npm.cmd run build` on the candidate. |
| Node UI/contract suite | PASS: 25/25 | `cd web; node --test --test-isolation=none tests/*.test.mjs`. |
| Desktop/mobile browser regression | PASS: 16/16 | `cd web; npx.cmd playwright test --config=playwright.config.ts`; client-only preview and route-stubbed API tests, not live backend. |
| Live telemetry-to-risk test | PREPARED, NOT EXECUTED | `web/tests/live/risk-telemetry.spec.ts`; requires healthy API, approved source network, two authorized synthetic managers in distinct tenants, a synthetic lead and up to 30 minutes for a closed-window run. |
| Full live authentication/CRM/timeline/analytics/risk test | PREPARED, NOT EXECUTED | `web/tests/live/full-integration.spec.ts`; this runner's real manager login returned HTTP 403 `approved source network required`. Requires approved office-network/registered-device runner plus authorized synthetic account/lead. |
| Live public intake browser flows | PASS: 2/2 | `admissions.spec.ts` and `ingress.spec.ts` against the existing production frontend URL; masked receipt, form clearing, allocation response and unauthenticated staff denial passed. Three reserved synthetic submissions were exercised; no database query was made. |
| Public production frontend | HTTP 200 | Root HTML probe only; does not verify app workflows. |
| Public production API `/health`, `/ready` | HTTP 200, HTTP 200 | Latest direct probe returned `database: connected` after Codex 1 deployment `dpl_927qcxSkPfMX1u3ooNnbUjujRppq`; frontend same-origin `/api/health` and `/api/ready` also returned 200. |
| Frontend promotion / demo recording | NOT DONE / NOT RECORDED | No frontend candidate promotion was made and no recording exists. |

## Live telemetry test fixture and safety boundary

The controlled risk test opens authenticated sessions using the configured synthetic managers, waits for a new UTC quarter-hour, records 80 authenticated views of the configured synthetic lead, waits for the window to close, then reads the manager risk and audit APIs. It checks rules-only explanation, source and trigger, risk/audit linkage, exactly one audit row after replay, stable event IDs and cross-tenant absence. It sends no channel message and changes no lead fields. Because it may wait for the next quarter-hour and then for that full window to close, the run can take nearly 30 minutes plus overhead. It uses an existing Neon database if run at the production URL and leaves synthetic access-audit telemetry/risk evidence; use only an explicitly authorized synthetic tenant and retain those records for review.

The run instructions and environment variable names are in [`web/tests/live/README.md`](../web/tests/live/README.md). Never put credentials in Git or the evidence report. Do not run while API `/health` or `/ready` is non-200.

## Integration blockers

1. Production API health/readiness now return HTTP 200 with database connected. This runner's manager login is rejected with HTTP 403 `approved source network required`; authenticated CRM/timeline/analytics/risk tests must run from an approved office-network/registered-device environment. Do not widen the approved CIDR to make this runner pass.
2. The production frontend `/api/health` and `/api/ready` proxy paths return 200 and live public intake passed, but the authenticated live suite has not run. AI risk-event production, cross-tenant isolation, atomic deduplication and audit linkage remain unverified. Risk telemetry test also requires a second synthetic manager in a different tenant; those credentials are not present in the available protected demo credential file.
3. The frontend/AI candidate does not yet contain the backend owner's telemetry consumer/store/auth revision. Merge requires the backend owner's canonical source and manifest/lock resolution; do not copy this branch's `api/Cargo.lock` into a backend manifest with different dependencies without regenerating it.
4. Existing production URLs and Neon data must be preserved. Promote the frontend only after the authenticated live tests pass against the reviewed integrated contract. Keep rollback available in the existing Vercel deployment history.
5. The demo video is not recorded. Record it only after the integrated live flow passes; keep it local for owner review.
