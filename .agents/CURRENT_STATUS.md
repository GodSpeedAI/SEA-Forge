# Current status

**Status revision:** 603

**Stage:** Issue #289 (Artifact-IP 3/3, IP-1, X11, IP-8): align CAS pin conflict error_class test and sync #291

**Summary:** Updated conformance_m8_sfwp_cas_pin_and_ip1_refuses_plain_receipt_registration to assert the typed artifact_pin_conflict error_class on stale expected_digest CAS pin refusal, and synced feat/289-artifact-ip-cas-and-wp22-removal with origin/feat/288-artifact-ip-sfwp (6a3e136a).

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint and cross-platform tests run in PR #292 CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- IP-7 (Horizon AN-0/AN-2 desk-door list ordering) superseded by Horizon Desk #76-#84 shipped in horizon-v0.4.0

**Next:** Verify PR #292 passes CI and CodeRabbit review, retarget onto main after #291 merges, squash-merge, and close #176.

**Evidence:**

- crates/sea-forge-server/tests/conformance_m8_artifact.rs
