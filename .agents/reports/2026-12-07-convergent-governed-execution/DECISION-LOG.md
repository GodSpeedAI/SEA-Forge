# Decision log

Owner rulings in the grilling rounds. A ruling is recorded only when the owner gives it. "Yes" accepts the recommended answer as worded in the round.

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q0 | 2026-12-07 | Integration shape: one brainstorm, one grounding, one design tree, one concepts brief for Brief A and Brief B; drafting may split into two design documents sharing one core (work lifecycle, material and reference identity, authority); the first vertical slice is one combined slice satisfying Brief A §12 and Brief B §13 | **Yes** (recommended answer accepted) | Scope in `working-record.md` header is settled. |

| Q1 | 2026-12-07 | One unit of work | **Yes.** The Workbench Task and the cognitive Case merge into one object named Task. Acceptance criteria freeze by hash when the Task becomes ready; a revision is a new hash and needs a human; the `unobserved` field carries over as the stated limit of the measurement. The declared proof becomes per Task and per criterion, and the scoring command is part of the frozen criterion. | Closes defect 5 by construction. |
| Q2 | 2026-12-07 | One settlement authority | **Yes.** A consequential outcome, productive or experimental, is established only by SEA-Forge settling on RealityTrace evidence. `acceptanceReady` becomes a readiness view; `world.settle` and `task.review.decide` are the human's disposition over settled evidence. With SEA-Forge absent, outcomes show as not settled; ordinary work continues. | Retires local settlement as an outcome decider. |
| Q4 | 2026-12-07 | The acting principal's evidence | **Yes.** Evidence written by the acting principal is kept and shown as a claim; it never closes a criterion and never counts toward the done level. Only RealityTrace observation, a separate verifier identity or the human closes one. | Closes defect 1. |
| Q5 | 2026-12-07 | Measurement and containment | **Yes.** A measurement counts as evidence only when the observation runs with a per-execution containment showing; otherwise it is recorded and shown as uncontained and excluded from settlement and experiment comparison. Same rule as SLP G9, no second mechanism. | Closes defect 3 and the uncontained half of defect 5. |
| Q6 | 2026-12-07 | First slice | **Yes.** Workbench only, combined slice: one Task with one required `test` criterion compiled into the declared proof → SEA-Forge settles the run → result appears as a surface in Conversation → operator selects the evidence item and asks "why?" through the composer → governed operation runs → its observation updates the same surface → provenance opens in the existing inspector. Horizon second, showing the same settled state. | |
| Q7 | 2026-12-07 | CEP | **Yes.** CEP artifacts are an export projection of SEA-Forge settlement records, using existing profiles. CEP-core leakage and RFC-0002's branch-only state go to a separate standards note. | |
| Q8 | 2026-12-07 | One surface contract | **Yes.** Horizon's block grammar and Workbench's surface envelope merge into one contract with trusted renderers in `@godspeedai/cognate-ui-astryx`; both local grammars retire. | |
| Q9 | 2026-12-07 | One reference shape | **Yes.** One owner-qualified reference, extending Cognate's `SemanticRef` object, marked live or pinned (revision or digest). Evidence-bearing representations hold only pinned references. | |
| Q10 | 2026-12-07 | Attentional sovereignty | **Yes.** Agents propose focus, routes and representations; the operator's focus changes only by the operator's own act; `focus.ts`'s human-only functions are wired into `ui.request` and `ui.focus.publish`. | Closes defect 6. |
| Q11 | 2026-12-07 | Capability contributions | **Yes.** Representations only as data in the Q8 contract; interactions only as governed capability invocations bound to a referent kind; no executable renderers; `capability.panel` slot retired; a custom-renderer mechanism waits for demonstrated need. | |
| Q12 | 2026-12-07 | One pane host | **Yes.** One pane mechanism, two panes, per-role state kept; Flow and Freeform are arrangements of the same placement records; Viewer is renderer dispatch for a reference. Flow and Viewer first; Freeform when a journey earns it, library chosen then on licence and size. | |
| Q13 | 2026-12-07 | Product split | **Yes.** Horizon: intention, case continuity, decisions and settlement review across cases. Workbench: construction, execution, experiments, capability development. Shared pieces (Q8 to Q12) in Cognate. | |

*Round 2's "yes" was read as accepting every question in that message (Q1, Q2, Q4 to Q13), as the message restated round 1 with round 2.*

| Q3 | 2026-12-07 | Experiment | **Yes.** An experiment is a Task whose frozen contract also declares a pinned baseline, the intervention, the scoring command (inside the criterion), repeats, a decision rule from the 12-04 fixed set and a budget. Each round is a run observed by RealityTrace under containment and settled by SEA-Forge; the conclusion is a settlement over rounds. SEA-Forge binds the criterion digest at allow and refuses a mismatch at settlement. `experiment.round`'s own judging becomes evidence, not a verdict. | No new experiment object. |
| Q22 | 2026-12-07 | Migration | **Yes.** Break interfaces freely; history stays readable and is never rewritten. Agent-written pass entries replay as claims; past local settlements display as "settled locally (before convergence)". Each superseded mechanism is deleted in the change that lands its replacement, with a coverage test. | |
| Q23 | 2026-12-07 | Case | **Yes.** The SEA-Forge managed case is the only governed case. Horizon opens it through the keeper's existing `preflight` and `commit`; `horizon-cases` retires; notebook case places stay as note organisation. A Task delegated from a case carries the Case Assignment (land Cognate `feat/wp23-verified-assignment-start`). A Task with no case stays valid. | |
| Q24 | 2026-12-07 | Outcome ladder | **Yes.** One derived ladder: Proposed → Authorized → Attempted → Observed → Verified → Settled → Disposed; exits Refused, Failed, Contradicted, Inconclusive (unresolved, insufficient, uncontained, not settled). Existing vocabularies map at the projection; `DoneLevel` becomes this ladder. | |
| Q25 | 2026-12-07 | Human review | **Yes.** Accepting requires settlement of every required non-human criterion; the human may accept otherwise only by an explicit override recorded as their judgment, shown "accepted, not settled", never upgraded. | |
| Q26 | 2026-12-07 | Conversation | **Yes.** Classes communication (assertion), operation (attempt + gate decision), observation, verification, decision, derived from existing events and the SLP producer table; routine operations fold reversibly; refusals, failures, inconclusive results, approval requests and settlement conditions stay salient until resolved; chronology remains one projection. | |
| Q28 | 2026-12-07 | Formalisation | **Yes.** Out of the first two slices; later a DomainForge capability contributing surfaces and a "formalize" contextual operation that drafts a `.sea` revision adopted through governed revision. | |
| Q27 | 2026-12-07 | Custom renderers | **Deferred by Q11.** Not asked. | |
| Q29 | 2026-12-07 | Freeform library | **Deferred by Q12** until a journey earns Freeform. Not asked. | |

| Q20 | 2026-12-07 | Repeatability | **Yes.** Workbench executes rounds as runs of the experiment Task under containment; RealityTrace observes; decision rules are implemented once, in SEA-Forge settlement, by an identity distinct from the experimenter. T18 and `ablation/eval` Python runners stay as records, not extended. Gauntlet stays standalone, not on this path. Loop 1 (#166) is not re-run on its old runner; it becomes the first experiment Task on the converged path (Scenario B's real demonstration). | |
| Q21 | 2026-12-07 | Developmental progression | **Yes.** Capability claims are recorded only by `sea-forge-capability`, only from settled experiment Tasks under declared meaningful variation (held-out tasks or distinct conditions). GodSpeed-Agent interprets by citing those records; `capability-delta` and `method.accept` are inputs, not judges. Repeated success on the same tasks never counts. | |
| Q30 | 2026-12-07 | Metabolization in the canon | **Yes.** Both conditions: at least 3 settlements under variation and a settled rate ≥ 0.70 with its uncertainty reported; the glossary cites the math layer. | Canon edit in `godspeed-growth`. |
| Q31 | 2026-12-07 | SLP defaults | **Yes.** SLP draft rows 8, 12, 22, 23 and 24 stand as drafted. | Record in the SLP draft's decision table. |

## Round 5 after the Goldfish review

The owner accepted Q32–Q36 together with “yes.”

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q32 | 2026-12-07 | First-slice acceptance | **Yes.** Demonstrate both a Task settled on qualified evidence and a Task visibly unsettled because its measurement lacks a valid containment showing. Run both journeys end to end on one supported backend through Conversation and the inspector. | Defines completion for the combined Workbench slice in Q6 and the fail-closed path for Q5. |
| Q33 | 2026-12-07 | First effective criterion | **Yes.** An operator explicitly approves the first effective criterion and its pinned scoring instrument before they can be used for settlement. Agents may draft both. Record the operator's approval at the first freeze and at revisions. | Specifies first-freeze authority for Q1 and Q3. |
| Q34 | 2026-12-07 | The “why?” interaction | **Yes.** Use a governed, read-only lookup of the records behind the selected pinned evidence. Add the result alongside the original. A later model interpretation appears as an assertion. | Specifies the follow-up in Q6 and preserves Q9's pinned evidence. |
| Q35 | 2026-12-07 | Drain coverage before authoritative mode | **Yes.** Pending work that could start or resume under an earlier authority decision or governing context blocks the switch. Drain it or invalidate its existing admission. Pending work may remain queued if it obtains fresh authority in the new mode before starting. | Specifies the scope of the Q31 drain gate independent of any runtime status label. |
| Q36 | 2026-12-07 | Human criterion closure | **Yes.** A human directly closes only criteria declared for human judgment. Acceptance despite an unsettled required test requires the explicit Q25 override, and the test's settlement status stays visible. | Clarifies human closure in Q4 and the disposition in Q25. |

## Round 6 on capability improvement

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q37 | 2026-12-07 | What counts toward the 70% threshold | **Yes.** The denominator includes each eligible comparison declared before evaluation, counted once. Refused, failed, incomplete and inconclusive comparisons remain in the denominator with their recorded status. Only a qualifying SEA-Forge settlement that supports the capability claim contributes to the numerator. Retries remain part of the original comparison. Exclusions follow the frozen eligibility rules and have a recorded reason. Report the outcome breakdown and uncertainty with the rate. | Specifies the rate accounting for Q30 and the evidence consumed by Q21. |

## Round 7 on design finalization

The owner accepted Q38–Q42 together with “yes.”

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q38 | 2026-12-07 | First backend boundary | **Yes.** Target Cognate's Linux bubblewrap path for the first slice. If it cannot produce a trusted containment showing for the exact verifier execution, keep the settled journey open and show the unsettled journey. Obtain a separate decision before taking on another backend. | Bounds Q32's first-slice backend work. |
| Q39 | 2026-12-07 | Criterion settlement record | **Yes.** Persist a criterion-scoped decision in the existing SEA-Forge settlement ledger and link the relevant operation receipts and qualifying observation. Operation receipts identify what happened to the invocation. The criterion decision identifies whether the approved test for the Task revision was satisfied. | Specifies the durable outcome for Q2 and Q32. |
| Q40 | 2026-12-07 | Independent evidence of improvement | **Yes.** Declare independent units of variation in the experiment contract before evaluation. Each unit contributes at most one supporting settlement to the Q30 floor of three. Repeats and retries stay within their unit. Keep Q37's per-comparison rate and report uncertainty at the level the variation supports. | Measures the minimum floor across independent units while preserving Q37's accounting. |
| Q41 | 2026-12-07 | Shared-surface version overlap | **Yes.** Deliver compatible readers before switching either product's writer. Support adjacent live versions during rollout and preserve historical reads afterward. Preserve payload and provenance, and show an explicit unsupported state when the reader cannot interpret the version. | Defines the Q8 and Q22 release contract. |
| Q42 | 2026-12-07 | CEP export interface | **Yes.** Deliver a read-only export validated against applicable profiles with verifiable source references. Defer a new public CLI command until a named consumer needs it. The consumer's workflow determines the invocation interface. | Narrows Q7's export implementation to the projection and validation pending a consumer. |

## Round 8 on recovery and consequential reuse

The owner accepted Q43 and Q44 together with “yes” and confirmed finalization.

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q43 | 2026-12-07 | Acceptance after edits or retry | **Yes.** The operator's acceptance applies only to the exact material revision measured. Preserve the earlier revision's settlement and acceptance in history. A later revision needs its own measurement and settlement to be accepted as settled. The approved criterion and instrument can be reused if they remain unchanged. | Gives Q25 and Q39 an explicit revision boundary. |
| Q44 | 2026-12-07 | Loss of supporting evidence qualification | **Yes.** Preserve historical decisions and artifacts. At inspection, flag affected dependencies and link the loss of qualification. Require revalidation before a new consequential action relies on them. Recompute current capability standing from remaining qualified evidence. | Applies append-only history and current qualification to dependent use. |

## Round 9 on Workbench review remediation

The owner accepted Q45–Q49 together with “yes.”

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q45 | 2026-12-07 | Paired Workbench acceptance fixture | **Yes.** Use one reproducible fixture with an operator-approved test of a real property of pinned material. Drive both outcomes through normal Workbench entry points. The qualified outcome shows the criterion settlement in Conversation and the inspector. The unsettled case preserves isolation and exposes the missing containment evidence. | Defines the Q32 acceptance vectors for review finding R1. |
| Q46 | 2026-12-07 | Isolated qualification baseline | **Yes.** Use an isolated integration workspace with exact compatible SEA-Forge, Cognate, Workbench and RealityTrace revisions. Record commits, lockfiles and the reviewed bubblewrap digest. Require published-package compatibility before rollout. | Defines the baseline and release boundary for R9. |
| Q47 | 2026-12-07 | Cross-repository criterion ownership | **Yes.** Workbench owns the immutable operator-approved criterion. SEA-Forge owns the versioned admission and settlement binding. Bind the approval reference, criterion and instrument digests, attempt and measured material revision at their respective points in the run. Require agreement before settling. | Resolves the ownership boundary in R2 and preserves Q39's authoritative decision. |
| Q48 | 2026-12-07 | Revalidation at point of reliance | **Yes.** Track Q44 dependencies through recorded evidence links. Recheck current qualification before a new consequential action relies on that evidence. Preserve historical decisions and artifact provenance for inspection. | Places the R4 check at fresh consequential use. |
| Q49 | 2026-12-07 | Workspace writer cutover | **Yes.** Switch a workspace after compatible readers are deployed and pending work is drained or its prior admission invalidated. Keep one active settlement writer for that workspace. On pause or rollback, disable new admission on that path and preserve recorded outcomes for inspection. | Defines the first per-workspace rollout and recovery gate for R3. |

## Frontier

The owner decisions for the first Workbench slice are recorded. The [qualification plan](egm-review/consolidated_review_report.md#post-review-workbench-qualification-plan) specifies the paired fixture, scoped binding, revalidation and writer cutover. Implementation, compatible product pins and runtime proof remain open. Horizon source reproducibility and the experiment rule vectors remain gates for their later increments.

## Round 10 on breaking cutover, event standing and verified delegation

The owner ruled (2026-12-10) that Godspeed is a pre-production ecosystem with a single active user: backward compatibility with superseded implementations is not a requirement. Canonical architecture, semantic correctness, security invariants and cross-repository contract consistency take precedence over preserving legacy behaviour. This round supersedes Q41 **for the execution-binding fingerprint path only** (Q41 still governs shared-surface reader overlap); Q49's cutover discipline (drain or invalidate prior admission, preserve recorded outcomes) applies.

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q50 | 2026-12-10 | Execution-binding fingerprint cutover | **Yes.** Clean cutover to the canonical fingerprint representation (Cognate #124 canonical form) behind an explicit execution-contract epoch boundary. Reconcile outstanding executions before cutover. Preserve historical execution records, receipts, observations, settlement records and provenance under their original contract. Reject legacy replay explicitly — never reinterpret it as a new authorised execution. No dual fingerprint matching, legacy adapters, compatibility shims or permanent legacy paths; remove superseded code and converge downstream consumers. | A legacy-form replay must not cause duplicate external actuation; new executions use only the canonical representation. |
| Q51 | 2026-12-10 | Event standing under strict admission | **Yes.** Inventory RLM control, observation and continuation events affected by strict admission; classify each by canonical domain semantics and authority; establish legitimate producer standing at the owning boundary; route non-authoritative telemetry through observational channels; remove obsolete event types. Enforcement stays fail-closed; SLP and authoritative projection guards are not weakened. | Legitimate runtime events function under enforced runners; unauthorised events remain refused/counted. |
| Q52 | 2026-12-10 | Verified delegation | **Yes.** Preserve the work-package-23 dependency. Do not substitute unverified assignment metadata for established authority. Operations requiring verified assignment refuse until the canonical WP-23 mechanism is available. | The #214 resolver seam keeps `verified_assignment` omitted/deferred; no parallel assignment mechanism. |

Acceptance: (1) new executions use only the canonical binding representation; (2) legacy replay cannot cause duplicate actuation; (3) historical evidence stays intact and attributable to its original contract; (4) legitimate runtime events function under strict enforcement; (5) unauthorised events and unverified delegations remain refused; (6) downstream consumers converge on the canonical contract; (7) no unnecessary backward-compatibility mechanisms remain; (8) hosted CI and live integration tests verify these properties.

## Round 11 on WP-33 authenticated observation references

Adopted 2026-12-10 under the standing engineering-judgment authorization (pre-production; reversible before production; not an owner ruling). Based on the WP-33 exploration (`/tmp/opencode/cge-wp33-exploration.md`).

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| Q53 | 2026-12-10 | WP-33 signature design | **Adopted:** alg fixed `ed25519`; `sig` is standard-base64 64-byte Ed25519 over canonical bytes directly (SEA precedent), minimum payload is the canonical extension with the whole `emitter` removed (CEP profile reading, resolving the schema-text conflict). References authentication is a **separate sxr-owned sibling binding** `sxr.observation_references_binding {key_id,alg,sig}` signed over canonical `{"event":<ext-emitter>,"references":<refs>,"scope":"sxr.observation_references_binding.v1"}` with the **same key** as the event signature; binding key_id must equal event key_id. CEP §16.5 scope, schema and digests are untouched. Verifier is pure in sxr-observed against a trusted-key map; unknown/untrusted/bad signature degrades to accepted-but-unverified (never Err-reject, never qualified). CLI: `--trusted-emitters <path>` else `REALITYTRACE_TRUSTED_EMITTERS`/`SXR_TRUSTED_EMITTERS`; configured-but-malformed trust config is a hard pre-ingest error, unconfigured keeps legacy `UnsignedOnly`. Dependencies: `ed25519-dalek` (verify-only) + direct `base64`. Workbench host key custody (0600 host-only file, never renderer/verifier env) is the #215 producer lane's concern. | A #215 measurement signed by the Workbench host under a trusted key mints a qualified observation SEA accepts; tampered refs or untrusted keys stay unqualified with limitations recorded. The vendored schema annotation is aligned to the whole-emitter reading in the same change (sxr + SEA schema descriptions and digests updated to the profile reading). |

## Round 12 on record-only delegate admission for #226 (Route A)

Owner ruling 2026-12-11; **this Round 12 entry is the canonical record** (implemented for SEA-Forge#226 in PR #241; the pre-ruling exploration map is retained by the owner outside the repository and is not referenced by path). Route A chosen over expert.converse-carry: **SEA record-only delegate admission + StartAssignedRun**. L1 (this change) lands the SEA half: the protected write verb `assignment_delegate_admit` separates admit from execute, so a desk-added step (`case_advance`) gains a verified Case Assignment binding for Workbench WP-23 admission to check.

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| R1 | 2026-12-11 | Delegate admission owner | **Yes.** SEA gains record-only delegate admission: validates the assignment approval, checks the episode freeze, writes link + admitted run record + binding (same digest composition as `delegate`), records `link.delegate` = caller-supplied WB agent principal (`^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`), executes nothing. Re-admission with identical approval reuses the binding; mismatch refuses. Delegator = admission caller (canonical actor). | L1 implements `assignment_delegate_admit` sharing the episode gate's bind path; no program-execution decision is consumed (nothing executes) and the admitted run record (`verb: assignment_delegate_admit`) joins the executor set like a delegate run. |
| R2 | 2026-12-11 | Start shape | **Yes.** Horizon → WB `StartAssignedRun{assignmentRef}` (0.20.0 API). No expert.converse-carry for evaluated starts; exploratory path unchanged. | L3 (Horizon) consumes L1's binding via `assignment_binding_get`. |
| R3 | 2026-12-11 | Delegate identity form | **Yes.** Fixed at SEA admission (principal form above); Cognate verbatim compare then matches the WB agent-session actorId. No Cognate change expected. | `agent:<endpoint>` delegates remain `delegate`-only; admitted links name the provisionable principal. |
| R4 | 2026-12-11 | Agent-session issuance | **Yes.** WB operator mints the agent-kind session; Horizon config carries the delegate credential; Horizon self-issue refused. | L2/L3 concern; L1 records the principal only. |
| R5 | 2026-12-11 | AC5 target identity | **Yes.** Case resolved from `binding.case_id`; mismatch vs target refuses. WB tenant `local`. | L3 verify gate. |
| R6 | 2026-12-11 | AssignmentApproval source | **Yes.** Composed at keeper commit from case/template, operator-visible in preflight/preview. | Horizon composes the approval L1 validates; the Go `delegate` producer is unchanged (document-only note in status rev 510; Horizon is the first admission caller). |
| R7 | 2026-12-11 | Evidence scheme | **Yes.** Assignment pinned ref mirrors Cognate synthesis (owner `sea-forge`, kind `case_assignment`, revision=`binding_digest`); Horizon reader resolves via the binding read, never `run_get`. | L3 evidence keys. |
| R8 | 2026-12-11 | Gate ordering & expiry | **Yes.** Admission at handoff commit before the WB start; Horizon verify requires `link.expires_at > now + 300s`; WB re-verifies regardless. | L1 writes the 8h-TTL link exactly like `delegate`. |

Sequence: L1 SEA admission (this change) -> L2 WB delegate-first establishment -> L3 Horizon (pin 0.20.0, admission call, verify gate, StartAssignedRun, evidence keys). L2 scope to be confirmed against WB #70 seams at its lane brief.

## Round 13 on end-to-end trace correlation for #142

Coordinator rulings 2026-12-12 (standing engineering-judgment authorization; the `142-R*` ids here are the #142 trace-contract rulings, distinct from Round 12's Route-A R1–R8 above); exploration record retained by the owner outside the repository. S6 (SEA-Forge half) implemented in `ticket/142-sea-spans`: span propagation enabled in `sea-forge-server` (`main.rs`, AC2 verbatim), optional `trace_id` parsed from the `godspeed.authority_request` extension, stored in decision parameters beside `world_ref`/`scope`, echoed in the decision envelope extension; dispatch logs carry `(trace_id, case_id, assignment_id, world_ref)` when the request carries them.

| Id | Date | Question | Ruling | Effect |
| --- | --- | --- | --- | --- |
| 142-R1 | 2026-12-12 | Trace carrier | **Yes.** W3C `traceparent` Connect header, extracted in serveRuntime → HandlerContext → optional `traceparent` on startRun/invoke (additive minor); frozen into `run.started` beside caseContext. | Cognate S2; Horizon/WB consume after the minor. |
| 142-R2 | 2026-12-12 | Mint point and field format | **Yes.** Horizon mints at desk-draft creation, persists in the draft row, reuses on retry (like admitId). sxr/SEA fields carry the trace-id part only (32 hex). SEA normalizes case and ignores malformed values as absent — never a request failure. | SEA S6 parse/store/echo; S3 sends optional `trace_id` in the authority-request extension. |
| 142-R3 | 2026-12-12 | SEA hardcoded evaluation `case_id: "cognate"` | **Yes, scoped.** When an admission binding is present and validates, the case derives from the verified binding (verified-assignment case first, then `case_or_plan_item`); absent a usable binding case the legacy `"cognate"` record is byte-identical. Other `"cognate"` evaluation sites (gate/approval-resolution) unchanged. | S6 derivation in `cep.rs` `evaluate()` only. |
| 142-R4 | 2026-12-12 | sxr schema placement | **Yes.** v1 optional `trace_id` in correlation only (`^[0-9a-f]{32}$`); no v2. | sxr S4; historical hash-chain rows untouched. |
| 142-R5 | 2026-12-12 | WB criterion synthetic case/episode | **Yes.** Real frozen caseContext when present; synthetic labelled fallback only for standalone runs without one. | WB S5. |
| 142-R6 | 2026-12-12 | sxr references set | **Check-first.** sxr lane inspects the complete-references qualification set; default correlation-only for assignment/trace unless evidence requires references. | sxr S4/S5 seam. |
| 142-R7 | 2026-12-12 | Horizon desk-row completeness | **Yes.** Desk row records WB `runId` + `trace_id`. | Horizon S1. |
| 142-R8 | 2026-12-12 | correlationId grammars | **Unchanged.** `session:`/`expert:`/random-uuid grammars stay; `trace_id` is a separate field everywhere. | No resolver-key changes; SEA `run_id := correlation_id` untouched. |

Sequence: sxr (S4) + Cognate (S2+S3) + SEA (S6, this change) in parallel -> Horizon (S1) + WB (S5+S7, S5 sequential vs the #117 outbox window) -> live leg after the owner's sudo gateway install (NOT_RUN until then; fake-seam and in-process proof only).
