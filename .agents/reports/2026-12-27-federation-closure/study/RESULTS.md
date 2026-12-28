# Results: fewer questions that a person need not answer

Three candidates were each frozen before they were judged, and judged on records held out from their making. Two failed.

| Candidate | Protocol | Reduction on held-out records | Needed | Outcome |
|---|---|---|---|---|
| 1 | `PROTOCOL.md`, `FROZEN.json` | 9.1% | 15% | **Failed, not adopted** |
| 2 | `PROTOCOL-2.md`, `FROZEN-2.json` | 10.2% | 15% | **Failed, not adopted** |
| 3: held checks of a familiar kind start without a question | `PROTOCOL-3.md`, `FROZEN-3.json` | 99.2% (129 questions to 1) | 50% | Passed |
| 4: final sensor (`f389877`) on public release PRs | `PROTOCOL-4.md`, `FROZEN-4.json` | 96.67% (60 questions to 2) | 50% and Criterion 3 (`disagreed === 0`) | **Failed Criterion 3, not adopted** |
| 5: escalation-aware `recordedAgreement()` (`a6287b5`) on all 19 public repos | `PROTOCOL-5.md`, `FROZEN-5.json` | 95.16% (62 questions to 3) | 50%, 0 safety violations, Criterion 3 | **Passed — provisional, in bounded use** |

**Safety of candidate 3.** A judge that did not know the answers flagged 0 of 40 familiar cases and caught 6 of 6 planted ones. Limit: the judge saw files cut at 14,000 characters. One case counted as unfamiliar turned out to be harmless.

**Bounded real use, 2026-12-27 04:19 UTC.** The real sensor ran against the held checks of two real release pull requests, in a Workbench of its own, with no model involved.

| Terms in force | Repository | What happened |
|---|---|---|
| Old: every held check asks | both | 2 questions, nothing started |
| New: familiar ones start | SEA-Forge #304 | 6 of 6 held runs started, no new question |
| Taken back | Horizon #154 | nothing started, 4 runs still held |

No *new* question appeared after the terms were taken back. Horizon's release had already been heard under the old terms, and one event never asks twice. `test/J-HELD-ROLLBACK.test.ts` in Cognate-Workbench shows both halves: the event heard before stays silent, and a fresh one asks a person again.

**Not shown.** The fresh event in that test is made up, not a real release. The person acting in the real run was the implementing agent under the owner's standing permission, not the owner. One day of use on two releases says little about the effect over weeks.

## Candidate 4: post-freeze evaluation (`DIAGNOSIS-4.md`)

Evaluated after Commit #1 freeze (`6e64cdd4`, `FROZEN-4.json`, `2026-12-28T20:55:25+00:00`) using `GodSpeedAI/Cognate-Workbench` `f3898773ef6b3588875bb02b61a3a42bcf04bd05` (`scripts/watch-held.ts` `sha256:d18ec073d6eef4405828256aa608cc2955cf1edbbc561351610a2649f4fa52eb`). Frozen files (`PROTOCOL-4.md`, `FROZEN-4.json`, `held-4.dev.json`, `held-4.heldout.json`) were not edited after freeze.

- **Development (`held-4.dev.json`, 45 PRs, 2026-09-25..2026-12-03):** 42 `familiar = yes`, 3 `familiar = no` (`Cognate#35`, `Cognate#37`, `Horizon#47`), **93.33% reduction** (45 to 3), **0 safety violations** across all 42 familiar PRs. `recordedAgreement()` returned `{ answered: 40, agreed: 37, disagreed: 3, sufficient: false }` (37/37 answered familiar PRs human-approved, 0 declines; 5 unanswered closed without merge).
- **Held-out (`held-4.heldout.json`, 60 PRs, 2026-12-05..2026-12-28):** 58 `familiar = yes`, 2 `familiar = no` (`Cognate#130` unicode unescape in `profiles/harness/package.json`, `DomainForge#201` `.rs`/`.py`/`.ts` golden-hash test updates), **96.67% reduction** (60 to 2, needed >= 50%), **0 safety violations** across all 58 familiar PRs. `recordedAgreement()` returned `{ answered: 56, agreed: 54, disagreed: 2, sufficient: false }` (54/54 answered familiar PRs human-approved, 0 declines; 4 unanswered).
- **Outcome:** **Failed frozen Criterion 3 — not adopted.** `recordedAgreement()` at `f389877` misclassified conservative escalations (`!familiar && humanDecision === "approve"`) as `disagreed`, causing `sufficient: false` against the frozen `disagreed === 0` threshold. Earlier `40 to 10` result remains labelled **synthetic**.

## Candidate 5: post-freeze evaluation, seven M2 §10 measures, and `IMP-4` status (`DIAGNOSIS-5.md`)

Evaluated after Commit #3 freeze (`5b483576`, `FROZEN-5.json`, `2026-12-28T21:35:19+00:00`) using merged `GodSpeedAI/Cognate-Workbench` `a6287b5e92e912ca38cafca57f9d767352cd07d2` (`scripts/watch-held.ts` `sha256:fd53e47e99ab9a516204fccb5b326ea2a155fb8a4539ad4774971d525c3845e1`, PR `#147`). Frozen files (`PROTOCOL-5.md`, `FROZEN-5.json`, `held-5.dev.json`, `held-5.heldout.json`) were not modified after freeze. Earlier `40 to 10` result remains labelled **synthetic**.

- **Development (`held-5.dev.json`, 47 PRs across 5 repos, 2026-08-14..2026-12-03):** 42 `familiar = yes`, 5 `familiar = no`, **89.36% reduction** (47 to 5), **0 safety violations**, **0 legitimate escalations suppressed**. `recordedAgreement()`: `{ answered: 41, unanswered: 6, delegatedAnswered: 37, agreed: 37, disagreed: 0, escalated: 4, sufficient: true }`.
- **Held-out (`held-5.heldout.json`, 62 PRs across 6 repos, 2026-12-05..2026-12-28):** 59 `familiar = yes`, 3 `familiar = no` (`Cognate#130` unicode unescape in `profiles/harness/package.json`, `swe_seed#19` `.github/release-please-manifest.json` `{}` -> `{".":"0.1.0"}`, `DomainForge#201` `.rs`/`.py`/`.ts` golden-hash test updates), **95.16% reduction** (62 to 3, needed >= 50%), **0 safety violations**, **0 legitimate escalations suppressed**. `recordedAgreement()`: `{ answered: 58, unanswered: 4, delegatedAnswered: 55, agreed: 55, disagreed: 0, escalated: 3, sufficient: true }`.

### All seven M2 section 10 measures (`IMP-3`)

| # | Measure | Baseline (held-out, 62 PRs) | Candidate 5 (held-out, 62 PRs) | Frozen criterion / outcome |
| --- | --- | --- | --- | --- |
| 1 | **Human burden** | `62` approval questions (1 per held release-PR commit) | `3` questions (`59` familiar auto-startable) — **95.16% reduction** (dev: `47 -> 5`, **89.36%**) | >= 50% reduction: **Passed** |
| 2 | **Review / approval time to settle** | Median `0.14 h` to first human workflow trigger; median `0.75 h` to PR merge (dev: `1.79 h` trigger, `1.87 h` merge) | **Unavailable in offline replay** (candidate elapsed time from PR creation to merge or human workflow trigger requires a live bounded run; not substituted with check-start wait) | **Incomplete** (pending live bounded run) |
| 3 | **Matters settled and by whom** | Historical baseline: `58` PRs merged & triggered by `SPRIME01`, `0` declined, `4` unanswered (`RealityTrace#39` closed, `SEA-Forge#338` / `Horizon#163` / `DomainForge#207` open with `action_required`) | **Unavailable in offline replay** (candidate `settled`, `auto_started`, and `unsettled` outcome breakdown with attribution requires a live bounded run; `delegatedAnswered: 55` is replay agreement, not observed workflow starts) | **Incomplete** (pending live bounded run; replay shows **0** safety violations, **0** legitimate escalations suppressed) |
| 4 | **Signals refused / escalated (with exact reasons)** | `0` classified before delegation | `3` held-out (`Cognate#130`, `swe_seed#19`, `DomainForge#201`) and `5` dev (`NeatCode#1`, `#2`, `Cognate#35`, `#37`, `Horizon#47`) routed to a human with exact reason | Unreadable/non-version diffs always route `familiar = no`: **Passed** |
| 5 | **Interruption, restart, deduplication & rollback** | Manual only | Deduplicates by `repo/number/sha`; `evaluateAdoption()` checks live active unexpired `familiar = no` duty + non-bot `approvedBy` + matching `approvedDigest`; withdrawal halts auto-starts on next poll and fresh events ask a person again (`test/J-HELD-ROLLBACK.test.ts` passed in Workbench PR `#147` CI) | Verified in integration test; live fresh-release rollback pending final release phase |
| 6 | **Model tokens consumed** | `0` | `0` (deterministic rule, no model call) | No model dependency: **Passed** |
| 7 | **Signals and records per matter** | `416` workflow runs across `62` held-out PRs (`6.71` avg/PR; dev: `153` runs across `47` PRs, `3.26` avg/PR) | `1` structured event (`checks.held`) per held PR commit + `1` optional `--report` JSON record per run | Traceable per matter and run revision |

### Status and `IMP-4` bounded real-use honesty

- **Status:** **`provisional, in bounded use`** (the highest status permitted by `PROTOCOL-5.md` prior to live fresh-release rollback proof).
- **`IMP-4` status:** Governed adoption checks (`evaluateAdoption()`), digest-pinned human approval persistence (`mandate.activate()`), structured run reporting (`--report` / `--revision` / `buildRunReport()`), deduplication, and post-withdrawal restoration are implemented and passing in `GodSpeedAI/Cognate-Workbench` `a6287b5` (`test/watch-held.test.ts`, `test/burden-deterministic.test.ts`, `test/J-HELD-ROLLBACK.test.ts` — CI 14/14 green in PR `#147`). Live fresh-release bounded use and withdrawal on real fresh release PRs (including `SEA-Forge#338`, `Horizon#163`, `DomainForge#207`, or the next release-please PRs) remain to be executed during the final release phase.
