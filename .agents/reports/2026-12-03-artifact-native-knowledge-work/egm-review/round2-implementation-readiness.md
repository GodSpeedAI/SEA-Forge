# Round 2 review — implementation readiness (migration and backward compatibility)

Fresh-context reviewer, EGM Implementation-Readiness persona, BRAINSTORM mode. Read-only. Heads read this
session: Horizon `1734c58`, SEA-Forge `9bce7acd`, Cognate Workbench `90658c9`. `[V]` = anchor read this
session. "Brief" = `concepts_brief.md` (rev2); "rev1" = `egm-review/concepts_brief.rev1.md`.

## Findings

**1. Severity: Major — Dimension: migration/compat — the brief says "None of it is built" (brief:139), but
the grant rows and the granted-caller authority path are already frozen into the catalog.**
Hazard: `grant.create` and `grant.revoke` exist as P3 rows, `binding: reserved`, `authority_writer: sea_forge`,
with separation of duty (`contracts/identity/v1/operations.yaml:678-679` [V]); `grant.redelegate` too
(`operations.yaml:739-750` [V]); the frozen live_enforcement table already defines the registered_agent
authority path as "a live bounded delegation grant from SEA-Forge" with evidence NONE
(`operations.yaml:1056-1066` [V]). The brief's Analysis 3 table and D14 present "which class the act of
granting carries" as open (brief:537); the frozen catalog answers it: P3, `executor: human_session`, derived
`caller_authentication: human_session`, independent-human approver (`operations.yaml:678` [V];
`src/contracts/identity/manifest.ts:92-101` [V]). An implementer taking D14 from this brief alone would
re-decide a frozen fact.
Migration requirement: state in Analysis 3 and D14 that increment 1 binds routes onto the existing reserved
rows; that flipping `binding: reserved` to a bound state is itself a catalog change requiring the manifest
bump and a fresh owner decision; and that D14's open part is only the granted write's class.

**2. Severity: Major — Dimension: migration/compat — the granted write needs a new frozen-catalog row and
enrollment has no row at all; increment 1's gate does not name the manifest bump.**
Hazard: no catalog row exists for a desk artifact write, so one must be added to the frozen
`operations.yaml` (header: `manifest_version`, `contract_version: 2.0.0`, `frozen_at: 2026-11-09`,
`owner_decision`, pinned spec sha256 — `operations.yaml:1-9` [V]). Under `manifest.ts` the row's shape is
forced: `executor: registered_agent` (the closed executor list has no `agent_execution` — it is a record
caller kind only, `manifest.ts:65-77, 135-144` [V]); `caller_authentication` is derived, never stated
(`registered_agent` → `registered_agent_key`, `manifest.ts:92-101`, refused on mismatch at
`manifest.ts:508-514` [V]); ownership from the closed list (`manifest.ts:48-55` [V]). For enrollment the
catalog has only device rows (`device.pair.authorize`, `device.pair`, `executor: credential_issuer`,
`operations.yaml:706-737` [V]); no agent-enrollment row exists. The frozen profile puts enrollment in the
issuer's scope (`issuer-profile.yaml:105-128` [V]); if D15 lands the issuer in a Horizon-hosted service,
enrollment becomes a Horizon operation needing its own P3 row. Increment 0's gate names the manifest bump
(brief:546); increment 1's gate (brief:547) names only the proposal to #138/#141/#142 — the catalog edit is
unnamed there.
Migration requirement: increment 1's gate must add "manifest version bump and owner decision for each new or
rebound row", and `/egm-draft` must decide the enrollment row's executor (`credential_issuer`, derived
`authorized_pending_record`, `manifest.ts:107` [V]) if the issuer is Horizon-hosted.

**3. Severity: Major — Dimension: rollout ordering — the brief contradicts itself on the #137 gate, and the
gate's substance has already landed on the integration head.**
Hazard: 5.5 still says "Increment 2 waits for the SDK version gate (#137)" (brief:316), but rev2's staging
table lists increment 2's dependencies as "increment 1 ...; D8; D11; D13; D9" with no #137 (brief:548) —
rev1 had it (rev1:368). Meanwhile Horizon `verify` now runs `scripts/check-single-cognate.ts`
(`package.json:16` [V]; the script enforces exact version equality and no duplicates, `check-single-cognate.ts:1-4`
[V]), and both consumers declare aligned 0.11.0 (`horizon-int/package.json:19-26` [V];
`cwb-int/package.json:19-23` [V]; CWB head commit "vendor 0.11.0" [V]). Issue #137 is still OPEN with every
acceptance box unchecked (`/tmp/egm-artifact-research/issues/137.md:12-17`), and Workbench has no
equivalent gate — its `verify` is typecheck+test only (`cwb-int/package.json:11` [V]).
Migration requirement: fix 5.5 or the staging table; at implementation time pin #137's ticket state
(open/closed), which criteria are verified on which head, and whether Workbench gains its own gate.

**4. Severity: Major — Dimension: migration/compat — the record-contract checks the brief leans on are
test-time, not runtime, today.**
Hazard: the brief says "Horizon verifies both [execution_ref and delegation_ref] and records enrollment,
grant, execution and epoch on every write" (brief:163-165), citing `records.ts:534, 569`. Those rules exist
(`src/contracts/identity/records.ts:534`, `:549-556`, `:569` [V]) but `validateRecord`/`checkConstraints`
have no callers in `src/` outside the contract module — only tests import them (grep this session [V];
`test/identity-records.test.ts` et al. [V]). The agent door writes records without passing them through the
record validator. "The manifest already has these caller kinds" is true of the contract, not of the door.
Migration requirement: the brief's "what exists already" list should say the record rules are enforced at
contract load/test only, and the runtime verifier is new code in increment 1 (its consequence 1, brief:181,
already admits "a verified door path ... new code" — make the validator wiring explicit).

**5. Severity: Major — Dimension: contract correctness of the acceptance test — "refused as PX" is the
wrong refusal model once the row exists.**
Hazard: the brief twice specifies the off-state refusal as PX (brief:154-156 and increment 1 acceptance,
brief:560-561). In this catalog PX means the operation is unlisted (note at `operations.yaml:15-18` [V];
`unlisted_operation` refusal, `operations.yaml:1914-1915` [V]). Increment 1 ships the row and the door path
with the facility off, so the call is listed and must be refused by the gate as
`grant_required` or `authority_unavailable` (`operations.yaml:1919, 1922` [V]), recorded like any frozen
refusal (`src/app.ts:432-457` [V]). Encoding "PX" in the acceptance test would force either a row that is
added/removed with the toggle (a frozen-catalog edit per toggle) or a false contract claim.
Migration requirement: reword both places to "refused and recorded under the catalog's grant/authority
refusal codes; nothing written"; keep PX only for the rollback state where rows are removed (brief:547).

**6. Severity: Nit — Dimension: design gap deferred — the credential channel at the door is undecided, and
the door's strict body rules sit beside it.**
Hazard: the door refuses any body naming an actor field (`src/app.ts:2608-2613` [V];
`RESERVED_ACTOR_FIELDS`, `src/contracts/identity/reserved-fields.ts:23-56` [V]). That list does not contain
`execution_ref`/`delegation_ref`, so a granted call naming them in the body passes the check today — but the
signed credential itself (holder-bound, ≤900 s, `issuer-profile.yaml:157-165` [V]) must travel somewhere and
be verified (`agent_identity_never_derived_from_request`, `policy.yaml:33-39` [V]). The brief defers the
door path to `/egm-draft` (brief:589-591) but does not name this conflict.
Migration requirement: `/egm-draft` must state the transport (header vs body refs backed by a verified
credential), and record that `execution_ref`/`delegation_ref` are deliberately absent from the reserved list.

**7. Severity: Nit — Dimension: one-way decision — D14's write class can only move one direction.**
Hazard: the catalog header forbids moving an operation to a weaker class (`operations.yaml:16-17` [V]).
Recommending P1 (brief:537) is the weakest writable class, so later strengthening is legal but strands live
grants: a grant naming `operations` must be revoked and reissued on any change (brief:159-161), and a child
grant missing a field grants nothing (`policy.yaml:41-45` [V]).
Migration requirement: D14's text should record the direction of travel and that strengthening after grants
are issued is a migration for issued grants, not just a catalog edit.

**8. Severity: Nit — Dimension: migration/compat — FILE_ROOTS is a hard-coded closed const; turning it into
a configuration list is a grammar change, not just a new panel root.**
Hazard: `FILE_ROOTS = ["evidence","specs","plans","ui-model","sea","prereg"]` is a frozen const with its
list baked into the refusal reason (`src/ui/surface2/grammar.ts:180, 213-214` [V]); increment 0's
"configuration list keyed by the registry's future identity" (brief:546) moves a closed vocabulary into
configuration — a `/4` change to the source namespace as well as the panel schema. The `/2`-reader
precedent exists and is reusable (`SURFACE_SCHEMA`/`SURFACE_SCHEMA_PREVIOUS`, union at
`grammar.ts:27-29, 713, 782-783` [V]), and the brief's acceptance test already requires unknown roots to
refuse by type (brief:558-559).
Migration requirement: `/egm-draft` should say FILE_ROOTS becomes the default seed of the configuration
list (no parallel list), and older panels citing the six roots stay valid under `/4`.

**9. Severity: Nit — Dimension: accuracy — "no operation row uses them yet" (brief:165) is imprecise.**
Hazard: every `executor: registered_agent` row already permits `agent_execution` as a record caller kind
(`EXECUTOR_CALLER_KINDS.registered_agent = ["registered_agent","agent_execution"]`,
`manifest.ts:156-166` [V]); what no row has is a route whose authority depends on the grant. The catalog
itself says `agent_execution` is "the caller kind of an issuer-issued execution, not this row's executor"
(`operations.yaml:1867-1868` [V]).
Migration requirement: reword to "no row is reachable only through a granted execution; no door path can
produce an `agent_execution` record today".

**10. Severity: Nit — Dimension: convergence architecture — SEA-Forge additions are correctly gated, but
one persisted-record change is unnamed.**
Hazard: verified absent today: no `authority_epoch` anywhere under `crates/` (grep empty this session [V]);
the server's delegation machinery is agent-task episodes (`crates/sea-forge-server/src/delegation.rs:1-10`
[V]) and gateway `on_behalf_of` with an empty-by-default allowlist
(`crates/sea-forge-server/src/identity.rs:391-393` [V]); the audit record names exactly two principals,
gateway and end user, fail-closed (`crates/sea-forge-server/src/delegation_audit.rs:1-21` [V]). Buildable
on: the authority engine already has `AuthorityAction::WriteFile` with `path_prefix` rules and the sponsor
requirement (`crates/sea-forge-authority/src/lib.rs:4450-4470` [V]); E5A/E5B invocation binding
(`governed_execution_boundary.rs:1-33` [V]); world-identity hashes for pack pinning
(`crates/sea-forge-authority/src/cep.rs:437-475` [V]). Recording the agent execution beside operator and
gateway extends the delegation_audit record — a persisted schema change under #142 that the brief's
proposal-to-owners gate (brief:547) covers only via "a grant id and an execution reference belong in the
trace tuple" (brief:196-197).
Migration requirement: name the delegation_audit triple (gateway, end user, agent execution) in the
increment 1 proposal text so #142's owner sees the record change, not just the tuple.

Verified consistent with the questions, no finding needed: (a) no edit is required to `issuer-profile.yaml`
(it is implemented, not amended; profile selection is recorded per `issuer-profile.yaml:105-108` [V]),
`policy.yaml`, `a3-mechanism.yaml`, or `records.json` — `HorizonDelegationGrant` and authority records
carrying `grant_ref`/`execution_ref` already exist (`records.json:206-240`, `:415-416` [V]).
(b) "default off" is expressible with existing fail-closed patterns: unlisted = PX refused before any effect
(`operations.yaml:15-18` [V]); refusal recorded even if the audit write fails (`app.ts:445-452` [V]);
"no qualified issuer is a legitimate state ... runs without agent authority" (`issuer.ts:10-12` [V]);
issuer-unavailable admits no new attempt (`issuer-profile.yaml:233` [V]); the unconfigured-gateway refusal
precedent (`delegating-authority.ts:37-39` [V]). Rollback: rows removed → PX, "Nothing was written"
(`operations.yaml:1914-1915` [V]); mixed versions fail closed server-side; an older client sees the same
recorded refusal as an ungranted new client, panel tools unchanged (`app.ts:2573, 2629, 2641-2645` [V]).
(d) what changes at the door: extend `AGENT_TOOLS` (`app.ts:2573` [V]), add dispatch entries
(`operations.yaml:921-924` [V]), a new row, credential verification, and record writing (findings 4 and 6);
(f) adding grant records and verbs is a change to the active convergence architecture, as the brief itself
rules (brief:193-197, non-goal at brief:465, gate at brief:547).

## Strongest counter-argument

This is a brainstorm brief feeding `/egm-draft`, and it explicitly defers the door path, the manifest rows'
owner-decision text, the grant fields and the epoch to `/egm-draft` (brief:585-603). Findings 2, 4 and 6
demand precisely the detail a brainstorm intentionally withholds, so they read as scope complaints, not
defects. Findings 1, 3 and 5 survive even the brainstorm standard, because they are places where the brief's
own text would cause a wrong owner decision (D14 against a frozen answer), a wrong ordering dependency
(#137), or an acceptance test encoding a false refusal contract (PX).

## Evidence that would overturn it

- Finding 1: a reading of the design draft or spec HORIZON-001 showing the reserved grant rows were meant
  to be superseded rather than bound (then D14 is genuinely open for the issuing path). Not sought this
  session; the catalog note "Specification only" at `operations.yaml:679` [V] is consistent with binding.
- Finding 3: an equivalent exact-version gate in Workbench under a name other than `check-single-cognate`
  (the `scripts/` listing showed only install/smoke scripts [V]); or #137 closed by the time of handoff.
- Finding 4: a runtime call path into `validateRecord` outside tests (grep found none in `src/` [V]).
- Finding 5: catalog text making PX a state a listed row can enter (none found; PX is defined only for
  unlisted/unmapped operations, `operations.yaml:15-18, 1914-1915` [V]).

## Counts

Blockers: 0. Majors: 5 (findings 1-5). Nits: 5 (findings 6-10).
