# Current status

**Status revision:** 653
**Stage:** Candidate 4 post-freeze evaluation and Criterion 3 failure (#330 IMP-1, IMP-2)
**Summary:** Recorded Candidate 4 post-freeze evaluation against Cognate-Workbench f389877 without altering any frozen Candidate 4 file: 93.33% dev and 96.67% held-out reduction, 0 safety violations, 37/37 dev and 54/54 held-out answered familiar PRs approved; failed frozen Criterion 3 (recordedAgreement disagreed=3 on dev, disagreed=2 on held-out) because conservative escalations were misclassified as disagreements.
**Verified:**
- `bun evaluation of Cognate-Workbench f389877 scripts/watch-held.ts on held-4.dev.json and held-4.heldout.json`
- `python3 .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py --workbench ../cognate-workbench (OK)`
- `just status-check`
**Limits:**
- Candidate 4 failed frozen Criterion 3 and is not adopted
- Live fresh-release rollback proof remains pending final release phase
**Next:** Merge Cognate-Workbench recordedAgreement fix, then freeze Candidate 5 protocol and fresh public datasets before evaluation.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/study/DIAGNOSIS-4.md
- .agents/reports/2026-12-27-federation-closure/study/RESULTS.md
- .agents/reports/2026-12-27-federation-closure/study/FROZEN-4.json
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/330
**Ledger:** .agents/OBSERVED_DEBT.md
