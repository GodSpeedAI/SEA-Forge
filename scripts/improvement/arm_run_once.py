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
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import paired_runner as pr  # noqa: E402


def run_id_for(arm, task, repeat, arm_commit, task_commit, attempt=1):
    """Deterministic id for one run: the same arm, task, repeat, commits and attempt always name the same
    run. A re-run of a slot after an infrastructure failure is a later attempt with its own id, so the
    failed attempt's evidence is kept."""
    digest = pr.sha256_bytes(f"{arm}\n{task}\n{repeat}\n{arm_commit}\n{task_commit}".encode())
    return f"{arm}-{task}-r{repeat}-{digest[:12]}" + (f"-a{attempt}" if attempt > 1 else "")


def stored_log(code, log):
    """The bytes kept as the oracle log: its output plus the exit code, so the stored file alone
    carries the verdict and its hash covers both."""
    return log + f"\nORACLE_EXIT={'none' if code is None else code}\n".encode()


def save_run(evidence, rec, code=None, log=None):
    """The single recording path: write the oracle log (when there was an oracle) and run.json under
    `<evidence>/<run_id>/`. Returns the sha256 of the stored log."""
    run_dir = os.path.join(evidence, rec["run_id"])
    os.makedirs(run_dir, exist_ok=True)
    digest = None
    if log is not None:
        data = stored_log(code, log)
        with open(os.path.join(run_dir, "oracle.log"), "wb") as f:
            f.write(data)
        digest = pr.sha256_bytes(data)
        rec["oracle_exit"] = code
        rec["oracle_log"] = f"{rec['run_id']}/oracle.log"
        rec["oracle_log_sha256"] = digest
    with open(os.path.join(run_dir, "run.json"), "w") as f:
        json.dump(rec, f, sort_keys=True, indent=1)
        f.write("\n")
    return digest


def base_record(arm, task_id, repeat, arm_commit, task_commit, control=None, attempt=1):
    return {"schema": 1, "run_id": run_id_for(arm, task_id, repeat, arm_commit, task_commit, attempt),
            "attempt": attempt, "arm": arm, "task": task_id, "repeat": repeat, "arm_commit": arm_commit,
            "task_commit": task_commit, "control": control, "pass": False, "tokens": None,
            "overshoot_tokens": None, "seconds": 0.0, "status": "ok", "oracle_exit": None,
            "oracle_log": None, "oracle_log_sha256": None, "workspace_head": None, "workspace_source": None}


def fail_record(evidence, rec, status):
    rec["status"] = status
    save_run(evidence, rec)
    return rec


def run(args):
    repo = os.path.abspath(args.repo)
    task = json.loads(args.task_json)
    scratch = args.scratch or tempfile.mkdtemp(prefix="converged-arm-")
    os.makedirs(scratch, exist_ok=True)
    evidence = os.path.abspath(args.evidence_dir or os.path.join(scratch, "evidence"))
    rec = base_record(args.arm, task["task_id"], args.repeat, args.arm_commit, task["commit"],
                      attempt=args.attempt)
    instruction = pr.git(repo, "log", "-1", "--format=%B", task["commit"]).stdout
    if pr.sha256_bytes(instruction.encode()) != task["instruction_sha256"]:
        return fail_record(evidence, rec, "instruction_digest_mismatch")
    ns = argparse.Namespace(agent_cmd=args.agent_cmd, model=args.model, test_cmd=args.test_cmd,
                            max_tokens=args.max_tokens, max_seconds=args.max_seconds,
                            config_paths=args.config_paths)
    seen = {}

    def record(code, log, head):
        seen.update(code=code, log=log, head=head)
        return pr.sha256_bytes(stored_log(code, log))

    try:
        out = pr.one_run(ns, repo, scratch, task, args.arm, args.arm_commit, args.repeat, instruction,
                         record=record)
    except pr.Stop as stop:
        return fail_record(evidence, rec, stop.basis)
    except (RuntimeError, OSError):
        return fail_record(evidence, rec, "workspace_failed")
    rec.update({k: out[k] for k in ("pass", "tokens", "overshoot_tokens", "seconds", "status")})
    if "code" in seen:
        rec["workspace_head"] = seen["head"]
        rec["workspace_source"] = task["parent"]
        if seen["code"] is None:
            rec["status"] = "oracle_error"
            rec["pass"] = False
        save_run(evidence, rec, seen["code"], seen["log"])
    else:
        save_run(evidence, rec)
    return rec


def run_control(args):
    """A control through the same recording path, with no model: `pass` runs the oracle at the task's
    solution commit, `fail` at its parent with the commit's test files applied."""
    repo = os.path.abspath(args.repo)
    task = json.loads(args.task_json)
    scratch = args.scratch or tempfile.mkdtemp(prefix="converged-control-")
    os.makedirs(scratch, exist_ok=True)
    evidence = os.path.abspath(args.evidence_dir or os.path.join(scratch, "evidence"))
    arm = f"control-{args.control}"
    rec = base_record(arm, task["task_id"], args.repeat, task["commit"], task["commit"], args.control)
    rec["tokens"] = 0  # no model runs in a control
    rec["overshoot_tokens"] = 0
    at = task["commit"] if args.control == "pass" else task["parent"]
    tests = [t for t in task["test_files"].split(";") if t]
    t0 = time.monotonic()
    try:
        with pr.Workspace(repo, scratch, at, f"{arm}-{task['task_id']}-{args.repeat}") as wt:
            pr.apply_commit_files(repo, wt, task["commit"], tests)
            code, log = pr.run_tests_exit(args.test_cmd, task["package"], wt, args.max_seconds, tests)
            head = pr.git(wt, "rev-parse", "HEAD", check=False).stdout.strip()
    except (RuntimeError, OSError):
        return fail_record(evidence, rec, "workspace_failed")
    rec["seconds"] = round(time.monotonic() - t0, 3)
    rec["workspace_head"] = head
    rec["workspace_source"] = at
    rec["pass"] = code == 0
    if code is None:
        rec["status"] = "oracle_error"
    save_run(evidence, rec, code, log)
    return rec


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--repo", required=True)
    ap.add_argument("--scratch")
    ap.add_argument("--task-json", required=True)
    ap.add_argument("--evidence-dir", help="where run records and oracle logs are stored")
    ap.add_argument("--control", choices=["pass", "fail"],
                    help="run a no-model control through the same recording path")
    ap.add_argument("--arm")
    ap.add_argument("--arm-commit")
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--attempt", type=int, default=1, help="1 for the first run of a slot, then 2, 3 after infrastructure failures")
    ap.add_argument("--model")
    ap.add_argument("--agent-cmd")
    ap.add_argument("--test-cmd", required=True)
    ap.add_argument("--max-tokens", type=int, default=pr.MAX_TOKENS)
    ap.add_argument("--max-seconds", type=int, default=pr.MAX_SECONDS)
    ap.add_argument("--config-paths", nargs="*", default=pr.DEFAULT_CONFIG_PATHS)
    args = ap.parse_args(argv)
    if args.control:
        print(json.dumps(run_control(args), sort_keys=True))
        return 0
    for need in ("arm", "arm_commit", "model", "agent_cmd"):
        if getattr(args, need) is None:
            ap.error(f"--{need.replace('_', '-')} is required unless --control is given")
    print(json.dumps(run(args), sort_keys=True))
    return 0


if __name__ == "__main__":
    pr.stop_cleanly()
    sys.exit(main())
