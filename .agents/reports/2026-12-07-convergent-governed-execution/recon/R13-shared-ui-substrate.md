# R13 - Shared UI substrate recon (read-only)

Date: 2026-12-07. Method: `git fetch --quiet`, then reads from `origin/main` only. No checkout, reset, commit, push or stash.

Heads verified against the brief:
- `~/projects/cognate` origin/main 8b00d6d3
- `~/projects/Horizon` origin/main 3394453 (fetched; brief did not pin a SHA)
- `~/projects/domainforge` origin/main 5e77c68
- `~/projects/godspeed-growth` origin/main 266c542 (fetched; brief did not pin a SHA)
- `~/projects/cognate-workbench` origin/main 6a0eab1 (fetched; brief did not pin a SHA)

Citation convention: `repo:path:line` on the origin/main tree of that repo. "Inference:" marks reasoning beyond what was read. "not found" means the targeted search returned no hits.

---

## 1. Cognate packages as candidate shared substrate

All cognate packages are `@godspeedai/cognate-*` at version **0.13.0** (e.g. `cognate:packages/react/package.json`, `packages/client/package.json`).

| Package | Exports (origin/main) | Declared deps | Consumers (src imports) |
|---|---|---|---|
| `packages/react` (`@godspeedai/cognate-react`) | `CognateProvider`, `useCognate`, `useRun`, `useAgent`, `useSharedState`, `useProjection` (index.tsx:218), `useCapability` (:227), `useRemoteCapability` (:239), `useContinuations` (:308), `useArtifact` (:320), `useConnectionStatus` (:353), `RemoteCapabilityRenderer` type (:24). Peer `react` 19.3.0. | client, events, runtime-api | Workbench: 24 imports (useCognate 20, useProjection 14, useContinuations 2, CognateProvider 1). Horizon: none in src. |
| `packages/ui-astryx` (`@godspeedai/cognate-ui-astryx`) | `CognateShell` (ui-astryx:src/index.tsx:12), `ChatPanel` (:34), `ApprovalCard` (:62), `Approvals` (:79), `ArtifactViewer` (:92), `RunInspector` (:160), `StateInspector` (:173), `stylesheetPaths` (styles.ts:4). Subpath `./styles`. | `@astryxdesign/core` 0.6.3, `@astryxdesign/theme-neutral` 0.6.3, plus client, events, react, runtime-api (workspace) | Workbench: only `stylesheetPaths` via `src/server.ts:22`. Horizon: declared at `package.json:70` (0.12.0), no import in src. |
| `packages/client` | `createClient` (client:src/index.ts:700), `CognateClient` interface (:48), `RunState`, `ThreadSharedState`, `FrontendHandler` (:45), `RemoteCapabilityOfferInput` (:46), `ConnectionStatus` (:13). | events, runtime-api | Horizon: 1 import (`src/adapters/workshop.ts:10`). Workbench: declared, 1 import. |
| `packages/projections` | `ProjectionRunner` (projections:src/index.ts:2), types `Projection`, `ProjectionState`, `ProjectionWrite`, `CatchUpResult` (types.ts:4-25). | events | Workbench: 19 imports (e.g. `src/projections/cognitive.ts`). Horizon: 3 imports (e.g. `src/projections/operational-objects.ts`). |
| `packages/artifacts` | `ArtifactService` (artifacts:src/index.ts:67), `ArtifactRecord` (:13, `sha256:<hex>` content hash at :18), `PutArtifact` (:31), `ReadResult` (:46), `ArtifactAccess` with `scopeId` (:6-8). Content-addressed bytes written before the record (:64). | events, kernel-api | Consumers in src: not verified for either repo. |
| `packages/runtime-api` | `invokeFrontend` (frontend.ts:16), `FRONTEND_CAPABILITY` (frontend.ts:5), `caseContextIssues` (case-context.ts:12), `applyStateUpdate`/`foldState` (state), assignment and rlm exports. Types `CaseContext` (types.ts:14), `RemoteCapabilityOffer` (types.ts:189). | events, kernel-api | Workbench: 79 imports. Horizon: 8 imports. |

Semantic reference shapes (three different things share the name "semantic ref"):
- `SemanticRef` interface: `packages/kernel-api/src/types.ts:11` (`namespace`, `id` as `namespace::name`, `source{uri,digest}`, `projectionVersion`).
- `CaseContext.semanticRef`: `packages/runtime-api/src/types.ts:14-19`, a plain string `namespace::name`, alongside `worldRef` as `world:<name>@sha256:<64 hex>`.
- Horizon surface grammar: `SEMANTIC_REF = /^semantic:[A-Za-z][A-Za-z0-9_.:-]{0,127}$/` at `Horizon:src/ui/surface2/grammar.ts:117`. The prefix `semantic:` is not used by either cognate shape.
- `WORLD_REF = /^world:[a-z0-9-]+@sha256:[0-9a-f]{64}$/` (Horizon `grammar.ts:119`) matches the `CaseContext.worldRef` form. This is the one identifier that agrees.

Surface, panel or block contract in cognate: **not found** as a UI contract. `grep` for `interface|type` names containing Surface, Panel, Block, Representation, Viewer or Attention returned no hits in `packages/`. The only UI-shaped contracts are the React hooks and the ui-astryx components listed above.

Version pins across consumers:
- Horizon `package.json:19-34` and `:43-66` pin all cognate packages at `0.12.0` (react at `:30`, ui-astryx at `:70`).
- Workbench `package.json:19-42` and `:70-84` pin all cognate packages at `0.12.0`.
- Cognate main is `0.13.0`. Both consumers are one minor behind.

Inference: the cognate UI packages are already consumed as a library by Workbench (react, projections, events) but not by Horizon's UI. Horizon consumes the lower layers (events, domainforge, identity, store, runtime-bun) and its UI is self-contained.

---

## 2. Duplicate UI substrate

### Dependencies (root package.json)

| Concern | Horizon (`Horizon:package.json`) | Workbench (`cognate-workbench:package.json`) |
|---|---|---|
| React | `react` / `react-dom` 19.3.1 (`:20-21`), `@types/react` 19.3.0, `@types/react-dom` 19.3.0 | `react` / `react-dom` 19.3.0 (`:23-24`), `@types/react` 19.3.0, `@types/react-dom` 19.2.2 |
| Router | not found | not found |
| State lib | not found in `src` (no zustand, redux, jotai, valtio, swr, react-query imports) | not found in `src` |
| Markdown lib | not found | not found (custom, see below) |
| Syntax highlight | not found | not found |
| Charts | not found (hand-built SVG) | not found |
| Graph/canvas libs (reactflow, xyflow, tldraw, excalidraw, cytoscape, elkjs, mermaid, d3, pixi, three) | not found in `src` | not found in `src` |
| PDF | not found | not found |
| Terminal UI | `@opentui/core` and `@opentui/react` 0.5.12 (`:22-23`); vendored terminal-ui under `src/ui/sequential/vendor/terminal-ui` | `@xterm/xterm` ^6, `@xterm/addon-fit` ^0.11 (`:21-22`); `src/ui/terminal/TerminalPanel.tsx` |
| Schema / validation | `zod` 4.6.7 | `ajv` 8 |
| Other runtime | `@mcp-b/webmcp-polyfill` 6.2.0, `yaml` 2.9.1 (dev) | `@connectrpc/connect` 2.2.0, `@modelcontextprotocol/sdk` 1.32.2, `ssh2` 1.17.0, `gpt-tokenizer` ^4.0.3 |
| Desktop shell | `src-tauri` directory present | `src-tauri`, `@tauri-apps/cli` ^2 (dev) |
| E2E | `playwright-core` 1.63.0 (dev) | `@playwright/test` 1.63.0, `agent-browser` ^0.41.1 (dev) |
| TypeScript | `typescript` ^7.0.2 | `typescript` 7.0.2 |

Both repos are on React 19.3.x but disagree by patch (19.3.1 vs 19.3.0) and on `@types/react-dom` (19.3.0 vs 19.2.2). Cognate `ui-astryx` and `react` declare peer `react` 19.3.0.

### Implementations of the same concern

- **Markdown renderer.** Workbench has its own: `Workbench:src/ui/markdown.ts:16` `renderMarkdown`, 72 lines, header states it is "Deliberately small (no dependency)". Horizon: **not found** (no markdown renderer in `src`). Horizon has a `document` block type (see section 3) whose renderer was not located.
- **Code viewer.** Workbench: `src/ui/inspector/CodeView.tsx:17` (`CodeView`, editable with save and error line). Horizon: **not found**.
- **Layout / split pane.** Not found in either. Grep for Resizable, resizer, split-pane, SplitPane, splitter, allotment, dockview, react-grid, gridstack returned no hits. Workbench layout is CSS in `src/ui/app.css` and `src/ui/workbench/*.css`. Horizon layout is `src/ui/desk/desk.css` and `src/ui/workspace/*` (region model at `src/ui/workspace/model.ts:20`: context, decision, evidence, inspector, lineage, agent).
- **Design tokens.** Workbench: CSS custom properties in `src/ui/app.css` (104 declarations) and per-panel CSS files. Horizon: `src/ui/desk/desk.css` (4 declarations) plus `src/ui/desk/blocks/blocks.css`. Neither uses a token package. Cognate ui-astryx uses `@astryxdesign/core` 0.6.3 with `theme-neutral` 0.6.3 (`packages/ui-astryx/package.json`). Horizon's `src/remote/phone.ts:9-10` carries its own inline palette.
- **Icon set.** Workbench: `src/ui/icons.tsx` with 45 hand-written SVG `export const ...Icon` components. Horizon: inline `<svg>` in `src/ui/desk/Composer.tsx:569`; no shared icon module found. No lucide, phosphor, heroicons or react-icons in either.
- **Charts and graphs.** Horizon: hand-built SVG `Chart` at `src/ui/desk/blocks/viz.tsx:11` and `Graph` at `:68` (with arrow markers). Workbench: hand-built SVG `WorkflowGraph` at `src/ui/workbench/WorkflowGraph.tsx:23` (svg at :114). Both are custom; neither uses a graph library.
- **Canvas.** Workbench: `src/ui/browser/BrowserPanel.tsx:66` paints browser frames to a `<canvas>` from a websocket. Horizon: not found.
- **Surface / block grammar.** Both repos have a closed, strict JSON grammar for agent-generated UI. This is the largest duplication. See section 3.

Inference: Horizon and Workbench each have a complete private stack for markdown, code view, icons, charts and tokens. No shared UI package for these exists in cognate. The only shared UI package is ui-astryx, which Horizon declares but does not import.

---

## 3. Surface grammars (the central duplicate)

Horizon: `horizon.surface/3`, "the single closed surface grammar" (`Horizon:src/ui/surface2/grammar.ts:1-27`, `SURFACE_SCHEMA` at :27). Block vocabulary `BLOCK_TYPES` (grammar.ts:352-368): `metric, callout, table, tree, timeline, graph, chart, compare, media, document, entity, preflight, progress, ask, form` (15). Catalogue in `src/ui/surface2/catalog.ts:23`. Tone enum `neutral|info|success|warning|danger` (grammar.ts:75). Intents `inspect|compare|decide|verify|monitor` (grammar.ts:40). Layout placements include `owner_pinned` and `owner_laid_out` (grammar.ts:48-57).

Workbench: `Surface` in `Workbench:src/cognitive/surface.ts`, "a closed grammar for JIT representation" (surface.ts:1-2), `validateSurface` at :85. Block union (surface.ts:9-16): `callout, entity, table, compare, timeline, preflight, ask` (7). Callout tone enum `info|warn|fail|ok`. Intents `inspect|compare|decide|verify|monitor` (surface.ts:5), identical to Horizon. Lifetimes `while-condition|until-settled|session|persistent-if-human-pinned` (surface.ts:6).

Overlap: 7 block names are shared (`callout, table, compare, timeline, entity, preflight, ask`) with different field shapes. Concrete mismatches:
- Callout tone: Horizon uses `warning`/`danger`/`success`; Workbench uses `warn`/`fail`/`ok`.
- Entity: Horizon `entity` carries `ref` (semantic ref) and `label`; Workbench `entity` carries `label` and `fields: KV[]`.
- Horizon has `preflight` keyed by `operation`; Workbench `preflight` carries `title`, `target`, `command`, `impact: KV[]`.

Horizon's `WORKSPACE_SCHEMA` (`src/ui/workspace/model.ts:19`, `horizon.workspace/1`) and region model are a second layer above the surface grammar. Workbench has no equivalent workspace schema found in `src/cognitive` (not verified beyond the file list).

Horizon also has `src/ui/surface2/panel-blocks.ts`, `binder.ts`, `equivalent.ts`, `project.ts`, `reducer.ts`, `render.ts`. Their roles were not read in detail; they are the GUI, CLI and MCP projections of one grammar (per the header of `grammar.ts`).

Attention: Workbench has a "WebMCP attention projection" (its `src/ui/README.md` line 4-5 and `src/cognitive/focus.ts`, with `surfaceFor` at focus.ts:138). Horizon has WebMCP attention references in `src/app.ts` and `src/ui/desk/Composer.tsx` (grep only; not read).

---

## 4. DomainForge (`~/projects/domainforge`, origin/main 5e77c68)

Progressive formalization (exploratory material to `.sea` model):
- Not found: a prose or exploratory-to-`.sea` ingestion path. Inference caveat: a grep for `exploratory|informal|prose|from_text|extract` matched only file names in `domainforge-core/src` (e.g. `kg_import.rs`, `formatter/printer.rs`). I did not open those hits, so "not found" applies to a direct ingestion feature only.
- Closest ingestion: Turtle/RDF import (`domainforge-core/src/cli/import.rs` uses `import_kg_turtle`; `kg_import.rs` header at line 1-8, SHACL shapes behind feature flag).
- Grammar and parser exist (`docs/reference/grammar-spec.md`, `docs/subsystems/parser-grammar.md`; 64 `.sea` files in tree).

Projections to diagrams:
- CALM export: `domainforge-core/src/calm/export.rs:252` `pub fn export(graph: &Graph)`; TypeScript binding `domainforge-core/src/typescript/graph.rs:447` `export_calm`. Round-trip tests `tests/calm_round_trip_tests.rs`.
- Mermaid: **not found** (grep over `domainforge-core/src` returned no hits).
- Graph JSON: `Graph` derives Serialize/Deserialize (`domainforge-core/src/graph/mod.rs:17`, `:25`). Explicit graph-JSON export function: not found beyond serde.
- Other projections: 22 directories under `domainforge-core/src/projection/` (alloy, archimate, asyncapi, baml, bpmn, cedar, cell, cloudevents, cmmn, dagger, devbox, dspy, gauge, lean, openshell, otel, rdf, rego, tla, zenml, domain, ai_learning). `lean/mod.rs:1-6` documents a Lean 4 Lake package output. `cell/mod.rs:1-5` projects `.sea` to a `cell.lock`.
- RDF export: `domainforge-core/src/kg.rs:1886` `export_rdf`; SBVR: `sbvr.rs:645` `export_sbvr`.

Canvas, visual model or LSP-like API:
- Not found inside `domainforge-core`. The LSP is a separate repo: `~/projects/domainforge-lsp` (local origin/main `062011b`, which is not the DomainForge pin; not verified as the version DomainForge depends on). It contains `src/code_actions.rs`, `src/capabilities.rs`, `src/backend.rs`, `src/ast_json.rs`.
- Inference: a UI could consume the LSP for diagnostics and code actions, but no canvas or graph-editing API was found in either repo.

Model diff and governed revision:
- Semantic pack diff: `domainforge-core/src/semantic_pack/diff.rs:44` `diff_packs(old, new) -> PackDiff`, exposed through the Python, TypeScript and WASM bindings (`python/semantic_pack.rs:577`, `typescript/semantic_pack.rs:414`, `wasm/semantic_pack.rs:412`).
- Concept change and migration policy: `domainforge-core/src/primitives/concept_change.rs:77` `migration_policy()`.
- World identity: `application/world.rs:472` `canonical_world_ref`, `:466` `verify_world_ref_json`, `:173` digest. This is the `world:<name>@sha256:` identity used by Cognate's `CaseContext`.
- Inference: pack diff plus world-ref digests are the substrate for model-diff and governed revision. No UI-facing revision workflow was found.

---

## 5. CognitiveOS canon (`~/projects/godspeed-growth`, origin/main 266c542)

Files: `world/cognitive_os_manifesto_v17.md` (1367 lines), and `new_world/` (README.md, The_Representational_Genesis_v0.2.md, cognitive-os.md, glossary.md, representational-settlement.md, cybernetic-development.md, "Purposeful Case Navigation and the Observer–Case–Settlement Model.md", semantic-projection.md, and others).

Definitions (short, with locations):

- **Representational transformation.** Not found as a literal term. Closest:
  - Glossary "Work archetype" at `new_world/glossary.md:116`: "recurring representational-transformation motions".
  - Manifesto `world/cognitive_os_manifesto_v17.md:159` "A representation is the structure through which an observer renders a situation navigable: what it distinguishes, how those distinctions relate, and what transformations they make thinkable."
  - Genesis `new_world/The_Representational_Genesis_v0.2.md:44-52`: Distinction, Direction, Payment, Evidence, Settlement, Affordance.
- **Representation (glossary).** `new_world/glossary.md:23`: "The observable state through which an observer perceives, reasons, communicates, and acts."
- **Representational settlement.** `new_world/glossary.md:24` and `new_world/representational-settlement.md:102`: "the process by which a representation is transformed, through role-shaped human-agent control loops, into an artifact that produces consequences, generates evidence, and becomes available for future cognition, operation, governance, or valuation."
- **Attention.** Manifesto: `:32` "limited attention"; `:279` "Steering attention | the scarce judgment of the observer holding authority". Genesis `:127` "S0C — Activated attention ... Context defines the local field; attention weights it." Glossary `:50` "Attention efficiency" (reduction in orchestration load relative to baseline). No standalone formal definition found in the manifesto.
- **Intention.** `new_world/Purposeful Case Navigation and the Observer–Case–Settlement Model.md:355-357`: "An intention is a versioned evaluative contract: i_t ∈ I_C." Revision creates a new version (:387).
- **Representational economy.** Literal phrase: **not found**. Closest:
  - Manifesto `:207` "Forming, holding, communicating, and maintaining a representation costs something".
  - `:209` "a more complete representation can be a worse move ... representational overpayment".
  - `:211` "Minimum sufficient representation. The optimization target is the cheapest representation that still exposes at least one governed, payable, settleable move."
  - `:227-246` (6.6) "Reality finances the next representation."
  - Glossary `:113` "Constraint via template".
- **Developmental orientation.** Literal phrase: **not found**. Closest: Genesis title `:3` "A Developmental-Cybernetic Foundation"; Purposeful `:1133` "Developmental memory" (consequence-sensitive trace); Glossary `:34` "Better problem" (terminal state of every loop).
- **Affordance.** Glossary `:47`: "A path that is visible, reachable, payable, governable, and settleable — all five." Manifesto `:247-257` lists seven conditions (visible, reachable, authorized, payable, executable, recoverable, settleable).
- **Possibility vs affordance.** Manifesto `:260`: "A destination with no path satisfying all seven is a possibility, not an affordance. Possibilities are not spendable." `:758`: "A destination with no spendable path is not an affordance." `:1365`: "The next move is not the most impressive destination. It is the next affordable, governable, recoverable, settleable act."
- **Direction.** Manifesto `:91-93` "A direction is what selects pressure." Genesis `:44`.
- **Horizon.** Manifesto `:73-76`: "The horizon is not the space of possibilities." Glossary `:46`.

Guidance on interface and representation (what would change interface design):

1. Manifesto `:161` "Representation determines visibility, not reality. Changing a representation changes which candidates are generated and what they cost." Interface choice is a representation choice that changes what is affordable.
2. Manifesto `:260` "visible is representation-relative and is the gate most often missed. Development expands the horizon primarily by moving paths across visible and executable." An interface that does not surface a path makes it not an affordance, regardless of its feasibility.
3. Manifesto `:209-211` representational overpayment and minimum sufficient representation. Interfaces should expose the cheapest representation that exposes one payable, settleable next move, not a complete view.
4. Genesis `:285-298` steering: "Context controls visibility. Attention controls salience. Distinctions control what can be represented. ... Schemas control what can be expressed. Interfaces control what can be attempted." Directly supports treating the surface grammar as a control mechanism.
5. Genesis `:372` "A consequential distinction creates a control surface."
6. Glossary `:113` "Constraint via template": hand the agent mandatory fields, not prose. Matches both repos' closed grammars.
7. Cognitive-OS `new_world/cognitive-os.md:53` "it does not ask for the most impressive destination."
8. Manifesto `:247-257` affordance conjunction, including `payable` evaluated per currency (steering attention, compute, etc., manifesto `:279-291`). Interfaces should show payment in each currency separately; a single aggregated score conflicts with `:291` "there is no stable exchange rate".

Changes to interface design implied by the canon (Inference):
- A proposed next move must show visible, reachable, payable, governable, executable, recoverable and settleable status. This maps to the existing `preflight` block in both grammars.
- Surfaces should favour minimum sufficient representation over complete dashboards.
- Destinations (goals, roadmaps) should not render as actionable items unless a path is shown.

---

## Summary of findings for the convergence design

1. **Shared substrate that exists:** `cognate-react` hooks (used by Workbench), `cognate-client`, `cognate-projections`, `cognate-artifacts` (content-addressed, scopeId), `runtime-api` (`CaseContext`, `RemoteCapabilityOffer`, `invokeFrontend`), `cognate-ui-astryx` (declared by both, imported only for CSS by Workbench).
2. **Duplicate UI substrate:** markdown, code view, icons, charts/graph SVG, tokens, and two closed surface grammars with 7 overlapping block names and incompatible field shapes.
3. **Dependency pins:** both consumers pin cognate 0.12.0 (main 0.13.0); React 19.3.1 vs 19.3.0; `@types/react-dom` 19.3.0 vs 19.2.2.
4. **Three meanings of "semantic ref"** need reconciling before a shared surface contract: `SemanticRef` object (kernel-api), `namespace::name` string (runtime-api), `semantic:` prefixed string (Horizon grammar).
5. **DomainForge:** CALM, RDF, SBVR, Lean, BPMN and others are projectable; semantic-pack diff and world-ref digests exist; mermaid, a canvas, and prose-to-`.sea` ingestion were not found. LSP lives in a separate repo.
6. **Canon:** "representational economy" and "developmental orientation" are not literal terms; the closest definitions are cited above. The strongest interface guidance is `visible` as the representation-relative gate and "Interfaces control what can be attempted" (Genesis `:298`).

Not verified: consumers of `cognate-artifacts` and `cognate-ui-astryx` in Horizon; Horizon `surface2/render.ts` and `panel-blocks.ts` internals; Workbench `src/cognitive/focus.ts` WebMCP attention path; the Horizon `document` block renderer.
