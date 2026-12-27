"""Verify shared rules and explanation fixtures against the Python reference."""

import json
import unittest
from pathlib import Path

from src.evaluate import explain, rules_score
from src.generate_sessions import generate


class RustRulesParityTests(unittest.TestCase):
    def test_shared_fixture_matches_python_rules_and_explanations(self):
        fixture_path = Path(__file__).parents[1] / "fixtures" / "risk_rules_parity.json"
        cases = json.loads(fixture_path.read_text(encoding="utf-8"))
        training = generate(2026)["train"]
        for case in cases:
            with self.subTest(case=case["name"]):
                score = int(rules_score([case["features"]])[0])
                self.assertEqual(score, case["score"])
                self.assertEqual(score >= 1, case["flagged"])
                expected = explain(case["features"], training)
                expected_rows = [{"feature": key, **value} for key, value in expected.items()]
                self.assertEqual(expected_rows, case["explanation"])


if __name__ == "__main__":
    unittest.main()
