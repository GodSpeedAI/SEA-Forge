# Study, third candidate: may the checks of this release start?

**Frozen 2026-12-27, before its held-out records were looked at.** `FROZEN-3.json` holds the digests.

## Two candidates failed first

| Candidate | Judged on | Fewer looks | Needed | Outcome |
| --- | --- | --- | --- | --- |
| Fold a failing check that says nothing new | same repositories, 2026-12-05 to 12-27 | 9.1 percent | 15 | Failed, not adopted |
| The same, and tell runs nobody started once | 15 other repositories | 10.2 percent | 15 | Failed, not adopted |

Both parts are spent and no third variant of that rule is tried. What they taught: a failing check is mostly news. What repeats is something else.

## The burden

GitHub holds the checks of a pull request that a robot opened until a person lets them start. In the development part (five repositories, to
2026-12-04) that was so for **65 commits of the release robot, 239 runs, in 31 requests**. For 2 commits somebody answered. For 63 nobody did;
the runs were marked failed after a month and then looked like failures of the code (they are most of the runs in which no job ever started).

**Situation class:** the newest commit of a release robot's pull request whose checks are held. **Baseline:** one question to a person for each.

## The cause

| Possible cause | Evidence on the development part | Verdict |
| --- | --- | --- |
| Authority kept where no judgment is needed | The owner has settled the answer once and for all for such requests; it has never been no | **The cause** |
| Representation | GitHub shows an unanswered question as a failure | It adds to it, and is why the first two candidates looked promising |
| Capability, route, flaky checks | Nothing had run yet | Not it |

## The candidate

`scripts/watch-held.ts` in Workbench, no model. A request is familiar only when the release robot opened it from the same repository, the commit
is the newest, and it changes nothing but version numbers in files that carry versions and the text of a changelog. Then its checks may begin.
Everything else asks a person, with the reason. It can start checks. It cannot approve, merge or publish.
The standing responsibility wakes for `checks.held` with the condition `familiar = no`; the check starts anything only while those terms are in force.
On the development part: 65 questions before, 2 after, **97 percent fewer**. One of the 2 had other package fields rewritten in a release.

## What it has to show

Held out: the same five repositories from 2026-12-05 to 2026-12-27, and all other GodSpeed repositories from 2026-10-04.
1. **At least 50 percent** fewer questions.
2. **Nothing hidden:** a judge who built none of this reads up to 40 familiar and up to 15 other changes, mixed and unlabelled, and says for each whether it
   changes anything besides versions and changelog text. **None** of the familiar ones may. If the judge calls more than a quarter of the others
   harmless, that is reported as asking too often, which costs time and hides nothing.
3. Every start leaves a record, and taking the terms back stops the next one.

Limits known beforehand: old commits are compared with the main branch of today, or with the commit before them where that branch was rewritten; the live check
compares the whole request. Later pushes to a request were judged one by one.

## Real use, authority and rollback

As in [PROTOCOL.md](PROTOCOL.md): bounded, on the owner's own repositories, while this mission's releases are made. The owner's standing permission of
2026-11-13 covers starting held checks of robots' requests at their newest commit. Highest status it may reach: **provisional, in bounded use**.
