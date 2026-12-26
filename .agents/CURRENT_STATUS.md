# Current status

**Status revision:** 630

**Stage:** Reference organization

**Summary:** Horizon's lifecycle run takes the Millbrook plant from its procedures to the analysis of what was done; an ignored test here, given that approved organization, shows SEA-Forge reports each of its steps in its own terms and refuses the proposer as approver. The identity tests name accounts the way each platform does, so they compile on Windows.

**Verified:**

- institution_conformance with the plant: 4 passed; conformance_interaction_events: 40 passed
- clippy -p sea-forge-server --tests -D warnings and cargo fmt --check clean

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
