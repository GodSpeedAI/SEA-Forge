# Results: fewer questions that a person need not answer

Three candidates were each frozen before they were judged, and judged on records held out from their making. Two failed.

| Candidate | Protocol | Reduction on held-out records | Needed | Outcome |
|---|---|---|---|---|
| 1 | `PROTOCOL.md`, `FROZEN.json` | 9.1% | 15% | **Failed, not adopted** |
| 2 | `PROTOCOL-2.md`, `FROZEN-2.json` | 10.2% | 15% | **Failed, not adopted** |
| 3: held checks of a familiar kind start without a question | `PROTOCOL-3.md`, `FROZEN-3.json` | 99.2% (129 questions to 1) | 50% | Passed |
| 4: final sensor (`f389877`) on public release PRs | `PROTOCOL-4.md`, `FROZEN-4.json` | 96.67% (60 questions to 2) | 50% and Criterion 3 (`disagreed === 0`) | **Failed Criterion 3, not adopted** |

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
