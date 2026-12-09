# Convergent governed execution and scientific instrumentation

- **Author:** Sam Prime
- **Status:** Proposed
- **Date:** 2026-12-07

[Concepts brief](concepts_brief.md) · [Owner decisions](DECISION-LOG.md) · [Goldfish review](goldfish-review.md)

## Overview

An operator needs to know what an agent accomplished, which effects were authorised, and what evidence supports the outcome. Workbench should let the operator declare the intended result, run the work, and inspect the evidence in Conversation. Horizon should let the operator resume the managed case and make decisions from the same settlement record.

A Task carries the work and its approved acceptance criteria. For a consequential outcome, SEA-Forge governs execution and settles against qualified evidence from RealityTrace. An experiment uses the same Task lifecycle with a declared comparison, repeated runs and a decision rule. The operator's decision to accept or request rework remains visible alongside the settlement it refers to.

The first slice follows one required test criterion all the way through Workbench. On one supported backend, it shows both a settled outcome with qualified evidence and an unsettled outcome with a visible reason when the measurement lacks a valid containment showing. The operator can ask “why?” about the pinned evidence in Conversation and open its provenance in the existing inspector. Horizon follows in the second slice. [Owner decisions Q0–Q6 and Q32–Q36](DECISION-LOG.md)

## The Problem

**A passed check has several meanings today.** Task acceptance, cognitive checks and SEA-Forge operation settlement have separate paths. Workbench currently declares one proof command per workspace and reuses its run-level result when settling consequential operations. Those records alone cannot establish which frozen Task criterion a particular measurement satisfied. An agent-written pass can also appear as criterion closure in the Task ledger. A user deciding whether to accept the work has to reconcile records that carry different authority. [Working record](working-record.md) · [Workbench proof recon](recon/R10-frontier-facts.md)

**Independence and containment are part of the result.** A hash preserves an approved input, while the identity that approves it gives the criterion standing. A trace confirms what its producer recorded. To qualify as evidence for settlement, the result needs a trusted producer, an identified execution and evidence of effective containment for that measurement. Without those links, a favourable-looking output can remain an assertion or an unqualified observation. The operator needs to see the gap and its consequence. [Goldfish review](goldfish-review.md) · [SEA-Forge settlement criteria provenance](../../specs/spec-full.md#71a-jobrequirement-origin-and-settlement-criteria-provenance)

**Presenting the same evidence twice can produce two apparent truths.** Workbench and Horizon have different surface formats, local status vocabularies and ways to identify material. An operator should be able to select a finding, return to the exact evidence later and carry it between surfaces without silently selecting a newer version. An agent can propose what to look at. Only an operator action can move the operator's focus. [Horizon surfaces and attention](recon/R11-horizon-surfaces-attention.md) · [Workbench surfaces](recon/R12-workbench-surfaces-capabilities.md) · [Shared UI recon](recon/R13-shared-ui-substrate.md)

**Repeatability is a different burden from completing one Task.** The previous studies can run repeated checks, but the product has yet to connect approved comparisons, qualified rounds, aggregate settlement and capability promotion. An incomplete run, an available score and an established improvement have different consequences. The user needs to inspect which comparison opportunities counted and why. [Decision log Q3, Q20–Q21 and Q30](DECISION-LOG.md) · [Q37](DECISION-LOG.md#round-6-on-capability-improvement)

## Goals

1. **One Task and one settlement path.** Workbench absorbs the cognitive Case as a unit of work into Task. The operator approves the first effective criterion and pinned scoring instrument, and approves later revisions. An admitted run retains the approved criterion and context it ran under. SEA-Forge establishes a consequential outcome on RealityTrace evidence with verified producer standing and containment for the exact measurement. A Task may exist independently or be delegated through a verified Case Assignment from a SEA-Forge managed case.
2. **One Workbench journey that proves both outcomes.** On one supported backend, complete a Task with one required `test` criterion and an accepted SEA-Forge settlement. Exercise the same journey with a measurement lacking a valid containment showing and show an explicit unsettled outcome. Both outcomes are visible in Conversation and the inspector. Selecting the pinned evidence and asking “why?” invokes a governed, read-only lookup. Its result appears alongside the original, which remains retrievable after refresh and replay.
3. **One view of what the records establish.** Derive the outcome ladder and Conversation classes from attributed records. Keep refusal, execution failure, qualified contradiction and inconclusive evidence distinguishable. Preserve routine chronology and keep required interventions visible. A human directly closes criteria declared for human judgment. Acceptance with a required test still unsettled is an explicit override, shown as “accepted, not settled.” Ordinary work may continue within its existing authority when settlement is unavailable.
4. **The same evidence in Workbench and Horizon.** Use one owner-qualified reference shape with pinned evidence references, and one shared declarative surface contract with trusted renderers in Cognate. The second slice opens governed cases through SEA-Forge and shows the same settlement in Horizon. The products keep their distinct work and case responsibilities.
5. **Repeat, compare and promote on the same evidence path.** Freeze the baseline, intervention, measurement, repeats, budget and decision rule for an experiment Task. Preserve each round and its qualification. Workbench runs the rounds, RealityTrace observes them and SEA-Forge settles the comparison. Only `sea-forge-capability` records improvement from qualifying settled experiments under declared variation. Report the 0.70 rate, outcome counts and uncertainty using Q37's denominator rules, alongside the requirement for at least three settlements under variation.
6. **Preserve history through replacement.** Keep original events readable. Replay agent-written passes as assertions and show legacy local settlements as “settled locally (before convergence).” Replace each superseded live mechanism with coverage for its replacement, including upgrade, replay and safe continuation. At a mode boundary, drain work with prior authority or invalidate its admission before switching.
7. **Produce inspectable conformance evidence.** Demonstrate that unauthorised consequences and unqualified measurement cannot establish an outcome on the covered path, and that authorised work remains available. Export qualifying records through existing CEP profiles with resolvable provenance.

[Brief inputs](brief-inputs.md) · [Owner decisions](DECISION-LOG.md)

## Non-Goals

- A new product, orchestration platform, experiment service, proof ledger or governing authority. Existing components own the work, measurement, settlement and presentation.
- Horizon implementation, repeatable experiment execution or capability promotion in the first Workbench slice.
- A product merge, broad UI redesign, executable capability-supplied renderers or Freeform library selection. DomainForge formalisation follows the first two slices.
- A rewrite of historical events, a rerun of Loop 1 on its old runner, extension of the old study scripts or integration of Gauntlet into the Task path.
- Changes to CEP core. Existing profiles carry the settlement projection. Standards issues belong in the separate standards note.

## Open Questions

The owner resolved the design decisions through Q44. Four implementation checks remain before claiming the affected paths work.

- Qualify the nominated Linux bubblewrap path for the exact verifier execution. If it cannot qualify, report the unsettled journey and keep the settled journey open for a separate backend decision.
- Exercise the approved criterion, pinned instrument, measured material revision and admitted attempt links through the initial run and recovery.
- Demonstrate that the approved comparisons use declared independent variation, with uncertainty reported at the level the sample supports.
- Verify readers and rolling upgrades on the selected Workbench and Horizon release versions. Preserve the historical payloads and show an explicit unsupported state outside the reader's live version support.

## Critical User Journeys (CUJs)

### CUJ 1 — Settle ordinary work in Workbench

**Given** an operator-approved Task with one required test, a pinned scoring instrument and a qualified backend, **when** an authorised run meets the criterion and the operator asks “why?” about the settled result, **then** Conversation shows SEA-Forge's settlement and appends the governed lookup result. The inspector resolves the original pinned evidence, approval, identified run and verification for that criterion.

### CUJ 2 — Investigate an unsettled result

**Given** the same Workbench path with a measurement lacking a valid containment showing, **when** the operator selects the result and asks “why?”, **then** the inspector shows the missing qualification and Conversation keeps the outcome unsettled. The governed lookup adds a separately attributed result beside the original pinned observation. An operator who accepts the work can record an override while the test remains unsettled.

### CUJ 3 — Preserve authority and operator attention

**Given** an agent working on an admitted Task, **when** the runtime receives an unapproved change to the effective criterion, a claimed pass from the acting agent, or an agent focus proposal, **then** the approved criterion and operator focus stay in force. Conversation makes the assertion or refusal visible with its source and preserves any required intervention.

### CUJ 4 — Resume the case in Horizon

**Given** a SEA-Forge managed case with a verified Task assignment and a recorded settlement, **when** an operator returns to the case in Horizon, **then** they can inspect the same qualifying evidence and human disposition through the shared surface. Its references resolve to the same recorded revisions as they did in Workbench.

### CUJ 5 — Compare repeated work

**Given** an approved experiment Task with a pinned baseline, declared comparison and budget, **when** Workbench executes the comparison, **then** the operator can inspect each qualified or incomplete round and the SEA-Forge determination against the frozen rule. A missing qualification remains visible in the comparison history.

### CUJ 6 — Review a capability improvement claim

**Given** a declared set of eligible comparisons under meaningful variation, **when** the qualifying settlements satisfy the minimum count and Q37's rate accounting meets the threshold, **then** the operator can trace the capability record to the contributing settlements and see the outcome breakdown and uncertainty. Refused, failed, incomplete and inconclusive comparisons remain visible and count once per eligible comparison.

## Technical Plan (Architecture)

### Ownership and reuse

Use the existing Workbench Task lifecycle for authoring and reviewing work. SEA-Forge retains operation authority and consequential settlement. RealityTrace supplies observations with verifiable provenance. Cognate carries trusted run identity and supplies the shared interaction contract. Horizon reads the governed case, the Task link and the same settlement and evidence. A Task with no Case Assignment can run on its own through Workbench.

| Responsibility | Current seam | Design action |
| --- | --- | --- |
| Intent, criteria and a run's Task | Workbench Task Contract and cognitive Case, Cognate session and run identity | Retain Task as the unit of work. Absorb the cognitive Case's frozen criterion and comparison capabilities. Attach an approved Task revision before execution. A managed case link is optional, and delegated work carries the verified assignment. |
| Operation authority | SEA-Forge admission and invocation correlation, Cognate authenticated invocation and SLP admission | Reuse the existing authority path and issuer. Bind the approved Task criterion where the operation receives authority. Resolve the admitted identity from the governed invocation. |
| Proof and observation | Workbench workspace proof declaration, contained verifier launcher and RealityTrace integration | Key the declared proof by Task and criterion revision. Have a qualified observer measure the identified execution. Record containment and source provenance at that boundary. |
| Verification and settlement | SEA-Forge criterion binding, observation correlation and run/settlement views | Associate exact observations with the declared criterion, produce one authoritative determination at the appropriate scope, and retain the operation-level facts separately. |
| Human review | Workbench readiness and review, cognitive `world.settle`, Horizon decision views | Make readiness a view. Route accept, rework and override to human disposition. Retire local verdict paths with replay coverage. |
| Surface and attention | Horizon panels, Workbench surface model and inspector, Cognate UI package | Adopt one versioned surface contract with trusted renderers and one reference shape. Keep placement and focus separate from material and evidence. Add governed inspection to existing Conversation and inspector surfaces. |
| Managed case | SEA-Forge keeper and Cognate verified Case Assignment branch, Horizon's local desk route | Wire keeper create in Horizon's slice. Preserve local history during retirement and use keeper identity for every new governed case. |
| Repeatability and improvement | Workbench cognitive rounds, SEA-Forge settlement, RealityTrace comparison inputs and SEA-Forge capability records | Run repeated Task attempts in Workbench. Compute the declared comparison through SEA-Forge settlement. Treat local judgements as inputs. Record promotion only through `sea-forge-capability`. |
| External evidence | CEP exporters and profiles | Project SEA-Forge settlement into the applicable profiles. Keep CEP model changes in the separate standards contribution. |

[Working record](working-record.md) · [Codebase Goldfish findings](goldfish-review.md#codebase-details) · [Owner decisions](DECISION-LOG.md)

```mermaid
flowchart LR
    O[Operator] --> T[Approved Workbench Task and criterion revision]
    T --> A[SEA-Forge admission and authorised invocation]
    A --> X[Identified execution]
    X --> R[RealityTrace observation]
    C[Execution-bound containment showing] --> R
    R --> V[Criterion verification and SEA-Forge settlement]
    A --> V
    V --> W[Workbench Conversation and inspector]
    V --> H[Horizon managed-case view]
    W --> I[Governed inspection of a pinned reference]
    I --> W
    O --> D[Human disposition]
    V --> D
```

### Contract, admission and settlement

**Author and freeze.** Keep editable intent and proposed criteria in the Task. The operator adopts the first effective criterion, pins its scoring instrument and approves every later revision. Record the approving principal, approval, Task identity, contract revision, stable criterion identity, canonical criterion digest and source of the requirement. Include kind, expected property, units or result shape, required status, measurement inputs, effective invocation and `unobserved` limits in the approved declaration. The scoring instrument includes its executable identity and the independently controlled inputs that give the test its meaning. Declare which product material is under test separately from the test instrument and its configuration. Use the existing Task store and SEA-Forge criteria and origin references. A change to the instrument or criterion invalidates the old approval for future runs while keeping the old run readable.

**Bind before effects.** Resolve the authenticated principal and trusted Task binding at start. Where a managed case delegated the work, verify the Case Assignment and resolve the case, allowed Task scope and agent identity from the assignment admission. Resolve the criterion from the approved Task revision and bind its digest to the governing context and allow decision using the existing SEA-Forge criteria-binding seam. Reject missing or mismatched required bindings before intended governed effects. A start request, surface or researcher cannot pick a different Task or criterion after admission. In-run rebind and Task moves obey SLP row 8. A retry creates a fresh attempt and authority record in the same approved revision, or requires a new approval if the revision changed.

**Keep three scopes explicit.** The operation receives an allow or refusal and leaves its own attempt and effect records. A measurement evaluates one criterion for one approved execution, or an explicitly identified set as later criteria support it. SEA-Forge settles the declared outcome using the relevant measurements and operation records. A single successful command or settled operation cannot close unrelated criteria or Tasks. The first slice has one required test and a bounded governed invocation, so it can explain the full link without introducing a general multi-criterion scheduler. Operations without eligible evidence remain inspectable. An execution with no applicable admitted effect cannot create a settled effect by inference.

**Qualify the observation.** Bind each observation to the admitted operation, run or attempt, approved criterion revision, instrument identity and measured material revision. Establish producer standing through the existing authenticated boundary and SLP permitted-producer rules. Use the existing SEA-Forge correlation and RealityTrace ledger references to verify the exact source row and preserve its digest. The hash chain provides membership and integrity checks. Establish emitter standing separately from the claimed producer field. Persist an execution-bound containment showing produced at the trusted runtime/backend boundary and link the showing to the measured process for that attempt. Preserve missing, mismatched or degraded readings for diagnosis and exclude them from criterion verification and experiment comparisons.

**Select the first backend by proof.** Use Cognate’s Linux bubblewrap provider as the sole backend target for the first slice. Workbench’s execution tools select a provider through `executionWorldId`. The verifier currently has a separate read-only launcher. Route the verifier through the qualified provider boundary with the pinned instrument and preserve its read-only workspace and restricted verifier environment. Record the showing for the verifier execution itself. If the claim also depends on an agent operation’s effective isolation, its showing must separately identify that operation’s execution. Read kernel-backed facts for the exact execution under SLP G9. Establish isolation of the integrity-critical store, configuration, projection and authority surfaces, limit effects to the workspace, isolate authority access over network and sockets, and show that execution ends with the run. Keep launch configuration, provider name and any process-tree containment report as separate inputs. Q5 requires proof of effective containment for the observed execution. Qualify a candidate only when its trusted runtime can bind policy/configuration identity and observed containment to that exact execution. Carry the containment scope and unobserved limits with the criterion. If bubblewrap cannot qualify under SLP G9, keep the settled journey open and show the unsettled journey in the existing UI. Obtain an explicit decision before taking on a second backend.

**Verify and settle.** Compare the qualified observation's property and units to the immutable criterion. Require agreement among admission binding, attempt, material under measurement, observation, producer and containment showing. Record a qualified contradiction when the check completes and disagrees. A check that cannot complete yields its own failure or inconclusive reason. Persist a criterion-scoped decision in the existing SEA-Forge settlement ledger. Link the applicable operation receipts and qualifying observations so Workbench and Horizon can inspect the same record. SEA-Forge owns the established outcome, and its accepted settlement for the required criterion is the positive evidence for the Workbench Task summary. Existing refusal, rejection and escalation records stay available with their reasons.

**Preserve the crate boundary.** The current Workbench connector sends `AuthorityRequest`, `AuthorityEvidence` and `AuthoritySettle` to the SEA-Forge CEP authority route for each consequential invocation. Keep that operation path and its provenance. Reuse the correlation pattern from the separate T05 governed-invocation boundary in the current Workbench authority route. Coordinate the Task and experiment verdicts through the SEA-Forge server, which already depends on both authority and settlement. Pass it the admitted criterion and exact evidence chain, and let the existing settlement crate own criterion and comparison evaluation. This keeps one comparison judge and the current dependency direction from settlement to authority. An accepted operation receipt remains an input to the Task result with its own scope.

**Review and continue.** Derive `acceptanceReady` from required criteria and applicable settlements. The human directly closes a criterion designated for human judgment. With any required non-human criterion unsettled, the only acceptance path is the Q25 override with the reason and unsettled criteria recorded. Bind the human's acceptance to the exact measured material revision. A later material revision needs its own measurement and settlement before it can be accepted as settled, even if the Task revision is unchanged. Reuse the approved criterion and instrument if they remain unchanged. The human can still accept the later revision through the explicit Q25 override. Preserve prior settled and override facts in history. If the settler is unavailable, permissions for ordinary work still come from the existing applicable authority. Work that requires the unavailable authority stays blocked.

[Task and proof recon](recon/R10-frontier-facts.md) · [SEA-Forge implementation recon](recon/R4-sea-forge.md) · [SEA-Forge criteria provenance](../../specs/spec-full.md#71a-jobrequirement-origin-and-settlement-criteria-provenance) · [RealityTrace recon](recon/R5-realitytrace.md) · [SLP design](../2026-12-06-semantic-least-privilege/design_draft.md)

### Logical links and interface changes

These describe information contracts. Use existing identifiers and payload definitions where the owning interface can express each link. A schema version change belongs with its owner and its replay test.

| Contract | Required links | Producer and consumer |
| --- | --- | --- |
| Approved Task criterion | Task, contract revision, criterion ID and canonical digest, requirement source, operator approval, instrument digest, limits | Workbench records the adopted Task revision. Cognate resolves the admitted Task context. SEA-Forge binds and checks the approved criterion. |
| Authorised invocation | Principal, governing context, admitted Task and optional verified assignment, criterion digest, invocation and attempt IDs, case or plan item where applicable | The existing governed boundary admits the invocation. Runtimes and observers consume the admission binding. |
| Observation and showing | Exact invocation and measured execution, material revision, observed property, verifier/instrument, authenticated producer and containment evidence with scope | A trusted runtime supplies the showing. RealityTrace stores or references the observation. SEA-Forge qualifies it and retains the source. |
| Criterion determination and settlement | Task, criterion revision and measured material revision, operation receipts, qualifying observation references, verdict and reason, exclusions when relevant, settlement identifier and effective producer | SEA-Forge writes the criterion-scoped decision in the existing settlement ledger. Workbench and Horizon consume it as a projection. |
| Disposition | Operator, Task revision, exact material revision, referenced settlement or unsettled criteria, decision and override reason where required | An authenticated human records accept or rework through the applicable review capability. |
| Evidence inspection | Authenticated caller, pinned evidence reference, eligible operation, attempt and read result with source links | Workbench submits through the governed capability path. The result adds an attributed item to the same surface identity. |
| Experiment declaration and result | Task revision, baseline, intervention, accepted fixed rule and parameters, repeats, budget, comparison and attempt identities, settled results and exclusions | Workbench controls scheduling. RealityTrace observes each execution. SEA-Forge evaluates the comparison and emits the authoritative settlement. |

The logical reference key is the owner namespace, material kind, stable material ID and anchor, plus a selector. A live selector resolves at the time of an authorised read. A pinned selector carries an immutable revision or digest and resolves that value exactly. A semantic surface revision carries its schema version, stable surface identity, owner, bounded validated blocks, references and declared operation bindings. Placement and attention state stay outside the immutable surface revision. The trusted producer and status for a block come from the linked record and can be verified after reload.

A “why?” submission records an existing governed invocation with the caller, pinned referent and operation arguments. Append its linked provenance result through the runtime's existing observation/result path. Key the result by the admitted invocation and evidence revision to make replay and retry idempotent. A fresh inspection can create a new result while preserving all prior results. The response includes only permitted source summaries and IDs. Conversation reads the linked result from existing events.

The draft extends existing Task, admission, proof and evidence interfaces. It replaces workspace-wide selection where a Task criterion is required. Read legacy workspace proofs as history and require the approved Task criterion for current work. The first Workbench UI uses existing capability invocation and provenance-reading entry points.

### Outcome and Conversation projections

Derive each rung within an identified scope. Retain execution lifecycle, criterion standing, SEA-Forge settlement and human disposition independently in the projection inputs. A Task summary takes the applicable facts for the Task revision and its required criteria, and opens the per-attempt and per-criterion explanation on demand. A run-level outcome and an operation's refusal can both remain visible.

| Rung or exit | Evidence required and display behaviour |
| --- | --- |
| Proposed | Task intent or a requested operation exists. Display what was proposed and by whom. An actor's assertion alone stays communication. |
| Authorised | An applicable allow names the operation and governing context. An approval request remains visible until resolved. |
| Attempted | A linked execution start record establishes the attempt. |
| Observed | A record linked to the execution tells what was observed and who supplied it. Show uncontained or unqualified observations with their reason. |
| Verified | A producer with standing evaluated the approved criterion on qualified evidence. Preserve the evaluation result and scope. |
| Settled | The applicable SEA-Forge settlement establishes the displayed result. Display the settlement basis. |
| Disposed | A human disposition record names the Task revision and evidence considered. An override shows “accepted, not settled” beside the actual evidence stage or exit. |
| Refused | Authority withheld the operation. Show the reason and which continued action, if any, remains available. |
| Failed | The admitted operation or measurement failed to complete as intended. Keep the failure distinguishable from a qualified contradiction. |
| Contradicted | Qualified evidence disagrees with the approved expectation. The underlying verification and settlement disposition remain accessible. |
| Inconclusive | Show the recorded reason an attempted outcome remains unresolved, such as insufficient evidence, uncontained measurement, unresolved conflict or unavailable settlement. A Task awaiting its first action stays at its last established rung. |

Project in three steps. Verify the source and scope for each fact, join only records whose bindings agree, then render the highest established stage and any applicable exit. A qualified contradiction can be the recorded exit alongside a completed verification. An operation's refusal stays attached to that operation. An unqualified observation may appear in Conversation with its reason and cannot close a required criterion. For the Task summary, count closure only for required criteria of the currently approved revision. Preserve mixed and incomplete criteria in the review view. Attach disposition independently after computing evidence progress. A historical local pass has no edge into this join.

Fold the existing records into communication, operation, observation, verification or decision by producer authority and record meaning. Preserve chronology and fold routine operations reversibly. Keep refusal, failure, inconclusive evidence, approval requests and outstanding settlement conditions in view until resolved. Wire Cognate’s existing projection standing resolver at the running host so claim and legacy rows cannot advance the authoritative view. Use the same producer rule at emit and rebuild. A late or duplicate record cannot fabricate a decision or erase provenance. Reclassification can change the current view while preserving the older record and explaining the change. Replace the `DoneLevel` authority surface with this read projection and map historical Workbench, SEA-Forge and RealityTrace states explicitly.

### Shared surfaces, references and operator attention

**References and identity.** Extend Cognate's owner-qualified `SemanticRef` to distinguish live references from pinned revisions or digests. A material selection has an owner and an anchor within the material. A representation describes what to render, while placement identifies where to render it. For every evidence-bearing representation, pin the material and evidence references. Copying or moving a placement preserves its identity and provenance. A deleted, stale or unauthorised referent produces an explicit unavailable result. Resolve operations against the selected pinned reference and applicable authority at invocation.

**Trusted rendering.** Put the common versioned data contract and trusted renderer dispatch in `@godspeedai/cognate-ui-astryx`. Capabilities contribute validated representation data and declared contextual operations bound to referent kinds. The consuming runtime checks eligibility and authority on invocation. Source labels and badges come from the governed record projection, and capability content cannot set those values. Treat unknown or unsupported versions as visible unavailable material with a safe historical-read path. Retain readers for preserved history and retire each old producer with its replacement. Workbench adopts first, Horizon follows with a compatible package upgrade, and each product keeps its own workflow.

**Operator attention.** Preserve explicit operator actions as the only mechanism that changes operator focus. An agent or browser-mediated principal can submit a proposal through the existing focus path. Preserve the authenticated origin through the Workbench transport and focus guards. A UI warning from a governed event can stay salient without moving focus. Approval, overrides and actions related to attention must use the same identity boundary.

**The first “why?” interaction.** Render the settled or unsettled criterion surface in Conversation. The operator selects the addressable evidence item, the composer resolves the pinned reference, and the guarded runtime invokes a read-only provenance operation using the existing query and evidence readers. The result links the criterion, observation, containment basis and the recorded settlement or unsettled reason. Append it as an attributed result. Keep the original evidence reference and revision available, including after reload. A model narration appears as communication if added later. A denied lookup shows the authority decision and reason. Use the existing inspector for detail.

**Navigation and composition.** Preserve Horizon's desk case navigation and Workbench's workspace navigation so operators can resume work through their current entry points. In the first slice the composer attaches the selected evidence reference and displays the operation's authority feedback and pending result. Subsequent journeys can use the compact, expanded or pinned composer to expose execution environment, resource limits and recovery affordances as needed. Flow and Viewer keep source, region or passage selection linked to the same owner-qualified material across representations. Opening a view or approving a capability action remains distinct from moving focus.

**Pane direction.** Flow and Freeform are arrangements of existing placement records. Viewer dispatches a trusted renderer for a reference. The shared host should support two panes with per-role state. Flow and Viewer come first where user journeys need them. Freeform needs a proved journey before picking a library. DomainForge formalisation later drafts a `.sea` revision for governed human adoption.

[Horizon surfaces](recon/R11-horizon-surfaces-attention.md) · [Workbench surfaces](recon/R12-workbench-surfaces-capabilities.md) · [Shared UI substrate](recon/R13-shared-ui-substrate.md)

### Horizon, transition and recovery

- **Managed case path.** Horizon opens a SEA-Forge managed case through keeper preflight and commit. Use the returned managed case identity and the verified Case Assignment for delegated Tasks. Present the same SEA-Forge settlement and pinned observation that Workbench can read. Preserve historical local case records as readable history when replacing `horizon-cases`. A notebook case place remains note organisation. A new governed case requires keeper authority.
- **Drain and admission.** Hold the SLP drain gate for an authoritative mode change or projection rebuild as applicable. Enumerate active/waiting Cognate runs and every relevant Workbench queue or pending path. Drain or invalidate admission for any work that could cross the boundary with earlier authority or governing context. Queue entries can remain when dispatch must obtain fresh authority in the new mode. Keep read-only preflight side-effect free and show the actual blockers. Reject a workspace containing the store and preserve authenticated human steering with a runtime-derived origin as agreed in Q31.
- **Replay and cutoff.** Keep original ledgers and historical readers. Project actor-written pass rows as assertions and historical local settlements with the legacy label. Define the old/new cutoff from a version or writer boundary, with restart and duplicate-delivery tests. The supported rollback must keep newer evidence readable and preserve exactly one settlement writer for its scope. Allow active legacy writers to retire only with their replacement and regression coverage.
- **Failure and retry.** On reconnect, restore prior decisions by stable ID and resolve qualification for the current material revision. Keep refused or failed attempts and reasons for incomplete comparisons. Obtain fresh admission before retrying an operation whose authority or evidence binding has changed. Recover completed operations by their existing records to avoid duplicate execution or settlement.
- **Late loss of qualification.** Preserve prior decisions, artifacts and reliance history. Link the effective disqualification and reason to the affected evidence and display that link when inspecting affected dependencies. Keep historical decisions readable and revalidate current qualification before any new consequential action relies on them. Recompute current capability standing from the remaining qualified evidence through the existing capability contraction and rebuild path. [SEA-Forge full specification](../../specs/spec-full.md) · [Q44](DECISION-LOG.md#round-8-on-recovery-and-consequential-reuse)

[Horizon keeper and assignment recon](recon/R10-frontier-facts.md) · [Branch and worktree recon](recon/R9-unmerged-convergence-work.md) · [Migration and run-scope review](goldfish-review.md)

### Repeated measurement and capability progression

Reuse the Task contract as the experiment contract. Carry forward the six fixed decision rules from the 12-04 specification and keep McNemar report-only. Use the paired repeat and bootstrap parameters where the selected frozen rule requires them, with parameters and seed visible in the result. Add the pinned baseline, declared intervention, frozen scoring instrument, repeat and allocation rules, eligibility, fixed decision rule and its parameters, observable property, comparison conditions and budget. A campaign is the declared set of comparison opportunities for a capability claim. A comparison is an eligible predeclared unit under identified conditions. A pair or repeat can contribute within a comparison according to its fixed rule. An attempt is one run with its execution, observation, verification and settlement history. Retries belong to the same round or comparison and preserve earlier attempts. This avoids treating repeat runs as independent comparisons.

Workbench schedules declared rounds and stops at the frozen budget or rule boundary. RealityTrace observes the exact executions. SEA-Forge qualifies and settles eligible rounds, then evaluates the fixed rule once over the linked inputs. It records the result, comparison lineage and any exclusions or unresolved conditions. Preserve dependence between paired observations. A missing pair, refused execution or budget interruption is recorded with its reason and affects the comparison according to its frozen rule. An agent or a local round scorer can provide measurements or assertions within its authority. SEA-Forge owns the comparison outcome.

For an accepted capability claim, `sea-forge-capability` verifies that qualifying settlements come from genuinely varied, declared conditions or held-out tasks. Quote the contributing settlement references and rule. Workbench and GodSpeed-Agent can interpret or display them. Add one denominator entry per eligible predeclared comparison, including refused, failed, incomplete and inconclusive outcomes. Add at most one numerator entry, and only for a qualifying supporting SEA-Forge settlement. Record exclusions under frozen eligibility rules and give a reason. Declare independent units of variation in the frozen protocol. Each unit contributes at most one supporting settlement toward the separate Q30 floor of three independent units. Repeats and retries stay within their unit. The observed rate remains at least 0.70 under Q37 accounting, which counts each eligible comparison once. Publish the numerator and denominator, outcome counts and uncertainty with its assumptions and method. For uncertainty reporting, name the independent sampling unit in the frozen protocol. Report a binomial interval only for comparisons justified as independent with a common rate. When the declared units depend on shared tasks or conditions, preserve whole groups in the uncertainty calculation and report the number of independent groups. Where the sample cannot support an informative interval, show the observed counts and the limitation explicitly. Report uncertainty without adding a new promotion gate. Repeated execution of the same opportunity cannot count as separate variation.

Run Loop 1 (#166) as the first experiment Task after the converged path is qualified. Its prior A/A attempt remains an unresolved study record. Keep older Python study runners as history and Gauntlet standalone. Existing CEP profiles can export the applicable SEA-Forge settlement and labelled limits. Keep any missing CEP protocol, benchmark rules or tentative RFC-0002 work in the standards note.

[Experiment and observation recon](recon/R5-realitytrace.md) · [CEP and Gauntlet recon](recon/R6-cep-gauntlet.md) · [Prior repeatability design](../2026-12-04-verifiable-recursive-improvement/design.md) · [Owner decisions Q20–Q21, Q30 and Q37](DECISION-LOG.md)

## Alternatives Considered

### Make the cognitive Case the unit of work

The cognitive Case already has frozen criteria and experimental lineage. Making it the unit would preserve that vocabulary while requiring the Task board lifecycle to move into the cognitive model. The owner chose the Workbench Task because it is the operator's existing unit of work, and asked it to absorb the cognitive capabilities under the approved criterion and evidence path. [Q1 and Q3](DECISION-LOG.md)

### Connect the current evaluators and preserve their verdicts

Adapters could make local results available quickly and retain familiar workflows. Each retained verdict would still carry independent authority, so the same outcome could look complete in one product and unsettled in another. The owner reserved consequential settlement for SEA-Forge and capability recording for `sea-forge-capability`. Local checks still provide qualified observations or assertions, according to their standing. [Q2, Q4 and Q21](DECISION-LOG.md)

### Put all Task and case state in SEA-Forge

A single store could simplify some case lookups. It would move ordinary Task work into the keeper and make a SEA-Forge outage a larger product outage. The owner assigned only governed case identity and settlement to SEA-Forge and kept standalone Tasks valid. [Q2 and Q23](DECISION-LOG.md)

### Make Gauntlet the experiment engine

Gauntlet provides an existing independent evaluation product. Using it as the product experiment engine would add a separate runtime path for repeated work and introduce another operational dependency. The owner chose Workbench scheduling and SEA-Forge settlement, with Gauntlet standalone. [Q20](DECISION-LOG.md)

### Deliver evidence and interaction as separate first slices

The Goldfish review proposed an evidence-only delivery before the Workbench interaction. That could reduce the first coordination cost, but it would postpone proof that the operator can inspect, understand and continue from the outcome. The combined Workbench delivery remains the acceptance boundary. Independently testable evidence and interaction checkpoints make work recoverable below it. [Q0, Q6 and Q32–Q34](DECISION-LOG.md) · [Zoom-out review](goldfish-review.md#zoom-out)

### Keep a private surface format in each product

Separate formats let each product release without a shared contract update. They also preserve duplicate identity, rendering and interaction rules. The owner chose one contract in Cognate. Versioned readers and an ordered package adoption sequence address the release cost. [Q8–Q12 and Q22](DECISION-LOG.md)

### Accept configured containment as the showing

This would make the Linux launcher easier to qualify. A configuration, provider label or separate test cannot establish how the observed execution actually ran. The owner requires an execution-bound showing and a visible unsettled path when it is missing. [Q5 and Q32](DECISION-LOG.md) · [SLP design](../2026-12-06-semantic-least-privilege/design_draft.md)

### Calculate capability rate from completed successful runs

Completed-run accounting is simpler, but its denominator can change with failures, missing observations and discretionary retries. The owner selected predeclared eligible comparisons. Keep failures and incomplete outcomes visible in that denominator and count only qualified settlements that support the claim in its numerator. [Q37](DECISION-LOG.md#round-6-on-capability-improvement)

## Non-Functional Requirements

### Authority, privacy and provenance

An operator's authenticated identity must reach approval, focus changes and disposition without agent or transport substitution. Keep all authoritative inputs pinned to the exact revision and qualify producers before using their records. Keep raw command output, private artifacts and model context behind existing inspection authority. Default diagnostics to IDs, digests and bounded reasons. A provenance query must honour the current caller's read authority, including when a pinned artefact or its source has restricted access.

### Reliability and performance

Make correlation and reads deterministic across restarts and repeated delivery. Settlement and projection consumers must handle late evidence and duplicate notifications without double execution, duplicate capability claims or acceptance by default. Keep Conversation render reads bounded and lazy-load evidence detail. One measurement may inform all recorded effects it actually covers. Share a result only among declared criteria whose properties it measures. Track execution and verifier time, retries, observation-to-settlement lag, budget use and outstanding qualification gaps.

### Release, recovery and historical reads

Publish compatible Cognate readers before either product switches writers. Support adjacent live contract versions during the rollout. A single writer owns each active contract at cutover. Preserve historical payloads and provenance through retained readers after rollout and show unsupported versions explicitly. Drain or invalidate pending admission at mode boundaries, and preserve old record bytes even if the view is rebuilt. The rollout and rollback path must prove that mixed-version replicas and resumed work cannot promote a legacy verdict, accept stale authority, lose a qualified evidence link or apply the same effect twice.

### Conformance

Use focused contract fixtures for binding and producer checks, a supported-backend end-to-end test for the two Workbench journeys, and replay fixtures for historical and mixed-version events. Keep synthetic fixtures and end-to-end runtime evidence distinguishable in reports. Apply existing CEP schemas and record the limits of any compatibility or parity claim. The independent RFC-0002 work remains tracked separately.

### Additional Resources

- [Source and branch inventory](working-record.md)
- [Semantic Least Privilege design](../2026-12-06-semantic-least-privilege/design_draft.md)
- [Repeatability specification](../2026-12-04-verifiable-recursive-improvement/spec.md)
- [SEA-Forge full specification](../../specs/spec-full.md)

### Future Improvements

Extend the criterion catalogue and the pane host only as journeys require them. Add DomainForge formalisation later through a capability that drafts a governed revision. Revisit Freeform and custom renderers when a specific journey justifies their scope, versioning and resource costs.

## Detailed Implementation Plan

### Delivery order

The named paths below are relative to the repository named in each table. **Modify** and **retain** refer to existing seams. **Create** identifies a proposed file. Source anchors describe the reviewed refs. They must be refreshed against the implementation worktree before editing, especially for branch-only assignment code and pending cross-repository changes. The plan makes the first Workbench slice the acceptance boundary, with internal checkpoints that can be verified independently.

| Increment | Work and completion condition | Prerequisites and recovery |
| --- | --- | --- |
| 0. Qualify evidence and preserve source identity | Trace approval into admission, verify independent observation and produce an execution-bound SLP G9 showing on the nominated Linux path. Contract fixtures exercise the same links using synthetic data. Separately, observe the actual supported execution and record its scope. | Use the proposed SLP producer, admission and containment contracts. A backend without a showing cannot close this increment. Keep the uncontained outcome test available. |
| 1. Land the combined Workbench slice | Approve one Task's required test and pin its instrument, execute the Task, verify the exact result and settle through SEA-Forge. Show and inspect both the settled and unsettled journeys in Conversation. The operator invokes the read-only “why?” action and can reopen the original evidence after refresh. | Cut over Workbench only with historical replay, mixed-version read and drain coverage. Preserve existing authorities until their verified replacement lands. If rollout is stopped, older readers must tolerate later immutable records and writers must retain one active settlement owner. |
| 2. Reuse the evidence in Horizon | Open a keeper-backed case in Horizon, delegate via verified Case Assignment and show the same settlement and pinned evidence. Standalone Workbench Tasks still work. | Verify the assignment branch on the shipping Cognate baseline. Switch Horizon case authority and surface producer after keeper and historic reads are verified. |
| 3. Repeat, settle and record improvement | Run frozen experiment Tasks through supported containment, evaluate the six fixed rules in SEA-Forge, and record capability evidence from eligible varied comparisons. Show each attempt and comparison status, counts and uncertainty. Qualify the path before using Loop 1 as the first real demonstration. | Preserve the old study's unresolved outcome. Keep schedule stop, missing-pair, retry and replay handling under the frozen protocol. Export eligible settlement records through existing CEP profiles. |

### Implementation sequence

1. Define the versioned owner-qualified reference, Task criterion/adoption binding and trusted observation inputs at their existing schema owners. Use existing events and durable stores. Write rejected and unsupported cases into the contract tests before enabling them as product paths. Update SEA-Forge's governing criteria, authority and settlement specifications when promoting the approved interface.
2. Connect the Workbench Task transition, Cognate admission and SEA-Forge authority checks. Admit a criterion only after operator approval. Resolve binding from authoritative Task and assignment state. Prevent that binding from changing inside an admitted run. Correlate each relevant invocation, measurement and showing.
3. Wire the verifier launch and independent observation for one supported Linux path. Exercise one valid showing and one unqualified result. Confirm the issuer and admission link survive restart and duplicate delivery. Keep superseded workspace-level proof events readable while removing their ability to authorize a Task criterion.
4. Add the versioned shared surface and reference read paths, Conversation projection, focus protection, governed inspection, and reuse the inspector. Run both Workbench journeys through normal product entry points. Replace Workbench's local verdict handling and duplicate live writers where the replacement is complete.
5. Introduce the keeper-backed Horizon case opening and verified assignment start on the chosen release baseline. Adopt the Cognate surface read/write contract. Replay local historical cases and representations before retiring their live writers.
6. Extend the approved Task contract and scheduling to comparisons. Put the fixed rule evaluation in SEA-Forge settlement. Preserve round-level and comparison-level provenance. Wire promotion, Q37 accounting and export after evidence and history pass their checks.

### Source baselines

| Repository | Baseline used in this draft | Scope |
| --- | --- | --- |
| `cognate-workbench` | `origin/main` `6a0eab15` | The first Workbench slice targets the Cognate Workbench application. |
| `cognate` | `origin/main` `7eeac555` (earlier recon at `8b00d6d3`), plus `feat/wp23-verified-assignment-start` at `695c9f30` and integrated source at `01bdd4b2` for the Horizon follow-on | Runtime, protocol and shared UI. Check branch compatibility on the release baseline before adoption. |
| `sea-rs` | `origin/main` `77fdd9ce`, with the local source tree at `188a823b` used for some anchors | Kernel authority, correlation, run views, settlement and capability promotion. |
| `Horizon` | `origin/main` `3394453c` | Keeper integration, compatible shared surfaces and historical readers. |
| `sxr`, `godspeed-growth` and `GodSpeed-Agent` | RealityTrace `1151d0b3` at SEA-Forge’s pin. Other source seams cited below. | Independent observations, canon and interpretation. Broader product work stays outside the first slice. |

[Grounding refs](working-record.md#repository-heads-read) · [Goldfish source checks](goldfish-review.md#source-checks-that-qualify-the-recovered-findings)

#### SEA-Forge — admitted proof, correlation and authoritative settlement

Paths in this table refer to `origin/main` `77fdd9ce`. Some of the contract and conformance files were added after the local checkout at `188a823b`.

| Target | Action | Change and verification |
| --- | --- | --- |
| `crates/sea-forge-authority/src/cep.rs`, `crates/sea-forge-authority/src/contract_binding.rs` | Modify | Reuse criteria binding at allow. Bind an approved authoritative revision and its evidence expectations. Reject a changed digest and preserve the grant's scope. Keep the existing frozen contract and world binding checks. |
| `crates/sea-forge-authority/src/cep/obligation.rs` | Modify | Consume only qualified observations for the admitted obligation. Retain source, mismatch and unavailable reasons across the CEP settlement path. |
| `crates/sea-forge-server/src/lib.rs`, `crates/sea-forge-server/src/cep_authority.rs` | Modify | Extend the connected Workbench request, evidence and settlement route with the approved binding and server-side bridge to criterion evaluation. Keep operation receipts distinct from Task results and preserve request schema validation. |
| `crates/sea-forge-server/src/governed_execution_boundary.rs`, `crates/sea-forge-server/src/governed_settlement_return.rs` | Modify | Match observations to the admitted invocation slot and trusted producer. Propagate authority, exact evidence and required criterion links to the operation receipt. Let server orchestration pass the admitted Task criterion or comparison and its measurements to the authoritative settlement crate without reversing existing crate dependencies. Preserve invocation-level and criterion-level scope. |
| `crates/sea-forge-server/src/realitytrace_source.rs`, `crates/sea-forge-realitytrace/src/lib.rs` | Modify compatible readers/bridge | Verify the exact RealityTrace row, recorded producer standing and correlation. Keep existing membership checks and separate observer standing. Carry the limits of each producer's scope. |
| `crates/sea-forge-settlement/src/lib.rs`, `crates/sea-forge-settlement/src/declaration.rs` | Modify | Extend criterion declaration and qualified evaluation at the owning boundary. Missing or mismatched bindings cannot produce an accepted required criterion. Keep existing no-criterion escalation and unrelated callers' behaviour. |
| `crates/sea-forge-server/src/sfwp/run_views.rs` | Modify | Project the declared criterion, exact evidence and authoritative settlement with their scopes. Keep existing execution, termination and settlement facts separate in the run view. |
| `crates/sea-forge-server/tests/conformance_cep_authority.rs` | Modify | Exercise the actual Workbench-facing route, Task-bound criterion checks and exact receipt correlation. Keep the T05 fixture as a separate test of the constituent boundary. |
| `crates/sea-forge-server/tests/convergence_t05_authorized_execution.rs`, `crates/sea-forge-server/tests/convergence_t05_execution_observation.rs`, `crates/sea-forge-server/tests/convergence_t06_operational_settlement.rs` | Modify | Extend producer and exact-slot coverage. Demonstrate refusal, idempotent replay, wrong binding and termination without qualified evidence using fixtures. |
| `crates/sea-forge-server/tests/conformance_run_views.rs`, `crates/sea-forge-settlement/tests/no_criterion.rs`, `crates/sea-forge-settlement/tests/criteria_provenance.rs` | Modify | Assert long-lived readers can distinguish failed, unqualified and accepted outcomes, legacy criteria stay readable, and missing or actor-written proof cannot satisfy a required criterion. |
| `crates/sea-forge-planner/tests/no_criterion_templates.rs`, `contracts/fde/assignment.v1.json` | Retain and verify | Preserve planner rejection of missing criteria and the existing assignment wire contract. Reuse current verified assignment shapes. |
| `.agents/specs/spec-full.md`, `docs/decisions/convergent-governed-execution.md` | Modify spec and create ADR when promoting | Record the accepted interface, delegated ownership, evidence and recovery guarantees at the governing spec boundary. Tie the change to the qualification and handoff evidence. |

#### Cognate and RealityTrace — execution-bound showing and verifiable input

| Repository and target | Action | Change and verification |
| --- | --- | --- |
| Cognate `packages/runtime-bun/src/index.ts`, `packages/runtime-bun/src/governed-operation.ts`, `packages/runtime-bun/src/runtime.ts`, `packages/runtime-bun/src/service.ts` | Modify | Extend the existing admission and policy seams with exact Task context and the SLP producer resolver at the active host boundary. Use the drain gate for rebuild and mode transitions, require fresh admission when needed and preserve allowed ordinary work. |
| Cognate `packages/execution/src/bubblewrap.ts`, `packages/execution/src/types.ts`, `packages/execution/test/bubblewrap.test.ts` | Modify | Emit exact-execution showing through the trusted launch boundary, with observed scope and unsupported states. Check provider/attempt attribution and preserve existing execution contract behaviour. Exercise actual qualification through the supported-backend journey. |
| Cognate `packages/runtime-bun/src/sea-forge-authority.ts`, `packages/runtime-bun/test/sea-forge-authority.test.ts`, `packages/runtime-bun/test/authority-decision-proof.test.ts` | Modify | Carry the trusted criterion binding across authority request and committed receipt verification. Preserve operation ID, world reference, lineage and existing signed allow proof. |
| Cognate `packages/events/src/types.ts`, `packages/projections/src/types.ts`, `packages/projections/src/runner.ts` | Modify | Carry attributable context to the current invocation or recorded observation. Use the SLP standing resolver at fold with the active host wiring. Preserve chronology and historical reclassification of previously stored events. |
| Cognate `packages/runtime-bun/test/governed-operation.test.ts`, `packages/runtime-bun/test/governed-system-reads.test.ts`, `packages/runtime-bun/test/observation.test.ts`, `packages/projections/test/standing.test.ts` | Modify | Verify authorised reads, exactly scoped evidence, actor standing, replay and the absence of producer privilege in projection. |
| Workbench `src/server.ts`, `src/settlement/launcher.ts`, `src/settlement/realitytrace.ts` | Modify | Connect the nominated contained verifier run to the runtime-authored showing and preserve the exact attempt/measurement link. Remove designation as evidence-grade when producer or runtime evidence is absent. |
| RealityTrace `sxr-observed/src/lib.rs`, `sxr-cli/src/observed.rs` | Modify | Capture and read the exact immutable source references for a qualified measurement. Keep claimed source names separate from identity established by the authenticated observation boundary. |

[SEA-Forge anchors](recon/R4-sea-forge.md) · [Runtime anchors](recon/R1-cognate-runtime.md) · [RealityTrace recon](recon/R5-realitytrace.md) · [SLP G9 dependency](../2026-12-06-semantic-least-privilege/design_draft.md)
### Target files to create or modify

#### Cognate Workbench — first-slice Task and presentation

| Target | Action | Change and verification |
| --- | --- | --- |
| `src/workbench/types.ts`, `src/workbench/contract.ts` | Modify | Represent the approved revision and per-criterion instrument. Keep legacy event shapes readable and include the pinned identity and approval in the digest-bound contract. |
| `src/capabilities/workbench.ts`, `src/workbench/reducer.ts`, `src/workbench/ledger.ts` | Modify | Enforce the operator freeze and revision gates, classify actor-written pass reports as assertions, preserve historical evidence attribution and derive review readiness. Enforce explicit override for unsettled required tests and reject Task rebinding within admitted runs. |
| `src/agents/agentCoding.ts`, `src/capabilities/tools.ts`, `src/capabilities/sessionTaskBind.ts` | Modify | Obtain Task binding from trusted admitted context, propagate attempt, criterion and selected execution world to the actual execution provider and refuse in-run rebinding. Preserve standalone Task starts. |
| `src/capabilities/settlement.ts`, `src/settlement/orchestrator.ts` | Modify | Replace live workspace-wide proof selection with approved Task/criterion selection. Reconcile exact attempt and operation evidence with SEA-Forge receipts, preserve explicit unsettled reasons and make retries idempotent. Keep the legacy reader for historic workspace proofs. |
| `src/settlement/launcher.ts`, `src/settlement/realitytrace.ts`, `src/capabilities/executionWorlds.ts` | Modify | Launch the pinned verifier within the qualified execution boundary and correlate its measurement and showing. Decode the named criterion observation. Preserve receipt references, timeouts and unqualified readings. |
| `src/settlement/README.md`, `src/server.ts` | Modify | Describe the new proof and cutoff semantics, and wire the governing Task binding, producer validation and read capability into the normal server path. Keep scope and environment configuration explicit. |
| `src/cognitive/surface.ts`, `src/ui/CognitiveFrame.tsx` | Modify | Adopt the shared surface contract and trusted renderers. Preserve old representations through a versioned reader, retire the private writer and keep malformed material visible as unavailable. |
| `src/cognitive/focus.ts`, `src/workbench/focus.ts` | Modify | Resolve pinned selections and preserve attention candidates. Reuse the human guard on promotion of focus or pins, and keep snapshot selection stable through replay. |
| `src/capabilities/cognitive.ts`, `src/ui/webmcp.ts` | Modify | Enforce operator-origin changes in the cognitive capabilities and preserve WebMCP principal attribution. Dispatch selected evidence inspection through the governed read path. Replace ephemeral surface handling where the shared reader and writer cover it. |
| `src/ui/App.tsx`, `src/ui/workbench/ComposerBar.tsx`, `src/ui/shell/Inspector.tsx` | Modify | Connect Conversation chronology, pinned selection and the governed “why?” affordance. Pass the original reference and linked result to the existing inspector. Keep routine folding reversible and intervention visible. |
| `src/ui/workbench/DoneLadder.tsx`, `src/ui/workbench/ReviewCard.tsx`, `src/ui/workbench/LedgerPanel.tsx` | Modify | Replace the old view with evidence-backed scoped projection and explicit human disposition. Keep evidence source, human override and old local ledger labels distinguishable. |
| `src/projections/workbench.ts`, `src/settlement/receiptRelay.ts`, `src/settlement/receiptAdmission.ts` | Modify | Feed only eligible facts and requests to the Workbench fold, replacing the prefix filter once producer standing covers it. Preserve pinned receipt verification, mode, exact Task/operation matching and restart idempotence. |
| `src/workbench/outcomeProjection.ts` | Create | Pure projection from attributed events and receipts into evidence stages and exits, keeping workflow status and human disposition available independently. Feed Conversation and Task review from this one fold. |
| `test/J-WB-task-contract.test.ts`, `test/proof-current.test.ts`, `test/settlement-config.test.ts`, `test/J-WB-review-gate.test.ts`, `test/ui-review.test.tsx` | Modify | Cover Task/criterion selection, missing qualification, operator-authority boundaries and historical versus current acceptance. |
| `test/J-COG-attention.test.ts`, `test/cognitive-focus.test.ts`, `test/workbench-focus.test.ts` | Modify | Exercise live ownership checks with a valid reference, direct human input, an agent proposal, and the page-mediated path. Preserve helper validation and legacy behaviour where authorised. |
| `test/J-SW01-SETTLEMENT.test.ts`, `test/J-SW02-PROOF-CONTRACT.test.ts`, `test/receipt-orchestrator.test.ts`, `test/receipt-relay.test.ts` | Modify | Cover exact admission, verification, matching and receipt replay. Preserve the existing per-operation receipts alongside new Task outcomes. |
| `test/J-COG-settlement-provenance.test.ts`, `test/ui-settlement.test.tsx`, `test/E2E-ui-shell.test.ts` | Modify | Assert that receipt, invocation and evidence identities agree and that the inspector can open the pinned revision and linked result after refresh. |
| `test/E2E-red-journeys-evidence.test.ts`, `test/fixtures/convergence-workbench-events.json` | Modify test, create fixture | Implement the two Workbench journeys and distinct replay fixtures for old verdicts, chronology, denied reads, late events and duplicate delivery. Use real runtime records for the qualified supported-backend journey. |
| `package.json`, `bun.lock` | Modify | Adopt the supported Cognate package versions together and verify exact pins. Regenerate the lock through the product's package tool. |

#### Cognate — admitted execution and common interaction contract

| Target | Action | Change and verification |
| --- | --- | --- |
| `packages/kernel-api/src/types.ts` | Modify | Extend the existing `SemanticRef` vocabulary with owner, anchor and an explicit live or immutable revision selector. Make the surface contract consume the same reference. |
| `packages/runtime-api/src/types.ts`, `packages/runtime-api/src/frontend.ts` | Modify | Carry typed Task/criterion context from admission and preserve the authenticated invocation principal at the frontend boundary. Keep a UI reference distinct from a grant. |
| `packages/runtime-bun/src/invoker.ts`, `packages/runtime-bun/src/executor.ts`, `packages/runtime-bun/src/fold.ts` | Modify | Enforce permitted SLP producers where events enter and fold, propagate exact execution references, and keep run lifecycle facts distinct from outcome settlement. Record an explicit refusal for a stale binding or unauthorised producer. |
| `packages/ui-astryx/src/index.tsx`, `packages/ui-astryx/src/semantic-surface.ts`, `packages/ui-astryx/src/surface-renderers.tsx` | Modify exports, create contract and dispatch | Add the versioned data contract, reference validation and trusted closed renderer dispatch. Share contract and components through one public package. Keep proof and authority logic in the records and invocation boundary. |
| `packages/ui-astryx/test/semantic-surface.test.tsx` | Create | Test valid current and historic envelopes, unsupported version, malformed data, pinned identity and the separation of trusted badges from producer content. |
| `packages/kernel-api/package.json`, `packages/runtime-api/package.json`, `packages/runtime-bun/package.json`, `packages/execution/package.json`, `packages/ui-astryx/package.json`, `bun.lock` | Modify as part of existing release process | Publish the contract and compatible runtime reader first, update affected version pins of packages whose contracts change, and verify the shipping dependency graph before consumer cutover. |

#### Horizon and Cognate — second-slice case and compatible UI read

| Repository and target | Action | Change and verification |
| --- | --- | --- |
| Horizon `src/adapters/sea-forge-case.ts`, `src/app.ts` | Modify | Drive managed case creation through keeper preflight and commit and preserve request identity and preconditions. Connect managed references and evidence to the existing desk view and return explicit unavailable states. |
| Horizon `src/domain/workspace-records.ts`, `src/capabilities/workspace-records.ts` | Modify | Retire the live local governed-case writer with the keeper replacement. Preserve local case history, original keys and a labelled legacy read path. |
| Horizon `src/ui/surface2/grammar.ts`, `src/ui/surface2/catalog.ts`, `src/ui/surface2/binder.ts` | Modify | Make new writes target the shared contract, keep a versioned decoder for historical payloads and migrate contribution binding to declared trusted renderers. |
| Horizon `src/ui/surface2/equivalent.ts`, `src/ui/surface2/project.ts`, `src/ui/surface2/reducer.ts`, `src/ui/surface2/render.ts`, `src/ui/surface2/panel-blocks.ts` | Modify | Preserve historical equivalence and projection, op affordances and block behaviour with shared validation/rendering for new representations. Keep unknown or old material identifiable. Replace duplicated grammar where its callers are covered. |
| Horizon `src/ui/surface.ts`, `src/ui/desk/Inspector.tsx`, `src/domain/debugger.ts`, `src/adapters/fde-sources.ts`, `src/adapters/fde-view.ts` | Modify | Adapt active composition and inspection to the shared reference and SEA-Forge evidence readers. Render the same pinned result as Workbench and keep a read-only fallback for old evidence. |
| Horizon `src/adapters/workshop.ts`, Workbench `src/capabilities/sessionCaseAssignment.ts`, `src/assignments/handoffSource.ts`, `src/assignments/assignmentBinding.ts` | Modify consumer wiring | Carry and verify the SEA-Forge Case Assignment when starting delegated work. Keep local expert assignment identity and standalone Tasks separate. |
| Cognate `packages/runtime-api/src/assignment-admission.ts`, `packages/protocol-connect-bun/src/sea-admission.ts`, `packages/protocol-connect/src/index.ts`, `packages/runtime-bun/src/service.ts` | Adopt verified assignment branch | Bring branch-only trusted admission into the release consumed here. Preserve the existing branch wire/store change set. Validate expiry, authenticated caller, case scope and the verified admitted agent/input. |
| Cognate `packages/protocol-connect-bun/test/sea-admission.test.ts`, `packages/protocol-connect-bun/test/sea-admission.live.test.ts`, `packages/protocol-connect/test/verified-assignment.test.ts`, `packages/protocol-connect/test/assignment-wire.test.ts`, `packages/runtime-bun/test/assignment.test.ts` | Adopt and extend focused cases | Verify the branch integration on the chosen release, including missing or stale delegation, unchanged standalone starts and matching case context. |
| Workbench `test/J-CASE-ASSIGNMENT-handoff.test.ts`, `test/E2E-case-assignment-handoff.test.ts`, `test/J-STANDALONE-case.test.ts` | Modify | Prove Horizon handoff targets shared managed identity and independently created Tasks remain usable. |
| Horizon `test/sea-forge-wire.test.ts`, `test/support/fake-case-keeper.ts`, `test/workshop-case-handoff.test.ts`, `test/desk-migrations.test.ts`, `test/desk-grammar-closed.test.ts`, `test/desk-blocks.test.tsx` | Modify | Exercise keeper behaviour, compatible read and write, replay of local history, old and new grammar payloads and equal settlement interpretation. |
| Horizon `test/fixtures/convergence-legacy-case.json`, `package.json`, `bun.lock` | Create fixture, modify manifests | Read a representative local case without re-authorising it and upgrade to the Cognate baseline that supports the shared contract and verified assignments. |

[Workbench surface recon](recon/R12-workbench-surfaces-capabilities.md) · [Shared package recon](recon/R13-shared-ui-substrate.md) · [Horizon keeper and assignment recon](recon/R10-frontier-facts.md)
#### Experiments, capability progression and CEP export

SEA-Forge paths use `77fdd9ce`. The RealityTrace inputs use the compatible source pin recorded above.

| Repository and target | Action | Change and verification |
| --- | --- | --- |
| Workbench `src/cognitive/criterion.ts`, `src/cognitive/experiment.ts`, `src/capabilities/cognitive.ts` | Modify | Carry existing criterion and experiment semantics into approved Task comparison and round scheduling. Keep attempt and comparison identity as retries occur. Retire local authoritative round judging and `world.settle` verdicts when the governed replacements can replay them. Pass local observations and operator dispositions with their true standing. |
| Workbench `src/agents/agentCognitive.ts` | Modify | Apply runtime producer ownership and remove verdict authority from cognitive agent emissions. Keep permitted proposals and diagnostic results. |
| Workbench `test/J-COG-search.test.ts`, `test/cognitive-semantics.test.ts`, `test/criterion-authority.test.ts`, `test/J-COG-liveverify.test.ts` | Modify | Check legacy replay and new scheduling authority, pinned proof and evidence. Cover incomplete comparisons, old claims and attempt-specific retries. |
| Workbench `test/J-WB-experiment-task.test.ts` | Create | Exercise scheduling against a frozen rule and budget, include through-product inspection of attempt and aggregate evidence, and preserve outcomes on failure and restart. |
| SEA-Forge `crates/sea-forge-cli/src/commands/contract.rs`, `crates/sea-forge-authority/src/contract_binding.rs` | Modify | Use existing protected freeze and digest checks for declared comparison conditions, repeats, budgets, eligibility and fixed rules. Record substitutions as a new approved revision. |
| SEA-Forge `crates/sea-forge-settlement/src/lib.rs`, `crates/sea-forge-settlement/src/experiment_rules.rs`, `crates/sea-forge-settlement/tests/experiment_rules.rs` | Modify module declaration, create implementation and tests | Implement the closed 12-04 rule set once in the existing settlement owner. Check invalid scopes, thresholds and unresolved results. Keep report-only metrics separate from the rule output. |
| SEA-Forge `crates/sea-forge-authority/tests/cep_contract_binding.rs`, `crates/sea-forge-authority/tests/improvement_cross_domain.rs`, `crates/sea-forge-server/tests/convergence_experiment_comparisons.rs` | Modify existing tests, create integration test | Cover frozen contract binding, retired competing verdicts, known seeds, missing pairs, bounded retries, late evidence and Q37 accounting against exact comparison references. |
| SEA-Forge `crates/sea-forge-capability/src/promotion.rs`, `crates/sea-forge-core/src/types.rs` | Modify | Extend admitted capability declaration input with settled comparison lineage and reporting. Require eligible variation, Q30's two conditions and Q37 counts from SEA-Forge records. Reuse the capability declaration and rebuild mechanism. |
| SEA-Forge `crates/sea-forge-capability/tests/conformance_m4a.rs`, `crates/sea-forge-capability/tests/conformance_m4b.rs` | Modify | Verify producer authority, no promotion from same-task repeats, separate variation and rate requirements, stable history and contraction after a linked loss of qualification. |
| RealityTrace `sxr-observed/src/lib.rs`, `sxr-cli/src/observed.rs` | Modify existing observation seam | Carry pinned expectation, criterion, run and instrument references and expose qualification and limitation facts through the existing read path. Use existing supported observation checks as inputs. |
| RealityTrace `sxr-cli/tests/observed.rs`, `sxr-core/tests/convergence_t08_evidence_emission.rs` | Modify on the selected RealityTrace pin | Verify that scoped evidence and its source can be matched and independently read, and malformed source claims stay unqualified. |
| SEA-Forge `crates/sea-forge-server/src/sfwp/cep_projection.rs`, `crates/sea-forge-server/src/sfwp/mod.rs` | Create internal projection and register module | Produce a read-only profile-validated export of existing SEA-Forge settlements with verifiable source references and limits. Exercise the projection through its internal interface. Choose a public invocation interface when a named consumer establishes its workflow. |
| SEA-Forge `crates/sea-forge-server/src/sfwp/cep_projection/tests.rs` | Create | Validate output against existing profiles. Check deterministic projection, verifiable source references, explicit missing-data reasons and unchanged source ledgers. |
| GodSpeed-Agent `godspeed_nav/developmental_memory.py`, `godspeed_nav/runtime.py`, `godspeed_nav/reports.py` | Modify interpretation and reporting | Make I9 validate a cited SEA-Forge capability record and interpret its outcome. Surface qualification, counts and uncertainty through runtime and reporting. Remove independent verdict authority. |
| Growth canon `new_world/glossary.md`, `new_world/cognitive-os-math-layer.md`, `new_world/cybernetic-development.md` | Modify | Put the Q30 conditions and Q37 accounting in the math layer, have the glossary cite it and align related progression prose. Keep the thresholds specific to this canon and their settled-scope meaning explicit. |
| SEA-Forge `crates/sea-forge-case-runner/src/promotion.rs` | Retire live saga only with its replacement | Q22 requires coverage for the WP-22 replacement. Switch to the approved per-artifact pin path only when the active callers, pending cases and recovery behaviour are covered. Preserve durable saga records and history. |
| SEA-Forge `.agents/reports/2026-12-07-convergent-governed-execution/cep-standards-note.md` | Create in the export increment | Record CEP-core leakage, unresolved profile limits and the branch-only RFC-0002 status. Keep standards changes outside the product export. |

The fixed rules are `paired_noninferiority`, `static_ratio`, `regression_majority`, `reference_match`, `fields_present` and `human_judgment`. Validate their parameters at freeze. Evaluate paired non-inferiority using the prior design's paired-task rule, with the recorded seed and 10,000 resamples where that protocol applies. The prior example uses margin .05 at a one-sided .90 level, a .90 maximum static ratio, and a 2-of-3 regression majority. Each comparison uses its own approved frozen parameters. Keep McNemar report-only. Preserve the prior A/A calibration requirement where a comparison depends on A/A-produced regression rows. Missing required input leaves the applicable rule unresolved. [12-04 rule definitions](../2026-12-04-verifiable-recursive-improvement/spec.md) · [12-04 design](../2026-12-04-verifiable-recursive-improvement/design.md)

For CEP, validate against the applicable existing GodSpeed evidence or settlement packet profile, execution trace profile, benchmark-result profile or reality-gap-answer profile. Export source links and limitations through the permitted profile fields. The profiles retain their different schemas. A shared evaluation record in CEP core is outside this milestone. [CEP profile recon](recon/R6-cep-gauntlet.md)

### Verification Plan

| Check | Success signal |
| --- | --- |
| Approve and admit | Agent-authored drafts remain proposals. An operator freeze records the pinned instrument and exact revision. Mismatched or unavailable required digests cannot proceed on the criterion's authority. Wrong or expired delegated assignment and old pending admission are refused. Existing legitimate standalone Workbench Tasks remain routable. |
| Observe, verify and settle | A trusted producer submits the observation tied to the exact admitted invocation and measured execution. Required links match after restart and duplicate delivery. Missing showing, stale evidence, mismatched instrument, unsupported producer, missing verifier or attempt mismatch preserve diagnostic records and produce no accepted evidence-grade settlement. Qualified disagreement remains distinguishable from execution failure. |
| Two Workbench journeys | Run a supported-backend journey that yields qualified SEA-Forge settlement for one required test, and a journey whose measurement lacks a valid showing. Assert the correct Conversation and inspector states and that only the first may close the criterion. Inspect the type, source and scope of the real execution showing. Label synthetic fixtures separately from runtime proof. |
| Evidence, focus and review | Confirm each “why?” request passes through normal authority, preserves the pinned source and adds a separate linked result. A blocked request displays only its permitted status and reason. Assert agent and page-origin proposals leave focus in place, and a qualifying operator action moves it. Override shows “accepted, not settled” and cannot create proof or capability evidence. |
| Measured revision and later edit | Settle and accept material revision A, edit the material to revision B and reopen review. Inspect A's unchanged history. B has its own unsettled state until it receives a qualified measurement and settlement, or a human accepts it with the explicit override. |
| Late evidence disqualification | Disqualify supporting evidence after settlement and capability recording. Historical decisions and artifacts remain readable. Inspection shows affected dependencies with the disqualification link, current capability standing reflects remaining evidence, and a new consequential action requiring the old qualification waits for revalidation. |
| Historical and mixed-version replay | Run pre-convergence events and mixed-version surfaces through supported readers. Original event bytes and identity survive. Historic actor passes remain assertions, local verdicts retain their label, unsupported versions are visible and continued work needs current admission. Verify restart, rollback and duplicate delivery across the cutover. |
| Operator usability | Compare the existing and converged journeys for locating a refusal, tracing a claimed result to its source, asking “why?”, and resuming the original item. Observe time, navigation steps and whether operators can distinguish qualified evidence from assertion or override. |
| Horizon reuse | Keeper preflight is a dry run for its supported operation, commit opens the managed case, and verified assignment binds delegated Task starts. Horizon renders the same authoritative proof and pinned revision as Workbench. Horizon history and notebook organisation remain readable when keeper settlement is unavailable. |
| Experiment and promotion | Use fixed seeds and golden inputs for all six rules, ties, drift, exhausted budget, incomplete pairs, invalid rule/input and late evidence. Verify Q37 counts incomplete and refused opportunities in the denominator, uses a comparison once across retries, records every predeclared exclusion reason, and reports uncertainty without adding a gate. Only qualifying varied settlements satisfy the count and rate requirements. |
| CEP conformance | Validate exports against the applicable existing profiles. Trace evidence and limitations to the governing scope and source record. Record any RFC-0002 or profile gap as a standards item, with the limits of parity explicitly visible. |

For SEA-Forge implementation, use the package-scoped `just crate-check` and `just crate-test` loop, then the repository's `just check`, `just test`, `just ci` and `just proof` gates as applicable. If Rust dependency boundaries change, run `just no-async-kernel`. On the owning product revisions, run Cognate and Cognate Workbench `just verify`. Use Cognate Workbench `just test-containment` and `just test-authority-settlement` on the qualified backend alongside the real Workbench E2E journey. A skipped execution cannot qualify the slice. A successful unit or schema test can establish contract compatibility, while evidence of actual containment requires the supported execution check. Record platform support, and qualify each additional backend separately before making a platform-wide claim. Run `just status-check` for the handoff. [SEA-Forge minimum proof spec](../../specs/spec-minimum.md) · [SEA-Forge instructions](../../../AGENTS.md)

### Reconciliation with the approved brief

| Approved boundary | Where the design carries it |
| --- | --- |
| Q0–Q7 and Q32–Q34 | One approved Task and settlement path, exact evidence qualification, both Workbench outcomes, a governed read-only explanation, and CEP as export. |
| Q8–Q13 and Q26–Q29 | One Cognate surface and reference contract, trusted presentation and operator-owned focus. Flow and Viewer before Freeform, with distinct Workbench and Horizon product responsibilities and the formalisation deferral. |
| Q20–Q25 and Q35–Q36 | Qualified Task rounds and one comparison judge, managed cases and preserved history, projected statuses, explicit human override and drain coverage. |
| Q30, Q37 and Q40 | Three supporting settlements across independent declared units, at most one per unit for the floor. The rate still counts each eligible comparison once and only qualifying supportive settlements in the numerator, with breakdown and uncertainty. |
| Q38–Q39, Q41–Q42 | Bubblewrap-only qualification in the first slice, a criterion decision in the existing SEA-Forge settlement ledger, reader-first adjacent-version rollout and profile-validated export with a consumer-driven invocation interface. |
| Q43–Q44 | Acceptance names the measured material revision. Late disqualification preserves history, flags affected dependencies, recomputes capability standing and requires revalidation before new consequential reliance. |

Linux bubblewrap must qualify under Q5 before the settled journey can pass the first-slice gate. The versioned interface designs follow the reader-first release policy. The export increment produces validated read-only CEP artifacts. A named consumer will determine any public invocation interface. [Q38–Q42](DECISION-LOG.md#round-7-on-design-finalization)

*Drafted with EGM*
