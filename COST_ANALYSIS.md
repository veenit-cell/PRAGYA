# Monthly cost-per-counsellor estimate (INR)

**Estimate date:** 2026-12-28. This is a transparent, lower-bound scenario for the existing Vercel projects and existing Neon database. It is not the owner's invoice, quote, production capacity estimate or authorization to upgrade/purchase anything. The configured plans and current bills were not available to this worktree. Keep Vercel and Neon as the only application hosting/database services; replace these assumptions with the existing account bills before treating the figure as actual cost.

## Assumptions used for the illustrative base case

| Cost item | Monthly assumption | Basis and limits |
|---|---:|---|
| Vercel platform | $20.00 | Public Pro platform fee, assuming the existing projects are already on one Pro team. Includes $20 usage credit. If the current team is Hobby, use its actual plan instead; do not upgrade for this estimate. Excess usage, additional deploying seats, taxes and account-specific charges are excluded. |
| Neon compute | $6.36 | Estimate: existing Neon Launch at 0.25 CU for 8 active hours/day × 30 days = 60 CU-hours × $0.106/CU-hour. Actual compute size and active hours are unknown. |
| Neon storage | $3.50 | Estimate: 10 GB × $0.35/GB-month on Launch. Actual database size/plan are unknown. |
| Backups, restore history, egress overages, operational labor | Not priced | Current account settings, usage and labor assumptions are unavailable. These are not assumed to be free. |
| Channel usage | $0 in this candidate | Calls, WhatsApp, SMS and email are not sent to external providers by the candidate; channel actions are simulated, local, sandbox or manual. Any future provider cost is excluded. |
| Application counsellor license (`L`) | $0 | No separate per-counsellor license is used by this code. Vercel deployment-team seats are a separate infrastructure cost and are not student/counsellor seats. |

Illustrative infrastructure subtotal: **$29.86/month**, before the unpriced items above. `F = Vercel + Neon = $29.86`; `O = 0` only for this infrastructure-only arithmetic, not a claim that operations require no labor; `U = $0` only because external messaging is not active; `L = $0` as above. The actual product total is therefore **unknown and higher or equal** once the omitted items and actual account plan are included.

## Per-seat calculation

The case formula is `monthly cost per counsellor = (F + O + U) / N + L`. For the illustrative subtotal, use `₹92.8311 per USD` (last surfaced FBIL reference fixing, 2026-12-24; rate source linked below), `F = $29.86`, and `N` as the counsellor count.

| Counsellors (`N`) | Subtotal/month | Estimated INR per counsellor/month |
|---:|---:|---:|
| 10 | $29.86 | ₹277 |
| 25 | $29.86 | ₹111 |
| 50 | $29.86 | ₹55 |
| 100 | $29.86 | ₹28 |

Rounded to the nearest rupee. The calculation does not include GST/other taxes, backup/restore configuration, maintenance labor, additional Vercel seats, usage beyond included credits, high-availability requirements, or provider messaging. Do not present these lower-bound figures as the complete cost of a production deployment.

## Dated public price references

- [Vercel pricing](https://vercel.com/pricing) and [Vercel Pro plan details](https://vercel.com/docs/plans/pro-plan): public page lists Pro at $20/month with $20 usage credit; account tier and usage were not inspected.
- [Neon pricing](https://neon.com/pricing) and [Neon plan rates](https://neon.com/docs/introduction/plans): current public page lists Launch compute at $0.106/CU-hour and paid storage at $0.35/GB-month; the project tier/usage were not inspected.
- [FBIL USD/INR reference rate table, republished with source attribution](https://data.indiadispatch.com/capital-markets/daily-benchmarks/fbil-usd-inr-reference-rate): ₹92.8311/USD on 2026-12-24, the latest rate surfaced for this estimate date. Conversion is indicative, not a bank settlement quote.

No comparable TAWG demo-product cost was supplied or measured. The case's cost score (`15 × lowest comparable cost / ours`) is not calculated. Exact completion action: owner supplies or confirms the existing Vercel and Neon billing tiers/usage, applicable tax treatment, backup settings and the required operations-cost assumption; no new purchase is needed to provide that evidence.
