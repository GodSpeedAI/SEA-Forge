# Recon: Cognate SDK — artifacts and primitives for artifact-native knowledge work

Date: 2026-12-03. Read-only reconnaissance; no repos modified. All anchors are against the integration worktree `/home/sprime01/projects/_wt/cog-os/cognate-int` unless prefixed `main:` (`/home/sprime01/projects/cognate`).

## 1. Baseline inspected

- main: `/home/sprime01/projects/cognate` @ `86fb45d1c53a07730c5e857b7e347e0d29c1a968`, branch `main`, last commit 2026-11-27 "docs(domain): consolidate approved GodSpeed vocabulary (#95)" [VERIFIED, `git rev-parse`/`log`].
- integration: `/home/sprime01/projects/_wt/cog-os/cognate-int` @ `ae1883c1650ce6430112e923ebec40623fb785f6`, branch `integration/cognitiveos-108`, last commit 2026-12-03 "feat(identity): un-privatize @godspeed/identity at 0.11.0 and align release manifest" [VERIFIED]. Primary baseline for all findings below.
- 44 packages under `packages/` on both baselines; identical package list [VERIFIED, `ls`].
- Consumers searched: Horizon main (`/home/sprime01/projects/Horizon`, deps 0.10.0-era) and horizon-int (`/home/sprime01/projects/_wt/cog-os/horizon-int`, deps 0.11.0); cognate-workbench main and cwb-int (installed 0.8.0 / 0.11.0); `/home/sprime01/projects/godspeed_agent` (no package.json, no cognate references found — it is a docs/spec tree); `/home/sprime01/projects/sea-rs/workbench` and `/home/sprime01/projects/sea-rs/apps` (zero matches for `cognate-artifacts` or `@godspeed/identity`).

## 2. Package inventory

All packages declare version 0.11.0 on BOTH baselines except `identity` (see flag). Versions read from each `package.json` on both worktrees [VERIFIED]. LOC = total lines of `.ts`/`.tsx` under `src/` (integration; main identical except where noted in Q10).

| dir | npm name | ver (main / int) | purpose (from package.json description + code) | src size | main exports |
|---|---|---|---|---|---|
| a2a | @godspeedai/cognate-a2a | 0.11.0 / 0.11.0 | A2A protocol interop adapter | 170 L, 1 file | (index.ts) |
| ag-ui | @godspeedai/cognate-ag-ui | 0.11.0 / 0.11.0 | AG-UI 1.0.0 outbound/inbound adapter over durable events | 623 L, 1 file | matrix, projector |
| agent-discovery | @godspeedai/cognate-agent-discovery | 0.11.0 | agent discovery | 520 L, 4 files | — |
| artifacts | @godspeedai/cognate-artifacts | 0.11.0 / 0.11.0 | "Durable, addressable, content-hashed artifacts with access policy, retention, and tombstones (spec §13.1)" | 211 L, 1 file | ArtifactService, ArtifactRecord, PutArtifact, ReadResult |
| capabilities | @godspeedai/cognate-capabilities | 0.11.0 | model-provider eligibility/ranking/selection (spec §26) — NOT general capability invocation | 421 L, 5 files | EligibilityRule, Ranker, SelectionDecision, modelContract |
| cli | @godspeedai/cognate-cli | 0.11.0 | CLI (`cognate create`/`dev`) | 440 L, 2 files | — |
| client | @godspeedai/cognate-client | 0.11.0 | headless client over RuntimeService: run stores, subscriptions, projections, capability hosting | 792 L, 1 file | CognateClient factory |
| cognate | @godspeedai/cognate | 0.11.0 | umbrella/runtime entry | 22 L, 3 files | runtime, client |
| cognitive-api | @godspeedai/cognate-cognitive-api | 0.11.0 | dependency-free cognitive contract (CognitiveIndex, Embedder, Recall) | 312 L, 5 files | types, createRecall, cognitiveIndexer |
| cognitive-memory | @godspeedai/cognate-cognitive-memory | 0.11.0 | in-process exact-cosine index + deterministic hashing embedder (fallback) | 138 L, 1 file | — |
| cognitive-ruvector | @godspeedai/cognate-cognitive-ruvector | 0.11.0 | RuVector-backed CognitiveIndex, vector_search only | 140 L, 1 file | — |
| cognitive-rvf | @godspeedai/cognate-cognitive-rvf | 0.11.0 | RVF file-backed index with snapshot/branch + integrity manifests (spec §18) | 427 L, 1 file | RvfIndex, RvfManifest |
| continuations | @godspeedai/cognate-continuations | 0.11.0 | durable continuations + external commitments | 1051 L, 4 files | — |
| domainforge | @godspeedai/cognate-domainforge | 0.11.0 | read-only SemanticObject adapter over DomainForge Graph (SEA model → semantic plane) | 453 L, 2 files | mappingTable, loaders |
| events | @godspeedai/cognate-events | 0.11.0 | durable state-plane contract: DurableStore, StoredEvent, dispatcher, conformance | 1006 L, 8 files | DurableStore, OutboxDispatcher |
| execution | @godspeedai/cognate-execution | 0.11.0 | remote execution model incl. program runs | 1339 L, 11 files | — |
| execution-ssh | @godspeedai/cognate-execution-ssh | 0.11.0 | SSH execution provider w/ host-key TOFU | 563 L, 3 files | — |
| execution-wsl | @godspeedai/cognate-execution-wsl | 0.11.0 | WSL execution provider | 284 L, 1 file | — |
| hook-interoperability | @godspeedai/cognate-hook-interoperability | 0.11.0 | hooks interop | 254 L, 1 file | — |
| identity | **@godspeed/identity** | **0.1.0 (private) / 0.11.0 (public)** | operator identity, sessions (idt1.), WebAuthn devices, posture, over DurableStore | 976 L, 7 files | createIdentityService, IdentityService |
| kernel-api | @godspeedai/cognate-kernel-api | 0.11.0 | kernel contract: Principal, CapabilityContract, Requirement, Policy, Component, Kernel | 1053 L, 8 files | types, policy |
| kernel-cordis | @godspeedai/cognate-kernel-cordis | 0.11.0 | Cordis kernel implementation (fibers, leases, registry, scopes) | 745 L, 6 files | — |
| mcp | @godspeedai/cognate-mcp | 0.11.0 | exposes RuntimeService capabilities as MCP tools per authenticated caller | 97 L, 1 file | McpAdapter |
| profile | @godspeedai/cognate-profile | 0.11.0 | profile harness plumbing | 68 L, 1 file | — |
| projections | @godspeedai/cognate-projections | 0.11.0 | checkpointed, idempotent, rebuildable projections over the event log | 232 L, 3 files | Projection, runner |
| proto | @godspeedai/cognate-proto | 0.11.0 | Connect protobuf gen (cognate/v1, incl. artifact_pb) | 1958 L, 11 files | RuntimeServiceDesc |
| protocol-connect | @godspeedai/cognate-protocol-connect | 0.11.0 | Connect transport: server router + client RuntimeService | 746 L, 1 file | — |
| protocol-connect-bun | —connect-bun | 0.11.0 | Bun node-http bindings for Connect | 117 L, 1 file | — |
| provider-anthropic-compatible | — | 0.11.0 | Anthropic-compatible model provider | 116 L, 1 file | — |
| provider-auth | — | 0.11.0 | provider auth | 39 L, 1 file | — |
| provider-local | — | 0.11.0 | local deterministic provider | 52 L, 1 file | — |
| provider-openai-compatible | — | 0.11.0 | OpenAI-compatible model provider | 269 L, 1 file | — |
| provider-openai-oauth | — | 0.11.0 | ChatGPT OAuth provider + JWT/session | 929 L, 6 files | — |
| provider-openai-responses | — | 0.11.0 | Responses API provider | 88 L, 1 file | — |
| provider-typesafe | — | 0.11.0 | typed provider helpers | 201 L, 2 files | — |
| provider-wire | — | 0.11.0 | provider wire format | 56 L, 1 file | — |
| react | @godspeedai/cognate-react | 0.11.0 | React 19 hooks over cognate-client | 358 L, 1 file (tsx) | useCognate, useRun, useAgent, useSharedState, useThreadSharedState, useProjection, useCapability, useRemoteCapability, useContinuations, useArtifact, useConnectionStatus, CognateProvider |
| realitytrace | @godspeedai/cognate-realitytrace | 0.11.0 | observation outbox pipeline + interaction events + SEA settlement receipts (spec §20) | 717 L, 6 files | observationIntent, SeaSettlementReceipt, governedTraceFor |
| runtime-api | @godspeedai/cognate-runtime-api | 0.11.0 | transport-independent RuntimeService + agent authoring contract; CaseContext, Assignment, RLM vocabulary, frontend capabilities | 1895 L, 8 files | RuntimeService, RunContext, CaseContext, invokeFrontend, rlm vocabulary |
| runtime-bun | @godspeedai/cognate-runtime-bun | 0.11.0 | composition root: executor, service, Governor, SeaForgeAuthority, folds, cognition wiring, RLM engine | 5746 L, 17 files | createRuntime, SeaForgeAuthority, governanceFromEnv |
| store-memory | —store-memory | 0.11.0 | in-memory DurableStore | 498 L, 1 file | — |
| store-postgres | —store-postgres | 0.11.0 | Postgres DurableStore | 1486 L, 4 files | — |
| store-sqlite | —store-sqlite | 0.11.0 | SQLite DurableStore (default) | 767 L, 2 files | openSqliteStore |
| ui-astryx | @godspeedai/cognate-ui-astryx | 0.11.0 | "Reference Astryx surfaces ... A renderer, not the ontology (§3.8)" | 182 L, 2 files | CognateShell, ChatPanel, ApprovalCard, Approvals, ArtifactViewer, RunInspector, StateInspector |

Version flag: only `identity` differs (main `0.1.0` + `"private": true` → integration `0.11.0`, publishable; diff is package.json-only). Note: consumers' `node_modules/@godspeedai` also contains `cognate-profile-copilot` and `cognate-profile-harness` which are NOT packages of this repo — they come from elsewhere (published separately).

## 3. Findings by question

### Q2. packages/artifacts

Definition (all [VERIFIED] against `packages/artifacts/src/index.ts`, 211 lines, unchanged between baselines):

- Identity: `ArtifactRecord.id` is caller-supplied or `randomUUID()` (index.ts:71). There is no dedicated ID grammar in the package. The agent path imposes one: `${runId}.artifact.${n}` (`runtime-bun/src/executor.ts:384`), idempotent across crashes via a record-existence check (`executor.ts:386`).
- Content model: opaque `bytes: Uint8Array` + `mediaType`; content-addressed as `sha256:<hex>` via `store.putBlob` before the record commits (index.ts:72, package.json description). Multiple `representations` (mediaType+hash) allowed per artifact (index.ts:25, 73-77).
- Metadata: `access` (tenant, scopeId, readers), `retention {class, until}`, `semanticRef`, `runId`, `state available|tombstoned`, `tombstone {reason, actorId, at}`, `createdEventId` (index.ts:13-29).
- Versioning: NO content revisions. `put` CAS-writes the record at `expectedVersion` (index.ts:98-99); no revision history, no append-only content chain. Re-put of same bytes dedups by hash (test line 63-71).
- Events: `artifact.created` and `artifact.tombstoned` on stream `artifact-<id>`, schemaVersion 1, in the SAME atomic `store.commit` as the record (index.ts:98-132, 174-195). Event payloads never contain bytes (AGENTS.md rule; test asserts payload does not contain content, test line 32).
- Storage interface: whatever implements `DurableStore` from `@godspeedai/cognate-events` (records + blobs). Stores: sqlite, postgres, memory all implement putBlob/getBlob/deleteBlob [VERIFIED: events/src/types.ts:238-240; store-sqlite/src/index.ts:572-586; store-postgres/src/index.ts:810-824].
- Serialization/validation: none beyond TypeScript types; no zod/schema validation of PutArtifact; `ReadResult` distinguishes ok/denied/not_found/tombstoned/lost (index.ts:46-53).
- Server/client split: server = `ArtifactService` mounted in runtime (`runtime-bun/src/runtime.ts:224`), exposed via `RuntimeService.getArtifact` (`runtime-api/src/types.ts:278`; impl `runtime-bun/src/service.ts:449-459`, which maps denied/tombstoned to `not_found` for callers). Wire = Connect RPC GetArtifact (`protocol-connect/src/index.ts:459-462` server; `:657-659` client; proto `proto/src/gen/cognate/v1/artifact_pb.ts`). Client wrapper `client.artifact()` (`client/src/index.ts:781-783`). There is NO client-side `put`: artifacts are produced server-side only [VERIFIED — client package has no put path].
- Consumers: in-SDK, ONLY `runtime-bun` (runtime.ts:3,224; core.ts:2,22; executor.ts:376-391 agent `RunContext.artifact`; service.ts:449). External: `rg -l "cognate-artifacts"` across Horizon/horizon-int, cognate-workbench/cwb-int, godspeed_agent, sea-rs/workbench, sea-rs/apps finds ONLY lockfiles and an old publication receipt (`cognate-workbench/docs/sdk-0.5.0-publication-receipt.json`). No external source file imports the package. Installed copies exist transitively: Horizon node_modules 0.8.0, horizon-int 0.11.0, cwb 0.8.0, cwb-int 0.11.0 [VERIFIED via package.json reads]. Horizon's own package.json does NOT declare it.
- UI consumption path exists in the SDK: `run.artifact` event → client appends artifactId to run state (`client/src/index.ts:223-225`) → `useArtifact` hook (react/src/index.tsx:320-351) → `ArtifactViewer` component (ui-astryx/src/index.tsx:92-157). But no external app uses useArtifact/ArtifactViewer [VERIFIED: rg in workbench src finds zero uses].
- Tests: one file, `test/artifacts.test.ts`, 73 lines, 4 tests, run against both sqlite and memory store cases. They prove: hash format + event stream content + payload excludes bytes; tenant/readers authorization + representation selection + list filtering; tombstone vs lost distinction + blob GC of unreferenced hashes; content-addressed dedup surviving one artifact's deletion. These are in-process service tests — they do NOT cover the Connect transport or the executor's agent path (executor artifact path has its own tests under runtime-bun/test) [VERIFIED by reading the test file].

Chain verdict: producer → store → events → transport → client → UI is wired and tested INSIDE the SDK [VERIFIED]. The chain breaks at the last hop for real products: no external consumer imports artifacts, the client cannot create artifacts, and the workbench does not render them.

### Q3. Declarative representation vocabulary

- In the Cognate SDK there is NO declarative surface/panel/view/widget/component/snapshot schema. Searches: `rg -in "panel|widget"` over `packages/**/*.ts(x)` (non-test) hits only ui-astryx component names and the CLI; `rg -in "\bsurface"` hits unrelated capability/provider files; `rg "kind:\"(list|table|...)\""` finds nothing UI-related [VERIFIED searches run]. There is no zod/JSON-schema vocabulary of view kinds anywhere in packages/.
- What exists instead:
  - `ui-astryx`: 7 hand-written React components (CognateShell, ChatPanel, ApprovalCard, Approvals, ArtifactViewer, RunInspector, StateInspector) — `ui-astryx/src/index.tsx:12,34,62,79,92,160,173`. Package description: "A renderer, not the ontology (§3.8)". Panel kinds by construction: chat, approval card, artifact viewer (text | json key/value table | download link), run inspector, state inspector (JSON dump). No chart/graph/diff/form/table-of-data kinds beyond the JSON kv table.
  - `react`: typed hooks (list above), a typed capability-renderer registry (`react/src/index.tsx:36-131`) — typed programmatic API, not a data-driven schema.
  - `ag-ui`: an EVENT vocabulary, not a view vocabulary — outbound matrix of all 31 AG-UI 1.0.0 EventTypes (`ag-ui/src/index.ts:36-71`); STATE_SNAPSHOT/STATE_DELTA from `state.changed{snapshot|patch}` (RFC 6902); artifacts projected as `CUSTOM {name:"cognate.artifact", value:{artifactId}}` because AG-UI has no artifact event (`ag-ui/src/index.ts:206-213`); human/frontend continuations as `CUSTOM cognate.continuation` (`:249-280` region). Validation is by `@ag-ui/core` schemas + `EventEncoder` (imports at top of file).
  - Shared run state: `state.changed` snapshots/patches are the only "declarative state" the SDK transports; shape is caller-defined Json, unvalidated (`runtime-api/src/state.ts`, 154 L).
  - CaseContext is the one rigorously validated declarative object at the service boundary — regex shape checks mirroring `godspeed.interaction_event.v1` (`runtime-api/src/case-context.ts:6-40`).
- The declarative panel/view grammar the investigation asks about EXISTS IN HORIZON, not the SDK: `horizon.surface/3`, a closed zod discriminated union with 15 block kinds — metric, callout, table, tree, timeline, graph, chart, compare, media, document, entity, preflight, progress, ask, form (`Horizon/src/ui/surface2/grammar.ts:352-369`, block schemas 410-645, union 646). Every block carries mandatory `provenance`; layout authority placements owner_pinned/owner_laid_out vs agent_composed/agent_proposed (`grammar.ts:49-61`). Persisted via the same DurableStore record API (`Horizon/src/capabilities/handoff.ts:32`, UI_STATE_COLLECTION). [VERIFIED for grammar + persistence of handoff drafts; full render pipeline exists in surface2/{reducer,render,project}.ts but was not traced block-by-block.]

### Q4. Capability mechanism

- A capability is a `CapabilityContract {id, version, attributes?, semanticRef?}` published by a component; consumers declare `Requirement {capability, version?, attributes?}` (`kernel-api/src/types.ts:31-47`). Components `provides`/`requires` contracts; activation yields fibers with `CapabilityLease`s (`types.ts:167-176, 115-121`). Registration = kernel.mount + `fiber.provide` (`types.ts:156`); discovery = `kernel.resolve(requirement)` (`types.ts:227`) returning a lease that "grants no permission" (types.ts:114).
- Authorization: server-side `Policy.authorize(AuthorizationRequest)` consulted at every invocation, default deny (`kernel-api/src/types.ts:69-88`). Implementation: Cordis kernel (`kernel-cordis`, 745 L).
- packages/capabilities is NOT this mechanism: it is model-provider SELECTION — pure deterministic `EligibilityRule`s + adaptive `Ranker`s that can only narrow, producing a `SelectionDecision`; the one published contract is `model.generate` (`capabilities/src/model.ts:89-92`, `types.ts:30-42`).
- Agent invocation chain: `RunContext.invoke(capability, input, {authorityClaims})` (`runtime-api/src/types.ts:74-78`) → runtime-bun `invoker.ts` wraps every kernel invocation with the `Governor` (`invoker.ts:45-60`) → `Governor.govern` (`governed-operation.ts:204-221`): local `ActionPolicy` first; in `sea-forge` mode, `SeaForgeAuthority.decide` sends a CEP `authority_request` over the SEA-Forge Unix socket NDJSON protocol (`sea-forge-authority.ts:1-10, options.socketPath` "Path of the SEA-Forge cell's server.sock"). Dispositions include allow/deny/escalate/unknown; an unavailable or unrecognized authority answer REFUSES ("An authority that cannot answer is not an authority that said yes", governed-operation.ts:216-219). Escalations resolve via human approvals with states pending/approved/rejected/expired/used (`sea-forge-authority.ts:32-43`); governed deadlines enforced via `timeout_secs` constraint enforcers (`invoker.ts:92-111`, `governed-operation.ts:103-106`). Claims are per-call, never inherited (`governed-operation.ts:176-177`).
- Relation to SEA-Forge P2/P3/proposeAction: NO symbol named `proposeAction`, `P2`, or `P3` exists anywhere in the SDK (`rg -in "proposeAction|\bP2\b|\bP3\b"` — only unrelated matches) [VERIFIED search]. The SDK-side analog is the `authority_request`/approval loop above; "Decide" appears only as `GovernanceAuthority.decide` (`governed-operation.ts:115`).
- Browser-side capabilities: `invokeFrontend` = durable continuation of condition kind `frontend_capability` (`runtime-api/src/frontend.ts:5-19`); remote offers (`RemoteCapabilityOffer`, lease-bound, never granting authority — `runtime-api/src/types.ts:189-203, 316-321`).

### Q5. Identity and context

- `Principal {id, kind: user|agent|service|system}` — `kernel-api/src/types.ts:22-25` [VERIFIED]. Present on main too.
- `@godspeed/identity`: durable operator/session/device identity over any DurableStore. `idt1.` is the SESSION token prefix (`identity/src/service.ts:23`), not an actor-id prefix. Collections identity-operators/sessions/devices/credentials (`service.ts:18-22`); WebAuthn passkey pairing; default session TTL 12h (`service.ts:24`). Diff main→integration: package.json only (un-private, 0.11.0) [VERIFIED via git diff].
- `device:<id>`: NOT in the SDK. `DEVICE_ACTOR_PREFIX = "device:"` is Horizon code (`Horizon/src/remote/server.ts:37-38`), with the comment that a device actor "is not a person"; device→operator is attribution only (`server.ts:42-43`). [VERIFIED]
- `CaseContext` — `runtime-api/src/types.ts:14-32` (identical on main): `worldRef world:<name>@sha256:<64hex>`, `semanticRef namespace::name`, `caseId`, `planItemId`, `role`, `kind evaluated|exploratory`, `episodeRef episode:<case>:<item>:<n>@sha256:<64hex>` (required when evaluated), `assignmentId assign:<caseId>:<stepId>:<n>:<k>`, `expectationRefs` (question:/threshold: ids), `executorProvenance program|live|injected_fault`. Recorded once on run.started and frozen (`types.ts:9-13`); validated by `caseContextIssues` regexes (`case-context.ts:6-40`); carried into `godspeed.interaction_event` observations.
- `Assignment` — defined in `runtime-api/src/assignment.ts` (394 L); bound at `startRun(..., {assignment, linkExpiresAt})` which requires caseContext agreement and fills episodeRef/assignmentId (`types.ts:258-264`); lifecycle folded into `AssignmentView` with spend/budget breach + interrupt/resume services (`types.ts:327-358`).
- World Reference: `isWorldRef` mirrors DomainForge's grammar `world:<name>@sha256:<64hex>`, name ≤64 bytes (`runtime-bun/src/governed-operation.ts:170-178`); one immutable worldRef per governed runtime (`GovernanceOptions.worldRef`, validated at construction `:183-189`).
- Propagation: `Caller {actor, tenant}` is established by the transport authenticator, never the request body (`types.ts:182-186`); runtime constructs `artifacts`/invocations with the run's tenant/scope/correlation (`executor.ts:385-389`).

### Q6. Stores

- One store contract, three implementations. `DurableStore` (events/src/types.ts:191-241): atomic `commit` (record CAS writes + stream appends + outbox intents in ONE transaction), streams, records (collection/id/version, field-equality listRecords), content-addressed blobs, projections (checkpoint+rows+consistent snapshot, events/src/snapshot.ts), outbox with leases, optional run-ownership fencing (run-write-ownership contract).
- store-sqlite (767 L): single `records` table + streams + blobs + projection tables; special partial indexes for the `runs` collection (`store-sqlite/src/index.ts:81-92`). store-postgres (1486 L): same model, jsonb values, schema-versioned migrations (`store-postgres/src/index.ts:925`). store-memory (498 L): in-process.
- Collections the SDK itself writes: `runs` (runtime-bun/src/fold.ts:8), `artifacts` (executor.ts:376), `continuations` and `commitments` (continuations/src/continuations.ts:26, commitments.ts:24), `observations` (realitytrace/src/index.ts:16), `identity-operators|sessions|devices|credentials` (identity/src/service.ts:18-22), Horizon-owned UI-state collections.
- So: YES, artifact records AND bytes persist in all three stores (blobs). Panel/surface state: the SDK persists none (no panel entities exist); Horizon persists its surface/handoff drafts as records through the same store [VERIFIED handoff.ts:32].

### Q7. Memory and knowledge

- Contract (`cognitive-api`): `CognitiveEntry` — derived retrieval aid with `sourceType semantic|event|artifact|run|tool_outcome|continuation_outcome|observation|knowledge` and `sourceRef` "the route back to truth" e.g. `event:<id>`, `artifact:<id>`, `semantic:<ns::name>` (`cognitive-api/src/types.ts:7-29`); `CognitiveIndex` with honest capability flags; `createRecall` = embed → similar → tenant/scope filter → authorized `SourceResolver.resolve(sourceRef)` → drop denied/missing (`cognitive-api/src/recall.ts:22-59`). `cognitiveIndexer` is a projection that upserts on events, removes on `erasure.recorded` (`cognitive-api/src/indexer.ts:33-55`).
- Implementations: cognitive-memory (exact cosine + hashing embedder, in-process), cognitive-ruvector (RuVector native, vector_search only), cognitive-rvf (RVF 0.3.4 file sidecar with snapshot/branch + Cognate manifest carrying lineage, checkpoint, integrity hash — `cognitive-rvf/src/index.ts:10-31`). RVF persists to FILES, not the DurableStore.
- Shipped wiring (runtime-bun/src/cognition.ts, 66 L): the default projection indexes ONLY `run.completed` events, one entry per run, `sourceRef = run:<id>` (`cognition.ts:15-35`); the shipped `SourceResolver` resolves ONLY `run:<id>` and returns `missing` for everything else (`cognition.ts:47-55`). [PARTIAL] The contract's `artifact:` source route is declared but NOT wired: no shipped resolver dereferences artifacts, so recall cannot return durable documents today.
- Erasure: recall lineage tracked so erased runs are removed from the index (runtime-bun/src/runtime.ts:429-498 region; test erasure-recovery.test.ts on integration).
- continuations: durable waits + external commitments — the mechanism for human-in-the-loop and cross-process promises, persisted in `continuations`/`commitments` collections.
- projections: runner for checkpointed projections; readProjectionSnapshot consistency guarantee (DEBT-021).

### Q8. Agent-side tools and AG-UI streaming

- Agent authoring surface: `AgentDefinition {id, version, run(input, RunContext)}` (`runtime-api/src/types.ts:110-116`). `RunContext` IS the tool belt: `step`, `emit`, `invoke` (governed capability), `artifact` (durable artifact creation → `run.artifact` event, executor.ts:370-392), `waitFor` (durable continuation), `recall`, `state`, `sharedState`/`updateSharedState`, `remoteOffers`/`invokeRemoteOffer` (`types.ts:60-108`). All are replay-safe: results are recorded events under deterministic step ids.
- MCP: `mcp/src/index.ts` (97 L) exposes DECLARED bindings (`McpToolBinding {capability, name, description, inputSchema}`) as MCP tools, authorized as the connection's Caller. Tool list is configured, not discovered; there is no SDK MCP tool that creates artifacts or panels [VERIFIED — no such binding in the package].
- Model tools: `ModelProvider` contract with `tools`/`toolCalls` and `model.generate` capability (`capabilities/src/model.ts:16-92`); progress streamed as `run.invocation.progress`.
- RLM (recursive LLM/sub-agent execution) is the integration branch's largest feature: public vocabulary `rlm.providers|invoke|inspect|cancel` (`runtime-api/src/rlm.ts`, 464 L), aggregate lifecycle `rlm.admitted → child.started → dispatch.intended → ... outcome.accepted` on stream `rlm-control/<parentRunId>` (`runtime-bun/src/rlm-invocation.ts:14-38`), isolation ladder none→process→container→vm, tool policies bridge-only|contained|unattested (`runtime-api/src/rlm.ts:19-36`).
- AG-UI streaming of UI state: SNAPSHOT family = `STATE_SNAPSHOT` (from `state.changed{snapshot}` or folded resync), `STATE_DELTA` (RFC 6902 patch verbatim), `MESSAGES_SNAPSHOT` (synthesized on resync) (`ag-ui/src/index.ts:44-48, 197-205`). Artifacts ride as `CUSTOM cognate.artifact {artifactId}` (`:206-213`); human continuations as `CUSTOM cognate.continuation` with resolve/cancel forwardedProps (`:249-280` region). Inbound AG-UI actions go through RuntimeService with the transport's authenticated Caller, never trusting the wire body (file header comment, `ag-ui/src/index.ts:1-5`).

### Q9. realitytrace and domainforge

- realitytrace (717 L): the observation pipeline to SEA-Forge's evidence system. `observationIntent(event, extra)` builds an `Observation` (classification `reversible_effect|durable_fact|external_commitment`, optional `trace` execution envelope, optional signed-ish `interactionEvent`, optional `SeaSettlementReceipt`) plus an `OutboxIntent` to include in the SAME commit (`realitytrace/src/index.ts:14-52`); delivered via OutboxDispatcher with accepted/duplicate receipts (`types.ts:57-63` region). Integration branch adds `sea-settlement-receipt.ts` (validated projection of SEA-Forge final receipts: status settled|rejected, ledger cognate-authority — `realitytrace/src/types.ts:5-19`) and `godspeed.interaction_event.v1` assembly (`interaction-event.ts:108-113`). WHO USES IT: NO runtime-bun import (`rg "observationIntent|interactionOutboxFor" runtime-bun/src` → zero). External user: Horizon (`Horizon/src/adapters/settlement.ts:22`, `Horizon/test/J02-live.test.ts:22`). [PARTIAL: shipped as a library the host app wires; the SDK runtime itself does not auto-emit observations.]
- domainforge (453 L): read-only adapter from the `@godspeedai/domainforge` Graph (SEA semantic model) to Cognate `SemanticObject`s — explicit mapping table for every kind (Entity, Resource, Flow, Role, Relation, Instance, Pattern, Policy, Metric, Unit, Mapping, Projection, ...) with supported/unsupported reasons (`domainforge/src/index.ts:26-52`). Provides world identity used by governance (`world:<name>@sha256`). In-SDK consumer: `cli` only. External: Horizon `loadWorld` (`Horizon/src/app.ts:12`). A native binary companion (`domainforge`, `domainforge-linux-x64-gnu`) is installed in consumers' node_modules.

### Q10. main...integration diff

`git -C /home/sprime01/projects/cognate diff --stat main...integration/cognitiveos-108`: 38 files changed, 6464 insertions(+), 323 deletions(-) [VERIFIED].

- runtime-bun: the bulk. src/rlm.ts +948 lines (engine), NEW src/rlm-invocation.ts +652 (invocation aggregate, PR #94 root-cause fix), runtime.ts ±160, service.ts ±153, sea-forge-authority.ts ±18, executor.ts ±3, EGM.md ±17. Tests: NEW rlm-model.test.ts +1785, rlm.test.ts +1829, NEW rlm-recovery.test.ts +377, NEW erasure-recovery.test.ts +133, NEW rlm-invocation-purity.test.ts +95, NEW fixtures/rlm-crash-runtime.ts +84.
- runtime-api: src/rlm.ts ±108, state.ts ±3, tests +60.
- realitytrace: NEW sea-settlement-receipt.ts +24, types.ts +18, index.ts ±5, NEW receipt-observation.test.ts +56.
- stores: store-postgres/src ±12 (+ commit-order.test.ts +34), store-sqlite/src ±5 (+ erasure-file.test.ts +18).
- identity: package.json only (un-private 0.11.0).
- Repo meta: release-please config, scripts, .github, .agents status/debt docs.
- packages/artifacts: NOT in the diff — byte-identical between main and integration [VERIFIED by absence in diff list].

## 4. Evidence index (claim → anchor → tag)

| # | Claim | Anchor | Tag |
|---|---|---|---|
| E1 | ArtifactRecord/PutArtifact/ReadResult/ArtifactService defined in one 211-line module | cognate-int@ae1883c1:packages/artifacts/src/index.ts:13-211 | VERIFIED |
| E2 | Artifact ids: caller-supplied or randomUUID; agent path `${runId}.artifact.${n}` | packages/artifacts/src/index.ts:71; packages/runtime-bun/src/executor.ts:384 | VERIFIED |
| E3 | Bytes content-addressed sha256, putBlob before record+event in one commit | packages/artifacts/src/index.ts:72-132 | VERIFIED |
| E4 | Events artifact.created / artifact.tombstoned on stream artifact-<id> | packages/artifacts/src/index.ts:102-131,172-195 | VERIFIED |
| E5 | No artifact content revisions (CAS record overwrite only) | packages/artifacts/src/index.ts:98-99 | VERIFIED |
| E6 | In-SDK consumers: runtime-bun only | packages/runtime-bun/src/runtime.ts:3,224; core.ts:2,22; service.ts:449-459 | VERIFIED |
| E7 | No external repo imports cognate-artifacts | rg over Horizon, horizon-int, cognate-workbench, cwb-int, godspeed_agent, sea-rs/workbench, sea-rs/apps (only bun.lock + receipt hits) | VERIFIED (absence) |
| E8 | Installed versions: artifacts 0.8.0 (Horizon, cwb) / 0.11.0 (horizon-int, cwb-int) | node_modules/@godspeedai/cognate-artifacts/package.json reads | VERIFIED |
| E9 | getArtifact over Connect RPC | packages/protocol-connect/src/index.ts:459-462,657-659; proto/src/gen/cognate/v1/artifact_pb.ts | VERIFIED |
| E10 | Client is read-only for artifacts; run.artifact appends ids | packages/client/src/index.ts:223-225,781-783 | VERIFIED |
| E11 | useArtifact + ArtifactViewer render text/json/download; unused by external apps | packages/react/src/index.tsx:320-351; packages/ui-astryx/src/index.tsx:92-157; rg in workbench | VERIFIED |
| E12 | Artifacts tests: 4 tests × 2 store backends, service-level | packages/artifacts/test/artifacts.test.ts:12-73 | VERIFIED |
| E13 | No declarative panel/view schema in SDK | rg "panel|widget|surface" packages non-test; no zod view schemas | VERIFIED (absence) |
| E14 | ui-astryx = 7 hand-written components, "renderer not ontology" | packages/ui-astryx/src/index.tsx:1,12-176 | VERIFIED |
| E15 | AG-UI matrix: 31 event types; artifacts → CUSTOM cognate.artifact | packages/ag-ui/src/index.ts:36-71,206-213 | VERIFIED |
| E16 | horizon.surface/3 closed zod grammar, 15 block kinds, provenance+layout authority | Horizon@main:src/ui/surface2/grammar.ts:352-369,410-646,49-61 | VERIFIED |
| E17 | Horizon persists UI drafts via store.commit records | Horizon@main:src/capabilities/handoff.ts:32 | VERIFIED |
| E18 | CapabilityContract/Requirement/Policy default-deny/Component/Kernel | packages/kernel-api/src/types.ts:31-47,86-88,167-176,224-231 | VERIFIED |
| E19 | capabilities pkg = model-provider selection; model.generate contract | packages/capabilities/src/types.ts:30-42; model.ts:89-92 | VERIFIED |
| E20 | Governor: local policy → SeaForgeAuthority.decide over server.sock NDJSON authority_request; unknown refuses | packages/runtime-bun/src/governed-operation.ts:204-221; sea-forge-authority.ts:1-10 | VERIFIED |
| E21 | Approval states pending/approved/rejected/expired/used | packages/runtime-bun/src/sea-forge-authority.ts:32-43 | VERIFIED |
| E22 | No proposeAction/P2/P3 symbols in SDK | rg over packages | VERIFIED (absence) |
| E23 | invokeFrontend = durable frontend_capability continuation | packages/runtime-api/src/frontend.ts:5-19 | VERIFIED |
| E24 | Principal grammar; no device: prefix in SDK | packages/kernel-api/src/types.ts:22-25 | VERIFIED |
| E25 | device: actor prefix is Horizon's | Horizon@main:src/remote/server.ts:37-43 | VERIFIED |
| E26 | idt1. = session-token prefix; identity collections; identity diff = package.json only | packages/identity/src/service.ts:18-24; git diff main...int -- packages/identity | VERIFIED |
| E27 | CaseContext shape + validation regexes; frozen at run.started | packages/runtime-api/src/types.ts:14-32; case-context.ts:6-40 | VERIFIED (also on main: types.ts:14) |
| E28 | Assignment binding at startRun + AssignmentService | packages/runtime-api/src/types.ts:258-264,327-358; assignment.ts | VERIFIED |
| E29 | worldRef grammar `world:<name>@sha256:<64hex>`, immutable per runtime | packages/runtime-bun/src/governed-operation.ts:170-189 | VERIFIED |
| E30 | One DurableStore contract, three stores, blobs in all | packages/events/src/types.ts:191-241; store-sqlite/src/index.ts:572-586; store-postgres/src/index.ts:810-824; store-memory (498 L) | VERIFIED |
| E31 | SDK-persisted collections: runs, artifacts, continuations, commitments, observations, identity-* | fold.ts:8; executor.ts:376; continuations.ts:26; commitments.ts:24; realitytrace/index.ts:16; identity/service.ts:18-22 | VERIFIED |
| E32 | CognitiveEntry declares artifact sourceType/sourceRef `artifact:<id>` | packages/cognitive-api/src/types.ts:7-29 | VERIFIED (contract) |
| E33 | Shipped recall indexes and resolves ONLY `run:<id>` | packages/runtime-bun/src/cognition.ts:15-35,47-55 | VERIFIED |
| E34 | RunContext.artifact produces artifacts + run.artifact events, idempotent | packages/runtime-bun/src/executor.ts:370-392 | VERIFIED |
| E35 | MCP = declared capability bindings per caller; no artifact tool | packages/mcp/src/index.ts:9-35 | VERIFIED |
| E36 | RLM vocabulary + aggregate; biggest integration change | packages/runtime-api/src/rlm.ts:1-60; runtime-bun/src/rlm-invocation.ts:14-38; diff stat | VERIFIED |
| E37 | realitytrace observationIntent same-commit outbox; NOT imported by runtime-bun; used by Horizon | packages/realitytrace/src/index.ts:14-52; rg runtime-bun = 0; Horizon/src/adapters/settlement.ts:22 | VERIFIED |
| E38 | domainforge = read-only SEA Graph → SemanticObject adapter; cli in-SDK; Horizon loadWorld | packages/domainforge/src/index.ts:26-52; Horizon/src/app.ts:12 | VERIFIED |
| E39 | Diff summary 38 files +6464/−323; artifacts unchanged | git diff --stat main...integration/cognitiveos-108 | VERIFIED |
| E40 | Spec lives at .agents/specs/software-design-spec-cognate.-frameworkmd; §13 "Authoritative Persistence", §13.1 currently titled "SQLite responsibility" | cognate-int:.agents/specs/software-design-spec-cognate.-frameworkmd:874-876 | VERIFIED |
| E41 | godspeed_agent: no package.json, no cognate imports | ls + rg | VERIFIED (absence) |

## 5. Absent / unverified

Searched and ABSENT from the Cognate SDK (each below ran as `rg` over `packages/` excluding node_modules, both baselines where relevant):

- Any declarative surface/panel/view/widget schema (zod or JSON): absent (E13).
- `device:<id>` principal grammar in SDK: absent (E25 — it is Horizon's).
- `proposeAction`, `P2`, `P3`, `Decide`-stage vocabulary: absent (E22).
- Artifact content revisions / version history: absent (E5).
- Client-side artifact creation: absent (E10).
- SDK runtime import of realitytrace: absent (E37).
- Recall resolution of `artifact:` refs: declared in contract, unresolved in shipped runtime (E33) — [PARTIAL].
- External production use of artifacts/react/UI-astryx hooks: absent (E7, E11).
- `just`-style gates, tests execution: not run (read-only mandate); all claims are from reading code, not running it. Whether the integration branch's 6.4k added lines pass CI is UNVERIFIED (settled by running `bun test` in the repo, which I did not do).

## 6. Observations

1. Two different "artifact" stories at different maturity: the SDK has a complete, tested, transport-wired artifact service (producer→store→RPC→client→viewer), yet zero external consumers use it, and the client cannot create artifacts — only agents can, via `RunContext.artifact` with run-scoped ids. Anything designed on top must decide whether caller-created artifacts are a gap or a boundary.
2. Duplication of declarative-UI ambition: the SDK says "renderer, not ontology" (ui-astryx) while Horizon built the actual closed surface grammar (`horizon.surface/3`, 15 kinds, provenance rules) outside the SDK. Two vocabularies exist; neither is in the package the name suggests.
3. Spec section drift: package docstrings cite "spec §13.1" for artifacts, but in the current spec §13.1 is "SQLite responsibility" (E40). Section numbers in docstrings are stale or the spec was renumbered.
4. Identity naming inconsistency: only `identity` uses `@godspeed/` scope (everything else `@godspeedai/`), and its main version (0.1.0, private) lags the unified 0.11.0; the integration branch exists largely to publish it.
5. Horizon pins SDK versions by overrides and vendors identity as a tarball (`file:./.cognate/vendor/godspeed-identity-0.1.0.tgz` — Horizon/package.json dependencies), even on horizon-int where all other deps moved to 0.11.0. The vendored identity is still 0.1.0.
6. consumer node_modules contain two SDK-adjacent packages (`cognate-profile-copilot`, `cognate-profile-harness`) that are not in this repo's packages/ — sourced elsewhere; treat any inventory built from node_modules as incomplete for the SDK itself.
7. runtime-bun is by far the largest package (5746 L) and the integration branch concentrates +4.9k of its lines in RLM + tests; runtime-api's `rlm.ts` mirrors Gauntlet's agent_runner vocabulary by explicit mirrored-literal contract (runtime-api/src/rlm.ts:11-17 comment), a deliberate cross-repo coupling to watch.
8. Dead/latent path: `cognitive-api` advertises artifact/knowledge/observation source routes; runtime-bun ships only the `run:` route (E33). RVF snapshots write sidecar files outside the DurableStore — a second persistence plane.
