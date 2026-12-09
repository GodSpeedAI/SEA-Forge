# Current status

**Status revision:** 490

**Stage:** Convergent governed execution: one restartable evidence-path driver (#204), fixed experiment rules (#208), serde yank fix and the remaining EGM report packages

**Summary:** Lands the local convergent-governed-execution work on origin/main: the six fixed experiment decision rules with golden vectors (#208), one restartable test driver that boots either the workload-facing or the public cell over one socket and restarts on the same root (#204), a serde/serde_core/serde_derive bump past the yanked 1.0.229, and the two EGM report packages not yet published upstream (convergent referential interaction and convergent governed execution). The #117 governed-attempt/receipt tests that landed on main after the old base were migrated onto the driver API.

**Verified:**

- crates/sea-forge-settlement/tests/experiment_rules.rs, crates/sea-forge-server/tests/conformance_cep_authority.rs and conformance_run_views.rs passed on the pre-rebase tree (settlement 55 tests; cep authority 28, run views 12); the code files were untouched by the 23 upstream commits between the old merge-base and origin/main, so the rebase conflicts were limited to the append-only status file and Cargo.lock.
- The serde bump changes only serde/serde_core/serde_derive 1.0.229 -> 1.0.230; serde_json was already 1.0.157 upstream and is unchanged.
- The convergent referential interaction (10 files) and convergent governed execution (31 files) report packages are absent from origin/main; the 2026-12-03/04/06 packages are already upstream and their older local copies were excluded so nothing regresses.
- The #117 tests added on main after the old base (which used the pre-#204 local Client) were migrated to the driver API; workspace clippy and the MSRV (1.92) check pass on the rebased tree.

**Limits:**

- Hosted CI is the gate: a local just ci cannot go green on this host because lifecycle::post_start_internal_error_is_run_correlated_and_traced fails on the pre-existing cgroup-warning-before-JSON stderr ordering, documented in origin/main.
- The published report packages are prior sessions' drafts, reproduced byte-for-byte.

**Next:** Take #203 (freeze the evidence-chain contracts and golden digest vectors) as the remaining dependency-ready SEA-Forge ticket, then #210 -> #212 -> #228.

**Evidence:**

- crates/sea-forge-settlement/src/experiment_rules.rs
- crates/sea-forge-settlement/tests/experiment_rules.rs
- crates/sea-forge-server/tests/support/authenticated.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
- crates/sea-forge-server/tests/conformance_run_views.rs
- Cargo.lock
- .agents/reports/2026-12-05-convergent-referential-interaction/
- .agents/reports/2026-12-07-convergent-governed-execution/
