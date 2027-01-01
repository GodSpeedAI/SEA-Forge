"""Every way in which evidence can be missing has to end in no. Run: python3 -m unittest discover -s .github/actions/verified-commit"""
import io
import contextlib
import json
import pathlib
import re
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import evidence as v  # noqa: E402

SHA, OLD = "a" * 40, "b" * 40
ACTIONS = {"slug": "github-actions"}


def run(name="gate", conclusion="success", sha=SHA, status="completed", at="2027-01-01T10:00:00Z", id=1, app=ACTIONS, title=None):
    return {"name": name, "conclusion": conclusion, "head_sha": sha, "status": status, "started_at": at, "id": id, "app": app, "html_url": f"https://x/{id}", "output": {"title": title}}


def bot(conclusion="success", sha=SHA, status="completed", title="Finished"):
    return run("CodeRabbit", conclusion, sha, status, app={"slug": "coderabbitai"}, title=title)


def thread(text, resolved=False):
    return {"isResolved": resolved, "path": "a.py", "comments": {"nodes": [{"body": text}]}}


class Hub(v.GitHub):
    """A GitHub that says what the test put into it."""

    def __init__(self, **say):
        super().__init__("o/r", "")
        self.say = {"list": {"merge": ["gate"], "publish": ["gate"], "owner": "boss", "release_files": ["CHANGELOG.md"]}, "runs": [run()], "suites": [], "statuses": [], "threads": [],
                    "compare": "identical", "files": ["src/a.py"], "approvals": [], "pr": {}, **say}

    def listed(self): return self.say["list"]
    def threads(self, number): return self.say["threads"]

    def ask(self, path, body=None):
        if isinstance(self.say["runs"], Exception): raise self.say["runs"]
        p = path.removeprefix("repos/o/r").lstrip("/").split("?")[0]
        if p == "": return {"default_branch": "main"}
        if p.startswith("compare/"): return {"status": self.say["compare"]}
        if p.endswith("/approvals"): return self.say["approvals"]
        if p.endswith("/check-runs"): return {"check_runs": self.say["runs"]}
        if p.endswith("/check-suites"): return {"check_suites": self.say["suites"]}
        if p.endswith("/statuses"): return self.say["statuses"]
        if p.endswith("/files"): return [{"filename": f} for f in self.say["files"]]
        if p.startswith("pulls/"):
            repo = {"full_name": "o/r"}
            return {"state": "open", "draft": False, "user": {"type": "User"}, "head": {"sha": SHA, "ref": "x", "repo": repo}, "base": {"repo": repo}, **self.say["pr"]}
        if p.startswith("commits/"): return {"sha": SHA}
        raise AssertionError(path)


class Publish(unittest.TestCase):
    def no(self, why, **say):
        with self.assertRaisesRegex(v.No, why): v.publish(Hub(**say), "v1")

    def test_yes_says_what_it_rests_on(self):
        got = v.publish(Hub(), "v1")
        self.assertEqual((got["commit"], got["checks"][0]["check"], got["checks"][0]["url"]), (SHA, "gate", "https://x/1"))

    def test_nothing_registered_yet(self): self.no("has no result", runs=[])
    def test_one_pending(self): self.no("not finished", runs=[run(status="in_progress", conclusion=None)])
    def test_run_again_and_not_finished(self): self.no("not finished", runs=[run(), run(status="queued", conclusion=None, id=2, at="2027-01-01T11:00:00Z")])
    def test_every_other_ending(self):
        for end in ("skipped", "cancelled", "neutral", "failure", "timed_out", "stale", "action_required", None): self.no("ended as", runs=[run(conclusion=end)])
    def test_one_of_the_list_is_missing(self): self.no("'lint' has no result", list={"publish": ["gate", "lint"]})
    def test_passed_on_another_commit(self): self.no("has no result", runs=[run(sha=OLD)])
    def test_another_app_of_the_same_name(self): self.no("has no result", runs=[run(app={"slug": "somebody"})])
    def test_passed_and_then_failed(self): self.no("ended as failure", runs=[run(), run(conclusion="failure", id=2, at="2027-01-01T11:00:00Z")])
    def test_not_on_main(self):
        for where in ("ahead", "diverged"): self.no("not on main", compare=where)
    def test_no_list(self):
        for listed in ({}, {"publish": []}, {"publish": "gate"}, {"merge": ["gate"]}, {"publish": [""]}): self.no("names no checks", list=listed)
    def test_github_cannot_be_reached(self): self.no("could not be read", runs=v.No("GitHub could not be read: TimeoutError"))

    def test_an_error_on_the_wire_is_no(self):
        for broken in (TimeoutError(), OSError("down")):
            with unittest.mock.patch("urllib.request.urlopen", side_effect=broken), self.assertRaises(v.No): v.publish(v.GitHub("o/r", ""), "v1")
        with unittest.mock.patch("urllib.request.urlopen", return_value=contextlib.nullcontext(io.BytesIO(b"<html>"))), self.assertRaises(v.No): v.publish(v.GitHub("o/r", ""), "v1")


class Pending(unittest.TestCase):
    def ask(self, *merged):
        h = Hub()
        h.every = lambda path, key=None: [{"number": i, "pull_request": {"merged_at": m}} for i, m in enumerate(merged)]
        h.get = lambda path: {"merge_commit_sha": OLD}
        return v.pending(h)

    def test_only_a_merged_one_counts(self):
        self.assertIsNone(self.ask()); self.assertIsNone(self.ask(None))
        self.assertEqual(self.ask(None, "2027-01-01"), OLD)
        with self.assertRaisesRegex(v.No, "more than one"): self.ask("a", "b")


class Override(unittest.TestCase):
    yes = [{"state": "approved", "user": {"login": "boss"}, "environments": [{"name": "release-override"}]}]

    def ask(self, approvals, reason="the runner is down today"): h = Hub(approvals=approvals); return v.overridden(h, "v1", reason, "7", h.listed())
    def test_the_owner_with_a_reason(self): self.assertEqual(self.ask(self.yes)["overridden"]["by"], "boss")

    def test_nobody_else_and_nothing_less(self):
        for change in ({"state": "rejected"}, {"user": {"login": "agent"}}, {"environments": [{"name": "other"}]}):
            with self.assertRaises(v.No): self.ask([{**self.yes[0], **change}])
        for reason in ("", "because"):
            with self.assertRaises(v.No): self.ask(self.yes, reason)
        with self.assertRaises(v.No): self.ask([])


class Merge(unittest.TestCase):
    def no(self, why, **say):
        with self.assertRaisesRegex(v.No, why): v.merge(Hub(**say), 1)

    def test_checked_and_reviewed(self): self.assertEqual(v.merge(Hub(runs=[run(), bot()]), 1)["review"]["by"], "CodeRabbit")
    def test_no_review(self): self.no("has not looked at it")
    def test_a_review_that_did_not_take_place(self):
        self.no("Review rate limited", runs=[run(), bot("neutral", title="Review rate limited")])
        self.no("no finished review", runs=[run(), bot("skipped")])
        self.no("no finished review", runs=[run(), bot(None, status="queued")])
    def test_a_stale_review(self): self.no("no finished review", runs=[run(), bot(sha=OLD)])
    def test_open_severe_comment(self):
        for text in ("🟠 Major", "**Critical**", "[P1] broken"): self.no("is open", runs=[run(), bot()], threads=[thread(text)])
    def test_minor_or_resolved_comment_may_stay(self): v.merge(Hub(runs=[run(), bot()], threads=[thread("🟡 Minor"), thread("🟠 Major", True)]), 1)

    def test_another_reviewer_has_to_say_where(self):
        said = {"context": "independent-review", "state": "success", "target_url": "https://x/review"}
        self.assertEqual(v.merge(Hub(statuses=[said]), 1)["review"]["url"], "https://x/review")
        self.no("no finished review", statuses=[{**said, "target_url": None}])
        self.no("no finished review", statuses=[{**said, "state": "failure"}, said])

    def test_something_else_failed_or_still_runs(self):
        self.no("ended as failure", runs=[run(), bot(), run("extra", "failure")])
        self.no("not finished", runs=[run(), bot(), run("extra", None, status="queued")])
        self.no("has not finished", runs=[run(), bot()], suites=[{"app": ACTIONS, "status": "queued"}])
    def test_closed_or_draft(self):
        self.no("not open", pr={"draft": True}); self.no("not open", pr={"state": "closed"})

    def test_only_a_real_release_change_needs_no_review(self):
        repo = {"full_name": "o/r"}
        release = {"user": {"type": "Bot"}, "head": {"sha": SHA, "ref": "release-please--branches--main", "repo": repo}}
        self.assertEqual(v.merge(Hub(pr=release, files=["CHANGELOG.md"]), 1)["review"]["by"], "nobody")
        self.no("no finished review", pr=release, files=["CHANGELOG.md", "src/a.py"])
        self.no("no finished review", pr=release, files=[])
        self.no("no finished review", pr={**release, "user": {"type": "User"}}, files=["CHANGELOG.md"])
        self.no("no finished review", pr={**release, "head": {**release["head"], "repo": {"full_name": "other/r"}}}, files=["CHANGELOG.md"])


ASK = {"uses": "GodSpeedAI/SEA-Forge/.github/actions/verified-commit@" + "c" * 40}
PUB = {"run": "gh release create v1"}


class Workflows(unittest.TestCase):
    def bad(self, jobs): return v.unguarded("w.yml", {"jobs": jobs})

    def test_guarded(self):
        self.assertEqual(self.bad({"e": {"steps": [ASK]}, "p": {"needs": "e", "steps": [PUB]}, "own": {"steps": [ASK, PUB]}, "b": {"steps": [{"run": "make\n# npm publish\nnpm publish --dry-run"}]}}), [])
        self.assertEqual(self.bad({"e": {"steps": [ASK]}, "p": {"needs": ["e"], "if": "!cancelled() && needs.e.result == 'success'", "steps": [PUB]}}), [])

    def test_ways_round_it(self):
        for jobs in ({"p": {"steps": [PUB]}}, {"e": {"steps": [ASK]}, "p": {"steps": [PUB]}}, {"p": {"steps": [PUB, ASK]}},
                     {"e": {"steps": [ASK]}, "p": {"needs": "e", "if": "always()", "steps": [PUB]}},
                     {"e": {"continue-on-error": True, "steps": [ASK]}, "p": {"needs": "e", "steps": [PUB]}},
                     {"e": {"steps": [{**ASK, "if": "false"}]}, "p": {"needs": "e", "steps": [PUB]}},
                     {"e": {"steps": [{"uses": ASK["uses"].split("@")[0] + "@main"}]}, "p": {"needs": "e", "steps": [PUB]}}):
            self.assertEqual(len(self.bad(jobs)), 1, jobs)

    def test_what_a_job_may_do_counts_and_not_only_what_it_says(self):
        for job in ({"steps": [{"run": "./scripts/go.sh", "env": {"CARGO_REGISTRY_TOKEN": "x"}}]}, {"env": {"NPM_TOKEN": "x"}, "steps": [{"run": "./go.sh"}]},
                    {"permissions": {"contents": "write"}, "steps": [{"run": "./go.sh"}]}, {"permissions": {"id-token": "write"}, "steps": []}, {"permissions": "write-all", "steps": []}):
            self.assertEqual(len(self.bad({"p": job})), 1, job)
            self.assertEqual(self.bad({"e": {"steps": [ASK]}, "p": {**job, "needs": "e"}}), [], job)
        self.assertEqual(len(v.unguarded("w.yml", {"permissions": {"contents": "write"}, "jobs": {"p": {"steps": [{"run": "./go.sh"}]}}})), 1)

    def test_no_workflow_merges_by_itself(self):
        for step in ({"run": "gh pr merge 1 --squash"}, {"uses": "peter-evans/enable-pull-request-automerge@v3"}):
            self.assertEqual(len(self.bad({"e": {"steps": [ASK]}, "p": {"needs": "e", "steps": [step]}})), 1, step)

    def test_images_for_tests(self):
        job = {"permissions": {"packages": "write"}, "steps": [{"run": "./push.sh"}]}
        self.assertEqual(v.unguarded("w.yml", {"jobs": {"p": job}}, True), [])
        self.assertEqual(len(v.unguarded("w.yml", {"jobs": {"p": {**job, "permissions": {"packages": "write", "contents": "write"}}}}, True)), 1)

    def test_a_run_for_main_is_never_dropped(self):
        def bad(group, on="push", name="gate"): return v.dropped("w.yml", {"on": {on: {}}, "concurrency": {"group": group}, "jobs": {"g": {"name": name}}}, ["gate"])
        self.assertEqual(len(bad("ci-${{ github.ref }}")), 1)
        self.assertEqual(bad("ci-${{ github.event_name == 'push' && github.sha || github.ref }}") + bad("ci-${{ github.ref }}", on="pull_request") + bad("x", name="other"), [])
        self.assertEqual(len(v.dropped("w.yml", {True: ["push"], "concurrency": "ci", "jobs": {"gate": {}}}, ["gate"])), 1)

    def test_nothing_to_release_is_no_yes(self):
        e = {"steps": [{**ASK, "with": {"pending-release": "${{ inputs.tag == '' }}"}}]}
        self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "steps": [PUB]}})), 1)
        self.assertEqual(len(self.bad({"e": {"steps": [*e["steps"], PUB]}})), 1)
        self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "if": "needs.e.outputs.commit != '' || inputs.force", "steps": [PUB]}})), 1)
        self.assertEqual(self.bad({"e": e, "p": {"needs": "e", "if": "needs.e.outputs.commit != ''", "steps": [PUB]}}), [])

    def test_what_counts_as_publishing(self):
        for step in ({"run": "cargo publish -p x"}, {"run": "npm publish"}, {"uses": "pypa/gh-action-pypi-publish@v1"}, {"uses": "googleapis/release-please-action@v4"},
                     {"run": "gh release edit v1 --prerelease=false"}, {"uses": "PyO3/maturin-action@v1", "with": {"command": "upload"}}):
            self.assertEqual(len(self.bad({"p": {"steps": [step]}})), 1, step)
        self.assertEqual(self.bad({"p": {"steps": [{"uses": "googleapis/release-please-action@v4", "with": {"skip-github-release": True}}, {"uses": "PyO3/maturin-action@v1", "with": {"command": "build"}}]}}), [])


class Command(unittest.TestCase):
    def test_the_actions_run_a_file_that_is_there(self):
        here = pathlib.Path(__file__).parent
        for action in (here, here.parent / "release-guard"):
            for name in re.findall(r"\$GITHUB_ACTION_PATH/(\S+?\.py)", (action / "action.yml").read_text()): self.assertTrue((action / name).resolve().is_file(), name)

    def test_exit_codes_and_record(self):
        with tempfile.TemporaryDirectory() as d, unittest.mock.patch.object(v, "GitHub", lambda *_: Hub()), contextlib.redirect_stdout(io.StringIO()):
            out = pathlib.Path(d, "e.json")
            self.assertEqual(v.main(["publish", "--repo", "o/r", "--ref", "v1", "--out", str(out)]), 0)
            self.assertEqual(json.loads(out.read_text())["commit"], SHA)
        with unittest.mock.patch.object(v, "GitHub", lambda *_: Hub(runs=[])), contextlib.redirect_stdout(io.StringIO()) as said:
            self.assertEqual(v.main(["publish", "--repo", "o/r", "--ref", "v1"]), 1)
            self.assertIn("NO:", said.getvalue())


if __name__ == "__main__":
    unittest.main()
