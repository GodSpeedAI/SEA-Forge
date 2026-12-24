# Current status

**Status revision:** 599

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): align demote profile qualifying_value_evidence_kinds in test fixture

**Summary:** Cleared demote_profile.qualifying_value_evidence_kinds in ip4_demote_enforces_current_parent_and_allows_authority_policy so the test fixture matches the policy rule's qualifying_value_evidence_kinds: [] and reaches the SOD escalation assertion.

**Verified:**

- 49/50 conformance_m8 tests, lint (ubuntu), MSRV (1.92), and verify (windows) passed on 904036f7; fixed the single fixture mismatch on line 3551

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288, PR #291) and 3 (#289) follow in separate PRs

**Next:** Verify PR #290 passes 100% of CI and CodeRabbit re-review, then squash-merge.

**Evidence:**

- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
