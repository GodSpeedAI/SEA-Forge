# Desk-door grant and file-backed editing

*   **Author:** Sam Prime
*   **Status:** Draft
*   **Date:** 2026-12-03
*   **Scope:** increments 0 to 2 of `concepts_brief.md` (second revision): showing Project files at
    the desk, the desk-door grant, and editing a file from the desk, Workbench and native tools.
    The registration bridge into SEA-Forge (increment 3) is left for its own design document once
    issues #136 and #142 settle.
*   **Kind:** design only. Nothing in any repository is changed by this document.
*   **Baseline:** Horizon `integration/cognitiveos-108` at `42f37bd`, SEA-Forge at `8ba5e432`,
    Cognate Workbench at `1c6d40c`, read on 2026-12-03. `concepts_brief.md` was written against
    that morning's heads and describes #138, #139 and #140 as unbuilt. That changed in the
    afternoon: #138 and #140 are closed, and #139's cutover is merged with the ticket still open.
    Where the two differ on a ticket's state, this document is current. The branches kept moving
while this was drafted; each anchor is cited by content, at the head named above.

--------------------------------------------------------------------------------

## Overview

People and agents in GodSpeed change the same content today only when that content is a file in
a Git repository, and no GodSpeed surface presents such a file as something a person can change.
At the desk (Horizon) an agent can publish a panel; the person can answer, pin, open and close it,
and cannot change one word of it. The agent cannot write a file at all. In Cognate Workbench a
person can read a file and cannot save a change.

This design keeps files as the one thing people and agents both edit, and adds what is missing
for them to do that from the desk. It has three parts, each one able to stand on its own:

1. **Show what exists (increment 0).** A Project document can be shown at the desk, read-only,
   with a typed refusal for any path outside an attached Project.
2. **The desk-door grant (increment 1).** A desk agent may read and write a file inside a
   granted directory, and only under a grant the operator gave it. The facility is off unless the
   operator turns it on. The grant is the one Horizon's frozen identity contract already defines;
   this design implements it for one family of operations and does not invent another.
3. **The same file in two hands (increment 2).** A panel shows a file and is bound to the digest
   of the file it showed. The person changes the file through the panel, in Workbench, or with
   any tool. The agent reads the change and continues on the same file.

The SEA-Forge ledger stays the only settlement authority. Nothing here registers, attests or
promotes an artifact.

## The Problem

1. **No person can change what an agent produced.** Horizon's person operations on a panel are
   `human.answer`, `human.pin`, `human.panel.close` and `human.panel.open`. Workbench states in
   `workspaceFiles.ts`: "Read-only: no write capability exists here."
2. **A desk agent has one output.** Its door offers `show_surface`, `ask_human`, `annotate`,
   `arrange` and `read_responses`. No tool produces or references a file.
3. **A desk key holds no authority.** Horizon's record contract says of a registered agent: "It
   holds no delegation head of its own either: the agent door has no grant to spend until the
   issuer exists" (`records.ts:549-551`). The frozen policy requires `humans_have_no_grant` and
   `agent_identity_never_derived_from_request` (`policy.yaml:33-39`).
4. **An agent is invisible to SEA-Forge.** Horizon sends a human's governed commits as the gateway
   `on_behalf_of` the operator and leaves every other caller "unchanged"
   (`delegating-authority.ts:7-9`). A request an agent causes would be recorded with the operator
   and the gateway, not the agent.
5. **The desk store is small by design.** Every panel command lists the whole answers collection
   and filters in memory (`panel-answers.ts:112-120`); records are never deleted
   (`panel-records.ts:7, 218`). It is not a place for co-edited content.
6. **Identity is spelled three ways.** Horizon, SEA-Forge and Workbench each carry their own
   `.sea` interaction model. They share four names, and "Operator" is a person in one model and
   the agent in another.

**The proposed solution.** Do not build an editor over panels and do not build a second grant
system. Let a desk agent write a file only when the operator has given it a bounded grant, with
every such write decided and settled by SEA-Forge. Let the panel be a view of that file. Leave
the desk as it is until the operator turns the facility on.

**What the owner has ruled.** Three rulings fix the shape of the solution and are inputs to this
design, not questions in it:

- R1: Horizon's contract is not frozen for its own sake. It changes when necessity requires.
- R2: the desk door gets a grant, off by default.
- R3: the desk defaults with the grant off; the human must grant use of it, within the human's
  authority.

## Goals

Each goal names the acceptance test in `concepts_brief.md` that shows whether it is met.

*   **G1. A person can read a Project document at the desk.** A file inside an attached Project
    renders through a `document` block. A path outside the Project, a symlink whose target is
    outside it, and a protected path are each refused with a typed refusal and the panel is not
    lost. (Increment 0.)
*   **G2. An older agent is not dropped whole.** A panel sent by an older agent that names a
    Project that is not attached is refused by type. (Increment 0.)
*   **G3. With the facility off, the desk behaves as it does today.** A call to the granted read
    or write writes nothing and is refused as `grant_required`; `answer.route` and
    `ask.withdraw` stay refused. (Increment 1.)
*   **G4. A desk key alone changes no bytes.** Only an enrolled agent holding a live grant can
    call the granted read and write, and only inside the granted directory. (Increment 1.)
*   *   **G5. Every granted write is decided and settled by SEA-Forge.** The decision record carries
    the agent execution, the grant, the enrollment and the operator, with the file's digest. After
    the write Horizon submits the digest on disk as evidence and keeps SEA-Forge's settlement
    reference; the answer is returned as SEA-Forge gives it. The write is refused while SEA-Forge
    is unreachable. (Increment 1.)
*   **G6. A grant is bounded and revocable.** A write outside the granted directory, above the
    cap, after expiry or after revocation is refused, nothing is written, and the refusal is
    recorded. A grant that asks to redelegate is refused at issue. A grant issued for a human
    session is refused. (Increment 1.)
*   **G7. Two refused operations unlock under the grant.** A granted agent proposes to close one of
    its own answered questions and to withdraw one of its own unanswered ones. Each waits for the
    person's approval with a passkey, as its row requires, and the effect then happens. (Increment 1.)
*   **G8. An issuer outage stops new work and loses nothing.** With the issuer stopped, no new
    write starts and files already written still open. (Increment 1.)
*   **G9. A person edits an agent's file from the desk.** The person adds, removes, moves and
    rewrites rows of a list through the panel; the file changes and the panel shows the new
    digest; nothing is written to the answers store. (Increment 2.)
*   **G10. The person's revision wins.** An agent's write that names a stale digest is refused and
    the file is unchanged. A person's stale edit is refused, kept in the composer, shown with who
    changed the file and when, and can be re-applied with one action. (Increment 2.)
*   **G11. One revision identity.** A revision is a content digest across the panel and the file.
    A Workbench write naming a stale digest is refused and the file is unchanged. (Increment 2.)
*   **G12. A change outside GodSpeed is seen, not misattributed.** An edit in a native editor is
    found on the next open by its digest and reported as changed outside GodSpeed, with both
    digests. (Increment 2.)
*   **G13. A deleted file leaves no claim.** When the file is deleted, the panel says it is
    unavailable and nothing claims the artifact still exists. (Increment 2.)
*   **G14. Identity terms are stated once and carried into the three models.** In the three `.sea`
    interaction models, the Workbench role that means the agent is not called Operator, Horizon's
    case entity is Case View, the grant this design implements is Delegation Grant in Horizon's and
    SEA-Forge's models, and Horizon names phone enrolment and agent enrollment apart. No code
    identifier changes. (Brief in-scope goal: identity terms stated once. Increment 1; part 10.)

## Non-Goals

*   No new artifact store, service, database, daemon or UI composition system.
*   No grant kept by Horizon, and no second grant mechanism beside the one SEA-Forge holds.
*   No editing of panel records in Horizon's answers store (decision D13, raised in Open
    Questions).
*   No journal beside any file. An agent's write is recorded by SEA-Forge's decision and
    settlement, and a refusal by the existing `horizon-refusals` collection.
*   No child grants until a journey needs one.
*   No change to the issuer profile, the policy or the record contract. This design implements
    them. Its one departure, the desk grant's own row, is recorded in the manifest as a deliberate
    exception (ruling R3).
*   No general document editor at the desk, and no rendering of Markdown in surfaces (decision
    D3).
*   No simultaneous editing of one file from two places, and no replication between Cells.
*   No generated application holding a grant (issue #146).
*   No shared surface-vocabulary package before a journey needs one (decision D5).
*   No OKF validator, and no OKF runtime.
*   No integration of Plannotator or of any open-artifact project.
*   No retirement of the SDK run-output blob store (decision D4).
*   No unification of the three `.sea` interaction models beyond an identity module of names.
*   No registration, attestation or stage transition: increment 3 is out of this document.
*   No change to an active convergence branch. Increment 1 is a proposal to the owners of #141
    and #142 and of the hardened profiles #138 closed, and is not implemented during the
    convergence.

## Open Questions

Kept here across drafting sessions so that none is asked twice. Decisions already taken are listed
under Technical Plan, "Decisions this plan rests on", and are not repeated here.

*   **Under which security profile a desk grant is admitted.** #138 closed with two profiles,
    `hardened` and `rootless_dev`, in Horizon and in SEA-Forge. Whether a desk grant is admitted
    under `rootless_dev`, or only under `hardened`, is the owner's decision, in the implementation
    plan.
*   **What evidence a desk grant uses before issue #141 lands.** The accepted evidence is a
    passkey bound to the granting, which needs the per-action passkey path #141 builds on the desk
    routes. Until then the facility cannot be turned on, or Stage 0B's weaker protected-terminal
    evidence is accepted by policy. The owner decides, in the implementation plan.
*   **How a Project is made readable, and a directory writable, for the runtime account under
    `hardened`.** #138 closed with no such permission in the runbook. The plan sets out the
    operator-run route in 4 and 5.2, after the runbook's own rule. Taken with the profile question,
    in the implementation plan.
*   **D3. Are documents read at the desk?** After increment 0, on evidence.
*   **Some identity names still the owner's.** What Workbench's `AuthorityGrant` is called after
    D17's migration, and its task-axis grant; what Workbench's own `CaseRecord` is called, where the
    identity note proposes a Local Change Case name; whether SEA-Forge's `AutomatedActor` and
    Workbench's `OperatorAgent` take the ledger's Agent Procedure; and the Workbench namespace
    `deepseek-harness.interaction`. Decided in the owner's vocabulary work before the models are
    edited.

## Critical User Journeys (CUJs)

### CUJ 1: A person reads a Project document at the desk

*   **Given**: the Project is attached in Horizon's project registry, and the file is inside it.
*   **When**: an agent publishes a panel whose `document` block names the file by a `file:`
    reference, or the person opens such a panel.
*   **Then**: the file renders as text, cut at the grammar's document limit. The panel records the
    digest of what it showed. A path outside the Project, an escaping symlink or a protected
    path is refused with a typed refusal and the panel is not lost. Proves G1 and G2.

### CUJ 2: An operator turns the facility on and gives an agent a grant

*   **Given**: the facility is off, so the door admits only the bearer-key panel tools.
*   **When**: the operator enables the facility, enrolls an agent instance with a sponsor proof,
    and gives it a grant for one directory.
*   **Then**: the grant is held by SEA-Forge, names the operator as its giver, covers one
    operation family and one directory, cannot be redelegated, expires, and can be revoked. A
    grant issued for a human session is refused. The operator is verified when giving it (the
    evidence is an Open Question). Proves G6.

### CUJ 3: A granted agent writes a list, and the desk shows it

*   **Given**: the agent is enrolled and holds a live grant for the directory; SEA-Forge and the
    issuer are reachable.
*   **When**: the agent reads the file, then writes it through the door naming the digest it read.
*   **Then**: SEA-Forge decides the write and its record holds the agent execution, the grant, the
    enrollment, the operator and the file's digest. The file is written atomically. Horizon
    submits the digest on disk and asks SEA-Forge to settle. The outcome carries SEA-Forge's
    settlement reference, and the panel shows the new digest. Proves G4 and G5.

### CUJ 4: A person edits the list and the agent continues on it

*   **Given**: CUJ 3 has happened and the panel shows the file.
*   **When**: the person moves a row through the panel; the agent later reads the file and writes
    naming the new digest.
*   **Then**: the file changes on the person's edit and the panel shows its new digest; nothing
    is written to the answers store. The agent's write is accepted because it names the current
    digest. Proves G9.

### CUJ 5: A stale write is refused on either side

*   **Given**: the person and the agent have both read digest A.
*   **When**: the person edits first, and the agent then writes naming A; or the agent writes
    first, and the person then saves an edit built on A.
*   **Then**: the agent's write is refused, the file is unchanged, and the refusal is in the
    refusals collection. The person's edit is refused, the typed text is still in the composer,
    the card says who changed the file and when, and one action re-applies it. Proves G10 and
    G11.

### CUJ 6: An ungranted key tries the granted write

*   **Given**: the facility is on, and the caller holds a desk key but no grant.
*   **When**: it calls the granted write.
*   **Then**: the call is refused as `grant_required`, nothing is written, and the refusal is
    recorded with who was refused. Proves G3 and G4.

### CUJ 7: The operator revokes a grant

*   **Given**: an agent holds a live grant.
*   **When**: the operator revokes it, and the agent then calls a granted operation.
*   **Then**: no new granted operation is admitted after the revocation takes effect. Files
    already written remain ordinary files and still open. Proves G6.

### CUJ 8: A file changes outside GodSpeed

*   **Given**: a panel is bound to a file at digest A.
*   **When**: the file is edited in a native editor and the panel is opened again.
*   **Then**: the panel reports that the file changed outside GodSpeed, with digest A and the new
    digest, and attributes nothing to an agent. Proves G12.

### CUJ 9: With the facility off, a person still gets a change made

*   **Given**: the facility is off and the agent has put a list on the board as a panel.
*   **When**: the person answers a question the agent asked, asking for a change, and the agent
    reads the answer.
*   **Then**: the agent republishes the panel with the change. The person never changed the panel
    directly. This is today's behaviour and this design does not change it.

### CUJ 10: The issuer stops

*   **Given**: an agent holds a live grant.
*   **When**: the issuer becomes unavailable and the agent calls a granted operation.
*   **Then**: no new operation starts; files already written still open. Proves G8.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

### Decisions this plan rests on

Taken by the owner on 2026-12-03, on the recommendations of `concepts_brief.md` and of the first
section of this draft. They are inputs to this plan, not questions in it.

| Id | Decision |
|---|---|
| Scope | Increments 0 to 2. The registration bridge has its own document later. |
| D13 | Editing of panel records in Horizon's answers store is dropped. Files carry all editing. |
| D15 | The credential issuer runs inside the Horizon runtime process, under Horizon's service account, as a separate module with its own key custody. |
| D17 | Workbench's `AuthorityGrant` migrates onto the delegation grant later. Increments 0 to 2 do not touch it. |
| The desk grant's row | Class P2. The operator verifies with a passkey when giving the grant. One operation family, one directory, at most eight hours, not redelegable, revocable. |
| The credential channel | A signed credential in the Authorization header, and the request signed by the agent's key. No identity in the body. |
| The granted read | Through the door, under the same grant. |
| The granted directory | Inside an attached Project, named by the grant. Ignoring it in Git is the operator's choice per repository. |
| Turning it on | The issuer configuration alone. Absent means off. |
| D9 | Horizon reads attached Projects and writes only inside the granted directory. The permission is set when the operator grants. |
| D11 | A person's edit of a file is P1, justified by the stale-write refusal and by Git at commit. |
| D16 | Workbench's role "Operator" becomes Agent Procedure. The grants become Action Grant and Delegation Grant. "Phone enrolment" is split from "agent enrollment". Horizon's `CaseRecord` becomes Case View. |
| D2 | A panel while no grant is held; a file once an agent holds a grant. |
| The list file format | C: one pipe table in a Markdown file, with an OKF `type:` line in its frontmatter. Chosen on 2026-12-03 among three options (section 7). |

Rulings R1 to R3 stand behind them.

### 1. What changes, and where

| Part | Product | Change | Increment |
|---|---|---|---|
| Attached Projects | Horizon | none added: the attached Projects of the registry #140 created (`src/config/projects.ts`) | 0 |
| The `file:` binder | Horizon | a new first path segment that names an attached Project, resolved under that Project's real path with the containment check the binder already has | 0 |
| Surface grammar | Horizon | `horizon.surface/4`, with the `/3` reader kept | 0 |
| The issuer | Cognate identity package, hosted by Horizon | enrollment, credential issue, custody verdict | 1 |
| The agent door | Horizon | a credential caller path; two tools, a read and a write; two refused tools admitted under a grant | 1 |
| Delegation grants | SEA-Forge | a ledger stream for grants and one for the authority epoch; three verbs to issue, revoke and list | 1 |
| The authority decision | SEA-Forge | a live-grant check for an agent actor; a read action beside the existing write action | 1 |
| The caller's name | Horizon | the delegating authority names a credentialed agent as `on_behalf_of`, as it names a signed-in operator today | 1 |
| Settlement | Horizon | evidence and settlement for the granted write and the person's edit, on the path a navigation commit uses | 1 |
| Identity names | Horizon, SEA-Forge, Cognate Workbench | the renames decision D16 names, in the three `.sea` interaction models and their glossaries; no code identifier | 1 |
| The file-backed panel | Horizon | a panel bound to a file by digest; four person controls that write the file | 2 |
| The Workbench write | Cognate Workbench | `workspace.file.write` through the execution world, naming the digest it supersedes | 2 |

Nothing else is added. There is no journal beside a file, no child grant, and no edit to a panel
record.

### 2. The granted write, end to end

```text
 agent                         Horizon (runtime, service account)            SEA-Forge (server)
   |                                      |                                        |
   |-- Authorization: credential -------->|                                        |
   |-- body + signature over digest ------>|                                        |
   |                                      | verify credential: issuer signature,    |
   |                                      | holder key, ttl <= 900 s, epoch         |
   |                                      | resolve the row: P2, caller kind        |
   |                                      | agent_execution                          |
   |                                      |-------- authority_request --------------->|
   |                                      |         actor: Horizon's gateway actor  |
   |                                      |         on_behalf_of: the agent, role    |
   |                                      |                                        | identity.resolve_delegated
   |                                      |                                        | delegation audit record
   |                                      |                                        | decide: policy, sponsor,
   |                                      |                                        | live grant, epoch
   |                                      |<------- decision, committed ------------|
   |                                      | write the file atomically,               |
   |                                      | precondition: digest read = digest on disk|
   |                                      |-------- authority.evidence: digest ----->|
   |                                      |-------- authority.settle ------------->|
   |                                      |<------- settlement reference ---------|
   |<---- outcome, digest, reference ----|                                        |
```

Four things make this path different from a bearer-key call. The caller is an agent execution
proved by a credential, not a key. The operation is governed, so SEA-Forge decides it before any
byte changes. Execution is not settlement: after the write Horizon submits the digest on disk as
evidence and asks SEA-Forge to settle, on the path it already uses for a governed navigation
commit (`settlement.ts:4-11`). The outcome names SEA-Forge's answer, and nothing upgrades it.

### 3. Records

**Delegation grant**, held by SEA-Forge in a new ledger stream. Fields are those of the frozen
record `HorizonDelegationGrant` (`contracts/identity/v1/records.json`). For a desk grant:

| Field | Value |
|---|---|
| `grant_ref` | a new id |
| `parent_ref` | null: a root grant |
| `delegator_ref` | the operator's actor |
| `agent_ref` | the enrolled agent principal and instance |
| `audience` | the Horizon agent door |
| `operations` | one family: the desk artifact read and write, `answer.route`, `ask.withdraw` |
| `resource_selectors` | one attached Project's name and one directory under it |
| `budget` | a byte cap per write |
| `not_before`, `expires_at` | at issue, and at most eight hours later (`policy.yaml:19`) |
| `depth_remaining`, `redelegate` | 0 and false |
| `offline` | false: P2 is never offline (`policy.yaml:34`) |
| `human_evidence` | the passkey receipt for the granting |
| `authority_epoch` | the epoch at issue |

**Authority epoch**, in its own stream: one number per authority. It moves only when a grant is
revoked. A credential carries the number at its issue, and admission needs equality. This is the
"Stop admission" guarantee the issuer profile names (`issuer-profile.yaml:211-215`).

**Enrollment**, kept by the issuer module: principal id, agent instance id, the agent's P-256
public key, the sponsor (the operator's actor), the sponsor proof, the issuer generation, and the
times.

**Credential**, issued for one execution and at most 900 seconds (`policy.yaml:13`): execution
reference, attempt id, the holder key, the authority epoch, the issuer generation, the audience,
and the issuer's signature.

**A file-backed panel**, in Horizon's existing panel record: the attached Project's name, the path
inside it, the digest last shown, and the time it was bound. `owner_key` keeps its present
meaning for the panel: it decides who may republish the panel. It never decides who may write the
file; the grant does.

**A settlement reference**, kept by Horizon beside the file-backed panel record and replaced on each
write: SEA-Forge's answer, the envelope id and the ledger entry, in the shape a navigation commit
already uses (`navigation-settlement.ts:33-45`). It is a reference to SEA-Forge's record, not a
journal of edits. The history of writes is SEA-Forge's.

### 4. Increment 0: attached Projects and the `file:` binder

Today a `file:` source must begin with one of six directory names (`grammar.ts:180`), and the
binder resolves it under the active Project's root, which follows the attached Project (#140,
`app.ts:568`), refusing a path that escapes by a symlink (`binder.ts:197-222`). Those six names
were chosen for Horizon's own repository, so they cannot address a document in the Project a
person is working on. The change uses what #140 built and adds little:

- The roots are the attached Projects of Horizon's project registry
  (`src/config/projects.ts`). Each has a name and a path, one is active at a time, and the
  registry is client metadata kept in `projects.toml`.
- The grammar adds one first segment, `project`, whose second segment is an attached Project's
  name. Every segment after it is a plain name, as today.
- The binder resolves the rest under that Project's real path and applies the check it already
  has: the real path must stay inside the Project. It adds the protected-path refusals
  Workbench's file browser already keeps, `.git` and secret files among them
  (`workspaceFiles.ts`), and keeps the 64 KiB read cap.
- The panel records the digest of what it showed.
- The grammar becomes `horizon.surface/4`. Horizon keeps reading `/3`, as it kept `/2`
  (`grammar.ts:27-29, 711-713`). An older Horizon that receives `/4` fails the whole panel,
  because its schema is strict; so an agent reads the schema name from the catalogue before it
  uses the new segment. The catalogue already returns it (`app.ts:2614`).

A path outside every attached Project, a symlink whose target is outside it, and a protected path
are each a typed refusal on that block. The panel is not lost. A Project that is detached stops
being addressable, and a panel that names it is refused by type on its next render.

Under the `hardened` profile the runtime runs as the system account `godspeed-horizon`, and the
operator's login is in neither service account (`gateway-runbook.md:15-19`). The runtime can read a
Project only if that account can traverse and read it, and the runbook sets no such permission.
This design adds none for reading. A document block on a file the account cannot read is refused
with the typed read failure, and the panel is not lost.

### 5. Increment 1: the desk-door grant

**5.1 Off by default.** Horizon's configuration gains an issuer section. When it is absent, the
loader reports that no qualified issuer is configured, which the contract calls a legitimate
state: "the host runs without agent authority rather than downgrading to a weaker claim"
(`issuer.ts:12-14`). The door then behaves as it does today. The two new tools are unlisted to a
key-only caller and refused; the two refused tools stay refused.

**5.2 Enrollment.** Enrollment gives an agent instance three things, in three places:

1. The issuer module enrols the instance: its key, principal, instance id and sponsor, once. The
   sponsor proof is the operator's confirmation; an agent cannot enrol itself.
2. SEA-Forge gets the agent as an actor with standing: an identity binding that declares its role
   (`identity.rs:427-449`), its principal in the gateway's `delegable_actors`
   (`config.rs:48-63`), and a sponsored entry in the authority policy, because the engine
   escalates an agent with no sponsor (`sea-forge-authority/src/lib.rs:4450-4470`).
3. The operator sets the filesystem permission. Under the `hardened` profile Horizon runs as
   `godspeed-horizon` (`gateway-runbook.md:15-19`). Two accounts then write one directory, the
   operator's and the runtime's, so each must be able to change what the other created. The
   operator gives both that right on the granted directory once, with access-control entries that
   new files inherit. Horizon prints the command and sets nothing itself, which is the runbook's
   own rule: nothing runs a privileged command by itself (`gateway-runbook.md:42`). When the
   operator gives the grant, Horizon asks the operating system whether its account can write the
   directory, and does not ask SEA-Forge for the grant if it cannot. Under `rootless_dev` the
   operator's own account writes and there is no step.

SEA-Forge swaps its configuration by reload (`sea-forge-server/src/lib.rs:470`), so the binding
and the allowlist need no restart. Whether the policy entry is read at each decision or at start
is checked in the implementation plan. The enrollment command writes the entries and asks for the
reload.

**5.3 Giving a grant.** The operator gives a grant at the desk. Horizon asks SEA-Forge to record
it, sending the operator's passkey receipt as the human evidence. SEA-Forge writes the grant and
returns its reference and the current epoch. The passkey path is the per-action one that #141
builds on the desk routes; what a grant uses before #141 lands is an Open Question.

**5.4 The credential and the door.** The agent obtains a credential from the issuer for one
execution and sends it in the Authorization header. The door changes in this order:

1. It verifies the credential: the issuer's signature, the holder key against the enrollment, the
   lifetime, the audience, and the epoch against SEA-Forge.
2. It verifies the request: the body is signed by the holder key over a digest of the request,
   and `request_id` is new. A retry with the same id returns the earlier response and writes
   nothing, as today (`app.ts:2451`).
3. It resolves the row with the catalogue (`manifest.ts:844-859`) and finds a governed operation.
   Today the freeze gate refuses every governed row at this door (`app.ts:422-445`). For a
   credentialed caller with a live grant, the gate instead sends the authority request in 5.5.
   For every other caller it refuses as it does now.

The door takes no identity from the body. That rule stands, and it is why the references travel
in the credential rather than in two body fields, which the reserved-field list does not name
(`reserved-fields.ts:23-53`).

**5.5 The decision at SEA-Forge.** Horizon sends the request it already sends for a governed
operation, as its gateway actor, with `on_behalf_of` naming the agent and its role. That is the
call its delegating authority makes today for a signed-in operator and for nobody else
(`delegating-authority.ts:26-40`); it makes it also for a credentialed agent. SEA-Forge admits
that only if the connection is the gateway's uid, the agent is allowlisted and the agent's
binding declares the role (`identity.rs:729-828`). It writes the delegation audit record before
anything runs (`delegation_audit.rs:1-21`). The decision itself is `decide`
(`sea-forge-authority/src/cep.rs:1131-1140`), with one addition: for an actor whose type is agent,
the engine requires a live grant that covers the operation family and the path, at the current
epoch. Without one the verdict is an escalation whose reason is `grant_required`. With one, the
committed decision carries the grant reference.

The write's own row states its human evidence: none for an agent under a live grant, because the
grant carries the operator's passkey receipt from when it was given (5.3). The contract already has
that shape for `grant.redelegate`, whose evidence is `AGENT_NONE_HUMAN_A3_UV` (`operations.yaml:745`).
The row's text is written in the implementation plan.

The write is `AuthorityAction::WriteFile { path, content_hint }`, which the engine already has
(`sea-forge-core/src/types.rs:213-216`); `content_hint` carries the digest of the content. The
read has no action today and gets one, `ReadFile { path }`, because a read that needs a grant is
a governed operation under the record contract (`records.ts:616-621`).

Horizon writes only after an allow. The write is atomic: a temporary file in the same directory,
then a rename, with the precondition that the digest the agent named is the digest on disk.

**5.6 Settlement.** After the rename, Horizon reads the digest on disk, submits it as evidence and
asks SEA-Forge to settle (`authority.evidence`, `authority.settle`), through the settlement a
governed navigation commit already uses (`adapters/settlement.ts`). With RealityTrace configured,
the invocation's observation becomes the execution trace. Without it the evidence is `unknown`
and SEA-Forge answers `unsettled` (`settlement.ts:8-11`). The outcome to the agent carries that
answer as SEA-Forge gave it. A person's edit (6.3) settles the same way.

**5.7 Revocation.** The operator revokes at the desk. SEA-Forge marks the grant and advances the
epoch. Every credential issued before is refused from then on, and an agent with another live
grant gets a new credential. Files already written are ordinary files.

**5.8 The two refused operations.** `answer.route` and `ask.withdraw` are P2 rows executed by the
registered agent and refused at this freeze (`operations.yaml:544-559, 570-577`;
`app.ts:2653-2657`). They join the same operation family. For a credentialed caller with a live
grant they take the path in 5.4 to 5.6, and for everyone else nothing changes. Their class and
their human evidence stay as the row states (`operations.yaml:555-558`). The grant opens the path
and changes neither. The catalog names what the agent path lacks today: an execution proof, a live
bounded grant, a pending record and the person's evidence (`operations.yaml:1393-1414`). The grant
supplies the first two. The other two come from the path: each call waits for the person's approval
with a passkey, within the ten-minute pending life a P2 row has (`operations.yaml:87-92`). Changing
that would change two frozen rows, which this design does not propose.

### 6. Increment 2: the file-backed panel

**6.1 The block.** A `document` block whose source is a `file:` reference inside an attached Project
gains the digest it was bound to. On every render the binder reads the file and computes its
digest. If it differs from the bound digest, the panel says the file changed outside GodSpeed,
names both digests, and offers to show the current file. It attributes the change to nobody.

**6.2 The list file.** A list file is a Markdown file in the shape OKF v0.3 gives a concept
(`SPEC.md:112, 129-135`, revision `527e81a`): it starts with a frontmatter block, two lines `---`
around a YAML mapping with a non-empty `type` key, and its body is CommonMark with GitHub-flavored
tables (`SPEC.md:172`). The panel binds to the body's one pipe table: a header row, a delimiter row
and data rows. The `type:` value is free-form, because OKF registers no type values (`SPEC.md:155`),
and the panel does not read it. The file is not named `index.md` or `log.md`, which OKF reserves
(`SPEC.md:97-104`). Which directories are OKF bundles is the brief's decision D6 and is not made
here: a list file carries its `type:` line wherever it is.

The panel changes neither the frontmatter nor any line outside the table, which is also what OKF
asks of a producer (`SPEC.md:135`). A cell holds one line of text. A pipe character inside a cell
is written escaped.

A file with no `type:` line, or with no pipe table, is not a list file: the panel shows it as text
and offers no row controls. A file with two pipe tables is refused by type, and nothing is changed.
The remedy is to move one table to another file.

**6.3 Person edits.** Four controls, each one operation on one line of the table. Adding a row
appends a line. Removing a row deletes a line. Moving a row swaps a line with its neighbour.
Rewriting a cell replaces the text between two pipes on one line. Horizon writes each line itself,
so a control never leaves a row with the wrong number of cells. Each control is a human-session
write of class P1 (D11) and goes through the same atomic write with the same precondition as the
agent's write. A stale edit is refused with the four facts the brief names, the typed text stays in
the composer, and one action re-applies it. The refusal goes to `horizon-refusals`
(`refusals.ts:1-26`). Nothing goes to the answers store.

**6.4 Digest on open.** Horizon keeps the last digest it saw for each file it has shown, in a
small record beside the panel record. Its first open records the digest and asserts nothing about
who wrote it. The Workbench write keeps its own baseline, recomputed from the file or Git when it
is missing, with the reconstruction recorded.

**6.5 The agent's side.** The agent reads the file through the door, which returns the digest. It
rebases and writes naming that digest. A write naming a stale digest is refused by the
precondition, whatever the client is. This design adds no check of the table's shape at write
time. A write that leaves the file without one readable table is accepted as a write, and the panel
then shows the file as text without row controls (6.2).

### 7. Decision: the format of an editable list file

A panel edits rows. The file has to say which rows. Three formats could carry that. The owner chose
C on 2026-12-03. Section 6.2 states what the choice means for the file.

| Option | Mechanism | Trade-off | Fails when |
|---|---|---|---|
| A. A list inside a Markdown document | The block binds to one contiguous list in a `.md` file, marked by a heading or a marker line. An edit rewrites that list and leaves the rest of the file alone. | Readable and editable in any tool. Columns are text. The list must be found again after a native edit, so it needs a stable marker. | A native edit moves or duplicates the marker, or the list uses syntax the panel does not model, such as nested or multi-line items. |
| B. A structured data file | The whole file is JSON or YAML and holds only the rows. Fields map one to one to columns. | Exact structure and typed columns. Unpleasant to read as prose, and a hand edit can break the syntax. | The list belongs inside a document with prose around it. |
| C. A Markdown table with frontmatter | As A, restricted to one pipe table, with an OKF `type:` line above it. | Columns are explicit and the file says its type. A pipe character in a cell needs escaping. | Cells need long text or line breaks, or the directory is not an OKF bundle. |

Two points of the chosen option are made precise in 6.2 and were not put to the owner separately:
the table is found as the only pipe table in the file, with no marker or heading to keep stable,
and nothing checks the table's shape when an agent writes.

### 8. Failure modes

| Event | What happens |
|---|---|
| No issuer configured | the door behaves as today; nothing can be granted |
| Issuer stops | no new granted operation starts; files already written still open |
| SEA-Forge unreachable | the granted write is refused as `authority_unavailable`; nothing is written |
| Credential expired, or its epoch is old | refused; the agent asks the issuer for a new one |
| Grant revoked | refused from the moment the epoch moves |
| Path outside the granted directory, or a symlink out of it | refused before any authority request |
| Write above the cap | refused |
| The same request sent twice | the second returns the first response and writes nothing |
| The facility switched off | rows refuse as `grant_required`; files already written remain ordinary files |
| SEA-Forge unreachable after the write, before the settlement | the file is written; the outcome says the write is done and its settlement is `unavailable`; no retry is added |
| Evidence `unknown`, because RealityTrace is not configured | SEA-Forge answers `unsettled`, and the outcome says so |
| The runtime account cannot write the directory | the grant is not asked for; Horizon prints the command that gives the permission |
| A list file with no `type:` line, no pipe table, or two pipe tables | shown as text, with no row controls, or refused by type; nothing is changed |

### 9. Interfaces changed

- Horizon agent door: a credential caller path; two tools; two tools admitted under a grant.
- Horizon catalogue: schema `/4`; the agent's creation rule, which says when to write a file.
- Horizon desk routes: four person operations on a file-backed panel.
- Horizon authority adapter: a credentialed agent is named as `on_behalf_of` (`delegating-authority.ts`).
- Horizon settlement: the granted write and the person's edit settle as a navigation commit does. No new path.
- Horizon configuration: the issuer section. The Project roots are the attached Projects of the
  registry #140 created; none is added.
- Horizon surface grammar: `/4` and the `/3` reader.
- SEA-Forge server: three verbs in the `authority` family, to issue, revoke and list a delegation
  grant; two ledger streams; a read action beside the write action; the live-grant check in
  `decide`.
- SEA-Forge configuration: the agent's binding, the allowlist entry and the sponsored policy
  entry, written by enrollment.
- Cognate identity package: the issuer module's exports, consumed by Horizon through the vendored
  tarball and the exact-version check (`package.json:16`).
- Cognate Workbench: `workspace.file.write`.
- The three `.sea` interaction models and their glossaries: names only, as part 10 lists.

### 10. Identity names (decision D16)

The owner's vocabulary of 2026-11-20 fixes the names. The three `.sea` interaction models have not
caught up: "Operator" is a person in SEA-Forge's model and the agent in Workbench's, Horizon's model
has no identity terms at all, and "grant" names four mechanisms
(`recon/identity-interop-and-ideolect.md`, sections 3 to 6). This part changes names and nothing
else. Each model keeps its own file, and each definition stays with its owner (ADR 0001). No pack
is built and nothing is pinned by hash.

| Today | Where | Becomes |
|---|---|---|
| `Role "Operator"`, meaning the agent | Workbench model (`interaction-model.sea:307`) | Agent Procedure (ledger row A2) |
| `CaseRecord` | Horizon model (`interaction-model.sea:170`) | Case View (ledger row N2) |
| the kernel's move-only proof: `ActionGrant` in code, and in no model | SEA-Forge | Action Grant (ledger row C1), a named record in SEA-Forge's model beside `Sponsorship` |
| the grant of the frozen contract | in neither Horizon's nor SEA-Forge's model, and Horizon's model names no grant | Delegation Grant: defined with Horizon's frozen record, held by SEA-Forge |
| phone enrolment (`src/remote/enrollment.ts`) | Horizon | named apart from agent enrollment, which this design adds |

SEA-Forge keeps Operator for a person (ledger row N3). Code identifiers do not change:
`HorizonDelegationGrant` already carries the name, and a public record or a frozen contract is
approved on its own (`rename-impact.md`).

Some names stay the owner's and are listed in Open Questions: the two Workbench grants, Workbench's
own `CaseRecord` (`interaction-model.sea:243`), the name for an agent as caller in SEA-Forge's model
(`AutomatedActor`) and in Workbench's (`OperatorAgent`), and the Workbench namespace. Until they are
given, those records keep their present names in the models.

The glossaries change with the models: Horizon `docs/glossary.md`, SEA-Forge
`docs/reference/terminology.md`, Workbench `docs/glossary.md`. The owner's vocabulary package
records one row per rename.

An accepted `.sea` file is a costly edit, approved separately (`rename-impact.md`). Each rename is
therefore one entry in the implementation plan and is approved with this design. The renames ride
with increment 1, because the name Delegation Grant is first needed when the first grant is
recorded. None of them blocks increment 0.

### 11. What this plan leaves to the implementation plan

- The names of the two tools, the three verbs and the two streams.
- What `content_hint` means today, so the digest is carried the way the engine expects.
- The credential's encoding, taken from the identity package's CBOR and WebAuthn code.
- The passkey path used for a grant before #141 lands (Open Questions).
- The text of the desk grant's row in the manifest, as a deliberate exception to the P3 grant rows.
- How a write whose settlement call did not reach SEA-Forge is settled later. The runtime keeps an
  operation pending for a later settle call (`settle-awaiting-closure.ts:1-8`); nothing else is assumed.
- The access-control command Horizon prints for `hardened`.
- How the parser reads a ragged row, an escaped pipe and an empty cell. GitHub-flavored Markdown
  allows a row with fewer or more cells than the header; the panel never writes one.
- Every file touched, with its change and its reason.

--------------------------------------------------------------------------------

## Alternatives Considered

Each alternative was weighed against a decision in the Technical Plan. Most were weighed in the
brainstorm (`concepts_brief.md`, "Alternatives Weighed"). Those that arose while drafting say so.

### Where editing happens

#### Alternative 1: A new artifact service or store

*   **Pros**: one model built for artifacts; no dependence on panel or file formats.
*   **Cons**: a fourth home beside panels, Project files and the SEA-Forge ledger, and a second
    source of truth for content.
*   **Reason for rejection**: the brief forbids a new store, and three homes already exist. No
    journey needs a fourth.

#### Alternative 2: Editing panel records in Horizon's answers store (decision D13)

*   **Pros**: no file access and no grant; the person edits what is already on screen.
*   **Cons**: the store is sized for a few question cards. Every panel command lists the whole
    answers collection and filters in memory (`panel-answers.ts:112-120`), and records are never
    deleted. It would need four person operations, a record kind, a retention rule and a size
    budget, and it would be a second edit substrate beside files.
*   **Reason for rejection**: once a grant exists, files carry all editing. The owner confirmed D13
    on 2026-12-03.

#### Alternative 3: Panels only, with no path to a file

*   **Pros**: no change to the agent door; nothing new to authorize.
*   **Cons**: the person can never change what the agent produced, and desk content stays inside
    Horizon's store.
*   **Reason for rejection**: the first three journeys fail. This is today's state, and it is the
    problem.

#### Alternative 4: A save-to-file export of a panel, as a one-way copy

*   **Pros**: no grant needed; the file can be edited anywhere afterwards.
*   **Cons**: a conversion step and a second copy of content nobody has shown they need to keep.
    The agent's later changes do not reach the file.
*   **Reason for rejection**: deferred behind a trigger (brief C7), not built.

#### Alternative 5: A live link between a panel and a separate copy of its content

*   **Pros**: each surface keeps its own format.
*   **Cons**: two copies on independent clocks, and re-binding after either changes is undefined.
*   **Reason for rejection**: a panel that shows a file is a view bound to the file's digest. The
    file is the artifact (brief C11).

#### Alternative 6: The SDK run-output blob store, or Workbench's capability bundle store, as the document store

*   **Pros**: both exist.
*   **Cons**: the blob record has no editor, no revision chain and no consumer outside the SDK.
    The bundle store holds governed capability code with a version-folder lifecycle.
*   **Reason for rejection**: neither is a place where a person and an agent edit one object.

### How a desk agent gets to write a file

#### Alternative 7: Horizon writes a file on a desk agent's `show_surface`, with no grant

*   **Pros**: no new mechanism; the agent keeps one tool.
*   **Cons**: the desk key "has no grant to spend" (`records.ts:549-551`), so the write would be
    recorded as the operator's or the gateway's. Under the hardened profile the bytes would change
    under `godspeed-horizon` with nothing behind the key.
*   **Reason for rejection**: withdrawn on 2026-12-03 after the owner's question. Rulings R2 and R3
    followed: a grant, off by default, given by the person.

#### Alternative 8: Files first, under a bearer key, with the grant to follow

*   **Pros**: the first journey passes early.
*   **Cons**: it teaches the records to carry an unsponsored agent's effect as an ordinary
    operation, and every such write is a write under the operator's name.
*   **Reason for rejection**: the same question rules it out. The read-only step goes first instead.

#### Alternative 9: A grant kept by Horizon, as a flag on the agent key

*   **Pros**: one store, one process, no issuer.
*   **Cons**: the frozen contract makes Horizon a consumer that never creates a competing identity
    or approval system. A flag cannot be bounded by directory, operation, time or budget, and
    cannot name the person who gave it.
*   **Reason for rejection**: the grant is the one the contract defines, held by SEA-Forge.

#### Alternative 10: Reusing Workbench's `AuthorityGrant` as the desk grant

*   **Pros**: a store with suspension and revocation already written.
*   **Cons**: a second store with its own lifecycle, in a process the hardened Cell keeps off the
    authority socket. Its own model calls it a migration input.
*   **Reason for rejection**: decision D17. It migrates onto the delegation grant later, and
    increments 0 to 2 do not touch it.

#### Alternative 11: Class P1 for the granted write

*   **Pros**: no per-write decision at P2's cost.
*   **Cons**: the frozen record contract spends a delegation only on a governed operation
    (`records.ts:616-621`). A P1 write would hold a grant it does not spend, or be recorded without
    one.
*   **Reason for rejection**: the write is P2 (brief C13). Every desk agent's file write is a
    SEA-Forge decision.

#### Alternative 12: SEA-Forge writes the bytes through an executor of its own (arose while drafting)

*   **Pros**: one executor for every governed side effect.
*   **Cons**: SEA-Forge has no executor for a file write. The authority crate is the only user of
    `WriteFile`, and its boundary was set "before their first executor exists"
    (`sea-forge-authority/src/lib.rs:2400-2401`). Building one would give a second system account write
    access to the operator's Project under `hardened`.
*   **Reason for rejection**: Horizon already executes its own governed capability after a decision,
    a navigation commit, and settles it. The desk write uses that path (5.5 and 5.6).

#### Alternative 13: An installer step that gives the runtime account access to Project files (arose while drafting)

*   **Pros**: one command, run once; the operator need not think about a permission per directory.
*   **Cons**: a change to the installer, and so to deployment. It grants access to every Project at
    once, not to one granted directory. It goes against the runbook's rule that nothing runs a
    privileged command by itself (`gateway-runbook.md:42`).
*   **Reason for rejection**: the operator sets the permission on the granted directory once, and
    Horizon does not ask for the grant while its account cannot write there (5.2).

#### Alternative 14: Child grants

*   **Pros**: an agent could hand part of its grant to another agent.
*   **Cons**: no journey redelegates. Depth adds a second record shape and a narrowing check.
*   **Reason for rejection**: the frozen policy allows depth two, which is not a reason to build it.
    Root grants only (brief C14).

#### Alternative 15: Admitting `answer.route` and `ask.withdraw` in the read-only step

*   **Pros**: two refused tools would work in increment 0.
*   **Cons**: both are P2 rows, and there is no governed path for them until the grant exists
    (`operations.yaml:544-559, 570-577`).
*   **Reason for rejection**: the grant is that path. They join its operation family (5.8).

### How a change to a file is seen and recorded

#### Alternative 16: A file-watcher daemon for edits made outside GodSpeed

*   **Pros**: the panel updates as soon as the file changes.
*   **Cons**: default Cells run no extra daemons. A watcher needs one, plus restart handling and a
    permission under `hardened`.
*   **Reason for rejection**: compare the digest on open (6.1).

#### Alternative 17: A journal beside each file

*   **Pros**: a per-file history next to the file.
*   **Cons**: a second record beside the one SEA-Forge already writes for a governed write, with
    its own format, name and reader. Refusals already have a collection (`refusals.ts:1-26`).
*   **Reason for rejection**: dropped after the second review. The history of writes is
    SEA-Forge's, and Horizon keeps only a settlement reference (part 3).

#### Alternative 18: A change feed for file edits through `read_responses`

*   **Pros**: the agent would learn of an edit without reading the file.
*   **Cons**: a polling path whose cost grows with the backlog. `read_responses` is for answers.
*   **Reason for rejection**: the agent reads the file and compares digests. No new path (6.5).

#### Alternative 19: A version counter as the revision

*   **Pros**: small, and ordered.
*   **Cons**: two identity schemes with no defined comparison. A native edit changes no counter,
    and every later consumer would re-decide the relation.
*   **Reason for rejection**: a revision is a content digest everywhere (brief C2).

#### Alternative 20: Accepting a stale write with a warning, or discarding a person's stale edit

*   **Pros**: no composer state to keep, and the simplest code.
*   **Cons**: a warning permits a silent overwrite, which is the loss the seventh journey forbids.
    Discarding throws away the person's work.
*   **Reason for rejection**: a stale write is refused. A person's refused edit is kept and can be
    re-applied (brief C3; 6.3).

### Addressing a Project file (increment 0)

#### Alternative 21: One root name meaning the active Project (arose while drafting)

*   **Pros**: no registry lookup, and the smallest change to the grammar.
*   **Cons**: the same reference means a different file after the operator switches Projects. A
    panel would silently show another Project's document.
*   **Reason for rejection**: a reference names the attached Project. A panel that names a detached
    Project is refused by type (part 4).

#### Alternative 22: A new configuration list of Project roots (the plan's first form, while drafting)

*   **Pros**: independent of any ticket.
*   **Cons**: a second registry beside the one #140 built (`src/config/projects.ts`), with names
    of its own.
*   **Reason for rejection**: the registry exists. The plan uses it.

### The format of an editable list file (section 7)

#### Alternative 23: A list inside a Markdown document (option A)

*   **Pros**: cells can hold longer text, and nothing needs escaping.
*   **Cons**: columns are a convention inside each line, and the list must be found again by a
    marker that a native edit can move.
*   **Reason for rejection**: the owner chose C on 2026-12-03.

#### Alternative 24: A structured data file (option B)

*   **Pros**: exact structure, and typed columns.
*   **Cons**: unreadable as prose. A list that belongs in a document needs a second file, and a
    hand edit can break the syntax without anyone seeing it.
*   **Reason for rejection**: the owner chose C.

### Identity names (part 10)

#### Alternative 25: Semantic packs pinned by hash now

*   **Pros**: a hash proves which text was in force.
*   **Cons**: a pin ages at every model edit. Three repositories have three cadences and none owns
    the pack, and no `.sea-registry.toml` exists in any of the three.
*   **Reason for rejection**: wait for a second consumer. The ideolect starts with names only.

#### Alternative 26: One ideolect file for every domain at once

*   **Pros**: one place to look.
*   **Cons**: the three models differ on thousands of lines, and ADR 0001 federates by semantic
    owner.
*   **Reason for rejection**: identity is the only part this design needs.

#### Alternative 27: Renaming code identifiers with the model names

*   **Pros**: model and code could not drift apart.
*   **Cons**: a public record and a frozen contract are approved on their own (`rename-impact.md`),
    and `HorizonDelegationGrant` already carries the name Delegation Grant.
*   **Reason for rejection**: names only, in the three models and their glossaries.

--------------------------------------------------------------------------------

## Non-Functional Requirements

Only the concerns that are critical risks for this design are listed.

**Security.**

*   The door takes no identity from the body. A caller is an agent execution proved by a credential
    that is bound to its holder, at most 900 seconds old, issued for one execution and carrying the
    authority epoch (5.4).
*   No credential, signing key, agent key or passkey receipt is written to a log, a trace, evidence
    or a refusal. Records hold references and digests: the grant, the enrollment, the execution and
    the file's digest.
*   A grant bounds one operation family, one directory, a byte cap and eight hours. A path outside
    the directory, or through a symlink out of it, is refused before any authority request.
*   Under `hardened` two accounts write one directory, by a permission the operator sets. Horizon
    sets none and runs no privileged command.
*   With the issuer unconfigured nothing changes for any caller, and a desk key alone changes no
    bytes.

**Performance.** No measurement was made. What the design adds:

*   A granted read verifies a credential and makes one authority round trip. A granted write adds
    the atomic write and the settlement. With RealityTrace configured, settlement waits for its
    observation, bounded at 20 seconds today (`settlement.ts:114`), and the agent's outcome comes
    after it (5.6). The implementation plan measures a write with and without RealityTrace before
    it fixes any budget.
*   A panel reads its file and computes one digest on each render. A read is capped at 64 KiB, and
    a document is cut at the grammar's limit.
*   Horizon's answers store is unchanged: a file edit writes no record to it.

**Rollout and rollback.**

*   Off unless the issuer section is present. Removing the section turns the facility off: the rows
    refuse as `grant_required`, and files already written remain ordinary files.
*   Increment 0 is read-only and can be removed on its own. The `/3` reader stays.
*   Grammar `/4` is a contract change and is recorded in the manifest's change protocol. An older
    Horizon fails a `/4` panel whole, so an agent reads the schema name from the catalogue before
    it uses the new segment.
*   Each `.sea` rename is approved with this design and reverts as a text change.

**Auditability.**

*   Every granted write has a SEA-Forge decision and a settlement reference, and the decision names
    the agent, the grant, the enrollment and the operator.
*   Every refusal is typed and recorded with who was refused (`refusals.ts:1-26`).
*   A change made outside GodSpeed is reported with both digests and attributed to nobody.

--------------------------------------------------------------------------------

### Additional Resources

*   `concepts_brief.md`: the brainstorm output this design was drafted from.
*   `recon/identity-interop-and-ideolect.md`: identity across the three products, the owner's
    vocabulary, and the rename list.
*   `.agents/reports/2026-11-20-godspeed-domain-modeling/`: the owner's vocabulary package, with
    ADR 0001, the semantic convergence ledger and `rename-impact.md`.
*   Horizon's frozen identity contract: `contracts/identity/v1/issuer-profile.yaml`, `policy.yaml`,
    `operations.yaml`, `records.json`, and `src/contracts/identity/records.ts`.
*   SEA-Forge: `crates/sea-forge-server/src/identity.rs`, `delegation_audit.rs`, and
    `crates/sea-forge-authority/src/cep.rs`.
*   OKF specification v0.3 at revision `527e81a`, `SPEC.md`.
*   Horizon `docs/gateway-runbook.md`: the hardened profile's accounts.

### Future Improvements

Each waits for the trigger the brief names (C7).

*   **Document rendering at the desk** (D3): after increment 0, if people leave the desk to read a
    file.
*   **A save-to-file export of a panel**: when somebody needs to keep panel content as a file.
*   **The surface-vocabulary mapper, the review card and the OKF validator**: when a journey
    crosses Workbench and the desk, when a stale-decision incident is recorded, and when a second
    OKF consumer appears.
*   **Workbench's `AuthorityGrant` onto the delegation grant** (D17): its own change, after
    increments 0 to 2.
*   **Child grants**: when a journey must hand part of a grant to another agent.
*   **Semantic packs pinned by hash**: when a second consumer exists.
*   **Cells with long text**: format C holds one line per cell. A cell that needs more belongs in a
    file the row links to.
*   **The registration bridge** (increment 3): its own design document, once #136 and #142 settle.

--------------------------------------------------------------------------------

<!-- The Detailed Implementation Plan follows in a later section of the draft. -->

*Drafted with EGM*
