# Current status

**Status revision:** 658
**Stage:** Address CodeRabbit review findings on DUR-2 lessons verifier and VER-2/4/5 matrix gates (#334, #335)
**Summary:** Fixed all 8 CodeRabbit findings on PR #349 without altering TABLE, requirements.json, or FROZEN.json: remapped SF-L2 to promote_changeset.rs (the_requester_cannot_approve_their_own_promotion); replaced generic assertion needles with exact test names; added drift(check_published=False) for matrix.py build repair; rejected duplicate IDs in matrix.py and requirements.json; derived freeze integrity directly from criteria drift; asserted all 7 M2 section 18 figures in test_matrix.py; hardened verify_lessons_inventory.py to reject absent repos by default (requiring --allow-partial) and missing canonical lesson sources or declared headings.
**Verified:**
- `python3 .agents/reports/2026-12-27-federation-closure/verify_lessons_inventory.py --sea-forge . --domainforge ../fc-322/domainforge --cognate-workbench ../fc-331/cognate-workbench --horizon ../fc-335/Horizon` (13 lessons mapped across 4 repos; OK)
- `python3 -m unittest discover -s .agents/reports/2026-12-27-federation-closure -p "test_matrix.py" -v` (10/10 pass)
- `just status-check`
**Limits:**
- Federation closure remains incomplete (3/123 VERIFIED); never call complete until `matrix.py check` passes at 123/123 with 0 open material defects
- 4 open material defects recorded in defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS, DEF-SCALE-STORAGE-FOLLOWUP
- Final-revision alignment (VER-3) and live fresh-release rollback proof (IMP-4, M2.10 measures 2 and 3) remain pending the final release phase
- 21 human UX requirements (#317) require owner acceptance
**Next:** Resolve all 8 CodeRabbit threads on PR #349 and merge SEA-Forge#349, Horizon#165, and Cognate-Workbench#149 once all checks are green; then enhance qualify-release-upgrade.sh (REL-2) before releases, live proofs, independent re-checks, and owner walkthrough.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/dur2-lessons-inventory.json
- .agents/reports/2026-12-27-federation-closure/verify_lessons_inventory.py
- .agents/reports/2026-12-27-federation-closure/defects.json
- .agents/reports/2026-12-27-federation-closure/matrix.py
- .agents/reports/2026-12-27-federation-closure/test_matrix.py
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/334
**Ledger:** .agents/OBSERVED_DEBT.md
