# Current status

**Status revision:** 654
**Stage:** Pre-evaluation freeze for Candidate 5 held-checks study (#330 IMP-1)
**Summary:** Froze Candidate 5 protocol (full M2 section 10 six-cause taxonomy and seven required measures), merged Cognate-Workbench a6287b5 (#147) scripts/watch-held.ts SHA-256, and sanitized public GodSpeedAI/* release-PR datasets across all 19 public non-archived non-fork repos (held-5.dev.json 47 PRs, held-5.heldout.json 62 PRs, CHANGELOG patches sha256-only) with zero evaluation results prior to running evaluation.
**Verified:**
- `python3 .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py --workbench ../fc-330-fix/cognate-workbench (OK)`
- `just status-check`
**Limits:**
- Candidate 5 evaluation has not yet been executed; Commit #4 will record post-freeze evaluation, DIAGNOSIS-5.md, and all seven M2.10 measures in RESULTS.md
- Live fresh-release rollback proof remains pending final release phase
**Next:** Evaluate merged Cognate-Workbench a6287b5 scripts/watch-held.ts on held-5.dev.json and held-5.heldout.json in Commit #4 and open SEA-Forge #330 PR.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/study/PROTOCOL-5.md
- .agents/reports/2026-12-27-federation-closure/study/FROZEN-5.json
- .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/330
**Ledger:** .agents/OBSERVED_DEBT.md
