# Current status

**Status revision:** 598

**Stage:** Issue #287 (Artifact-IP 1/3, IP-3..IP-6): fix type alias and test fixture calls in PR #290

**Summary:** Added RebuiltArtifacts type alias to satisfy clippy::type_complexity and aligned the new conformance_m8.rs regression tests with the file's register(ArtifactRegistrationInput) and ArtifactGateProfile helpers.

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint/tests run in PR #290 CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slices 2 (#288: IP-2 SFWP routes + CLI cutover + IP-9) and 3 (#289: IP-1, IP-8, X11 re-anchored after #175 closed) follow in separate PRs

**Next:** Verify PR #290 CI and CodeRabbit re-review pass cleanly, then squash-merge and continue with Slice 2 (#288).

**Evidence:**

- crates/sea-forge-artifact-ip/src/lib.rs
- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
