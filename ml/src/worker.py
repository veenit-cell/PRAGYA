"""Local ML worker skeleton (Phase 1).

No student scoring or external AI calls are permitted.
Synthetic session evaluation and Isolation Forest training are scheduled for Phase 6.
"""

from __future__ import annotations

import argparse
import json
import os
from typing import Any


def health_status() -> dict[str, Any]:
    """Return structured status for the optional ML worker skeleton."""
    return {
        "service": "pragya-ml",
        "status": "skeleton",
        "model_version": os.environ.get("ML_MODEL_VERSION", "untrained-skeleton"),
        "advisory_only": True,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="PRAGYA CRM local ML worker")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Print worker skeleton status as JSON and exit.",
    )
    args = parser.parse_args(argv)

    if args.check:
        print(json.dumps(health_status()))
        return 0

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
