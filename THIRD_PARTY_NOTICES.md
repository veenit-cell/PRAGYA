# Third-party notices
Inventory each dependency with exact version, license, source URL and required notices after lockfiles are generated. Review transitive dependencies and any provider SDK terms. SATARK and VASH are conceptual references only; do not copy their code or benchmarks. Official case states submitted code becomes TAWG property; third-party licenses remain applicable and ownership terms need review. Synthetic data generator must be original or properly licensed. No full transitive license audit completed yet (lockfiles pending `cargo` and `npm install`).

## Initial Direct Dependency Inventory (Phase 1)

### Rust (`api/Cargo.toml` — lockfile pending `cargo`)
| Crate | Declared Spec | License | Source |
|---|---|---|---|
| `axum` | `0.8` | MIT | https://crates.io/crates/axum |
| `base64` | `0.22` | MIT OR Apache-2.0 | https://crates.io/crates/base64 |
| `chacha20poly1305` | `0.10` | MIT OR Apache-2.0 | https://crates.io/crates/chacha20poly1305 |
| `chrono` | `0.4` | MIT OR Apache-2.0 | https://crates.io/crates/chrono |
| `dotenvy` | `0.15` | MIT | https://crates.io/crates/dotenvy |
| `hmac` | `0.12` | MIT OR Apache-2.0 | https://crates.io/crates/hmac |
| `rand` | `0.8` | MIT OR Apache-2.0 | https://crates.io/crates/rand |
| `serde` | `1.0` | MIT OR Apache-2.0 | https://crates.io/crates/serde |
| `serde_json` | `1.0` | MIT OR Apache-2.0 | https://crates.io/crates/serde_json |
| `sha2` | `0.10` | MIT OR Apache-2.0 | https://crates.io/crates/sha2 |
| `sqlx` | `0.8` | MIT OR Apache-2.0 | https://crates.io/crates/sqlx |
| `thiserror` | `2.0` | MIT OR Apache-2.0 | https://crates.io/crates/thiserror |
| `tokio` | `1.0` | MIT | https://crates.io/crates/tokio |
| `tower` | `0.5` | MIT | https://crates.io/crates/tower |
| `tower-http` | `0.6` | MIT | https://crates.io/crates/tower-http |
| `tracing` | `0.1` | MIT | https://crates.io/crates/tracing |
| `tracing-subscriber` | `0.3` | MIT | https://crates.io/crates/tracing-subscriber |
| `uuid` | `1.0` | MIT OR Apache-2.0 | https://crates.io/crates/uuid |

### Frontend (`web/package.json` — lockfile pending `npm install`)
| Package | Pinned Version | License | Source |
|---|---|---|---|
| `@sveltejs/adapter-node` | `6.0.7` | MIT | https://www.npmjs.com/package/@sveltejs/adapter-node |
| `@sveltejs/kit` | `3.7.0` | MIT | https://www.npmjs.com/package/@sveltejs/kit |
| `svelte` | `5.63.0` | MIT | https://www.npmjs.com/package/svelte |
| `svelte-check` | `4.8.2` | MIT | https://www.npmjs.com/package/svelte-check |
| `typescript` | `6.0.3` | Apache-2.0 | https://www.npmjs.com/package/typescript |
| `vite` | `8.4.6` | MIT | https://www.npmjs.com/package/vite |

### Optional ML Worker (`ml/requirements.txt`)
| Package | Pinned Version | License | Source |
|---|---|---|---|
| `numpy` | `2.5.5` | BSD-3-Clause | https://pypi.org/project/numpy/ |
| `scipy` | `1.18.1` | BSD-3-Clause | https://pypi.org/project/scipy/ |
| `scikit-learn` | `1.10.0` | BSD-3-Clause | https://pypi.org/project/scikit-learn/ |
| `joblib` | `1.6.0` | BSD-3-Clause | https://pypi.org/project/joblib/ |

### 2026-12-28 frontend and ML additions

| Package | Pinned version | License seen in installed package metadata | Source |
|---|---|---|---|
| `@sveltejs/adapter-vercel` | `7.0.5` | MIT | https://www.npmjs.com/package/@sveltejs/adapter-vercel |
| `cloudpickle` | `3.1.3` | BSD-3-Clause | https://pypi.org/project/cloudpickle/ |
| `narwhals` | `2.31.0` | MIT | https://pypi.org/project/narwhals/ |
| `threadpoolctl` | `3.8.0` | BSD-3-Clause | https://pypi.org/project/threadpoolctl/ |

The NumPy wheel advertises `BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0`. The SciPy wheel includes bundled OpenBLAS/LAPACK notices in its metadata. Preserve wheel license files with distributions; a complete transitive notice audit for the whole application is still open.
