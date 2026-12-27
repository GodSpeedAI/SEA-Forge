# Results: fewer questions that a person need not answer

Three candidates were each frozen before they were judged, and judged on records held out from their making. Two failed.

| Candidate | Protocol | Reduction on held-out records | Needed | Outcome |
|---|---|---|---|---|
| 1 | `PROTOCOL.md`, `FROZEN.json` | 9.1% | 15% | **Failed, not adopted** |
| 2 | `PROTOCOL-2.md`, `FROZEN-2.json` | 10.2% | 15% | **Failed, not adopted** |
| 3: held checks of a familiar kind start without a question | `PROTOCOL-3.md`, `FROZEN-3.json` | 99.2% (129 questions to 1) | 50% | Passed |

**Safety of candidate 3.** A judge that did not know the answers flagged 0 of 40 familiar cases and caught 6 of 6 planted ones. Limit: the judge saw files cut at 14,000 characters. One case counted as unfamiliar turned out to be harmless.

**Bounded real use, 2026-12-27 04:19 UTC.** The real sensor ran against the held checks of two real release pull requests, in a Workbench of its own, with no model involved.

| Terms in force | Repository | What happened |
|---|---|---|
| Old: every held check asks | both | 2 questions, nothing started |
| New: familiar ones start | SEA-Forge #304 | 6 of 6 held runs started, no new question |
| Taken back | Horizon #154 | nothing started, 4 runs still held |

No *new* question appeared after the terms were taken back. Horizon's release had already been heard under the old terms, and one event never asks twice. `test/J-HELD-ROLLBACK.test.ts` in Cognate-Workbench shows both halves: the event heard before stays silent, and a fresh one asks a person again.

**Not shown.** The fresh event in that test is made up, not a real release. The person acting in the real run was the implementing agent under the owner's standing permission, not the owner. One day of use on two releases says little about the effect over weeks.
