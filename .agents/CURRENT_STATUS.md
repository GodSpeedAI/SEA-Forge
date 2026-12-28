# Current status

**Status revision:** 652
**Stage:** Pre-evaluation freeze for Candidate 4 held-checks study (#330 IMP-1)
**Summary:** Froze Candidate 4 protocol (with full M2 section 10 six-cause taxonomy), final merged Cognate-Workbench f389877 scripts/watch-held.ts SHA-256, and sanitized public GodSpeedAI/* release-PR datasets (held-4.dev.json and held-4.heldout.json) with zero evaluation results prior to running evaluation.
**Verified:**
- `python3 .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py --workbench ../cognate-workbench (OK)`
- `just status-check`
**Limits:**
- Evaluation has not yet been executed; Commit #2 will record post-freeze evaluation and M2 section 10 diagnosis
- Live fresh-release rollback proof remains pending final release phase
**Next:** Execute frozen scripts/watch-held.ts evaluation on held-4.dev.json and held-4.heldout.json in Commit #2 and write DIAGNOSIS-4.md and RESULTS.md update.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/study/PROTOCOL-4.md
- .agents/reports/2026-12-27-federation-closure/study/FROZEN-4.json
- .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/330
**Ledger:** .agents/OBSERVED_DEBT.md
