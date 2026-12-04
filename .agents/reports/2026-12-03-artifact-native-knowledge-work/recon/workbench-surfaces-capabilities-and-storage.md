# Recon: Cognate Workbench — surfaces, capabilities, and storage

Date: 2026-12-03. Read-only reconnaissance for "artifact-native human–agent knowledge work in the GodSpeed environment". No repository was modified. No builds, tests, or `graft` runs.

Evidence tags: [VERIFIED] = implementing code and consumer wiring both read; [PARTIAL] = exists but chain breaks at a stated point; [SPEC] = spec/doc/issue/comment only; [UNVERIFIED] = could not determine.

## 1. Baseline inspected

| Worktree | Commit | Branch | Date | Note |
|---|---|---|---|---|
| /home/sprime01/projects/cognate-workbench | eab0dc2 | main | 2026-11-27 | HEAD `eab0dc2e90633f71c4c6f4a9783b786599d929bb`, last commit "docs(domain): consolidate approved GodSpeed vocabulary (#44)" [VERIFIED] (git rev-parse/log) |
| /home/sprime01/projects/_wt/cog-os/cwb-int | 0b9c572 | integration/cognitiveos-108 | 2026-12-03 | HEAD `0b9c57254f942dd5b082802604e6c8b85e47e671`, "docs(status): record T1a consolidation and H1/M1-M9 verification (rev 78)"; `git rev-list --count main..HEAD` = 120 [VERIFIED] |

The integration worktree is treated as primary below. All file:line anchors are against `/home/sprime01/projects/_wt/cog-os/cwb-int` unless prefixed.

Other worktrees sampled: `t1a-workbench` and `t1b-workbench` are both checked out at `0b9c572` (same commit as integration HEAD — T1a consolidation is the integration tip) [VERIFIED] (git rev-parse). `119-case-context` is at `ticket/119-case-context @ cfea9d3`; `git merge-base --is-ancestor cfea9d3 HEAD` succeeds in the integration worktree, i.e. ticket/119's head commit is an ancestor of integration (see Q7).

Orientation read first: `AGENTS.md` (integration), `CURRENT_STATUS.md` (rev 78), `README.md`, `docs/architecture.md`, `docs/known-gaps.md`. No CLAUDE.md exists in the workbench repo [VERIFIED] (ls).

App identity: Cognate Workbench is a single Bun process (server + worker), browser UI at `127.0.0.1:3180`, built entirely on published `@godspeedai/cognate-*` SDK 0.11.x packages pinned in `package.json` [VERIFIED] (package.json:32-56; docs/architecture.md:88-107 "The app imports the published SDK only").

## 2. Inventory table (src/, integration branch)

Non-blank LOC counted over `.ts/.tsx/.css` files per directory [VERIFIED] (wc/grep pipeline). src total ≈ 59.5k lines (`wc -l` over all ts/tsx = 59,473).

| Dir | Files | nLOC | Purpose (one line) |
|---|---|---|---|
| src/ui | 92 | 25,502 | React 19 browser renderer: chat, CognitiveFrame surfaces, Experts & Teams panels, inspector, terminal/browser docks, mobile shell |
| src/capabilities | 65 | 10,657 | All Cognate `Component`s: 120 `fiber.provide` capability mounts governed by the .sea model |
| src/workbench | 27 | 7,013 | Pure domain logic for the "unified harness" cockpit: tasks, contracts, workflows, authority index/selection, ledger, safe mode |
| src/agents | 16 | 3,098 | Run bodies: `agent.coding`, `agent.config`, `agent.cognitive`, `agent.expert`, `agent.harness`, RLM agent wrapper |
| src/experts | 13 | 2,569 | Experts & Teams service: registry threads, assignments, conversations, memory, billing, effect commitments, bridge |
| src/remote | 9 | 1,954 | Mobile remote control: pairing, passkeys, listener on 127.0.0.1:3181, vendored QR generator |
| src/cognitive | 14 | 1,145 | Pure cognitive-navigation domain: cases, worlds, criteria, surfaces grammar, focus/attention, sentinel, preflight |
| src/projections | 20 | 1,097 | Read models folded from the event log (sessions, plans, workbench, experts, traces, bindings, ...) |
| src/mcp | 3 | 869 | MCP host/client: tool bridging and typed records |
| src/terminal | 6 | 747 | PTY terminal service over execution worlds (local/SSH/WSL), wsController |
| src/settlement | 8 | 563 | Governed settlement: proof launcher, orchestrator, provenance, receipt admission/relay to SEA-Forge |
| src/schedules | 4 | 526 | Native Expert/Team schedules: registry thread `schedules:registry`, evaluator loop, dispatch |
| src/browser | 7 | 957 | Shared browser service (operator-driven panel; agent tools deferred to "agent phase") |
| src/preview | 3 | 305 | Governed dev-server preview registration/probing/ownership |
| src/auth | 2 | 251 | Durable identity + revocable session ledger thread `auth:identity:v1` |
| src/components | 4 | 364 | Generic React building blocks |
| src/domain | 3 | 107 | Two pure gates: `approvalGate.ts` (run_code sandbox escalation) and `planGate.ts` |
| src/assignments | 2 | 74 | WP-23 case-assignment binding + Horizon handoff source adapter |
| Top-level files | ~30 | ~3,400 | `server.ts` (1,497) composition root; `store.ts` (80) Postgres schema mapping; `pg0Launch.ts` (155); `observations.ts` (175); `secrets.ts`; `cli.ts` (365); misc |

Largest files: `src/ui/App.tsx` 6,318 lines; `src/server.ts` 1,536; `src/remote/vendor/qrcodegen.ts` 991 (vendored); `src/workbench/workflow.ts` 936; `src/agents/agentCoding.ts` 936 [VERIFIED].

.sea model: 66 `Entity`, 57 `Resource`, 57 `Flow` declarations, ~2,104 lines (`.sea/interaction/interaction-model.sea`) [VERIFIED].

Tests: 235 `test/*.test.ts(x)` files; 23 `E2E-*`, 134 `J-*` journeys, ~25 `ui-*` React tests; rest are unit/contract tests [VERIFIED].

## 3. Findings by question

### Q1. Semantic surfaces

Two distinct things are called "semantic" here; the word "surface" has one precise implementation.

**A. The Interaction Domain Model (IDM).** `.sea/interaction/interaction-model.sea` (namespace `deepseek-harness.interaction`, 66 entities) is the authoritative semantic model, parsed at boot by DomainForge via `domain/index.ts:22-33` (`loadDomain` → `loadSemanticProjection`, fail-fast on parse error; logs object count + digest) [VERIFIED]. Capabilities bind to semantic ids via explicit tranches in `domain/index.ts` (`tranche5Bindings` :81-90, `tranche7Bindings` :117-125, `bindCognitiveCapabilities` :57-68 with a hard count assertion `contracts.length !== 21` at :70) and `bindWorkbench`/`bindHarnessCapabilities`/`bindCaseAssignment` imported at `src/server.ts:24`. The .sea file is re-exported in place — `domain/index.ts:1-6` states there is no canonical `.sea` → `domain/*.sea` wiring step in the CLI; the app reads the file directly. Journeys (57 `Flow` blocks in the .sea file, canonical catalog `.sea/interaction/canonical-journey-catalog.md`) are validated by J-* tests, not by a runtime journey engine [VERIFIED].

**B. "Semantic Surface" — the closed representation grammar.** `src/cognitive/surface.ts:1-30` defines `Surface { id, title, intent: inspect|compare|decide|verify|monitor, purpose, blocks[], provenance{source,eventPositions}, relatedCase?, lifetime }` with exactly 7 block types (`callout, entity, table, compare, timeline, preflight, ask`) (`surface.ts:9-16`). `validateSurface` (`surface.ts:85-98`) rejects unknown block types, unknown keys, non-string leaves, wrong table row width (`:62`), and out-of-order timeline positions (`:73`) — strict closed-grammar validation, no React/HTML in the grammar (`surface.ts:1-4`).

Production chain, end to end:
- Producer (server): capability `ui.request` (`src/capabilities/cognitive.ts:322-337`) builds a Surface from recorded facts via `src/cognitive/focus.ts:147-161` (`surfaceFor`), validates it, and queues it in a **module-level in-memory array** `pendingRequests` (`cognitive.ts:102`, mutation at `:335`). `risk.assess` preflight surfaces for `tool.bash` ride the tool-call/approval payload instead (`src/agents/agentCoding.ts:748-754, 899, 904`).
- Producer (agent): inside the `agent.coding` tool loop, model tools named `ui_*` invoke `ui.context` / `ui.request` (`agentCoding.ts:757-764`); the same capabilities back the browser-side WebMCP tools exposed via `navigator.modelContext` (`src/ui/webmcp.ts:1-10, 37-42`).
- Transport/consumer: the page polls `ui.pending` (`src/ui/CognitiveFrame.tsx:125`) which drains the queue (`cognitive.ts:339-344`); `SurfaceView` re-validates and renders or shows "Representation rejected" (`CognitiveFrame.tsx:11-20`).
- Persistence: **none.** Surfaces are not appended to the event log, not stored in any DurableStore collection, not folded by any projection (search: `rg 'surface' src/projections/` — 0 hits; the queue is plain module state `cognitive.ts:102`). Only the *facts* they render (case/world/evidence events) are durable. The chain therefore breaks at persistence: a Surface exists only between `ui.request` and the next `ui.pending` poll, plus the copy embedded in an approval-request payload inside the event log (`agentCoding.ts:899,904`). Surfaces cannot be edited by anyone — there is no write path, no editor, no storage [VERIFIED].

Lifetime semantics exist but are advisory: `surfaceVisible` (`surface.ts:101-108`) is a pure function over caller-supplied state.

**Relationship to the Cognate SDK `artifacts` package** (/home/sprime01/projects/cognate/packages/artifacts, `@godspeedai/cognate-artifacts` 0.11.0, `src/index.ts` 211 lines): a DurableStore-backed, content-addressed artifact store with tenant/reader ACL, retention classes, tombstones, multi-representation records, and a `COLLECTION = "artifacts"` (`index.ts:8, 52`; README "Durable, content-addressed, access-controlled file storage") [VERIFIED on SDK side].

Workbench relationship: **indirect, via the runtime only.** Workbench `package.json` does not list `cognate-artifacts` (no match; `rg cognate-artifacts src/ test/ domain/ scripts/` = 0 hits) — the package is present in `node_modules` only as a runtime dependency. `createRuntime` constructs it internally: `node_modules/@godspeedai/cognate-runtime-bun/src/runtime.ts:224` `artifacts: new ArtifactService(store)` (same Postgres DurableStore). The single Workbench producer is `src/agents/agentExpert.ts:19`: each Expert run writes one JSON receipt artifact via `ctx.artifact(...)`, and the executor appends a `run.artifact` event (`cognate-runtime-bun/src/executor.ts:306`). No UI reads artifacts back (`rg -i artifact src/ui/` hits are only the evidence-ledger "artifactVerification" pure function, `src/workbench/ledger.ts:360-368`, and `src/attachments.ts` which is screenshot paste-preview only, explicitly never sent to the model, `attachments.ts:1-8`) [VERIFIED]. The workbench's own `known-gaps.md:41` lists "The artifact model and preview fidelity" as a plan section **not built** [SPEC + VERIFIED gap].

### Q2. Capabilities: registry, runtime, harness, authorization

- **Registry/binding**: capabilities are `{ id, version, semanticRef }` contracts bound to .sea entities at boot (`domain/index.ts` tranches; `src/server.ts:617-626`); 120 `fiber.provide` mounts across 65 files [VERIFIED].
- **Runtime**: the Cognate SDK runtime (`createRuntime` at `src/server.ts:849`) owns admission, runs, continuations, outbox; Workbench components mount handlers on fibers. Component conventions (validate-then-act, no inter-invocation state, writes via deterministic `agent.config` runs) are stated in `src/capabilities/README.md:1-15` and match sampled handlers [VERIFIED].
- **Capability bundles** (`capabilityBundles.ts`, `capabilityRuntime.ts`, `bundleStore.ts`, `authorityGrants.ts`, `skillLoader.ts`): a dynamic capability system. Payloads materialize once per registration into `<home>/<capabilityId>/<versionHash>/` with content-hash manifests and pruning at active+3 versions (`bundleStore.ts:1-13, 32-40`). The dispatcher is the sole route to bundle functionality; executable bundle handlers are spawned contained processes, while in-process interpreters execute bundle *data* (tool schemas, skill docs) with Ajv validation (`capabilityRuntime.ts:1-24` header + handler table). The §1.4 decision is implemented once in `decide`: enabled ∧ non-system caller ∧ index available ∧ active activation ∧ required⊆ceiling ∧ live grant ∧ clamp grant intact; every allow/refusal emits `authority.decision.recorded` (`capabilityRuntime.ts:16-22`) [VERIFIED code, wiring asserted by J-CAP-* suite].
- **Shared authority selection**: one implementation of "which activation row governs / which principal and grants authorize" used by both the dispatcher and run-start resolver — `src/workbench/authoritySelection.ts:1-50` (operator⇒root principal `LOCAL_ROOT_ID`; user-in-run ⇒ `wb-agent:coding`; agent ⇒ its id; system refused "anti-laundering") [VERIFIED].
- **Internal approval plane**: pure gates `src/domain/approvalGate.ts:20-27` (approval required exactly for `run_code` carrying `sandbox_permissions`) and `planGate.ts`, enforced inside the tool loop via `ctx.waitFor` continuations (documented `domain/index.ts:127-131`; J-D-approval journey) [VERIFIED].
- **External authority — SEA-Forge over `server.sock`**: with `COGNATE_GOVERNANCE=sea-forge` + `COGNATE_SEA_FORGE_SOCKET` + `COGNATE_SEA_FORGE_OPERATOR` set, `externalAuthorityFromEnv` (`src/capabilities/governance.ts:36-60`) builds a typed `SeaForgeAuthority` client (from `@godspeedai/cognate-runtime-bun`) that exchanges newline-framed JSON over the SEA-Forge cell's Unix socket (`node_modules/@godspeedai/cognate-runtime-bun/src/sea-forge-authority.ts:10-11, 441-501`: verbs `authority_request`, `authority_transitions`, `authority_evidence`). Every capability invoke and consequential action becomes a CEP `authority_request`; an escalation parks the run until SEA-Forge records an approval; the operator's approve/reject goes out `on_behalf_of`, keeping requester (`cognate-service`) and approver (operator) distinct; `governance.approval.resolve` refuses any `ctx.runId`/non-user actor (`governance.ts:111-120`) [VERIFIED]. Containment is a hard precondition: SEA-Forge governance refuses to start under `uncontained-local` (`docs/sea-forge-authority.md:12-15`) [SPEC→doc; the refusal itself is in launch posture wiring, see `docs/known-gaps.md:92`].
- **Settlement receipts**: `src/settlement/receiptRelay.ts:31-48` sends `authority_settle_receipt` through a dedicated relay binary run as a pinned server UID (host-configured trust anchor), validates an 11-field "verified_projection" receipt schema (`:17-29`), and treats every failure as ambiguous with no auto-retry (`:45`). Orchestration in `src/settlement/orchestrator.ts` + `provenance.ts` (new on integration) [VERIFIED]. CURRENT_STATUS.md:18-21 records that 3 authority-backed tests fail until `cognate-runtime-bun` publishes PR #96 (`GovernanceDecision.ledgerEntry`) and that `boundary-sfwp.test.ts` fails at `receiptRelay.ts:48` because SDK 0.11.0 has no receipt-relay method — i.e. the receipt relay is code-complete but not proven against a published SDK [VERIFIED].
- **Harness** (`src/capabilities/harness.ts`, `src/agents/harness/`): external agent CLIs (claude-stream-json / codex-app-server / ACP protocols) detected on the server host; `session.harness.bind/resolve` durably bind a session to a harness with a permission-mode vocabulary (`catalog.ts:13-25`); harness turns run through an explicit host-process runner, local world only — remote/contained/SSH/WSL workspaces are refused (`harness.ts:1-9`) [VERIFIED].
- **"P2/P3"**: no such tokens exist in the workbench. The workbench's own readiness tiers are P02 (SEA-Forge authority), P03 (governed settlement), P05 (proof contract) — `docs/known-gaps.md:92`, `src/capabilities/settlement.ts:1-5`. P1–P4b are sea-rs proof tiers, a different numbering from a different repo. Treating "P2/P3" as shared vocabulary between the two would be a mismatch [VERIFIED absence].

### Q3. Editors

There is no rich-text, code, table, diagram, or spreadsheet editor in the UI, and no file editor at all.

- Markdown: read-only minimal renderer only — `src/ui/markdown.ts:1-6` ("Deliberately small (no dependency)... Not a general-purpose renderer") [VERIFIED].
- Files: `workspace.files.list` / `workspace.file.read` are **read-only, operator-only** browsing for the inspector Files tab; "no write capability exists here"; root containment, `.git` hidden, 500 entries/512 KiB caps (`src/capabilities/workspaceFiles.ts:1-22, 171, 211`) [VERIFIED]. Search for any UI file-write path found only internal config/secret/horizon-key writes (`configFile.ts:181`, `connectHorizon.ts:30`) — none expose user file editing [VERIFIED absence].
- Forms: the main "editors" are form editors over durable domain objects — `ContractEditor.tsx` (task contracts: authority-scope grant triples, invariants, acceptance criteria; 842 lines), `ExpertEditor.tsx`/`TeamEditor.tsx` (Expert/Team definitions), `WorkerReturnForm.tsx`, `RemoteWorkspaceForm.tsx`, `AmbiguousStepCard` reconciliation form [VERIFIED].
- Diagrams: `WorkflowGraph.tsx:1-25` renders a workflow definition as a **read-only interactive SVG** with selection; no diagram editing.
- Storage binding: every form editor writes through a governed capability → deterministic `agent.config` (or expert thread CAS) → event log → projection. Examples: workspace rename/delete (`workspaceManage.ts:4-5`), task checkout lifecycle operator-only (`taskCheckout.ts:47-48, 127-224`), Expert/Team mutations via `updateSharedState` with `expectedVersion` CAS + idempotency keys and re-validate-on-conflict (`src/experts/state.ts:126, 179, 205`; `src/experts/billing.ts:304-393`; contract stated in `docs/architecture.md:127-133`) [VERIFIED].
- Human/agent same-object editing: 
  - Files: only agents edit files (tool.edit via execution world). Humans have no file-write UI at all, so file conflicts between human and agent cannot arise through the app; last-writer-wins at the OS level applies only between concurrent agent runs, which are serialized per workspace by admission (workspace-keyed resource identities, `docs/architecture.md:150-158`) [VERIFIED].
  - Domain objects (experts registry, schedules, billing): human capabilities and agent capabilities (e.g. `expert.memory.write`, `team.delegate`) write the same shared-state threads, serialized by `expectedVersion` CAS; a stale version fails and re-reads (`experts/service.ts:245-251` gates which capabilities a run may call; `state.ts:126` CAS) [VERIFIED].
  - Conflicts: optimistic concurrency + idempotency receipts; ambiguous interrupted effects go to a human-only reconciliation continuation (`run.invocation.reconcile`, `docs/known-gaps.md:96-104`) [VERIFIED].

### Q4. Durable storage

- **PostgreSQL only. No SQLite cutover exists on either baseline.** `src/store.ts:1-11` ("PostgreSQL by default, via an explicit COGNATE_POSTGRES_URL or the pg0-managed local instance") with deterministic per-data-dir schema names (`schemaFor`, `store.ts:16-26`) and a legacy-schema fallback (`:38-57`). The only "sqlite" occurrence in src is a shell-safety denylist entry (`src/workbench/shellSafety.ts:391` refuses `sqlite3` as a command prefix). `@godspeedai/cognate-store-sqlite` sits in node_modules only as an SDK transitive dep; no workbench import (`rg -i sqlite src/ package.json justfile` → 1 hit, the denylist) [VERIFIED]. A "pg0-to-SQLite cutover" as phrased in the questions is not a workbench fact on either main or integration; git history has no sqlite-cutover commits [VERIFIED absence: `git log --all --grep=sqlite` → only a deps-bump commit]. The SDK `artifacts` README *recommend* sqlite for standalone use, but the workbench does not [VERIFIED].
- **What the DurableStore holds** (interface `node_modules/@godspeedai/cognate-events/src/types.ts:191-240`): event streams (`commit`/`readStream`/`readAll` with atomic `CommitRequest` = appends + records + outbox + idempotent result), record collections (observations live in the `observations` collection, deliberately outside the event log, `src/observations.ts:10-12`), outbox with leases and run-ownership fencing, projection checkpoints+state (CAS), and content-addressed blobs (`putBlob`/`getBlob`) [VERIFIED]. App-level named threads/collections: `experts:registry` (`experts/types.ts:8`), `experts:billing:v1` (`experts/billing.ts:15`), `schedules:registry` (`schedules/README.md` header), `auth:identity:v1` (`auth/identity.ts:18`), `auth:remote:v1` (device records, `docs/REMOTE.md:40`), `containment:aggregate:v1` (`docs/security-review-2026-10-17-t8.md:51`), `observations` (`observations.ts:10`), plus the runtime's artifact collection via ArtifactService [VERIFIED].
- **Project / workspace / resource**: there is no "Project" entity — the unit is `WorkspaceRecord` (.sea model), created by `workspace.select` which validates a root in an execution world and derives a stable id `sha256(world\0root)[:16]` (`workspaceSelect.ts:17-21, 45-56`); "the same root in two different worlds is two different workspaces" (`:16`). "Resource" is a .sea declaration kind (57 `Resource` blocks) and `src/resources.ts` is unrelated (read-only packaged-resource path resolution + data home) [VERIFIED]. Workspaces live in: local filesystem, contained Linux namespaces, SSH worlds, or WSL (`executionWorlds.ts`, `docs/subsystems/execution-worlds-providers-secrets.md`) [VERIFIED].
- **Project/file browser**: no project tree screen. Two read-only browse surfaces: the inspector Files tab (above) and directory type-ahead for picking workspace roots, `workspace.directory.suggest` (tiered matching, execution-world owned, no content) (`workspaceDirectorySuggest.ts:1-12`; `src/ui/DirectoryField.tsx:1-10`) [VERIFIED].
- **Disk access to project files** is always through the workspace's execution-world provider (`filesystem.resolve/readText/list`, `process.exec`), never the browser machine and never bypassing the world (`workspaceFiles.ts:6-8`; architecture doc "Who calls whom") [VERIFIED].

### Q5. Generated apps and sandboxes

- **App generation: absent.** Searches: `rg -i 'generat(e|ion).*(app|site)|scaffold' src/ docs/` → 0 relevant hits; no app-scaffolding capability, template project, or bundle "registration of generated apps" exists [VERIFIED absence].
- **Preview**: `preview.register` lets an agent that legitimately started a dev server through governed execution register it (URL+world+ownership); readiness probed before ready; agent may stop only its own run's preview; operator may stop any; durable `workbench.preview.*` events → workbench projection (`src/capabilities/preview.ts:1-8`; `src/preview/service.ts:1-8`). SSH worlds reached by local forward (`sshForward.ts`) [VERIFIED].
- **Bundle registration** exists but means *capability* bundles, not apps: registration is a governed operator action with content-hash version identity, size limits (512 KiB/file, 5 MiB/200 files), and retention pruning (`bundleStore.ts:17-24`) [VERIFIED].
- **Sandboxes**: contained execution is the integration branch's biggest investment. Bubblewrap child namespaces with seccomp profiles (`containedSeccomp.ts`), an stdio port for spawned children (`containedStdioPort.ts`, fd-bound handshake with fixtures `test/fixtures/fd-bound.sh`), aggregate slot admission (`aggregateContainment.ts`), egress proxy with metered billing and root budget (`containedEgress.ts`, `rlmEgressBilling.test.ts` 16/16, `rlmRootBudget.test.ts` per CURRENT_STATUS.md:13), launch gate + spawn scope (`launchGate.ts`, `spawnScope.ts`), profile authority routed through SEA-Forge's `decide` (`containedProfileAuthority.ts:35, 101-103`). Linux-only, host-configured, no local fallback (`docs/linux-contained-workspaces.md`; `docs/architecture.md` mermaid "opt-in Linux child namespaces") [VERIFIED]. Local uncontained world is explicitly **not** OS-contained (`docs/architecture.md:158-160`) [VERIFIED].

### Q6. Knowledge surfaces

- **Expert memory** is the only general knowledge store: `ExpertMemory { scope: personal|team|private-team, kind: observation|assertion|inference|accepted, text ≤8000, sources[], pinned }` (`src/experts/types.ts:111-116`), stored in the versioned experts threads; scoped reads enforce team/expert boundaries (`experts/service.ts:311-321`); retrieval is bounded **lexical** search — "without embeddings or automatic model-generated trusted summaries" (`docs/known-gaps.md:67-68`) [VERIFIED]. Only the human may replace accepted knowledge (`docs/experts-and-teams.md:74`).
- **RealityTrace observations**: outbox intents committed atomically with ~17 observed event types (`observations.ts:36-52`), delivered at-least-once to the pinned SXR CLI in the background; receipts in the DurableStore `observations` collection, never the event log; app degrades to "queued" without the binary (`observations.ts:1-13, 70-77`) [VERIFIED].
- **Cognitive case observations**: `case.observe` and the durable case/world/evidence event family (`case.*`, `world.*`, `verification.*`, `sentinel.*`, `experiment.*`, `method.*` — event catalog `docs/architecture.md:105-117`) are the research/experiment record; J-COG-* journeys verify [VERIFIED].
- **Notes / journals / research records / insights / "developmental memory": absent.** Searches: `rg -i 'insight|journal|developmental' src/ docs/ .agents/` → only donor-translation docs that explicitly *decline* the donor's filesystem journal/markdown memory ("The donor's filesystem journal, per-session frozen prompt files, and SQLite-derived search inspiration do not need to transfer into Workbench", `docs/experts-donor-translation.md:43`) and unrelated "journal" uses (aimock journal, test docs) [VERIFIED absence].
- **Expert/Team customization**: Expert definitions (model route, tool allowlist), Teams with memberships and limits — durable in `experts:registry` with atomic manifest + immutable partitions (`docs/known-gaps.md:69-71`; `experts/persistence.ts`) [VERIFIED].
- **Schedules** (`schedules:registry`) are automation, not knowledge, but keep occurrence receipts (a durable work history) (`schedules/README.md`) [VERIFIED].

### Q7. CaseContext, Assignment, Actor on integration; trace correlation

- **Ticket 119 IS merged.** `ticket/119-case-context` head `cfea9d3` ("fix(experts): record assertedBy verbatim...") is an ancestor of integration HEAD (`git merge-base --is-ancestor` passes); integration history contains `68dce55 chore(integration): merge integration/cognitiveos-108 into ticket/119-case-context` plus follow-on convergence merges; the new tests `test/J-HANDOFF-case-context.test.ts` (+94) and `test/J-STANDALONE-case.test.ts` (+32) exist only on integration (diff stat) [VERIFIED].
- **CaseContext** is an SDK type (`@godspeedai/cognate-runtime-api`), validated server-side by the published `caseContextIssues` (`src/experts/service.ts:7, 61-75`), frozen into the Assignment's execution snapshot (`service.ts:201, 233`), forwarded to `startRun` with `caseContext` (`src/experts/bridge.ts:52`), and recorded on `run.started` metadata (test asserts `contextOf(app, runId)` matches, `test/J-HANDOFF-case-context.test.ts:14-19, 31-44`). `worldCorroboration` is `"verified"|"asserted"` and Workbench never verifies — it always records `"asserted"` (`J-HANDOFF-case-context.test.ts:8-9, 41`) [VERIFIED].
- **Assignment — three distinct meanings**, all live: (1) Team Assignment (`src/experts/types.ts:96-107`): an Expert run's frozen work order; (2) SDK case Assignment (WP-23): `assign:<case>:<step>:<n>:<k>` with Brief+Budget delegated under a link, `.sea` model line 176, handled by `src/assignments/handoffSource.ts:10-27` and `assignmentBinding.ts`; one id ↔ one bound run, lifecycle issued→started→(interrupted↔resumed)*→terminal; (3) `Handoff` entity (`.sea` line 170) for expert team returns. `assignmentControls` capability gives the local operator interrupt/resume/spend; any agent or non-local tenant is refused (`assignmentBinding.ts:10-26`) [VERIFIED].
- **Actor**: three kinds — `user` (human operator; in-run user actors map to principal `wb-agent:coding`), `agent` (its own principal), `system` (refused for bundle handlers, "anti-laundering") (`authoritySelection.ts:11-19`). Human-only decisions are structural: `world.settle`/`method.accept` throw when `ctx.runId` set; `governance.approval.resolve`, `task.review.decide`, `authority.elevate`, `identity.connectHorizon` require user actor outside runs (`governance.ts:111-120`; `docs/architecture.md:170-174`) [VERIFIED]. Identity is a durable ledger thread; the bearer token is never trusted as identity (`src/auth/README.md`) [VERIFIED].
- **Trace correlation**: `correlationId` on runs (e.g. `expert:<assignmentId>:<attempt>`, `bridge.ts:52`; `session:<id>` folding in `sessionHistory` per capabilities README); SDK `inspect` reconstructs a correlation across runs/events/invocations/artifacts/observations (`cognate-runtime-bun/src/inspect.ts:29-57`); RealityTrace adds per-step evidence keyed by event positions (`observations.ts:1-13`); Horizon deep-links by `#sessions/<sessionId>/<eventId>` hash (`src/ui/sessionLink.ts:1-6`) [VERIFIED].

### Q8. Horizon handoff contract

What exists concretely:
1. **Credential mint**: `identity.connectHorizon` (operator-only, 1–90 days TTL) issues a durable session for the operator identity and writes the token to `<setup-root>/secrets/workbench.key` (0600) + non-secret companion `{sessionId, expiresAt}`; "The token is NEVER returned to the browser" (`src/capabilities/connectHorizon.ts:1-15, 36-77`) [VERIFIED].
2. **Transport**: Horizon holds that key and speaks the same Connect RPC (`/cognate.v1.RuntimeService/*`) as any session bound to the operator — full RuntimeService access (runs, projections, artifact reads per `buildActionPolicy`, `cognate-runtime-bun/src/index.ts:17`). There is no Horizon-specific reduced API surface [VERIFIED: no Horizon-scoped capability subset exists; the UI text says "Lets Horizon read the workshop with its own key" (`src/ui/ConnectHorizon.tsx:16`), but enforcement is by operator-identity session, i.e. Horizon sees everything the operator sees].
3. **Case hand-off (WP-23/119)**: Horizon's case keeper approves Brief+Budget and delegates a case assignment; the Workbench resolves it from a host-supplied `HandoffSource` — "a request only names a candidate and never carries the assignment: caller-supplied authority fails closed" (`src/assignments/handoffSource.ts:1-7`); binding via `sessionCaseAssignment.ts`; operator lifecycle controls (`assignmentBinding.ts`); view exposes Brief/Budget/ids but never the case context (`handoffSource.ts:29-32`). E2E proof uses "a test stand-in for Horizon's case keeper" (`test/E2E-case-assignment-handoff.test.ts:1-9`) — the real Horizon side is external to this repo [VERIFIED workbench side / UNVERIFIED Horizon side].
4. **Expert converse hand-off (119)**: optional CEP `CaseContext` + `assertedBy` on `expert.converse`, validated and frozen (Q7) [VERIFIED].
5. **Deep links**: Horizon's comparison view links into Workbench sessions via URL hash (`sessionLink.ts:1-3`) [VERIFIED].

What does **not** cross the boundary: no file-system handoff, no artifact push/pull API beyond generic RuntimeService reads, no panel/layout state, no write-scoped delegation beyond the operator session, and no "Workshop" entity — "workshop" appears only as prose ("Lets Horizon read the workshop", `ConnectHorizon.tsx:16`; "no text leaves the workshop", `src/observations.ts:62`) [VERIFIED absence].

### Q9. src/ inventory

See §2 table. Duplication / near-duplication observed:
- Three "Assignment" concepts with the same name (Q7) — the code disambiguates by module but the vocabulary collides in docs and UI labels [VERIFIED].
- Two "Handoff" concepts: `.sea` `Entity "Handoff"` (expert reconciliation, line 170) vs WP-23 handoff candidates (`handoffSource.ts`) vs `handoff-fixture.ts` test support [VERIFIED].
- Two pure-logic islands by design (`src/workbench/`, `src/cognitive/`), documented (`docs/architecture.md:33-37`); not duplication per se, but `hashOf`/`shortHash` live only in `cognitive/canonical.ts` and are imported by UI — the one sanctioned cross-import [VERIFIED].
- `src/remote/vendor/qrcodegen.ts` (991 lines) is vendored third-party code [VERIFIED].
- `src/ui/App.tsx` at 6.3k lines is the dominant hotspot; UI tests poke it via happy-dom (`test/ui-*.test.tsx`) [VERIFIED].
- Preview/browser capability files share an identical `recordAndWait` polling pattern (copy-paste of ~12 lines in `preview.ts:32-39` and `browser.ts:38-45`) — minor duplication [VERIFIED].

### Q10. `git diff --stat main...integration/cognitiveos-108`

131 files changed, 10,680 insertions(+), 286 deletions(-) [VERIFIED]. Areas:
- Contained execution / RLM (largest): ~2.9k insertions in src (`containedLaunch.ts` 591, `containedStdioPort.ts` 509, `containedEgress.ts` 230, `rlmGoverned.ts` 339, seccomp 143, admission guard 105, profile authority 109, envPattern 127, spawnScope 71, launchGate 41) + ~3.5k test insertions (J-RLM-* ~1.9k, contained* tests ~1.6k) [VERIFIED].
- Settlement/receipt: `receiptRelay.ts` 62, `receiptAdmission.ts` 26, `provenance.ts` 35, orchestrator 43, billing 228; tests J-COG-settlement-provenance 198, receipt-* 173 [VERIFIED].
- Safe mode / restore: `safeMode.ts` 154, operatorGuard 8; tests J-CAP-safe* 376, J-EXPERTS-restore* 273 [VERIFIED].
- UI additions: `FragmentSlot.tsx` 167, `BundleDetails.tsx` 39, `CapabilityDetail.tsx` 78, Workbench.tsx 36; ui-bundle-detail test 144 [VERIFIED].
- Experts: types 27, state 64, service 50, bridge 77, governance 1 (caseContext/assertedBy threading) [VERIFIED].
- Infra: server.ts 120, package.json 46 (SDK bump), bun.lock, CI verify.yml 152, scripts (setup-sea-stack 63, receipt-peer 75, containment 31, bubblewrap 36) [VERIFIED].
- Deletions are negligible (286), concentrated in package.json/bun.lock/status files [VERIFIED].

### Q11. Tests: what proves what

- 235 test files: 23 `E2E-*` (real server + browser via Playwright/aimock, production posture), 134 `J-*` journeys (server-level, real store, deterministic stub providers), ~25 `ui-*` (happy-dom component tests), rest unit/contract [VERIFIED counts].
- **End-to-end proofs exist for**: surfaces/cognitive console (`E2E-cognitive-console`, `J-COG-attention`, `J-LINK-session-deeplink` UI test), capabilities + governance + receipt chain (`J-SEA-FORGE-AUTHORITY`, `J-SEA-RECEIPT-PEER`, `receipt-orchestrator`, `receipt-relay`, though 3 fail pending SDK PR #96 per CURRENT_STATUS.md:18-19), contained sandbox (`J-RLM-*`, `contained*` suites, gated behind `COGNATE_BWRAP_TESTS=1` and attestation), Horizon case handoff (`E2E-case-assignment-handoff` — full browser, production posture, handoff stand-in), experts (`E2E-experts`, `J-EXPERT-*`, `J-TEAM-*`), storage/persistence (`J-G-persistence`, `store-schema-names`, `store-refuses-newer-schema`), files browsing (`J-WS-files-browse`), preview (`J-PREVIEW-register`), harness (`E2E-harness`, `J-HARNESS-*`), remote (`E2E-mobile-remote`, `remote-*`) [VERIFIED file-level; run status per CURRENT_STATUS.md:12-14: full suite 4-shard run shows 12 failures across shards, mostly missing-SXR and WSL-timeout environment issues].
- **Unit-only areas**: surfaces grammar (`cognitive-semantics`, `cognitive-focus` — pure validation), workbench pure logic (`workbench-*`), editors have no e2e beyond form tests (`ui-contract`, `ui-experts`), `artifactVerification` is a pure function test (`workbench-ledger`). The `ctx.artifact` expert-receipt path is asserted in expert journeys at the event level, but no test reads artifact bytes back through the store (searched: no `getArtifact`/`artifacts.read` in test/) [PARTIAL].

## 4. Evidence index (claim → anchor → tag)

| # | Claim | Anchor | Tag |
|---|---|---|---|
| 1 | IDM parsed at boot, fail-fast | domain/index.ts:22-33 | VERIFIED |
| 2 | Cognitive capability binding count asserted 21 | domain/index.ts:70-73 | VERIFIED |
| 3 | Surface closed grammar, 7 block types | src/cognitive/surface.ts:9-16, 85-98 | VERIFIED |
| 4 | Surfaces queued in module memory, never persisted | src/capabilities/cognitive.ts:102, 335-344; 0 hits in src/projections/ | VERIFIED |
| 5 | Surface renderer re-validates, rejects invalid | src/ui/CognitiveFrame.tsx:11-20 | VERIFIED |
| 6 | ui_* model tools invoke ui.context/ui.request | src/agents/agentCoding.ts:757-764 | VERIFIED |
| 7 | WebMCP focus-dependent tools share the same capabilities | src/ui/webmcp.ts:1-10 | VERIFIED |
| 8 | SDK artifacts pkg: content-hash, ACL, tombstones, collection "artifacts" | /home/sprime01/projects/cognate/packages/artifacts/src/index.ts:8-52 | VERIFIED |
| 9 | Workbench never imports cognate-artifacts; runtime constructs ArtifactService over the same store | package.json (no match); cognate-runtime-bun/src/runtime.ts:224 | VERIFIED |
| 10 | Only artifact producer = expert run receipt via ctx.artifact | src/agents/agentExpert.ts:19; executor.ts:306 | VERIFIED |
| 11 | "Artifact model" listed as not built | docs/known-gaps.md:41 | VERIFIED (gap doc) |
| 12 | 120 fiber.provide capability mounts | rg -c over src/capabilities/*.ts | VERIFIED |
| 13 | SEA-Forge governance via server.sock, authority_request, on_behalf_of | src/capabilities/governance.ts:1-60, 111-120; sea-forge-authority.ts:441-501 | VERIFIED |
| 14 | Receipt relay verb authority_settle_receipt; ambiguous failures never retried | src/settlement/receiptRelay.ts:45-48 | VERIFIED |
| 15 | Receipt chain fails vs SDK 0.11.0 (PR #96 pending) | CURRENT_STATUS.md:18-21 | VERIFIED |
| 16 | Bundle dispatcher single §1.4 decision, recorded | src/capabilities/capabilityRuntime.ts:16-22 | VERIFIED |
| 17 | Principal mapping operator/agent/system | src/workbench/authoritySelection.ts:11-19 | VERIFIED |
| 18 | Harness: external CLIs, local world only | src/capabilities/harness.ts:1-9; harness/catalog.ts:7-25 | VERIFIED |
| 19 | Workspace id = sha256(world,root)[:16] | src/capabilities/workspaceSelect.ts:16-21 | VERIFIED |
| 20 | Files browse read-only, operator-only, capped | src/capabilities/workspaceFiles.ts:1-22 | VERIFIED |
| 21 | Postgres-only store; no SQLite on main or integration | src/store.ts:1-11; shellSafety.ts:391; git log --grep | VERIFIED |
| 22 | DurableStore: streams+collections+outbox+projections+blobs | cognate-events/src/types.ts:191-240 | VERIFIED |
| 23 | Observations outside event log, at-least-once to SXR | src/observations.ts:10-13, 36-52 | VERIFIED |
| 24 | Experts threads: registry/billing/schedules/identity/remote names | src/experts/types.ts:8; billing.ts:15; auth/identity.ts:18 | VERIFIED |
| 25 | Expert memory scopes/kinds, lexical-only retrieval | src/experts/types.ts:111-116; docs/known-gaps.md:67-68 | VERIFIED |
| 26 | Preview = governed dev-server registration | src/capabilities/preview.ts:1-8 | VERIFIED |
| 27 | Bundle store = capability payload dirs, limits, pruning | src/capabilities/bundleStore.ts:1-24 | VERIFIED |
| 28 | Contained sandbox: bwrap+seccomp+egress+root budget | containedLaunch/Seccomp/Egress.ts; CURRENT_STATUS.md:13 | VERIFIED |
| 29 | Ticket 119 merged (cfea9d3 ancestor of integration HEAD) | git merge-base --is-ancestor cfea9d3 HEAD | VERIFIED |
| 30 | caseContext validated+frozen+carried to run | src/experts/service.ts:61-75, 201-233; bridge.ts:52; J-HANDOFF-case-context.test.ts:31-44 | VERIFIED |
| 31 | worldCorroboration always "asserted" in Workbench | J-HANDOFF-case-context.test.ts:8-9 | VERIFIED |
| 32 | Horizon key file, never shown to browser, 90d | src/capabilities/connectHorizon.ts:1-15, 36-77 | VERIFIED |
| 33 | Horizon gets operator-identity session over same RPC (no reduced surface) | connectHorizon.ts:41-45; ConnectHorizon.tsx:16 | VERIFIED |
| 34 | Handoff candidates resolved server-side; caller never carries assignment | src/assignments/handoffSource.ts:1-7 | VERIFIED |
| 35 | Diff stat 131 files +10680/−286 | git diff --stat main...integration | VERIFIED |
| 36 | E2E case handoff uses stand-in for Horizon's case keeper | test/E2E-case-assignment-handoff.test.ts:1-9 | VERIFIED |
| 37 | Expert memory donor journal declined | docs/experts-donor-translation.md:43 | VERIFIED |
| 38 | Full-suite status: 12 shard failures, env-dependent | CURRENT_STATUS.md:12-14 | VERIFIED (reported, not rerun here) |
| 39 | "Workshop"/"P2/P3" vocabulary absent from workbench | rg searches, §5 below | VERIFIED absence |

## 5. Absent / unverified

Absent (searches run, nothing found):
- **SQLite cutover**: `rg -i sqlite src/ package.json justfile`; `git log --all --grep=sqlite`; `git show main:src/store.ts | grep -i sqlite`. One denylist hit. No migration code, no dual-store config.
- **App generation / generated-app bundles**: `rg -i 'generat(e|ion).*(app|site)|scaffold' src/ docs/`.
- **Notes, journals, insights, research-record store, developmental memory**: `rg -i 'insight|journal|developmental|\bnote\b' src/ docs/` — only donor-decline prose and unrelated uses.
- **"Workshop" as a system/entity**: `grep -ri workshop src/ docs/` — 2 prose mentions only.
- **P2/P3 capability tiers**: `rg '\bP[0-9]\b'` — only readiness P02/P03/P05 and CSS/test-batch labels.
- **Project entity / project browser**: sea model has no Project; UI browse = Files tab + directory type-ahead.
- **Human file editing**: no write capability in `workspaceFiles.ts` or anywhere in the UI.
- **Direct workbench use of `@godspeedai/cognate-artifacts`**: 0 imports; indirect via runtime only.
- **Artifact read-back path in Workbench UI or tests**: no `getArtifact`/artifact-read consumer found.

Unverified (would be settled by):
- Whether Horizon (the consuming app) actually reads artifacts or projections today — external repo, not in scope of the two baselines.
- Runtime behavior of governed settlement end-to-end against a real SEA-Forge cell: blocked by unpublished SDK PR #96 and missing pinned binaries (`CURRENT_STATUS.md:18-21`, `:21`).
- Actual E2E suite pass/fail on this machine: not run (read-only constraint); CURRENT_STATUS.md:12-14 records the last run's failures.

## 6. Observations

1. **Two storage truths coexist awkwardly for an "artifact-native" design**: the SDK ships a real artifact store (content-addressed, ACL'd, tombstoned) mounted over the same Postgres store, and the runtime already emits `run.artifact` events — but Workbench produces exactly one artifact kind (expert receipts) and has no consumer, no UI, and its own gap doc says the artifact model is unbuilt (`docs/known-gaps.md:41`). Any design that assumes Workbench artifacts are first-class today would be inventing ahead of the code.
2. **Semantic Surfaces are ephemeral by construction** (in-memory queue, `cognitive.ts:102`), while the facts they render are durable. The only durable surface copies are approval-payload embeds (`agentCoding.ts:899,904`). A "persistent surface" feature would be new state, not a change.
3. **Vocabulary collisions** that will bite a cross-repo design: "Assignment" ×3 (team, case/WP-23, handoff), "Handoff" ×2 (+test fixture), "bundle" (capability payloads vs UI bundle `BundleDetails.tsx` — the latter is about UI bundle entries, different concern), "surface" (semantic surfaces vs CSS "dock surfaces" comment at `App.tsx:161`), and "P2/P3" meaning different things in sea-rs (proofs) vs workbench (readiness P02/P03).
4. **Integration branch is dominated by containment + settlement infrastructure** (~6.4k of 10.7k inserted lines are contained/RLM/settlement src+tests), not by knowledge or artifact features.
5. **T1a branch consolidation**: integration HEAD `0b9c572` is the tip of `feat/t1a-workbench-egress-receipt` content (both t1a/t1b worktrees checked out at it); CURRENT_STATUS rev 78 documents the consolidation.
6. **Dead/advisory machinery** (workbench's own admission): capability substitution and parallelism plans are recorded but do not act (`docs/known-gaps.md:20-24`); `routeExecutor` is tested but uncalled (`docs/known-gaps.md:48-49`).
7. **Security-review finding still listed as must-fix in docs** (thread-state guard holes, `docs/security-review-2026-10-17-t8.md:51`) — recorded debt, status of fixes not re-verified here.
8. **Sizes that constrain UI work**: `src/ui/App.tsx` 6,318 lines single file; 25.5k LOC of UI total; no component library beyond in-repo shells.
