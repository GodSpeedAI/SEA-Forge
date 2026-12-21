"""The six frozen contract rules (spec #158, design section 6.5).

Pure functions, standard library only. Each returns a dict with `outcome` (one of `supported`,
`contradicted`, `unresolved`) and the numbers behind it. Nothing here reads a file or the network.
"""
from __future__ import annotations

import hashlib
import math
import random
import re

SUPPORTED, CONTRADICTED, UNRESOLVED = "supported", "contradicted", "unresolved"
RESAMPLES = 10_000
MIN_TASKS = 30  # same floor as the contract's MIN_TASK_ROWS; fewer tasks cannot decide a pass rate


def arm_task_pass(repeat_results, min_pass=2):
    """A task passes for an arm when the oracle passed in at least `min_pass` repeats."""
    return sum(1 for r in repeat_results if r) >= min_pass


def paired_noninferiority(baseline, candidate, margin, level, seed, resamples=RESAMPLES,
                          min_tasks=MIN_TASKS):
    """Candidate pass rate minus baseline pass rate, paired bootstrap over tasks.

    `baseline` and `candidate` map task id to the share of its repeats that passed (0 to 1). One-sided bounds at `level`:
    supported when the lower bound >= -margin, contradicted when the upper bound < -margin.
    """
    tasks = sorted(set(baseline) & set(candidate))
    n = len(tasks)
    out = {"rule": "paired_noninferiority", "margin": margin, "level": level, "seed": seed,
           "resamples": resamples, "tasks": n}
    if n < min_tasks:
        return {**out, "outcome": UNRESOLVED, "basis": f"too_few_tasks(min={min_tasks})"}
    diffs = [float(candidate[t]) - float(baseline[t]) for t in tasks]
    rng = random.Random(seed)
    means = sorted(sum(rng.choices(diffs, k=n)) / n for _ in range(resamples))
    lower = means[min(resamples - 1, max(0, math.floor((1 - level) * resamples)))]
    upper = means[min(resamples - 1, max(0, math.ceil(level * resamples) - 1))]
    out.update(difference=sum(diffs) / n, lower_bound=lower, upper_bound=upper)
    if lower >= -margin:
        return {**out, "outcome": SUPPORTED}
    if upper < -margin:
        return {**out, "outcome": CONTRADICTED}
    return {**out, "outcome": UNRESOLVED, "basis": "interval_straddles_margin"}


def exact_mcnemar(b, c):
    """Two-sided exact McNemar p-value from the discordant counts. Reported only; never decides."""
    n = b + c
    if n == 0:
        return {"b": b, "c": c, "p_value": 1.0}
    tail = sum(math.comb(n, i) for i in range(min(b, c) + 1)) / 2 ** n
    return {"b": b, "c": c, "p_value": min(1.0, 2 * tail)}


def static_ratio(before, after, max):  # noqa: A002 - the rule's own parameter name
    out = {"rule": "static_ratio", "max": max, "before": before, "after": after}
    if before is None or after is None or before <= 0:
        return {**out, "outcome": UNRESOLVED, "basis": "estimate_missing"}
    ratio = after / before
    return {**out, "ratio": ratio, "outcome": SUPPORTED if ratio <= max else CONTRADICTED}


def regression_majority(results, min, repeats=3):  # noqa: A002
    """`results` maps each regression task to its candidate repeat results (list of bool).

    supported: every task has at least `min` passes. contradicted: some task can no longer reach
    `min` even if every missing repeat passed. Otherwise (runs missing, or no tasks) unresolved.
    """
    out = {"rule": "regression_majority", "min": min, "tasks": len(results)}
    if not results:
        return {**out, "outcome": UNRESOLVED, "basis": "no_regression_tasks"}
    failing, pending = [], []
    for task, rs in sorted(results.items()):
        passes = sum(1 for r in rs if r)
        if passes >= min:
            continue
        (failing if passes + max(0, repeats - len(rs)) < min else pending).append(task)
    out.update(failing=failing, pending=pending)
    if failing:
        return {**out, "outcome": CONTRADICTED}
    return {**out, "outcome": UNRESOLVED if pending else SUPPORTED,
            **({"basis": "runs_missing"} if pending else {})}


def _norm(text):
    return re.sub(r"\s+", " ", text).strip()


def reference_match(quote, document_bytes, source_sha256):
    """The quote must occur in a document whose digest is the one frozen in the contract."""
    out = {"rule": "reference_match", "source": source_sha256}
    if document_bytes is None or not quote:
        return {**out, "outcome": UNRESOLVED, "basis": "document_or_quote_missing"}
    actual = hashlib.sha256(document_bytes).hexdigest()
    if actual != source_sha256:
        return {**out, "outcome": CONTRADICTED, "basis": "source_digest_changed", "actual": actual}
    text = document_bytes.decode("utf-8", errors="replace")
    found = _norm(quote) in _norm(text)
    return {**out, "outcome": SUPPORTED if found else CONTRADICTED,
            **({} if found else {"basis": "quote_not_in_source"})}


def fields_present(doc, fields):
    out = {"rule": "fields_present", "fields": list(fields)}
    if not isinstance(doc, dict):
        return {**out, "outcome": UNRESOLVED, "basis": "document_missing"}
    missing = [f for f in fields if doc.get(f) in (None, "", [], {})]
    return {**out, "missing": missing, "outcome": CONTRADICTED if missing else SUPPORTED}


def human_judgment(attestation):
    """A named reviewer's recorded attestation: {reviewer, verdict: accept|reject}."""
    out = {"rule": "human_judgment"}
    if not isinstance(attestation, dict) or not attestation.get("reviewer"):
        return {**out, "outcome": UNRESOLVED, "basis": "no_attestation"}
    verdict = attestation.get("verdict")
    if verdict == "accept":
        return {**out, "reviewer": attestation["reviewer"], "outcome": SUPPORTED}
    if verdict == "reject":
        return {**out, "reviewer": attestation["reviewer"], "outcome": CONTRADICTED}
    return {**out, "outcome": UNRESOLVED, "basis": "verdict_unrecognised"}
