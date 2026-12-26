# Current status

**Status revision:** 631

**Stage:** Decisions name the decision seen

**Summary:** A decision on an event binding names the last approval or withdrawal the person saw (expected_decision), not the content in force, so an approval given again cannot be withdrawn unseen. A request without a grant is refused before anything is written, and the policy is not published for it.

**Verified:**

- conformance_interaction_events: 42 passed; institution_conformance: 3 passed, and 1 more with the plant; conformance_sfwp: 30 passed
- clippy -p sea-forge-server --all-targets -D warnings and cargo fmt --check clean

**Limits:**

- The plant is reported in the test harness, not by a running service.
- Windows was not run locally; CI decides.

**Next:** Merge after DomainForge #199.

**Evidence:**

- crates/sea-forge-server/src/sfwp/interaction_events.rs
- crates/sea-forge-server/src/sfwp/event_bindings.rs
- crates/sea-forge-server/tests/conformance_interaction_events.rs

**Spec:** docs/decisions/ADR-019-event-binding-authority.md

**Ledger:** .agents/OBSERVED_DEBT.md
