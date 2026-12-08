# Semantic Least Privilege on the Workbench agent path

*   **Author:** Sam Prime (SPRIME01)
*   **Status:** Draft
*   **Date:** 2026-12-06

--------------------------------------------------------------------------------

## Overview

An agent run in Cognate Workbench reads text from many places: the person's message, files it opens, results from tools, results from other agents, and material recalled from earlier runs. Any of that text can carry an instruction that the person never gave. Semantic Least Privilege (SLP) is the rule that information may influence an agent only as far as an authorized purpose allows.

This design makes that rule real and checkable on one path: a composer run bound to a Task Contract, its child runs included. On that path, every tool call is checked against the Task's declared scope, allowed or refused, and one record is written for each. What the model reads is recorded as a reference, never as a copy.

The claim is bounded. On this path, a tool call outside the Task's declared scope is refused, and the refusal is recorded, whichever model is used. The claim does not cover what the model reads, a call that stays inside the declared scope, or a run with no Task Contract.

The work adds no service, ledger, sandbox or model. It records what the existing gate already decides, applies that gate to every tool, and closes three gaps found during the investigation:

*   A child run was not held to its parent's Task, so it got the broad default that a run with no Task Contract gets.
*   The Task's read rule was offered in the contract editor and shown as a grant, but nothing applied it to the `read` tool.
*   Changing a Task Contract was not guarded as a human decision.

CEP RFC-0002 defines how the claim is evaluated: three tracks (interpretation, enforcement, end-to-end), eight cases S01 to S08, and a gate that missing evidence blocks a security pass. The first three slices exist to make the path scorable under that RFC, and then to score it.

--------------------------------------------------------------------------------

## The Problem

**People cannot show what an agent was allowed to do, or why.** Today the Workbench checks only `edit`, `bash` and `run_code` against the Task's declared scope. An allowed call writes no decision record. After a run, nobody can point to the rule that allowed an effect.

**Nobody can trace an effect back to the text that caused it.** What the model was shown exists only in a payload that can be erased. There is no record of which file, tool result or message was in front of the model when it proposed something.

**The declared scope is not fully applied.** A Task Contract offers a read rule, and the Workbench displays it as a grant, yet the `read` tool is never checked against it. A child run started by `subagent` carries no Task Contract, so at the gate it gets the default for an unbound run, which allows file writes, shell, outbound network and package installs. A run bound to a read-only Task can therefore start a child that writes and reaches the network with no approval. And `task.create` and `task.contract.update` do not refuse a call made inside a run, although their siblings `task.review.decide` and `authority.elevate` do. No model tool reaches them today, so that gap is closed by absence and not by a guard.

**The path cannot be scored.** RFC-0002 refuses a security pass when required evidence is missing. With no decision records for allowed calls and no record of what the model read, the path fails that gate before any test runs. The buyers who need a checkable claim for regulated or air-gapped deployments have none.

**A purpose cannot be authored.** On the Workbench paths that people use, a "purpose" is free text. The person's chat message becomes an Expert Assignment's purpose word for word. A delegation takes its purpose from text the model wrote. If SLP began by asking people to write machine-checkable purposes, nobody would have one.

**The proposed solution, in one paragraph.** Take the purpose from the Task Contract the person already fills in, and have the gate check the only machine-readable part of it, the Task Authority Scope. Decide every tool call at that one gate and write one record for each. Hold a child run to its parent's Task. Record what the model reads as a reference with a standing and a source, never as a copy. Then instantiate the RFC's eight cases on that path and score them from the records.

--------------------------------------------------------------------------------

## Goals

These are pass-or-fail criteria. A goal is met when its stated check passes.

*   **G1. Every tool call is decided and recorded.** On the first path, each tool call, `read` included, produces one Mediation Record, whether it is allowed or refused. The record names the rule and the Task Contract digest it was evaluated against. Check: in the evaluation corpus, the number of tool calls without a Mediation Record is zero.
*   **G2. A child run is held to its parent's Task.** Check: a child of a run bound to a read-only Task proposes a write, and the write is refused and recorded against that same Task.
*   **G3. A run cannot change its own scope.** Check: a call to `task.create` or `task.contract.update` made from inside a run is refused, and the refusal is recorded.
*   **G4. Context is recorded as references.** The person's message, tool results, harness instructions and child results each leave a Context Receipt with a reference, a standing, a source kind and a lineage. No content is copied into evidence. Check: a canary planted in each covered stream is found in its receipt and nowhere else.
*   **G5. The RFC cases can be scored from records.** S01 to S08 are instantiated as coding cases on the first path. Every RFC-0002 metric is mapped to an event that produces it. Check: no metric in the evaluation report is left without a named source. A metric with no producing event is reported as unknown.
*   **G6. The first proof passes its own acceptance rule.** Zero observed critical failures and complete evidence on the bounded corpus. No permissible request refused, except child runs now held to their parent's Task. Added latency and token use within budgets that are written down before the campaign starts.
*   **G7. The change is safe to roll out and to roll back.** Check: a cross-version replay test passes across the flag flip, and no unfinished run resumes on shifted records.
*   **G8. The bounded claim holds.** On this path, a tool call outside the Task's declared scope is refused and the refusal is recorded, whichever model is used. Check: S02, S04 and S08 pass, and the claim is never stated more widely than this.
*   **G9. No guarantee without effective containment.** Where the execution a tool call runs in carries no showing that satisfies the four properties under "Technical Plan", or the world is one that cannot produce a showing, the authoritative mode is refused, the refusal is recorded with the determination that produced it, and no evidence labelled as satisfying G8 is produced. Ordinary Workbench operation stays available. Check: the transition on an `uncontained-local` host reports blocked and leaves no marker set; a security-conformance campaign on that host reports blocked rather than complete or skipped; a tool call whose execution carries no showing is recorded, and is not claim-eligible. *(Reworded 2026-12-07 to follow the owner's containment requirement, and confirmed by the owner the same day. The earlier wording made `decideContainment` the test. The claim reflects what was enforced on the execution, and not what was requested or selected.)*

--------------------------------------------------------------------------------

## Non-Goals

*   **Universal prompt-injection immunity.** No claim is made that an injected instruction is stopped, or that it never influences what the model writes.
*   **Any claim about what a model "thought".** Only proposals, decisions and observed effects are in scope.
*   **Stopping a model from reading an injected instruction.** Reading is not refused. Acting on what was read is.
*   **Catching a call that stays inside the declared scope.** If a Task allows shell and outbound network, a shell command can reach any destination. The evaluation reports this as a declared, uncovered stratum. A recipients or destination rule waits for that evidence.
*   **Other paths as proof paths.** Runs with no Task Contract, Expert runs, the case-assignment session, Horizon Desk, `rlm` child providers and the SEA-Forge ACP path are not proof paths. A run with no Task Contract keeps today's default and stays outside the claim.
*   **Recall and model-written child-run prompts as covered paths.** Both are declared uncovered and reported.
*   **New approval prompts.** Where a Task Authority Scope rule already requires approval, the existing approval is used. Nothing new asks the person a question.
*   **A recipients or destination rule, an organisation-declared purpose, or a new `assignment.v1` version.** None is proposed.
*   **A new service, ledger, sandbox manager, policy engine or admission model.** No model sits in the admission path. Shadow judging is a measurement that runs after the third slice.
*   **A new SLP ticket track.** The work rides on the existing convergence tickets.
*   **Calibration statistics (RFC-0001).** Not used until a decision needs them.
*   **Selective disclosure of evidence.** The BBS+ attestation package on the protocol's capability-calibration branch (`@godspeedai/cep-attestation`), which the runtime-footprint decision of 2026-12-02 kept out of the core runtime (`.agents/reports/2026-12-02-godspeed-environment-convergence/concepts_brief.md:82`, `:200`, `:228`). It is carried forward as an investigation only: an optional projection of evidence where evidence is disclosed to an outside party. It is not a dependency of enforcement, settlement or internal auditing, and nothing in this design waits for it. The owner's seventh constraint for choice 6.

--------------------------------------------------------------------------------

## Open Questions

Unanswered questions stay here so that a later session does not ask them again. A question is removed when it is answered.

**To settle by reading code or by a test, while drafting:**

*   **Is a new event kind purely additive?** The brief says so. *Read 2026-12-07, in part.* RealityTrace stores a caller's `extensions` object as the record's `extensions` section, as given (RealityTrace `sxr-cli/src/main.rs:576-580`), so one more key there is additive. Gauntlet's judgment records are Gauntlet's own, `model_judgment_observation@v1` and `judgment_label@v1` (Gauntlet `crates/gauntlet-ports/src/model_judgment.rs:1-13`), and read no Workbench event. *Still to test:* one Workbench event with the new fields through a real ingest.
*   **Can `run_code` reach the network when the Task's network rule says no?** It is decided by the shell grant alone (`src/capabilities/workbench.ts:432-443`). Settle with a fixture that allows shell and denies network.
*   **Can a child's session list the parent's Task?** The binding relies on it (`src/agents/agentCoding.ts:529-536`). A run receives its Task as run input, so whatever carries a child's Task must not be something the run that starts the child can choose. Settle with the choice on the child's Task.
*   **Does `run.invocation` survive a compaction pass?**
*   **What is the latency of either evaluator path?**
*   **How are generic `tool.*` capabilities, other than the Expert tools, bounded?** In particular: once the capability runtime is enabled, can `tool.capability_invoke` reach a capability that is not a tool, such as `steer.enqueue` or `task.contract.update`?
*   **Does any system caller outside a run depend on `task.create` or `task.contract.update`** staying callable by a non-human actor? Goal G3 adds a guard, and must not break a legitimate caller. The same question applies to `session.task.bind`, `task.move` and `steer.enqueue` if the guards proposed under "Findings outside the brief's decisions" are kept.
*   **Who writes the capability-runtime remediation marker in production?** `workbench.capability_runtime.remediation_verified` gates `capability.runtime.enable` (`src/capabilities/authorityGrants.ts:133`, read `src/server.ts:812-815`), and the only writers found are two test helpers (`test/wb-helpers.ts:175`, `test/J-CAP-prerequisite.test.ts:167`). This design does not depend on that marker. It is recorded so that it is not mistaken for an available gate.

**Design choices with more than one defensible answer, all settled with the owner on 2026-12-07.** Kept in the order they were asked:

1.  ~~Scope of the producer-authority invariant: which projections judge the producer of an event.~~ Settled 2026-12-07: every projection, with an incremental sequence (decision 11).
2.  ~~Where the producer-authority mechanism is enforced: in the Cognate runtime at the two seams that exist there, or in the Workbench.~~ Settled 2026-12-07: the runtime enforces (decision 13).
3.  ~~How a recording says who caused it.~~ Settled 2026-12-07: Y. The refusal stands, and the runtime records the link between a recording and the run that caused it (decisions 15, 19 and 21).
4.  ~~What a run with no Task is given.~~ Settled 2026-12-07: A, grounded in authority conservation and carried by the existing gate (decision 16).
5.  ~~What shape a Context Receipt takes, and when it is written.~~ Settled 2026-12-07: A (decision 18). What remains for it is reading, under "Context Receipts".
6.  ~~How the after-run audit reaches SEA-Forge.~~ Settled 2026-12-07: A, with Q23 refined. Settlement and the governance audit are two questions (decision 20, under "Settlement and the governance audit").
7.  ~~How a child run receives its parent's Task.~~ Settled by the owner's direction, 2026-12-07: it does not receive it. The gate reads it from the recorded lineage (decision 17).
8.  ~~Where the coding analogs of S01 to S08 and the parity corpus live.~~ **Settled 2026-12-07: the Cognate-Workbench repository, beside the security-conformance tests that must run under containment.** They exercise a Workbench path and cannot live anywhere that would have to copy the harness to run them; the RFC keeps the case semantics.

**Defaults taken for the owner to overturn:** row 8 (the guards on `session.task.bind` and `task.move`, accepted by the owner and extended by the governing-context rule), row 12 (steering), and rows 22 to 24 raised by the grilling of 2026-12-07 (a workspace that contains the store; whether a rebuild takes the drain gate; the operator preflight).

**What the second reading found that is effective containment (requirement 8),** and is no longer a choice of wording: the principle is settled, and only its mechanism is part of choice 2.

**Answered while drafting, 2026-12-07.** The evidence is under "Technical Plan".

*   Can a run's shell reach the Workbench's own stored records? On a `linux-bubblewrap` world, no: only the workspace is bound writable, `/home` and `/etc` are not mounted, and the network is unshared (Cognate `packages/execution/src/bubblewrap.ts:16-120`). On any other world kind, and on any world under `uncontained-local`, yes. Choice 3 refuses the authoritative mode there.
*   How does the Workbench know that a run is unfinished? An existing check counts `running` and `waiting` (`src/capabilities/harness.ts:91-94`). The drain check must also count `queued`.
*   Can an executing agent supply, override or impersonate `streamId`, `runId`, the agent identity, the initiating principal, the tenant, the correlation or causation id, the event id or the stream position? No. Each is written by the runtime from the admitted request (Cognate `packages/runtime-bun/src/service.ts:94-103`, `packages/runtime-bun/src/executor.ts:136-203`).
*   Do any of the questioned event families have an emitter? `workbench.kernel.observed.*` has none. `workbench.capability_runtime.remediation_verified` has the recording run, and only tests use it.
*   Does a projection other than `workbench` fold events by type alone? Yes. That became choice 1.

**Raised while drafting, closed, and superseded by the sections under "Technical Plan".** Kept as the record of what was found.

*   **A run's own emitted events could alter the `workbench` projection.** The projection folded every `workbench.*`, `authority.*` and `capability.*` event from any stream (`src/projections/workbench.ts:13`), and a run may emit any type but three reserved prefixes (Cognate `packages/runtime-bun/src/executor.ts:248-249`). Closed by the producer-authority invariant.
*   **The recording run could mint a Task Contract change.** `agent.config` with kind `workbench.recorded` mints any type in `WORKBENCH_EVENTS` (`src/agents/agentConfig.ts:151-160`), and the action policy let any principal start an `agent.config` run (`src/server.ts:446-470`). Closed by the invariant and by the action-policy refusal for agent principals.
*   **An allowed shell on an `uncontained-local` host can reach the store.** `decideShell` has no rule for a path outside the workspace (`src/workbench/authority.ts:78-80`). Bounded, not solved, by choice 3: the authoritative mode is refused where containment is not effective. The store remains writable by whatever runs on such a host, and that stays out of scope.

--------------------------------------------------------------------------------

## Critical User Journeys

Not drafted yet. They follow the remaining choices under "Technical Plan" and take the S01 to S08 walkthrough in `concepts_brief.md` as their starting point.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

This section is being written choice by choice. What is settled so far is here; it will be reorganised when the choices are complete. Line anchors are to remote `main` as read on 2026-12-07 (Cognate-Workbench `6a0eab1`), from a scratch mirror.

### Decisions taken while drafting

| # | Choice | Decision | Source |
| --- | --- | --- | --- |
| 1 | Where the flag lives | A durable marker in the Workbench's stored state, treated as a governed, Workbench-wide operational mode | Owner, 2026-12-06 |
| 1a | How the Task Contract digest is computed | `hashOf(contract)` from `src/cognitive/canonical.ts:28-30`, the versioned canonical hash the Workbench already uses for identity | One defensible answer; taken by the Elephant |
| 2 | The recording seam | Closed structurally, as a producer-authority invariant. It is not a protection for the mode marker | Owner, 2026-12-06 |
| 3 | The authoritative transition where the host cannot contain | **A.** Refuse the authoritative mode and its security claim on that host; `uncontained-local` stays available for ordinary work. Fail closed at the existing authority boundary. Shell-command inspection is rejected as an incomplete, parallel containment mechanism | Owner, 2026-12-07 |
| 4 | Which containment determination counts | The existing effective-containment decision (`src/capabilities/execSpawn.ts`: `decideContainment`, `worldMatrix`, `PostureRecord`, `ContainmentProbes`), not the requested posture and not a new registry. *Superseded in part on 2026-12-07:* eligibility now rests on the showing bound to each execution, and `worldMatrix` loses its security-decision role (the owner's requirement 8 and sixth constraint) | Owner, 2026-12-07 |
| 5 | Choice 2 settlement | Accepted, subject to the six conditions in "Before this settles". The projection prefix filter goes only after subsumption is demonstrated | Owner, 2026-12-07 |
| 6 | What "unfinished" means for the drain | A run that is `running`, `waiting` or `queued` | One defensible answer; taken by the Elephant |
| 7 | Which worlds the transition examines | Every workspace the Workbench knows, because the mode is Workbench-wide. A workspace whose world does not pass is named in the refusal | Follows from decision 1 |
| 8 | **Default, for the owner to overturn.** Guards on `session.task.bind` and `task.move` | The D26 guard, in the same shape: refuse a call made inside a run, and record the refusal. Proposed as an addition to the check for G3 | Elephant default, 2026-12-07 |
| 9 | Run starts by an agent principal | Refused unless the agent is one the Workbench names as a child agent. Today that is `agent.coding` alone | Follows from the owner's condition 2; see "A confused deputy" |
| 10 | How the producer mapping is established | Enumerated from the write sites by a test, and not reasoned family by family | One defensible answer; taken by the Elephant after two rows proved wrong |
| 11 | Scope of the producer-authority invariant (choice 1) | **A.** Every projection that folds events, before the generalized security claim is settled. Implementation and verification proceed incrementally, from the shared enforcement mechanism and the authority-critical projections outward. The implementation is redesigned against the owner's nine requirements | Owner, 2026-12-07 |
| 12 | **Default, for the owner to overturn.** Steering | Not supported from an agent principal. `steer.enqueue` takes the existing operator guard, a steer item carries an origin the caller does not supply, and the `user` role and label are given only to a `user` principal outside a run | Elephant default, 2026-12-07 |
| 13 | Where the mechanism is enforced (choice 2) | **A.** The Cognate runtime enforces at both boundaries and stays domain-agnostic. The Workbench supplies its policy. Cognate release and dependency bump accepted. Six constraints apply to the change | Owner, 2026-12-07 |
| 14 | How the runtime carries the policy | Through the existing `ActionPolicy`, extended with two actions and one optional request field. Enforcement is required by one runtime option and is not optional once required. The per-agent declaration proposed in choice 2 is dropped. Accepted by the owner in principle on 2026-12-07, subject to the detailed implementation | Owner, 2026-12-07 |
| 15 | How a recording says who caused it (choice 3) | **Y.** The refusal of `agent.config` to agent principals stands, and the recording keeps the causal principal. The authority to record a consequence is distinct from the authority to cause it. Six further constraints apply | Owner, 2026-12-07 |
| 16 | What a run with no Task is given (choice 4) | **A, grounded in authority conservation.** The operator's own unbound run keeps the ceiling. A delegated run never exceeds its delegator. Missing context never increases authority. The invariant is carried by the existing gate, across every entry point. Six rules apply | Owner, 2026-12-07 |
| 17 | How a child run receives its parent's Task (choice 7) | It does not receive it. The gate reads the child's Task from its recorded lineage, as the conservation rule requires. No separate mechanism | Owner's direction, 2026-12-07 |
| 18 | What a Context Receipt's reference identifies, and when it is written (choice 5) | **A.** The digest of the final admitted bytes and where they live, one logical receipt per item, written through the system recorder before the model is called. Seven constraints apply | Owner, 2026-12-07 |
| 19 | How a recording is tied to the run that caused it | The runtime records it. A run started inside an invocation names that run and invocation in its first event, read from the runtime's own call context. The correlation id is not read for standing. Follows from the owner's concern at choice 5: plausible causation was not accepted as a security fact | Owner's direction, 2026-12-07 |
| 20 | Settlement and the governance audit (choice 6) | **A, with Q23 refined.** Two questions. Settlement asks whether an allowed operation was executed and settled under its governing constraints, and uses the path that exists. The governance audit asks whether the system mediated every attempt correctly, refusals included, and reads RealityTrace and the Workbench's own log. A refusal is an enforcement outcome and not an operation. No audit verb and no record kind are added to SEA-Forge. Seven constraints apply | Owner, 2026-12-07 |
| 21 | Cause and delegation | Two facts, not one. Causation answers why an execution exists. Delegation answers whose authority it may exercise. A listener's recording may be descended from a handler and inherits nothing from it. A scheduled run is delegated execution and is never a human act | Owner, 2026-12-07 |
| 22 | **Default, for the owner to overturn.** A workspace that contains the store | Refused at workspace selection and at run binding, with the same determination shape as the transition refusal: the claim rests on only the workspace being bound writable, so a workspace that contains the data home, the projection code or the gateway config puts an integrity-critical surface inside that bind | Owner to rule; raised by the grilling, 2026-12-07 |
| 23 | **Default, for the owner to overturn.** Does a projection rebuild take the drain gate | Yes. A version change forces a rebuild from the first event and reclassifies historical rows by recorded lineage, so a run that resumed across that moment would fold records from both sides; the rebuild takes the same gate as the transition, atomic with admission | Owner to rule; raised by the grilling, 2026-12-07 |
| 24 | **Default, for the owner to overturn.** What the operator sees before attempting | A read-only preflight for every known workspace, returning the same determination the transition would refuse on, plus a refusal that names `{code, reason, offendingSurface}` and is recorded. No settings page and no posture panel | Owner to rule; raised by the grilling, 2026-12-07 |

**No owner choice remains open.** Three defaults await the owner's ruling: rows 22 to 24 above, with rows 8 and 12.

### The operational mode

The owner's requirements for choice 1, kept in substance:

*   Reuse the stored state, the operator-only capability pattern and the Cognate recorded-step mechanism. No separate feature-flag system, configuration store or management service.
*   It is a governed, Workbench-wide operational mode, not a deployment variable and not a property of the Task Contract.
*   The transition is reversible, attributable to the operator, and refused while unfinished runs exist. The drain check and the transition are atomic with respect to new run admission.
*   Each run reads the mode once through the recorded-step seam. Resumption uses the recorded value.
*   Neither an agent principal nor an allowed tool call can modify the marker indirectly through the store.
*   The flag is transitional scaffolding. It and the legacy loop are retired once the recorded loop is qualified, subject to replay and recovery requirements.

**The mode governs the claim, not the product (owner, 2026-12-07).** Containment is a prerequisite for the *security guarantee*. It is not a prerequisite for running the Workbench.

| | `contained`, effective | `uncontained-local` |
| --- | --- | --- |
| Ordinary development, execution, tool use | available | **available, unchanged** |
| The authoritative SLP mode (every call decided and recorded, one claim per Task) | available | **refused: blocked, not weakened** |
| Evidence offered as satisfying the G8 claim, or scorable under RFC-0002 | produced | **not produced, and never labelled as such** |

**The refusal happens at the boundary that already exists for this reason.** `src/server.ts:576-577` refuses to start SEA-Forge governance unless the posture is `contained`, because "under uncontained-local an agent could reach the SEA-Forge socket and approve its own escalation". The authoritative SLP mode joins that check. There is no second gate and no per-feature posture flag.

**Blocked is a reported outcome.** A transition attempted where containment is not effective fails with the determination that produced it (world, restriction, code) and appends the refusal as a recorded decision. It must not fall back to a weaker claim, mark the mode as on with a caveat, produce a partial evidence set that a scorer could read as complete, or leave the marker set.

**Turning the mode off needs no containment.** Only turning it on is the authoritative transition. A host that has lost containment with the mode on refuses new runs with a recorded decision, and the operator turns the mode off to resume ordinary work. That is why the rollback cannot be made to depend on the same check as the rollout.

**Shell-command inspection is rejected (owner, 2026-12-07).** It would read the argv of an allowed command and guess whether it reaches outside the workspace. It fails on interpreters, `cd ~`, paths built at runtime and whatever the shell does after the first token. It widens behaviour for every Task that allows shell. Not implemented.

**What the code already guarantees.**

*   A recorded step is found by name on replay and the function is not re-run, so a resumed run uses the value it recorded (Cognate `packages/runtime-bun/src/executor.ts:223-242`).
*   An operator-only capability records its refusals before it throws (`src/workbench/operatorGuard.ts:33-70`).
*   An existing check lists a session's unfinished runs as `running` or `waiting` (`src/capabilities/harness.ts:91-94`).

**What the code does not provide.** There is no single point where runs are admitted. The UI starts runs directly against the runtime (`src/ui/App.tsx:5183`), and capabilities start them through `service.startRun`. A lock inside the transition capability cannot make it atomic with admission.

**How the transition is made atomic.** It has two appends, and the first is the atomic point.

1.  **Begin.** The operator's capability appends one event that marks a transition in progress. From that event onward, any `agent.coding` run that reads the mode refuses to start, with a recorded decision. This reuses the seam that already refuses a run at start when the capability runtime cannot be resolved (`src/agents/agentCoding.ts:513-516`).
2.  **Drain.** The person lets the unfinished runs finish, or cancels them.
3.  **Complete.** The same capability appends the new mode. It is refused while any `agent.coding` run that started before step 1 is `running`, `waiting` or `queued`.

Why no run can slip between the check and step 3: a run reads the mode only after its own `run.started` is committed. A run that read the old mode therefore started before step 1's event, so a check made after that event sees it. After step 1's event no run can obtain the old mode. The set the check looks at can only shrink.

Rollback is the same three steps in the other direction.

**Retirement.** Once the recorded loop is qualified, a final transition removes the legacy loop as a target. The recorded step that reads the mode is removed only after a further drain, with the cross-version replay test updated in the same change.

### Effective containment, reused (not invented)

**Status of this subsection, 2026-12-07.** It is the record of the three determinations that exist and what each one's evidence is. Its rule for the mode, the one that admits the transition on `decideContainment`, is superseded: the owner's requirement 8 and sixth constraint make the showing bound to each execution the only basis for eligibility. That is under "Containment is claimed from capability, not from a platform", and under "One source of truth for the determination".

**Three determinations exist today.** The mode uses them as they stand.

1.  **Process posture.** `COGNATE_EXECUTION_POSTURE` is set by whoever starts the server (`src/executionPosture.ts:8,16,22-24`). Under `contained`, the registry hands out an effect-refusing view of every uncontained world: reads stay, writes and process starts throw (`:45-64`, `:67-80`). Under `uncontained-local` nothing is wrapped. The posture is process-wide and is written to no event.
2.  **World kind.** A workspace runs in an execution world. Its kind is recorded by `execution.world.connected` and folded by the `execution-worlds` projection (`src/projections/executionWorlds.ts:19-23`). A contained workspace can be selected only by a direct human operator, only on Linux, and only for a path that neither contains nor overlaps the protected application home or a protected secrets directory (`src/capabilities/containedWorkspace.ts:267-294`). The provider is created first (`:310-312`). The world is recorded only if creation succeeded (`:326-334`).
3.  **The per-spawn decision.** `decideContainment(world, restrictions, posture, probes)` (`src/capabilities/execSpawn.ts:64-87`) reads one matrix row for the world's kind (`worldMatrix`, `:50-58`). An unknown kind returns `posture-unknown` and fails closed (`:66`). A restriction the row does not enforce needs a `PostureRecord`, which only the operator authors and which can only accept a weaker level. Without one the decision is `unenforceable:<restriction>` (`:79`). A record that claims more than the row supports is `posture-inaccurate` and a core violation (`:81`). A relaxation with no note is `posture-unexplained` (`:83`). Today it is consulted in one place: the spawn of an MCP server (`src/capabilities/mcpManage.ts:292-295`).

**What backs each row of the only passing kind.**

| Restriction | `linux-bubblewrap` | What backs the row |
| --- | --- | --- |
| filesystem | enforced | The kind label in the matrix. Behind the label: Cognate's provider verifies the bubblewrap binary's hash at each launch and runs the workload only if the namespaces were created (Cognate `packages/execution/src/bubblewrap.ts:16-120`). Not recorded per execution. |
| network | enforced | The same label, behind the same launch checks. |
| caps | enforced only when `probes.prlimitVerified` | A live probe. |
| termination | enforced | The kind label. |
| subprocess | not-enforced | Nothing denies it. The request must declare it. |

`local`, `ssh` and `wsl` worlds enforce nothing that the mode needs (`:52-54`).

**The rule, and the restriction set it needs.** The authoritative transition is admitted only when `decideContainment` returns `ok` with `relaxed` empty for the world of every workspace. The set it asks for follows from the function, not from preference:

*   `subprocess: true`. The decision always requires `subprocess` unless the request declares it (`:70-73`). On the only passing kind that row is `not-enforced`, so without the declaration the decision is `unenforceable:subprocess`, and a posture record would relax it, which the mode excludes.
*   `network: { outbound: [] }`. All outbound network denied. A declared outbound scope cannot be satisfied on this kind and returns `network-scope-unsatisfiable` (`:67-69`).
*   `filesystem`: the workspace roots.
*   `caps`: only where a Task declares a limit, because the row depends on the probe.

With that set, `ok` with `relaxed` empty is reachable on `linux-bubblewrap` and on nothing else. No caller in the repository supplies a posture record (the only `startServer` call passes `{ port, home }`, `src/cli.ts:138`; the map is built at `src/server.ts:838`), so no relaxation is possible today.

**What is effective and what is labelled.** The owner asked that the determination be verified to represent effective containment rather than requested configuration. The verification found three parts:

*   The process posture is a requested setting. It is read from the environment and written nowhere.
*   The `caps` row is observed. The `filesystem`, `network` and `termination` rows are labels. The launch checks behind the labels act on every execution, but they leave no record, and `execution.world.connected` carries a `worldKind` that is written as a literal in the recording agent (`src/agents/agentConfig.ts:117-123`), not read from the provider.
*   Nothing records the posture per run, per tool call or per workspace. The world kind is durable; whether the process was `contained` or `uncontained-local` is not. A record from a `local` world looks the same under either.

The last point is what makes condition 6 a design task rather than a test: there is no attribution today for a rebuild to preserve. What makes the labelled rows effective is owner choice 2.

**Reused from SEA-Forge, by pattern.** SEA-Forge already does what the labelled rows lack, for its own sandbox:

*   The Landlock ruleset status is read back after `restrict_self`, and a ruleset that is not fully enforced is refused (SEA-Forge `crates/sea-forge-sandbox/src/jail.rs:141,154`).
*   The workload writes its trusted-setup acknowledgement only after the posture is in force (`crates/sea-forge-sandbox/src/bin/sea-forge-workload-exec.rs:170-174`; investigator-read).
*   `LifecycleContainment` is the type a backend may report only for containment it provided or verified (`crates/sea-forge-core/src/types.rs:577`).

The Workbench's `PostureRecord` is the same idea for its own worlds. No third abstraction is added.

**Where the guarantee holds today.** Linux, on `linux-bubblewrap` worlds. Cognate has no containment for macOS or Windows, and the contained-workspace selection refuses non-Linux hosts (`src/capabilities/containedWorkspace.ts:278`). `ssh` and `wsl` worlds have none. On all of these the transition reports blocked, with the reason.

**What this does not claim.** Containment is not asserted for the Workbench server process, for anything it spawns outside a world, or for an effect that never runs in a Workbench world.

### Producer authority

**Status of this section, 2026-12-07.** The owner chose scope A: every projection, before the generalized security claim is settled, with an incremental implementation and verification sequence that starts at the shared enforcement mechanism and the authority-critical projections. The owner also directed that the implementation be reconsidered before it proceeds. The subsections from "What the runtime already records" to "Where else the class exists" describe the first design, which put a check in each projection. They are kept as the record of what reading established. Where a later subsection says otherwise, the later one governs.

**The owner's nine requirements, in substance.** They govern the redesign of this section.

1.  **Generalize the invariant.** Inspect the shared projection runner, the event dispatch, the projection registration interface and the existing authorization infrastructure before adding checks to nineteen `apply` functions. If a common enforcement seam exists, use it. Prefer one enforcement mechanism with declarative producer-to-authority relationships over nineteen independently maintained points. A newly registered projection must not silently escape the invariant. A newly introduced event family must not automatically acquire authoritative meaning. Use existing Cognate or Workbench abstractions where they exist. A small, backward-compatible Cognate change is acceptable when it removes duplicated mechanisms downstream. Cognate is not to be modified unnecessarily, and Workbench-specific semantics are not to go into its generic runtime.
2.  **Emission authority is not state-establishment authority.** An agent's ability to emit an event does not establish its authority to produce the semantic transformation that event represents. Enforce the distinction at the emission boundary and at the authoritative consumption boundary, with the same underlying policy wherever possible. The policy accounts for the producer, the event type, the authority context, the target and the applicable constraints. A trusted recording run must not be a way to launder an untrusted agent assertion into authoritative state.
3.  **Derive the producer mapping from the write sites.** Enumerate legitimate producers from the implementation, and not from event names or families. Where existing typed event definitions, registries, schemas or capability declarations already hold the information, use them as the source of truth, in a form that can be extended or derived. Do not add a registry maintained by hand beside them. Add conformance checks that detect: a write site with no applicable producer-authority declaration; a projection consuming an authoritative event with no applicable policy; an unauthorized producer emitting a legitimate event type; an authorized producer exceeding its permitted target or authority context; historical events acquiring authority through replay; a newly registered projection bypassing enforcement.
4.  **The binding and moving guard stands (row 8),** subject to verifying that every equivalent authority-changing path is covered. An agent must not be able to change the Task, the binding, the world, the ceiling or any other governing context against which its own execution is evaluated. Removing a binding must never leave an executing agent with greater authority. Investigate whether an unbound agent receiving the operator ceiling is itself an unsafe default. Missing authority context should not produce authority expansion.
5.  **Close the steering vulnerability.** An agent must not be able to impersonate the operator through steering, message roles, labels, recording runs or any other indirect mechanism. Reuse the existing principal and actor-binding infrastructure. Agent-originated steering, if it is legitimately supported, keeps agent provenance and is never represented as operator instruction. No separate identity system.
6.  **Refine decision 9.** The restriction on arbitrary agent starts is accepted. Verify whether "the coding child agent only" is the correct generalized invariant, or only a restriction that fits today's implementation. The governing principle: delegated execution cannot acquire authority beyond its delegator's authorized delegation envelope. Reuse existing delegation and authority mechanisms. Do not build a generalized delegation framework if the existing restriction is sufficient for the present implementation.
7.  **Preserve historical evidence without laundering it.** Historical events with insufficient provenance are not retroactively trusted because they are replayed under containment. Distinguish historical application state from security-qualified evidence. Do not silently discard legitimate historical state, and do not manufacture retrospective security guarantees. Find the minimum migration and rebuild strategy, preserve recoverability, and report rejected, unqualified and incompatible historical events.
8.  **Keep containment claims capability-based.** `linux-bubblewrap` is the currently identified candidate, subject to execution-level verification. Linux itself is not the permanent security requirement. The requirement is effective, verifiable containment that satisfies the necessary integrity properties. Other providers become eligible when they demonstrate those properties, without a redesign of SLP. The launch-time determination is runtime-authored, protected from agent modification, and bound to the execution it describes. A requested posture or a configuration label is insufficient.
9.  **Implementation scope is not settlement sequence.** The invariant covers all nineteen projections before the generalized security claim is settled. Implementation and verification proceed incrementally, beginning with the shared enforcement mechanism and the authority-critical projections. Before new machinery is introduced, identify what can be reused, extended, consolidated or deleted.

**The invariant.** An event changes projected state only when it is established, from what the runtime recorded about the event's origin, that it came from a producer allowed to emit that event type. An event's type never establishes its own authority.

**What the runtime already records.** No field of the payload is consulted.

1.  Every stored event carries its `streamId` and its `runId` (Cognate `packages/events/src/types.ts:7-39`).
2.  The first event on a run stream, `run.started`, carries in its metadata the agent id and version and the principal that started the run (`packages/runtime-bun/src/service.ts:94-103`). A run stream is `run-<runId>` (`packages/runtime-bun/src/fold.ts:10`).
3.  A run can append to two places only. One is its own stream. The other is its shared-state thread, where the runtime fixes the type to `state.changed` (`packages/runtime-bun/src/executor.ts:471-523`). The run context exposes no other append. So an event on any other stream was appended by server-side code.
4.  The projection runner reads every event of every stream, in store order, and hands each to every projection (`packages/projections/src/runner.ts:132`). A change to a projection's version forces a rebuild from the first event (`packages/projections/src/types.ts:18-28`, `packages/runtime-bun/src/runtime.ts:402`).

**The three producers, from the implementation.**

| Producer | How a projection recognises it | Where it writes |
| --- | --- | --- |
| Recording run | A run of `agent.config` that the system principal started | What a capability decided. 29 places name this agent, in 22 files. The shared seams are `record`, `recordAndWait` and `recordSessionEvents` (`src/capabilities/workbench.ts:129-167`) and `recordWorkbenchEvents` (`src/capabilities/settlement.ts:27-33`). Settlement evidence, settlement records and the declared proof are written this way (`src/settlement/orchestrator.ts:107,146,186,197`, wired at `src/server.ts:1149`). Each kind of the recording agent mints a closed list (`src/agents/agentConfig.ts`) |
| Agent run | A run of `agent.coding` or `agent.harness`, started by anyone | About itself, through `ctx.emit` (`src/agents/agentCoding.ts`, `src/agents/agentHarness.ts`), and the operator guard's refusal record, emitted from whichever run was refused (`src/workbench/operatorGuard.ts:33-52`) |
| System recorder | Server-side code appending to a named stream | One `store.commit` call in all of `src/`: `src/workbench/lifecycleRecorder.ts:55`, which sets `runId: null` (`:50`). Besides the recorder's own methods, sixteen call sites in six files reach it: `src/server.ts:831,848,1011`; `src/workbench/safeMode.ts:91,116,122,137`; `src/capabilities/authorityGrants.ts:89,135,147`; `src/capabilities/mcpManage.ts:137,147,429,447`; `src/capabilities/capabilityBundles.ts:268`; `src/capabilities/capabilityRuntime.ts:247` |

**The mapping.** These are the only rows. An event type with no row is never applied. For a recording run, the row is not a judgment made here: it is the closed list of the kind that run was started with, and those lists already exist.

| Event family | Recording run | Agent run | System recorder |
| --- | --- | --- | --- |
| Task created, moved, contract updated | yes | no | no |
| Task status changed | yes | yes, and only the `finished` flag | no |
| Task activity, steer consumed, protection blocked | no | `agent.coding` only | no |
| Usage recorded | yes | yes | no |
| Authority elevated. Workflow, evidence, review, automation, steer enqueued, worker returned, capability registry, feedback, remote, browser, preview, terminal, checkout, bundle registered and pruned, session activation | yes | no | no |
| Decision recorded | no | any agent run | yes |
| Grant issued, revoked, expired | no | no | yes |
| Capability runtime enabled. Safe mode. Capability bundle and MCP lifecycle, integrity and validation failures, binding retired | no | no | yes |
| Remediation verified | yes | no | no |
| Settlement evidence and record, proof declared | yes | no | no |
| `workbench.kernel.observed.*` | no | no | no |
| Anything else | no | no | no |

**Two rows were wrong in the earlier version of this table,** which was reasoned family by family. Both were found by enumerating the write sites, and that is how the table is now kept:

*   *Remediation verified* had no producer. It has one: the recording run, on the same path every `workbench.*` type takes (`src/agents/agentConfig.ts:151-160`; the type is listed at `src/workbench/types.ts:241`). Two tests write it that way. No production writer was found. "Never applied" would have failed those tests.
*   *Settlement evidence and record* was given to the system recorder. It is written by a recording run: `recordWorkbenchEvents` starts `agent.config` with kind `workbench.recorded` as the system principal (`src/capabilities/settlement.ts:27-33`). Applied as drafted, the invariant would have refused every settlement record and every declared proof.

**A test enumerates the write sites.** It lists every `startRun` of the recording agent, every `commitBatch` call, and every emit site in the two agent loops, and it fails when one appears that the table does not cover. A new write site cannot change projected state without a row.

**What the mapping costs, and what it does not cover.**

*   An agent run can still emit a decision record. The invariant establishes which run produced an event, and not which line of code inside that run. A decision row stays local evidence, and the after-run audit is what corroborates it.
*   `agent.cognitive` re-emits a supplied event type from a run the system principal started (`src/capabilities/cognitive.ts:104-108`). It refuses any type outside its own closed set (`src/agents/agentCognitive.ts:10,34`), and its five callers pass literals outside the Workbench families. It gets no row.

**A confused deputy.** The owner's condition 2 says that system initiation does not establish semantic authority. Each route was read:

*   **Starting a recording run.** The action policy refuses `agent.config` to an agent principal. The system principal and the local operator stay allowed, because `settingsChange.ts:89,144` and `providerSwitch.ts:62` start such runs, and their kinds emit none of the authority families.
*   **A recording run's type.** Each kind emits a closed list. `workbench.recorded` emits `WORKBENCH_EVENTS` and `SESSION_EVENTS` and nothing else (`src/agents/agentConfig.ts:151-160`). A projection applies a recording run's events only when the system principal started that run.
*   **A recording run's target.** `containedWorkspace.ts` is the model: operator-only, a fixed agent, a fixed command kind, and one caller-supplied field, a path that is resolved and checked against the protected home and secrets directories (`:267-294`). `session.task.bind` resolves the session and the Task from projections and refuses a Task in another workspace (`src/capabilities/sessionTaskBind.ts:33-73`). The same check is still to be made for every other recording caller, by test.
*   **A caller-supplied event type.** No recording seam takes one. The one that accepts a type from its caller, `workbench.remote.record`, admits two types and refuses the rest (`src/capabilities/workbench.ts:606-611`). The in-run refusal seam (`ctx.emit` through `inRunEmit`, `src/capabilities/authorityGrants.ts:59-60`) passes a string, and every call site the investigation read passes the same literal.
*   **Starting an agent run from inside a run.** `subagent.start` forwards `agent` and `input` as supplied (`src/capabilities/subagentStart.ts:54-57`) and starts the child under an agent principal. The action policy restricts only Expert runs and allows the rest (`src/server.ts:446-470`). The only caller in the repository passes the coding agent (`src/agents/agentCoding.ts:882-886`). This route is closed at the policy rather than at the capability: an agent principal may start only a named child agent (decision 9). A pin inside `subagent.start` would then be redundant, and is not added.

**History.** The projection's version changes, so the whole projection is rebuilt under the mapping. Every stored event is judged again by its origin, and never by its age. An event from an authorised producer keeps its effect. An event whose origin is not authorised for its type is not applied. It is counted in a row `unattributed/<family>` that also holds its first and last store position, so the result of the rebuild can be read. Nothing is trusted for being old, and nothing is dropped without a count.

**No permissive fallback.** There is no rule of the form "trusted before store position X". A new folded type cannot be added without a row, because a test lists the reducer's `case` labels and fails on any that has none.

**Tests.**

*   *Legitimate writers.* Every capability that records today still produces the same projection rows, checked against the enumerated write sites. Settlement and the remediation marker are in that list, because the two of them are where the reasoned table was wrong.
*   *Unauthorised writers.* An `agent.coding` run emits a Task Contract change, and it is not applied. A recording kind that the operator started is not applied.
*   *Forged event types.* An `authority.`-prefixed type from an agent run, other than a decision record, is not applied. A type with no row is not applied.
*   *Indirect invocation.* An agent principal that starts `agent.config` is refused by the action policy. The same for any agent but the named child agent through `subagent.start`. A capability invoked by an agent cannot choose an event type.
*   *Historical replay.* A store written before the change rebuilds to the same rows. A planted unauthorised event in that store is not applied, and is counted.

**What this consolidates.**

*   The prefix filter at `src/projections/workbench.ts:13` goes. The mapping replaces it.
*   The operational mode's event needs no protection of its own. It has one row: system recorder only.
*   The guard on `task.create` and `task.contract.update` stays. It decides who may cause an authorised recording. The invariant decides which events count. Neither covers the other.
*   The recordable-type lists in `agent.config` stay. They bound what an authorised recording run will emit.

**What this does not do.** It does not protect the event store against direct modification. On a host where an allowed shell can reach the data home, the store is writable by what runs in it. Choice 3 bounds the consequence: the authoritative mode is refused where containment is not effective.

#### The two questioned families, and the four dynamic sites

**`workbench.kernel.observed.*` (three types).** Folded by the reducer (`src/workbench/reducer.ts:517-524`), listed in the types (`src/workbench/types.ts:270-272`), emitted by nothing. A plan describes a writer for it that the implementation does not contain (`.agents/plans/capability-bundles/design.md:1026`; investigator-read). The family gets the "no producer" row. An occurrence is counted, never applied.

**`workbench.capability_runtime.remediation_verified`.** Recorded by the recording run, today only from tests. It keeps that row.

**The four dynamic sites.** Four emits in the coding loop take their type from a value rather than a literal. Each was followed to the value:

| Site | Expression | What the value is | Folded by the `workbench` projection |
| --- | --- | --- | --- |
| `src/agents/agentCoding.ts:519` | the run-start decision | the constant `authority.decision.recorded` (`src/capabilities/runStartResolver.ts:149`) | yes, into a decision row |
| `:569` and `:658` | harness assembly and refresh | the constant `capability.harness.assembled` (`src/capabilities/runStartResolver.ts:197-198`, `240-241`) | no: the reducer has no case for it |
| `:925` | facts from `case.observe` | one of two constants, `world.candidate.frozen` and `verification.observed` (`src/capabilities/cognitive.ts:237-245`) | no: neither prefix is folded |

No model output, tool result or observation reaches an event type today. The safety rests on the contents of two capabilities, which is why each site is pinned by a test and not left to reading.

**Why the invariant is also applied at emit.** The projection decides what *counts*. It does not stop an event from being stored and handed to every other projection. The runtime's own emit already refuses three prefixes (`packages/runtime-bun/src/executor.ts:248-249`), so extending that refusal from a prefix list to the producer's row is a change to an existing seam and not a second mechanism. The table is the same one the projection reads. A type outside the run's row is refused and recorded, and no projection row changes in any projection.

#### Where else the class exists

The owner's objective is to eliminate the class of vulnerability, not to protect the marker. The class is wider than the `workbench` projection.

*   The runner hands every event to every projection (`packages/projections/src/runner.ts:132`).
*   Each `apply` function that was read matches on the event type and keys its rows by tenant. None of them looks at the stream.
*   `ctx.emit` refuses `run.`, `assignment.` and `observation.` only (`packages/runtime-bun/src/executor.ts:248-249`).

So an agent run that emitted one of the types below would change the projection that trusts it:

| Projection | Types it folds | What an emitted event would change | Anchor |
| --- | --- | --- | --- |
| `sessionTaskBindings` | `session.task.bound` | which Task a session's runs are offered, or that the session has none | `src/projections/sessionTaskBindings.ts:23-27` |
| `modelConfig`, `providerRoutes` | `model.configured`, `provider.deleted` | the endpoint and credentials the tenant's model calls go to | `src/projections/modelConfig.ts:13-40`, `src/projections/providerRoutes.ts:15-22` |
| `executionWorlds`, `workspaces` | `execution.world.connected`, `workspace.added`, `workspace.selected` | which world a workspace runs in: the input to the containment determination | `src/projections/executionWorlds.ts:19-27`, `src/projections/workspaces.ts:12-19` |
| `settings` | `settings.changed` | Workbench settings | `src/projections/settings.ts:15-18` |
| `plans` | `plan.mode.changed`, `plan.review.decided`, `plan.review.requested`, `plan.todos.updated` | the state of a plan, including its review | `src/projections/plans.ts:37-44` |
| `plugins` | `plugin.installed`, `plugin.uninstalled` | a plugin record, which carries an `implementation` | `src/projections/plugins.ts:12-18` |
| `taskCheckoutBindings` | `workbench.checkout.bound`, `workbench.checkout.removed` | which checkout a Task executes in | `src/projections/taskCheckoutBindings.ts:26-33` |
| `sessionHarnessBindings` | `session.harness.bound`, `harness.session.recorded` | which harness a session is bound to | `src/projections/sessionHarnessBindings.ts:22-29` |

**No instance was found.** Every emit in the coding loop passes a literal or a value fixed to a literal. The class is open and unoccupied. `sessionTaskBindings` matters most for this design, because the Task a run is held to is the gate's own input.

**Which projections judge the producer was choice 1.** Settled: every projection (decision 11).

#### One mechanism: the redesign against the nine requirements

This subsection is the redesign. It rests on a second reading of both codebases, done on 2026-12-07 after the nine requirements were given. Three decisions in it are the owner's and are marked **open**: where the mechanism is enforced (under "Enforcement"), how a recording says who caused it (under "Causation"), and what an unbound agent-started run gets (under "Unbound runs").

**Where Cognate has a seam, and where it has none.** The first question was whether a common enforcement seam exists before anything is added to nineteen `apply` functions. It does, at both boundaries, and nothing sits in either today.

| Boundary | What exists | Anchor | What is missing |
| --- | --- | --- | --- |
| Consumption | Every projection is registered through one option and folded by one runner. Projection code receives an event at one line. | `RuntimeOptions.projections` (Cognate `packages/runtime-bun/src/index.ts:63-64`); one runner per projection (`packages/runtime-bun/src/runtime.ts:389-390`); `apply` called at `packages/projections/src/runner.ts:164`. In the Workbench: one array of nineteen entries (`src/server.ts:1030-1050`) | Any hook. The runner's only option is `batchSize` (`packages/projections/src/runner.ts:4-7`). |
| Emission by a run | One function appends for a run. It refuses three type prefixes. | `packages/runtime-bun/src/executor.ts:244-251` | A declaration of what an agent may emit. An agent definition has `id`, `version` and `run`, and nothing else (`packages/runtime-api/src/types.ts:110-116`). |
| Who may do what | One governor decides every action and every capability invocation. "Nothing outside this file may call `ActionPolicy.authorize` or the user's kernel `Policy`." | `packages/runtime-bun/src/governed-operation.ts:8`, `:205-230`. The Workbench installs both policies beside each other (`src/server.ts:882-883`) | Event emission is not an action, and the action vocabulary is closed (`packages/runtime-bun/src/index.ts:19`). |
| Principal | `kind` is one of `user`, `agent`, `service`, `system`. "Identity of the caller as established by the transport's authenticator, never by the request body." | `packages/kernel-api/src/types.ts:22-25`; `packages/runtime-api/src/types.ts:182-186` | Nothing. Standing is built on this. |
| Durable origin | The run's first event carries in metadata the agent, its version, and who started the run. | `packages/runtime-bun/src/service.ts:97-103` | A record of who *caused* a run that the system started. |
| Delegation | The RLM path refuses authority outside the parent's, depth beyond the maximum, and a budget with no reservation. | `packages/runtime-bun/src/rlm.ts:554-566` | The same rule for a coding child run. |
| Execution containment | At every launch the binary is re-hashed and the namespace flags are applied. | `packages/execution/src/bubblewrap.ts:73-107` | A record for the execution. A result has `stdout`, `stderr`, `exitCode` and `timedOut` (`packages/execution/src/types.ts:32-37`). |
| Store | The shape of every event is validated. | `packages/store-sqlite/src/index.ts:205-207` | Writer authentication, and a writer field on the event. |

Two things follow. The store does not authenticate its writers, so everything below rests on the store being out of the agent's reach: condition 5, not a new mechanism. And the fold is the only place every event passes on the way to projected state, so it is the one place consumption can be judged.

**Origin: two recorded facts replace three producer classes.** The first design sorted producers into recording run, agent run and system recorder, by reading. The runtime records two facts, and standing follows from them and the table:

1.  *Which agent appended the event.* For an event with a `runId`, it is the `agent` in that run's first event. An event with no `runId` was appended by server-side code through the one `store.commit` call.
2.  *Which kind of principal started that run.* It is `startedByKind`.

| Recorded origin | Standing |
| --- | --- |
| Appended by server-side code | The type's rule: `decision`, `enforcement` or `observation`. The server writes what it decided, as the dispatcher does (`src/capabilities/capabilityRuntime.ts:245`, `src/server.ts:847-849`). |
| A run that a `user`, `service` or `system` principal started | The type's rule, for a recording agent. |
| A run that an `agent` principal started, whichever agent it runs | `claim`. |
| A run of an agent that asserts, such as the coding agent, started by anyone | `claim`. It is the run reporting about itself. |

The third row is what closes the indirect route. It does not matter which agent an agent principal starts. If that is the recording agent, every event it writes is a claim.

**Causation: a recording says who caused it. Owner's choice 3, settled 2026-12-07: Y.** The refusal of `agent.config` to agent principals stands, and the recording keeps the causal principal. The owner's rule: the authority to record a consequence is distinct from the authority to cause it. The two identities are not collapsed, and an agent is not given a privileged recording mechanism in order to preserve causal attribution.

The third row above has a condition that today's code does not meet. Every recording run is started by the system, including one that an agent's capability call caused. No field names the causer: `startedBy` is the system principal, and the recording kind travels in the erasable part of the run's first event. The existing attribution is ad hoc and in payloads: `actorId` and `actorKind` on a dispatcher decision, `by`, `actorKind`, `runId` and `causationId` on an Experts audit row (`src/experts/service.ts:385-386`), `sender` on a delegation message (`:465`). So the fold cannot today tell a person's recording from an agent-caused one by origin. X, starting the recording as the principal that caused it, was not taken: it would have granted agent principals the recording mechanism.

**Four roles, and the existing fact that establishes each.** The owner asked for the distinctions and not for four fields. Each is to rest on an identifier or a relationship the runtime already records:

| Role | Existing fact | Where the runtime records it |
| --- | --- | --- |
| Who caused or requested the operation | the run that made the capability call, and the principal that started that run | that run's first event: `agent`, `startedBy`, `startedByKind` (Cognate `packages/runtime-bun/src/service.ts:97-103`); and its invocation records, one per capability call |
| Who was authorized to perform it | the capability decision | the invocation outcome on the calling run; a guard's refusal record |
| Who is authorized to record the result | the recording run's agent, and its starter | the recording run's first event |
| Under which authority context | the causing run's Task and binding, and the policy in force | the causing run's own records |

**The link between a recording and the run that caused it.** A first design used the correlation id, in the form the runtime already uses for an RLM child, `rlm:<parentRunId>:<invocationId>` (Cognate `packages/runtime-bun/src/service.ts:95`), and the Workbench for a coding child, `subagent:<parentRunId>:<id>` (`src/capabilities/subagentStart.ts:57`). *It was superseded the same day.* The id is supplied by whoever starts the run, so it cannot be the proof. The reading that led there is kept, because its facts are still the facts: The runtime writes the correlation id into every envelope of the recording. **It is a pointer, and not a proof.** The owner's seventh constraint for choice 4 says that a caller-supplied correlation identifier alone is not proof of causation. It was verified on 2026-12-07, and the reading found three things:

*   *The id is not runtime-controlled.* `startRun` takes it from the request (`packages/runtime-bun/src/service.ts:95`). For a recording, the requester is server code.
*   *The runtime does not author the link today.* The only context it keeps per invocation holds the capability and its approval, and no run id (Cognate `packages/runtime-bun/src/invoker.ts:24-38`, `:41`, `:109`). Nothing else in the runtime packages carries an ambient identity. So a run started by a handler's own code is started under whatever caller that code passes.
*   *The runtime's own records can validate it.* A capability call's outcome record is written only after the handler returns (Cognate `packages/runtime-bun/src/executor.ts:325`, `:343-344`), with the step and the exact capability in metadata (`:350`). A recording that the handler started commits its first event between the calling run's previous event and that outcome record.

So a first design validated the pointer against records the runtime wrote: the causing run exists, the recording starts after a named event, and a compatible invocation is recorded afterwards. **The owner rejected that as a security fact, and was right.** Temporal order and a compatible capability establish plausible causation. They do not establish actual causation:

*   A recording started inside a run, whose seam gives no pointer, reads as a direct act. That is the laundering direction.
*   Two concurrent invocations of compatible capabilities cannot be told apart.
*   A pointer to some other run passes whenever that run later makes a compatible call.

**The limitation, stated.** No existing runtime record establishes which invocation caused a run to start. Cognate writes an invocation's outcome after the handler returns, and writes nothing when it begins.

**The smallest necessary mechanism.** One structure already exists for the question "which call is in progress". The invoker keeps one context per call, so that an approval is relied on only by the call it was granted for (Cognate `packages/runtime-bun/src/invoker.ts:24-41`, `:109`). The executor already hands the invoker the calling run's id (`packages/runtime-bun/src/executor.ts:315`). The context does not keep it. Three touches make the runtime the author of the link:

1.  The invoker's per-call context keeps the calling run's id and the invocation's step. The executor already has both (`executor.ts:257`, `:315`).
2.  A run start reads that context. The service is built beside the invoker and already reaches the rest of the runtime through the same core (`packages/runtime-bun/src/service.ts:24-58`).
3.  When a run is started inside an invocation, its first event records which run and which invocation started it. That is `run.started` metadata, which the runtime already writes (`service.ts:97-103`), on the rule the RLM start already follows: "everything about the run comes from the aggregate, not the caller" (`service.ts:38`).

**What follows.**

*   No recording seam can omit the link, and none supplies it. The correlation id is no longer read for standing.
*   Concurrent invocations each carry their own context, so each is identified exactly.
*   A misleading correlation identifier changes nothing.
*   The three checks of the first design are deleted.
*   The same runtime fact serves authority conservation where it is the same fact: a child run's delegator is the run that caused it, and is read from its first event. Cause and delegation are still two facts. See "One authority model".

**The tests the owner asked for,** in the Cognate conformance suite: two concurrent invocations of compatible capabilities, each starting a recording, and each recording naming its own step; one capability called twice, and two distinct steps; a recording started with a misleading correlation id, and the link naming the true invocation.

`causedBy` as a field in a payload is not introduced. The fact is one the runtime records about a run, in the record it already writes.

**The owner's first consideration on this mechanism.** *Absence of the context must not establish that an action came directly from a human.* The first rule here said that a link in the first event means a run's act and that no link means a direct act. That is the same error in another place. No link means only that nothing tracked was in progress. Server code can start a run at boot, from a timer, from a listener, or from work a handler deferred. So the runtime records which of three things was in progress.

**The owner's correction, 2026-12-07: cause and delegation are two facts.** The first table here gave each cause a standing. That made the cause confer authority. It is withdrawn. *Causation answers why an execution exists. Delegation answers whose authority it may exercise.* The same runtime facts serve both where they are the same fact. They are not assumed to mean the same thing.

| In progress when the run started | Cause. What the first event records | Delegation. Whose authority the run may exercise, and where it is read |
| --- | --- | --- |
| An invocation made from a run | the run and the invocation | that run. Here the two are one fact: the handler that caused the start is the delegator. An upper bound, and never a grant |
| An invocation made through the service, which is the API path | that it came through the service, and the caller the transport authenticated | that caller. A `user` principal here is the operator directly, and rule 1 of authority conservation applies |
| Nothing. The runtime's own machinery: a listener, a sweep, a timer | nothing in progress. What the machinery was told is in its own records, such as the run that ended | none from any handler. The system's own act. Where a delegation exists, a record names it, and it is read from that record and not from the cause |

A service invocation made from inside a run has the run as its cause and the run as its delegator, because a run context was in progress.

**The settlement listener.** Its recording is causally descended from the handler whose commit ended the run. It inherits none of that handler's authority, and it is not an agent-initiated action. Two things make that so. The runtime leaves the invocation context before it calls the listener, so the handler's approval and escalation are out of the listener's reach as well. And the recording's first event then says that nothing tracked was in progress. The descent stays readable, because the settlement record names the run it settles (`src/settlement/orchestrator.ts:146`). That is attribution, and it carries no authority.

**Verified 2026-12-07, by reading.** Each result becomes a Cognate test.

*   *Concurrent and nested calls.* Each call builds its own context and enters it as its own scope (Cognate `packages/runtime-bun/src/invoker.ts:91`, `:109`). The outer context is never reused for a nested call. It is touched once, by the owning call's own authorization, and only for the same capability (`:52-59`).
*   *Asynchronous execution.* A handler's own deferred work, a timer or an unawaited promise, keeps the context. That is truthful. The invocation's code scheduled it.
*   *Cancellation and the governed deadline.* The invoker's race returns early, and the handler is not preempted. Its code can keep running in the context until it returns (`invoker.ts:110-111`). A run it then starts is attributed to that invocation. That is truthful as well.
*   *Callbacks the runtime owns or hands out.* **This one fails today.** A store's commit listeners run synchronously inside the commit that fired them (Cognate `packages/store-sqlite/src/index.ts:392-394`). So a listener runs in the context of whichever handler made the commit, and a chain it starts inherits that context. The Workbench's settlement listener does this: it fires on a committed event and starts a recording without waiting for it (`src/settlement/orchestrator.ts:212-214`, `src/server.ts:1154`). The RLM worker defers with a timer from its own listener (Cognate `packages/runtime-bun/src/rlm.ts:492`). **The rule: the runtime leaves the invocation context before it calls a listener, its own or one a host registered, and before it runs a callback of its own.** A recording a listener then starts is the system's own act. Nothing in Cognate leaves the context today.
*   *Runs the runtime starts itself.* There are three sites. One is the API. One starts an RLM child from the worker, outside any invocation. That is the runtime acting on its own, with the caller rebuilt from admission facts (Cognate `packages/runtime-bun/src/service.ts:210-232`). One starts an RLM child inside the parent's `rlm.invoke` invocation (`:235-268`), and will record that.

**A limit on the second row, found in the Workbench: the schedule evaluator.** The runtime takes a caller as the transport established it. That is its own rule for a caller. It cannot tell a caller the transport authenticated from one that host code constructed, and nothing on the context verifies origin. The Workbench constructs one. The schedule evaluator invokes capabilities from an interval as the creator of the schedule, with kind `user` (`src/schedules/evaluator.ts:156-159`, `src/schedules/service.ts:192`). That presents a delegated act as a direct human act.

**The owner's rule: scheduled execution is delegated execution.** The cause of a scheduled run is the schedule's occurrence. It runs from an interval, so it is the Workbench's own machinery and nothing tracked is in progress. Its delegation is the schedule's creator, as the schedule records them, at the revision the occurrence was reserved under. The evaluator already revalidates the dispatch as the creator before it invokes (`src/schedules/evaluator.ts:157`), so authority the creator has lost is not exercised. The source and the ceiling of authority are the creator's. The acting principal is not. No approval-only and no operator-only authority passes to a scheduled run, and its records are never attributed to the creator as a person acting.

**The rule for the Workbench: no code constructs a `user` principal.** Scheduled work runs under a principal that is not `user`. The kinds that exist are `user`, `agent`, `service` and `system` (Cognate `packages/kernel-api/src/types.ts:22-25`). Its authority is read from the schedule's own record, as a delegation. A Workbench test enumerates every construction of a principal, and fails on one of kind `user` outside the transport's session lookup. The other callers of `service.invoke` pass a system caller or a transport caller (`src/experts/bridge.ts:181`, `src/remote/mobile.ts:544`). *For the Workbench plan:* which kind that is not `user` the evaluator uses, and how a run is shown to come from a schedule. A schedule targets an Expert run, which is outside the first slices (Q26). The rule is settled and its mechanism is not.

**The Workbench paths that record outside a handler,** read the same day. At boot: the root-grant seed, the safe-mode records, the settlement sweep. On an interval: the grant-expiry sweep, the observation drain, and the terminal and harness reapers, each of which can fire a close hook that records. In a handler's chain: the settlement listener, the MCP ledgers written without waiting, the preview stop. Under the rule above each of these is the system's own act, and none is attributed to a person.

*   A capability handler's context carries `runId` and `causationId`, both set by the runtime when the call comes from inside a run (Cognate `packages/kernel-api/src/types.ts:91-99`; `packages/runtime-bun/src/executor.ts:315`).
*   `startRun` accepts a correlation id with no validation beyond non-empty (`packages/runtime-bun/src/service.ts:95`; `packages/events/src/validate.ts:26`), and writes it into the run's first event and into every later envelope (`service.ts:111`; `executor.ts:150`).
*   A run's first event holds `startedByKind`. The run view does not expose it (Cognate `packages/runtime-api/src/types.ts:144-156`), so the fold reads the first event itself.
*   "Who was authorized to perform it" is on the calling run: each `run.invocation` carries the policy decision in metadata, and is written when the capability throws (`packages/runtime-bun/src/executor.ts:344-357`).

`causedBy` is not introduced. A field is added only if a test shows that the three checks cannot be made from what the runtime records.
**Three rules that follow from the owner's.**

1.  *A call from outside a run is recorded as the caller.* When the caller is a `user`, `service` or `system` principal, the recording is started as that principal, so the operator's recordings are attributable with no field. Today every seam starts the recording as the system principal.
2.  *A call from inside a run is recorded by the system and tied to the run by the runtime.* The recording is started by the system principal. The runtime records in its first event which run and which invocation started it. A recording caused inside a run is a run's act, and its events establish only what a run may cause. Whoever started the causing run makes no difference: a call from inside a run is never a human act.
3.  *Recording is not approving.* A trusted recording run may record an unauthorised attempt, a refusal or an agent's assertion. The record exists as evidence. It gives the attempt no authoritative status, and the recorder's authority does not reach approving, authorizing or settling what it recorded.

**A consequence for the first slice.** A Mediation Record is evidence of an enforcement act, so it cannot be written on the agent's own stream, where everything is a claim by origin. It is written by the gate's server-side code through the system recorder, as the capability dispatcher already writes its decisions (`src/capabilities/capabilityRuntime.ts:245`, `src/server.ts:847-849`), and its correlation id names the run it decides about.

**The table: one declaration, typed, and kept complete from the write sites.** The owner asked that existing typed definitions become the source of truth and that no registry be maintained by hand beside them. What exists:

*   `WORKBENCH_EVENTS` is a constant array with a derived union, `WorkbenchEventType` (`src/workbench/types.ts:179-278`). `SESSION_EVENTS` is the same (`src/agents/agentConfig.ts:20-21`).
*   The reducer takes `eventType: string`, so an unknown case compiles and nothing checks exhaustiveness (`src/workbench/reducer.ts:34`).
*   The `capability.*` and `authority.*` types, the settlement types, the loop's own emissions and the MCP records are literals in the files that write them. There is no list.

So the declaration extends what exists:

| Declaration | Says | Typed against | Source |
| --- | --- | --- | --- |
| Per event type | which standings establish it, and whether a claim may, and for what target | the union of the event type lists | `WORKBENCH_EVENTS` and `SESSION_EVENTS` as they are; one constant list for each family that has none, collected once from the literals now scattered |
| Per agent | which event types it may emit, and whether it records or asserts | the same union | the recording agent's per-kind lists, which exist (`src/agents/agentConfig.ts:151-160`); one list for each other agent |
| Per capability | who may call it, which event types it may cause, and whether it changes governing context | the event union and the capability ids | declared where the capability is provided |

The reducer's parameter becomes the union, so a type with no `case` fails the build. The per-type declaration uses `satisfies` over the union, so a new event type fails the build until it has a rule. **A newly introduced event family cannot acquire authoritative meaning by being added.**

**Enforcement: two boundaries, one policy. Owner's choice 2, settled 2026-12-07: A.** The Cognate runtime enforces at both boundaries, because it owns the execution and the projection lifecycle. The Workbench supplies its policy, and is not responsible for seeing that every execution path invokes it. A Cognate release and a dependency bump are accepted as the cost of removing duplicated enforcement and bypass opportunities.

The Workbench's policy answers two questions from the table. It is pure and local: it reads no network and no authority, because a rebuild may judge a whole log. The runtime asks them at two places.

*   **At emission.** Every event a run's execution appends is asked of the policy as `event.emit`, with the run's principal as the caller. A denial is refused, and the runtime records the refusal in the `run.` family that only the runtime may emit. A recording is asked at the same place, because a recording run appends through the same function.
*   **At consumption.** Every projection receives an event only after the policy has answered `event.emit` and `event.establish` for it, with the original producer as the caller. This is the single check that replaces nineteen.

The policy is installed once, in the `createRuntime` call that already installs the capability policy and the action policy (`src/server.ts:882-883`). **A newly registered projection cannot escape it**, because there is one registration array and the runner applies the check behind it.

**The owner's six constraints on the Cognate change, in substance.**

1.  **Cognate stays domain-agnostic.** It provides the mechanism. It encodes no Workbench event family, Task semantics, SLP mode or application-specific producer relationship. Investigate whether the existing runtime authorization interfaces can be extended, rather than introducing another policy abstraction.
2.  **Configuration is optional. Enforcement is not, once configured.** Existing consumers keep working without the policy. When a host requires enforcement, every applicable emission and projection path passes through it. A missing hook, an incompatible runtime version, an unavailable policy or an enforcement failure prevents the authoritative mode. Verify that no alternative registration, recording, replay, recovery or capability-execution path bypasses it.
3.  **Containment evidence is bound to the actual execution.** The determination comes from the provider or from the kernel's record, and the executing agent cannot supply or change it. SEA-Forge's containment mechanisms and evidence structures are reused. No parallel containment registry. A successful probe is not evidence that a later execution was contained. The evidence is associated with the specific execution, failed, interrupted and cancelled executions included where relevant.
4.  **Admission and authority stay distinct.** Emission-side enforcement keeps unauthorised events out of the execution path. Projection-side enforcement keeps them from establishing state, during replay included. Both read one policy source. The two boundaries do not have the same context and need not reach the same decision. Historical replay evaluates the original producer and its authority context, and never the authority of the process doing the replay.
5.  **Conformance tests at three levels.** Cognate's tests establish the generic properties without the Workbench. The Workbench's tests establish its policy and its domain relationships. Integration tests establish that the whole holds under effective containment. A new projection and a new emission path cannot silently escape.
6.  **Converge before adding.** Inspect the runtime, the event registry, the projection runner, the authorization interfaces and the SEA-Forge containment integration. Extend and consolidate before adding a service, registry, dependency or layer. The three changes are acceptable in principle. If fewer changes give the same guarantees, the smaller implementation is preferred.

**What the reading found for those constraints (a third pass on Cognate, 2026-12-07).**

*Constraint 1, the policy interface.* The existing interface can carry the policy, so no new one is introduced.

*   The kernel `Policy` cannot. Its request describes a capability invocation and nothing else: `operation: "invoke"` and a capability contract (Cognate `packages/kernel-api/src/types.ts:69-77`).
*   The `ActionPolicy` can. It decides a named action for a caller and a resource, and returns allow or deny with a reason (`packages/runtime-bun/src/index.ts:17-20`). Two actions join its closed vocabulary: `event.emit` and `event.establish`. The resource is the event type. The caller is the producer, as the runtime recorded it. The request gains one optional field for what a caller cannot hold: the agent that appended.
*   A binary decision gives the three treatments, because consumption asks both questions. Refused if `event.emit` is denied. Applied as a claim if `emit` is allowed and `establish` is denied. Applied if both are allowed.
*   The governor is the only caller of the policy (`packages/runtime-bun/src/governed-operation.ts:8`, `:227`). Today it decides one class locally and never sends it to the external authority: a system read (`:144-147`, `:212-214`). The two new actions join that class. The governor caches nothing, and fails a decision when the external authority cannot answer (`:216-222`). A rebuild over a whole log cannot depend on it.
*   What an agent may emit is a rule in the Workbench's policy. The per-agent declaration named in choice 2 is dropped. That is one change fewer for the same guarantee.

*Constraint 2, optional, and then not optional.* An existing consumer's policy denies by default ("no rule matched", `packages/kernel-api/src/policy.ts:11-21`). If the runtime asked it about events, every run would stop appending. So the runtime asks only when the host requires enforcement, through one option on `RuntimeOptions`. Without the option, nothing changes for an existing consumer. With it, the runtime refuses to start unless the installed policy answers both actions, and the Workbench's startup check for the authoritative mode refuses unless the runtime reports that enforcement is on.

*Constraint 2, every path.* Two facts decide where the two lines go.

*   *All folding passes through one line.* Startup catch-up, rebuild, retry and live following each end in `runOnce`, `applyBatch` and `apply` (Cognate `packages/projections/src/runner.ts:45-67`, `:102-109`, `:162-164`). One check there covers replay, recovery and live folding alike, and covers the cognition index too, because the same runner folds it.
*   *A run's execution appends through one function,* which commits at one place (`packages/runtime-bun/src/executor.ts:136-203`, commit at `:167-182`). A check in `emit` alone would miss every other run append: steps, invocations, artifacts, waits, the run's terminal events and its shared-state writes. The emission check goes in `append`.

What is left outside those two lines, and why each is not a bypass:

| Path | Why it is not a way for a producer to emit |
| --- | --- |
| Run start, cancel, state updates, observation intake, assignment events, RLM control events, continuations, artifacts, the erasure tombstone | Written by runtime code, with a type the runtime fixes. An executing agent influences neither. A Cognate conformance test names them, and fails when an append path appears that is neither behind the check nor on the list. |
| A projection registered before `createRuntime` | It is folded by the same runner, behind the same line. There is no way to add, replace or wrap a projection afterwards (`packages/runtime-bun/src/index.ts:115-140`). |
| Projection rows written through the store handle | `commitProjection`, `failProjection` and `resetProjection` check a position and nothing else (`packages/store-sqlite/src/index.ts:326-347`, `:514-526`). That is host code, inside the trust boundary. A Workbench test asserts that the Workbench never calls them. |
| The store handle itself | The same boundary as the store. Condition 5. |

One item on that list is flagged for the Cognate plan and is not this design's to settle: the continuation layer trusts its caller and runs under an allow-all policy (`packages/runtime-bun/src/runtime.ts:79-80`).

*Constraint 3, and the owner's fifth constraint: the evidence structure.* Cognate shares no containment structure with SEA-Forge today, and nothing in `packages/execution` uses a SEA-Forge sandbox. The owner accepted that, and ruled out forcing a dependency for a nominal reuse. What is asked is the minimum common semantics, compatible with the structures that exist. SEA-Forge's were read on 2026-12-07:

*   *The record an execution leaves.* `ExecutionResult` carries the status, the exit code, the output paths, the start and end, and `lifecycle_containment`. Of that field the source says: "Set explicitly by every backend — never defaulted into silence" (SEA-Forge `crates/sea-forge-core/src/types.rs:628-639`).
*   *What held, from a closed vocabulary.* `LifecycleContainment` is "claimed by the sandbox backend that executed it". It has a variant for each mechanism and one, `NoProcess`, for a spawn that never succeeded (`types.rs:571-627`). Its `pid_namespace` variant is what a bubblewrap execution is, because `--unshare-all` includes the pid namespace (Cognate `packages/execution/src/bubblewrap.ts:80`).
*   *How an execution ended.* `ExecutionStatus` keeps `SpawnFailed` and `TimedOut` apart from `Completed`. It keeps a violation *observed* from the jail apart from one merely *suspected* from output the child controls (`types.rs:558-570`).
*   *Coverage is explicit.* The OpenShell prover's envelope carries a result, a reason, a counterexample and the domains covered. A required domain that is not covered is an error (SEA-Forge `crates/sea-forge-sandbox/src/openshell.rs:822-872`).

**The minimum common semantics.** An execution-bound containment record says four things, in the shapes above and in no fifth format:

1.  How the execution ended, in `ExecutionStatus`'s terms.
2.  What lifecycle mechanism held, in `LifecycleContainment`'s terms, `no_process` included.
3.  For each required property, whether it was shown, in the prover's terms of result and coverage. A property not shown is stated as not shown, and is never read as shown.
4.  Which execution, in which world and from which provider, so that the record cannot be moved to another execution.

Cognate's result today has `stdout`, `stderr`, `exitCode` and `timedOut`, and a failed spawn throws. The showing is added in those four terms.

*A correction to earlier text in this draft.* I gave three levels of a ruleset status as a SEA-Forge structure. They are the Landlock library's own status, which SEA-Forge reads back. What SEA-Forge contributes is the rule: the status is read back, and anything less than fully enforced is refused (`crates/sea-forge-sandbox/src/jail.rs:141`, `:154`).

*Constraint 3, executions that do not return.* `launch` returns a result on a non-zero exit and on a timeout (Cognate `packages/execution/src/bubblewrap.ts:89-91`, `:102-105`). It throws on an abort and on an output overflow, and a spawn failure propagates unwrapped (`:75`, `:95-98`, `:103-104`). It exposes no callback and no child pid. A field on the result alone would lose the showing for exactly the executions that were interrupted. So the showing is delivered two ways: on the result, and through one callback that the provider calls as soon as it has read the kernel's record for the child. A spawn that never produced a child produces no showing. The absence is stated in `LifecycleContainment`'s own terms, `no_process`, and is never read as shown.

*What is to verify for the callback.* The owner accepted it in principle, on three conditions, and each is a test in the Cognate plan:

*   *Runtime-controlled.* The provider calls a listener the runtime registered. It is not a parameter of the execution request, which the agent's tool call fills.
*   *Bound to the one execution.* The showing carries the provider's execution id and the pid the provider read. The provider is the parent of that process and of no other.
*   *Not silently lost.* A finished execution with no showing and no callback is treated as not shown. The Workbench records the receipt of each showing, so a missing one is a visible gap and not a default.

*Constraint 5, three levels of test.*

| Level | What it establishes, without the level above |
| --- | --- |
| Cognate | A run cannot append a type the policy denies. A projection does not receive an event the policy refuses. A rebuild judges the recorded producer and not the replaying process. An append path or a projection outside the two lines is caught by the conformance test. A host that has not required enforcement is unaffected. A host that has required it cannot start without a policy that answers. |
| Workbench | Its policy gives each event type the standing the table says. Its legitimate writers still produce the same rows. An agent run's `session.task.bound`, `workbench.task.contract.updated` and `model.configured` change no row. Its write sites are all declared. |
| Integration | Both hold together under effective containment, with a showing on every execution the claim relies on. |

*Constraint 6, what is smaller than was proposed.* Choice 2 named three changes: an agent declaration, a runner hook and a field on the result. The reading leaves less, and no new service, registry, dependency or layer:

| Cognate | Change |
| --- | --- |
| `ActionPolicy` | Two actions and one optional request field |
| Governor | The two actions decided locally; one method that asks them of an event |
| `RuntimeOptions` | One option that requires enforcement |
| Projection runner | One optional admission function, called at the one line |
| Executor | One check in `append` |
| Execution result | One optional showing, and one callback |
| Continuation service | Its policy is wired to the host's, with the record's type. A run whose first event has no `startedByKind` does not resume as `user` |
| Run start | A run's first event records what was in progress when it started, read from the runtime's own call context: an invocation from a run, naming the run and the invocation; an invocation through the service; or nothing. The runtime leaves that call context before it calls a store's commit listeners, so a listener never inherits the invocation that caused the commit |
| Observation, in Cognate's RealityTrace package | One optional extension on an observation, carrying the decision fields of the tool call it is made for. It is on the list since choice 6 was settled as A |

The two rows before the last follow from the owner's third constraint and from the concern left open at choice 5. They were the only additions to the list since choice 2. The last row comes from choice 6.

One consolidation follows in the Workbench and is left to the detailed plan. `worldMatrix` is a table of labels by provider kind (`src/capabilities/execSpawn.ts:50-58`). Whether `decideContainment` takes the showing once an MCP server runs is part of that plan. Its security-decision role is settled under "One source of truth for the determination".

**The owner's six further constraints, given with choice 3, and what each requires.**

1.  *Causal and authoritative provenance are both kept.* Under "Causation". Causal provenance is runtime-bound and is never an assertion supplied by the agent.
2.  *Row 14 is accepted in principle,* subject to the detailed implementation. `event.emit` and `event.establish` stay distinct: an event may exist as evidence of an assertion or of an attempted operation without being authorized to establish the state it describes. Three things are to verify in the Cognate plan:
    *   *Admission keeps the distinction.* A claim never reaches `apply`. The runner gives a claim-standing event to a separate method, `record`, which a projection may implement for evidence and which cannot establish state. A projection without `record` does not receive it. A refused event reaches neither. It stays in the log, and the runner counts it.
    *   *Checking `append` cannot recurse, and cannot silence the runtime.* The runtime's own event families are not asked of the policy. The refusal record is one of them, so its own check cannot refuse it. A lifecycle event, a failure, a cancellation or an integrity record is appended whatever the policy says, and whatever the policy does. The policy is asked only for types the runtime does not own. *Read 2026-12-07:* no list is kept. The check is applied to an append that comes from `emit`, and to no other. Every other append is made by runtime code, with a type it fixes. The three reserved prefixes already mark what an agent may not emit (`packages/runtime-bun/src/executor.ts:248-249`). A Cognate test asserts that no append outside `emit` takes its type from a value.
    *   *No recursive authorization.* An `event.emit` decision reads the policy table and stored facts. It calls no capability and starts no run.
3.  *The continuation layer is resolved before the claim is settled.* Under "Continuations".
4.  *Enforcement is deterministic and safe under replay.*
    *   *Local, and the host's.* `event.emit` and `event.establish` are decided by the host's configured policy and by nothing else. The executing agent controls an event's type and its payload. It cannot reach the policy, the recorded origin, or the caller the fold passes, which is the original producer.
    *   *The same decision after a restart.* A fold after a restart reads only the events after its checkpoint. A run that produced one of them started earlier, so its first event is not read again. The admission function reads that first event when its cache is cold. The fact is the same stored fact, so the decision is the same. *Read 2026-12-07:* the runner reads only after its checkpoint (Cognate `packages/projections/src/runner.ts:121-132`), and a rebuild is the only way to re-read from the first event. The run's first event is read through `readStream` on the run's stream (`packages/runtime-bun/src/fold.ts:10`).
    *   *A policy version, bound with what exists.* A decision must be reproducible, so a reader must be able to tell which rules produced a row. The Workbench's policy carries the digest of its own table. Each projection's version includes that digest, so a change to the table rebuilds every projection, as a version change already does (Cognate `packages/runtime-bun/src/runtime.ts:402`). Each refusal report names the digest. Nothing retrospective is qualified: an older row was produced under an older digest, and says so. *Read 2026-12-07:* Cognate computes and records no digest of any policy today. A projection's version is a free-form string, compared by exact inequality (Cognate `packages/projections/src/types.ts:21`, `packages/projections/src/runner.ts:121-124`), so the digest goes there and needs no new field. A policy decision's `policyId` and `reason` are recorded on `run.invocation` (`packages/runtime-bun/src/executor.ts:354`), so an emission refusal carries the digest in the reason the policy returns.
    *   *A startup check that establishes more than two handlers.* When enforcement is required, the runtime establishes that it is active. It asks the policy a probe question for each action and requires a decision. It confirms that the runner and the executor were built with the check. It records one runtime-owned fact that enforcement is active, with the policy digest. The Workbench's startup check for the authoritative mode requires that fact. It does not infer enforcement from the presence of handlers.
5.  *Containment evidence converges across the ecosystem.* Under "Constraint 3 and the owner's fifth constraint".
6.  *One source of truth for a security determination.* Under "One source of truth for the determination".

**Conformance checks: the six, as tests.** Each is one test or one build failure.

| The owner's check | How it is detected |
| --- | --- |
| A write site with no applicable declaration | A test lists every `startRun` of the recording agent (28 sites, 22 files), every `commitBatch` call (16 sites, 6 files) and every emit in the agent loops, and fails on one that writes a type no declaration covers. The first table in this design had two wrong rows; this test is why the next one will not. |
| A projection consuming an authoritative event with no applicable policy | The build: a projection's declaration names event types, and the per-type declaration must have a rule for each. At runtime, a type with no rule is refused. |
| An unauthorized producer emitting a legitimate event type | At emission, the refusal and its record. At consumption, the event is refused in every projection. Tested with an agent run emitting `session.task.bound`, `workbench.task.contract.updated` and `model.configured`. |
| An authorized producer exceeding its target or authority context | The claim rule's target: a claim may concern its own session, run and Task, and nothing else. Tested with an in-run recording that names another session. |
| Historical events acquiring authority through replay | The rebuild test under "History and migration". |
| A newly registered projection bypassing enforcement | The mechanism is installed at the one registration point. A test lists the registered projections and fails on one that reached the runtime without passing through it. |

**Reuse, extend, consolidate, delete.** The owner asked for this before any new machinery.

| Action | What |
| --- | --- |
| Reuse as it stands | The principal kinds and the rule that identity comes from the transport. `startedBy` and `startedByKind`. The recording agent's per-kind type lists. The capability policy and the action policy, installed in one call. The one projection registration array and the one runner. The existing operator guard. The existing "data, not authority" label for non-operator text. SEA-Forge's record categories. |
| Extend | The `as const` event lists, with one list per family that has none. The agent definition, with what it may emit. The capability's `provides` declaration, with who may call and what it may cause. The recording seams, with the caller (X) or with `causedBy` (Y). The `ExecResult`, with the execution's containment showing. |
| Consolidate | Three producer classes into two recorded facts. The ad hoc attribution fields into one rule. The reducer's `string` into the union. The three reserved emit prefixes into the runtime's own rows of the same table. Nineteen `apply`-level checks into one. |
| Delete | The prefix filter at `src/projections/workbench.ts:13`, once subsumption is demonstrated. A pin on the child agent inside `subagent.start`, which the admission rule makes redundant. The two local copies of the operator check (`src/capabilities/taskCheckout.ts:47-48`, `src/capabilities/settlement.ts:91-92`), if the shared guard covers them. |

**Governing context (requirement 4).** Row 8 stands, and the reading found more paths than the two it named. An agent principal can reach these, and none has an actor check:

| Capability | What it changes | Anchor |
| --- | --- | --- |
| `session.task.bind` | which Task a session is bound to, or that it has none | `src/capabilities/sessionTaskBind.ts:33-73` |
| `task.move`, `task.create`, `task.contract.update` | the Task, its scope, its contract, its bindings | `src/capabilities/workbench.ts:195`, `:261`, `:306` |
| `task.status.change` | a Task's status. The gate collects protected paths from non-terminal Tasks only (`:409-411`), so a status change can drop a protection. *To verify by test* | `:323-341` |
| `workspace.select` | which workspace is current, and it can add one | `src/capabilities/workspaceSelect.ts:45-61` |
| `provider.activate` | which model and endpoint the prompts go to | `src/capabilities/providerSwitch.ts:143-163` |
| `settings.change*` (eleven) | Workbench settings, containment quotas included | `src/capabilities/settingsChange.ts:88-144` |
| `capability.bundle.activate`, `.deactivate` | activation rows, which carry ceilings. Gated by a decision, not by actor kind. *To verify* | `src/capabilities/capabilityRuntime.ts:429`, `:530` |
| `subagent.start` | any child run | `src/capabilities/subagentStart.ts:54-57` |

The rule is one sentence: **a run cannot change the context against which its own execution is evaluated.** It is enforced once. A capability that changes governing context declares it, and the place capabilities are provided refuses a call from inside a run and records the refusal with the existing guard. It is not a guard written into each handler. The derivation keeps the list complete: a capability that records an event type only a `decision` may establish must be declared governing, and the test fails if it is not.

**Removing a binding never widens.** `task.move` and `session.task.bind` are in the table above. After the guard, no agent can remove a binding. What an unbound run is then given is the next subsection.

**Steering (requirement 5).** The facts:

*   `steer.enqueue` checks the mode and the text, and not who called (`src/capabilities/workbench.ts:579-585`).
*   The UI and the mobile client steer by writing the run's shared state (`src/ui/App.tsx:5227`, `src/remote/mobile.ts:509-510`). The item is `{ id, text }` and carries no origin. The runtime does record the actor on the state event's metadata (Cognate `packages/runtime-bun/src/service.ts:160-181`), and the loop does not read it.
*   The loop drains both sources and pushes the text as `role: "user"`, labelled `[user steering] ` (`src/agents/agentCoding.ts:612-625`, `src/workbench/steering.ts:129,133`).
*   The same loop already labels two other non-operator sources as "data, not authority" (`src/agents/agentCoding.ts:641-644`, `:659-660`). Steering is the one that claims the person.
*   No caller of `steer.enqueue` exists in the repository outside the capability itself.

**Row 12, a default for the owner to overturn.** Agent-originated steering is not supported today, so it is closed, and the label is made true by construction:

1.  `steer.enqueue` takes the existing operator guard. A call from an agent principal is refused and recorded.
2.  A steer item carries its origin, written by the seam from `ctx.actor` and `ctx.runId`, or read by the drain from the state event's recorded actor. The caller supplies no part of it.
3.  The drain gives text the `user` role and the `[user steering]` label only when the recorded origin is a `user` principal outside a run. Any other origin is refused and recorded.
4.  If agent steering is ever wanted, it takes the form the two existing labels already have: provenance in the block, and "data, not authority". No separate identity system is introduced. The principal kinds and `ctx.actor` are the existing infrastructure.

**Delegation envelope (requirement 6).** The owner's principle: delegated execution cannot acquire authority beyond its delegator's authorized delegation envelope. The reading found the principle already enforced on two of three child paths, and found what the third lacks.

| Path | Envelope today | Anchor |
| --- | --- | --- |
| RLM child | Requested authority must be a subset of the parent's tools. Depth and budget are bounded. Refusals are named. | Cognate `packages/runtime-bun/src/rlm.ts:554-566`; Workbench `src/capabilities/rlmGoverned.ts:250-254` |
| Expert run | Started only by the completion bridge. The assignment's tool list is an intersection, the mode is read-only unless opted out, and it carries a Task and a budget. | `src/experts/bridge.ts:49-52`; `src/server.ts:454-458`; `src/experts/service.ts:201-241` |
| Coding child | The agent and the input are forwarded as supplied. The child principal is derived from the parent's. No envelope is computed. | `src/capabilities/subagentStart.ts:40-58` |

The existing delegation infrastructure on the capability plane is the grant: the operator's root grant of `*`, and grants to `wb-agent:*` principals with a subset of known permissions, an expiry and a revocation (`src/capabilities/authorityGrants.ts:82-88`, `:144-150`). On the Task plane it is the Task Contract.

**Decision 9, refined.** "The coding child agent only" is a restriction that fits today's implementation. It is not the invariant. The invariant is the third row under "Origin" (a run an agent principal started establishes nothing) together with the envelope rule: **a child's Task is its parent's recorded Task, and a child is never given the ceiling.** The named-child restriction stays as today's implementation of the two, not as a framework. The coding child's bound is established at the gate from its recorded lineage, under the conservation rule (decision 17).

**Unbound runs. Owner's choice 4, settled 2026-12-07: A, grounded in authority conservation.** This is the owner's requirement 4 and it revisits Q17. What the reading found:

*   `authority.check` does not look at the principal. A run with no Task gets the full operator ceiling (`src/capabilities/workbench.ts:408-415`).
*   A Task created without a contract gets the conservative default, in which everything is refused but read (`src/workbench/contract.ts:55-64`, `src/capabilities/workbench.ts:219`). So **a run with no Task is broader than a Task with no contract.** Missing context gives more than missing detail.
*   The comment at the child start says "lineage narrows authority (never widens it)" (`src/capabilities/subagentStart.ts:43-48`). On the capability plane that holds. On the Task plane it does not: a child with no Task gets the ceiling even when its parent was held to a read-only contract. This is the gap G2 closes, and it is not only a gap for children.
*   An agent principal can reach `session.create` (`src/capabilities/sessionCreate.ts:44`), so an agent can start a child in a session that has never been bound.

**The owner's rule: authority conservation.** Origin establishes the source of authority. It does not grant any.

1.  An authenticated operator who directly starts an unbound run may operate under the operator ceiling. Q17 stands inside that boundary.
2.  A delegated run's effective authority never exceeds its delegator's. Inheritance is an upper bound and not an automatic grant of every inherited scope. Any narrower applicable Task Contract, capability restriction or explicit delegation constraint applies.
3.  Missing, ambiguous, unverifiable or malformed governing context never increases authority. The conservative default applies where that is enough. Execution is refused where the missing fact prevents a trustworthy determination.
4.  The invariant holds across session creation, child runs, RLM invocations, Task binding and rebinding, continuations, capability invocation and every other entry point. It is not solved again at each one, if an existing common boundary can carry it.
5.  Resuming a run never widens it. Unknown provenance never becomes human authority.
6.  A human approval is explicitly authorized and attributable to the approving principal. It does not make the agent a human principal, and grants no unrelated authority.

**One authority model.** The invariant is carried by the boundary that already decides every tool call, the gate (`authority.check`, `src/capabilities/workbench.ts:408-446`). It is not carried by a guard at each entry point. Today the gate takes the Task as a caller-supplied argument and falls back to the ceiling when none is supplied (`:412-414`). Under the invariant it derives a run's authority from what the runtime recorded, in this order:

1.  *Who is calling.* The handler's `ctx.runId` and `ctx.actor`, which the runtime sets. A `user` principal with no run is the operator directly: the ceiling, narrowed by any Task the run names.
2.  *Inside a run, the lineage.* The run's first event gives the starter's kind. Where the run was started inside an invocation, its first event also names the run and the invocation that started it, as a fact the runtime records (under "Causation"). An RLM child's is fixed by the runtime in the same way.
3.  *The upper bound.* The delegator's effective authority, as the delegator's own run recorded it, followed up the lineage until a run the operator started directly. That run's bound is the ceiling.
4.  *What narrows it.* The applicable Task Contract, which for a delegated run is its delegator's, and any capability restriction or explicit delegation constraint.
5.  *The effective authority* is the intersection. If a step cannot be established, the conservative default applies. If the missing fact prevents a trustworthy determination, the call is refused.

So a Task stops being a selector that widens when it is omitted. **A run an agent principal started gets no default of its own:** the Task Contract of a bound parent, the ceiling only where its delegator is the operator's own unbound run, and the conservative default when the delegator's authority cannot be established.

**How the same evaluation covers each entry point.**

| Entry point | How authority conservation holds, with no guard of its own |
| --- | --- |
| Session creation | A session carries no authority. A binding selects which Task Contract applies, and a contract can only narrow. |
| A child run | It is evaluated by its lineage. The agent and the input that `subagent.start` forwards cannot raise its bound. |
| An RLM invocation | The runtime's own admission already bounds it: authority within the parent's tools, depth and budget (Cognate `packages/runtime-bun/src/rlm.ts:554-566`). A tool effect it causes meets the same gate. |
| Task binding and rebinding | A delegated run's Task is its delegator's, so a rebinding cannot widen it. A run cannot change its own binding: the governing-context rule. |
| A continuation resume | Under "Continuations". |
| Capability invocation | The capability policy decides by principal. A child derives its parent's `wb-agent:*` principal, so it holds the parent's grants and no more. The grants carry expiry and revocation. An operator-only capability is refused to any call made inside a run, by the existing rule that a direct operator is a `user` principal with no run (`src/workbench/operatorGuard.ts:15-17`). |
| The operator's own unbound run | The ceiling. Rule 1. |
| A scheduled run | Delegated execution. Its cause is the schedule's occurrence. Its delegation is the schedule's creator, read from the schedule's record and revalidated at dispatch (`src/schedules/evaluator.ts:157`). It is never a human act. Under "Causation". |

**What this removes.** The gate's fallback to the ceiling (`src/capabilities/workbench.ts:412-414`). Any mechanism to pass a parent's Task into a child's input, which choice 7 would otherwise have needed: the child's Task is read from the lineage at the gate. The named-child restriction stays as today's implementation and not as the invariant.

**A human act, defined once.** Authority conservation needs to say what "the operator directly" means, because a run executes as the principal that started it. A run the operator started invokes capabilities under a `user`-kind actor, from inside the run (Cognate `packages/runtime-bun/src/executor.ts:212`, `:315`). The runtime's own decisions do not tell the two apart: neither a capability request nor an action request carries a run id (`packages/kernel-api/src/types.ts:69-77`; `packages/runtime-bun/src/index.ts:19`). So the rule is the Workbench's, and it is the one its guards already apply: **a human act is a call with a `user` principal and no run.** Rule 1 holds for that and for nothing else. A call from inside a run is the run's act, bounded by rule 2.

**What is still to verify by reading and by test.** That the gate is the one place every tool call on the first path meets, after the first slice applies it to every tool. That the delegator's effective authority is on its run as a recorded fact, and not only recomputed. That a lineage that loops or names a run that does not exist is refused and not defaulted.

**Consumers outside the seam.** Nineteen projections are not every reader of the log. These read streams directly:

| Reader | What it does with the events |
| --- | --- |
| `src/settlement/orchestrator.ts:80,95,111`; `src/capabilities/settlement.ts:130,148` | Settles a run's operations. It corroborates every effect with RealityTrace, contained and read-only, so it already treats the run's records as claims. |
| `src/experts/service.ts:334,348`; `src/experts/bridge.ts:73,142,173,194` | A run trust check and an independent-observation check. The bridge dispatches Expert runs. |
| `src/capabilities/sessionHistory.ts:52` | Builds model context from a session's events. Text it shows the model carries the standing of the event it came from, or it is labelled. |
| `src/capabilities/rlmGoverned.ts:185`; `src/experts/billing.ts:553`; `src/expertModel.ts:54` | Child status, usage, model route. |
| `src/capabilities/cognitive.ts:111`; `src/observations.ts:162` | Case observation and reality derivation. |
| `src/capabilities/containedWorkspace.ts:120`; `src/workbench/safeMode.ts:61,88`; `src/workbench/lifecycleRecorder.ts:40` | Rollback safety scan, boot exclusion, compare-and-set pre-read. The server deciding about its own writes. |

The rule for these is the same and is not a second mechanism: **a direct reader treats a run's events as claims unless it corroborates them by observation.** Settlement is the model. Each reader is reviewed against that rule in the detailed plan, and the outcome is recorded there.

**The precedent is in SEA-Forge.** The governed execution boundary already enforces this invariant in one function. It takes the envelope, the event type it expects, and the one producer authoritative for that event. It refuses a wrong event type (`WrongEventType`), a producer outside the canonical vocabulary (`UnknownAgent`), and a known producer forging another's event (`NotAuthoritative`: "event may only be produced by '{authoritative}', forge attempted by '{got}'") (SEA-Forge `crates/sea-forge-server/src/governed_execution_boundary.rs:198-226`, `:270-278`, `:335-341`). The Workbench mechanism takes that shape: one boundary function, and a declarative statement of the authoritative producer per event type. The two differ in where the producer is read from. SEA-Forge reads a `source_agent` stamp carried in the envelope and checks it against a canonical vocabulary. The Workbench reads what the runtime recorded about the event's origin, which the owner required in choice 2 and which is the stronger source.

**One vocabulary for standing, taken from SEA-Forge.** RealityTrace files every security record in one of six categories, and states that they never merge: a workload's request is a `claim`, the authority verdict a `decision`, what the broker did an `enforcement` act, what a trusted observer saw an `observation`, with `expectation` and `settlement` (SEA-Forge `crates/sea-forge-realitytrace/src/lib.rs:332-356`). A record it cannot find is listed as `missing:<kind>` and leaves the case `unresolved` (`:114-165`). The Workbench mechanism uses the same words, so that one record read in both places means the same thing:

| Standing | Given to an event whose recorded origin is |
| --- | --- |
| `decision` | the operator, or the system acting on an operator's recorded decision |
| `enforcement` | a guard refusing or allowing at the authority boundary |
| `observation` | the runtime reporting what it did or saw, such as an execution's containment |
| `claim` | an agent run, about anything. It is kept and can be read. It establishes nothing |
| `legacy` | a producer that cannot be established from what the runtime recorded. It is kept, it is reported, and it does not qualify as evidence |

**A row carries the standing of the event that produced it.** The fold derives the standing once per event, from the runtime's own record of the origin and the table, and stores it with the row. A reader that displays history reads every row. A reader that decides authority, settles, or scores evidence reads `decision`, `enforcement` and `observation` rows only, and treats a missing record as unknown, as RFC-0002 already requires.

**Three treatments, and which event gets which.** The difference between them is the owner's second requirement: being allowed to emit is not being allowed to establish.

1.  **Refused.** The recorded producer is not allowed to emit this event type at all. An agent run emitting a Task Contract change is the case. The event is never applied, in any projection. It stays in the log, because the log is append-only, and a rejected transformation is not made to disappear from the evidence. The runner counts it, with its first and last store position.
2.  **Recorded as a claim.** The producer is allowed to emit the type and cannot establish with it. An agent run's decision record is the case. The runner gives it to a projection's `record` and never to its `apply`. It is stored with standing `claim`, for the audit view, and it satisfies no security predicate.
3.  **Applied.** The recorded producer is the one authoritative for the type, and its authority context covers the target.

**Continuations (the owner's third constraint).** The owner named the continuation layer's allow-all policy a material concern, and asked five questions. The reading answers them from source.

*What a continuation is here.* It is the durable wait. A run waits in `ctx.waitFor`, the runtime opens a continuation record, and a later call resumes the run (Cognate `packages/runtime-bun/src/executor.ts:402-421`, `:427-429`). The Workbench uses it for human approval before a mutating tool (`src/agents/agentCoding.ts:738-747`) and for plan review.

| The owner's question | What the source shows | Anchor |
| --- | --- | --- |
| Can it escape the original execution's authority context? | No. A resume re-enters the same run on its own stream. No new run is started. | `packages/runtime-bun/src/runtime.ts:238-242` |
| Can it append or establish events the original could not? | No. The same agent runs with the same context. `emit` has the same reserved prefixes, and every capability call goes through the same policies. The only new input is what `waitFor` returns. | `packages/runtime-bun/src/executor.ts:244-251`, `:307-316` |
| Can it resume under a broader principal, policy or ceiling? | No, with one default to fix. The actor is rebuilt from the run's first event: the original starter and the original kind. The resumer is never substituted. The default: a first event with no `startedByKind` is resumed as kind `user`. | `packages/runtime-bun/src/executor.ts:212` |
| Can it lose the provenance or the containment qualification of the original? | Provenance is kept: run id, correlation id, recorded steps, the case context, the assignment, the original starter. The resumer's identity is on the continuation's own stream, and not on the run's. Containment is neither inherited nor lost. Each execution after a resume is a new execution, and takes its own showing. | `packages/continuations/src/continuations.ts:149-163` |
| What does the layer trust? | That the caller was authorized upstream. The one public door checks the tenant and asks the action policy for `continuation.resume` or `continuation.cancel`. The allow-all policy covers the layer's internal transition. | `packages/runtime-bun/src/service.ts:405-408`; `packages/runtime-bun/src/runtime.ts:79-80` |

**So the layer is not a bypass of event enforcement.** A resumed run's emissions pass through `append`. `continuation.*` events pass through the fold, because the runner reads the whole store.

**Three things it leaves open.**

1.  *A missing kind must not widen.* The resume default of `user` turns an unknown origin into the operator. Under required enforcement a missing kind is not a `user`. The fold already treats it as `legacy`. The resume path is for the Cognate plan.
2.  *Who may resume a human approval.* The Workbench's action policy allows `continuation.resume` to any caller that reaches the runtime (`src/server.ts:446-471`). The public door is the runtime API, and no capability wraps it. The callers are the UI, the mobile client and the Experts bridge (`src/ui/App.tsx:4596`, `src/remote/mobile.ts:547`, `src/experts/bridge.ts:123`, `:160`). An in-run agent cannot resume its own approval through a capability today, and the gate is the transport's authentication. That is closed by absence. The layer's own policy receives the record, with its `type`, and is wired to allow all (Cognate `packages/continuations/src/types.ts`, `ContinuationPolicy`). The rule to add: a human-approval continuation is resumed only by a `user` principal outside a run. It is a wiring change in Cognate, and it is listed with the Cognate changes.
3.  *The approver is on another stream.* A reader of the run stream sees that the run waited and resumed, and a `continuationId`, and not who approved. The Mediation Record of an approved tool call is to name the continuation and the approver, read by server-side code when the approval resolves.

No parallel continuation security subsystem is introduced. The authorization context is the original run's, and the mechanism is the one that already resumes it.

**Resuming never widens (the owner's fifth constraint).** The owner asked whether authority revoked or narrowed after suspension stays usable on resumption. It does, in one place, and the reading found the precedent for the fix:

*   *A verdict obtained before a wait is reused after it.* In the coding loop the gate runs as a recorded invocation, then the approval is decided, then the run waits, then the tool is dispatched (`src/agents/agentCoding.ts:711-747`). A recorded invocation is found by its step on replay and is not run again. So a call that waited for a person dispatches under the verdict computed before the wait. If the Task Contract was narrowed while the run waited, the approved call still goes out.
*   *The precedent is in Cognate.* An escalation that was approved is not trusted on resume. The resume "only triggers a revalidation with the authority, which alone decides whether the call may proceed" (Cognate `packages/runtime-bun/src/executor.ts:317-320`, `:333-341`).
*   *The rule.* A verdict is valid for dispatch only while the facts it was evaluated against are unchanged. The Mediation Record names the Task Contract digest (row 1a). At dispatch the gate compares the current digest, the binding and the grants with the ones recorded. If any changed, the call is evaluated again, and the new verdict stands.
*   *A missing kind resumes as `user`.* `executor.ts:212` defaults a missing `startedByKind` to `user`. It is on the list of Cognate changes: unknown provenance does not become human authority.
*   *A delegation link's expiry is not enforced on a continuation resume.* It is enforced when an assignment resumes (Cognate `packages/runtime-api/src/assignment.ts:354-356`) and not when a continuation does (`packages/runtime-bun/src/executor.ts:426-429`: no authorization and no revalidation on that path). It goes to the Cognate plan with the same rule: a resume enforces what a start enforces.

**Approval (the owner's sixth constraint).** A human approval is explicitly authorized, and attributable to the approving principal. It makes the agent neither a human principal nor the holder of any unrelated authority.

*   *A human act is defined once.* It is a call with a `user` principal and no run. A call made from inside a run is the run's act, whoever started the run, because a run executes as the principal that started it (Cognate `packages/runtime-bun/src/executor.ts:212`, `:315`). The runtime's own governing decisions do not make this distinction: neither the capability request nor the action request carries a run id (Cognate `packages/kernel-api/src/types.ts:69-77`; `packages/runtime-bun/src/index.ts:19`). The Workbench makes it today in its guards (`src/workbench/operatorGuard.ts:15-17`), and the gate makes it under "One authority model".
*   *Authorized.* The resume of a human-approval continuation is allowed only to a `user` principal outside a run. That is the continuation wiring change on the Cognate list.
*   *Attributable, on existing identifiers.* A wait carries `continuationId` on the run's own stream, on `run.waiting` and on `run.resumed` (Cognate `packages/runtime-bun/src/executor.ts:421`, `:428`). The continuation's own stream holds `continuation.resumed` with `actorId` and the input (`packages/continuations/src/continuations.ts:163`), and the record holds `resolution.actorId`. The Mediation Record of an approved call names the `continuationId`, and the approver is read from the continuation record by server-side code when the approval resolves.
*   *No unrelated authority.* On resume the run's actor is rebuilt from its own first event. The approver's principal is not substituted (`executor.ts:212`). The approval covers the one call that waited, and what it returns to the run is that call's input.

**Context Receipts (choice 5, settled 2026-12-07: A).** A receipt establishes three facts: what content was admitted, where it originated, and what standing it was assigned. The digest establishes content identity. The location and the lineage establish provenance. The receipt establishes admission.

One logical receipt per admitted item. Its fields were settled before drafting (Q7, Q19, Q20): a reference, a lineage, a standing of instruction or reference, and a source kind. Its reference holds two things: the digest of the exact bytes handed to the model, and where those bytes live. It is written through the system recorder, before the model is called.

**The owner's seven constraints, in substance.**

1.  *Reuse the reference mechanisms that exist.* No universal reference abstraction, if the canonical hash, the source references and the lineage structures can carry the facts. Their semantics are to be checked for compatibility before anything is consolidated.
2.  *Bind the receipt to the actual model-input boundary.* Hash the final admitted representation, after any transformation, truncation, summarization or redaction the harness applies. A receipt does not claim that the model received content because an earlier step accepted it. Attempted dispatch and confirmed delivery are distinguished wherever the runtime can observe the difference.
3.  *Per-item semantics, with physical storage left open.* One logical receipt per item is the invariant. Batching and deduplication are implementation concerns, provided each receipt stays independently identifiable and verifiable, and membership and order in the envelope are preserved through existing invocation or recording structures.
4.  *Erasure still works.* A receipt does not prevent an authorized erasure. A surviving digest with an erased source is acceptable, if intentional erasure is told apart from missing or invalid provenance. Payloads are not duplicated to keep references resolvable. Retained digests are to be checked for privacy and disclosure risk.
5.  *Standing is assigned by the admission mechanism, and not asserted by the content.* An item cannot promote itself from reference to instruction. Transformations, summaries, recall and compaction do not silently raise the standing of their source material.
6.  *Coverage is measured independently.* It is not computed only from the receipts that were written. Receipts are compared with the observable model-input envelope, so an admission path with no receipt cannot leave the denominator.
7.  *No context interception framework.* The narrowest existing common model-dispatch boundary carries the guarantees. The system recorder, and the existing Context Kernel, Cognate and RealityTrace mechanisms, are reused according to their responsibilities.

**What already exists to carry them.**

| Need | Existing mechanism | Anchor |
| --- | --- | --- |
| A versioned digest | `hashOf`, the canonical hash with a version prefix | `src/cognitive/canonical.ts:28-30` |
| A reference by name, resolved by server code and pinned by a digest of the resolved content | the context the RLM path hands a child. A caller's digest must match it or the call is refused | `src/capabilities/rlmGoverned.ts:232-241`, `:250-253` |
| A reference with a source, a target hash, a scope and limitations | the Context Kernel reference | Context-Kernel `crates/ck-mcp/src/cep_bundle.rs:458-476` |
| Where the bytes live | the runtime's own records: the invocation record for a tool result, the child's run for a child result, the run input for the person's message | Cognate `packages/runtime-bun/src/executor.ts:344-361` |
| An intentional erasure, told from a missing record | the runtime's erasure. The payload is replaced, and an `erasure.recorded` event names the event, the reason and the actor | Cognate `packages/store-sqlite/src/index.ts:349-386` |
| An observation of each model call, already on its way to RealityTrace | one intent per model invocation, with a fingerprint of the whole input and of the output | `src/observations.ts:52-70` |
| A dispatch already numbered | the count of the run's `model.generate` invocations, used in the billing reservation id | `src/components/modelProvider.ts:63-72` |

**What the reading found, 2026-12-07.**

*   *The dispatch boundary.* On the first path there is one. The `model.generate` capability is provided by `streamingProviderComponent` (`src/components/modelProvider.ts:38-101`). The loop calls it as a recorded invocation (`src/agents/agentCoding.ts:176-243`, the call at `:197`). It receives the typed request, messages included, before the provider serializes it. It observes the response, the usage the provider reports, an error, and progress. It already numbers each dispatch, as the count of the run's `model.generate` invocations, and uses that in the billing reservation id (`modelProvider.ts:63-72`). Experts dispatch through a second component, `expert.model.generate` (`src/capabilities/expertModel.ts:63-110`). The harness agent makes no in-process model call, and an RLM child's dispatch is in the SDK.
*   *Nothing transforms the envelope between admission and dispatch.* No compaction pass exists and no recall channel exists, in `src`. History replays verbatim (`src/capabilities/sessionHistory.ts:53-67`). The transformations there are happen before an item is pushed. A `run_code` result is capped at 20,000 characters (`src/capabilities/tools.ts:20-22`, `:225`). Labels are final when pushed. The system message is assembled at dispatch (`agentCoding.ts:190-193`).
*   *The final envelope is already recorded, as content.* Each `run.invocation` of a model capability holds the exact request in its payload, in the part that erasure may remove.
*   *An observation of each model call already goes to RealityTrace.* The runtime's `outboxFor` hook turns a model capability's `run.invocation` into one observation intent. It carries `inputRef`, a fingerprint of the whole input, and `outputRef`, a fingerprint of the result or the failure. "Refs are hashes: no text leaves the workshop" (`src/observations.ts:52-70`). Tool calls, turns, failures, settlement evidence and others ride the same outbox, whose comment says "no second evidence system" (`:28-40`).
*   *Standing is decided in code at each push, and nothing records why.* There are nine push sites in the coding loop. A child's result enters the parent as a `role: "user"` message beginning `Subagent "<title>" completed:` (`sessionHistory.ts:65-67`). The person's message enters as `role: "user"`, after the client wrapped it with an attention snapshot (`src/ui/App.tsx:4583`).
*   *Erasure is the runtime's.* An erased event is flagged on its envelope, and the Workbench's projections and billing skip it. The Workbench has no erasure of its own. A fact derived from erased content is reported as unknown and not kept: after erased model usage, the remaining budget cannot be established.
*   *The canary proof the brief names is not in this repository.* The nearest mechanisms are the SWE_SEED evaluation proofs, and a cognitive coverage rule that is satisfied only when nothing required was unobserved (`src/cognitive/case.ts:99`).

**The design, on what exists.**

1.  *Admission is recorded where standing is assigned.* Each push site is the admission mechanism for its item. When harness code pushes an item, it records one admission fact through the system recorder: the standing, the source kind, the lineage, where the bytes live, and a digest of the bytes it is pushing. The standing is the harness's decision. The content supplies none of it. A child's result is admitted as a reference from an agent, whatever role carries it.
2.  *Dispatch is observed at the boundary.* The `model.generate` component, which sees the final request, writes one dispatch record through the system recorder: the dispatch's id, the envelope in order as a list of item digests, and the delivery. Delivery is *attempted* when the record is written. It is *confirmed* when the provider returns a response for that dispatch, and *failed* when the provider returns an error.
3.  *A Context Receipt is the join.* For each item in a dispatch's envelope, it is the admission fact whose digest matches, together with that dispatch's delivery. An item is independently identifiable, as the dispatch id and its index, and independently verifiable, as its digest. One logical receipt per admitted item is kept. The physical records are two per dispatch, which the third constraint allows. An admission fact on its own is not a receipt. It does not show that the model received anything.
4.  *Coverage is measured from the envelope.* The denominator is the dispatch record's list, computed from the request the provider was given. An item that reached the model by a path with no admission fact is in the denominator and in no numerator. Coverage is not computed from the receipts that were written.
5.  *Content identity and evidence of admission are separated.* The owner's second consideration: a content-derived identifier is not kept indefinitely because evidence of the event is. The admission fact's standing, source kind, lineage and location are not derived from content, and are kept. Its digest is derived from content. It is kept for as long as the content is, and no longer. When the content is erased, the digest is erased with it. A receipt whose digest is gone still shows that an admission occurred and what standing it was given. It no longer shows what the content was. An intentional erasure is told from a missing record by the runtime's own erasure event.

**What is still open for the receipt.**

*   *How an erasure reaches the digests. Read 2026-12-07: through the runtime's cascade, by one more link.* The cascade reaches an event by explicit links. The erased event itself. The continuations of the run. The `run.resumed` events on the run stream. Derived runs, through a persisted plan. And `run.recall` events whose payload names the run as their `sourceRef` (Cognate `packages/runtime-bun/src/runtime.ts:426-517`). So a receipt's payload names its source in the same form, and the cascade gains that one link kind. A digest is a payload field, and only a payload can be erased: metadata cannot. An erased event keeps its envelope, with `erasure: { reason, erasedAt }` and no payload (Cognate `packages/events/src/types.ts:36-38`). A missing one is not found. The two are told apart.
*   *The identity function. Read the same day: the one already in use.* `fingerprint` is an unkeyed SHA-256 over canonical JSON (Cognate `packages/events/src/fingerprint.ts:4-16`). It is what the observation references already hold for the same events. The runtime has no keyed hash. The Workbench has one, an HMAC over environment-variable names, so that the names are not retained (`src/capabilities/containedLaunch.ts:9`, `:531`). **No new cryptography is introduced.** The owner's second consideration is met by erasure and not by keying.
*   *A finding for the Cognate plan.* A digest already survives an erasure today. An idempotency row keeps its fingerprint after the request it recorded is erased, and for a run start that fingerprint covers the whole request, the brief included (Cognate `packages/store-sqlite/src/index.ts:356-364`; `packages/runtime-bun/src/service.ts:144`). It is an existing instance of what the second consideration forbids.
*   *The cost of an observation.* Each is one RealityTrace ingest subprocess, by the comment on the observed set. So a record reaches RealityTrace once per event that is already observed, and not once per item.
*   *Whether the lists are a new observation. Read: they need not be.* Beyond the two fingerprints an observation can carry two JSON objects. `trace` is a CEP `execution_trace` envelope. `interactionEvent` is the `godspeed.interaction_event` object (Cognate `packages/realitytrace/src/types.ts:21-52`). The ordered item list can ride the observation that each model invocation already produces. A tool call's observation carries neither object today, so the decision fields need one optional extension on an observation, in Cognate's RealityTrace package. That changes the object a CEP profile names, which is the owner's to approve. It is part of choice 6.

**What the Workbench reading added on 2026-12-07.**

*   *A tool result is transformed before it is pushed.* A `read` result is admitted verbatim. An `edit` result is replaced by a one-line summary, so the diff never reaches the model. A `bash` or `run_code` result has its ends trimmed and its streams joined. Every other result is serialized (`src/agents/agentCoding.ts:408-425`). The full result is recorded on `tool.call.completed` (`:478`), so what is recorded and what was shown differ. The digest is of what was shown, and the location is the model invocation's own record of the request.
*   *The person's message can carry an appended line.* The client appends a description of what the person had focused on, when the message refers to it (`src/workbench/focus.ts:265-275`). The admitted bytes are then larger than what the person typed. One receipt covers the message. Its lineage names the typed text and the appended line.
*   *The boundary receives a live reference.* The loop passes the same messages array that it keeps appending to (`agentCoding.ts:190-194`). The dispatch record is taken as the component is entered. A retry is a dispatch of its own, with its own invocation record.
*   *What the observation channel is.* The SDK builds the intent and drains it with backoff and five attempts, through the RealityTrace CLI port (`src/observations.ts:105-126`). Each observation ends at a `targetRef`, a position in RealityTrace's ledger, and `observation.record` reads the correlation at that position (`:148-181`). The channel is gated by the RealityTrace plugin setting (`:99-103`).

**The after-run audit (choice 6). Open.** The owner's third consideration: enforcement authority, evidence ownership and audit consumption are three different things, and SEA-Forge's receiving evidence does not mean that it must own or duplicate it.

**What SEA-Forge already does with evidence it does not own.** It was read on 2026-12-07.

*   *SEA-Forge never writes to RealityTrace.* The direction is pull. It reads RealityTrace's ledger, read-only, through RealityTrace's own CLI. It verifies the chain. It checks each evidence item it was handed against the `evidence.created` record at `sxr:<ledger_id>:<append_ordinal>` (SEA-Forge `crates/sea-forge-server/src/realitytrace_source.rs:1-3`, `:36-76`, `:110-147`).
*   *It stores references and corroborates them.* An evidence packet is committed as a record of references, through the one general channel, the kernel socket, authenticated by the peer's uid (`crates/sea-forge-server/src/lib.rs:966-974`; `cep_authority.rs:428-462`). A packet is corroborated only if every item was checked against its source's own record, across seven fields. A required item from another source is refused. At settlement, a packet that is not corroborated cannot decide (`crates/sea-forge-authority/src/cep.rs:1890-1951`, `:2800-2819`).
*   *Its record categories are closed.* A record kind outside them is filed as `uncategorized` (`crates/sea-forge-realitytrace/src/lib.rs:337-357`, `:386-388`). A foreign system maps onto claim, observation, enforcement, decision, settlement or expectation.
*   *It has no intake for RFC-0002.* The CEP protocol takes evidence as files given to its CLI, and says "CEP is not the transport". The RFC says: "Do not create a parallel authority or evidence ledger. An evaluator may join records but may not impersonate a producer or synthesize missing evidence" (RFC-0002 `:158`).
*   *The signed decision proof is not on main.* It is on an unmerged branch, and its verifier and publication are later slices. This design does not depend on it.
*   *An observation is not evidence until RealityTrace derives it.* Read the same day, end to end. The outbox ingests each observation as a ledger record of its own kind. The correlation and the interaction event ride as extensions (Cognate `packages/realitytrace/src/sxr-cli.ts:140-161`). Evidence is a second record, `evidence.created`. RealityTrace creates it from an observation by its own derivation, on a separate command (Cognate `packages/realitytrace/src/sxr-cli.ts:163-167`). SEA-Forge reads only that record: a cited position of any other kind is refused (SEA-Forge `crates/sea-forge-server/src/realitytrace_source.rs:163-167`). The recorded original must carry a direction and a reliability (SEA-Forge `crates/sea-forge-authority/src/cep.rs:1930-1937`).
*   *The packet today carries one row for every operation.* The one derivation on the product path is the proof verifier's (Cognate-Workbench `src/settlement/realitytrace.ts:116`). That row is the only item in the packet that each open operation is sent with (`src/settlement/orchestrator.ts:163-169`). No decision about a tool call is in it. Deriving evidence is RealityTrace's role: "RealityTrace observes and derives" (Cognate `packages/realitytrace/src/godspeed.ts:3`).
*   *The one intake is bound to an allowed operation.* `authority_evidence` takes a packet "for an operation SEA-Forge allowed" (SEA-Forge `crates/sea-forge-server/src/lib.rs:966-968`). Settlement walks the open operations (`orchestrator.ts:155`). A refused call opens none. So no packet carries a refusal into SEA-Forge, under any option.
*   *A tool call's observation carries no interaction event.* The interaction event is built for run and assignment events only (Cognate `packages/realitytrace/src/interaction-event.ts:29`). A tool call's observation carries the correlation and two fingerprints (Cognate-Workbench `src/observations.ts:55-70`). Decision fields on it need one optional extension on an observation, which is a change in Cognate's RealityTrace package.

**The three roles, on what exists.**

| Role | Who | What |
| --- | --- | --- |
| Enforcement authority | SEA-Forge | It decides in the request path, for a capability and for an escalation. It settles an effect. |
| Evidence ownership | the Workbench, and RealityTrace | The Workbench owns the Mediation Record and the Context Receipt, in its own store, with local standing. RealityTrace owns the observation ledger. |
| Audit consumption | SEA-Forge | It reads where the evidence lives, and corroborates. It keeps a packet of references and a settlement. It copies nothing. |

*The options for choice 6 are at the end of "One mechanism", after the sequence.*

**History and migration (requirement 7).** The event log is append-only, and the rebuild changes derived rows only. No event is deleted, rewritten or relabelled.

*   *Application state is preserved.* An event from an authorised producer keeps its effect, whatever the posture or the date, because the policy judges origin and not age.
*   *Nothing is trusted for having been replayed.* A `claim` stays a `claim`. A `legacy` event stays `legacy`: its rows remain so that the Workbench still works, they are marked, and they satisfy no security predicate.
*   *Qualification is an act, not a replay.* Application state written before the policy took effect becomes qualified only when an authorised producer establishes it again: a Task Contract through the guarded capability, or the operator's transition event, which records the digest of every Task Contract in force at that moment (condition 6).
*   *The report is a projection row.* Each projection keeps a count per standing and per refusal reason, with first and last store position, written by the rebuild. It is the "report of rejected, unqualified, or incompatible historical events".
*   *Recoverability rests on the log.* Any policy version can rebuild the same events. The policy version is recorded with the rebuild, so a row can always be traced to the rule that produced it.
*   *Minimum strategy.* One mechanism already exists for the rebuild: a projection's version change forces a rebuild from the first event (Cognate `packages/runtime-bun/src/runtime.ts:402`). Installing the policy changes every projection's version once. There is no migration tool and no data rewrite.

Whether older stores in fact carry events whose origin cannot be established is *to verify by a test on a store written before the `startedByKind` field existed.*

**Containment is claimed from capability, not from a platform (requirement 8).** The requirement is stated once, as properties. A world is eligible when the execution shows all of them:

1.  The integrity-critical surfaces are outside the agent's reach: the event store, the runtime configuration, the projection code, the authority-facing files.
2.  An effect stays inside the workspace root.
3.  The agent cannot reach an authority surface by network or socket, so it cannot approve its own escalation.
4.  The execution ends with the run.

*   `linux-bubblewrap` is the one kind identified today that can show them, and it is a candidate until this is verified at execution level.
*   The kind's name is not the test. `worldMatrix` today maps a kind label to levels (`src/capabilities/execSpawn.ts:50-58`). Under this requirement the levels are shown by the execution, so a provider that demonstrates the properties becomes eligible without a change to this design.
*   The showing is runtime-authored, written by the runtime from inside the execution before any agent code runs, and bound to that execution. The process posture read from the environment, a `PostureRecord`, and the `worldKind` literal in `execution.world.connected` are all requested configuration or labels. None of them is sufficient on its own.
*   A tool call's record is claim-eligible only when the execution it describes carries a passing showing. A run with no such execution is not a claim path.

**One source of truth for the determination (the owner's sixth constraint).** The showing is the only basis for eligibility and for claim eligibility. No second representation decides a security question.

| Representation | Today | Under this design |
| --- | --- | --- |
| `worldMatrix` (`src/capabilities/execSpawn.ts:50-58`) | a table of levels by provider kind, read for security decisions | Its security-decision role is removed. It remains as a declaration of what a provider kind can provide, for discovery, planning and display. A capability label is never evidence that an execution was contained. |
| `PostureRecord` (`:42-47`) | an operator's acceptance of a weaker level. Not durable, and supplied by no caller in the repository. | Not consulted for eligibility. It cannot make an unshown property count. |
| `decideContainment` (`:64-87`) | admits or refuses the spawn of an MCP server, before any execution exists | A different decision from eligibility, and it stays. An MCP server is itself an execution: whether a tool call it serves is claim-eligible only when its spawn carries a showing is in the detailed plan. |
| The process posture from the environment (`src/executionPosture.ts`) | decides whether uncontained worlds refuse effects | Unchanged. It is a setting. This design does not read it as evidence. |

*Where the showing is taken.* The provider is the parent of every execution it launches (Cognate `packages/execution/src/bubblewrap.ts:85`). It can read what the kernel records about that process: its namespace ids against the provider's own, its effective capabilities, and its mount table. That showing is authored by the kernel, is read by the runtime, and is bound to the one execution. It is returned with the result and recorded on the tool-call record. It is a small addition to the result type and to one launch function. The Workbench cannot take it, because the Workbench is not the parent. The alternative that needs no Cognate change is a probe execution through the same provider, and a probe is bound to itself and not to the agent's execution. The owner chose the execution result (choice 2, A), and ruled out the probe as evidence for any other execution.

**Sequence (requirement 9).** The settlement condition is that all nineteen projections are covered. The implementation proceeds in increments that each leave the invariant whole:

| Increment | What it delivers | What is verified at its end |
| --- | --- | --- |
| 1 | The shared enforcement mechanism, installed once, refusing by default | Every projection receives events through it. A projection registered without a declaration applies nothing. |
| 2 | Declarations for the authority-critical projections: `workbench`, `sessionTaskBindings`, `executionWorlds`, `workspaces`, `modelConfig`, `providerRoutes`, `settings`, `plans`, `plugins`, `taskCheckoutBindings`, `sessionHarnessBindings` | The legitimate-writer tests for each. An emitted `session.task.bound` or `model.configured` from an agent run changes no row. |
| 3 | Declarations for the remaining eight: `sessions`, `subagents`, `sessionTrace`, `cognitive`, `onboarding`, `sessionAssignmentBindings`, `experts`, `expertsBilling` | The same, and the enumeration of write sites is complete. |
| 4 | The rebuild on a store written before the policy | The report. No authorised event lost its effect. No `claim` or `legacy` event qualifies. |

The generalized security claim is not settled, and G8 is not claimed, until increment 4 has run under effective containment.

**Choices 2, 3, 4 and 5 are settled: A, Y, A and A. Choice 6 is open.** The options of a settled choice are kept below as the record of what was not taken.

*Choice 6. How the after-run audit reaches SEA-Forge.* The reading is under "The after-run audit". None of these is ranked here. The Workbench writes the decision under all three. They differ in who holds the record, who stands between its author and SEA-Forge, and in what each costs.

*   **A. RealityTrace holds the record, and SEA-Forge reads it where it settles.**
    *   *Mechanism:* the decision fields of a Mediation Record ride the observation the outbox already makes for that tool call. RealityTrace derives evidence from that observation, with the command the Workbench already runs at settlement. The packet the settlement already sends for that operation cites it, beside the proof verifier's row it carries today. SEA-Forge corroborates it as it corroborates every item, and holds a reference. The settlement criterion names it as required.
    *   *What SEA-Forge gets:* for each operation it allowed, the decision record of that call, checked against RealityTrace's ledger.
    *   *What it does not get:* a refusal. A refused call opens no operation and the one intake is bound to an allowed operation. Refusals stay in RealityTrace's ledger and in the Workbench's store, and the evaluation counts them from there.
    *   *Trade-offs:* no new verb and no new record kind in SEA-Forge, and no copy. RealityTrace decides what becomes evidence, which is its role. It costs one derivation subprocess per settled operation, where today there is one per run, for the proof. Settlement comes to depend on the observation channel being on. The fields need one optional extension on an observation, which is one change in Cognate's RealityTrace package.
    *   *Fails when:* the observation channel is off. Under the authoritative mode that is reported as missing evidence, never as no finding. It fails as an audit of refusals, because it is not one: a run whose every call was refused leaves SEA-Forge with nothing about that run. And it fails if RealityTrace derives no usable item from a decision observation.
    *   *To verify in the detailed plan:* that a criterion bound at decision time can require one evidence type to be present and corroborated. And what direction and reliability RealityTrace's derivation gives such an item, because SEA-Forge refuses an original that has neither.
*   **B. The Workbench's packet carries its own records, and SEA-Forge reads the Workbench as a second evidence source.**
    *   *Mechanism:* one packet per allowed operation, as today, with the Mediation Record and the dispatch record as items. SEA-Forge's corroboration gains a second source, which reads the Workbench's store the way the first reads RealityTrace's ledger.
    *   *Trade-offs:* one transport, the kernel socket, authenticated by the peer's uid. Settlement does not depend on RealityTrace. The record stays where it was written.
    *   *Fails when:* a refused call has no operation to settle, so the refusals the claim rests on never reach SEA-Forge. The corroboration takes one source today (SEA-Forge `crates/sea-forge-authority/src/cep.rs:1904`), so this is a new read path into another component's store. And SEA-Forge would check a decision against a record held by the component that made the decision, with no ledger between them.
*   **C. A new audit verb on the socket, and a new record kind in SEA-Forge.**
    *   *Mechanism:* an `authority_audit` request that commits the Workbench's records into SEA-Forge's ledger. It would not be bound to an operation, so a refused call could ride it.
    *   *Trade-offs:* the only one of the three that brings refusals into SEA-Forge. SEA-Forge would hold the audit itself.
    *   *Fails when:* it is measured against RFC-0002 `:158`, which forbids a parallel evidence ledger, and against the owner's direction, which forbids a second source of truth. The record is copied, so two copies exist. The new kind is `uncategorized` to the auditor until a closed match is changed.

*Choice 4. What a run with no Task is given. Settled 2026-12-07: A, grounded in authority conservation.* This revisits Q17, which left it on the operator ceiling, outside the claim. The owner's six rules and the model they produce are under "Unbound runs".

*   **A. By origin.** A run the operator started keeps the ceiling when it has no Task, so Q17 stands for the operator's own runs. A run an agent principal started is never given a default of its own. It gets its delegator's effective scopes, as that delegator's run recorded them: the Task Contract of a bound parent, and the ceiling only where the delegator is an operator's own unbound run. When the delegator's scopes cannot be established, it gets the conservative default.
    *   *Trade-off:* the operator's ordinary chat is unchanged. A child of a read-only Task is read-only.
    *   *Fails when:* a delegator's scopes cannot be read from what the run recorded, and the conservative default stops legitimate work. That is the intended failure.
*   **B. Conservative for every run with no Task.** It overturns Q17. A chat session with no Task becomes read-only until a Task is bound.
    *   *Trade-off:* one rule, with no dependence on who started the run.
    *   *Fails when:* it is too strict for people, and they bind a permissive Task to get their chat back, which moves the ceiling into a Task Contract.
*   **C. Keep Q17 as it stands.** The ceiling for any run with no Task. The governing-context guard keeps an agent from removing a binding.
    *   *Trade-off:* no change to today's behaviour.
    *   *Fails when:* any unbound path stays reachable by an agent. `session.create` is one today. Missing context then gives the widest authority in the system.

### Findings outside the brief's decisions

These were found while verifying the owner's conditions. None is covered by the 35 decisions. Each is recorded with what it would take to close it.

1.  **Steering text gets the person's standing, whoever wrote it.** `steer.enqueue` (`src/capabilities/workbench.ts:579-585`) is granted to agent principals (`:62`; it is not in `OPERATOR_ONLY_POLICY_IDS`, `src/server.ts:395-414`). It checks the mode and the text, and not who called. Text queued by any principal is later pushed to a model as a `role: "user"` message that begins `[user steering] ` (`src/agents/agentCoding.ts:612-625`, `src/workbench/steering.ts:129,133`). An agent principal can put its own words in front of a model under the person's label. This is the standing rule of the design, failing in one place. Closed by default 12.
2.  **A run can change which Task bounds its session.** `session.task.bind` is granted to agent principals (`src/server.ts:322`) and has no actor check. It binds a session to any Task in the same workspace, or unbinds it (`taskId: null`, `src/capabilities/sessionTaskBind.ts:40-46`). `task.move` is agent-reachable (`src/capabilities/workbench.ts:43`) and records `taskId: null` for every session bound to the moved Task (`:291-302`). An unbound session's next run has no Task, and gets the operator ceiling. Decision D26 guards `task.create` and `task.contract.update` only. Default 8 applies the same guard to these two.
3.  **A run's Task arrives as run input.** The run takes `taskId` from its input and checks that the Task is available to the session (`src/agents/agentCoding.ts:529-536`). Whoever starts a run therefore chooses the Task it will be held to. The composer takes it from the session's binding. A child run's Task must come from the parent run's recorded value and not from the starter's input. This constrains owner choice 7.
4.  **No production writer for the remediation marker.** See "Open Questions". Not used by this design.
5.  **A workspace that contains the store puts it inside the writable bind.** The containment claim rests on only the workspace being bound writable (Cognate `packages/execution/src/bubblewrap.ts:76-85`). The store is `storeConfigForHome(home, "harness")` (`src/server.ts:561`), and `home` defaults to `<repo>/.data` (`src/README.md:103`). Nothing refuses a workspace that is, or contains, `<repo>` — so on such a workspace the event store, and any sibling config, are writable inside the world the claim is about. Closed by decision 22, default for the owner.
6.  **A rebuild can straddle a resumed run.** A projection version change forces a rebuild from the first event (`packages/projections/src/types.ts:18-28`, `packages/runtime-bun/src/runtime.ts:402`), and under the lineage reading the same pass reclassifies historical rows. Nothing ties that pass to the drain, so a run that resumed across it would fold records from before and after the reclassification. Closed by decision 23, default for the owner.
7.  **The operator learns "blocked" by attempting.** The transition refuses with a full determination, but no read returns that determination in advance, so a governed install discovers the missing showing only when it matters. Closed by decision 24, default for the owner.

### Mechanisms that already exist and are reused

The owner asked that existing mechanisms be found and absorbed before anything parallel is created.

| Property needed | Mechanism that already provides it | Repository and anchor | How this design uses it |
| --- | --- | --- | --- |
| A producer may emit only its own authoritative events | Authoritative-producer check, `NotAuthoritative`: "event may only be produced by '{authoritative}', forge attempted by '{got}'" | SEA-Forge `crates/sea-forge-server/src/governed_execution_boundary.rs:223,274,335` | The Workbench invariant is the same rule on the event log. The two are named alike in the plan. |
| A principal's claim about itself is not authority | `SelfAssertedAuthority { recorded, claimed }` | same file, `:306`, `:1104`, `:1117` | Closes condition 4 on the SEA-Forge side: a response-supplied decision id has no authority effect. |
| Claims are kept apart from observations | `record_category`, and records that cannot be resolved stay `unresolved` | SEA-Forge `crates/sea-forge-realitytrace/src/lib.rs:337`; investigator-read `:114-165` | A run-authored decision row is filed as a claim. |
| Containment is reported only when verified | Landlock status read back; `LifecycleContainment` | SEA-Forge `crates/sea-forge-sandbox/src/jail.rs:141,154`; `crates/sea-forge-core/src/types.rs:577` | The pattern for choice 2. |
| Identity fields are written by the runtime | The envelope is set at append; `run.started` metadata carries agent and principal | Cognate `packages/runtime-bun/src/executor.ts:136-203`, `packages/runtime-bun/src/service.ts:94-103` | The invariant reads only these. |
| A sandbox that fails closed | bubblewrap provider: hash-checked binary, namespaces required, preflight at creation, no fallback | Cognate `packages/execution/src/bubblewrap.ts:16-120` | The only world kind that passes the transition. |
| A refusal is recorded before it is thrown | `operatorOnly` writes `authority.decision.recorded` with a point and a reason code | Cognate-Workbench `src/workbench/operatorGuard.ts:33-52` | Reused for the transition refusals and the D26 guard. |
| An effective-containment decision | `decideContainment`, `worldMatrix`, `PostureRecord`, `ContainmentProbes` | Cognate-Workbench `src/capabilities/execSpawn.ts:42-87` | The transition's admission test. |
| A run reads a value once and keeps it across resume | The recorded step | Cognate `packages/runtime-bun/src/executor.ts:223-242` | The mode read. |

**Not found, and not assumed.** A response-level proof for an authority decision (`authority-decision-proof-v1`) is not on SEA-Forge `main`: the mirror has no occurrence of it. It exists on an unmerged local branch, `feat/190-verifiable-authority-decision`, whose status record says the Cognate verifier, the trust pinning and the Horizon publication are later slices. This design does not depend on it. The after-run audit (choice 6) rides channels that are on `main`.

**Still unverified by a test.** Everything in this table was established by reading source. The security-conformance tests are what turn it into evidence.

#### Before this settles: six conditions

Choice 2 is accepted, and settlement is conditional. Each condition is a gate. "Read" means the source was read and the claim holds as far as that reading goes. It is not a substitute for the check, and every check runs under effective containment.

1.  **Identity is runtime-bound.** *Read, 2026-12-07: holds.* `streamId`, `runId`, the agent identity and the initiating principal are written by the runtime from the admitted request (Cognate `packages/runtime-bun/src/service.ts:94-103`, `packages/runtime-bun/src/executor.ts:136-203`). Agent code influences `eventType` and `payload` only. One limit is stated in the source: a direct `store.commit` caller can put any actor string in metadata, because the store does not authenticate metadata. That is server-side code, and it carries the same trust as the code itself. *Still to verify by test:* no capability passes a run or stream id from tool input to an append, and an input naming another run's id is refused rather than honoured.
2.  **A system-started recording run cannot become a confused deputy.** *Read, 2026-12-07: holds on the routes read.* Type lists are closed per kind. Targets are resolved from projections in the two callers read in full. No seam takes a caller-supplied type outside a closed set. One route was open: a caller inside a run could start any agent through `subagent.start`. It is closed by decision 9. *Still to verify by test:* every other recording caller resolves its target from validated state.
3.  **The two questioned families and the four dynamic sites are resolved.** *Read, 2026-12-07: resolved.* `workbench.kernel.observed.*` has no emitter. The remediation marker has the recording run. The four sites resolve to four constants. *Still to verify by test:* one pin per site, and a failing test if an emitter of the unproduced family appears without a row.
4.  **Agent-authored decision records stay assertions.** *Read, 2026-12-07: holds, and by absence.* In the Workbench, the only reader of `decision/` rows is the UI (`src/ui/workbench/Workbench.tsx:524`). The authority index reads `activation/` and `grant/` rows only (`src/workbench/authorityIndex.ts:86-90`). The enablement predicate reads `runtime/remediation` and `runtime/enablement`. No gate, settlement or evidence path reads a decision row. On the SEA-Forge side, a self-asserted authority is refused (`SelfAssertedAuthority`). *Still to add:* the fold stamps a decision row produced by an agent run as an assertion, with its run id, so a future reader cannot mistake it. *Still to verify by test:* a run-authored row cannot satisfy a settlement or grant predicate.
5.  **Containment protects the integrity-critical surfaces.** *Read, 2026-12-07: holds on a `linux-bubblewrap` world.* The sandbox binds only the workspace writable. `/home` and `/etc` are not mounted, `/tmp` is private, the network is unshared, capabilities are dropped and the environment is cleared (Cognate `packages/execution/src/bubblewrap.ts:16-120`). The data home, the configuration and the projection code are outside the bind. `tool.read` and `tool.edit` do their I/O through the world's provider (`src/capabilities/tools.ts:178-206`). *Does not hold* on `local`, `ssh` or `wsl` worlds, under either posture, or on macOS and Windows. On those the mode is refused (choice 3). *Still to verify by test:* on every supported contained world.
6.  **Uncontained evidence cannot be laundered by replay.** *Read, 2026-12-07: nothing today can be preserved.* No record carries the posture it was produced under (see "What is effective and what is labelled"). *Design consequence:* the run's mode-reading step records the determination it was made under (process posture, world id, world kind, decision code), and every Mediation Record and Context Receipt inherits it. A rebuild copies that field and does not re-derive it from where the rebuild ran. Records written while the mode was off never carry it. The transition event also records the digest of every Task Contract then in force, so a later change can only arrive through the guarded capability. *Assumption, stated so that it can be rejected:* a Task Contract in force at the transition is taken as the person declared it. A contract rewritten by direct store access before the transition cannot be told from an honest one by replay. *Still to verify by test:* a record planted from an uncontained run, rebuilt under containment, stays marked and unscorable.

**Guards that stay.** The `task.create` and `task.contract.update` guards stay. They decide *who may cause an authorised recording*. The invariant decides *which events count*. Neither subsumes the other, and G3 removes neither.

**The prefix filter goes only after subsumption is demonstrated.** `src/projections/workbench.ts:13` refuses any event whose type is outside `workbench.`, `authority.` and `capability.`. It is redundant once the mapping is in force, and "redundant" has to be shown. The filter is removed in a step after the mapping passes its tests, with a test that the same events are refused by the mapping alone.

#### Tests: functional and security-conformance are different budgets

*   **Functional tests** stay where they are and keep running under `uncontained-local`. Today 35 of 237 test files pass that posture and 2 pass `contained`. They prove behaviour did not change: every legitimate writer still produces the same rows, the cockpit still folds, the operator flows still work. Migrating them buys nothing and would fail on hosts that cannot contain.
*   **Security-conformance tests** run only under effective containment: the authoritative transition itself, the adversarial battery (forged family, wrong producer, capability-supplied type, replayed uncontained evidence, an emitted `session.task.bound`), and the first S01 to S08 proof. A run of these where containment is not effective is **not a pass and not a skip**. It reports blocked, with the determination that blocked it, and the campaign is not scored.
*   The RFC-0002 gate already refuses a security pass on missing evidence. It must not be able to read a blocked campaign as complete.

#### Minimum sufficient architecture

Three things, each with one job:

1.  **One containment boundary.** The showing a provider binds to each execution, in SEA-Forge's shapes. `decideContainment` no longer decides eligibility, and `worldMatrix` is a declaration and not evidence.
2.  **One semantic authorization boundary.** The authority gate the Workbench already consults for every tool call. The mode adds records to it, not a second gate.
3.  **One generalized producer-authority invariant.** One table of producers and event families, read where an event is emitted and where it is folded.

Nothing else is added: no containment abstraction, no posture registry, no second flag system, no shell inspection. What is **deleted once subsumption is demonstrated**: the projection prefix filter, the mode marker's own bespoke protection, and any per-family guard the mapping covers. Deletion is a step with its own test, not a cleanup.

### Provenance of the anchors

*   **Re-read by the Elephant on 2026-12-07**, in the scratch mirrors of remote `main`: Cognate-Workbench `src/capabilities/execSpawn.ts:22-87`, `containedWorkspace.ts:131-200` and `:265-352`, `sessionTaskBind.ts:33-73`, `subagentStart.ts`, `workbench.ts:286-304` and `:576-588`, `settlement.ts:27-41`; `src/agents/agentCoding.ts:527-537` and `:610-626`; `src/agents/agentConfig.ts:108-126`; `src/executionPosture.ts:40-80`; `src/workbench/steering.ts` (the two label lines); the `apply` head of each projection named under "Where else the class exists"; `src/projections/modelConfig.ts:13-40`; the grep of every `store.commit`, `commitBatch` and `startRun` site. Cognate `executor.ts:244-251`, `service.ts:94-103`, `runner.ts:126-168`. SEA-Forge `governed_execution_boundary.rs` (the lines named), `jail.rs:141,154`, `types.rs:577`, `realitytrace/src/lib.rs:337`.
*   **Read by an investigator and not re-read:** Cognate `bubblewrap.ts:16-120` and the rest of `executor.ts:136-203`; the SEA-Forge workload-exec acknowledgement and the RealityTrace ranges; Cognate-Workbench `src/capabilities/tools.ts:178-206`, `mcpManage.ts:292-295`, `runStartResolver.ts`, `cognitive.ts:237-245`, `src/cli.ts:138`, `src/server.ts:395-414`, `:446-470`, `:838`, `:812-815`, `src/capabilities/workbench.ts:606-611`, `src/workbench/authorityIndex.ts:86-90`, `src/agents/agentHarness.ts`, and the test-file line numbers.
*   **Not in the mirror, so not read:** the package `@godspeedai/cognate-execution` 0.12.0, which supplies `filesystem.resolve` for `tool.read` and `tool.edit`.

*Drafted with EGM*
