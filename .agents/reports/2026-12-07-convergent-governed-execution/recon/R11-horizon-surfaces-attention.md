# R11 Horizon surfaces, panels, desk layout, attention, identity (read-only recon)

Scope: `~/projects/Horizon` at `origin/main` 3394453. Read via `git show origin/main:<path>` and `git grep ... origin/main`. No checkout, reset, commit, push or stash. Line numbers are origin/main line numbers.

Classification key: implemented / partial / disconnected / duplicated / branch-only / described-only.
"Inference:" marks conclusions drawn from code shape rather than a direct read of the path.

## 1. Repo state

- origin/main = 3394453 (confirmed). Local `main` equals origin/main (0 ahead, 0 behind).
- Recent refs (top 20 by committer date, 2026-12-05 to 2026-12-06): `backup/horizon-local-2026-12-06` (3 ahead, 21 behind; subject "park the unpushed Horizon agent-skills docs"), five `origin/dependabot/bun/*` (1 ahead each), `origin/release-please--branches--main--components--horizon` (1 ahead), `fix/runtime-unit-state-cwd`, `feat/runtime-receipt-relay` (3 ahead, 2 behind), `fix/137-cognate-0.12.0`, `fix/gateway-run-dir-no-prestep`, `fix/gateway-run-dir-at-boot`.
- Checked each ref with `git diff --name-only origin/main...<ref>` against `src/ui/(desk|surface2|surface.ts)`, panel, note, webmcp, attention, grammar and frame paths: **0 relevant files on every ref**. Nothing in flight on these surfaces. Mechanisms below are main-only.
- Assets: 168 `.png` files in the repo, **0 under `docs/`**. Screenshots live under `.agents/reports/v2-build/stage-3/` (look-1-today.png ... look-7-phone.png) and `.agents/reports/v2-build/stage-6/` (agent-handoff-*, agent-live-*, md3-*, p2-on-decide.png, k11/9-connect-*.png and others).

## 2. Inventory

| Mechanism | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Closed surface grammar, `horizon.surface/3`, 15 block kinds | implemented | `src/ui/surface2/grammar.ts:27` SURFACE_SCHEMA; `:352-369` BLOCK_TYPES; `:646` SurfaceBlock union; `:711` SurfaceV2; `:881` parseSurface | `test/desk-grammar-closed.test.ts`, `test/surface-negative.test.ts`, `test/surface-ask-3.test.ts` | Same grammar used by `/surface` route, CLI (`src/main.ts:2-3`) and MCP tools |
| Layout placement enum and authority | implemented (surface only) | `grammar.ts:48-59` LAYOUT_PLACEMENTS, LAYOUT_AUTHORIZED, isLayoutAuthorized; `src/ui/surface2/reducer.ts:82-98` authorityOf, downgrade; `:207` placementsFor | not located by grep (test names not checked) | Panels have no placement field. Agent claims are downgraded, never upgraded |
| Agent panel door `POST /agent/panels` (7 tools) | implemented | `src/app.ts:2590-2640` (AGENT_TOOLS at `:2595`); `:3351` routing; `:2461` ask.withdraw; `:2480` answer.route | `test/desk-agent-door.test.tsx`, `desk-agent-identity.test.ts`, `desk-agent-own-answers.test.ts`, `desk-agent-reads.test.tsx` | Tools: show_surface, ask_human, arrange, annotate, read_responses, ask.withdraw, answer.route |
| Human answer/pin/close/open ops | implemented, refused at agent door | `src/app.ts:2874-2918` (`human.answer`, `human.pin`, `human.close`, `human.open`) | `desk-answered-immutable.test.ts`, `desk-pairing.test.ts` | Doc says agent door refuses them (`docs/agents-and-panels.md`) |
| Panel record and board | implemented | `src/ui/desk/panels-model.ts:9` MAX_OPEN_PANELS=8; `:22-31` Panel; `:38-42` Panels; `:48-57` AgentOp; `:75` checkAgentOp; `src/capabilities/panel-records.ts:14-15` collections; `:35` panelIdOf | `desk-panels.test.tsx`, `desk-panels-blocks.test.tsx`, `desk-panels-asks.test.ts`, `desk-durable-panels.test.ts` | Stored as `horizon-panels` and `horizon-desk-board` (DurableStore, `@godspeedai/cognate-events`) |
| Panel item projection (4 kinds) | partial | `src/ui/surface2/panel-blocks.ts:77` PanelItem = text, rows, question, unavailable; `:121-131` DRAWN map (callout, metric, document, table, ask only); `:135` itemOf | `desk-panels-blocks.test.tsx` (not read) | 10 of 15 grammar kinds fall to `unavailable` (Inference, see finding 1.3) |
| Question states and answer records | implemented | `src/capabilities/question-rules.ts` (imported `panels-model.ts:12`); `src/capabilities/panel-answers.ts` (581 lines, **not read in full**); `panel-records.ts:98-126` questionBlockFor, questionStateOf | `desk-question-states.test.ts`, `desk-question-stored-state.test.ts`, `desk-answer-revision-required.test.ts`, `desk-owner-revision.test.ts` | Answer records hold the state; panel record stores state only when no answer record exists |
| Question owner and revision | implemented | `panel-blocks.ts:53` version fingerprint; `:65-69` owner_key, owner_name, owner_rev; `panels-model.ts:102-106` QUESTION_CHANGED, OWNER_CHANGED, ANSWER_NEEDS_REVISION; `panel-records.ts:150-162` movedStoredQuestion | `desk-question-version.test.ts`, `desk-question-target.test.ts`, `desk-owner-revision.test.ts`, `desk-kind-change-collision.test.ts` | Panel itself has no revision; questions do |
| Panel eviction and lifetime | implemented | `panel-records.ts:7` (closed/evicted panels remain stored); `:268-277` withStored (oldest non-pinned panel with no open question goes) | `desk-panels.test.tsx` (assumed, not verified) | |
| Pin (human only) | implemented | `panels-model.ts` `human.pin` path; `app.ts:2916`; refusal "You pinned this panel, so an agent cannot remove it." | `desk-panel-owner.test.ts` (assumed) | Pin is on Panel (`pinned: boolean`) |
| Ownership of panels, questions, notes | implemented | `panels-model.ts:31` owner_key; `:33-34` PANEL_OWNED_ELSEWHERE, PANEL_OWNER_UNKNOWN; `:310-313` surface.remove checks owner and questions | `desk-panel-owner.test.ts`, `desk-annotate-owner.test.ts` | Only the creating agent key may remove or annotate |
| `arrange` op variants | partial / no-op | `panels-model.ts:51` AgentOp arrange: surface.remove, view.focus, view.place; `:306-320` reducer: only surface.remove has effect; view.focus and view.place return ok | none found for view.focus/view.place | Reducer comment: "Focus and placement are the person's: an agent's request changes nothing here." Doc (`docs/agents-and-panels.md`) lists only surface.remove |
| `read_responses` tool | partial | `panels-model.ts:53` AgentOp; `app.ts:2615` GET `/agent/panels/answers` | `desk-agent-reads.test.tsx` | Doc table does not list `read_responses` as a tool; it lists the GET route |
| Parts catalogue (15 parts) | described-only / partial | `GET /agent/panels/catalogue` at `app.ts:2614`; `src/ui/surface2/catalog.ts` (CATALOGUE) | none found | Doc says "the desk draws them"; storage projection keeps only 4 kinds (see 1.3) |
| Desk renderers for 15 grammar kinds | implemented (client) | `src/ui/desk/blocks/index.tsx` (drawBlock, imported by `Panels.tsx:9`); `blocks/data.tsx:9` Table, `:42` Tree, `:80` Timeline, `:103` Compare; `blocks/viz.tsx:11` Chart, `:68` Graph, `:146` Media | `desk-blocks.test.tsx`, `desk-render.test.tsx` | Hand-rolled SVG, no chart or graph library in package.json |
| Conversation (chronology, rows, stages) | implemented | `src/ui/desk/conversation-model.ts:6` CONVERSATION_WINDOW=200; `:10-13` RowSource, RowKind, RowStatus; `:16` STAGE_NAMES; `:81` byTime; `:93` windowOf; `src/ui/desk/Conversation.tsx:268` PanelCard inside row | `desk-conversation.test.tsx`, `conversation.test.ts`, `desk-handoff-stages.test.tsx` | Rows, not operations; no compression of operation runs |
| Assertion vs observation vs decision classes | not found | grep of conversation-model.ts, Conversation.tsx for assert/observ/decision: only `RowKind` "decision" (`:11`) and `DecisionCard.tsx` | none | Row "decision" is a kind of move, not an epistemic class |
| Composer modes (Write, Find, Ask, Hand off) | implemented | `attention.ts:110-111` MODES; `src/ui/desk/Composer.tsx:17` MODE_LABEL; `:209` ui.composer; `:612` Ask says NOT_CONNECTED | `composer-hint.test.tsx` | Ask is disconnected: "No reference library is set up" (Composer.tsx:612) |
| Composer elastic states (compact / expanded / pinned) | not found | grep for compact, expanded, elastic, pinned, resize, grow in `Composer.tsx`, `desk.css`: only `desk.css:160` `resize:none` on textarea | none | |
| Regions: left Nav, centre main, right Inspector | implemented | `src/ui/desk/Desk.tsx:150-171` (`.desk` > StatusBar, `.desk-body` > Nav, `main.main` with Composer, Inspector); `src/ui/desk/Inspector.tsx:2` "right-hand column" | `desk-keys.test.tsx`, `desk-parity.test.tsx` | Fixed three regions, no pane splitting, no role switching found (grep for split, pane, dock, anchor, walkthrough, tour in desk, surface2, domain, capabilities: no UI hits) |
| Views Today, Explore, Decide, Work, Conversation | implemented | `src/ui/desk/model.ts:16-20` VIEWS (today key 1, explore 2, decide 3, work 4, conversation 5); `src/ui/desk/views/` Today, Explore, Decide, Work, Home, Cost | `desk-decide.test.tsx`, `desk-cost.test.tsx`, `desk-not-yet-reopens.test.tsx` | Conversation is a view id; component is top-level `Conversation.tsx` |
| Attention state (eight work states, shown states) | implemented | `src/ui/desk/attention.ts:14` STATES (requested ... accepted); `:16` SHOWN_STATES; `:21` STATE_WORDS; `:36-53` StepRecord, stepCheck, checkSummary | `desk-attention.test.tsx`, `desk-gap-words.test.tsx` | Rule 7: no record means "not recorded", counted unchecked |
| Interruption model | implemented | `attention.ts:114-124` Interruptions, interruptionsOf: counts beside view names; "Notices wait in Decide; they never take the screen" (`:117`) | `desk-attention.test.tsx` | No modal interruption path found |
| Scroll freeze for feeds | implemented | `attention.ts:61-75` Feed, onScroll, shownCount, newCount | `desk-attention.test.tsx` | Rule 5 |
| Local pins (UI) | implemented (UI-local; persistence not verified) | `attention.ts:80-98` Pin, pinItem, unpin, checkPins ("changed since you looked"); `:180` UiState.pins | `desk-attention.test.tsx` | Pinned content never rewritten, marked changed (Rule 9) |
| Layers (quick, keys, history) | implemented | `attention.ts:105-106` LayerKind, Layer; Desk.tsx `Layer id="keys"` | `desk-keys.test.tsx` | |
| Selection (`ui.selection`) | implemented, not composer context | `attention.ts:169` selection; `Inspector.tsx:22-34` findSelected; `Conversation.tsx:251` aria-current | `desk-keys.test.tsx` | Selection drives Inspector only |
| Mention to composer context (`@`) | implemented | `Composer.tsx:68` suggestionsFor: day, case, last 5 notes (`:72-75`); `:21` token `[[kind:ref|label]]` | `composer-hint.test.tsx` | The only path from items into composer text |
| Notes with revisions and links | implemented | `src/domain/note.ts:11` LINK_KINDS = case, step, session, record, day, note; `:14` NoteLink; `:48` extractLinks; `src/capabilities/notes.ts:11-14` collections; `:28` NoteRevision; `:62` revisionKey; `:87` saveNote (atomic) | `test/notes.test.ts`, `desk-annotate-owner.test.ts` | Links are text tokens in the body; no typed relation graph between notes |
| Note placements (day, case) | implemented | `notes.ts:63` placementKey; `:113-120` place(); `:135-139` take off a case (marked removed) | `notes.test.ts` | |
| WebMCP desk tools (5) | implemented | `src/ui/desk/webmcp.ts:14` registerTool; `:25` startDeskTools, `:38` navigator modelContext; `src/ui/desk/webmcp-tools.ts:80-153` desk_state, desk_find, desk_inspect, desk_propose_handoff, desk_propose_note | `test/webmcp-tools.test.ts`, `test/webmcp-architecture.test.ts`, `test/desk-agent-reads.test.tsx` | Read or propose only |
| WebMCP never-offered operations | implemented | `webmcp-tools.ts:29` NEVER_OFFERED = confirm, send, mark_done, hold, approve, answer, settle, discard | `webmcp-tools.test.ts` (assumed) | |
| Agent view (filtered desk state) | implemented | `src/ui/desk/agent-view.ts:10` WITHHELD_WORDS; `:49` agentStateOf; `:66-76` AgentSearch, agentSearchOf; `:88` agentRowsOf | `desk-agent-reads.test.tsx` | Notes visible to agents only if marked shared (`agent-view.ts:4`) |
| Agent focus or attention tool | not found | no tool in webmcp-tools.ts names focus, attention or selection; grep `view.focus` finds only the type and the no-op | none | Agents cannot move operator focus through WebMCP |
| Surface frame focus (`focus_ref`) | implemented (not operator focus) | `grammar.ts:117` SEMANTIC_REF `semantic:<Entity>`; `:711+` SurfaceV2.focus_ref; `src/domain/frame.ts:21` focus_ref, `:84` default `semantic:HorizonHost` | `surface-negative.test.ts` | Set by frame composition, not by the operator's selection |
| Surface intent route `POST /surface/intent` | partial (handler not read) | `src/app.ts:3449-3452` route exists | not located | Open question: what it may change |
| Navigation frame | implemented | `src/domain/frame.ts:14` NavigationFrameV1 (revision :17, focus_ref :21, responsibility :28); `:4` StructuralChoice; `:56` buildStructuralFrame | frame tests (not enumerated) | `app.ts:3399` `GET /frame` |
| Semantic reference, two spellings | duplicated | `grammar.ts:117` `semantic:<Entity>`; `src/domain/operational.ts:26-29` SemanticRef `<dotted.ns>::<TypeName>` | not located | See duplications |
| Operational objects and links | implemented (domain) | `operational.ts:32` ObjectRef `obj:<type>:<key>`; `:35` RelationTypeRef; `:58` OperationalObjectV1; `:73` GRAPH_KINDS; `:76` OperationalLinkV1; `:92` LineageEdgeV1 | not enumerated | Typed relations exist in domain; not rendered in desk (Inference) |
| Presenting mode | implemented (privacy, not guided tour) | `src/ui/workspace/presenting.ts:1-8` HMAC stand-ins for names; `src/app.ts:105` presentingOn/setPresenting; `Desk.tsx:150` data-presenting | not enumerated | Not a walkthrough or route |
| Guided onboarding steps | partial | `src/ui/desk/model.ts:157` onboarding {visible, skipped, steps} | not enumerated | Not a presentation or route mode |
| Whiteboard, canvas, free graph view | not found | no canvas or diagram library in `package.json`; `viz.tsx:68` Graph block only (SVG) | none | Graph is a block kind, not a workspace |
| Design tokens | implemented | `src/ui/desk/desk.css:2` :root (--bg, --panel, --fg, --muted); `:117-118` --cg-surface, --cg-raised, --cg-sunken, dark mode via prefers-color-scheme | visual only | Comment at `desk.css:1`: added after the Astryx stylesheets |
| Astryx component library | implemented (dependency) | `package.json:70` `@godspeedai/cognate-ui-astryx` 0.12.0 | | Desk CSS states it sits after Astryx stylesheets |
| Markdown, code, PDF renderers | not found | grep `react-markdown|marked|shiki|prism|pdf` in `src/ui/desk`: no hits | | Document block is plain text, 4000 chars max (`panel-blocks.ts:125`) |
| Image renderer | implemented | `viz.tsx:138` allowedPicture; `:142` sameSite; `:146-159` Media, `<img loading="lazy">` | | Same-site only |
| Desk bundle | implemented | `scripts/build-desk.ts:13-20` Bun.build, entry `src/ui/desk/client/main.tsx`, target browser, format esm, minify true; `src/app.ts:3482-3483` serves `/desk/app.js`, `/desk/app.css` | | Single bundle |
| Lazy loading or code splitting | not found | no `splitting` option in `build-desk.ts`; no `React.lazy` or dynamic `import(` under `src/ui` | | Only `img loading="lazy"` |
| Desk poll | implemented | `src/ui/desk/client/main.tsx:3` polls `/desk/state.json` every 2000 ms; `:142` fetch | `desk-live-state.test.tsx` | No push channel |

## 3. Findings by topic

### 3.1 Semantic surfaces and agent panels

**Block kinds (grammar).** `BLOCK_TYPES` at `src/ui/surface2/grammar.ts:352-369`: metric, callout, table, tree, timeline, graph, chart, compare, media, document, entity, preflight, progress, ask, form. Fifteen. Each has a zod schema; the union is at `:646`. The `SurfaceV2` document (`:711`) carries `schema`, `surface_id`, `title`, `responsibility` (orient, decide, execute, monitor, journey.compare, develop), `intent` (inspect, compare, decide, verify, monitor), optional `world_ref`, `focus_ref`, `blocks` (1-64), `actions` (max 16). Block ids must be unique (`:735+` superRefine). Graph edges must point at existing nodes.

**Panel record shape.**
- Panel (`src/ui/desk/panels-model.ts:22-31`): `id`, `title`, `step` (string or null), `pinned`, `blocks`, `notes` (max 20, `:36`), `owner_key`.
- Panels container (`:38-42`): `open` list, `max` = 8 (`:9`).
- Items (`src/ui/surface2/panel-blocks.ts:77`): `text`, `rows`, `question`, `unavailable`. Question (`:44-71`): `id`, `input` (select, multiselect, confirm, text), `question`, `why_needed`, `options`, `version` fingerprint, `resolves`, `target`, `answered` (outcome, value, note, routed_as), `withdrawn`, `asked_by`, `asked_by_key`, `owner_key`, `owner_name`, `owner_rev`, `earlier`.
- Identity: `panelIdOf(scope, id)` = `panel:<scope>:<id>` (`src/capabilities/panel-records.ts:35`), scope from tenant and operator (`:42`).
- Provenance: agent name (header `x-horizon-agent-name`, 60 chars, per doc), `asked_by`, `asked_by_key`. No source references, no evidence refs on a panel. Inference: provenance is name-and-key only.
- Lifetime: open panels capped at 8; eviction only of non-pinned panels with no open question (`panel-records.ts:271-277`). Closed or evicted panels stay stored (`:7`).
- Placement: none on the record. Panels render only inside the Conversation (`src/ui/desk/Conversation.tsx:268`). Not placeable in other regions.
- Pinning: `pinned` boolean set by human (`app.ts:2916`). Agent cannot remove a pinned panel (`panels-model.ts` PINNED refusal).
- Revision: no panel revision. Questions carry a fingerprint (`panel-blocks.ts:53`) and `owner_rev` (`:69`).
- Questions, answers, forms: select and multiselect questions need 2-8 options (`grammar.ts:776`; `panels-model.ts:64-74` askFieldsOk). Answers go to answer records (`panel-answers.ts`, not fully read). Forms exist as a grammar block (`grammar.ts` Form, kinds text, longtext, select, confirm at `:631`) but the panel projection (`panel-blocks.ts:121-131`) does not draw `form`, so it is `unavailable` on panels.
- Authority: `owner_key` decides who may remove or annotate (`panels-model.ts:310-313`). Human ops refused at agent door (`app.ts:2639ff`, doc). Consequential ops cannot be presented by an agent: `grammar.ts` SurfaceAction superRefine ("an agent MUST NOT present a consequential operation as its own action").

**Storage and event types.** No event types named `agent.surface.publish`, `agent.surface.arrange`, `agent.surface.annotate`, `agent.question.ask` or `human.answer` exist in code. The names used are door tool names (`show_surface`, `ask_human`, `arrange`, `annotate`, `ask.withdraw`, `answer.route`; `app.ts:2595`) and HTTP body ops (`human.answer`, `human.pin`, `human.close`, `human.open`; `app.ts:2874-2918`). Persistence: DurableStore collections `horizon-panels` and `horizon-desk-board` (`panel-records.ts:14-15`), with versioned commits (`CommitRecord` at `:31`, `boardWrites` `:220`). Notes use `horizon-notes`, `horizon-note-revisions`, `horizon-note-placements`, `horizon-tags` (`notes.ts:11-14`).

**Validation.** Two layers: `checkAgentOp` and `askFieldsOk` at `panels-model.ts:64-92` (per-tool type checks, text limits, withdraw reason 1 to 200 chars at `:100`), and zod `parseSurface` at `grammar.ts:881` for `horizon.surface/3`. Panel insertion also checks readback (`panel-records.ts:172` readsBack, PANEL_UNREADABLE_WORDS).

**Routes.** Agent door: `POST /agent/panels` (`app.ts:2598`), `GET /agent/panels/answers` (`:2615`), `GET /agent/panels/catalogue` (`:2614`). Surface: `GET /surface` (`:3426`), `GET /surface/schema` (`:3446`), `POST /surface/intent` (`:3449`). Frame: `GET /frame` (`:3399`). Desk: `/desk/state.json`, `/desk/conversation`, `/desk/note` (`:3484-3527`). Note: the desk browser client polls `/desk/state.json` only (`client/main.tsx:142`); it does not reference `/surface` or `/frame` (grep). Inference: `horizon.surface/3` is consumed by CLI and MCP (`src/main.ts:2-3`) and by the `/surface` route, not by the desk page.

**Declarative only?** Yes. `docs/agents-and-panels.md`: "the desk draws them and nothing you send runs." No script, HTML or markdown path found in the panel renderer. Document block is plain text up to 4000 chars (`panel-blocks.ts:125`).

**Finding 1.3 (partial).** The grammar has 15 kinds, the desk client draws 15 (`blocks/index.tsx`, `data.tsx`, `viz.tsx`), but the panel store keeps only text, rows, question and unavailable (`panel-blocks.ts:77`, `DRAWN` at `:121-131`). Inference: a `graph`, `chart`, `timeline`, `tree`, `media`, `entity`, `preflight`, `progress`, `form` or `compare` block put up through `show_surface` becomes `unavailable` on the panel. The doc's "15 parts" promise therefore holds only for the surface document, not for panels. Verify with `test/desk-panels-blocks.test.tsx`.

**Arrange no-op (finding 1.4).** `AgentOp` accepts `view.focus` and `view.place` (`panels-model.ts:51`) and returns ok without changing state (`:318-320`). Agents get a success result for an action that does nothing. Classification: partial. Not covered by a test found by grep.

### 3.2 Desk layout

- Views: `model.ts:16-20` (today, explore, decide, work, conversation). Files `src/ui/desk/views/`: Today, Explore, Decide, Work, Home, Cost.
- Regions: fixed three-column shell. `Desk.tsx:150-171`: StatusBar, Nav (left), `main.main` (centre: Composer and active view), Inspector (right, `Inspector.tsx:2`). Layers for quick menu, all keys, history (`attention.ts:105`). No split, dock, pane or role-switch symbols found.
- Composer (`src/ui/desk/Composer.tsx`, 633 lines): one box with mode tag Write, Find, Ask, Hand off (`:17`, `attention.ts:110`). Ask shows NOT_CONNECTED (`:612`). No compact, expanded or pinned states.
- Conversation (`src/ui/desk/Conversation.tsx`, 283 lines; `conversation-model.ts`): chronological by `byTime` (`:81`), windowed to 200 rows (`:6`, `:93`). Row sources: you, agent, page-agent (`:10`). Row kinds: note, handoff, handoff-proposal, find, decision, panel, answer (`:11`). Statuses: done, waiting, refused, unseen, claimed, partial (`:13`). Stage words: Sent, Started, Given to an agent, Result seen (`:16`). Operations are not grouped or compressed. No assertion, observation, decision distinction beyond the "decision" row kind.
- Inspector and Preview: Inspector shows the one selected item (note, row, case) (`Inspector.tsx:14-22`, empty state text at `:70`). `Preview.tsx` is the Decide commit preview (`:24-38` confirmOffReason, decisionFacts). No Viewer for documents, files or artifacts found.
- Notes: `src/domain/note.ts:11` link kinds = case, step, session, record, day, note. Links are parsed from `[[kind:ref|label]]` tokens in the body (`:47-52`). Notes are revisioned (`notes.ts:28`, `:62`, `:110`) and saved atomically (`:3`, `:87`). No note-to-note typed relation graph.
- Canvas, whiteboard, diagram view: not found. The only graph is the `graph` block (`blocks/viz.tsx:68`).
- Guided route or presentation: not found as a presentation. "Presenting" (`src/ui/workspace/presenting.ts:1-8`) swaps real names for HMAC stand-ins. Onboarding steps exist in Decide state (`model.ts:157`).

### 3.3 Attention, WebMCP, selection

- `attention.ts` tracks: work states (`:14`), shown words (`:16-21`), step checks (`:36-53`), feed scroll freeze (`:61-75`), interruption counts (`:114-124`), pins with change marks (`:80-98`), layers (`:105`), composer modes (`:110`). Rule comments at `:2-5`.
- Interruption: counts only. "Notices wait in Decide; they never take the screen" (`:117`).
- Local pins: UiState field `pins` (`:180`), default state at `:197-200`. Persistence not verified.
- Desk refresh: polling every 2000 ms (`client/main.tsx:3`). Rule 2 ("a poll changes data and nothing else") is in attention.ts header.
- WebMCP: `webmcp.ts:14, 25, 38` registers tools on `navigator.modelContext` (through `doc.modelContext`). Five tools in `webmcp-tools.ts`: `desk_state` (`:80`), `desk_find` (`:90`), `desk_inspect` (`:109`, withheld text at `:21`), `desk_propose_handoff` (`:128`), `desk_propose_note` (`:153`). Proposals are inert until a human confirms (NEVER_OFFERED at `:29`).
- Can agents read attention? Only indirectly: `desk_state` returns the agent view (`agent-view.ts:49` agentStateOf). No attention, interruption or pin field found in agent-view.ts (grep).
- Can agents change focus? Not found. No WebMCP tool, no door tool (except the no-op `view.focus`, see 1.4). `POST /surface/intent` (`app.ts:3449`) not read; open question.
- Selection to composer: `ui.selection` (`attention.ts:169`) feeds Inspector and row highlight only. Composer context is only the `@` mention, which inserts `[[kind:ref|label]]` (`Composer.tsx:21`, `:68-75`: day, case, last five notes). Inference: a selected item is not added to the composer automatically.

### 3.4 Material identity (mapping)

| Concept | Existing type | Anchor | Notes |
|---|---|---|---|
| Material / object | OperationalObjectV1 with `obj:<type>:<key>` | `src/domain/operational.ts:32, :58` | Domain only; not rendered in desk (Inference) |
| Anchor | not found as a type. Source anchor exists for evidence references (`src/ui/desk/Answers.tsx:84-91` reference.anchor) | `Answers.tsx:84` | Anchor name appears in EpisodeEvidence.tsx:53 for case anchor state |
| Relation | OperationalLinkV1, RelationTypeRef `<group>.<name>` | `operational.ts:35, :76`; LineageEdgeV1 `:92` | Typed in domain |
| Revision | Note `rev` / `head_rev`; question `version` and `owner_rev`; NavigationFrameV1 `revision` | `notes.ts:28, :62`; `panel-blocks.ts:53, :69`; `frame.ts:17` | No single revision concept across surfaces |
| View | SurfaceV2 `surface_id`; desk ViewId | `grammar.ts:711+`; `model.ts:16` | Two meanings of "view" (surface vs desk tab). Note `frame.ts:26` comment warns against this |
| Placement | LAYOUT_PLACEMENTS (surface), none on panels or notes | `grammar.ts:48-55`; `reducer.ts:82-98` | Placement authority exists only for surfaces |
| Frame | NavigationFrameV1 with responsibility and focus | `src/domain/frame.ts:14, :28, :21` | Closest existing "route" |
| Focus | `focus_ref` (frame); `ui.selection` and `ui.focus` (desk UI) | `frame.ts:21`; `attention.ts:169, :172` | Frame focus and desk focus are separate |
| Semantic ref | two spellings (see duplications) | `grammar.ts:117`; `operational.ts:26` | |

Not found: a unified material type across notes, panels, surfaces and operational objects.

## 4. Duplications and overlaps

1. **Two SemanticRef spellings.** `grammar.ts:117` `semantic:<Entity>` (SEMANTIC_REF, used for focus_ref) versus `src/domain/operational.ts:26-29` `<dotted.namespace>::<TypeName>`. Same name, different grammar. Status: duplicated.
2. **Two ask vocabularies.** Surface grammar Ask and Form (`grammar.ts`, `:572-631`) and the panel question item (`panel-blocks.ts:44-71`) with its own states (`question-rules.ts`). Status: duplicated.
3. **Two block vocabularies on the panel path.** Grammar 15 kinds versus panel items 4 kinds (`panel-blocks.ts:77`). Status: partial and duplicated drawing code (`blocks/*.tsx` and `panel-blocks.ts` DRAWN map).
4. **Three agent read paths.** Agent door (`/agent/panels/answers`), WebMCP (`webmcp-tools.ts`), and agent view (`agent-view.ts`). Each applies its own withholding words (`WITHHELD_WORDS` at `agent-view.ts:10`; `INSPECT_WITHHELD` at `webmcp-tools.ts:21`). Status: duplicated.
5. **Two layout-authority mechanisms.** Surface LAYOUT_PLACEMENTS (`grammar.ts:48`) and panel `pinned` (`panels-model.ts:27`). Different scopes; no shared rule.
6. **"Answer" and "panel" exist as conversation rows, panel records and answer records.** Row kinds at `conversation-model.ts:11`, records in `panel-records.ts` and `panel-answers.ts`. Status: duplicated projection, reconciled through `panelRowFor` (`conversation-model.ts:108`).
7. **Doc vs code on arrange.** Doc lists only surface.remove; code accepts focus and place as no-ops. Status: partial.

## 5. Open questions

1. Does `show_surface` with a graph, chart, form or timeline block really become `unavailable` on the panel? Read `test/desk-panels-blocks.test.tsx` and `panel-blocks.ts:135-141`.
2. What does `POST /surface/intent` (`app.ts:3449`) change? Handler not read. It may let an agent move the frame.
3. `src/capabilities/panel-answers.ts` (581 lines) was not read in full. Answer record state machine is described from `panel-records.ts` only.
4. Is `attention.ts` pin state persisted, or lost on reload? Not verified.
5. Does the desk ever render `horizon.surface/3` documents? The desk client polls only `/desk/state.json` (`client/main.tsx:142`). Surface documents appear to be served to CLI and MCP only (Inference).
6. Is there any split, pane or role-switch UI? None found by grep; not checked in `views/*.tsx` line by line.
7. Bundle size and load time: not measured. Only the build config was read.
8. Which `desk-*` tests were enumerated but not run? None were run; this is a read-only recon.
