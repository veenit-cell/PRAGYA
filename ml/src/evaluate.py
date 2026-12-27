"""Measured held-out evaluation of advisory staff-session anomalies."""

from __future__ import annotations

import json
from pathlib import Path
from time import perf_counter

import joblib
import numpy as np
import sklearn
from sklearn.ensemble import IsolationForest
from sklearn.metrics import average_precision_score, f1_score, precision_score, recall_score, roc_auc_score
from sklearn.pipeline import Pipeline
from sklearn.preprocessing import StandardScaler

from .generate_sessions import FEATURES, generate, verify_splits

MODEL_VERSION = "synthetic-session-iforest-1.0.0"


def _matrix(rows: list[dict]) -> np.ndarray:
    return np.asarray([[row[key] for key in FEATURES] for row in rows], dtype=float)


def rules_score(rows: list[dict]) -> np.ndarray:
    return np.asarray([
        int(row["record_view_count"] >= 80)
        + int(row["pagination_depth_max"] >= 15)
        + int(row["denied_export_attempts"] >= 2)
        + int(row["denied_scope_attempts"] >= 3)
        + int(row["off_hours_fraction"] >= 0.8 and row["device_ip_switch_count"] >= 2)
        for row in rows
    ], dtype=float)


def _metrics(rows: list[dict], score: np.ndarray, prediction: np.ndarray) -> dict:
    truth = np.asarray([row["label"] for row in rows], dtype=int)
    normal = truth == 0
    return {
        "sample_count": len(rows),
        "normal_count": int(normal.sum()),
        "anomalous_count": int((~normal).sum()),
        "precision": float(precision_score(truth, prediction, zero_division=0)),
        "recall": float(recall_score(truth, prediction, zero_division=0)),
        "f1": float(f1_score(truth, prediction, zero_division=0)),
        "false_positive_rate": float(np.mean(prediction[normal])) if normal.any() else None,
        "pr_auc": float(average_precision_score(truth, score)),
        "roc_auc": float(roc_auc_score(truth, score)),
    }


def _threshold(validation: list[dict], score: np.ndarray) -> float:
    normal = np.asarray([r["label"] == 0 for r in validation])
    truth = np.asarray([r["label"] for r in validation])
    candidates = np.unique(score)
    valid = []
    for threshold in candidates:
        prediction = score >= threshold
        false_positive_rate = np.mean(prediction[normal])
        if false_positive_rate <= 0.10:
            valid.append((f1_score(truth, prediction), float(threshold)))
    if not valid:
        return float(np.max(score) + 1)
    return max(valid)[1]


def explain(row: dict, training: list[dict]) -> dict[str, dict[str, float]]:
    """Report observed feature deviations; this is not a causal explanation."""
    result = {}
    for key in FEATURES:
        values = np.asarray([r[key] for r in training], dtype=float)
        median = float(np.median(values))
        spread = max(float(np.percentile(values, 75) - np.percentile(values, 25)), 1.0)
        deviation = abs(float(row[key]) - median) / spread
        if deviation >= 2:
            result[key] = {"observed": float(row[key]), "training_median": median, "iqr_units": round(deviation, 2)}
    return dict(sorted(result.items(), key=lambda item: -item[1]["iqr_units"])[:4])


def evaluate(seed: int = 2026, artifact_dir: Path | None = None) -> dict:
    splits = generate(seed)
    verify_splits(splits)
    train, validation, test = (splits[name] for name in ("train", "validation", "test"))
    model = Pipeline([
        ("scaler", StandardScaler()),
        ("forest", IsolationForest(n_estimators=200, max_samples="auto", contamination="auto", random_state=seed, n_jobs=1)),
    ])
    model.fit(_matrix(train))
    validation_scores = -model.decision_function(_matrix(validation))
    threshold = _threshold(validation, validation_scores)
    validation_model = _metrics(validation, validation_scores, validation_scores >= threshold)
    validation_rules_score = rules_score(validation)
    validation_rules = _metrics(validation, validation_rules_score, validation_rules_score >= 1)
    fallback = validation_model["f1"] <= validation_rules["f1"] or validation_model["false_positive_rate"] > validation_rules["false_positive_rate"] + 0.05

    started = perf_counter()
    test_scores = -model.decision_function(_matrix(test))
    latency_ms = round((perf_counter() - started) * 1000, 3)
    rule_scores = rules_score(test)
    model_prediction = test_scores >= threshold
    rule_prediction = rule_scores >= 1
    selected_prediction = rule_prediction if fallback else model_prediction
    selected_scores = rule_scores if fallback else test_scores
    report = {
        "model_version": MODEL_VERSION,
        "synthetic_evaluation": True,
        "advisory_only": True,
        "selection": "rules_only" if fallback else "isolation_forest",
        "threshold": None if fallback else threshold,
        "seed": seed,
        "sklearn_version": sklearn.__version__,
        "validation": {"isolation_forest": validation_model, "rules": validation_rules},
        "held_out_test": {
            "isolation_forest": _metrics(test, test_scores, model_prediction),
            "rules": _metrics(test, rule_scores, rule_prediction),
            "selected": _metrics(test, selected_scores, selected_prediction),
        },
        "test_inference_batch_ms": latency_ms,
        "by_role": {
            role: _metrics([r for r in test if r["role"] == role], selected_scores[[r["role"] == role for r in test]], selected_prediction[[r["role"] == role for r in test]])
            for role in ("counsellor", "team_lead", "manager")
        },
        "example_alerts": [
            {"session_id": row["session_id"], "role": row["role"], "score": round(float(score), 4), "observed_deviations": explain(row, train)}
            for row, score, flagged in zip(test, selected_scores, selected_prediction)
            if flagged
        ][:5],
        "limitations": "Synthetic telemetry only; labels come from the generator scenarios. No real-world calibration or operational risk inference.",
    }
    if artifact_dir is not None:
        artifact_dir.mkdir(parents=True, exist_ok=True)
        joblib.dump({
            "pipeline": model,
            "threshold": threshold,
            "selection": report["selection"],
            "features": FEATURES,
            "model_version": MODEL_VERSION,
            "normal_reference": train,
        }, artifact_dir / "session_model.joblib")
        (artifact_dir / "evaluation.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return report
