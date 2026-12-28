#!/usr/bin/env python3
"""Verify Candidate 4 and Candidate 5 pre-evaluation freeze digests and guard against evaluation leakage."""
from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys
from typing import Any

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

ALLOWED_FREEZE_KEYS = {
    "FROZEN-4.json": frozenset({
        "frozen_at",
        "workbench_commit",
        "split_cutoff_utc",
        "PROTOCOL-4.md",
        "scripts/watch-held.ts (Workbench)",
        "held-4.dev.json",
        "held-4.heldout.json",
    }),
    "FROZEN-5.json": frozenset({
        "frozen_at",
        "workbench_commit",
        "split_cutoff_utc",
        "PROTOCOL-5.md",
        "scripts/watch-held.ts (Workbench)",
        "held-5.dev.json",
        "held-5.heldout.json",
    }),
}


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def find_forbidden_keys(value: Any, path: str = "$") -> list[str]:
    hits: list[str] = []
    if isinstance(value, dict):
        for k, v in value.items():
            cur = f"{path}.{k}"
            if k in FORBIDDEN_EVAL_KEYS:
                hits.append(cur)
            hits.extend(find_forbidden_keys(v, cur))
    elif isinstance(value, list):
        for i, item in enumerate(value):
            hits.extend(find_forbidden_keys(item, f"{path}[{i}]"))
    return hits


def verify_candidate(
    study_dir: pathlib.Path,
    frozen_name: str,
    required_files: tuple[str, ...],
    workbench_for_sensor: pathlib.Path | None,
) -> tuple[list[str], list[str], list[str]]:
    frozen_path = study_dir / frozen_name
    if not frozen_path.is_file():
        return [f"missing {frozen_path}"], [], []

    frozen = json.loads(frozen_path.read_text(encoding="utf-8"))
    if not isinstance(frozen, dict):
        return [f"{frozen_name} root must be a JSON object"], [], []

    errors: list[str] = []
    verified: list[str] = []
    skipped: list[str] = []

    leaked = sorted(find_forbidden_keys(frozen))
    if leaked:
        errors.append(f"{frozen_name} contains forbidden post-evaluation keys: {leaked}")

    unexpected = sorted(set(frozen.keys()) - ALLOWED_FREEZE_KEYS[frozen_name])
    if unexpected:
        errors.append(f"{frozen_name} contains unexpected keys outside closed freeze schema: {unexpected}")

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
            else:
                verified.append(f"{frozen_name}:{name}")

    wb_expected = frozen.get("scripts/watch-held.ts (Workbench)")
    if not wb_expected:
        errors.append(f"{frozen_name} missing digest for scripts/watch-held.ts (Workbench)")
    elif workbench_for_sensor is None:
        skipped.append(f"{frozen_name}:scripts/watch-held.ts")
    else:
        wb_target = workbench_for_sensor / "scripts" / "watch-held.ts"
        if not wb_target.is_file():
            errors.append(f"Missing Workbench sensor {wb_target}")
        else:
            actual = sha256_file(wb_target)
            if actual != wb_expected:
                errors.append(f"{frozen_name} digest mismatch for scripts/watch-held.ts: expected {wb_expected}, got {actual}")
            else:
                verified.append(f"{frozen_name}:scripts/watch-held.ts")

    return errors, verified, skipped


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--study-dir", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parent)
    parser.add_argument(
        "--workbench",
        type=pathlib.Path,
        default=None,
        help="Optional Workbench checkout root (at Candidate 5 commit) to verify scripts/watch-held.ts against FROZEN-5.json",
    )
    parser.add_argument(
        "--workbench-c4",
        type=pathlib.Path,
        default=None,
        help="Optional Workbench checkout root (at Candidate 4 commit f389877) to verify scripts/watch-held.ts against FROZEN-4.json",
    )
    args = parser.parse_args()

    all_errors: list[str] = []
    all_verified: list[str] = []
    all_skipped: list[str] = []
    for frozen_name, required_files in CANDIDATES:
        wb = args.workbench if frozen_name == "FROZEN-5.json" else args.workbench_c4
        errors, verified, skipped = verify_candidate(args.study_dir, frozen_name, required_files, wb)
        all_errors.extend(errors)
        all_verified.extend(verified)
        all_skipped.extend(skipped)

    if all_errors:
        for err in all_errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1

    if all_skipped:
        print(
            "PARTIAL: verified "
            + ", ".join(all_verified)
            + "; skipped sensor checks: "
            + ", ".join(all_skipped)
            + " (freeze schemas valid and free of nested evaluation keys)"
        )
    else:
        print(
            "OK: all pinned components verified ("
            + ", ".join(all_verified)
            + ") and free of nested evaluation keys"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
