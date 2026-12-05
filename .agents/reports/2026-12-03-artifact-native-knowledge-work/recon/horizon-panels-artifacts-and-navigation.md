# Recon: Horizon panels, artifacts, and navigation (artifact-native knowledge work)

Date: 2026-12-03. Read-only reconnaissance. All anchors are absolute paths. Default tree is the
integration worktree `/home/sprime01/projects/_wt/cog-os/horizon-int` (abbreviated `$H` below only in
prose; all citations spell the path out or use `$H` defined here). Paths under
`/home/sprime01/projects/Horizon` are main and are marked `main:`.

## 1. Baseline inspected

- main: `/home/sprime01/projects/Horizon` @ `cdf8066` (branch `main`, 2026-11-27) [VERIFIED: `git rev-parse`].
- integration: `/home/sprime01/projects/_wt/cog-os/horizon-int` @ `14be523` (branch `integration/cognitiveos-108`, 2026-11-23) [VERIFIED].
- Integration is 3 ahead of main: `18b27d1` (docs glossary, earlier revision), `de33473` (feat(workshop): forward a CEP caseContext with provenance on handoff, #119), `14be523` (chore(checkpoint): preserve incomplete Cognate alignment — bumps @godspeedai/* to 0.11.0).
- Main is 1 ahead of integration: `cdf8066` "docs(domain): consolidate approved GodSpeed vocabulary (#60)" — docs-only (see Q9).
- Other worktrees seen via `git worktree list`: `119-horizon-handoff` @ de33473, `t1b-horizon` @ 14be523, `t2-horizon` @ 14be523, `gsr-heads/horizon` @ 4242d31, an approval-test checkout @ 3a71fd2. Not needed; not inspected further.
- Orientation docs read: `$H/AGENTS.md` (12,003 bytes; "Be Honest"; README is aspirational, source defines reality), `main:AGENTS.md` (same file). No CLAUDE.md in Horizon.
- Constraints honored: no graft, no builds, no writes outside the output file.

## 2. Inventory (top-level `src/`, integration @ 14be523)

Total `src/` = 41,032 LOC over ~230 files. Total `test/` = 33,038 LOC over ~270 files.

| Directory/file | LOC | Purpose |
| --- | --- | --- |
| `src/app.ts` | 3,983 | The whole HTTP application: every route, the agent door, panel command FIFO, handoff, decide, remote wiring. Single file. |
| `src/adapters/` | 3,917 | Outbound clients: workshop (Cognate Workbench), sea-forge-case (SFWP case keeper over Unix socket), realitytrace (economics/obligation), context-kernel, settlement, navigation, FDE read adapters, redact, request-id. |
| `src/capabilities/` | 4,095 | Durable record capabilities: panel-records, panel-answers, question-rules, conversation, notes, workspace-records, decisions, handoff, pending-*, navigation-*, labels, lessons, refusals, desk-lock/migrations/requests, capacity-ledger. |
| `src/ui/` | 16,083 | `desk/` (React desk: views, blocks drawers, panels-model, webmcp), `surface2/` (closed surface grammar, binder, reducer, projection, renderers), `workspace/` (legacy server-rendered pages: compare, model, inspect), `sequential/` (OpenTUI terminal), vendored terminal-ui. |
| `src/remote/` | 3,748 | Phone remote control: pairing, enrollment, webauthn, sessions, CBOR, its own server/panel with its own CSP. |
| `src/contracts/identity/` | 2,651 | Horizon identity contract enforcement against the pinned `contracts/identity/v1/` bundle (operations catalog, params, policy, records). |
| `src/domain/` | 2,845 | Pure domain: frame, navigation (affordance assessment), intent, expectation (verifier templates), note, approval-inbox, debugger, payment, operational. |
| `src/desk/` | 292 | Pairing (one-time code → session cookie) and agent-keys (agent registry `agents.json`, SHA-256 key hashes). |
| `src/agents/` | 292 | Cognate agent definitions: `navigation-commit.ts` (governed commit run), health. |
| `src/config/` | 879 | horizon.toml loading, setup presets, types. |
| `src/runtime/` | 488 | Store open (`create.ts` incl. read-only DurableStore mirror), resource root, required-cognate. |
| `src/settlement/` | 424 | Obligation flow (verifier artifacts, digests), settle-awaiting-closure, snapshot. |
| `src/projections/` | 259 | Operational-objects and navigation-context projections over the store. |
| `src/economics/` | 541 | Cost readout from RealityTrace. |
| `src/verifiers/` | 101 | Intent-recorded verifier. |
| `src/main.ts` | 164 | CLI verbs: serve, frame, surface, schema, act, confirm, mcp. |
| `src/desktop.ts` | 87 | `horizon serve` data/resource resolution; desktop sidecar mode. |
| `src-tauri/` | (Rust) | Tauri desktop shell IS present on this branch (supervisor + bundling; `tauri.conf.json` version 0.1.2). The "Tauri removed" note in sea-rs AGENTS.md applies to sea-rs's workbench, not Horizon. |
| `connectors/github/` | small | GitHub connector (mapping, tests `github-connector.test.ts`, `connector-hardening.test.ts`). |

Key single files: `src/ui/surface2/grammar.ts` 885; `src/ui/workspace/model.ts` 904; `src/ui/desk/model.ts` 395; `src/capabilities/panel-answers.ts` 581; `src/capabilities/panel-records.ts` 282; `src/ui/desk/panels-model.ts` 364; `src/adapters/workshop.ts` 269; `src/ui/surface2/binder.ts` 248.

## 3. Findings by question

### Q1. Panels and the surface system

**Two distinct "panel" systems plus a grammar.** Horizon has (a) an agent *panel board* (cards in the conversation) with its own reducer, persistence, and agent door; (b) the closed *surface grammar* (`horizon.surface/3`) that defines the block vocabulary both the board and the standalone surface routes consume; (c) the word "panel" also names two unrelated UI pieces: the debugger `InspectPanel` (`$H/src/ui/desk/Answers.tsx:130-170`) and the phone-remote desktop panel (`$H/src/remote/panel.ts`).

**Panel vocabulary (kinds).**
- Block types (15, closed): `metric, callout, table, tree, timeline, graph, chart, compare, media, document, entity, preflight, progress, ask, form` — defined `$H/src/ui/surface2/grammar.ts:352-368`; zod schemas per type at `grammar.ts:410-643`; closed discriminated union `SurfaceBlock` at `grammar.ts:646-662`. Adding a 16th is a schema revision, not a runtime extension point (`grammar.ts:347-351`).
- Agent panel-card items (display shapes): `text | rows | question | unavailable` — `$H/src/ui/surface2/panel-blocks.ts:20-77`, mapped from grammar blocks by `itemOf` (`panel-blocks.ts:135-146`); anything not drawable degrades to `unavailable`.
- Question input kinds (4, closed): `select, confirm, multiselect, text` — `grammar.ts:572-574`; 2–8 options for select kinds, none for confirm/text (`grammar.ts:773-781`); text answers capped at 500 chars (`grammar.ts:574`).
- [VERIFIED] schema validation: `parseSurface` (`grammar.ts:881-885`) — strict zod, no coercion, markup (`<`/`>`) refused in display text (`grammar.ts:148-161`). Versioned `horizon.surface/3` with `/2` read-compat (`grammar.ts:27-29`).

**How an agent creates a panel.** [VERIFIED end to end at HTTP level] `POST /agent/panels` with one JSON op and `Authorization: Bearer <agent key>`; the door is `$H/src/app.ts:2574-2680` (route mounted `app.ts:3323`). Allowed tools: `show_surface, ask_human, arrange, annotate, read_responses, ask.withdraw, answer.route` (`app.ts:2573`; op union `$H/src/ui/desk/panels-model.ts:48-57`). Identity = the key only; body actor fields refused (`app.ts:2610-2615`); page agents (browser WebMCP) refused at the door (`app.ts:2590`, test `desk-agent-door.test.tsx:44-46`). Key ownership from `$H/src/desk/agent-keys.ts` (default key + `agents.json` registry of SHA-256 hashes, `agent-keys.ts:60-79`). Panels are capped at 8 open (`panels-model.ts:9`); admission evicts the oldest unpinned panel with no open ask, else refuses (`panels-model.ts:167-175`). Discovery catalogue `GET /agent/panels/catalogue` returns schema + per-block usage guide (`app.ts:2592`, `$H/src/ui/surface2/catalog.ts:23-116`).

**How updates are applied.** [VERIFIED] `show_surface` with an existing id is a *merge update*: keeps position and pinned state; question blocks are never removed by a put (retained, `panels-model.ts:241-246`); a question id keeps its first wording/options/input/target forever — a changed re-put is refused (`SAME_ID_OTHER_WORDS`, `panels-model.ts:112,221`); a question another agent owns cannot be dropped (`panels-model.ts:227-231`); duplicate block ids refuse the whole put (`panels-model.ts:207`). Non-question blocks are replaced wholesale. `annotate` appends a note (max 20, never displaces, `panels-model.ts:273-284`). Every change runs through one FIFO queue (`app.ts:2223-2229`) and one versioned commit.

**Persistence.** [VERIFIED] DurableStore record collections in the single SQLite store: `horizon-panels` keyed `panel:<scope>:<panel_id>`, board list `horizon-desk-board` keyed `board:<scope>` (`$H/src/capabilities/panel-records.ts:17-19`); per-answer records `horizon-panel-answers` keyed `answer:<scope>:<panel>:<n>` (`$H/src/capabilities/panel-answers.ts:21`, id builder `panel-answers.ts:~57`); agreed-answer fingerprints `horizon-agreed-answers` (`panel-answers.ts:354`). Scope = JSON `[tenant, operator]` (`panel-records.ts:43-45`). Closed/removed/evicted panels leave only the visible list; the record stays (`panel-records.ts:9`). Restart survival is tested: words/owner/deferred history survive; an unchanged re-put reopens a closed panel and restores answers (`$H/test/desk-durable-panels.test.ts:52-124`). Question state is stored exactly once — on the answer record if any, else on the panel block (`panel-records.ts:1-9`, `questionBlockFor` `panel-records.ts:78-100`). Versioned migrations gate all panel writes until run (`app.ts:2273-2281`).

**Rendering.** [VERIFIED] `PanelCard` (`$H/src/ui/desk/Panels.tsx:93-177`) is drawn inline in the conversation row that carried the put (`$H/src/ui/desk/Conversation.tsx:268`); a card with no open question and unpinned folds to title+summary (`Panels.tsx:155-169`). Blocks render through a dispatch table keyed on the grammar's 15 types; a missing drawer is a compile/test error (`$H/src/ui/desk/blocks/index.tsx:24-55`); drawers in `blocks/read.tsx`, `blocks/data.tsx`, `blocks/viz.tsx` (chart/graph as inline SVG, media), `blocks/ask.tsx` (Question, Form). Each block sits in a `BlockGuard` error boundary (`blocks/guard.tsx:16-24`). Text is always built as page elements, never markup; agent-supplied values get a "from the agent" tag (`blocks/shared.tsx:12-42`).

**Direct manipulation (human ops).** [VERIFIED] `human.answer` (Answer / Not yet / Skip buttons + optional 600-char note to the agent; version+owner_rev optimistic concurrency, `panels-model.ts:147-152,345-363`), `human.pin`/`human.close` (`panels-model.ts:336-339`), `human.open` from a template (`panels-model.ts:340-344`), `human.stop_waiting` (desk route, `app.ts` panel op dispatch ~2752), and Reassign owner (`moveQuestion`, `panels-model.ts:327-329`; HTTP `/desk/panels/op` op `human.reassign` per `$H/src/capabilities/panel-answers.ts` `planReassign`). Client wiring: `$H/src/ui/desk/client/main.tsx:437-478`. There is **no** human reorder of blocks (pin is the only ordering lever), **no** human inline editing of agent panel content — humans answer, defer, cancel, pin, close, reassign; they cannot rewrite an agent's card.

**Do human edits flow back to the agent?** [VERIFIED for answers; PARTIAL for closure] Yes for answers: `human.answer` writes an answer record; the agent reads them with `read_responses` or `GET /agent/panels/answers`, which returns unreplied answers filtered to `owner_key === keyId` — only the asking agent (or a reassign target) sees them (`$H/src/app.ts:2434`, `panel-answers.ts` `readAnswerRows`; isolation tested over real HTTP in `$H/test/desk-agent-own-answers.test.ts:31-62`). The intended closure is `answer.route` (agent says where the answer went, `routed_as` ≥6 words, `panels-model.ts:296-305`; only thing that closes an answer, `$H/src/capabilities/panel-answers.ts:1-9`). **Where it stops:** at this freeze the identity catalog refuses `answer.route` and `ask.withdraw` on the HTTP door (403, R5-01) — the rules are implemented and pass in-process (`desk-agent-door.test.tsx:114-132`: door→403, `agentInProcess`→200), so the full loop "human answers → agent reads → agent reports where it went" is not live through the door; the UI shows "Waiting for the agent to say where it went" indefinitely (`$H/src/ui/desk/blocks/ask.tsx:50-56`).

**Parallel system: the standalone surface routes.** [VERIFIED, PARTIAL wiring] `GET /surface` renders a `SurfaceV2` document (HTML/text/JSON by Accept), `GET /surface/schema` publishes the vocabulary, `POST /surface/intent` commits an operation (`$H/src/app.ts:3398-3452`). The surface document is composed from the navigation frame and bound by the deterministic binder (`$H/src/ui/surface2/binder.ts:138-180+`; file roots below in Q5), reduced by role (`$H/src/ui/surface2/reducer.ts:122-190`: owner blocks keep order, agent blocks append after, agent-consequential actions demoted to proposals), projected (`project.ts`), and committed through `commitSurfaceIntent` (`app.ts:1226-1278`) → `commitNavigationIntent` → governed Cognate run (`$H/src/agents/navigation-commit.ts:24-101`). This system does **not** persist as re-readable panels; it is a projection of the current frame. The desk cards and the surface routes share the grammar but not the storage.

### Q2. Artifacts as distinct from panels

**Absent.** There is no concept named "artifact" as a user-visible deliverable (no static-html bundles, no generated apps, no canvases, no document objects, no bundle registry). Searches run (all zero relevant hits in `src/`, `src-tauri/`, `connectors/`, `contracts/`):
- `rg -n -i "artifact|static-html|iframe|postMessage|execSpawn|Content-Security-Policy|sandbox|workflow|canvas|generated.?app|bundle"` over those trees.
- `rg -n "localStorage|indexedDB|sessionStorage"`, `rg -n "evidence/|/files|/media|/asset|serveFile"` over `src/app.ts`.
The only "artifact" senses found:
1. Identity-contract prose: the *owner's artifact* = a SEA-Forge-signed record/entitlement document Horizon verifies (`$H/src/contracts/identity/records.ts:119,167,318-329`; `$H/contracts/identity/v1/external-interfaces.json:511-513`). Not a UI artifact.
2. Settlement verifier artifacts: sha256-pinned executable files for read-only verifier runs (`$H/src/domain/expectation.ts:45-110`; digest check `$H/src/settlement/obligation.ts:71-94`). Not user-facing.
3. A static design mock `docs/design/reference/godspeed_terminal_v3.html` (contains `artifact-card` CSS and `postMessage`-era patterns) — documentation only, not shipped code.
4. Tauri/CI release bundles (`src-tauri/tauri.conf.json`, `docs/desktop.md`) — app packaging.

**iframe: explicitly banned.** The grammar's own header: "`iframe`, `script` and a developer-defined component are not reachable states" (`$H/src/ui/surface2/grammar.ts:16-19`; reiterated `$H/src/ui/surface2/EGM.md:60`). No `<iframe>` anywhere in `src/`. **postMessage: absent** from `src/` (only the docs mock). **execSpawn: absent**; the only process spawn is `Bun.spawn([realitytraceBin, "ledger", "export", ...])` in `$H/src/adapters/settlement.ts:152` and the obligation verifier launcher (`src/settlement/obligation.ts:171+`). **Bundle registration, size/file-count limits, app descriptor (static-html/workflow/skill), rendering frames, CSP-for-frames:** none exist. CSP exists only for Horizon's own pages: desk `DESK_CSP` = `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'` (`$H/src/app.ts:2214`), and the remote phone server `default-src 'none'; frame-ancestors 'none'; ...` (`$H/src/remote/server.ts:162`). The nearest thing to "agent references a file" is the `media`/`document` block with `file:` source expressions (see Q5) — and the desk cannot actually display media: `PanelCard` wires `mediaUrl: () => null` (`$H/src/ui/desk/Panels.tsx:115`) and no route serves file content, so media always renders "not shown here" (`$H/src/ui/desk/blocks/viz.tsx:137-160`).

### Q3. Navigation and discovery surfaces

**Desk views** [VERIFIED]: five fixed views — `today, conversation, explore, decide, work` — defined `$H/src/ui/desk/model.ts:14-21`, rendered by `$H/src/ui/desk/Desk.tsx:141-147`. 
- **Explore** (`$H/src/ui/desk/views/Explore.tsx`): one searchable place for notes, cases, days, tags, and the Records link (`/workspace/compare`). Cases come from `DeskState.cases`; empty states tell the user which source is disconnected.
- **Today** (`views/Today.tsx`): the day's notes + activity in time order, pinned items, onboarding steps, moves.
- **Work** (`views/Work.tsx`): problems first (contradicted records), comparison form (source/repo/day/only-contradicted), running cases with "Start it" for waiting steps, cost.
- **Decide** (`views/Decide.tsx`): decision cards oldest first, held cards, next-decision panel.
- **Conversation** (`views/Conversation.tsx`): stored rows; agent panel cards inline; waiting-move cards (Preview/Discard).

**Routes.** [VERIFIED] `GET /desk` serves the desk shell (`app.ts:3453`); **`GET /workspace` and `GET /workspace/approvals` serve the same desk page** (`app.ts:3515-3518`, comment "The desk is the workspace"). The client maps legacy paths to views: `/workspace/approvals`→decide, `/workspace/economics`→work (`$H/src/ui/desk/client/main.tsx:110-114`). There is **no `/desk` rename pending in code** — `/workspace` (root) already renders the desk; the remaining `/workspace/*` routes are specific pages/routes (compare `app.ts:3574`, label `3581`, presenting `3608`, export `3614`, inspect `3638`, intent `3667`, case `3717`, onboarding `3725-3729`, remote `3733-3782`). A "planned rename to /desk" exists only in the sense that the desk replaced the old workspace page; the URL `/workspace` is still the primary advertised address (`src/main.ts` prints "workspace <url>" at startup).

**Entities and storage.**
- **Horizon's own cases**: records in `horizon-cases` (`$H/src/capabilities/workspace-records.ts:10`, `openCase` at 39-57, `latestCase` 60-68) — `{case_ref: "case:<uuid>", purpose ≤200 chars, opened_at, operator, tenant}`.
- **Case-keeper cases** (SEA-Forge SFWP): read through `$H/src/adapters/sea-forge-case.ts` (typed ok/stale/refused/unreachable outcomes; preview digests as `RecordDigest[]`); surfaced in `DeskState.cases` with `source: "horizon" | "case keeper"` and state words (`$H/src/ui/desk/model.ts:48-56`; `caseItems` in `$H/src/ui/desk/work-build.ts`).
- **Case View (`DerivedCase`)**: a derived purpose-relative view (`$H/src/domain/navigation.ts`, documented `main:docs/glossary-implementation.md:46-49`). Carries the Horizon Closure Pin; Horizon does not mint the DomainForge World Reference.
- **Managed Case**: appears only as a SEA-Forge concept in `main:docs/glossary.md:67` ("A SEA-Forge Managed Case has a separate lifecycle and authority"). No Horizon code implements it. [SPEC in Horizon; owned by SEA-Forge]
- **Local Change Case**: absent — searched `rg -n -i "local change|managed case"` over src + glossaries; no hits beyond the glossary line above. [SPEC only, and only in a linked external glossary]

**Rediscovery of earlier agent output.** [VERIFIED, panels+notes only] An agent's panels persist in `horizon-panels` and reappear after restart (`desk-durable-panels.test.ts`); answered questions retain `routed_as` and echo lines on the card (`Panels.tsx:55-64`). Cases are listed in Explore/Work and the Quick menu (`Desk.tsx:76-115` lists cases/days/tags); notes are searchable via Find (`/desk/search`, `app.ts:3464-3487`). Conversation rows keep the last 200 per operator (`$H/src/capabilities/conversation.ts:26-31`). **What is NOT rediscoverable:** an agent's *work products* living in the workshop — Horizon only stores the assignment id (`assign:<case>:<step>`); there is no view of workshop-side results beyond the case keeper's step states. And since artifacts don't exist (Q2), there is no artifact gallery/history anywhere.

### Q4. CaseContext, assertedBy, worldCorroboration, traceparent, workshop handoff

[VERIFIED on integration only — this is commit `de33473`, absent from main]
- `deriveCaseHandoff` (`$H/src/adapters/workshop.ts:199-225`) builds a Cognate `CaseContext {worldRef, semanticRef, caseId, planItemId, role, kind: evaluated|exploratory, episodeRef?, assignmentId?, expectationRefs?, executorProvenance?}`, validates the CEP world grammar `world:<name>@sha256:<64hex>` (`workshop.ts:155`), refuses a local Execution State Digest in that slot (`workshop.ts:202`), requires `episodeRef` for evaluated work (`workshop.ts:205`), and validates `semanticRef` as `namespace::name`, `episodeRef`, `assignmentId`, `expectationRefs` grammars (`workshop.ts:156-159,208-213`).
- `assertedBy` is carried verbatim (never a refusal trigger by content, `workshop.ts:206`); `worldCorroboration` is `"verified"` only when Horizon actually compared `worldRef` with its configured pin at boot (`$H/src/app.ts:3172` `registryChecked: world.worldRef === loaded.config.world_ref`), else `"asserted"` (`workshop.ts:224`).
- Transport: `assign()` invokes `expert.converse` on the workshop with `{id, requestId, expertId, workspaceId, message, caseContext, assertedBy, worldCorroboration, caseStepCorrelation}` (`$H/src/adapters/workshop.ts:250-269`). `caseStepCorrelation = assign:<caseId>:<stepId>` — no iteration/attempt/episode identity (`main:docs/glossary-implementation.md` world-identity table).
- **Only wired on the exploratory path**: the sole production caller is the desk handoff (`$H/src/app.ts:3165-3184`) with hardcoded `semanticRef: "horizon.interaction::CaseRecord"`, `role: "executor"`, `kind: "exploratory"`. The evaluated path (episodeRef) is implemented and unit-tested (`$H/test/workshop-case-handoff.test.ts:75-91`) but no caller supplies `kind: "evaluated"` — [PARTIAL: the chain stops at the handoff site].
- **Where context drops at the desk→workbench boundary**: the call is one-way. Horizon keeps only `assignmentId`; agent replies, questions and results live in the workshop and never return into Horizon's store or panels with context attached. There is no reverse channel, no traceparent: `rg -n -i "traceparent|tracestate"` over `src/` and `test/` → zero hits [VERIFIED absent]. A handoff without context is unchanged and allowed (`workshop.ts` `AssignRequest.caseContext?`; test `workshop-case-handoff.test.ts:119+`).
- Access control: workshop key file must be mode 0600 (`workshop.ts:28-36`); key never logged/exported (`workshop.ts:1-8`); failures classified without echoing secrets (`workshopFailure`, `workshop.ts:116-137`).

### Q5. File and project access

**No, an agent cannot read or write project files through Horizon.** [VERIFIED]
- The agent door exposes no filesystem tool; the agent-visible desk view is a redacted projection: case titles, step names, open decision/question ids, counts, its own proposals, and only notes the human marked `shared_with_agents` (`$H/src/ui/desk/agent-view.ts:1-80`, `WITHHELD_WORDS` line 13).
- The only file read in the codebase for content is the **binder** (`$H/src/ui/surface2/binder.ts:179+` `bindFile`): `file:` source expressions are restricted to `FILE_ROOTS = ["evidence","specs","plans","ui-model","sea","prereg"]` *inside the repository root* (`$H/src/ui/surface2/grammar.ts:175-181`), traversal/backslash/absolute refused at parse (`grammar.ts:194-221`), symlink escape refused, per-file cap 64 KiB default (`binder.ts:105`), and the remote (phone) route sets `allowFileReads: false` so `file:` sources refuse (`$H/src/app.ts:1190`). These roots are Horizon's own frozen governance artifacts, **not** arbitrary project files.
- Horizon's own writes: its SQLite store, `agent.key`, `agents.json`, launch secret (`$H/src/desk/agent-keys.ts` writeFileSync), presenting key (`app.ts:1644-1648`), Tauri packaging. No project-write path exists.
- **No project/file browser** exists (no route, no component; searches above).
- The human, not the agent, can point Horizon at a repository for **record comparison** (RealityTrace economics: repos listed in Work's compare form, `$H/src/ui/desk/views/Work.tsx:83-125`; adapter `$H/src/adapters/realitytrace-economics.ts`) — read-only observation of session records, not file access.

### Q6. Storage inventory

[VERIFIED] One authoritative store plus small files:
- **SQLite DurableStore**: `@godspeedai/cognate-store-sqlite` **0.11.0** on `bun:sqlite` (installed version confirmed in `node_modules/@godspeedai/cognate-store-sqlite/package.json`). Path: config `runtime_store` (`$H/src/config/types.ts:81`), env `HORIZON_STORE` (`$H/src/config/load.ts:382`); default `.cognate/app.sqlite` per `main:docs/glossary-implementation.md` ("All durable state lives in one SQLite store"); desktop serve sets `<data>/app.sqlite` (`$H/src/desktop.ts:63`). Data dir defaults: Linux `$XDG_DATA_HOME` or `~/.local/share/horizon`; macOS `~/Library/Application Support/Horizon`; Windows `%APPDATA%\Horizon` (`desktop.ts:26-31`). Tables: events, payloads, records, outbox, projection checkpoints, schema_versions (read-side mirrored in `$H/src/runtime/create.ts:133-190`). Read-only open guard (`create.ts:82-96,195+`). Write-lock file beside the store (`app.ts:606`, `$H/src/capabilities/desk-lock.ts`).
- **Record collections** (~31, all in that one store): `horizon-panels`, `horizon-desk-board`, `horizon-panel-answers`, `horizon-agreed-answers`, `horizon-conversation`, `horizon-notes`, `horizon-note-revisions`, `horizon-note-placements`, `horizon-tags`, `horizon-cases`, `horizon-onboarding`, `horizon-ui-state` (drafts `draft:<tenant>:<operator>`, presenting switch; `$H/src/capabilities/handoff.ts:9`, `workspace-records.ts:97`), `horizon-decisions`, `horizon-holds`, `horizon-pending`, `horizon-labels`, `horizon-lessons`, `horizon-refusals`, `horizon-desk-requests`, `horizon-desk-lock`, `horizon-desk-migrations`, `horizon-remote-devices`, `horizon-remote-audit`, `horizon-remote-enrollments`, `horizon-remote-enrollment-approvals`, `horizon-remote-p3-decisions`, `horizon.navigation-intent-index`, `horizon.navigation-intent-audit`, `horizon.navigation-intent-settlement`, `horizon-navigation-intent-suspension`, `horizon-navigation-intent-pending`, `horizon.capacity-ledger`, `horizon.store-meta` (constants at the cited capability files; roll-up in `$H/src/capabilities/EGM.md:39-66`).
- **Browser**: `localStorage` only, two keys — `horizon.desk.draft` and `horizon.desk.pins` (`$H/src/ui/desk/client/main.tsx:24-25, read/write at 90-102`). No IndexedDB, no sessionStorage [VERIFIED by search].
- **Plain files**: `agent.key` + `agents.json` registry (mode-checked; hash-only entries, `$H/src/desk/agent-keys.ts:1-79`); workshop key `workshop.key_path` + non-secret companion `workbench.key.json` (`$H/src/adapters/workshop.ts:43-59`); launch secret `HORIZON_SECRET_FILE`; verifier read-only snapshot dir with `app.sqlite` copy (`$H/src/config/types.ts:139-140`); RealityTrace economics store (external, read-only, XDG data/state homes, `$H/src/config/types.ts:39-55`).

### Q7. Interaction primitives

**Yes, there is a bounded declarative vocabulary for agent→human questions; approval UI is a separate bespoke system.**
- Agent question vocabulary: the `ask` block (4 input kinds, 2–8 options with per-option `consequence`, `why_needed`, `resolves`, version fingerprint `questionVersion` — `$H/src/ui/surface2/grammar.ts:572-614`, `$H/src/ui/surface2/panel-blocks.ts:91-119`) and the `form` block (1–32 declarative fields `text|longtext|select|confirm`; no defaults allowed; must submit a consequential operation; `$H/src/ui/surface2/grammar.ts:616-643,763-771`). Forms only fill a preview; nothing sends without Confirm (`$H/src/ui/desk/blocks/ask.tsx:130-189`).
- Operations vocabulary: 11 `HORIZON_OPERATIONS` with 3 consequential (`horizon.decide.approve/reject`, `horizon.authorize.confirm`) (`$H/src/ui/surface2/grammar.ts:83-107`).
- **P2-style approval UI (Decide)** is its own pipeline, not grammar-driven: decision cards built by `$H/src/ui/desk/decide-build.ts` from the case-keeper approval inbox (`$H/src/domain/approval-inbox.ts`) + human steps + lessons; each card's `DecisionPreview.code` is a sha256 of everything shown plus pinned record digests — any change invalidates the confirm (`decide-build.ts:31-33,53-60`); `POST /desk/decide` re-checks frozen gates (`$H/src/app.ts:2025-2057`). Accept can require a typed reason; Hold is always available (`$H/src/ui/desk/model.ts:115-130`).
- Inline edit affordances: notes (NoteEditor with revisions), labels on comparisons, composer. None apply to agent panel content.
- Verdict: question/form vocabulary is closed and shared across transports; the Decide/approval flow, handoff preview, and stop-waiting/reassign flows are hand-written per feature but all route through the same frozen identity catalog gates. Two parallel vocabularies exist (surface operations vs desk route operations) and are reconciled only at the catalog (`$H/contracts/identity/v1/operations.yaml` maps e.g. `answer.route: ask.route`, `refused_prefixes: ["human."]` at `operations.yaml:926-938`).

### Q8. Agents' tools (complete list)

**A. HTTP agent door** (`POST /agent/panels`, Bearer key; `$H/src/app.ts:2573`):
| Tool | Purpose | Produces/modifies panels? |
| --- | --- | --- |
| `show_surface` | Put/update a panel card of blocks (merge update; questions immutable by id) | Yes — creates/updates panels |
| `ask_human` | Put one question (creates its panel if absent) | Yes |
| `annotate` | Append a note (≤400 chars) to a panel it owns | Modifies panels |
| `arrange` | `surface.remove` (own unpinned panel, all-own questions); `view.focus`/`view.place` are no-ops for agents (`panels-model.ts:306-319`) | Removes panels |
| `read_responses` | Read its own unreplied answers (`app.ts:2434`) | Reads |
| `ask.withdraw` | Take back own unanswered question with reason | **403 at door this freeze** (R5-01) [PARTIAL] |
| `answer.route` | Say where an answer went (closes it) | **403 at door this freeze** [PARTIAL] |
Reads: `GET /agent/panels/catalogue` (vocabulary+examples), `GET /agent/panels/answers`.

**B. WebMCP tools registered by the desk page** (in-browser "page agent"; `$H/src/ui/desk/webmcp-tools.ts:77-172`, registration `$H/src/ui/desk/webmcp.ts`): `desk_state` (read today's notes/case/waiting), `desk_find` (search like the Find box), `desk_inspect` (one row; decision details withheld, `webmcp-tools.ts:21-26`), `desk_propose_handoff` (preview row only), `desk_propose_note` (composer words only). Names may never contain confirm/send/approve/answer/etc (`webmcp-tools.ts:29`). The page agent cannot use the HTTP door (403, `app.ts` `pageAgentOf`).

**C. MCP tools** (`horizon mcp` output; `$H/src/ui/surface2/render.ts:118-142`): `horizon.view` (read the gui-view projection) plus one tool per `HORIZON_OPERATIONS` (11), consequential ones labeled as requiring a human decision. These are derived from the grammar, not hand-listed (`src/main.ts` comment).

**D. Workshop-side**: the handed-off step is executed by a Cognate Workbench expert (`expert.converse`); Horizon does not see or list the expert's internal tools. Produces artifacts/panels/files: only the door tools and WebMCP propose tools; **no tool produces or references files or artifacts**.

### Q9. Git diff main...integration

[VERIFIED] `git diff --stat main...integration/cognitiveos-108`: 10 files, +589/−263 — `.agents/CURRENT_STATUS.{jsonl,md}`, `.cognate/vendor/godspeed-identity-0.1.0.tgz` (bin), `bun.lock`, `docs/glossary-implementation.md` (+182), `docs/glossary.md` (−266 net rewrite), `package.json` (cognate packages → 0.11.0), `src/adapters/workshop.ts` (+93), `src/app.ts` (+20), `test/workshop-case-handoff.test.ts` (+129, new).
Commit only on main: **`cdf8066` "docs(domain): consolidate approved GodSpeed vocabulary (#60)"** — docs-only. Versus integration's `18b27d1` it adds 10 lines to `main:docs/glossary-implementation.md:35-44` documenting the fifth `AffordanceStatus` member `possible` (pre-assessment only, never produced by evaluation; `src/domain/navigation.ts:192,266-267` typed `Exclude<AffordanceStatus,"possible">`) and 10 status-mirror lines. No code difference between branches other than the workshop caseContext feature and the Cognate 0.11.0 alignment.

### Q10. Tests covering panels, artifacts, generated apps

- **Panels**: ~45 desk test files. Board rules and mapping: `$H/test/desk-panels.test.tsx` (8-open cap, pinned keep place, text-only mapping, answer recording). Durability: `$H/test/desk-durable-panels.test.ts` (restart survival, eviction keeps answers, unreadable-record refusal). Door: `$H/test/desk-agent-door.test.tsx` (auth, page-agent refusal, R5-01 403s vs in-process 200s, request ids). Answer ownership isolation over real HTTP+server: `$H/test/desk-agent-own-answers.test.ts`. Question states/versioning/deferral: `desk-question-*.test.ts`, `question-*.test.ts`. Rendering: `desk-render.test.tsx`, `desk-panels-blocks.test.tsx` (React SSR).
- **Closest to full chain**: `desk-agent-own-answers.test.ts:31-62` exercises agent tool call (`ask_human` over HTTP with per-agent keys) → persisted (store behind the running server) → human answers via `POST /desk/panels/op` → agent reads back via `GET /agent/panels/answers`, asserting per-key isolation. This is tool→persist→read-back; the *rendered* step is covered separately by SSR tests, not in the same test. **No test drives a real browser** (playwright-core is a devDependency; the only browser E2E is `E2E-remote.test.ts` for the phone remote). So: full chain agent→persisted→rendered→human-edit→agent is covered in pieces, never in one test, and the final `answer.route` leg is refused at the door in every HTTP test [VERIFIED].
- **Workshop handoff chain**: `$H/test/workshop-case-handoff.test.ts` (context forwarded on `expert.converse` with a fake caller; refused cases; asserted vs verified) and `$H/test/adversarial-workshop.test.ts`, `workshop-assign.test.ts`. No live-workshop integration test in the unit suite.
- **Artifacts / generated apps**: no tests — nothing exists to test (searches in Q2). FDE parity (`test/fde-parity.test.ts`, `scripts/fde-parity.sh`) is about read-adapter parity between SEA-Forge and RealityTrace fixtures, not artifacts.

## 4. Evidence index (claim → anchor → tag)

| # | Claim | Anchor | Tag |
|---|---|---|---|
| E1 | 15 closed block types; strict schema; parseSurface | `horizon-int/src/ui/surface2/grammar.ts:352-368,646-662,881-885` | VERIFIED |
| E2 | Agent ops union (7 tools) | `horizon-int/src/ui/desk/panels-model.ts:48-57`; door `horizon-int/src/app.ts:2573` | VERIFIED |
| E3 | Human ops union | `panels-model.ts:147-155` | VERIFIED |
| E4 | Panel merge-update semantics, question immutability | `panels-model.ts:199-249` | VERIFIED |
| E5 | Persistence collections + scope keys | `horizon-int/src/capabilities/panel-records.ts:9-45`; `panel-answers.ts:21,354` | VERIFIED |
| E6 | Restart survival of panels/answers | `horizon-int/test/desk-durable-panels.test.ts:52-124` | VERIFIED |
| E7 | Rendering dispatch + guards + inline conversation placement | `horizon-int/src/ui/desk/blocks/index.tsx:24-55`; `Panels.tsx:93-177`; `Conversation.tsx:268` | VERIFIED |
| E8 | Agent reads own answers only (per-key) | `app.ts:2434`; `test/desk-agent-own-answers.test.ts:31-62` | VERIFIED |
| E9 | answer.route / ask.withdraw refused at door this freeze | `test/desk-agent-door.test.tsx:114-132` (403 at door, 200 in-process); catalog `contracts/identity/v1/operations.yaml:926-938` | PARTIAL (rules implemented, HTTP loop not closed) |
| E10 | No artifacts/iframe/postMessage/execSpawn/bundle registry | searches over `src/ src-tauri/ connectors/ contracts/` (Q2 list); ban stated `grammar.ts:16-19` | VERIFIED (absent) |
| E11 | Desk media never rendered (mediaUrl null, no file route) | `Panels.tsx:115`; `blocks/viz.tsx:137-160`; route search empty | VERIFIED |
| E12 | /workspace and /workspace/approvals serve the desk | `app.ts:3515-3518` | VERIFIED |
| E13 | Five desk views | `src/ui/desk/model.ts:14-21` | VERIFIED |
| E14 | Cases: horizon-cases records + case keeper adapter | `capabilities/workspace-records.ts:10-68`; `adapters/sea-forge-case.ts:1-60` | VERIFIED |
| E15 | Managed Case only in glossary; Local Change Case absent | `main:docs/glossary.md:67`; search | SPEC / absent |
| E16 | CaseContext derivation + validation | `adapters/workshop.ts:150-225` (integration only, commit de33473) | VERIFIED on integration; absent on main |
| E17 | Exploratory handoff call site; evaluated path uncalled | `app.ts:3165-3184`; `test/workshop-case-handoff.test.ts` | PARTIAL |
| E18 | No traceparent anywhere | rg over `src/ test/` zero hits | VERIFIED (absent) |
| E19 | Agents see redacted desk state; no file tools | `src/ui/desk/agent-view.ts:1-80` | VERIFIED |
| E20 | file: binding restricted to 6 in-repo roots, 64 KiB, symlink-safe | `grammar.ts:175-221`; `binder.ts:105,179+`; `app.ts:1190` | VERIFIED |
| E21 | One SQLite store; cognate-store-sqlite 0.11.0; HORIZON_STORE; data dirs | `node_modules/@godspeedai/cognate-store-sqlite/package.json`; `config/load.ts:382`; `desktop.ts:26-63` | VERIFIED |
| E22 | localStorage only for draft+pins | `src/ui/desk/client/main.tsx:24-25,90-102` | VERIFIED |
| E23 | WebMCP 5 tools; never-offered words | `src/ui/desk/webmcp-tools.ts:29,77-172` | VERIFIED |
| E24 | MCP tools derived from grammar ops | `src/ui/surface2/render.ts:118-142` | VERIFIED |
| E25 | Decide preview code = sha256 of shown content + pinned digests | `src/ui/desk/decide-build.ts:31-33` | VERIFIED |
| E26 | Diff stat and main-only commit | `git diff --stat main...integration/cognitiveos-108`; `git log integration/cognitiveos-108..main` | VERIFIED |
| E27 | `possible` AffordanceStatus doc only on main | `main:docs/glossary-implementation.md:35-44` | VERIFIED (docs) |
| E28 | src 41,032 LOC; test 33,038 LOC; app.ts 3,983 | wc -l over trees | VERIFIED |
| E29 | Standalone surface routes + commitSurfaceIntent chain | `app.ts:3398-3452,1226-1278`; `surface2/reducer.ts:122-190`; `agents/navigation-commit.ts:24-101` | VERIFIED (surface system not persisted as panels) |
| E30 | Tauri shell present on Horizon integration | `horizon-int/src-tauri/tauri.conf.json` v0.1.2 | VERIFIED |

## 5. Absent / unverified

Absent (searched, zero hits — searches listed inline):
- Artifacts: any bundle registry, app descriptor (static-html/workflow/skill), execSpawn, size/file-count limits, iframe rendering, postMessage bridge, CSP-for-frames (Q2 searches).
- `traceparent` / `tracestate` anywhere in `src/` or `test/`.
- "Local Change Case"; any project/file browser; any agent file-read/write tool; IndexedDB/sessionStorage.
- Human inline editing or reordering of agent panel content (only answer/pin/close/open/reassign/stop-waiting).
- A browser-driven E2E test of the desk (playwright-core installed, unused for desk).
- A production caller with `kind: "evaluated"` (episodeRef path) for `deriveCaseHandoff`.
- Live-workshop or live-SEA-Forge integration tests in the default suite (J02-live tests target navigation and are environment-gated).

Unverified (would be settled by):
- Whether `POST /surface/intent` is used by any shipped client (no desk client call found; CLI `horizon act` uses `commitSurfaceIntent` directly) — settle by product intent, not code.
- Whether the phone remote surfaces panels (`src/remote/panel.ts` is the pairing/control panel; the CBOR `src/remote/panel.ts`-adjacent schema was not fully traced) — settle by reading `src/remote/sessions.ts` end to end.
- Runtime behavior of the 0.11.0 cognate store under the integration checkpoint ("preserve incomplete Cognate alignment", commit message) — the checkpoint commit itself flags incompleteness; settle by running `just test` in Horizon (not permitted here).

## 6. Observations

1. **Two panel-ish systems, one grammar, separate persistence.** The desk panel board (records in `horizon-panels`) and the `/surface` routes (frame projection, not persisted) share `surface2/` but nothing else. A design that assumes "the panel system" is one thing will mis-aim; the durable, agent-writable one is the board.
2. **The loop closes at 6 of 7 tools.** `answer.route`/`ask.withdraw` are implemented through the capability layer (`panel-answers.ts` `planRoute`/`checkWithdraw`) but frozen out at the door by the identity catalog (R5-01). The conversation UI permanently shows "Waiting for the agent to say where it went" (`blocks/ask.tsx:55`). This is the single largest gap between the implemented model and the live HTTP surface.
3. **Duplication of refusal vocabulary**: refusal words exist in `panels-model.ts`, `panel-answers.ts`, `question-rules.ts`, and door strings in `app.ts`; the catalog (`operations.yaml`) is authoritative at the door but not for in-process calls (`agentInProcess` bypasses the frozen gate in tests).
4. **`app.ts` at 3,983 lines** concentrates all routing, the agent door, the panel FIFO, decide, handoff, remote and pairing; `main:docs/source-map.md` still describes the pre-desk workspace layout (e.g., `src/ui/workspace/render.tsx` renderers) — stale relative to the desk-first reality (the file referenced, `render.tsx`, does not exist on integration; `ui/workspace/` has `compare.tsx` instead). Dead/stale doc path.
5. **The `media` block cannot display anything in the desk** (`mediaUrl: () => null`, no file-serving route): the grammar supports run artifacts as images but the delivery path was never built. E11.
6. **Contradiction with the questions' framing**: "/workspace route (planned rename to /desk)" — the desk already serves `/workspace`; nothing in code plans a rename. And "artifact" exists in Horizon vocabulary only for settlement verifiers and identity-contract documents, not user deliverables.
7. **Branch skew that matters**: the entire CaseContext/provenance handoff (Q4) is integration-only; main has neither the code nor the test. Any design session on main's tree will conclude context forwarding does not exist; on integration it exists for the exploratory path only.
8. **Sizes worth knowing**: the closed grammar is small (885 LOC) and heavily tested; the desk client bundle is server-built (`scripts/build-desk.ts`) with a CSP of `script-src 'self'` — no inline scripts — which constrains any future in-page artifact runtime (no eval, no blob scripts without a CSP revision).
9. **Answers are agreements, not free-text edits**: an answered question is fingerprint-pinned (`questionVersion`, `horizon-agreed-answers`); agents cannot silently re-ask changed words. This is a deliberate immutability contract any artifact-edit design must either respect or explicitly revise.
