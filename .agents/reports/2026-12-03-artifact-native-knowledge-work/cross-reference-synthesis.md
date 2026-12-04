# Cross-reference synthesis

Comparison of Claude Artifacts, Plannotator and the Open Knowledge Format against the GodSpeed
implementation, with a working conceptual model and candidate adoptions. Date: 2026-12-03.
Status: research input to the EGM brainstorm. Every proposal here is a hypothesis for review.

Evidence tags: [SRC] read by me at the cited revision; [DOC] official documentation; [RECON]
recorded by a research agent with an anchor in `recon/`; [ABSENT] searched for and not found.
`Hn` refers to sections of `recon/first-hand-checks.md`.

## 0. Rulings that govern this document

| Id | Ruling | Effect here |
|---|---|---|
| R1 | Horizon's contract is not frozen for its own sake. Change it when necessity requires; prefer no change otherwise. | No proposal is set aside because a Horizon contract is "frozen". Each candidate change to a Horizon contract passes the necessity test in 5.1. |

## 1. Findings that change the brief's premises

**1.1 No live surface lets a person change what an agent produced.**
Premise: "Both parties should be working with the same underlying artifact." In Horizon the
person's panel operations are `human.answer`, `human.pin`, `human.close` and `human.open`
(H9.4). In Workbench, file browsing is read-only and operator-only, with the comment "Read-only:
no write capability exists here" (H11.4), and the design's own gap list names "The artifact
model" as a section not built (H11.1). The first critical journey stops at "the person chooses
among options the agent wrote".

**1.2 A Horizon panel is a question card, not an artifact.**
Premise: "Horizon already supports agent-generated panels and interactive surfaces." An agent
panel draws three shapes, `text`, `rows` and `question`, and only five of the grammar's sixteen
block types reach it; the other eleven come out as `unavailable` (H9.3). A `document` is shown as
plain text cut at 4,000 characters. `/surface` frames are not persisted [RECON,
`horizon-panels-artifacts-and-navigation.md` Q1]. The agent door has no file read or
write; a `file:` source may address six in-repo directories and nothing else (H9.1).

**1.3 Workbench's depth is in governing execution, not in holding knowledge.**
Premise: "Cognate Workbench provides a richer environment for knowledge work." Workbench has
capabilities, Experts, containment, metered egress and SEA-Forge authority over the socket. Its
knowledge surfaces are Expert memory with lexical retrieval and RealityTrace observations; it
has no notes, journals, insights or research records [RECON, `workbench-surfaces-capabilities-and-storage.md`
Q6].

**1.4 The artifact IP pipeline has a top and no bottom.**
Premise: "SEA-Forge already contains an artifact intellectual property pipeline." The stages,
identity, attestation, lifecycle and value-evidence rules are coded and tested (H14.1). But the
ledger records that registration reads are written only by the M8 conformance tests, the server
does not depend on the crate, the only door is `sea-forge artifact ...` with a file path, and a
document is `ArtifactType::Other` (H14.2).

**1.5 "Most functionality exists" holds for governance and fails for ordinary work.**
What exists: the P0 to P3 operation catalog with graduated burden (H1 to H3), two closed
declarative vocabularies (H9, H11), content-bound identity in three places (H10, H14, H15),
lineage and value-evidence shapes (H14), digest-pinned knowledge files and an append-only status
history, retrieval with citations in Context Kernel, and Git. What is missing is not wiring only.
Two pieces are new behaviour: a human edit path, and a producer that turns exact file revisions
into the records the pipeline consumes.

**1.6 There are three closed vocabularies and eleven things called "artifact".**
Sections 2 and 5 of this document.

**1.7 Two tier vocabularies use "intellectual" for different rungs.**
SEA-Forge code: Cognitive, Intellectual, Product, Capital. Canon: cognitive, information,
operational, intellectual assets (H14.3).

**1.8 Several convergence premises are not code yet.** [RECON, `convergence-baseline-digest.md` §4]

| Premise in the brief or in #135 | State on the integration branches |
|---|---|
| Workbench SQLite cutover (#139) | no code; PostgreSQL only (H11.6) |
| Stream replay and idempotency (#143) | no code |
| Sandboxed generated apps (#146) | no code; the surface grammar has no frame path (H9.1) |
| Trace correlation across four hops (T6) | Horizon sends no `traceparent`; CaseContext forwarding is half wired |
| `/desk` route (#140) | no code; `/workspace` already serves the desk |
| Gauntlet escalation (#145) | dropped on the integration branch while #145 mandates it |
| Retired surfaces (#150) | all still present on disk |

## 2. What "artifact" names today

| # | Mechanism | Where | Identity | Revisions | Person edits content? | Agent creates? | Stored |
|---|---|---|---|---|---|---|---|
| 1 | SDK artifact record | Cognate `packages/artifacts` | id, `sha256` content hash, `representations[]` | none; overwrite and tombstone | no, the client is read-only | yes, `RunContext.artifact` | DurableStore blobs (H10) |
| 2 | Desk panel | Horizon `horizon-panels` | `panel:<scope>:<id>` | version check; record kept after close | no | yes, P1, owner key | Horizon store (H9.4) |
| 3 | Surface frame | Horizon `/surface` | block id, per-block provenance | not persisted | intent commit only | not through the agent door | memory (H9.2) |
| 4 | Note, draft | Horizon store | per operator; note per day | conflict detection | yes, own text | no | Horizon store (H17) |
| 5 | Semantic surface | Workbench `src/cognitive/surface.ts` | surface id | none | no | yes, `surface.compose` | module memory (H11.2) |
| 6 | Capability bundle | Workbench `bundleStore.ts` | `<capabilityId>/<versionHash>` | version folders, active + 3 | through governed registration | through governed registration | app data home (H11.5) |
| 7 | Document, payload | Context Kernel | `doc_` + hash of location; `checksum` | `superseded_by` | through adapters | through adapters | SQLite and files (H7) |
| 8 | Run evidence artifact | SEA-Forge `sea-forge-evidence` | `ifl:hash:` pre-mint | append-only JSONL | not applicable | yes, the run writer | per-run `evidence.jsonl` (H14.2) |
| 9 | Artifact registration | SEA-Forge `sea-forge-artifact-ip` | `artifact-identity-v2` | stages, lifecycle | CLI | CLI | ledger (H14.1) |
| 10 | Project file | filesystem and Git | path, Git blob id | Git | yes, any native tool | inside governed runs | disk |
| 11 | graft node | `graft/*.md` | path | regenerated | notes only | the `graft` tool | files (H4) |

Row 10 is the only one where a person and an agent already change the same object with exact
history, and no GodSpeed surface presents it as editable.

## 3. The eight concerns

### 3.1 Artifact content and native representation

| Reference | Position |
|---|---|
| Claude Artifacts | a published page or file; source must be `.html`, `.htm` or `.md`; "A document that belongs in the codebase, such as a README, stays a file." [DOC] |
| Plannotator | the ordinary Markdown plan file stays canonical; the review surface is temporary [SRC] |
| OKF | Markdown with YAML frontmatter; every other file is an asset that a concept may point at (H5) |

All three keep the native representation. GodSpeed holds content in seven stores (section 2).
Position for review: a Project file is the canonical form of a text artifact. The SDK record
stays what it is, a content-addressed blob for run output, and is not extended into a document
store.

### 3.2 Interactive presentation and manipulation

| Reference | Position |
|---|---|
| Claude Artifacts | the person and the agent edit one page; nothing is locked; the person has the last word; a publish built on an older copy is refused and then merged [DOC] |
| Plannotator | review surface over the file; anchored comments; verdict returns as the approval decision [SRC] |
| OKF | none |

GodSpeed has the safer foundation and the weaker loop. A surface cannot carry code, every block
names its provenance, and an unlisted operation is refused (H1, H9.1). What it lacks is the edit
path and the stale-write rule applied to content. The brief's "bounded declarative interaction"
principle is already the implemented design in two places, so the question is not whether to
build such a system but how to make the two existing ones one.

### 3.3 Knowledge organization and exchange

Claude Artifacts keeps everything in one account store with share links and roles [DOC].
Plannotator keeps files in the repository. OKF defines bundles, a root `index.md`, a `log.md`,
path identity and untyped links, and forbids reading outside the bundle root (H5).

GodSpeed already has a digest-pinned file convention under `.agents/` with fixed roles for
specs, plans, evidence and reports, a generated code graph from a third-party tool, and a
retrieval engine. Position for review: adopt OKF's frontmatter on Markdown written to be read
across projects and sessions, and nothing else from it.

### 3.4 Artifact identity and revision

Claude Artifacts publishes versions. Plannotator's approval carries "the version the user saw"
[H12]. OKF identifies by path and leaves history to git.

GodSpeed already identifies content by digest in the SDK record, in `artifact-identity-v2`, in
the DomainForge `WorldRef`, in bundle version hashes and in RealityTrace's tree digest. Two
things do not exist: a revision chain on the SDK record, and a write anywhere that names the
revision it was based on, except Horizon answers and notes (H9.4, H17). Position for review: a
revision is a content digest; an artifact is a stable handle (a path in a Project, or a
registered id); every write through a GodSpeed surface names the digest or version it supersedes.
For files this needs no new mechanism beyond the precondition itself.

### 3.5 Semantic grounding

Neither Claude Artifacts nor Plannotator has one. OKF has a `resource` URI, untyped links and
`sources` for lineage, and says "OKF has no dedicated lineage field" (H16).

GodSpeed has `semanticRef` on the SDK record (H10), `SemanticAnchor` on registrations (H14.1),
and DomainForge `WorldRef` with recompute-and-compare verification (H15). The inventory reports
three coexisting equality regimes for a world: full-preimage digest in DomainForge and SEA-Forge,
closure-only pins in Horizon, syntax and equality in RealityTrace
[`domainforge-and-realitytrace.md` Q4]. Position for review: DomainForge stays the only semantic
authority. An OKF `resource` may name a `.sea` file. No semantics are added to OKF.

### 3.6 Authority and governance

Claude Artifacts has plan settings, share roles and a capability switch [DOC]. Plannotator rides
the harness permission gate and has "no login" in remote mode [SRC]. OKF says "Trust tiers are
advisory signals, not access control." [SRC]

GodSpeed's graduated catalog, SEA-Forge authority, seven separated settlement kinds and receipt
boundary are ahead of all three. The references add one rule worth adopting as policy: the
person's revision wins, and the agent merges.

### 3.7 Developmental maturity

Claude Artifacts and Plannotator have no notion of maturity. OKF has `status: draft | stable |
deprecated`, which is a currency flag.

GodSpeed has coded stages in SEA-Forge and a doctrine ladder in the canon. The canon's own stack
table assigns settlement classification to GodSpeed-Agent, which has no artifact primitive and
whose memory seams have no command-line caller [RECON, `agent-contextkernel-gauntlet-cep.md`].
Position for review: one vocabulary for the rungs (decision D1). OKF `status` is never shown as a
rung.

### 3.8 Evidence-backed value recognition

No reference system has it. OKF's `usage_count` is "a coarse signal" written by the producer
(H16). GodSpeed requires value evidence "outside the case that produced the artifact, never by a
mutable counter" (H14.1). No code records that a registered artifact was used in another case.
The nearest existing mechanism is Context Kernel citations, which tie documents into a run's
context. Whether those records can serve as immutable value-evidence references is unverified.

## 4. Working conceptual model

Definitions proposed for review. Each is chosen so that something already implemented satisfies
it.

| Term | Proposed meaning | Already satisfied by |
|---|---|---|
| Artifact | a unit of content with a stable handle | a path in a Project; a panel id; a registered `artifact_id` |
| Revision | the exact content of an artifact at one moment, identified by a digest | Git blob id; `sha256`; `contentHash`; `artifact-identity-v2` |
| Native representation | the form the content is stored in | Markdown, `.sea`, JSON, HTML, binary |
| Representation | a projection of one revision for a consumer | SDK `representations[]`; a surface block; a bundle's single HTML |
| Surface | a bounded, declared view of content, composed from catalogued blocks | `horizon.surface/3`; Workbench Semantic Surface |
| Editor | the place a revision is changed | Horizon panel operations; Workbench file tab; a native editor |
| Store | where bytes and records live | the Project working tree; the Horizon store; the DurableStore; the SEA-Forge ledger |
| Registration | the act that gives a revision a governed identity and the Cognitive stage | `sea-forge artifact` |

Three lifetimes, matching the brief's "ephemeral, working, durable and governed":

| Lifetime | Where it lives | What it costs the person | Example |
|---|---|---|---|
| transient | the conversation | nothing | an explanation in chat |
| working | a file in a Project, or a store record | one reversible write (P1) | a list, a note, a draft spec |
| governed | the SEA-Forge ledger | a reserved decision with evidence (P2 or P3) | a registered and attested revision |

Candidate invariants:

1. **One revision, one identity.** A revision is its digest. Two stores may hold it; it is still
   one revision.
2. **Persistence is not maturity.** Saving, exporting or pinning changes no stage. Registration
   itself claims only the Cognitive stage (H14.1).
3. **A cognitive artifact may die cheaply.** No registration, commit or approval is needed to
   create one, edit one or drop one. The canon asks for this; the catalog already prices it at
   P1.
4. **Editing is P1 inside one's own scope.** Anything that binds beyond it stays P2 or P3.
5. **A write names the revision it supersedes.** A write built on a stale revision is refused,
   and the refusal says so.
6. **The person's revision wins a race with an agent's.** The agent merges and writes again.
7. **Agents compose declared blocks.** They never emit markup or code for ordinary interaction.
8. **A surface is a view.** It may become the only copy of durable content only by being pinned
   to a file.
9. **Metadata describes; SEA-Forge settles.** OKF frontmatter, trust tiers and `usage_count` are
   never read as authority, stage or value.
10. **The write path records the context.** Actor, case, trace and the digests before and after
    are written by whatever changes the content. They are not reconstructed later from a
    transcript.
11. **Exact revision is preserved when native tools change a file** by comparing the digest at
    each open with the last digest seen, and by Git at commit. A change made outside GodSpeed is
    recorded as "changed outside GodSpeed, digest A to B", never attributed to an agent.

## 5. Candidate adoptions

### 5.1 Necessity test for changes to Horizon's contract (ruling R1)

Each row asks: which journey fails without the change, what is the smallest change, which
protective property does it touch, and what is the alternative that changes nothing.

| Id | Change | Journey that fails without it | Smallest change | Property touched, and how it is kept | Alternative that changes nothing |
|---|---|---|---|---|---|
| HC1 | catalog rows for person content edits, class P1 | collaborative thinking | new rows; the catalog already holds rows with `binding: reserved` for later stages | none; a listed row keeps the catalog closed | none: the agent door refuses every `human.*` operation (H3) |
| HC2 | content operations on one panel block type | collaborative thinking | add, remove, move, rewrite on `rows`, each naming the panel version | "Text is only ever shown as text" (H9.3) is untouched | a `multiselect` question lets the person choose among agent-written options only |
| HC3 | `file:` sources may address registered Project roots, read-only | knowledge development, native project work | add registry-backed roots to the six in-repo roots | "Nothing here can address a secret, a sibling repository, an absolute path or a parent traversal" (H9.1): kept by resolving only against registered roots and reusing the refusals in `workspaceFiles.ts:8-14` | none: no Project document can be shown at the desk today |
| HC4 | a document block that renders a closed Markdown subset, with raw HTML disabled | knowledge development, if documents are read at the desk (today a document is plain text cut at 4,000 characters, H9.3) | one block type and one renderer with a fixed element set | "No string in the grammar is ever interpreted as code" (H9.1): kept because the renderer emits a fixed set of elements and never passes markup through | a reference card that opens the file in Workbench or a native editor |
| HC5 | a person's annotation on a block: selection plus note, returned like an answer | improves the first journey and the review pattern | one operation beside `human.answer` | same as HC2 | the person types a free-text answer |
| HC6 | unpinned panels leave the board when the session ends | failure mode: clutter | a lifetime field on the panel record | none | the agent removes its own unpinned panels; `surface.remove` exists (H2) |
| HC7 | `answer.route` and `ask.withdraw` admitted at the agent door | the agent cannot say an answer was handled | a door fix | none: both rows are already catalogued as P1 (H2) | none |

HC1 to HC3 are necessary: a named journey cannot pass without them. HC4 is a judgment (D3).
HC5 and HC6 should wait until the agent-side rule and HC2 have been tried. HC7 is a defect.

### 5.2 Adoptions

| Id | Adoption | Order in the mandate | New subsystem? |
|---|---|---|---|
| A1 | a stated creation rule in the panel catalogue and agent guidance | expose | no |
| A2 | person content edits with revision preconditions (HC1, HC2, HC7) | minimally extend | no |
| A3 | Project files as first-class artifacts (HC3; a Workbench file write; a save-to-file from Horizon) | expose, connect, minimally extend | no |
| A4 | one surface vocabulary: a boundary mapper now, a shared package when a surface must cross | consolidate | no |
| A5 | the review-surface pattern on Decide cards | adapt a pattern | no |
| A6 | the missing SEA-Forge producer and a door reachable from the environment | connect, minimally extend | no |
| A7 | OKF v0.3 frontmatter on Markdown knowledge files | absorb a standard | no |
| A8 | reuse evidence from Context Kernel citations | expose | unverified |
| A9 | official Agent Skills through the Workbench skill mechanism | absorb selectively | no |

### 5.3 Each adoption

**A1. A stated creation rule.**
Benefit: an agent externalises content when it helps, using a P1 operation that already exists.
Integration burden: a paragraph in `GET /desk/panels/catalogue` (H17) and in the agent guidance;
no runtime change.
Compatibility: none affected.
Security: none; the agent still chooses among catalogued operations.
Maintenance: one paragraph.
Acceptance: given a conversation in which the person must keep track of five or more items, the
agent publishes one panel with a `rows` block and names its step; given a two-item answer, it
publishes none; the board never holds more than eight open panels, and an agent that would
exceed the limit removes one of its own unpinned panels first.

**A2. Person content edits with revision preconditions.**
Benefit: the first journey passes; the canon's "transcript worship" failure gets a counterweight
because the list, not the chat, is what both parties change.
Integration burden: Horizon only. Catalog rows, panel-model operations, one field on the panel
record for the content version, desk controls, tests. HC7 is a door fix already described in the
Horizon inventory.
Compatibility: the catalog is designed to gain rows. The panel record gains a field; older
records read as version one.
Security: P1, ownership `person_owns_board` (the ownership already used by `human.pin`, H3). An
edit by a second agent key is refused, as it is for `annotate` (H2).
Maintenance: one operation family, tested by model tests without a screen (H9.4).
Acceptance: given an agent panel with a `rows` block at version n, when the person adds a row,
the record advances to n+1, the person's actor reference is on the change, and `read_responses`
returns the change; when the person submits an edit built on n after the agent published n+1,
the edit is refused with words that tell the person to look again, and nothing is stored.

**A3. Project files as first-class artifacts.**
Benefit: journeys two and three pass; a document is the same object in Horizon, Workbench, a
terminal and an agent run; nothing is copied.
Integration burden: the `file:` root extension in Horizon (HC3); a save-to-file operation in
Horizon (P1) that writes a panel's rows or a note into a registered Project root; a
`workspace.file.write` beside `workspace.file.read` in Workbench (operator only); a
digest-before-write precondition on all three.
Compatibility: depends on #140's Project registry for the list of roots. Until it exists, a
configuration list can stand in and must be labelled as such.
Security: every path resolves inside a registered root; the refusals in `workspaceFiles.ts:8-14`
are reused; writes are atomic (temporary file and rename); an agent run cannot call the
Workbench write; a phone session cannot call the Horizon write unless a row says so.
Maintenance: three small operations in two repositories, one shared rule.
Acceptance: a file under a registered root renders at the desk through a `document` block whose
`source` names the file; a path that escapes the root, a symlink whose target is outside it, and
a protected path are each refused; in Workbench a write that names a stale digest is refused and
the file is unchanged; after an edit in a native editor, opening the file in either surface
records "changed outside GodSpeed" with both digests.

**A4. One surface vocabulary.**
Benefit: one validator, one set of drawers, no name that means two shapes (H11.3).
Integration burden: now, a mapper with one Horizon shape per Workbench block, tested on both
sides. Later, one package both surfaces read, with Workbench's `intent`, `lifetime`, `purpose`
and `relatedCase` kept as surface-level fields because Horizon's grammar has no equivalent.
Compatibility: Horizon's grammar already carries a previous-version reader
(`SURFACE_SCHEMA_PREVIOUS`, H9.1), so a version bump has a precedent.
Security: unchanged; both grammars are strict.
Maintenance: the mapper is small; the package removes a duplicate.
Acceptance: every Workbench block has exactly one Horizon mapping, checked by a test that fails
on an unmapped or twice-mapped block; no block name maps to two shapes.
Necessity trigger for the package: the first journey that must move a surface from Workbench to
the desk. Before that, the mapper is enough.

**A5. The review-surface pattern.**
Benefit: a person reviews the exact revision under decision where the decision is made, and the
comments return as data.
Integration burden: a Decide card that binds a `document` block to a revision; comments returned
through the answer channel as structured entries carrying the revision digest.
Compatibility: P2 evidence rules are unchanged; the card adds a view, not an authority.
Security: comments are text and are shown as text; no markup is rendered unless HC4 is adopted.
Maintenance: one card type.
Acceptance: given a P2 Decide request about a document revision, the card shows that revision
and its digest; the person's comments reach the agent with the same digest; approving a revision
other than the one shown is not possible.

**A6. The SEA-Forge producer and a door.**
Benefit: journeys five and six can start; the pipeline stops being reachable only from a shell.
Integration burden: a command or verb that writes `artifact_evidence` for a file at a known
digest; a decision on what stands in for `run_id` when a person wrote the file; a P3 row in
Horizon for registration and attestation; a server verb, since the server has none (H14.2).
Compatibility: depends on T6 for the trace correlation on the record, and on a ruling for
`ArtifactType` values beyond `Other`.
Security: P3 with separation of duty, as the CLI already requires (`--approver-role R-SO`,
H14.1). Nothing in this adoption weakens the rule that identity changes with content.
Maintenance: one producer, one verb, both covered by the existing M8 conformance style.
Acceptance: given a file at digest d, the producer writes an `artifact_evidence` record whose
`sha256` equals d; registration then succeeds with the Cognitive stage; registering the same
content twice gives the same `artifact_id`; changing one byte gives a different id, and an
attestation on the first does not apply to the second.

**A7. OKF v0.3 frontmatter.**
Benefit: Markdown knowledge becomes readable by any OKF consumer, including agents in other
projects, with one key.
Integration burden: `type:` on files meant for exchange; an `index.md` with `okf_version: "0.3"`
in each chosen bundle root; `x-godspeed-*` keys for case and trace identifiers (H16). A
validator in Bun or Rust for CI, because the official one is Python and a default Cell has none.
Compatibility: files without `type` are skipped by rule (H5), so `AGENTS.md` and existing reports
are unaffected. graft nodes are not touched.
Security: none; frontmatter is data. A `verified` line is a claim, not a receipt.
Maintenance: a validator of about a hundred lines and a pinned version to revalidate on each
minor release.
Acceptance: a file whose only frontmatter is `type: report` validates; a file with no frontmatter
is skipped and does not fail the bundle; the validator runs in CI without Python; no service,
database or runtime is added.

**A8. Reuse evidence from citations.** Unverified. If Context Kernel records which documents
entered which run's context, a registered artifact cited by a run in another case is a candidate
`ValueEvidenceRef`. Acceptance, after verification: a citation of a registered revision from a
run in a second case yields one immutable value-evidence reference naming both cases and the
digest; a citation from the producing case yields none.

**A9. Official Agent Skills.** Each skill is checked for its license and for the tools it
assumes before it is installed through the existing Workbench skill mechanism. `doc-coauthoring`
is not taken without a license. No skill may bring FFmpeg into a default install (H13).

## 6. Counter-arguments

**Against files as the canonical working artifact.**
An uncommitted file has no authorship and no history, and a native editor can change it with no
record. The model answers with invariant 11: the write path records what it can, and an external
change is recorded as external. That is honest and weaker than a store that sees every write. The
alternative, keeping working content in the Horizon store, gives full recording and no
continuity. The brief asks for continuity, so the trade goes to files. The cost is real: until a
file is committed, "who changed this" is known only for changes made through GodSpeed.

**Against adding content editing to panels.**
The panel model was built for questions with fixed wording. General editing turns the desk into
a document editor inside a grammar that shows text only. Limit: HC2 covers one block type.
Anything richer opens in Workbench or a native editor. The rework risk is that a later
file-backed panel would re-implement the same operations; the mitigation is to define the
operation vocabulary once, on the block, and apply it to file content through a mapper.

**Against consolidating the vocabularies now.**
No journey today moves a surface between the two products, and convergence is changing both
repositories. A shared package now would collide with that work. Hence the mapper first and a
named trigger for the package.

**Against OKF.**
The benefit is unproven until a second consumer exists; the specification is pre-1.0 and has
moved twice. The cost is one key per file and a small validator. Adopt it where exchange is the
point, not everywhere.

**Against building the producer before there is anything to register.**
Nothing can be registered until exact revisions are a normal output of work, which A3 provides.
So A6 follows A3.

**Against proactive creation.**
More surfaces compete for attention, and a stale list is worse than none. Existing bounds: eight
open panels, a pinned flag, the owner key. Proposed bound: the agent's own rule to remove its
unpinned panels, tried before HC6.

**Against taking Anthropic's skills.**
They are written for Claude's harness and assume tools that a Cognate run may not have. Take
them as references and install one only after checking what it calls.

**Against adopting the Plannotator pattern on Decide cards.**
A review surface on every P2 decision makes each decision slower. Make it an option the person
opens, not a step everyone passes.

## 7. The seven journeys

| Journey | Works today up to | Stops because | Smallest change |
|---|---|---|---|
| Collaborative thinking | the agent publishes a panel (P1); the person selects among options; the agent reads the answer | the person cannot add, remove, reorder or rewrite; the agent cannot close an answer (HC7) | A1, A2 |
| Knowledge development | a person or an agent run writes a spec file with native tools | no derivation record from list to spec; the spec cannot be shown at the desk; `file:` reaches six in-repo directories | A3, A7, then HC4 if documents are read at the desk |
| Native project work | the Workbench Files tab lists and reads the file | nothing lists it at the desk; nothing says "produced by run R" | A3 (read side), digest-on-open |
| Interactive application | nothing | #146 has no code; the surface grammar has no frame path | stays with T10; the planned null-origin frame with read-only snapshots and Decide-gated `proposeAction` is sufficient for an app that operates on artifact data, provided the app never writes the artifact itself |
| Governed development | a shell user runs `sea-forge artifact ...` | no producer for the records registration reads; no server verb | A6 |
| Organizational reuse | nothing records reuse | no mechanism ties a citation to a registered revision | A8 after verification, then A6 |
| Recovery | panels survive a restart [RECON, Horizon Q10]; notes and drafts detect conflicts (H17) | no digest precondition on file writes; no replay (#143) | A3's digest precondition; #143 for streams |

On the fourth journey the brief asks for three distinctions. An application is an **artifact**
when it is a registered bundle. It is a **surface for another artifact** when it receives a
read-only snapshot of that artifact and may only propose changes. It is a **capability** when it
is registered as a workflow or skill. The planned #146 design supports the second and third; the
first is the bundle store that already exists (H11.5).

## 8. Smallest coherent increments

| Increment | Contains | Proves |
|---|---|---|
| A. The same list in two hands | A1, A2 (HC1, HC2, HC7) | a person and an agent change one object, with no lost write |
| B. The same file in three places | A3 (HC3 read side, save-to-file, Workbench write), A7 | one revision is the same object at the desk, in Workbench and in a terminal |
| C. The bridge | A6 | an exact revision can be registered, and attestation does not transfer |
| D. One vocabulary, reviewed in place | A4 mapper, A5 | no block means two shapes; a person reviews the revision being decided |
| Later | A4 package (on its trigger), A8, A9, HC4, HC5, HC6 | |

Each increment is gated by the decisions in section 9 that it touches. None needs a new store,
service, package or interface: A, B and D add operations and rows to existing surfaces; C adds one
producer and one verb to an existing pipeline.

## 9. Decisions that need the owner

| Id | Question | Recommendation | Options | Impact of getting it wrong |
|---|---|---|---|---|
| D1 | Which tier vocabulary is authoritative: SEA-Forge's `ArtifactStage` or the canon's ladder? | keep SEA-Forge's four names in code; record the mapping in the vocabulary ledger; stop using "intellectual assets" for the top rung in prose that crosses systems | adopt one; rename the other; keep both with a written map | a reader takes a second-rung artifact for a top-rung asset |
| D2 | Where does working content live by default? | in a Project file when it should outlive the session or be reached by native tools or Workbench; in the Horizon store only while it is a panel, a note or a draft | files; Horizon store; both with a rule | content trapped in one surface |
| D3 | Are documents read at the desk (HC4)? | decide after increment A, when there is evidence of people leaving the desk to read a spec | add a closed Markdown block; a reference card only | either a large change made early or a desk that cannot show its own specifications |
| D4 | What is the SDK artifact record for? | run output only; state it in the specification; do not extend it into a document store | run output; document store; retire it | a second document store beside files |
| D5 | When does one surface vocabulary become one package? | at the first journey that must move a surface from Workbench to the desk | now; at the trigger; never | duplicate validators, or a collision with convergence work |
| D6 | Which directories are OKF bundles, and who validates? | directories whose Markdown is read across projects; validation in CI by a Bun or Rust check | CI only; also at save time | an unpinned convention, or Python in a default Cell |
| D7 | Do generated apps stay a separate capability mounted outside the surface grammar? | yes, as #146 specifies; artifact work does not wait for T10 | separate mount; a surface block | coupling the first increments to an unbuilt ticket |
| D8 | Is "the person's revision wins" the rule for human and agent races? | yes | person wins; agent wins; first write wins | silent loss of a person's edit |
| D9 | May Horizon read and write registered Project roots on the operator's behalf in a Hardened Gateway Cell? | read first; write as a P1 row; decide against #138's profiles | yes; read only; no | Horizon's authority widens without a profile decision |
| D10 | Plannotator: pattern only? | pattern only | pattern; vendored bridge; integrated capability | a second host application with no login in remote mode |

## 10. Assumptions to revalidate when the convergence work settles

| Assumption made here | Depends on | How to revalidate |
|---|---|---|
| Panels, notes and drafts stay in a store that survives restarts | #139 SQLite cutover | the restart test in Horizon Q10 after the cutover |
| Edit changes reach a second device without silent loss | #143 replay | the replay tests named in #143 |
| A registered Project root exists to bind `file:` to | #140 | the Project registry on the integration branch |
| A registration record can carry a trace identifier | T6 (#142) | `(trace_id, case_id, assignment_id, world_ref)` in authority logs |
| Generated apps do not need a surface block | #146 | the mount #146 implements |
| The agent can close an answer | HC7 | `desk-agent-door.test.tsx` |
| `agent.surface.publish` remains P1 | the catalog after #138 | `operations.yaml` |
| One Cognate SDK version is in both consumers | #137 | the version gate script |
| Gauntlet's disposition | #145 against the integration branch | the branch state |
| GodSpeed-Agent plays no part | #135 NG4 | unchanged |

## 11. Deliberately outside the first increments

- A general document editor at the desk.
- Any new artifact store, database or service.
- Replication of working content between Cells (#135 NG5).
- Distributed simultaneous editing of one file.
- Typed relationships in OKF; the specification defers them.
- Value recognition beyond the producer and the citation check.
- Retiring the SDK artifact package before D4 is decided.
- Anything that waits on #146.
