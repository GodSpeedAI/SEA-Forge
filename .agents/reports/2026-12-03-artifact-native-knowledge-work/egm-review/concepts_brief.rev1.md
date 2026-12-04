# Artifact-native human–agent knowledge work

* **Author:** Sam Prime
* **Date:** 2026-12-03
* **Status:** brainstorm brief after the Goldfish review. Input to `/egm-draft`. Research and
  review records are in the same directory: `README.md`, `cross-reference-synthesis.md`,
  `convergence-ledger.md`, `external-reference-research.md`, `recon/`, `egm-review/`.

## Overview

People and agents in GodSpeed work on the same content today only when that content is a file in
a Git repository. In the two live surfaces they cannot. At the desk (Horizon) a person may
answer, pin, close and open an agent's panel but may not change one word of it. In Cognate
Workbench a person may look at a file but not save a change. The agent at the desk can produce
only a panel. SEA-Forge can register, attest and promote an artifact, but nothing outside its own
tests writes the records registration reads, and its server has no registration verb.

This brief proposes to close that gap without building an artifact platform. It gives content
three homes that already exist, each priced by how long the content should live, and adds one
bounded set of operations between them:

1. **Desk records** in Horizon hold first-rung work that should be cheap to make and cheap to
   drop: lists, notes, drafts. A person edits them at class P1. They are never the record of
   content meant to outlive the desk.
2. **Project files** hold work worth keeping: specifications, reports, anything a native tool or
   another session must open. Git supplies identity and history.
3. **The SEA-Forge ledger** holds governed revisions. It stays the only intellectual-property
   pipeline and the only settlement authority.

Two one-way steps join them: *save to file* moves desk content into a Project, and *register*
moves an exact file revision into the ledger.

Six fresh-context reviewers raised 66 findings against the first version of this idea: 12
blockers, 33 major, 21 nits. Most were accepted and changed the brief. The three that changed it
most: "revision" had two meanings; a person's edit could be refused and discarded, or silently
overwritten by the agent's next publish; and the desk store was built for eight question cards,
not for co-edited content. The brief keeps panel editing only because a desk agent has no other
output, and it now carries the preconditions the review showed were missing.

The brief does not delete anything today. It avoids building five things instead: a Workbench
artifact model, a document store, a UI composition system, an OKF runtime, and a Plannotator
integration. That is a smaller outcome than the convergence mandate asks for, and section
Analysis 5.6 says so plainly.

## Analysis

### 1. Definitions used in this brief

| Term | Meaning here |
|---|---|
| artifact | content with a stable handle. Three handles exist: a panel id, a path in a Project, a registered SEA-Forge id. Other things the code calls "artifact" are named differently below. |
| revision | the exact content of an artifact at one moment, identified by a content digest (`sha256`). A revision is never a counter. |
| run-output blob | what `packages/artifacts` in the Cognate SDK stores: bytes with a digest, written by a run. Not a working artifact. |
| panel | a card on the desk board that an agent publishes or a person opens. A panel holds `text`, `rows` and `question` items. |
| surface grammar | Horizon's closed block vocabulary, `horizon.surface/3`: strict schemas, provenance on every block, no code, no markup. |
| Semantic Surface | Workbench's separate seven-block vocabulary. Same nouns as Horizon for six blocks, different shapes. |
| desk | Horizon. The person's daily surface. |
| Workbench | Cognate Workbench. The execution and governance surface. |
| Project | a repository or working directory attached to a Cell. |
| Cell | one isolated host or trust boundary with its own policy, authority socket and stores. |
| run | one execution of an agent work unit in Workbench. |
| P0 to P3 | Horizon's price for an operation, from its closed catalog. P0 reads. P1 is reversible work inside the caller's own scope and works offline. P2 changes shared state and, in the target design, needs a WebAuthn presence-and-verification assertion bound to the operation. P3 commits an external commitment with separation of duty. Anything unlisted is PX and refused. Workbench's readiness tiers (P02, P03, P05) and SEA-Forge's proof levels (P1 to P4b) are unrelated numbering. |
| Assignment | three different things. A *Case Assignment* is an issued attempt on a case obligation. A *Case-Step Correlation* is Horizon's `assign:<case>:<step>` label. An *Expert Assignment* is durable Workbench work. This brief always names the kind. |
| rung | a step of maturity. SEA-Forge code names four stages: Cognitive, Intellectual, Product, Capital. The CognitiveOS canon names four rungs: cognitive, information, operational, intellectual assets. "Intellectual" is the second stage in code and the fourth rung in the canon. Until decision D1 this brief writes "stage (canon rung)". |
| first-rung work | notes, sketches, lists, captures: content whose purpose is thinking. The canon says most of it should die cheaply. |
| OKF | Open Knowledge Format, specification v0.3: Markdown with YAML frontmatter whose only required key is `type`. |
| trace tuple | the planned correlation key `(trace_id, case_id, assignment_id, world_ref)` from SEA-Forge issue #142. Not implemented yet. |

### 2. What is wrong today

1. **No person can change what an agent produced** in either live surface. Horizon's person
   operations on a panel are `human.answer`, `human.pin`, `human.panel.close` and
   `human.panel.open`. Workbench states in `workspaceFiles.ts`: "Read-only: no write capability
   exists here."
2. **A desk agent has one output.** Its door offers `show_surface`, `ask_human`, `annotate`,
   `arrange` and `read_responses`. "No tool produces or references files or artifacts."
3. **The desk store is small and light by design.** Every panel command lists the whole answers
   collection for the tenant and filters in memory (`panel-answers.ts:112-120`). Records are
   compared and rewritten whole and never deleted (`panel-records.ts:216-229`). Writes run one
   at a time in one queue.
4. **An agent's update replaces a person's work.** `show_surface` on an existing panel replaces
   the non-question blocks with whatever the agent sends and guards only questions
   (`panels-model.ts:199-226`).
5. **SEA-Forge's pipeline has a top and no bottom.** Stages, identity and attestation are coded
   and tested. Registration reads ledger records that only the M8 conformance tests write. The
   server does not depend on the crate. The door is `sea-forge artifact ...` with a file path.
6. **Three closed vocabularies** exist, two of which share six block names with different shapes.
7. **Attribution is thinner than it looks.** A panel record keeps only the first publishing key.
   The conversation log is "Never fails the move it describes": a row that could not be kept is
   missing (`app.ts:3198-3208`). No `trace_id` exists anywhere in Horizon or Workbench.

### 3. The model: three homes, four lifetimes

| Lifetime | Where it lives | What it costs | Example | How it leaves |
|---|---|---|---|---|
| transient | the conversation | nothing | an explanation in chat | it does not |
| working | desk records in Horizon | one reversible write (P1) | a list, a note, a draft | save to file, or dropped |
| durable | a Project file | a save; a commit when it should be kept | a specification, a report | register |
| governed | the SEA-Forge ledger | a reserved decision with evidence (P2 or P3) | a registered, attested revision | a stage transition |

The two one-way steps:

- **Save to file** exports a panel's `rows` or a note into a registered Project root as a file.
  It stamps the digest of what it wrote on the panel record and then severs the link. The panel
  does not track later edits of the file. If a continuing link is ever wanted, the file becomes
  canonical and the panel is a digest-checked view of it, as a separate proposal.
- **Register** records an exact file revision in the ledger at the Cognitive stage. Identity is
  `artifact-identity-v2`, a hash of the artifact type and the content digest, so changed content
  is a different artifact and an attestation cannot transfer to it.

### 4. Rules the design must keep

1. **A revision is a content digest.** A panel's digest is computed over its editable blocks when
   written. The store's version number is a transport detail and is never called a revision in a
   contract, a catalogue or frontmatter.
2. **Persistence is not maturity.** Registration itself claims only the Cognitive stage.
3. **First-rung work may die cheaply.** No registration, commit or approval is needed to make,
   change or drop it.
4. **A write names the revision it supersedes.** A write built on a stale revision is refused, and
   the refusal says so.
5. **A refused person's edit is never discarded.** The desk keeps what the person typed, shows
   what changed and who changed it, and offers one action that re-applies the edit on the current
   revision.
6. **The person's revision wins.** After a person's edit, an agent's put that does not name the
   current content digest is refused by the server. The server enforces this, so it also holds
   for an older client and after a rollback.
7. **The agent merges through catalogued steps.** It reads the change record, rebases its block
   on the person's revision, and publishes naming the new digest. No tool, authority or diff is
   implied beyond those P1 operations.
8. **Agents compose declared blocks.** They never emit markup or code for ordinary interaction.
9. **A surface is a view.** Content meant to outlive the desk is exported to a file.
10. **Metadata describes; SEA-Forge settles.** OKF frontmatter, trust tiers and `usage_count`
    are never read as authority, stage or value.
11. **Every content write and every refusal appends a durable record**: actor, the principal on
    whose behalf it acted, prior digest, new digest, time, case. Person edits and agent puts get
    their own record kind, separate from answers. A change detected outside GodSpeed is recorded
    once per path and digest pair.
12. **Exact revision survives native tools** by comparing the digest at each open with the last
    one seen, and by Git at commit. A change made outside GodSpeed is recorded as external and is
    never attributed to an agent.
13. **Stop rules.** No new store, service or subsystem. No second copy of content that stays
    linked to its source. No parallel identity. No panel as the record of content beyond the
    desk. A proposal that needs any of these is out of this concept.

### 5. What the review found, by lens

#### 5.1 Simplicity and reuse

- **Strongest objection.** The filesystem plus Git already is an artifact system with exact
  identity, shared editing and real history. Everything else in the concept (panel edit
  operations, a change record, a producer, a server verb) duplicates machinery Git and the ledger
  already have, and risks building a second platform one increment at a time.
- **Accepted.** The read-only step goes first. The surface-vocabulary mapper is dropped: no
  journey moves a surface between products. The review card on Decide is deferred. The OKF
  validator is not written. The SEA-Forge "producer" shrinks to generalising the existing
  evidence writer, which already mints pre-mint identity for one artifact type.
- **Not accepted as stated.** "Do files first and decide panel editing later." A desk agent
  cannot write a file, so files first would mean giving desk agents file write, a larger
  authority change than a P1 edit on a panel. First-rung work is also meant to die cheaply,
  which a file in a Project working tree does not.
- **Reused rather than built.** Workbench's path guards in `workspaceFiles.ts` (root
  containment, symlink refusal, protected paths, size bounds); Horizon's existing conflict rule
  for notes and drafts; DomainForge's recompute-and-compare `verify_identity` as the pattern for
  a registration check; the `horizon-refusals` collection for durable refusals.

#### 5.2 Cost

- **Strongest objection.** The desk store is built for a board of eight question cards per
  person: full-collection scans per command, append-only history, whole-record rewrites, one
  queue, nothing deleted. Co-edited content multiplies its write rate, so the cost of each edit
  grows with accumulated history and each `read_responses` poll grows with the unreplied backlog.
- **Accepted as preconditions for panel editing.** A per-panel query instead of the tenant-wide
  scan. A retention rule per record class. A record-size budget for editable blocks below the
  grammar's 500 rows and 12 columns. Responses scoped per panel with a cap and overflow words.
  A write cap and refusal above it for file writes. Hash caching keyed on size and modification
  time. A bound on entries per ledger stream before the registration verb.
- **To be measured, not assumed.** The catalogue an agent reads before building a panel is about
  8.2 KB, two to three thousand tokens, per publishing agent. The brief sets no token budget of
  its own; increment 1 is gated on measuring an edit round trip and a poll against a store
  seeded with a year of records.

#### 5.3 Observability

- **Strongest objection.** "Who changed this revision, and on whose behalf" cannot be answered in
  three of the four write paths. A refused edit appears as desk prose, a store record, a
  Workbench refusal, nothing at all from a native editor, and per-run evidence, with no shared
  identifier.
- **Accepted.** Rule 11. Records carry `case_id`, digests and actor now and gain `trace_id` when
  the trace tuple lands, because that tuple does not reach desk records. Refusals are structured
  and durable, not prose in a best-effort log. The last-seen digest gets a named store, a scope
  and an update rule, and its first-open behaviour is "record the digest seen; assert nothing
  about who wrote it". A verify operation beside registration recomputes the digest at the
  handle and compares it with the record.
- **Minimal signal set:** stale-digest refusals, registration mismatches, external changes
  detected, panels published and removed per agent, conversation rows that could not be written.

#### 5.4 Ergonomics

- **Strongest objection.** Preconditions alone distrust the wrong party: the first version
  discarded a person's stale edit while telling the agent to merge and retry.
- **Accepted.** Rules 5 and 7. Each person operation gets one control: add a row, remove a row,
  move a row up or down, rewrite a cell. Content a person cannot change is marked read-only.
  A refusal states four things: the revision expected and the revision found, who changed it and
  when, whether the person's input was kept, and the one action that recovers. The agent's
  creation rule has one home, the panel catalogue, and its numbers are defaults to be tuned from
  measurement. The creation rule also says when to prefer a file: when the person will need the
  content from another tool or after the case closes.
- **Definitions first.** This brief opens with a glossary because eleven mechanisms were called
  "artifact" before the word was defined.

#### 5.5 Migration and compatibility

- **Strongest objection.** Panel editing collides with a deliberate contract in one place:
  answers are fingerprint-pinned agreements closed only by `answer.route`, which the door
  currently refuses; the operation class is a one-way decision; the catalog is a versioned
  manifest with a pinned specification hash and an owner-decision field; and three active
  tickets touch the same desk routes.
- **Accepted.** Content changes get their own record kind and never ride the answers collection.
  The class of a person's content edit is settled before release (decision D11). Each catalog
  change bumps the manifest version and records a fresh owner decision and specification
  reference; removed rows stay listed as refused. The grammar moves to `/4` with a
  previous-version reader that turns an unknown root into a typed refusal rather than a failed
  panel. Project roots are keyed by the identity the Project registry will use. Increment 2
  waits for the SDK version gate (#137).
- **Corrected.** Horizon panels do not depend on the Workbench SQLite cutover (#139); Horizon
  already runs the SQLite store. The real dependency is Workbench's store, which holds the
  last-seen digests for file writes. A missing baseline is recomputed from the file or Git and
  the reconstruction is recorded; it is never accepted silently.

#### 5.6 Long-term debt

- **Strongest objection.** The concept rests exact identity on the one store without write
  discipline, the uncommitted working tree, and defers the repair to a ticket it does not own.
- **Accepted, with a boundary.** Uncommitted files carry attribution only for writes made through
  GodSpeed. That is stated, not hidden. Git at commit is the record for everything else. Increment
  2 is gated on the test in section 7.
- **The honest count.** The first four increments add a bounded set of operations to live
  surface: catalog rows, a grammar version, two file operations, one record kind, one export, one
  verb, one verify operation. They delete nothing. The reductions are things not built: the
  Workbench artifact model, a document store, a UI composition system, an OKF runtime, a
  validator, a vocabulary mapper, a Plannotator integration. The retirements in #150 belong to
  #150. Every added operation carries a stop rule, and the ledger is re-baselined after #150.
- **OKF.** `x-godspeed-*` keys are internal and stripped before a file leaves the Cell. The
  convention is abandoned if no second consumer appears within the period set in decision D6.

### 6. The seven journeys as plain steps

| Journey | Steps that work today | Where it stops | What makes it pass |
|---|---|---|---|
| Collaborative thinking | the agent puts a list on the board; the person chooses among options; the agent reads the answer | the person cannot add, remove, move or rewrite; the agent cannot say an answer was handled | increments 0 and 1 |
| Knowledge development | a person or a Workbench run writes a specification with any tool | nothing links the list to the specification; the desk cannot show the file | increments 0 and 2 |
| Native project work | the Workbench Files tab lists and reads the file | the desk cannot show it; nothing says a run produced it | increment 0 |
| Interactive application | nothing | issue #146 has no code and the grammar has no frame path | stays with #146; not in this concept |
| Governed development | a shell user runs `sea-forge artifact ...` | no producer; no server verb | increment 3 |
| Organizational reuse | nothing records that a registered revision was used elsewhere | citations are not yet shown to be usable as value evidence | after increment 3; unverified |
| Recovery | panels survive a restart; notes and drafts detect conflicts | no digest precondition on file writes; no replay (#143) | increments 1 and 2 |

### 7. What would overturn this

| Claim | Evidence that would overturn it |
|---|---|
| First-rung work belongs in desk records, not files | a list that a person needs from a native tool within minutes of its creation, in ordinary use |
| Panel editing is the smallest way to the first journey | a governed file write for desk agents that costs less authority than a P1 panel edit |
| Desk records can carry co-edited content | the increment 1 measurement: an edit round trip or a poll whose latency or payload grows with the seeded history, or a fix that needs a storage-layer change |
| Files can carry durable content | the increment 2 test: one file edited in interleaved native, terminal, desk and Workbench sessions over weeks, showing any lost or wrongly attributed change |
| The bridge is worth building | a real P2 or P3 decision that needs a registered, attested revision and has no path to one |

## Goals vs. Non-Goals

**In-scope goals**

- A person can add, remove, move and rewrite rows of a list an agent published, and the agent
  sees each change and continues on the same list.
- A Project document can be shown at the desk, read-only, with a typed refusal for any path
  outside a registered Project root.
- Desk content can be exported once into a Project file, and a person can save a change to a
  Project file in Workbench, each write naming the revision it supersedes.
- An exact file revision can be registered in SEA-Forge through a door that is not a shell, and a
  later check can show whether the file still matches the registration.
- Every content write and refusal is attributable after the fact to an actor, a principal, a
  case and two digests.
- One revision identity, a content digest, across desk records and files.
- OKF `type` frontmatter on Markdown written to be read across projects, with no runtime.
- Horizon contract changes limited to those a named journey needs, each recorded in the
  manifest's own change protocol.

**Out-of-scope non-goals**

- Any new artifact store, service, database, daemon or UI composition system.
- A general document editor at the desk, and rendering Markdown in surfaces (decision D3).
- Simultaneous editing of one file from two places, and any replication between Cells.
- Typed relationships in OKF, which the specification defers.
- Generated applications, which stay with issue #146.
- A shared surface-vocabulary package before a journey needs one.
- A validator for OKF.
- Integrating or vendoring Plannotator or any open-artifact project.
- Retiring the SDK run-output blob store before decision D4.
- Any change to an active convergence branch.

## Alternatives Weighed

| Option | Rejected or deferred because |
|---|---|
| A new artifact service or store | the brief forbids it; three homes already exist; it would be a second source of truth |
| Files only: give desk agents a governed file write | a larger authority change than a P1 panel edit; first-rung work would clutter Project trees; kept as the overturning alternative in section 7 |
| Panels only, with no path to a file | the second and third journeys cannot pass; desk content would be trapped |
| Storing person edits in the answers collection | answers are fingerprint-pinned agreements closed only by `answer.route`, which the door refuses; edits would pile up as unanswered |
| Refusing and discarding a person's stale edit | it discards the person's work; the brief's premise is that both parties work on one object |
| Warning on a stale write instead of refusing | a silent overwrite is the loss the seventh journey forbids; Horizon already refuses stale writes to notes and drafts |
| Classing a person's content edit as P2 | the target evidence is a WebAuthn assertion bound to each operation, which would put a passkey ceremony on every row; and the class cannot be strengthened later without stranding clients |
| A P2 class with one ceremony opening a timed edit session | a new mechanism; not needed if P1 is justified in writing (decision D11) |
| A version counter as the panel's revision | two identity schemes with no defined comparison; every later consumer would re-decide the relation |
| A live link between a panel and its exported file | two copies of one content on independent clocks, with re-binding undefined |
| The SDK run-output blob record as a document store | it has no editor, no revision chain and no consumer outside the SDK |
| The Workbench capability bundle store for documents | it holds governed capability code with a version-folder lifecycle |
| A surface-vocabulary mapper now | no journey crosses the two products; both grammars are changing under convergence |
| The review card on Decide now | its own counter-argument says it should be optional; no stale-decision incident is recorded |
| A home-grown OKF validator now | it is the whole cost of adoption and serves no second consumer today |
| OKF as the format for everything, or an OKF runtime | loss on conversion; the specification's own non-goal |
| `x-godspeed-*` keys in exchanged files | a contract on a pre-1.0 specification with no extension registry |
| Integrating Plannotator | it brings its own server, hooks, telemetry and share service: a second host with no login in remote mode; its guides have no license |
| Vendoring Plannotator's Markdown renderer | surfaces show text only; reading documents at the desk is decision D3, and necessity is not yet shown |
| Absorbing any open-artifact repository | a 510k-line daemon product, an archived clone with an unsandboxed frame, or a Python server |
| A new SEA-Forge producer subsystem | the evidence writer already mints identity for one type; generalise it |
| A file-watcher daemon for external edits | default Cells run no extra daemons; compare the digest on open instead |
| Building the bridge before there is anything to register | nothing can be registered until exact revisions are a normal output of work |

## Key Decisions & Staging for Next Steps

### Resolved during the brainstorm

| Id | Decision |
|---|---|
| K1 | Three homes by lifetime, with one-way promotion. Desk records for first-rung work; Project files for kept work; the SEA-Forge ledger for governed revisions. |
| K2 | A revision is a content digest everywhere. |
| K3 | A refused person's edit is kept and can be re-applied. An agent's stale put is refused by the server. |
| K4 | Content changes have their own record kind. |
| K5 | Save to file is a one-way export that stamps its digest on the panel. |
| K6 | The read-only step goes first. |
| K7 | The mapper, the review card, the validator, annotations on blocks, panel lifetimes and document rendering are deferred, each behind a named trigger. |
| K8 | OKF is a frontmatter convention only; extension keys are internal. |
| K9 | Plannotator, Claude Artifacts and the open-artifact projects are references for patterns. Official Agent Skills may be installed through the existing Workbench skill mechanism after a per-skill license and tool check. |
| K10 | Panel editing ships only with a per-panel query, a retention rule, scoped responses and a size budget. |

### Decisions that need the owner

| Id | Question | Recommendation | Cost of getting it wrong |
|---|---|---|---|
| D1 | Which maturity vocabulary is authoritative | SEA-Forge's four stage names in code; the canon rung written in parentheses; the mapping encoded as a test fixture, not prose | a reader takes a second-stage artifact for a top-rung asset |
| D2 | Where working content lives by default | in desk records while it is first-rung work; in a Project file once it is worth keeping; never in both with a live link | content trapped in one surface |
| D3 | Are documents read at the desk | decide after increment 0, on evidence of people leaving the desk to read a file | a rendering surface built early, or a desk that cannot show its own specifications |
| D4 | What the SDK run-output blob record is for | run output only; say so in the specification | a second document store beside files |
| D5 | When one surface vocabulary becomes one package | at the first journey that must move a surface from Workbench to the desk | two validators for longer than needed, or a collision with convergence work |
| D6 | Which directories are OKF bundles, who checks them, and when the convention is abandoned if no second consumer appears | directories whose Markdown is read across projects; a one-off check recorded when the first bundle is declared; an abandonment period of twelve months | an unpinned convention that nobody maintains |
| D7 | Do generated applications stay a separate capability mounted outside the surface grammar | yes, as #146 specifies | the first increments coupled to an unbuilt ticket |
| D8 | Does the person's revision win a race with an agent's | yes, as rules 5 to 7 | a silently lost edit |
| D9 | May Horizon read registered Project roots, and write them on the operator's behalf, in a Hardened Gateway Cell | read first; write only as a listed P1 row, decided against the security profiles in #138 | Horizon's authority widens without a profile decision |
| D10 | Plannotator | patterns only | a second host application |
| D11 | Which class a person's content edit carries | P1, with the justification written into the manifest's owner-decision field: reversible, inside the person's own board, creates no pending decision, grants no agent anything | a passkey ceremony per row, or a class that cannot be changed later |
| D12 | Is a bounded growth of live surface acceptable before any reduction | yes, limited to the operations named in the staging below, each with a stop rule | a concept judged by what it adds rather than by what it avoids building |

### Staging

| Increment | Contains | Depends on | Gate before it starts | Rollback |
|---|---|---|---|---|
| 0. Show what exists | admit `answer.route` and `ask.withdraw` at the door; let `file:` address registered Project roots, read-only, as grammar `/4` with a previous-version reader; record the digest on open; the agent's creation rule in the panel catalogue | a list of Project roots (a configuration list keyed by the registry's future identity until #140) | the manifest version bump and owner decision for each catalog row; the routes named in #138, #140 and #141 pinned at implementation time | remove the rows (they become PX); the tolerant reader stays |
| 1. The same list in two hands | content digest on panels; a content-change record kind; person add, remove, move and rewrite on `rows`; server-side stale-put refusal for agents; kept-and-reapply on refusal; durable structured refusals; per-panel query; scoped responses with a cap; retention per record class; size budget for editable blocks | increment 0; D8; D11 | the measurement in section 7: an edit round trip and a poll against a store seeded with a year of records | remove the rows; records stay and are ignored by older code |
| 2. The same file in three places | save to file as a one-way export; `workspace.file.write` in Workbench through the execution world; the write rule stated once with one fixture set; a named store for last-seen digests; OKF frontmatter on chosen directories | increment 1; the SDK version gate (#137); D2; D6; D9 | the write rule's fixture set passing in Horizon, Workbench and SEA-Forge | remove the operations; written files remain ordinary Git-tracked files; blocks degrade to refusals |
| 3. The bridge | generalise the evidence writer to accept any file at a digest and commit `artifact_evidence`; a server verb with a P3 row; a verify operation; person-authorship for registrations; a bound on entries per stream | increments 1 and 2; the joined proof in #136; the trace tuple (#142); socket mediation (#138) | a written proposal to the owners of #136 and #142, because a new server verb changes the active convergence architecture and is not implemented during it | the ledger is append-only: disable the verb; older servers reject it; registrations stay valid because identity is content-bound |

After increment 3: organizational reuse, conditional on showing that Context Kernel citations can serve as immutable value-evidence references.

Each acceptance test below is written to fail if the rule is broken.

- **Increment 0.** A file under a registered root renders at the desk through a `document` block.
  A path that escapes the root, a symlink whose target is outside it, and a protected path are
  each refused with a typed refusal, and the panel is not lost. An agent can close one of its own
  answered questions. A panel sent by an older agent that names an unknown root is refused by
  type, not dropped whole.
- **Increment 1.** A person adds a row: the record carries the person's actor reference, the
  principal, the prior and new digest. The person then edits again after the agent published:
  the edit is refused, the typed text is still in the composer, the card says who changed the
  panel and when, and one action re-applies it. The agent then publishes without naming the
  current digest: refused by the server, also from an older client. A second agent key is
  refused. A content change never appears as an unanswered question. A poll returns only the
  panel's own changes, never more than the cap, and says when it truncated. The measured round
  trip and poll do not grow with the seeded history.
- **Increment 2.** An export writes a file whose digest equals the digest stamped on the panel,
  and the panel no longer changes when the file does. A Workbench write naming a stale digest is
  refused and the file is unchanged. An agent run cannot call the Workbench write. An edit in a
  native editor is recorded once as external, with both digests, whoever opens the file next. A
  write above the cap is refused. A Markdown file whose only frontmatter is `type: report` is
  accepted; a file with no frontmatter is skipped; no Python runs.
- **Increment 3.** A file at digest d yields an `artifact_evidence` record whose digest is d.
  Registration gives the Cognitive stage. The same content registered twice gives the same
  `artifact_id`. One changed byte gives a different id, and the first attestation does not apply.
  After the file changes, verify reports the mismatch. A registration made without a trace
  identifier is valid and labelled as lacking one.

### What `/egm-draft` must settle

- The record schema for content changes, its collection, and its retention.
- The per-panel query design for answers and changes.
- The wording and fields of each refusal.
- The normative text of the write rule, where its fixture set lives, and the atomic
  digest-and-rename procedure on each platform.
- The grammar `/4` migration and the manifest version bump, each with its owner-decision text.
- What identifies a person-authored file in a registration when there is no run.
- Numbers after measurement: token budgets, caps, the retention periods, the entries-per-stream
  bound.
- Whether documents are read at the desk (D3), on the evidence from increment 0.
