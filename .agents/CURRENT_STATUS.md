# Current status

**Status revision:** 597

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): address all CodeRabbit review findings

**Summary:** Allowed governed Demote transition and SOD rules in sea-forge-authority, enforced current-stage parent binding and pre-commit rebuild/ledger uniqueness checks before committing artifact transitions, switched rebuild fork keys to exact (result_artifact_id, sorted_parents) tuples, enlarged and pre-allocated CLI transition operation_id before settlement, and added regression tests including transform-not-invoked assertions.

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint/tests run in PR #290 CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288: IP-2 SFWP routes + CLI cutover + IP-9) and 3 (#289: IP-1, IP-8, X11 re-anchored after #175 closed) follow in separate PRs

**Next:** Verify PR #290 CI and CodeRabbit re-review pass cleanly, then squash-merge and continue with Slice 2 (#288).

**Evidence:**

- crates/sea-forge-authority/src/lib.rs
- crates/sea-forge-artifact-ip/src/lib.rs
- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
- crates/sea-forge-cli/src/commands/artifact.rs
