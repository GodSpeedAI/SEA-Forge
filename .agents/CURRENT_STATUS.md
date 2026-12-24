# Current status

**Status revision:** 595

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): pass rights_profile_ref to remaining register_verified M8 tests

**Summary:** Updated the remaining 13 register_verified calls in crates/sea-forge-artifact-ip/tests/conformance_m8.rs to supply rights_profile_ref under IP-6.

**Verified:**

- Patched all 13 remaining register_verified calls in conformance_m8.rs; cargo fmt --all clean; scripts/check-agent-context.sh passed

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; Rust compilation, clippy, and full M8 test verification run in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288: IP-2 SFWP routes + CLI cutover + IP-9) and 3 (#289: IP-1/IP-7/IP-8 gated on #175) follow in separate PRs

**Next:** Wait for PR #290 CI and CodeRabbit review, address any findings, and merge.

**Evidence:**

- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
