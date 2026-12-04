# Artifact-native human–agent knowledge work

* **Author:** Sam Prime
* **Date:** 2026-12-03
* **Status:** brainstorm brief, second revision. It follows the first Goldfish review, the owner's
  question on identity, and three owner rulings: R1, Horizon's contract is not frozen for its own
  sake and changes only by necessity; R2, add a grant for the desk door, off by default; R3, the
  human must grant use of it, within the human's authority. The parts
  this revision changed were then reviewed a second time by three fresh-context reviewers; their
  findings and what was done with each are in section 7 of `egm-review/review-record.md`. Research
  and review records are in the same directory:
  `README.md`, `cross-reference-synthesis.md`, `convergence-ledger.md`,
  `external-reference-research.md`, `recon/`, `egm-review/`.
*   **Baseline note, 2026-12-03 evening:** #138 and #140 closed at 19:21, and #139's cutover is
    merged with its ticket still open. Statements below that these have no code describe the
    morning heads. `design_draft.md` is current on ticket state, and it records the owner's
    acceptance of this brief's recommendations for D2, D9, D11, D13, D15, D16 and D17. Two facts
    found while drafting are not in the brief: Horizon settles a governed capability after it
    executes (`src/adapters/settlement.ts:2-11`), and the hardened runbook gives the runtime
    account no access to Project files (`docs/gateway-runbook.md:15-19, 42`). Both are in
    `design_draft.md`.

## Overview

People and agents in GodSpeed work on the same content today only when that content is a file in
a Git repository. In the two live surfaces they cannot. At the desk (Horizon) a person may
answer, pin, close and open an agent's panel but may not change one word of it. In Cognate
Workbench a person may look at a file but not save a change. The agent at the desk can produce
only a panel. SEA-Forge can register, attest and promote an artifact, but nothing outside its own
tests writes the records registration reads, and its server has no registration verb.

This brief proposes to close that gap without building an artifact platform. Files stay the one
thing people and agents both edit, and the missing piece is not an editor over panels. It is the
right for a desk agent to write a file at all.

1. **Desk panels** are what an agent publishes. Without a grant they stay as they are: the person
   answers, pins, opens and closes, and cannot change the content.
2. **Project files** hold work people and agents both edit: lists, specifications, reports. Git
   supplies identity and history. A desk agent may write one only under a delegation grant from
   the person (ruling R2), and that facility is off by default.
3. **The SEA-Forge ledger** holds governed revisions. It stays the only intellectual-property
   pipeline and the only settlement authority.

One one-way step joins them: *register* records an exact file revision in the ledger.

The first revision of this brief let a person edit a panel's rows in Horizon's store. Six
fresh-context reviewers raised 66 findings against it: 12 blockers, 33 major, 21 nits. Most were
accepted. The owner then asked whether an agent writing on the person's behalf was not a security
risk. It is. A desk agent holds a bearer key, and Horizon's own contract says that key "has no
grant to spend until the issuer exists". A recommendation made in chat, that Horizon write a file
on the agent's `show_surface`, was withdrawn. The owner ruled that the desk door gets a grant,
off by default. With a grant available, files can carry all editing, and the panel editing of the
first revision is no longer needed. Decision D13 asks the owner to confirm dropping it.

The brief does not delete anything today. It avoids building six things instead: a Workbench
artifact model, a document store, a UI composition system, an OKF runtime, a Plannotator
integration, and editing of panel records. It adds one mechanism that is larger than any of those:
the desk-door grant, off by default. Analysis 5.6 states the honest count.

## Analysis

### 1. Definitions used in this brief

| Term | Meaning here |
|---|---|
| artifact | content with a stable handle. Three handles exist: a panel id, a path in a Project, a registered SEA-Forge id. |
| revision | the exact content of an artifact at one moment, identified by a content digest (`sha256`). A revision is never a counter. |
| run-output blob | what `packages/artifacts` in the Cognate SDK stores: bytes with a digest, written by a run. Not a working artifact. |
| panel | a card on the desk board that an agent publishes or a person opens. A panel holds `text`, `rows` and `question` items. |
| file-backed panel | a panel that shows one file and is bound to the digest of the file it showed. The file is the artifact; the panel is a view. |
| surface grammar | Horizon's closed block vocabulary, `horizon.surface/3`: strict schemas, provenance on every block, no code, no markup. |
| Semantic Surface | Workbench's separate seven-block vocabulary. Same nouns as Horizon for six blocks, different shapes. |
| desk, desk door | Horizon, and the route `POST /agent/panels` through which an agent publishes. |
| Workbench | Cognate Workbench. The execution and governance surface. |
| Project | a repository or working directory attached to a Cell. |
| Cell | one isolated host or trust boundary with its own policy, authority socket and stores. |
| run | one execution of an agent work unit in Workbench. |
| P0 to P3 | Horizon's price for an operation, from its closed catalog. P0 reads. P1 is reversible work inside the caller's own scope and works offline. P2 changes shared state and, in the target design, needs a WebAuthn presence-and-verification assertion bound to the operation. P3 commits an external commitment with separation of duty. Anything unlisted is PX and refused. Workbench's readiness tiers (P02, P03, P05) and SEA-Forge's proof levels (P1 to P4b) are unrelated numbering. |
| Assignment | three different things. A *Case Assignment* is an issued attempt on a case obligation. A *Case-Step Correlation* is Horizon's `assign:<case>:<step>` label. An *Expert Assignment* is durable Workbench work. This brief always names the kind. |
| Operator | a human authorized to act, as the owner's vocabulary decision of 2026-11-20 fixes the word. Workbench's interaction model still uses "Operator" for the agent; that is a rename candidate (D16). |
| desk key | the bearer key that identifies an agent at the desk door. It proves an agent principal and nothing else. |
| enrollment | the frozen contract's registration of one agent instance: its public key, principal, instance id and a sponsor proof. Not built. Horizon already uses the word for enrolling a phone (`remote/enrollment.ts:1-10`), so the ideolect needs two words. |
| delegation grant | "a bounded grant from a person (root) or from a live parent grant (child). It never expands authority and is never issued for a human session", as Horizon's record contract defines it. Owned by SEA-Forge. Not built. This brief's subject under ruling R2. |
| Action Grant | SEA-Forge's kernel proof that one exact action may run in one exact context. Held in memory, moved, never serialized. Not a delegation. |
| AuthorityGrant | Workbench's durable record of powers the operator gave an agent principal. Its own store and lifecycle. |
| sponsor | the person or SEA-Forge authority that answers for an automated agent. SEA-Forge's authority engine gives an unsponsored agent `Escalate`, not `Allow`. |
| ideolect | the owner's term for one vocabulary across the `.sea` interaction models, bound by semantic packs, hashes and ledger entries. |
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
3. **A desk key holds no authority.** "The registered key proves the agent principal and not a
   logical execution ... It holds no delegation head of its own either: the agent door has no grant
   to spend until the issuer exists" (`records.ts:549-551`). The frozen policy requires
   `humans_have_no_grant` and `agent_identity_never_derived_from_request` (`policy.yaml:33-39`).
4. **An agent is invisible to SEA-Forge.** Horizon sends a human's governed commits as the gateway
   `on_behalf_of` the operator, and leaves every other caller "unchanged"
   (`delegating-authority.ts:7-9`). A request an agent causes would be recorded with the operator
   and the gateway, not the agent.
5. **The desk store is small and light by design.** Every panel command lists the whole answers
   collection for the tenant and filters in memory (`panel-answers.ts:112-120`). Records are never
   deleted (`panel-records.ts:216-229`). This is a reason to keep editing out of it.
6. **An agent's update replaces whatever was on the panel.** `show_surface` on an existing panel
   replaces the non-question blocks and guards only questions (`panels-model.ts:199-226`).
7. **SEA-Forge's pipeline has a top and no bottom.** Stages, identity and attestation are coded
   and tested. Registration reads ledger records that only the M8 conformance tests write. The
   server does not depend on the crate. The door is `sea-forge artifact ...` with a file path.
8. **Three closed vocabularies** exist, two of which share six block names with different shapes.
9. **Identity is spelled three ways and defined in none of the shared places.** Horizon, SEA-Forge
   and Workbench each carry their own `.sea` interaction model. They share four names and agree on
   none of the identity ideas (Analysis 5.8). "Grant" names four different things (definitions
   above).
10. **Attribution is thinner than it looks.** A panel record keeps only the first publishing key.
    The conversation log is "Never fails the move it describes" (`app.ts:3198-3208`). No `trace_id`
    exists anywhere in Horizon or Workbench.

### 3. The model: three homes, four lifetimes, two desk paths

| Lifetime | Where it lives | What it costs | Example | How it leaves |
|---|---|---|---|---|
| transient | the conversation | nothing | an explanation in chat | it does not |
| working | a desk panel in Horizon's store, or a desk file under a grant | one reversible write | a list, a note, a draft | closed, or deleted like any file |
| durable | a Project file | a save; a commit when it should be kept | a specification, a report | register |
| governed | the SEA-Forge ledger | a reserved decision with evidence (P2 or P3) | a registered, attested revision | a stage transition |

**The one-way step.** *Register* records an exact file revision in the ledger at the Cognitive
stage. Identity is `artifact-identity-v2`, a hash of the artifact type and the content digest, so
changed content is a different artifact and an attestation cannot transfer to it.

**The two desk paths.**

| | Without a grant (the default) | With a delegation grant |
|---|---|---|
| What the agent writes | a panel, into Horizon's store, under its key | a file inside the directory the grant names |
| What the person can do | answer, pin, open, close; read the panel; read Project files; ask for a change by answering a question the agent asked, after which the agent republishes | the same, and change the file through the panel, in Workbench, or with any tool |
| How the agent learns of a change | `read_responses` for answers | reads the file and compares its digest with the one it last saw |
| How the content is kept | it is not; the person copies what they need | it is already a file; a commit keeps it |
| Attribution | the key id on the panel | enrollment, grant, execution and authority epoch on every write |

**The desk-door grant (ruling R2).** Horizon's identity contract, frozen 2026-11-09, already
defines it, down to three reserved catalog rows: `grant.create`, `grant.revoke` and
`grant.redelegate`. None of it is built.

| Part | What the frozen contract says | Anchor |
|---|---|---|
| Who owns grants | SEA-Forge: "Bounded delegation, consequential operation authorization, approvals, separation of duty, and governed revocation." | `issuer-profile.yaml:35-39` |
| Who issues credentials | Cognate, as identity issuer: enrollment and credentials. "Granting delegated authority" is outside its scope. | `issuer-profile.yaml:23-33` |
| What Horizon may do | "A consumer verifies identity and consumes authority outcomes. It never creates a competing identity or approval system, and never mints an identity of its own." | `issuer-profile.yaml:46-53` |
| The grant itself | "A bounded grant from a person (root) or from a live parent grant (child). It never expands authority and is never issued for a human session." | `records.json`, `HorizonDelegationGrant` |
| Enrollment | A public key, a principal, an agent instance, and "a human or SEA-Forge sponsor proof, independent of the agent's own claim". Enrolled once. | `issuer-profile.yaml:113-124` |
| The credential | Holder-bound, at most 900 seconds, carrying `execution_ref`, `holder_jwk`, `authority_epoch` and `issuer_generation`. "carries_no_human_authority". | `issuer-profile.yaml:157-165` |
| Issuer unavailable | "If the issuer is unavailable, no new agent attempt starts." | `issuer-profile.yaml:233` |

What this means for the proposal:

- **Off by default.** With no issuer and no delegation authority configured, the door admits the
  bearer-key panel tools and nothing else, which is today's behaviour. A call to the granted write
  writes nothing. While no row exists for it, it is refused as unlisted; once the row is listed,
  it is refused as `grant_required` or `authority_unavailable` (`operations.yaml:1914-1922`). The
  contract already names this state: "A host with no qualified issuer is a legitimate state: the
  loader reports it, and the contract says the host runs without agent authority rather than
  downgrading to a weaker claim" (`issuer.ts:10-13`).
- **The grant is bounded.** It names one family of operations, the directories it covers, a size
  cap and an expiry; the frozen policy caps a grant at eight hours over P1 and P2 operations and
  one hour over P3 (`policy.yaml:19-20`). Only root grants are built: a grant cannot be
  redelegated. Adjusting a grant means revoking and reissuing it, as Workbench's grant
  administration does (`authorityGrants.ts:1-9`). Revocation advances `authority_epoch`, the field
  the frozen record carries for it.
- **The door checks more than a key.** A granted call is an `agent_execution` caller that names
  its `execution_ref` and `delegation_ref`. Horizon verifies both and records enrollment, grant,
  execution and epoch on every write. The manifest already has these caller kinds, and its
  record checks say that a governed operation needs a delegation (`manifest.ts:156-166`;
  `records.ts:534, 569`). Those checks are contract validators with no runtime caller today; the
  verifier at the door is new code. No operation row names `agent_execution` as executor.
- **A granted write is a governed operation.** The frozen record contract lets an agent execution
  spend a delegation only on a governed operation: "An agent execution holds a delegation exactly
  when the operation is governed: a local P0/P1 run has no delegation head to spend"
  (`records.ts:616-621`). The desk artifact write is therefore class P2, not P1. Every such write
  is decided by SEA-Forge and lands in its ledger with the agent execution and the grant.
- **SEA-Forge sees the agent.** A granted operation is requested at SEA-Forge in the agent
  execution's name with its delegation, so the decision record holds the agent, the grant and the
  operator. Today Horizon wraps only `decide` and leaves agent callers "unchanged"
  (`delegating-authority.ts:7-9, 41-47`), and SEA-Forge writes its delegation record only for a
  delegated actor (`delegation_audit.rs:96-112`). Paths an agent merely influences stay with the
  convergence.
- **A desk grant is the operator's own grant of use.** The catalog classes granting in general:
  `grant.create` and `grant.revoke` are reserved P3 rows whose requester and approver are two
  different humans, with SEA-Forge as authority writer (`operations.yaml:678-679`), and
  `grant.redelegate` is reserved and "narrowing only" (`:739-750`). A desk grant does not follow
  those rows. The owner ruled (R3): the desk defaults with the grant off, and the human must grant
  use of it, within the human's authority. So the operator turns the facility on and gives each
  grant, no second person is needed, and a grant can never exceed what the operator holds. It
  gets its own row, bounded as the smallest grant: one operation family, one directory, at most
  eight hours, not redelegable, revocable, with the operator verified.

What exists already: the contract; the manifest's caller kinds; SEA-Forge's requirement that an
agent binding name a sponsor before it may be allowed (`sea-forge-authority/src/lib.rs:4450-4470`);
Workbench's issue, revoke and list commands as a precedent. What does not: the issuer (no file
under Horizon's `src` imports `contracts/identity/issuer` by that path; whether it is reached
another way was not checked); an enrollment row, since the catalog's enrolment rows are for
devices only; any operation row whose executor is `agent_execution`; `authority_epoch` in
SEA-Forge's server, core or authority crates; the door path. Two P2 rows
already name the agent as executor and are refused at this freeze for want of the governed path:
`answer.route` and `ask.withdraw` (`operations.yaml:543-558, 569-576`; `app.ts:2630-2635`).

Consequences the owner should see before accepting this:

1. **It is heavier than a switch.** Enrollment, a root grant, short-lived credentials, a verified
   door path and grant records in SEA-Forge are all new code. It is the largest addition in this
   brief.
2. **The first journey is off by default.** While the facility is off, a person still cannot
   change an agent's list directly. They can answer a question the agent asked, and the agent
   republishes. That is what "default off" means and the brief does not soften it.
3. **Every granted write costs a decision.** Because the write is P2, SEA-Forge must be reachable:
   "p2_p3_offline_allowed: false" (`policy.yaml:34`).
4. **Where the issuer runs may conflict with a convergence non-goal.** The contract's first choice
   is an existing protected host service; its second is a dedicated broker under a separate
   service account. The convergence wants a Cell to run two operating-system processes. Decision
   D15.
5. **A third grant store must not appear.** SEA-Forge's kernel proof, Workbench's `AuthorityGrant`
   and the delegation grant are three things. Workbench's model already calls its grant's
   provenance "the migration inputs for the unified Cognate/SEA-Forge identity architecture".
   Decision D17.
6. **It changes the active convergence architecture.** Affected: #138 (Horizon mediates the
   authority socket), #141 (Horizon is the only WebAuthn ingress, so the root grant's verification
   lands there), #142 (a grant id and an execution reference belong in the trace tuple), #137 (the
   SDK version gate), #146 (a generated application never holds a grant). Per the brief's rules
   this is documented here, not implemented during the convergence.

### 4. Rules the design must keep

1. **A revision is a content digest.** A store's version number is a transport detail and is never
   called a revision in a contract, a catalogue or frontmatter.
2. **Persistence is not maturity.** Registration itself claims only the Cognitive stage.
3. **First-rung work may die cheaply.** No registration, commit or approval is needed to make,
   change or drop a list. A desk file costs what a panel costs to drop: it is deleted.
4. **A write names the revision it supersedes.** A write built on a stale revision is refused, and
   the refusal says so. For a file this is the write's own precondition, so it holds whatever the
   client is.
5. **A refused person's edit is never discarded.** The desk keeps what the person typed, shows
   what changed and who changed it, and offers one action that re-applies the edit on the current
   revision.
6. **The person's revision wins.** An agent's write that does not name the current digest is
   refused.
7. **The agent merges through granted steps.** It reads the file, rebases on the person's
   revision, and writes naming the new digest. Reading through the door is itself a granted
   operation; the door has no file read today.
8. **Agents compose declared blocks.** They never emit markup or code for ordinary interaction.
9. **A surface is a view.** A file-backed panel shows a file and is bound to its digest. It never
   becomes a second copy of the content.
10. **Metadata describes; SEA-Forge settles.** OKF frontmatter, trust tiers and `usage_count` are
    never read as authority, stage or value.
11. **Records use the stores that already have them.** An agent's file write is a governed
    operation, so SEA-Forge's decision is its record, with the agent execution and the grant. A
    refusal goes to the existing `horizon-refusals` collection, which already keeps who was
    refused (`refusals.ts:1-26`). A Workbench write is in the run's evidence. A person's own edit
    of an uncommitted file leaves no record beyond the file until commit, as with any editor; that
    is the boundary, stated. No journal is added beside any file.
12. **Exact revision survives native tools** by comparing the digest at each open with the last
    one seen, and by Git at commit. A change made outside GodSpeed is recorded as external and is
    never attributed to an agent.
13. **An agent changes bytes on disk only under a delegation grant**, and every such write is a
    governed operation. The desk key alone never does. The facility is off unless the operator
    turns it on. Horizon never keeps a grant of its own.
14. **A granted operation names the agent at SEA-Forge**: the decision record holds the agent
    execution, its delegation and the operator.
15. **Identity words come from one vocabulary.** A record names its actor with the owner's
    2026-11-20 terms: Operator, Actor, Principal, and the grant terms once D16 fixes them.
16. **Stop rules.** No editing of panel records in the answers store, and no edit feature is
    added to a panel. No journal beside a file. No child grants. No new store, service or
    subsystem. No second copy of content that stays linked to its source. No second grant
    mechanism. No panel as the record of content beyond the desk. A proposal that needs any of
    these is out of this concept.

### 5. What the reviews and the owner's question found, by lens

#### 5.1 Simplicity and reuse

- **Strongest objection, first review.** The filesystem plus Git already is an artifact system with
  exact identity, shared editing and real history. Panel edit operations, a change record and a
  producer duplicate machinery Git and the ledger already have.
- **First answer, now superseded.** The first revision kept panel editing because a desk agent
  cannot write a file and giving it file write was a larger authority change. The owner removed
  that objection by ruling the grant in (R2). Files then carry all editing, and panel editing is
  dropped if D13 is confirmed.
- **Accepted and kept.** The read-only step goes first. The surface-vocabulary mapper is dropped.
  The review card on Decide is deferred. The OKF validator is not written. The SEA-Forge
  "producer" shrinks to generalising the existing evidence writer.
- **Reused rather than built.** Horizon's frozen issuer profile and grant record; the manifest's
  `agent_execution` caller kinds; SEA-Forge's sponsor requirement; Workbench's grant lifecycle as
  a precedent; Workbench's path guards in `workspaceFiles.ts`; Horizon's conflict rule for notes
  and drafts; DomainForge's recompute-and-compare `verify_identity` as the pattern for a
  registration check; the `horizon-refusals` collection for durable refusals.

#### 5.2 Cost

- **Strongest objection, first review.** The desk store is built for a board of eight question
  cards: full-collection scans, append-only history, whole-record rewrites, one queue, nothing
  deleted. Co-editing content there multiplies its write rate.
- **What the objection leads to now.** Keep editing out of the store. A file-backed panel holds a
  path, a digest and its place on the board. An agent learns of changes by reading the file, a
  read that is itself granted, not through `read_responses`, so no change feed is built. The store objections about a per-panel
  query, a retention rule per record class and a size budget for editable blocks fall away with
  record editing.
- **Still required.** A write cap and refusal above it. Hash caching keyed on size and
  modification time. A bound on entries per ledger stream before the registration verb.
- **To be measured, not assumed.** The catalogue an agent reads before building a panel is about
  8.2 KB, two to three thousand tokens, per publishing agent. The brief sets no token budget of
  its own.

#### 5.3 Observability

- **Strongest objection, first review.** "Who changed this revision, and on whose behalf" cannot
  be answered in three of the four write paths, with no shared identifier.
- **Accepted, and widened by the identity reading.** Rule 11. Records carry `case_id`, digests and
  actor now and gain `trace_id` when the trace tuple lands. Refusals are structured and durable.
  An agent's write is recorded by SEA-Forge's decision, with the execution and the grant (rule
  11). The last-seen
  digest gets a named store, a scope and an update rule. A verify operation beside registration
  recomputes the digest at the handle.
- **A gap the brief does not own.** Horizon leaves agent callers "unchanged" before SEA-Forge,
  and SEA-Forge writes its delegation record only for a delegated actor (`delegation_audit.rs:96-112`).
  Rule 14 and increment 1 close it for granted operations; other paths are for the convergence.
- **Minimal signal set:** stale-digest refusals, registration mismatches, external changes
  detected, grants issued and revoked, grant refusals at the door, conversation rows that could not
  be written.

#### 5.4 Ergonomics

- **Strongest objection, first review.** The first version discarded a person's stale edit while
  telling the agent to merge and retry.
- **Accepted.** Rules 5 and 7. Each person operation gets one control: add a row, remove a row,
  move a row up or down, rewrite a cell. A refusal states four things: the revision expected and
  the revision found, who changed it and when, whether the person's input was kept, and the one
  action that recovers.
- **The agent's creation rule has one home**, the panel catalogue, and its numbers are defaults to
  be tuned from measurement. It says when to write a file: when the person will edit the content,
  need it from another tool, or need it after the case closes, and the agent holds a grant.
- **A cost of "default off".** Until the facility is on, an agent that expects the person to edit
  a list cannot serve the first journey at the desk directly. A person can answer a question the
  agent asked and the agent republishes. The creation rule tells the person so rather than
  pretending.
- **Definitions first.** The word "grant" alone names four mechanisms.

#### 5.5 Migration and compatibility

- **Strongest objection, first review.** Panel editing collided with a frozen contract, a one-way
  class decision, a spec-pinned manifest and three active tickets on the same routes.
- **Accepted.** Each catalog change bumps the manifest version and records a fresh owner decision
  and specification reference; removed rows stay listed as refused. The grammar moves to `/4`
  with a previous-version reader that turns an unknown root into a typed refusal rather than a
  failed panel. Project roots are keyed by the identity the Project registry will use. The first
  revision made increment 2 wait for the SDK version gate (#137). Its substance is now on
  Horizon's integration branch, where `verify` runs `scripts/check-single-cognate.ts` and both
  consumers vendor Cognate 0.11.0; the ticket is still open, and Workbench's `verify` runs no such
  check (`cwb-int/package.json:11`). The staging pins the ticket state at implementation time
  instead of waiting.
- **New with the grant.** The issuer profile is frozen and this proposal implements it; it does
  not edit it. Any departure, such as where the issuer runs, is an owner decision recorded in the
  manifest (D15).
- **Corrected.** Horizon panels do not depend on the Workbench SQLite cutover (#139); Horizon
  already runs the SQLite store. The real dependency is Workbench's store, which holds the
  last-seen digests for file writes. A missing baseline is recomputed from the file or Git and the
  reconstruction is recorded; it is never accepted silently.

#### 5.6 Long-term debt

- **Strongest objection, first review.** The concept rests exact identity on the store without
  write discipline and on the uncommitted working tree.
- **Accepted, with a boundary.** An agent's write carries attribution from SEA-Forge's decision
  and a refusal from the refusals collection. A person's own edit of an uncommitted file carries
  none until commit, as with any editor. That is stated, not hidden. Git at commit is the
  record for everything else. Increment 2 is gated on the test in the staging.
- **The honest count.** Compared with the first revision, this one removes: four person
  operations on panel rows, a content-change record kind, a per-panel query for edits, a retention
  rule for edit records, a size budget for editable blocks and a save-to-file export. The second
  review removed a journal beside files and child grants. It adds the grant: enrollment, root
  grants, credentials, a verified door path, a read and a write operation, grant records and an
  epoch in SEA-Forge. Both revisions add the read-only step, the
  grammar `/4`, a Workbench write, one verb and one verify operation. Neither deletes anything
  that exists today. The grant is new code that exists to be off.
- **OKF.** `x-godspeed-*` keys are internal and stripped before a file leaves the Cell. The
  convention is abandoned if no second consumer appears within the period set in decision D6.

#### 5.7 Identity and interoperability

The owner asked whether the identity mechanism had been examined as it bears on SEA-Forge, Horizon
and their interoperability. Part of it had: the operation classes, the desk door's key check and
the P2 evidence gap. The mapping between the two identity systems, delegation, the Workbench side
and the three `.sea` models had not. They were read on 2026-12-03; evidence is in
`recon/identity-interop-and-ideolect.md` with two investigator reports beside it.

- **SEA-Forge verifies one thing about a caller:** the operating-system uid of the socket peer.
  Actor and role are asserted and accepted only if the cell binds them to that uid
  (`identity.rs:9-28, 152-156`).
- **A gateway may speak for a person** only from its own uid, for an allowlisted actor, with a
  held role; a gateway with no allowlist "delegates nothing" (`identity.rs:391-393`,
  `config.rs:48-63`). Both principals are recorded before anything runs
  (`delegation_audit.rs:1-21`).
- **There are two such gateways:** Horizon (`delegating-authority.ts:1-9`) and the Workbench
  process (`governance.ts:5-7`). Both send the operator's approvals `on_behalf_of` the operator.
- **On the local profile one uid speaks for the person, the service and the agents**
  (`sea-forge-config.ts:4-5`). A separated-account install exists in Horizon's repository:
  `godspeed-sea-forge`, `godspeed-horizon`, and a login "in neither service account nor the
  socket group" (`gateway-runbook.md:13-21`).
- **Horizon has three doors with three proofs:** a pairing code on the terminal, "Anyone who can
  read that terminal can pair" (`pairing.ts:2-5`); a phone passkey whose device is the caller and
  which "may not reach a governed row" (`server.ts:812-816`); and the bearer key.
- **Interoperability verdict.** The two products interoperate with SEA-Forge through one shared
  mechanism. Their vocabularies do not interoperate.

#### 5.8 The `.sea` ideolect

The owner's direction: the `.sea` interaction models can form one ideolect, bound by semantic
packs, hashing and ledger entries, with a rename wherever one name carries two meanings. It
matches the owner's accepted decision of 2026-11-20, ADR 0001: "one canonical name per concept",
definitions kept with their semantic owner.

- **The models are three files, not one.** Horizon's has 896 lines, SEA-Forge's 1,960, Workbench's
  2,104, in three namespaces; Horizon's and SEA-Forge's differ on 2,824 lines. Workbench's
  namespace is still `deepseek-harness.interaction`.
- **They share four names.** `Operator` and `CaseRecord` name different things in different models.
  `Approver` and `CanonicalJourney` name the same thing in different shapes.
- **The larger gap runs the other way.** The identity ideas have no shared name, and Horizon's
  model has no agent principal, sponsor or grant at all; it writes the actor as `actor_ref:
  string`. The owner's vocabulary decision of 2026-11-20 already fixes Operator as "a human
  authorized to act" and splits agent identity into Agent Procedure, Expert, Actor, Principal and
  Run. Workbench's model has not caught up: its `Role "Operator"` is the agent.
- **The binding tools exist and are unused.** DomainForge has `pack build` with a version and a
  meaning version, `pack validate` with a pinned `--expected-hash`, `pack diff` and `pack sign`.
  SEA-Forge's world identity already carries `semantic_pack_set_hash` and refuses a transition on
  which it differs (`cep.rs:437-475`). No repository has a `.sea-registry.toml` and no pipeline
  builds a pack.
- **What a hash does not do.** It proves which text was in force. It does not prove two names mean
  the same thing, which is the review manifest's job, and it does not prove code follows the model.
- **Recommendation.** Adopt the direction and start with names only: one identity module,
  definitions with their owners under ADR 0001, imported by the three models. Packs pinned by
  hash, and pack hashes in authority records, wait until a second repository consumes a shared
  module: a pin ages at every model edit, and no repository owns the cadence of three. The rename
  list is in `recon/identity-interop-and-ideolect.md`, section 6, and the names are the owner's
  decisions (D16).

#### 5.9 The second review

Three fresh-context reviewers examined the parts this revision changed: simplicity, migration and
long-term debt. They raised 27 findings: no blocker, 18 major, 9 nit. Their reports are
`egm-review/round2-*.md`; the reconciliation is section 7 of `egm-review/review-record.md`. The
findings that changed the brief again:

- **The granted write is P2, not P1.** The frozen record contract spends a delegation only on a
  governed operation (`records.ts:616-621`), and a class of P1 would also have bought the offline
  window. Every desk agent's file write is therefore a SEA-Forge decision.
- **No journal beside the file.** With the write governed, SEA-Forge's decision is the record of
  an agent's write and refusals already have a collection. A person's own uncommitted edit has no
  record until commit, and the brief says so.
- **Only root grants.** No journey redelegates.
- **The agent has to read before it can merge**, and the door has no file read. The grant family
  has a read and a write.
- **Two refused operations unlock with the grant.** `answer.route` and `ask.withdraw` are P2 rows
  refused at this freeze for want of the governed path. They leave the read-only step and join
  increment 1.
- **The off state is not empty.** A person can answer a question the agent asked and the agent
  republishes. That is indirect, and the brief had dismissed it.
- **The ideolect starts with names only.** Packs pinned by hash couple three release cadences with
  no owning repository.
- **D17 names a target, not a question**: the delegation grant held by SEA-Forge, with one
  revocation regime.
- **Granting is classed in general as P3 with an independent approver**
  (`operations.yaml:678-679`). The owner ruled that a desk grant is different: the human grants
  use of it within the human's own authority (R3), so it gets its own bounded row and one person
  is enough.
- **A listed row is not refused as PX.** Without a grant it is refused as `grant_required`, or as
  `authority_unavailable` when the authority cannot decide (`operations.yaml:1914-1922`).
- **The record checks are contract validators with no runtime caller.** The verifier at the door
  is new code, and the manifest bump belongs in increment 1's gate.
- **The version gate has partly landed.** Horizon's `verify` runs it and both consumers are on
  Cognate 0.11.0. The ticket stays open and Workbench has no such check.
- **"Enrollment" already means enrolling a phone** in Horizon's code. That is a rename.
- **A file-backed panel is owned as a panel, not as the file.** `owner_key` decides who may
  republish it; the grant decides who may write the file. A deleted file leaves the panel
  unavailable, not claiming an artifact.

### 6. The seven journeys as plain steps

| Journey | Steps that work today | Where it stops | What makes it pass |
|---|---|---|---|
| Collaborative thinking | the agent puts a list on the board; the person chooses among options; the agent reads the answer and republishes | the person cannot add, remove, move or rewrite; the agent cannot write a file | the grant facility on: increments 0, 1 and 2. Off by default, a change goes through an answer and a republish, never directly |
| Knowledge development | a person or a Workbench run writes a specification with any tool | nothing links the list to the specification; the desk cannot show the file | increments 0 and 2 |
| Native project work | the Workbench Files tab lists and reads the file | the desk cannot show it; nothing says a run produced it | increment 0 |
| Interactive application | nothing | issue #146 has no code and the grammar has no frame path | stays with #146; not in this concept |
| Governed development | a shell user runs `sea-forge artifact ...` | no producer; no server verb | increment 3 |
| Organizational reuse | nothing records that a registered revision was used elsewhere | citations are not yet shown to be usable as value evidence | after increment 3; unverified |
| Recovery | panels survive a restart; notes and drafts detect conflicts | no digest precondition on file writes; no replay (#143); a stopped issuer admits no new agent attempt | increments 1 and 2 |

### 7. What would overturn this

| Claim | Evidence that would overturn it |
|---|---|
| Files, not panel records, should carry editing | a list that people edit at the desk, in ordinary use, whose authors hold no grant and cannot get one |
| The grant is the right gate for a desk agent's file write | a lighter path that gives the same record: who wrote, under whose authority, within what bounds |
| A Horizon-local grant is not acceptable | an owner decision that Horizon may keep grants, recorded against the frozen issuer profile |
| Off by default is acceptable | people needing to edit an agent's list daily, with the facility left off because enabling it costs too much |
| The issuer profile can be implemented as frozen | a custody profile that no existing service in a two-process Cell can meet (D15) |
| Files can carry durable content | the increment 2 test: one file edited in interleaved native, terminal, desk and Workbench sessions over weeks and committed as it goes, showing any lost or wrongly attributed change |
| The bridge is worth building | a real P2 or P3 decision that needs a registered, attested revision and has no path to one |
| Identity is the right first module of the ideolect | two models that need a shared word for something other than an actor before they need one for an actor |
| The granted write is rightly P2 | an owner decision, recorded against the frozen record contract, that a delegated write may be P1 |
| No journal is needed | an incident in which a person's uncommitted desk edit could not be reconstructed from the file, the refusals and Git |
| Root grants are enough | a journey in which an agent must hand part of its grant to another agent |
| One verified person may give a desk grant | a desk grant that exceeds what the operator holds, or an incident in which one unverified action gave an agent more than use of one directory |

## Goals vs. Non-Goals

**In-scope goals**

- A desk agent can write a file inside a granted directory, and only under a delegation grant
  that names the person who gave it; the facility is off unless the operator turns it on.
- With the facility on, a person can add, remove, move and rewrite rows of a list an agent wrote
  as a file, at the desk, in Workbench or with any tool, and the agent sees each change and
  continues on the same file.
- With the facility off, nothing changes at the desk except that Project files can be read.
- A Project document can be shown at the desk, read-only, with a typed refusal for any path
  outside a registered Project root.
- A person can save a change to a Project file in Workbench, each write naming the revision it
  supersedes.
- An exact file revision can be registered in SEA-Forge through a door that is not a shell, and a
  later check can show whether the file still matches the registration.
- Every agent write is attributable after the fact, from SEA-Forge's decision, to an agent
  execution, a grant, an enrollment and the operator; every refusal to who was refused.
- A granted operation names the agent at SEA-Forge.
- With the facility on, an agent can close one of its own answered questions and withdraw one of
  its own unanswered ones, which the catalog refuses today.
- One revision identity, a content digest, across panels that show files and the files themselves.
- Identity terms stated once, in the owner's 2026-11-20 vocabulary, and carried into the three
  `.sea` interaction models.
- OKF `type` frontmatter on Markdown written to be read across projects, with no runtime.
- Horizon contract changes limited to those a named journey needs, each recorded in the
  manifest's own change protocol.

**Out-of-scope non-goals**

- Any new artifact store, service, database, daemon or UI composition system.
- A grant kept by Horizon, or any second grant mechanism beside SEA-Forge's.
- Editing of panel records in Horizon's store, if D13 is confirmed.
- A general document editor at the desk, and rendering Markdown in surfaces (decision D3).
- Simultaneous editing of one file from two places, and any replication between Cells.
- Typed relationships in OKF, which the specification defers.
- Generated applications, which stay with issue #146 and never hold a grant.
- A shared surface-vocabulary package before a journey needs one.
- A validator for OKF.
- Integrating or vendoring Plannotator or any open-artifact project.
- Retiring the SDK run-output blob store before decision D4.
- Unifying the whole of the three `.sea` models; only identity is in scope.
- Any change to an active convergence branch.

## Alternatives Weighed

| Option | Rejected or deferred because |
|---|---|
| A new artifact service or store | the brief forbids it; three homes already exist; it would be a second source of truth |
| Horizon writes a file on a desk agent's `show_surface`, with no grant | withdrawn on 2026-12-03. The key holds no grant, and on the local profile the file would be the operator's to every other tool |
| A grant kept by Horizon: a flag on the agent key | the frozen contract makes Horizon a consumer that "never creates a competing identity or approval system" |
| Editing panel records in Horizon's store | the store is built for eight question cards; with a grant available it is a second edit substrate beside files. Kept only if D13 is refused |
| Panels only, with no path to a file | the first, second and third journeys cannot pass; desk content would be trapped |
| Files first without a grant | a bearer key causing byte changes under the operator's name; the first review's proposal, which the owner's question ruled out |
| Reusing Workbench's `AuthorityGrant` as the desk grant | a second store with its own lifecycle, in a process the hardened Cell keeps off the authority socket; its own model calls it a migration input |
| A save-to-file export of an ungranted panel | a conversion step and a second copy for content nobody has shown they need to keep; deferred behind a trigger (C7) |
| Storing person edits in the answers collection | answers are fingerprint-pinned agreements closed only by `answer.route`, which the door refuses; edits would pile up as unanswered |
| Refusing and discarding a person's stale edit | it discards the person's work; the brief's premise is that both parties work on one object |
| Warning on a stale write instead of refusing | a silent overwrite is the loss the seventh journey forbids; Horizon already refuses stale writes to notes and drafts |
| A version counter as the revision | two identity schemes with no defined comparison; every later consumer would re-decide the relation |
| A change feed for file edits through `read_responses` | a polling path whose cost grows with the backlog; reading the file and comparing digests needs no new path |
| A live link between a panel and a separate copy of its content | two copies of one content on independent clocks, with re-binding undefined |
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
| A journal beside each file for attribution | a second record beside the one SEA-Forge already writes for a governed write; refusals already have a collection (`refusals.ts:1-26`). Dropped after the second review |
| Child grants | no journey redelegates; the frozen policy allows depth two, which is not a reason to build it |
| Class P1 for the granted write | the frozen record contract spends a delegation only on a governed operation (`records.ts:616-621`) |
| Semantic packs pinned by hash now | a pin ages at every model edit, three repositories have three cadences, and none owns the pack; wait for a second consumer |
| Admitting `answer.route` and `ask.withdraw` in the read-only step | both are P2 rows refused for want of the governed path (`operations.yaml:543-558`; `app.ts:2630-2635`); the grant is that path |
| One ideolect file for every domain at once | ADR 0001 federates by owner; the three models differ on thousands of lines and identity is the only part this brief needs |
| Renaming only the four shared names | it leaves every identity idea without a shared name |

## Key Decisions & Staging for Next Steps

### Resolved during the brainstorm

| Id | Decision |
|---|---|
| C1 | Three homes by lifetime: desk panels and desk files for first-rung work; Project files for kept work; the SEA-Forge ledger for governed revisions. |
| C2 | A revision is a content digest everywhere. |
| C3 | A refused person's edit is kept and can be re-applied. An agent's stale write is refused. |
| C4 | An agent changes bytes on disk only under a delegation grant; the facility is off by default (ruling R2). |
| C5 | The grant is Horizon's frozen issuer profile and grant record, implemented, not replaced by a Horizon-local mechanism. |
| C6 | The read-only step goes first. |
| C7 | The mapper, the review card, the validator, annotations on blocks, panel lifetimes, document rendering and a save-to-file export are deferred, each behind a named trigger. |
| C8 | OKF is a frontmatter convention only; extension keys are internal. |
| C9 | Plannotator, Claude Artifacts and the open-artifact projects are references for patterns. Official Agent Skills may be installed through the existing Workbench skill mechanism after a per-skill license and tool check. |
| C10 | Editing puts nothing into the answers store. An agent's write is recorded by SEA-Forge's decision, and a refusal by the existing refusals collection. No journal is added beside a file. |
| C11 | A panel that shows a file is a view bound to the file's digest. The file is the artifact. |
| C12 | Identity records use the owner's 2026-11-20 vocabulary, and the `.sea` ideolect starts with an identity module of names. Packs pinned by hash wait for a second consumer. |
| C13 | The granted write is P2, because the frozen record contract spends a delegation only on a governed operation. |
| C14 | Only root grants are built. A grant cannot be redelegated until a journey needs it. |
| C15 | A desk grant is the operator's own grant of use, within the operator's authority (ruling R3). The operator turns the facility on and gives each grant; no second person is needed. The granted write is P2. The grant's row is bounded as the smallest grant: one operation family, one directory, at most eight hours, not redelegable, revocable, with the operator verified. |

### Decisions that need the owner

| Id | Question | Recommendation | Cost of getting it wrong |
|---|---|---|---|
| D1 | Which maturity vocabulary is authoritative | SEA-Forge's four stage names in code; the canon rung written in parentheses; the mapping encoded as a test fixture, not prose | a reader takes a second-stage artifact for a top-rung asset |
| D2 | Where working content lives by default | a panel while no grant is held; a file once an agent holds a grant and expects the person to edit; never both with a live link | content trapped in one surface |
| D3 | Are documents read at the desk | decide after increment 0, on evidence of people leaving the desk to read a file | a rendering surface built early, or a desk that cannot show its own specifications |
| D4 | What the SDK run-output blob record is for | run output only; say so in the specification | a second document store beside files |
| D5 | When one surface vocabulary becomes one package | at the first journey that must move a surface from Workbench to the desk | two validators for longer than needed, or a collision with convergence work |
| D6 | Which directories are OKF bundles, who checks them, and when the convention is abandoned if no second consumer appears | directories whose Markdown is read across projects; a one-off check recorded when the first bundle is declared; an abandonment period of twelve months | an unpinned convention that nobody maintains |
| D7 | Do generated applications stay a separate capability mounted outside the surface grammar | yes, as #146 specifies, and they never hold a grant | the first increments coupled to an unbuilt ticket |
| D8 | Does the person's revision win a race with an agent's | yes, as rules 5 to 7 | a silently lost edit |
| D9 | May Horizon read registered Project roots, and write inside a granted directory, in a Hardened Gateway Cell | read first; write only under a grant and as a listed row, decided against the security profiles in #138 | Horizon's authority widens without a profile decision |
| D10 | Plannotator | patterns only | a second host application |
| D11 | Which class a person's edit of a file carries | P1, with the justification written into the manifest's owner-decision field. The justification must answer one fact: an uncommitted edit is not reversible unless the design keeps the superseded revision | a class justified by a claim the design does not make |
| D12 | Is a bounded growth of live surface acceptable before any reduction | yes, limited to the operations named in the staging below, each with a stop rule | a concept judged by what it adds rather than by what it avoids building |
| D13 | Is editing of panel records dropped from the concept | yes. Files carry all editing once the grant exists | two edit substrates, and the store kept as a content home it was not built to be |
| D15 | Where the issuer runs, given the convergence non-goal of two operating-system processes | an existing protected service in the Cell, named in the proposal to #138; a dedicated broker only by owner decision | a third process, or an issuer inside a process the contract forbids |
| D16 | The names: the Workbench role now called Operator, the word for the delegation grant, and the other renames in `recon/identity-interop-and-ideolect.md` section 6 | Workbench's role takes a name from the owner's 2026-11-20 list; the grant mechanisms get one name each; Horizon's `CaseRecord` becomes Case View; "enrollment" splits into phone enrolment and agent enrollment | "Operator" meaning a person in one model and an agent in another |
| D17 | What Workbench's `AuthorityGrant` becomes when the delegation grant exists | one target, named now: the delegation grant held by SEA-Forge. Workbench's grant records migrate onto it, with the frozen record's revocation by epoch and not Workbench's suspension batch (`authorityGrants.ts:103-112`). SEA-Forge's `ActionGrant` stays a per-action proof and is never called a delegation | four mechanisms and two revocation regimes |

### Staging

| Increment | Contains | Depends on | Gate before it starts | Rollback |
|---|---|---|---|---|
| 0. Show what exists | let `file:` address registered Project roots, read-only, as grammar `/4` with a previous-version reader; record the digest on open; the agent's creation rule in the panel catalogue | a list of Project roots (a configuration list keyed by the registry's future identity until #140) | the manifest version bump and owner decision for each catalog row; the routes named in #138, #140 and #141 pinned at implementation time | remove the rows (they become PX); the tolerant reader stays |
| 1. The grant, off by default | enrollment with a sponsor proof; root delegation grants held by SEA-Forge, none redelegable; holder-bound credentials from the issuer; the door path for an `agent_execution` caller; one grant family with two P2 operations, a read and a write of a desk artifact inside the granted directory; two existing P2 rows the freeze refuses, `answer.route` and `ask.withdraw`, admitted under the same grant; the epoch, and its advance on revocation; granted operations requested at SEA-Forge in the agent execution's name | increment 0; C15; D15; D17 | the manifest version bump and owner-decision text for each new row; a written proposal to the owners of #138, #141 and #142, because this changes the active convergence architecture and is not implemented during it. Then: the facility refuses every granted call while unconfigured | switch the facility off; the rows become PX; files already written remain ordinary files |
| 2. The same file in two hands | the file-backed panel; person add, remove, move and rewrite on its rows as file writes naming the prior digest; kept-and-reapply on refusal; `workspace.file.write` in Workbench through the execution world; the write rule stated once with one fixture set; a named store for last-seen digests | increment 1 for a desk agent's file; D8; D11; D13; D9 | the write rule's fixture set passing in Horizon, Workbench and SEA-Forge | remove the operations; written files remain ordinary Git-tracked files; panels degrade to read-only views |
| 3. The bridge | generalise the evidence writer to accept any file at a digest and commit `artifact_evidence`; a server verb with a P3 row; a verify operation; person-authorship for registrations; a bound on entries per stream | increments 1 and 2; the joined proof in #136; the trace tuple (#142); socket mediation (#138) | a written proposal to the owners of #136 and #142, on the same ground as increment 1 | the ledger is append-only: disable the verb; older servers reject it; registrations stay valid because identity is content-bound |

After increment 3: organizational reuse, conditional on showing that Context Kernel citations can serve as immutable value-evidence references.

Each acceptance test below is written to fail if a rule is broken.

- **Increment 0.** A file under a registered root renders at the desk through a `document` block.
  A path that escapes the root, a symlink whose target is outside it, and a protected path are
  each refused with a typed refusal, and the panel is not lost. A panel sent by an older agent
  that names an unknown root is refused by type, not dropped whole.
- **Increment 1.** With the facility unconfigured, a call to the granted read or write is refused
  as `grant_required` and nothing is written, and the panel tools behave as before; `answer.route` and
  `ask.withdraw` stay refused as they are today. A desk key alone cannot call them. An enrolled
  agent with no grant is refused, and the refusal is recorded. A granted agent writes inside the
  granted directory: SEA-Forge's decision record carries the agent execution, the grant, the
  enrollment and the operator, with the file's digest. The same write is refused while SEA-Forge
  is unreachable. A write outside that directory, above the cap, after expiry or after revocation
  is refused, nothing is written, and the refusal is recorded. A grant that asks to redelegate is
  refused at issue. A grant issued for a human session is refused. A granted agent closes one of
  its own answered questions and withdraws one of its own unanswered ones. With the issuer
  stopped, no new write starts and files already written still open.
- **Increment 2.** A granted agent writes a list file and the panel shows it. The person moves a
  row through the panel: the file changes, the panel shows the new digest, and nothing is written
  to the answers store. The agent then writes naming the old digest: refused, the file is
  unchanged, the refusal is in the refusals collection. The person edits after the agent wrote:
  the edit is refused, the typed text is still in the composer, the card says who changed the file
  and when, and one action re-applies it. An edit in a native editor is found on the next open by
  its digest and reported as changed outside GodSpeed, with both digests. A Workbench write naming
  a stale digest is refused and the file is unchanged. A second agent key with no grant for that
  directory is refused. A write above the cap is refused. When the file is deleted, the panel says
  it is unavailable and nothing claims the artifact still exists.
- **When D6 declares the first OKF bundle.** A Markdown file whose only frontmatter is `type:
  report` is accepted; a file with no frontmatter is skipped; no Python runs.
- **Increment 3.** A file at digest d yields an `artifact_evidence` record whose digest is d.
  Registration gives the Cognitive stage. The same content registered twice gives the same
  `artifact_id`. One changed byte gives a different id, and the first attestation does not apply.
  After the file changes, verify reports the mismatch. A registration made without a trace
  identifier is valid and labelled as lacking one.

### What `/egm-draft` must settle

- The desk grant's own row under ruling R3: its class, its evidence and its bounds, recorded in
  the manifest as a deliberate exception to the P3 grant rows.
- The enrollment flow at the desk: who proves sponsorship, with what evidence, and where the
  enrollment is kept.
- The delegation grant's fields, SEA-Forge's records for it, and the `authority_epoch`.
- The door path for an `agent_execution` caller, and the manifest rows and owner-decision text it
  needs.
- Where the issuer runs (D15), and what Workbench's `AuthorityGrant` maps onto (D17).
- How a P2 operation performed under a grant is evidenced: the grant's own human evidence, an
  assertion per operation, or both.
- The read a granted agent needs before it can merge: through the door, or where it runs.
- The credential channel at the door: how a granted call presents `execution_ref` and
  `delegation_ref`, which the door's reserved-field list does not name (`reserved-fields.ts:23-53`).
- The record SEA-Forge writes for a granted operation: two principals today, the gateway and the
  end user; a granted operation adds the agent execution.
- The file-backed panel's block shape and the grammar `/4` migration.
- The wording and fields of each refusal.
- The normative text of the write rule, where its fixture set lives, and the atomic
  digest-and-rename procedure on each platform.
- Whether the superseded revision of an uncommitted file is kept, which decides the text of D11.
- What identifies a person-authored file in a registration when there is no run.
- The identity module of the `.sea` ideolect: its owner and its exports.
- Numbers after measurement: token budgets, caps, the grant's default expiry, the
  entries-per-stream bound.
- Whether documents are read at the desk (D3), on the evidence from increment 0.
