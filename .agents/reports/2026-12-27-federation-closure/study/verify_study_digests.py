#!/usr/bin/env python3
"""Verify Candidate 4 pre-evaluation freeze digests and guard against evaluation leakage inside FROZEN-4.json."""
from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys

FORBIDDEN_EVAL_KEYS = frozenset({"development", "held_out", "results", "asked_after", "reduction", "verdict"})
REQUIRED_DIGEST_FILES = (
    "PROTOCOL-4.md",
    "held-4.dev.json",
    "held-4.heldout.json",
)


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--study-dir", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parent)
    parser.add_argument("--workbench", type=pathlib.Path, default=None, help="Optional Workbench checkout root to verify scripts/watch-held.ts digest")
    args = parser.parse_args()

    frozen_path = args.study_dir / "FROZEN-4.json"
    if not frozen_path.is_file():
        print(f"ERROR: missing {frozen_path}", file=sys.stderr)
        return 1

    frozen = json.loads(frozen_path.read_text(encoding="utf-8"))
    errors: list[str] = []

    leaked = sorted(FORBIDDEN_EVAL_KEYS.intersection(frozen.keys()))
    if leaked:
        errors.append(f"FROZEN-4.json contains forbidden post-evaluation keys: {leaked}")

    if not frozen.get("frozen_at"):
        errors.append("FROZEN-4.json missing frozen_at timestamp")
    if not frozen.get("workbench_commit"):
        errors.append("FROZEN-4.json missing workbench_commit")

    for name in REQUIRED_DIGEST_FILES:
        expected = frozen.get(name)
        target = args.study_dir / name
        if not expected:
            errors.append(f"FROZEN-4.json missing digest for {name}")
        elif not target.is_file():
            errors.append(f"Missing frozen file {target}")
        else:
            actual = sha256_file(target)
            if actual != expected:
                errors.append(f"Digest mismatch for {name}: expected {expected}, got {actual}")

    wb_expected = frozen.get("scripts/watch-held.ts (Workbench)")
    if not wb_expected:
        errors.append("FROZEN-4.json missing digest for scripts/watch-held.ts (Workbench)")
    elif args.workbench is not None:
        wb_target = args.workbench / "scripts" / "watch-held.ts"
        if not wb_target.is_file():
            errors.append(f"Missing Workbench sensor {wb_target}")
        else:
            actual = sha256_file(wb_target)
            if actual != wb_expected:
                errors.append(f"Digest mismatch for scripts/watch-held.ts: expected {wb_expected}, got {actual}")

    if errors:
        for err in errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1

    print("OK: FROZEN-4.json digests verified and free of evaluation results")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
