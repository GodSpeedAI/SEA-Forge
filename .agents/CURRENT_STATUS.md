# Current status

**Status revision:** 417

**Stage:** T1a (#136): `receipt-relay` CLI subcommand added

**Summary:** Ported receipt-relay CLI subcommand onto feat/t1a-sea-receipt-relay via TDD with Linux SO_PEERCRED verification and allowlisted receipt-projection validation.

**Verified:**

- TDD red-before-green: `receipt_relay` tests failed before implementing the `receipt-relay` subcommand and passed after implementation.
- `cargo test -p sea-forge-cli --test receipt_relay` passed 2/2 (`untrusted_peer_receives_no_request_and_no_receipt_is_printed`, `configured_own_uid_is_rejected`).
- `cargo test -p sea-forge-cli receipt_relay` passed unit test `accepts_only_final_correlated_allowlisted_receipts`.
- `cargo fmt -p sea-forge-cli -- --check` and `cargo clippy -p sea-forge-cli --all-targets --all-features --locked -- -D warnings` passed.

**Limits:**

- `origin/main` `#127` (`034b0d55`) not yet merged into this branch.
- Full `sea-forge-cli` suite, workspace `just check`, `just deny`, `just no-async-kernel`, and hosted CI not yet run on this commit.

**Next:** Merge `origin/main` (`034b0d55`) and run all required T1a verification gates.

**Evidence:**

- `crates/sea-forge-cli/Cargo.toml`
- `crates/sea-forge-cli/src/commands/mod.rs`
- `crates/sea-forge-cli/src/commands/receipt_relay.rs`
- `crates/sea-forge-cli/src/main.rs`
- `crates/sea-forge-cli/tests/receipt_relay.rs`
- `Cargo.lock`
