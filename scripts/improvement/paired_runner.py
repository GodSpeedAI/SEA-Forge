#!/usr/bin/env python3
"""Paired runner for verifiable improvement (spec #158, design section 6).

Generalizes the T18 procedure (.agents/evidence/godspeed-bounded-judgment/T18/run_paired.py, left
untouched). Standard library plus `yaml`. Phases: build-tasks, run, regression-draft, score, report.

The runner reads a contract only through `sea-forge contract show --json`, runs
`sea-forge contract verify` before every run and before scoring, and never writes under the
contracts root. Evidence goes to `<repo>/.agents/evidence/improvement/<contract-id>/`.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import os
import re
import signal
import shlex
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rules  # noqa: E402

VERSION = "1"
HERE = os.path.dirname(os.path.abspath(__file__))
MAX_TOKENS = 150_000
MAX_SECONDS = 900
TASK_COLUMNS = ["task_id", "commit", "parent", "package", "test_files", "instruction_sha256"]
TEST_PATH = re.compile(r"(^|/)(tests?|__tests__|spec)/|(^|/)test_[^/]*$|_test\.[^/]*$|\.(test|spec)\.[^/]*$")
EXIT_STOPPED = 3  # stopped with outcome unresolved
DEFAULT_CONFIG_PATHS = [".agents", "AGENTS.md", "CLAUDE.md", ".claude/settings.json"]
PILOT_COUNT = 5
AA_RUNS, CANDIDATE_RUNS, CEILING_STEP = 180, 90, 100_000


class Stop(Exception):
    """A run stopped with outcome `unresolved`; `basis` says why."""

    def __init__(self, basis, **detail):
        super().__init__(basis)
        self.basis, self.detail = basis, detail


def read_bytes(path):
    with open(path, "rb") as f:
        return f.read()


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def utc_now():
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())


def verifier_sha256():
    """SHA-256 over the runner's own files (everything in scripts/improvement/, sorted)."""
    h = hashlib.sha256()
    for dirpath, dirs, files in os.walk(HERE):
        dirs[:] = sorted(d for d in dirs if d != "__pycache__")
        for name in sorted(files):
            if name.endswith(".pyc"):
                continue
            path = os.path.join(dirpath, name)
            h.update(os.path.relpath(path, HERE).encode() + b"\0")
            h.update(sha256_bytes(read_bytes(path)).encode() + b"\n")
    return h.hexdigest()


# ---- list files -------------------------------------------------------------------------------

def parse_list_file(text):
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        raise ValueError("list file has no frontmatter")
    end = lines.index("---", 1)
    rows, headers = [], None
    for line in lines[end + 1:]:
        if not line.strip().startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if headers is None:
            headers = cells
        elif not all(re.fullmatch(r":?-+:?", c) for c in cells):
            rows.append(dict(zip(headers, cells)))
    return rows


def write_list_file(path, kind, rows):
    with open(path, "w") as f:
        f.write(f"---\ntype: {kind}\n---\n")
        f.write("| " + " | ".join(TASK_COLUMNS) + " |\n|" + "---|" * len(TASK_COLUMNS) + "\n")
        for r in rows:
            f.write("| " + " | ".join(str(r[c]) for c in TASK_COLUMNS) + " |\n")


# ---- sea-forge contract access ----------------------------------------------------------------

class Contract:
    def __init__(self, cli, cid, scope):
        self.cli, self.id, self.scope = cli, cid, scope

    def _run(self, sub, *extra):
        return subprocess.run([*self.cli, "contract", sub, self.id, "--scope", self.scope, *extra],
                              capture_output=True, text=True)

    def show(self):
        p = self._run("show", "--json")
        if p.returncode != 0:
            raise Stop("contract_unreadable", detail=(p.stderr or p.stdout)[-300:])
        return json.loads(p.stdout)

    def verify(self, expected_sha=None):
        """Raise Stop on any difference. Returns the contract sha256."""
        p = self._run("verify")
        if p.returncode != 0:
            raise Stop("contract_digest_mismatch", detail=(p.stderr or p.stdout)[-300:])
        m = re.search(r"contract:([0-9a-f]{64})", p.stdout)
        sha = m.group(1) if m else None
        if expected_sha and sha != expected_sha:
            raise Stop("contract_digest_mismatch", expected=expected_sha, actual=sha)
        return sha


def rows_from_show(show, key):
    """Task or regression rows as `sea-forge contract show --json` reports them (`tasks`, `regression`)."""
    rows = show.get(key)
    if not isinstance(rows, list):
        raise Stop("contract_unreadable", detail=f"show --json has no {key} rows")
    return rows


# ---- evidence store ---------------------------------------------------------------------------

class Store:
    def __init__(self, evidence_dir):
        self.dir = evidence_dir
        os.makedirs(evidence_dir, exist_ok=True)
        self.obs_path = os.path.join(evidence_dir, "observations.jsonl")

    def observations(self):
        out = []
        if os.path.exists(self.obs_path):
            with open(self.obs_path) as f:
                lines = f.read().splitlines()
            for line in lines:
                try:
                    out.append(json.loads(line))
                except json.JSONDecodeError:
                    pass  # a torn final line from a crash; the run is redone
        return out

    def append(self, rec):
        with open(self.obs_path, "a+") as f:
            f.seek(0, os.SEEK_END)
            if f.tell():
                f.seek(f.tell() - 1)
                if f.read(1) != "\n":  # a torn final line from a crash: do not glue onto it
                    f.write("\n")
            f.write(json.dumps(rec, sort_keys=True) + "\n")
            f.flush()
            os.fsync(f.fileno())

    def read_json(self, name):
        p = os.path.join(self.dir, name)
        if not os.path.exists(p):
            return None
        with open(p) as f:
            return json.load(f)

    def write_json(self, name, obj):
        with open(os.path.join(self.dir, name), "w") as f:
            json.dump(obj, f, indent=2, sort_keys=True)
            f.write("\n")


def obs_key(contract_sha, arm, task, repeat):
    return f"{contract_sha}|{arm}|{task}|{repeat}"


# ---- git helpers ------------------------------------------------------------------------------

# Set inside a git hook: they would send every git command below to that repository instead of `-C`.
for _name in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY",
              "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_NAMESPACE", "GIT_PREFIX"):
    os.environ.pop(_name, None)


def stop_cleanly():
    """A runner told to stop unwinds, so its agent (in a session of its own) and workspace go with it."""
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(128 + signal.SIGTERM))


def git(repo, *args, check=True, env=None):
    p = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, env={**os.environ, **(env or {})})
    if check and p.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)}: {p.stderr.strip()}")
    return p


class Workspace:
    """A run's own repository: the files of one commit and nothing else. A git worktree would share the
    source's history, where an agent finds the finished commit of its task and can copy it (#166)."""

    def __init__(self, repo, scratch, commit, name):
        self.repo, self.scratch, self.commit = repo, scratch, commit
        self.name = re.sub(r"[^A-Za-z0-9._-]", "_", name) + "-"  # a label never picks another folder

    def __enter__(self):
        os.makedirs(self.scratch, exist_ok=True)
        self.path = tempfile.mkdtemp(prefix=self.name, dir=self.scratch)  # always new: nothing found is deleted
        try:
            extract(self.repo, self.commit, None, self.path)
            seal(self.path)
        except BaseException:
            self.__exit__()
            raise
        return self.path

    def __exit__(self, *exc):
        shutil.rmtree(self.path, ignore_errors=True)


PLAIN = ("-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false")  # no hooks, no signing


def extract(repo, commit, path, into):
    """Check out `path` (or everything) of `commit` into a folder, through an index of its own: the source
    repository's index, HEAD and files stay as they are."""
    with tempfile.TemporaryDirectory(prefix="index-") as tmp:
        git(repo, *PLAIN, f"--work-tree={into}", "checkout", "-q", commit, "--",
            f":(top,literal){path}" if path else ":/", env={"GIT_INDEX_FILE": os.path.join(tmp, "index")})


def seal(wt):
    """Make the files a repository with a single commit and a clean tree. The name and dates are fixed:
    equal content gives an equal commit."""
    shutil.rmtree(os.path.join(wt, ".git"), ignore_errors=True)
    git(wt, "init", "-q", "-b", "main")
    git(wt, "config", "user.name", "Task")
    git(wt, "config", "user.email", "task@localhost")
    git(wt, "add", "-A", "-f")
    when = "2026-01-01T00:00:00Z"
    git(wt, *PLAIN, "commit", "-q", "--allow-empty", "-m", "Starting point of the task",
        env={"GIT_AUTHOR_DATE": when, "GIT_COMMITTER_DATE": when})


# What the agent is asked. A bare commit message is not a request: agents answered it with a question,
# or said the work was done already, and stopped (143 of 219 runs of one experiment made no edit).
PROMPT = """Make the change described below in this repository so that the task's tests pass. The commit \
message describes the finished change, and the finished test files are already in the workspace; \
none of the implementation work is here yet: you write it.

- Read the code and the test files listed below, then implement the change to make them pass.
- Do not rely on editing or deleting the test files: they are restored to their original contents before grading.
- Run the tests you need. Finish the work in this one session: nobody can answer questions.
- Leave the result as changed files. Do not commit.
"""


def prompt_for(message, test_files=()):
    lines = [line for line in message.splitlines() if not re.match(r"(Co-Authored-By|Claude-Session):", line, re.I)]
    tests_block = ""
    if test_files:
        tests_block = "\nTest files (restored before grading):\n" + "".join(f"- {t}\n" for t in test_files)
    return PROMPT + tests_block + "\nCommit message:\n\n" + "\n".join(lines).strip() + "\n"


def apply_commit_files(repo, wt, commit, files):
    """Put the files as they are at `commit` into the worktree (deleted ones are removed).

    Every path component is validated against the worktree root so an agent replacing a test
    directory with a symlink cannot redirect writes or recursive deletes outside the worktree."""
    root = os.path.realpath(wt)
    for f in files:
        parts = pathlib.PurePosixPath(f).parts
        if not parts or pathlib.PurePosixPath(f).is_absolute() or ".." in parts:
            raise ValueError(f"unsafe test path: {f!r}")
        cur = root
        for part in parts[:-1]:
            cur = os.path.join(cur, part)
            if os.path.islink(cur):
                os.remove(cur)
            elif os.path.exists(cur) and not os.path.isdir(cur):
                os.remove(cur)
        target = os.path.join(root, *parts)
        real_parent = os.path.realpath(os.path.dirname(target))
        if real_parent != root and not real_parent.startswith(root + os.sep):
            raise ValueError(f"test path escapes worktree: {f!r}")
        show = subprocess.run(["git", "-C", repo, "show", f"{commit}:{f}"], capture_output=True)
        if os.path.islink(target):
            os.remove(target)
        elif os.path.isdir(target):
            shutil.rmtree(target)
        if show.returncode == 0:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            pathlib.Path(target).write_bytes(show.stdout)
        elif os.path.lexists(target):
            os.remove(target)


def run_tests_exit(test_cmd, package, cwd, timeout, test_files=()):
    """The oracle's exit code (None when it produced no verdict: timeout or could not start) and log."""
    cmd = shlex.split(test_cmd.replace("{package}", package))
    try:
        # The test files go to the command too: a task whose commit also touches non-test files
        # resolves {package} to the repository root, which would run the whole suite.
        p = subprocess.run(cmd, cwd=cwd, capture_output=True, timeout=timeout,
                           env={**os.environ, "IMPROVEMENT_TEST_FILES": ";".join(test_files)})
        return p.returncode, p.stdout + p.stderr
    except subprocess.TimeoutExpired as e:
        return None, (e.stdout or b"") + b"\ntimeout"
    except OSError as e:
        return None, f"oracle could not start: {e}".encode()


def run_tests(test_cmd, package, cwd, timeout, test_files=()):
    code, log = run_tests_exit(test_cmd, package, cwd, timeout, test_files)
    return code == 0, log


# ---- build-tasks ------------------------------------------------------------------------------

def cmd_build_tasks(a):
    repo = os.path.abspath(a.repo)
    os.makedirs(a.out, exist_ok=True)
    scratch = a.scratch or tempfile.mkdtemp(prefix="improvement-build-")
    commits = git(repo, "log", "--no-merges", f"--since={a.since}",
                  *([f"--until={a.until}"] if a.until else []), "--format=%H").stdout.split()
    rows, rejected = [], []
    for c in reversed(commits):
        parents = git(repo, "rev-parse", f"{c}^@").stdout.split()
        if len(parents) != 1:
            rejected.append((c, "no_single_parent"))
            continue
        parent = parents[0]
        names = git(repo, "diff", "--name-only", parent, c).stdout.split()
        tests = [n for n in names if TEST_PATH.search(n)]
        src = [n for n in names if not TEST_PATH.search(n)]
        if not tests or not src:
            rejected.append((c, "changes_only_tests" if not src else "no_test_changes"))
            continue
        package = os.path.commonpath([os.path.dirname(s) or "." for s in src]) or "."
        with Workspace(repo, scratch, parent, "at-parent") as wt:
            apply_commit_files(repo, wt, c, tests)
            ok_parent, _ = run_tests(a.test_cmd, package, wt, a.timeout, tests)
        if ok_parent:
            rejected.append((c, "tests_pass_at_parent"))
            continue
        with Workspace(repo, scratch, c, "at-commit") as wt:
            ok_commit, _ = run_tests(a.test_cmd, package, wt, a.timeout, tests)
        if not ok_commit:
            rejected.append((c, "tests_fail_at_commit"))
            continue
        msg = git(repo, "log", "-1", "--format=%B", c).stdout
        rows.append({"task_id": f"T{len(rows) + 1:03d}", "commit": c, "parent": parent,
                     "package": package, "test_files": ";".join(tests),
                     "instruction_sha256": sha256_bytes(msg.encode())})
    write_list_file(os.path.join(a.out, "tasks.md"), "godspeed-contract-tasks", rows)
    write_list_file(os.path.join(a.out, "regression.md"), "godspeed-contract-regression", [])
    with open(os.path.join(a.out, "rejected-commits.log"), "w") as f:
        for c, why in rejected:
            f.write(f"{c}\t{why}\n")
    print(f"tasks: {len(rows)}  rejected: {len(rejected)}  -> {a.out}")
    return 0


# ---- run --------------------------------------------------------------------------------------

def claim_params(show, rule_name):
    for c in show["contract"]["criteria"]:
        if c["rule"]["rule"] == rule_name:
            return c["rule"]
    return None


def arm_results(obs, contract_sha, arm):
    out = {}
    for o in obs:
        if o["contract_sha256"] == contract_sha and o["arm"] == arm:
            out.setdefault(o["task"], {})[o["repeat"]] = bool(o["pass"])
    return {t: [r[k] for k in sorted(r)] for t, r in out.items()}


def arm_share(results, repeats):
    """Share of each task's repeats that passed; a task short of its repeats has no share yet."""
    return {t: sum(rs) / repeats for t, rs in results.items() if len(rs) == repeats}


def paired_outcome(shares, ids, p, seed):
    """The paired rule over two arms. A listed task with missing runs leaves it unresolved: dropping
    the task would let an interrupted run decide."""
    res = rules.paired_noninferiority(*shares, p["margin"], p["level"], seed)
    missing = sorted(t for t in ids if any(t not in share for share in shares))
    if missing and res["outcome"] != rules.UNRESOLVED:
        res.update(outcome=rules.UNRESOLVED, basis="runs_missing", pending=missing)
    return res


def majority(repeats):
    return repeats // 2 + 1


def token_sum(obs):
    """(total, unknown_runs). The total is None when any run's usage is unknown: never a partial sum."""
    toks = [o.get("tokens") for o in obs]
    unknown = sum(1 for t in toks if t is None)
    return (None if unknown else sum(toks)), unknown


def total_tokens(obs, contract_sha):
    return token_sum([o for o in obs if o["contract_sha256"] == contract_sha])[0]


def arm_tokens(obs, contract_sha, arm):
    return token_sum([o for o in obs if o["contract_sha256"] == contract_sha and o["arm"] == arm])[0]


def check_config_path(wt, p):
    """Refuse a config path that is, or sits under, a symlink or leaves the worktree: a symlinked
    config path would let the removal or the copy reach outside the run's own worktree."""
    root = os.path.realpath(wt)
    cur = wt
    for part in pathlib.PurePosixPath(p).parts:
        cur = os.path.join(cur, part)
        if os.path.islink(cur):
            raise Stop("config_path_symlink", path=p, at=os.path.relpath(cur, wt))
    real = os.path.realpath(os.path.join(wt, p))
    if real != root and not real.startswith(root + os.sep):
        raise Stop("config_path_outside_worktree", path=p)


def run_agent(cmd, wt, env, instruction, timeout):
    """Run the agent in its own process group; a timeout ends the whole tree. True if it timed out."""
    return run_agent_exit(cmd, wt, env, instruction, timeout)[0]


def run_agent_exit(cmd, wt, env, instruction, timeout):
    """As `run_agent`, also returning the agent's exit code: (timed_out, returncode)."""
    proc = subprocess.Popen(cmd, cwd=wt, env=env, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL, start_new_session=True)
    timed_out = False
    try:
        proc.communicate(instruction.encode(), timeout=timeout)
    except subprocess.TimeoutExpired:
        timed_out = True
        try:
            os.killpg(proc.pid, signal.SIGTERM)
            proc.wait(timeout=3)
        except (subprocess.TimeoutExpired, ProcessLookupError):
            pass  # still running after SIGTERM, or the group already exited; the SIGKILL in finally ends it
    finally:
        try:
            os.killpg(proc.pid, signal.SIGKILL)  # whatever the agent left running in its group
        except ProcessLookupError:
            pass  # the group has already exited; nothing is left to kill
        proc.wait()
    return timed_out, proc.returncode


def one_run(a, repo, scratch, task, arm, commit, repeat, instruction, record=None):
    """Fresh workspace at the task's parent with the arm's configuration; agent; then the oracle.

    `record`, when given, is called with the oracle's exit code, log and the workspace head so the
    caller can store them (the converged-path bridge does); the legacy runner passes nothing."""
    tests = [t for t in task["test_files"].split(";") if t]
    with Workspace(repo, scratch, task["parent"], f"{arm}-{task['task_id']}-{repeat}") as wt:
        for p in a.config_paths:
            check_config_path(wt, p)
        for p in a.config_paths:  # the parent's copy, file or directory, must not reach the arm
            target = os.path.join(wt, p)
            if os.path.islink(target) or os.path.isfile(target):
                os.remove(target)
            else:
                shutil.rmtree(target, ignore_errors=True)
            if git(repo, "cat-file", "-e", f"{commit}:{p}", check=False).returncode == 0:
                extract(repo, commit, p, wt)
        apply_commit_files(repo, wt, task["commit"], tests)
        seal(wt)  # the arm's configuration and finished test files are part of the starting point
        instruction = prompt_for(instruction, tests)
        usage = os.path.join(scratch, f"usage-{arm}-{task['task_id']}-{repeat}.json")
        if os.path.lexists(usage):
            os.remove(usage)  # an earlier attempt's usage must never be read as this one's
        ifile = os.path.join(scratch, f"instruction-{arm}-{task['task_id']}-{repeat}.txt")
        pathlib.Path(ifile).write_text(instruction)
        env = {**os.environ, "IMPROVEMENT_INSTRUCTION_FILE": ifile, "IMPROVEMENT_USAGE_FILE": usage,
               "IMPROVEMENT_MODEL": a.model, "IMPROVEMENT_WORKTREE": wt}
        cmd = shlex.split(a.agent_cmd.replace("{model}", a.model))
        status, t0 = "ok", time.monotonic()
        timed_out, agent_exit = run_agent_exit(cmd, wt, env, instruction, a.max_seconds)
        if timed_out:
            status = "time_ceiling"
        elif record is not None and agent_exit != 0:
            # The agent process failed (a rate limit, a CLI error): infrastructure, not a task result.
            # Only the converged-path bridge (record given) reads this; the legacy runner is unchanged.
            status = "agent_failed"
        seconds = time.monotonic() - t0
        tokens = None  # unknown is not zero: a missing or unparsable usage file fails closed
        if os.path.exists(usage):
            try:
                tokens = int(json.loads(pathlib.Path(usage).read_text())["tokens"])
            except (ValueError, TypeError, KeyError, json.JSONDecodeError):
                tokens = None
        if status == "ok" and tokens is None:
            status = "usage_unknown"
        if status == "ok" and tokens > a.max_tokens:
            status = "token_ceiling"
        passed, digest = False, None
        if status == "ok":
            apply_commit_files(repo, wt, task["commit"], tests)
            code, log = run_tests_exit(a.test_cmd, task["package"], wt, a.max_seconds, tests)
            passed = code == 0
            digest = sha256_bytes(log)
            if record is not None:
                head = git(wt, "rev-parse", "HEAD", check=False).stdout.strip()
                digest = record(code, log, head)
        # The CLI cannot stop a run at the cap, so a run may spend past it; record by how much.
        overshoot = max(0, tokens - a.max_tokens) if tokens is not None else None
        return {"pass": passed, "tokens": tokens, "overshoot_tokens": overshoot, "seconds": round(seconds, 3),
                "oracle_log_sha256": digest, "status": status}


def overshoot_by_arm(obs):
    """Tokens each arm spent past the per-run cap, summed over its runs (unknown runs add nothing)."""
    out = {}
    for o in obs:
        out[o["arm"]] = out.get(o["arm"], 0) + (o.get("overshoot_tokens") or 0)
    return out


def stop_run(store, contract_sha, stop, obs):
    mine = [o for o in obs if o["contract_sha256"] == contract_sha]
    tokens, unknown = token_sum(mine)
    rec = {"outcome": rules.UNRESOLVED, "basis": stop.basis, "detail": stop.detail,
           "tokens_total": tokens, "unknown_usage_runs": unknown,
           "overshoot_tokens_by_arm": overshoot_by_arm(mine),
           "seconds_total": round(sum(o.get("seconds", 0) for o in obs
                                      if o["contract_sha256"] == contract_sha), 3),
           "recorded_at": utc_now()}
    store.write_json("outcome.json", rec)
    print(f"stopped: outcome=unresolved basis={stop.basis}", file=sys.stderr)
    return EXIT_STOPPED


def cmd_run(a):
    repo = os.path.abspath(a.repo)
    contract = Contract(a.cli, a.contract, a.scope)
    evidence = a.evidence_dir or os.path.join(repo, ".agents/evidence/improvement", a.contract)
    store = Store(evidence)
    prior = store.read_json("outcome.json")
    if prior:
        print(f"refusing to continue: run already stopped ({prior['basis']})", file=sys.stderr)
        return EXIT_STOPPED
    arms = [tuple(x.split("=", 1)) for x in a.arm]
    contract_sha = "unknown"
    try:
        show = contract.show()
        contract_sha = show["sha256"]
        if contract.verify() != contract_sha:
            raise Stop("contract_digest_mismatch")
        tasks = rows_from_show(show, "tasks")
    except Stop as s:
        return stop_run(store, contract_sha, s, store.observations())
    config = {"model": a.model, "agent_cmd": a.agent_cmd, "test_cmd": a.test_cmd,
              "repeats": a.repeats, "tests_visible": True, "arms": dict(arms), "contract_sha256": contract_sha,
              "max_tokens": a.max_tokens, "max_seconds": a.max_seconds}
    pinned = store.read_json("run-config.json")
    if pinned and {k: pinned.get(k) for k in ("model", "agent_cmd", "test_cmd", "repeats", "tests_visible")} != \
            {k: config[k] for k in ("model", "agent_cmd", "test_cmd", "repeats", "tests_visible")}:
        print("refusing: model, agent command, test command, repeats and test visibility are pinned for the run",
              file=sys.stderr)
        return 2
    # An arm that has started keeps its saved commit and ceiling; only an unstarted arm may change them.
    obs = store.observations()
    started = {o["arm"] for o in obs if o["contract_sha256"] == contract_sha}
    saved_arms = dict((pinned or {}).get("arms", {}))
    saved_caps = dict((pinned or {}).get("arm_max_tokens") or {}) if isinstance((pinned or {}).get("arm_max_tokens"), dict) else {}
    saved_lims = dict((pinned or {}).get("arm_run_limits") or {})
    lims = {"max_tokens": a.max_tokens, "max_seconds": a.max_seconds}
    try:
        for arm, commit in arms:
            if arm not in started:
                continue
            if saved_arms.get(arm, commit) != commit:
                raise Stop("arm_commit_changed", arm=arm, saved=saved_arms[arm], given=commit)
            if saved_lims.get(arm, lims) != lims:
                raise Stop("arm_run_limits_changed", arm=arm, saved=saved_lims[arm], given=lims)
            if saved_caps.get(arm, 0) != a.arm_max_tokens:
                raise Stop("arm_ceiling_changed", arm=arm, saved=saved_caps.get(arm, 0), given=a.arm_max_tokens)
    except Stop as s:
        return stop_run(store, contract_sha, s, obs)
    for arm, commit in arms:
        if arm not in started:
            saved_arms[arm], saved_caps[arm], saved_lims[arm] = commit, a.arm_max_tokens, lims
    store.write_json("run-config.json", {**(pinned or {}), **config, "arms": saved_arms, "arm_max_tokens": saved_caps,
                                                                                  "arm_run_limits": saved_lims})
    margin = (claim_params(show, "paired_noninferiority") or {"margin": 0.05, "level": 0.90})
    scratch = a.scratch or tempfile.mkdtemp(prefix="improvement-run-")
    done = {o["key"] for o in obs}
    try:
        for arm, commit in arms:
            if a.aa and arm == a.candidate:
                gate_aa(a, store, contract_sha, margin, obs, {t["task_id"] for t in tasks})
            for task in tasks:
                msg = git(repo, "log", "-1", "--format=%B", task["commit"]).stdout
                if sha256_bytes(msg.encode()) != task["instruction_sha256"]:
                    raise Stop("instruction_digest_mismatch", task=task["task_id"])
                for repeat in range(1, a.repeats + 1):
                    key = obs_key(contract_sha, arm, task["task_id"], repeat)
                    if key in done:
                        continue
                    if total_tokens(obs, contract_sha) is None:  # unknown spend: no ceiling can be checked
                        raise Stop("usage_unknown", task=task["task_id"], arm=arm)
                    if a.experiment_max_tokens and total_tokens(obs, contract_sha) >= a.experiment_max_tokens:
                        raise Stop("experiment_token_ceiling")
                    # Checked before each run only: the CLI cannot enforce --max-tokens mid-run, so a run may
                    # overshoot it. An arm can therefore pass its ceiling by at most that one run's overshoot
                    # (the run is recorded token_ceiling and the experiment stops); it is in overshoot_tokens.
                    if a.arm_max_tokens and arm_tokens(obs, contract_sha, arm) + a.max_tokens > a.arm_max_tokens:
                        raise Stop("arm_token_ceiling", arm=arm, ceiling=a.arm_max_tokens)
                    contract.verify(contract_sha)  # a contract changed mid-run stops the runner
                    rec = one_run(a, repo, scratch, task, arm, commit, repeat, msg)
                    rec.update(key=key, contract_sha256=contract_sha, arm=arm, arm_commit=commit,
                               task=task["task_id"], repeat=repeat, recorded_at=utc_now())
                    store.append(rec)
                    obs.append(rec)
                    done.add(key)
                    if rec["status"] != "ok":
                        raise Stop(rec["status"], task=task["task_id"], arm=arm, repeat=repeat)
                    if a.experiment_max_tokens and total_tokens(obs, contract_sha) > a.experiment_max_tokens:
                        raise Stop("experiment_token_ceiling")
    except Stop as s:
        return stop_run(store, contract_sha, s, obs)
    print(f"run complete: {len(obs)} observations")
    return 0


# ---- pilot ------------------------------------------------------------------------------------

def round_up_ceiling(n):
    return -(-n // CEILING_STEP) * CEILING_STEP


def cmd_pilot(a):
    """Baseline arm once per task, before the freeze. Evidence is `pilot-<date>/pilot.json`, a path and a
    shape that no contract phase reads, so it can never be mistaken for an arm result."""
    repo = os.path.abspath(a.repo)
    with open(a.tasks) as f:
        tasks = parse_list_file(f.read())
    with open(a.exclude_tasks) as f:
        excluded = {r["commit"] for r in parse_list_file(f.read())}
    picked = [t for t in tasks if t["commit"] not in excluded][:a.count]
    evidence = a.evidence_dir or os.path.join(repo, ".agents/evidence/improvement",
                                              "pilot-" + time.strftime("%Y-%m-%d", time.gmtime()))
    os.makedirs(evidence, exist_ok=True)
    base_commit = git(repo, "rev-parse", a.baseline_commit).stdout.strip()
    scratch = a.scratch or tempfile.mkdtemp(prefix="improvement-pilot-")
    runs = []
    for task in picked:
        msg = git(repo, "log", "-1", "--format=%B", task["commit"]).stdout
        try:
            rec = one_run(a, repo, scratch, task, "pilot", base_commit, 1, msg)
        except Stop as s:
            print(f"pilot: refused: {s.basis} {s.detail}", file=sys.stderr)
            return 2
        capped = rec["status"] in ("token_ceiling", "time_ceiling")
        counted = a.max_tokens if capped else rec["tokens"]
        runs.append({"task_id": task["task_id"], "commit": task["commit"], "status": rec["status"],
                     "tokens": rec["tokens"], "counted_tokens": counted, "seconds": rec["seconds"]})
    unknown = [r["task_id"] for r in runs if r["counted_tokens"] is None]
    top = max((r["counted_tokens"] for r in runs if r["counted_tokens"] is not None), default=None)
    ceilings = None
    if runs and not unknown:
        ceilings = {"aa": round_up_ceiling(AA_RUNS * top), "candidate": round_up_ceiling(CANDIDATE_RUNS * top)}
    body = {"kind": "pilot", "not_an_arm_result": True, "recorded_at": utc_now(), "model": a.model,
            "baseline_commit": base_commit, "max_tokens_per_run": a.max_tokens,
            "max_seconds_per_run": a.max_seconds, "runs": runs, "max_run_tokens": top,
            "ceilings": ceilings, "ceiling_rule": {"aa_runs": AA_RUNS, "candidate_runs": CANDIDATE_RUNS,
                                                   "round_up_to": CEILING_STEP},
            "usage_unknown_tasks": unknown}
    with open(os.path.join(evidence, "pilot.json"), "w") as f:
        json.dump(body, f, indent=2, sort_keys=True)
        f.write("\n")
    print(json.dumps(body, indent=2, sort_keys=True))
    if not runs:
        print("pilot: no tasks outside the excluded set", file=sys.stderr)
        return 2
    if unknown:
        print(f"pilot: usage_unknown for {unknown}; ceilings refused", file=sys.stderr)
        return 2
    return 0


def gate_aa(a, store, contract_sha, margin, obs, ids):
    """A/A noise gate: if the two baseline arms differ beyond the margin, do not run the candidate."""
    first, second = a.aa.split(",")
    r = paired_outcome([arm_share(arm_results(obs, contract_sha, arm), a.repeats) for arm in (first, second)],
                       ids, margin, a.seed)
    if r["outcome"] != rules.SUPPORTED:
        raise Stop("aa_noise_too_large", aa=r)


# ---- regression draft -------------------------------------------------------------------------

def cmd_regression_draft(a):
    store = Store(a.evidence_dir)
    try:
        tasks = rows_from_show(Contract(a.cli, a.contract, a.scope).show(), "tasks")
    except Stop as s:
        print(f"refusing: {s.basis}", file=sys.stderr)
        return EXIT_STOPPED
    runs = arm_results(store.observations(), a.contract_sha256, a.arm)
    mj = majority(a.repeats)
    rows = [t for t in tasks if t["task_id"] in runs and rules.arm_task_pass(runs[t["task_id"]], mj)]
    write_list_file(os.path.join(a.out, "regression.md"), "godspeed-contract-regression", rows)
    print(f"regression tasks: {len(rows)} of {len(tasks)}")
    return 0


# ---- score ------------------------------------------------------------------------------------

def score_claims(a, show, contract_sha, store):
    tasks = rows_from_show(show, "tasks")
    reg_rows = rows_from_show(show, "regression")
    obs = store.observations()
    stop = store.read_json("outcome.json")
    inputs = json.loads(pathlib.Path(a.claim_inputs).read_text()) if a.claim_inputs else {}
    static = json.loads(pathlib.Path(a.static_estimates).read_text()) if a.static_estimates else {}
    base = arm_results(obs, contract_sha, a.baseline)
    cand = arm_results(obs, contract_sha, a.candidate)
    ids = {t["task_id"] for t in tasks}
    base_share = arm_share({t: r for t, r in base.items() if t in ids}, a.repeats)
    cand_share = arm_share({t: r for t, r in cand.items() if t in ids}, a.repeats)
    out, mcnemar = {}, None
    for claim in show["contract"]["criteria"]:
        p, cid = claim["rule"], claim["claim_id"]
        if p["rule"] == "paired_noninferiority":
            res = paired_outcome([base_share, cand_share], ids, p, a.seed)
            common = sorted(set(base_share) & set(cand_share))
            mcnemar = rules.exact_mcnemar(sum(1 for t in common if base_share[t] > cand_share[t]),
                                          sum(1 for t in common if cand_share[t] > base_share[t]))
            res["mcnemar_reported_only"] = mcnemar
        elif p["rule"] == "regression_majority":
            reg_ids = {r["task_id"] for r in reg_rows}
            res = rules.regression_majority({t: r for t, r in cand.items() if t in reg_ids}, p["min"], a.repeats)
            missing = sorted(reg_ids - set(cand))
            if missing and res["outcome"] == rules.SUPPORTED:
                res.update(outcome=rules.UNRESOLVED, basis="runs_missing", pending=missing)
        elif p["rule"] == "static_ratio":
            res = rules.static_ratio(static.get("before"), static.get("after"), p["max"])
        elif p["rule"] == "reference_match":
            i = inputs.get(cid, {})
            doc = pathlib.Path(i["document_path"]).read_bytes() if i.get("document_path") else None
            res = rules.reference_match(i.get("quote"), doc, p["source"])
        elif p["rule"] == "fields_present":
            res = rules.fields_present(inputs.get(cid, {}).get("document"), p["fields"])
        else:
            res = rules.human_judgment(inputs.get(cid, {}).get("attestation"))
        if stop and p["rule"] in ("paired_noninferiority", "regression_majority"):
            res = {**res, "outcome": rules.UNRESOLVED, "basis": stop["basis"]}
        out[cid] = {"mandatory": claim["mandatory"], **res}
    return out


def cmd_score(a):
    contract = Contract(a.cli, a.contract, a.scope)
    store = Store(a.evidence_dir or os.path.join(a.repo, ".agents/evidence/improvement", a.contract))
    try:
        show = contract.show()
        contract.verify(show["sha256"])
    except Stop as s:
        return stop_run(store, "unknown", s, store.observations())
    # The collection's own repeat count decides what is complete, not this command's default.
    a.repeats = (store.read_json("run-config.json") or {}).get("repeats", a.repeats)
    claims = score_claims(a, show, show["sha256"], store)
    store.write_json("scores.json", {"contract_sha256": show["sha256"], "verifier_sha256": verifier_sha256(), "seed": a.seed,
                                     "baseline": a.baseline, "candidate": a.candidate, "claims": claims})
    for cid, r in sorted(claims.items()):
        print(f"{cid}: {r['outcome']}")
    return 0


# ---- report -----------------------------------------------------------------------------------

def cmd_report(a):
    contract = Contract(a.cli, a.contract, a.scope)
    store = Store(a.evidence_dir or os.path.join(a.repo, ".agents/evidence/improvement", a.contract))
    try:
        show = contract.show()
        contract.verify(show["sha256"])
    except Stop as s:
        return stop_run(store, "unknown", s, store.observations())
    scores = store.read_json("scores.json")
    if not scores or (scores["contract_sha256"], scores.get("verifier_sha256")) != (show["sha256"], verifier_sha256()):
        print("run `score` first (scores.json missing, for another contract, or from another runner)", file=sys.stderr)
        return 2
    obs = [o for o in store.observations() if o["contract_sha256"] == show["sha256"]]
    config = store.read_json("run-config.json") or {}
    per_run = {}
    for o in obs:
        per_run.setdefault(o["arm"], {}).setdefault(o["task"], {})[str(o["repeat"])] = {
            k: o.get(k) for k in ("pass", "tokens", "seconds", "oracle_log_sha256", "status")}
    report = {
        "contract_sha256": show["sha256"], "contract_ref": show["contract_ref"],
        "contract_id": a.contract, "arms": config.get("arms", {}), "model": config.get("model"),
        "baseline": scores.get("baseline"), "candidate": scores.get("candidate"),
        "repository": os.path.basename(os.path.realpath(a.repo)),
        "agent_cmd": config.get("agent_cmd"), "repeats": config.get("repeats"),
        "results": per_run, "rule_outputs": scores["claims"],
        "outcome_stop": store.read_json("outcome.json"),
        "totals": {"tokens": token_sum(obs)[0], "unknown_usage_runs": token_sum(obs)[1],
                   "overshoot_tokens_by_arm": overshoot_by_arm(obs),
                   "seconds": round(sum(o.get("seconds", 0) for o in obs), 3)},
        "runner_version": VERSION, "verifier_sha256": verifier_sha256(),
    }
    store.write_json("report.json", report)
    print(f"report.json digest {sha256_bytes(pathlib.Path(os.path.join(store.dir, 'report.json')).read_bytes())}")
    return 0


# ---- submit -----------------------------------------------------------------------------------

def cmd_submit(a):
    """Hand `report.json` to `sea-forge improve settle`. SEA-Forge, not the runner, decides: it checks
    the report's runner digest against the one recorded at `improve open`, submits one evidence item per
    claim and settles. Exit status and output are the CLI's."""
    store_dir = a.evidence_dir or os.path.join(a.repo, ".agents/evidence/improvement", a.contract)
    report = a.report or os.path.join(store_dir, "report.json")
    if not os.path.exists(report):
        print("run `report` first (report.json missing)", file=sys.stderr)
        return 2
    cmd = [*a.cli, "improve", "--root", a.root, "--world", a.world]
    if a.policy:
        cmd += ["--policy", a.policy]
    cmd += ["settle", "--operation", a.operation, "--report", report, "--evaluator", a.evaluator,
            "--cause-hypothesis", a.cause_hypothesis, "--generation", a.generation,
            "--owner-minutes", str(a.owner_minutes)]
    if a.problem_key:
        cmd += ["--problem-key", a.problem_key]
    if a.candidate_digest:
        cmd += ["--candidate-digest", a.candidate_digest]
    p = subprocess.run(cmd, capture_output=True, text=True)
    sys.stdout.write(p.stdout)
    sys.stderr.write(p.stderr)
    return p.returncode


# ---- CLI --------------------------------------------------------------------------------------

def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--sea-forge", default=os.environ.get("SEA_FORGE_BIN", "sea-forge"),
                    help="sea-forge command (default: $SEA_FORGE_BIN or sea-forge on PATH)")
    sub = ap.add_subparsers(dest="phase", required=True)

    def common(p, contract=True):
        p.add_argument("--repo", default=".")
        p.add_argument("--evidence-dir")
        p.add_argument("--scratch")
        if contract:
            p.add_argument("--contract", required=True)
            p.add_argument("--scope", default="owner")
            p.add_argument("--seed", type=int, default=158)
            p.add_argument("--repeats", type=int, default=3)

    b = sub.add_parser("build-tasks")
    common(b, contract=False)
    b.add_argument("--since", required=True)
    b.add_argument("--test-cmd", required=True, help="test command; {package} is replaced")
    b.add_argument("--out", required=True)
    b.add_argument("--timeout", type=int, default=MAX_SECONDS)
    b.add_argument("--until", default=None, help="only commits before this date (git log --until)")

    r = sub.add_parser("run")
    common(r)
    r.add_argument("--arm", action="append", required=True, metavar="NAME=COMMIT")
    r.add_argument("--agent-cmd", required=True)
    r.add_argument("--model", required=True)
    r.add_argument("--test-cmd", required=True)
    r.add_argument("--max-tokens", type=int, default=MAX_TOKENS)
    r.add_argument("--max-seconds", type=int, default=MAX_SECONDS)
    r.add_argument("--experiment-max-tokens", type=int, default=0)
    r.add_argument("--arm-max-tokens", type=int, default=0,
                   help="per-arm token ceiling; 0 is off. Checked before each run against the per-run cap")
    r.add_argument("--aa", help="two baseline arm names, A,B: gate the candidate on their noise")
    r.add_argument("--candidate", help="arm name gated by --aa")
    r.add_argument("--config-paths", nargs="*", default=DEFAULT_CONFIG_PATHS)

    pl = sub.add_parser("pilot", help="baseline arm once per task, no contract; sets the token ceilings (#166)")
    common(pl, contract=False)
    pl.add_argument("--tasks", required=True, help="tasks file from build-tasks")
    pl.add_argument("--exclude-tasks", required=True, help="the contract's tasks.md; matched by commit SHA")
    pl.add_argument("--count", type=int, default=PILOT_COUNT)
    pl.add_argument("--baseline-commit", default="HEAD", help="commit the agent configuration comes from")
    pl.add_argument("--agent-cmd", required=True)
    pl.add_argument("--model", required=True)
    pl.add_argument("--test-cmd", required=True)
    pl.add_argument("--max-tokens", type=int, default=MAX_TOKENS)
    pl.add_argument("--max-seconds", type=int, default=MAX_SECONDS)
    pl.add_argument("--config-paths", nargs="*", default=DEFAULT_CONFIG_PATHS)

    d = sub.add_parser("regression-draft")
    common(d)
    d.add_argument("--arm", required=True)
    d.add_argument("--contract-sha256", required=True)
    d.add_argument("--out", required=True)

    for name in ("score", "report"):
        s = sub.add_parser(name)
        common(s)
        s.add_argument("--baseline", required=name == "score")
        s.add_argument("--candidate", required=name == "score")
        s.add_argument("--static-estimates")
        s.add_argument("--claim-inputs")

    u = sub.add_parser("submit")
    common(u)
    u.add_argument("--report", help="default: <evidence dir>/report.json")
    u.add_argument("--operation", required=True, help="operation id printed by `sea-forge improve open`")
    u.add_argument("--evaluator", required=True, help="must differ from the proposer named at open")
    u.add_argument("--root", default=".sea-forge", help="Cell root")
    u.add_argument("--policy")
    u.add_argument("--world", required=True, help="<name>=<path to a .sea file>")
    u.add_argument("--problem-key")
    u.add_argument("--cause-hypothesis", default="not stated")
    u.add_argument("--generation", default="1")
    u.add_argument("--owner-minutes", type=float, default=0.0)
    u.add_argument("--candidate-digest")

    a = ap.parse_args(argv)
    a.cli = shlex.split(a.sea_forge)
    handler = {"build-tasks": cmd_build_tasks, "run": cmd_run, "pilot": cmd_pilot, "regression-draft": cmd_regression_draft,
               "score": cmd_score, "report": cmd_report,
               "submit": cmd_submit}[a.phase]
    return handler(a)


if __name__ == "__main__":
    stop_cleanly()
    sys.exit(main())
