import tempfile
import unittest
from pathlib import Path
from uuid import UUID

from src.evaluate import evaluate, rules_score
from src.generate_sessions import generate
from src.live_producer import SessionWindow, publish_window, risk_dedupe_key, score_window


class MemoryAtomicSink:
    """Contract test double only; not a database or live integration result."""

    def __init__(self):
        self.keys = set()
        self.events = []

    def insert_risk_and_audit_once(self, event):
        if event.dedupe_key in self.keys:
            return False
        self.keys.add(event.dedupe_key)
        self.events.append(event)
        return True


class LiveProducerBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.artifact = Path(self.temp.name) / "session_model.joblib"
        evaluate(20261228, Path(self.temp.name))
        self.rows = generate(20261228)["test"]
        flagged = rules_score([row for row in self.rows if row["label"] == 1])
        self.anomaly = next(row for row, score in zip((r for r in self.rows if r["label"] == 1), flagged) if score >= 1)

    def tearDown(self):
        self.temp.cleanup()

    def window(self, row=None):
        row = row or self.anomaly
        from src.evaluate import FEATURES
        return SessionWindow(
            tenant_id=UUID("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"),
            session_id=UUID(row["session_id"]),
            window_end_utc=row["window_start_utc"],
            values={name: float(row[name]) for name in FEATURES},
        )

    def test_validation_rejects_unknown_missing_and_invalid_features(self):
        good = self.window()
        bad = SessionWindow(good.tenant_id, good.session_id, good.window_end_utc, {"record_view_count": 1})
        with self.assertRaises(ValueError):
            bad.validate()
        values = dict(good.values)
        values["off_hours_fraction"] = 1.4
        with self.assertRaises(ValueError):
            SessionWindow(good.tenant_id, good.session_id, good.window_end_utc, values).validate()

    def test_flagged_event_is_tenant_bound_advisory_and_deduped(self):
        window = self.window()
        event = score_window(window, str(self.artifact))
        self.assertIsNotNone(event)
        self.assertEqual(event.tenant_id, window.tenant_id)
        self.assertEqual(event.session_id, window.session_id)
        self.assertEqual(len(event.dedupe_key), 64)
        self.assertTrue(event.explanation["advisory_only"])
        self.assertEqual(event.dedupe_key, risk_dedupe_key(window, event.model_version))
        sink = MemoryAtomicSink()
        self.assertTrue(publish_window(window, str(self.artifact), sink))
        self.assertFalse(publish_window(window, str(self.artifact), sink))
        self.assertEqual(len(sink.events), 1)


if __name__ == "__main__":
    unittest.main()
