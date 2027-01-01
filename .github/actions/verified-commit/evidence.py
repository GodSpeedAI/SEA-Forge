#!/usr/bin/env python3
"""Is there positive evidence that this exact commit was verified? Yes with the evidence, or no with the reason.

One rule for every repository, for the jobs that publish and for the scripts that merge (SEA-Forge #361). That nothing failed is
never an answer: a check that is missing, unfinished, skipped, cancelled, or that ran on another commit counts as no, and so does
an answer that could not be read.

  evidence.py publish   --repo O/R --ref REF | --pending-release [--wait MINUTES] [--out FILE]
  evidence.py merge     --repo O/R --pr N    [--wait MINUTES] [--out FILE]
  evidence.py workflows DIR        every job that publishes must need one that runs `publish`

The checks a repository asks for are named in .github/release-evidence.json on its default branch, never in the change that is
being judged. Exit: 0 yes, 1 no, 2 the question itself is wrong.
"""
from __future__ import annotations

import argparse
import base64
import fnmatch
import json
import os
import pathlib
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

LIST = ".github/release-evidence.json"
REVIEWER = "CodeRabbit"
OVERRIDE = "release-override"
OTHER_REVIEW = "independent-review"  # a commit status that links to the review somebody else did of this very commit
SEVERE = re.compile(r"critical|\bmajor\b|🔴|🟠|severity: *high|\bP[01]\b", re.I)
FULL_SHA = re.compile(r"[0-9a-f]{40}")


class No(Exception):
    """There is no evidence. `final`: waiting does not change that."""

    def __init__(self, why: str, final: bool = False):
        super().__init__(why)
        self.final = final


# ── The rule. Nothing here talks to anything, so that every refusal can be tested. ──────────────────────────────────────────


def named(listed: object, moment: str) -> list[str]:
    names = listed.get(moment) if isinstance(listed, dict) else None
    if not isinstance(names, list) or not names or not all(isinstance(n, str) and n.strip() for n in names):
        raise No(f"{LIST} names no checks for '{moment}'", final=True)
    return names


def checks_passed(names: list[str], runs: list[dict], sha: str) -> list[dict]:
    """The newest result of each named check, which must be a success on `sha` itself. Only GitHub Actions is heard."""
    seen = []
    for name in names:
        mine = [r for r in runs if r.get("name") == name and r.get("head_sha") == sha and (r.get("app") or {}).get("slug") == "github-actions"]
        if not mine:
            raise No(f"'{name}' has no result on {sha[:12]} yet")
        if any(r.get("status") != "completed" for r in mine):
            raise No(f"'{name}' is not finished")
        last = max(mine, key=lambda r: (r.get("started_at") or "", r.get("id") or 0))
        if last.get("conclusion") != "success":
            raise No(f"'{name}' ended as {last.get('conclusion')}", final=True)
        seen.append({"check": name, "conclusion": "success", "id": last.get("id"), "url": last.get("html_url"), "completed_at": last.get("completed_at")})
    return seen


def all_finished(runs: list[dict], suites: list[dict]) -> None:
    for r in runs:
        if r.get("status") != "completed":
            raise No(f"'{r.get('name')}' is not finished")
        if r.get("conclusion") not in ("success", "skipped", "neutral"):
            raise No(f"'{r.get('name')}' ended as {r.get('conclusion')}", final=True)
    for s in suites:
        if (s.get("app") or {}).get("slug") == "github-actions" and s.get("status") != "completed":
            raise No("GitHub Actions has not finished with this commit")


def only_a_release(pr: dict, files: list[str], listed: dict) -> bool:
    """The change a release bot makes: version numbers and the changelog. Everything in it was reviewed when it was merged."""
    allowed = listed.get("release_files")
    return bool(files) and isinstance(allowed, list) and (pr.get("user") or {}).get("type") == "Bot" and str((pr.get("head") or {}).get("ref", "")).startswith("release-please--") \
        and (pr["head"].get("repo") or {}).get("full_name") == (pr["base"].get("repo") or {}).get("full_name") and all(any(fnmatch.fnmatchcase(f, a) for a in allowed) for f in files)


def reviewed(sha: str, runs: list[dict], statuses: list[dict], threads: list[dict]) -> dict:
    """A finished review of this very commit, with nothing critical or major left open."""
    for t in threads:
        if not t.get("isResolved"):
            text = " ".join(str(c.get("body", "")) for c in t["comments"]["nodes"])
            if SEVERE.search(text):
                raise No(f"a critical or major review comment is open on {t.get('path')}", final=True)
    bot = [r for r in runs if r.get("name") == REVIEWER and (r.get("app") or {}).get("slug") == "coderabbitai" and r.get("head_sha") == sha]
    if any(r.get("status") == "completed" and r.get("conclusion") == "success" for r in bot):
        return {"by": REVIEWER, "url": next(r.get("html_url") for r in bot if r.get("conclusion") == "success")}
    # The list is newest first. Only the last word counts, and it has to say where the review can be read.
    mine = next((s for s in statuses if s.get("context") == OTHER_REVIEW), None)
    if mine and mine.get("state") == "success" and mine.get("target_url"):
        return {"by": OTHER_REVIEW, "url": mine["target_url"], "says": mine.get("description")}
    state = next((f"{REVIEWER} says: {(r.get('output') or {}).get('title') or r.get('status')}" for r in bot), f"{REVIEWER} has not looked at it")
    raise No(f"no finished review of {sha[:12]} ({state})")


# ── What GitHub says. ───────────────────────────────────────────────────────────────────────────────────────────────────────


class GitHub:
    def __init__(self, repo: str, token: str):
        if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo):
            raise ValueError(f"not a repository: {repo}")
        self.repo, self.token = repo, token
        self.api = os.environ.get("GITHUB_API_URL", "https://api.github.com")

    def ask(self, path: str, body: dict | None = None) -> object:
        req = urllib.request.Request(f"{self.api}/{path}", data=json.dumps(body).encode() if body else None, headers={
            "Accept": "application/vnd.github+json", "User-Agent": "verified-commit", **({"Authorization": f"Bearer {self.token}"} if self.token else {})})
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            raise No(f"GitHub answered {e.code} for {path.split('?')[0]}", final=e.code in (401, 404, 422)) from e
        except (OSError, ValueError) as e:
            raise No(f"GitHub could not be read: {type(e).__name__}") from e

    def get(self, path: str) -> object:
        return self.ask(f"repos/{self.repo}/{path}")

    def every(self, path: str, key: str | None = None) -> list[dict]:
        out: list[dict] = []
        for page in range(1, 31):
            got = self.get(f"{path}{'&' if '?' in path else '?'}per_page=100&page={page}")
            part = got.get(key) if key and isinstance(got, dict) else got
            if not isinstance(part, list):
                raise No(f"GitHub's answer for {path.split('?')[0]} could not be read")
            out += part
            if len(part) < 100:
                return out
        raise No(f"too many results for {path.split('?')[0]}", final=True)

    def listed(self) -> dict:
        try:
            return json.loads(base64.b64decode(self.get(f"contents/{LIST}")["content"]))
        except (KeyError, TypeError, ValueError) as e:
            raise No(f"{LIST} could not be read", final=True) from e

    def runs(self, sha: str) -> list[dict]:
        return self.every(f"commits/{sha}/check-runs?filter=all", "check_runs")

    def threads(self, number: int) -> list[dict]:
        owner, name = self.repo.split("/")
        q = """query($o:String!,$r:String!,$n:Int!,$c:String){repository(owner:$o,name:$r){pullRequest(number:$n){reviewThreads(first:100,after:$c){
          pageInfo{hasNextPage endCursor} nodes{isResolved path comments(first:5){nodes{body}}}}}}}"""
        out, cursor = [], None
        while True:
            got = self.ask("graphql", {"query": q, "variables": {"o": owner, "r": name, "n": number, "c": cursor}})
            try:
                t = got["data"]["repository"]["pullRequest"]["reviewThreads"]
                out += t["nodes"]
                more, cursor = t["pageInfo"]["hasNextPage"], t["pageInfo"]["endCursor"]
            except (KeyError, TypeError) as e:
                raise No("the review comments could not be read") from e
            if not more:
                return out


def publish(gh: GitHub, ref: str) -> dict:
    sha = gh.get(f"commits/{urllib.parse.quote(ref, safe='')}").get("sha", "")
    if not FULL_SHA.fullmatch(sha):
        raise No(f"{ref} is no commit", final=True)
    main = gh.ask(f"repos/{gh.repo}")["default_branch"]
    if gh.get(f"compare/{main}...{sha}").get("status") not in ("identical", "behind"):
        raise No(f"{sha[:12]} is not on {main}", final=True)
    return {"moment": "publish", "repository": gh.repo, "ref": ref, "commit": sha, "checks": checks_passed(named(gh.listed(), "publish"), gh.runs(sha), sha)}


def pending(gh: GitHub) -> str | None:
    """The commit release-please is about to tag: the merged release pull request that has no release yet. None: there is none."""
    found = [i["number"] for i in gh.every("issues?state=closed&labels=" + urllib.parse.quote("autorelease: pending")) if (i.get("pull_request") or {}).get("merged_at")]
    if len(found) > 1:
        raise No(f"more than one release waits for its tag: {found}", final=True)
    return gh.get(f"pulls/{found[0]}")["merge_commit_sha"] if found else None


def overridden(gh: GitHub, ref: str, reason: str, run: str, listed: dict) -> dict:
    """The owner may publish without the evidence: with a written reason, and by approving this very run in `release-override`."""
    if len(reason.split()) < 4:
        raise No("an override needs its reason in words", final=True)
    sha, owner = gh.get(f"commits/{urllib.parse.quote(ref, safe='')}").get("sha", ""), listed.get("owner")
    if not FULL_SHA.fullmatch(sha) or not owner:
        raise No(f"{ref} is no commit, or {LIST} names no owner", final=True)
    yes = [a for a in gh.get(f"actions/runs/{int(run)}/approvals") if a.get("state") == "approved" and (a.get("user") or {}).get("login") == owner
           and any(e.get("name") == OVERRIDE for e in a.get("environments") or [])]
    if not yes:
        raise No(f"only {owner} can override this, by approving the run in the '{OVERRIDE}' environment", final=True)
    return {"moment": "publish", "repository": gh.repo, "ref": ref, "commit": sha, "checks": [], "overridden": {"by": owner, "reason": reason, "run": int(run)}}


def merge(gh: GitHub, number: int) -> dict:
    pr = gh.get(f"pulls/{number}")
    sha = pr["head"]["sha"]
    if pr.get("state") != "open" or pr.get("draft"):
        raise No("the pull request is not open for merging", final=True)
    listed, runs = gh.listed(), gh.runs(sha)
    checks = checks_passed(named(listed, "merge"), runs, sha)
    all_finished([r for r in latest(runs) if (r.get("app") or {}).get("slug") != "coderabbitai"], gh.every(f"commits/{sha}/check-suites", "check_suites"))
    files = [f["filename"] for f in gh.every(f"pulls/{number}/files")]
    if only_a_release(pr, files, listed):
        review = {"by": "nobody", "says": "only version numbers and the changelog, written by the release bot"}
    else:
        review = reviewed(sha, runs, gh.every(f"commits/{sha}/statuses"), gh.threads(number))
    return {"moment": "merge", "repository": gh.repo, "pull_request": number, "commit": sha, "checks": checks, "review": review}


def latest(runs: list[dict]) -> list[dict]:
    """The newest run of every check, by the app that made it."""
    newest: dict = {}
    for r in sorted(runs, key=lambda r: (r.get("started_at") or "", r.get("id") or 0)):
        newest[((r.get("app") or {}).get("slug"), r.get("name"))] = r
    return list(newest.values())


# ── No job that publishes may go round it. ──────────────────────────────────────────────────────────────────────────────────

PUBLISHES = re.compile(r"gh\s+release\s+(?:create|edit|upload)|cargo\s+publish|(?:npm|pnpm|bun|yarn)\s+publish|twine\s+upload|maturin\s+(?:publish|upload)|uv\s+publish"
                       r"|docker\s+push|action-gh-release|gh-action-pypi-publish|release-please-action", re.I)
# A command can hide in a script. What a job is allowed to do cannot: these are the keys of the places things are published to.
KEYS = re.compile(r"CARGO_REGISTRY_TOKEN|crates-io-auth-action|NPM_TOKEN|NODE_AUTH_TOKEN|PYPI_(?:API_)?TOKEN|TWINE_PASSWORD|DOCKER_(?:PASSWORD|TOKEN)")
ASKS = re.compile(r"^GodSpeedAI/SEA-Forge/\.github/actions/verified-commit@[0-9a-f]{40}$|^\./\.github/actions/verified-commit$")


MERGES = re.compile(r"gh\s+pr\s+merge|enable-pull-request-automerge|automerge-action|merge_pull_request|/merge\b.*-X\s*PUT|mergePullRequest", re.I)


def unguarded(name: str, doc: dict, test_images: bool = False) -> list[str]:
    jobs, out = doc.get("jobs") or {}, []

    def steps(job: dict) -> list[dict]:
        return [s for s in job.get("steps") or [] if isinstance(s, dict)]

    def asking(job: dict) -> int | None:
        """Where in the job it asks for the evidence, in a way that stops the job when the answer is no."""
        if job.get("continue-on-error"):
            return None
        return next((i for i, s in enumerate(steps(job)) if ASKS.match(str(s.get("uses", ""))) and "if" not in s and not s.get("continue-on-error")), None)

    def only_if_pending(job: dict) -> bool:
        at = asking(job)
        return at is not None and str((steps(job)[at].get("with") or {}).get("pending-release", "")).lower() not in ("", "false")

    def upkeep(step: dict) -> bool:  # keeping the release's pull request up to date publishes nothing
        return "release-please-action" in str(step.get("uses", "")) and str((step.get("with") or {}).get("skip-github-release", "")).lower() == "true"

    def publishes(step: dict) -> bool:
        if upkeep(step):
            return False
        if "maturin-action" in str(step.get("uses", "")) and re.search(r"publish|upload", str((step.get("with") or {}).get("command", ""))):
            return True
        text = "\n".join(line for line in str(step.get("run", "")).splitlines() if not line.lstrip().startswith("#") and "--dry-run" not in line)
        return bool(PUBLISHES.search(f"{step.get('uses', '')}\n{text}") or KEYS.search(json.dumps([step.get("env"), step.get("with"), step.get("uses"), text])))

    def may_write(job: dict) -> bool:
        p = job.get("permissions", doc.get("permissions"))
        if p == "write-all":
            return True
        kinds = {k for k in ("contents", "packages", "id-token") if isinstance(p, dict) and p.get(k) == "write"}
        if test_images:  # named with its reason in release-evidence.json: it may push images that only tests use, and nothing else
            kinds -= {"packages"}
        return bool(kinds) and not (kinds == {"contents"} and steps(job) and all(upkeep(s) for s in steps(job)))

    for key, job in jobs.items():
        if any(MERGES.search(f"{s.get('uses', '')}\n{s.get('run', '')}") for s in steps(job)):
            out.append(f"{name}: job '{key}' merges by itself; merging is for `evidence.py merge`")
            continue
        if job.get("uses"):  # a workflow of its own, where its jobs are looked at
            continue
        at = asking(job)
        first = next((i for i, s in enumerate(steps(job)) if publishes(s)), None)
        if first is None and not may_write(job) and not KEYS.search(json.dumps(job.get("env") or {})):
            continue
        if at is not None and not only_if_pending(job) and (first is None or at < first):
            continue
        needs = job.get("needs") or []
        said, ok = str(job.get("if", "")), False
        for g in [needs] if isinstance(needs, str) else needs:
            if asking(jobs.get(g) or {}) is None:
                continue
            # A condition of one's own can replace "everything needed succeeded", so it has to say so of the guard itself.
            kept = not re.search(r"always\(\)|cancelled\(\)|failure\(\)", said) or re.search(rf"needs\.{re.escape(g)}\.result\s*==\s*'success'", said)
            # Where there was nothing to release, the guard had nothing to judge. That is no yes.
            told = not only_if_pending(jobs[g]) or re.search(rf"needs\.{re.escape(g)}\.outputs\.commit\s*!=\s*''", said)
            ok = ok or bool(kept and told and "||" not in said)
        if not ok:
            out.append(f"{name}: job '{key}' can publish, and does not wait for a job that runs verified-commit")
    return out


def dropped(name: str, doc: dict, checks: list[str]) -> list[str]:
    """Of the runs that wait in one group GitHub keeps only the last. A release commit whose run was dropped can never be proved."""
    on = doc.get("on", doc.get(True)) or {}
    jobs = doc.get("jobs") or {}
    if not ("push" in on and any((j.get("name") or k) in checks for k, j in jobs.items())):
        return []
    groups = [c.get("group", "") if isinstance(c, dict) else str(c) for c in [doc.get("concurrency"), *(j.get("concurrency") for j in jobs.values())] if c]
    return [f"{name}: runs for main share the group '{g}', so one that waits can be dropped; put github.sha in it" for g in groups if "github.sha" not in g and "github.run_id" not in g]


def workflows(folder: str) -> list[str]:
    import yaml  # only this command needs it, and every GitHub runner has it

    files = sorted(p for p in pathlib.Path(folder).iterdir() if p.suffix in (".yml", ".yaml"))
    if not files:
        raise No(f"there are no workflows in {folder}", final=True)
    at = pathlib.Path(folder).parent / "release-evidence.json"
    listed = json.loads(at.read_text()) if at.exists() else {}
    images, out = listed.get("test_images") or {}, []
    for p in files:
        doc = yaml.safe_load(p.read_text()) or {}
        out += unguarded(p.name, doc, len(str(images.get(p.name, "")).split()) > 3) + dropped(p.name, doc, listed.get("publish") or [])
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="what", required=True)
    for what in ("publish", "merge"):
        p = sub.add_parser(what)
        p.add_argument("--repo", required=True)
        if what == "publish":
            which = p.add_mutually_exclusive_group(required=True)
            which.add_argument("--ref")
            which.add_argument("--pending-release", action="store_true")
        else:
            p.add_argument("--pr", required=True, type=int)
        p.add_argument("--wait", type=float, default=0, help="minutes to wait for checks that are not finished")
        p.add_argument("--out")
        if what == "publish":
            p.add_argument("--override-reason", default="")
    sub.add_parser("workflows").add_argument("folder")
    a = ap.parse_args(argv)
    if a.what == "workflows":
        try:
            bad = workflows(a.folder)
        except No as e:
            bad = [str(e)]
        print("\n".join(bad) or "every job that publishes waits for the evidence")
        return 1 if bad else 0
    gh, end, told = GitHub(a.repo, os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN") or ""), time.monotonic() + a.wait * 60, ""
    while True:
        try:
            if a.what == "publish" and a.pending_release:
                a.ref = pending(gh)
                if a.ref is None:
                    print("no release waits for its tag")
                    return 0
            if a.what == "merge":
                evidence = merge(gh, a.pr)
            elif a.override_reason.strip():
                evidence = overridden(gh, a.ref, a.override_reason.strip(), os.environ.get("GITHUB_RUN_ID", "0"), gh.listed())
            else:
                evidence = publish(gh, a.ref)
            break
        except No as e:
            if e.final or time.monotonic() >= end:
                print(f"NO: {e}")
                return 1
            if str(e) != told:
                told = str(e)
                print(f"waiting: {told}", flush=True)
            time.sleep(min(30, max(1, end - time.monotonic())))
    evidence["at"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    if a.out:
        pathlib.Path(a.out).write_text(json.dumps(evidence, indent=2) + "\n")
    print(f"YES: {evidence['commit']}\n" + "\n".join(f"  {c['check']}: {c['url']}" for c in evidence["checks"]) + "".join(f"\n  {k}: {evidence[k]}" for k in ("review", "overridden") if k in evidence))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
