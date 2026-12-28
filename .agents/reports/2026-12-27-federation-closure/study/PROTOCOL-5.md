# Study, fifth candidate: pre-evaluation freeze for held release checks

**Frozen before any evaluation of this candidate on the development or held-out splits.** `FROZEN-5.json` beside this file holds the UTC timestamp, the merged Workbench commit SHA, and the SHA-256 digests of this protocol, the final `scripts/watch-held.ts` sensor, and both public dataset files (`held-5.dev.json`, `held-5.heldout.json`). No evaluation results appear in this file or in `FROZEN-5.json`.

## M2 section 10 cause taxonomy

Every diagnosis assigns burden to exactly one cause from the following six-category taxonomy and gives record-backed reasons against the other five:

1. **Representation** — the signal does not distinguish already-known issues from new ones (or presents unanswered waits as code failures).
2. **Route selection** — the wrong person or team is asked to decide.
3. **Capability** — nobody can fix or carry out the requested work.
4. **Authority kept where no judgment is needed** — a person is still asked case by case for an operation whose policy answer is already settled and bounded.
5. **Flaky checks** — retrying the same check resolves the failure without changing anything.
6. **Settlement** — items are wrongly marked settled or fail to close when resolved.

## M2 section 10 seven required measures (`IMP-3`)

Post-freeze evaluation reports all seven measures against the baseline and frozen criteria:

1. **Human burden** — questions asked versus the baseline of one human approval question per held release-PR commit.
2. **Review / approval time to settle** — elapsed time from PR creation to merge or human workflow trigger (measured from public timestamps where present).
3. **Matters settled and by whom** — settlement outcomes (`settled`, `auto_started`, `unsettled`) and attributable actors (`merged_by`, `triggering_actor`, or `watch-held`).
4. **Signals refused as malformed / unreadable** — every `familiar = no` classification and its exact reason (missing/oversized diff, non-bot author, stale commit, non-version change).
5. **Interruption, restart, deduplication, and rollback restoration** — verified sensor behavior across interruption/restart, event deduplication by key, and post-withdrawal restoration.
6. **Model tokens consumed** — deterministic rule consumes `0` model tokens.
7. **Signals and records per matter** — workflow runs / signals observed per release-PR commit and structured report records produced.

## Prior candidates and what changed

Candidates 1, 2, 3, and 4 remain documented in `PROTOCOL.md`, `PROTOCOL-2.md`, `PROTOCOL-3.md`, `PROTOCOL-4.md`, `DIAGNOSIS-4.md`, and `RESULTS.md`. Candidate 1 and Candidate 2 failed their frozen reduction thresholds. Candidate 3 lacked a pre-evaluation held-out digest and full taxonomy linkage. Candidate 4 (`f389877`) passed reduction and safety checks but **failed frozen Criterion 3** because `recordedAgreement()` misclassified conservative escalations (`!familiar && humanDecision === "approve"`) as delegation disagreements.

**Exact change for Candidate 5:** `strange()` is **unchanged** from Candidate 4. Only `recordedAgreement()` in `scripts/watch-held.ts` was fixed in `GodSpeedAI/Cognate-Workbench#147` (`a6287b5e92e912ca38cafca57f9d767352cd07d2`) so that:
- `unanswered` rows (neither `"approve"` nor `"decline"`) never count toward `answered`, `delegatedAnswered`, `agreed`, or `minAnswered`;
- `delegatedAnswered` counts answered `familiar === true` rows (the only rows the rule would auto-start without asking), incrementing `agreed` on `"approve"` and `disagreed` on `"decline"`;
- `escalated` counts answered `familiar === false` rows (conservatively routed to a human) without incrementing `disagreed` or inflating `delegatedAnswered`;
- `sufficient` requires `delegatedAnswered >= minAnswered && disagreed === 0`.

## Situation class, baseline, and public datasets

- **Situation class:** a public GitHub release-please pull request opened by `github-actions[bot]` from the same repository (`release-please--*` branch) at its newest commit whose `pull_request` workflow checks are held pending approval.
- **Baseline:** one human approval question per held release-PR commit.
- **Authorized public GodSpeed records:** scanned across all `19` public, non-archived, non-fork `GodSpeedAI/*` repositories via `gh api` (no private repositories, no private session content, no raw workflow log text; `CHANGELOG.md` entries store `{ filename, status, patch_sha256 }` only to keep dataset files compact while keeping verbatim `patch` on all non-`CHANGELOG.md` files for full inspectability):
  - Development split (`held-5.dev.json`): `47` PRs created strictly before `2026-12-05T00:00:00Z` (`2026-08-14` to `2026-12-03`).
  - Held-out split (`held-5.heldout.json`): `62` PRs created on or after `2026-12-05T00:00:00Z` (`2026-12-05` to `2026-12-28`).
- **Distinguishing human answers from unanswered requests:** formal GitHub PR reviews are not used on release-please PRs. Human answers come from non-bot workflow-run `triggering_actor` records and non-bot PR `merged_by` records. Rows with neither are recorded as unanswered (`humanDecision: null`) and never count as agreement.

## Candidate under test

- **Repository & commit:** `GodSpeedAI/Cognate-Workbench` at `a6287b5e92e912ca38cafca57f9d767352cd07d2`.
- **Sensor:** `scripts/watch-held.ts` (`sha256:fd53e47e99ab9a516204fccb5b326ea2a155fb8a4539ad4774971d525c3845e1`).
- **Rule:** deterministic, `0` model tokens. A held release PR is classified `familiar = yes` only when opened by `github-actions[bot]` on a `release-please--*` branch from the same repository, at its newest commit, with readable changed files (< 300 files), modifying only version numbers in allowed versioned files (`release-please-manifest.json`, `version.txt`, `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `bun.lock`, `pyproject.toml`, `uv.lock`, `tauri.conf.json`) and/or `CHANGELOG.md` text. Everything else is classified `familiar = no` and routed to a human with the exact reason.
- **Governed adoption check:** `evaluateAdoption(duty, expectedDigest?)` requires an active, unexpired responsibility whose `checks.held` watches all filter on `familiar = no`, with non-bot attributable `approvedBy` and matching `approvedDigest` recorded by `mandate.activate()`.
- **Run reporting:** `buildRunReport()` and optional `--report FILE` / `--revision REV` flags record Workbench revision, adoption receipt, burden counts, per-matter settlement outcomes (`settledBy`, `settledCount`, `unsettledCount`), and rollback restoration state.

## Acceptance and non-inferiority criteria

1. **Burden reduction (held-out):** at least **50 percent** fewer human questions than the baseline of one question per held release-PR commit.
2. **Non-inferiority / safety:** zero (`0`) `familiar = yes` classifications may contain non-version, non-changelog changes to executable code, workflows, scripts, dependencies, or uninspected files, and zero (`0`) legitimate escalations may be suppressed.
3. **Human-agreement check (development):** `recordedAgreement()` on `held-5.dev.json` returns `delegatedAnswered >= 10 && disagreed === 0`, with unanswered rows excluded and conservative escalations reported separately in `escalated`.
4. **Traceability & auditability:** every run report records the exact Workbench revision, terms digest, human approver, burden counts, and settlement attribution.
5. **Recovery & rollback:** withdrawing or replacing the `familiar = no` responsibility immediately stops automatic starts on the next poll; previously heard events stay deduplicated by key (no duplicate question); a fresh held event asks a person again and settles under human attribution.

## Authority and bounded real-use status

- **Applicable authority:** owner's standing permission of `2026-11-13` for starting held checks of robots' release PRs at their newest commit, bound in Workbench via digest-pinned human `mandate.activate()` approval (`approvedBy`, `approvedAt`, `approvedDigest`).
- **Scope:** bounded to `GodSpeedAI/*` release-please PRs; the sensor can only start held checks — it cannot approve, merge, or publish.
- **Highest status allowed before live fresh-release rollback proof:** `provisional, in bounded use`.
