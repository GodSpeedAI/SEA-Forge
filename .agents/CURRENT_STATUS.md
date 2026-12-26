# Current status

**Status revision:** 628

**Stage:** Shared institutional conformance fixture

**Summary:** SEA-Forge now runs the institutional conformance fixture shared with DomainForge, Horizon and Workbench: an approved binding reports exactly the semantic_ref, declaration_key and world_ref of the fixture's readings, and each changed event map is refused. It builds on the ADR-019 approval verbs of revision 627.

**Verified:**

- institution_conformance: 3 passed
- conformance_interaction_events: 33 passed; conformance_sfwp: 30 passed; sea-forge-server lib: 276 passed, 1 ignored; sea-forge-authority lib: 67 passed
- clippy -D warnings and cargo fmt --check clean

**Limits:**

- The full suite was not run locally; it runs in CI.
- organization.sea stays in DomainForge, so its line of SHA256SUMS is not checked here.
- The event-bindings ledger entries are hash-chained but not signed, so someone who can rewrite the ledger files can forge an approval. ADR-019 Limits says a signing key is also needed; that needs a decision.
- A self-approval given under sole_operator keeps standing if sole_operator is later turned off, while the role keeps approve.

**Next:** Lead review of the branch before push.

**Evidence:**

- crates/sea-forge-server/tests/institution_conformance.rs
- crates/sea-forge-server/tests/fixtures/institution-conformance/SHA256SUMS

**Spec:** docs/decisions/ADR-019-event-binding-authority.md

**Ledger:** .agents/OBSERVED_DEBT.md
