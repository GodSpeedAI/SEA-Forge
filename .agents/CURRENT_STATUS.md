# Current status

**Status revision:** 496

**Stage:** Convergent governed execution: revalidate qualification at reliance (#223)

**Summary:** SEA-Forge now revalidates qualification at reliance (Q44/Q48). A loss of qualification is an append-only fact in the existing cognate-authority ledger: crates/sea-forge-authority/src/qualification.rs defines the versioned cge.qualification-loss.v1 record (the affected evidence RecordRef, a state of stale|missing|invalid, and the reason), committed idempotently by the digest of its own content so a duplicate delivery has the same effect as once, and recorded through the existing authority path (CepAuthorityService::record_qualification_loss, gated by the new qualification_loss policy surface, exposed as the authority_qualification_loss socket verb). The frozen admission binding (cge.admission-binding.v1) gains an additive optional relies_on list of prior evidence references; at bind time, before the verdict is finalised, the decider resolves each reference's CURRENT qualification from the committed loss facts and refuses reliance with reason reliance_disqualified, naming the affected evidence, its state and the loss ledger entry - an approval can never license reliance on disqualified evidence. A settlement-side gate makes a new criterion decision rely only on currently qualified evidence: settle_criterion resolves the observation's qualification and, when a loss names it, records the attempt as inconclusive with the distinct reason disqualified_evidence rather than accepted (a ledger that cannot be read fails closed). The run view (run.get) gains criterion_qualification, the current qualification of each dependency (the qualifying observation, the containment showing and the measured material) resolved from the loss facts, linking a disqualifying loss to the affected dependency; the #216 projection is extended and the Workbench contracts were regenerated. Nothing is rewritten: prior decisions and artifacts stay readable, because the ledger is append-only.

**Verified:**

- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo test -p sea-forge-authority -p sea-forge-server -p sea-forge-settlement --locked: 0 failed across every test binary. The new crates/sea-forge-authority/tests/qualification_reliance.rs is 5/5 (a loss is appended, linked and idempotent; reliance on disqualified evidence is refused naming the loss; invalidating one of several leaves the others usable; a different immutable revision of the same identity is unaffected; recording a loss through the authority path requires authority and writes nothing when refused).
- crates/sea-forge-server/tests/conformance_cep_authority.rs: 35 passed, 0 failed, including a_loss_of_qualification_is_appended_and_refuses_reliance_over_the_socket - the verb appends the loss idempotently (exactly one qualification_loss ledger row), an admission relying on the disqualified observation is denied with reason_codes [reliance_disqualified] naming obs:dq and the loss entry, and an admission relying on other, still-qualified evidence is allowed.
- crates/sea-forge-server/tests/conformance_run_views.rs: 18 passed, 0 failed, including a_run_view_shows_current_qualification_and_links_a_loss_to_its_dependency - every dependency reads qualified before the loss; after the loss the observation dependency reads not qualified and links loss.state=stale, its reason and its loss_ref, while a lossless dependency stays qualified and criterion_decision stays accepted.
- crates/sea-forge-settlement/src/criterion.rs and tests/criteria_provenance.rs: the disqualified chain is unsettled with reason disqualified_evidence; a recorded loss leaves the prior accepted decision readable and settles a new one unsettled; the loss is an idempotent append-only fact in the same cognate-authority ledger the criterion decision uses.
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo clippy -p sea-forge-authority -p sea-forge-server -p sea-forge-settlement --all-targets --locked -- -D warnings: exit 0 (only pre-existing manifest license warnings).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo fmt --all: no diff. CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target just workbench-contracts-generate regenerated contracts/schema/RunRecord.schema.json and the TS/AJV projections (RunRecord.ts, RunRecord.validator.ts); regeneration is byte-identical on the working tree, and conformance_sfwp::generated_schemas_are_committed_and_current passes.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- The reliance gate is on the SEA-Forge authority admission path (the admission binding's relies_on). A caller that does not populate relies_on is unchanged; wiring a producer (Workbench/Cognate) to declare its dependencies is outside this SEA-Forge ticket, so the gate is proven at the admission and socket seams with fixtures and direct calls.
- The run view reads the loss facts from the authority ledger at read time; a ledger that cannot be read reports no current qualification (the field is absent), never a fabricated qualified state.
- The new qualification_loss policy surface must be granted to a caller that records losses; without a matching rule the surface is default-deny.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Settle an experiment comparison per eligible comparison (#228) and show the same settlement and pinned evidence in Horizon (#225) on top of this run-view projection; continue the #201 convergent governed execution program.

**Evidence:**

- crates/sea-forge-authority/src/qualification.rs
- crates/sea-forge-authority/src/evidence_chain.rs
- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-authority/tests/qualification_reliance.rs
- crates/sea-forge-settlement/src/criterion.rs
- crates/sea-forge-settlement/tests/criteria_provenance.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/sfwp/run_views.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
- crates/sea-forge-server/tests/conformance_run_views.rs
- contracts/schema/RunRecord.schema.json
- workbench/packages/contracts/generated/RunRecord.ts
