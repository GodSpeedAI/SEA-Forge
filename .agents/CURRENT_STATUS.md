# Current status

**Status revision:** 648
**Stage:** PR #337 review fixes for #326 (FED-5, FED-7): grant expiry cap and settlement receipt replay reuse
**Summary:** Capped minted ActionGrant expiry at the matched PolicyRule expires_at (rejecting now >= expires_at) and reused the committed settlement_receipt attestation projection on authority_settle replay across profile changes.
**Verified:**
- `cargo fmt --all --check`
- `cargo clippy --locked -p sea-forge-authority -p sea-forge-server --all-targets -- -D warnings`
- `cargo test --locked -p sea-forge-authority --lib grant_expiry_is_capped_by_matched_rule_expires_at`
- `cargo test --locked -p sea-forge-authority --test cep_authority`
- `cargo test --locked -p sea-forge-server --test signing_surface --test conformance_cep_authority`
- `just no-async-kernel`
**Limits:**
- 120 of 123 federation closure requirements remain unsettled until fixes merge, release, and pass independent re-checks
- Cognate-Workbench #326 PR pending this SEA-Forge revision merge and setup-sea-stack pin update
**Next:** Wait for SEA-Forge PR #337 CI green and zero open review comments, merge PR, then pin merged SHA in Cognate-Workbench #326 PR.
**Evidence:**
- crates/sea-forge-authority/src/lib.rs
- crates/sea-forge-authority/tests/cep_authority.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
- crates/sea-forge-server/tests/signing_surface.rs
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/326
**Ledger:** .agents/OBSERVED_DEBT.md
