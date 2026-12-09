# Current status

**Status revision:** 501

**Stage:** Convergent governed execution: SEA-Forge pins the review-fixed RealityTrace observation revision (#213)

**Summary:** Moved SEA-Forge's RealityTrace pin from 01fd2260 to the review-fixed RealityTrace revision 54df5503e09c603db387a4cb482d64c5f619a906 (PR #26), whose fixes return stored qualification on replay, report absent qualification explicitly, mark present non-string references malformed, and require authenticated references for qualified:true. The SEA-Forge bridge fix in 02874ffc correlates the recorded observation and the presented chain to the admitted invocation and attempt before any criterion decision is written.

**Verified:**

- cargo update -p sxr-core changed only the sxr-core git source in Cargo.lock (01fd2260 -> 54df5503); crates/sea-forge-realitytrace/Cargo.toml pin updated to match.
- Remote ARM64 verification of the pinned tree (job 20261209-231334-6eda4c): cargo test -p sea-forge-server --test convergence_t10_criterion_settlement -p sea-forge-realitytrace --locked succeeded, exit 0, 10 passed / 0 failed.
- RealityTrace PR #26 review fixes (54df5503) were remotely verified by the fixer: cargo test -p sxr-observed -p realitytrace --locked 134 passed / 0 failed; clippy -D warnings clean.
- SEA-Forge PR #237 review fix 02874ffc: remote convergence suite 10/10 including an_observation_for_another_operation_refuses_even_when_row_and_chain_agree; realitytrace_source lib tests 6/6; fmt and status-check passed.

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

**Next:** Merge RealityTrace PR #26 with a merge commit (keeping 54df5503 reachable on main), then land SEA-Forge PR #237; wire RealityTrace qualified measurements into the live Workbench/Cognate path and run the Workbench vertical (#215/#221), pin Cognate 0.14.0, and continue the #201 program.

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
