# Current status

**Status revision:** 596

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): fix clippy cloned_ref_to_slice_refs in conformance_m8 tests

**Summary:** Replaced &[reg.clone()] and &[t1.clone()] with std::slice::from_ref in the new IP-3/IP-4 conformance_m8.rs tests so workspace clippy -D warnings passes cleanly.

**Verified:**

- Replaced all 4 clippy::cloned_ref_to_slice_refs findings reported by lint (ubuntu) job 159621924560; cargo fmt --all and scripts/check-agent-context.sh passed

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288: IP-2 SFWP routes + CLI cutover + IP-9) and 3 (#289: IP-1/IP-7/IP-8 gated on #175) follow in separate PRs

**Next:** Wait for PR #290 CI and CodeRabbit review, address any findings, and merge.

**Evidence:**

- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
