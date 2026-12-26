# Current status

**Status revision:** 629

**Stage:** Approval standing and event actors

**Summary:** A self-approval now ends when sole_operator ends, and a lapsed approval can be given again by someone who may; event_binding_list says whether the binding in force stands. A binding row for an unknown record kind is refused. Interaction events name the actor and role of the stored record or run, never whoever retries or recovers, and a record that does not say is a gap. Execution runs with no outbox row are recovered. The shared conformance fixture was replaced by its new sealed version.

**Verified:**

- conformance_interaction_events: 40 passed; institution_conformance: 3 passed
- sea-forge-server lib: 276 passed, 1 ignored; conformance_fde_scenarios: 57 passed, 1 ignored; conformance_sfwp: 30 passed
- case_episode, field_case, field_case_template, delegations, delegated_identity, case_mutations, world_pin, crash_recovery_startup, role_propagation and run_views suites passed
- clippy -p sea-forge-server --all-targets -D warnings and cargo fmt --check clean

**Limits:**

- The full suite was not run locally; it runs in CI.
- Run records written before actor_role existed stay gaps.
- field-runs lines now carry actor_role; delegation-link.v1 RunRecord does not list it, as it already does not list decision_id and recorded_at.
- Events already spooled with the anchor-delivery actor are not rewritten.

**Next:** Lead review of the branch before push.

**Evidence:**

- crates/sea-forge-server/src/sfwp/interaction_events.rs
- crates/sea-forge-server/src/sfwp/event_bindings.rs
- crates/sea-forge-server/tests/conformance_interaction_events.rs

**Spec:** docs/decisions/ADR-019-event-binding-authority.md

**Ledger:** .agents/OBSERVED_DEBT.md
