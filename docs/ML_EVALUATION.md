# Synthetic staff-session advisory evaluation — 2026-12-28

This is a local experiment on project-generated staff-session telemetry. It contains no real staff or student records, no contacts, and no student lead score. The isolated frontend/AI branch contains a rules scorer and parity adapter. Codex 1 has added a separate in-progress backend telemetry consumer and atomic risk writer in the shared deployment worktree, but its module contract is not yet integrated with this branch and no database-backed producer run has been verified. Generated labels describe four synthetic anomaly scenarios and cannot establish real-world detection performance.

## Reproduction

From `ml/`, use Python 3.12 and the pinned `requirements.txt`:

```powershell
py -3.12 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
.\.venv\Scripts\python.exe -B -m unittest discover -s tests -v
.\.venv\Scripts\python.exe -B -m src.worker --train-synthetic --seed 20261228 --artifact-dir artifacts/final-20261228
```

The generator emits 280 normal train sessions from 14 synthetic actors, 160 validation sessions from 8 other actors, and 160 held-out test sessions from 8 further actors. Validation and test each have 40 labeled anomalies. Actor IDs are disjoint and the time windows are consecutive. SHA-256 checksums for `train.jsonl`, `validation.jsonl`, and `test.jsonl` at final seed 20261228 are `62fa4960515b60c2b1f44bc4e18e808c6714d4f9fcbe69f23049e1b75a562c7d`, `ab482cd2794bedb6705031b0c12f8ef126ccdffcc03ec389cb0e59f7b97f9607`, and `90371a53c6b867cb6e5ac40aa627e9cb54d80ad5425bb126bf983af37ddc46e3`. Artifacts are ignored by Git and can be regenerated.

## Measured final-seed results

The Isolation Forest and its threshold were fit/tuned using train and validation only. A fixed rules baseline was also measured. The preset validation policy selects rules when the model's false-positive rate exceeds the rules rate by more than five percentage points; on this seed it selected rules. The held-out test was used for reporting only.

| Held-out test, 160 sessions | Precision | Recall | False-positive rate | F1 | PR-AUC |
|---|---:|---:|---:|---:|---:|
| Isolation Forest | 0.800 | 1.000 | 0.083 | 0.889 | 0.902 |
| Rules baseline / selected fallback | 1.000 | 0.400 | 0.000 | 0.571 | 0.550 |

The low selected recall is a material limitation. The model has stronger recall on this synthetic holdout but exceeded the validation false-positive guard. Do not use either output for access control, discipline, or operational risk decisions. Per-alert explanations report observed feature deviations from training medians and IQRs; they are descriptive, not causal. The manager UI must receive authorized, tenant-scoped live risk records from the integrated backend before displaying operational alerts. No production detection quality is established by this evaluation.
