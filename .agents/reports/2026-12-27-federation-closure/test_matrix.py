#!/usr/bin/env python3
"""Negative and positive tests for matrix.py (VER-2, VER-4, VER-5) and verify_lessons_inventory.py (DUR-2)."""
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


def copy_closure_dir(dst: Path) -> Path:
    closure = dst / ".agents" / "reports" / "2026-12-27-federation-closure"
    closure.mkdir(parents=True, exist_ok=True)
    for name in ("matrix.py", "requirements.json", "FROZEN.json", "assurance.json", "settlement.json", "defects.json"):
        shutil.copy2(HERE / name, closure / name)
    return closure


FINAL_REVS = {"sea-forge": "aaaaaaa1", "domainforge": "bbbbbbb2", "cognate-workbench": "ccccccc3", "horizon": "ddddddd4"}


def make_all_verified_clean(dst: Path) -> None:
    reqs = json.loads((dst / "requirements.json").read_text())
    assurance = json.loads((dst / "assurance.json").read_text())
    settlement = {}
    for r in reqs:
        ev = []
        for kind in assurance["needs"][r["id"]]:
            item = {"kind": kind, "ref": "test-ref"}
            if kind == "human":
                item.update({"person": "owner", "at": "2026-12-29T00:00:00Z", "said": "ok"})
            if kind == "live-model":
                item["model"] = "test-model"
            ev.append(item)
        settlement[r["id"]] = {
            "status": "VERIFIED",
            "implementation": "src/example.rs",
            "evidence": ev,
            "implemented_by": "builder-agent",
            "evidence_by": "ci-runner",
            "verified_by": "independent-checker",
            "accepted_by": "owner",
            "revision": " ".join(FINAL_REVS.values()),
        }
    (dst / "settlement.json").write_text(json.dumps(settlement, indent=1) + "\n")
    (dst / "defects.json").write_text(json.dumps({"schema_version": 1, "open_material_defects": [], "final_revisions": FINAL_REVS}) + "\n")


class MatrixGateTests(unittest.TestCase):
    def run_matrix(self, cwd: Path, cmd: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(["python3", str(cwd / "matrix.py"), cmd], capture_output=True, text=True)

    def test_clean_all_verified_passes_and_prints_seven_figures(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            res = self.run_matrix(d, "check")
            self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
            self.assertIn("1. verified mission coverage: 123/123", res.stdout)
            self.assertIn("2. non-verified count: 0/123", res.stdout)
            self.assertIn("3. frozen criteria intact: yes", res.stdout)
            self.assertIn("4. 5-role attribution & independent verifier: 123/123", res.stdout)
            self.assertIn("5. final revision recorded: 123/123", res.stdout)
            self.assertIn("6. open material defects: 0", res.stdout)
            self.assertIn("7. incomplete blockers listed: 0 requirement(s), 0 open defect(s)", res.stdout)

    def test_tampering_requirements_json_fails_check_ver2(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            reqs = json.loads((d / "requirements.json").read_text())
            reqs[0]["criterion"] += " (tampered)"
            (d / "requirements.json").write_text(json.dumps(reqs, indent=1) + "\n")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("requirements.json differs from FROZEN.json", res.stdout)

    def test_implementer_self_verification_fails_check_ver4(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            s = json.loads((d / "settlement.json").read_text())
            s["DISC-1"]["verified_by"] = s["DISC-1"]["implemented_by"]
            (d / "settlement.json").write_text(json.dumps(s, indent=1) + "\n")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("DISC-1: verified by whoever implemented it", res.stdout)

    def test_open_material_defect_blocks_completion_ver5(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            (d / "defects.json").write_text(json.dumps({
                "schema_version": 1,
                "open_material_defects": [{"id": "DEF-1", "summary": "blocking defect"}],
            }) + "\n")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("open material defect DEF-1", res.stdout)

    def test_missing_assurance_kind_fails_check(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            s = json.loads((d / "settlement.json").read_text())
            s["HUM-2"]["evidence"] = [e for e in s["HUM-2"]["evidence"] if e["kind"] != "human"]
            (d / "settlement.json").write_text(json.dumps(s, indent=1) + "\n")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("HUM-2: VERIFIED without human", res.stdout)

    def test_duplicate_id_in_requirements_json_fails_check(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            reqs = json.loads((d / "requirements.json").read_text())
            tampered = dict(reqs[0])
            tampered["criterion"] += " (dup tampered)"
            reqs.insert(0, tampered)
            (d / "requirements.json").write_text(json.dumps(reqs, indent=1) + "\n")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("DISC-1: duplicate id in requirements.json", res.stdout)

    def test_build_repairs_missing_requirements_json_when_frozen_intact(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            (d / "requirements.json").unlink()
            res = self.run_matrix(d, "build")
            self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
            self.assertTrue((d / "requirements.json").exists())

    def test_missing_frozen_json_reports_not_intact(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            (d / "FROZEN.json").unlink()
            (d / "settlement.json").write_text("{}\n")
            res = self.run_matrix(d, "report")
            self.assertIn("3. frozen criteria intact: no", res.stdout)
            self.assertIn("PROBLEM the criteria are not frozen", res.stdout)

    def edit_row(self, d: Path, **changes: object) -> None:
        s = json.loads((d / "settlement.json").read_text())
        s["DISC-1"].update(changes)
        (d / "settlement.json").write_text(json.dumps(s, indent=1) + "\n")

    def test_placeholder_implementation_fails_check_ver2(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            self.edit_row(d, implementation="-")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("DISC-1: missing or placeholder M2 section 3 field (implementation)", res.stdout)

    def test_missing_role_fails_check_ver4(self) -> None:
        for role in ("implemented_by", "evidence_by", "verified_by", "accepted_by"):
            with self.subTest(role), tempfile.TemporaryDirectory() as td:
                d = copy_closure_dir(Path(td))
                make_all_verified_clean(d)
                self.edit_row(d, **{role: None})
                res = self.run_matrix(d, "check")
                self.assertNotEqual(res.returncode, 0)
                self.assertIn(f"DISC-1: VERIFIED needs {role}", res.stdout)

    def test_stale_revision_fails_check_ver5(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            self.edit_row(d, revision="abc123")
            res = self.run_matrix(d, "check")
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("DISC-1: VERIFIED needs revision (final commit SHAs)", res.stdout)

    def test_undeclared_or_partial_final_revisions_fail_check_ver5(self) -> None:
        for revs in (None, {}, {"sea-forge": "aaaaaaa1"}, {**FINAL_REVS, "horizon": ""}):
            with self.subTest(revs=revs), tempfile.TemporaryDirectory() as td:
                d = copy_closure_dir(Path(td))
                make_all_verified_clean(d)
                (d / "defects.json").write_text(json.dumps({"open_material_defects": [], "final_revisions": revs}))
                res = self.run_matrix(d, "check")
                self.assertNotEqual(res.returncode, 0)
                self.assertIn("must declare final_revisions", res.stdout)
                self.assertIn("5. final revision recorded: 0/123", res.stdout)

    def test_report_gives_blocker_attempts_and_next_step_ver5(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            d = copy_closure_dir(Path(td))
            make_all_verified_clean(d)
            self.edit_row(d, status="FAILED", missing="x" * 200 + " END")
            res = self.run_matrix(d, "report")
            self.assertIn("blocker: FAILED", res.stdout)
            self.assertRegex(res.stdout, r"attempts: [1-9]\d* evidence record\(s\): test-ref")
            self.assertIn("next step: " + "x" * 200 + " END", res.stdout)

    def test_malformed_defects_json_still_reports(self) -> None:
        for text in ("{", "[]"):
            with self.subTest(text), tempfile.TemporaryDirectory() as td:
                d = copy_closure_dir(Path(td))
                (d / "defects.json").write_text(text)
                res = self.run_matrix(d, "report")
                self.assertEqual(res.returncode, 0, res.stderr)
                self.assertIn("6. open material defects: unknown", res.stdout)
                self.assertRegex(res.stdout, "PROBLEM defects.json (could not be parsed|must be an object)")

    def test_commits_match_whole_tokens_from_their_start_ver5(self) -> None:
        long = {k: v + "e" * 32 for k, v in FINAL_REVS.items()}
        cases = [
            (" ".join(long.values()), True),
            (" ".join(f"({v})" for v in FINAL_REVS.values()), True),
            (" ".join("12" + v + "ab" * 15 for v in FINAL_REVS.values()), False),
            (" ".join("12" + v for v in FINAL_REVS.values()), False),
            (" ".join(v + "zz" for v in FINAL_REVS.values()), False),
        ]
        for revision, ok in cases:
            with self.subTest(revision=revision), tempfile.TemporaryDirectory() as td:
                d = copy_closure_dir(Path(td))
                make_all_verified_clean(d)
                self.edit_row(d, revision=revision)
                res = self.run_matrix(d, "check")
                self.assertEqual(res.returncode == 0, ok, res.stdout[-2000:])

    def lessons_problems(self, root: Path, name: str, body: str, **change: str) -> str:
        entry = {"id": "L1", "repo": "sea-forge", "source": ".agents/LESSONS.md", "heading": "## Lesson", "summary": "x",
                 "check_type": "test", "test_file": name, "symbol_or_assertion": "test_real",
                 "command": f"pytest {name}", **change}
        (root / ".agents").mkdir(exist_ok=True)
        (root / ".agents/LESSONS.md").write_text("## Lesson\n")
        (root / name).write_text(body)
        (root / "inv.json").write_text(json.dumps({"lessons": [entry]}))
        return subprocess.run(["python3", str(HERE / "verify_lessons_inventory.py"), "--inventory", str(root / "inv.json"),
                               "--allow-partial", "--sea-forge", str(root), "--domainforge", str(root / "no-df"),
                               "--cognate-workbench", str(root / "no-wb"), "--horizon", str(root / "no-hz")],
                              capture_output=True, text=True).stdout

    def test_lessons_command_must_invoke_a_runner_dur2(self) -> None:
        cases = [
            ("pytest ok_test.py", True),
            ("test -f ok_test.py && pytest ok_test.py", True),
            ("RUST_LOG=1 cargo test --lib test_real", True),
            ("test -f ok_test.py", False),
            ("echo ok_test.py", False),
            ("echo pytest ok_test.py", False),
            ("true # ok_test.py", False),
            ("true # && pytest ok_test.py", False),
            ("grep -q test_real ok_test.py", False),
        ]
        for command, ok in cases:
            with self.subTest(command), tempfile.TemporaryDirectory() as td:
                out = self.lessons_problems(Path(td), "ok_test.py", "def test_real():\n    pass\n", command=command)
                self.assertEqual("command does not run" not in out, ok, out)

    def test_lessons_assertion_inside_block_comment_is_not_enforcement_dur2(self) -> None:
        cases = [
            ("a.rs", "/*\n#[test]\nfn test_real() {}\n*/\n", False),
            ("a.rs", "/* /* x */\nfn test_real() {}\n*/\n", False),
            ("a.rs", '#[test] fn test_real() {}\n', True),
            ("a.test.ts", "/*\ntest('test_real', f);\n*/\n", False),
            ("a.test.ts", "const g = 'src/**/*.ts';\ntest('test_real', f);\n", True),
            ("a.py", '''"""\ndef test_real(): pass\n"""\n''', False),
        ]
        for name, body, ok in cases:
            with self.subTest(body=body), tempfile.TemporaryDirectory() as td:
                out = self.lessons_problems(Path(td), name, body)
                self.assertEqual("not found in uncommented code" not in out, ok, out)

    def test_lessons_inventory_requires_real_enforcement_dur2(self) -> None:
        base = {"id": "L1", "repo": "sea-forge", "source": ".agents/LESSONS.md", "heading": "## Lesson", "summary": "x",
                "check_type": "test", "test_file": "ok_test.py", "symbol_or_assertion": "test_real", "command": "pytest ok_test.py"}
        cases = [
            ({}, None),
            ({"check_type": "manual-policy"}, "is not an enforced check"),
            ({"test_file": ".agents/LESSONS.md", "symbol_or_assertion": "## Lesson"}, "cannot be its own check"),
            ({"symbol_or_assertion": "test_commented"}, "not found in uncommented code"),
            ({"command": "true"}, "command does not run the named test"),
            ({"check_type": "workflow"}, "must be a file under .github/workflows/"),
            ({"check_type": "hook", "symbol_or_assertion": ""}, "no assertion/symbol"),
        ]
        for change, expected in cases:
            with self.subTest(change=change), tempfile.TemporaryDirectory() as td:
                root = Path(td)
                (root / ".agents").mkdir()
                (root / ".agents/LESSONS.md").write_text("## Lesson\n")
                (root / "ok_test.py").write_text("# def test_commented\ndef test_real():\n    pass\n")
                inv = root / "inv.json"
                inv.write_text(json.dumps({"lessons": [{**base, **change}]}))
                res = subprocess.run(["python3", str(HERE / "verify_lessons_inventory.py"), "--inventory", str(inv),
                                      "--allow-partial", "--sea-forge", str(root), "--domainforge", str(root / "no-df"),
                                      "--cognate-workbench", str(root / "no-wb"), "--horizon", str(root / "no-hz")],
                                     capture_output=True, text=True)
                if expected is None:
                    self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
                else:
                    self.assertIn(expected, res.stdout)

    def test_verify_lessons_inventory_rejects_unmapped_and_missing_file_dur2(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            (root / ".agents").mkdir()
            (root / ".agents/LESSONS.md").write_text("## 2026-12-29: Real lesson\n\n## 2026-12-30: Unmapped lesson\n")
            (root / "ok.test.ts").write_text("test('real', () => {});\n")
            inv = root / "inv.json"
            inv.write_text(json.dumps({
                "lessons": [{
                    "id": "L1", "repo": "sea-forge", "source": ".agents/LESSONS.md",
                    "heading": "## 2026-12-29: Real lesson", "summary": "x",
                    "check_type": "test", "test_file": "missing.test.ts",
                    "symbol_or_assertion": "nope", "command": "true",
                }],
            }))
            res = subprocess.run([
                "python3", str(HERE / "verify_lessons_inventory.py"),
                "--inventory", str(inv),
                "--allow-partial",
                "--sea-forge", str(root),
                "--domainforge", str(root / "no-df"),
                "--cognate-workbench", str(root / "no-wb"),
                "--horizon", str(root / "no-hz"),
            ], capture_output=True, text=True)
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("missing test/check file", res.stdout)
            self.assertIn("unmapped SEA-Forge lesson heading: ## 2026-12-30: Unmapped lesson", res.stdout)

    def test_verify_lessons_inventory_rejects_absent_repo_and_missing_source(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            (root / "ok.test.ts").write_text("test('real', () => {});\n")
            inv = root / "inv.json"
            inv.write_text(json.dumps({
                "lessons": [
                    {
                        "id": "L1", "repo": "sea-forge", "source": ".agents/LESSONS.md",
                        "heading": "## 2026-12-29: Missing", "summary": "x",
                        "check_type": "test", "test_file": "ok.test.ts",
                        "symbol_or_assertion": "real", "command": "true",
                    },
                    {
                        "id": "L2", "repo": "domainforge", "source": ".agents/lessons/a.md",
                        "heading": "a.md", "summary": "x",
                        "check_type": "test", "test_file": "ok.test.ts",
                        "symbol_or_assertion": "real", "command": "true",
                    },
                ],
            }))
            res = subprocess.run([
                "python3", str(HERE / "verify_lessons_inventory.py"),
                "--inventory", str(inv),
                "--sea-forge", str(root),
                "--domainforge", str(root / "absent-df"),
                "--cognate-workbench", str(root / "absent-wb"),
                "--horizon", str(root / "absent-hz"),
            ], capture_output=True, text=True)
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("missing canonical lesson source: sea-forge:.agents/LESSONS.md", res.stdout)
            self.assertIn("missing lesson source file sea-forge:.agents/LESSONS.md", res.stdout)
            self.assertIn("unavailable repository checkout: domainforge", res.stdout)


if __name__ == "__main__":
    unittest.main()
