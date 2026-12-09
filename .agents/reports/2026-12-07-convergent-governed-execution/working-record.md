# Convergent governed execution and scientific instrumentation: working record

*   **Author:** Sam Prime (SPRIME01), with the EGM Elephant
*   **Date:** 2026-12-07
*   **Stage:** EGM brainstorm, Step 1 (grounding and clarification). Not yet Goldfish-reviewed. Nothing here is a decision until the owner rules in the grilling rounds.
*   **Starting design state:** the four designs of 2026-12-03 to 2026-12-06 (artifact-native knowledge work, verifiable recursive improvement, convergent referential interaction, Semantic Least Privilege). Their settled decisions are inputs. The SLP draft's 24 decisions and its open defaults (rows 8, 12, 22, 23, 24) are carried forward unchanged.
*   **Scope (owner, 2026-12-07):** two briefs, condensed in `brief-inputs.md`. Brief A, governed execution and scientific instrumentation, is the subject of §§1-6 below. Brief B, the cognitive environment (composer, conversation, Flow and Freeform workspace, Viewer, semantic surfaces, attention, capability-contributed representations), was folded in the same day. Proposed shape: one brainstorm, one grounding, one design tree, one concepts brief. Drafting may split into two design documents that share one core: the lifecycle, material and reference identity, and authority. Brief B recon: `recon/R11` to `recon/R13`.
*   **Recon:** nine read-only Haiku investigations, `recon/R1` to `recon/R9`, against `origin/main` of each repository after a fetch (local checkouts are stale, about 2026-11-27). Brief: `recon/BRIEF.md`.

## How to read the evidence marks

| Mark | Meaning |
| --- | --- |
| **[C]** | Confirmed: the lead read the source on `origin/main` in this session. |
| **[R]** | Reported by a recon investigator with a citation, not re-read by the lead. |
| **[I]** | Inference by the lead from confirmed or reported facts. |
| **[P]** | Proposal. Not a fact and not a decision. |

## Repository heads read

| Product | Repository | `origin/main` | Date |
| --- | --- | --- | --- |
| Cognate runtime | `cognate` | `8b00d6d3` | 2026-12-06 |
| Cognate Workbench | `cognate-workbench` | `6a0eab1` | 2026-12-05 |
| Horizon | `Horizon` | `3394453` | 2026-12-05 |
| SEA-Forge | `sea-rs` | `77fdd9ce` | 2026-12-07 |
| RealityTrace | `sxr` | (R5) | |
| CEP | `cep` | `d6d3b96` | 2026-11-27 |
| Gauntlet | `gauntlet` | `82f4a5d2` | 2026-12-05 |
| DomainForge | `domainforge` | `5e77c68` (v0.23.0) | 2026-12-01 |
| Context Kernel | `Context_Kernel` | `53471ff` | 2026-11-27 |
| SWE_SEED | `SWE_SEED` | `737f0b3` | 2026-11-16 |

--------------------------------------------------------------------------------

## 1. The finding in one paragraph

The owner's hypothesis holds, with a sharper shape than expected. **One evidence spine already exists and is used twice.** In both Horizon and Cognate Workbench, an expectation is declared before the work, the work runs as a governed Cognate run under a SEA-Forge allow, RealityTrace observes the effect under its own control, and SEA-Forge settles the outcome on that evidence. Around that spine sit **at least six islands** that each re-implement part of the same lifecycle and never reach it: the Workbench Task acceptance ledger, the Workbench cognitive Case (criterion, world lineage, experiment rounds), SEA-Forge's improvement loop, RealityTrace's observed-compare and ablation studies, Gauntlet's gate and shadow judgment, and GodSpeed-Agent's developmental memory. The island closest to a scientific instrument, the Workbench cognitive Case, is not connected to the spine, runs its checks in an uncontained directory copy, and lets an agent run record the facts it is judged on. The work is therefore mostly **connection, consolidation and deletion**, not creation.

--------------------------------------------------------------------------------

## 2. Current-state architecture (grounded)

### 2.1 The spine that exists twice

```mermaid
flowchart LR
  E[Expectation declared before the act] --> X[Governed Cognate run under SEA-Forge allow]
  X --> O[RealityTrace observes under its own control]
  O --> S[SEA-Forge settles on that evidence]
  S --> V[Product shows the settlement]
```

| Step | Horizon | Cognate Workbench |
| --- | --- | --- |
| Expectation | `ExpectedOutcome` with modality obligation / prohibition / permission; "formed before the outcome is observable and never revised"; only `obligation` + RealityTrace `command` verifier supported in 1.1.0, every other combination `blocked` at the gate (`src/domain/expectation.ts:1-12`) **[C]** | `workspace.proof.declare` (operator-only, `src/server.ts:395-414`) records `workbench.proof.declared` before the run; can be imported from a pinned SWE_SEED contract (`src/settlement/README.md`) **[C]** |
| Execution | governed commit as a Cognate run, SEA-Forge escalation to approval (`app.ts` `governedSubmit`, `approval-inbox.ts`) **[R]** | `agent.coding` run; `tool.edit`, `tool.bash`, `tool.run_code` are the consequential capabilities (`orchestrator.ts:CONSEQUENTIAL_CAPABILITIES`) **[C]** |
| Observation | `RealityTraceObligation` adapter, observation windows by ledger position, not wall-clock (`settlement/obligation.ts`, `expectation.ts` `windowOpen`) **[C]** | RealityTrace runs the declared proof contained and read-only (bubblewrap, `settlement/launcher.ts`) and derives evidence from the exit code **[C]** |
| Settlement | `navigation-settlement.ts` `SettlementReference`, `settle-awaiting-closure.ts` **[C]** | SEA-Forge settles per operation: `settled`, `rejected`, `unsettled`, `refused`, `not-attempted`; "Workbench never decides the outcome"; restart resumes from the record **[C]** |
| Presentation | Desk decide / work views, inspector, debugger **[R]** | `SettlementCard.tsx`, `GovernancePane.tsx` **[C]** |

SEA-Forge also reads RealityTrace back to settle obligations (`sea-forge-authority/src/cep/obligation.rs`: threshold at a ledger position, ledger head at window close, discrimination run) **[R]**. This corrects the 12-04 design's statement that nothing reads RealityTrace verdicts: obligation settlement does; skills, tools and harnesses do not.

### 2.2 The islands

| Island | What it does | Why it is an island | Anchor |
| --- | --- | --- | --- |
| **Workbench Task acceptance** | `TaskContract` with goal, `AuthorityScopes`, executors, budget, invariants and `acceptance: AcceptanceCriterion[]` (kinds `test`, `independent-check`, `journey`, `audit`, `integrity`, `human`); evidence ledger of `pass`/`fail`/`pending` entries; `DoneLevel` taxonomy ("done is not a single event"); `acceptanceReady` gate; human `task.review.decide` | Its evidence entries are **asserted, not observed**: `evidence.record` is granted to agent principals (not in `OPERATOR_ONLY_POLICY_IDS`) and accepts `status: "pass"` for every non-human kind, with a free-text `source`. A required `test` criterion closes on that assertion. Not linked to the proof that SEA-Forge settles. | `src/workbench/types.ts:1-160`, `src/workbench/ledger.ts:247`, `src/capabilities/workbench.ts:347-362`, `src/server.ts:395-440` **[C]** |
| **Workbench cognitive Case** | `case.open` (desired outcome, unknowns, checks); `criterion.freeze` (hash-bound, deep-frozen; lists `observed` and `unobserved` consequences, and "non-empty unobserved ⇒ settlement is not established"; revision needs human authority); `world.freeze` baseline/candidate by manifest hash; `verification.run` (only checks in the frozen criterion); `case.observe` (LiveVerify); `affordance.field` and `case.derive` (moves, settlement conditions); `experiment.round` (hypothesis, `judgeRound`: improved / neutral / regressed / invalid → retain / discard / escalate; `searchEligibility` blocks on no criterion, no baseline, no isolated execution, no discriminating observer, no budget); `method.*`; `world.settle` (human-only) | Runs checks through `dep.exec` in a `world.fork` that is a **directory copy, "NOT CubeSandbox"**; observation does not go through RealityTrace; settlement is a local human act, not SEA-Forge; `agent.cognitive` may emit `world.settled`, `experiment.round.completed`, `method.accepted` (whether a run can reach it directly is open); UI shows it read-only (`CognitiveFrame.tsx`); no link to Task beyond `workspaceId` | `src/capabilities/cognitive.ts:92-420`, `src/cognitive/{criterion,experiment}.ts`, `src/agents/agentCognitive.ts:10-24` **[C]** |
| **SEA-Forge improvement loop** | contract frozen under a separate OS account, `contract:<sha256>` bound at allow; `improvement.rs` `map_outcomes` (supported / contradicted / unresolved); disposition card; decision classes by blast radius | CLI only; the paired runner is not in `crates/`; loop-1 A/A attempt 2 stopped fail-closed at 55/120; `sea-forge-capability` not connected; no `defer` disposition in code | `recon/R4` §2, §7 **[R]** |
| **RealityTrace observed / ablation** | `observed compare`, `regression`, `capability-delta` (GAIN / NO_GAIN against a control); `ablation/eval` arms and paired studies | Study code in Python, no generic paired or repeatability primitive in the Rust crates; emitter identity recorded but not authenticated (`SignatureCheck` has only `UnsignedOnly`) | `recon/R5` **[R]** |
| **Gauntlet** | §19.4 eight-condition promotion gate; `BlastRadius`; shadow judgment (`model_judgment_observation@v1`), observation-only | No code reference to CEP, RealityTrace or SEA-Forge; RFC-0002 §8.1 names it as case runner, unimplemented; SEA-Forge's Gauntlet executor port has no adapter | `recon/R6` §3, §7 **[R]** |
| **GodSpeed-Agent developmental memory** | five E9 event types incl. `CapabilityUpdated`, `RepetitionPlanned`; I9 gate refuses a capability update unless cited variation evidence resolves to settlements | Python, observer identity a string; scores carry a known confound | `recon/R5` **[R]** |
| **Context Kernel `ContextEffect` calibration** | settlement-backed context-effect calibration | Implemented and tested, no producer anywhere | `recon/R8` **[R]** |
| **DomainForge `evaluate`** | three-valued policy evaluation against a facts file | Cannot evaluate metrics, invariants or transitions; a second evaluator (`FactEnvelope`, authority module) is not wired to `.sea` policies; consumers pin 0.22.0, 0.22.2 and 0.23.0 | `recon/R7` **[R]** |

### 2.3 Governing context and authority (from the SLP work, re-confirmed)

*   Cognate `ActionPolicy` is the one gate; it has no producer action, no producer table, and no per-execution containment record on `main` or any branch read (`recon/R1`) **[R]**. The SLP decisions 13, 14 and 19 remain unbuilt.
*   Cognate `RunStatus` is `running | waiting | completed | failed | cancelled`; **there is no `queued`** (`runtime-api/src/types.ts:134`) **[R]**. SLP decision 6 ("running, waiting or queued") needs restating against this.
*   SEA-Forge `governed_execution_boundary.rs` (`NotAuthoritative`, `SelfAssertedAuthority`) is implemented with tests (T04, T05) **[R]**.
*   SEA-Forge fail-open settlement is **fixed**: `settle_inner` escalates `no_criterion`; the planner refuses no-criterion items; 12-04 stages S0 to S6 closed (`recon/R4` §2) **[R]**.
*   The Landlock "read-back" claimed by the SLP draft is the `restrict_self` status check only (`recon/R4`) **[R]**. Whether that is sufficient for "showing" is for the SLP work to rule.

### 2.4 Presentation surfaces that exist

| Surface | Product | Wired to runtime state? |
| --- | --- | --- |
| Desk: decide / work / conversation / inspector / debugger; navigation frame with gated choices | Horizon | yes **[R]** |
| `EpisodeEvidence.tsx` (FDE evidence) | Horizon | **no**, test harness only **[R]** |
| Cockpit tabs: tasks, workflows, capabilities, automations; `DoneLadder`, `LedgerPanel`, `ReviewCard`, `AuthorityPlane`, `RuntimeStrip`, `ContractBar` | Workbench | yes **[R]** |
| `SettlementCard`, `GovernancePane`, `GovernanceApprovalCard` | Workbench | yes **[C]** |
| `CognitiveFrame` (destination, present, deviation, next move, settlement, authority, search, method, reality) | Workbench | yes, read-only; nothing in the UI invokes experiments **[R]** |
| Disposition card, weekly digest | SEA-Forge CLI | CLI only **[R]** |

Horizon has no notification mechanism and no word for "inconclusive" (nearest: `unsettled`, `unresolved`) **[R]**.

--------------------------------------------------------------------------------

## 3. Gap analysis: missing versus disconnected versus duplicated

### 3.1 Duplicated (one job, several mechanisms)

| Job | Mechanisms doing it | Count |
| --- | --- | --- |
| Judge an outcome against criteria | Workbench `acceptanceReady`; Workbench `criterion.observe` / `judgeRound`; Workbench→SEA-Forge proof settlement; Horizon `expectation.ts` verifiers; SEA-Forge local `settle_inner`; SEA-Forge CEP settle; SEA-Forge `map_outcomes`; RealityTrace `observed compare`; DomainForge `evaluate`; Gauntlet gate; GodSpeed-Agent I9 | 11 |
| Name an outcome | Workbench Task (`ACCEPTED`/`REWORK`), cognitive round (`improved`/`neutral`/`regressed`/`invalid`), Workbench settlement (`settled`/`rejected`/`unsettled`/`refused`/`not-attempted`); SEA-Forge `Accepted`/`Rejected`/`Escalated`; improvement `supported`/`contradicted`/`unresolved`; FDE case-record dispositions (six); RealityTrace classes (`confirmed`, `contradicted`, `observed_undeclared`, `declared_unobserved`, `insufficient`, `absent`) | ≥ 7 vocabularies |
| Declare what is expected | Horizon `ExpectedOutcome`; Workbench proof declaration; Workbench `AcceptanceCriterion`; Workbench `FrozenCriterion`; RealityTrace expectation record; SEA-Forge `Residue.prediction`; SEA-Forge frozen contract | 7 |
| Mean "case" | Horizon local case, Horizon notebook case, SEA-Forge managed case (Horizon via keeper), Workbench cognitive Case, FDE Field Case | 5 |
| Approve | Workbench tool approval gate, SEA-Forge governance approvals, plan review; Horizon approval inbox | 4 |
| Mean "promotion" | changeset, memory, SWE_SEED learning, GodSpeed-Agent capability; SEA-Forge WP-22 saga still present though slated for deletion | 5 |

### 3.2 Disconnected (exists, nothing consumes it)

*   Workbench cognitive Case → spine (no RealityTrace observation, no SEA-Forge settlement).
*   Workbench Task acceptance → spine (proof settlement and acceptance ledger never meet).
*   Horizon `EpisodeEvidence.tsx` → Desk.
*   SEA-Forge `sea-forge-capability` → improvement loop; artifact-IP → anything but the CLI; `assignment.v1.json` → any Rust producer or consumer.
*   Context Kernel `ContextEffect` → any producer; Context Kernel → Workbench and Horizon (SEA-Forge is the only code consumer).
*   Gauntlet → everything.

### 3.3 Missing (no implementation found anywhere)

| Missing | Needed for |
| --- | --- |
| A record of what context a model was shown (Context Receipt) | SLP G4; measurement provenance |
| A per-execution containment showing | SLP G9; evidence-grade measurement |
| A producer-authority table in the runtime | SLP choice 1; an actor must not write facts it is judged on |
| Authenticated emitter identity for RealityTrace ingest | "observation independent of the observed actor" |
| A repeatability / paired primitive outside study scripts | Scenario B, Scenario E |
| An outcome state that means "inconclusive" and is shown as such | Scenario D |
| CEP RFC-0002 on `main`, its case files, and any runner | SLP conformance (Section 6 of the brief) |
| A conformant CEP "evaluation artifact" shape: CEP has none; fields are per profile (`benchmark-result`: `score`, `status`, `metrics`; `reality-gap-answer`: `gap_status`, `missing_evidence`, `confidence`, `limitations`) | Producing conformant artifacts |

### 3.4 Integrity defects found during grounding (the instrument can be gamed)

1.  **The evaluated actor writes its own evidence.** `evidence.record` is agent-granted and closes required non-human acceptance criteria on assertion (§2.2). Human review is the only backstop, and the ledger shows the agent's entry as closing the criterion. **[C]**
2.  **An agent run may emit cognitive outcome facts** (`world.settled`, `experiment.round.completed`, `method.accepted`) through `agent.cognitive`'s allowlist. Whether a model-driven run can reach it is open (R2 Q4). This is the SLP producer-authority class. **[C]** for the allowlist, open for reachability.
3.  **Cognitive verification runs uncontained.** `world.fork` is a directory copy; `verification.run` executes through the ordinary exec dependency. A check result is not independent of the actor that prepared the world. **[C]**
4.  **RealityTrace accepts unsigned emitter claims** and records them as unverified; integrity rests on the hash chain and pinned digests, not on who wrote the event. **[R]**
5.  **The experimenter supplies its own measuring instrument.** `experiment.round` is agent-invokable (not operator-only, `src/server.ts:293` per R10) and takes `applyArgv`, `scoreArgv` and `invariantArgv` from the caller (`src/capabilities/cognitive.ts:361-394`). The criterion is frozen, but the command that produces the score is not part of it, so a caller can pass a scoring command that prints any number and record an `improved` / `retain` round. The round runs in a directory copy, not a contained world. **[C]** This is the brief's "an actor being evaluated must not be able to unilaterally alter the criteria … against which it is evaluated", failing in the one place built for experiments.

**What R10 settled (`recon/R10-frontier-facts.md`) [R]:** no model-driven path starts `agent.cognitive` today (only a system-caller start at `cognitive.ts:106`); `subagent.start` passes an unvalidated agent id and the run-start policy gates only `agent.expert` (SLP decision 9 closes this). `evidence.record` has no production caller other than the UI; only tests record `pass`, so Q4 breaks no production caller. A declared proof is **one argv, cwd and timeout per workspace**, not per Task or criterion; RealityTrace runs it once per run and SEA-Forge settles each consequential invocation against it. Horizon `/desk/case` writes only a local `horizon-cases` record; Horizon cannot open a SEA-Forge keeper case in this tree; two "open case" sources exist with `latestCase` taking precedence; a Horizon case carries no Task or Case Assignment reference.

--------------------------------------------------------------------------------

## 4. Anchored working hypothesis [P]

> GodSpeed already has one evidence spine — expectation declared first, governed execution, observation by RealityTrace, settlement by SEA-Forge — used by Horizon and by Workbench. Make it the only path by which any consequential outcome, productive or experimental, becomes established. Fold the Workbench Task and the cognitive Case into one unit of work whose acceptance criteria are frozen by hash and compiled into the declared expectation; express an experiment as that same unit with a declared comparison, not as a new object; turn every other evaluator into evidence for the spine or delete it; and close the four integrity defects with the SLP mechanisms already decided. Horizon keeps the operator's intention, decision and settlement review; Workbench keeps execution and diagnostic depth; CEP is an export, never a storage format.

### 4.1 Credible alternatives to stress-test (Goldfish input, not yet ranked)

| Alternative | Preserves | Connects / extends | Removes | Creates | Main risk |
| --- | --- | --- | --- | --- | --- |
| **A. Spine-first convergence** (the hypothesis) | spine, Task Contract, cognitive criterion/lineage/experiment code, SEA-Forge settlement | Task acceptance → frozen criterion → declared expectation; cognitive checks → RealityTrace contained runs; experiments → spine episodes | `acceptanceReady` as an outcome decider; agent-written pass evidence; local `world.settle` as settlement (kept as the human disposition only); WP-22 saga; duplicate outcome vocabularies at the UI | possibly one mapping table from spine outcomes to the UI status ladder | migration of existing Tasks; proof declaration must cover more than one exit-code check |
| **B. Cognitive Case becomes the unit** | cognitive Case; spine | Task Contract becomes the Case's governing section | Task board lifecycle | none | Task is what people use daily; the cognitive model is read-only in the UI today |
| **C. Connect only** | everything | adapters from each island to RealityTrace | nothing | adapters | adds code; leaves 11 evaluators and 7 vocabularies; does not satisfy "smaller total architecture" |
| **D. SEA-Forge case records as the only state** | SEA-Forge FDE case records | Horizon and Workbench become views over them | product-local case and task state | a read model in each product | biggest migration; Workbench loses standalone use without SEA-Forge |
| **E. Gauntlet as the experiment engine** | Gauntlet gate, shadow judgment | RFC-0002 §8.1 runner | Workbench `experiment.round` | adapters | makes Gauntlet an intermediary for evaluation; zero integration today |

--------------------------------------------------------------------------------

## 5. Design tree (for the grilling rounds)

```text
Q0 integration shape                                   SETTLED (yes)
Q1 unit of work: Task + cognitive Case → one object?
 ├─ Q3 experiment = unit + declared comparison? ─┬─ Q20 where repeatability lives (runner)
 │                                                └─ Q21 developmental progression: who judges "improved"
 ├─ Q22 Task migration and deletion order
 └─ Q23 Horizon case ↔ SEA-Forge case ↔ Workbench unit
Q2 one settlement authority (SEA-Forge on RealityTrace evidence)?
 ├─ Q24 the outcome ladder the UI shows (incl. inconclusive)   ← also needs Q4, Q8
 └─ Q25 what human review means after Q2
Q4 actor-written evidence is a claim, never closes a criterion?
Q5 evidence-grade measurement requires effective containment (extend SLP G9)?
Q6 first vertical slice: Workbench only (restated for the combined slice)?
Q7 CEP is an export projection only; CEP-core leakage handled as a separate standards note?
Q8  one surface contract, in the existing shared design-system package?
 ├─ Q26 conversation projections (assertion / observation / decision classes)  ← needs Q4
 └─ Q27 capability custom renderers, if ever
Q9  one reference: owner-qualified, live or revision-pinned?
 └─ Q28 progressive formalisation into DomainForge
Q10 attention: agents propose, only the operator's own act moves the operator's focus?
Q11 capabilities contribute representations and interactions declaratively only?
Q12 one pane host; Flow and Freeform are arrangements of the same placements; Viewer is renderer dispatch?
 └─ Q29 Freeform library choice and timing
Q13 product split: Horizon navigates and judges across cases; Workbench constructs, executes and experiments?
```

Round 1 asked Q1, Q2, Q4, Q5, Q6, Q7. Round 2 adds Brief B's frontier: Q8 to Q13.

--------------------------------------------------------------------------------

## 5b. Brief B grounding: the cognitive environment

Sources: `recon/R11` (Horizon), `recon/R12` (Workbench), `recon/R13` (shared substrate, DomainForge, canon).

### What exists

| Mechanism | Horizon | Workbench | Shared (Cognate) |
| --- | --- | --- | --- |
| Semantic surface grammar | `horizon.surface/3`, closed, 15 block kinds (`src/ui/surface2/grammar.ts:352-369`, `SurfaceV2` :711); agent panel door `POST /agent/panels` with 7 tools; panel board and question states. Panels store only 4 item kinds (`panel-blocks.ts:77`); `view.focus` and `view.place` return ok and do nothing (`panels-model.ts:306-320`); panels render only in Conversation **[R]** | `Surface` (`src/cognitive/surface.ts:9`), 7 blocks, data-only, validated (:85); envelope with intent, purpose, provenance, case relation, conditional lifetime; created only by server functions (`surfaceFor`, preflight); `surface.compose` described-only **[R]** | none. Seven block names overlap with different fields (callout tone `warning`/`danger` vs `warn`/`fail`) **[R]** |
| References | `semantic:` prefix (`grammar.ts:117`); `SemanticRef` `ns::name` (`domain/operational.ts:26`); note links `[[kind:ref]]` over six kinds | `SemanticRef`, `FocusRef` | kernel-api `SemanticRef` object; runtime-api `namespace::name` string **[R]** |
| Attention | `attention.ts` (interruption, local pins); 5 WebMCP read/propose tools; no agent tool changes operator focus **[R]** | `focus.ts` human-only shared-focus functions (`acceptCandidate`, `pinFocus`… throw unless `actorKind === "user"`) — **called by nothing**; `keyboardFocus` never set, `pinned` hard-coded `[]` (`App.tsx:4579`) **[R]** | — |
| Composer | `.sea` model and the 12-05 design (approved) put it at the bottom of the centre, expanding into the conversation; compact/expanded/pinned states not implemented **[R]** | fixed composer **[R]** | — |
| Conversation | chronological; panels inline | tool-call grouping **[R]**; no assertion/observation/decision classes in either | — |
| Viewer | inspector, preview; no markdown, code or PDF renderer **[R]** | browser (one controller, handoff, inspect, annotate), terminal and browser docks loaded lazily, inspector, minimal custom markdown, code view **[R]** | `cognate-artifacts`: content-addressed bytes, tenant and reader checks **[R]** |
| Workspace (Flow / Freeform) | notes with revisions; no canvas, whiteboard, walkthrough, split pane or role switching **[R]** | none **[R]** | — |
| Capability contributions | — | bundles contribute tools, skills, harness patches (instructions and toolsets), MCP servers; content-addressed versions, size limits, `conflicts` and `owns` enforced, `complements` declared only; **no renderers, projections, WebMCP tools or interactions**; `capability.panel` `FragmentSlot` has no production registration (branch growth on `feat/capability-runtime-t4a`) **[R]** | — |
| Design system and build | `cognate-ui-astryx` tokens, hand-built SVG charts; `Bun.build`, minified ESM, no code splitting **[R]** | `cognate-ui-astryx` for CSS only, 45 hand-written icons, hand-built SVG **[R]** | `cognate-ui-astryx` declared by both, used for CSS only; both pin Cognate 0.12.0 against `main` 0.13.0; `cognate-react` used by Workbench only **[R]** |
| Formalisation | — | — | DomainForge: CALM, RDF, SBVR and about 22 projections, semantic-pack diff, world-ref digests; no canvas, no Mermaid, no prose-to-`.sea` path; LSP is a separate repository **[R]** |

### Defect 6: an agent principal can move the operator's attention **[C]**

`ui.request` with `op: "focus"` and `ui.focus.publish` write the shared focus store with no actor or run check (`src/capabilities/cognitive.ts:311-333`). Both are in the granted list (`src/server.ts:293`) and not operator-only, so an agent principal passes the policy. `CognitiveFrame` adopts the server focus every 600 ms (`src/ui/CognitiveFrame.tsx:124-146`). The model's own tool loop does not expose the focus operation (`agentCoding.ts:246-250`, R12), but the WebMCP `ui_focus` tool reaches it (R12). The human-only functions in `src/workbench/focus.ts` that should govern this are not called by anything. This fails Brief B's "attentional sovereignty" in the same way defect 1 fails "the actor does not write its own evidence": the rule exists in code and is not on the path.

### Brief B in one paragraph [I]

Unlike Brief A, Brief B is about half convergence and half real gap. Convergence: two surface grammars, four reference spellings, two attention models, and a design-system package both products already declare but use only for CSS. Real gap: no pane hosting, no Flow or Freeform arrangement, no Viewer dispatch beyond Workbench's docks, no capability-contributed representations, no elastic composer, and no rendering distinction between assertion, observation and decision. The smallest coherent move is a shared contract and renderer set in the existing Cognate design-system package, one reference shape, one attention rule, and one pane host. Flow, Freeform and Viewer would be roles of that host, not three applications.

## 6. Facts still to establish (the lead's job, not the owner's)

*Rows 1 to 4 were answered by `recon/R10` on 2026-12-07; see the paragraph after defect 5 in §3.4. Kept here as the record of what was asked.*

| Fact | Blocks |
| --- | --- |
| Can a model-driven run reach `agent.cognitive` and emit `world.settled`? | the severity of defect 2 |
| Does any production caller rely on agent principals calling `evidence.record`? | Q4's migration |
| What `workspace.proof.declare` can express beyond one argv and exit code | Q1 (whether acceptance can compile into it) |
| What Horizon `/desk/case` writes (local store vs SEA-Forge keeper) | Q11 |
| ~~Unmerged convergence branches~~ Settled by `recon/R9` **[R]**: `integration/cognitiveos-108`, t1b, rlm-dispatch-intent and assignment-controls are merged or superseded; the 122/Gauntlet branches are stale. Still unmerged and relevant: Cognate `feat/wp23-verified-assignment-start` (assigned starts through verified SEA-Forge delegation; bears on Q11), Workbench `feat/t1a-workbench-egress-receipt`, the rest of Cognate `feat/t1a-cognate-review-closure`. **Uncommitted work to preserve:** `_wt/cwb-t4b` (authority-index fold: `authorityFold.ts`, `authorityIndex.ts`, `reducer.ts`) and `_wt/cog-os/t3-workbench` (10 evidence files). None changes the lifecycle picture in §2. | Q11 |
| Metabolization definition conflict (glossary "≥ 3 settlements" vs math layer "r ≥ 0.70") | Q9; owner ruling later |
