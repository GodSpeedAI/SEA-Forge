# R10 frontier facts (read-only, origin/main)

Method: `git grep` / `git show origin/main:<path>` only. No checkout, no writes to either repo. Line numbers refer to origin/main.

## 1. Can a model-driven path make `agent.cognitive` emit `world.settled`, `experiment.round.completed` or `method.accepted`?

**Short answer:** Not through a model-chosen argument in this repo. There is one capability-level gap: `subagent.start` lets an agent principal pick any agent id, and nothing gates `agent.cognitive` at run start.

**All `agent.cognitive` start sites** (grep `AGENT_COGNITIVE` / `"agent.cognitive"`):
- `src/capabilities/cognitive.ts:106` is the only `startRun` with `AGENT_COGNITIVE`. It is `record()`, which runs as `options.systemCaller` (SYSTEM_CALLER, server.ts:766 region). Callers of `record()` are capability handlers only.
- `src/agents/agentCognitive.ts:8,14-22,30-37` defines the agent. It emits any `eventType` in `COGNITIVE_EVENT_TYPES` (which includes `world.settled`, `experiment.round.completed`, `method.accepted`) and does not check who started it.
- `src/capabilities/subagentStart.ts:36-57` is a generic starter: `agent: input.agent` (line 56) is not validated. The child principal is `wb-agent:*` (agent kind) or `wb-agent:coding` (lines 51-54). It needs a parent run (`ctx.runId`, line 37).
- `src/agents/agentCoding.ts:882-885` hardcodes `AGENT_CODING` for the model's `subagent` tool. I found no model-controlled path that sets the agent id.
- `src/experts/admission.ts:267` only reads `run.agent`; it does not start a run.

**Who can emit each event** (the `record()` call sites in `cognitive.ts`):
- `world.settled`: `cognitive.ts:305`, from `world.settle`. Guard at `:294`: `if (ctx.runId) throw`. `world.settle` is in OPERATOR_ONLY (`server.ts:395-414`, line 31 of the list). Operator only.
- `method.accepted`: `cognitive.ts:412`, from `method.accept`. Guard at `:407` (`ctx.runId`). `method.accept` is in OPERATOR_ONLY (`server.ts:398-400`). Operator only.
- `experiment.round.completed`: `cognitive.ts:394`, from `experiment.round` (handler `:361-394`). **No `runId` or actor-kind guard.** `experiment.round` is in the GRANTED list (`server.ts:293`) and is NOT in OPERATOR_ONLY, so an agent principal may invoke it. Preconditions are a frozen criterion, parent equals settled head, and round budget (`:366-368`). The agent loop does not call it (no `ctx.invoke("experiment.round")` in `agentCoding.ts`).
- Other events from `record()`: `case.opened` `:161`, `criterion.frozen` `:172`, `world.baseline/candidate` `:179-180`, `verification.observed` `:216` (from `verification.run`, which is agent-allowed and not invoked by the loop), `world.candidate.rejected` `:392`, `method.recommended` `:402` (from `method.review`, no guard, agent-allowed).

**Capability policy** (`src/server.ts`):
- GRANTED list: `:286-299` (`subagent.start` at `:299`; cognitive ids at `:293`). `WORKBENCH_CAPABILITY_IDS` spread at `:364`.
- OPERATOR_ONLY set: `:395-414`. It contains `world.settle` and `method.accept`, but **not** `experiment.round`, `method.review`, `verification.run`, `case.*`, or `subagent.start`.
- `buildPolicy` (`:418-441`): system branch `:423`; operator branch `:426-431`; agent branch `:434-438` (agent principal allowed for GRANTED minus OPERATOR_ONLY).
- Action policy `buildActionPolicy` (`:446-469`): the only `run.start` rule is `:458` (agent.expert runs must come from an assignment). Everything else falls through to `allow: true` (`:468`). **`agent.cognitive` run starts are not gated by the action policy.**

**Capability runtime** (`tool.capability_invoke`, `src/capabilities/capabilityRuntime.ts:365-373`): it routes only to mounted capability-bundle interpreters (`invokeFlow`, `table.get(keyOf(capabilityId, ...))`, about `:300-360`). It does not reach kernel `cognitive.*` handlers. So a model cannot reach `experiment.round` through `tool.capability_invoke`.

**Other `startRun` sites** (all use fixed agent ids, not model-controlled): `capabilities/*.ts` (system caller, `AGENT_CONFIG`), `capabilities/containedWorkspace.ts:195`, `experts/bridge.ts:52` (agent.expert, gated), `remote/mobile.ts:515` (agent.harness/agent.coding), `ui/App.tsx:5183` (agent.coding/agent.harness). The generic HTTP run-start route lives in the external runtime package, which is not in this repo, so whether a client can name `agent.cognitive` directly is **not verifiable here**.

## 2. Callers of `evidence.record`; does `worker.return` write evidence?

- `evidence.record` callers in `src`: only `src/ui/workbench/Workbench.tsx:386` (`onRecord`, status from the UI form).
- Tests that record `status: "pass"`:
  - `test/E2E-workbench.test.ts:152`
  - `test/J-WB-review-gate.test.ts:27` and `:40`
  - `test/wb-helpers.ts:130-136` (`acceptTask` helper, `ev()` records `pass` with kind `test` or `independent-check`). Helper referenced from 61 test-file matches (I did not enumerate them).
  - `test/J-TASK-session-scope.red.test.ts:90` (`pending`).
- Agents, skills, automations: none found. `src/agents/agentCoding.ts` has no `evidence.record` call. `src/experts`, `src/skills`, and `src/agents` contain no caller.
- Handler `src/capabilities/workbench.ts:347-362`: no actor-kind or `requireUser` check. It refuses `kind: "human"` (`:350`) and unknown criterion ids (`:351`). Any status is accepted, including `pass`.
- Policy: `evidence.record` is in `WORKBENCH_CAPABILITY_IDS` (`workbench.ts:49`), so it is GRANTED (`server.ts:364`) and not OPERATOR_ONLY. **An agent principal may record `pass` evidence.** No test relies on an agent principal doing so; the tests run as the operator.
- Producers of `workbench.evidence.recorded`: `workbench.ts:361` (evidence.record), `:396` and `:400` (human rows from `task.review.decide`, `requireUser` at `:385`/`:40`). Nothing else.
- **`worker.return` does not produce evidence.** `workbench.ts:365-370` records only `workbench.worker.returned` with the `WorkerReturn` payload (including its `evidence` array, which is stored but not converted into evidence rows).
- `observations.ts:25-40` forwards settlement and cognitive events to RealityTrace. It writes no evidence rows.

## 3. What can a declared proof express?

- **Shape:** one argv, one cwd, one timeout, per workspace. `src/capabilities/settlement.ts` `validateProof` (around lines 33-48): argv 1-64 strings, cwd relative, `timeoutS` 1-3600, keys limited to `workspaceId/argv/cwd/timeoutS`. Declaration event `workbench.proof.declared` (`src/settlement/orchestrator.ts:30`).
- **Declare paths:** `workspace.proof.declare` (`settlement.ts`, `operatorOnly`: `ctx.actor.kind !== "user" || ctx.runId` is refused). `workspace.proof.declare_contract` takes a SWE_SEED eval spec and calls `exportSweSeedProof` (`src/settlement/sweSeed.ts:62-89`). That returns a single `argv`, cwd, and check id. Still one command.
- **Not tied to a Task.** `grep -i task` over `src/settlement/*.ts` and `src/capabilities/settlement.ts` returns nothing. The proof is keyed by `workspaceId`. The orchestrator selects the proof declared before the run started (`orchestrator.ts:109-116`, filter on `PROOF_DECLARED` plus `workspaceId`, position less than run start). `src/settlement/realitytrace.ts:32-38` fixes the question id to `workbench-task-proof`, once per enrolled workspace. The doc comment at `realitytrace.ts:2` says "the task's declared verifier", but that is wording only.
- **Verification:** `realitytrace.ts:108-130` `verify()` runs the single argv under the containment launcher and reads `observations[0]`. One exit code per run.
- **Per-operation settlement** (`orchestrator.ts`):
  - Operations are `run.invocation` events with `ok`, an `authority.operationId`, and capability in `CONSEQUENTIAL_CAPABILITIES` (`:29`: `tool.edit`, `tool.bash`, `tool.run_code`) (`:86-89`).
  - Evidence is verified once per run and reused (`mine(SETTLEMENT_EVIDENCE).at(-1)`, around `:136-150`).
  - Each open operation then gets `seaForge.submitEvidence(packet)` (`:169`) and `seaForge.settle(op.operationId, op.worldRef)` (`:189`).
  - So SEA-Forge settles per operation, using one run-level proof result. It does not check per task or per acceptance criterion.

## 4. Horizon `/desk/case` → `openCase`

- Route: `src/app.ts:3761-3767`. `checkPurpose` (`workspace-records.ts:32-37`), then `openCase(runtime.runtime.store, ...)`, then redirect. **Local Horizon record only.**
- `openCase` (`src/capabilities/workspace-records.ts:39-56`): commits a `horizon-cases` record (`CASE_COLLECTION`, line 10) with `case_ref: case:${randomUUID()}` (`:44`). It makes no call to the case keeper.
- `OpenCase` fields (`:15-27`): `case_ref`, `purpose`, `opened_at`, `operator`, optional `attributed_operator`, `tenant`. **No reference to a Workbench Task or Case Assignment.**
- Keeper client: `src/adapters/sea-forge-case.ts`. Exports include `listCases` (`:257`), `caseSteps`, `advance`, `decide`, `humanTaskComplete`, `addItem`, and `commit` (`:194-198`, `case_commit`). **No export opens a case.** `app.ts:121` imports neither `commit` nor any case-opening function. Keeper case creation is therefore **not reachable from Horizon in this tree**.
- Two sources of the "open case":
  - `latestCase` (`workspace-records.ts:59-66`): newest Horizon record by `opened_at`, tenant-scoped. Used at `app.ts:1321`, `:1601`, `:1812`.
  - `keeperOpen` (`app.ts:1814-1815`): newest keeper case with state `Running` or `Waiting for your approval`, from `keeperCases()` (`app.ts:1762-1768`, 2-second cache, `listCases` at `:1767`).
  - Precedence in `deskState`: `openCaseNow` first, then `keeperOpen` (`app.ts:1833`). Case notes use the same precedence (`:1845`). `home` uses `openCaseNow !== null || keeperOpen !== null` (`:1853`).
  - `deskCases()` (`app.ts:1797-1804`) merges both lists. Horizon refs are `case:<uuid>` and keeper refs are `case:<case_id>`, so both carry the same `case:` prefix.
- Workbench link: none in Horizon's case record. The only Workbench contact is `src/adapters/workshop.ts:152` (`assign:${caseId}:${stepId}`), used from keeper plan items (`app.ts:3200-3205`). That ties a keeper case step to a Workbench agent assignment, not a Horizon `case_ref`.

## Not found / not verified
- Generic run-start HTTP route and client-side `startRun` policy: in an external runtime package, not in this repo.
- Full enumeration of the 61 test files using `wb-helpers`: not done.
