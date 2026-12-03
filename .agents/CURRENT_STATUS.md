# Current status

**Status revision:** 421

**Stage:** T2 (#138): repaired the execution-floor unit fixtures for the cognate subject form

**Summary:** Two sea-forge-authority unit tests built ledger fixtures with a bare operation id in subject_refs, which operation_subject does not accept, so execution_floor matched no entry and both tests asserted None instead of a timestamp. The fixtures now carry the marker-then-operation form every CEP entry uses; the assertions are unchanged.

**Verified:**

- `cargo test -p sea-forge-authority --lib execution_floor` — the two tests that failed on `test (ubuntu, server)`, `test (ubuntu, rest)` and `verify (macos, rest)`.
- The production filter and `operation_subject` are unchanged: this is a fixture repair, not a weakening of the assertion.

**Limits:**

- The full workspace suite was not re-run after the fixture change; the sharded CI runs on the pull request are the verifier.

**Next:** T5 (#141) consolidates remote WebAuthn ingress in Horizon and has the gateway client pass `require_hardened` on authority and settlement calls.
