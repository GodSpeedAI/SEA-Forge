# Study, second candidate: who has to look at a failing check?

**Frozen 2026-12-27, before the records it is judged on were fetched.** `FROZEN-2.json` holds the digests. Everything [PROTOCOL.md](PROTOCOL.md)
says about the burden, the situation class, the baseline, authority, rollback and real use holds here too, unless this text says otherwise.

## The first candidate failed

On its held-out part (2026-12-05 to 2026-12-27) the first rule would have asked for 558 looks where 614 were asked for: **9 percent fewer. It had
to be at least 15.** It is not adopted. The threshold was not moved, and that part of the records is spent: it cannot judge another candidate.
Whether what it folded was rightly folded was not judged, since it had failed already.

## A second cause, found on the development part

Of the 1,045 development failures, 220 were runs for a pull request in which **no job ever started**: nobody let them start, and GitHub marks
such runs failed later. All workflows of one branch do that at once, up to six for one commit, and each asked for a look. One unanswered
question was shown as many failures. The cause is again representation; the authority to start them was in one place all along.

## The candidate

The first rule, and: a run for a pull request in which no job ever started is told once for its branch, until something on that branch runs again.
A run in which jobs were listed but none failed, a workflow that never starts for a push, or a list GitHub did not give, is always news.
On the development part: 1,045 looks before, 618 after, **41 percent fewer**, 42 folded on `main`.

## What it is judged on

GodSpeed's other 15 repositories, 2026-10-04 to 2026-12-27. Only the number of failed runs in each was seen before this was frozen: 372 in 13
of them. They are other code, partly in other languages, so this also asks whether the rule holds outside the repositories it was made from.
The failures up to the end of the window are in time order as before.

## What it has to show

As in PROTOCOL.md: at least **15 percent** fewer looks. The judge gets up to 20 folded runs on `main`, up to 60 others (up to 30 of them runs that
never started) and up to 20 that were not folded though something was open, mixed and unlabelled. At most 1 wrongly folded of the others,
none on `main`; if there are fewer than 60, still at most 1. If the judge misses more than a quarter of the not folded ones, the result is inconclusive.

Limit known beforehand: the judge reads the loudest and the last lines of each failed job, not whole logs.
