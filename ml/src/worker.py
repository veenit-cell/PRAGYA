"""Local advisory staff-session evaluation entry point.

Training uses generated synthetic telemetry only. No student scoring, external AI
calls, or operational alert publication occurs here.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any


def health_status() -> dict[str, Any]:
    """Return structured status without claiming a live model or API integration."""
    return {
        "service": "pragya-ml",
        "status": "skeleton",
        "model_version": "untrained-skeleton",
        "advisory_only": True,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="PRAGYA CRM local ML worker")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Print deployment worker status as JSON and exit.",
    )
    parser.add_argument("--train-synthetic", action="store_true", help="Generate and evaluate synthetic sessions locally")
    parser.add_argument("--seed", type=int, default=2026)
    parser.add_argument("--artifact-dir", type=Path, default=Path("artifacts"))
    args = parser.parse_args(argv)

    if args.check:
        print(json.dumps(health_status()))
        return 0

    if args.train_synthetic:
        from .evaluate import evaluate
        from .generate_sessions import write_dataset

        manifest = write_dataset(args.artifact_dir, args.seed)
        report = evaluate(args.seed, args.artifact_dir)
        print(json.dumps({
            "classification": manifest["classification"],
            "selection": report["selection"],
            "held_out_test": report["held_out_test"]["selected"],
            "artifact_dir": str(args.artifact_dir),
        }, sort_keys=True))
        return 0

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
