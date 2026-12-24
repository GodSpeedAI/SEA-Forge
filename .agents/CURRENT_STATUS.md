# Current status

**Status revision:** 601

**Stage:** Issue #288 (Artifact-IP 2/3, IP-2 & IP-9): fix conformance_m8_artifact test binary lookup and sync with #290

**Summary:** Replaced the two remaining CARGO_BIN_EXE_sea-forge references in crates/sea-forge-server/tests/conformance_m8_artifact.rs with cli_bin(), read committed transition tokens from load_ledger_records after run_governed_transition, and synced with origin/feat/176-artifact-ip-core (6d9942f9).

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint and cross-platform tests run in PR #291 CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slice 3 (#289, PR #292) follows in stacked PR

**Next:** Verify PR #291 CI and CodeRabbit review pass cleanly, retarget onto main once #290 merges, and squash-merge #288.

**Evidence:**

- crates/sea-forge-server/tests/conformance_m8_artifact.rs
