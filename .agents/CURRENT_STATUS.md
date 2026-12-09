# Current status

**Status revision:** 498

**Stage:** Convergent governed execution: fix the independent review findings on PR #236 (authority scope binding, fail-closed settlement resolution, run-view ledger read, Q37 uncertainty)

**Summary:** PR #236 (the convergent-governed-execution integration branch) now carries the fixes for the independent CodeRabbit review. Authority: the admission binding's approval is resolved to its recorded operation, subject, world and requester before it is accepted, so an approved escalation for one operation never licenses another and a request that supplies the approval only inside the binding no longer skips the requester/world/operation checks (a new admission_binding_scope_mismatch deny); an approval-path allow also records criterion-binding:<sha256> in the decision's policy references; the criterion-digest source OWNER must agree with the criterion reference; and an unsettled criterion decision preserves an unqualified observation link while an accepted one still requires a qualified link. Settlement: acceptance is judged against the exact admitted invocation as well as the attempt (invocation_mismatch); a present but empty or unqualified verifier is refused (invalid_verifier); a recorded loss of qualification on ANY supporting evidence (observation, containment showing, measured material, instrument) disqualifies a new decision; and the comparison settlement loads the frozen declaration from durable state (freezing it on first settlement, refusing a later substitution at the same revision) and resolves the linked settled rounds before the frozen rule evaluates, so empty or nonexistent lineage cannot support a comparison. Run view: the committed criterion decision is read back from the settlement ledger through the run's recorded operation when no run-local projection exists, and the instrument source is reported in current qualification. Capability: a unanimous sample reports its counts and a limitation rather than a falsely precise interval. The ADR records the comparison-settlement and capability-improvement contracts.

**Verified:**

- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo test -p sea-forge-authority -p sea-forge-server -p sea-forge-settlement -p sea-forge-capability --locked: 0 failed across every test binary.
- Authority: crates/sea-forge-authority/tests/cep_criterion_binding.rs adds an_approval_for_another_operation_does_not_authorise_the_binding (an approval for the gated crit.rt operation used by a binding on agent.echo is denied admission_binding_scope_mismatch with no criterion binding); the allow/replay/retry cases now carry the matching operation and approval. convergent_evidence_chain.rs adds admission_criterion_digest_from_another_owner_is_refused and unsettled_decision_preserves_an_unqualified_observation; qualification_reliance.rs admits through the matched operation scope.
- Settlement: criterion.rs unit tests add an_observation_bound_to_another_invocation_is_unsettled, an_invalid_verifier_reference_is_unsettled and a_loss_on_any_supporting_evidence_disqualifies_a_new_decision; experiment_comparison.rs adds a_substituted_declaration_at_the_same_revision_is_refused_by_settlement, the_first_settlement_freezes_the_declaration_and_later_ones_must_match and empty_or_unresolved_lineage_is_refused_before_evaluation; convergence_experiment_comparisons.rs links the committed criterion decision in its lineage and reads it through the socket.
- Run view: conformance_run_views.rs adds a_run_reads_its_committed_criterion_decision_through_the_ledger (no run-local criterion-decision.json; the decision is read from the settlement ledger through the run's recorded operation id; run.get and run.list both expose it). The existing a_run_view_shows_current_qualification_and_links_a_loss_to_its_dependency now also asserts the instrument source is a reported dependency and is disqualified by its own loss.
- Capability: conformance_improvement.rs adds a_small_unanimous_sample_reports_no_falsely_precise_interval (three supported comparisons in separate units report Uninformative with the counts and a limitation, never [1.0, 1.0]; an all-contradicted sample likewise, never [0, 0]); promotion is unchanged.
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo clippy -p sea-forge-authority -p sea-forge-server -p sea-forge-settlement -p sea-forge-capability --all-targets --locked -- -D warnings: exit 0 (only pre-existing manifest license warnings).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo fmt --all: no diff.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- Criterion evidence is still supplied on the settle request (criterion_evidence) as a contract fixture; wiring RealityTrace's own qualified-measurement references into it is #213.
- The run view reads the committed criterion decision from the settlement ledger via the run's recorded operation; a run-local criterion-decision.json is still written only by the settlement-side projection (#215) and the conformance fixture, not by the server's settle path.
- The reliance gate validates the caller-supplied relies_on references of the admission binding; wiring a producer (Workbench/Cognate) to declare its dependencies is outside this ticket.
- The comparison settlement resolves the linked settled rounds against committed criterion-decision and comparison-settlement records by their decision_id/settlement_id; an input-to-evidence mapping that proves each rule input derives from a specific round's qualified observation is not yet a durable structure.
- The frozen declaration is frozen on the first comparison settlement (idempotent) and a later substitution at the same revision is refused; a separate pre-settlement governed freeze step is not part of this change.
- The uncertainty reports counts and a limitation for a unanimous sample; the normal-approximation interval is used only for non-degenerate independent samples.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Re-run the independent review, then merge #236; continue the #201 convergent governed execution program (wire RealityTrace's qualified measurements into the criterion evidence chain and Workbench's declared rounds into the comparison).

**Evidence:**

- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-authority/src/evidence_chain.rs
- crates/sea-forge-authority/tests/cep_criterion_binding.rs
- crates/sea-forge-authority/tests/convergent_evidence_chain.rs
- crates/sea-forge-authority/tests/qualification_reliance.rs
- crates/sea-forge-settlement/src/criterion.rs
- crates/sea-forge-settlement/src/comparison.rs
- crates/sea-forge-settlement/src/lib.rs
- crates/sea-forge-settlement/tests/experiment_comparison.rs
- crates/sea-forge-server/src/sfwp/run_views.rs
- crates/sea-forge-server/tests/conformance_run_views.rs
- crates/sea-forge-server/tests/convergence_experiment_comparisons.rs
- crates/sea-forge-capability/src/improvement.rs
- crates/sea-forge-capability/tests/conformance_improvement.rs
- docs/decisions/convergent-governed-execution.md
