# Current status

**Status revision:** 493

**Stage:** Convergent governed execution: settle a criterion on qualified evidence (#212)

**Summary:** SEA-Forge now qualifies the observation and writes a criterion decision (cge.criterion-decision.v1, frozen in #203) when an evidence-eligible operation settles. The evaluation lives in sea-forge-settlement (crates/sea-forge-settlement/src/criterion.rs), preserving settlement -> authority -> core: the server reads the admission binding the allow recorded (#210) and passes it with the observation's evidence chain to evaluate_criterion. A fully linked observation with an agreeing completed check is accepted; a completed check that disagrees is a qualified contradicted; a failed execution is failed; an incomplete check is inconclusive. Every broken link yields an unsettled decision with a distinct reason and no accepted decision: missing containment showing, stale evidence, mismatched instrument, unsupported producer, missing verifier, attempt mismatch. Exit zero alone, a completed status alone and a partial attestation settle nothing. The decision is a SEPARATE record in the existing settlement ledger (record kind criterion_decision), linked to the operation receipts and the qualifying observation, idempotent per attempt so a restart or duplicate delivery preserves one logical decision; a conflicting re-evaluation is refused. The minimal settlement receipt (ADR-016) is unchanged. The server socket verb authority_settle gains an optional criterion_evidence chain; an operation with no admitted criterion refuses rather than fabricating a decision and remains inspectable. The governing spec gains section 7.2.3 and docs/decisions/convergent-governed-execution.md records the settlement-side decision, additive under ADR-018.

**Verified:**

- `cargo test -p sea-forge-settlement --locked`: 30 lib tests pass, including the new `criterion::tests` (accepted; qualified contradiction; failed and inconclusive distinguishable; all six broken links unsettled with distinct reasons; exit-zero/completed/partial settle nothing; commit idempotent per attempt and a conflicting re-evaluation refused).
- `cargo test -p sea-forge-server --test convergence_t10_criterion_settlement --locked`: 5/5 at the real socket seam (accepted decision written to the ledger linked to the operation receipts and observation; a missing containment showing writes an unsettled decision with reason `missing_containment_showing` and no accepted decision; a completed check that disagrees is contradicted; an execution failure is failed; an operation with no admitted criterion refuses with `criterion_settlement_refused` and writes no decision).
- `cargo test -p sea-forge-settlement -p sea-forge-server --locked`: 0 failed across every server test binary, including `conformance_cep_authority`, `convergence_t05_authorized_execution`, `convergence_t05_execution_observation` and `convergence_t06_operational_settlement` (the existing settlement receipt shape is unchanged).
- `cargo clippy -p sea-forge-settlement -p sea-forge-server --all-targets --locked -- -D warnings`: clean (only pre-existing manifest license warnings).
- `cargo fmt --all`: no diff.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- The evidence chain is supplied on the settle request as a contract fixture under `criterion_evidence`; wiring RealityTrace's own qualified-measurement references into it is #213, and the T05/T06 producer and exact-slot mechanics stay covered at the governed execution boundary.
- The run-view projection of the criterion decision (#216) and the experiment comparison (#228) build on this record; they are not part of #212.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Project the criterion decision through the run view (#216) and settle an experiment comparison per eligible comparison (#228) on top of the record.

**Evidence:**

- crates/sea-forge-settlement/src/criterion.rs
- crates/sea-forge-settlement/src/lib.rs
- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/tests/convergence_t10_criterion_settlement.rs
- .agents/specs/spec-full.md
- docs/decisions/convergent-governed-execution.md
