import unittest

from src.worker import health_status


class WorkerSkeletonTests(unittest.TestCase):
    def test_health_status_marks_advisory_only(self) -> None:
        payload = health_status()
        self.assertEqual(payload["service"], "pragya-ml")
        self.assertEqual(payload["status"], "skeleton")
        self.assertTrue(payload["advisory_only"])


if __name__ == "__main__":
    unittest.main()
