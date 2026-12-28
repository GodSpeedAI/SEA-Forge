# Current status

**Status revision:** 650
**Stage:** Read-only settlement_proof_get inspect verb for #326 (FED-7) SDK boundary compliance
**Summary:** Added strictly read-only settlement_proof_get verb in sea-forge-server (with LedgerStream::open_existing so fresh cells create zero ledger dirs/files) returning the committed settlement receipt projection and signed ledger proof for an already-settled operation without mutating or settling, enabling Cognate-Workbench to route all authority_* calls strictly through SeaForgeAuthority.
**Verified:**
- `cargo fmt --check`
- `cargo clippy -p sea-forge-server --all-targets -- -D warnings`
- `cargo test -p sea-forge-server --test conformance_cep_authority`
- `cargo test -p sea-forge-server --test conformance_sfwp`
- `just status-check`
**Limits:**
- Federation closure requirements remain unsettled until fixes merge, release, and pass independent re-checks
- Cognate-Workbench PR #139 pending this SEA-Forge revision merge and SEA_FORGE_REV pin update
**Next:** Merge SEA-Forge PR #339 once all CI checks pass, then update SEA_FORGE_REV in Cognate-Workbench PR #139.
**Evidence:**
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/326
**Ledger:** .agents/OBSERVED_DEBT.md
