import json
import unittest
from pathlib import Path

from src.evaluate import rules_score


class RustPythonRuleParityTests(unittest.TestCase):
    def test_shared_fixture_matches_python_reference(self):
        fixture_path = Path(__file__).parents[1] / "fixtures" / "rules_parity.json"
        cases = json.loads(fixture_path.read_text(encoding="utf-8"))
        for case in cases:
            with self.subTest(case=case["name"]):
                score = int(rules_score([case["features"]])[0])
                self.assertEqual(score, case["score"])
                self.assertEqual(score >= 1, case["flagged"])


if __name__ == "__main__":
    unittest.main()
