# Current status

**Status revision:** 656
**Stage:** Address CodeRabbit review comments on Candidate 4 & 5 study PR #348 (#330)
**Summary:** Fixed all 7 CodeRabbit review findings on PR #348 without modifying any frozen file: distinguished 38/39 merged PRs from the 2 human-triggered closed-without-merge PRs (Cognate#38, SEA-Forge#54) in DIAGNOSIS-4.md and DIAGNOSIS-5.md; marked M2.10 rows 2 and 3 incomplete in offline replay in RESULTS.md; hardened verify_study_digests.py to check nested keys, closed freeze schemas, and skipped sensor checks (with --workbench-c4); added reproducible evaluate_candidate.ts script; carried forward the unresolved federation-closure limit and recorded exact relative executable commands.
**Verified:**
- `python3 .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py --workbench-c4 ../cognate-workbench --workbench ../../fc-330-fix/cognate-workbench` (from repo root; OK: all pinned components verified)
- `bun run .agents/reports/2026-12-27-federation-closure/study/evaluate_candidate.ts --sensor ../cognate-workbench/scripts/watch-held.ts --dev .agents/reports/2026-12-27-federation-closure/study/held-4.dev.json --heldout .agents/reports/2026-12-27-federation-closure/study/held-4.heldout.json` (from repo root; matches DIAGNOSIS-4.md and RESULTS.md)
- `bun run .agents/reports/2026-12-27-federation-closure/study/evaluate_candidate.ts --sensor ../../fc-330-fix/cognate-workbench/scripts/watch-held.ts --dev .agents/reports/2026-12-27-federation-closure/study/held-5.dev.json --heldout .agents/reports/2026-12-27-federation-closure/study/held-5.heldout.json` (from repo root; matches DIAGNOSIS-5.md and RESULTS.md)
- `just status-check`
- `cargo fmt --all -- --check`
**Limits:**
- Federation closure requirements remain unsettled until fixes merge, release, and pass independent re-checks
- M2.10 measures 2 (candidate settlement time) and 3 (observed candidate settlement outcomes) remain incomplete in offline replay until live bounded run
- Status capped at provisional, in bounded use until live fresh-release rollback proof runs in the final release phase
- 40 to 10 result remains labelled synthetic
**Next:** Resolve all 7 CodeRabbit review threads on PR #348, wait for checks green, merge PR #348, and proceed to #332 (UX-10, UX-11, UX-16) with axe-core devDependency approved by owner.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/study/DIAGNOSIS-4.md
- .agents/reports/2026-12-27-federation-closure/study/DIAGNOSIS-5.md
- .agents/reports/2026-12-27-federation-closure/study/RESULTS.md
- .agents/reports/2026-12-27-federation-closure/study/verify_study_digests.py
- .agents/reports/2026-12-27-federation-closure/study/evaluate_candidate.ts
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/330
**Ledger:** .agents/OBSERVED_DEBT.md
