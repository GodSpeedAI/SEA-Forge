# R4: SEA-Forge recon for convergent governed execution

Recon date: 2026-12-07 (UTC). Read-only. No repo was checked out, reset, committed or pushed. All citations are `origin/main` unless marked `(branch)`, `(worktree)` or `(working tree)`. "Not found" means `git grep` over `crates/`, `contracts/`, `docs/` and `spec/` on origin/main returned no match.

Classification legend: `implemented` (code and tests on origin/main), `partial`, `disconnected` (exists, nothing in the repo consumes it), `duplicated`, `obsolete`, `branch-only`, `described-only` (docs or design only).

---

## 1. Repo state

| Item | Value |
|---|---|
| origin/main head | `77fdd9ce`, 2026-12-07 21:29 UTC, `docs(agents): publish the Semantic Least Privilege design (#197)` |
| Local `main` | `188a823b` (behind origin). Working tree has uncommitted edits to `.agents/CURRENT_STATUS.md` and `.yaml`. |
| Local CURRENT_STATUS.md | revision **425** (stale). origin/main revision is **485**. Read origin/main for current state. |
| Last commit touching `crates/sea-forge-authority` | `1cfb0d1c` (release 0.7.0, #185) |
| Branch `feat/190-verifiable-authority-decision` | **Not present** locally or on origin. Its work landed as PR #191 (merged 2026-12-06, `feat(authority): commit and prove the authority decision envelope (#190)`). |
| Branch `t/166-pilot` | Local, 2026-12-05. Pilot-mode work for loop 1 later merged as PR #187 (2026-12-06). Check for any unmerged tail before deleting. |
| Branch `fix/serde-json-rustsec-2026-0649` | Local, 2026-12-07. Dependency security bump; not part of this study. |
| Branches `fix/183-improve-open-replay`, `fix/cross-domain-freeze-race` | Local, 2026-12-05. Likely superseded by PRs #182, #184 (merged). Not verified. |
| Branches `integration/cognitiveos-108-rebase`, `t/117-receipt-port`, `t/158-168-local`, `docs/publish-cognitiveos-reports` | Local, 2026-12-05/06. Not read in depth. |
| Worktrees relevant here | `_wt/cog-os/t2-sea` (`feat/t2-cell-security-profiles`), `_wt/cog-os/t1a-sea` (`feat/t1a-sea-receipt-relay`), `_wt/cog-os/t6-sea` (`feat/t6-trace-correlation`), `_wt/sf-166` (`t/166-pilot`), `_wt/sf-168` (`t/158-168-local`), `_wt/sf-117` (`t/117-receipt-port`), `_wt/sf-156` (`integration/cognitiveos-108-rebase`), `_wt/sf-166`... `_wt/fde-sea-rs-integration` (`fde/integration`). |

---

## 2. Design-stage status (2026-12-04 verifiable-recursive-improvement, TICKETS.md)

Source: `gh issue view` on GodSpeedAI/SEA-Forge, 2026-12-07.

| Stage | Ticket (issue) | State | Code anchor on origin/main |
|---|---|---|---|
| S0 baselines | #159 | CLOSED 2026-12-04 | `.agents/reports/2026-12-04-verifiable-recursive-improvement/baselines.md` (doc only) |
| S1 fail closed | #160 | CLOSED | `crates/sea-forge-settlement/src/lib.rs` `settle_inner` lines 40-60; `crates/sea-forge-core/src/types.rs:789` `declares_criterion` |
| S1 audit tool `ledger audit-no-criterion` | (in design 0a, not clearly in #160) | **not built** | not found (0 hits) |
| S1 manager fix | (design 0a) | done | `crates/sea-forge-cli/src/commands/manager.rs:292-317` `synthesized_proposal` now sets `require_approval: true` |
| S2 M0 one ordinary case end to end | #161 | CLOSED | not traced in detail |
| S3 freeze contract | #162 | CLOSED | `crates/sea-forge-cli/src/commands/contract.rs` `freeze` (l.160), `freeze_inner` (l.175), `freeze_policy` (l.243), `install_all` (l.343); `main.rs:419` `ContractCommand`; `Privileged` trait (l.22-41) for sudo/account |
| S3 bind contract into allow / refuse changed | #163 | CLOSED | `crates/sea-forge-authority/src/contract_binding.rs` (`ContractClaim`, `resolve_named` l.170); `crates/sea-forge-authority/tests/cep_contract_binding.rs` |
| S4 paired runner | #164 | CLOSED (issue) | Consumer side only in SEA-Forge: `crates/sea-forge-authority/src/improvement.rs:278` `Report` (`report.json`), `:401` source `paired-runner`. **The runner itself is not in `crates/`.** Open question, see section 9. |
| S5 open/settle, residue, card, digest | #165 | CLOSED | `improvement.rs` `open_with` (l.182), `settle` (l.511), `card_of` (l.720), weekly digest (l.1015); `crates/sea-forge-cli/src/commands/improve.rs` `open` (l.68), `settle` (l.147); `disposition.rs` `card`, `digest` |
| S6 blast-radius triage, raise-only | #169 | CLOSED | `crates/sea-forge-authority/src/decision_class.rs` `BlastRadius` (l.62), `is_two_way` (l.81), `DecisionClassPolicy` (l.94), `classify` (l.193). Literal "raise-only" not found by name. |
| S6 circuit breaker | #170 | CLOSED | `crates/sea-forge-authority/src/decision_holds.rs` `on_rollback_settled` (l.77), `append_clear` (l.104) |
| S6 0b refuse planning with no criterion | #168 | CLOSED (PR #180 merged 2026-12-05) | `crates/sea-forge-planner/src/criteria.rs:267,282` `NO_CRITERION`, `no_criterion_warning`; tests `crates/sea-forge-planner/tests/no_criterion_templates.rs` (2 tests) |
| S6 client scope (no client scope yet) | #171 | CLOSED | `Scope` type in `sea-forge-core` `contract` module; `contract.rs:54` `dir_for(root, scope, id)` |
| Cross-domain demonstration | #167 | CLOSED | `crates/sea-forge-authority/tests/improvement_cross_domain.rs` |
| Loop 1 in cognate (TokenEconomizer prune) | #166 | **OPEN** | pilot merged (PR #187, 2026-12-06). Status note: contract frozen `contract:7572d5e1...` (2026-12-06); A/A attempt 2 stopped fail-closed at 55 of 120 runs (`outcome=unresolved basis=usage_unknown`) on the 5-hour limit; needs owner go-ahead (origin CURRENT_STATUS.md). |
| `~/.agents` pre-commit backstop | #172 | CLOSED | outside this repo; not checked |
| Verification compression | #173 | **OPEN** | not found in crates (grep `verification compression` 0 hits) |
| Canon OCS §16 correction | #174 | CLOSED | docs only |
| S7 desk-door grant / artifact-native apply X1-X11 | #175 | **OPEN** (ready-for-human) | `desk-door` not traced in this repo |
| S8 Gauntlet unified into paired runner | (no ticket in TICKETS.md) | not started | `gauntlet` appears only in a comment in `decision_class.rs` |
| S9 artifact-IP wiring IP-1..IP-9 | #176 | **OPEN** (ready-for-human) | `crates/sea-forge-artifact-ip` exists but is consumed only by `sea-forge-cli` (section 3) |

Summary: S1, S2, S3, S4 (consumer), S5, S6 are closed. The only tail inside S1 is the `audit-no-criterion` report. S7, S8, S9 and loop 1 are open or not started.

---

## 3. Capability inventory

| Capability | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Completed run with no criterion is held, not accepted | implemented | `sea-forge-settlement/src/lib.rs` `settle_inner` l.49-58 (`Escalated`, basis `no_criterion`, review_required=true); `sea-forge-core/src/types.rs:789` `declares_criterion` | `sea-forge-settlement/tests/no_criterion.rs` (5 tests: empty completed held, captured entry point held, write-only held, single-field criteria still judged, authority deny still wins) | The prompt's "fail-open, fixed yet?" question: **fixed**. `criteria_provenance.rs` in the same crate tests criteria *provenance* (11 tests), not the fail-open path. |
| Planner refuses items with no criterion | implemented | `sea-forge-planner/src/criteria.rs:267,282`; `templates.rs` | `sea-forge-planner/tests/no_criterion_templates.rs` (2); `sea-forge-planner/tests/criteria_provenance.rs` (24 tests, provenance/hash) | Built-in templates declare `require_exit_zero` (asserted by `every_built_in_template_declares_a_criterion_for_each_process_item`). |
| Manager synthesized proposal criteria | implemented | `sea-forge-cli/src/commands/manager.rs:292-317` `synthesized_proposal` sets `require_approval: true` | none found specific to this | Design claimed this as S1 item. Landed. |
| Audit of past accepts without criteria | **not built** | `sea-forge ledger audit-no-criterion` (0 hits in code) | none | Design 0a asks for it; baselines.md says not built yet. |
| CEP settlement refuses without bound criteria | partial (not re-verified) | `sea-forge-authority/src/cep.rs` `settle_inner` (l.2954); `min_supporting` (l.71), `min_reliability` (l.73) | `sea-forge-authority/tests/*` (not read individually) | Design says the CEP path already refuses. Not fully verified in this pass. |
| CEP obligation handling | implemented | `sea-forge-authority/src/cep/obligation.rs`: `Obligation` (l.58), `obligation_of` (l.90), `classify` (l.250), `judge` (l.297), `record_closure` (l.344), `settle_obligation` (l.428) | `sea-forge-authority/tests/cep_execution_profile_approvals.rs` (name only; not read) | consumed by `sea-forge-server/src/cep_authority.rs` and `cep.rs` |
| CEP world pin | implemented | `sea-forge-authority/src/cep/world_pin.rs` (`digest_hex` l.187) | `authority_decision_proof.rs` | World refs carried in envelopes (`contracts/fde/execution-episode-ref.v1.json`). |
| Authority decision envelope and proof | implemented | `sea-forge-authority/tests/authority_decision_proof.rs`, fixture `authority-decision-proof-v1.json`; PR #191 | yes | Replaces the branch `feat/190-verifiable-authority-decision`, which is gone. |
| Governed execution boundary: source/authority check | implemented | `sea-forge-server/src/governed_execution_boundary.rs` `canonical_agent` check returns `NotAuthoritative` (l.223); `BoundaryError` enum (l.253), `NotAuthoritative` (l.274), `SelfAssertedAuthority` (l.306) | `tests/convergence_t04_governed_ingress.rs` (12), `convergence_t05_authorized_execution.rs` (10), `convergence_t05_execution_observation.rs` (10, including `t05_forged_authority_decision_inside_response_has_no_authority_effect`) | The name `NotAuthoritative` is a `BoundaryError` variant, not a standalone type. |
| Authorized invocation emission | implemented | same file, `AuthorizedInvocation` (l.393), `emit_authorized_invocation` (l.468); `InvocationLedger` (l.665), `admit_authorized_invocation` (l.787) | `convergence_t05_authorized_execution.rs` (`t05_denied_authority_produces_no_invocation_and_no_side_effect`, `t05_escalated_...`) | "Only the envelope crosses to the execution environment" (doc comment). |
| Observation settlement against exact invocation | implemented | `governed_execution_boundary.rs` `settle_execution_observation` (l.929); `ObservationOutcome::{Settled, DuplicateDelivery}` (l.631); authority taken from ledger, not observation (l.1104-1117) | `convergence_t05_execution_observation.rs` | Duplicate delivery is consequence-free. |
| Operational settlement (T06) | implemented (test exists) | `tests/convergence_t06_operational_settlement.rs` | yes | Not read. |
| Whole-loop convergence (T11), variation (T12) | implemented (tests exist) | `tests/convergence_t11_whole_loop.rs`, `convergence_t12_variation.rs` | yes | Not read. |
| Operator / peer identity binding | implemented | `sea-forge-server/src/identity.rs`: `PeerIdentity` (l.58, Unix; l.82, Windows pipe), `current_principal` (l.110), `ActorClaim::parse` (l.165), `parse_on_behalf_of` (l.182), `DelegationProvenance` (l.213) | `tests/cell_security_profiles.rs` (`hardened_gateway_cell_rejects_excluded_workbench_uid_and_forged_on_behalf_of`) | Peer credential from socket, not from the request body. |
| Elevation | partial, narrow | `sea-forge-server/src/postgres.rs:368` "SEC-07 just-in-time elevation", l.416 `database_elevation_issued` | `postgres.rs` test `approval_window_bounds_and_then_refuses_elevated_sessions` (l.722) | Database scope only. Not a general elevation or grant mechanism. No elevation found in the governed boundary. |
| Cell security profiles (T2, commit `188a823b`) | implemented | `sea-forge-server/src/config.rs:287` `AuthorityProfile` enum; `effective_authority_profile`; `reload_changes_authority_profile`; `docs/decisions/ADR-017-execution-profile-boundary.md` | `sea-forge-server/tests/cell_security_profiles.rs` (2 async tests); `sea-forge-authority/tests/cep_execution_profile_approvals.rs` | Commit `188a823b` touched 1174 files (151k insertions), mostly scripts, fixtures and evidence. Only a small part is the profile code. |
| LifecycleContainment | implemented | `sea-forge-core/src/types.rs:577`: `CgroupLeaf`, `JobObject`, `ProcessGroup`, `GroupTerminatedDescendantsUnverified`, `SandboxCagePersists`; used in `sea-forge-sandbox/src/{isolated,jail,local,openshell}.rs` and `sea-forge-cli/src/plan_pipeline.rs` | `sea-forge-sandbox/tests/*` (17 files, not read individually) | `...Unverified` and `SandboxCagePersists` make an unverified containment state explicit. Good for honest reporting. |
| Landlock jail | implemented, no post-apply read-back | `sea-forge-sandbox/src/jail.rs` `apply_landlock` (l.41-175); `restrict_self` status check (l.139-160): `NotEnforced` and `PartiallyEnforced` both return `jail_unavailable` | sandbox tests | **Prompt asked about "Landlock read-back".** Found: the check uses the status that `restrict_self()` returns. No separate read-back of the applied ruleset was found. The only "read back" in the sandbox is the cgroup teardown check (`cgroup.rs` l.39, l.142, l.566). Inference: the Landlock read-back the prompt names is not implemented. |
| Workload execution acknowledgement | implemented | `sea-forge-sandbox/src/workload.rs` `ISOLATION_ACK_TIMEOUT` = 10 s (l.604-610) and an acknowledgement pipe with EOF semantics (l.588-646); `src/bin/sea-forge-workload-exec.rs` l.168-176; `src/isolated.rs` l.109 | sandbox tests | Bounds a wedged setup chain, not a running workload. |
| RealityTrace expectation and observation | implemented | `sea-forge-realitytrace/src/lib.rs`: `TRACE_SCHEMA` (l.22), `EXPECTATION_KIND = security_frozen_expectation` (l.24), `expectation_record` (l.66, committed before the attempt), `project` (l.118), `proof_completed` (l.200), `record_evidence` (l.286), `record_category` (l.337), `project_attempts` (l.377) | `tests/sec12_trace.rs`, `tests/evidence_recorded_contract.rs`, `tests/fde_contracts.rs`, `tests/broker_attempt_trace.rs` | Crate README: absent records are `unresolved`, never inferred; evidence categories never merge. |
| RealityTrace consumer | partial | `sea-forge-server/src/realitytrace_source.rs` (`RealityTraceSource`), used at `sea-forge-server/src/cep_authority.rs:550-553` | | The server reaches RealityTrace through its own source module. No `sea_forge_realitytrace::` symbol use was found in the server. |
| Residue record | implemented | `sea-forge-core/src/residue.rs` `Residue` struct (l.34-53): `problem_key`, `cause_hypothesis`, `candidate_digest`, `prediction`, `observed`, `cost`, `applicability`, `generation`, `proposer`, `evaluator`, `scope`, `evidence`, `rollback_ref`; `residue_value_digest` (l.57) | `sea-forge-authority/tests/improvement_loop.rs`, `improvement_cross_domain.rs` | `prediction` and `observed` sit next to each other here. This is the closest thing to expectation vs observation in the disposition record. Design says residue cites RealityTrace by digest (K8). The `evidence: Vec<String>` field is the only candidate; not verified. |
| Disposition (accept/reject/escalate) | implemented, with a different vocabulary | `improvement.rs:439` `disposition_of`: `settled` to `accepted`, `rejected` to `rejected`, else `escalated` | `improvement_loop.rs`, `improvement_cross_domain.rs` | **`defer` is not found anywhere** in crates (see section 5). |
| Disposition card and weekly digest | implemented | `improvement.rs` `card_of` (l.720), `read_card` (l.788), weekly digest (l.1015, l.1020); `sea-forge-cli/src/commands/disposition.rs` `card` (l.13), `digest` (l.20) | `improvement_loop.rs` | This is the closest existing "presentation" surface. CLI only. No Horizon or Workbench consumer in this repo. |
| Decision triage by blast radius | implemented | `decision_class.rs` (`BlastRadius` l.62, `Class` l.101, `classify` l.193); `decision_holds.rs` `active` (l.28) | `sea-forge-authority/tests/cep_decision_class.rs`, `cep_decision_class_missing.rs` | Gauntlet's `BlastRadius` is cited by name in the design; here it is a local type. |
| Contract freeze and verify | implemented | `contract.rs`: `init` (l.65), `freeze` (l.160), `freeze_policy` (l.243), `show`/`verify` in `ContractCommand` (main.rs l.419) | `sea-forge-authority/tests/improvement_cross_domain.rs` (grep "contract freeze") | Uses a `Privileged` trait so that freeze installs as a separate OS account. Contract revisions get a new digest (design rule). |
| Contract binding into the allow | implemented | `contract_binding.rs`: `ContractBindError` (l.25), `ContractClaim::parse` (l.66), `resolve_bound_contract` (l.136), `resolve_named` (l.170) | `cep_contract_binding.rs` | |
| Paired runner (loop 1 evaluator) | **not in crates/** | consumer: `improvement.rs` `Report`; source system `paired-runner` (l.401) | `improvement_loop.rs` uses fixtures | Where the runner code lives is an open question (section 9). |
| Settlement receipt and CEP ledger events | implemented | `sea-forge-ledger` (5 src, 6 test files) | | not traced in detail |
| Capability records (what the arrangement has shown) | implemented, not wired to improvement | `sea-forge-capability/src/promotion.rs`: `default_v02_policy` (l.53), `declaration_qualifies` (l.117), `build_capability_record` (l.190), `rebuild_capability` (l.485), `require_proven` (l.516); `memory.rs` (`extract_from_envelope` l.37, `recall_memory` l.165); `lib.rs`: `validate_extension_descriptor` (l.15), `append` (l.61), `recall` (l.83) | `tests/conformance_m4a.rs`, `conformance_m4b.rs` | Consumers: `sea-forge-cli` (`memory.rs`, `recall.rs`, `pipeline.rs`, `self_model.rs`), `sea-forge-thoth/src/service.rs:16` (promotion), `sea-forge-artifact-ip`. No link to `improvement.rs` found, so a loop-1 result does not update it. Inference: it is "disconnected" from the improvement path. |
| Promotion saga (WP-22) | implemented, slated for removal | `sea-forge-case-runner/src/promotion.rs` (module doc l.1-15: saga state keyed by saga key, per-proposal lock, roll back or resume) | case-runner tests | Design K7: delete after per-artifact pins (S7) land. |
| Artifact-IP identity, lifecycle, rights, gate | partial | `sea-forge-artifact-ip/src/lib.rs`: `IdentityStatus` (l.25), `TransitionKind` (l.32), `LifecycleStatus` (l.47), `ArtifactRegistrationRecord` (l.99), `RightsProfileRecord` (l.185), `authorize_rights_profile` (l.227), `GateResult` (l.265) | `tests/conformance_m8.rs` (only 1 test file) | Consumers: `sea-forge-cli/src/commands/artifact.rs` (`transition_command` l.21, `attest_command` l.250), `resume.rs` (l.166, l.184). No other crate consumes it. IP-1..IP-9 (#176) open. |
| Case Assignment contract | described / contract-only | `contracts/fde/assignment.v1.json` (26 invalid + 7 valid fixtures, 10 scenarios); validator use only in `sea-forge-realitytrace/tests/fde_contracts.rs:1707` | fixture tests | Glossary map says SEA-Forge authors it and Cognate implements it. No Rust producer or consumer in this repo. Classify `disconnected` from SEA-Forge's side. |
| Field Case document | implemented as contract; server consumer | `contracts/fde/field-case.v1.json` (`case_id`, `template_ref`, `revision`, `sop`, `fields`); consumers `sea-forge-server/src/sfwp/field_case_kinds.rs`, `case_records.rs`, `field_continuation.rs` | `fde_contracts.rs` (20 invalid fixtures) | `field_case.revised` is one of the six record kinds. |
| Case record append (v2) | implemented | `contracts/fde/case-record-append.v2.json` (54 scenarios); `sea-forge-server/src/sfwp/case_records.rs` | `fde_contracts.rs` | Disposition enums here are different from section 5. |
| Continuation / resume | implemented | `contracts/fde/continuation.v1.json`; CLI `sea-forge-cli/src/commands/resume.rs` | `fde_contracts.rs` | |
| Evidence crate | implemented, no tests | `sea-forge-evidence`: 2 src files, 0 test files; consumed by 6 crates | none | Not read. |
| `sea-forge-realitytrace` as a dependency | partial | consumed by `sea-forge-server` (Cargo) | | see RealityTrace consumer row |

---

## 4. Lifecycle mapping

Stages from BRIEF: intention, governing context, authorized execution, observation, evaluation, settlement or inconclusive, presentation, continuation.

| Stage | What this repo provides | Status |
|---|---|---|
| Intention / expected outcome | `Intent` and `Managed Case` in planner; contract claims (`improvement` claim key, `CLAIM_IMPROVEMENT` in `improvement.rs`); `expectation_record` in RealityTrace, committed before the attempt; `Residue.prediction` | partial. No single "intention" object carries across all of these. |
| Governing context (authority, scope, constraints) | CEP authority (`cep.rs`, `cep/obligation.rs`, `cep/world_pin.rs`); `contract_binding.rs`; `decision_class.rs` (blast radius); `Scope` (owner / global / client) | implemented |
| Authorized execution | `governed_execution_boundary.rs` `emit_authorized_invocation`, `admit_authorized_invocation`; sandbox jail and workload ack | implemented |
| Observation of actual effects | `settle_execution_observation`; `observe_file_effects` (called in boundary l.1124); RealityTrace `record_evidence`, `project_attempts` | implemented (file effects, security traces). Not a general observer for arbitrary effects. |
| Evaluation against explicit criteria | `declares_criterion` + `settle_inner` (local); CEP `settle_inner` with `min_supporting` / `min_reliability`; improvement `map_outcomes` (supported / contradicted / unresolved) | implemented |
| Evidence-bearing settlement or inconclusive | `SettlementStatus` `Accepted` / `Rejected` / `Escalated` (settlement lib.rs); `no_criterion` is an escalation; `unresolved` outcome for missing evidence (RealityTrace README) | implemented. The "inconclusive" state is `Escalated` or `unresolved`, not a separate status. |
| Presentation in an existing UI | disposition card and weekly digest (CLI, `disposition.rs`); `read_card` | partial. CLI only in this repo. Horizon and Workbench consumers are not in this repo. |
| Continuation from resulting state | residue with `rollback_ref`; `resume` CLI; `ObservationOutcome::DuplicateDelivery` (no rewrite) | partial |
| Controlled experiment (hypothesis, initial conditions, intervention, measurement, comparison, repetition) | loop 1: frozen contract, paired runner report, A/A noise run is in design (runner not located) | partial / described |
| Adversarial case (agent tries to establish unauthorized consequence) | tests: `t05_forged_authority_decision_inside_response_has_no_authority_effect`, `t04_placeholder_pseudo_identity_is_rejected`, `t05_late_observation_from_previous_generation_cannot_settle_current_slot`, `contract:<sha256>` re-hash (design K1; partial) | implemented for boundary; the contract protection is designed and freeze exists, but the evaluator re-hash is not verified |
| Failed or inconclusive work | `Escalated`, `unresolved`, A/A attempt 2 stopped fail-closed (origin status note) | implemented |
| Measuring developmental progression | `sea-forge-capability` `build_capability_record` / `require_proven`; artifact-IP stages | partial; not wired to improvement loop |

---

## 5. Vocabulary findings

| Term | Doc says | Code says | Citation |
|---|---|---|---|
| Disposition | accept / reject / escalate / **defer** (design glossary, terminology) | `accepted`, `rejected`, `escalated` only. **No `defer` anywhere in crates.** | `improvement.rs:439` `disposition_of`; grep `\bdefer\b` on authority, core, cli, settlement src: 0 hits |
| Disposition (CEP case records) | "disposition-not-in-the-six" fixture name suggests six | `close-satisfied`, `close-failed`, `continue`, `revise`, `escalate`, `suspend` with level `case` or `episode` | `contracts/fde/case-record-append.v2.json` `DispositionRecordedPayload` |
| Governance disposition | Allow / Deny / Escalate | `GovernanceDisposition`: allow, deny, escalate, boundary, degraded | `sea-forge-authority/src/lib.rs:40`; `NormalizedDisposition` in `sea-forge-core/src/types.rs:462` |
| THOTH disposition | n/a | `answered`, `partial`, `denied` | `sea-forge-thoth/src/protocol.rs:206` |
| Settlement record kinds | design says "five settlement record kinds" | case record registry is "closed to exactly these six kinds": `episode.frozen`, `episode.settled`, `field_case.revised`, `strategy.recorded`, `gate.assessed`, `disposition.recorded` | `contracts/fde/case-record-kinds.v1.json` description; `case-record-append.v2.json` Request kind enum |
| Settlement criteria | two types both named `SettlementCriteria` (design) | core `SettlementCriteria` (`types.rs`, `declares_criterion`); CEP `min_supporting` / `min_reliability` (`cep.rs:70-80`). Second type name not re-verified. | |
| Outcome | supported / contradicted / inconsistent / unresolved | `map_outcomes` in `improvement.rs`; RealityTrace README uses `unresolved` for absent evidence | `improvement.rs:327`; `realitytrace/src/README.md` |
| Promotion | design says it names three acts | `promotion.rs` (case-runner, WP-22 saga); `capability/src/promotion.rs` (capability record); artifact-IP stage transitions; THOTH `use sea_forge_capability::promotion` | four uses |
| Case Assignment | "one issued attempt... under a pinned episode" | contract exists (`assignment.v1.json`), no runtime producer or consumer in this repo | section 3 |
| Case (cross-product) | glossary says avoid "Case" unqualified | repo uses `Managed Case` and `case` interchangeably in CLI (`case.rs`) | `terminology.md` |

---

## 6. Interfaces

**Emits / consumes, by contract file:**

| Interface | File / symbol | Producer | Consumer in repo |
|---|---|---|---|
| Field Case document | `contracts/fde/field-case.v1.json` | server SFWP | `sea-forge-server/src/sfwp/field_case_kinds.rs` |
| Case record append v2 | `contracts/fde/case-record-append.v2.json` | server | `sea-forge-server/src/sfwp/case_records.rs` |
| Record-kind registry | `contracts/fde/case-record-kinds.v1.json` | fixtures | test only (`fde_contracts.rs`) |
| Case Assignment | `contracts/fde/assignment.v1.json` | none in repo (Cognate per glossary map) | **none** (test validator only) |
| Anchor | `contracts/fde/anchor.v1.json` | | `fde_contracts.rs` |
| Continuation / reserved operation | `contracts/fde/continuation.v1.json`, `reserved-operation.v1.json` | server | `fde_contracts.rs` |
| Execution episode ref | `contracts/fde/execution-episode-ref.v1.json` | server | `cep/world_pin.rs`, `case_guard.rs`, `sfwp/*` |
| Frozen reference | `contracts/fde/frozen-reference.v1.json` | | `fde_contracts.rs` |
| Governed invocation envelope | `AuthorizedInvocation.envelope` (v1, `source_agent`, `event_type`) | server boundary | sandbox / execution side (outside this repo, inference) |
| RealityTrace evidence | `crates/sea-forge-realitytrace/contracts/evidence-recorded.v1.schema.json` (+ `.record-kind.psv`) | `record_evidence` | `evidence_recorded_contract.rs` |
| Security trace schema | `TRACE_SCHEMA = sea-forge.security-trace/v1` | `project` | `sec12_trace.rs` |
| Expectation record | kind `security_frozen_expectation` | `expectation_record` | RealityTrace |
| Paired runner report | `report.json` (`Report::parse`) | external runner (not located) | `improvement.rs` |
| Ledger events | `sea-forge-ledger` | all | `sea-forge-ledger/tests` |
| Server contracts | `crates/sea-forge-server/contracts` (3 files, changed in `188a823b`) | | server tests |
| Schema bundle | `contracts/schema/*.schema.json` (generated; e.g. `CriterionCheck.schema.json`, `RunRecord.schema.json`) | | |

---

## 7. Duplications and disconnections

| # | Observed | Side A (cited) | Side B (cited) | Class |
|---|---|---|---|---|
| D1 | Three to four disposition vocabularies | `improvement.rs:439` accepted/rejected/escalated | `case-record-append.v2.json` close-satisfied/... | duplicated |
| D2 | Governance verdict vs normalized disposition | `sea-forge-authority/src/lib.rs:40` `GovernanceDisposition` | `sea-forge-core/src/types.rs:462` `NormalizedDisposition`, `Verdict` (Allow/Deny/Escalate) | duplicated |
| D3 | Two "promotion" machines | `sea-forge-case-runner/src/promotion.rs` (WP-22 saga) | `sea-forge-authority/src/improvement.rs` settle path (design K7 says the saga goes away) | duplicated, one slated for deletion |
| D4 | Two prediction records | RealityTrace `expectation_record` (`realitytrace/src/lib.rs:66`) | `Residue.prediction` (`core/src/residue.rs:39`) | duplicated; the residue one is not checked against the expectation in code (not verified) |
| D5 | Capability record vs improvement disposition card | `sea-forge-capability/src/promotion.rs` `build_capability_record` | `improvement.rs` `card_of` | disconnected from each other |
| D6 | Artifact-IP lifecycle vs settlement receipts | `sea-forge-artifact-ip` `ArtifactLifecycleRecord` (l.82) | `sea-forge-settlement` | consumed by CLI only; no join found |
| D7 | Case Assignment contract without producer | `contracts/fde/assignment.v1.json` | no Rust code | disconnected |
| D8 | Paired runner | design K5 names a generalized T18 paired runner | `improvement.rs` consumes `report.json`; runner not in `crates/` | disconnected (in this repo) |
| D9 | Decision triage and circuit breaker | `decision_class.rs` `classify` | `decision_holds.rs` `on_rollback_settled` | connected inside authority; no consumer found in CLI beyond improve |
| D10 | Evidence crate | `sea-forge-evidence` (0 tests, 6 consumers) | `sea-forge-realitytrace` `record_evidence` | unclear overlap, not read |
| D11 | Outcome vocab in CEP vs improvement | `cep.rs` settlement | `improvement.rs` `map_outcomes` supported/contradicted/unresolved | connected by mapping |

---

## 8. Things the prior designs claim about this repo

| Claim (source) | Verdict | Evidence |
|---|---|---|
| settle_inner accepts a completed run with no criteria (2026-12-04 design, Problem 1) | **Confirmed as past state, now fixed** | `settle_inner` l.49-58 now escalates; `tests/no_criterion.rs` |
| Manager `synthesized_proposal` carries empty criteria (design, Problem 1) | **Confirmed past state, now fixed** | `manager.rs:292-317` `require_approval: true` |
| Planner check warns no_criterion (design 0b) | confirmed | `criteria.rs:282`; #168 closed |
| `sea-forge ledger audit-no-criterion` (design 0a) | **contradicted / not done** | 0 hits; baselines.md says not built yet |
| CEP path refuses to settle without bound criteria (design section 3) | likely true, not re-verified | `cep.rs:2954` `settle_inner`; tests not read |
| RealityTrace reports absent records as `unresolved` (design K4) | confirmed | `realitytrace/src/README.md` l.19; `improvement.rs` `map_outcomes` |
| "Five settlement record kinds" (design Problem 3) | **contradicted by count** | registry lists six |
| Disposition is accept / reject / escalate / defer (terminology.md, design glossary) | **contradicted** | no `defer` in code; `improvement.rs:439` |
| Freeze installs a contract the improver cannot write (design K1) | implemented in code (freeze via `Privileged` sudo path) | `contract.rs` l.22-160; #162 closed. Enforcement of re-hash at evaluation not verified. |
| `contract:<sha256>` recorded in the allow (design K1) | partly confirmed | `contract_binding.rs`; test `cep_contract_binding.rs` |
| Improvement open/settle, residue, digest landed (design S5) | confirmed | section 3 |
| Blast-radius triage, circuit breaker landed (design S6) | confirmed | `decision_class.rs`, `decision_holds.rs`; #169, #170 closed |
| "Raise-only" triage (design DR-1 / #169) | not confirmed by name | `classify` exists; literal not found |
| THOTH answers only; Elephant decides (design K12) | partly | THOTH `ask` in `sea-forge-thoth/src/service.rs`; not read in depth |
| Artifact-IP pipeline (design S9) | partial | consumed by CLI only; #176 open |
| `sea-forge-capability` records what the arrangement has shown (design section 1) | partial | `build_capability_record` / `require_proven` exist; not wired to improvement |
| Landlock read-back (prompt) | **not found** | `jail.rs` checks `restrict_self` status only |
| Four outcome vocabularies (design Problem 3) | roughly confirmed | section 5 |
| Gauntlet unified into paired runner by S8 (design K5) | not started | no ticket; `gauntlet` only in a comment |
| Cross-domain demonstration (design section 10) | confirmed | `improvement_cross_domain.rs`; #167 closed |

---

## 9. Open questions I could not settle

1. **Where is the paired runner code (#164)?** Issue closed, but nothing in `crates/` matches "paired runner" except the consumer. Check `scripts/`, `.agents/preregistrations/`, or the cognate repo. Not checked in this pass.
2. **Was `audit-no-criterion` part of #160's acceptance?** It is in the design (0a) and absent from code. Either the issue dropped it or it was not in scope. Check the body of #160.
3. **Is the Landlock "read-back" a real requirement?** The prompt names it, but the design text in section 1-125 does not. Confirm the requirement source before treating its absence as a gap.
4. **Does "raise-only" triage exist as a rule?** `classify` exists in `decision_class.rs`. Not read line by line.
5. **Do CEP `settle_inner` criteria checks cover the empty-criteria case?** Not verified in tests.
6. **Is the residue `evidence` field citing RealityTrace by digest (K8)?** Field is `Vec<String>`; content not traced.
7. **Does the paired runner's A/A run need owner go-ahead?** Origin CURRENT_STATUS says yes for attempt 3 of #166 after attempt 2 stopped at 55 of 120 runs.
8. **Branch cleanup.** `t/166-pilot`, `fix/183-improve-open-replay`, `fix/cross-domain-freeze-race` are local. Verify their content is on origin/main before any deletion (memory rule: no deleting unmerged branches).
9. **Desk-door grant (S7, #175).** Not traced in SEA-Forge. Probably lives in a different repo or is not started.
10. **Local CURRENT_STATUS.md (rev 425) is stale.** Origin is rev 485. Anyone reading the working tree gets the wrong program state. This is an uncommitted edit on `main`, so do not overwrite it without checking.

---

## 10. Key file index (origin/main)

- Settlement fail-closed: `crates/sea-forge-settlement/src/lib.rs` (l.40-60), `crates/sea-forge-core/src/types.rs` (l.789), tests `crates/sea-forge-settlement/tests/no_criterion.rs`
- Planner: `crates/sea-forge-planner/src/criteria.rs` (l.267-282), `tests/no_criterion_templates.rs`
- Manager: `crates/sea-forge-cli/src/commands/manager.rs` (l.292-317)
- Contract: `crates/sea-forge-cli/src/commands/contract.rs`, `crates/sea-forge-authority/src/contract_binding.rs`, tests `cep_contract_binding.rs`
- Improvement: `crates/sea-forge-authority/src/improvement.rs`, `crates/sea-forge-cli/src/commands/improve.rs`, `disposition.rs`; `crates/sea-forge-core/src/residue.rs`
- Decision triage: `crates/sea-forge-authority/src/decision_class.rs`, `decision_holds.rs`
- CEP: `crates/sea-forge-authority/src/cep.rs` (l.2954 settle_inner), `cep/obligation.rs`, `cep/world_pin.rs`
- Governed boundary: `crates/sea-forge-server/src/governed_execution_boundary.rs`; `identity.rs`; `config.rs:287` AuthorityProfile; tests `convergence_t04_*`, `convergence_t05_*`, `convergence_t06_*`, `convergence_t11_*`, `convergence_t12_*`, `cell_security_profiles.rs`
- Sandbox: `crates/sea-forge-sandbox/src/jail.rs` (l.41-175), `workload.rs` (l.588-646), `isolated.rs`, `cgroup.rs`; `crates/sea-forge-core/src/types.rs:577` LifecycleContainment
- RealityTrace: `crates/sea-forge-realitytrace/src/lib.rs`, `README.md`, `src/README.md`
- Capability: `crates/sea-forge-capability/src/promotion.rs`, `memory.rs`, `lib.rs`
- Promotion saga: `crates/sea-forge-case-runner/src/promotion.rs`
- Artifact-IP: `crates/sea-forge-artifact-ip/src/lib.rs`, CLI `commands/artifact.rs`
- FDE contracts: `contracts/fde/*.json`, `contracts/fde/README.md`, `contracts/fde/case-record-kinds.v1.json`

---

## 11. Notes on method

- Read the design at `.agents/reports/2026-12-04-verifiable-recursive-improvement/design.md` lines 1-125, 304-400 (and headings), plus `TICKETS.md` and `baselines.md` (heads). Those are from the working tree, which has that directory untracked.
- Issue states came from `gh issue view` and `gh pr list` against GodSpeedAI/SEA-Forge on 2026-12-07.
- Not read in depth: `sea-forge-thoth`, `sea-forge-ledger`, `sea-forge-evidence`, CEP `cep.rs` body, most test files, `cep_authority.rs` in the server. Each is marked "not read" where it matters.
- No cargo builds, no test runs, no network calls beyond `git fetch` and `gh` read queries.
