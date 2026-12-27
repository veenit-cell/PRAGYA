# Optional Advisory ML Session Dataset Provenance & Evaluation Plan (`P0-003`)

**Status**: Phase 0 Plan Only (Conditional Canonical Phase 6 per `P0-ARCH-1` / `P0-SEQ-1`)  
**Owner**: Antigravity (`ML owner` for `P0-003`)  
**Prerequisite Gate**: No synthetic ML model training or learned scoring runs until Phases 0–5, synthetic CRM seed validation (`P0-011`), privacy/security controls (`P0-012`), and database integrity are independently verified. Essential CRM operations and manager workflows work independently using deterministic rules fallback (`ml/src/worker.py` currently remains a health skeleton).

---

## 1. Separation from Core CRM Seed (`P0-011`)
- The **core CRM synthetic seed** (`api/src/crm/seed.rs`, owned by Codex 1 under `P0-011`) populates tenants, teams, staff, masked leads, sealed contacts, consent rows, and tasks.
- The **optional ML session anomaly dataset** (planned here under `P0-003`) is a **separate synthetic staff-session behaviour dataset** derived exclusively from synthetic telemetry/seed configurations and deterministic synthetic generators. It contains zero student contact identifiers (`phone`, `email`) and zero real staff or student records.

---

## 2. Dataset Provenance & Manifest Specification
When executed at conditional Phase 6, the generator (`ml/src/generate_sessions.py`, planned) will emit data plus a SHA-256 manifest (`ml/artifacts/session_dataset_manifest.json`) capturing:
- **Source**: 100% synthetic rule-based + seeded stochastic session simulator authored inside `PRAGYA` (`ml/`). No external human datasets, scraping, or production logs.
- **License**: Project-authored synthetic fixture (`Proprietary` / repository license matching `ml/pyproject.toml`), zero third-party corpus restrictions.
- **Generator Version & Seed**: Semantic generator version, explicit PRNG seed (`numpy.random.Generator(PCG64(seed))`), pinned library versions (`numpy==2.5.5`, `scipy==1.18.1`, `scikit-learn==1.10.0`, `joblib==1.6.0` per `ml/requirements.txt`), and UTF-8 canonical JSON SHA-256 checksums for generated train/validation/test files.
- **Classification**: `synthetic-session-telemetry` (explicitly labeled synthetic in manifests and UI `Held-Out Evaluation Summary` card).

---

## 3. Schema & Label Definitions
Each row represents one synthetic **staff session behaviour summary** (never a student record and never used for student scoring):
- `session_id` (synthetic UUID string)
- `actor_id` (synthetic staff UUID), `role` (`counsellor` | `team_lead` | `manager`), `tenant_id`
- `window_start_utc` (ISO-8601 UTC timestamp, chronologically ordered across multi-week synthetic windows)
-Numeric features (privacy-safe behavioural counts/rates only):
  - `record_view_count` (int >= 0)
  - `unique_lead_ratio` (float in `[0, 1]`)
  - `pagination_depth_max` (int >= 0)
  - `denied_export_attempts` (int >= 0)
  - `denied_scope_attempts` (int >= 0)
  - `off_hours_fraction` (float in `[0, 1]`)
  - `mean_inter_view_ms` (float > 0)
  - `device_ip_switch_count` (int >= 0)
- `label`: binary evaluation ground truth (`normal` = 0, `anomalous` = 1) generated *only* for validation/test evaluation sets across documented synthetic scenarios (bulk scraping burst, repeated pagination sweep, off-hours cross-scope probing, denied export probing). Training uses **`normal` sessions only** (unsupervised/one-class setting).

---

## 4. Disjoint Entity & Temporal Split Strategy (Anti-Leakage)
1. **Strict Actor (`actor_id`) AND Time-Window Separation**: The synthetic generator will simulate a fixed pool of `30` synthetic staff actors partitioned with **zero actor overlap AND chronological separation** across all three splits (not merely holding out anomalous actors):
   - **Train split**: `14` train-only `actor_id`s across synthetic weeks 1–2 (`normal` sessions only, `label == 0`).
   - **Validation split**: `8` distinct val-only `actor_id`s across synthetic week 3 (`normal` + synthetic anomalous sessions) used strictly for threshold/contamination selection.
   - **Held-out Test split**: `8` distinct test-only `actor_id`s across synthetic week 4 (`normal` + held-out synthetic anomaly mixes), untouched until final Phase 6 evaluation.
   - **Optional Repeated-Actor Extension (Out of Primary Scope)**: If a future per-actor baseline comparison is added, it will be stored as a separate evaluated artifact enforcing causal expanding windows (`train_end < val_start <= val_end < test_start` per actor) and never mixed into the primary actor-disjoint Isolation Forest metrics.
2. **Mandatory Split-Integrity Assertions (Verified at Phase 6 Gate)**:
   - Pairwise entity disjointness: `actors(train) ∩ actors(val) == ∅`, `actors(train) ∩ actors(test) == ∅`, `actors(val) ∩ actors(test) == ∅`.
   - Temporal monotonicity: `max(window_start_utc in train) < min(window_start_utc in val)` and `max(window_start_utc in val) < min(window_start_utc in test)`.
   - Label & ID hygiene: `unique(session_id) == total_rows`, `labels(train) == {0}`, and both `{0, 1}` present in validation and held-out test splits.
3. **Preprocessing Isolation**: `StandardScaler` / feature statistics fit **exclusively** on the training split inside a pinned `sklearn.pipeline.Pipeline` (`IsolationForest` with fixed `random_state` and `joblib` serialization).

---

## 5. Prerequisite Gate (`P0-018`) & Phase 6 Holdout Policy
- **Strict Hold on AI Code**: `ml/src/worker.py` remains an untrained health skeleton until Phases 0–5 and `P0-018` (synthetic CRM seed, privacy safeguards, DB integrity, reproducibility) pass independent audit verification. Neither `ml/src/generate_sessions.py` nor trained model artifacts will be added prematurely.

## 5. Evaluation, Baselines, Calibration & Fallback (`Phase 6 Gate`)
- **Mandatory Baseline Comparison**: Compare `IsolationForest` against a deterministic **rules-only baseline** (e.g., triggering on `record_view_count`, `denied_export_attempts`, `denied_scope_attempts`, and off-hours thresholds). If `IsolationForest` fails to beat or adds excessive false positives over rules, retain rules-only.
- **Metrics Reported Only From Measured Runs**: Precision, recall, PR-AUC / ROC-AUC, false-positive rate (FPR) on normal sessions, subgroup check across staff roles (`counsellor`, `team_lead`, `manager`), threshold calibration curve, and per-batch inference latency (`ms`).
- **Governance & Human Override**: Advisory signals map strictly to Manager `/manager` `RiskReviewPanel` human disposition (`open -> acknowledged | benign | escalated`). Zero automated account suspension, zero disciplinary automation, and zero student scoring.
