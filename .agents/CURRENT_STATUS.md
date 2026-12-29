# Current status

**Status revision:** 659
**Stage:** Bump SEA-Forge lockstep pin to DomainForge 0.25.0 and record owner deferral of storage follow-up
**Summary:** Updated SEA-Forge DomainForge lockstep pin from 0.23.0 to 0.25.0 across sea-forge-domainforge (Cargo.toml, lib.rs), Cargo.lock, scripts/install/manifest.tsv (with exact v0.25.0 Linux SHA256SUMS), and the 0.25.0 world_ref expectation in prior_identity.rs, cep_compiler_upgrade.rs, and conformance_cep_authority.rs (keeping authority-decision-proof-v1.json untouched as a frozen golden vector). Moved DEF-SCALE-STORAGE-FOLLOWUP to deferred_with_owner_approval in defects.json per owner 2026-12-28 disposition after Cognate-Workbench#151 paged-registry mitigation.
**Verified:**
- `MISE_IGNORED_CONFIG_PATHS="$HOME/.cargo/registry" cargo test -p sea-forge-domainforge` (conformance_m0_domainforge 22/22, prior_identity 4/4, projection 5/5, world_binding 11/11)
- `MISE_IGNORED_CONFIG_PATHS="$HOME/.cargo/registry" cargo test -p sea-forge-authority --test cep_compiler_upgrade` (9/9)
- `MISE_IGNORED_CONFIG_PATHS="$HOME/.cargo/registry" cargo test -p sea-forge-server --test conformance_cep_authority` (40/40)
- `python3 -m unittest discover -s .agents/reports/2026-12-27-federation-closure -p "test_matrix.py" -v` (10/10)
- `just status-check`
**Limits:**
- Federation closure remains incomplete (3/123 VERIFIED); never call complete until `matrix.py check` passes at 123/123 with 0 open material defects
- 3 open material defects remain in defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS
- DomainForge v0.25.0 crates.io and GitHub Release SHA256SUMS are live; npm publish awaits queued macOS smoke darwin-arm64 job in Deploy 52519410393
- SEA-Forge v0.14.0 (#338) and Cognate-Workbench v0.6.0 remain pending
- 21 human UX requirements (#317) require owner acceptance
**Next:** Merge this PR once CI and CodeRabbit pass, wait for main CI green, merge SEA-Forge#338 to publish v0.14.0, bump Cognate-Workbench to 0.6.0 / DomainForge 0.25.0 / SEA-Forge v0.14.0 and publish v0.6.0, then run live proofs (#312-#316, IMP-4), independent re-checks, and owner walkthrough (#317).
**Evidence:**
- scripts/install/manifest.tsv
- crates/sea-forge-domainforge/Cargo.toml
- crates/sea-forge-domainforge/src/lib.rs
- .agents/reports/2026-12-27-federation-closure/defects.json
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/318
**Ledger:** .agents/OBSERVED_DEBT.md
