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
import dataclasses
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
    """There is no evidence. `final`: waiting does not change that. `again`: only running the check again does."""

    def __init__(self, why: str, final: bool = False, again: bool = False):
        super().__init__(why)
        self.final, self.again = final, again


# ── The rule. Nothing here talks to anything, so that every refusal can be tested. ──────────────────────────────────────────


def named(listed: object, moment: str) -> list[tuple[str, str]]:
    """The jobs that have to succeed, each with the workflow file it belongs to. A name by itself is anybody's to use."""
    asked = listed.get(moment) if isinstance(listed, dict) else None
    ok = isinstance(asked, dict) and asked and all(re.fullmatch(r"[\w.-]+\.ya?ml", str(f)) and isinstance(n, list) and n and all(isinstance(x, str) and x.strip() for x in n) for f, n in asked.items())
    if not ok:
        raise No(f"{LIST} names no checks for '{moment}'", final=True)
    return [(f, n) for f, names in asked.items() for n in names]


def of(run: dict) -> str:
    return str(run.get("path", "")).split("@")[0].removeprefix(".github/workflows/")


def newest(runs: list[dict]) -> dict:
    return max(runs, key=lambda r: (r.get("run_number") or 0, r.get("run_attempt") or 0, r.get("id") or 0))


def checks_passed(asked: list[tuple[str, str]], runs: list[dict], jobs_of, sha: str, event: str, branch: str | None = None) -> list[dict]:
    """Each named job succeeded in the newest run of its own workflow on `sha`. Runs and jobs are GitHub's own record: unlike a
    check or a status, nobody who holds a token can write one."""
    seen = []
    for file, name in asked:
        mine = [r for r in runs if of(r) == file and r.get("head_sha") == sha and r.get("event") == event and (branch is None or r.get("head_branch") == branch)]
        if not mine:
            raise No(f"{file} has not run on {sha[:12]} yet")
        run = newest(mine)
        jobs = [j for j in jobs_of(run) if j.get("name") == name]
        if not jobs:
            raise No(f"'{name}' has no result in {file} yet", final=run.get("status") == "completed")
        for j in jobs:
            if j.get("status") != "completed":
                raise No(f"'{name}' is not finished")
            if j.get("conclusion") != "success":
                raise No(f"'{name}' ended as {j.get('conclusion')}", final=True, again=True)
        seen.append({"check": name, "workflow": file, "conclusion": "success", "run": run.get("id"), "url": jobs[0].get("html_url"), "completed_at": jobs[0].get("completed_at")})
    return seen


def all_finished(runs: list[dict], others: list[dict]) -> None:
    """Nothing else failed or still runs: the newest run of every workflow, and the newest check of every other app."""
    groups: dict = {}
    for r in runs:
        groups.setdefault((of(r), r.get("event")), []).append(r)
    last: dict = {}
    for r in sorted(others, key=lambda r: (r.get("started_at") or "", r.get("id") or 0)):
        last[((r.get("app") or {}).get("slug"), r.get("name"))] = r
    for what, r in [(k[0], newest(v)) for k, v in groups.items()] + [(k[1], v) for k, v in last.items()]:
        if r.get("status") != "completed":
            raise No(f"'{what}' is not finished")
        if r.get("conclusion") not in ("success", "skipped", "neutral"):
            raise No(f"'{what}' ended as {r.get('conclusion')}", final=True)


# What decides what is checked.
CHECKING = re.compile(r"\.github/(?:workflows|actions)/|\.github/release-evidence\.json$")
VERSION = re.compile(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?")


def replaced(patch: str) -> list[tuple[str, str]] | None:
    """The lines that were replaced where they stood, old and new. None when the patch does anything else: adds, deletes or moves."""
    pairs, old, new = [], [], []
    for line in [*patch.split("\n"), "@@"]:
        if line.startswith("-") and not new:
            old.append(line[1:])
        elif line.startswith("+"):
            new.append(line[1:])
        elif not line.startswith("\\"):  # "\ No newline at end of file" says nothing about a line
            if len(old) != len(new):
                return None
            pairs += zip(old, new)
            old, new = [line[1:]] if line.startswith("-") else [], []
    return pairs


def only_versions(files: list[dict]) -> bool:
    """Every line that changed, outside the changelogs, was replaced by itself with another version, from and to what the release
    manifest says. Nothing that decides what is checked is among them."""
    manifest = next((f for f in files if f["filename"].endswith("release-please-manifest.json")), None)
    told = replaced((manifest or {}).get("patch") or "")
    if not told:
        return False
    steps = {(a, b) for old, new in told for a, b in zip(VERSION.findall(old), VERSION.findall(new)) if a != b}
    for f in files:
        if f.get("status") == "modified" and f["filename"].split("/")[-1] == "CHANGELOG.md":
            continue
        pairs = replaced(f.get("patch") or "")
        if f.get("status") != "modified" or not pairs or CHECKING.match(f["filename"]):
            return False
        for old, new in pairs:
            was, now = VERSION.findall(old), VERSION.findall(new)
            if old == new or VERSION.sub("v", old) != VERSION.sub("v", new) or any(a != b and (a, b) not in steps for a, b in zip(was, now)):
                return False
    return True


def only_a_release(pr: dict, files: list[dict]) -> bool:
    """The change a release bot makes: version numbers and the changelog. Everything in it was reviewed when it was merged. Anyone
    with write access can add to the bot's branch, so it goes by what changed and not by who opened it."""
    return bool(files) and (pr.get("user") or {}).get("type") == "Bot" and str((pr.get("head") or {}).get("ref", "")).startswith("release-please--") \
        and (pr["head"].get("repo") or {}).get("full_name") == (pr["base"].get("repo") or {}).get("full_name") and only_versions(files)


ROUNDS = 3
# Something that runs and can fail: a test, or a check that the workflows call.
GUARD = re.compile(r"(?:^|/)(?:tests?|__tests__|e2e|conformance)/|(?:^|[/_.-])(?:tests?|spec|guard|check|lint)[_.-]|[_.-](?:tests?|spec|guard|check)\.\w+$|^\.github/(?:workflows|actions)/", re.I)


def root_cause(body: str, files: list[dict], count: int) -> dict | None:
    """Repair, review and the next fault of the same kind, three times over, means that what makes them possible is still there. From
    then on a pull request says which class of fault it was, what allowed it, and which check in this very change fails when it
    comes back. Whether the words are true is for the reviewer. That they are there, and the check with them, is settled here."""
    if count < ROUNDS:
        return None
    part = re.search(r"^#+ *Root cause *\n(.*?)(?=^#|\Z)", body.replace("\r", ""), re.M | re.S | re.I)
    told = {k.lower(): v.strip() for k, v in re.findall(r"^\W*(Class|Allowed by|Made impossible by|Guard)\W*:\W*?[ \t]*(.+)$", part.group(1), re.M | re.I)} if part else {}
    missing = [k for k in ("Class", "Allowed by", "Made impossible by", "Guard") if len(told.get(k.lower(), "")) < 8]
    why = f"reviews found something critical or major on {count} commits of it. Stop repairing one finding at a time: "
    if missing:
        raise No(why + f"its text needs a part '## Root cause' with a line for each of Class, Allowed by, Made impossible by, Guard (missing: {', '.join(missing)})", final=True)
    changed = {f["filename"] for f in files if f.get("status") in ("added", "modified", "renamed")}
    guards = [g for g in re.findall(r"[\w./-]+", told["guard"]) if g in changed and GUARD.search(g)]
    if not guards:
        raise No(why + "'Guard' has to name a test or check that this pull request adds or changes", final=True)
    return {"rounds": count, "class": told["class"], "guards": guards}


@dataclasses.dataclass(frozen=True)
class Word:
    """One thing that was said about a change: when it was last said so, by whom, yes or no, where it can be read, and about which commit."""
    at: str
    by: str
    yes: bool
    where: str
    says: str | None = None
    commit: str = "?"


def heard(sha: str, number: int, repo: str, moved: str, checks: list[dict], statuses: dict[str, list[dict]], texts: list[dict], owner: object, rewritten: str = "") -> list[Word]:
    """The only place where what GitHub returns becomes something that counts, for the decision and for the count of rounds alike.
    A yes is a word about this commit, this pull request and this target branch, or it is none. A no is a no for the whole pull
    request, whichever of its commits it was said about: a new commit does not answer it. Where history was rewritten, a no may have
    gone with it, so that is a no as well. What could not be read to its end is a refusal. Nothing below looks at the raw answers again."""
    words, here = [], re.compile(rf"https://[^?#]*/{re.escape(repo)}/pull/{number}(?:[?#].*)?", re.I)
    if rewritten:
        words.append(Word(rewritten, "history", False, "earlier commits were replaced, and what was said about them went with them"))
    for commit, all_ in statuses.items():
        for s in all_:  # a workflow can write a status too, so it has to come from the owner's account
            if s.get("context") == OTHER_REVIEW and owner and (s.get("creator") or {}).get("login") == owner:
                yes, at = s.get("state") == "success", s.get("created_at") or ""
                if not yes or (commit == sha and at > moved and here.fullmatch(s.get("target_url") or "")):
                    words.append(Word(at or "9", OTHER_REVIEW, yes, s.get("target_url") or "", s.get("description") or f"state {s.get('state')}", commit))
    for r in checks:
        if r.get("name") == REVIEWER and (r.get("app") or {}).get("slug") == "coderabbitai" and r.get("head_sha") == sha and here.fullmatch(r.get("details_url") or "") \
                and (r.get("started_at") or "") > moved and r.get("status") == "completed" and r.get("conclusion") == "success":
            words.append(Word(r["started_at"], REVIEWER, True, r.get("html_url") or "", commit=sha))
    for t in texts:
        if t.get("more"):
            raise No("a review thread has more comments than can be read at once", final=True)
        # Words that somebody else changed are no longer the reviewer's. Changes asked for stay asked for, also when that was dismissed.
        changed = t.get("editor") and (t["editor"] or {}).get("login") != (t.get("author") or {}).get("login")
        if changed or t.get("state") in ("CHANGES_REQUESTED", "DISMISSED") or SEVERE.search(str(t.get("body") or "")):
            if t.get("open"):
                raise No(f"a critical or major review comment is open on {t.get('where')}", final=True)
            at = max(t.get("lastEditedAt") or "", t.get("createdAt") or t.get("submittedAt") or "9")
            words.append(Word(at, "comment", False, str(t.get("where")), commit=(t.get("originalCommit") or t.get("commit") or {}).get("oid") or "?"))
    return words


def decide(words: list[Word], own_checks: bool = False, release: bool = False, bot_says: str = "") -> dict:
    """The one rule. The owner's account speaks for a second reviewer, and its last word on the commit has to be a yes if it spoke.
    A no of anybody is answered only by such a yes that came later. Where nobody said no, the
    bot's yes is enough, and a release that only counts versions up needs none."""
    mine = [w for w in words if w.by == OTHER_REVIEW]
    last = max(mine, key=lambda w: (w.at, not w.yes), default=None)  # said at the same time, the no counts
    if last and not last.yes:
        raise No(f"'{OTHER_REVIEW}' says no: {last.says}", final=True)
    # A release is made anew for every change, and holds nothing but what was reviewed with that change.
    noes = [w for w in words if not w.yes and not (release and w.by == "history")]
    if last and all(last.at > w.at for w in noes):
        return {"by": last.by, "url": last.where, "says": last.says}
    if noes:
        raise No(f"something critical or major was found ({max(noes, key=lambda w: w.at).where or 'by a review'}), so it needs the status '{OTHER_REVIEW}' from the owner's account, given after that")
    if release:
        return {"by": "nobody", "says": "only version numbers and the changelog, written by the release bot"}
    if own_checks:
        raise No(f"it changes what checks it, so it needs the status '{OTHER_REVIEW}' from the owner's account")
    bot = next((w for w in words if w.by == REVIEWER), None)
    if bot:
        return {"by": bot.by, "url": bot.where}
    raise No(f"no finished review of this commit for this pull request ({bot_says or REVIEWER + ' has not looked at it'})")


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

    def checks(self, sha: str) -> list[dict]:
        return self.every(f"commits/{sha}/check-runs?filter=latest", "check_runs")

    def runs(self, sha: str) -> list[dict]:
        return self.every(f"actions/runs?head_sha={sha}", "workflow_runs")

    def jobs(self, run: dict) -> list[dict]:
        return self.every(f"actions/runs/{int(run['id'])}/jobs?filter=latest", "jobs")

    def texts(self, number: int) -> list[dict]:
        """Everything a reviewer wrote: the comments on lines, and the bodies of the reviews themselves."""
        owner, name = self.repo.split("/")
        text = "body lastEditedAt author{login} editor{login}"
        parts = {"reviewThreads": f"isResolved path comments(first:100){{pageInfo{{hasNextPage}} nodes{{{text} createdAt originalCommit{{oid}}}}}}", "reviews": f"{text} state submittedAt commit{{oid}}"}
        out: list[dict] = []
        for part, fields in parts.items():
            q = f"query($o:String!,$r:String!,$n:Int!,$c:String){{repository(owner:$o,name:$r){{pullRequest(number:$n){{{part}(first:100,after:$c){{pageInfo{{hasNextPage endCursor}} nodes{{{fields}}}}}}}}}}}"
            more, cursor = True, None
            while more:
                got = self.ask("graphql", {"query": q, "variables": {"o": owner, "r": name, "n": number, "c": cursor}})
                try:
                    page = got["data"]["repository"]["pullRequest"][part]
                    for n in page["nodes"]:
                        out += [{**n, "where": "the text of a review"}] if part == "reviews" else \
                            [{**c, "where": n["path"], "open": not n["isResolved"], "more": n["comments"]["pageInfo"]["hasNextPage"]} for c in n["comments"]["nodes"]]
                    more, cursor = page["pageInfo"]["hasNextPage"], page["pageInfo"]["endCursor"]
                except (KeyError, TypeError) as e:
                    raise No("the review comments could not be read") from e
        return out


def on_main(gh: GitHub, ref: str) -> tuple[str, str]:
    sha = gh.get(f"commits/{urllib.parse.quote(ref, safe='')}").get("sha", "")
    if not FULL_SHA.fullmatch(sha):
        raise No(f"{ref} is no commit", final=True)
    main = gh.ask(f"repos/{gh.repo}")["default_branch"]
    if gh.get(f"compare/{main}...{sha}").get("status") not in ("identical", "behind"):
        raise No(f"{sha[:12]} is not on {main}", final=True)
    return sha, main


def publish(gh: GitHub, ref: str) -> dict:
    sha, main = on_main(gh, ref)
    return {"moment": "publish", "repository": gh.repo, "ref": ref, "commit": sha, "checks": checks_passed(named(gh.listed(), "publish"), gh.runs(sha), gh.jobs, sha, "push", main)}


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
    (sha, _), owner = on_main(gh, ref), listed.get("owner")
    if not owner:
        raise No(f"{LIST} names no owner", final=True)
    yes = [a for a in gh.get(f"actions/runs/{int(run)}/approvals") if a.get("state") == "approved" and (a.get("user") or {}).get("login") == owner
           and any(e.get("name") == OVERRIDE for e in a.get("environments") or [])]
    if not yes:
        raise No(f"only {owner} can override this, by approving the run in the '{OVERRIDE}' environment", final=True)
    try:
        missing = "nothing" if publish(gh, sha) else ""
    except No as e:
        missing = str(e)
    return {"moment": "publish", "repository": gh.repo, "ref": ref, "commit": sha, "checks": [], "missing": missing, "overridden": {"by": owner, "reason": reason, "run": int(run)}}


def merge(gh: GitHub, number: int) -> dict:
    pr = gh.get(f"pulls/{number}")
    sha = pr["head"]["sha"]
    if pr.get("state") != "open" or pr.get("draft"):
        raise No("the pull request is not open for merging", final=True)
    main, branch = gh.ask(f"repos/{gh.repo}")["default_branch"], pr["head"]["ref"]
    if pr["base"]["ref"] != main or (pr["head"].get("repo") or {}).get("full_name") != gh.repo:
        raise No(f"only a branch of this repository that goes to {main} is merged this way", final=True)
    # A run belongs to a commit and a branch, not to a pull request. Another one from the same branch, or this one while it went
    # to another branch, was tested with other files than those that would be merged.
    for other in gh.every(f"pulls?state=all&head={urllib.parse.quote(gh.repo.split('/')[0] + ':' + branch)}"):
        if other["number"] != number and other["head"]["sha"] == sha and other["base"]["ref"] != main:
            raise No(f"#{other['number']} has the same commit and goes to {other['base']['ref']}; its runs cannot be told from this one's", final=True)
    listed, runs, others = gh.listed(), gh.runs(sha), gh.checks(sha)
    events = gh.every(f"issues/{number}/events")
    moved, rewritten = (max((e.get("created_at") or "9" for e in events if part in str(e.get("event"))), default="") for part in ("base", "force_pushed"))
    mine = [r for r in runs if (r.get("created_at") or "") > moved]
    checks = checks_passed(named(listed, "merge"), mine, gh.jobs, sha, "pull_request", branch)
    all_finished(runs, [r for r in others if (r.get("app") or {}).get("slug") not in ("github-actions", "coderabbitai")])
    files, commits = gh.every(f"pulls/{number}/files"), {c["sha"] for c in gh.every(f"pulls/{number}/commits")} | {sha}
    if len(commits) < (pr.get("commits") or 0):
        raise No("it has more commits than can be read, so what was said about some of them is not known", final=True)
    statuses = {c: gh.every(f"commits/{c}/statuses") for c in sorted(commits)}
    words = heard(sha, number, gh.repo, moved, others, statuses, gh.texts(number), listed.get("owner"), rewritten)
    # How many commits something critical or major was found on, answered by now or not.
    cause = root_cause(pr.get("body") or "", files, len({w.commit for w in words if not w.yes and w.by != "history"}))
    bot = next((r for r in others if r.get("name") == REVIEWER and (r.get("app") or {}).get("slug") == "coderabbitai"), {})
    review = decide(words, any(CHECKING.match(str(f.get(k) or "")) for f in files for k in ("filename", "previous_filename")), only_a_release(pr, files),
                    f"{REVIEWER} says: {(bot.get('output') or {}).get('title') or bot['status']}" if bot else "")
    return {"moment": "merge", "repository": gh.repo, "pull_request": number, "commit": sha, "checks": checks, "review": review, **({"root_cause": cause} if cause else {})}


# ── No job that publishes may go round it. ──────────────────────────────────────────────────────────────────────────────────

PUBLISHES = re.compile(r"gh\s+release\s+(?:create|edit|upload)|cargo\s+publish|(?:npm|pnpm|bun|yarn)\s+publish|twine\s+upload|maturin\s+(?:publish|upload)|uv\s+publish"
                       r"|docker\s+push|action-gh-release|gh-action-pypi-publish|release-please-action", re.I)
# A command can hide in a script. What a job is given cannot: any secret may be the key of a place things are published to.
SECRET = re.compile(r"secrets\s*(?:\.\s*(?!GITHUB_TOKEN\b)[\w*]+|\[)|toJSON\(\s*secrets|crates-io-auth-action", re.I)
WRITES = ("contents", "packages", "id-token", "deployments", "attestations")
ASKS = re.compile(r"^GodSpeedAI/SEA-Forge/\.github/actions/verified-commit@[0-9a-f]{40}$|^\./\.github/actions/verified-commit$")


MERGES = re.compile(r"gh\s+pr\s+merge|enable-pull-request-automerge|automerge-action|merge_pull_request|/merge\b.*-X\s*PUT|mergePullRequest", re.I)


# Any of these in a condition takes away "only if everything before succeeded". GitHub reads them in any case and with spaces.
STATUS = re.compile(r"\b(?:always|cancelled|failure|success)\s*\(", re.I)
CHECKOUT = re.compile(r"^actions/checkout@")


def demands(condition: str) -> set[str]:
    """What has to hold whatever else does: the parts that a top-level && joins. With a top-level || nothing has to, and neither
    has it where anything stands around ${{ }}: that is text, and GitHub takes text for true."""
    whole = re.fullmatch(r"\$\{\{(.*)\}\}", condition, re.S)
    text = re.sub(r"\s+", " ", whole.group(1) if whole else condition).strip()
    if "${{" in text or "}}" in text:
        return set()
    parts, depth, quoted, at = [""], 0, False, 0
    while at < len(text):
        c = text[at]
        quoted ^= c == "'"
        if not quoted:
            depth += (c == "(") - (c == ")")
            if depth == 0 and text[at:at + 2] in ("&&", "||"):
                if text[at:at + 2] == "||":
                    return set()
                parts.append("")
                at += 2
                continue
        parts[-1] += c
        at += 1
    return {p.strip() for p in parts}


def unguarded(name: str, doc: dict, test_images: bool = False) -> list[str]:
    jobs, out = doc.get("jobs") or {}, []

    def steps(job: dict) -> list[dict]:
        # GitHub reads the names of inputs in any case.
        return [{**s, "with": {str(k).lower(): x for k, x in (s.get("with") or {}).items()}} for s in job.get("steps") or [] if isinstance(s, dict)]

    def asking(job: dict) -> int | None:
        """Where in the job it asks for the evidence, in a way that stops the job when the answer is no."""
        if job.get("continue-on-error"):
            return None
        at = next((i for i, s in enumerate(steps(job)) if ASKS.match(str(s.get("uses", ""))) and "if" not in s and not s.get("continue-on-error")), None)
        # `./` is the checker as it stands in the files that were checked out. They have to be those of this run, and untouched: the
        # checker of the commit that is judged would judge itself.
        if at is not None and str(steps(job)[at]["uses"]).startswith("./"):
            if any(not CHECKOUT.match(str(s.get("uses", ""))) or set(s["with"]) - {"persist-credentials", "fetch-depth", "fetch-tags"} for s in steps(job)[:at]):
                return None
        # A step with a status function of its own may run after a no as well.
        return None if at is not None and any(STATUS.search(str(s.get("if", ""))) for s in steps(job)[at + 1:]) else at

    def only_if_pending(job: dict) -> bool:
        at = asking(job)
        given = (steps(job)[at].get("with") or {}) if at is not None else {}
        return str(given.get("pending-release", "")).lower() not in ("", "false") and str(given.get("expect", "any")).strip().lower() == "any"

    def upkeep(step: dict) -> bool:  # keeping the release's pull request up to date publishes nothing
        return "release-please-action" in str(step.get("uses", "")) and str((step.get("with") or {}).get("skip-github-release", "")).lower() == "true"

    def publishes(step: dict) -> bool:
        if upkeep(step):
            return False
        if "maturin-action" in str(step.get("uses", "")) and re.search(r"publish|upload", str((step.get("with") or {}).get("command", ""))):
            return True
        text = "\n".join(line for line in str(step.get("run", "")).splitlines() if not line.lstrip().startswith("#") and "--dry-run" not in line)
        return bool(PUBLISHES.search(f"{step.get('uses', '')}\n{text}") or SECRET.search(json.dumps([step.get("env"), step.get("with"), step.get("uses"), step.get("run")])))

    def may_write(job: dict) -> bool:
        p = job.get("permissions", doc.get("permissions"))
        if p is None or p == "write-all":  # what is not said is whatever the repository or the caller gives
            return True
        kinds = {k for k in WRITES if isinstance(p, dict) and p.get(k) == "write"}
        if test_images:  # named with its reason in release-evidence.json: it may push images that only tests use, and nothing else
            kinds -= {"packages"}
        return bool(kinds) and not (kinds == {"contents"} and steps(job) and all(upkeep(s) for s in steps(job)))

    for key, job in jobs.items():
        if any(MERGES.search(f"{s.get('uses', '')}\n{s.get('run', '')}") for s in steps(job)):
            out.append(f"{name}: job '{key}' merges by itself; merging is for `evidence.py merge`")
            continue
        called = str(job.get("uses", ""))
        if called.startswith("./"):  # a workflow of this repository, where its jobs are looked at
            continue
        # Anything it is given counts, wherever in the job that stands. What a command is for, nobody can read off it.
        rest = {**job, "steps": [s for s in steps(job) if not upkeep(s)]}
        given = SECRET.search(json.dumps([rest, doc.get("env")], default=str)) or job.get("secrets") == "inherit"
        if not any(publishes(s) for s in steps(job)) and not may_write(job) and not given:
            continue
        at = asking(job)
        if at is not None and not only_if_pending(job) and all(CHECKOUT.match(str(s.get("uses", ""))) for s in steps(job)[:at]):
            continue
        needs = job.get("needs") or []
        said, ok = str(job.get("if", "")), False
        for g in [needs] if isinstance(needs, str) else needs:
            if asking(jobs.get(g) or {}) is None:
                continue
            # A condition of one's own can replace "everything needed succeeded", so it has to say so of the guard itself.
            must = demands(said)
            kept = not STATUS.search(said) or f"needs.{g}.result == 'success'" in must
            # Where there was nothing to release, the guard had nothing to judge. That is no yes.
            told = not only_if_pending(jobs[g]) or f"needs.{g}.outputs.commit != ''" in must
            ok = ok or (kept and told)
        if not ok:
            out.append(f"{name}: job '{key}' can publish, and does not wait for a job that runs verified-commit")
    return out


def dropped(name: str, doc: dict, checks: list[str]) -> list[str]:
    """Of the runs that wait in one group GitHub keeps only the last. A release commit whose run was dropped can never be proved."""
    on = doc.get("on", doc.get(True)) or {}
    push = on.get("push") if isinstance(on, dict) else None
    if "push" not in on or (push and push.get("tags") and not push.get("branches")):  # a tag is pushed once
        return []
    jobs = doc.get("jobs") or {}
    named = [j for k, j in jobs.items() if (j.get("name") or k) in checks or any(ASKS.match(str(s.get("uses", ""))) for s in j.get("steps") or [] if isinstance(s, dict))]
    if not named:
        return []
    groups = [c.get("group", "") if isinstance(c, dict) else str(c) for c in [doc.get("concurrency"), *(j.get("concurrency") for j in named)] if c]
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
        out += unguarded(p.name, doc, len(str(images.get(p.name, "")).split()) > 3) + dropped(p.name, doc, (listed.get("publish") or {}).get(p.name) or [])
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
            p.add_argument("--own", default="", help="with --pending-release: the commit this run is for. The release of another one is only waited for")
            p.add_argument("--expect", default="any", help="the commit it has to be; any other, or none, is a no")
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
                if a.expect != "any" and (not a.ref or a.ref != a.expect):
                    raise No(f"the release that waits for its tag is {a.ref or 'none'}, not {a.expect or 'the one judged'}", final=True)
                if a.ref is None:
                    print("no release waits for its tag")
                    return 0
                if a.own and a.ref != a.own:
                    raise No(f"the release of {a.ref} waits for its tag, and only the release run of that commit may give it: run that one again, or start one from a branch at that commit")
            if a.what == "merge":
                evidence = merge(gh, a.pr)
            elif a.override_reason.strip():
                evidence = overridden(gh, a.ref, a.override_reason.strip(), os.environ.get("GITHUB_RUN_ID", "0"), gh.listed())
            else:
                evidence = publish(gh, a.ref)
            if a.what == "publish" and a.expect != "any" and evidence["commit"] != a.expect:
                raise No(f"{a.ref} is {evidence['commit']}, not {a.expect or 'the one named'}", final=True)
            break
        except No as e:
            # A lost runner fails a check too, and it is run again. A release waits for that as long as it waits for anything.
            if (e.final and not (e.again and a.what == "publish")) or time.monotonic() >= end:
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
