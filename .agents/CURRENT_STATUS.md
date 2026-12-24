# Current status

**Status revision:** 601

**Stage:** Issue #289 (Artifact-IP 3/3, IP-1, X11, IP-8): accepted-disposition registration, per-artifact CAS pins, WP-22 saga removal

**Summary:** Wired IP-1 accepted-disposition artifact registration into cep_authority::settle (refusing registration on plain receipts without an accepted criterion or supported comparison disposition), added X11 per-artifact compare-and-swap activation pins (pin_artifact_cas / current_artifact_pin and SFWP artifact_pin / artifact_pin_get verbs), and deleted the WP-22 promotion saga (crates/sea-forge-case-runner/src/promotion.rs and tests/promotion_saga.rs) after recording a zero-caller audit across crates/, justfile, .github/, and scripts/.

**Verified:**

- Zero-caller audit confirmed 0 production callers of sea_forge_case_runner::promotion outside its own mod declaration and promotion_saga.rs test
- cargo fmt --all -- --check and scripts/check-agent-context.sh passed locally; full workspace lint and cross-platform tests run in PR CI

**Limits:**

- Remote build worker oracle-build failed closed with source digest mismatch (exit 4) on git worktree sync; full clippy and test verification runs in PR CI
- Carried forward: a cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- IP-7 (Horizon AN-0/AN-2 desk-door list ordering) superseded by Horizon Desk #76-#84 shipped in horizon-v0.4.0

**Next:** Verify PRs #290, #291, and #289 pass CI and CodeRabbit reviews, merge in order (#290 -> #291 -> #289), and close parent #176.

**Evidence:**

- crates/sea-forge-artifact-ip/src/lib.rs
- crates/sea-forge-artifact-ip/tests/conformance_m8.rs
- crates/sea-forge-server/src/artifact_ip.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/src/sfwp/mod.rs
- crates/sea-forge-server/tests/conformance_m8_artifact.rs
- crates/sea-forge-server/tests/convergence_t10_criterion_settlement.rs
- crates/sea-forge-case-runner/src/lib.rs
