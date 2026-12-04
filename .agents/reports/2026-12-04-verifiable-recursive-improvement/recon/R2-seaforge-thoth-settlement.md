# R2 Recon: SEA-Forge and THOTH, verification contract, settlement, self-model, promotion

- Generated: 2026-12-04T16:05Z (UTC, from `date -u`)
- Repo: `/home/sprime01/projects/sea-rs`, branch `main`, HEAD `188a823b`. Working tree had unrelated modified `.agents/*` files; no code files were modified. Another agent was active; nothing was checked out, built, or tested.
- Paths below are relative to the repo root unless absolute.
- Classification labels: **Declared** (named in a model, spec, or doc only), **Implemented** (code path read), **Integrated** (reachable from a CLI or server entry point), **Empirically demonstrated** (tests exist; their names are cited; NOT executed in this recon), **Inferred**, **Unknown**.
- Method: code reading with grep and targeted slices. No cargo, bun, or just runs. Prior recon was checked against HEAD and corrected where it conflicts (section 0).

---

## 0. Corrections to prior recon

| Prior claim | Status now | Evidence |
|---|---|---|
| "There is no type named `SettlementReceipt` anywhere in `crates/`" (2026-11-19 authority-settlement recon, §2) | **Wrong on HEAD 188a823b.** `pub struct SettlementReceipt` exists, an allowlisted projection of a verified final settlement. Consumed by the server. | `crates/sea-forge-authority/src/cep.rs:1494-1508` (struct), `:1678-1682` (`receipt_of`), `:2140-2146` (`settle_for_receipt`); `crates/sea-forge-server/src/cep_authority.rs:496`, `:546`, `:551`. Matches the glossary entry "Settlement Receipt" in `docs/reference/terminology.md`. |
| WP-22 promotion saga is "integration only" (2026-12-03 artifact recon, based on `main` @ 2f2ef65c) | **Present on this main.** | `crates/sea-forge-case-runner/src/promotion.rs` (steps `Begin/Freeze/Pin/Stamp/Complete/Rollback`, `:33-66`); `crates/sea-forge-case-runner/tests/promotion_saga.rs` exists. |
| `/home/sprime01/projects/RealityTrace` does not exist; sea-rs uses `sxr-core` pinned git dep | Still true (checked in prior recon; not re-checked here). | Prior report §6.1. |

---

## 1. THOTH: governed epistemic interface and manager loop

### 1.1 What THOTH is (crate `sea-forge-thoth`, 6 files, 2,620 LOC)

- Purpose: answer typed questions about kernel state from the self-model snapshot under a per-actor disclosure policy, committing question → plan → decision → answer to the ledger. `crates/sea-forge-thoth/README.md`.
- Entry point: `ask(root, actor_id, kind, subject, purpose, case_id)` at `crates/sea-forge-thoth/src/service.rs:303`. Callers: CLI `crates/sea-forge-cli/src/commands/ask.rs:8,14`; server SFWP verb `crates/sea-forge-server/src/lib.rs:3798-3806`; response view `crates/sea-forge-server/src/sfwp/thoth.rs`.
- Classification: **Integrated** (CLI and SFWP server). Tests: `crates/sea-forge-thoth/tests/conformance_m11_service.rs`, `crates/sea-forge-server/tests/conformance_m11_ask.rs`, `crates/sea-forge-cli/tests/ask_cli.rs` (**Empirically demonstrated**, not run).

### 1.2 Epistemic answer shape

- `ThothAnswer` with `disposition ∈ {Answered, Partial, Denied}`, `freshness ∈ {Current, Stale}`, claims as `GroundedClaim`, and `authority_notice` (`crates/sea-forge-thoth/src/protocol.rs:206-263`).
- `AUTHORITY_NOTICE = "This answer confers no execution authority."` at `protocol.rs:220`. A private duplicate exists at `crates/sea-forge-thoth/src/engine.rs:80`. This is redundant (see section 8).
- Epistemic rung ladder `ClaimStatus { Unknown, Unsupported, Declared, Installed, Available, Validated, Demonstrated }` at `protocol.rs:9-19`. Ordered (`engine.rs` test asserts `status < Demonstrated`).
- Claim classes include `SecurityImplementation`, `CustomerPrivate`, `CredentialBearing`, `PolicyThresholds`, all "high-risk, deny by default" (`protocol.rs:41-58`, `is_high_risk` at `:79`).
- Pure derivation: `answer_question` at `engine.rs:89`. Disclosure policy and snapshot are traits (`SnapshotView`, `DisclosurePolicy`). Freshness is refused before content queries when a grant requires fresh snapshots (`requires_fresh`, `crates/sea-forge-thoth/src/service.rs:260-267`; refusal checked in `engine.rs`).

### 1.3 What THOTH can and cannot authorize

| Question | Answer | Evidence |
|---|---|---|
| Can an answer authorize execution? | No. Every answer carries the notice. | `protocol.rs:220`, `:263`; test `protocol.rs:315`. Classification **Implemented**. |
| What does `ask` write? | Only the `thoth-asks` ledger stream (4 typed records: question, disclosure plan, decision, answer). | `service.rs:28` (`ASK_LEDGER_STREAM`), `:349-395`; README "Side Effects". **Implemented**. |
| Does `ask` call the authority engine? | No. It reads the authority policy file for disclosure grants only (`authority/active-policy.json`) and maps the asker to grant keys (`grant_keys_for`). | `service.rs:36-37`, `:226-276`. **Implemented**. |
| Does THOTH read verified authority data? | Yes. Capability truth is built from `read_all_declarations` plus `verify_case_declarations`, so only declarations that the authority verification does not refuse are used. | `service.rs:119-124`. **Implemented**. |
| Can THOTH itself settle or dispose? | No code path found. No THOTH module calls settlement or `decide`. | grep of `sea_forge_thoth` callers (section 1.1). **Implemented (absence checked by grep, not exhaustively).** |

### 1.4 Manager loop (the "manager judgment" part)

- Pure judgment: `judge(&ManagerView) -> ManagerJudgment` at `crates/sea-forge-thoth/src/manager.rs:22-31`. Rule order: completed → `Satisfied`; blocked → `Blocked`; ready work or new settlement → `Progressing`; else `Stalled`. Tests at `manager.rs` (`#[cfg(test)]`).
- `ManagerJudgment` in `crates/sea-forge-core/src/types.rs` (grep hit).
- Invoked by CLI `sea-forge manager iterate`: `crates/sea-forge-cli/src/commands/manager.rs:60-232`. Each iteration is ledgered as `manager_iteration` (`ManagerIteration`, `types.rs:981`).
  - `Satisfied`/`Progressing` → record only.
  - `Blocked` → action `Escalate` → `ApprovalRequest` (`manager.rs:246-291`).
  - `Stalled` → action `ProposeItem` → `propose_item` (`manager.rs:222-226`).
- Proposal authority: `propose_item` (case-runner `case_ops/mod.rs:464-506`) calls `mediation::authorize_read(...)` first. A denied proposal is recorded, not an error (`manager.rs:224-225`). **Integrated** (CLI) / **Implemented**.
- Manager is **not** a daemon (`manager.rs:59`) and its proposal is a fixed built-in catalog entry, `builtin:manager-agent-task-proposal@0.1.0` with a pinned SHA (`manager.rs:22-27`). It cannot invent free-form task content (per its own comment).
- **Finding (Inferred from code read; not executed):** `synthesized_proposal` builds the item with `settlement_criteria: SettlementCriteria::default()` and `settlement_criteria_ref: None` (`manager.rs`, `synthesized_proposal`). Nothing in `case_ops/mod.rs` attaches criteria during `propose_item` (the only `settlement_criteria` hit there is a record-kind string, `:783`). So a manager-proposed item carries no declared criteria. See section 4 for why this matters.

### 1.5 Governed epistemic vs execution split

- Knowledge-only verb: `thoth.ask` (SFWP). Authority-bearing verbs are separate: `authority_request` / `authority_decision` (CEP, section 3).
- The split is enforced in code by the separate write surfaces above. It is stated in the crate docs and `AUTHORITY_NOTICE`. Classification of the split as a *contract* (a single named field or type that separates the two): **Declared** only, in docs/notice text. No shared type ties them together.

---

## 2. ADLC machinery, ODI provenance, delegation, Separation of Duties

### 2.1 ADLC and ODI

| Item | Status | Evidence |
|---|---|---|
| `.sea` model of ADLC phases and ODI concepts (Entities "ADLC Phase", "Desired Outcome Criterion", "Outcome Importance Evidence", phases Frame/Design/Build/Activate sentries) | **Declared** | `models/adlc-odi-case@0.1.0.sea` (561 lines). |
| Built-in templates `adlc_case@0.1.0` and `odi_adlc_case@0.1.0` (phases Frame → Form → Build → Activate) | **Implemented, tested** (template tests) | `crates/sea-forge-planner/src/templates.rs:595-601`, `:618-619`, `:692` (M10 section), `:866`. |
| Stage-order and prerequisite validation for spec pipeline | **Implemented** | `crates/sea-forge-spec-pipeline/src/lib.rs:75` (`validate_stage_order`), `:169` (`validate_stage_prerequisites`), `:257` (`is_generated_zone`). |
| Runtime enforcement that ADLC phases gate a case | **Unknown / weak** | Only template item ordering and the spec-pipeline stage checks were found. No ADLC phase type in `sea-forge-core`. |

### 2.2 ODI provenance on settlement criteria

- A criteria record's `origin_refs` can point at a seed-model concept. The seed is `Desired Outcome Criterion` (`crates/sea-forge-cli/src/pipeline.rs:97-106`).
- `SeedModelResolver` checks refs against the bundled seed model (`crates/sea-forge-planner/src/criteria.rs:182`); `verify_desired_outcome_refs` (`criteria.rs:240`); `verify_plan_criteria_with_resolver` (`criteria.rs:344`).
- Tests: `crates/sea-forge-planner/tests/criteria_provenance.rs` `m10_desired_outcome_resolves_with_valid_resolver` (`:410`), `m10_desired_outcome_without_resolver_is_rejected` (`:419`), `m10_unresolved_desired_outcome_ref_is_criteria_provenance_error` (`:438`). **Empirically demonstrated** (tests exist).
- Classification of ODI-as-provenance: **Implemented** for criteria origin refs. ODI is not a runtime concept beyond that.

### 2.3 Delegation (three mechanisms plus one)

1. Gateway `on_behalf_of` (human through gateway process): `crates/sea-forge-server/src/identity.rs:729-828` (`resolve_delegated`), audit `delegation_audit.rs`. **Integrated**. Delegation "may narrow a role, never widen one" (`identity.rs:714-715`).
2. Agent-task delegation (`delegate` verb / `Operation::AgentTask`): `crates/sea-forge-server/src/delegation.rs`; bounds in `crates/sea-forge-agent/src/delegation.rs:17-26`; the requester supplies `criteria` (`delegation.rs:36-60`). **Integrated**.
3. Run-level delegation inside a case: `crates/sea-forge-server/src/sfwp/episode_gate.rs:747-780` (link record with `delegator`, `delegate`, `gateway_actor`, `ttl_secs: 8*3600`).
- Recursive or child-run delegation: **Absent** (consistent with prior recon §8; not re-checked).

### 2.4 Separation of Duties (SoD) enforcement

| Enforcement point | Mechanism | Evidence | Classification |
|---|---|---|---|
| CEP approval resolve: requester may not resolve own request | `self_approval_refused` | `crates/sea-forge-authority/src/cep.rs:1314-1319`, `:3812-3835` | Implemented; test `crates/sea-forge-authority/tests/cep_transition.rs:271` `the_requester_cannot_approve_their_own_move` |
| World pin promote/repin: approver ≠ proposer ≠ requester ≠ caller | check at `approver == proposer \|\| approver == standing.requester \|\| approver == caller.actor_id` | `crates/sea-forge-authority/src/cep/world_pin.rs:803` | Implemented; tests in `crates/sea-forge-authority/tests/world_pin.rs` |
| Policy SoD rules: `requester_role` must match actor; `approver_role` must be non-empty | `sod_rule_matches_action` (`lib.rs:2869`), `matching_sod_rules` (`:2907`), validation (`:1158-1159`, `:1495-1496`), break-glass rule (`:1082`) | `crates/sea-forge-authority/src/lib.rs` | Implemented; tests `sod_requester_role_must_match_actor` (`lib.rs:5396`), `configured_sod_approver_role_propagates_to_decision` (`:4561`), `capitalize_sod_*` (`:5349`, `:5470`), `rule_disposition_cannot_override_rbac_or_sod` (`:4650`) |
| Artifact capitalization: approver ≠ actor and approval bound | `approval.resolved_by != token.approver_id` and `token.approver_id == token.actor_id` refusals | `crates/sea-forge-artifact-ip/src/lib.rs:2919`, `:3169-3171`; `:1617-1628`, `:1637-1642` (prior recon) | Implemented; `crates/sea-forge-artifact-ip/tests/conformance_m8.rs` |
| Approval consumed once | `cep-approval-use:<id>` via `commit_typed_new` | `cep.rs:764-766`, `:1152-1162` | Implemented; `crates/sea-forge-authority/tests/approval_consumption.rs` |
| Settlement may not be self-declared by the executor | `no_self_settlement` (interaction events) | `crates/sea-forge-server/src/sfwp/interaction_events.rs:86` | Declared in event data; enforcement not traced in this recon. **Unknown** |

Note: `sea-forge-authority/src/lib.rs:1082` (break-glass rule) is an explicit exception path and should be checked against the SoD intent by whoever owns policy.

---

## 3. Case lifecycle, intention, settlement, evidence, refusal types

### 3.1 Crates (one line each, from `Cargo.toml` `description`)

| Crate | Role |
|---|---|
| sea-forge-agent | Governed HTTP agent provider adapters; delegation bounds (`delegation.rs`). |
| sea-forge-artifact-ip | Artifact-to-IP registration and transition validation (Synthesize/Productize/Capitalize; approver ≠ actor). |
| sea-forge-authority | Policy, identity, governance verdicts; CEP authority/evidence/settlement service (`cep.rs`, `cep/obligation.rs`, `cep/world_pin.rs`, `cep/command_launch.rs`). |
| sea-forge-capability | Capability memory, extension validation, capability promotion policy (`promotion.rs`). |
| sea-forge-case-runner | Case lifecycle primitives; `case_ops` (mediation, propose, advance); WP-22 promotion saga. |
| sea-forge-cell | SeaCell federation: cell identity, bundle export/import. |
| sea-forge-changeset | Git-backed transactional workspaces; CAS `promote`. |
| sea-forge-cli | One-shot CLI: run, validate, inspect, ask, manager, self-model. |
| sea-forge-core | Kernel types (`types.rs`), lifecycle, ids, timefmt. |
| sea-forge-domain | Intent vocabulary and domain planning primitives. |
| sea-forge-domainforge | First-party DomainForge adapter; parses `.sea` via pinned `domainforge-core =0.22.0`; `WorldRef` re-export; `WorldRegistry` (`world.rs`). |
| sea-forge-evidence | Evidence and artifact capture (1 file, 235 LOC). |
| sea-forge-extension | Extension descriptor and registry: import, adopt, status (Active/Disabled/Quarantined/Superseded). |
| sea-forge-ledger | Append-only chained, MMR-committed, signed ledger; `commit_typed_once` / `commit_typed_new`. |
| sea-forge-os | Windows FFI bindings (only crate allowed `unsafe`). |
| sea-forge-planner | Case plan construction; criteria derivation and verification (`criteria.rs`); templates (`templates.rs`). |
| sea-forge-realitytrace | Ledger-derived security evidence for RealityTrace and auditors. |
| sea-forge-runtime | Command execution runtime. |
| sea-forge-sandbox | Sandbox backends and workspace path safety (`select_sandbox`). |
| sea-forge-self-model | Genesis self-model: bundled `.sea` models, realizations, snapshots, rebuild/validate. |
| sea-forge-server | Concurrent case server; SFWP verbs; CEP authority wiring (`cep_authority.rs`); governed execution boundary and settlement return. |
| sea-forge-settlement | Local run settlement `settle()` and batch evaluation. |
| sea-forge-spec-pipeline | Spec-to-code pipeline stages, chain hash, generated-zone guard. |
| sea-forge-thoth | Typed governed epistemic interface and manager judgment (section 1). |
| sea-forge-trace | Trace event recording. |

### 3.2 Two settlement lineages (plus governed)

| Lineage | Producer | Status vocabulary | Persisted as | Evidence |
|---|---|---|---|---|
| Local run settlement | `sea_forge_settlement::settle` (`crates/sea-forge-settlement/src/lib.rs:17`) | `Accepted / Rejected / Escalated` (`crates/sea-forge-core/src/types.rs:922-926`) | `settlement.json` in run dir (writers `crates/sea-forge-cli/src/plan_pipeline.rs:648,843`, `pipeline.rs:657`, `commands/resume.rs:587,1053`) | `SettlementEvent` `types.rs:935-946` |
| CEP operation settlement | `CepAuthorityService::settle_with` (`cep.rs:2140`, `:1702`) | `settled / rejected / unsettled` + `final_status` (`cep.rs:1421-1429`) | ledger `settlement_packet`, keys `cep-settle-final:<op>` / `cep-settle:<op>:<hash>` (`cep.rs:1919-1964`) | `cep.rs:2268-2340` |
| CEP obligation settlement | `settle_obligation` (`cep/obligation.rs:428`) | epistemic `supported / contradicted / unresolved / inconsistent` + settlement `settled / rejected / unsettled` (`obligation.rs` judge `:297-308`) | same ledger | `crates/sea-forge-authority/tests/cep_obligation.rs:391-437` |
| Governed operational settlement | `evaluate_operational_settlement` (`crates/sea-forge-server/src/governed_settlement_return.rs:291`) | kernel `SettlementStatus` | `OperationalSettlement` envelope, 7 required fields (`:41-49`) | `governed_settlement_return.rs:277-290` |

There is also a kernel `SettlementDeclaration` (`crates/sea-forge-core/src/types.rs:1121-1143`; status `Accepted/Rejected/Escalated` at `:1046`; `strength`, `declarer`, `independence`, `verifier_ref`, `verifier_sha256`, `criteria_sha256`) and `SettlementCriteriaRecord` (`types.rs:873-882`).

### 3.3 Evidence and refusal types

- Evidence packet validation: 11 ordered fail-closed checks, `crates/sea-forge-authority/src/cep.rs:1582-1688` (size, kind, profile, world, required ids, lineage, questions, evidence items, committed allow decision must exist, policy gate `evidence_mutation`, corroboration).
- Evidence direction ∈ `{supports, contradicts, unknown}` (`cep.rs:1454-1489`). Item fields `EvidenceItem` (`cep.rs:1445-1452`).
- Corroboration against RealityTrace's own record: `CORROBORATED_FIELDS` (`cep.rs:1356-1364`), `corroborate` (`cep.rs:1439-1470`). Implementation of `EvidenceSource` for RealityTrace: `crates/sea-forge-server/src/realitytrace_source.rs:137-180`.
- Refusal classes (CEP): `cep_request_oversize`, `cep_request_invalid`, `cep_world_refused`, `cep_approval_refused`, `cep_evidence_refused`, `cep_settlement_pending`, `cep_transition_refused`, `cep_authority_internal` (`cep.rs:157-171`); every refusal is `no_side_effect: true` (`crates/sea-forge-server/src/cep_authority.rs:16-18`). Other refusal variants: `identity_required` (`lib.rs:2866`), `delegation_audit_unwritable` (`delegation_audit.rs`).
- `ForgeError` variants (`crates/sea-forge-core/src/errors.rs`): Input, UnknownIntent, Config, UnsafePath, Io, Serialization, Plan, Internal, SelfModel, Run.
- `CepAuthorityError` variants: Oversize, Malformed, WrongKind, WrongProfile, World, Approval, Evidence, SettlementPending, Transition, Claims, Internal, Receipt, Replay, NonFinal.

### 3.4 Intention and case states

- `Intent { intent_id, summary, actor_id, process_id, created_at }` (`crates/sea-forge-core/src/types.rs:6-12`). **No version field.** Intent versioning: **Absent**.
- `Case.version` exists (`types.rs:23-30`); `CaseState { Active, AwaitingApproval, Completed, Terminated }` (`types.rs:16-21`).
- Field-case documents carry `revision` (`crates/sea-forge-core/src/field_case.rs:109-122`) — a separate revision concept for FDE cases.
- `ApprovalStatus { Pending, Approved, Rejected, Expired }` (`types.rs:950-955`).

---

## 4. Missing evidence: match / mismatch / undefined

| Path | Missing or unknown evidence | Code | Classification |
|---|---|---|---|
| Obligation (RealityTrace ledger) | Absent run row → `Undefined` (asserted occurrence unsupported). Malformed/late/unknown-argv/crashed/no-exit-code → `Undefined`. Only Known results decide. | `cep/obligation.rs:250-290` (`classify`), `RunResult` `:235-239` | Implemented; `cep_obligation.rs` tests |
| Obligation judge | `(pass,fail)` table: both → inconsistent/unsettled; pass only → supported/settled; fail only → contradicted/rejected; neither → unresolved/**rejected** | `obligation.rs:297-308` | Implemented; window closes at C so result is final |
| Obligation: non-obligation modality | Refused: "only obligation settles". No permission or prohibition modality exists. | `obligation.rs:96-101` | Implemented. Prohibition-like check is the discrimination run B (`obligation.rs:3-27`, must NOT have observed the statement) |
| Evidence-item rule (`settle_with`) | Per question: any `contradicts` → **rejected** (monotone); else supporting (direction=supports and reliability ≥ min) ≥ min_supporting → settled; else **unsettled** with `missing_evidence`. Overall: any rejected → rejected; all settled → settled; else unsettled. | `cep.rs:2268-2338`; tests `cep_settlement.rs:235` (unknown-only stays unsettled, re-evaluable), `:272` (contradiction rejects; later support cannot undo) | Implemented; tests exist |
| Local `settle()` | No execution record → **Rejected**. Execution not Completed → Rejected. Completed + `require_exit_zero=false` + no artifacts + no stdout criterion → **Accepted**. | `crates/sea-forge-settlement/src/lib.rs:60-128` | Implemented (see finding 4.1) |
| Governed settlement | Any non-completed → Rejected. Completed contributes nothing; every declared criterion must be attested by observed effects. Empty declared criteria → error (no settlement). | `governed_settlement_return.rs:277-307`, `:248-254` | Implemented |
| Presence model (WP-22 saga) | `Presence { Absent, Match, Mismatch }`; any Mismatch refuses; the saga has a sticky "uncertain" terminal. | `crates/sea-forge-case-runner/src/promotion.rs:495-499`, `:627`, `:634-641` | Implemented; `tests/promotion_saga.rs` |
| THOTH | Unknown claim rung (`ClaimStatus::Unknown`) and `Denied` disposition with `claim_class_not_granted`. | `protocol.rs:9-19`, `service.rs:292` | Implemented |

Finding 4.1 (**Implemented, code read**): in `settle()`, a Completed execution with empty criteria settles Accepted. The default `SettlementCriteria` requires nothing. Combined with 1.4 (manager proposals carry default criteria), a manager-proposed item could settle Accepted on bare process completion. Not executed. Recommend a test before relying on it.

Finding 4.2: the same kind of missing evidence yields three different outcomes: `unsettled` (evidence-item path, re-evaluable), `unresolved → rejected` (obligation path, final at closure), `Rejected` (local path, immediate). Contradiction also differs: evidence-item path rejects on any contradicting item regardless of reliability; obligation path marks both-known as `unsettled` (inconsistent).

---

## 5. Proposal, experiment, promotion, rollback, criteria revision

| Mechanism | What exists | Rollback? | Classification | Evidence |
|---|---|---|---|---|
| Bounded experiment / candidate evaluation harness | **None** as a first-class concept. `candidate` hits are OPA policy-candidate tests (`crates/sea-forge-authority/tests/opa_candidate.rs`) and unrelated. Evaluator scores are recorded "never standing" (`types.rs:891-893`). | n/a | Absent | grep (`candidate` 47 files, mostly unrelated) |
| Manager proposal (plan item from fixed catalog) | Authority-mediated `propose_item`; denied proposal recorded. | No | Integrated | section 1.4 |
| Extension lifecycle | import (disabled) → `adopt` (authority-checked, disabled→active) → Quarantined / Superseded states. | No explicit rollback function. A test comment refers to "quarantined→active rollbacks". | Implemented | `crates/sea-forge-extension/src/lib.rs:53-58`, `:320`, `:347-381`, comment `:878` |
| Capability promotion (declarations) | `declaration_qualifies`: a declaration by the same author as the capability cannot count; weight ≥ min reliability; fixed-point arithmetic. Used by artifact-ip capitalization and THOTH capability view. | n/a | Implemented | `crates/sea-forge-capability/src/promotion.rs:117-161`, `:235`; `crates/sea-forge-artifact-ip/src/lib.rs:1167`, `:3098`; `crates/sea-forge-thoth/src/service.rs:16` |
| World pin promote / repin / decline (CEP) | Ledger records `world_pin`, `world_pin_attempt`, `world_promotion_declined`; repin requires a digest and a reason. | Repin = re-pin to a new world; not a rollback of decisions | Implemented; tests `crates/sea-forge-authority/tests/world_pin.rs`; `cep/world_pin.rs:326`, `:415`, `:504` |
| WP-22 promotion saga | Append-only step log; steps Begin/Freeze/Pin/Stamp/Complete/**Rollback**; reconciler resumes, rolls back, or marks uncertain. | **Yes** (pre-saga bytes restored) | Implemented; `promotion_saga.rs` (crash-injection seam) | `crates/sea-forge-case-runner/src/promotion.rs:1-25`, `:33-66`, `:634-641` |
| Changeset promote | Compare-and-swap ref move with digest and authorization checks; refuses stale base and checked-out ref. | No rollback step | Implemented | `crates/sea-forge-changeset/src/lib.rs:760` |
| Artifact transitions | `Synthesize / Productize / Capitalize` with legal edges; `Derive / Promote` mode. | No | Implemented | `crates/sea-forge-artifact-ip/src/lib.rs:32-43`, `:1558-1630` (prior recon) |

### 5.1 Can the executor change its own success criteria?

- **CEP path: protected.** The allow decision binds `settlement-criteria:<sha>` into `policy_refs` (`cep.rs:1073-1079`). Settlement reads that hash back (`cep.rs:1869`) and refuses if it differs from the host-configured criteria (`cep.rs:2175-2181`: "settlement criteria changed since this operation was allowed; refusing to judge it against different criteria"). Criteria values come from host config `ServerConfig.cep_authority.settlement` (`crates/sea-forge-server/src/cep_authority.rs:170-175`; `config.rs:170`), not from the requester. Test: `cep_settlement.rs:530` `settlement_is_judged_only_against_the_criteria_bound_at_allow_time`. Classification: **Implemented**, **Empirically demonstrated** (test exists).
- **Settlement declaration path: protected by echo check.** `verify_declaration_echoes_request` requires criteria_ref, criteria_sha256, criteria_record_hash to match the request (`cep.rs:3193-3218`).
- **Local path: partially protected.** Criteria are created by the planner (`derive_from_intent`) and committed as `settlement_criteria` (`crates/sea-forge-server/src/delegation.rs:316-331`, `crates/sea-forge-cli/src/pipeline.rs:210-222`). `verify_plan_criteria*` runs at plan creation only (`pipeline.rs:222`, `plan_pipeline.rs:208`). `settle()` callers pass `item.settlement_criteria` from the loaded plan (`crates/sea-forge-case-runner/src/lib.rs:340`, `crates/sea-forge-cli/src/commands/resume.rs:565`, `pipeline.rs:630`, `case_dispatch.rs:628`) without re-verifying the criteria hash. Whether the loaded plan is tamper-evident at resume time: **Unknown** (not traced).
- **`declared_at` before execution is not enforced.** The test named `post_execution_declaration_time_is_caught_by_validation` (`crates/sea-forge-planner/tests/criteria_provenance.rs:335-346`) only asserts `declared_at` is non-empty, and its own comment says the check is the pipeline's job. Name overclaims. Classification: **Declared** (in a comment), not **Implemented**.
- **Manager path:** no criteria attached (section 1.4). Executor-chosen criteria not possible, but absent criteria are possible (finding 4.1).

---

## 6. `.sea` models in the repo

| File | Lines | What it models | Consumed by code? | Classification |
|---|---|---|---|---|
| `models/seaforge-system@0.1.0.sea` | 285 | Genesis self-model: SEA-Forge identity, crates as entities, authority surfaces, case entities (PlanItem, Sentry, Milestone, DiscretionaryItem), EvidenceRecord, SettlementDeclaration, SettlementCriteriaRecord, flows Supports/Constrains/Promotes; 67 Entities, 23 Resources | Yes: `include_bytes!` with pinned SHA (`crates/sea-forge-self-model/src/lib.rs:28-29`, `:35`, `bundled()` `:90`); `load_composed` (`:207`); used by `pipeline.rs:99`, `readiness.rs`, tests | Implemented |
| `models/adlc-odi-case@0.1.0.sea` | 561 | ODI + ADLC phase graph, case substrate, desired outcome concepts; 4 Policies (`required_case_substrate_declared`, `product_outcome_boundary_declared`, `trace_evidence_settlement_are_distinct`, `adaptive_case_reactivation_declared`) | Yes: `SEED_MODEL_BYTES` (`lib.rs:31`, pinned); `SeedModelResolver` (`planner/criteria.rs:182`); templates (`planner/templates.rs:601`) | Implemented |
| `.agents/specs/adlc_odi_seaforge_case_kg_seed.sea` | 561 | Same size as above but differs at line 2 (`cmp`) | No Rust reference found (grep of `crates`, `justfile`, `scripts`) | **Duplicate / drift risk**; canonical copy unclear |
| `.sea/interaction/interaction-model.sea` | 1960 | Interaction-event model | Not referenced by code (grep found only `.tmp/` copies) | Declared; **Unknown** whether DomainForge-parsed |
| `.sea/interaction/fde-sop/fde-sop.sea` (1333), `evidence.sea` (20), `outcome.sea` (17) | — | FDE SOP world `godspeed-fde-sop`: Episode, Settlement, `no_self_settlement` | Only literal world/semantic refs in `crates/sea-forge-server/src/sfwp/interaction_events.rs:23-86` | Declared |
| `crates/sea-forge-domainforge/tests/fixtures/demo.sea` (6), `fixtures/policies/gate/source/model.sea` (4), `fixtures/cells/repair-agent/source/model.sea` (62) | — | Test fixtures | Tests | Test-only |
| `.tmp/**/*.sea` | many | Scratch copies | Not authoritative | Ignore |

DomainForge consumption: `domainforge-core` pinned `=0.22.0` linked in-process; `parse_source` at `crates/sea-forge-domainforge/src/lib.rs:14`; `WorldRef` re-export `:24`; graph at `:45`. `envelope --emit cep` path is not traced here (prior recon A4 says it exists; **Unknown** in this pass).

---

## 7. Verification-contract mapping

Fields requested by the owner, mapped to the existing representation. Classification in the last column.

| # | Contract field | Existing SEA-Forge representation (path:line) | Class |
|---|---|---|---|
| 1 | Claim / intended transformation | CEP: `transformation_ref = "tr-<op>"`, `question_ref` (`crates/sea-forge-authority/src/cep.rs:2312-2313`); local: `PlanItem.operations` + `Intent.summary` (`types.rs:6-12`); governed: `intent` + `settlement_criteria` strings (`governed_work_ingress.rs:403-466`) | Implemented (three forms, no single claim object) |
| 2 | Success conditions | CEP: `SettlementCriteria{min_supporting, min_reliability}` host config (`cep.rs:52-97`, `cep_authority.rs:170`); evidence `direction=supports`. Obligation: RealityTrace threshold id/ledger/position (`obligation.rs:55-70`). Local: `SettlementCriteria` fields (`types.rs:753-776`). Governed: literal criteria, substring (`sea-forge-settlement/src/lib.rs:221-222`) | Implemented, four lineages |
| 3 | Failure conditions | Implicit: contradiction → rejected (`cep.rs:2290-2296`); KnownNonZero → contradicted (`obligation.rs:297-308`); non-completed → rejected (`settlement/lib.rs:60-100`). No declared failure-condition field. | Implemented (implicit only) |
| 4 | Retained invariants | **None** as an explicit field. Closest: `policy_bundle_hash` (`determinism`), world pin (`cep/world_pin.rs`), generated-zone guard (`spec-pipeline/src/lib.rs:257`), `AUTHORITY_NOTICE` (THOTH). | **Absent** |
| 5 | Verification method | Obligation: `verifier_argv_digest`, `expectation_digest`, `threshold_ledger` (`obligation.rs:59-65`); `SettlementDeclaration.verifier_ref / verifier_sha256` (`types.rs:1139-1140`); local `evaluator = "<env>.<name>"` (`types.rs:767`) | Implemented, three forms |
| 6 | Required evidence and provenance | `evidence_packet` 11 checks (`cep.rs:1582-1688`); RealityTrace refs `sxr:<ledger>:<ordinal>` (`crates/sea-forge-server/src/realitytrace_source.rs`); `provenance_refs`; ledger commit ids | Implemented; test `cep_settlement.rs:425` broken chain refused, `:588` no evidence refused |
| 7 | Evidence sufficiency | `min_supporting` + `min_reliability` (`cep.rs:2268-2305`); obligation admissibility window (B, C] (`obligation.rs:250-270`); local: all-or-nothing criteria (`settlement/lib.rs:60-128`) | Implemented |
| 8 | Who holds evaluation authority | CEP: `settle` gated by policy surface `settlement` and `evidence_mutation` (`cep.rs` gate; test `cep_settlement.rs:554` policy must grant evidence and settlement). Local: deterministic `settle()` (`settlement/lib.rs:17`). No explicit "evaluator" identity field in the contract. | Implemented via policy surface; field absent |
| 9 | Who holds disposition authority | Authority decision (policy engine) `AuthorityDecision` (`types.rs:510-547`); approval by a different actor (`cep.rs:1314`, `:3830`); SoD rules (`lib.rs:2869`) | Implemented |
| 10 | Response when evidence insufficient | CEP: `unsettled`, re-evaluable (`cep_settlement.rs:235`). Obligation: `unresolved → rejected` at closure. Local: `Rejected`. Escalation only from authority verdict `Escalate` (`settlement/lib.rs:47-49`). No "request more evidence" action. | Implemented, inconsistent (finding 4.2) |
| 11 | Fixed before evaluation, protected from executor revision | CEP: sha bound at allow and checked at settle (`cep.rs:1073-1079`, `:2175-2181`). Local: criteria record committed (`delegation.rs:316-331`) but not re-verified at settle; `declared_at` not enforced (`criteria_provenance.rs:335`). Manager: no criteria. | Partial |
| 12 | Outcomes satisfied / unsatisfied / undetermined, separate from disposition | Obligation: separate `epistemic_status` and `settlement_status` (`obligation.rs:297-308`) — **Implemented**. CEP: `settled/rejected/unsettled` separate from authority decision types — **Implemented**. Local: `Escalated` mixes authority verdict into settlement status (`settlement/lib.rs:47-49`) — **Partial**. No explicit "undetermined" state in local path (missing → Rejected). | Partial |
| 13 | Multiple claims per case | CEP: per-question `settlements[]` in one packet (`cep.rs:2270-2340`). Local: one claim per plan item; batch records (`settlement/lib.rs:118-178`). | Partial |
| 14 | Mandatory vs supporting | **None**. Supporting counts only; no mandatory flag. | Absent |
| 15 | Conjunctive / alternative acceptance | Conjunctive only: all questions settled (`cep.rs:2296-2340`); all criteria hold (local, governed). Alternative (OR) acceptance: **Absent** (grep `any_of`, `one_of`, `alternative` — none). | Partial |
| 16 | Conflicting evidence | Contradiction → rejected (`cep.rs:2290-2296`); obligation both-known → inconsistent/unsettled (`obligation.rs:297-308`). Two different rules. | Implemented, inconsistent |
| 17 | Partial settlement | CEP per-question statuses with `final_status` flag (`cep.rs:1421-1429`); local batch `pass_ratio` vs `min_pass_ratio` (`settlement/lib.rs:404-435`, `:142-178`) | Partial |
| 18 | Reverification after change | CEP: criteria sha change refused (`cep.rs:2178`); world repin/transition (`cep/world_pin.rs:415`; tests `cep_transition.rs:150,191`). Local: none found. | Partial |

---

## 8. Redundancy and duplication (evidence-based)

1. **Four settlement-criteria representations:** `SettlementCriteria` struct (`types.rs:753`), CEP `SettlementCriteria{min_supporting,min_reliability}` (`cep.rs:52`), governed `Vec<String>` (`governed_work_ingress.rs:403`), obligation threshold (`obligation.rs:55-70`). Same concept, four shapes.
2. **Five settlement record kinds:** `SettlementEvent` (`types.rs:935`), CEP `settlement_packet` (`cep.rs:1838-1916`), kernel `SettlementDeclaration` (`types.rs:1121`), governed `OperationalSettlement` (`governed_settlement_return.rs:41-49`), `SettlementReceipt` projection (`cep.rs:1495`). Terminology doc already names several of these; the mapping is not written down.
3. **Three status enums with the same three values:** `SettlementStatus {Accepted,Rejected,Escalated}` (`types.rs:922`), `DeclarationStatus {Accepted,Rejected,Escalated}` (`types.rs:1046`), CEP strings `settled/rejected/unsettled`. Equivalence is not enforced by types.
4. **Two settle paths in one service:** evidence-item rule `settle_with` and obligation rule `settle_obligation`, selected by whether the allow decision asserted `claims.modality` (`cep.rs:1537`, `:1657`; `obligation.rs:334-339`). Different missing-evidence and contradiction semantics (finding 4.2).
5. **Five "promotion" mechanisms:** capability declarations (`sea-forge-capability/src/promotion.rs`), WP-22 saga (`sea-forge-case-runner/src/promotion.rs`), CEP world pin (`cep/world_pin.rs`), changeset promote (`sea-forge-changeset/src/lib.rs:760`), artifact-ip Promote (`sea-forge-artifact-ip`). Different objects, same verb.
6. **Two `judge` functions:** `thoth/src/manager.rs:22` (manager judgment) and `cep/obligation.rs:297` (evidence judgment). Same name, different domains.
7. **Duplicate AUTHORITY_NOTICE:** `thoth/src/protocol.rs:220` (pub) and `thoth/src/engine.rs:80` (private). Same string.
8. **Three "delegation" mechanisms** (section 2.3) plus the Workbench child-run in prior recon; a shared grant object does not exist (prior recon agrees).
9. **Duplicate `.sea` seed:** `models/adlc-odi-case@0.1.0.sea` vs `.agents/specs/adlc_odi_seaforge_case_kg_seed.sea` (section 6).
10. **"Disposition" overload:** `NormalizedDisposition` (authority, `cep.rs:3639-3649`), THOTH `Disposition` (`protocol.rs:206`), and "operational settlement … records its disposition" (`docs/reference/terminology.md:68-69`). Same word, three meanings.

---

## 9. Unknowns and not verified

- No tests were executed. All "Empirically demonstrated" labels mean the test exists by name and location.
- Whether the local resume path (`commands/resume.rs`) reloads the plan from a tamper-evident source (section 5.1).
- Whether `.sea/interaction/interaction-model.sea` is parsed by DomainForge in any pipeline.
- Whether `no_self_settlement` is enforced in code, or only declared in interaction-event data (section 2.4).
- Cross-repo consumers (Workbench `seaForge.settle`, Horizon `case_*`, Cognate SeaForgeAuthority) were not re-verified; prior recon A4 claims they exist.
- `graft` and `serena` MCP servers failed to connect; `graft` CLI not used.
- Glossary: `godspeed-growth/GLOSSARY-MAP.md` maps CEP/RealityTrace/Cognate vocabulary to their repos but does not define the verification-contract terms.

## 10. Summary of key findings

- THOTH is a governed, read-only, typed answer surface plus a deterministic manager judgment. It cannot authorize execution. Its `ask` writes only its own ledger stream. The manager loop acts only through authority-mediated `propose_item`.
- The strongest verification contract is the CEP path: criteria bound at allow, re-checked at settle, corroboration against RealityTrace, obligation settlement with a closed window and three-valued results.
- Largest gaps: no explicit verification-contract object, no retained invariants, no mandatory/supporting claim roles, no alternative acceptance, no experiment/candidate harness, no criteria-presence check on the local path, and manager-proposed items carry no criteria.
- Prior recon error on `SettlementReceipt` and on the WP-22 saga is corrected above.
