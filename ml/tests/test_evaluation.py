import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from src.evaluate import evaluate
from src.generate_sessions import FORBIDDEN_KEYS, generate, verify_splits, write_dataset


class SyntheticEvaluationTests(unittest.TestCase):
    def test_dataset_is_reproducible_disjoint_and_contact_free(self) -> None:
        first = generate(2026)
        self.assertEqual(first, generate(2026))
        self.assertNotEqual(first["train"][0]["session_id"], generate(2027)["train"][0]["session_id"])
        verify_splits(first)
        for rows in first.values():
            for row in rows:
                self.assertFalse(FORBIDDEN_KEYS & row.keys())
        broken = {name: [r.copy() for r in rows] for name, rows in first.items()}
        broken["test"][0]["actor_id"] = broken["train"][0]["actor_id"]
        with self.assertRaisesRegex(ValueError, "Actor leakage"):
            verify_splits(broken)

    def test_manifest_checksums_and_held_out_metrics_are_measured(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            manifest = write_dataset(path)
            for filename, digest in manifest["sha256"].items():
                self.assertEqual(hashlib.sha256((path / filename).read_bytes()).hexdigest(), digest)
            report = evaluate(2026, path)
            self.assertEqual(report["held_out_test"]["selected"]["sample_count"], manifest["counts"]["test"]["total"])
            self.assertIn(report["selection"], {"rules_only", "isolation_forest"})
            self.assertTrue(report["synthetic_evaluation"])
            self.assertTrue((path / "session_model.joblib").exists())
            self.assertEqual(json.loads((path / "evaluation.json").read_text())["seed"], 2026)


if __name__ == "__main__":
    unittest.main()
