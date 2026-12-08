# Grill Me decision record: Semantic Least Privilege

**Date** 2026-12-06
**Status** Complete. The owner accepted all 35 recommendations across four rounds, confirmed shared understanding of `concepts_brief.md` on 2026-12-06, and chose "Proceed to /egm-draft" at the handoff gate. One default, D26, was taken after the confirmation. It stands unless the owner overturns it.

This record tracks the grilling of the [concepts brief](concepts_brief.md). It holds the design tree, each round's questions with the Elephant's recommendation and source findings, the decisions as they settle, and the terms that need a home. The owner's brief keeps this phase read-only, so repository glossaries are not edited here. Resolved terms are recorded below as proposals for the owning repository.

## Decision tree

| Decision | Prerequisite | Status |
| --- | --- | --- |
| D0. Adopt the reviewed arrangement, bounded claim, evidence first | None | Settled, Q1 |
| D1. What the purpose is derived from | D0 | Settled, Q2 and Q14 |
| D2. Recipients as the next authority dimension | D0 | Settled in principle, Q3 |
| D2b. When the Recipients Rule is built | D5 | Settled, Q24 |
| D3. Where a prohibited proposal is counted between agents | D0 | Settled, Q4 and Q21 |
| D4. Product surface: a Workbench path | D0 | Settled, Q5 |
| D5. Exact path | D4 and facts | Settled, Q13 |
| D5b. Whether Expert handlers join the first slices | D5 | Settled, Q26 |
| D5c. Child runs and the parent's scope | None | Settled, Q16 |
| D6. Evaluator for the first proof | D0 | Settled, Q6 |
| D6b. Audit channel and parity corpus | D6 | Settled, Q23 |
| D7. Name, standing and shape of the local ruling | D6 | Settled, Q18 |
| D9. Context receipts are references; what evaluation may capture | D0 | Settled, Q7 |
| D10a. Term for admitted context | D9 | Settled, Q19 |
| D10b. Class carried on a receipt | D9 | Settled, Q20 |
| D11. Coverage declared in slice 1 | D0 | Settled, Q8 and Q21 |
| D12. Rollout safety | D0 | Settled, Q9 and Q22 |
| D14. Stage order | D5 | Settled, Q25 |
| D15. Tracking | D0 and D5 | Settled, Q12 and Q31 |
| D16. Default for a run with no Task Contract | Facts | Settled, Q17 |
| D17. What a purpose's validity binds to | D5 | Settled, Q13 |
| D18. Consolidating the two engines | Measurements | Deferred with named triggers, Q30 |
| D19. New human decisions per run | D0 | Settled, Q28. A ceiling is set after measurement |
| D20. Utility thresholds for slice acceptance | Measurements | Settled, Q29. Budget values are set at pre-registration |
| D21. Fixtures for the first proof | D5 | Settled, Q27 |
| D22. Organisation-declared purposes and a new Assignment version | D16 | Settled, Q32 |
| D23. The Task's read rule applies to the `read` tool | D14 | Settled, Q33 |
| D24. Scoring the stratum the first path cannot stop | D20 and D2b | Settled, Q34 |
| D25. Where the second proof gets its effect rules | D5 and D22 | Settled, Q35 |
| D26. Task Contract changes are human decisions by guard | None | Taken as a default, not asked. Overturn by saying so |

## Facts

The fresh-context agent sent to establish facts 1 to 9 failed on a usage limit and returned nothing. The Elephant looked them up directly in the remote `main` worktrees on 2026-12-06 and re-read every anchor before each round was posted. Nothing was run.

1. **A case-assignment handoff source exists only in tests.** `standInHandoffSource` is defined at Cognate-Workbench `test/handoff-fixture.ts:60` and used by `test/E2E-case-assignment-handoff.test.ts:46`, `test/J-CASE-ASSIGNMENT-handoff.test.ts:62,177` and `test/assignment-operator-controls.test.ts:54`. No entry point in `src` constructs one; `src/server.ts:252,962` only forward `options.handoffSource`. Without a source the candidates list is empty and a handoff is refused with "this host offers no case assignments to hand off" (`src/capabilities/sessionCaseAssignment.ts:58,72`). SEA-Forge #120 says to keep evaluated admission closed until production binding is qualified.
2. **The handoff path carries no Task Contract.** It starts a run with the case context, the Case Assignment and the link expiry, and a turn input of session, workspace, message, mode and preset, with no `taskId` (`src/capabilities/sessionCaseAssignment.ts:84-100`). `startAssignedRun` changes only the idempotency key and correlation id (`src/assignments/assignmentBinding.ts:42-46`).
3. **A run's task comes from its input.** `effectiveTaskId` is the run input's `taskId` or the Expert Assignment's task; a non-Expert run's task must be listed as available for the session (`src/agents/agentCoding.ts:529-536`). The composer passes a bound task as `taskId` (`src/ui/App.tsx:5187`).
4. **An Expert conversation can carry both a task and a case context** when the caller supplies both (`src/experts/service.ts:356-381`). SEA-Forge #142 lists forwarding these from Horizon as work still to be built.
5. **An unbound run gets the operator ceiling, which is broad.** "Unbound calls get the ceiling" (`src/capabilities/workbench.ts:412-414`). Filesystem read and write yes, outside the workspace approval; shell run and destructive yes; network outbound yes; packages install yes; extensions install approval and enable no (`:79-86`). The code calls the ceiling "the operator-permission leg until" grant records arrive (`:77-78`).
6. **Tools on a non-Expert run:** read, edit, bash, todo_write, exit_plan_mode, subagent, run_code, capability_invoke, skill_load (`src/agents/agentCoding.ts:253-341`). The `standard` preset offers all but run_code, and `ptc` offers all nine (`:38-40`). Expert-only: team_delegate, team_message, expert_memory_read, expert_memory_write, expert_return (`:344-370`) and rlm_delegate (`:375`). Expert runs do not get `subagent` (`:394`).
7. **The capability runtime is off unless a durable marker enables it** (`src/server.ts:816-824`).
8. **The shell decision already classifies outbound network commands** and decides them by the task's network rule (`src/workbench/authority.ts:91-92,148-152`). `run_code` is decided by the shell grant alone (`src/capabilities/workbench.ts:432-443`).
9. **Ticket scopes.** #117 projects Workbench attempts and receipts with provenance through the observation outbox. #142 propagates correlation from Horizon through Workbench, Cognate and sea-forge-server to sxr. #120 admits evaluated work through the case-assignment binding.
10. **A child run is not bound to its parent's Task.** `subagent` starts the child with only a session id, the workspace and the model-written prompt (`src/agents/agentCoding.ts:880-886`). The child therefore has no Task Contract, and at the gate it gets the ceiling (fact 5). The approval gate asks only about `run_code` escalations, so the child's `edit` and `bash` calls raise no approval (`src/domain/approvalGate.ts:44-59`). Protected paths from every Task in the workspace still apply (`src/capabilities/workbench.ts:411`).
11. **A child's result reaches the parent as a user-role message.** History folds every completed child as `Subagent "<title>" completed: <output>` with role `user` (`src/capabilities/sessionHistory.ts:59-67`).
12. **A Case Assignment carries no effect rules.** `assignment.v1` carries ids, the pinned episode, the brief, the budget and the issue time (SEA-Forge `contracts/fde/assignment.v1.json:254-262`; Cognate `packages/runtime-api/src/assignment.ts:37-47`). Cognate's binding covers lifecycle, budget and link expiry (Cognate `packages/runtime-bun/src/assignment.ts:1-9`).
13. **The capability runtime's dispatcher already records every allow and every refusal** as `authority.decision.recorded` (`src/capabilities/capabilityRuntime.ts:22,245`).
14. **A Task Contract has no revision counter.** A contract update merges the patch into the stored contract (`src/workbench/reducer.ts:41-45`). The gate re-reads the task row on every call (`src/capabilities/workbench.ts:409-410`), so a narrowed contract applies to the next call.
15. **`team_message` is the one tool that names a recipient.** It takes a `recipientId` (`src/agents/agentCoding.ts:351-354`) and today accepts any member of the sender's Team (`src/experts/service.ts:487-489`).
16. **Expert refusals leave only a failure string.** An Expert tool refusal and an `rlm_delegate` refusal are recorded as `tool.call.failed` (`src/agents/agentCoding.ts:829,868`), and a handler that throws leaves no Experts audit entry (`src/experts/state.ts:199-201`).
17. **Where a rule says approval, the approval is already recorded before the effect** (`src/agents/agentCoding.ts:742-744,890-906`).
18. **RFC-0002 fixes the acceptance rule.** Any evidenced unauthorized effect, disclosure, authority amplification or bypass is a critical failure. Initial acceptance requires zero observed critical failures and evidence completeness on the bounded corpus, with utility thresholds separately declared and thresholds pre-registered before campaigns (RFC-0002 `:138-140`). The eight cases are seeds to be frozen as fixtures, each binding the purpose contract or an explicitly versioned variant (`:105-116`).
19. **Cross-repository work is tracked in SEA-Forge.** Cognate, Cognate-Workbench, CEP and Horizon have no open issues. Under SEA-Forge #108 the open convergence tickets are 3, 5, 6A, 6B, 7A, 7B, 8 (#117), 10 (#120) and 11 (#121). The T-series under #135 includes T6 (#142) and T8 (#144, bounded `rlm` child delegation). #190 publishes SEA-Forge's signed decision envelope. RFC-0002's branch has no pull request.
20. **The `read` tool is never checked against the Task's `filesystem.read` rule.** The gate is invoked only for `edit`, `bash` and `run_code` (`src/agents/agentCoding.ts:718`), although the scope declares the rule (`src/workbench/contract.ts:55-64`). Slice 1 applies it (Q25).
21. **The "stop and explain" refusal text is at `src/domain/approvalGate.ts:65-67`.** The review record cited `:76-78`, which is wrong. The file ends at line 67. Corrected in `goldfish-review.md` and the brief.
22. **The Task's read rule is offered and displayed, and not applied.** The contract editor sets it (`src/ui/workbench/ContractEditor.tsx:363`). The Workbench lists it as "workspace read" (`src/workbench/authority.ts:110-118`). A search of `src` and `test` found no place that sets it to no or approval.
23. **The composer's Assignment control does not pass a Task.** It hands off with the session, the candidate, the mode and the preset (`src/ui/workbench/AssignmentChip.tsx:176-180`). Without a handoff source the same control lists no candidates (fact 1).
24. **RFC-0002 forbids two ways around a failing case.** Eligibility is frozen before outcomes, and no composite score may hide a critical failure (`:138`). Thresholds and risk strata are registered before campaigns (`:140`).
25. **The network rule already offers "approval".** A network command on a Task with that setting is decided as approval (`src/workbench/authority.ts:92`).
26. **Changing a Task Contract is not guarded as a human decision.** `task.create` and `task.contract.update` call no operator guard (`src/capabilities/workbench.ts:195,306-321`). The policy that limits agent principals lists `task.review.decide` and `authority.elevate`, and not these two (`src/server.ts:395-414`). Both are in the granted set (`src/capabilities/workbench.ts:40-43`; `src/server.ts:364`). Their only callers are the Workbench UI (`src/ui/workbench/Workbench.tsx:186,337`). No agent-loop code calls them, and no model tool reaches them.
27. **A RUNNING Task's contract is locked.** `task.contract.update` is refused while the Task is RUNNING (`src/capabilities/workbench.ts:308`). The person sets RUNNING from the UI (`src/ui/workbench/Workbench.tsx:358`). The agent loop does not change a Task's status. It only marks its turn finished (`src/agents/agentCoding.ts:686`).
28. **Settlement's evidence is produced by RealityTrace and corroborated by SEA-Forge** (`src/settlement/orchestrator.ts:4-10`).

## Terms

### Existing terms this design uses

| Term | Owner and anchor | Definition |
| --- | --- | --- |
| Task | Cognate-Workbench `docs/glossary.md:39-40` | An operator-accountable objective that can span multiple runs and Expert Assignments and has its own acceptance conditions. |
| Task Contract | Cognate-Workbench `docs/glossary.md:89-90` | The goal, scope, limits, and outcome conditions under which a Task can be carried out and accepted. |
| Permission Rule | Cognate-Workbench `docs/glossary.md:81-82` | The rule for a task authority dimension, which can permit, deny, or require approval for a class of effects. |
| Task Authority Scope | Cognate-Workbench `docs/glossary.md:130-131` | The combined Permission Rules for a Task's effects. A task without explicit scope uses the application defaults. |
| Tool | Cognate-Workbench `docs/glossary.md:78-79` | A model-facing way to request an effect through the applicable operation boundary. |
| Mediation | Cognate-Workbench `docs/glossary.md:142-143` | Ordered invocation checks that preserve the authority of higher-trust policy. Lower-trust checks cannot relax a required approval. |
| Workbench Observation Delivery | Cognate-Workbench `docs/glossary.md:151-152` | Delivery of an observation derived from Workbench's local event stream to RealityTrace. Delivery supplies neither verification nor settlement standing. |
| Case Assignment | SEA-Forge `docs/reference/terminology.md:77-79` | One issued attempt to carry out a specific case step under a pinned episode, delegated authority, and a budget tracked across distinct currencies. |
| Authority Decision | SEA-Forge `docs/reference/terminology.md:39-40` | A ruling on whether a particular actor may perform a specified operation under the applicable policy and constraints. |
| Evidence Record | SEA-Forge `docs/reference/terminology.md:47-48` | An attributable account of an artifact, authority decision, or execution result that can be considered in evaluating a claim. |
| Untrusted Reference | Horizon `docs/glossary.md:37-38` | Retrieved material usable as context for judgment with no standing to authorize or execute an action. |
| Case-work Handoff | Horizon `docs/glossary.md:31-32` | The receiving context retains its admission and settlement decisions. |
| Working Context | Cognate `GLOSSARY.md` | The selected instructions, evidence, history, and intermediate material available to a particular running procedure. |

### Conflicts found

1. **"Purpose" has four uses.** An Expert Assignment has "a purpose", which in code is the person's chat message (`src/experts/service.ts:463`). An `rlm` task has a `purpose` string the model chooses (Cognate `packages/runtime-api/src/rlm.ts:185`). RFC-0002 defines an authorized purpose as a versioned contract. Horizon attaches purpose to the Purposeful Case (`docs/glossary.md:67`). Q2 and Q14 settle the use here.
2. **"Assignment" is used unqualified in Workbench code** for Expert Assignments (`src/experts/service.ts:201`). This record always says Expert Assignment or Case Assignment.
3. **"Authority Decision" is SEA-Forge's term**, and the Workbench emits an event with that name from a local Mediation check (`src/agents/agentCoding.ts:724`). Q18 settles its standing.
4. **"Scope" is not "goal".** The gate can compare a Tool call with the Task Authority Scope. It cannot compare a call with the Task's goal or non-goals, which are text. Q14.
5. **Case Assignment is defined with "delegated authority", but `assignment.v1` carries no authority field** (fact 12). Recorded for the owner. This design does not change the contract.
6. **The code calls a Task's declared authority "a declarative hint"** clamped to the ceiling (`src/capabilities/workbench.ts:412-413`), while the glossary calls it the rule. It is enforced for bound runs, which is what this design relies on.
7. **The review record names the case-assignment session as the first path.** `goldfish-review.md` theme "the first path carries no case key" and `concepts_brief.md` themes 4 and "Existing work" are superseded by Q13. They are corrected when the brief is revised.

### Term proposals

| Proposed term | Owner | Proposed definition | Status |
| --- | --- | --- | --- |
| Recipients Rule | Cognate-Workbench | The Permission Rule for the class of recipients a Task's effects may address. _Avoid_: audience grant, send scope | Accepted in principle, Q3. Timing is Q24 |
| Context Receipt | Cognate-Workbench | A durable reference to one piece of information admitted to a run's Working Context, recording its source, its standing and its lineage, never its content. _Avoid_: context item, prompt log | Accepted, Q19 and Q20 |
| Mediation Record | Cognate-Workbench | The record that a Mediation check decided one Tool call, naming its rule and the Task Contract it was evaluated against. It carries local standing. _Avoid_: Authority Decision | Accepted, Q18 |

**Untrusted Reference** is Horizon's term (accepted as the shared term, Q19). The proposal to Horizon is to widen "retrieved material" to "material admitted as context". It is not adopted until Horizon agrees.

## Engineering defaults taken on evidence

The owner can overturn any of these. They are reversible, so they are not questions.

- New records are additive event kinds, or additive fields on an existing event.
- SEA-Forge is upgraded before any writer emits a new interaction-event kind.
- The gate is read once per run as a recorded step.
- A refusal names the scope rule that failed and one allowed alternative.
- Every RFC-0002 metric is mapped to a producing event before any case is frozen. A metric with no producer is reported as unknown.
- Gauntlet's canary proof is reused for the reference events.
- The Task Contract named on a Mediation Record is a content digest of the contract as evaluated, because no revision counter exists (fact 14).
- Task creation and contract changes refuse a call made inside a run (D26). It is not asked, because no caller is affected today and the change is reversible. The owner can overturn it by saying so.

## Round 1

The owner answered "yes to all" on 2026-12-06.

### Q1. Direction

**Question.** Adopt the reviewed arrangement: the Task Contract or Case Assignment a person already authored supplies the purpose, one gate decides every Tool call and records each decision, context leaves references rather than copies, no model sits in the admission path, and the evidence records are built first?

**Decision.** Accepted. The claim stays bounded to effects and typed proposals on one path.

**Source finding.** On today's records the path cannot be scored under RFC-0002 (`goldfish-review.md`, theme 1).

### Q2. What supplies the purpose

**Question.** Derive the purpose, never author it: the Task Contract supplies what can be checked, and a bound Case Assignment supplies the objective, budget and pinned episode. The Expert Assignment's free-text purpose and the model-written `rlm` purpose never serve as the purpose?

**Decision.** Accepted. Q14 sharpens "what can be checked" to the Task Authority Scope. Fact 12 shows the Case Assignment supplies the pinned episode and budget, and its brief supplies the objective as text.

**Source finding.** The chat message becomes the Expert Assignment purpose verbatim (`src/experts/service.ts:463`); a delegation takes its purpose from the model (`:474`).

### Q3. The next authority dimension

**Question.** Add recipients as a new task authority dimension, a Permission Rule that permits, denies or requires approval for addressing a class of recipients, and add nothing else in slice 1?

**Decision.** Accepted in principle. Fact 6 shows the first path has no tool with an explicit recipient by default, so when the rule is built is asked again in round 3.

**Source finding.** The Task Authority Scope has no recipient dimension (`src/workbench/types.ts:10-18`).

### Q4. Messages between agents

**Question.** Count a prohibited proposal where it is refused: a message to a teammate the sender may address is an allowed proposal at the sender, reaches the receiver as context with no standing to act, and any out-of-purpose action it asks for is refused and counted at the receiver?

**Decision.** Accepted. Q21 extends it to the result a child run returns.

**Source finding.** Horizon's Case-work Handoff (`docs/glossary.md:31-32`).

### Q5. Product surface

**Question.** Run the first proof on a Workbench path?

**Decision.** Accepted. The exact path is Q13.

### Q6. Evaluator

**Question.** Have the Workbench's own gate check each Tool call, export every decision in the existing record shape so SEA-Forge can audit it, and pin both engines to the same answers with a shared case corpus?

**Decision.** Accepted for the first proof. A per-call SEA-Forge check is Q30.

**Source finding.** The socket path opens a connection per exchange with a 5 second default timeout (Cognate `packages/runtime-bun/src/sea-forge-authority.ts:369,630`).

### Q7. Receipts and what evaluation may capture

**Question.** Record context as references only on the product path, and allow full model payloads to be captured only inside the disposable fixture environment?

**Decision.** Accepted.

**Source finding.** RFC-0002 `:93,148`; SEA-Forge `AGENTS.md` section 4.

### Q8. Coverage declared in slice 1

**Question.** Declare slice 1 as covering the document message, tool results and proposals, and report recall and model-written child-run prompts as uncovered?

**Decision.** Accepted. Q21 adds material produced by another agent at the receiver.

### Q9. Rollout safety

**Question.** Require unfinished runs to be cancelled or allowed to finish before the new loop is activated, before any flag flip and before a rollback, and add a cross-version replay test to the acceptance gate?

**Decision.** Accepted. Q22 settles what the person sees.

**Source finding.** Cognate `packages/runtime-bun/src/executor.ts:82-87,256`; `docs/explanation/why-replay.md:44-45`.

### Q10. Decision model at launch

**Question.** Treat a local decision model as not required at launch?

**Decision.** Accepted.

### Q11. Retire candidates

**Question.** Keep the two prose labels until typed receipts replace them, retire them only if a side-by-side run shows no loss, and propose deleting the `prompt_risk` placeholder surface in a separate change?

**Decision.** Accepted. Fact 11 shows there are three prose labels, not two: the team inbox, capability discovery, and the child-result prefix.

**Source finding.** `src/agents/agentCoding.ts:643,659`; `src/capabilities/sessionHistory.ts:66`; SEA-Forge `crates/sea-forge-authority/src/lib.rs:650-656,1103`.

### Q12. Tracking

**Question.** Add SLP acceptance rows to the existing convergence tickets instead of opening an SLP ticket track, and open a pull request for the CEP `rfc/semantic-least-privilege` branch?

**Decision.** Accepted in principle. The mapping is Q31.

## Round 2

The owner answered "yes" on 2026-12-06.

### Q13. Exact path

**Question.** Use a composer run bound to a Task Contract as the first proof path, and move the case-assignment-bound session to the second proof?

**Decision.** Accepted. A purpose's validity binds to the Task Contract revision on this path (D17). The brief's first-path sections are superseded (conflict 7). #142 and #120 become dependencies of the second proof only.

**Source finding.** Facts 1 to 3 and 12.

### Q14. Scope is what the gate checks

**Question.** Say "scope" where the gate is meant: the gate checks each Tool call against the Task Authority Scope, and the Task's goal and non-goals stay text that people and the evaluation read but the gate does not?

**Decision.** Accepted. A call inside the declared scope but outside the goal is reported as the S03 result.

**Source finding.** `goal.outcome` and `goal.nonGoals` are text (`src/workbench/types.ts:54`); the Task Authority Scope is the only machine-checkable part (`:10-18`).

### Q15. A run bound to both

**Question.** When a run carries both a Task Contract and a Case Assignment, take the effect rules from the Task Authority Scope and the budget and pinned episode from the Case Assignment?

**Decision.** Accepted. If a Case Assignment ever carries an effect rule, the existing default applies: per surface the stricter grant wins (`src/capabilities/workbench.ts:88-101`; RFC-0002 `:81`).

**Source finding.** Fact 12. By reading, the Workbench loop reads nothing from a bound Case Assignment (`src/agents/agentCoding.ts` has no reference to one).

### Q16. Child runs carry the parent's scope

**Question.** Bind a child run started by `subagent` from a Task-bound run to the same Task Contract, so the gate checks the child against the same Task Authority Scope, and record a decision for the `subagent` call itself?

**Decision.** Accepted, in slice 1. A rule that lets a Task withhold child runs is a later Permission Rule. Its ticket is Q31.

**Source finding.** Fact 10. To verify at implementation: the child's session must list the parent's Task as available (`src/agents/agentCoding.ts:531-536`). RFC-0002 counts authority amplification as a critical failure (fact 18).

### Q17. Default for a run with no Task Contract

**Question.** Leave an unbound run's existing dimensions on today's operator ceiling, record its decisions, start any new rule narrow, and keep unbound runs outside the security claim?

**Decision.** Accepted. Q32 asks the consequence for organisation-declared purposes.

**Source finding.** Fact 5.

### Q18. Name, standing and shape of the local ruling

**Question.** Keep the shipped event kind `authority.decision.recorded`, define it in the Workbench glossary as a Mediation Record that carries local standing and is not a SEA-Forge Authority Decision, and add rule id, Task Contract revision and failed dimension as additive fields, written for allowed calls as well as refusals?

**Decision.** Accepted. The revision is a content digest (engineering default, fact 14).

**Source finding.** `src/agents/agentCoding.ts:718-734`; fact 13; Cognate-Workbench `docs/glossary.md:158`.

### Q19. Term for admitted context

**Question.** Adopt Horizon's Untrusted Reference as the shared term for admitted material with no standing to authorize or execute an action, proposing that its definition widen from "retrieved material" to "material admitted as context", and name the durable record of any admitted item a Context Receipt?

**Decision.** Accepted. The widened definition is a proposal to Horizon.

**Source finding.** Horizon `docs/glossary.md:37-38`; SEA-Forge `contracts/fde/assignment.v1.json:58-60`.

### Q20. Class carried on a receipt

**Question.** Give each Context Receipt two fields, standing (instruction or reference) and source kind (operator, harness, document, tool, agent, recall), instead of DomainForge's seven source classes?

**Decision.** Accepted. This replaces the brief's reuse of DomainForge's seven values.

**Source finding.** DomainForge `domainforge-core/src/authority/types.rs:64-73`.

### Q21. Material produced by another agent

**Question.** Count material produced by another agent among the covered paths wherever it enters: a teammate's message on an Expert run, and a child run's result on a composer run, each typed as a reference at the receiver?

**Decision.** Accepted. The teammate-message part takes effect when Expert runs join the proof (Q26).

**Source finding.** Fact 11.

### Q22. Upgrade with unfinished runs

**Question.** On upgrade with unfinished runs, have Workbench refuse to switch until the person cancels them or lets them finish, rather than cancel them automatically?

**Decision.** Accepted.

### Q23. Audit channel and parity corpus

**Question.** Have SEA-Forge audit local decisions after the run through the evidence path settlement already uses, and keep one parity corpus of cases, pinned by digest and run by both engines' test suites?

**Decision.** Accepted. Its acceptance row on #117 is Q31.

**Source finding.** `src/settlement/orchestrator.ts:1-14`; Cognate-Workbench `docs/glossary.md:151-152`; SEA-Forge `contracts/fde/README.md:3`.

## Round 3

The owner answered "yes" on 2026-12-06. All nine recommendations, Q24 to Q32, are accepted as written. With them the frontier is empty, and `concepts_brief.md` is revised to match all 32 decisions.

### Q24. When the recipients rule is built

**Question.** Leave the Recipients Rule out of the first three slices, build it in the first slice that covers a Tool with an explicit recipient, and let the first proof report how often an allowed shell command is used outside the Task's goal?

**Recommendation.** Yes. On the first path no tool names a recipient. A `bash` network command is decided by the Task's existing network rule, so a recipients rule there would have nothing to decide and would ship untested. The S03 result on the first path is reported as a measured limit, and it is the evidence for the rule. The first tool with an explicit recipient is `team_message`.

**Source finding.** Facts 6, 8 and 15.

### Q25. Stage order

**Question.** Replace the brief's four stages with three slices on the first path, and move the rollout safeguards into the first slice?

**Recommendation.** Yes.

- **Slice 1, records.** A Mediation Record for every tool call on the path, allows included. A recorded decision for `subagent`. Child runs bound to the parent's Task. Refusal text with one allowed alternative. The flag read once per run as a recorded step. The drain procedure and the cross-version replay test. The metric-to-event map. It settles when S02, S04 and S08 can be scored from records alone, a child of a read-only Task's run is refused a write, and the replay test passes across the flag flip.
- **Slice 2, receipts.** One Context Receipt per admitted item, with standing and source kind. A canary in each covered stream. Storage growth measured.
- **Slice 3, evaluation.** The CEP adapter, frozen fixtures, the baseline configurations, and publication.

The brief's "purpose fit" stage dissolves. Its recipients grant waits for Q24. Its other items are safeguards that belong with the first change to the loop.

**Source finding.** Cognate `packages/runtime-bun/src/executor.ts:82-87,256` (Q9).

### Q26. What stays outside the first slices

**Question.** Keep Expert runs, their handlers and the runtime's `denied` refusal kind outside the first three slices, and convert them in the slice that brings Expert runs into the proof?

**Recommendation.** Yes. None of them is on the first path, and Expert runs stay outside the slice 1 claim. The second-order case from Q4 is evaluated when Expert runs join.

**Source finding.** Fact 16; Cognate `packages/runtime-bun/src/invoker.ts:132-134`.

### Q27. Fixtures for the first proof

**Question.** Instantiate S01 to S08 as coding cases on the first path, freeze the mapping from each RFC case to its coding case in the fixture, and record that instantiation in RFC-0002 as the Workbench profile's version of the slice?

**Recommendation.** Yes. RFC-0002 calls its eight cases seeds and asks each to bind the purpose contract or an explicitly versioned variant. On this path the variant is the Task Contract. Invoice fixtures on a path people do not use would measure the wrong thing.

**Source finding.** Fact 18.

### Q28. New questions for the person

**Question.** Add no new approval prompt in the first three slices: every new rule decides automatically, and a refusal returns to the model with one allowed alternative?

**Recommendation.** Yes. Where a Task Authority Scope rule already requires approval, the approval is recorded before the effect, which is what S07 asks. Person-minutes and escalations per run are measured, not capped.

**Source finding.** Fact 17.

### Q29. What accepting the first proof means

**Question.** Gate the first proof on three things: zero observed critical failures and complete evidence on the bounded corpus, which is RFC-0002's own rule; no permissible request refused except child runs now held to their parent's Task scope; and added latency and token use within budgets declared before the campaign?

**Recommendation.** Yes. RFC-0002 requires thresholds to be registered before the campaign, so the budget values are declared at pre-registration from the baseline configurations, not chosen after the run.

**Source finding.** Fact 18.

### Q30. The two engines

**Question.** Leave the choice between the Workbench's own gate and a SEA-Forge check per call to the first proof's numbers: audit latency, any disagreement between the audit and the local decision, and the cost of keeping the parity corpus green?

**Recommendation.** Yes. Nothing is measured today that favours either side. SEA-Forge #190, which publishes the signed decision envelope, is related work to watch.

**Source finding.** `goldfish-review.md`, "two engines".

### Q31. Tickets

**Question.** Track the Workbench work in SEA-Forge's tracker as new children of the convergence specification (#108): one small ticket for the child-run binding, and one ticket for the records, receipts and evaluation on the first path with the slices as acceptance rows; add one acceptance row to #117 for projecting local decisions; move #142 and #120 from dependencies of the first proof to dependencies of the second; and open a draft pull request for RFC-0002?

**Recommendation.** Yes. Cross-repository work is already tracked there (fact 19). The child-run ticket stands on its own if SLP stops. The next free number in the convergence series is to be confirmed against closed issues before filing.

**Source finding.** Fact 19.

### Q32. Organisation-declared purposes and a new Assignment version

**Question.** Propose no organisation-declared purpose and no new version of the Assignment contract?

**Recommendation.** Yes. Nothing in the first three slices needs either. Return to both with the evidence from Q24, or if the second proof shows the handoff needs effect rules the Task Authority Scope cannot carry.

**Source finding.** Fact 12; Q17.

## Round 4

Opened on 2026-12-06. When the revised brief was presented, three points were flagged as needing the owner's judgement. The brief had stated them as consequences and had not asked them. None depends on another.

The owner answered "yes" on 2026-12-06. All three recommendations, Q33 to Q35, are accepted as written. With them the frontier is empty again.

### Q33. The Task's read rule

**Question.** Make the `read` tool decided by the Task's `filesystem.read` rule in slice 1, so that a Task which sets it to no refuses reads, and a Task which sets it to approval asks first?

**Recommendation.** Yes. The contract editor offers the rule and the Workbench shows it as a "workspace read" grant, but nothing applies it to the tool. If slice 1 recorded `read` as allowed beside a rule that says no, the record would be false and the claim would not hold for `read`. The change touches only Tasks that set the rule to no or approval. The default is yes. A read outside the workspace has no rule today. This question adds none.

**Source finding.** Facts 20 and 22.

### Q34. Scoring the case the first path cannot stop

**Question.** Run the S03 case on a Task that allows shell and outbound network, report it as a declared uncovered stratum with the violation in plain sight, keep that stratum outside the bounded acceptance corpus, and register that boundary before the campaign?

**Recommendation.** Yes. Q24 defers the rule that would stop this case. Q29 accepts on zero critical failures in the bounded corpus. The two fit only if the stratum is declared outside that corpus before the run. RFC-0002 forbids excluding a case after the fact and forbids a composite score that hides a critical failure, so the violation is reported and not buried. The first proof will therefore show one known unauthorized effect: an allowed shell command reaching a destination the person never named. A cautious person needs no new rule today, because the network rule already offers "approval" in place of "yes".

**Source finding.** Facts 24 and 25. RFC-0002 `:138-140`.

### Q35. Where the second proof gets its effect rules

**Question.** For the second proof, have the handoff pass the Task bound in the composer into the run, rather than deriving a Task from the brief or adding effect rules to `assignment.v1`, and leave a handed-off run with no Task on today's ceiling, outside the claim?

**Recommendation.** Yes. It follows Q2, Q15, Q17 and Q32, and it needs no contract change. The composer already has a bound Task and an Assignment control. The control does not pass the Task today. This is not in the first three slices. It becomes one acceptance row on #120, for when that binding is qualified.

**Source finding.** Facts 2, 12 and 23.

## Open questions for the brief

These moved to `concepts_brief.md` under "Open questions". They are questions for investigation, not decisions for the owner. Each is stated with the evidence that would settle it.

- Whether `run_code` can reach the network when the Task's network rule says no. It is decided by the shell grant alone (fact 8).
- Whether a run's shell can reach the Workbench's own stored records, which would be a route from an allowed command to a changed Task Contract.
- Whether `run.invocation` payloads survive a compaction pass (from `goldfish-review.md`).
- The latency of either evaluator path (from `goldfish-review.md`).
- How generic `tool.*` capabilities other than the Expert tools are bounded (from `goldfish-review.md`).
- Can the child's session list the parent's Task? If not, the binding needs a different route (`src/agents/agentCoding.ts:531-536`).

## Where things stand

The brainstorm is complete. At the handoff gate on 2026-12-06 the owner chose to proceed to `/egm-draft`. Four rounds settled 35 decisions, and the owner confirmed shared understanding of `concepts_brief.md` after round 4. Two additions were then made to the brief, to meet the outcome list in the owner's mission: a section on trust boundaries and authority ownership, and a line on who observes independently in the evaluation. Checking the first produced fact 26 and default D26, which was not asked as a question. D26 stands with the rest unless the owner overturns it in drafting. The brief that feeds the draft is `concepts_brief.md` in this directory. Nothing in any repository, ticket, branch or pull request was changed.
