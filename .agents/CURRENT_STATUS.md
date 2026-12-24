# Current status

**Status revision:** 600

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): scope ledger uniqueness check to new writes and allow all downward Demote rules

**Summary:** Moved ledger-level run_id/operation_id/fork uniqueness validation out of validate_ledger_references into validate_candidate_transition_against_ledger (called only on new writes in append_transition_inner) so historical ledgers still rebuild cleanly in rebuild_materialized_views; aligned sea-forge-authority Demote rules with all strictly downward maturity edges; added transform-not-invoked assertion on rejected Cognitive re-synthesis.

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full CI and CodeRabbit re-review run on PR #290

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288, PR #291) and 3 (#289, PR #292) follow in stacked PRs

**Next:** Verify PR #290 passes CI and CodeRabbit with zero Major findings, then squash-merge and retarget #291 -> #292 onto main.

**Evidence:**

- crates/sea-forge-artifact-ip/src/lib.rs
- crates/sea-forge-authority/src/lib.rs
- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
