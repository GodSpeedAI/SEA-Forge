# Current status

**Status revision:** 627

**Stage:** Event bindings need an authorized approval

**Summary:** A world-event binding now has effect only while an approval by an authenticated, authorized person stands in the event-bindings ledger (ADR-019). New protected verbs event_binding_propose and event_binding_decide, read-only event_binding_list, and the deny-by-default policy surface event_bindings. binding.json files placed by hand are ignored.

**Verified:**

- conformance_interaction_events: 33 passed
- conformance_sfwp: 30 passed
- sea-forge-server lib tests: 276 passed, 1 ignored; sea-forge-authority lib tests: 67 passed
- clippy -D warnings for both crates and cargo fmt --check clean

**Limits:**

- The full suite was not run locally; it runs in CI.
- The event-bindings ledger entries are hash-chained but not signed, so someone who can rewrite the ledger files can forge an approval. ADR-019 Limits says a signing key is also needed; that needs a decision.
- A self-approval given under sole_operator keeps standing if sole_operator is later turned off, while the role keeps approve.

**Next:** Lead review of the branch before push.

**Evidence:**

- crates/sea-forge-server/src/sfwp/event_bindings.rs
- crates/sea-forge-server/tests/conformance_interaction_events.rs

**Spec:** docs/decisions/ADR-019-event-binding-authority.md

**Ledger:** .agents/OBSERVED_DEBT.md
