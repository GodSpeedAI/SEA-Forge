#!/usr/bin/env python3
"""Verify Candidate 4 and Candidate 5 pre-evaluation freeze digests and guard against evaluation leakage."""
from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys

FORBIDDEN_EVAL_KEYS = frozenset({"development", "held_out", "results", "asked_after", "reduction", "verdict"})

CANDIDATES = (
    (
        "FROZEN-4.json",
        ("PROTOCOL-4.md", "held-4.dev.json", "held-4.heldout.json"),
    ),
    (
        "FROZEN-5.json",
        ("PROTOCOL-5.md", "held-5.dev.json", "held-5.heldout.json"),
    ),
)


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def verify_candidate(
    study_dir: pathlib.Path,
    frozen_name: str,
    required_files: tuple[str, ...],
    workbench_for_sensor: pathlib.Path | None,
) -> list[str]:
    frozen_path = study_dir / frozen_name
    if not frozen_path.is_file():
        return [f"missing {frozen_path}"]

    frozen = json.loads(frozen_path.read_text(encoding="utf-8"))
    errors: list[str] = []

    leaked = sorted(FORBIDDEN_EVAL_KEYS.intersection(frozen.keys()))
    if leaked:
        errors.append(f"{frozen_name} contains forbidden post-evaluation keys: {leaked}")

    if not frozen.get("frozen_at"):
        errors.append(f"{frozen_name} missing frozen_at timestamp")
    if not frozen.get("workbench_commit"):
        errors.append(f"{frozen_name} missing workbench_commit")

    for name in required_files:
        expected = frozen.get(name)
        target = study_dir / name
        if not expected:
            errors.append(f"{frozen_name} missing digest for {name}")
        elif not target.is_file():
            errors.append(f"Missing frozen file {target}")
        else:
            actual = sha256_file(target)
            if actual != expected:
                errors.append(f"{frozen_name} digest mismatch for {name}: expected {expected}, got {actual}")

    wb_expected = frozen.get("scripts/watch-held.ts (Workbench)")
    if not wb_expected:
        errors.append(f"{frozen_name} missing digest for scripts/watch-held.ts (Workbench)")
    elif workbench_for_sensor is not None:
        wb_target = workbench_for_sensor / "scripts" / "watch-held.ts"
        if not wb_target.is_file():
            errors.append(f"Missing Workbench sensor {wb_target}")
        else:
            actual = sha256_file(wb_target)
            if actual != wb_expected:
                errors.append(f"{frozen_name} digest mismatch for scripts/watch-held.ts: expected {wb_expected}, got {actual}")

    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--study-dir", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parent)
    parser.add_argument(
        "--workbench",
        type=pathlib.Path,
        default=None,
        help="Optional Workbench checkout root (at Candidate 5 commit) to verify scripts/watch-held.ts against FROZEN-5.json",
    )
    args = parser.parse_args()

    all_errors: list[str] = []
    for frozen_name, required_files in CANDIDATES:
        wb = args.workbench if frozen_name == "FROZEN-5.json" else None
        all_errors.extend(verify_candidate(args.study_dir, frozen_name, required_files, wb))

    if all_errors:
        for err in all_errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1

    print("OK: FROZEN-4.json and FROZEN-5.json digests verified and free of evaluation results")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
