# Current status

**Status revision:** 626

**Stage:** Interaction events for any operator-mapped world

**Summary:** The interaction emitter is no longer limited to the godspeed-fde-sop world. An operator installs a DomainForge event map and an approved binding under <cell root>/world-event-maps/<world digest>/. The built-in FDE rows go through the same lookup and cannot be overridden. Every refusal is recorded on the unmapped gap row, and a map installed later yields one event per record on the case's next delivery or recovery pass.

**Verified:**

- conformance_interaction_events: 18 passed
- conformance_fde_scenarios: 57 passed, 1 ignored
- interaction_events unit tests: 2 passed; clippy -p sea-forge-server --all-targets -D warnings and cargo fmt --check clean

**Limits:**

- The full sea-forge-server suite was not run locally; it runs in CI.
- Nothing was run against a real DomainForge projection; the file shapes follow the written contract.
- approved_by is recorded, not authenticated: the files are trusted as far as write access to the cell root is.
- A late map resolves a case's gaps only when that case is next delivered or recovered.

**Next:** Open the pull request and let CI run the full suite, then try a map projected by DomainForge.

**Evidence:**

- crates/sea-forge-server/src/sfwp/world_event_map.rs
- crates/sea-forge-server/tests/conformance_interaction_events.rs

**Spec:** crates/sea-forge-server/src/sfwp/world_event_map.rs

**Ledger:** .agents/OBSERVED_DEBT.md
