"""Attribution and controls for the converged-path bridge (#166): every run record carries its arm, task,
repeat, run id, oracle exit and the sha256 of the stored oracle log, and the known-pass and known-fail
controls go through the same recording path. A throwaway git repo and a stub agent; no model.
Run: python3 -m unittest scripts/tests/test_arm_run_once.py"""
import hashlib
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "improvement"))
import arm_run_once as bridge  # noqa: E402


def sh(cwd, *cmd):
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def put(root, name, text, mode=None):
    path = os.path.join(root, name)
    with open(path, "w") as f:
        f.write(text)
    if mode:
        os.chmod(path, mode)
    return path


class Bridge(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = os.path.join(self.tmp.name, "repo")
        os.makedirs(self.repo)
        sh(self.repo, "git", "init", "-q", "-b", "main")
        put(self.repo, "x.py", "def f():\n    return 1\n")
        sh(self.repo, "git", "add", "."); sh(self.repo, "git", "commit", "-qm", "base")
        self.parent = sh(self.repo, "git", "rev-parse", "HEAD")
        put(self.repo, "x.py", "def f():\n    return 2\n")
        put(self.repo, "test_x.py",
            "import unittest, x\nclass T(unittest.TestCase):\n    def test(self):\n        self.assertEqual(x.f(), 2)\n")
        sh(self.repo, "git", "add", "."); sh(self.repo, "git", "commit", "-qm", "make f return 2")
        self.commit = sh(self.repo, "git", "rev-parse", "HEAD")
        instruction = subprocess.run(["git", "-C", self.repo, "log", "-1", "--format=%B", self.commit],
                                     capture_output=True, text=True, check=True).stdout
        self.task = {"task_id": "T9", "commit": self.commit, "parent": self.parent, "package": ".",
                     "test_files": "test_x.py",
                     "instruction_sha256": hashlib.sha256(instruction.encode()).hexdigest()}
        self.scratch = os.path.join(self.tmp.name, "scratch")
        self.evidence = os.path.join(self.tmp.name, "evidence")
        self.agent = put(self.tmp.name, "agent.sh",
                         '#!/bin/sh\necho \'{"tokens": 1234}\' > "$IMPROVEMENT_USAGE_FILE"\n', stat.S_IRWXU)
        self.oracle = put(self.tmp.name, "oracle.sh", "#!/bin/sh\nexec python3 -m unittest test_x\n", stat.S_IRWXU)

    def argv(self, *extra, oracle=None):
        return ["--repo", self.repo, "--scratch", self.scratch, "--evidence-dir", self.evidence,
                "--task-json", json.dumps(self.task), "--test-cmd", oracle or self.oracle, *extra]

    def run_bridge(self, *extra, oracle=None, capture=None):
        import contextlib
        import io
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            bridge.main(self.argv(*extra, oracle=oracle))
        return json.loads(buf.getvalue())

    def arm_run(self, **kw):
        return self.run_bridge("--arm", "A", "--arm-commit", self.parent, "--repeat", "2", "--model", "m",
                               "--agent-cmd", self.agent, **kw)

    def stored(self, rec):
        with open(os.path.join(self.evidence, rec["oracle_log"]), "rb") as f:
            return f.read()

    def test_a_run_record_carries_its_attribution_and_the_oracle_log_hash(self):
        rec = self.arm_run()
        # The stub agent does nothing, so the oracle fails at the parent: a genuine failure.
        self.assertEqual((rec["arm"], rec["task"], rec["repeat"], rec["status"]), ("A", "T9", 2, "ok"))
        self.assertEqual((rec["pass"], rec["tokens"]), (False, 1234))
        self.assertTrue(rec["run_id"].startswith("A-T9-r2-"))
        self.assertEqual(rec["task_commit"], self.commit)
        self.assertEqual(rec["arm_commit"], self.parent)
        self.assertEqual(rec["workspace_source"], self.parent)
        self.assertNotEqual(rec["oracle_exit"], 0)
        self.assertEqual(hashlib.sha256(self.stored(rec)).hexdigest(), rec["oracle_log_sha256"])
        self.assertTrue(self.stored(rec).endswith(f"ORACLE_EXIT={rec['oracle_exit']}\n".encode()))
        with open(os.path.join(self.evidence, rec["run_id"], "run.json"), encoding="utf-8") as f:
            on_disk = json.load(f)
        self.assertEqual(on_disk, rec)

    def test_the_run_id_is_deterministic_per_arm_task_repeat_and_commits(self):
        a = bridge.run_id_for("A", "T9", 2, self.parent, self.commit)
        self.assertEqual(a, bridge.run_id_for("A", "T9", 2, self.parent, self.commit))
        for other in (("B", "T9", 2), ("A", "T8", 2), ("A", "T9", 3)):
            self.assertNotEqual(a, bridge.run_id_for(*other, self.parent, self.commit))

    def test_known_pass_control_records_a_pass_at_the_solution_commit(self):
        rec = self.run_bridge("--control", "pass")
        self.assertEqual((rec["arm"], rec["control"], rec["pass"], rec["oracle_exit"], rec["status"]),
                         ("control-pass", "pass", True, 0, "ok"))
        self.assertEqual(rec["workspace_source"], self.commit)
        self.assertEqual(hashlib.sha256(self.stored(rec)).hexdigest(), rec["oracle_log_sha256"])

    def test_known_fail_control_records_a_fail_at_the_parent_with_the_tests_applied(self):
        rec = self.run_bridge("--control", "fail")
        self.assertEqual((rec["arm"], rec["control"], rec["pass"], rec["status"]),
                         ("control-fail", "fail", False, "ok"))
        self.assertNotIn(rec["oracle_exit"], (0, None))
        self.assertEqual(rec["workspace_source"], self.parent)

    def test_an_oracle_with_no_verdict_is_an_oracle_error_not_a_fail(self):
        rec = self.arm_run(oracle=os.path.join(self.tmp.name, "does-not-exist.sh"))
        self.assertEqual((rec["status"], rec["pass"], rec["oracle_exit"]), ("oracle_error", False, None))
        self.assertTrue(self.stored(rec).endswith(b"ORACLE_EXIT=none\n"))

    def test_a_workspace_that_cannot_be_set_up_is_recorded_as_such(self):
        self.task["parent"] = "0" * 40
        rec = self.arm_run()
        self.assertEqual((rec["status"], rec["pass"]), ("workspace_failed", False))
        self.assertTrue(os.path.exists(os.path.join(self.evidence, rec["run_id"], "run.json")))

    def test_an_agent_process_failure_is_infrastructure_not_usage_unknown_or_a_fail(self):
        failing = put(self.tmp.name, "failing.sh", "#!/bin/sh\necho rate limited >&2\nexit 1\n", stat.S_IRWXU)
        rec = self.run_bridge("--arm", "A", "--arm-commit", self.parent, "--repeat", "1", "--model", "m",
                              "--agent-cmd", failing)
        self.assertEqual((rec["status"], rec["pass"], rec["tokens"], rec["oracle_exit"]),
                         ("agent_failed", False, None, None))
        self.assertIsNone(rec["oracle_log"])

    def test_a_retry_is_a_new_attempt_with_its_own_run_id_and_directory(self):
        first = self.arm_run()
        second = self.run_bridge("--arm", "A", "--arm-commit", self.parent, "--repeat", "2", "--model", "m",
                                 "--agent-cmd", self.agent, "--attempt", "2")
        self.assertEqual(second["attempt"], 2)
        self.assertTrue(second["run_id"].endswith("-a2"))
        self.assertNotEqual(first["run_id"], second["run_id"])
        for rec in (first, second):
            self.assertTrue(os.path.exists(os.path.join(self.evidence, rec["run_id"], "run.json")))

    def test_a_digest_mismatch_is_recorded_with_attribution(self):
        self.task["instruction_sha256"] = "0" * 64
        rec = self.arm_run()
        self.assertEqual((rec["status"], rec["arm"], rec["task"], rec["repeat"]),
                         ("instruction_digest_mismatch", "A", "T9", 2))


if __name__ == "__main__":
    unittest.main()
