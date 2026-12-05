# R5 Recon: CEP, DomainForge, SWE_SEED, and SEA-Forge verification contracts

- Generated: 2026-12-04 15:50 UTC (`date -u`)
- Mode: read-only. `git fetch --all --prune` was run in `~/projects/cep`. No checkouts, edits, builds, or test runs.
- Classes: Declared / Implemented / Integrated / Empirically demonstrated / Inferred / Unknown.
  - Declared: specs, RFCs, schemas, glossaries, templates.
  - Implemented: code exists and a test or CI step exists. Tests were not run by me.
  - Integrated: another repo's runtime path calls it.
- Prior recon checked: `~/projects/sea-rs/.agents/reports/2026-11-19-cognitiveos-convergence/recon/cep-and-domainforge-contracts.md` and `~/projects/sea-rs/.agents/reports/domainforge-sxr-sea-rs-cep-interface-investigation.md`.

## 0. Verdict

1. **No single existing schema carries all ten verification-contract fields.** The fields are spread across four representations: CEP spec records, DomainForge `VerificationObligation`, SWE_SEED `ProofContract` and `ProofCompletion`, and SEA-Forge obligation claims. Each representation covers a different subset. Seven of ten fields have a declared home somewhere. Two have only a template or partial code home (expected non-changes, and an explicit "response to insufficient evidence" field). Authority per contract is only partly covered.
2. **The outcome vocabulary is not unified, and no schema enforces the CEP one.** CEP-0007 declares 13 settlement statuses. No JSON schema enumerates them. Fixtures use only `settled`. SEA-Forge emits `settled / unsettled / rejected / failed / unknown`. The obligation judge emits `supported|contradicted|inconsistent|unresolved` mapped to `settled|rejected|unsettled`. SWE_SEED uses `Pass / Fail / Waived / Inconclusive` for evals and `passed / failed` for proofs. The term `satisfied/unsatisfied/undetermined` appears nowhere in these repos. The closest is CEP-0001 §5.6 `satisfied / violated / unknown`.
3. **The IRT branch is a measurement profile, not a benchmark, and it is not merged.** It is `origin/rfc/capability-calibration` at `1e4b523`, open as CEP PR #5. Its model is a binary logistic (Rasch reference, fixed discrimination). Details are in §3.
4. **The five verification grounds (deductive / conformance / empirical / referential / judgmental) are not a term in any of the five repos** (grep confirmed). Each has a close existing analogue (§5). The classification itself would be new, so it is Inferred.
5. **Recursive-improvement gates already exist in SWE_SEED** (`SkillProposal` with rollback and evals, `validate_proposal`, `can_promote_candidate`, `promotion_gate`). They are Implemented, with tests in `tests/learning_loop.rs`. They are not wired to CEP.

## 1. Vocabulary sources read

- `~/projects/godspeed-growth/GLOSSARY-MAP.md` names CEP as "exchange semantics", DomainForge as "semantic and declared contracts", SWE_SEED as "work qualification" (`Proof Qualification` in its glossary), and RealityTrace as "observation". It states that proof qualification does not equal operational settlement.
- `~/projects/SWE_SEED/.agent-harness/memory/glossary.md:44-45`: Proof Qualification. Capability activation or promotion requires a live `Pass`. Waived, inconclusive, and simulated results do not count.
- `~/projects/cep/GLOSSARY.md`: no outcome or verdict vocabulary beyond "Settlement Packet carries a judgment under its own authority".
- `~/projects/domainforge/GLOSSARY.md`: "Semantic Projection" only. No verification terms.

## 2. CEP (`~/projects/cep`)

### 2.1 Branches and remote state

| Ref | Head | Date | Content vs main | Status |
|---|---|---|---|---|
| `origin/main` | `d6d3b96` | 2026-11-27 | baseline | |
| `origin/rfc/capability-calibration` | `1e4b523` | 2026-11-30 | 23 files, +2988. Calibration package, RFC-0001, tests, example data, attestation package, CI step | PR #5 OPEN (`gh pr list`), not an ancestor of main |
| `origin/fde/integration` | `8b6fc90` | 2026-11-13 | 41 files, +1923. Adds `godspeed.interaction_event` v1 (spec, schema, fixtures, tests) | no PR checked |
| `origin/docs/godspeed-vocabulary` | `cac135c` | 2026-11-27 | GLOSSARY.md +52, `.agents/CURRENT_STATUS.md` | no PR checked |

I checked `origin/*` for IRT terms (`IRT`, `item response`, `Rasch`, `2PL`, `difficulty`, `discrimination`) and found hits only on `rfc/capability-calibration`. No local branch and no main file has them.

### 2.2 The IRT branch (`origin/rfc/capability-calibration`, `1e4b523`)

- **Reading of the request.** The owner described it as "a newer benchmark using IRT". Verified: it is a *measurement profile* (RFC-0001, "Empirical Capability Calibration", Status: Draft). It adds no benchmark family. Main already has four benchmark families (`benchmarks/{reality-gap,authority,settlement,capability}` with cases, answer keys, and scorers in `src/cep/benchmarks/`). Verified: the branch diff does not touch `benchmarks/`.
- **Model.** `rfc/RFC-0001-capability-calibration.md` §4.1: one generalized binary logistic, `logit p_r = theta_s(r) - d_r + x_r^T beta`. §4.2: Rasch reference case with fixed discrimination. §4.4 (line 177): 2PL and polytomous models are listed as permitted extensions, not requirements. So the implemented model is 1PL/Rasch-family IRT, not 2PL.
- **Difficulty representations.** Four modes, as code: `item`, `family`, `features`, `external` (`src/cep/calibration/estimator.py`, `calibrate()`, lines 27-200). Repeated items `b_i`; families `b_f`; features `z^T gamma`; external `g(w)`.
- **Estimation (Implemented).** `estimator.py` (226 lines):
  - Design matrix and rank check. Rank deficiency returns `unsupported`.
  - Separation check with `scipy.optimize.linprog` (HiGHS). Separated data without a penalty returns `descriptive_only`.
  - Optional L2 penalty. Maximum likelihood by `scipy.optimize.minimize` (L-BFGS-B) with analytic gradient.
  - Standard errors from inverse observed information, which assumes conditional independence. 95% Wald intervals.
  - In-sample log loss. `held_out_assessment` is hard-coded to "not evaluated".
  - Subgroup residual check can return `unsuitable`.
  - `difficulty_horizon(theta, q)` for a target success probability.
  - Dispositions: `qualified`, `unsuitable`, `unsupported`, `descriptive_only`. These are the only calibration outcome vocabulary in the repos.
- **Other code (Implemented).** `contracts.py` (Pydantic `Observation`, `Specification`, `Dataset`, `Estimate`, `Report`), `adapters.py` (operational and benchmark adapters), `progression.py` (fixed-scale progression), `prediction.py` (scoped prediction with timing checks), `cli.py`. `attestation/` is a separate Node package for BBS selective disclosure and Ed25519 report signatures. The RFC says it is not W3C VC conformant.
- **Tests (Implemented, not run).** `tests/test_calibration.py` has nine test functions: recovery per mode, separation and confounding, disconnected and duplicate design, horizon semantics, predictor timing, fixed progression and unlinked rejection, exclusions and penalized separation, contextual prediction and support, and residuals and clusters. CI: `.github/workflows/ci.yml` line 40, "Optional calibration profile tests".
- **Data (Declared as illustrative).** `examples/calibration/operations.json` (1042 lines). Its specification says `target_population: "synthetic customer exceptions"` and `rubric: "illustrative-rubric-v1"`. No real measured population exists in the repo.
- **Own status statements (Declared).** `.agents/CURRENT_STATUS.md` (branch): "Reference slice is not a full conformance claim." Missing: held-out diagnostics, independent scale linking, anchor uncertainty propagation, predicate and computation proofs. "Next affordable move: inspect final PR CI." The final head's CI result is Unknown to me. The branch's own notes record a passing CI on `10d6ba8`, not on `1e4b523`.
- **Impact on main.** `main` has no calibration code. `CURRENT_STATUS` says "Existing CEP Capability and authority semantics remain unchanged."

### 2.3 CEP main: spec and schema (Declared unless noted)

- Specs: `spec/CEP-0000` through `CEP-0010`, plus `spec/profiles/GODSPEED-PROFILES-v1.md`.
- Question (CEP-0005 §5.1): `question_id, question_form, question_type, scope, target_entities, target_states, target_transformations, relevance_rules, expected_answer_shape, evaluation_context`. §5.3 has a "question-sufficiency failure" section.
- Evidence (CEP-0006 §6.1): 14 required fields. Includes `direction` and `reliability`, plus `target_claim_ref OR target_entity_ref`, `question_ref`, `limitations`. §10 lists 19 evidence types, including `test_result`, `conformance_result`, `benchmark_result`, `human_attestation`, `manual_inspection`, `model_output`, `external_record`. §6.3 is an evidence-sufficiency failure section. CEP-0006 §1044, §1136, §1155 say capability, one success, and possibility are each insufficient evidence for their claim.
- Settlement (CEP-0007 §8.1): `settlement_id, settlement_status, transformation_ref, question_ref, evidence_refs, observed_consequence_refs, threshold_ref, confidence, unresolved_contradictions, missing_evidence, state_update_recommendation, time_context, scope, provenance_refs`. §13.1 Threshold Record: `required_evidence_types, minimum_relevance, minimum_reliability, minimum_confidence, required_independence, allowed_contradictions, blocking_contradictions, time_requirements, authority_requirements, state_update_requirements`. §13.2: thresholds "MUST be declared or derivable before settlement scoring."
- Settlement statuses (CEP-0007 §11): `unsettled, partially_settled, settled, failed, blocked, reversed, superseded, harmful_but_settled, beneficial_but_unsettled, unauthorized_but_settled, authorized_but_unsettled, settled_with_debt, unknown`. **No JSON schema enumerates these.** `schemas/cep-semantic-envelope.schema.json` only requires `settlements` with `minItems: 1`. The `"settlement_status": "settled"` values in fixtures (`schemas/fixtures/godspeed/valid/settlement_packet.json:71`) are the only ones.
- Constraint status (CEP-0001 §5.6; CEP-0003 §10.1): `active, inactive, pending, violated, satisfied, superseded, unknown` (plus `out_of_scope` in CEP-0003).
- Benchmark family (CEP-0009 §6.1): 12 required fields, including `required_answer_shape`, `core_metrics`, `failure_modes`, `anti-collapse_rules`. §7.4 RealityGap answer shape. §17 invalid-answer rules.
- Anti-collapse conformance (Implemented): `src/cep/conformance/anti_collapse.py`, `conformance/fixtures/anti-collapse/reality-gap/` (10 cases, e.g. `rg-ac-0010-score-as-capability`). `.agents/DEBT.md` says the 10/10 result "is not evidence of detection".
- GodSpeed profiles (Declared + Implemented schemas): seven profiles in `schemas/profiles/godspeed/`. `settlement_packet.v1` and `authority_decision.v1` are the relevant ones. `authority_decision` outcome enum is `allow | deny | escalate | unknown`. `settlement_packet` has no status enum.
- Capability (Declared): CEP-0009 §6.2 CapabilityBench. Main has `benchmarks/capability/cases/cap-0001`.

### 2.4 Unmerged `godspeed.interaction_event` (`origin/fde/integration`, Declared)

- `spec/profiles/GODSPEED-INTERACTION-EVENT-v1.md`: `kind` enum `evaluated | exploratory`. When `kind = evaluated`, `expectation_refs` is required: an array of `question:...` or `threshold:...` strings, unique, may be empty. `outcome.status` enum: `succeeded, failed, denied, interrupted, unknown`, "observed, never inferred".
- Fixtures (names only read from the diff stat): `expectation-ref-not-question-or-threshold`, `evaluated-missing-expectation-refs`, `outcome-status-not-in-enum`, `expectation-refs-duplicate`.
- This is the only place the owner's "expectation to question/threshold" link is typed. It is not merged.

## 3. DomainForge (`~/projects/domainforge`)

### 3.1 Projections (Lean and TLA+ questions)

- **Lean**: implemented and gated in CI.
  - Generator: `domainforge-core/src/projection/lean/mod.rs` (600 lines), `expr.rs` (562 lines).
  - Output is sorry-free for the checked layer: every theorem is discharged by `decide` (`lean/mod.rs:5-6`, `:300`). Unsupported policies become `sorry` stubs in a separate `Obligations` module (`:303`, `:477`).
  - Unit test: `lean/mod.rs:576` `deferred_policies_become_obligations_and_checked_layer_is_sorry_free`.
  - CI job `verify-lean` (`.github/workflows/ci.yml:551-600`): projects `fixtures/lean/basic/domain/model.sea`, runs `lake build`, greps for `uses 'sorry'` in the checked library. Uses `leanprover/lean-action`.
  - Class: Implemented, Integrated in CI (Empirically demonstrated on each CI run; I did not run it).
- **TLA+**: implemented.
  - Generator: `domainforge-core/src/projection/tla/mod.rs` (407 lines).
  - Gate: `scripts/verify/projection-targets/tla.sh`. `docs/projection-target-implementation-status.md:18,38`: SANY parse and TLC model-check with pinned `tla2tools.jar` v1.8.0, in CI via `verify-projection-targets`. Proves parse, action satisfiability, and TypeInvariant.
  - Class: Implemented and CI-gated. Not a proof of domain correctness; it checks the generated spec's own invariants.
- **Other executables, per the status doc**: AsyncAPI (official 3.0.0 JSON Schema validation), CloudEvents, Cedar (structural only, `cedar validate-schema` deferred), Rego (OPA 1.21.1 `check`, `test`, differential tests), OpenShell (`openshell-prover`, policy containment only), Alloy (structural only, CLI deferred), Gauge (structural only), Dagger (`py_compile` only), Devbox.
- **SHACL and RDF**: `schemas/shacl/sea_shapes.ttl`; CI "Verify RDF projection validates" (`ci.yml:628-643`, `--features cli,shacl`). Implemented.

### 3.2 Verification-contract emitter (new since the prior recon)

- `domainforge-core/src/application/verification_contract.rs` (382 lines). `build_verification_contract()` at line 108 emits a CEP `work_request` envelope (`ENVELOPE_KIND_WORK_REQUEST = "work_request"`, line 28) containing `VerificationObligation` records.
- `VerificationObligation` fields (lines 86-95): `obligation_id, decl_key, claim_id, question_id, question_form, expected_answer_shape, evidence_types, projection_artifact_refs, limitations`.
- `ObligationKind` (lines 33-80), with a fixed mapping:

| Kind | Evidence type (CEP-0006 §10) | Projection | Limitation text |
|---|---|---|---|
| `FlowBehavior` | `test_result` | `gauge` | Gauge step implementations remain external |
| `PolicyProof` | `conformance_result` | `lean` | Lean checks the supported subset; unsupported policies are stubs |
| `Availability` | `configuration_snapshot` | `gauge` | declared-state only; no runtime observation |

- `expected_answer_shape` is fixed to `"boolean_with_failure_list"` (line 377).
- Wiring: `domainforge-core/src/cli/envelope.rs:81-82, 235-260`. Mode `--emit verification-contract`.
- Tests: `domainforge-core/tests/envelope_emit_tests.rs` (mentions `work_request`, `verification_contract`). Not run by me.
- Status: Implemented and wired to the CLI. It emits **only** a `work_request` kind. The prior recon's claim that DomainForge "emits exactly one CEP profile" is now stale for the `verification-contract` mode. CEP main defines `work_request` only as an envelope kind (`spec/CEP-0008-semantic-envelope.md:304`), not as a GodSpeed profile.

### 3.3 Policy and invariants from domain meaning

- `PolicyKind` (`domainforge-core/src/policy/core.rs:23`): `Constraint, Derivation, Obligation, ...`.
- Three-valued evaluation with `Unknown` (NULL) (`policy/core.rs:290-297`, `policy/quantifier.rs:58`). Severity follows the policy modality.
- Application contract (ADR-013; `docs/reference/sea-application-contract.md`; `schemas/application-contract-v1.schema.json`):
  - Operation policy bindings with `policy`, `enforcement_point`, `failure_code` (schema line 424).
  - Policy kind for invariant, precondition, postcondition (`parser/ast.rs:300-301`).
  - Failure contract with `FailureKind` (`application/contract.rs:204-216`).
  - `evidence: "operation_trace"` is a `const` (schema line 585).
- Answer to "can DomainForge derive invariants and evidence obligations from domain meaning today?": **partly, and only for the policies it can ground.** `build_verification_contract` projects obligations per declared flow, policy, and entity availability. Lean can prove only the supported policy subset. Unsupported policies become `sorry` stubs, which are explicitly unproven (`lean/mod.rs:303`). It does not derive success criteria, method, sufficiency, or authority. Those are not in the `VerificationObligation` shape. Class: Implemented for the subset, Declared for the rest.

## 4. SWE_SEED (`~/projects/SWE_SEED`)

### 4.1 Proof contract (`ProofContract`, `ProofCompletion`)

- `crates/swe-seed-core/src/federation/governed_submission.rs:84-89`: `ProofContract { criterion: String, command: Option<String>, proof_type: Option<String> }`. Doc comment: "Deliberately its own type... never confused with... the route's settlement criteria (frozen E4)." `proof_type` is `live` or `simulation`; simulation never activates downstream.
- `crates/swe-seed-core/src/federation/proof_completed.rs`: `ProofCompletion` (line 195). Fields include `proof_contract`, `proof_status` (`passed | failed`, `PROOF_STATUSES`), `expected_outcome: &Value` carried **verbatim** (`:204`, rejects `Null` at `:316`), `artifact_refs`, `trace_root`, `output_ref`, `proof_evidence_refs`, `context_bundle_ref`. `emit_proof_completed_verified()` at line 230 binds the chain (settlement → facts → work request). Tests: `tests/convergence_t07_proof_completed.rs`.
- The doc comment says the later expected-vs-observed comparison happens in RealityTrace (`proof_completed.rs:21-23`). I did not find that comparison in SWE_SEED. Class: Inferred that it is not in SWE_SEED; Unknown whether it exists in RealityTrace (not in scope).
- `OperationalOutcome { Accepted, Rejected }` (`operational_settlement.rs:206`). Explicitly "NOT a proof verdict."

### 4.2 Eval and proof checks

- `crates/swe-seed-core/src/eval/mod.rs`: `EvalClass { ProductOutcome, ProcessCompliance, LearningQuality, AdaptationEligibility }` (line 25); `EvalStatus { Pass, Fail, Waived, Inconclusive }` (line 35).
- `eval/check.rs` `EvalCheck`: `id, eval_class, check_type, target, required, rule, evidence_required`. `eval/result.rs`: `EvalCheckResult { id, eval_class, status, evidence, failure_reason }`; `EvalResult { eval_id, run_id, status, checks, summary, created_at }`.
- `eval/declared_proof.rs`: exports an eval's `command_check` as a proof for an independent verifier. Tests: `tests/eval_declared_proof.rs` (`exported_proof_agrees_with_run_eval` at line 192).
- `crates/swe-seed-core/src/contracts/harness.rs:102-124`: `HarnessNeed { request, desired_outcome, constraints, non_goals, proof_requirements, ... }`. This is the only typed non-goal field in the five repos.
- `.agent-harness/baml/baml_src/harness.baml` has `ValidationRequirement { check, blocking, evidence }`, `HarnessADR.rollback_plan`.

### 4.3 Recursive-improvement gates (Implemented)

- `crates/swe-seed-core/src/learning/proposal.rs`: `SkillProposal { id, proposed_skill_id, observed_problem, evidence, proposed_behavior, evals, rollout_plan, rollback_plan, validation }`. `validate_proposal()` at line 62 requires an observed problem, proposed behavior, evals, a rollout plan, and a rollback plan. Spec 0016 §5 is "no proposal without a rollback".
- `learning/candidate.rs`: `LearningCandidate { id, source_run_id, candidate_type, claim, evidence, scope, confidence, promotion_status, required_regression_case }`. `confidence` is a `String` (line 18). `can_promote_candidate()` (line 67) blocks on empty claim, empty type, no evidence, or a required but unlinked regression case.
- `learning/adaptation.rs:114-126`: `AdaptationDecision.promotion_allowed()` checks for `"skill_promotion"` in `allowed_adaptations`. `promotion_gate()` at line 226.
- `learning/regression.rs`: `RegressionCase` and `validate_regression`.
- Tests: `crates/swe-seed-core/tests/learning_loop.rs`.
- Calibration or difficulty: none. `grep` for calibrat / difficulty / rasch / irt in `crates` and `docs` found none in SWE_SEED logic.
- Expected non-changes: none as a typed field in the learning loop. `rollback_plan` is the closest.

## 5. SEA-Forge consumer (`~/projects/sea-rs/crates/sea-forge-authority/src/`)

### 5.1 What CEP semantics are enforced in code (Integrated)

- `cep.rs` `SettlementCriteria { min_supporting: u32, min_reliability: String }` (lines 58-100). Defaults: `min_supporting = 1`, `min_reliability = "medium"`. Validated: `low|medium|high`. Hashed. **This is the only threshold implemented.** CEP-0007 §13.1 has about 12 threshold fields. Not implemented: `required_evidence_types`, `minimum_confidence`, `required_independence`, `allowed_contradictions`, `blocking_contradictions`, `time_requirements`, `authority_requirements`.
- Evidence items (`cep.rs:1781-1813`): `direction` must be `supports | contradicts | unknown`. Reliability ranks at lines 74-82.
- Settlement status derivation (`cep.rs:2284-2300`): any `contradicts` item yields `rejected` and blocks all later support. Else `supporting >= min_supporting` yields `settled`. Else `unsettled`. Emitted set: `settled, unsettled, rejected, failed, unknown`. CEP-0007's `unresolved_contradictions` and `missing_evidence` fields are written (`cep.rs:2321-2324`).
- Corroboration against the source (`cep.rs:1396-1500`): `EvidenceSource` trait. `CORROBORATED_FIELDS` (line 1429): `evidence_id, evidence_type, question_ref, representation_ref, relevance, reliability, direction`. The evidence source is RealityTrace (`realitytrace` name). This is the only **referential** check in the chain.
- Obligation claims (`cep/obligation.rs:58-72, 90-131`): `expectation_digest, threshold_id, threshold_ledger, threshold_position, closes_at, close_grace_s (0-3600), verifier_argv_digest`. Frozen in the allow decision.
- Discrimination run (`obligation.rs:185-232`): the verifier must have run **after the threshold, before the action, with a known non-zero exit**, or the run is refused. An exit of 0 before the action is refused: "observed the statement before acting."
- Judge (`obligation.rs:297-307`):

| `RunResult` present | Verdict | Settlement |
|---|---|---|
| pass and fail | `inconsistent` | `unsettled` |
| pass only | `supported` | `settled` |
| fail only | `contradicted` | `rejected` |
| neither | `unresolved` | `rejected` |

- Tests: `crates/sea-forge-authority/tests/cep_obligation.rs` (43 `fn`s), `tests/cep_settlement.rs` (148 `fn`s). Named tests include `a_discrimination_run_that_already_observed_the_statement_is_refused` (line 576), `contradicting_evidence_rejects_and_later_support_cannot_undo_it` (`cep_settlement.rs:356`), `settlement_is_judged_only_against_the_criteria_bound_at_allow_time` (`:614`), `cep_validators_accept_the_evidence_packet_and_every_settlement_status` (`:726`).
- Not found in `.github/` by grep for `cep_obligation` or `cep_settlement`. Whether they run in a gate via `justfile` was not checked. Class: Unknown.

### 5.2 CEP semantics not enforced

- Settlement status vocabulary beyond five values.
- Threshold fields beyond `min_supporting` and `min_reliability`.
- `state_update_recommendation`, `confidence`, `time_context` as enforced fields.
- Any CEP-0007 §8.3 "sufficiency failure" category beyond the status outcome.

## 6. Table: verification-contract field to representation

Legend: **CEP** = spec record in CEP-0005/6/7/9. **DF** = DomainForge `VerificationObligation` or policy. **SS** = SWE_SEED `ProofContract`, `ProofCompletion`, eval, or proposal. **SEA** = SEA-Forge obligation or settlement code. Class is for the best representation.

| Field | CEP | DF | SS | SEA | Best class |
|---|---|---|---|---|---|
| Claim | Question `question_form`, `target_states` (CEP-0005 §5.1). Evidence `target_claim_ref` (CEP-0006 §6.1) | `claim_id` (content hash), `question_form` (verification_contract.rs:86-95, 364-376) | `ProofContract.criterion`, a free string (governed_submission.rs:84) | `expectation_digest` (obligation.rs:58) | Implemented in DF and SS; Declared in CEP |
| Success / failure | Benchmark answer key and `expected_answer_shape` (CEP-0009 §7.4) | `expected_answer_shape = boolean_with_failure_list` (line 377) | `proof_status: passed | failed` (proof_completed.rs); `EvalStatus` | judge `supported/contradicted` (obligation.rs:297) | Implemented (SEA, SS, DF); Declared (CEP) |
| Invariants | CEP-0001 §5.6 constraint status; CEP-0003 §10.1 | `PolicyKind::Constraint`, `Obligation`; application invariant / precondition / postcondition (ast.rs:300) | `HarnessNeed.constraints` (harness.rs:108) | none | Implemented (DF policy), Declared (CEP) |
| Method | Benchmark scorer (CEP-0009 §6.1 `core_metrics`); no method field in Question | `ObligationKind` maps to projection (lean / gauge) | `EvalCheck.check_type`, `command_check` (declared_proof.rs) | `verifier_argv_digest` (obligation.rs:131-133) | Implemented (SS, SEA); Declared (CEP) |
| Required evidence | Evidence fields (CEP-0006 §6.1) and types (§10, 19 types) | `evidence_types` per kind (test_result, conformance_result, configuration_snapshot) | `EvalCheck.evidence_required` (string) | evidence item fields (cep.rs:1781) | Implemented (DF, SEA); Declared (CEP full list) |
| Sufficiency | CEP-0007 §13.1 Threshold Record (12 fields) | none | `ValidationRequirement.blocking` (harness.baml) | `SettlementCriteria` (2 fields only) | Partial: Declared (CEP), Integrated subset (SEA) |
| Authority | `authority_refs` (CEP-0005 §815); `applicable_authority_refs` (CEP-0005:408); `authority_requirements` (CEP-0007 §13.1) | application policy binding | none; operational outcome is explicitly "not a proof verdict" | `authority_decision` profile (allow/deny/escalate/unknown) integrated | Integrated (SEA, authority decision); Declared (CEP threshold) |
| Response to insufficient evidence | CEP-0007 §8.3 sufficiency-failure, §11.1 `unsettled`, §11.2 `partially_settled`; CEP-0005 §1020 | three-valued Unknown (policy/core.rs:290) | `EvalStatus::Inconclusive` (not routed) | `unsettled`; obligation `unresolved` → `rejected` | Integrated (SEA); Declared (CEP) |
| Expected changes | CEP-0007 §8.1 `state_update_recommendation`; CEP-0007:97 "the expected change occurred" | none | `ProofCompletion.expected_outcome` (verbatim); `SkillProposal.proposed_behavior` | `expectation_digest` frozen | Implemented (SS); Declared (CEP) |
| Expected non-changes | none | none | `HarnessNeed.non_goals` (harness.rs:108); `HarnessADR.rollback_plan` | none | Declared (SS template) or none; **gap** |

Notes:
- "Expected non-changes" has only a typed `non_goals` in SWE_SEED. `external_side_effects.must_not_change` exists only in `~/projects/domainforge/.agents/specs/AGENT_SPEC_TEMPLATE.yaml:670` (placeholder template, Declared).
- "Response to insufficient evidence" is implemented as a status in SEA-Forge, not as a field on a contract. No repo declares a per-contract response field.

## 7. Table: five verification grounds to existing representation

No repo uses these five terms. The mapping is my derivation, so the classes below are Inferred.

| Ground | Existing representation | Where | Class |
|---|---|---|---|
| Deductive (proof from declared rules) | Lean `decide`-discharged theorems; TLA+ SANY+TLC model-check | `domainforge-core/src/projection/lean/mod.rs:5-6, 300`; CI `verify-lean` ci.yml:551; `docs/projection-target-implementation-status.md:18` | Implemented, CI-gated |
| Conformance (matches a declared schema or spec) | `conformance_result` evidence type; anti-collapse corpus; JSON schema validation; OPA differential tests; AsyncAPI validation | CEP-0006 §10; `conformance/fixtures/anti-collapse/`; `docs/projection-target-implementation-status.md` (Rego, AsyncAPI) | Implemented |
| Empirical (observed in a run) | Discrimination run and closure (SEA-Forge); RealityGap observed records; SWE_SEED live proof (`proof_type: live`); `test_result` and `execution_log` evidence types | `obligation.rs:185-232`; `cep/benchmarks/reality-gap/cases/*/observed.jsonl`; `proof_completed.rs` | Implemented (SEA, SS); Declared (CEP) |
| Referential (checked against an external record of truth) | RealityTrace corroboration of evidence items; ledger chain verification; `external_record` evidence type | `cep.rs:1396-1500` (`EvidenceSource`, `CORROBORATED_FIELDS`); CEP-0006 §10 | Implemented (SEA); Declared (CEP) |
| Judgmental (a person or model decides) | `human_attestation`, `manual_inspection`, `approval_record` evidence types; `model_output`; SEA-Forge approval state; SWE_SEED `Waived` status with a reason | CEP-0006 §10; `cep.rs:754-776` (ApprovalState); `eval/mod.rs:35` | Declared (types); Implemented (approval state) |

Gap: DomainForge's `Availability` obligation is **declared-state only** (its own limitation text), so it is neither empirical nor referential. Its evidence type `configuration_snapshot` is a referential-looking type with no referent check.

## 8. Redundant or overlapping schemas

1. **Evidence records (3 overlapping).** CEP-0006 §6.1 evidence (14 fields), SEA-Forge evidence item (`cep.rs:1781`, carries `direction` and `reliability`, matches CEP), SWE_SEED `EvalCheckResult.evidence` (a string). CEP and SEA agree; SWE_SEED does not use the CEP shape. Evidence: `cep.rs:1781-1813`, `eval/result.rs`.
2. **Settlement or outcome (4 vocabularies).**
   - CEP-0007 §11: 13 statuses, not schema-enforced.
   - SEA-Forge: `settled | unsettled | rejected | failed | unknown` (`cep.rs`).
   - SWE_SEED proof: `passed | failed`. Eval: `Pass | Fail | Waived | Inconclusive`. Operational: `Accepted | Rejected`.
   - Calibration branch: `qualified | unsuitable | unsupported | descriptive_only`.
   - `rejected` (SEA) is not in CEP-0007's list. `failed` is. This is a drift to resolve.
3. **"What must be checked" (4 representations with different identity).** SWE_SEED `ProofContract.criterion` (free text, submission-time). DomainForge `VerificationObligation` (content-hash `claim_id`). CEP benchmark answer key (case-scoped). SEA-Forge `ObligationClaims` (`expectation_digest` plus threshold ledger position). Only SEA-Forge freezes the expectation with a digest and a ledger position. Evidence: `proof_completed.rs:204`, `verification_contract.rs:364`, `obligation.rs:58-72`.
4. **Expectation references.** CEP Question and Threshold ids; DomainForge `expected_answer_shape`; SWE_SEED `expected_outcome` (verbatim); unmerged `interaction_event.expectation_refs` (`question:` / `threshold:` prefixes). The unmerged profile is the only one that types the link.
5. **Capability.** CEP CapabilityBench (score is not capability), calibration proficiency (`theta` is "not CEP Capability" per the estimator's limitations), SWE_SEED capability activation needing live `Pass`. The word is overloaded. The glossary of each repo warns about it.
6. **Benchmark vs proof vs eval.** CEP benchmark families, SWE_SEED eval specs, DomainForge `ObligationKind`. Three runners for "is this claim supported". No shared schema.

## 9. What is Unknown or not verified

- I did not run any tests or CI. "Implemented" means code plus a test or CI step exists.
- CI status for PR #5 head `1e4b523`: not queried. Use `gh run list --branch rfc/capability-calibration` if needed.
- Whether `cep_obligation` and `cep_settlement` run in an automated gate (not found in `.github/`; `justfile` not checked).
- Whether the RealityTrace expected-vs-observed comparison exists (referenced in `proof_completed.rs:21-23`; RealityTrace not in scope).
- Whether `fde/integration` has a PR and whether it is intended to merge.
- I did not re-verify all findings from the 2026-11-19 prior recon. The CEP profile count and "DomainForge emits exactly one CEP profile" are stale for the `verification-contract` mode (§3.2).

## 10. Files of interest (absolute paths)

- CEP calibration: `~/projects/cep` branch `origin/rfc/capability-calibration`: `rfc/RFC-0001-capability-calibration.md` (§4.1, §4.2, §4.4), `src/cep/calibration/estimator.py`, `tests/test_calibration.py`, `.agents/CURRENT_STATUS.md`.
- CEP spec: `~/projects/cep/spec/CEP-0005-question-model.md`, `CEP-0006-evidence-model.md` (§6.1, §10), `CEP-0007-settlement-model.md` (§8.1, §11, §13), `CEP-0009-benchmark-model.md` (§6, §7.4).
- DomainForge: `~/projects/domainforge/domainforge-core/src/application/verification_contract.rs`, `domainforge-core/src/projection/lean/mod.rs`, `domainforge-core/src/projection/tla/mod.rs`, `docs/projection-target-implementation-status.md`, `.github/workflows/ci.yml` (lines 551-660).
- SWE_SEED: `~/projects/SWE_SEED/crates/swe-seed-core/src/federation/governed_submission.rs`, `federation/proof_completed.rs`, `federation/operational_settlement.rs`, `eval/mod.rs`, `learning/proposal.rs`, `learning/candidate.rs`, `learning/adaptation.rs`, `contracts/harness.rs`.
- SEA-Forge: `~/projects/sea-rs/crates/sea-forge-authority/src/cep.rs` (lines 58-100, 1396-1500, 1781-1825, 2280-2330), `src/cep/obligation.rs` (lines 36-132, 161-310), `tests/cep_obligation.rs`, `tests/cep_settlement.rs`.
- Prior recon (verified in part): `~/projects/sea-rs/.agents/reports/2026-11-19-cognitiveos-convergence/recon/cep-and-domainforge-contracts.md`.
