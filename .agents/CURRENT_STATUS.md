# Current status

**Status revision:** 657
**Stage:** Add DUR-2 lessons inventory verifier and VER-2/4/5 matrix gates (#334, #335)
**Summary:** Added DUR-2 cross-repo lessons-to-checks inventory and verifier (13 lessons across SEA-Forge, DomainForge, Cognate-Workbench, and Horizon), added defects.json tracking 4 open material defects, hardened matrix.py without altering TABLE, requirements.json, or FROZEN.json (checks requirements.json vs FROZEN.json, approved_by/at, 11 M2 section 3 fields, open material defects, and prints all 7 M2 section 18 figures plus incomplete blocker summary), and added 6 unit tests in test_matrix.py covering positive and negative gate paths.
**Verified:**
- `python3 .agents/reports/2026-12-27-federation-closure/verify_lessons_inventory.py --sea-forge . --domainforge ../fc-322/domainforge --cognate-workbench ../fc-331/cognate-workbench --horizon ../fc-335/Horizon` (13 lessons mapped across 4 repos; OK)
- `python3 -m unittest discover -s .agents/reports/2026-12-27-federation-closure -p "test_matrix.py" -v` (6/6 pass)
- `python3 .agents/reports/2026-12-27-federation-closure/matrix.py report` (3/123 VERIFIED, 4 open material defects listed, 7 M2 section 18 figures printed)
- `just status-check`
**Limits:**
- Federation closure remains incomplete (3/123 VERIFIED); never call complete until `matrix.py check` passes at 123/123 with 0 open material defects
- 4 open material defects recorded in defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS, DEF-SCALE-STORAGE-FOLLOWUP
- Final-revision alignment (VER-3) and live fresh-release rollback proof (IMP-4, M2.10 measures 2 and 3) remain pending the final release phase
- 21 human UX requirements (#317) require owner acceptance
**Next:** Open and merge the SEA-Forge PR for #334/#335, fix all 16 CodeRabbit review threads and merge Cognate-Workbench#149 (#331), merge Horizon#165 (#335), then enhance qualify-release-upgrade.sh (REL-2) before releases, live proofs, independent re-checks, and owner walkthrough.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/dur2-lessons-inventory.json
- .agents/reports/2026-12-27-federation-closure/verify_lessons_inventory.py
- .agents/reports/2026-12-27-federation-closure/defects.json
- .agents/reports/2026-12-27-federation-closure/matrix.py
- .agents/reports/2026-12-27-federation-closure/test_matrix.py
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/334
**Ledger:** .agents/OBSERVED_DEBT.md
