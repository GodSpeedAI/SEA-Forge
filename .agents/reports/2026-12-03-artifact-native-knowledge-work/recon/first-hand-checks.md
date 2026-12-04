# First-hand checks

Facts I read directly in the main investigation context (not through a reconnaissance agent's
summary). Each entry names the exact baseline and line range so it can be re-read. Agent
inventories in this folder cover breadth; this file records the anchors the synthesis leans on
and the license checks that were repeated by hand.

Baseline abbreviations: `hz-int` = `/home/sprime01/projects/_wt/cog-os/horizon-int`
(Horizon, `integration/cognitiveos-108` @ `14be523`).

## H1. Horizon has a closed operation catalog with graduated classes

Source: `hz-int/contracts/identity/v1/operations.yaml` (1,928 lines, `manifest_version:
horizon.identity.operations/2`, `frozen_at: 2026-11-09`). Loader:
`hz-int/src/contracts/identity/manifest.ts` (`IDENTITY_CLASSES = ["P0","P1","P2","P3","PX"]` at
line 18; `GOVERNED_CLASSES = ["P2","P3"]` at line 35; an unlisted operation ID resolves to
`{ class: "PX", reason: "unlisted_operation" }` at lines 797–803).

| Class | Group lines | Definition that matters for artifacts |
|---|---|---|
| P0 | 139–326 | read only; `writable: false`; `offline_allowed: true` |
| P1 | 327–532 | "reversible work inside the caller's own scope: a draft, note, panel, row or frame the caller already owns" (class defaults, lines 72–86); `authority_writer: cognate_local_policy`; `human_evidence: A0_OR_A1`; `offline_allowed: true` |
| P2 | 533–676 | "changes shared state or another principal's holding" (lines 87–103); `human_evidence: A3-UV`; `pending_expiry: 10m`; `offline_allowed: false` |
| P3 | 677–893 | "commits an external commitment or changes authority outside Horizon's own scoped authority: a SEA-Forge decision, a grant issued or widened, a run or handoff that binds beyond the caller's envelope" (lines 104–121); `authority_writer: sea_forge`; per-row separation of duty |
| PX | 894–916 | "A Px row has no effect, so it has no scope and no owner." (class defaults, lines 122–137) |

The same rows are repeated from line 1113 onward under `live_enforcement` (for example
`agent.surface.publish` again at line 1345); citations above use the `operations` block. |

The catalog states its own closure rule at lines 10–14: "An operation ID that is not listed
below, or a write route that maps to no row, is Px and fails closed. A route name, HTTP method,
client label, or caller role can never move an operation to a weaker class."

## H2. Agent-created surfaces are already catalogued as P1

All four rows sit inside the P1 group (327–532), use route `POST /agent/panels`, declare
`executor: registered_agent` and `caller_authentication: registered_agent_key`:

| Operation | Lines | `code_ops` | Ownership | Stated behaviour |
|---|---|---|---|---|
| `agent.surface.publish` | 401–414 | `show_surface` | `caller_owns_panel` | "creates or updates an agent-owned shared surface: the panel is admitted to the shared board and a conversation row is committed with it. An update is refused when another key owns the panel." |
| `agent.surface.arrange` | 415–429 | `arrange` | `caller_owns_panel` | `surface.remove` writes (same-key questions only, pinned panel refused); "Every other arrange sub-action is observed to write nothing (focus and placement are the person's)." |
| `agent.surface.annotate` | 430–438 | `annotate` | `caller_owns_panel` | "A note is added only to a panel the caller's key owns; a panel with no recorded owner has no agent that may annotate it." |
| `agent.question.ask` | 439–450 | `ask_human` | `caller_owns_panel` | "Proposing an ordinary question is P1. It grants nothing: the person's `human.answer` stays P2 with its own confirmation" |

Two statements in these rows bound any artifact design:

1. Lines 412–414: "A P0 private, ephemeral presentation with no shared write is a distinct
   semantic action; no such path exists in this handler, so it has no row and cannot be claimed
   here." A private scratch surface is therefore not an available classification today.
2. Lines 427–429: the row "stays P1 for all sub-actions because the handler cannot be
   classified from a request-supplied label; a sub-action that later gains an
   ownership-transferring effect is a P2 row, not a P1 variant."

## H3. The human side of the same panel route is classified separately

| Operation | Lines | Class | Note |
|---|---|---|---|
| `human.answer` | 534–541 | P2 | route `POST /desk/panels/op`; "The agent door refuses every human.* op with 403; only the person's paired panel route performs it." |
| `owner.pin` | 577–582 | P2 | `POST /desk/panels/op`, code op `human.pin`, `ownership: person_owns_board` |
| `case.task.complete` | 587–596 | P2 | `POST /desk/decide`; "P2 because it changes the shared case, not because it commits anything outside it" |
| `horizon.note.save` | 343 | P1 | `POST /desk/note` |
| `horizon.draft.save` | 345 | P1 | `POST /desk/draft` |
| `horizon.surface.intent.commit` | 332–342 | P1 | `POST /surface/intent`, `POST /workspace/intent` |
| `handoff.send` | 732–738 | P3 | `POST /desk/handoff`; `separation_of_duty: { requester: human_session, approver: independent_human, executor: human_session }` |

So the existing graduation is: an agent publishing or updating its own panel is P1; a person
answering, pinning or completing a case step is P2 with user-verification evidence; a handoff
that binds beyond the caller is P3 with separation of duty.

## H4. graft is a third-party MIT tool with its own node format

`/home/sprime01/projects/graft` is a clone of `@nanonets/graft` (`package.json` lines 2–3:
name `@nanonets/graft`, version `0.17.0`; line 14 `MIT`; `LICENSE` lines 1–3 "MIT License,
Copyright (c) 2026 Context Graph Engine contributors"; last commit `3e3a66a`, 2026-09-08).
README section "What's in a node" defines a node as one Markdown file holding Summary (model
written, regenerated when source changes), Crux, Sources (each "tracked by a content hash"),
typed links "(`depends_on`, `part_of`, `uses`, `implements`, `produces`), written as
`[[wikilinks]]`", and Notes that are "preserved across regenerations". It also states:
"_Summary, sources, links, and notes ship today in markdown nodes. The crux ships per-symbol in
the code graph (`graft build --deep`); inlining it into markdown nodes is next._"

Consequence for the OKF comparison: the `graft/` directory in `sea-rs` is generated by an
external tool whose format that tool owns; it is not a GodSpeed-owned knowledge format.

## H5. OKF: the canonical location in the brief is stale; current spec is v0.3

Read directly from three scratch clones under `/tmp/egm-artifact-research/okf/` (read only; no
code from them was executed). Line numbers below are in `latest/SPEC.md` unless a path is given.

| Check | Result | Anchor |
|---|---|---|
| URL named in the brief | `GoogleCloudPlatform/knowledge-catalog/okf/` @ `645ffc0` (2026-11-30) is a frozen copy: "OKF now lives in its own repository … **Stop using the copy under `okf/` in this repository.** It is a frozen snapshot, no longer maintained" | `repo/okf/README.md:1-11` |
| First new home | `GoogleCloudPlatform/open-knowledge-format` @ `8a8ff87` (2026-11-18): "This repository is deprecated. OKF development has moved to open-knowledge-format/open-knowledge-format, which has the latest spec (v0.3)" | `canonical/README.md:4-7` |
| Current canonical | `open-knowledge-format/open-knowledge-format` @ `527e81aff55992be21507e97004286789126f88c` (2026-11-18), `SPEC.md` 943 lines | `latest/SPEC.md` |
| Spec version | "**Version 0.3**" | `latest/SPEC.md:3` |
| Stated shape | "a directory of Markdown files with YAML frontmatter. OKF has no schema registry, no central authority, and no required tools." | `latest/SPEC.md:7` |
| Goal 4 | "Standardize the small set of frontmatter fields that make an agent-maintained corpus trustable. Do not prescribe a runtime." | `latest/SPEC.md:35` |
| Non-goals | no fixed type taxonomy; no storage/serving/query infrastructure; "Replace domain-specific schemas (Avro, Protobuf, OpenAPI, and others). OKF *refers to* them. It does not replace them."; no packaging standard for code | `latest/SPEC.md:39-44` |
| Concept ID | "The path of the concept's file within the bundle, with the `.md` suffix removed." | `latest/SPEC.md:55` |
| Distribution | git is RECOMMENDED "because git supplies history, attribution, and diffs" | `latest/SPEC.md:92` |
| Concept rule | a non-reserved `.md` with frontmatter carrying a non-empty `type` | `latest/SPEC.md:112` |
| Skip rule | "A `.md` file that has no frontmatter, or no `type` in its frontmatter, is not a concept. Consumers skip it. It does not affect conformance. … This rule lets a bundle contain files such as `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, and `SKILL.md`." | `latest/SPEC.md:113` |
| Minimal document | "`type` is the only key that is always required. A concept that has only `type` is fully conformant" | `latest/SPEC.md:159` |
| Optional keys | `title`, `description`, `resource` ("A URI that uniquely identifies the underlying asset that the concept describes"), `tags`; plus the provenance, trust, lifecycle and computation families | `latest/SPEC.md:161-166` |
| Extensions | "Producers MAY add keys at any level … Consumers MUST NOT reject documents that contain unknown keys." | `latest/SPEC.md:168` |
| External references | "A value that resolves to a location outside the bundle root is external. Consumers MUST NOT read it from the local file system." | `latest/SPEC.md:383` |
| Links | untyped: "A link from concept A to concept B asserts a *relationship*. The text near the link tells the specific kind … The link itself does not." Broken links MUST be accepted. | `latest/SPEC.md:396-400` |
| Conformance | frontmatter parses as a YAML mapping; reserved files agree when present; a file without `type` "does not make the bundle non-conformant" | `latest/SPEC.md:652-658` |
| Versioning | "Before 1.0, a minor version MAY contain breaking changes." | `latest/SPEC.md:699` |
| Breaking changes in v0.3 | two (relative path resolution; trust tier from current events only) | `latest/SPEC.md:728-734` |
| Deferred | runtime protocol for receipts/verdicts, attester ABI, attestation caches, "Typed relationships between concepts. Use links, path fields (§6.4), and extension keys (§4.1) until the community agrees on one form." | `latest/SPEC.md:717-720` |
| License | Apache License 2.0 | `latest/LICENSE.md:1-3` |

### H5.1 What OKF says about provenance and trust (§5, §7)

These matter because the brief forbids treating OKF metadata as governed identity, authority,
settlement, attestation or evidence. OKF itself agrees, and the exact wording fixes the
adoption boundary:

- `generated: { by, at }` records how content was made; `verified: [{ by, at }]` records who
  confirmed it. They are separate "because the actor that *wrote* a concept is not necessarily
  the actor that *confirmed* it." (`latest/SPEC.md:299-305`)
- Trust tiers: unverified, machine-confirmed, human-reviewed, computed only from events at or
  after `generated.at`. "When an agent rewrites a concept after a human review, the human did not
  read the new text. Thus the concept is not human-reviewed until a human confirms it again."
  (`latest/SPEC.md:323-331`)
- "Trust tiers are advisory signals, not access control." (`latest/SPEC.md:335`)
- Lifecycle: `status: draft | stable | deprecated`, `superseded_by`, `stale_after` (an absolute
  instant; "Omit `stale_after` when no review date is known. Do not invent one.").
  (`latest/SPEC.md:337-372`)
- Actors: `<producer>/<version>` for agents and tools; `<scheme>:<id>` otherwise with schemes
  `human:`, `team:`, `process:`. "Producers MAY use other schemes. Consumers MUST accept other
  schemes and treat them as non-human. Only the `human:` scheme gives the human-reviewed trust
  tier." (`latest/SPEC.md:423-437`)
- Attestation is about a run, not a document: it "occurs at runtime, and the bundle does not
  record it." (`latest/SPEC.md:643`) The attester ABI and receipt wire formats are deferred
  (`latest/SPEC.md:717-718`).

So an OKF `verified` entry is a claim written into a file that anyone who can edit the file can
write. It is not a receipt. This is the precise sense in which OKF metadata cannot stand in for
SEA-Forge attestation or RealityTrace evidence, and it is also the reason the two can coexist:
OKF describes, SEA-Forge settles.

## H6. The owner's own artifact ontology already exists as doctrine

Source read directly: `/home/sprime01/projects/godspeed-growth/new_world/representational-settlement.md`
(240 lines; repo head `8d3b509`, 2026-11-20, "docs(domain): consolidate approved GodSpeed
vocabulary"). Line numbers below are in that file.

| Doctrine | Exact wording that matters | Lines |
|---|---|---|
| Representation | "the notes, tokens, files, diagrams, and documents that can actually be held and manipulated … The only thing any observer directly operates on." | `glossary.md:63` (patch copy); body 37–54 |
| Representational settlement | "the process by which a representation is transformed, through role-shaped human-agent control loops, into an artifact that produces consequences, generates evidence, and becomes available for future cognition, operation, governance, or valuation." | 102 |
| Rung 1, cognitive artifacts | "extend the observer: notes, sketches, lists, bookmarks, annotations, whiteboards, quick captures. Their purpose is not publication. Their purpose is thinking. Most of them should die cheaply — that is what they are for." | 122–124 |
| Rung 2, information artifacts | "organized for communication or decision: reports, presentations, specifications, cases, documentation, proposals, datasets. Information artifacts are frequently compositions of cognitive artifacts plus inference" | 126–128 |
| Rung 3, operational artifacts | "intended to produce action: software, workflows, prompts, APIs, policies, checklists, runbooks, contracts, domain models … an operational artifact acts, so it must pass authority, proof, settlement, and memory." | 130–132 |
| Rung 4, intellectual assets | "Operational or informational artifacts that create durable strategic advantage … Not every information artifact becomes intellectual property; only those whose repeated settlement demonstrates durable economic value justify the payment of legal protection and financial valuation." | 134–136 |
| Gradient, not track | "The ladder is a settlement gradient, not a promotion track. Work moves *up* when settlement keeps paying: a note becomes a spec becomes a workflow becomes a moat … climbing on one success is imaginary capability; climbing on repeated settlement is metabolization." | 138 |
| Control modes | Automation (Directive, Feedback Loops) and Augmentation (Learning, Task Iteration, Validation): "The modes are not preferences; they are **risk instruments** … human gates go exactly where reversal cost jumps" | 172–184 |
| Tightening | "as an artifact climbs the ladder, the stakes of being wrong rise, so control tightens — more Validation, more gates" | 198 |
| Transcript | "the conversation stops being the record. The real output is the artifact trail and the delegated work, not the transcript" | 215 |
| Stack mapping | Artifact = "Traces, diffs, artifacts recorded with provenance"; Settlement = "Usable / partial / unusable classification in GodSpeed-Agent"; Evidence = "`EvidenceRecorded` in the memory ledger" | 221–229 |
| Failure: ladder skipping | "treating a cognitive artifact as an operational one: shipping the whiteboard, running the untested prompt in production, valuing the deck as an asset." | 235 |
| Failure: ladder stalling | "endless notes that never become specs, specs that never become systems. Output inflation at rung one." | 236 |
| Failure: transcript worship | "treating the conversation as the record while the artifact trail goes unremembered." | 239 |

Two consequences for this investigation:

1. The brief's section 5 names the upper rungs "intellectual, product and capital artifacts".
   The canon names four rungs: cognitive, information, operational, intellectual assets. These
   are different vocabularies for the same climb and must be reconciled before any tier is
   encoded. Which vocabulary SEA-Forge's own artifact-IP specification uses is recorded in
   `seaforge-artifact-ip-pipeline-and-knowledge-formats.md`.
2. The canon says rungs are climbed by *repeated settlement*, and that most rung-1 artifacts
   should die cheaply. So "register every working artifact in a governed pipeline" would
   contradict the canon twice: it would stall the pipeline with artifacts meant to die, and it
   would treat persistence as maturity.

## H7. Context_Kernel has retrieval-shaped "Document" and "Artifact" entities, not co-editing artifacts

Source read directly: `/home/sprime01/projects/Context_Kernel` @ `53471ff` (main, 2026-11-27),
license Apache-2.0 (`LICENSE:1-3`), about 17.9k non-blank Rust lines under `crates/`.

- `crates/ck-core/src/entities/document.rs:28-44` — `Document`, described at line 27 as the
  "Normalized retrievable unit before chunking". Its id is `doc_<32 hex>`, "the first 128 bits of
  SHA-256 over an unambiguous encoding of `(source_id, external_id, uri)`" (lines 9-24). That is
  a **location-based** identity: the same content at two URIs gets two ids, and changed content
  at one URI keeps its id. The content digest is the separate `checksum` field (line 41). Other
  fields: `corpus_id`, `source_id`, `external_id`, `library_id`, `title`, `uri`, `version`,
  `mime_type`, `content_text`, `metadata_json`, `superseded_by_document_id`, `created_at`,
  `updated_at`.
- `crates/ck-core/src/entities/artifact.rs:3-17` — `Artifact`, described at line 3 as a "Large
  payload stored out-of-band": `artifact_id`, `session_id`, `kind`, `mime_type`, `storage_uri`,
  `size_bytes`, `summary`, `checksum`, `created_at`. No owner, no revision chain, no lineage.
- `crates/ck-artifacts/src/lib.rs:9-30` — `FileArtifactStore` writes `<artifact_id>.bin` and
  `<artifact_id>.meta.json` under `<data_dir>/artifacts/`. Crate description: "Artifact storage
  and provenance for Context Kernel" (`crates/ck-artifacts/Cargo.toml:3`).

Correction to `agent-contextkernel-gauntlet-cep.md`: that inventory calls the `Document` id a
"stable content-hash id". It is a hash of the identity triple, not of the content. Both entities
serve retrieval and the `context_bundle`; neither is a knowledge-work artifact that a human and
an agent edit together.

## H8. Claude Artifacts: quotes re-checked against the saved official pages

Pages saved by the research agent under `/tmp/egm-artifact-research/claude-artifacts/`.

| Claim | Result | Anchor |
|---|---|---|
| Creation criteria | present | `support-17153992-what-are-artifacts.txt:101-102` — "It's significant and self-contained, typically over 15 lines." / "It's something you're likely to want to edit, iterate on, or reuse outside the conversation." |
| Claude Code creation rule | present | `code-claude-com-artifacts.md:19` — "Use an artifact when terminal text is the wrong medium for what Claude produced" |
| Live page | present | `code-claude-com-artifacts.md:13` — "a live, interactive web page that Claude Code publishes from your session to a private URL on claude.ai … updates in place as the session continues" |
| Concurrent editing | present, in a different file than the agent cited | `support-16923645-claude-docs.txt:58` — "Nothing is locked while Claude works. You can edit alongside Claude at any time, and the final say is always yours." |
| Stale publish | present | `code-claude-com-artifacts.md:149` — "If an editor publishes while Claude holds an older copy of the page, Claude Code refuses a publish built on that copy. Claude then merges its changes onto the newer version and publishes again." |
| Network allowlist | present | `code-claude-com-artifacts.md:416,492` — Google Fonts plus `cdnjs.cloudflare.com`, `cdn.jsdelivr.net`, `cdn.tailwindcss.com`, `code.jquery.com`, `unpkg.com`, "and from no other external host" |
| Size cap | present | `code-claude-com-artifacts.md:421` — "The rendered page must be 16 MiB or smaller." |
| Origin | present | `code-claude-com-artifacts.md:488` — "a sandboxed `*.claudeusercontent.com` origin" |
| Credentials | present | `code-claude-com-artifacts.md:229` — "The page never sees anyone's credentials; claude.ai makes the calls on the page's behalf." |
| Source file types | present | `code-claude-com-artifacts.md:419` — "must be `.html`, `.htm`, or `.md`" |
| Codebase documents stay files | present | `code-claude-com-artifacts.md:356` — "A document that belongs in the codebase, such as a README, stays a file." |
| "temporary directory outside your project" | **not found** | Absent from every saved file and from a live re-fetch of https://code.claude.com/docs/en/artifacts on 2026-12-03. Corrected in `external-claude-artifacts.md` (section 8 and item 13.9). |

One correction to the agent's summary: the phrase "Each publish becomes a version" is not on the
page in those words. The documented mechanism is that viewers "see each version you publish"
(`code-claude-com-artifacts.md:145`).

## H9. Horizon: no artifact concept; a closed surface grammar; durable panels with a narrow human role

Sources read directly on `hz-int` (Horizon `integration/cognitiveos-108` @ `14be523`).

### H9.1 There is no "artifact" in Horizon

The recon inventory `horizon-panels-artifacts-and-navigation.md` section Q2 reports no bundle
registry, app descriptor, `execSpawn`, iframe, `postMessage` or generated-app concept anywhere
in `src/`, and reports that the word "artifact" names only sha256-pinned verifier files
(`src/domain/expectation.ts:45-110`). I confirmed the stronger architectural fact myself: the
surface grammar forbids the rendering paths an embedded app needs.

`hz-int/src/ui/surface2/grammar.ts:1-26`:

- "`horizon.surface/3` — the single closed surface grammar (REQ-UI-001, REQ-UI-002)."
- "`.strict()` on every object. An unknown property is an error, never ignored, so `onClick`,
  `html` or `dangerouslySetInnerHTML` cannot ride along inside a block that is otherwise valid."
- "No string in the grammar is ever interpreted as code. Text is text; the only executable
  consequence of a surface is a `HorizonOperation`, an enum member. Nothing here renders markup
  (REQ-UI-001)."
- "The block union is a closed discriminated union. `iframe`, `script` and a developer-defined
  component are not reachable states."
- "every block declares `provenance`, and `agent` provenance must also name the proposing actor;
  `owner` provenance requires a human actor and may carry layout authority."

Source expressions may name only `semantic`, `horizon`, `file`, `agent` (line 172), and `file:`
may address only `evidence`, `specs`, `plans`, `ui-model`, `sea`, `prereg` inside the repository,
read-only (lines 176-179).

### H9.2 The grammar's block vocabulary is broader than what an agent panel can draw

Block types declared in `grammar.ts` (line of the `type` literal): `callout` 410, `metric` 416,
`table` 427, `tree` 440, `timeline` 452, `graph` 473, `chart` 483, `compare` 496, `document` 506,
`media` 521, `entity` 540, `progress` 550, `preflight` 564, `ask` 586, `form` 624, `action` 679.
Sixteen types. Every block carries `id`, `provenance` and an optional `owner_ref` ("A block may not
be shown to a different observer", lines 403-408).

The grammar is reference-centric, not authoring-centric:

- `table` (425-438): `columns`, `rows` and a required `source: SourceExpression`.
- `document` (505-511): `title`, a required `source: SourceExpression`, optional `excerpt`. A
  document block points at a bound source; it does not carry a document's body.
- `media` (513-538): "`src` is a `file:` expression (never a URL and never inline data)"; "an
  owner pin is a *recording request*, never an applied change". The inventory reports that the
  desk never resolves a media URL (`src/ui/desk/Panels.tsx:115`, `mediaUrl: () => null`).

### H9.3 Agent panels draw three shapes

`hz-int/src/ui/surface2/panel-blocks.ts:1-8`: "An agent's panel arrives in the cockpit's block
format. Horizon's own grammar (`grammar.ts`) stays the one vocabulary: a block whose type is not
in `BLOCK_TYPES` is never drawn, and a type Horizon knows but a panel cannot draw yet is said so in
words. What leaves this file is a small display shape (`text`, `rows`, `question`, `unavailable`)
… Text is always text: nothing here produces markup."

Which grammar types reach a panel (`DRAWN`, `panel-blocks.ts:61-70`): `callout` to `text`,
`metric` to `text`, `document` to `text` (label from `title`, body from `raw.text ?? raw.body`
cut at 4,000 characters), `table` to `rows` (at most 50 rows of 12 cells, each cell cut at 200
characters), `ask` to `question`. Every other grammar type becomes `unavailable`
(`panel-blocks.ts:73-80`). Five of the sixteen types are drawable; eleven are declared in the
grammar and cannot be drawn in a panel.

Question inputs (`panel-blocks.ts:40-44`): "`select` (pick one of `options`), `multiselect` (pick
one or more), `confirm` (Yes / No, no options) or `text` (one line, at most `MAX_TEXT_ANSWER`
characters, no options)".

### H9.4 Panels are durable records; the human role is answer, pin, close, open

- `hz-int/src/capabilities/panel-records.ts:1-8`: one record per panel in `horizon-panels`,
  keyed `panel:<scope>:<panel_id>`, answers in `horizon-panel-answers`, the board in
  `horizon-desk-board`. "A panel that is closed, removed or evicted only leaves the visible list;
  its record stays." Commits carry `expectedVersion` (line 30).
- `hz-int/src/ui/desk/panels-model.ts:1-5`: agent tools are `show_surface`, `ask_human`,
  `arrange`, `annotate`, `read_responses`; "the person's operations (`human.answer`, `human.pin`,
  `human.close`, `human.open`) come from the cockpit protocol."
- `panels-model.ts:26-27`: `owner_key` — "The agent key that first put this panel up. Only that
  key may put on it again."
- `panels-model.ts:9`: `MAX_OPEN_PANELS = 8`.
- A question's `version` is "A short fingerprint of the question text, options, consequences and
  input kind, made when the agent put it up" (`panel-blocks.ts:51`), and a question id "keeps its
  first wording, choices, consequences, input kind and target" (`panels-model.ts:104-105`). An
  answer must name the question version and owner revision it was given under
  (`ANSWER_NEEDS_REVISION`, `panels-model.ts:93`).

So the first journey in the brief — agent creates a list, human edits and reorders it, agent
observes the changes — is supported up to "human selects among agent-authored options" and stops
there. No operation lets a person add, remove, reorder or rewrite an agent's content.

## H10. Cognate SDK `packages/artifacts`: a content-addressed blob record with no revision chain and no consumer outside the SDK

Source read directly: `/home/sprime01/projects/_wt/cog-os/cognate-int/packages/artifacts/src/index.ts`
(211 lines; the inventory reports the package is byte-identical on `main` @ `86fb45d1`).

`ArtifactRecord` (lines 14-31):

| Field | Meaning |
|---|---|
| `id`, `name`, `mediaType`, `size` | identity label and type of the bytes |
| `contentHash` | "`sha256:<hex>` of the bytes" |
| `access` | `{ tenant, scopeId, readers[] }` — "Principal ids allowed to read; empty means any principal of the tenant" (lines 6-11) |
| `retention` | `{ class, until }` |
| `semanticRef` | `SemanticRef \| null` — an optional link into the DomainForge semantic layer |
| `runId` | `string \| null` — the run that produced it |
| `representations` | "Multiple projections of one artifact (e.g. `text/markdown`, `application/json` table view)", each `{ mediaType, contentHash }` |
| `state`, `tombstone` | `available` or `tombstoned`, with `{ reason, actorId, at }` |
| `createdEventId` | the `artifact.created` event that committed it |

Write rule (lines 62-65): "Bytes are written (content-addressed) before the record and its
`artifact.created` event commit, so an artifact is never claimed available before its bytes
exist." A read distinguishes `denied`, `not_found`, `tombstoned` and `lost` ("Record exists but
bytes are gone without a tombstone: data loss, reported distinctly", lines 45-50).

What it does not have: no previous-version link, no `supersedes`, no authoring actor on the
record (only the tombstone names an actor), and no editor. The inventory
`cognate-sdk-artifacts-and-primitives.md` reports that the only writer is `RunContext.artifact`
with ids `${runId}.artifact.${n}` (`runtime-bun/src/executor.ts:384`), that the client wrapper is
read-only (`client/src/index.ts:781`), and that no Horizon or Workbench source imports the package
(their only mentions are lockfile entries).

## H11. Workbench: a second closed surface grammar, read-only file access, capability bundles, no artifact model

Sources read directly on `/home/sprime01/projects/_wt/cog-os/cwb-int` (Cognate Workbench
`integration/cognitiveos-108` @ `0b9c572`).

### H11.1 The Workbench design planned an artifact model; it is listed as not built

`docs/known-gaps.md:36-41` — "## Plan sections not built … From the workbench design source: -
The artifact model and preview fidelity."

### H11.2 "Semantic Surface" is a second closed grammar

`src/cognitive/surface.ts:1-4`: "Semantic Surface: a closed grammar for JIT representation.
Components and mediators return data in this grammar; they never return React/JSX/HTML.
`validateSurface` is strict — unknown block types, unknown keys and non-string leaves are
rejected — so representation stays a governed capability (`surface.compose`) rather than an
injection channel."

- `Intent` (line 5): `inspect | compare | decide | verify | monitor`.
- `Lifetime` (line 6): `while-condition | until-settled | session | persistent-if-human-pinned`.
- Blocks (lines 9-15): `callout`, `entity`, `table`, `compare`, `timeline`, `preflight`, `ask`.
  Seven types.
- `Surface` (lines 20-29): `id`, `title`, `intent`, `purpose`, `blocks`,
  `provenance: { source, eventPositions? }`, `relatedCase?`, `lifetime`.

The inventory `workbench-surfaces-capabilities-and-storage.md` reports that these surfaces are
built server-side by `ui.request` and queued in module memory
(`src/capabilities/cognitive.ts:102,335-344`), never persisted and never editable.

### H11.3 The two grammars overlap by name and differ by shape

| Block | Horizon `horizon.surface/3` | Workbench Semantic Surface |
|---|---|---|
| `callout` | `tone`, `text`, `ref?` (grammar.ts:410) | `tone: info\|warn\|fail\|ok`, `title`, `text?` (surface.ts:10) |
| `table` | `columns: {key,label}[]`, `rows: record[]`, required `source` (grammar.ts:425-438) | `columns: string[]`, `rows: string[][]` (surface.ts:12) |
| `compare`, `timeline`, `preflight`, `ask` | present (grammar.ts:496, 452, 564, 586) | present (surface.ts:13-15) |
| `entity` | `ref`, `label` (grammar.ts:540) | `label`, `fields: KV[]` (surface.ts:11) |
| only in Horizon | `metric`, `tree`, `graph`, `chart`, `document`, `media`, `progress`, `form`, `action` | |
| only in Workbench | | surface-level `intent`, `purpose`, `lifetime`, `relatedCase` |

So the same noun names different payloads in the two surfaces. An agent or component that
learns one grammar cannot produce the other.

### H11.4 Humans and agents cannot edit project files through Workbench

`src/capabilities/workspaceFiles.ts:1-14`: `workspace.files.list` and `workspace.file.read` are
"read-only browsing of a selected workspace's files for the inspector's Files tab"; "Operator
only: a direct human operator may browse; an agent run (ctx.runId) or the system actor may not
(agents have their own scoped `tool.read`)"; "Read-only: no write capability exists here. `.git`
is hidden from listings and refused on read." Bounds: 500 entries per listing, 512 KiB per read.

### H11.5 "Bundles" are capability code, not content

`src/capabilities/bundleStore.ts:1-9`: "Capability-bundles tranche T1 (§4.4): the version-directory
bundle store. Payloads materialize ONCE per registration into
`<store>/<capabilityId>/<versionHash>/` … the only path that re-reads an authoring source is a
fresh governed registration". `BUNDLE_LIMITS` (lines 15-20): `maxFileBytes: 512 * 1024`,
`maxBundleBytes: 5 * 1024 * 1024`, `maxFiles: 200`, `retentionBeyondActive: 3`. The `5 MiB / 200
files` limits quoted in #135 and #146 come from here.

### H11.6 Storage is PostgreSQL only

`src/store.ts:1-2`: "PostgreSQL by default, via an explicit COGNATE_POSTGRES_URL or the pg0-managed
local instance". The inventory reports no SQLite code path on either baseline.

## H12. Plannotator: licenses, bridge, schema, security

Read directly from `/tmp/egm-artifact-research/plannotator/repo` @ `f89a6aaa42208de6de607691fd26b51ccf30b4d0`
(2026-12-03T10:56:40-05:00) and `/tmp/egm-artifact-research/plannotator-guides/repo` @
`3fc8c845ef66f0743ec472785aa5f9b7fcda9e21` (2026-10-22).

| Check | Result | Anchor |
|---|---|---|
| Main repo license | `"license": "MIT OR Apache-2.0"` | `package.json:7` |
| License files | `LICENSE-MIT` ("Copyright (c) 2025 backnotprop") and `LICENSE-APACHE` present | repo root |
| Contribution terms | contributions "shall be dual licensed as above, without any additional terms or conditions" (no CLA) | `CONTRIBUTING.md:5-18` |
| Guides repo license | **none**: no LICENSE/COPYING/NOTICES file tracked, no `license` field, no SPDX identifier | `git ls-files` and `rg` over the clone |
| Hook trigger | `PermissionRequest` on `ExitPlanMode` runs `plannotator`; `PreToolUse` on `EnterPlanMode` runs `plannotator improve-context`; `SessionStart` on `compact` prints an inbox reminder | `apps/hook/hooks/hooks.json` |
| Approve path | prints `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow","updatedInput":{...event.tool_input, plan: planContent}}}}` — "Carry the reviewed plan so the approval names the version the user saw, not a stale inline snapshot." | `apps/hook/server/index.ts:3746-3765` |
| Reject path | prints `decision: { behavior: "deny", message: composePlanDeniedMessage(...) }` with `feedback: result.feedback \|\| "Plan changes requested"` | `apps/hook/server/index.ts:3769-3780` |
| Annotation types | `enum AnnotationType { DELETION, COMMENT, GLOBAL_COMMENT }` | `packages/ui/types.ts:23-27` |
| Annotation record | `id`, `type`, `text?`, `originalText`, `author?`, `source?`, `images?`, `mentions?`, `diffContext?: added\|removed\|modified`, `inReplyTo?`, `htmlAnchor?`, `diagramAnchor?`, `imageRegion?`, `questionAnswer?`, `prUrl?`, `pageUrl?` and more | `packages/ui/types.ts:83-118` |
| Feedback to the agent | a Markdown document composed in the browser: `exportAnnotations(blocks, allAnnotations, globalAttachments, title = 'Plan Feedback', ...)`; returns `'No changes detected.'` when empty | `packages/ui/utils/parser.ts:1608-1625` |
| Remote mode | "In remote mode the server listens on every interface (`0.0.0.0`) with no login, so anyone who can reach the port can use it, even when you use an SSH tunnel." | `README.md:446` |
| Egress | daily ping (`cliDailyPingTool, scheduleDailyPing`), usage report (`scheduleUsageReport`), share URL (`PLANNOTATOR_SHARE_URL`) are wired into the hook server | `apps/hook/server/index.ts:107-108,1215-1221,1246` |

The mechanism in one sentence: the review replaces a harness approval dialog with a review
surface over the ordinary plan file, and the person's verdict returns to the agent as the
approval decision. The plan file stays the canonical artifact; the review surface is temporary.

## H13. The three "open artifact" repositories and Anthropic's official material

| Repository | HEAD | License (read from the clone) | What it is |
|---|---|---|---|
| `JimLiu/open-artifact` | `c4b5a6162a25cfac6defe91cd0c0eb65c1fa863f`, 2026-12-03 | Apache-2.0 (`LICENSE`; `package.json:6`) | a local daemon product: agent writes a folder of files, a Node daemon serves an editable and commentable page, comments return to the agent through MCP tools and hooks |
| `13point5/open-artifacts` | `c032aeb738dfe15777d9b75fabe9eb5adb76906c`, 2024-07-24 | MIT (`LICENSE`, "Copyright (c) 2024 Bharath Sriraam Ramasubbu Raja") | an archived Next.js chat clone; its iframe has no `sandbox` attribute and it posts messages with `"*"` as the target origin (`components/artifact/html.tsx:27-32,121-126`); depends on `@ffmpeg/core` (`package.json:15`); no test files found |
| `xiagaohui/local-artifacts-for-claude-code` | `ddb479689c3d3d5f3b935b4cadf0cc23fe931bb3`, 2026-06-20 | MIT (`LICENSE`, "Copyright (c) 2026 xiagaohui") | a small Python MCP server that serves one current artifact over loopback |
| `anthropics/skills` | `6e83444ffacecd38b93d1be8381967de84a427f6`, 2026-12-01 | per skill: `LICENSE.txt` (Apache) in `web-artifacts-builder`, `frontend-design`, `canvas-design`, `algorithmic-art`, `theme-factory`; `doc-coauthoring` has only `SKILL.md` and no license file in its directory | official Agent Skills |

`README.md:20` of `anthropics/skills`: "Many skills in this repo are open source (Apache 2.0)."
`THIRD_PARTY_NOTICES.md:31`: "**FFmpeg 7.0.2**, Copyright (c) 2000-2024 the FFmpeg developers".

`skills/web-artifacts-builder/SKILL.md:1-17` is an official, open description of how Anthropic
expects a substantial web artifact to be produced: initialise a project, edit code, "Bundle all
code into a single HTML file", display it, optionally test it — React 18 + TypeScript + Vite +
Tailwind + shadcn/ui. That is a build-pipeline pattern for generated apps, not a declarative
panel vocabulary.

The inventory `external-open-artifact-repos-and-anthropic-official.md` reports, from the
`anthropics` organisation repository list and npm lookups, that Anthropic publishes no
open-source implementation of the Artifact tool. The inventory calls the system prompt in
`13point5/open-artifacts` (`app/api/chat/systemPrompt.ts`) "UNOFFICIAL leak-derived text"; it must
not be treated as a description of Claude.

## H14. SEA-Forge artifact IP pipeline: tiers, identity and attestation are real; the entry point is not wired

Sources read directly on `/home/sprime01/projects/_wt/cog-os/sea-int` (SEA-Forge
`integration/cognitiveos-108` @ `9bce7acd`).

### H14.1 What exists in code

| Mechanism | Fact | Anchor |
|---|---|---|
| Stages | `ArtifactStage { Cognitive, Intellectual, Product, Capital }` | `crates/sea-forge-core/src/types.rs:694-699` |
| Types | `ArtifactType { SeaModel, GeneratedContract, EvidenceFile, Other }` — four values; a document, spec or list is `Other` today | `types.rs:686-691` |
| Review | `ReviewStatus { Draft, Reviewed, Approved, Capitalized }` | `types.rs:702-707` |
| Identity status | `IdentityStatus { PreMint, Attested }` | `crates/sea-forge-artifact-ip/src/lib.rs:24-27` |
| Transitions | `TransitionKind { Synthesize, Productize, Capitalize }`; `TransitionMode { Derive, Promote }` | `lib.rs:29-41` |
| Lifecycle | `LifecycleStatus { Active, Superseded, Retired, Quarantined }` | `lib.rs:43-48` |
| Ladder edges | `Synthesize => (Cognitive, Intellectual)`, `Productize => (Intellectual, Product)`, `Capitalize => (Product, Capital)` | `lib.rs:1560-1562` |
| Identity | `hash_canonical(json!({"artifact_type": artifact_type, "content_sha256": content_sha256}))`; `identity_scheme: "artifact-identity-v2"`; `descriptor_hash = hash_canonical(&input.descriptor)` | `lib.rs:1298-1345` |
| Registration record | `version, artifact_id, lineage_id, content_identity, descriptor_hash, identity_scheme, artifact_type, name, artifact_version, content_sha256, declared_stage, legacy_pre_mint_identity, owner, license, review_status, source_evidence_refs, source_run_ids, case_id, derived_from, created_at` | `lib.rs:98-121` |
| Registration never claims a stage | `recognized_stage()` returns `ArtifactStage::Cognitive` for every registration record | `lib.rs:123-127` |
| Value evidence | "Immutable reference to value evidence. Capital value must be demonstrated outside the case that produced the artifact, never by a mutable counter." | `lib.rs:149-156` |
| Evidence must match content | `evidence.sha256.as_deref() != Some(descriptor.content_sha256.as_str())` is an error | `lib.rs:1400` |
| CLI door | `sea-forge artifact synthesize\|productize\|capitalize` take an `input: PathBuf`; `attest` takes `artifact_id`, `--ledger ifl`, `--degraded-mode forbidden`, `--requester-role operator`, `--approver-role R-SO` | `crates/sea-forge-cli/src/main.rs:367-391` |

Three properties the brief asks to preserve hold by construction:

1. Identity is content-bound. Changed content is a different `artifact_id`, so an attestation
   cannot transfer to modified content without a new registration and a new attestation.
2. Registration establishes only the Cognitive stage. Persistence is not maturity.
3. Capital value must come from a case other than the producing one, through an immutable
   reference. Reuse inside the same case cannot inflate a counter.

### H14.2 What is missing in code

- **No producer for the records registration reads.** Registration consumes ledger record kinds
  `artifact_evidence` and `run_evidence` (`lib.rs:1429-1445, 2315-2385` per the inventory). A
  search of `crates/` for those strings finds them only in
  `crates/sea-forge-artifact-ip/tests/conformance_m8.rs`.
- **No server surface.** `crates/sea-forge-server/Cargo.toml` and `crates/sea-forge-server/src`
  contain no reference to `artifact-ip`. The inventory confirms the SFWP catalog has no
  register, transition or attest verb. Nothing over `server.sock` can register or attest.
- **The working-object side is narrow.** The one production code that mints a pre-mint identity
  does so only for `ArtifactType::SeaModel` with `stage: Some(ArtifactStage::Intellectual)`,
  `review_status: Draft`, `license: "internal-unlicensed"`, and
  `pre_mint_identity: "ifl:hash:<sha256>"` over `{artifact_type, stage, owner, license,
  review_status, content_sha256}` (`crates/sea-forge-evidence/src/lib.rs:200-221`). Other run
  outputs are recorded as `artifact_role: "execution_evidence"` with no descriptor (lines 222-224).

So the existing distinction the brief asks about is real and already named: a **pre-mint**
descriptor written by a run, versus an **attested** registration in the `artifact-ip` ledger.
The gap is the step between them.

### H14.3 Two tier vocabularies collide by name

| Rung | SEA-Forge code (`ArtifactStage`) | CognitiveOS canon (H6) |
|---|---|---|
| 1 | `Cognitive` | cognitive artifacts |
| 2 | `Intellectual` (by `synthesize`) | information artifacts |
| 3 | `Product` (by `productize`) | operational artifacts |
| 4 | `Capital` (by `capitalize`, needs value evidence from another case) | intellectual assets |

The word "intellectual" names the second rung in code and the fourth rung in the canon. The
brief's section 5 uses the code's names. This needs an owner ruling on which vocabulary is
authoritative for tiers before any tier is shown to a user or written into a cross-system
contract. It is a vocabulary question of the kind ADR-0001 ("Federate vocabulary by semantic
owner") exists to settle.

## H15. DomainForge and RealityTrace: orthogonal to documents, exact about worlds and trees

Sources read directly: `/home/sprime01/projects/domainforge` @ `c79de94` and `/home/sprime01/projects/sxr`
@ `e314487` (both `main`, 2026-11-27).

- DomainForge has no document, artifact or knowledge-object concept. A search of its Rust
  sources for `artifact` finds only projection output files, for example
  `domainforge-core/src/python/graph.rs:466` ("Compile the graph into AI Learning Projection
  artifacts").
- `WorldRef::from_identity` takes the digest from `DomainModelIdentity::canonical_digest()`;
  `verify_identity` recomputes it and returns `DigestMismatch` when it differs
  (`domainforge-core/src/application/world.rs:155-190`). The grammar is a Pest file
  (`domainforge-core/grammar/sea.pest`).
- RealityTrace's durable unit is `LedgerRow`: `ledger_id, append_ordinal, entry_ulid,
  record_kind, record_version, idempotency_key, subject_refs, canonicalization, hash_algorithm,
  payload, payload_hash, previous_entry_hash, entry_hash` — "The frozen ledger row shape (§10.3).
  Field names mirror `sea-forge-ledger::LedgerEntry`" (`sxr-core/src/types.rs:69-86`).
- `tree_digest(root)` walks a directory, hashes every file, sorts the `"<rel>\0f\0<hash>"`
  lines and hashes the result into `sha256:<hex>` (`sxr-verify/src/digest.rs:11-44`). Per-file
  digests are computed inside the walk and discarded; only the aggregate is returned. So no
  per-document content identity is recorded anywhere in RealityTrace.

Consequence: exact content identity for a working file has two existing sources, the file's own
digest (as computed by `sha256sum`, by `git hash-object`, or by the SDK's `contentHash`) and a
Git commit. RealityTrace adds independent corroboration of a whole tree, not of one document.

## H16. OKF extension keys and lineage (re-read)

- `latest/SPEC.md:168-169`: "Future OKF versions will not define keys that start with `x-`.
  Producers SHOULD name their own keys `x-<producer>-<name>`, for example `x-acme-owner`. OKF
  does not keep a registry of these names." A GodSpeed adoption can therefore carry its case,
  trace and registration identifiers in `x-godspeed-*` keys without forking the specification.
- `latest/SPEC.md:289`: "Links and path fields express lineage. OKF has no dedicated lineage
  field." Derivation is expressed through `sources[].resource`, which is required in every
  `sources` entry and is an absolute URL, a path in the bundle, or a scope descriptor
  (`latest/SPEC.md:266-271`).
- `latest/SPEC.md:281-286`: `usage_count` with `usage_window` is "An adoption and liveness
  signal", described as "a coarse signal". It is written by the producer. It must not be read as
  the value evidence SEA-Forge requires for capitalization, which "must be demonstrated outside
  the case that produced the artifact, never by a mutable counter" (H14.1).
- Corrected citations used in `external-reference-research.md`: the non-goal "It does not replace
  them" is `SPEC.md:43`; the rename rule is `SPEC.md:356`; the actor-scheme rule is
  `SPEC.md:434-436`; bundle metadata is `SPEC.md:459-482`.

## H17. A person's notes and drafts are Horizon store records

Read directly on `hz-int`:

- `src/app.ts:3227-3245`, `deskSaveNote`: reads a note body (refused above 1,000,000
  characters), calls `saveNote(store, {...deskWho, input: body, now, timeZone})`, logs a row
  with `refs: note.case_ref ? { case_id: note.case_ref } : {}` and the outcome `Saved to
  ${note.day}`. A concurrent change is reported: "Another change to this note was saved at the
  same time". So a note is a durable record scoped to the operator and to a day, optionally tied
  to a case, with conflict detection.
- `src/app.ts:3500-3507`: `GET /desk/draft` returns `currentDraft(store, tenant, actorId)`;
  `POST /desk/draft` calls `saveDraft(store, tenant, actorId, { draftId, text, mode })` and
  returns 409 when the draft was not kept.
- `src/app.ts:3511`: `GET /desk/panels/catalogue` returns `{ schema: SURFACE_SCHEMA,
  vocabulary: vocabulary(), blocks: CATALOGUE }`; the comment calls it "The parts catalogue, in
  plain words, for agents choosing how to build a panel. Read-only, so an agent on the page may
  call it."

Neither notes nor drafts are files. They are the person's own cognitive artifacts in the canon's
sense, and nothing outside Horizon can open them.

## H18. Identity, interoperability and the `.sea` models (after the owner's question)

Read on 2026-12-03, after the owner asked whether an agent writing on a person's behalf was a
security risk, and whether the identity mechanism had been examined for SEA-Forge, Horizon and
interoperability. The table of facts with anchors is
[`identity-interop-and-ideolect.md`](identity-interop-and-ideolect.md); every anchor there marked
"first-hand" was read by the lead. The seven that changed the brief:

- A desk key holds no grant: "the agent door has no grant to spend until the issuer exists"
  (`hz-int/src/contracts/identity/records.ts:549-551`).
- Horizon's frozen contract already defines the grant: a `HorizonDelegationGrant` record, and an
  issuer profile in which grants are SEA-Forge's, credentials are Cognate's, and an agent is
  enrolled once with a sponsor proof (`hz-int/contracts/identity/v1/records.json`;
  `issuer-profile.yaml:23-53, 113-124, 157-165`). Nothing builds it.
- SEA-Forge verifies the socket peer's uid and binds actor and role to it
  (`sea-int/crates/sea-forge-server/src/identity.rs:9-28, 152-156`). A gateway speaks `on_behalf_of`
  a person only from its own uid, for an allowlisted actor (`identity.rs:391-393`;
  `config.rs:48-63`).
- Horizon and the Workbench process are both such gateways
  (`hz-int/src/adapters/delegating-authority.ts:1-9`;
  `cwb-int/src/capabilities/governance.ts:5-7`).
- SEA-Forge's authority engine escalates an agent that has no sponsor
  (`sea-int/crates/sea-forge-authority/src/lib.rs:4450-4470`).
- The three `.sea` interaction models are three files that share four names. "Operator" is the
  agent in Workbench's model (`cwb-int/.sea/interaction/interaction-model.sea:313`) and a person in
  the owner's vocabulary decision of 2026-11-20.
- The Horizon and Workbench heads moved by one commit each during the session, to `1734c58` and
  `90658c9`. No anchor cited in this package moved.

## Rulings

| Id | Ruling | Date | Source |
|---|---|---|---|
| R1 | Horizon's contract is not frozen for its own sake. Change it when necessity requires; prefer no change otherwise; "it is frozen" is not a reason to reject a change. | 2026-12-03 | Owner, in conversation during this investigation |
| R2 | Add a grant for the desk door; default off. | 2026-12-03 | Owner, in answer to the lead's question whether desk agents stay panel-only until they can hold a grant, or the convergence adds a grant for the desk door first. The reading of "default off" is the lead's: the facility exists and is disabled until the operator enables it. |
| R3 | The desk defaults with the grant off; the human must grant use of it, within the human's authority. | 2026-12-03 | Owner, in answer to the lead's question on decision D14 (the catalog classes granting as P3 with an independent approver). The reading is the lead's: a desk grant is the operator's own bounded grant of use, given by one verified person, and does not follow the P3 grant rows. |

## Anchors re-read while the design draft was written (2026-12-03 evening)

Heads: Horizon `42f37bd` in `_wt/cog-os/horizon-int`, SEA-Forge `8ba5e432`, Workbench `1c6d40c`.
Read by the lead from the integration worktree, not from a clone of `main`.

| Id | Claim | Anchor |
|---|---|---|
| H19.1 | A governed capability in Horizon is settled after it executes. The governed `run.invocation` becomes a RealityTrace observation, evidence is submitted, and SEA-Forge is asked to settle. "With only a completion trace the evidence is `unknown` and SEA-Forge answers `unsettled`: that answer is the settlement reference, never upgraded here." | `hz-int/src/adapters/settlement.ts:2-11` |
| H19.2 | A settlement reference has the statuses `settled`, `unsettled`, `rejected`, `refused`, `unavailable`, `not_required`, `pending`. "A part that could not be obtained is null with a reason, never invented." | `hz-int/src/capabilities/navigation-settlement.ts:3-6, 33-45` |
| H19.3 | Settlement is retried with bounded backoff only while SEA-Forge answers `cep_settlement_pending`. Past the deadline the operation "stays pending for a later settle call". There is no general retry. | `hz-int/src/settlement/settle-awaiting-closure.ts:1-8` |
| H19.4 | The SEA-Forge server carries eight authority verbs: `authority.request`, `authority.approval`, `authority.evidence`, `authority.settle`, `authority.settle_receipt`, `authority.closure`, `authority.promote` and `authority.repin`, and records each as pending and as an outcome. | `sea-int/crates/sea-forge-server/src/lib.rs:3254-3639` |
| H19.5 | The delegating authority names a caller as `on_behalf_of` only when it is a session operator. Callers that are not session operators, agents among them, "are left to the wrapped authority unchanged". | `hz-int/src/adapters/delegating-authority.ts:7-9, 26-40` |
| H19.6 | Under `hardened`, `godspeed-sea-forge` runs the gateway and `godspeed-horizon` runs the Horizon runtime. "Your login is in neither service account nor the socket group." "Nothing runs privileged commands by itself." The setup list sets no read or write permission on a Project. | `hz-int/docs/gateway-runbook.md:15-19, 31-42` |
| H19.7 | `credential_max_ttl` is 900 seconds and `p2p1_grant_max_ttl` is 28,800. `p2_p3_offline_allowed` is false. Identical in Horizon `main` at `4242d31`. | `hz-int/contracts/identity/v1/policy.yaml:13, 19, 34` |
| H19.8 | The "Stop admission" guarantee names "SEA-Forge authority_epoch for grants and issuer generation for identity". | `hz-int/contracts/identity/v1/issuer-profile.yaml:213-215` |

| H19.9 | `resolve_delegated` refuses unless the connection is the gateway principal, the claim names the gateway actor, the target is in `delegable_actors`, and a binding for the target's actor holds the claimed role: "No binding means no established standing: refused, never assumed." | `sea-int/crates/sea-forge-server/src/identity.rs:729-828` |
| H19.10 | The `answer.route` row keeps its P2 human evidence: "the agent proposes the route and the human authorises the effect". A grant opens the governed path and changes neither the class nor the evidence. | `hz-int/contracts/identity/v1/operations.yaml:544-559`, quote at `:555-556` |
| H19.11 | Panel records are never deleted: "Nothing is deleted: a panel that left the visible list keeps its record." | `hz-int/src/capabilities/panel-records.ts:7, 218` |

Correction, the same evening: H19.4 first cited lines 2845 to 3025. Those were read in the `main`
checkout, where the file is 400 lines shorter, and named five verbs. The integration worktree has the
eight at 3254 to 3639. Every other SEA-Forge anchor in this file was read in the integration worktree.

The first Technical Plan in `design_draft.md` ended a granted write at SEA-Forge's decision and
called that decision the record of the write. H19.1 to H19.4 corrected it. H19.5 gave the plan the
one place that names a caller. H19.6 became a step the operator performs and an entry in
`.agents/OBSERVED_DEBT.md`.

## OKF specification re-read for the list file format (2026-12-03 evening)

The owner chose option C, a Markdown table with an OKF `type:` line. The rules the design relies on
were re-read from `SPEC.md` at the pinned revision `527e81a`, fetched as one raw file into an empty
directory and only read.

| Id | Claim | Anchor |
|---|---|---|
| H20.1 | A concept is a `.md` file that is not reserved and has frontmatter with a non-empty `type`. A file with no frontmatter or no `type` "is not a concept. Consumers skip it." | OKF `SPEC.md:112-113` |
| H20.2 | Frontmatter starts with a line that is exactly `---` and ends at the next one; it parses as a YAML 1.2 mapping with the core schema. "A producer that modifies an existing file SHOULD NOT re-serialize values that it did not change." | OKF `SPEC.md:129-135` |
| H20.3 | "OKF does not register type values centrally. Consumers MUST accept unknown types." | OKF `SPEC.md:153-155` |
| H20.4 | "The body is CommonMark, with GitHub Flavored Markdown (GFM) tables and footnotes in the common `[^label]` form." | OKF `SPEC.md:172` |
| H20.5 | `index.md` and `log.md` are reserved at every level: "Producers MUST NOT use them for concepts." | OKF `SPEC.md:97-104` |

The cloned repository used by the first pass was lost with `/tmp` in the reboot of 2026-12-03; the
inventories in `recon/external-okf.md` were not re-checked line by line, only these five ranges.

## Model names re-read for the identity-names part (2026-12-03 evening)

Read by the lead from each integration worktree's `.sea/interaction/interaction-model.sea`.

| Id | Claim | Anchor |
|---|---|---|
| H21.1 | Horizon's model has `entity "CaseRecord"` and names no grant. Its one use of the words is prose: "no consequential authority granted". | `hz-int/.sea/interaction/interaction-model.sea:170, 610` |
| H21.2 | SEA-Forge's model exports the roles Operator, CaseOwner, Approver, DomainAuthor, AgentSponsor, Auditor, CellAdministrator, ExternalActor and AutomatedActor, and the relation Sponsorship between AgentSponsor and AutomatedActor. It names no Action Grant; the kernel's `ActionGrant` is in code only. | `sea-int/.sea/interaction/interaction-model.sea:78-86, 110-114`; `sea-int/crates/sea-forge-authority/src/lib.rs:79-101` |
| H21.3 | Workbench's model has `Role "Operator"`, `AuthorityGrant`, an entity `CaseRecord` and `OperatorAgent`. Its comment on `AuthorityGrant` calls the provenance fields "the migration inputs for the unified Cognate/SEA-Forge" grant. | `cwb-int/.sea/interaction/interaction-model.sea:63-65, 243, 307, 8` |
| H21.4 | `src/remote/enrollment.ts` is phone enrolment: "Enrolling a phone is an authority change, and the operator authorizes it with a passkey, not a code." | `hz-int/src/remote/enrollment.ts:2` |
| H21.5 | The authority crate's comment on reserved mutators: "the same unconditional boundary as WriteFile — before their first executor exists". | `sea-int/crates/sea-forge-authority/src/lib.rs:2400-2401` |

The first form of the identity-names part said SEA-Forge's model calls the kernel's proof a grant.
H21.2 corrected it, and H21.3 added Workbench's own `CaseRecord` to the names still the owner's.

## Anchors read while preparing the implementation plan (2026-12-03 evening)

Read by the lead in the integration worktrees: Horizon `42f37bd`, SEA-Forge `8ba5e432`. None of these
is in the Technical Plan as approved; H22.1 to H22.3 changed Goals and parts 5.5 and 5.8, and the rest
is in `recon/implementation-plan-preparation.md`.

| Id | Claim | Anchor |
|---|---|---|
| H22.1 | A P2 row's class default is `human_evidence: A3-UV`, `stage0b_evidence: A3-T` and `pending_expiry: 10m`. | `hz-int/contracts/identity/v1/operations.yaml:87-92` |
| H22.2 | The `answer.route` row is refused today for want of four things: "execution proof, live bounded grant, pending record, evidence_A3_UV". "An interim A3-T receipt cannot stand in for the grant or for the person's evidence." | `hz-int/contracts/identity/v1/operations.yaml:1393-1414` |
| H22.3 | `grant.redelegate` takes `human_evidence: AGENT_NONE_HUMAN_A3_UV`: an agent needs nothing beyond its parent grant, a human caller needs A3-UV. | `hz-int/contracts/identity/v1/operations.yaml:739-750` |
| H22.4 | Each of SEA-Forge's eight authority verbs takes `require_hardened` from the caller. Under `rootless_dev` a request that asks for it is refused with `authority_profile_refused` and `no_side_effect: true`. | `sea-int/crates/sea-forge-server/src/lib.rs:3250-3262`; `cep_authority.rs:26-38` |
| H22.5 | On a rootless cell a settlement receipt carries its authority profile, set to `rootless_dev`, "so `rootless_dev` receipts are distinguishable and refused where hardened standing is required". | `sea-int/crates/sea-forge-server/src/cep_authority.rs:491-517` |
| H22.6 | A repeated `authority.settle` is replayed from the correlation store after settlement authorization is run again: "Nothing is re-executed." A repeated `settle_receipt` is refused as a replay. | `sea-int/crates/sea-forge-server/src/lib.rs:2224-2246, 2436-2462` |
| H22.7 | `rootless_dev` is opt-in and the default is `hardened`, "so a Cell never silently downgrades". It cannot be combined with `socket_gid`, and a reload that changes it is refused. | `sea-int/crates/sea-forge-server/src/config.rs:251-282, 494-497, 704-710` |
| H22.8 | Horizon's profile comes from `HORIZON_AUTHORITY_PROFILE`, or is `rootless_dev` when approval assurance is `INSECURE` or `unisolated-development`. Under `rootless_dev` the phone listener binds to loopback only, unless overridden. | `hz-int/src/remote/settings.ts:34-45, 47-60` |
| H22.9 | Device enrolment is authorised by "the active controller's own passkey", whose signature "requires user verification on that phone" over "the enrolment's operation digest". "A browser cannot produce it, and a terminal's typed text cannot either." | `hz-int/contracts/identity/v1/operations.yaml:694-712`; `hz-int/src/remote/enrollment.ts:2` |
