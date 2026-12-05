# Round 2 review — zoom-out (YAGNI and code minimisation)

Reviewer: egm-zoom-out, fresh context, 2026-12-03. Scope: second revision of
`concepts_brief.md`, against Horizon `1734c58`, SEA-Forge `9bce7acd`, Workbench `90658c9`.
Anchors marked [V] were read this session. The recon document was read; its "investigator"
anchors are not re-verified here.

## Findings

**1. Severity: Major — Dimension: contract fit of the P1 class (question a)**
Risk: D14 recommends the granted desk write as P1. The frozen contract's own text cuts the other
way: `records.ts:618-621` [V] states "An agent execution holds a delegation exactly when the
operation is governed: a local P0/P1 run has no delegation head to spend", enforced for
pending records; `records.ts:568-569` [V] enforces only the converse (governed needs
delegation), so a P1 descriptor carrying `delegation_ref` passes mechanically — the conflict is
with the contract's stated intent, not a validator. P1 also buys the 300-second offline window
(`policy.yaml:15,30` [V]): a delegation-backed file write proceeding while SEA-Forge is
unreachable. The brief cites neither fact at D14.
Mitigation: D14 must quote the contrary frozen text and the offline-window consequence, and the
owner decision must record which yields: the class, or the frozen coupling.

**2. Severity: Major — Dimension: YAGNI inside increment 1 (questions a, e)**
Risk: increment 1 ships child grants and epoch-advance machinery no named journey uses. No
journey requires a nested grant; `policy.yaml:24` [V] caps depth at 2 but nothing needs depth 2
on day one. `authority_epoch` has zero hits in SEA-Forge's server, core and authority crates
[grep, V]; "advance on revocation" is code with no trigger until revocation exists, and a
bounded expiry already caps a root grant (`policy.yaml:19`, p2p1_grant_max_ttl 28800 [V]). The
brief's own honesty note calls increment 1 "the largest addition in this brief" (line 547).
Mitigation: stage root grants with expiry first; move child grants and epoch advance to their own
increment, each behind a named journey trigger, as C7 already does elsewhere.

**3. Severity: Major — Dimension: a cheaper legitimate path dismissed too quickly (question b)**
Risk: while the facility is off, the brief says the first journey "stops here" (line 403) and
5.4 says an agent "cannot serve the first journey at the desk". It overlooks the channel that
exists today: the person amends the list as an answer (`human.answer`), the agent reads it via
`read_responses` (`app.ts:2434` [V]) and re-publishes the panel. The alternatives table rejects
answers as an edit substrate because "edits would pile up as unanswered" (line 479) — but
increment 0 itself admits `answer.route` at the door (line 546), which closes that pile-up. At
HEAD the door already lists both tools (`app.ts:2573` [V]) and refuses them only for want of a
catalog row and a grant (comment after `app.ts:2628` [V]). This does not replace the grant
(R2), but it changes the cost story of "default off" and weakens increment 1's urgency.
Mitigation: name the answer-and-republish loop as the documented default path for the off state;
re-state D13's cost table with it in place.

**4. Severity: Major — Dimension: the journal beside the file is not the smallest attribution
mechanism (question c)**
Risk: rule 11 and C10 put a new append-only journal in every granted directory: a new file
format, read path, and once-per-path-and-digest dedup, plus a foreign file that Git, native
tools and the digest comparison must all skip. Every piece of data it carries is already
captured elsewhere: the granted write's enrollment/grant/execution/epoch sits in the
authorising record; Horizon already has an append-only record pattern outside the answers store
(`refusals.ts:14` [V], `horizon-refusals`); Workbench holds the last-seen digests; Git carries
history at commit. The journal's unique value — attribution visible to tools outside GodSpeed on
uncommitted files — is a reader no journey names. Rule 12 already declares external changes
unattributed, and the overturn row (line 420) is the only justification given.
Mitigation: hold write records in the stores that exist (Horizon record kind, Workbench store);
defer the sidecar journal behind named evidence, exactly as C7 defers the export and validator.

**5. Severity: Major — Dimension: missing operation makes rule 7 undeliverable as staged
(question e)**
Risk: rule 7 requires the agent to "read the file, rebases on the person's revision" (line 218)
and the two-desk-paths table has the agent "read the file and compare its digest" (line 135),
but increment 1 stages "one operation, the desk artifact write" (line 547) and no file-read
tool exists at the door (`AGENT_TOOLS`, `app.ts:2573` [V]). A refusal returns the current
digest but not the content needed to rebase. Either the write operation silently carries read
semantics or a second catalog row exists that the staging does not count.
Mitigation: state in increment 1 or 2 how the agent obtains file content and the current digest
(read row, or read-carrying write), and count the real operation rows.

**6. Severity: Major — Dimension: 5.8 exceeds identity-first (questions d, e)**
Risk: the recommendation adds "one pack per repository pinned by hash, and the pack hash
recorded wherever an authority decision is recorded" (lines 395-397). No named journey consumes
a pack hash; the binding tools exist but are unused everywhere (recon section 5: no
`.sea-registry.toml`, no pack built in any justfile, CI or manifest — read this session). The
least this brief needs shared is definitions: the three grant names, actor kinds on records
(D16, rule 15). Pack pinning and hash-recording in SEA-Forge authority decisions are a second
programme riding in a definitions decision.
Mitigation: cut pack build/pin/hash-recording from this brief; keep the identity module and
D16 names; record pack machinery as the ideolect's own later decision.

**7. Severity: Nit — Dimension: verdict on question (a), recorded for the owner**
The grant is the smallest legitimate implementation of R2 in kind. The frozen contract requires,
before any agent-caused write: enrollment with an independent sponsor proof
(`issuer-profile.yaml:113-128` [V]), a custody-qualified issuer whose absence stops new attempts
(`issuer-profile.yaml:67-70, 233` [V]), holder-bound credentials of at most 900 seconds carrying
`execution_ref`, `holder_jwk`, `authority_epoch`, `issuer_generation`
(`issuer-profile.yaml:159-165` [V]), SEA-Forge-owned delegation with epoch maintenance
(`issuer-profile.yaml:35-45` [V]), and Horizon as consumer only
(`issuer-profile.yaml:51-53` [V]). The brief implements that chain and adds none of it on its
own; the Horizon-local flag alternative was correctly rejected. The brief adds on its own only
what findings 2, 4 and 6 identify as deferrable: child grants, epoch advance, the journal, pack
pinning. Mitigation: none beyond those findings.

**8. Severity: Nit — Dimension: increment 0 wording vs HEAD (question e)**
Risk: increment 0 says "admit `answer.route` and `ask.withdraw` at the door" (line 546) as if
new; at HEAD both are already in `AGENT_TOOLS` (`app.ts:2573` [V]) and refused only by the
frozen catalog. Minor, but it overstates increment 0's diff and hides that the frozen catalog
rows already anticipate a grant for `answer.route` (comment after `app.ts:2628` [V]).
Mitigation: reword to "unfreeze the catalog rows"; note the existing grant language on
`answer.route` when drafting D14.

**9. Severity: Nit — Dimension: OKF frontmatter precedes its own trigger (question e)**
Risk: increment 2 includes "OKF frontmatter on chosen directories" (line 548) while D6 (line
529) says the convention starts when the first cross-project bundle is declared. No journey in
section 6 needs frontmatter; Knowledge development needs only files.
Mitigation: move frontmatter out of increment 2 into D6's trigger.

D13 itself (dropping panel-record editing) is right: the store costs that motivated it are
verified (`panel-answers.ts:110-120` [V] whole-collection scan per command;
`panel-records.ts:216-229` [V] "Nothing is deleted"), and with a grant available, panel editing
would be a second edit substrate against rule 16. Finding 3 is the correction to pair with it.

## Strongest counter-argument

The grant chain is all-or-nothing under the frozen contract: there is no conforming subset that
lets a desk agent cause a file write — skip enrollment, custody, credentials or the SEA-Forge
grant and Horizon becomes "a competing identity or approval system" (`issuer-profile.yaml:51-53`
[V]). R2 fixes that a grant exists, so increment 1's apparent weight is the contract's weight,
not the brief's; splitting child grants and the epoch into later increments buys little because
the frozen records (`records.json:206-246` [V]) and policy already define them, and a
half-implemented grant may be worse than a complete one that ships off. The journal, likewise,
is the only proposed record that survives outside GodSpeed's own stores: Horizon's store covers
desk writes only, Workbench's covers its own, Git only at commit — and the brief's premise is
one file written by all four paths, where a record in one product's store is invisible to the
other three. And the answer channel of finding 3 serves agreement, not editing: prose has no
digest precondition, so nothing in it makes "the person's revision wins" (rule 6) hold; calling
it a path to the first journey may overstate what a pasted answer delivers.

## Evidence that would overturn it

- Finding 2: a written owner or convergence position that child grants and revocation must ship
  with the first grant to satisfy the frozen revocation guarantees (`issuer-profile.yaml:211-225`)
  as a unit, not incrementally.
- Finding 3: desk telemetry or a stated owner expectation that people amend agent lists more
  than once per case, making the answer-and-republish loop unusable in practice.
- Finding 4: the increment 2 interleaved-sessions test showing a lost or wrongly attributed
  change that a Horizon/Workbench store record would not have prevented but a directory-side
  journal would.
- Finding 5: text in the brief or `/egm-draft` inputs showing the desk artifact write is defined
  as compare-and-swap that returns current content on refusal, closing the gap.
- Finding 6: an owner decision that pack hashes must appear in authority decisions from the
  first identity module onward, making the pinning part of D16 rather than scope beyond it.
- Finding 1: a ruling that the `records.ts:618-621` coupling binds only pending records and
  carries no normative weight for operation rows, recorded in the manifest per R1.

## Counts

Blockers: 0. Majors: 6. Nits: 3.
