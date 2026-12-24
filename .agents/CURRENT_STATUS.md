# Current status

**Status revision:** 602

**Stage:** Issue #289 (Artifact-IP 3/3, IP-1, X11, IP-8): deduplicate IP-1 test and sync with #291

**Summary:** Deduplicated ip1_settle_registers_artifact_only_on_accepted_disposition in convergence_t10_criterion_settlement.rs to a single test function and synced feat/289-artifact-ip-cas-and-wp22-removal with origin/feat/288-artifact-ip-sfwp.

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint and cross-platform tests run in PR #292 CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- IP-7 (Horizon AN-0/AN-2 desk-door list ordering) superseded by Horizon Desk #76-#84 shipped in horizon-v0.4.0

**Next:** Verify PR #292 passes CI and CodeRabbit review, retarget onto main after #291 merges, squash-merge, and close #176.

**Evidence:**

- crates/sea-forge-server/tests/convergence_t10_criterion_settlement.rs
- crates/sea-forge-server/tests/conformance_m8_artifact.rs
