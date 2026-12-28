"""Reproducible, contact-free synthetic staff-session dataset for advisory evaluation."""

from __future__ import annotations

import hashlib
import json
import uuid
from datetime import datetime, timedelta, timezone
from pathlib import Path

import numpy as np

GENERATOR_VERSION = "1.0.0"
FEATURES = (
    "record_view_count", "unique_lead_ratio", "pagination_depth_max",
    "denied_export_attempts", "denied_scope_attempts", "off_hours_fraction",
    "mean_inter_view_ms", "device_ip_switch_count",
)
SPLITS = {"train": (0, 14, 0, 14), "validation": (14, 22, 14, 7), "test": (22, 30, 21, 7)}
START = datetime(2026, 1, 1, tzinfo=timezone.utc)
FORBIDDEN_KEYS = {"phone", "email", "display_name", "student_id", "lead_id"}


def _normal(rng: np.random.Generator) -> dict:
    return {
        "record_view_count": int(rng.poisson(17) + 1),
        "unique_lead_ratio": round(float(rng.uniform(0.35, 0.85)), 3),
        "pagination_depth_max": int(rng.integers(1, 5)),
        "denied_export_attempts": 0,
        "denied_scope_attempts": int(rng.random() < 0.025),
        "off_hours_fraction": round(float(rng.beta(1, 10)), 3),
        "mean_inter_view_ms": round(float(rng.uniform(25_000, 100_000)), 1),
        "device_ip_switch_count": int(rng.random() < 0.02),
    }


def _anomaly(row: dict, scenario: int, subtle: bool = False) -> dict:
    row = row.copy()
    if scenario == 0:  # rapid bulk viewing
        row.update(record_view_count=125, unique_lead_ratio=0.98, mean_inter_view_ms=800)
    elif scenario == 1:  # deep pagination sweep
        row.update(record_view_count=92, pagination_depth_max=22, unique_lead_ratio=0.96)
    elif scenario == 2:  # cross-scope probing outside office hours
        row.update(denied_scope_attempts=8, off_hours_fraction=0.94, device_ip_switch_count=4)
    else:  # repeated export denials
        row.update(denied_export_attempts=5, record_view_count=70, pagination_depth_max=12)
    if subtle:
        # Unseen held-out variants test whether selection survives weaker signals.
        variants = (
            {"record_view_count": 70, "mean_inter_view_ms": 1_100},
            {"record_view_count": 60, "pagination_depth_max": 12},
            {"denied_scope_attempts": 2, "off_hours_fraction": 0.78, "device_ip_switch_count": 1},
            {"denied_export_attempts": 1, "record_view_count": 62, "pagination_depth_max": 10},
        )
        row.update(variants[scenario])
    return row


def generate(seed: int = 2026, sessions_per_actor: int = 20) -> dict[str, list[dict]]:
    if sessions_per_actor < 8:
        raise ValueError("At least eight sessions per actor are needed for the scenario mix")
    rng = np.random.Generator(np.random.PCG64(seed))
    out: dict[str, list[dict]] = {}
    for split, (first_actor, last_actor, first_day, days) in SPLITS.items():
        rows = []
        for actor in range(first_actor, last_actor):
            role = ("counsellor", "team_lead", "manager")[actor % 3]
            for sequence in range(sessions_per_actor):
                anomalous = split != "train" and sequence % 4 == 0
                day = first_day + sequence % days
                timestamp = START + timedelta(days=day, hours=8 + sequence // days)
                features = _normal(rng)
                if anomalous:
                    features = _anomaly(
                        features, (actor + sequence // 4) % 4,
                        subtle=(split == "validation" and sequence % 12 == 0)
                        or (split == "test" and sequence % 8 == 0),
                    )
                rows.append({
                    "session_id": str(uuid.uuid5(uuid.NAMESPACE_URL, f"pragya:{seed}:{actor}:{sequence}")),
                    "actor_id": str(uuid.uuid5(uuid.NAMESPACE_URL, f"pragya:actor:{seed}:{actor}")),
                    "tenant_id": str(uuid.uuid5(uuid.NAMESPACE_URL, "pragya:synthetic-tenant")),
                    "role": role,
                    "window_start_utc": timestamp.isoformat().replace("+00:00", "Z"),
                    "label": int(anomalous),
                    **features,
                })
        rows.sort(key=lambda row: (row["window_start_utc"], row["session_id"]))
        out[split] = rows
    verify_splits(out)
    return out


def verify_splits(splits: dict[str, list[dict]]) -> None:
    if set(splits) != set(SPLITS):
        raise ValueError("Train, validation, and test splits are required")
    actors = [{row["actor_id"] for row in splits[name]} for name in SPLITS]
    if any(actors[i] & actors[j] for i, j in ((0, 1), (0, 2), (1, 2))):
        raise ValueError("Actor leakage between splits")
    if not (max(r["window_start_utc"] for r in splits["train"]) < min(r["window_start_utc"] for r in splits["validation"]) < max(r["window_start_utc"] for r in splits["validation"]) < min(r["window_start_utc"] for r in splits["test"])):
        raise ValueError("Time leakage between splits")
    rows = [row for part in splits.values() for row in part]
    if len({row["session_id"] for row in rows}) != len(rows):
        raise ValueError("Duplicate session IDs")
    if {row["label"] for row in splits["train"]} != {0}:
        raise ValueError("Training split must contain only normal sessions")
    for name in ("validation", "test"):
        if {row["label"] for row in splits[name]} != {0, 1}:
            raise ValueError(f"{name} needs normal and anomalous examples")
    for row in rows:
        if FORBIDDEN_KEYS & row.keys() or not all(key in row for key in FEATURES):
            raise ValueError("Unexpected private or missing feature field")


def write_dataset(directory: Path, seed: int = 2026) -> dict:
    splits = generate(seed)
    directory.mkdir(parents=True, exist_ok=True)
    checksums = {}
    counts = {}
    for name, rows in splits.items():
        data = "".join(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n" for row in rows)
        (directory / f"{name}.jsonl").write_text(data, encoding="utf-8", newline="\n")
        checksums[f"{name}.jsonl"] = hashlib.sha256(data.encode()).hexdigest()
        counts[name] = {"total": len(rows), "anomalous": sum(r["label"] for r in rows)}
    manifest = {
        "classification": "synthetic-session-telemetry",
        "source": "project-authored seeded simulator; no real records or external corpus",
        "license": "Proprietary",
        "generator_version": GENERATOR_VERSION,
        "seed": seed,
        "features": list(FEATURES),
        "sha256": checksums,
        "counts": counts,
        "numpy_version": np.__version__,
    }
    (directory / "session_dataset_manifest.json").write_text(
        json.dumps(manifest, sort_keys=True, indent=2) + "\n", encoding="utf-8"
    )
    return manifest
