# Current status

**Status revision:** 594

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): registration rights/Other guards, forward Demote, per-transition IDs

**Summary:** Implemented the core sea-forge-artifact-ip rules settled on #176: register() refuses ArtifactType::Other (IP-5, while keeping the variant for deserializing stored records) and requires a non-empty rights_profile_ref (IP-6); added TransitionKind::Demote as a forward Promote transition that strictly lowers recognized_stage with linear-chain fork detection in rebuild() and exposed `sea-forge artifact demote` (IP-4); added per-transition operation_id and enforced distinct per-transition operation_id and run_id across transitions (IP-3).

**Verified:**

- Updated M8 conformance fixtures and added dedicated IP-3, IP-4, IP-5, and IP-6 conformance tests in crates/sea-forge-artifact-ip/tests/conformance_m8.rs
- cargo fmt --all clean; scripts/check-agent-context.sh passed

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; Rust compilation, clippy, and full M8 test verification run in PR CI (no local heavy cargo fallback per remote-build policy)
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288: IP-2 SFWP routes + CLI cutover + IP-9) and 3 (#289: IP-1/IP-7/IP-8 gated on #175) follow in separate PRs

**Next:** Wait for PR CI and CodeRabbit review on #287, fix any findings, and merge.

**Evidence:**

- crates/sea-forge-artifact-ip/src/lib.rs
- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
- crates/sea-forge-cli/src/main.rs
- crates/sea-forge-cli/src/commands/artifact.rs
- crates/sea-forge-cli/tests/conformance_m8_artifact.rs
