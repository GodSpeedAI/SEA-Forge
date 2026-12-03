# Current status

**Status revision:** 418

**Stage:** T1a (#136): SEA-Forge `receipt-relay` + `#133`/`#127` merge complete

**Summary:** Merged origin/main (#133 timestamp/signing migration and #127 convergence records) into feat/t1a-sea-receipt-relay, ported the receipt-relay CLI subcommand via TDD, and verified workspace and CLI gates.

**Verified:**

- Merged `origin/main` `9247a85b` (#133) and `034b0d55` (#127) cleanly onto `feat/t1a-sea-receipt-relay` while preserving `#116` and `#117` and migrating remaining integration `chrono` sites to `sea_forge_core::timefmt`/`time`.
- Updated `pin-project-lite` `0.2.17 -> 0.2.19` and added Linux-only `rustix` dependency to `sea-forge-cli` in `Cargo.lock`; `just deny` and `just no-async-kernel` passed.
- Ported `receipt-relay` CLI subcommand (`crates/sea-forge-cli/src/commands/receipt_relay.rs`, `tests/receipt_relay.rs`) via TDD; red-before-green confirmed, unit test (1/1) and integration tests (2/2) passed.
- `just fmt-check`, `just crate-check sea-forge-cli`, and `just status-check` passed.
- `sea-forge-cli` tests: unit 6/6 and 18/19 integration binaries passed completely (including `receipt_relay` 2/2); `lifecycle` passed 11/12 with only the known host cgroup-warning stderr failure in `post_start_internal_error_is_run_correlated_and_traced`.

**Limits:**

- `just crate-test sea-forge-cli` exited 101 due to `lifecycle::post_start_internal_error_is_run_correlated_and_traced` on this host where the cgroup-unavailable warning precedes JSON on stderr (pre-existing host limit noted in `origin/main`).
- Full workspace test suite, server tests, and cross-repo `#108` joined proof have not yet run on this branch.
- Endpoint identity, power-loss durability of the claim ledger, non-Unix socket behavior, and cell-global request ids remain open from revision 415.

**Next:** Review and integrate `feat/t1a-sea-receipt-relay` into `integration/cognitiveos-108` and run the `#108` joined proof.

**Evidence:**

- Incoming merge parent `034b0d555344f396af74692d1cc7f44599eb26b9` preserves its original status history.
- `crates/sea-forge-cli/src/commands/receipt_relay.rs`
- `crates/sea-forge-cli/tests/receipt_relay.rs`
- `crates/sea-forge-cli/src/main.rs`
- `crates/sea-forge-cli/Cargo.toml`
- `Cargo.lock`
