"""Every way in which evidence can be missing has to end in no. Run: python3 -m unittest discover -s .github/actions/verified-commit"""
import io
import contextlib
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import evidence as v  # noqa: E402

SHA, OLD = "a" * 40, "b" * 40


def run(name="gate", conclusion="success", sha=SHA, status="completed", id=1, number=1, attempt=1, file="ci.yml", event=None, branch="main", jobs=None):
    """A run of a workflow with one job of that name."""
    job = {"name": name, "conclusion": conclusion, "status": status, "html_url": f"https://x/{id}"}
    return {"id": id, "run_number": number, "run_attempt": attempt, "created_at": "2027-01-01T10:00:00Z", "path": f".github/workflows/{file}", "event": event, "head_branch": branch, "head_sha": sha,
            "status": status, "conclusion": conclusion, "jobs": [job] if jobs is None else jobs}


def check(name, conclusion="success", sha=SHA, status="completed", app="somebody", title=None):
    return {"name": name, "conclusion": conclusion, "head_sha": sha, "status": status, "started_at": "2027-01-01T10:00:00Z", "id": 1, "app": {"slug": app}, "html_url": "https://x/c", "details_url": "https://x/o/r/pull/1?scope=1", "output": {"title": title}}


def bot(conclusion="success", sha=SHA, status="completed", title="Finished"):
    return check("CodeRabbit", conclusion, sha, status, "coderabbitai", title)


CHANGE = [{"filename": "src/a.py", "status": "modified", "patch": "@@ -1 +1 @@\n-a\n+b"}]
RELEASE = [{"filename": ".github/release-please-manifest.json", "status": "modified", "patch": '@@ -1 +1 @@\n-{".": "1.2.3"}\n+{".": "1.3.0"}'},
           {"filename": "CHANGELOG.md", "status": "modified", "patch": "@@ -1 +1,2 @@\n+## 1.3.0\n+* anything"},
           {"filename": "Cargo.toml", "status": "modified", "patch": '@@ -3 +3 @@\n [package]\n-version = "1.2.3" # x\n+version = "1.3.0" # x'}]


def thread(text, resolved=False, **more):
    return {"where": "a.py", "open": not resolved, "more": False, "body": text, "createdAt": "2027-01-01T11:00:00Z", "author": {"login": "coderabbitai"}, **more}


class Hub(v.GitHub):
    """A GitHub that says what the test put into it."""

    def __init__(self, **say):
        super().__init__("o/r", "")
        self.say = {"list": {"merge": {"ci.yml": ["gate"]}, "publish": {"ci.yml": ["gate"]}, "owner": "boss"}, "runs": [run()], "checks": [], "event": "push", "statuses": [], "threads": [],
                    "compare": "identical", "files": CHANGE, "others": [], "events": [], "approvals": [], "pr": {}, **say}

    def listed(self): return self.say["list"]
    def texts(self, number): return self.say["threads"]

    def ask(self, path, body=None):
        if isinstance(self.say["runs"], Exception): raise self.say["runs"]
        p = path.removeprefix("repos/o/r").lstrip("/").split("?")[0]
        if p == "": return {"default_branch": "main"}
        if p.startswith("compare/"): return {"status": self.say["compare"]}
        if p.endswith("/approvals"): return self.say["approvals"]
        if p == "actions/runs": return {"workflow_runs": [{**r, "event": r["event"] or self.say["event"]} for r in self.say["runs"]]}
        if p.endswith("/jobs"): return {"jobs": next(r["jobs"] for r in self.say["runs"] if str(r["id"]) == p.split("/")[2])}
        if p.endswith("/check-runs"): return {"check_runs": self.say["checks"]}
        if p.endswith("/statuses"): return self.say.get("said", {}).get(p.split("/")[1]) or (self.say["statuses"] if SHA in p else [])
        if p.endswith("/commits"): return [{"sha": c} for c in [*self.say.get("said", {}), SHA]]
        if p.endswith("/files"): return self.say["files"]
        if p == "pulls": return self.say["others"]
        if p.endswith("/events"): return self.say["events"]
        if p.startswith("pulls/"):
            repo = {"full_name": "o/r"}
            return {"state": "open", "draft": False, "user": {"type": "User"}, "head": {"sha": SHA, "ref": "main", "repo": repo}, "base": {"ref": "main", "repo": repo}, **self.say["pr"]}
        if p.startswith("commits/"): return {"sha": SHA}
        raise AssertionError(path)


class Publish(unittest.TestCase):
    def no(self, why, **say):
        with self.assertRaisesRegex(v.No, why): v.publish(Hub(**say), "v1")

    def test_yes_says_what_it_rests_on(self):
        got = v.publish(Hub(), "v1")
        self.assertEqual((got["commit"], got["checks"][0]["check"], got["checks"][0]["url"]), (SHA, "gate", "https://x/1"))

    def test_nothing_has_run_yet(self): self.no("has not run", runs=[])
    def test_one_pending(self): self.no("not finished", runs=[run(status="in_progress", conclusion=None)])
    def test_run_again_and_not_finished(self): self.no("not finished", runs=[run(), run(status="queued", conclusion=None, id=2, number=2)])
    def test_every_other_ending(self):
        for end in ("skipped", "cancelled", "neutral", "failure", "timed_out", "stale", "action_required", None): self.no("ended as", runs=[run(conclusion=end)])
    def test_one_of_the_list_is_missing(self): self.no("'lint' has no result", list={"publish": {"ci.yml": ["gate", "lint"]}})
    def test_passed_on_another_commit(self): self.no("has not run", runs=[run(sha=OLD)])
    def test_passed_and_then_failed(self):
        self.no("ended as failure", runs=[run(), run(conclusion="failure", id=2, number=2)])
        self.no("ended as failure", runs=[run(conclusion="failure", attempt=2), run(id=9)])

    def test_the_name_alone_proves_nothing(self):
        """Another workflow, a branch, a pull request or an app can use the name of a check. None of them is the check."""
        for other in ({"file": "mine.yml"}, {"event": "workflow_dispatch"}, {"event": "pull_request"}, {"branch": "side"}):
            self.no("has not run", runs=[run(**other)])
            self.no("ended as failure", runs=[run(conclusion="failure"), run(id=9, number=9, **other)])
        self.no("has not run", runs=[], checks=[check("gate", app="github-actions"), check("gate")])

    def test_two_jobs_of_one_name_both_count(self):
        good, bad = run()["jobs"][0], run(conclusion="failure")["jobs"][0]
        for jobs in ([good, bad], [bad, good]): self.no("ended as failure", runs=[run(jobs=jobs)])
    def test_not_on_main(self):
        for where in ("ahead", "diverged"): self.no("not on main", compare=where)
    def test_no_list(self):
        for listed in ({}, {"publish": {}}, {"publish": ["gate"]}, {"publish": {"ci.yml": []}}, {"publish": {"ci.yml": "gate"}}, {"merge": {"ci.yml": ["gate"]}}, {"publish": {"ci.yml": [""]}}, {"publish": {"../ci.yml": ["gate"]}}):
            self.no("names no checks", list=listed)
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

    def ask(self, approvals, reason="the runner is down today", **say): h = Hub(approvals=approvals, **say); return v.overridden(h, "v1", reason, "7", h.listed())
    def test_the_owner_with_a_reason(self): self.assertEqual(self.ask(self.yes)["overridden"]["by"], "boss")

    def test_it_says_what_was_missing_and_never_leaves_main(self):
        self.assertIn("ended as failure", self.ask(self.yes, runs=[run(conclusion="failure")])["missing"])
        with self.assertRaisesRegex(v.No, "not on main"): self.ask(self.yes, compare="ahead")

    def test_nobody_else_and_nothing_less(self):
        for change in ({"state": "rejected"}, {"user": {"login": "agent"}}, {"environments": [{"name": "other"}]}):
            with self.assertRaises(v.No): self.ask([{**self.yes[0], **change}])
        for reason in ("", "because"):
            with self.assertRaises(v.No): self.ask(self.yes, reason)
        with self.assertRaises(v.No): self.ask([])


class Merge(unittest.TestCase):
    def no(self, why, **say):
        with self.assertRaisesRegex(v.No, why): v.merge(Hub(**{"event": "pull_request", **say}), 1)

    def yes(self, **say): return v.merge(Hub(**{"event": "pull_request", **say}), 1)["review"]

    def test_checked_and_reviewed(self): self.assertEqual(self.yes(checks=[bot()])["by"], "CodeRabbit")
    def test_a_run_for_something_else_is_not_its_check(self): self.no("has not run", event="push", checks=[bot()])
    def test_another_pull_request_cannot_lend_its_runs(self):
        twin = {"number": 2, "head": {"sha": SHA}, "base": {"ref": "side"}}
        self.no("has the same commit", checks=[bot()], others=[twin])
        self.yes(checks=[bot()], others=[{**twin, "head": {"sha": OLD}}, {**twin, "number": 1}])
        self.no("has not run", checks=[bot()], events=[{"event": "base_ref_changed", "created_at": "2027-01-01T11:00:00Z"}])
        self.no("has not run", checks=[bot()], events=[{"event": "automatic_base_change_succeeded", "created_at": "2027-01-01T11:00:00Z"}])
        self.yes(checks=[bot()], events=[{"event": "base_ref_changed", "created_at": "2027-01-01T09:00:00Z"}])
        self.no("has not run", checks=[bot()], runs=[run(branch="side")])
        repo = {"full_name": "o/r"}
        self.no("only a branch", pr={"base": {"ref": "side", "repo": repo}}); self.no("only a branch", pr={"head": {"sha": SHA, "ref": "main", "repo": {"full_name": "other/r"}}})

    def test_what_changes_the_checks_needs_more_than_the_bot(self):
        said = {"context": "independent-review", "state": "success", "created_at": "2027-01-01T12:00:00Z", "target_url": "https://x/o/r/pull/1#c", "creator": {"login": "boss"}}
        for name in (".github/workflows/ci.yml", ".github/actions/a/b.py", ".github/release-evidence.json"):
            for file in ({"filename": name}, {"filename": "gone", "previous_filename": name}):
                self.no("changes what checks it", checks=[bot()], files=[file])
                self.assertEqual(self.yes(checks=[bot()], files=[file], statuses=[said])["by"], "independent-review")

    def test_no_review(self): self.no("has not looked at it")
    def test_a_review_that_did_not_take_place(self):
        self.no("Review rate limited", checks=[bot("neutral", title="Review rate limited")])
        self.no("no finished review", checks=[bot("skipped")])
        self.no("no finished review", checks=[bot(None, status="queued")])
        self.no("no finished review", checks=[check("CodeRabbit", app="github-actions")])
    def test_a_stale_review(self): self.no("no finished review", checks=[bot(sha=OLD)])
    def test_open_severe_comment(self):
        for text in ("🟠 Major", "**Critical**", "[P1] broken"): self.no("is open", checks=[bot()], threads=[thread(text)])
    def test_a_minor_comment_may_stay(self): self.yes(checks=[bot()], threads=[thread("🟡 Minor"), thread("🟡 Minor", True)])
    def test_a_closed_severe_comment_needs_another_review(self):
        said = {"context": "independent-review", "state": "success", "created_at": "2027-01-01T12:00:00Z", "target_url": "https://x/o/r/pull/1#c", "creator": {"login": "boss"}}
        self.no("critical or major was found", checks=[bot()], threads=[thread("🟠 Major", True)])
        self.assertEqual(self.yes(checks=[bot()], threads=[thread("🟠 Major", True)], statuses=[said])["by"], "independent-review")

    def test_what_the_bot_said_about_another_pull_request_does_not_count(self):
        for link in ("https://x/o/r/pull/2", "https://x/o/r/pull/11", "https://x/o/other/pull/1", "https://x/o/r/pull/2?of=/o/r/pull/1", "", None):
            self.no("no finished review|has not looked at it", checks=[{**bot(), "details_url": link}])
        for link in ("https://x/o/r/pull/1", "https://x/stack/O/R/pull/1#a"): self.yes(checks=[{**bot(), "details_url": link}])
        later = {"events": [{"event": "base_ref_changed", "created_at": "2027-01-01T11:00:00Z"}], "runs": [{**run(), "created_at": "2027-01-01T12:00:00Z"}]}
        self.no("no finished review|has not looked at it", checks=[bot()], **later)
        self.yes(checks=[{**bot(), "started_at": "2027-01-01T12:00:00Z"}], **later)

    def test_after_three_rounds_the_cause_has_to_be_named_and_guarded(self):
        no = {"context": "independent-review", "state": "failure", "created_at": "2027-01-01T11:30:00Z", "creator": {"login": "boss"}}; yes = {**no, "state": "success", "created_at": "2027-01-01T12:00:00Z", "target_url": "https://x/o/r/pull/1#c"}
        on = lambda c, **more: thread("🔴 Critical", True, originalCommit={"oid": c}, **more)
        told = "Text\n\n## Root cause\n- **Class:** a yes meant for one thing counts for another\n- **Allowed by:** it was looked up by commit only\n- **Made impossible by:** one place that binds it\n- **Guard:** `tests/test_bound.py`\n\n## More\n"
        guard = [*CHANGE, {"filename": "tests/test_bound.py", "status": "added", "patch": "@@ -0,0 +1 @@\n+a"}]
        two = {"threads": [on("c1"), on("c1"), on("c2")], "statuses": [yes]}
        self.yes(**two)
        # A finding of the bot on a third commit, or a no of the owner's account, also one that was followed by a yes.
        for three in ({**two, "threads": [*two["threads"], on("c3")]}, {**two, "threads": [*two["threads"], on("c3", body="nit", editor={"login": "agent"})]},
                      {**two, "threads": [*two["threads"], {"state": "CHANGES_REQUESTED", "submittedAt": "2027-01-01T11:00:00Z", "commit": {"oid": "c3"}}]}, {**two, "said": {"c3": [yes, no]}}, {**two, "statuses": [yes, no]}, {"statuses": [yes], "said": {"c1": [no], "c2": [no], "c3": [no]}}):
            self.no("Stop repairing one finding at a time", **three)
            self.no("Stop repairing", pr={"body": told}, **three)  # the check it names is not in the change
            self.no("missing: Guard", pr={"body": told.replace("Guard", "Later")}, files=guard, **three)
            self.no("name a test or check", pr={"body": told.replace("tests/test_bound.py", "src/a.py")}, files=guard, **three)
            self.no("name a test or check", pr={"body": told}, files=[*CHANGE, {**guard[1], "status": "removed"}], **three)
            self.assertEqual(v.merge(Hub(event="pull_request", pr={"body": told}, files=guard, **three), 1)["root_cause"]["guards"], ["tests/test_bound.py"])
        self.yes(**{**two, "said": {"c3": [{**no, "creator": {"login": "agent"}}]}})

    def test_a_no_does_not_go_with_the_commits_it_was_said_about(self):
        yes = {"context": "independent-review", "state": "success", "created_at": "2027-01-01T12:00:00Z", "target_url": "https://x/o/r/pull/1#c", "creator": {"login": "boss"}}
        pushed = lambda at: {"events": [{"event": "head_ref_force_pushed", "created_at": f"2027-01-01T{at}:00:00Z"}], "checks": [bot()]}
        self.no("earlier commits were replaced", **pushed("11")); self.no("earlier commits were replaced", statuses=[yes], **pushed("13"))
        self.assertEqual(self.yes(statuses=[yes], **pushed("11"))["by"], "independent-review")
        release = {"files": RELEASE, "runs": [run(branch="release-please--branches--main")], "pr": {"user": {"type": "Bot"}, "head": {"sha": SHA, "ref": "release-please--branches--main", "repo": {"full_name": "o/r"}}}}
        self.assertEqual(self.yes(**release, **pushed("11"))["by"], "nobody")
        self.no("more commits than can be read", pr={"commits": 251}, checks=[bot()], statuses=[yes])

    def test_the_owners_no_stands_whatever_the_bot_says(self):
        said = {"context": "independent-review", "state": "failure", "description": "critical", "created_at": "2027-01-01T12:00:00Z", "target_url": "https://x/o/r/pull/1#c", "creator": {"login": "boss"}}
        release = {"files": RELEASE, "runs": [run(branch="release-please--branches--main")], "pr": {"user": {"type": "Bot"}, "head": {"sha": SHA, "ref": "release-please--branches--main", "repo": {"full_name": "o/r"}}}}
        self.assertEqual(self.yes(**release)["by"], "nobody")
        for state in ("failure", "error", "pending"):
            for more in ({"checks": [bot()]}, release): self.no("says no", statuses=[{**said, "state": state, "created_at": "2027-01-01T13:00:00Z"}, {**said, "state": "success"}], **more)
        self.yes(checks=[bot()], statuses=[{**said, "state": "success", "created_at": "2027-01-01T13:00:00Z"}, said])
        self.yes(checks=[bot()], statuses=[{**said, "creator": {"login": "agent"}}])

    def test_another_reviewer_speaks_through_the_owner_and_says_where(self):
        said = {"context": "independent-review", "state": "success", "created_at": "2027-01-01T12:00:00Z", "target_url": "https://x/o/r/pull/1#c", "creator": {"login": "boss"}}
        self.assertEqual(self.yes(statuses=[said])["url"], "https://x/o/r/pull/1#c")
        for other in ({"target_url": None}, {"creator": {"login": "github-actions[bot]"}}, {"creator": None}): self.no("no finished review", statuses=[{**said, **other}])
        self.no("says no", statuses=[{**said, "state": "failure"}, said])
        self.no("no finished review", statuses=[{**said, "creator": None}], list={"merge": {"ci.yml": ["gate"]}})

    def test_something_else_failed_or_still_runs(self):
        for end in ("failure", "cancelled", "timed_out"):
            self.no("ended as", runs=[run(), run("extra", end, id=2, file="extra.yml")], checks=[bot()])
            self.no("ended as", checks=[bot(), check("extra", end)])
        self.no("not finished", runs=[run(), run("extra", None, id=2, file="extra.yml", status="queued")], checks=[bot()])
        self.no("not finished", checks=[bot(), check("extra", None, status="queued")])
        self.yes(runs=[run(), run("extra", "failure", id=2, file="extra.yml"), run("extra", id=3, number=2, file="extra.yml")], checks=[bot()])
    def test_closed_or_draft(self):
        self.no("not open", pr={"draft": True}); self.no("not open", pr={"state": "closed"})

    def test_only_a_real_release_change_needs_no_review(self):
        repo = {"full_name": "o/r"}
        release = {"user": {"type": "Bot"}, "head": {"sha": SHA, "ref": "release-please--branches--main", "repo": repo}}
        say = {"runs": [run(branch="release-please--branches--main")]}
        self.assertEqual(self.yes(pr=release, files=RELEASE, **say)["by"], "nobody")
        for pr in ({"user": {"type": "User"}}, {"head": {**release["head"], "ref": "x"}}): self.no("no finished review", pr={**release, **pr}, files=RELEASE, runs=[run(branch=(pr.get("head") or release["head"])["ref"])])
        toml = RELEASE[2]
        for files in ([], RELEASE[1:], RELEASE + CHANGE, *([*RELEASE[:2], {**toml, **change}] for change in (
                {"status": "added"}, {"status": "renamed"}, {"patch": None},  # no patch: too large, or not text
                {"patch": toml["patch"] + '\n+evil = { git = "https://x/evil" }'},
                {"patch": toml["patch"].replace("+version", "+versions")},
                {"patch": toml["patch"].replace("1.3.0", "6.6.6")}, *({"patch": toml["patch"] + end + "fn evil() {}"} for end in "\f\r\v\x1c\x85\u2028"),
                {"patch": "@@ -1,3 +1,3 @@\n-authorize()?;\n effect();\n+authorize()?;\n log();"},  # moved
                {"patch": "@@ -1 +1 @@\n-authorize()?;\n+authorize()?;"}, {"patch": toml["patch"] + "\n@@ -9,2 +9,1 @@\n-authorize()?;\n effect();"},
                {"patch": "@@ -1,2 +1,2 @@\n-a 1.2.3\n-b 1.2.3\n+b 1.3.0\n+a 1.3.0"},
                {"status": "renamed", "filename": "docs/CHANGELOG.md", "previous_filename": "tests/security.rs"},
                {"patch": '@@ -9 +9 @@\n-serde = "1.0.1"\n+serde = "1.0.2"'}))):
            self.no("no finished review", pr=release, files=files, **say)
        self.no("changes what checks it", pr=release, files=[*RELEASE, {**toml, "filename": ".github/workflows/ci.yml"}], **say)


ASK = {"uses": "GodSpeedAI/SEA-Forge/.github/actions/verified-commit@" + "c" * 40}
PUB = {"run": "gh release create v1"}


class Workflows(unittest.TestCase):
    def bad(self, jobs, **doc): return v.unguarded("w.yml", {"permissions": {"contents": "read"}, "jobs": jobs, **doc})

    def test_guarded(self):
        self.assertEqual(self.bad({"e": {"steps": [ASK]}, "p": {"needs": "e", "steps": [PUB]}, "own": {"steps": [ASK, PUB]}, "b": {"permissions": {"contents": "read"}, "steps": [{"run": "make\n# npm publish\nnpm publish --dry-run"}]}}), [])
        self.assertEqual(self.bad({"e": {"steps": [ASK]}, "p": {"needs": ["e"], "if": "!cancelled() && needs.e.result == 'success'", "steps": [PUB]}}), [])

    def test_ways_round_it(self):
        for jobs in ({"p": {"steps": [PUB]}}, {"e": {"steps": [ASK]}, "p": {"steps": [PUB]}}, {"p": {"steps": [PUB, ASK]}},
                     {"e": {"steps": [ASK]}, "p": {"needs": "e", "if": "always()", "steps": [PUB]}},
                     {"e": {"continue-on-error": True, "steps": [ASK]}, "p": {"needs": "e", "steps": [PUB]}},
                     {"e": {"steps": [{**ASK, "if": "false"}]}, "p": {"needs": "e", "steps": [PUB]}},
                     {"e": {"steps": [{"uses": ASK["uses"].split("@")[0] + "@main"}]}, "p": {"needs": "e", "steps": [PUB]}}):
            self.assertEqual(len(self.bad(jobs)), 1, jobs)

    def test_a_step_that_runs_whatever_happened_runs_after_a_no(self):
        for said in ("always()", "${{ !cancelled() }}", "failure()", "!success()", "success() || inputs.x", "Always()", "always ( )"): self.assertEqual(len(self.bad({"p": {"steps": [ASK, {**PUB, "if": said}]}})), 1, said)

    def test_it_is_asked_before_anything_else(self):
        go, out = {"run": "./release.sh"}, {"uses": "actions/checkout@v4"}
        for steps, bad in (([go, ASK], 1), ([out, go, ASK], 1), ([ASK, go], 0), ([out, ASK, go], 0)): self.assertEqual(len(self.bad({"p": {"permissions": {"contents": "write"}, "steps": steps}})), bad, steps)

    def test_the_commit_that_is_judged_does_not_bring_its_own_judge(self):
        own, out = {"uses": "./.github/actions/verified-commit"}, {"uses": "actions/checkout@v4"}
        for before, bad in (([out], 0), ([{**out, "with": {"persist-credentials": False}}], 0), ([{**out, "with": {"ref": "${{ inputs.tag }}"}}], 1), ([{**out, "with": {"repository": "a/b"}}], 1), ([{**out, "with": {"Ref": "${{ inputs.tag }}"}}], 1), ([{**out, "with": {"something": "new"}}], 1), ([out, {"run": "./x.sh"}], 1)):
            self.assertEqual(len(self.bad({"p": {"steps": [*before, own, PUB]}})), bad, before)
            self.assertEqual(len(self.bad({"e": {"steps": [*before, own]}, "p": {"needs": "e", "steps": [PUB]}})), bad, before)
        self.assertEqual(self.bad({"p": {"steps": [{**out, "with": {"ref": "${{ inputs.tag }}"}}, ASK, PUB]}}), [])

    def test_what_is_handed_on(self):
        self.assertEqual(len(self.bad({"p": {"container": {"env": {"T": "${{ secrets.X }}"}}, "steps": [{"run": "./go.sh"}]}})), 1)
        go = {"steps": [{"run": "./go.sh"}]}
        self.assertEqual(self.bad({"p": go}), [])
        self.assertEqual(len(self.bad({"p": go}, env={"KEY": "${{ secrets.ANYTHING }}"})), 1)
        self.assertEqual(len(self.bad({"p": go}, permissions=None)), 1)
        self.assertEqual(self.bad({"p": go}, env={"T": "${{ secrets.GITHUB_TOKEN }}"}), [])
        for job in ({"uses": "other/r/.github/workflows/x.yml@v1", "secrets": "inherit"}, {"uses": "other/r/.github/workflows/x.yml@v1", "permissions": {"contents": "write"}}): self.assertEqual(len(self.bad({"p": job})), 1, job)
        self.assertEqual(self.bad({"p": {"uses": "./.github/workflows/x.yml", "secrets": "inherit"}}), [])
        for env in ("${{ secrets.RELEASE_PLEASE_TOKEN }}", "${{ secrets['X'] }}", "${{ toJSON(secrets) }}", "${{ join(secrets.*) }}"): self.assertEqual(len(self.bad({"p": {"steps": [{"run": "./go.sh", "env": {"T": env}}]}})), 1, env)

    def test_what_a_job_may_do_counts_and_not_only_what_it_says(self):
        for job in ({"steps": [{"run": "./scripts/go.sh", "env": {"CARGO_REGISTRY_TOKEN": "${{ secrets.X }}"}}]}, {"env": {"NPM_TOKEN": "${{ secrets.X }}"}, "steps": [{"run": "./go.sh"}]},
                    {"permissions": {"contents": "write"}, "steps": [{"run": "./go.sh"}]}, {"permissions": {"id-token": "write"}, "steps": []}, {"permissions": "write-all", "steps": []}):
            self.assertEqual(len(self.bad({"p": job})), 1, job)
            self.assertEqual(self.bad({"e": {"steps": [ASK]}, "p": {**job, "needs": "e"}}), [], job)
        self.assertEqual(len(v.unguarded("w.yml", {"permissions": {"contents": "write"}, "jobs": {"p": {"steps": [{"run": "./go.sh"}]}}})), 1)

    def test_a_condition_has_to_demand_it(self):
        yes, e = "needs.e.result == 'success'", {"steps": [ASK]}
        for said in ("Always()", "always( )", "!success()", "success() || inputs.x", f"always() && ${{{{ {yes} }}}}", f"${{{{ always() && {yes} }}}}\n", f" ${{{{ always() && {yes} }}}}"):
            self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "if": said, "steps": [PUB]}})), 1, said)
        for said, bad in ((f"${{{{ !cancelled() &&\n  {yes} && (inputs.a || inputs.b) }}}}", 0), (f"!cancelled() && ({yes} || inputs.b)", 1), (f"always() && {yes} || inputs.b", 1),
                          (f"always() && inputs.x != '{yes.replace(chr(39), chr(39) * 2)}'", 1), (f"always() && !({yes})", 1)):
            self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "if": said, "steps": [PUB]}})), bad, said)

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

    def test_a_release_run_is_never_dropped(self):
        for group, on, bad in (("release", {"push": {"branches": ["main"]}}, 1), ("release-${{ github.sha }}", {"push": {}}, 0), ("release", {"push": {"tags": ["v*"]}}, 0), ("release", {"workflow_dispatch": {}}, 0)):
            self.assertEqual(len(v.dropped("w.yml", {"on": on, "concurrency": group, "jobs": {"e": {"steps": [ASK]}, "up": {"concurrency": "one", "steps": []}}}, [])), bad, (group, on))

    def test_nothing_to_release_is_no_yes(self):
        e = {"steps": [{**ASK, "with": {"pending-release": "${{ inputs.tag == '' }}"}}]}
        self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "steps": [PUB]}})), 1)
        self.assertEqual(len(self.bad({"e": {"steps": [*e["steps"], PUB]}})), 1)
        self.assertEqual(len(self.bad({"e": {"steps": [{**ASK, "with": {"Pending-Release": "true"}}, PUB]}})), 1)
        self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "if": "needs.e.outputs.commit != '' || inputs.force", "steps": [PUB]}})), 1)
        for said in ("needs.e.outputs.commit != '' && ${{ inputs.x }}", "${{ needs.e.outputs.commit != '' && inputs.x }} && ${{ inputs.y }}"): self.assertEqual(len(self.bad({"e": e, "p": {"needs": "e", "if": said, "steps": [PUB]}})), 1, said)
        self.assertEqual(self.bad({"e": e, "p": {"needs": "e", "if": "needs.e.outputs.commit != ''", "steps": [PUB]}}), [])
        self.assertEqual(self.bad({"p": {"steps": [{**ASK, "with": {"pending-release": "true", "expect": "${{ needs.e.outputs.commit }}"}}, PUB]}}), [])
        self.assertEqual(len(self.bad({"p": {"steps": [{**ASK, "with": {"pending-release": "true", "expect": "any"}}, PUB]}})), 1)

    def test_what_counts_as_publishing(self):
        for step in ({"run": "cargo publish -p x"}, {"run": "npm publish"}, {"uses": "pypa/gh-action-pypi-publish@v1"}, {"uses": "googleapis/release-please-action@v4"},
                     {"run": "gh release edit v1 --prerelease=false"}, {"uses": "PyO3/maturin-action@v1", "with": {"command": "upload"}}):
            self.assertEqual(len(self.bad({"p": {"steps": [step]}})), 1, step)
        self.assertEqual(self.bad({"p": {"steps": [{"uses": "googleapis/release-please-action@v4", "with": {"skip-github-release": True}}, {"uses": "PyO3/maturin-action@v1", "with": {"command": "build"}}]}}), [])


class Command(unittest.TestCase):
    def test_only_the_release_that_was_judged(self):
        for waits, expect, end in ((SHA, SHA, 0), (SHA, "any", 0), (None, "any", 0), (OLD, SHA, 1), (None, SHA, 1), (None, "", 1), (SHA, "", 1)):
            with unittest.mock.patch.object(v, "GitHub", lambda *_: Hub()), unittest.mock.patch.object(v, "pending", lambda _: waits), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(v.main(["publish", "--repo", "o/r", "--pending-release", "--expect", expect]), end, (waits, expect))

    def test_a_tag_that_moved_to_another_commit_is_a_no(self):
        for expect, end in ((SHA, 0), ("any", 0), (OLD, 1), ("", 1)):
            self.assertEqual(self.ends(Hub(), "--ref", "v1", "--expect", expect)[0], end, expect)

    def test_the_action_hands_over_everything_it_is_given(self):
        text = (pathlib.Path(__file__).parent / "action.yml").read_text()
        call = next(line for line in text.splitlines() if "evidence.py\" publish" in line)
        for name in ("EXPECT", "WAIT", "REASON"): self.assertIn(f'"${name}"', call)

    def test_the_actions_run_a_file_that_is_there(self):
        here = pathlib.Path(__file__).parent
        for action in (here, here.parent / "release-guard"):
            for name in re.findall(r"\$GITHUB_ACTION_PATH/(\S+?\.py)", (action / "action.yml").read_text()): self.assertTrue((action / name).resolve().is_file(), name)

    def ends(self, hub, *say, waits=SHA, now=(0, 0, 0, 999), meanwhile=None):
        clock = iter(now)
        with unittest.mock.patch.object(v, "GitHub", lambda *_: hub), unittest.mock.patch.object(v, "pending", lambda _: waits() if callable(waits) else waits), unittest.mock.patch.object(v.time, "sleep", meanwhile or (lambda _: None)), \
                unittest.mock.patch.object(v.time, "monotonic", lambda: next(clock, 999)), contextlib.redirect_stdout(io.StringIO()) as out:
            return v.main(["publish", "--repo", "o/r", "--wait", "1", *say]), out.getvalue()

    def test_a_check_that_is_run_again_is_waited_for(self):
        h = Hub(runs=[run(conclusion="failure")])
        self.assertEqual(self.ends(h, "--ref", "v1", meanwhile=lambda _: h.say.update(runs=[run(attempt=2)]))[0], 0)
        self.assertEqual(self.ends(Hub(runs=[run(conclusion="failure")]), "--ref", "v1")[0], 1)
        self.assertEqual(self.ends(Hub(compare="ahead"), "--ref", "v1", now=(0, 1))[0], 1)

    def test_the_release_of_another_commit_is_only_watched(self):
        waits = iter([OLD, None])
        end, said = self.ends(Hub(), "--pending-release", "--own", SHA, waits=lambda: next(waits)); self.assertEqual(end, 0); self.assertNotIn("YES", said)
        end, said = self.ends(Hub(), "--pending-release", "--own", SHA, waits=OLD); self.assertEqual(end, 1); self.assertIn("run that one again", said)
        self.assertIn("YES", self.ends(Hub(), "--pending-release", "--own", SHA)[1])

    def test_exit_codes_and_record(self):
        with tempfile.TemporaryDirectory() as d, unittest.mock.patch.object(v, "GitHub", lambda *_: Hub()), contextlib.redirect_stdout(io.StringIO()):
            out = pathlib.Path(d, "e.json")
            self.assertEqual(v.main(["publish", "--repo", "o/r", "--ref", "v1", "--out", str(out)]), 0)
            self.assertEqual(json.loads(out.read_text())["commit"], SHA)
        with unittest.mock.patch.object(v, "GitHub", lambda *_: Hub(runs=[])), contextlib.redirect_stdout(io.StringIO()) as said:
            self.assertEqual(v.main(["publish", "--repo", "o/r", "--ref", "v1"]), 1)
            self.assertIn("NO:", said.getvalue())


class WhatCounts(unittest.TestCase):
    """Every yes is about something and was given at some time. Made-up histories are judged by the code and, independently, by the
    facts they were made from, so a source that is believed about something else than it spoke of shows here, whatever it is."""
    T = [f"2027-01-01T1{n}:00:00Z" for n in range(10)]

    def history(self, rng):
        facts, raw, moved = [], {"checks": [], "statuses": {SHA: [], OLD: []}, "texts": []}, rng.choice(["", "", self.T[3]])
        raw["rewritten"] = rng.choice(["", "", "", self.T[rng.randrange(10)]])
        if raw["rewritten"]: facts.append((raw["rewritten"], "gone", "?"))
        for _ in range(rng.randrange(1, 6)):
            at, sha = self.T[rng.randrange(10)], rng.choice([SHA, SHA, OLD])
            kind = rng.choice(["owner yes", "owner yes", "owner no", "someone", "bot", "bot", "found", "found", "minor"])
            where = rng.choice(["https://x/o/r/pull/1#c", "https://x/o/r/pull/1", "https://x/o/r/pull/2", "https://x/other/r/pull/1", "", None])
            here = where in ("https://x/o/r/pull/1#c", "https://x/o/r/pull/1") and at > moved and sha == SHA
            if kind in ("owner yes", "owner no", "someone"):
                raw["statuses"][sha].append({"context": "independent-review", "state": "failure" if kind == "owner no" else "success", "created_at": at, "target_url": where,
                                             "creator": {"login": "agent" if kind == "someone" else "boss"}})
                if kind == "owner no" or (kind == "owner yes" and here): facts.append((at, kind, sha))
            elif kind == "bot":
                end = rng.choice(["success", "success", "neutral", "failure"])
                raw["checks"].append({**bot(end, sha=sha), "started_at": at, "details_url": where})
                if here and end == "success": facts.append((at, "bot", sha))
            else:
                # A finding is said on a line or in the text of a review, as a request for changes, or was there before somebody edited it.
                t = {"where": "x", "author": {"login": "coderabbitai"}, rng.choice(["createdAt", "submittedAt"]): at, rng.choice(["originalCommit", "commit"]): {"oid": sha}, "body": "nit"}
                if kind == "found":
                    t.update(rng.choice([{"body": "🟠 Major"}, {"state": "CHANGES_REQUESTED", "body": None}, {"state": "DISMISSED"}, {"editor": {"login": "agent"}}]))
                    if rng.random() < .3: at = max(at, self.T[rng.randrange(10)]); t["lastEditedAt"] = at
                    facts.append((at, kind, sha))
                raw["texts"].append(t)
        for c in raw["statuses"].values(): rng.shuffle(c)
        return raw, facts, moved

    def may(self, facts):
        owner = sorted((at, kind == "owner no") for at, kind, _ in facts if kind.startswith("owner"))
        if owner and owner[-1][1]: return False
        against = [at for at, kind, _ in facts if kind in ("owner no", "found", "gone")]
        if against: return bool(owner) and owner[-1][0] > max(against)
        return any(kind in ("owner yes", "bot") for _, kind, _ in facts)

    def test_no_history_is_believed_about_something_else(self):
        import random
        rng, seen = random.Random(366), {True: 0, False: 0}
        for _ in range(8000):
            raw, facts, moved = self.history(rng)
            words = v.heard(SHA, 1, "o/r", moved, raw["checks"], raw["statuses"], raw["texts"], "boss", raw["rewritten"])
            self.assertEqual({w.commit for w in words if not w.yes}, {c for _, kind, c in facts if kind in ("owner no", "found", "gone")})
            try: v.decide(words); got = True
            except v.No: got = False
            self.assertEqual(got, self.may(facts), (raw, moved)); seen[got] += 1
        self.assertGreater(min(seen.values()), 400)

    def test_only_one_place_reads_what_was_said(self):
        """A new rule that looks at the raw answers itself would have to know again what each is about. That is how the faults came."""
        import ast
        tree = ast.parse(pathlib.Path(v.__file__).read_text())
        for f in [n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef)]:
            words = {n.value for n in ast.walk(f) if isinstance(n, ast.Constant) and isinstance(n.value, str)}
            if f.name not in ("heard", "texts"):  # the one that reads, and the one that fetches
                self.assertFalse(words & {"isResolved", "open", "creator", "target_url", "details_url", "createdAt", "submittedAt", "lastEditedAt", "editor"} - ({"open"} if f.name == "merge" else set()), f.name)

    def test_a_thread_that_was_not_read_to_its_end_is_a_no(self):
        for closed in (True, False):
            with self.assertRaisesRegex(v.No, "more comments"): v.heard(SHA, 1, "o/r", "", [bot()], {}, [thread("nit", closed, more=True)], "boss")

    def test_both_kinds_of_text_are_fetched_to_the_last_page(self):
        pages = {"reviewThreads": [[{"isResolved": True, "path": "a.py", "comments": {"pageInfo": {"hasNextPage": True}, "nodes": [{"body": "one"}]}}], []], "reviews": [[{"body": "two"}], [{"body": "three"}]]}
        gh = v.GitHub("o/r", "t")
        def ask(path, body):
            part = next(p for p in pages if p + "(" in body["query"]); n = int(body["variables"]["c"] or 0)
            return {"data": {"repository": {"pullRequest": {part: {"pageInfo": {"hasNextPage": n == 0, "endCursor": "1"}, "nodes": pages[part][n]}}}}}
        gh.ask = ask
        self.assertEqual([(t["body"], t.get("more"), t.get("open")) for t in gh.texts(1)], [("one", True, False), ("two", None, None), ("three", None, None)])
        gh.ask = lambda path, body: {"errors": ["no"]}
        with self.assertRaisesRegex(v.No, "could not be read"): gh.texts(1)


class UsableElsewhere(unittest.TestCase):
    def test_every_link_in_the_repository_leads_to_something_in_it(self):
        """Other repositories run these actions, and GitHub unpacks this whole repository for them. One link that leads nowhere there stops every job that uses them."""
        root = pathlib.Path(__file__).resolve().parents[3]
        links = [root / e.split("\t", 1)[1] for e in subprocess.run(["git", "-C", str(root), "ls-files", "-s", "-z"], capture_output=True, text=True, check=True).stdout.split("\0") if e.startswith("120000 ")]
        for link in links:
            target = link.readlink()
            self.assertFalse(target.is_absolute(), f"{link} is an absolute link")
            self.assertTrue((link.parent / target).resolve(strict=True).is_relative_to(root), f"{link} leads out of the repository")


if __name__ == "__main__":
    unittest.main()
