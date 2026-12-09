# R12: Cognate Workbench surfaces, attention, capabilities, UI (recon)

Read-only recon. Source of truth: `origin/main` of `~/projects/cognate-workbench`. Citations are `path:line` on that commit. Labels: **implemented / partial / disconnected / duplicated / branch-only / described-only**. Inferences are prefixed "Inference:". "not found" means a targeted grep over `origin/main` returned nothing.

## Repo state

- Workbench `origin/main` = `6a0eab1` (`fix(deps): pin Cognate 0.12.0 from npm, gate exact pins (#48)`). 1354 tracked files.
- Local worktree `~/projects/_wt/cwb-t4b` (HEAD `efdcc1c`, capability runtime T3): `M src/workbench/authorityIndex.ts`, `M src/workbench/reducer.ts`, `?? src/workbench/authorityFold.ts` (diff stat: 2 files, +57/-131). None of the attention, surface, UI or capability-bundle files in this study are touched. It is authority-index work only.
- Unmerged remote branches of note (all `origin/*`, read via `git diff origin/main...branch`):
  - `feat/capability-runtime-t4a` (5 commits): adds 167 lines to `src/ui/FragmentSlot.tsx`, +23 `capabilityBundles.ts`, +4 `capabilityRuntime.ts`. Branch-only growth of the panel-slot mechanism.
  - `feat/capability-runtime-t3` (26 commits), `ticket/112-workbench-rlm`, `ticket/114-contained-port`, `ci/required-*`, `feat/contained-metered-egress` (100+ commits each): all touch `capabilityBundles.ts`, `capabilityRuntime.ts`, `cognitive.ts`, `FragmentSlot.tsx`. These look like stacked, long-lived lines. Not verified commit by commit.
  - `feat/wp23-assignment-binding`: touches `src/ui/App.tsx` only among the relevant areas.
  - `docs/godspeed-vocabulary` (3 commits): touches no relevant source path.

## Inventory

| Mechanism | Status | Anchors | Tests | Notes |
|---|---|---|---|---|
| Semantic Surface grammar (closed, strict validator) | implemented | `src/cognitive/surface.ts:85` `validateSurface`; `:53` `block()`; 7 block kinds (`callout, entity, table, compare, timeline, preflight, ask`) `:9-16` | `test/cognitive-semantics.test.ts` | Rejects unknown keys/types. No separate `surface.compose` capability exists (described-only: `surface.ts:4` comment only). |
| Surface lifetime visibility | disconnected | `src/cognitive/surface.ts:101` `surfaceVisible` | only `test/cognitive-semantics.test.ts:224-225` | No runtime caller. `persistent-if-human-pinned` has no pin producer. |
| Surface renderer (React, closed grammar) | implemented | `src/ui/CognitiveFrame.tsx` `SurfaceView` (validates, then `BlockView`) | `test/J-COG-attention.test.ts` (indirect) | Invalid input shows "Representation rejected". Not verified: text escaping inside `BlockView` (no `dangerouslySetInnerHTML` in CognitiveFrame.tsx). |
| Surface creation (agent/human) | implemented, server-generated only | `src/cognitive/focus.ts:138` `surfaceFor`; `src/capabilities/cognitive.ts:322-338` `ui.request`; `src/cognitive/preflight.ts:22` `composePreflight`, `:50` `riskPreflight` (used at `cognitive.ts:31`) | `test/cognitive-focus.test.ts`, `test/J-COG-attention.test.ts` | No caller can submit arbitrary Surface JSON. Agent input is only `{op, ref, left, right}`. |
| Surface storage/pending queue | implemented, ephemeral | `cognitive.ts:15` `pendingRequests` (module-level, not per-tenant or per-session); `:59` push; `:63-68` `ui.pending` takes and clears | `J-COG-attention.test.ts:60-62` | Never an event; lost on restart (documented `cognitive/README.md:51`). |
| Cognitive focus store (ephemeral attention) | implemented | `src/cognitive/focus.ts:37` `createFocusStore`; `cognitive.ts:35` (`ui.focus.publish`, `:35-38`), `:40-44` (`ui.context`), `:52-56` (`ui.request` op `focus`) | `test/cognitive-focus.test.ts`, `J-COG-attention.test.ts` | **Agent-reachable, see topic 2.** |
| Semantic neighbourhood (`contextOf`) | implemented | `src/cognitive/focus.ts:82` `contextOf`; `:69` `Neighborhood`; `:12` `REF_KINDS` | `cognitive-focus.test.ts` | Read-only. Used by `ui.context` (`cognitive.ts:43`). |
| Action planning (`planInvoke`) | disconnected | `src/cognitive/focus.ts:176` `planInvoke` | `cognitive-focus.test.ts` (inferred) | No caller in `src` outside its module (grep). Describes `affordance.<id>` / `verification.run` requests, but nothing executes the returned plan. |
| WebMCP focus tools | implemented | `src/ui/webmcp.ts:29` `toolsForFocus` (`ui_context`, `ui_focus` at `:31-32`, dynamic actions after); `:52` `publishToWebMcp`; `CognitiveFrame.tsx` `useEffect` (~line 154) | `E2E-cognitive-console.test.ts:89` | `ui_focus` routes to `backend.request({op:"focus"})` = `ui.request`. Reachable by any WebMCP host in the page. |
| Agent `ui_*` tools (LLM tool calls) | implemented, read-only subset | `src/agents/agentCoding.ts:246-250` `UI_TOOL_DEFS` = `ui_context, ui_timeline, ui_compare, ui_inspect`; `:523` added only when `caseId`; `:758-768` dispatch | not checked | **No `ui_focus` in the agent tool list.** |
| Workbench attention precedence | implemented (partial in UI) | `src/workbench/focus.ts:12` `ATTENTION_PRECEDENCE`; `:42` `resolveAttention`; `:155` `captureSnapshot`; `:184` `resolveReferent`; `:265` `withReferent`; App wiring `src/ui/App.tsx:4573-4583`, `:5227` (steer uses `messageWithFocus`) | `test/workbench-focus.test.ts`, `J-WB-grounded-feedback.test.ts` | `selection` = `focusSelection` (`App.tsx:4523` setter; `:6075` `onFocus`). `activeRun` from bound task (`App.tsx:4578`). **`keyboardFocus` is never supplied** (not found in `src`). **`pinned: []` hard-coded** (`App.tsx:4579`), so the pinned-focus level is dead in the UI. Workspace fallback = resolver default. |
| Shared focus (`SharedFocus`, `FocusCandidate`, pin/clear) | disconnected (pure functions) | `src/workbench/focus.ts:69` `SharedFocus`; `:95` `proposeCandidate`; `:103` `canPropose`; `:117` `acceptCandidate`; `:145` `rejectCandidate`; `:161` `pinFocus`; `:183` `unpinFocus`; `:206` `clearFocus` | `test/workbench-focus.test.ts` | Human-only guard (`FocusAuthorityError`, `:65`, actor must be `"user"`) is implemented in the functions. No importer in `src` except `App.tsx:9` (`captureSnapshot, resolveAttention, withReferent` only). `workbench/README.md:82,130` documents it. |
| Capability bundles: register/validate/materialize | implemented | `src/capabilities/capabilityBundles.ts:100` component; registration schema from `:20`; requirement check `:172-178`; harness requirement check `:198-199`; `:230-239` stored + `capability.bundle.registered` | `test/skill-bundle.test.ts` (listed in package scripts), `J-CAP-harness.test.ts` | Manifest fields: `name, purpose, skills (≤8), tools (≤8), requirements (≤16), conflicts, complements, owns, harness, mcpServers (≤4)`. |
| Content-addressed identity | implemented | `src/capabilities/bundleStore.ts:34` `versionHashFor`; `:36-37` hash covers the whole declared manifest | not checked | Versions are immutable dirs; `:123` `pruneVersions`. |
| Payload limits | implemented | `bundleStore.ts:15-20` `BUNDLE_LIMITS` = 512 KiB/file, 5 MiB/bundle, 200 files, retain 3 beyond active | `BundleLimitError` path | `skillLoader.ts:20` `DESCRIPTOR_BUDGETS` = 400 tokens/capability, 4000 aggregate, 8 skill lines, 8 tool lines. |
| Lazy skill loading | implemented | `src/capabilities/skillLoader.ts:160` `loadSkill`; `capabilityRuntime.ts:150-152` `skill.load` op | not checked | Descriptors go in the prompt; skill bodies load on demand. |
| Bundle interpreter (tools.list / skill.load / tool dispatch) | implemented | `src/capabilities/capabilityRuntime.ts:135-150` `interpreterFor`; AJV validators per tool `:137` | not checked | MCP-supplied tools listed as `mcp.`-namespaced, marked server-supplied (`:142-143`). |
| Requirements ceiling (bundle ∩ actor grant ∩ operator root) | implemented | `capabilityRuntime.ts:405-416` `authorize`; `beyond-operator` refusal at `:415` | not checked | Requirement kinds: `capability.invoke, skill.load, harness.modify, bundle.create, bundle.activate, mcp.server` (`capabilityBundles.ts:` `KNOWN_REQUIREMENT_KINDS`). |
| Conflicts / owns (co-activation) | implemented | `capabilityRuntime.ts:393-400` (collects owns/conflicts); `:455-459` refuse at activation; `:490` re-check at commit; `harnessPatches.ts:104` `harnessOwns`, `:110` `detectHarnessConflicts` | not checked | Enforced at activation and commit. |
| Complements | described-only | schema only, `capabilityBundles.ts:40` | none | No consumer in `src` (grep). |
| Harness instruction patches and toolset overrides | implemented | `src/workbench/harnessPatches.ts:21` `INSTRUCTION_SECTIONS` (conventions/workflow/tooling/style); `:30` presets; `:34` `KNOWN_TOOLS`; `:38` `HARNESS_LIMITS` (8 patches, 3 overrides, 4000 chars); `:141` `composeSections`; `:155` `effectiveToolset` | `J-CAP-harness.test.ts` | Changes **agent instructions and tool lists only**. Not a UI extension. Surfaces are refused (`:8`). |
| Capability runtime bindings (cognitive family) | implemented | `docs/concepts/capability-model.md` "Cognitive bindings" table; `ui.focus.publish, ui.context, ui.request, ui.pending` anchored on `AttentionFocus` | `test/cognitive-bindings.test.ts:15` | Bindings asserted at boot. |
| Capability-contributed UI panels (`capability.panel` slot) | partial / disconnected | `src/ui/FragmentSlot.tsx:13` `SLOT_IDS`; `:26` `RegisteredFragment`; `:72` `SlotRegistry`; `:73-90` `register`; consumer `src/ui/workbench/CapabilityDetail.tsx:76` | `test/J-CAP-safemode.test.tsx:165,180,250`, `test/ui-bundle-detail.test.tsx:85-88` | Closed panel-descriptor schema (`ViewRef` list/record, text only). **No production caller of `SlotRegistry.register`** (grep finds only tests). The `fragments` prop of `CapabilityDetail` has no source in `App.tsx`. Branch-only growth on `feat/capability-runtime-t4a`. |
| Capability-contributed graphical/semantic representations, renderers, projections, WebMCP tools | described-only | no manifest field for any of these; `capabilityBundles.ts:20-80` schema has none | none | See topic 3. |
| Capability-contributed interactions (contextual actions on material) | described-only / partial | `src/cognitive/focus.ts:56` `actionsFor` (fixed per kind); `:176` `planInvoke` (disconnected) | `cognitive-focus.test.ts` | Action sets are hard-coded per `RefKind`; no manifest or bundle can add one. |
| Human-only gate for settlement and method acceptance | implemented | `src/capabilities/cognitive.ts:294` `if (ctx.runId) throw … settlement is a human act`; `:407` same for `method.accept`; `ambiguousStep.ts:58` (`actor.kind !== "user" \|\| ctx.runId`) | `E2E-cognitive-console`, `J-COG-*` | This is the existing pattern. **Focus does not use it** (topic 2). |
| Server capability policy (agent grants, operator-only list) | implemented | `src/server.ts:270` `GRANTED_CAPABILITIES` (closes `:388`); `:293` includes `ui.focus.publish, ui.context, ui.request, ui.pending`; `:395-414` `OPERATOR_ONLY_POLICY_IDS` (no `ui.*`); `:423-440` rule policy | `J-COG-attention.test.ts:80` | See topic 2. |
| Conversation tool-call grouping | implemented (display only) | `src/ui/App.tsx:2821` `ToolGroup`; `:2971` render of consecutive runs | ui tests | Collapses consecutive tool calls; no semantic typing. |
| Assertion / observation / decision distinction in the transcript | partial | observation receipts `App.tsx:4113-4131`, `observation.status` `:4006`; approval cards `App.tsx:1900-1950`; `SettlementCard.tsx`, `DoneLadder.tsx`, `ReviewCard.tsx` in `src/ui/workbench/` | ui tests | Distinctions exist as separate cards and a RealityTrace receipt ledger, not as a typed message taxonomy. Inference: the transcript itself has no kind field. |
| Composer (elastic, pinned, or resizable) | not found | grep `elastic`, composer resize/pin: no hits in `src/ui` | none | Fixed `composer-card` (`App.tsx:2676`) with attachments, queued/steer, access mode, plan toggle (`:2705-2802`). Mobile composer separate (`src/ui/mobile/mobile.css:48`). |
| Context bar above composer | implemented | `src/ui/workbench/ComposerBar.tsx` (workspace, posture, task chip, focus chip, run status) | ui tests | Shows the resolved referent and level (`ComposerBar.tsx:12,30`). |
| Shell layout and inspector tabs | implemented | `src/ui/App.tsx` (6318 lines); `src/ui/README.md:23-30` three-column grid; right inspector tabs `shell/Inspector.tsx` (generic `InspectorTab`); `App.tsx:6259` Context tab = `CognitiveFrame`; `:2323` Changes = `ReviewPanel`; `:4024` Details = trace | `E2E-ui-shell.test.ts` | Tabs persist to localStorage (`cognate.inspector.v1`). |
| Terminal dock | implemented, lazy | `src/ui/terminal/TerminalPanel.tsx`; `App.tsx:164` `lazy(...)`; deps `@xterm/xterm ^6`, `@xterm/addon-fit ^0.11` (`package.json`) | `E2E-workspace-session-ux` (inferred) | Loads on first open. |
| Browser panel (human vs agent controller, inspect, annotate) | implemented | `src/browser/service.ts:18` `Controller`; `:157-159` `assertController`; `:163` `navigate`; `:192` `evaluate`; `:214` explicit handoff; `src/ui/browser/BrowserPanel.tsx:52-54` controller hint; `:69-72,161-180` inspect mode; `src/browser/annotationMessage.ts` (`AnnotationInput`) | `J-BROWSER-*` (inferred from comments) | Only one controller at a time. Reads allowed for both. Annotation is sent into conversation as fenced page data. Lazy-loaded (`App.tsx:165`). |
| File explorer / code / files tabs | implemented | `src/ui/inspector/FilesTab.tsx`, `CodeView.tsx`, `InspectorExtraTabs.tsx` | not checked | Inspector tabs. |
| Diff viewer / review | implemented | `App.tsx:2323` `ReviewPanel` (split/list/code, wrap, patch copy); line diff `src/agents/harness/types.ts:82` (own code, no diff library) | ui tests | Own implementation. |
| Preview | partial | `src/capabilities/preview.ts` (capability exists); no preview UI component found by name in `src/ui` | not checked | Not verified in depth. |
| Canvas / whiteboard / graph / notebook / Flow / Freeform | not found (except workflow graph) | `src/ui/workbench/WorkflowGraph.tsx` (custom SVG, no graph library; imports `react` + workbench types) | ui tests | No freeform canvas, whiteboard or notebook found. |
| Markdown renderer | implemented (minimal) | `src/ui/markdown.ts` header: "Minimal markdown -> HTML … Deliberately small (no dependency)"; `escapeHtml` at top; used at `App.tsx:2098, 2916, 2986` via `dangerouslySetInnerHTML` | ui tests | No code highlighter, KaTeX, or Mermaid dependency in `package.json`. |
| Code / image / PDF / media renderers | partial | image attachment previews only (`App.tsx:2710-2714`); no PDF or media renderer found | not checked | Inference: no PDF or media viewer exists on main. |
| Chart libraries | not found | `package.json` dependencies: no chart package | none | |
| Design system (Astryx) | partial | `package.json`: `@godspeedai/cognate-ui-astryx 0.12.0`; the only import is `src/server.ts:22` `stylesheetPaths` from `.../styles` | none | Inference: components in `src/ui` are local (`shell/*`, `workbench/*`), not Astryx components. |
| Material identity (material, anchor, placement, route, revision) | not found | grep over `src/ui`, `src/cognitive`, `src/workbench` for material/placement/route/revision: only unrelated hits (`criterion.ts:42` revision = new criterion hash; `focus.ts:114` `materialDeviation` string) | n/a | The identity vocabulary is `SemanticRef`: `REF_KINDS` at `src/cognitive/focus.ts:12` (`case, world, candidate, evidence, affordance, experiment, tool-call, surface, artifact`). |
| `SemanticRef` / `CaseContext` usage | implemented | `src/cognitive/focus.ts` (types, `contextOf`); `src/capabilities/cognitive.ts`; many `src/capabilities/*` and `src/assignments/*` files | tests | Used broadly as the cognitive reference type. |
| `@godspeedai/cognate-artifacts` usage | not found in `src` | `package.json` lists it in a dependency block (line ~71), no `src` import | none | Declared; unused by `src`. |
| Screenshots in repo | implemented (evidence only) | `.agents/reports/ui-production-readiness/evidence/` (386 PNGs; e.g. `.../after/t1a/palette-open.desktop.dark.png`); `src-tauri/icons/*.png` (app icons) | n/a | Evidence for the UI-production-readiness track. |
| Bundler and lazy load | implemented | `package.json` scripts: `bun src/cli.ts start`, `bun test`, `tauri:build`; lazy UI modules `App.tsx:161-165` (`React.lazy`) | n/a | Vite not used; Bun is the bundler/runtime. |

## Topic 1: Semantic surfaces

- **Shape**: `src/cognitive/surface.ts:21-30` `Surface` = `{id, title, intent (inspect|compare|decide|verify|monitor), purpose, blocks, provenance {source, eventPositions?}, relatedCase?, lifetime}`. `Lifetime` is `while-condition | until-settled | session | persistent-if-human-pinned` (`:6`). `surfaceVisible` (`:101`) maps these to live/settled/pinned, but only the test calls it (disconnected).
- **Who creates**: no caller can post a Surface. The only producers are `surfaceFor` (`src/cognitive/focus.ts:138`) for `inspect|timeline|compare` ops, and `composePreflight`/`riskPreflight` (`src/cognitive/preflight.ts:22,50`) for destructive-command previews attached in `agentCoding.ts` (~line 745-750). Inference: an agent shapes a surface only indirectly, through refs and events.
- **Storage**: `cognitive.ts:15,59,63-68`, a module-level array drained by `ui.pending`. Not durable, not tenant-scoped.
- **Rendering**: `CognitiveFrame.tsx` `SurfaceView` validates with `validateSurface` and renders blocks; invalid input shows a rejection message.
- **Validation**: strict. Unknown keys, unknown block types and non-string leaves are rejected (`surface.ts:36-50`). Timeline entries must be in consequential order (`:73`). Table rows must match column width (`:62`).

## Topic 2: Attention and focus (key question)

**Question: can an agent principal or a run change the operator's focus/attention via `ui.request` or another path, and do the caller restrictions reconcile with human-only focus acceptance?**

**Answer: yes. The human-only rule for focus is not enforced on the path that actually moves the console focus.**

Trace:
1. `src/capabilities/cognitive.ts:52-56`: `ui.request` with `op: "focus"` calls `focusStore.set({ref, caseId})`. The handler has **no `ctx.actor` check and no `ctx.runId` check**. Contrast `cognitive.ts:294` and `:407` (`if (ctx.runId) throw …`) and `ambiguousStep.ts:58`.
2. `cognitive.ts:35-38`: `ui.focus.publish` also sets the store with no guard.
3. `src/server.ts:293`: `ui.request`, `ui.pending`, `ui.context`, `ui.focus.publish` are in `GRANTED_CAPABILITIES` (list spans `:270-388`).
4. `src/server.ts:395-414`: `OPERATOR_ONLY_POLICY_IDS` contains **no `ui.*` entry**. Focus is not operator-only.
5. `src/server.ts:434-438`: rule policy allows an `agent` principal to invoke any granted, non-operator capability in the local tenant. So an agent principal passes policy for `ui.request` and `ui.focus.publish`.
6. `src/ui/CognitiveFrame.tsx` `takePending` (around lines 15-19): every 600 ms the page calls `ui.pending` and, if `out.focus.ref` differs from the page's focus, calls `setFocus(out.focus)`. So a server-side focus set by a run **is adopted by the human's console**.

Reachability by channel:
- **LLM tool path**: not reachable by an LLM tool call. `UI_TOOL_DEFS` (`src/agents/agentCoding.ts:246-250`) has only `ui_context, ui_timeline, ui_compare, ui_inspect`. None sets focus. Inference: the design intent ("read-only") holds at the model-tool level.
- **Capability path**: reachable. Any run or capability handler that calls `ctx.invoke("ui.request", {op:"focus", ref})` or `ui.focus.publish` (both policy-granted to agents) sets it. Not verified whether any shipped handler does so; grep finds no such call site apart from `agentCoding.ts:764`, which passes the four read-only names only.
- **Page WebMCP path**: `src/ui/webmcp.ts:32` `ui_focus` calls `backend.request({op:"focus"})`. Any WebMCP host connected to the console page can move focus. The page is the human's own UI, so this is an external agent inside the human's browser, not a run.

Negative tests and gaps:
- `test/J-COG-attention.test.ts:80`: `ui.request {op:"focus", ref:"css:#row-5"}` is asserted to reject. This rejection comes from `parseRef` (`cognitive/focus.ts:17-19`, invalid ref). **It is not an actor or run guard test.** A valid ref from an agent would be accepted.
- `test/J-COG-attention.test.ts:~72`: the test asserts no authoritative event changes on focus. That is true (focus is in memory). It does not test attention ownership.

Workbench-side human-only acceptance (`src/workbench/focus.ts:117,145,161,183,206`) throws `FocusAuthorityError` unless `actorKind === "user"`. **These functions are not wired into any runtime path** (topic table: disconnected). So the human-only rule exists as pure code, but the live focus path does not use it.

Inference: the two focus stores diverge. The cognitive console (`focusStore`, server-side, agent-writable) and the workbench attention (`App.tsx` `focusSelection`, client-side, human-only by construction because no agent path writes it) are separate. The human-only property holds today for workbench attention only because no server path writes it.

Other attention notes:
- `App.tsx:4573-4583` builds `HumanAttention` from `focusSelection` (`selection`) and the bound task (`activeRun`). `keyboardFocus` is never set; `pinned` is `[]`.
- `resolveAttention` (`workbench/focus.ts:42`) filters by workspace (no cross-workspace leak). Snapshots are frozen (`:155`). Referent words (`:170`) resolve through `resolveReferent` (`:184`) and are prepended to steering messages via `withReferent` (`:265`, used at `App.tsx:5227`).
- `src/cognitive/focus.ts:1-4` states "focus never confers authority" and `:82` `contextOf` is read-only. Grep of `ui.context`/`ui.focus.publish` callers confirms no write from `contextOf`.

## Topic 3: Capability system

Can a capability contribute:

- **(a) operations**: yes. `capabilityBundles.ts` registers bundles with `tools` (≤8, JSON-schema inputs; `:20` schema) that become `<capabilityId>.<toolId>` (`capabilityRuntime.ts:143` id mapping). Dispatch via `interpreterFor` (`:135-150`). Built-in operations are bound through `bindCapabilities` (`docs/concepts/capability-model.md` "The chain" section). A bundle-declared tool is a runtime operation, not a UI operation.
- **(b) representations**: partial, and only in the panel slot.
  - Graphical/semantic surfaces: no bundle field. Surfaces are produced only by server-side functions (topic 1).
  - Renderers: none. Markdown is a fixed module (`markdown.ts`).
  - Projections: no bundle field. Projections are events-to-read-model folds in `src/projections` (per capability-model doc).
  - WebMCP: none contributed by bundles. `toolsForFocus` is fixed in `webmcp.ts:29`.
  - **Panel slot**: `FragmentSlot.tsx` defines a closed `PanelPayload` (`title ≤80, summary ≤200, capabilityId, viewRef`), with text-only `ViewRef` (list or record of scalars), a branded `RegisteredFragment` (`:26`), and a per-fragment error boundary. **There is no production registration path.** `SlotRegistry.register` is called only from tests (`test/J-CAP-safemode.test.tsx`, `test/ui-bundle-detail.test.tsx`). So the mechanism is **disconnected**. `feat/capability-runtime-t4a` adds more of it (167 lines in `FragmentSlot.tsx`) and is **branch-only**.
- **(c) interactions** (contextual operations on selected material): **not present.** Action sets are fixed per `RefKind` in `src/cognitive/focus.ts:56` (`actionsFor`), and `planInvoke` (`:176`) is disconnected. No manifest field can add an action. Inference: a bundle cannot contribute a contextual action today.

Shape details:
- **Content-addressed identity**: `bundleStore.ts:34` `versionHashFor` hashes the whole manifest (`:36-37`); versions are immutable directories (`:88`); `verifyVersion` (`:106`).
- **requires / conflicts / complements**: `requirements` are checked against the actor grant and operator root (`capabilityRuntime.ts:405-416`). `conflicts` and `owns` are enforced at activation and commit (`:455-459`, `:490`; `harnessPatches.ts:104-115`). `complements` is **described-only** (schema only, `capabilityBundles.ts:40`).
- **Ownership**: owner `"bundle"` with version (`capabilityBundles.ts` header comment); built-in reserved ids refused at `skill.register`.
- **Lifecycle**: register (`capabilityBundles.ts:100`) → activate under authority (`capabilityRuntime.ts`, activation path) → deactivate (`capability.bundle.deactivate`, `capabilityRuntime.ts:130`) → prune (`bundleStore.ts:123`). Uninstall is operator-only (`ctx.actor.kind !== "user"` check, `capabilityBundles.ts:262` via `authorizeCapabilityOp("uninstall")`).
- **Bundle interpreters**: `interpreterFor` (`capabilityRuntime.ts:135`) with `tools.list`, `skill.load`, and tool dispatch.
- **Payload size**: `BUNDLE_LIMITS` (`bundleStore.ts:15-20`): 512 KiB per file, 5 MiB per bundle, 200 files. Descriptor token budgets (`skillLoader.ts:20`): 400 per capability, 4000 aggregate.
- **Lazy loading**: skill bodies load on demand (`loadSkill`, `skillLoader.ts:160`); descriptors only in the prompt.

**Harness patches versus UI extension (distinct):**
- Harness patches (`src/workbench/harnessPatches.ts`) modify agent **instruction sections** (`conventions, workflow, tooling, style`, `:21`) and **toolset overrides** (`:45`), with limits `:38`. Patches compose (`:141`); toolsets are a single effective list (`:155`). Harness surfaces that are not instruction or toolset are refused (`:8`).
- Gated by `harness.modify` (`capabilityBundles.ts:198-199`).
- **These do not affect the UI.** They are an agent-side extension point.

## Topic 4: UI layout

- `App.tsx` (6318 lines) composes: sidebar; center column (hero, Experts & Teams, Plugins, Workbench, conversation); three-column grid (`src/ui/README.md:23-30`); right inspector with Context (`CognitiveFrame`, `App.tsx:6259`), Changes (`ReviewPanel`, `:2323`), Details (`:4024`).
- Generic inspector: `src/ui/shell/Inspector.tsx` with `InspectorTab` registration.
- Lazy docks: terminal and browser (`App.tsx:164-165`).
- Composer: fixed card (`App.tsx:2676`). Not elastic, not pinned in the sense of a resizable or dockable composer (grep: no hits). Has attachments, queue with Steer and cancel, access mode, plan toggle.
- Context bar above composer: `ComposerBar.tsx` shows workspace, posture, task chip, focus chip, run status.
- Conversation: tool calls collapse into `ToolGroup` (`App.tsx:2821`). Approval cards (`App.tsx:1900-1950`). Observation receipts via RealityTrace (`App.tsx:4006-4131`).
- Browser: `src/browser/service.ts` (one controller at a time; explicit handoff at `:214`; reads allowed to both). `BrowserPanel.tsx` inspects and annotates (`:69-72`, `:161-180`) and posts the annotation as fenced data (`annotationMessage.ts`).
- Terminal: `TerminalPanel.tsx` (xterm).
- Diff: `ReviewPanel` (own split-diff, `App.tsx:2323`).
- No canvas, whiteboard, notebook, freeform graph or Flow view found. `WorkflowGraph.tsx` is a custom SVG workflow view.
- Split panes or role switching: not verified in depth. `ResizeHandle.tsx` exists for sidebar and inspector only (`src/ui/README.md`).

## Topic 5: Material identity

- The reference vocabulary is `SemanticRef` (`src/cognitive/focus.ts:12-21`), kinds `case, world, candidate, evidence, affordance, experiment, tool-call, surface, artifact`. Used across cognitive and capability files.
- Workbench attention identity is `FocusRef {kind, id, workspaceId, label}` with kinds `task, workflow-node, evidence, capability, automation, file, session` (`src/workbench/focus.ts:3-10`). **Two separate ref vocabularies exist** (cognitive `SemanticRef` vs workbench `FocusRef`). See duplications.
- Browser annotation identity: the annotation carries `url`, element `tag`, `role`, and page-derived context (`annotationMessage.ts`). No stable id across sessions found.
- Artifacts: `@godspeedai/cognate-artifacts` is in `package.json` but not imported in `src`. `artifact` is a `SemanticRef` kind only.
- Material, anchor, relation, revision, view, placement, frame, route: **not found** as a unified concept. `criterion.ts:42` uses "revision" for a new criterion hash. `CognitiveFrame` uses `materialDeviation` as a string (`focus.ts:114`).
- Revisions of worlds exist as hashes (`world.ts`, `WorldManifest`, `diffManifests` used in `cognitive/focus.ts`).

## Topic 6: Design system and renderers

- Astryx: `@godspeedai/cognate-ui-astryx 0.12.0` in `package.json`. Only import: `src/server.ts:22` `stylesheetPaths` from `.../styles`. Inference: the console's components are local, and Astryx supplies only stylesheets.
- Markdown: `src/ui/markdown.ts` (minimal, escapes HTML, no dependency).
- Code: `CodeView.tsx` (inspector), no highlighter dependency.
- Images: attachment previews (`App.tsx:2710-2714`). No PDF or media renderer.
- Charts: none. No chart dependency.
- Screenshots: `.agents/reports/ui-production-readiness/evidence/` (386 PNG). `src-tauri/icons/*.png` (app icons).
- Bundler: Bun (`package.json` scripts). Tauri for desktop. Lazy UI modules via `React.lazy` (`App.tsx:161-165`).

## Duplications

1. **Two focus stores**: cognitive `createFocusStore` (`cognitive/focus.ts:37`, server, agent-writable) and workbench attention (`workbench/focus.ts` + `App.tsx:4523`, client, human-only in practice). Both answer "what is the human looking at".
2. **Two ref vocabularies**: `SemanticRef` (`cognitive/focus.ts:12`) and `FocusRef` (`workbench/focus.ts:5`). Different kinds and shapes.
3. **Two human-only guard styles**: run-based (`if (ctx.runId) throw`, `cognitive.ts:294,407`) and actor-based (`actor.kind !== "user"`, `workbench/focus.ts:118`, `ambiguousStep.ts:58`). Focus uses the second style only in unwired code.
4. **Two surface-like grammars**: `Surface` (`cognitive/surface.ts`) and `PanelPayload`/`ViewRef` (`ui/FragmentSlot.tsx`). Both closed, text-only, validated. Different consumers.
5. **Two composers**: desktop `Composer` (`App.tsx:2676`) and mobile (`ui/mobile/MobileApp.tsx`, `mobile.css:48`). Not verified whether they share state.
6. **Two inspector systems**: the generic `shell/Inspector.tsx` and the inspector CSS/tabs in `inspector/*`. Likely intentional. Not verified.

## Open questions

1. Should an agent principal be able to move the console focus (`ui.request` op `focus`, `ui.focus.publish`)? Current code says yes; the design intent in the cognitive README says "focus never confers authority" and the workbench README says focus acceptance is human-only. A guard (`if (ctx.actor.kind !== "user" || ctx.runId)` as in `ambiguousStep.ts:58`) would reconcile them. Decision for the owner.
2. Is `FragmentSlot.register` meant to be called by a bundle activation path? `feat/capability-runtime-t4a` may be the intended wiring. Confirm before relying on the panel slot.
3. Is `keyboardFocus` and `pinned` in `HumanAttention` meant to be populated? Currently dead in the UI.
4. Does `planInvoke` have a planned executor? If so, where? Currently no caller.
5. `surfaceVisible` has no runtime caller. Is `persistent-if-human-pinned` intended to back a pin feature?
6. Does any shipped capability handler call `ui.request {op:"focus"}` or `ui.focus.publish` with `ctx.runId` set? Not found by grep on `origin/main`. Verify on the branches before concluding.
7. `complements` in bundle manifests: declared, never read. Remove or implement.
8. Which unmerged branch is the source of truth for the panel slot and bundle activation: `feat/capability-runtime-t3` (26 commits) or `feat/capability-runtime-t4a` (5 commits, stacked on t3)?
