#!/usr/bin/env python3
"""Run ONE arm run for the converged-path experiment runner (#166).

The converged runner (crates/sea-forge-settlement, experiment_task.rs) owns ceilings, stops and the
ledger. This bridge reuses the legacy runner's single-run logic and usage accounting (`one_run`:
fresh worktree at the task's parent, the arm's configuration, the agent, the oracle) and prints one
JSON record: pass, tokens (null when unknown), overshoot_tokens, seconds, status. It decides nothing.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import paired_runner as pr  # noqa: E402


def run(args):
    repo = os.path.abspath(args.repo)
    task = json.loads(args.task_json)
    scratch = args.scratch or tempfile.mkdtemp(prefix="converged-arm-")
    os.makedirs(scratch, exist_ok=True)
    instruction = pr.git(repo, "log", "-1", "--format=%B", task["commit"]).stdout
    if pr.sha256_bytes(instruction.encode()) != task["instruction_sha256"]:
        return {"pass": False, "tokens": None, "overshoot_tokens": None, "seconds": 0.0,
                "status": "instruction_digest_mismatch"}
    ns = argparse.Namespace(agent_cmd=args.agent_cmd, model=args.model, test_cmd=args.test_cmd,
                            max_tokens=args.max_tokens, max_seconds=args.max_seconds,
                            config_paths=args.config_paths)
    try:
        rec = pr.one_run(ns, repo, scratch, task, args.arm, args.arm_commit, args.repeat, instruction)
    except pr.Stop as stop:
        return {"pass": False, "tokens": None, "overshoot_tokens": None, "seconds": 0.0,
                "status": stop.basis}
    return {k: rec[k] for k in ("pass", "tokens", "overshoot_tokens", "seconds", "status")}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--repo", required=True)
    ap.add_argument("--scratch")
    ap.add_argument("--task-json", required=True)
    ap.add_argument("--arm", required=True)
    ap.add_argument("--arm-commit", required=True)
    ap.add_argument("--repeat", type=int, required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--agent-cmd", required=True)
    ap.add_argument("--test-cmd", required=True)
    ap.add_argument("--max-tokens", type=int, default=pr.MAX_TOKENS)
    ap.add_argument("--max-seconds", type=int, default=pr.MAX_SECONDS)
    ap.add_argument("--config-paths", nargs="*", default=pr.DEFAULT_CONFIG_PATHS)
    print(json.dumps(run(ap.parse_args(argv)), sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
