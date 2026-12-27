# Study: who has to look at a failing check?

**DRAFT, not frozen yet.** Fill in the two DEV_ places from the development part, then freeze it, before any held-out log is read. The digests go in

## The burden, on real records

GodSpeed's five repositories (SEA-Forge, Workbench, Horizon, DomainForge, Cognate) ran 10,778 workflow runs between 2026-10-04 and
2026-12-27. Every failed run asks somebody to look. The records are the owner's own CI history, read with the owner's sign-in. No log text is
kept, only digests of error lines, and nothing went to an outside model.

**Situation class:** a finished workflow run whose first try failed. A run made green by trying again still counts as failed.
**Baseline:** one look for each such run.
**Split, by date and fixed before any outcome was read:** development up to 2026-12-04, held out from 2026-12-05.

## The cause

| Possible cause | Evidence on the development part | Verdict |
| --- | --- | --- |
| Representation: the signal does not say whether this is already known | DEV_CAUSE | **The cause** |
| Route selection: the wrong person or team is asked | One steward owns all five; nothing to choose between | Not it |
| Capability: nobody can fix it | Most open failures are followed by a pass on the same branch | Not it |
| Authority: somebody waits for permission | No failed run in this class waits for an approval | Not it |
| Flaky checks: trying again would do | 42 of 814 were tried again, 34 went green: 4 percent | A small part |
| Settlement: failures wrongly called settled | A pass is the only thing that closes one | Not it |

## What was tried first and dropped

Folding a failure when the same **job and step names** were already failing. On the development part it would have asked 48 percent less, but
in 7 percent of the judged cases the log told of something else altogether, and in another 18 percent of something more. Steps such as
`just verify` say nothing about the cause. It would have hidden real problems, so it is not the candidate.

## The candidate

A standing responsibility that watches `check.failed` gains the condition `news = yes`. `news` is worked out by `scripts/watch-checks.ts` in
Workbench, with no model: "no" only when every failed job was already failing in this workflow on this branch since it last passed, and none
wrote an error line that was not there before. A log that is gone or silent is always news. DEV_RESULT

## What it has to show on the held-out part

1. **Burden:** at least 15 percent fewer looks than the baseline.
2. **Nothing legitimate hidden (non-inferiority):** a judge who built none of this reads the logs, without being told which runs were folded:
   60 folded runs drawn by the seed below, all folded runs on `main` among them up to 20 more, and 20 runs that were not folded. The question: does this run tell of a
   problem that the earlier open ones did not? At most 1 of the 60 may be wrongly folded, and none on `main`. If the judge misses more than 5
   of the 20 others, the judge is not good enough and the result is inconclusive.
3. **Every failure stays on record:** a folded run is still a recorded signal that can be opened, and only a pass closes a failure.
4. **Cost:** no model call; at most one request for each failed run and one for each failed job's log.

## In real use, bounded

On the owner's own repositories, for the runs that happen while this mission's changes are being merged: first with the old terms, then with
the condition, then with the old terms again. Reported: looks asked for, time to choose and approve the change, matters settled and by whom,
signals refused as malformed, what happens when the sensor is stopped and started, model tokens, and signals and records per matter.
This is a short window. It can show that the change works and can be undone, not that it holds for months.

**Authority:** the person who answers for the organization approves the new terms by their digest. The team that proposes it cannot.
**Rollback:** the earlier terms are approved again; the next repeated failure must ask a person again. Rolled back at once if one real problem is found hidden.

**Status it may reach:** "provisional, in bounded use" at most. The earlier 40 to 10 result used invented readings and stays labelled synthetic.

Seed for drawing runs: `godspeed-checks-2026-12-27`.
