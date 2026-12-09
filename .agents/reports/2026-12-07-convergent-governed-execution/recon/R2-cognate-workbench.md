# R2: Cognate Workbench recon (convergent governed execution)

Scope: `~/projects/cognate-workbench` (GitHub GodSpeedAI/Cognate-Workbench). Read from `origin/main` (git show / git grep). Nothing checked out, reset, committed or pushed. Only `git fetch --all --prune` was run.

Citation form: `path:line` on origin/main unless a branch is named. "Not found" means a targeted search returned nothing. "Inference:" marks a conclusion, not a fact.

---

## 1. Repo state

| Item | Value |
|---|---|
| origin/main head | `6a0eab15` (2026-12-05), `fix(deps): pin Cognate 0.12.0 from npm, gate exact pins (#48)` |
| Local `main` | `eab0dc2` (2026-11-27). Stale. Do not use. |
| Current checkout branch | `main` (stale) |
| Tracked files on origin/main | 1354 |
| Test files | 268 `*.test.ts(x)`, 136 named `J-*` |

### Active and relevant branches

`git diff --shortstat origin/main...<branch>` runs from merge-base `eab0dc2`, not from current origin/main. Squash merges mean some of this content is probably already on main. Treat these numbers as upper bounds. `git cherry` counts are also inflated and were not used.

| Branch | Diff vs eab0dc2 | What it adds / note |
|---|---|---|
| `feat/t1a-workbench-egress-receipt` | 131 files, +10680 | Authenticated dedicated receipt relay (`f0641bc` "authenticate dedicated receipt relay", NOT on origin/main), `safeMode.ts` (+154), provenance, `FragmentSlot.tsx`, `CapabilityDetail.tsx`. Stacked base for t1b/t3/t7. |
| `feat/t1b-workbench-sdk-proof` | 169 files, +10753 | Stacked on t1a. Vendors Cognate SDK 0.11.0, verifies #108 authority-settlement proof. |
| `feat/t3-sqlite-store-cutover` | 178 files, +11401 | Stacked. Default local Cell storage to SQLite. |
| `feat/t7-connect-replay` | 178 files, +11472 | Stacked. Connect replay tests. |
| `integration/cognitiveos-108` | ahead 0 | Already merged. |
| `ticket/114-contained-port` | 111 files, +8689 | Contained StdioSpawnPort, real-bubblewrap proof, lifetime invariants. |
| `ticket/112-workbench-rlm` | 86 files, +4087 | RLM governed path, declared-governance rule on contained port. |
| `feat/capability-runtime-t3` | 34 files, +5137 | MCP client T3 invariants (brands, durable commit point, backpressure). |
| `feat/capability-runtime-t4a` | 17 files, +1091 | Stacked on t3. |
| `feat/wp23-assignment-binding` | 37 files, +1599 | WP-23 Case Assignment binding (Horizon handoff). |
| `ticket/117-provenance-completion` | 45 files, +3129 | Settlement provenance (local vs governed). |
| `ticket/119-case-context` | 42 files, +2417 | Case context. |
| `ticket/122-gauntlet-escalate` | 44 files, +3117 | Adds optional operator Gauntlet escalation capability (`f26636d`, `test/J-GAUNTLET-escalate.test.ts`). |
| `cognitiveos/122-drop-gauntlet` | 44 files, +2469 | Same issue #122, but `52ee3fd` "drop unqualified Gauntlet escalation". Conflicts with the branch above. |
| `ticket/111-affordance-truthfulness` | 50 files, +2554 | Affordance field truthfulness. |
| `checkpoint/cognitiveos-110-safe-mode` | 46 files, +2591 | Safe mode. |
| `origin/feat/contained-metered-egress` | 122 files, +9691 | Metered contained model egress (RLM). |
| `ci/required-sea-realitytrace`, `ci/required-bwrap-containment` | ahead 108 / 106 | CI gates for authority-settlement and bwrap proof. Mostly already reflected on main. |

Worktrees: about 20 under `~/projects/_wt/` (`cog-os/*`, `cwb-t3/t4a/t4b`, `wp23-*`, `Workbench-137`), 5 under `sea-rs/.tmp/`, and 3 prunable under `/tmp`. `gsr-heads/cognate-workbench` is a detached checkout at `bd4c0ea`.

### SLP and "Mediation Record / Context Receipt" search

- Searched `src`, `docs`, `test`, `.agents/plans` on origin/main and every local and remote branch for `MediationRecord`, `Mediation Record`, `ContextReceipt`, `Context Receipt`, `semantic least`, `SLP`. **No hits in code, docs or tests on any ref.**
- The only SLP-adjacent code is the cognitive `TraceEntry` (`src/cognitive/mediation.ts:31`) and the settlement `receipt` (SEA-Forge settlement receipt, see section 6).
- No SLP branch exists in this repo. The SLP design lives in sea-rs under `.agents/reports/2026-12-06-semantic-least-privilege/`.

---

## 2. Capability inventory

Status key: `implemented` (code + tests on origin/main), `partial`, `disconnected` (exists, nothing outside its module calls it), `duplicated`, `branch-only`, `described-only`.

### 2a. Task and Task Contract

| Capability | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Task Contract schema | implemented | `src/workbench/types.ts:51` `TaskContract` {context, goal{outcome,deliverable,nonGoals}, skills, authority?, executors, budget?, invariants, acceptance}; `:64` `ContractField` | `J-WB-task-contract.test.ts` (V-001) | Contract fields are optional during BRIEFING and enforced at READY. |
| Acceptance criteria | implemented | `types.ts` `AcceptanceCriterion` {id, kind: test/independent-check/journey/audit/integrity/human, description, required}; `AcceptanceKind` | `J-WB-review-gate.test.ts` | Per-criterion evidence via `evidence.record` `criterionId`. |
| "Done" taxonomy | implemented | `types.ts:71` `DoneLevel` (not-started → finished → produced → tested → ready-for-review → accepted → operationalized); `state.ts:21` `TaskRecord` keeps `finished`, `produced`, `humanApproved`, `operationalized` as separate booleans | `J-WB-review-gate` | UI: `src/ui/workbench/DoneLadder.tsx:30`. Glossary §24 "done is not a single event" is honored. |
| Task status machine | implemented | `types.ts:69` `TaskStatus`; `src/capabilities/workbench.ts:323-344` `task.status.change` transition table | `J-WB-task-contract` | READY requires `contractMissing` empty. ACCEPTED, REWORK and READY_FOR_REVIEW are refused here. OPERATIONALIZED requires `humanApproved`. |
| Contract completeness | implemented | `src/workbench/contract.ts:5` `contractMissing`, `:51` `isContractComplete`, `:55` `defaultAuthority` | `J-WB-task-contract` | |
| Task Authority Scope | implemented | `types.ts:~13` `AuthorityScopes` {filesystem, shell, network, packages, extensions, protectedPaths}; grants `yes|approval|no` (`types.ts` `Grant`); `task.create` sets `defaultAuthority()` (`workbench.ts:219`) | `workbench-authority*.test.ts` | Glossary: "a task without explicit scope uses the application defaults". Matches. |
| `task.create` guard | partial | `workbench.ts:195-245`. Workspace must be known. Session scope requires an existing session in the same workspace. Writes `workbench.task.created`, plus `session.task.bound` for session scope. | `J-TASK-session-scope.red.test.ts` (RED) | No operator guard. Agent-reachable (`WORKBENCH_CAPABILITY_IDS` at `workbench.ts:41`). Creates tasks, does not gate the authority of who creates them. |
| `task.contract.update` guard | partial | `workbench.ts:306-321`. Refused while RUNNING or terminal. Workspace binding fixed. Unknown fields are dropped (`CONTRACT_FIELDS`). | `J-WB-task-contract` | No operator guard. Agent-reachable. Refusal while RUNNING is the only in-flight protection. |
| `task.move` | implemented | `workbench.ts:261-304`. Refused while RUNNING. Exactly one destination. Cross-workspace move promotes to workspace scope. Invalidates bindings by writing `session.task.bound` with `taskId: null`. | `J-TASK-session-scope.red.test.ts` | Agent-reachable (`workbench.ts:43`). |
| `task.list` | implemented | `workbench.ts:248-259`. Workspace task is visible to all sessions in the workspace. Session task only to its owning session. | `J-TASK-session-scope` | Read only. |
| `task.review.request` | implemented | `workbench.ts:373-382`. Requires complete contract and `reviewReadiness` (`src/workbench/ledger.ts:174`). | `J-WB-review-gate` (V-008/V-009) | Readiness is evaluated, not declared. |
| `task.review.decide` | implemented | `workbench.ts:384-404`. `requireUser` (operator guard, `src/workbench/operatorGuard.ts:57`). Accept requires `acceptanceReady` (`ledger.ts:247`, `humanApproved: true`). Writes `kind: "human"` evidence (pass for accept, fail for rework). | `J-WB-review-gate`, `workbench-authority-bypass` | Listed in `OPERATOR_ONLY_POLICY_IDS` (`src/server.ts:~398`). Run actor cannot accept its own work (glossary "Review Gate"). |
| `evidence.record` | implemented | `workbench.ts:347-363`. Refuses `kind: "human"` (must go through `task.review.decide`). Refuses unknown `criterionId`. | `J-WB-review-gate` | Agent-writable for non-human kinds. Status is caller-supplied (`pass|fail|pending`). Inference: an agent can record its own `pass` evidence; acceptance still needs the human decision. |
| `worker.return` | partial | `workbench.ts:365-371` stores `readyForReview` as a caller-declared flag. | `J-WB-review-gate` | The flag is advisory. Readiness uses `reviewReadiness`, not this flag. |
| `session.task.bind` | implemented, with open finding | `src/capabilities/sessionTaskBind.ts:33-46` (no actor check); agent-granted at `src/server.ts:322`; not in OPERATOR_ONLY list | none specific | Confirmed SLP finding 2. Any agent principal can bind or unbind a session's task within the workspace. |
| Session task binding projection | implemented | `src/projections/sessionTaskBindings.ts:14-24` (`session-task-bindings`) | | |

Inference: the Task lifecycle (task.status.change, review, move, bind) is one state machine. Authorization is split: some writers are operator-only (`task.review.decide`), others are agent-reachable (`task.create`, `task.contract.update`, `task.move`, `session.task.bind`).

### 2b. Authority gate and containment

| Capability | Status | Anchors | Tests | Notes |
|---|---|---|---|---|
| `decideWrite` | implemented | `src/workbench/authority.ts:60` | `workbench-authority.test.ts` (22 refs), `workbench-authority-bypass.test.ts` (V-003 path tricks) | Protected paths checked first, then `filesystem.write` grant. Outside-workspace via `filesystem.outsideWorkspace`. |
| `decideShell` | implemented, heuristic | `authority.ts:74`. Protected evidence first (via `mutationTargets`, `shellSafety.ts:431`). Then `shell.run`, `shell.destructive` (`isDestructiveCommand`, `shellSafety.ts:282`), `network.outbound` (`usesNetwork`, `:701`), `packages.install` (`installsPackages`, `:798`). Strictest outcome wins. | `workbench-authority-bypass.test.ts` (V-003 shell mutations) | Command-string classification, not a sandbox. Its own `reason` says so implicitly. Outcomes: allow / approval / deny. |
| `authority.check` | implemented | `src/capabilities/workbench.ts:408-428`. Calls `decideWrite` or `decideShell`. | `workbench-authority.test.ts` | Called by the coding agent loop (below). |
| Tool-loop enforcement | implemented, narrow | `src/agents/agentCoding.ts:712-732`. Gate runs only for tool names `edit`, `bash`, `run_code`. Deny records `workbench.protection.blocked` (protected-evidence) and `authority.decision.recorded` (`point: "tool-loop"`), then fails the tool call. | `J-EXEC-POSTURE`, authority tests | Other tools (read, MCP tools, `capability_invoke`) do not pass through `authority.check` here. Covered elsewhere by capability authorization (below). |
| Run-start refusal | implemented | `agentCoding.ts:~514` records `authority.decision.recorded` `point: "run-start"`, then throws | | |
| `operatorOnly` / `requireOperator` | implemented | `src/workbench/operatorGuard.ts:15` `isDirectOperator`, `:33-52` `operatorOnly` (records refusal before throwing, `reasonCode: "operator-only"`), `:57` `requireOperator` | Indirect only. 0 direct test files. | Used by `task.review.decide`, `settlement`, `taskCheckout`, `containedWorkspace`, `browser`, `terminal`, `identityAdmin`, `harness`, `authorityGrants`, `capabilityBundles`. Confirmed SLP "refusal recorded before thrown". |
| Shared operator policy list | implemented | `src/server.ts:~393-414` `OPERATOR_ONLY_POLICY_IDS` (governance.approval.resolve, identity.*, task.review.decide, authority.elevate, workspace.proof.declare*, settlement.status, world.settle, method.accept, ...) | | Single policy point for agent-run access. `session.task.bind`, `steer.enqueue`, `task.move`, `task.create` are not in it. |
| Capability authorization | implemented | `src/workbench/authoritySelection.ts:87` `authorizeCapabilityOp` (ops: invoke, skill.load, activate, harness.*, install, ...), `:16` `principalForActor`, `:24` `liveGrant`, `:36` `governingActivation`, `:56` `liveAuthorityFor` | `workbench-authority-index.test.ts`, `J-CAP-refusal.test.ts` (forged grants, beyond-grant, suspension) | Used by `capabilityRuntime.ts`, `capabilityBundles.ts`, `mcpManage.ts`, `execSpawn.ts`, `runStartResolver.ts`, `runtimeMutex.ts`, `server.ts`. `liveAuthorityFor` has no callers outside its own module. |
| Authority index (read model) | implemented | `src/workbench/authorityIndex.ts:38` `AuthorityIndex` (grant rows, activation rows) | `workbench-authority-index.test.ts` | Commit-synchronous. |
| Grants store / root grant | implemented | `src/capabilities/authorityGrants.ts:20-21` `LOCAL_ROOT_ID`, `OPERATOR_ROOT_GRANT_ID`; `:55` component; `:146` `seedOperatorRootGrant`; `:158` `sweepExpiredGrants` | `criterion-authority.test.ts`, `containedProfileAuthority.test.ts` | |
| `decideContainment` | implemented | `src/capabilities/execSpawn.ts:64`. Requires a `PostureRecord` for any restriction the world cannot enforce. Rejects if the record claims more than the matrix supports (`posture-inaccurate`) or gives no note. Fail-closed on unknown kind. | `execSpawn`-related (1 test file) | |
| `worldMatrix` | declaration, not evidence | `execSpawn.ts:50-62`. Static `switch` per kind: `linux-bubblewrap`, `local`, `ssh`, `wsl`. Only `caps` varies (`probes.prlimitVerified`). | | Confirmed SLP claim that `worldMatrix` is a declaration. |
| `spawnGoverned` | implemented | `execSpawn.ts:184`. Used by `mcpManage.ts`. Ledger events `capability.mcp.spawn.intended / spawned / exited`. `reconcileSpawnLedger` at `:377`. | 7 test files reference it | |
| Execution posture | implemented | `src/executionPosture.ts:16` `ExecutionPosture = "contained" \| "uncontained-local"`; `:21` `parseExecutionPosture`; `:49` provider metadata `effects: "refused"` under contained; `:67` `postureRegistry` | `J-EXEC-POSTURE.test.ts` | Lives in `src/`, not `src/capabilities/`. Set via `COGNATE_EXECUTION_POSTURE`. |
| Contained launch | implemented | `src/capabilities/containedLaunch.ts` (plan/digests `:195-225`, `refuse` `:224`, `assertTrustedPath` `:253`); `launchGate.ts:15` `LaunchGate` | `J-RLM-contained-port*.test.ts` (real bubblewrap), `bwrapGate.test.ts` | Bubblewrap provider itself is in the external package `@godspeedai/cognate-execution` (not in this repo). |
| Contained workspace | implemented | `src/capabilities/containedWorkspace.ts:106` `safeInspection`; `:263` component; reports `executionPosture` | `ui-contained-workspace.test.tsx`, `containedProfileAuthority.test.ts` | |
| Spawn scope | partial | `src/capabilities/spawnScope.ts:13` `SpawnScope`; used only by `containedStdioPort.ts` | 0 direct test files | |
| `safeMode` fold | partial | `src/workbench/safeMode.ts:40` `foldSafeMode`, `:102` `SafeModeController`, `:60` `readBootExclusion` | `J-CAP-safemode.test.tsx` | `foldSafeMode` has no callers outside its module by name. Boot path not traced further. |
| Mediation host | implemented, cognitive-only | `src/cognitive/mediation.ts:80` `MediationHost`, `:87` `createMediationHost`; tiers `TIER_RANK` (`:17`): governance > system > product > user; `TraceEntry` `:31` (observed / transformed-request / transformed-result / short-circuited / denied) | `cognitive-semantics.test.ts` | Used by `capabilities/cognitive.ts` only (`createMediationHost`). Not in the tool-call path. This is the closest existing thing to a Mediation Record. |
| Sentinel invariants | implemented | `src/cognitive/sentinel.ts:9` `InvariantId`: human-approval, no-synthesized-approval, declared-capability, protected-evidence, irreversible-preflight | `J-COG-*` | Mediator for cognitive path. |
| Risk preflight | implemented | `src/cognitive/preflight.ts:11` `classifyDestructive`, `:22` `composePreflight`, `:50` `riskPreflight` | `J-COG-*` | |

### 2c. Agent paths

| Capability | Status | Anchors | Tests | Notes |
|---|---|---|---|---|
| `agent.coding` run body | implemented | `src/agents/agentCoding.ts:28` `AGENT_CODING`; presets `:35` (standard / ptc / minimal); `:253` `TOOL_DEFS`; `:344` `EXPERT_TOOL_DEFS`; `:374` `RLM_TOOL_DEF`; `:492` `createAgentCodingAgent` | many | |
| Task scope for a run | implemented, with open finding | `agentCoding.ts:~529-546`. Run takes `taskId` from input, checks availability through `task.list`, resolves checkout through `task.checkout.resolve`. | | Confirmed SLP finding 3: whoever starts a run chooses its Task. |
| Subagent start | implemented | `src/capabilities/subagentStart.ts` (fire-and-forget; correlation `subagent:<parentRunId>:<id>`); `src/projections/subagents.ts` folds `subagent.spawned` | | Children excluded from top-level `sessions` projection. |
| Steering | partial | Pure inbox in `src/workbench/steering.ts:11` `emptyInbox`, `:19` `enqueue`, `:57` `drainStep`, `:71` `drainTurn`, `:93` `foldInbox`. `steer.enqueue` at `src/capabilities/workbench.ts:579-586` (no actor check). Consumed as `workbench.steer.consumed` in `agentCoding.ts`. | | Confirmed SLP finding 1. Not in OPERATOR_ONLY list. Steer text goes to the model as a role message. |
| Expert Assignment | implemented | `src/assignments/assignmentBinding.ts:13` `authorizeAssignmentAction` (interrupt/resume/spend; local operator), `:42` `startAssignedRun`; `src/capabilities/assignmentControls.ts:25`; `expertEffect.ts` (`expert.effect.resolve`); `src/experts/` (`service.ts` 60 KB, `billing.ts`, `persistence.ts`, `state.ts`) | `J-EXPERT-OWNERSHIP-MULTI`, `expert-admission.test.ts`, `expert-effect.test.ts`, `expert-governance.test.ts` | Glossary: Expert Assignment is distinct from Case Assignment and Task. |
| Case Assignment (Horizon handoff) | implemented | `src/capabilities/sessionCaseAssignment.ts:22` `CaseAssignmentHandoffInput`, `:41` component; `src/assignments/handoffSource.ts:8,17,25` | `J-CASE-ASSIGNMENT-handoff.test.ts` | Candidates come from Horizon's case keeper (`server.ts:248-250`). Null means no candidates. |
| Harness adapters | implemented | `src/agents/harness/adapters/` claude, codex, acp (`acp.ts:28` `AcpDriver`). Wired at `src/agents/harness/sessions.ts:75`. | | Whether `acp` is the SEA-Forge ACP path: not found. |
| Cognitive agent | implemented | `src/agents/agentCognitive.ts:10` `COGNITIVE_EVENT_TYPES` (allowlist, includes `experiment.round.completed`, `world.settled`, `method.accepted`, `verification.observed`); `:29-37` emits any allowlisted type with caller payload. | `cognitive-semantics.test.ts` | Comment: "Authority is checked there [in handlers], not here." See open question Q4. |

### 2d. Settlement, evidence, evaluation

| Capability | Status | Anchors | Tests | Notes |
|---|---|---|---|---|
| Task evidence ledger | implemented | `src/workbench/ledger.ts` `reviewReadiness` (:174), `acceptanceReady` (:247), `evidenceClosureForTask` (:390); `types.ts` `EvidenceEntry`, `EvidenceStatus` = pass / fail / pending | `J-WB-review-gate` | |
| Workflow node evidence | implemented | `types.ts` `WorkflowNode.acceptance`, `WorkflowEdge.evidenceRequired`; `src/workbench/workflow.ts`; `WorkflowGraph.tsx`, `NodeInspector.tsx` | `J-WB-*` | `needs` vs `after` edge modes. |
| SEA-Forge governed settlement | implemented, partly branch-only | `src/settlement/orchestrator.ts:29` `CONSEQUENTIAL_CAPABILITIES` (`tool.edit`, `tool.bash`, `tool.run_code`); `:56` `SettlementStatus` = settled / rejected / unsettled / refused / not-attempted; `:73` `createSettlementOrchestrator`. Workbench "never decides the outcome" (`src/settlement/README.md:39`). | `J-SW01-SETTLEMENT`, `J-SW02-PROOF-CONTRACT`, `receipt-orchestrator.test.ts`, `receipt-relay.test.ts`, `settlement-config.test.ts` | Requires `COGNATE_GOVERNANCE=sea-forge` and `COGNATE_REALITYTRACE_*` (`server.ts:594-595`). |
| Proof declaration | implemented | `src/capabilities/settlement.ts:21-24` `workspace.proof.declare`, `.declare_contract`, `workspace.proof.current`, `settlement.status`; `:60` `validateProofContract`; `src/settlement/sweSeed.ts` (imports a SWE_SEED proof) | `J-SW02-PROOF-CONTRACT`, `proof-current.test.ts` | Declare and status are operator-only. |
| RealityTrace settlement verifier | implemented | `src/settlement/realitytrace.ts:62` `RealityTraceCli` (run, ledger, ensureRepo, verify); env `COGNATE_REALITYTRACE_BIN/DATA_HOME/STATE_HOME` (all-or-nothing) | `J-RT-realitytrace.test.ts`, `J-COG-realitytrace.test.ts` | |
| Receipt relay | partial on main, extended on branch | main: `src/settlement/receiptRelay.ts:11,25,31,47` (`requestReceipt`, 120 s timeout); `receiptAdmission.ts:6` `ReceiptMode` = legacy / dedicated. Branch `feat/t1a-workbench-egress-receipt`: authenticated dedicated relay (`f0641bc`), not on main. | `receipt-relay.test.ts`, `J-SEA-RECEIPT-PEER.test.ts` | "Context Receipt" as SLP names it: not found. This is a SEA-Forge settlement receipt. |
| Settlement provenance | implemented | `src/settlement/provenance.ts:13` `SettlementScope` = local / governed; `:30` `LOCAL_SETTLEMENT`; `:33` `governedSettlement` | `J-COG-settlement-provenance.test.ts` | |
| Observation delivery to RealityTrace (SXR) | implemented | `src/observations.ts` (header: "Usage pass U6", RealityTrace = SXR). Trace-worthy events committed to an outbox in the same decision (`outboxFor`, server.ts:881). `ObservationDelivery` drains at-least-once to the pinned SXR CLI. Read side: `observation.status`, `observation.record`. Wiring `server.ts:1251,1280`. | `J-COG-liveverify`, `J-RT-realitytrace` | Delivery gives no verification or settlement standing (glossary "Workbench Observation Delivery"). |
| Session trace projection | implemented | `src/projections/sessionTrace.ts` folds `run.invocation`, `session.turn.started`, `tool.call.started/completed/failed`. UI `App.tsx:3783` `useProjection("session-trace")`. | | Live and durable. |
| Frozen criterion | implemented | `src/cognitive/criterion.ts:30` `freezeCriterion`, `:36` `criterionIntact`, `:41` `reviseCriterion` (needs authority kind), `:65` `observe` | `criterion-authority.test.ts`, `J-COG-*` | |
| Verification run | implemented | `src/capabilities/cognitive.ts:207-213` `verification.run`: checks must be in frozen criterion. Events `verification.ran / passed / failed`. | `J-COG-liveverify.test.ts` | |
| Experiment round (bounded search) | implemented, UI read-only | `src/cognitive/experiment.ts:9` `ExperimentRound`; `:7` `RoundResult` = improved / neutral / regressed / invalid; `:8` `RoundDecision` = retain / discard / escalate; `:46` `judgeRound`; `:54` `foldSearch`. Capability `src/capabilities/cognitive.ts:361-394` `experiment.round`: parent must equal settled head (:367), budget `maxRounds` (:368), sandbox `sbx-<roundId>`, records `experiment.round.completed` (:394). | `J-COG-search.test.ts` (5 refs), `cognitive-semantics.test.ts` | No UI caller of `experiment.round`. `CognitiveFrame.tsx` only displays `search.rounds` (projection, cognitive.ts:285). |
| Method recommendation / adoption | implemented | `src/cognitive/method.ts:20` `recommendFromRounds` (minSupport), `:37` `acceptMethod` (needs authority), `:45` `observerMayWrite`; capabilities `method.review`, `method.accept` (operator-only) | `J-COG-*` | |
| World settlement (cognitive) | implemented | `src/capabilities/cognitive.ts:291-304` `world.settle`: "human-only promotion of a candidate to the settled world"; refuses if `ctx.runId` is set (:294). | `J-COG-*` | Different from task acceptance and from SEA-Forge settlement. |
| Security-conformance cases (S01-S08) | not found in this repo | `S01` cited only in `test/J-AUTH-REBIND.test.ts:4` ("godspeed-readiness S01"); `S02` in `test/J-EXEC-POSTURE.test.ts:6`. No S03-S08 identifiers. | | Defined in godspeed-readiness, not here. |

### 2e. Other capabilities used by the lifecycle

| Capability | Status | Anchors | Notes |
|---|---|---|---|
| Governance (SEA-Forge external authority) | implemented | `src/capabilities/governance.ts` `governanceComponent`, `externalAuthorityFromEnv`; `server.ts:573-595` | See section 4. |
| Plans / plan review | implemented | `src/projections/plans.ts` (`plan.review.requested/decided`); `src/domain/planGate.ts`, `src/domain/approvalGate.ts` | Separate review gate from tasks. |
| Automations / schedules | implemented | `src/schedules/` (evaluator, service); Workbench `AutomationPanel.tsx` | |
| Skills (Skill OS) | implemented | `src/workbench/skillOs.ts`, `capabilityBundles.ts`, `bundleStore.ts`, `capabilityRuntime.ts:123` | `capability-bundles` design. |
| Artifacts | not found as a first-class entity | 51 non-CSS `src` lines mention "artifact"; none reviewed as domain entities | |

---

## 3. Lifecycle mapping

The brief's lifecycle is: intention → governing context → authorized execution → observation → evaluation → settlement or inconclusive → UI presentation → continuation. Workbench has two parallel lifecycles (Task and Case/World) plus a SEA-Forge settlement path. Neither covers the whole chain.

| Stage | Task lifecycle (Workbench) | Case / World lifecycle (cognitive) | Settlement path (SEA-Forge) | Verdict |
|---|---|---|---|---|
| 1. Intention / expected outcome | `TaskContract.goal.outcome` (`types.ts:51`) | `case.open` with `desiredOutcome` (`CognitiveFrame.tsx:70`) | none | Present, two objects |
| 2. Governing context (authority, scope, constraints) | `authority: AuthorityScopes`, `protectedPaths`, `invariants`, `context.workspaceId` | `criterion.freeze` (criterion is the governing contract), `reviseCriterion` needs authority kind | `proof` declared before run (`settlement.ts:21-24`) | Partial. Task authority and capability grants are separate planes. |
| 3. Authorized execution | `authority.check` in agent tool loop (`agentCoding.ts:712-732`), `decideShell`/`decideWrite` | `sentinel` mediators, `preflight`, sandbox `sbx-*` round | `containedVerifierLauncher` (read-only, `settlement/launcher.ts:20`); `spawnGoverned` for MCP | Implemented for file/shell tools. Other tools go through capability grants (`authorizeCapabilityOp`). |
| 3b. Containment decision | `decideContainment` (declared matrix, `execSpawn.ts:64`) | n/a | SEA-Forge authorizes each contained spawn before sandbox (`server.ts:651`) | Real containment is bubblewrap (external package). `decideContainment` is a declared-capability check. |
| 4. Observation of actual effects | `task.activity` (`state.ts:36`, from tool events); `session-trace` projection; `workbench.protection.blocked` | `verification.run` (process result is the fact, `cognitive.ts:9`); `observation.record` to SXR | RealityTrace runs the declared proof contained, derives evidence from exit code (`settlement/README.md:5-12`) | Present. Observation to RealityTrace is one-way and carries no verification standing. |
| 5. Evaluation against explicit criteria | `reviewReadiness` / `acceptanceReady` (`ledger.ts:174,247`) over `AcceptanceCriterion[]` | `criterion.observe` (`criterion.ts:65`); `judgeRound` against best (`experiment.ts:46`) | SEA-Forge settles each operation | Present. Three evaluators. |
| 6. Evidence-bearing settlement OR inconclusive | Human `task.review.decide`: accept (human pass) or rework (human fail). Inconclusive = stays READY_FOR_REVIEW or REWORK. | `world.settle` (human only). Round result `invalid` / `neutral` / decision `escalate`. | `settled` / `rejected` / `unsettled` (`orchestrator.ts:56`) | Present. Four vocabularies (see section 5). |
| 7. UI presentation | Workbench cockpit tabs: tasks, workflows, capabilities, automations (`Workbench.tsx:34`); `DoneLadder`, `LedgerPanel`, `ReviewCard`, `AuthorityPlane`, `RuntimeStrip`, `ContractBar` | `CognitiveFrame.tsx` (DESTINATION, PRESENT, DEVIATION, NEXT MOVE, SETTLEMENT, AUTHORITY, SEARCH, METHOD, REALITY) | `SettlementCard.tsx`, `GovernancePane.tsx`, `GovernanceApprovalCard.tsx` | Present. Refusals show in `AuthorityPlane` and governance surfaces. |
| 8. Continuation from resulting state | status transitions (`task.status.change`), `task.move`, session bindings | method accept / active, world attach / discard, `case.derive` | settlement "restart resumes from the record" (`settlement/README.md`) | Partial. Inference: continuation from a rework result is a status change plus new evidence, not an explicit successor record. |

### Experiment mapping (SLP "controlled experiments")

| Element | Where it lives | Status |
|---|---|---|
| Hypothesis | `ExperimentRound.hypothesis` (`experiment.ts:17`) | implemented |
| Initial conditions | `parentWorldHash` = settled head (`cognitive.ts:367,393`) | implemented |
| Intervention | candidate world, sandbox `sbx-<roundId>` (`cognitive.ts:369`) | implemented |
| Measurement | frozen criterion score (`criterion.ts`, `judgeRound` `score`) | implemented |
| Comparison | `judgeRound(valid, score, best, epsilon)` (`experiment.ts:46`) | implemented |
| Repetition | `maxRounds` budget (`cognitive.ts:368`), `foldSearch` (`experiment.ts:54`) | implemented |
| Adversarial case (agent establishes an unauthorized consequence) | no dedicated experiment test. Adjacent tests: `J-CAP-refusal` (forged grants), `workbench-authority-bypass`, `J-CAP-t3-properties` (fast-check adversarial MCP server) | not found as an experiment |
| Failed / inconclusive | `RoundResult.invalid`, `RoundDecision.escalate` | implemented |
| Developmental progression | `recommendFromRounds` (`method.ts:20`), human `acceptMethod` | partial. No developmental measure found. |

---

## 4. Interfaces to other products

| Product | Direction | Surface | Anchors | Contract / event kinds |
|---|---|---|---|---|
| SEA-Forge (governance) | consumes | env `COGNATE_GOVERNANCE=sea-forge`, `COGNATE_SEA_FORGE_SOCKET`, `_ACTOR`, `_OPERATOR` | `server.ts:236-237`, `:571-595`, `src/capabilities/governance.ts` | Contained posture is required (`server.ts:577`). One client decides admission and contained launch (`server.ts:584-588`). |
| SEA-Forge (governance socket) | consumes | governance socket server; approvals `governance.approval.resolve`, `governance.approvals.list` | `server.ts:396`, `:935` `governanceComponent` | Escalations wait on operator resolution in SEA-Forge (`server.ts:867`). |
| SEA-Forge (contained spawn authorization) | consumes | each contained spawn authorized for its execution profile before sandbox | `server.ts:651-663`; `containedLaunch.ts` digests | Digests and decision id only. |
| SEA-Forge (settlement receipt) | consumes | `receiptRelay` socket, `requestReceipt` | `src/settlement/receiptRelay.ts:47`; `server.ts:594` (socket must match SEA-Forge socket) | `VerifiedReceipt` status settled / rejected, `final: true`. |
| SEA-Forge (ACP path) | not found | `acp.ts` is a harness adapter, not SEA-Forge ACP | `src/agents/harness/adapters/acp.ts:28`; `sessions.ts:75` | |
| RealityTrace (SXR) | emits | observation outbox → `ObservationDelivery` → pinned SXR CLI | `src/observations.ts`; `server.ts:881, 1251, 1280` | Trace-worthy event types. Read via `observation.status`. |
| RealityTrace | consumes | settlement proof runs; `RealityTraceCli.run/ledger/ensureRepo/verify` | `src/settlement/realitytrace.ts:62`; `PROOF_QUESTION` (`:33`, `workbench-task-proof`) | `verify` throws if RealityTrace ran a different verifier. |
| Horizon | consumes | `identity.connectHorizon` (90-day key, `KEY_FILE = workbench.key`); Case Assignment candidates from Horizon's case keeper | `src/capabilities/connectHorizon.ts:13-15,35`; `server.ts:248-250`; `src/assignments/handoffSource.ts` | Handoff refused when no candidate source. |
| Horizon | consumes | `session-case-assignment` capability | `sessionCaseAssignment.ts:22,41` | |
| Gauntlet | not found in `src`, branch-only | `ticket/122-gauntlet-escalate` adds optional operator escalation (`test/J-GAUNTLET-escalate.test.ts`); `cognitiveos/122-drop-gauntlet` drops it | branches | Gauntlet escalation has no origin/main code. |
| Cognate SDK (external) | consumes | `@godspeedai/cognate-*` packages pinned to 0.12.0 (`package.json`), including `cognate-execution` (bubblewrap) and `cognate-ui-astryx` (0.12.0) | `package.json:42,104`; commit `6a0eab15` | Bubblewrap provider and runtime are outside this repo. |
| SWE_SEED | consumes | `exportSweSeedProof`, `COGNATE_SWE_SEED_BIN`, `COGNATE_PROOF_SOURCE` | `src/settlement/sweSeed.ts:5-62` | Accepts `swe_seed.eval_proof.v1` only. |

---

## 5. Duplications and disconnections

| # | Observed | Side A | Side B | Note |
|---|---|---|---|---|
| D1 | Three "settlement" meanings | Task acceptance (`task.review.decide`, `ledger.ts`) | Cognitive `world.settle` (`cognitive.ts:291`); SEA-Forge `settled` (`orchestrator.ts:56`) | Glossary (`docs/glossary.md` "World settlement, operational settlement") already warns against the collision. |
| D2 | Two lifecycles for one unit of work | Task (`types.ts`, `state.ts`, `workbench.ts`) | Case / Criterion / World (`src/cognitive/case.ts`, `criterion.ts`, `cognitive.ts`) | Both have an outcome, criteria, evidence and human acceptance. No code links a Task to a Case beyond `workspaceId`. Inference: the convergence question. |
| D3 | Two authority planes | `AuthorityScopes` Grant yes/approval/no (`types.ts`, `authority.ts`) | Capability grants and activations (`authorityIndex.ts`, `authoritySelection.ts`), plus SEA-Forge external authority | Different vocabularies for the same question (may this run do X). |
| D4 | Three approval surfaces | `approvalGate.ts` (tool approval, `agentCoding.ts:13`) | `governance.approval.*` (SEA-Forge), `plan.review.*` (`plans.ts`) | Each has its own projection and card. |
| D5 | Declared containment vs real containment | `worldMatrix` static (`execSpawn.ts:50`) | bubblewrap launch (`containedLaunch.ts`) in external package | Confirmed by SLP. |
| D6 | Mediation exists but sits off the tool path | `createMediationHost` (`cognitive/mediation.ts`) used only by `capabilities/cognitive.ts` | `agentCoding.ts` tool loop uses `authority.check` directly | Glossary "Mediation" defines ordered checks with tiers. Only the cognitive path has them. |
| D7 | Shell classification vs sandbox | `decideShell` (`authority.ts:74`, string-based) | Contained posture (`executionPosture.ts`) | Two layers. Neither validates the other. |
| D8 | Agent may record cognitive outcome events | `COGNITIVE_EVENT_TYPES` includes `world.settled`, `method.accepted`, `experiment.round.completed` (`agentCognitive.ts:10-24`) | `world.settle` human-only (`cognitive.ts:294`), `method.accept` operator-only | See Q4. |
| D9 | Authority-decision event from three places | `operatorGuard.ts:37` (`point: operator-guard`) | `agentCoding.ts:514, 724, 731` (`run-start`, `tool-loop`) | Same event type with different `point`. Good for evidence. Needs one table (SLP mechanism). |
| D10 | Tests pass posture variants | 36 test files mention `uncontained-local` | 4 mention contained env | |
| D11 | Disconnected helpers | `foldSafeMode`, `liveAuthorityFor`, `SpawnScope` (0 direct tests), `requireOperator` / `operatorOnly` (0 direct tests) | Indirect use only | Confirm before relying on them. |
| D12 | UI cannot start an experiment | `experiment.round` capability (`cognitive.ts:361`) | `src/ui`: no caller, read-only display in `CognitiveFrame.tsx` | Experiment rounds are agent or API only. |

---

## 6. Prior-design claims about this repo

### Confirmed (line-verified on origin/main)

| Claim (source) | Result | Evidence |
|---|---|---|
| Projection prefix filter refuses events outside `workbench.`, `authority.`, `capability.` (SLP) | Confirmed | `src/projections/workbench.ts:13` exact match |
| `steer.enqueue` granted to agents, no actor check (SLP finding 1) | Confirmed | `workbench.ts:579-586`; absent from `OPERATOR_ONLY_POLICY_IDS` |
| `session.task.bind` agent-granted, no actor check, can unbind (SLP finding 2) | Confirmed | `server.ts:322`; `sessionTaskBind.ts:33-46` |
| `task.move` agent-reachable (SLP finding 2) | Confirmed | `workbench.ts:43` |
| Run's Task comes from run input (SLP finding 3) | Confirmed | `agentCoding.ts:~529-546` |
| `task.create` and `task.contract.update` guards exist, with the RUNNING guard on contract update (SLP) | Confirmed | `workbench.ts:198, 308` |
| `operatorOnly` records refusal before throwing (SLP) | Confirmed | `operatorGuard.ts:33-52` |
| `decideContainment` / `worldMatrix` as the admission test and a declaration (SLP) | Confirmed | `execSpawn.ts:50-87` |
| `settlement.ts` records via `recordWorkbenchEvents` (SLP) | Confirmed | `src/capabilities/settlement.ts:27-41` |
| Workbench has an experiment round (prior design) | Confirmed, in the cognitive layer, not Tasks | `cognitive.ts:361-394`, `experiment.ts` |
| Workbench never decides settlement; SEA-Forge settles on RealityTrace evidence (settlement README) | Confirmed | `settlement/README.md:5-12, 39` |
| Gauntlet escalation is in Workbench (branch name) | Contradicted on main, branch-only | `ticket/122` vs `cognitiveos/122-drop-gauntlet` |

### Contradicted or mismatched

| Claim (source) | Finding |
|---|---|
| `SESSION_EVENTS` recording gate at `agentConfig.ts:108-126` (SLP, Elephant re-read) | Lines 108-126 are the workspace-add path. The gate is at `agentConfig.ts:20` (constant), `:155` (recordable set), `:201` (rejection). Anchor is wrong, claim holds. |
| "237 test files, 35 pass uncontained-local, 2 contained" (SLP) | Origin/main has 268 test files, 36 mention `uncontained-local`, 4 mention contained env. Likely a different revision or counting method. Re-measure before citing. |
| "Mediation Record" / "Context Receipt" exist as SLP proposes them | Not found on any ref. Nearest: `TraceEntry` (`mediation.ts:31`) and SEA-Forge settlement receipt. |
| `feat/190-verifiable-authority-decision` (SLP, in SEA-Forge) | Not checked here (not a Workbench branch). |

### Not verified in this pass

- Whether `authority.check` is the only gate for `read`, MCP and `capability_invoke` tools. Authorization for those goes through `authorizeCapabilityOp`. Mapping not fully traced.
- Whether an agent run can call `startRun` with `AGENT_COGNITIVE` directly (Q4).
- Whether `safeMode.foldSafeMode` is called via `readBootExclusion` at boot.

---

## 7. Test coverage map

| Area | Files (origin/main) |
|---|---|
| Task contract / review / scope | `J-WB-task-contract`, `J-WB-review-gate`, `J-WB-protected-evidence`, `J-TASK-session-scope.red`, `J-TASK-expert-provenance.red`, `J-I-work-details` |
| Authority plane | `workbench-authority`, `workbench-authority-bypass` (V-003), `workbench-authority-index`, `J-CAP-refusal`, `J-CAP-review-r1/r3/r4`, `J-CAP-safe-control`, `J-CAP-suspend`, `criterion-authority`, `containedProfileAuthority` |
| Containment | `J-EXEC-POSTURE`, `J-RLM-contained-port`, `J-RLM-contained-port-server`, `bwrapGate`, `aggregateContainment`, `ui-contained-workspace`, `J-RW-ssh-workspaces` |
| Governance / SEA-Forge | `J-SEA-FORGE-AUTHORITY`, `J-SEA-RECEIPT-PEER`, `J-TEAM-security`, `governance-config`, `J-AUTH-CONNECT-HORIZON` |
| Settlement | `J-SW01-SETTLEMENT`, `J-SW02-PROOF-CONTRACT`, `receipt-orchestrator`, `receipt-relay`, `proof-current`, `settlement-config`, `ui-settlement`, `liveSettlement` |
| RealityTrace | `J-RT-realitytrace`, `J-COG-realitytrace`, `J-COG-liveverify` |
| Cognitive | `J-COG-search` (experiment), `J-COG-attention`, `J-COG-cleanup`, `J-COG-settlement-provenance`, `cognitive-semantics`, `E2E-cognitive-console` |
| Experts | `expert-admission`, `expert-effect`, `expert-governance`, `J-EXPERT-OWNERSHIP-MULTI`, `J-TEAM-execution`, `J-TEAM-evaluation` |
| Sessions / agents | `J-CASE-ASSIGNMENT-handoff`, `J-F-delegation`, `J-SCHEDULE-execution` |
| Security-named | `J-AUTH-REBIND` (S01), `J-AUTH-TENANT-ISOLATION`, `J-AUTH-SESSION`, `J-CAP-t3-properties` (fast-check) |

Not found: a test named for the SLP adversarial battery (forged family, wrong producer, capability-supplied type, replayed uncontained evidence, emitted `session.task.bound`). Not found: S01-S08 proof cases.

---

## 8. UI

### Navigation and routes

- Single-page app (`src/ui/App.tsx`, 300 KB). Routing is by hash: `#plugins/<id>` (`App.tsx:4483-4512`), `#sessions/...` (`App.tsx:4792-4808`). No history router.
- Session tabs: `chat` | `trajectory` (`App.tsx:4530`). Trajectory reads the `session-trace` projection (`App.tsx:3783`).
- Right-hand regions: `ReviewPanel` (code diffs, `App.tsx:2225`), `GovernancePane` (`App.tsx:1534`), `AgentsPane` (`App.tsx:1536`), `CognitiveFrame` (conditional), `SettlementCard`, `ExpertsTeamsPanel` (`src/ui/experts/ExpertsTeamsPanel.tsx`, 60 KB), terminal and browser surfaces (`App.tsx:4386`).
- Workbench cockpit: `src/ui/workbench/Workbench.tsx:34` `type Tab = "tasks" | "workflows" | "capabilities" | "automations"`. `TasksTab:155`, `TaskDetail:262`, `WorkflowsTab:433`, `CapabilitiesTab:519`, `AutomationsTab:569`.
- Task detail composes: `ContractBar`, `ContractEditor`, `AuthorityPlane` (grants per axis, protected paths, elevation), `LedgerPanel` (criteria and evidence), `DoneLadder`, `WorkerReturnForm`, `ReviewCard`, `RuntimeStrip`, `ComposerBar`, `MoveTaskControl` (`Workbench.tsx:624`).
- Mobile: `src/ui/mobile/MobileApp.tsx` (remote).
- Components count: `src/ui/workbench/` 30 files; `src/ui/` 22; `src/ui/inspector/` 5; `src/ui/shell/` 10.

### Where progress, refusals, evidence, results appear

| Concern | Surface |
|---|---|
| Run progress | `RuntimeStrip.tsx` (status, steps, tokens, cost), `session-trace` trajectory |
| Refusals | `AuthorityPlane`, `workbench.protection.blocked` and `authority.decision.recorded` (folded by `workbench` projection), `GovernancePane` |
| Evidence | `LedgerPanel`, `DoneLadder`, `ReviewCard` |
| Results | `ReviewCard` (accept / rework, `Enter` / `Escape`), `SettlementCard` |
| Approvals | `GovernanceApprovalCard.tsx`, `GovernancePane.tsx:372`, `ReviewCard` |
| Experiments | `CognitiveFrame` SEARCH section (read-only rounds), METHOD RECOMMENDATION |
| Cognitive settlement | `CognitiveFrame` SETTLEMENT section and `world.settle` button (`CognitiveFrame.tsx:156-158`) |

### Design language

- `DESIGN.md` at repo root is the locked visual system: Cobalt theme, three surface registers (ambient, consequential, graphite). The consequential register (one shadow) is reserved for approval gates and plan review.
- Components are styled by Astryx: `@godspeedai/cognate-ui-astryx` 0.12.0 (`package.json:42`), served as `/astryx.css` and `/theme.css` (`docs/reference/ui-surfaces.md:75-76`).
- App CSS: `src/ui/app.css` (159 KB) plus per-surface CSS (`workbench/base.css`, `cockpit.css`, `review.css`, `workflow.css`, `tasks.css`, `contract.css`, `skills.css`, `automation.css`, `experts/experts.css`, `inspector/inspector.css`).
- Known gap: `App.tsx` renders 21 disabled controls with only a `title` attribute (`docs/reference/ui-surfaces.md` "Known conflict").

---

## 9. Open questions

1. **Q1. Task-to-Case link.** No code ties a Task to a Case or Criterion except `workspaceId`. Is a Task meant to be the operational unit of a Case? Decides whether the two lifecycles converge.
2. **Q2. Agent-writable task and session authority.** `task.create`, `task.contract.update`, `task.move`, `session.task.bind`, `steer.enqueue` are agent-reachable with no actor check. Intended? The SLP guards may cover only the run-visible subset.
3. **Q3. `authority.check` coverage.** Tool-loop gate covers `edit`, `bash`, `run_code` only (`agentCoding.ts:718`). Confirm that the other tools are gated by `authorizeCapabilityOp` and that no path skips both.
4. **Q4. Agent-recordable settlement events.** `COGNITIVE_EVENT_TYPES` (`agentCognitive.ts:10-24`) includes `world.settled`, `method.accepted`, `experiment.round.completed`, `verification.observed`. `agent.cognitive` emits the payload unchecked, and its comment says authority is checked in handlers. Can a run start `AGENT_COGNITIVE` directly? Not settled here. The runtime's agent-start policy lives in `cognate-runtime-api` (external).
5. **Q5. Experiment round from UI.** No UI invoker. Intended as API or agent only?
6. **Q6. Two Gauntlet-122 branches.** Which one is the intended escalation design?
7. **Q7. Branch merge state.** Many long-lived branches (t1a, t1b, t3, t7, ticket/114, ticket/112) overlap main through squashes. Which of them still hold unmerged behavior (notably the receipt relay `f0641bc`) needs a diff against current origin/main, not `eab0dc2`.
8. **Q8. SLP numbers.** Re-measure the test-file counts the SLP design cites (237 / 35 / 2) against current main.
9. **Q9. `safeMode` boot path.** Whether `foldSafeMode` / `readBootExclusion` run at boot. Not traced.
10. **Q10. SEA-Forge ACP.** Whether `src/agents/harness/adapters/acp.ts` connects to any SEA-Forge surface. Not found.

---

## Summary of key facts for the design

- The lifecycle is implemented in two parallel halves (Task review, and Case / Criterion / Experiment / Human world settle). They share no state beyond the workspace.
- Task acceptance is human-only and evidence-gated (`task.review.decide` → `acceptanceReady`). The strongest existing evidence-to-decision path is here.
- Experiment rounds are real and bounded (budget, settled-parent check, frozen criterion, `judgeRound`), but only reachable from API or agent, not from the UI.
- Governed settlement is SEA-Forge's verdict on RealityTrace evidence. Workbench records it and does not decide it.
- The authority gate for file and shell tools is string classification plus protected-evidence matching, run inside the server's own agent loop. Containment is a declared matrix checked against a posture record. Real isolation is in an external package.
- Several SLP findings are confirmed in source (steer, session task bind, task move, run-input task, prefix filter). None of the SLP-proposed record types (Mediation Record, Context Receipt) exist on any ref.
