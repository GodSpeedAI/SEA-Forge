# Current status

**Status revision:** 602

**Stage:** Issue #288 (Artifact-IP 2/3, IP-2 & IP-9): trust canonical sibling sea-forge binary from sea-forge-server

**Summary:** Updated sea-forge-authority untrusted_executable so sea-forge-server may invoke its canonical sibling sea-forge binary for governed transition_env evaluators while preserving exact executable pinning, and updated conformance_m8_artifact TestServer to spawn the real sea-forge-server binary.

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint and cross-platform tests run in PR #291 CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slice 3 (#289, PR #292) follows in stacked PR

**Next:** Verify PR #291 CI and CodeRabbit review pass cleanly, retarget onto main once #290 merges, and squash-merge #288.

**Evidence:**

- crates/sea-forge-authority/src/lib.rs
- crates/sea-forge-server/tests/conformance_m8_artifact.rs
