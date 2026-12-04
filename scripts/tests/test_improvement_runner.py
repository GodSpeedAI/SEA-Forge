"""Runner tests: a stub `sea-forge`, a stub agent, a throwaway git repo. No cargo, no model calls.
Run: python3 -m unittest scripts/tests/test_improvement_runner.py"""
import hashlib
import io
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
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
        return pr.parse_list_file(open(os.path.join(self.draft, "tasks.md")).read())

    def test_build_tasks_filters_and_logs_rejections(self):
        rows = self.build()
        self.assertEqual([r["task_id"] for r in rows], ["T001", "T002"])
        self.assertEqual(rows[0]["test_files"], "test_x.py")
        rejected = dict(l.split("\t")[::-1] for l in open(os.path.join(self.draft, "rejected-commits.log")).read().splitlines())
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
        return open(os.path.join(self.evid, "observations.jsonl")).read().splitlines()

    def test_run_records_and_stopped_run_resumes_without_repeats(self):
        (code, _, _), args = self.start()
        self.assertEqual(code, 0)
        first = self.lines()
        self.assertEqual(len(first), 4)
        self.assertTrue(all(json.loads(l)["pass"] for l in first))
        # Simulate a stop after two finished lines (plus a torn partial line), then resume.
        p = os.path.join(self.evid, "observations.jsonl")
        open(p, "w").write("\n".join(first[:2]) + '\n{"key": "torn')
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
        out = json.load(open(os.path.join(self.evid, "outcome.json")))
        self.assertEqual((out["outcome"], out["basis"]), ("unresolved", "token_ceiling"))
        self.assertEqual(out["tokens_total"], 200_000)
        self.assertEqual(len(self.lines()), 1)
        self.assertEqual(json.loads(self.lines()[0])["status"], "token_ceiling")

    def test_time_ceiling_stops_unresolved(self):
        (code, _, _), _ = self.start("--max-seconds", "1", STUB_SLEEP=5)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.load(open(os.path.join(self.evid, "outcome.json")))
        self.assertEqual(out["basis"], "time_ceiling")
        self.assertGreater(out["seconds_total"], 0)

    def test_experiment_ceiling(self):
        (code, _, _), _ = self.start("--experiment-max-tokens", "150", STUB_TOKENS=100)
        self.assertEqual(code, pr.EXIT_STOPPED)
        self.assertEqual(json.load(open(os.path.join(self.evid, "outcome.json")))["basis"], "experiment_token_ceiling")

    def test_contract_changed_mid_run_stops_runner(self):
        (code, _, _), _ = self.start(STUB_TAMPER_AFTER_FIRST=1)
        self.assertEqual(code, pr.EXIT_STOPPED)
        out = json.load(open(os.path.join(self.evid, "outcome.json")))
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
        out = json.load(open(os.path.join(self.evid, "outcome.json")))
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

    def test_identical_arms_supported_with_mcnemar_and_report(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        sha = self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        self.observe(sha, "base"); self.observe(sha, "cand")
        code, out, _ = self.invoke("score", "--contract", "c-1",
                                   "--evidence-dir", self.evid, "--baseline", "base", "--candidate", "cand")
        self.assertEqual((code, out.strip()), (0, "C1: supported"))
        scores = json.load(open(os.path.join(self.evid, "scores.json")))
        self.assertEqual(scores["claims"]["C1"]["mcnemar_reported_only"]["p_value"], 1.0)
        code, _, _ = self.invoke("report", "--contract", "c-1", "--evidence-dir", self.evid)
        self.assertEqual(code, 0)
        rep = json.load(open(os.path.join(self.evid, "report.json")))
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
        self.assertEqual(json.load(open(os.path.join(self.evid, "outcome.json")))["basis"], "contract_digest_mismatch")

    def test_rows_come_from_show_json(self):
        rule = {"rule": "paired_noninferiority", "margin": 0.05, "level": 0.9}
        self.write_contract(rule, self.tasks_dir, ("tasks.md", "regression.md"))
        show = json.load(open(os.path.join(self.d, "contract.json")))
        self.assertEqual(len(pr.rows_from_show(show, "tasks")), 30)
        self.assertEqual(len(pr.rows_from_show(show, "regression")), 5)
        with self.assertRaises(pr.Stop):
            pr.rows_from_show({"sha256": "x"}, "tasks")

    def test_aa_gate_passes_for_identical_baselines_at_30_tasks(self):
        sha = "s"
        self.observe(sha, "a1"); self.observe(sha, "a2")
        class A: aa = "a1,a2"; repeats = 3; seed = 158
        pr.gate_aa(A, pr.Store(self.evid), sha, {"margin": 0.05, "level": 0.9}, pr.Store(self.evid).observations())
        self.observe(sha, "a3", fail_tasks=[f"T{i:03d}" for i in range(10)])
        A.aa = "a1,a3"
        with self.assertRaises(pr.Stop) as cm:
            pr.gate_aa(A, pr.Store(self.evid), sha, {"margin": 0.05, "level": 0.9}, pr.Store(self.evid).observations())
        self.assertEqual(cm.exception.basis, "aa_noise_too_large")

    def test_runner_never_writes_to_contracts_root(self):
        src = open(os.path.join(pr.HERE, "paired_runner.py")).read()
        self.assertNotIn("/var/lib/godspeed", src)
        self.assertNotIn("CONTRACTS_ROOT", src)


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
        argv = json.load(open(self.args_file))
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
            body = json.load(open(os.path.join(rep.evid, "report.json")))
            self.assertEqual((body["baseline"], body["candidate"]), ("base", "cand"))
            self.assertEqual(body["repository"], os.path.basename(os.path.realpath(rep.tmp.name)))
        finally:
            rep.tmp.cleanup()
