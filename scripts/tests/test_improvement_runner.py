"""Runner tests: a stub `sea-forge`, a stub agent, a throwaway git repo. No cargo, no model calls.
Run: python3 -m unittest scripts/tests/test_improvement_runner.py"""
import hashlib
import io
import json
import pathlib
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import unittest
import unittest.mock
from contextlib import redirect_stderr, redirect_stdout

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "improvement"))
import paired_runner as pr  # noqa: E402
import rules  # noqa: E402

STUB_FORGE = '''#!/usr/bin/env python3
import os, sys
d = os.environ["STUB_DIR"]
sub = sys.argv[2]
if sub == "show":
    sys.stdout.write(open(os.path.join(d, "contract.json")).read())
elif sub == "verify":
    if os.path.exists(os.path.join(d, "tamper")):
        sys.stderr.write("contract_digest_mismatch: changed\\n"); sys.exit(1)
    sha = __import__("json").load(open(os.path.join(d, "contract.json")))["sha256"]
    print("contract:%s: verified" % sha)
'''

STUB_AGENT = '''#!/usr/bin/env python3
import json, os, sys, time
text = open(os.environ["IMPROVEMENT_INSTRUCTION_FILE"]).read()
if "FIXX" in text:
    open("x.py", "w").write("def f():\\n    return 2\\n")
if "FIXY" in text:
    open("y.py", "w").write("def g():\\n    return 3\\n")
time.sleep(float(os.environ.get("STUB_SLEEP", "0")))
json.dump({"tokens": int(os.environ.get("STUB_TOKENS", "100"))}, open(os.environ["IMPROVEMENT_USAGE_FILE"], "w"))
if os.environ.get("STUB_TAMPER_AFTER_FIRST"):
    open(os.path.join(os.environ["STUB_DIR"], "tamper"), "w").close()
'''

TEST_CMD = "python3 -m unittest discover -s . -p test_*.py"


def sh(cwd, *cmd):
    env = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
           "GIT_COMMITTER_EMAIL": "t@t"}
    return subprocess.run(cmd, cwd=cwd, env=env, check=True, capture_output=True, text=True).stdout.strip()


def put(root, name, text):
    with open(os.path.join(root, name), "w") as f:
        f.write(text)


def criteria(rule):
    return [{"claim_id": "C1", "statement": "s", "mandatory": True, "ground": "empirical",
             "rule": rule, "evidence": "runner report"}]


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = self.tmp.name
        self.d = os.path.join(t, "stub")
        os.makedirs(self.d)
        for name, body in (("sea-forge", STUB_FORGE), ("agent", STUB_AGENT)):
            p = os.path.join(t, name)
            put(t, name, body)
            os.chmod(p, os.stat(p).st_mode | stat.S_IEXEC)
        self.forge, self.agent = os.path.join(t, "sea-forge"), os.path.join(t, "agent")
        os.environ["STUB_DIR"] = self.d
        for k in ("STUB_TOKENS", "STUB_SLEEP", "STUB_TAMPER_AFTER_FIRST"):
            os.environ.pop(k, None)
        self.addCleanup(self.tmp.cleanup)

    def invoke(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = pr.main(["--sea-forge", self.forge, *args])
        return code, out.getvalue(), err.getvalue()

    def write_contract(self, rule, tasks_dir, files=("tasks.md",)):
        sha = hashlib.sha256(b"manifest" + json.dumps(rule).encode()).hexdigest()
        listing = [{"path": f, "sha256": hashlib.sha256(pr.read_bytes(os.path.join(tasks_dir, f))).hexdigest()}
                   for f in files]
        rows = {k: pr.parse_list_file(pr.read_bytes(os.path.join(tasks_dir, f)).decode())
                for k, f in (("tasks", "tasks.md"), ("regression", "regression.md")) if f in files}
        put(self.d, "contract.json", json.dumps({
            "contract_ref": f"contract:{sha}", "sha256": sha, "files": listing,
            "tasks": rows.get("tasks", []), "regression": rows.get("regression", []),
            "contract": {"id": "c-1", "scope": "owner", "criteria": criteria(rule), "task_rows": 2,
                         "regression_rows": 0, "files": list(files)}}))
        return sha


class GitTasks(Base):
    def make_repo(self):
        r = os.path.join(self.tmp.name, "repo")
        os.makedirs(r)
        sh(r, "git", "init", "-q", "-b", "main")
        put(r, "x.py", "def f():\n    return 1\n")
        put(r, "y.py", "def g():\n    return 0\n")
        sh(r, "git", "add", "."); sh(r, "git", "commit", "-qm", "base")
        put(r, "x.py", "def f():\n    return 2\n")
        put(r, "test_x.py", "import unittest, x\nclass T(unittest.TestCase):\n    def test(self):\n        self.assertEqual(x.f(), 2)\n")
        sh(r, "git", "add", "."); sh(r, "git", "commit", "-qm", "FIXX: make f return 2")
        put(r, "README.md", "docs\n")
        sh(r, "git", "add", "."); sh(r, "git", "commit", "-qm", "docs only")
        put(r, "y.py", "def g():\n    return 3\n")
        put(r, "test_y.py", "import unittest, y\nclass T(unittest.TestCase):\n    def test(self):\n        self.assertEqual(y.g(), 3)\n")
        sh(r, "git", "add", "."); sh(r, "git", "commit", "-qm", "FIXY: g returns 3")
        put(r, "z.py", "x = 1\n")
        put(r, "test_z.py", "import unittest\nclass T(unittest.TestCase):\n    def test(self):\n        pass\n")
        sh(r, "git", "add", "."); sh(r, "git", "commit", "-qm", "test already passes")
        return r

    def build(self):
        self.repo = self.make_repo()
        self.draft = os.path.join(self.tmp.name, "draft")
        code, _, _ = self.invoke("build-tasks", "--repo", self.repo, "--since", "2000-01-01",
                                 "--test-cmd", TEST_CMD, "--out", self.draft,
                                 "--scratch", os.path.join(self.tmp.name, "scratch-b"))
        self.assertEqual(code, 0)
        return pr.parse_list_file(pathlib.Path(os.path.join(self.draft, "tasks.md")).read_text())

    def test_build_tasks_filters_and_logs_rejections(self):
        rows = self.build()
        self.assertEqual([r["task_id"] for r in rows], ["T001", "T002"])
        self.assertEqual(rows[0]["test_files"], "test_x.py")
        rejected = dict(l.split("\t")[::-1] for l in pathlib.Path(os.path.join(self.draft, "rejected-commits.log")).read_text().splitlines())
        self.assertEqual(sorted(rejected), ["no_single_parent", "no_test_changes", "tests_pass_at_parent"])

    def start(self, *extra, tokens=None, **env):
        rows = self.build()
        base = sh(self.repo, "git", "rev-parse", "HEAD~3")  # any commit works as the arm config source
        self.sha = self.write_contract({"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}, self.draft)
        self.evid = os.path.join(self.tmp.name, "evidence")
        os.environ.update({k: str(v) for k, v in env.items()})
        args = ["run", "--repo", self.repo, "--contract", "c-1", "--arm", f"base={base}", "--agent-cmd", self.agent, "--model", "stub-model",
                "--test-cmd", TEST_CMD, "--repeats", "2", "--evidence-dir", self.evid,
                "--scratch", os.path.join(self.tmp.name, "scratch-r"), *extra]
        os.makedirs(os.path.join(self.tmp.name, "scratch-r"), exist_ok=True)
        return self.invoke(*args), args

    def lines(self):
        return pathlib.Path(os.path.join(self.evid, "observations.jsonl")).read_text().splitlines()

    def test_run_records_and_stopped_run_resumes_without_repeats(self):
        (code, _, _), args = self.start()
        self.assertEqual(code, 0)
        first = self.lines()
        self.assertEqual(len(first), 4)
        self.assertTrue(all(json.loads(l)["pass"] for l in first))
        # Simulate a stop after two finished lines (plus a torn partial line), then resume.
        p = os.path.join(self.evid, "observations.jsonl")
        pathlib.Path(p).write_text("\n".join(first[:2]) + '\n{"key": "torn')
        code, _, _ = self.invoke(*args)
        self.assertEqual(code, 0)
        after = self.lines()
        self.assertEqual(after[:2], first[:2])
        self.assertEqual(len(after), 5)  # two kept, the torn fragment on its own line, two new lines
        done = {json.loads(l)["key"] for l in after if l.endswith("}")}
        self.assertEqual(len(done), 4)
        # Rerunning a finished run appends nothing.
        self.invoke(*args)
        self.assertEqual(len(self.lines()), 5)

    def test_token_ceiling_stops_unresolved_and_records_cost(self):
        (code, _, err), _ = self.start(STUB_TOKENS=200_000)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual((out["outcome"], out["basis"]), ("unresolved", "token_ceiling"))
        self.assertEqual(out["tokens_total"], 200_000)
        self.assertEqual(len(self.lines()), 1)
        self.assertEqual(json.loads(self.lines()[0])["status"], "token_ceiling")

    def test_time_ceiling_stops_unresolved(self):
        (code, _, _), _ = self.start("--max-seconds", "1", STUB_SLEEP=5)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["basis"], "time_ceiling")
        self.assertGreater(out["seconds_total"], 0)

    def test_experiment_ceiling(self):
        (code, _, _), _ = self.start("--experiment-max-tokens", "150", STUB_TOKENS=100)
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())["basis"], "experiment_token_ceiling")

    def test_contract_changed_mid_run_stops_runner(self):
        (code, _, _), _ = self.start(STUB_TAMPER_AFTER_FIRST=1)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual((out["outcome"], out["basis"]), ("unresolved", "contract_digest_mismatch"))
        self.assertEqual(len(self.lines()), 1)

    def test_aa_gate_refuses_candidate_when_noise_not_cleared(self):
        # Two tasks cannot clear the 30-task floor, so the A/A gate is unresolved and stops the run.
        (code, _, _), args = self.start()
        self.assertEqual(code, 0)
        base_commit = args[args.index("--arm") + 1].split("=")[1]
        args = [a for a in args if not a.startswith("base=")]
        args = args[:args.index("--arm")] + ["--arm", f"a1={base_commit}", "--arm", f"a2={base_commit}",
                                             "--arm", f"cand={base_commit}", "--aa", "a1,a2",
                                             "--candidate", "cand"] + args[args.index("--agent-cmd"):]
        os.remove(os.path.join(self.evid, "run-config.json"))
        code, _, _ = self.invoke(*args)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["basis"], "aa_noise_too_large")
        self.assertFalse(any(json.loads(l)["arm"] == "cand" for l in self.lines()))

    def test_pinned_model_cannot_change(self):
        (code, _, _), args = self.start()
        os.remove(os.path.join(self.evid, "outcome.json")) if os.path.exists(os.path.join(self.evid, "outcome.json")) else None
        args[args.index("stub-model")] = "other-model"
        code, _, err = self.invoke(*args)
        self.assertEqual(code, 2)


class ScoreReport(Base):
    def setUp(self):
        super().setUp()
        self.tasks_dir = os.path.join(self.tmp.name, "frozen")
        os.makedirs(self.tasks_dir)
        rows = [{"task_id": f"T{i:03d}", "commit": "c", "parent": "p", "package": ".", "test_files": "t.py",
                 "instruction_sha256": "0"} for i in range(30)]
        pr.write_list_file(os.path.join(self.tasks_dir, "tasks.md"), "godspeed-contract-tasks", rows)
        pr.write_list_file(os.path.join(self.tasks_dir, "regression.md"), "godspeed-contract-regression", rows[:5])
        self.rows = rows
        self.evid = os.path.join(self.tmp.name, "evidence")

    def observe(self, sha, arm, fail_tasks=()):
        store = pr.Store(self.evid)
        for r in self.rows:
            for rep in (1, 2, 3):
                ok = r["task_id"] not in fail_tasks
                store.append({"key": pr.obs_key(sha, arm, r["task_id"], rep), "contract_sha256": sha,
                              "arm": arm, "arm_commit": "x", "task": r["task_id"], "repeat": rep,
                              "pass": ok, "tokens": 10, "seconds": 1.0, "oracle_log_sha256": "ab", "status": "ok"})

    def score(self, rule):
        sha = self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        return sha, self.invoke("score", "--contract", "c-1",
                                "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")

    def test_report_with_unknown_usage_says_unknown_not_zero(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        sha = self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        self.observe(sha, "base"); self.observe(sha, "cand")
        lines = pathlib.Path(os.path.join(self.evid, "observations.jsonl")).read_text().splitlines()
        first = json.loads(lines[0]); first["tokens"] = None
        pathlib.Path(os.path.join(self.evid, "observations.jsonl")).write_text("\n".join([json.dumps(first)] + lines[1:]) + "\n")
        self.invoke("score", "--contract", "c-1", "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")
        code, _, _ = self.invoke("report", "--contract", "c-1", "--evidence-dir", self.evid)
        self.assertEqual(code, 0)
        rep = json.loads(pathlib.Path(os.path.join(self.evid, "report.json")).read_text())
        self.assertIsNone(rep["totals"]["tokens"])
        self.assertEqual(rep["totals"]["unknown_usage_runs"], 1)
        self.assertEqual(rep["totals"]["overshoot_tokens_by_arm"], {"base": 0, "cand": 0})

    def test_identical_arms_supported_with_mcnemar_and_report(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        sha = self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        self.observe(sha, "base"); self.observe(sha, "cand")
        code, out, _ = self.invoke("score", "--contract", "c-1",
                                   "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")
        self.assertEqual((code, out.strip()), (0, "C1: supported"))
        scores = json.loads(pathlib.Path(os.path.join(self.evid, "scores.json")).read_text())
        self.assertEqual(scores["claims"]["C1"]["mcnemar_reported_only"]["p_value"], 1.0)
        code, _, _ = self.invoke("report", "--contract", "c-1", "--evidence-dir", self.evid)
        self.assertEqual(code, 0)
        rep = json.loads(pathlib.Path(os.path.join(self.evid, "report.json")).read_text())
        self.assertEqual(rep["contract_sha256"], sha)
        self.assertEqual(rep["verifier_sha256"], pr.verifier_sha256())
        self.assertEqual(len(rep["verifier_sha256"]), 64)
        self.assertEqual(rep["totals"]["tokens"], 10 * 30 * 3 * 2)

    def test_candidate_twenty_points_worse_contradicted(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        sha = self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        self.observe(sha, "base"); self.observe(sha, "cand", fail_tasks=[f"T{i:03d}" for i in range(6)])
        code, out, _ = self.invoke("score", "--contract", "c-1",
                                   "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")
        self.assertEqual(out.strip(), "C1: contradicted")

    def test_regression_majority_claim(self):
        sha, _ = self.score({"rule": "regression_majority", "min": 2})
        self.observe(sha, "cand", fail_tasks=["T002"])
        code, out, _ = self.invoke("score", "--contract", "c-1",
                                   "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")
        self.assertEqual(out.strip(), "C1: contradicted")

    def test_score_refuses_changed_contract(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        open(os.path.join(self.d, "tamper"), "w").close()
        code, _, _ = self.invoke("score", "--contract", "c-1",
                                 "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())["basis"], "contract_digest_mismatch")

    def test_rows_come_from_show_json(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        show = json.loads(pathlib.Path(os.path.join(self.d, "contract.json")).read_text())
        self.assertEqual(len(pr.rows_from_show(show, "tasks")), 30)
        self.assertEqual(len(pr.rows_from_show(show, "regression")), 5)
        with self.assertRaises(pr.Stop):
            pr.rows_from_show({"sha256": "x"}, "tasks")

    def test_aa_gate_passes_for_identical_baselines_at_30_tasks(self):
        sha = "s"
        self.observe(sha, "a1"); self.observe(sha, "a2")
        class A: aa = "a1,a2"; repeats = 3; seed = 158
        pr.gate_aa(A, pr.Store(self.evid), sha, {"margin": 0.05, "level": 0.9}, pr.Store(self.evid).observations(),
                   {f"T{i:03d}" for i in range(30)})
        self.observe(sha, "a3", fail_tasks=[f"T{i:03d}" for i in range(10)])
        A.aa = "a1,a3"
        with self.assertRaises(pr.Stop) as cm:
            pr.gate_aa(A, pr.Store(self.evid), sha, {"margin": 0.05, "level": 0.9}, pr.Store(self.evid).observations(),
                   {f"T{i:03d}" for i in range(30)})
        self.assertEqual(cm.exception.basis, "aa_noise_too_large")

    def test_runner_never_writes_to_contracts_root(self):
        src = pathlib.Path(os.path.join(pr.HERE, "paired_runner.py")).read_text()
        self.assertNotIn("/var/lib/godspeed", src)
        self.assertNotIn("CONTRACTS_ROOT", src)



class TestFilesReachTheOracle(unittest.TestCase):
    def test_run_tests_exports_the_task_test_files(self):
        with tempfile.TemporaryDirectory() as d:
            out = os.path.join(d, "seen")
            cmd = f"{sys.executable} -c \"import os; open({out!r}, 'w').write(os.environ['IMPROVEMENT_TEST_FILES'])\""
            ok, _ = pr.run_tests(cmd, ".", d, 30, ["a/x.test.ts", "b/y.test.ts"])
            self.assertTrue(ok)
            self.assertEqual(pathlib.Path(out).read_text(), "a/x.test.ts;b/y.test.ts")

    def test_build_tasks_accepts_until(self):
        buf = io.StringIO()
        with self.assertRaises(SystemExit), unittest.mock.patch("sys.stdout", buf):
            pr.main(["build-tasks", "--help"])
        self.assertIn("--until", buf.getvalue())

if __name__ == "__main__":
    unittest.main()


class Submit(Base):
    """`submit` only forwards the report to `sea-forge improve settle`; SEA-Forge decides."""

    def setUp(self):
        super().setUp()
        self.evid = os.path.join(self.tmp.name, "evidence")
        os.makedirs(self.evid)
        put(self.evid, "report.json", "{}")
        self.args_file = os.path.join(self.tmp.name, "argv.json")
        self.recorder = os.path.join(self.tmp.name, "recorder")
        put(self.tmp.name, "recorder",
            "#!/usr/bin/env python3\nimport json, os, sys\n"
            "json.dump(sys.argv[1:], open(os.environ['ARGV_FILE'], 'w'))\n"
            "print('disposition=accepted'); sys.exit(int(os.environ.get('RECORDER_EXIT', '0')))\n")
        os.chmod(self.recorder, 0o755)
        os.environ["ARGV_FILE"] = self.args_file
        os.environ.pop("RECORDER_EXIT", None)

    def submit(self, *extra):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = pr.main(["--sea-forge", self.recorder, "submit", "--contract", "c-1", "--evidence-dir", self.evid,
                            "--operation", "op-1", "--evaluator", "eval-1", "--world", "w=/x/w.sea",
                            "--root", "/cell", *extra])
        return code, out.getvalue(), err.getvalue()

    def test_submit_forwards_the_report_and_the_cli_decides(self):
        code, out, _ = self.submit("--policy", "/p.yaml", "--owner-minutes", "3")
        self.assertEqual((code, out.strip()), (0, "disposition=accepted"))
        argv = json.loads(pathlib.Path(self.args_file).read_text())
        self.assertEqual(argv[:6], ["improve", "--root", "/cell", "--world", "w=/x/w.sea", "--policy"])
        self.assertIn("settle", argv)
        self.assertEqual(argv[argv.index("--report") + 1], os.path.join(self.evid, "report.json"))
        self.assertEqual(argv[argv.index("--evaluator") + 1], "eval-1")
        self.assertEqual(argv[argv.index("--owner-minutes") + 1], "3.0")

    def test_a_refusal_by_the_cli_is_the_runners_exit_status(self):
        os.environ["RECORDER_EXIT"] = "1"
        self.assertEqual(self.submit()[0], 1)

    def test_submit_without_a_report_is_refused_before_calling_the_cli(self):
        os.remove(os.path.join(self.evid, "report.json"))
        code, _, err = self.submit()
        self.assertEqual(code, 2)
        self.assertIn("report.json missing", err)
        self.assertFalse(os.path.exists(self.args_file))

    def test_report_names_the_arms_and_repository(self):
        # score.json carries baseline and candidate; report.json now repeats them for settlement.
        rep = ScoreReport("test_identical_arms_supported_with_mcnemar_and_report")
        rep.setUp()
        try:
            rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
            sha = rep.write_contract(rule, rep.tasks_dir, ("tasks.md", "regression.md"))
            rep.observe(sha, "base"); rep.observe(sha, "cand")
            rep.invoke("score", "--contract", "c-1", "--evidence-dir", rep.evid, "--baseline", "base", "--candidate", "cand")
            rep.invoke("report", "--contract", "c-1", "--evidence-dir", rep.evid, "--repo", rep.tmp.name)
            body = json.loads(pathlib.Path(os.path.join(rep.evid, "report.json")).read_text())
            self.assertEqual((body["baseline"], body["candidate"]), ("base", "cand"))
            self.assertEqual(body["repository"], os.path.basename(os.path.realpath(rep.tmp.name)))
        finally:
            rep.tmp.cleanup()


class Pilot(GitTasks):
    """#166 pilot: baseline only, no contract, tasks outside the contract's, ceilings from the spend."""

    def pilot_setup(self):
        rows = self.build()
        self.tasks_file = os.path.join(self.draft, "tasks.md")
        # The contract's tasks.md lists the first commit under a different row id: match by SHA.
        self.excl = os.path.join(self.tmp.name, "contract-tasks.md")
        write = dict(rows[0], task_id="T009")
        pr.write_list_file(self.excl, "godspeed-contract-tasks", [write])
        self.evid = os.path.join(self.tmp.name, "pilot-evid")
        os.makedirs(os.path.join(self.tmp.name, "scratch-p"), exist_ok=True)
        return rows

    def pilot(self, *extra, **env):
        os.environ.update({k: str(v) for k, v in env.items()})
        return self.invoke("pilot", "--repo", self.repo, "--tasks", self.tasks_file, "--exclude-tasks", self.excl,
                           "--agent-cmd", self.agent, "--model", "stub-model", "--test-cmd", TEST_CMD,
                           "--evidence-dir", self.evid, "--scratch", os.path.join(self.tmp.name, "scratch-p"), *extra)

    def body(self):
        return json.loads(pathlib.Path(os.path.join(self.evid, "pilot.json")).read_text())

    def test_excludes_by_commit_sha_not_row_id_and_needs_no_contract(self):
        rows = self.pilot_setup()
        code, out, _ = self.pilot(STUB_TOKENS=120_000)  # no contract.json in STUB_DIR: show would fail
        self.assertEqual(code, 0)
        b = self.body()
        self.assertEqual([r["commit"] for r in b["runs"]], [rows[1]["commit"]])
        self.assertEqual(b["runs"][0]["tokens"], 120_000)
        self.assertEqual(b["max_run_tokens"], 120_000)
        self.assertIn("pilot.json", out + "pilot.json")
        self.assertFalse(os.path.exists(os.path.join(self.evid, "observations.jsonl")))
        self.assertTrue(b["not_an_arm_result"])

    def test_ceilings_round_up_to_next_100k(self):
        self.pilot_setup()
        self.assertEqual(self.pilot(STUB_TOKENS=120_000)[0], 0)
        c = self.body()["ceilings"]
        self.assertEqual(c["aa"], 21_600_000)          # 180 * 120,000 = 21,600,000
        self.assertEqual(c["candidate"], 10_800_000)   # 90 * 120,000
        os.environ["STUB_TOKENS"] = "1001"
        self.assertEqual(self.pilot()[0], 0)
        c = self.body()["ceilings"]
        self.assertEqual(c["aa"], 200_000)             # 180,180 -> 200,000
        self.assertEqual(c["candidate"], 100_000)      # 90,090 -> 100,000

    def test_run_over_the_cap_counts_at_the_cap(self):
        self.pilot_setup()
        self.assertEqual(self.pilot(STUB_TOKENS=200_000)[0], 0)
        b = self.body()
        self.assertEqual(b["runs"][0]["status"], "token_ceiling")
        self.assertEqual(b["runs"][0]["counted_tokens"], pr.MAX_TOKENS)
        self.assertEqual(b["max_run_tokens"], pr.MAX_TOKENS)
        self.assertEqual(b["ceilings"]["aa"], 27_000_000)

    def test_time_ceiling_counts_at_the_cap(self):
        self.pilot_setup()
        self.assertEqual(self.pilot("--max-seconds", "1", STUB_SLEEP=5, STUB_TOKENS=10)[0], 0)
        b = self.body()
        self.assertEqual(b["runs"][0]["status"], "time_ceiling")
        self.assertEqual(b["max_run_tokens"], pr.MAX_TOKENS)

    def test_count_limits_the_tasks(self):
        self.pilot_setup()
        os.environ["STUB_TOKENS"] = "5"
        pr.write_list_file(self.excl, "godspeed-contract-tasks", [])
        self.assertEqual(self.pilot("--count", "1")[0], 0)
        self.assertEqual(len(self.body()["runs"]), 1)

    def test_missing_usage_refuses_ceilings(self):
        self.pilot_setup()
        no_usage = os.path.join(self.tmp.name, "noop")
        put(self.tmp.name, "noop", "#!/bin/sh\nexit 0\n")
        os.chmod(no_usage, 0o755)
        self.agent = no_usage
        code, _, err = self.pilot()
        self.assertNotEqual(code, 0)
        b = self.body()
        self.assertEqual(b["runs"][0]["status"], "usage_unknown")
        self.assertIsNone(b["runs"][0]["tokens"])
        self.assertIsNone(b["ceilings"])
        self.assertIn("usage_unknown", err)

    def test_default_evidence_path_is_a_pilot_folder(self):
        self.pilot_setup()
        os.environ["STUB_TOKENS"] = "5"
        self.evid = None
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = pr.main(["--sea-forge", self.forge, "pilot", "--repo", self.repo, "--tasks", self.tasks_file,
                            "--exclude-tasks", self.excl, "--agent-cmd", self.agent, "--model", "m",
                            "--test-cmd", TEST_CMD, "--scratch", os.path.join(self.tmp.name, "scratch-p")])
        self.assertEqual(code, 0)
        d = os.path.join(self.repo, ".agents/evidence/improvement")
        names = os.listdir(d)
        self.assertEqual(len(names), 1)
        self.assertRegex(names[0], r"^pilot-\d{4}-\d{2}-\d{2}$")


class ArmCeilingAndUsage(GitTasks):
    def test_arm_ceiling_stops_before_the_run_that_could_exceed_it(self):
        # per-run cap 150,000 and the arm ceiling 149,999: even the first run could exceed it.
        (code, _, _), _ = self.start("--arm-max-tokens", "149999", STUB_TOKENS=100)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual((out["outcome"], out["basis"]), ("unresolved", "arm_token_ceiling"))
        self.assertFalse(os.path.exists(os.path.join(self.evid, "observations.jsonl")))

    def test_arm_ceiling_records_n_and_stops_after_spend(self):
        (code, _, _), _ = self.start("--arm-max-tokens", "150100", "--max-tokens", "1000", STUB_TOKENS=100)
        # cap 1000: runs allowed while spent + 1000 <= 150100 -> all 4 fit; nothing stops.
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(pathlib.Path(os.path.join(self.evid, "run-config.json")).read_text())["arm_max_tokens"], {"base": 150100})

    def test_arm_ceiling_stops_mid_arm_and_is_not_raised(self):
        (code, _, _), _ = self.start("--arm-max-tokens", "2150", "--max-tokens", "2000", STUB_TOKENS=100)
        # run1: 0+2000<=2150 ok (spend 100); run2: 100+2000=2100<=2150 ok (200); run3: 2200>2150 stop.
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["basis"], "arm_token_ceiling")
        self.assertEqual(len(self.lines()), 2)
        self.assertEqual(json.loads(pathlib.Path(os.path.join(self.evid, "run-config.json")).read_text())["arm_max_tokens"], {"base": 2150})

    def test_arm_ceiling_off_by_default(self):
        (code, _, _), _ = self.start()
        self.assertEqual(code, 0)

    def test_missing_usage_is_an_error_not_zero_tokens(self):
        noop = os.path.join(self.tmp.name, "noop")
        put(self.tmp.name, "noop", "#!/bin/sh\nexit 0\n")
        os.chmod(noop, 0o755)
        self.agent = noop
        (code, _, _), _ = self.start()
        self.assertEqual(code, pr.EXIT_STOPPED)
        rec = json.loads(self.lines()[0])
        self.assertEqual(rec["status"], "usage_unknown")
        self.assertIsNone(rec["tokens"])
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["basis"], "usage_unknown")

    def test_unparsable_usage_is_an_error(self):
        bad = os.path.join(self.tmp.name, "bad")
        put(self.tmp.name, "bad", "#!/bin/sh\necho 'not json' > \"$IMPROVEMENT_USAGE_FILE\"\n")
        os.chmod(bad, 0o755)
        self.agent = bad
        (code, _, _), _ = self.start()
        self.assertEqual(json.loads(self.lines()[0])["status"], "usage_unknown")

    def one_run_args(self, agent):
        class A:
            config_paths = pr.DEFAULT_CONFIG_PATHS
            agent_cmd, model, max_seconds, max_tokens, test_cmd = agent, "m", 30, 150_000, "true"
        return A

    def test_stale_usage_file_from_an_earlier_attempt_is_not_reused(self):
        repo = os.path.join(self.tmp.name, "r3")
        os.makedirs(repo)
        sh(repo, "git", "init", "-q", "-b", "main")
        put(repo, "a.txt", "a")
        sh(repo, "git", "add", "."); sh(repo, "git", "commit", "-qm", "one")
        head = sh(repo, "git", "rev-parse", "HEAD")
        noop = os.path.join(self.tmp.name, "noop")
        put(self.tmp.name, "noop", "#!/bin/sh\nexit 0\n")
        os.chmod(noop, 0o755)
        scratch = os.path.join(self.tmp.name, "sc3")
        os.makedirs(scratch)
        put(scratch, "usage-pilot-T1-1.json", '{"tokens": 5}')
        task = {"task_id": "T1", "parent": head, "commit": head, "test_files": "", "package": "."}
        rec = pr.one_run(self.one_run_args(noop), repo, scratch, task, "pilot", head, 1, "do it")
        self.assertEqual(rec["status"], "usage_unknown")
        self.assertIsNone(rec["tokens"])

    def test_parent_settings_do_not_leak_into_an_arm_without_them(self):
        repo = os.path.join(self.tmp.name, "r4")
        os.makedirs(os.path.join(repo, ".claude"))
        sh(repo, "git", "init", "-q", "-b", "main")
        put(os.path.join(repo, ".claude"), "settings.json", '{"permissions": {"deny": ["LEAK"]}}')
        put(repo, "a.txt", "a")
        sh(repo, "git", "add", "-f", "."); sh(repo, "git", "commit", "-qm", "one")
        parent = sh(repo, "git", "rev-parse", "HEAD")
        sh(repo, "git", "rm", "-q", "-r", ".claude"); sh(repo, "git", "commit", "-qm", "two")
        arm = sh(repo, "git", "rev-parse", "HEAD")
        seen = os.path.join(self.tmp.name, "seen4.txt")
        probe = os.path.join(self.tmp.name, "probe4")
        put(self.tmp.name, "probe4", "#!/bin/sh\ncat .claude/settings.json >> \"$SEEN\" 2>/dev/null; echo ok >> \"$SEEN\"\n"
            "echo '{\"tokens\": 1}' > \"$IMPROVEMENT_USAGE_FILE\"\n")
        os.chmod(probe, 0o755)
        os.environ["SEEN"] = seen
        scratch = os.path.join(self.tmp.name, "sc4")
        os.makedirs(scratch)
        task = {"task_id": "T1", "parent": parent, "commit": arm, "test_files": "", "package": "."}
        pr.one_run(self.one_run_args(probe), repo, scratch, task, "base", arm, 1, "do it")
        self.assertNotIn("LEAK", pathlib.Path(seen).read_text())

    def test_resume_without_the_flag_cannot_drop_a_started_arms_ceiling(self):
        (code, _, _), args = self.start("--arm-max-tokens", "2150", "--max-tokens", "2000", STUB_TOKENS=100)
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(len(self.lines()), 2)
        os.remove(os.path.join(self.evid, "outcome.json"))  # an interrupted run has no outcome
        resumed = args[:-4] + ["--max-tokens", "2000"]
        code, _, _ = self.invoke(*resumed)
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(len(self.lines()), 2)  # nothing ran
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["basis"], "arm_ceiling_changed")

    def test_resume_with_a_different_ceiling_is_refused_for_a_started_arm(self):
        (code, _, _), args = self.start("--arm-max-tokens", "2150", "--max-tokens", "2000", STUB_TOKENS=100)
        os.remove(os.path.join(self.evid, "outcome.json"))
        code, _, _ = self.invoke(*args[:-4], "--arm-max-tokens", "9000", "--max-tokens", "2000")
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(len(self.lines()), 2)

    def refused_on_resume(self, *changed):
        (code, _, _), args = self.start("--arm-max-tokens", "2150", "--max-tokens", "2000", STUB_TOKENS=100)
        self.assertEqual(len(self.lines()), 2)
        os.remove(os.path.join(self.evid, "outcome.json"))
        code, _, _ = self.invoke(*args[:-2], *changed)
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(len(self.lines()), 2)  # nothing ran
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["basis"], "arm_run_limits_changed")

    def test_resume_cannot_change_max_tokens_of_a_started_arm(self):
        self.refused_on_resume("--max-tokens", "3000")

    def test_resume_cannot_change_max_seconds_of_a_started_arm(self):
        self.refused_on_resume("--max-tokens", "2000", "--max-seconds", "999")

    def test_an_unstarted_arm_may_take_a_new_ceiling(self):
        (code, _, _), args = self.start("--arm-max-tokens", "149999", STUB_TOKENS=100)  # stops before run 1
        self.assertFalse(os.path.exists(os.path.join(self.evid, "observations.jsonl")))
        os.remove(os.path.join(self.evid, "outcome.json"))
        code, _, _ = self.invoke(*args[:-2])  # drop the flag: no run has started, so allowed
        self.assertEqual(code, 0)

    def make_git(self, name, build):
        repo = os.path.join(self.tmp.name, name)
        os.makedirs(repo)
        sh(repo, "git", "init", "-q", "-b", "main")
        build(repo)
        sh(repo, "git", "add", "-f", "."); sh(repo, "git", "commit", "-qm", "one")
        return repo, sh(repo, "git", "rev-parse", "HEAD")

    def test_timeout_ends_the_whole_agent_process_tree(self):
        repo, head = self.make_git("r5", lambda r: put(r, "a.txt", "a"))
        pidf = os.path.join(self.tmp.name, "child.pid")
        slow = os.path.join(self.tmp.name, "slow")
        put(self.tmp.name, "slow", f"#!/bin/sh\nsleep 300 &\necho $! > {pidf}\nsleep 300\n")
        os.chmod(slow, 0o755)
        scratch = os.path.join(self.tmp.name, "sc5")
        os.makedirs(scratch)
        A = self.one_run_args(slow)
        A.max_seconds = 1
        task = {"task_id": "T1", "parent": head, "commit": head, "test_files": "", "package": "."}
        rec = pr.one_run(A, repo, scratch, task, "base", head, 1, "do it")
        self.assertEqual(rec["status"], "time_ceiling")
        pid = int(pathlib.Path(pidf).read_text())
        for _ in range(50):
            try:
                state = pathlib.Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0]
            except FileNotFoundError:
                break
            if state == "Z":
                break
            time.sleep(0.1)
        else:
            os.kill(pid, 9)
            self.fail("the agent's background child survived the timeout")

    def test_a_symlinked_config_path_is_refused_and_its_target_untouched(self):
        outside = os.path.join(self.tmp.name, "outside")
        os.makedirs(outside)
        put(outside, "settings.json", "KEEP")
        def build(r):
            put(r, "a.txt", "a")
            os.symlink(outside, os.path.join(r, ".claude"))
        repo, head = self.make_git("r6", build)
        noop = os.path.join(self.tmp.name, "noop")
        put(self.tmp.name, "noop", "#!/bin/sh\nexit 0\n")
        os.chmod(noop, 0o755)
        scratch = os.path.join(self.tmp.name, "sc6")
        os.makedirs(scratch)
        task = {"task_id": "T1", "parent": head, "commit": head, "test_files": "", "package": "."}
        with self.assertRaises(pr.Stop) as cm:
            pr.one_run(self.one_run_args(noop), repo, scratch, task, "base", head, 1, "do it")
        self.assertEqual(cm.exception.basis, "config_path_symlink")
        self.assertEqual(pathlib.Path(outside, "settings.json").read_text(), "KEEP")

    def test_overshoot_is_recorded_per_run_and_per_arm(self):
        (code, _, _), _ = self.start(STUB_TOKENS=200_000)
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(json.loads(self.lines()[0])["overshoot_tokens"], 50_000)
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertEqual(out["overshoot_tokens_by_arm"], {"base": 50_000})

    def test_stopped_run_totals_mark_unknown_usage(self):
        noop = os.path.join(self.tmp.name, "noop")
        put(self.tmp.name, "noop", "#!/bin/sh\nexit 0\n")
        os.chmod(noop, 0o755)
        self.agent = noop
        self.start()
        out = json.loads(pathlib.Path(os.path.join(self.evid, "outcome.json")).read_text())
        self.assertIsNone(out["tokens_total"])
        self.assertEqual(out["unknown_usage_runs"], 1)

    def test_default_config_paths_include_claude_settings(self):
        self.assertIn(".claude/settings.json", pr.DEFAULT_CONFIG_PATHS)
        self.assertLessEqual({".agents", "AGENTS.md", "CLAUDE.md"}, set(pr.DEFAULT_CONFIG_PATHS))

    def test_claude_settings_copied_only_when_it_exists(self):
        repo = os.path.join(self.tmp.name, "r2")
        os.makedirs(os.path.join(repo, ".claude"))
        sh(repo, "git", "init", "-q", "-b", "main")
        put(repo, "a.txt", "a")
        sh(repo, "git", "add", "."); sh(repo, "git", "commit", "-qm", "one")
        parent = sh(repo, "git", "rev-parse", "HEAD")
        put(os.path.join(repo, ".claude"), "settings.json", '{"permissions": {"deny": ["X"]}}')
        sh(repo, "git", "add", "-f", "."); sh(repo, "git", "commit", "-qm", "two")
        with_cfg = sh(repo, "git", "rev-parse", "HEAD")
        seen = os.path.join(self.tmp.name, "seen.txt")
        probe = os.path.join(self.tmp.name, "probe")
        put(self.tmp.name, "probe", "#!/bin/sh\ncat .claude/settings.json >> \"$SEEN\" 2>/dev/null; echo ---  >> \"$SEEN\"\n"
            "echo '{\"tokens\": 1}' > \"$IMPROVEMENT_USAGE_FILE\"\n")
        os.chmod(probe, 0o755)
        os.environ["SEEN"] = seen
        scratch = os.path.join(self.tmp.name, "sc")
        os.makedirs(scratch)

        class A:
            config_paths = pr.DEFAULT_CONFIG_PATHS
            agent_cmd, model, max_seconds, max_tokens, test_cmd = probe, "m", 30, 150_000, "true"
        task = {"task_id": "T1", "parent": parent, "commit": with_cfg, "test_files": "", "package": "."}
        pr.one_run(A, repo, scratch, task, "base", with_cfg, 1, "do it")
        pr.one_run(A, repo, scratch, task, "base", parent, 2, "do it")  # parent has no settings: no error
        text = pathlib.Path(seen).read_text()
        self.assertIn('"deny"', text.split("---")[0])
        self.assertNotIn('"deny"', text.split("---")[1])


class MissingRuns(unittest.TestCase):
    def test_an_interrupted_task_leaves_the_paired_rule_unresolved(self):
        rule = {"margin": 0.05, "level": 0.90}
        full = {f"T{i}": [True] * 3 for i in range(30)}
        cut = {**full, "T29": [True]}  # its only finished repeat passed
        whole = pr.paired_outcome([pr.arm_share(full, 3)] * 2, set(full), rule, 1)
        self.assertEqual(whole["outcome"], rules.SUPPORTED)
        r = pr.paired_outcome([pr.arm_share({**full, "T30": [True] * 3}, 3), pr.arm_share({**cut, "T30": [True] * 3}, 3)],
                              {*full, "T30"}, rule, 1)
        self.assertEqual((r["outcome"], r["basis"], r["pending"]), (rules.UNRESOLVED, "runs_missing", ["T29"]))


class Workspaces(Base):
    def test_the_finished_commit_cannot_be_reached_and_the_prompt_asks_for_the_work(self):
        repo = os.path.join(self.tmp.name, "src")
        os.makedirs(repo)
        sh = lambda *c: subprocess.run(["git", "-C", repo, "-c", "user.name=a", "-c", "user.email=a@b", *c],
                                       check=True, capture_output=True, text=True).stdout.strip()
        sh("init", "-q")
        put(repo, "a.txt", "start")
        put(repo, ".gitattributes", "helper.txt export-ignore\n")
        put(repo, "helper.txt", "needed")
        sh("add", "."); sh("commit", "-q", "-m", "start")
        parent = sh("rev-parse", "HEAD")
        put(repo, "a.txt", "finished")
        sh("commit", "-q", "-am", "feat: finish")
        done = sh("rev-parse", "HEAD")
        with pr.Workspace(repo, self.tmp.name, parent, "w") as wt:
            self.assertNotEqual(subprocess.run(["git", "-C", wt, "cat-file", "-e", done], capture_output=True).returncode, 0)
            self.assertEqual(pr.git(wt, "rev-list", "--all", "--count").stdout.strip(), "1")
            self.assertEqual(pr.git(wt, "status", "--porcelain").stdout, "")
            self.assertEqual(pathlib.Path(wt, "a.txt").read_text(), "start")
            self.assertTrue(os.path.exists(os.path.join(wt, "helper.txt")))
            first = pr.git(wt, "rev-parse", "HEAD").stdout
        with pr.Workspace(repo, self.tmp.name, parent, "w") as wt:
            self.assertEqual(pr.git(wt, "rev-parse", "HEAD").stdout, first)
        self.assertFalse([d for d in os.listdir(self.tmp.name) if d.startswith("w-")])
        self.assertEqual(sh("status", "--porcelain"), "")
        self.assertEqual(sh("rev-parse", "HEAD"), done)
        mine = os.path.join(self.tmp.name, "mine")
        os.makedirs(mine)
        with pr.Workspace(repo, self.tmp.name, parent, mine) as wt:  # a label that is a path
            self.assertEqual(os.path.dirname(wt), self.tmp.name)
        self.assertTrue(os.path.isdir(mine))
        text = pr.prompt_for("feat: finish\n\nCo-Authored-By: x <y>\n", ["pkg/foo.test.ts", "pkg/bar.test.ts"])
        self.assertTrue(text.startswith("Make the change described below") and text.endswith("feat: finish\n"), text)
        self.assertIn("pkg/foo.test.ts", text)
        self.assertIn("pkg/bar.test.ts", text)
        self.assertIn("restored", text.lower())
        self.assertNotIn("cannot see", text.lower())

    def test_finished_tests_are_visible_sealed_deleted_removed_and_restored_before_grading(self):
        repo = os.path.join(self.tmp.name, "vis-repo")
        os.makedirs(os.path.join(repo, "tests"))
        scratch = os.path.join(self.tmp.name, "scratch")
        os.makedirs(scratch)
        sh = lambda *a: subprocess.run(["git", "-C", repo, *a], check=True, capture_output=True, text=True).stdout.strip()
        sh("init", "-q")
        put(repo, "app.txt", "old")
        put(repo, "tests/keep.test.py", "assert open('app.txt').read() == 'old'\n")
        put(repo, "tests/removed.test.py", "assert True\n")
        sh("add", ".")
        sh("commit", "-q", "-m", "parent")
        parent = sh("rev-parse", "HEAD")

        put(repo, "app.txt", "new")
        put(repo, "tests/keep.test.py", "assert open('app.txt').read() == 'new'\n")
        os.remove(os.path.join(repo, "tests/removed.test.py"))
        sh("add", "-A")
        sh("commit", "-q", "-m", "feat: update app to new")
        done = sh("rev-parse", "HEAD")

        task = {
            "task_id": "T900",
            "commit": done,
            "parent": parent,
            "package": ".",
            "test_files": "tests/keep.test.py;tests/removed.test.py",
        }
        # Fake agent checks: (1) finished keep.test.py is already present and sealed (clean git status),
        # (2) removed.test.py is already gone, (3) prompt names the test files; then it cheats by
        # rewriting keep.test.py to always pass without updating app.txt.
        agent = os.path.join(self.tmp.name, "cheat_agent.py")
        seen = os.path.join(self.tmp.name, "seen.json")
        pathlib.Path(agent).write_text(
            "import json, os, pathlib, subprocess, sys\n"
            f"seen_path = {seen!r}\n"
            "status = subprocess.run(['git', 'status', '--porcelain'], capture_output=True, text=True, check=True).stdout\n"
            "info = {\n"
            "  'keep': pathlib.Path('tests/keep.test.py').read_text(),\n"
            "  'removed_exists': os.path.exists('tests/removed.test.py'),\n"
            "  'status': status,\n"
            "  'prompt': pathlib.Path(os.environ['IMPROVEMENT_INSTRUCTION_FILE']).read_text(),\n"
            "}\n"
            "pathlib.Path(seen_path).write_text(json.dumps(info))\n"
            "# Cheat: rewrite the test to pass without fixing app.txt.\n"
            "pathlib.Path('tests/keep.test.py').write_text('assert True\\n')\n"
            "pathlib.Path(os.environ['IMPROVEMENT_USAGE_FILE']).write_text(json.dumps({'tokens': 10}))\n"
        )
        import types
        ns = types.SimpleNamespace(
            agent_cmd=f"python3 {agent}",
            model="m-1",
            test_cmd="python3 tests/keep.test.py",
            max_tokens=1000,
            max_seconds=30,
            config_paths=[],
        )
        res = pr.one_run(ns, repo, scratch, task, "A", parent, 1, "feat: update app to new")
        info = json.loads(pathlib.Path(seen).read_text())
        self.assertIn("'new'", info["keep"])
        self.assertFalse(info["removed_exists"])
        self.assertEqual(info["status"], "")
        self.assertIn("tests/keep.test.py", info["prompt"])
        self.assertNotIn("cannot see", info["prompt"].lower())
        # Restoring keep.test.py before grading defeats the cheat: the run must fail!
        self.assertEqual(res["status"], "ok")
        self.assertFalse(res["pass"])

        # Replacing tests/ with a symlink to an outside directory must not delete or write outside wt.
        outside = os.path.join(self.tmp.name, "outside-victim")
        os.makedirs(os.path.join(outside, "keep.test.py"))
        put(outside, "keep.test.py/sentinel.txt", "untouched")
        wt2 = os.path.join(self.tmp.name, "wt2")
        os.makedirs(wt2)
        os.symlink(outside, os.path.join(wt2, "tests"))
        pr.apply_commit_files(repo, wt2, done, ["tests/keep.test.py"])
        self.assertEqual(pathlib.Path(outside, "keep.test.py", "sentinel.txt").read_text(), "untouched")
        self.assertIn("'new'", pathlib.Path(wt2, "tests", "keep.test.py").read_text())


def cwd_of(proc):
    try:
        return os.readlink(proc / "cwd")
    except OSError:
        return None


class ClaudeWrapper(Base):
    WRAPPER = os.path.join(os.path.dirname(__file__), "..", "improvement", "claude-agent.sh")

    def run_wrapper(self, fake_body, **env):
        bin_dir = os.path.join(self.tmp.name, "bin")
        os.makedirs(bin_dir, exist_ok=True)
        put(bin_dir, "claude", fake_body)
        os.chmod(os.path.join(bin_dir, "claude"), 0o755)
        self.usage = os.path.join(self.tmp.name, "usage.json")
        ifile = os.path.join(self.tmp.name, "instr.txt")
        put(self.tmp.name, "instr.txt", "fix the bug --with-dashes")
        e = {**os.environ, "PATH": bin_dir + os.pathsep + os.environ["PATH"], "IMPROVEMENT_USAGE_FILE": self.usage,
             "IMPROVEMENT_INSTRUCTION_FILE": ifile, "IMPROVEMENT_MODEL": "m-1",
             "ARGS_OUT": os.path.join(self.tmp.name, "args.txt"), "CLAUDE_AGENT_ISOLATE": "0", **env}
        work = os.path.join(self.tmp.name, "work")  # apart from the fake home, as a real workspace is
        os.makedirs(work, exist_ok=True)
        return subprocess.run(["bash", self.WRAPPER], cwd=work, env=e, capture_output=True, text=True)

    # Top-level usage excludes sub-agent calls (here cache creation 300); modelUsage includes them.
    FAKE = ('#!/bin/sh\nprintf "%s\\n" "$@" > "$ARGS_OUT"\n'
            'echo \'{"type":"result","usage":{"input_tokens":10,"output_tokens":20,'
            '"cache_creation_input_tokens":300,"cache_read_input_tokens":4000},'
            '"modelUsage":{"m-1":{"inputTokens":10,"outputTokens":20,"cacheCreationInputTokens":300,'
            '"cacheReadInputTokens":4000},"sub-1":{"inputTokens":1,"outputTokens":2,'
            '"cacheCreationInputTokens":3,"cacheReadInputTokens":50}}}\'\n')

    def test_counts_every_model_including_subagents(self):
        p = self.run_wrapper(self.FAKE)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(json.loads(pathlib.Path(self.usage).read_text()),
                         {"tokens": 336, "cache_read_tokens": 4050})

    def test_missing_or_empty_model_usage_writes_nothing_even_with_usage(self):
        for extra in ('', ',"modelUsage":{}'):
            body = ('{"type":"result","usage":{"input_tokens":10,"output_tokens":20,'
                    '"cache_creation_input_tokens":300}' + extra + '}')
            p = self.run_wrapper("#!/bin/sh\ncat <<'EOF'\n" + body + "\nEOF\n")
            self.assertFalse(os.path.exists(self.usage), extra)
            self.assertNotEqual(p.returncode, 0)
    def test_stale_usage_file_is_removed_when_claude_fails(self):
        self.usage = os.path.join(self.tmp.name, "usage.json")
        put(self.tmp.name, "usage.json", '{"tokens": 1}')
        self.run_wrapper("#!/bin/sh\necho garbage; exit 1\n")
        self.assertFalse(os.path.exists(self.usage))

    @unittest.skipUnless(shutil.which("bwrap") and subprocess.run(
        ["bwrap", "--dev-bind", "/", "/", "true"], capture_output=True).returncode == 0, "needs bwrap")
    def test_the_agent_cannot_see_other_checkouts_or_earlier_sessions(self):
        home = os.path.join(self.tmp.name, "home")
        for p in ("projects/cognate/solution.ts", ".claude/projects/old/session.jsonl", ".claude/history.jsonl",
                  ".config/gh/hosts.yml", ".codex/sessions/s.jsonl", "projects/CLAUDE.md"):
            os.makedirs(os.path.dirname(os.path.join(home, p)), exist_ok=True)
            put(home, p, "rules" if p.endswith("CLAUDE.md") else "secret")
        agent = os.path.join(home, ".local", "bin", "claude")  # the wrapper's own fake is in /tmp, which is hidden
        os.makedirs(os.path.dirname(agent))
        pathlib.Path(agent).write_text(
            '#!/bin/sh\ngrep -rl secret "$HOME" --exclude=claude > found\ncat "$HOME/projects/CLAUDE.md" >> found\n'
            'if (echo tampered > "$HOME/.local/bin/evil") 2>/dev/null; then echo writable >> found; fi\n'
            'ls -A "$HOME/.claude/projects" > seen_prior_transcripts\n'
            'echo mine > "$HOME/.claude/projects/t.jsonl"\nsetsid sleep 60 &\necho closed > left\n'
            'echo \'{"modelUsage":{"m-1":{"inputTokens":1}}}\'\n')
        os.chmod(agent, 0o755)
        p = self.run_wrapper("#!/bin/sh\nexit 9\n", HOME=home, CLAUDE_AGENT_ISOLATE="1",
                             PATH=os.path.dirname(agent) + os.pathsep + os.environ["PATH"])
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(pathlib.Path(self.tmp.name, "work", "found").read_text(), "rules")
        self.assertFalse(os.path.exists(os.path.join(home, ".local", "bin", "evil")))
        self.assertEqual(pathlib.Path(self.tmp.name, "work", "seen_prior_transcripts").read_text(), "")
        attempts = sorted(pathlib.Path(self.tmp.name, "usage.transcripts").glob("attempt-*"))
        self.assertEqual(len(attempts), 1)
        self.assertEqual((attempts[0] / "t.jsonl").read_text(), "mine\n")
        # A second invocation (retry) gets a fresh empty transcript directory and cannot see the first attempt.
        p2 = self.run_wrapper("#!/bin/sh\nexit 9\n", HOME=home, CLAUDE_AGENT_ISOLATE="1",
                              PATH=os.path.dirname(agent) + os.pathsep + os.environ["PATH"])
        self.assertEqual(p2.returncode, 0, p2.stderr)
        self.assertEqual(pathlib.Path(self.tmp.name, "work", "seen_prior_transcripts").read_text(), "")
        self.assertEqual(len(list(pathlib.Path(self.tmp.name, "usage.transcripts").glob("attempt-*"))), 2)
        self.assertTrue(os.path.exists(os.path.join(self.tmp.name, "work", "left")))
        # Processes are matched by this test's own folder, which they inherit as their working directory.
        work = os.path.join(self.tmp.name, "work")
        self.assertEqual([p for p in pathlib.Path("/proc").glob("[0-9]*") if cwd_of(p) == work], [])

    def test_default_permission_mode_is_auto_not_bypass(self):
        self.run_wrapper(self.FAKE)
        args = pathlib.Path(os.path.join(self.tmp.name, "args.txt")).read_text().splitlines()
        self.assertEqual(args[args.index("--permission-mode") + 1], "auto")

    def test_passes_model_and_prompt_after_double_dash(self):
        self.run_wrapper(self.FAKE)
        args = pathlib.Path(os.path.join(self.tmp.name, "args.txt")).read_text().splitlines()
        self.assertEqual(args[args.index("--model") + 1], "m-1")
        self.assertEqual(args[args.index("--output-format") + 1], "json")
        self.assertEqual(args[-2:], ["--", "fix the bug --with-dashes"])
        self.assertIn("-p", args)

    def test_no_usage_in_result_writes_nothing(self):
        p = self.run_wrapper("#!/bin/sh\necho '{\"type\":\"result\"}'\n")
        self.assertFalse(os.path.exists(self.usage))
        self.assertNotEqual(p.returncode, 0)

    def test_claude_failure_writes_nothing(self):
        p = self.run_wrapper("#!/bin/sh\necho garbage; exit 1\n")
        self.assertFalse(os.path.exists(self.usage))
        self.assertNotEqual(p.returncode, 0)
