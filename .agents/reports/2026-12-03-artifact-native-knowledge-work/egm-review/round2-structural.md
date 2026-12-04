# Round 2 structural review — long-term debt and maintainability

Reviewer: structural lens, fresh context. Anchors marked [V] were read this session. Heads:
horizon-int 1734c58, sea-int 9bce7acd, cwb-int 90658c9. "Brief" = `concepts_brief.md` rev2.

## Findings

1. **Severity: Major — Dimension: grant-mechanism sprawl.**
   Risk: four grant-like mechanisms exist or are specified: SEA-Forge's `ActionGrant` (move-only,
   "intentionally not serializable" — sea-int `crates/sea-forge-authority/src/lib.rs:79-102` [V]);
   SEA-Forge's agent-task delegation episodes, bounded by turns/token budget and minting
   `ActionGrant`s from policy decisions (sea-int `crates/sea-forge-server/src/delegation.rs:1-6,
   38-60, 416` [V]); Workbench's durable `AuthorityGrant` with its own issue/revoke/list/expiry
   lifecycle (cwb-int `src/capabilities/authorityGrants.ts:1-9, 76-125, 157-176` [V]); and the
   frozen-contract `HorizonDelegationGrant` (horizon-int `contracts/identity/v1/records.json:206-285`
   [V], owned by SEA-Forge per `issuer-profile.yaml:35-39` [V]). D17 names a decision to pick a
   migration target, not the target; the mapping is deferred to `/egm-draft` (brief:540, 592).
   `ActionGrant` can never carry durable provenance by design, and nothing binds delegation.rs
   episodes or the desk grant to one record type. Rule 16's "No second grant mechanism"
   (brief:236) is satisfied while four coexist, because it forbids *adding*, not *having*.
   Mitigation: `/egm-draft` must state one durable delegation record and one revocation clock for
   both durable stores before increment 1; reword rule 16 to "no mechanism beyond the named set,
   and D17 reduces the set".

2. **Severity: Major — Dimension: divergent revocation regimes.**
   Risk: Workbench revocation is a CAS batch suspending every clamped activation
   (`authorityGrants.ts:103-112, 161-176` [V]); delegation-grant revocation advances
   `authority_epoch` (`records.json:278-280` [V]; brief:160). Enforcement points differ (Horizon
   door vs Workbench runtime clamp), so after a revoke one side can still act until its own
   sweep or epoch check runs. Two lifecycles, two failure modes, one operator mental model.
   Mitigation: name `authority_epoch` the single revocation authority in `/egm-draft`; D17's
   migration must map suspension batches onto epoch checks rather than keep both alive.

3. **Severity: Major — Dimension: the two desk paths harden.**
   Risk: the duality is owner-gated (D13, brief:536) but not evidence-gated. With the facility
   off by default and issuer custody (D15) unresolved, the panel path stays the only path and the
   first journey explicitly stops (brief:403, 303-305). The only guards on the panel path are
   rule 16 and a non-goal (brief:236-238, 455) — review rules, not mechanisms. Rev1 shows the
   pressure to edit panels recurs whenever the file path is unavailable; if the grant facility
   proves too heavy to enable, that pressure returns with D13 as the only dam.
   Mitigation: give the duality a named trigger, as C7 does elsewhere (brief:513): if the
   facility has not shipped, or has no enabled operators, by a set point, the owner must
   re-decide panel editing explicitly instead of both paths living on silently.

4. **Severity: Major — Dimension: journal beside the file accrues unscheduled costs.**
   Risk: (i) Git — tracked, the journal is runtime output committed inside a source tree;
   untracked, rule 11's durability is clone-scoped and the "once per path and digest pair"
   dedupe (brief:224-225) diverges between checkouts; the brief settles only "format, name,
   contents, reading" in `/egm-draft` (brief:593), not Git treatment. (ii) Moves and deletes —
   entries are path-keyed in a directory-scoped journal; a rename strands or splits history, and
   a file deleted cheaply under rule 3 (brief:205) leaves an orphan journal of undecidable
   retention. (iii) Two writers — Horizon and Workbench appending to one directory journal has
   no specified interlock; rule 16 forbids simultaneous file editing (brief:457) but the journal
   itself is a second writer to the directory. (iv) sea-rs AGENTS.md §4 bars treating
   `.sea-forge/` runtime output as source [V, read this session]; the journal does not violate
   it literally, but it places runtime evidence where source lives, so any Project root at a
   repository checkout re-creates the hazard the rule exists to prevent.
   Mitigation: `/egm-draft` must settle Git tracking, a fixed journal name (so ignore patterns
   precede the first journal), rename/delete semantics, and single-writer ownership.

5. **Severity: Major — Dimension: file-backed panel is two ownership regimes under one name.**
   Risk: panels are owned by the first publishing agent key; other keys are refused
   `PANEL_OWNED_ELSEWHERE` (horizon-int `src/ui/desk/panels-model.ts:210, 248, 261` [V]) and
   panel records persist forever ("Nothing is deleted", `src/capabilities/panel-records.ts:216-219`
   [V]). C11 makes the file the artifact and the panel a view (brief:517), but the file's later
   writers — the person via any tool, a Workbench write, a second agent (refused, brief:576) —
   hold no panel ownership. Refresh rights, digest re-binding after an external change, and the
   lifetime mismatch (file deleted under rule 3, panel record immortal) are unresolved;
   `/egm-draft` lists only "block shape and grammar /4" (brief:594).
   Mitigation: `/egm-draft` must define the file-backed panel's ownership (likely person-owned
   or owner-less) and give its record a lifetime that follows the file's, or state and signal
   the asymmetry.

6. **Severity: Major — Dimension: `.sea` ideolect couples three release cadences with no owner.**
   Risk: three validation harnesses exist (`.sea/interaction/validation` in horizon-int, sea-int,
   cwb-int [V, listed this session]); no `.sea-registry.toml` in any repository [V]; no pack
   pipeline (recon §5:142-143; CI absence not verified). SEA-Forge refuses a `compiler_upgrade`
   when `semantic_pack_set_hash` differs (sea-int `crates/sea-forge-authority/src/cep.rs:450-451`
   [V]), and the brief requires "the pack hash recorded wherever an authority decision is
   recorded" (brief:396) — so a one-line edit to Horizon's or Workbench's model text ages the
   pins in SEA-Forge's decision records. ADR 0001 federates definitions by semantic owner
   (`docs/adr/0001:7` [V]) but names no owning repository for the shared identity module and no
   rule for how recorded pins behave when a model changes.
   Mitigation: before D16, name the identity module's owning repository, its versioning rule,
   and whether foreign pack-hash changes are advisory pins or refusal triggers; scope the pin to
   new decisions, not retroactive re-validation.

7. **Severity: Major — Dimension: rule 14 cannot live in `delegation_audit.rs` as it stands.**
   Risk: the audit record is written only for delegated actors — `DelegatedRequestRecord::of`
   returns `None` without delegation provenance (sea-int
   `crates/sea-forge-server/src/delegation_audit.rs:96-112` [V]) and the module doc commits the
   kernel to recording the end user as effective actor (`delegation_audit.rs:1-21` [V]). Horizon
   passes agent callers through "unchanged" (horizon-int
   `src/adapters/delegating-authority.ts:7-9` [V]), so an agent-caused request arrives as a
   non-delegated gateway call: no record at all, and extra fields on the existing record would
   never fire. `delegating-authority.ts` also wraps only `decide` (lines 33, 41-47 [V]) and
   names no agent principal, execution_ref or grant ref.
   Mitigation: `/egm-draft` must choose between (a) Horizon attaching delegation provenance
   naming the agent execution — which requires increment 1's enrollment and grant first — or
   (b) a second record kind for gateway-mediated executions, and record the choice beside the
   grant's records (brief:589 names the grant's records only).

8. **Severity: Nit — Dimension: naming collision inside Horizon itself.**
   Risk: the glossary says enrollment (agent instances) is "Not built" (brief:72), but Horizon
   already ships an enrollment flow — phone/controller enrollment with pending confirmations
   (horizon-int `src/remote/enrollment.ts:1-12` [V]). A second, unrelated "enrollment" re-creates
   the one-name-two-meanings problem the ideolect exists to remove. (Verified: no `src` file
   imports the agent issuer contract by its path; brief:174-175 stands, "reached another way"
   remains not verified.)
   Mitigation: D16's rename list should disambiguate agent-instance enrollment from device
   enrollment.

## Strongest counter-argument

The debt named above is already priced, staged, and routed by the brief itself. 5.6 gives an
honest add/remove count and states "The grant is new code that exists to be off" (brief:332-338).
Increment 1 is gated on D14, D15 and D17 (brief:547), so the grant cannot ship before the
migration target is named — the sprawl finding's mitigation is already on the critical path,
just one phase later than a structural reviewer would like. The ideolect is scoped to identity
only (brief:464), which bounds the cadence coupling to one module and a handful of names. The
journal, the file-backed panel's block shape, and the grant records are all explicitly on
`/egm-draft`'s agenda (brief:585-603). The four mechanisms are not four systems being built:
`ActionGrant` is a move-only kernel proof that cannot become a store (lib.rs:80 [V]),
delegation.rs episodes are ordinary governed runs over it (delegation.rs:1-6 [V]), and only two
durable stores exist — exactly the pair D17 exists to converge. The panel path is guarded by an
owner decision with the alternative and its cost recorded (brief:474, 536). On this reading the
brief manages its debt rather than accruing it, and the findings above are scheduling
requirements for the design phase, not defects in the concept.

## Evidence that would overturn it

- A fourth grant store appears outside D17's scope: Horizon persisting grant state despite rule
  13 (brief:229-231), or delegation.rs gaining a durable delegation record distinct from
  `HorizonDelegationGrant` — four systems with four lifecycles would be realized, not feared.
- The facility ships but stays off in practice while desk agents need person edits daily — the
  brief's own overturn row (brief:418) — which would harden the two desk paths past D13's guard.
- The journal's once-per-path-and-digest dedupe is found to need cross-process state that cannot
  live beside the file without a lock, merge protocol, or watcher daemon — mechanisms rule 16 and
  the alternatives table forbid (brief:457, 496) — forcing either lost attribution or a forbidden
  subsystem.
- A `.sea` model edit in Horizon or Workbench is shown to break or stale SEA-Forge authority
  records through the pack-hash pin (cep.rs:450-451 [V]) without any named owner able to repair
  it, demonstrating the cadence coupling is real rather than prospective.

## Counts

Blockers: 0. Majors: 7. Nits: 1.
