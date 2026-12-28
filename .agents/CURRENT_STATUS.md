# Current status

**Status revision:** 647
**Stage:** PR for #326 (FED-5, FED-7): rule expires_at and settlement evidence ledger proof binding
**Summary:** Added optional RFC 3339 expires_at to PolicyRule (failing closed once expired, omitted when absent so bundle hashes stay unchanged), bound evidence_ledger_entries in settlement_packet extensions, and attached the signed settlement_receipt proof to authority_settle when ledger_signing is enabled (reusing attach_settlement_proof with no new signing path).
**Verified:**
- `cargo fmt --all --check`
- `cargo clippy --locked -p sea-forge-authority -p sea-forge-server -p sea-forge-sandbox --all-targets -- -D warnings`
- `cargo test --locked -p sea-forge-authority --test cep_authority --test cep_settlement` (39+ passed, 0 failed)
- `cargo test --locked -p sea-forge-server --test signing_surface --test conformance_cep_authority` (43 passed, 0 failed)
- `just no-async-kernel`
**Limits:**
- 120 of 123 federation closure requirements remain unsettled until fixes merge, release, and pass independent re-checks
- Cognate-Workbench #326 PR pending this SEA-Forge revision merge and `setup-sea-stack.sh` pin update
**Next:** Wait for SEA-Forge CI green and zero open review comments, merge PR, then pin merged SHA in Cognate-Workbench #326 PR.
**Evidence:**
- crates/sea-forge-authority/tests/cep_authority.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
- crates/sea-forge-server/tests/signing_surface.rs
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/326
**Ledger:** .agents/OBSERVED_DEBT.md
