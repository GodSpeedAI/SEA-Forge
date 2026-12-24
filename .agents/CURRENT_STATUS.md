# Current status

**Status revision:** 599

**Stage:** Issue #288 (Artifact-IP 2/3, IP-2 & IP-9): SFWP register/transition/verify/attest routes, exclusive CLI cutover, evidence-only gates

**Summary:** Added governed SFWP verbs artifact_register, artifact_transition, artifact_verify, and artifact_attest on sea-forge-server (with verified socket identity, durable request_id correlation, and cell-owned policy enforcement), cut sea-forge-cli artifact commands exclusively over to those SFWP verbs with no direct-ledger fallback path, enforced IP-9 evidence-only boundaries refusing Gauntlet Promoted and SWE_SEED promotion ledgers as SEA-Forge authority/settlement, and ported all M8 artifact conformance tests to run end-to-end against sea-forge-server alongside new SFWP and fail-closed CLI tests.

**Verified:**

- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint, no-async-kernel, and cross-platform tests run in PR CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- Slice 3 (#289: IP-1 accepted-disposition registration, X11 per-artifact CAS pins, IP-8 WP-22 saga deletion) follows after #288

**Next:** Verify PR CI and CodeRabbit review pass cleanly, rebase onto main after #290 merges, and squash-merge #288 before starting #289.

**Evidence:**

- crates/sea-forge-artifact-ip/src/lib.rs
- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
- crates/sea-forge-server/src/artifact_ip.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/src/sfwp/mod.rs
- crates/sea-forge-server/tests/conformance_m8_artifact.rs
- crates/sea-forge-cli/src/commands/artifact.rs
- crates/sea-forge-cli/src/main.rs
- crates/sea-forge-cli/tests/conformance_m8_artifact.rs
