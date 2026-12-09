# R1 recon: Cognate runtime (governed execution lifecycle)

Scope: `~/projects/cognate`, read from `origin/main` (and named branches). Nothing checked out, reset, or modified. Fetch was run (`git fetch --all --prune`). Citations are `path:line` on `origin/main` unless a branch is named. Claims marked **Inference:** are interpretation.

## 1. Repo state

**origin/main head:** `8b00d6d3`, 2026-12-06, `chore(main): release main (#103)`. Recent relevant main commits:
- `db85ed66` (2026-12-06) `feat(runtime-bun): verify the SEA-Forge authority decision proof (SEA-Forge#190) (#102)`
- `14070df5` (2026-12-06) `docs(runtime-bun): name the gateway trust file ... (#104)`
- `42568d76` (2026-12-04) `feat(convergence): 0.11.0 identity and sdk exports (T1a, T1b) (#98)`

**Local checkout `main` is stale:** `86fb45d1`. Do not read it.

**Remote branches (15 total) and their relation to origin/main:**

| Branch | Ahead / behind main | What it adds beyond main |
|---|---|---|
| `origin/feat/190-verify-authority-decision` | 3 / 3 | Its 3 commits (`f10048c3`, `7480fd33`, `fe56e000`) are the pre-squash form of #102. `authority-decision-proof.ts` is byte-identical to main. Only real delta is a 4-line doc comment in `sea-forge-authority.ts` (trust file name wording). Effectively superseded. |
| `origin/docs/190-trust-file-name` | 1 / 2 | Doc-only (3 lines). Already on main as `14070df5`. Likely superseded. |
| `origin/feat/117-verified-receipts` | 5 / 5 | Verified settlement receipt relay. Its base predates #102, so diff vs main shows the 190 fixtures as deleted. The receipt-relay work is present on main (`packages/runtime-bun/test/receipt-relay.test.ts` exists; `buildSettleReceiptRelayRequest` exported from `runtime-bun/src/index.ts`). **Inference:** superseded by main; not verified line-by-line. |
| `origin/fix/identity-package-scope` | 2 / 6 | Identity package scope and licence (identity area, not runtime). Not relevant here. |
| `origin/feat/wp23-verified-assignment-start` | 8 / 14 | **Unmerged, relevant.** WP-23 verified assigned starts: adds `runtime-api/src/assignment-admission.ts`, `protocol-connect-bun/src/sea-admission.ts`, `runtime-api/src/types.ts` changes, `events/src/types.ts` `commitBefore?` extension, store changes in memory/sqlite/postgres, and proto changes. Not on main (`assignment-admission.ts` absent on main). |
| `origin/fix/assignment-controls-off-run-stream` | 15 / 11 | **Unmerged, relevant.** Assignment controls (interrupt/resume/spend) on the run stream. 13 files, +1806. |
| Local only (no `origin/` counterpart): `feat/0.11.0-converged` (3/8), `integration/cognitiveos-108` (69/9), `feat/t1a-cognate-review-closure` (59/9), `feat/t1b-identity-and-sdk-pack` (60/9), `fix/rlm-dispatch-intent` (33/9), `feat/sea-settlement-observation-rebase` (3/9), `ticket/112-rlm-contract` (2/14) | | Not pushed. Not read in depth. `integration/cognitiveos-108` and `t1a`/`t1b` are large (58-38 files) and may carry the convergence work; that is unverified. |

**Worktrees under `~/projects/_wt/`** (relevant ones): `cog-117`, `cog-190`, `cog-96` (`feat/sea-ledger-entry`), `cog-97` (`feat/sea-settlement-observation-rebase`), `cog-os/t1a-cognate`, `cog-os/t1b-cognate`, `cog-os/cognate-int` (`feat/0.11.0-converged`), `cog-os/112-rlm-contract`, `cognate-wp23-delegate`, `cognate-asg-stream`, `cognate-rlm113`, `cognate-trust-doc`. Several `sea-rs/.tmp/cognate-93/94-review` trees also exist (review scratch, not read).

**Unmerged branches with no cited content:** `feat/sea-ledger-entry` (1/9) and `fix/rlm-dispatch-intent` (33/9) were not read beyond stat.

## 2. Capability inventory

| Capability | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Action authorization (`ActionPolicy`) | implemented | `runtime-bun/src/index.ts:17-19` (interface, 15-member action union); `governed-operation.ts:207-228` (`Governor.govern`, action branch calls `local.authorize`); `runtime.ts:73` (Governor built; governance default `off`) | `governed-operation.test.ts`, `governance-escalation.test.ts`, `governed-system-reads.test.ts`, `assignment.test.ts` | Default-deny in doc comment (`index.ts:19`). Only `allow` proceeds (`governed-operation.ts:7-8`). |
| Capability authorization (kernel `Policy`) | implemented | `governed-operation.ts:228` (`kernelPolicy.authorize`); `invoker.ts:60` (`governCapability`) | `invoker.test.ts`, `authority-claims.test.ts` | Separate from `ActionPolicy`. |
| Governance modes `off` / `sea-forge` | implemented | `governed-operation.ts:13` (`GovernanceMode`), `:175` (`validateGovernance`), `governance-env.ts` (`governanceFromEnv`) | `governance-env.test.ts` | `sea-forge` without authority fails at construction (`runtime-bun/src/EGM.md:19`). |
| Dispositions (`allow`/`deny`/`escalate`/`unknown`/`constrained_allow`/`boundary`/`degraded`) | implemented | `governed-operation.ts:16`, `:280` (`KNOWN`), `:236-264` | `governance-escalation.test.ts` | Never boolean. Only `allow` proceeds. Constrained needs enforcers (`:63`, `:241-261`). |
| Principals | implemented | `kernel-api/src/types.ts:22-24` `Principal.kind: "user"\|"agent"\|"service"\|"system"`; `runtime-api/src/types.ts:183` `Caller {actor, tenant}` | `runtime-api/src/conformance.ts:7-9` | Assignment code casts `startedByKind` to `"user"\|"agent"\|"system"` (`service.ts:216,243`) — `service` omitted. |
| Run-start authorization | implemented | `service.ts:60` `authorize(caller,"run.start",agent)`; helper `service.ts:21-24` | `service.test.ts` | Denial -> `ServiceError("permission_denied")`. |
| Observation recording authorization | implemented | `service.ts:615-618` (`observation.record`); event `observation.recorded` `:655` | `observation.test.ts` | Idempotency scope `tenant:actor:observation.record` (`:622`). |
| Reserved event prefixes (emit) | implemented | `executor.ts:248` (`run.`, `assignment.` refused); `:249` (`observation.` refused); `rlm.ts:122` `RESERVED_STEP`, `:178` (`rlm.outcome`, `rlm.dispatch.`, `run.`, `observation.`) | `runtime-bun/test/*` (indirect) | Prevents provider code from forging run/assignment/observation events. Not a producer-authority table. |
| Recorded step (`ctx.step`) / replay | implemented | `executor.ts` `step` (~222-242): replays `run.step.completed` by `stepId`, restores `counters` drift; `invoke` writes `run.invocation` (`:345`); `emit` (`:244-252`) | `runtime-bun/test/rlm-model.test.ts`, `service.test.ts` | Deterministic replay: agent code re-runs, recorded results return (`api` comment `runtime-api/src/types.ts` RunContext). |
| Waiting / continuations | implemented | `executor.ts:397-433` (`run.resumed`, `run.wait.closed`), `:403,421,544` (`run.waiting`); `runtime-api` ContinuationView (`types.ts` ~line 160-175) | `shutdown-recovery.test.ts`, `service.test.ts` | Continuation status: `OPEN\|RESUMED\|CANCELLED\|EXPIRED\|FAILED\|BLOCKED`. |
| Run event store, streams, tenancy | implemented | `events/src/types.ts:7-24` (`NewEvent`: `tenant`, `correlationId`, `causationId`, `runId`, `scopeId`, `componentId`, `fiberId`, `semanticRef`, `metadata`); `:27-39` (`StoredEvent`: `streamSequence`, `position`, `recordedAt`); `StreamAppend` `:41-50` (`expectedVersion`, `runOwnership`) | `events/src/conformance.ts`; `store-*/test/conformance.test.ts` | No `streamId` on `NewEvent`; stream is on the append. Store backends: memory, sqlite, postgres, pg0. |
| Run-write ownership (fenced lease) | implemented | `events/src/types.ts:46-57`; `docs/contracts/run-write-ownership.md` | `run-ownership.test.ts`, `store-*` | Fencing on enrolled runs. |
| Causation / correlation | partial | `NewEvent.correlationId`/`causationId`; run correlation set at start (`service.ts:~97` `request.correlationId ?? randomUUID()`; RLM child `rlm:<parent>:<invocation>`) | `events/src/conformance.ts:96-98` | Carried on every event. Causation is set by the caller/provider; no evidence of automatic causation chaining across runs found. |
| Run lifecycle states | implemented | `runtime-api/src/types.ts:134` `RunStatus = running\|waiting\|completed\|failed\|cancelled`; `fold.ts:42` (TERMINAL), `:49` `foldRun`, `:53-80` (status derivation) | `service.test.ts` | **No `queued` state.** Initial state is `running` (`fold.ts:53`). Terminal events: `run.completed`, `run.failed`, `run.cancelled`. |
| Run terminal outcome | implemented | `executor.ts:584-606` (`run.completed` with `output`, `run.failed` with `error`); `RunView.output`, `.error` (`types.ts` RunView ~140-150) | `service.test.ts`, `assignment-lifecycle.test.ts` | Outcome = execution outcome only. |
| Assignment (Case Assignment binding) | implemented on main (partial coverage) | `runtime-api/src/assignment.ts:9-18` (codes, currencies, lifecycle events `issued\|started\|interrupted\|resumed\|completed\|failed\|cancelled`), `:37` `Assignment`, `:222` `validateAssignment`, `:312-371` (pure `stepAssignment` / `runAssignmentLifecycle`); `runtime-bun/src/assignment.ts` (events `assignment.started/interrupted/resumed/spend/completed/failed/cancelled`, `:250` `settleTerminalRun`); `runtime-api/src/types.ts` `AssignmentView` / `AssignmentService` (~lines 322-362) | `assignment.test.ts`, `assignment-lifecycle.test.ts`, `assignment-streaming.test.ts`, `assignment-multiruntime-postgres.test.ts`, `runtime-bun/test/service-postgres.test.ts` | Spend limits stop runs (`ASSIGNMENT_BUDGET_EXCEEDED`). Schema-driven: enum values come from a shared contract JSON (`assignment.ts:76-84`). |
| Assignment admission for externally assigned starts (WP-23) | branch-only | `origin/feat/wp23-verified-assignment-start`: `runtime-api/src/assignment-admission.ts`, `protocol-connect-bun/src/sea-admission.ts`, `events/src/types.ts` (`commitBefore?`) | branch tests: `protocol-connect/test/verified-assignment.test.ts`, `sea-admission.live.test.ts` | Not on main. Live test serves against a real SEA-Forge process (branch commit log). |
| Assignment controls on run stream | branch-only | `origin/fix/assignment-controls-off-run-stream` (+1806 lines) | branch | Not on main. |
| Expectation / criteria in run context | partial (metadata only) | `runtime-api/src/types.ts` `CaseContext.expectationRefs?` (~line 29); `realitytrace/src/interaction-event.ts:98` emits `expectation_refs` for `evaluated` kind | `realitytrace/test/interaction-event.test.ts` | Refs are opaque strings (`question:`, `threshold:`). No evaluation is performed in Cognate. |
| Case context kind `evaluated` / `exploratory` | implemented (labeling only) | `runtime-api/src/types.ts:23` (`kind`), `runtime-api/src/case-context.ts:12-22` (`evaluated` needs `episodeRef`); recorded once on `run.started` (`service.ts` startedMetadata, `caseContext` key) | `runtime-api` tests; `realitytrace/test/assignment-at17.test.ts` | Classifies a run as evaluated vs exploratory. No experiment, control, or comparison semantics. |
| Result settlement (SEA-Forge authority) | implemented (outside Cognate) | `runtime-bun/src/sea-forge-authority.ts:146` `buildAuthorityRequest`, `:212-227` transition request, `:247` `buildSettleReceiptRelayRequest`, `:280` `interpretDecision`, `:435` `interpretSettlement`, `:192` `producer_refs: ["cognate"]` | `sea-forge-authority.test.ts`, `receipt-relay.test.ts`, `settlement-receipt.test.ts`, `sea-forge-live.test.ts` | Settlement is owned by SEA-Forge. Cognate requests and relays. GLOSSARY.md:65: "Any settlement belongs to the responsible settlement authority." |
| Authority decision proof (verify) | implemented | `runtime-bun/src/authority-decision-proof.ts` (196 lines, from #102); `index.ts:4` exports `verifyAuthorityDecision`, `pinLedgerTrust` | `authority-decision-proof.test.ts`, fixture `authority-decision-proof-v1.json` | Allow without valid proof -> `unknown` (`sea-forge-authority.ts:30-35` comment). |
| Execution world: bubblewrap (Linux namespaces) | implemented, opt-in | `execution/src/bubblewrap.ts:27` `bubblewrapExecutionWorld`; metadata `:120` (`containment:"linux-child-process-namespaces"`, `network:"denied"`); `docs/contracts/linux-bubblewrap-world.md` | `execution/test/bubblewrap.test.ts` | Fail-closed; no CPU/mem/proc quotas (contract says so). |
| Execution world: local / memory / program / ssh / wsl | implemented | `execution/src/local.ts`, `memory.ts`, `program.ts`; `execution-ssh/src/index.ts` (`guard.assertContained` before each op); `execution-wsl/src/index.ts` | `execution/test/*`, `execution-ssh`, `execution-wsl` | Containment = `resolve` + `createRootGuard` (`execution/src/EGM.md:25-27`). |
| Per-execution containment showing / attestation | **not found** | Searched `containment`, `contained`, `showing`, `attest` across `packages/execution*`, `runtime-bun/src`, `runtime-api/src`. Only provider-level `metadata` at `execution/src/registry.ts:44` (list of worlds). | — | No per-run record of which containment applied. `registry.ts:44` lists providers, not per execution. |
| Projections: definition, versioning, rebuild | implemented | `projections/src/types.ts:18-21` (`name`, `version`, `apply`), `:28` (`rebuild_required`); `projections/src/runner.ts:27` `ProjectionRunner`, `:55` `rebuild`, `:121-123` (version mismatch -> `rebuild_required`); checkpoint via store (`getProjection`) | `projections/test/projections.test.ts`, `runtime-bun/test/projection-tenancy.test.ts` | Deterministic `apply`; checkpoint carries version. |
| Projection registration | implemented | `runtime.ts:390` (user projections + cognition), `:556` (names), `:606` (`public` ones exposed via `createService`) | `projection-tenancy.test.ts` | Public projection exposure is an explicit flag (`projections[].public`, `index.ts` RuntimeOptions). |
| Cognition / cognitive index | implemented | `index.ts` `CognitionOptions`; `runtime.ts` cognition runner; `cognitive-*` packages | `cognition.test.ts` | Recall is a recorded step (`run.recall`, `executor.ts:446`). |
| RealityTrace observation emission | implemented | `realitytrace/src/interaction-event.ts:70` (`succeeded`/`denied`/`failed` status from `run.invocation`); `:93` outcome; `realitytrace/src/godspeed.ts:40-60` ("Completion only, never settlement"); `index.ts` `OBSERVATION_OUTBOX_TOPIC="observation.deliver"` | `interaction-event.test.ts`, `godspeed.test.ts`, `observation.test.ts` | Observations are not evidence or settlement (`realitytrace/src/types.ts:55`). |
| Settlement receipt ingestion (from SEA-Forge workbench) | implemented | `realitytrace/src/sea-settlement-receipt.ts:8-9` (`workbench.settlement.recorded`, `settlementScope:"governed"`, status `settled`/`rejected`) | `settlement-receipt.test.ts`, `receipt-observation.test.ts` | Projection of a settled/rejected status only. |
| Measurement / trajectories / metrics / experiments | **not found** (as runtime features) | `capabilities/src/judgment.ts:5-7` (LLM judgment "choice"/"score"/"noul" with criteria) — an LLM-as-judge capability, not run evaluation. `domainforge` `Metric` kind is a semantic-model term. Docs mention "agent experiments" only as RVF branching (`docs/explanation/under-the-hood.md:75-95`). | — | No trajectory store; run events are the only record. |
| Evaluation of a run against criteria | **not found** | Grepped `evaluat\|experiment\|metric\|trajector\|hypothes\|criteri` in `packages/*/src`. Only the judgment capability and realitytrace `evaluated` labels. | — | `RunStatus` has no criteria/verdict field. |
| Producer authority (generalized invariant) | **not found on main or any branch** | Grepped `producer`, `authoritative producer`, `producerAuthority`. Only `producer_refs: ["cognate"]` literal at `sea-forge-authority.ts:192`, and in branch fixtures. | — | See section 6. |
| Two new ActionPolicy actions for producers | **not found** | `ActionPolicy` union at `index.ts:19` is identical on main, `feat/190`, `feat/117`, `feat/wp23`, `fix/assignment-controls-off-run-stream` (15 actions, verified by grep). | — | No branch extends it. |

## 3. Lifecycle mapping

| Stage | What Cognate provides | Anchors | Status |
|---|---|---|---|
| Intention / expected outcome | Run input and `agent`/`agentVersion` metadata; assignment brief (`assignment` binding, brief kept out of metadata). No explicit expected-outcome field. | `service.ts:98` (`startedMetadata`); `runtime-api/src/assignment.ts` `AssignmentBrief` (:30) | partial |
| Governing context (authority, scope, constraints) | `Caller`, `ActionPolicy`, `Governor`, governance mode, `CaseContext` (worldRef, semanticRef, caseId, planItemId, role, kind), assignment budget. | `index.ts:17`; `governed-operation.ts:193`; `runtime-api/src/types.ts:21-30` | implemented |
| Authorized execution | `run.start` authorize; capability invoke via `governCapability`; `thread.state.*`, `remote.offer.*`, `assignment.*` each governed. | `service.ts:60`; `invoker.ts:60`; `executor.ts:466,474,532,548`; `assignment.ts:264` | implemented |
| Observation of actual effects | `run.invocation` events; `run.step.completed`; `run.artifact`; RealityTrace interaction events (`godspeed.interaction_event`) built from committed events. | `executor.ts:345`, `:390`, `:459`; `realitytrace/src/interaction-event.ts:70,93` | implemented |
| Evaluation against explicit criteria | **none** (no verdict, no criteria on run; `expectationRefs` opaque). | `types.ts` CaseContext; `realitytrace/src/interaction-event.ts:98` | described-only at best |
| Evidence-bearing settlement OR inconclusive | Settlement is requested from and returned by SEA-Forge (`interpretSettlement`, receipt relay). Run `unknown` disposition (`governed-operation.ts:16`) and `pending` stop exist for governance and RLM, not as a run-result verdict. `GLOSSARY.md:58` defines pending as neither success nor failure. | `sea-forge-authority.ts:435`; `rlm.ts:59,271` | partial (inconclusive exists for authority, not for run results) |
| Presentation in UI | Projections (`public`) and RealityTrace/Workbench consumers. UI is outside this repo except `packages/ui-astryx`, `packages/react`. | `runtime.ts:606`; `packages/react` | out of scope / not read |
| Continuation from resulting state | Continuations (open/resumed/cancelled/expired), assignment interrupt/resume, run resume by deterministic replay, `resumeAssignment` with link expiry. | `executor.ts:397-433`; `runtime-api/src/types.ts` (AssignmentService) | implemented |

## 4. Interfaces to other products

**Emits / consumes (contract files and event kinds):**
- SEA-Forge authority over a Unix socket: request envelope built by `buildAuthorityRequest` (`sea-forge-authority.ts:146`), transition by `buildTransitionRequest` (`:227`), decision interpreted by `interpretDecision` (`:280`), settlement by `interpretSettlement` (`:435`), receipt relay `authority_settle_receipt` (`:247`). Verb names are in the envelope; `producer_refs: ["cognate"]` at `:192`.
- Assignment contract: enums and shape read from a shared schema (`runtime-api/src/assignment.ts:76-84`, `defs.*`). Test pins `MANIFEST_SHA256` (`runtime-api/test/assignment.test.ts:20`).
- Proto: `proto/cognate/v1/runtime.proto`, `execution.proto` (on wp23 branch; main has `packages/proto`).
- Event kinds emitted by Cognate: `run.*` (`started`, `completed`, `failed`, `cancelled`, `waiting`, `resumed`, `wait.closed`, `step.completed`, `invocation`, `artifact`, `recall`, `governance.escalated`), `assignment.*`, `observation.recorded`, `observation.deliver` (outbox topic), `rlm.*`, `continuation.*`, `state.changed`. Reserved: `run.`, `assignment.`, `observation.`, `rlm.outcome`, `rlm.dispatch.` (`executor.ts:248-249`, `rlm.ts:178`).
- Consumed by RealityTrace: `workbench.settlement.recorded` (`realitytrace/src/sea-settlement-receipt.ts:8-9`).
- RealityTrace interaction kind: `godspeed.interaction_event` v1 (`realitytrace/src/interaction-event.ts:1-4`), unsigned in S1 (`emitter` absent).

## 5. Duplications and disconnections

- **Two authorization surfaces, not one.** `ActionPolicy` (`index.ts:17`) governs actions. Kernel `Policy` governs capabilities (`governed-operation.ts:228`). Both feed one `Governor`, so this is one gate with two local rules. Not a duplication, but a split that a single "semantic authorization boundary" would need to reconcile.
- **Two "event type reserved" checks.** `executor.ts:248-249` and `rlm.ts:178` duplicate the reserved-prefix list with different sets (`rlm.ts` adds `rlm.outcome`, `rlm.dispatch.`). A single table would remove drift.
- **Two settlement receipt paths.** Cognate side: `sea-forge-authority.ts:247` (relay request) and `:435` (interpret). RealityTrace side: `realitytrace/src/sea-settlement-receipt.ts:8`. Both read the same SEA-Forge settlement, from different sides. Not a duplicate, but not one contract either (**Inference**).
- **Assignment enums in a shared schema vs hand-written.** `assignment.ts:76-84` reads contract JSON; `Assignment` types at `:37` are hand-written. Drift risk is covered only by the manifest hash test.
- **Containment: two notions.** `execution` world containment (`resolve` + `assertContained`) vs bubblewrap namespace containment (`bubblewrap.ts:120` metadata). Neither is recorded per execution (see section 2, "not found").
- **Disconnected:** `ActionPolicy` JSDoc says "Authorize run and continuation actions" (`index.ts:19`) but the union covers 15 actions including observation, remote offers and assignment. Stale comment.
- **Disconnected:** `runtime-bun/src/EGM.md:15` says `governance` defaults to `{mode:"off"}` ("until Stage 6 wires SEA-Forge", `index.ts` RuntimeOptions). Governance off means local policy only (`governed-operation.ts:211`). The production wiring is env-driven (`governance-env.ts`).

## 6. Things prior designs claim about this repo

Claims checked against the decision set in the brief. The SLP design lines were read only within the permitted ranges (128-262 and 999-1056). Decisions 13 and 14 were not located in those ranges, so the claims below are checked against code, not against the decision text.

| Prior-design claim (as described in the brief) | Finding |
|---|---|
| SLP decisions 13/14: extend `ActionPolicy` with two actions and an optional request field | **Contradicted on main and all branches checked.** `ActionPolicy` union (`index.ts:19`) has no producer action and no optional request field. Not on `feat/190`, `feat/117`, `feat/wp23`, `fix/assignment-controls-off-run-stream`. |
| SLP: "one generalized producer-authority invariant, read where an event is emitted and where it is folded" | **Not implemented.** Emission guard is only the prefix check at `executor.ts:248-249`. Fold (`fold.ts`) does not check producer. No producer table found. |
| SLP: "one semantic authorization boundary, the gate the Workbench consults for every tool call" | Cognate's `Governor.govern` (`governed-operation.ts:207`) is the nearest analogue, but it is governance on Cognate's side. The Workbench-side gate is not in this repo (out of scope). |
| SLP: "one containment boundary ... showing a provider binds to each execution" | **Not implemented.** No per-execution showing (section 2). `bubblewrap.ts:120` metadata is per provider. |
| SLP: "`worldMatrix` is a declaration and not evidence" | Not checked in this repo (Workbench term). |
| Verifiable recursive improvement / convergent referential interaction: "Cognate emits evaluated/exploratory interaction events with expectation refs" | **Partly confirmed.** `CaseContext.kind` and `expectationRefs` exist (`types.ts:23`, `interaction-event.ts:98`). The events are labeled, but nothing scores them. |
| Artifact-native knowledge work: "desk-door grant" | Not found in this repo (no "desk" grep hit in `packages/runtime-*`). Not checked further. |
| `GLOSSARY.md:22`: Case Anchor = "Evaluated work also identifies its frozen episode" | Confirmed: `episodeRef` required for `evaluated` (`case-context.ts:22`). |
| `GLOSSARY.md:65`: "A Run tracks execution and immediate outcome. Any settlement belongs to the responsible settlement authority." | Confirmed by code: run terminal is `run.completed`/`run.failed` with output/error; settlement is only via SEA-Forge. |

## 7. Open questions

1. **Decisions 13/14 text.** Not located in the permitted ranges (SLP `design_draft.md` lines 128-262 and 999-1056). Confirm where the two proposed ActionPolicy actions are specified, and whether the request field is meant as a `GovernedOperation` field or an `ActionPolicy.authorize` field.
2. **Local-only branches.** `integration/cognitiveos-108`, `feat/t1a-cognate-review-closure`, `feat/t1b-identity-and-sdk-pack`, `fix/rlm-dispatch-intent`, `feat/0.11.0-converged` are not on `origin`. They carry 33-69 commits. Not read. They may hold the convergence work the brief asks about. Push or inspect before concluding.
3. **Is `feat/117-verified-receipts` fully superseded by main?** Stat suggests yes; not verified line by line.
4. **`feat/wp23-verified-assignment-start` and `fix/assignment-controls-off-run-stream`** are the unmerged assignment work. Their status against the SEA-Forge Case Assignment contract needs a branch-level read (not done).
5. **Governance default in production.** `runtime.ts:73` defaults to `off`. Confirm the deployed hosts set `sea-forge` (env, `governance-env.ts`).
6. **Causation chaining.** No automatic causation across runs or steps was found; only the caller sets `causationId`. Confirm whether the lifecycle needs it.
7. **Per-execution containment record.** Confirm whether bubblewrap `metadata` is ever written to a run event. Search found no consumer (`registry.ts:44` only lists providers).

## Anchor summary (most-cited)

- `packages/runtime-bun/src/index.ts:17-19` — ActionPolicy, 15-action union.
- `packages/runtime-bun/src/governed-operation.ts:193-264` — Governor.
- `packages/runtime-bun/src/executor.ts:222-252` — step / emit reserved checks; `:345` invoke; `:584-606` terminals.
- `packages/runtime-bun/src/fold.ts:42-86` — RunStatus fold.
- `packages/runtime-api/src/types.ts:21-30, 134, 148` — CaseContext, RunStatus, RunView.
- `packages/runtime-api/src/case-context.ts:12-22` — evaluated/exploratory rules.
- `packages/events/src/types.ts:7-50` — NewEvent, StoredEvent, StreamAppend.
- `packages/projections/src/types.ts:18-28`, `runner.ts:27-123` — projections.
- `packages/execution/src/bubblewrap.ts:27,120` — containment provider.
- `packages/runtime-bun/src/sea-forge-authority.ts:146-435` — SEA-Forge authority interface.
- `packages/realitytrace/src/interaction-event.ts:70-98` — observation outcomes and expectation refs.
