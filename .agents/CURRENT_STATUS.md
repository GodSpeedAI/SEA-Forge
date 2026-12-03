# Current status

**Status revision:** 416

**Stage:** T1a (#136): merged origin/main (#133) into feat/t1a-sea-receipt-relay

**Summary:** Merged origin/main (9247a85b, #133 timestamp and signing migration) into feat/t1a-sea-receipt-relay while preserving #116 and #117, migrating remaining integration chrono sites to sea_forge_core::timefmt/time, and updating pin-project-lite 0.2.17 -> 0.2.19.

**Verified:**

- `cargo check --workspace --all-targets` passed after resolving `cep.rs`, `Cargo.lock`, and `CURRENT_STATUS` merge conflicts and migrating remaining `#116`/`#117`/FDE `chrono` calls to `timefmt`/`time`.
- `just deny` and `just no-async-kernel` passed with `pin-project-lite` `0.2.19` and `chrono` removed from `Cargo.lock`.
- `just fmt-check` and `just lint` (`clippy --workspace --all-targets --all-features --locked -- -D warnings`) passed.
- Authority tests passed on migrated targets: `cep_authority` 33/33, `cep_execution_profile_approvals` 6/6, `world_pin` 21/21.

**Limits:**

- `receipt-relay` CLI implementation from T1a (#136) is not yet ported onto this branch.
- Full workspace test suite, server tests, and hosted CI have not yet run on this merged tree.
- Endpoint identity, power-loss durability of the claim ledger, non-Unix socket behavior, and cell-global request ids remain open from revision 415.

**Next:** Port `receipt-relay` CLI onto `feat/t1a-sea-receipt-relay` via TDD and run all T1a verification gates.

**Evidence:**

- Incoming merge parent `9247a85b104240f016c7101819cfc208f6205682` preserves its original status history.
- `Cargo.lock`
- `crates/sea-forge-authority/src/cep.rs`
- `crates/sea-forge-authority/src/cep/world_pin.rs`
- `crates/sea-forge-server/src/sfwp/case_records.rs`
- `crates/sea-forge-server/src/sfwp/episode_gate.rs`
- `crates/sea-forge-server/src/sfwp/run_records.rs`
