"""Isolated inference and risk-write boundary for an eventual backend adapter.

This module does not connect to a database. A backend-owned adapter must implement
the atomic, tenant-scoped insert plus append-only audit contract before production use.
"""

from __future__ import annotations

from dataclasses import dataclass
from hashlib import sha256
from typing import Protocol
from uuid import UUID

import joblib
import numpy as np

from .evaluate import FEATURES, explain, rules_score


@dataclass(frozen=True)
class SessionWindow:
    tenant_id: UUID
    session_id: UUID
    window_end_utc: str
    values: dict[str, float]

    def validate(self) -> None:
        if not self.window_end_utc or len(self.window_end_utc) > 40:
            raise ValueError("window_end_utc must be a bounded timestamp")
        if set(self.values) != set(FEATURES):
            raise ValueError("telemetry features do not match the pinned model schema")
        for name, value in self.values.items():
            if not np.isfinite(value) or value < 0:
                raise ValueError(f"invalid telemetry value for {name}")
        if not 0 <= self.values["off_hours_fraction"] <= 1:
            raise ValueError("off_hours_fraction must be between zero and one")


@dataclass(frozen=True)
class AdvisoryRisk:
    tenant_id: UUID
    session_id: UUID
    dedupe_key: str
    score: float
    model_version: str
    explanation: dict


class AtomicRiskSink(Protocol):
    def insert_risk_and_audit_once(self, event: AdvisoryRisk) -> bool:
        """Atomically validate session tenant, dedupe, insert risk and audit.

        Return True only for a newly inserted event. Backend implementation must use
        a restricted audit connection, transaction-scoped tenant context and audit
        chain writer. The ML process must not receive broad DB credentials.
        """


def risk_dedupe_key(window: SessionWindow, model_version: str) -> str:
    raw = f"{window.tenant_id}:{window.session_id}:{window.window_end_utc}:{model_version}"
    return sha256(raw.encode("utf-8")).hexdigest()


def score_window(window: SessionWindow, artifact_path: str) -> AdvisoryRisk | None:
    """Score one completed real session window; return an advisory event if flagged."""
    window.validate()
    artifact = joblib.load(artifact_path)
    features = tuple(artifact["features"])
    if features != tuple(FEATURES):
        raise ValueError("artifact feature schema does not match this worker")
    row = {name: float(window.values[name]) for name in FEATURES}
    selection = artifact["selection"]
    if selection == "rules_only":
        score = float(rules_score([row])[0])
        flagged = score >= 1
    elif selection == "isolation_forest":
        if artifact.get("threshold") is None:
            raise ValueError("Isolation Forest artifact has no validation threshold")
        score = float(-artifact["pipeline"].decision_function(
            np.asarray([[row[name] for name in FEATURES]], dtype=float)
        )[0])
        flagged = score >= float(artifact["threshold"])
    else:
        raise ValueError("unknown model selection")
    if not flagged:
        return None
    return AdvisoryRisk(
        tenant_id=window.tenant_id,
        session_id=window.session_id,
        dedupe_key=risk_dedupe_key(window, artifact["model_version"]),
        score=score,
        model_version=artifact["model_version"],
        explanation={
            "advisory_only": True,
            "source": "staff_session_window",
            "window_end_utc": window.window_end_utc,
            "selection": selection,
            "observed_deviations": explain(row, artifact["normal_reference"]),
        },
    )


def publish_window(window: SessionWindow, artifact_path: str, sink: AtomicRiskSink) -> bool:
    """Publish once through backend-owned atomic sink; no DB implementation here."""
    event = score_window(window, artifact_path)
    if event is None:
        return False
    return sink.insert_risk_and_audit_once(event)
