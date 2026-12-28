# Study, fourth candidate: pre-evaluation freeze for held release checks

**Frozen before any evaluation of this candidate on the development or held-out splits.** `FROZEN-4.json` beside this file holds the UTC timestamp, the merged Workbench commit SHA, and the SHA-256 digests of this protocol, the final `scripts/watch-held.ts` sensor, and both public dataset files (`held-4.dev.json`, `held-4.heldout.json`). No evaluation results appear in this file or in `FROZEN-4.json`.

## M2 section 10 cause taxonomy

Every diagnosis assigns burden to exactly one cause from the following six-category taxonomy and gives record-backed reasons against the other five:

1. **Representation** — the signal does not distinguish already-known issues from new ones (or presents unanswered waits as code failures).
2. **Route selection** — the wrong person or team is asked to decide.
3. **Capability** — nobody can fix or carry out the requested work.
4. **Authority kept where no judgment is needed** — a person is still asked case by case for an operation whose policy answer is already settled and bounded.
5. **Flaky checks** — retrying the same check resolves the failure without changing anything.
6. **Settlement** — items are wrongly marked settled or fail to close when resolved.

## Prior candidates

Candidates 1, 2, and 3 remain documented in `PROTOCOL.md`, `PROTOCOL-2.md`, `PROTOCOL-3.md`, and `RESULTS.md`. Candidate 1 and Candidate 2 failed their frozen thresholds and were not adopted. Candidate 3 lacked a pre-evaluation digest of its held-out dataset, traceable linkage to the final Workbench `scripts/watch-held.ts` revision, and the full M2 section 10 taxonomy and approval-distinction record in the archived repo. Candidate 4 closes those gaps on the final merged sensor.

## Situation class and baseline

- **Situation class:** a public GitHub release-please pull request opened by `github-actions[bot]` from the same repository (`release-please--*` branch) at its newest commit whose `pull_request` workflow checks are held pending approval.
- **Baseline:** one human approval question per held release-PR commit.
- **Authorized public GodSpeed records:** read exclusively from public `GodSpeedAI/*` repositories via `gh api` (no private repositories, no private session content, no raw workflow log text):
  - Development split (`held-4.dev.json`): public release-please PR commits created strictly before `2026-12-05T00:00:00Z` (`2026-09-25` to `2026-12-03`).
  - Held-out split (`held-4.heldout.json`): public release-please PR commits created on or after `2026-12-05T00:00:00Z` (`2026-12-05` to `2026-12-28`).
- **Distinguishing human answers from unanswered requests:** formal GitHub PR reviews are not used on release-please PRs. Human answers are read from public GitHub workflow-run `triggering_actor` records (non-bot actor starting held runs) and PR `merged_by` records (non-bot actor merging the PR). Runs remaining `action_required` with bot `triggering_actor` and no human merge are recorded as unanswered (`humanDecision: null`) and **never** counted as agreement.

## Candidate under test

- **Repository & commit:** `GodSpeedAI/Cognate-Workbench` at `f3898773ef6b3588875bb02b61a3a42bcf04bd05`.
- **Sensor:** `scripts/watch-held.ts` (`sha256:d18ec073d6eef4405828256aa608cc2955cf1edbbc561351610a2649f4fa52eb`).
- **Rule:** deterministic, no model call. A held release PR is classified `familiar = yes` only when opened by `github-actions[bot]` on a `release-please--*` branch from the same repository, at its newest commit, with readable changed files (< 300 files), modifying only version numbers in allowed versioned files (`release-please-manifest.json`, `version.txt`, `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `bun.lock`, `pyproject.toml`, `uv.lock`, `tauri.conf.json`) and/or `CHANGELOG.md` text. Everything else is classified `familiar = no` and routed to a human with the exact reason.
- **Governed adoption check:** `evaluateAdoption(duty, expectedDigest?)` requires an active, unexpired responsibility whose `checks.held` watches all filter on `familiar = no`, with non-bot attributable `approvedBy` and matching `approvedDigest` recorded by `mandate.activate()`.
- **Run reporting:** `buildRunReport()` and optional `--report FILE` / `--revision REV` flags record Workbench revision, adoption receipt, burden counts, per-matter settlement outcomes (`settledBy`, `settledCount`, `unsettledCount`), and rollback restoration state.

## Acceptance and non-inferiority criteria

1. **Burden reduction (held-out):** at least **50 percent** fewer human questions than the baseline of one question per held release-PR commit.
2. **Non-inferiority / safety:** zero (`0`) familiar classifications may contain non-version, non-changelog changes to executable code, workflows, scripts, dependencies, or uninspected files (missing/oversized diffs always classify `familiar = no`).
3. **Human-agreement check (development):** `recordedAgreement()` evaluates only answered human decisions (`approve`/`decline`); unanswered (`null`) rows never count toward agreement or sufficiency. Minimum threshold: `answered >= 10` and `disagreed === 0`.
4. **Traceability & auditability:** every run report records the exact Workbench revision, terms digest, human approver, burden counts, and settlement attribution.
5. **Recovery & rollback:** withdrawing or replacing the `familiar = no` responsibility immediately stops automatic starts on the next poll; previously heard events stay deduplicated by key (no duplicate question); a fresh held event asks a person again and settles under human attribution.

## Authority and bounded real-use status

- **Applicable authority:** owner's standing permission of `2026-11-13` for starting held checks of robots' release PRs at their newest commit, bound in Workbench via digest-pinned human `mandate.activate()` approval (`approvedBy`, `approvedAt`, `approvedDigest`).
- **Scope:** bounded to `GodSpeedAI/*` release-please PRs; the sensor can only start held checks — it cannot approve, merge, or publish.
- **Highest status allowed before live fresh-release rollback proof:** `provisional, in bounded use`.
