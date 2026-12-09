# Current status

**Status revision:** 500

**Stage:** Convergent governed execution: carry the qualified measurement's references into SEA-Forge (#213)

**Summary:** RealityTrace's observation now carries the measurement's immutable references — the pinned expectation, criterion, run and instrument references, the admitted invocation and attempt, and the containment showing when one exists — and exposes the qualification and limitation facts through its existing read path. The new pure `sxr_observed::qualification::qualify` computes, at the authenticated observation boundary (`observed ingest`), whether an observation is qualified, and records the facts (`qualified`, `claimed_source`, `producer_standing`, `limitations`, `references`) on the `observation.recorded` row; `observed derive` surfaces them. A claimed source name is kept separate from the boundary-established producer standing, so a missing, malformed or merely-claimed reference or identity leaves the observation unqualified with its limitation, and no new ingest surface, daemon or store is added (ADR-012); RealityTrace issues no verdict. SEA-Forge is pinned to the pushed RealityTrace revision `01fd2260` and its existing bridge (`realitytrace_source.rs`) verifies a real observation: when a RealityTrace source is configured, the server's criterion settlement resolves the exact `observation.recorded` row after its ledger chain verifies, requires the recorded observation to be qualified with an authenticated producer, and checks the recorded references and the presented chain's invocation and attempt against the admitted invocation, attempt, criterion and instrument; a missing row, an unqualified observation, an unauthenticated producer or a correlation mismatch — including an observation and chain that agree with each other for a different operation — refuses the decision and no `criterion_decision` is written. With no source configured the path is unchanged.

**Verified:**

- RealityTrace worktree: `cargo test --workspace`: 0 failed across every test binary; `cargo test -p sxr-observed --lib qualification`: 7/7 (a complete reference set from a verified producer is qualified; a missing or malformed reference, an absent references extension, and a merely-claimed or malformed source identity each stay unqualified with their limitation). `sxr-cli/tests/observed.rs` adds observation_references_are_carried_and_qualified_or_limited (the references travel and are read back through the ledger row and the derive document; a missing instrument is `missing_reference:instrument`; an unsigned producer is `unverified_source_identity`). `cargo clippy -p sxr-observed -p realitytrace --all-targets -- -D warnings`: exit 0. `cargo fmt --all -- --check`: no diff. Pushed `ticket/213-observation-references` at `01fd2260ba7d90910770d6575a593377d0f04c86`.
- SEA-Forge worktree: `cargo test -p sea-forge-server -p sea-forge-realitytrace --locked`: 0 failed across every test binary. `crates/sea-forge-server/tests/convergence_t10_criterion_settlement.rs` adds five #213 socket cases: a verified RealityTrace observation is correlated and accepted (the decision links `interaction:abc` and is written); a merely-claimed producer standing (`unsigned`) refuses; a non-correlating invocation refuses; a missing observation refuses; and an observation whose recorded row and presented chain agree with each other for a different operation refuses — the refusal cases write no `criterion_decision`. `crates/sea-forge-server/src/realitytrace_source.rs` unit tests add reads_the_exact_recorded_observation_with_its_standing_and_correlation and refuses_a_missing_unqualified_or_unrecorded_observation_and_a_broken_chain.
- Remote aarch64 worker for this revision: `cargo test -p sea-forge-server --test convergence_t10_criterion_settlement --locked`: 10/10 passed — the new case (recorded row and presented chain both naming a different operation than the admitted one) failed before the fix with an inconclusive `attempt_mismatch` decision committed under the admitted attempt, and passes after it (refused, no decision written); `cargo test -p sea-forge-server --lib realitytrace_source --locked`: 6/6 passed. `cargo clippy -p sea-forge-server -p sea-forge-realitytrace --all-targets --locked`: exit 0, no diagnostics in the changed files (only the pre-existing manifest license warnings and aarch64 dead-code warnings in the untouched `sea-forge-sandbox` crate; with `-- -D warnings` the remote run stops on that sandbox dead code, unrelated to this change). The revision 499 local clippy run (`-- -D warnings`: exit 0, only pre-existing manifest license warnings) is carried forward from that snapshot.
- Remote aarch64 worker: `cargo fmt --all -- --check`: exit 0, no diff.

**Limits:**

- No authenticated signature verifier is wired at RealityTrace ingest (the S1 default `UnsignedOnly` never verifies), so an observation produced by the CLI today is recorded unqualified (`unverified_source_identity`); a qualified observation needs the WP-33 verifier (or a recorded `producer_standing: verified`). The qualified path is exercised end to end at the SEA-Forge bridge with a recorded verified row.
- The bridge verifies the observation only when a RealityTrace source is configured on the cell; a cell with no `cep_authority.realitytrace` keeps the pre-#213 behaviour (the criterion evidence is the caller's contract fixture, as in #212).
- The correlation checked is the recorded invocation and attempt, the presented chain's invocation and attempt, and the recorded criterion and instrument against the admitted binding; the observation's `run` reference is carried and readable but not matched against SEA-Forge state (the criterion evidence chain carries no run identity).
- `observed derive` exposes the facts as an additive document-level `qualifications` array, outside the closed `observed-representation.v1` contract object, so no contract digest changed.
- `integration/convergent-governed-execution` exists but its tree is byte-identical to this ticket's base (`origin/main` @ 297a3133, the squashed #236); nothing was merged, so no content-less merge commit was added.
- The reliance gate validates the caller-supplied relies_on references of the admission binding; wiring a producer (Workbench/Cognate) to declare its dependencies is outside this ticket.
- The comparison settlement resolves the linked settled rounds against committed criterion-decision and comparison-settlement records by their decision_id/settlement_id; an input-to-evidence mapping that proves each rule input derives from a specific round's qualified observation is not yet a durable structure.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Wire RealityTrace's qualified measurements into the live Workbench/Cognate path and run the Workbench vertical (#215/#221); pin Cognate 0.14.0, then continue the #201 convergent governed execution program (declare the round/evidence links the comparison settlement resolves).

**Evidence:**

- crates/sea-forge-realitytrace/Cargo.toml
- Cargo.lock
- crates/sea-forge-server/src/realitytrace_source.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/tests/convergence_t10_criterion_settlement.rs
- RealityTrace sxr-observed/src/qualification.rs
- RealityTrace sxr-observed/src/derive.rs
- RealityTrace sxr-observed/src/lib.rs
- RealityTrace sxr-cli/src/observed.rs
- RealityTrace sxr-cli/tests/observed.rs
