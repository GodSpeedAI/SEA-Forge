# Identity, interoperability and the `.sea` ideolect

Date: 2026-12-03. Cause: the owner asked "isn't the agent acting as me a security risk? Did you look
at the identity mechanism as it is relevant to SEA Forge and Horizon, interoperability", then gave
three directions: shared identities belong in the `.sea` interaction domain models; the `.sea`
files could form a unified ideolect bound by semantic packs, hashing and ledgers, with renames where
one name carries two meanings; see GLOSSARY-MAP for the current terms.

Status: evidence. The second revision of `concepts_brief.md` is written on this note, and the
owner's ruling R2 of 2026-12-03 ("add a grant for the desk door, default off") is recorded in
section 7. The focused second review of the changed part is reconciled in section 7 of
`egm-review/review-record.md`. Two investigator reports sit beside this note:
`horizon-identity-and-delegation.md` (118 lines) and
`seaforge-identity-delegation-and-interop.md` (422 lines). The lead re-read every anchor marked
"first-hand" below. Anchors marked "investigator" were read by an investigator and not re-read.

Paths: `hz-int` = `/home/sprime01/projects/_wt/cog-os/horizon-int` (`14be523` when the session
began, `1734c58` from 13:57 on 2026-12-03); `sea-int` = `/home/sprime01/projects/_wt/cog-os/sea-int`
(`9bce7acd`); `cwb-int` = `/home/sprime01/projects/_wt/cog-os/cwb-int` (`0b9c572` at the start of
the session, `90658c9` from 13:28 on 2026-12-03). The two moves are one commit each, both Cognate
0.11.0 alignment commits. No file cited below changed, apart from Horizon's `package.json` (H13).

## 1. What had been examined before the question

Examined: operation classes P0 to PX, the `agent.surface.publish` row, the `human.answer`
enforcement gap (`hz-int/contracts/identity/v1/operations.yaml:401-414, 534-541, 1378-1392`); the
agent door's bearer key (`hz-int/src/app.ts:2567-2590`); `owner_key` on panels.

Not examined: how Horizon's principals map onto SEA-Forge's actors; what a delegation from the
operator to a desk agent is; the Workbench side; the three `.sea` interaction models; the
2026-11-20 vocabulary package.

## 2. Verified facts

### Horizon

| Id | Fact | Anchor | Checked |
|---|---|---|---|
| H1 | A desk agent is a bearer key. The registry holds each key's SHA-256, never the key. `ownerOfKey` returns the key id or nobody. | `src/desk/agent-keys.ts:2-7, 59-73` | first-hand |
| H2 | The agent door accepts seven tools only (`show_surface`, `ask_human`, `arrange`, `annotate`, `read_responses`, `ask.withdraw`, `answer.route`): "Only agent tools pass; the person's operations never do." It takes no identity from the body: "The agent key in the Authorization header is who you are." "Only the person can do that. An agent cannot answer, pin, close or open a panel for them." | `src/app.ts:2567-2573, 2608-2612, 2628` | first-hand |
| H3 | "The registered key proves the agent principal and not a logical execution, so the record names no session and no execution. It holds no delegation head of its own either: the agent door has no grant to spend until the issuer exists." | `src/contracts/identity/records.ts:549-560` | first-hand |
| H4 | Required invariants: `humans_have_no_credential`, `humans_have_no_grant`, `delegation_never_expands_authority`, `child_grant_is_subset_of_parent`, `agent_identity_never_derived_from_request`; `p2_p3_offline_allowed: false`. | `contracts/identity/v1/policy.yaml:33-39` | first-hand |
| H5 | Local desk: one pairing code is shown on the terminal at start and buys a session cookie. "Anyone who can read that terminal can pair." | `src/desk/pairing.ts:2-5` | first-hand |
| H6 | Phone: the caller is `device:<id>` with kind `service`; the operator is recorded beside it as attribution. "A device credential may not reach a governed row ... the phone's credential proves which enrolled device is at the route, never which person is holding it." | `src/remote/server.ts:356-367, 812-816` | first-hand |
| H7 | Governed commits for a human go to SEA-Forge as the gateway service `on_behalf_of` the operator's mapped actor; no mapping means refusal and "the gateway identity is never sent as the human". "Callers that are not session operators (agents, the runtime's own system principal, the cockpit's launch-secret operator) are left to the wrapped authority unchanged." | `src/adapters/delegating-authority.ts:1-9, 26-39` | first-hand |
| H8 | "On the local_operator profile one OS uid speaks for both the Cognate service and the operator, so requests go as the service *on behalf of* the operator, which SEA-Forge accepts only for an actor its gateway configuration lists as delegable." | `src/adapters/sea-forge-config.ts:4-7` | first-hand |
| H9 | Principal kinds in code: operator `kind: "user"`, agent `kind: "agent"`, device `kind: "service"`. | `src/config/load.ts:348-359`; `src/remote/server.ts:362` | first-hand |
| H10 | Filesystem writes under `src`: `desktop.ts:62`; `exports/export.ts:51-53`; `settlement/snapshot.ts:36`; `config/load.ts:322-323, 443-444`; `runtime/create.ts:333`; `desk/agent-keys.ts:87-91`; `app.ts:1646`; `adapters/realitytrace-obligation.ts:134, 198`; `adapters/ledger-day.ts:108-110`. Every path is built by the server. None of these sites is on the agent door's tool list. Which caller kind can trigger each site was not traced here; the Horizon investigator's report catalogues them. | `rg "writeFile\|rename\(\|mkdir\|appendFile\|Bun\.write" src` | first-hand |
| H11 | A separated-account install ships in the repository: `godspeed-sea-forge` runs `sea-forge-server`, `godspeed-horizon` runs the Horizon runtime, socket group `godspeed-sock`. "Your login is in neither service account nor the socket group, and the installer refuses to run if it is." | `docs/gateway-runbook.md:13-21` | first-hand |
| H12 | "Hardened Gateway Cell" as a phrase has zero hits in the tree. The launch secret is written at start; no check of it was found in `src/app.ts`. The vendored `@godspeed/identity` package (0.1.0 at `14be523`, 0.11.0 at `1734c58`) ships TypeScript sources with verification logic. | investigator's report, sections 3, 5, 7 | investigator |
| H13 | At `1734c58`: `@godspeed/identity` is `file:./.cognate/vendor/godspeed-identity-0.11.0.tgz` (`package.json:19`); `@godspeedai/cognate-store-sqlite` is `0.11.0` (`:34`); the `verify` script runs `scripts/check-single-cognate.ts` first (`:16`), which asserts one installed copy of each package and exact version equality. The 0.11.0 identity package has nine files: `cbor`, `challenges`, `index`, `pairing`, `posture`, `service`, `webauthn`, `README.md`, `package.json`. Its README opens: "One definition of the operator for Horizon and Workbench." By file name and by a term search of the extracted text it has no issuer, delegation, `authority_epoch`, sponsor or `execution_ref`; its "credential" is a passkey and its "enrol" is passkey enrolment. | `hz-int/package.json:16, 19, 34`; `tar -tzf` and `rg` over the tarball extracted under `/tmp`, since removed | first-hand |

### SEA-Forge

| Id | Fact | Anchor | Checked |
|---|---|---|---|
| S1 | The kernel-verified identity is the socket peer's uid. "Trusting the client's assertion because the socket is `0600` was rejected deliberately: every process running as the owner can open that socket." | `crates/sea-forge-server/src/identity.rs:9-28, 50-73` | first-hand |
| S2 | `ActorClaim { actor_id, role }` travels on the request. Refusals: `identity_not_bound` ("actor ... is not bound to ... in this cell"), `identity_role_not_held`. | `identity.rs:152-156, 330-360` | first-hand |
| S3 | "Send on_behalf_of only from the gateway uid for an allowlisted actor and a held role". `GatewayConfig { uid, actor (default "gateway"), delegable_actors }`: "Empty by default — a gateway with no allowlist delegates nothing." | `identity.rs:391-393`; `crates/sea-forge-server/src/config.rs:48-63` | first-hand |
| S4 | The kernel records the end user as effective actor. "What the kernel cannot know is *which gateway* spoke for that end user." The server records both principals for each admitted delegated request and refuses the request if that record cannot be written. | `crates/sea-forge-server/src/delegation_audit.rs:1-21, 39-59` | first-hand |
| S5 | `ActorRole { Operator, Agent, Service, System, R-DS, R-AG, R-LC, R-SO, R-RM, R-DEV, R-AA }`. | `crates/sea-forge-core/src/types.rs:381-400` | first-hand |
| S6 | CLI flags with defaults: `--requester-role operator`, `--approver-role R-SO`. The case runner hardcodes `ActorRole::Operator`. | `crates/sea-forge-cli/src/main.rs:384-387`; `crates/sea-forge-case-runner/src/case_ops/mediation.rs:214, 224-225` | first-hand |
| S7 | World identity carries `semantic_closure_hash`, `source_set_hash`, `semantic_pack_set_hash` and `registry_content_hash`. A `compiler_upgrade` transition is refused if any of them differs; "the first differing field is named". | `crates/sea-forge-authority/src/cep.rs:437-475` | first-hand |
| S8 | `requester_role` is checked against the acting role (always Operator); `approver_role` is allowlist-matched; approver and requester must differ, enforced on the record. Three delegation mechanisms exist: gateway `on_behalf_of`; agent-task episodes bounded by turns, token budget, timeout and retention; case run links (actor = agent, on behalf of a human). | investigator's report, sections 1 to 3 | investigator |
| S9 | An agent binding needs a sponsor before it may be allowed. The test `automated_agent_requires_sponsor` gives `Verdict::Escalate` without a sponsor and `Verdict::Allow` with `sponsor: human_owner`. `ConfiguredIdentity { principal, actor_type, role, sponsor: Option<String> }`. | `crates/sea-forge-authority/src/lib.rs:514-521, 4450-4470` | first-hand |
| S10 | `ActionGrant` is a "Move-only proof that one exact action may execute in one exact context. It is intentionally not serializable or cloneable." It is minted from one committed decision and carries the action, run, plan item, workspace root, sandbox class, boundaries, expiry and the action hash. | `crates/sea-forge-authority/src/lib.rs:79-101` | first-hand |

### Workbench

| Id | Fact | Anchor | Checked |
|---|---|---|---|
| W1 | "Workbench's process is the SEA-Forge gateway and speaks as the service actor; the operator's approve/reject goes out `on_behalf_of` the operator actor, so requester and approver stay distinct". | `src/capabilities/governance.ts:5-7, 51, 100` | first-hand |
| W2 | Operator browser sessions use `wbs1.` tokens with a 24-hour TTL. | `src/auth/identity.ts:19-22` | first-hand |
| W3 | Grant administration: "Grants are issued to responsible agent principals, are immutable once issued (adjustment is revoke + reissue)". Contracts: `authority.grant.issue`, `authority.grant.revoke`, `authority.grant.list`, `capability.runtime.enable`. Permission family: `capability.invoke`, `skill.load`, `harness.modify`, `bundle.create`, `bundle.activate`, `bundle.deactivate`, `mcp.server`, `*`. | `src/capabilities/authorityGrants.ts:1-9, 26, 52` | first-hand |

### The three `.sea` interaction models

| Id | Fact | Anchor | Checked |
|---|---|---|---|
| M1 | Three separate files. Horizon: 896 lines, `@namespace "horizon.interaction"`, version 1.0.0, last changed 2026-11-02. SEA-Forge: 1,960 lines, `sea_forge.interaction`, 0.2.0, last changed 2026-10-11, identical to `main`. Workbench: 2,104 lines, `@namespace "deepseek-harness.interaction"`, `@owner "cognate-reconstruction"`, last changed 2026-11-27. Horizon and SEA-Forge differ on 2,824 lines; Horizon and Workbench on 2,992. | `.sea/interaction/interaction-model.sea` in each worktree | first-hand |
| M2 | Declared names: Horizon 135, SEA-Forge 250, Workbench 256. Shared by two or more models: 4. | script over the three files | first-hand |
| M3 | Horizon roles: `NavigatingObserver`, `ProposingBuilder`, `NavigationHost`, `SemanticAuthority`, `ExecutionAuthority`, `ExecutionEngine`, `EvidenceAuthority`, `ReferenceSource`, `SourceSystem`, `ResearchAuthority`. Entities include `ObserverActor`, `BuilderActor`, `HorizonHost`, `CognateHost`, `SEAForgeService`. The actor on a record is `actor_ref: string`. "Horizon does not own authorization; SEA-Forge does." No agent principal, operator principal, sponsor or grant is declared. | `hz-int/.sea/interaction/interaction-model.sea:125-152, 310, 479-480, 538` | first-hand |
| M4 | SEA-Forge roles: `Operator`, `CaseOwner`, `Approver`, `DomainAuthor`, `AgentSponsor`, `Auditor`, `CellAdministrator`, `ExternalActor`, `AutomatedActor`. Relation `Sponsorship`: `AgentSponsor` "is accountable sponsor for" `AutomatedActor`. `Artifact`, `Evidence` and `Decision` are schemaless endpoints. Maturity note: "Sponsorship remains specified" (journey evidence; the engine requirement is S9). | `sea-int/.sea/interaction/interaction-model.sea:78-114, 314` | first-hand |
| M5 | Workbench: `Entity "OperatorAgent"`, `Entity "User"`, `Entity "ApprovalAuthority"`. `AuthorityGrant` is "the operator's durable grant of specified powers to a responsible agent principal". `ChildRun`: "Its principal and grant derive from the parent". Roles: `Approver`, `Operator`, `HostAuthority`, `Reviewer`, `Orchestrator`, `Specialist`, `MemoryContributor`, `HumanSettlementAuthority`. "Distinct from the Operator (agent)". "The requester holds a covering grant". "Authority cannot be self-enlarged or bypassed". | `cwb-int/.sea/interaction/interaction-model.sea:6-10, 63-64, 159-161, 305-322, 1103, 1143` | first-hand |

### Horizon's frozen grant contract

| Id | Fact | Anchor | Checked |
|---|---|---|---|
| M6 | The grant is already defined. Record kind `HorizonDelegationGrant`: "A bounded grant from a person (root) or from a live parent grant (child). It never expands authority and is never issued for a human session." Issuer profile `horizon.identity.issuer-profile/1`, frozen 2026-11-09: grants belong to SEA-Forge ("Bounded delegation, consequential operation authorization, approvals, separation of duty, and governed revocation"); credentials to Cognate as identity issuer; an agent instance is enrolled once with "a human or SEA-Forge sponsor proof, independent of the agent's own claim"; a credential is holder-bound, at most 900 seconds, and carries `execution_ref`, `holder_jwk`, `authority_epoch` and `issuer_generation`; "Custody alone is not authorization"; a consumer "never creates a competing identity or approval system, and never mints an identity of its own"; "If the issuer is unavailable, no new agent attempt starts." | `hz-int/contracts/identity/v1/records.json`; `issuer-profile.yaml:1-3, 8-13, 23-53, 113-124, 146-177, 233` | first-hand |
| M7 | Nothing uses it. No operation row in `operations.yaml` has executor `agent_execution`. `authority_epoch` does not occur in SEA-Forge's server, core or authority crates. No file under Horizon's `src` imports `contracts/identity/issuer` by that path; other import paths were not checked. The identity package at 0.11.0 has no issuer (H13). | `rg` over `hz-int/contracts/identity/v1/operations.yaml`, `sea-int/crates/sea-forge-{server,core,authority}/src`, `hz-int/src` | first-hand |
| M8 | The catalog already classes granting. `grant.create` and `grant.revoke` are reserved P3 rows with `separation_of_duty: { requester: <a human>, approver: independent_human, executor: human_session }` and `authority_writer: sea_forge`; `grant.revoke` notes "Specification only. No route exists". `grant.redelegate` is reserved and "Narrowing only". The refusal codes include `grant_required` ("A governed target needs a live grant or a current entitlement") and `authority_unavailable`. `answer.route` is a P2 row executed by the registered agent. | `hz-int/contracts/identity/v1/operations.yaml:678-679, 739-750, 1914-1922`; `:543-558` | first-hand |
| M9 | "An agent execution holds a delegation exactly when the operation is governed: a local P0/P1 run has no delegation head to spend." The offline window applies to P0 and P1 only. The record checks (`checkConstraints`, `validateRecord`) have no caller under `src` outside tests. The door's reserved-field list names neither `execution_ref` nor `delegation_ref`. "A host with no qualified issuer is a legitimate state." | `hz-int/src/contracts/identity/records.ts:616-621, 471, 790-797`; `contracts/identity/v1/policy.yaml:30, 34`; `src/contracts/identity/reserved-fields.ts:23-53`; `src/contracts/identity/issuer.ts:10-13` | first-hand |

## 3. Current terms, from the owner's own documents

`godspeed-growth/GLOSSARY-MAP.md` (commit `8d3b509`, 2026-11-20): "Start with the vocabulary of
the context that owns the concept." And: "DomainForge → CEP → consumers. CEP carries DomainForge
semantic identity and profile-specific meaning across product boundaries. Consumers maintain their
own execution, projection, and evidence identities."

The package `.agents/reports/2026-11-20-godspeed-domain-modeling/` is in the `sea-int` worktree
(branch `docs/godspeed-domain-modeling` at `4b23f68b`). Its decision record `docs/adr/0001` is
accepted: "GodSpeed needs one canonical name per concept across products ... Keep each definition
with its semantic owner and use an ecosystem map and concordance to connect them."

Ledger rows that bear on identity:

| Row | Established |
|---|---|
| N3 | **Operator** is "a human authorized to act". **Representational Operator** transforms a representation. |
| A2 | **Agent Procedure**, **Expert**, **Actor**, **Principal**, **Run**, **Child Run**, **Role Invocation**, **Execution Episode**. "Split by lifecycle and authority." |
| C1 | **Action Grant** authorizes the specific effect; **Authority Decision**, **Permission Rule**, **Capability Contract** are distinct. |
| A1 | **Case Assignment** (SEA-Forge and Cognate), **Expert Assignment** (Workbench), **Case-Step Correlation** (Horizon), **Task**, **Role Invocation**. |
| N2 | **Purposeful Case**, **Case View** (Horizon), **Local Change Case** (Workbench), **Managed Case** (SEA-Forge). |

The decision names one grant, **Action Grant**. Across the three products the word names four:
that kernel proof (S10); a Workbench `AuthorityGrant` (W3); the frozen contract's delegation grant
(M6); and Workbench's task-axis grant, which the same row says describes policy. The ideolect needs
four names, each with an owner.

`rename-impact.md`: "The high-cost changes are identity pinning, accepted .sea or frozen spec edits,
and public record evolution. Approve those independently of editorial edits."

Owning glossaries, by entry header only (definitions not read): SEA-Forge
`docs/reference/terminology.md` has Actor, Principal, Action Grant, Pre-Mint Identity (`:33-50`).
Horizon `docs/glossary.md` has Actor Attribution and Operator (`:50, 60`). Workbench
`docs/glossary.md` has Expert, Expert Assignment, Expert Handoff, Expert Review, Expert Memory,
External Harness Session, Task Authority Scope (`:11-130`); no entry header names Operator, grant
or principal.

## 4. Where the models disagree with the ledger

| Idea | Ledger | Horizon `.sea` | SEA-Forge `.sea` | Workbench `.sea` | Code |
|---|---|---|---|---|---|
| Human authorized to act | Operator (N3) | `NavigatingObserver`, a navigation role | `Operator` | `User`; `Role "Operator"` means the agent | Horizon `kind: "user"`; SEA-Forge `ActorRole::Operator`; Workbench `OperatorAgent` |
| Agent as attributed caller | Actor; Agent Procedure; Expert (A2) | none | `AutomatedActor` | `OperatorAgent` | Horizon `registered_agent`, `agent_execution`; SEA-Forge `ActorRole::Agent`, `AutomatedAgent` |
| Agent bound to an authority boundary | Principal (A2) | none | none | "responsible agent principal", inside `AuthorityGrant` | none named |
| Authority an agent acts under | Action Grant (C1) | none | `Sponsorship`, declared | `AuthorityGrant`, `ChildRun` | Horizon: "no grant to spend until the issuer exists" |
| Who approves | not fixed | none | `Approver` | `Approver`, `Reviewer`, `HumanSettlementAuthority` | SEA-Forge `R-SO` default; Horizon `human.answer`, P2 |
| Gateway speaking for a person | no term | `HorizonHost` | none | none | Horizon and Workbench both send `role: "service"` with `on_behalf_of` |
| Actor on a record | not fixed | `actor_ref: string` | `ActorClaim` in code | none | three spellings |

## 5. Binding machinery: present and absent

Present, in DomainForge (`hz-int/.agents/skills/domainforge-sea/references/cli-commands.md`):

- `pack build` with organisation, domain, `--version`, `--meaning-version` ("Must increase when
  fingerprint changes"), approval `candidate` or `approved`, a JSONL review manifest and a
  previous pack for comparison (`:504-553`).
- `pack validate` with `--mode strict`, `--require-signature`, `--expected-hash` ("Pin the expected
  pack content hash for tamper protection"); exit codes separate unsigned from bad signature
  (`:555-593`).
- `pack inspect`; `pack diff` classifying ADD, DEF, DEP, BRK, GOV, SIG (`:595-640`); `pack sign`
  with Ed25519 (`:642-647`).
- `envelope`, whose default representation "is canonical D (byte-identical across runs)"
  (`:321-333`).
- `.sea-registry.toml` for cross-file resolution (`:450-459`).

Present, in SEA-Forge: pack-set and registry hashes are part of world identity and are compared on
world transitions (S7).

Absent: no `.sea-registry.toml` in Horizon, SEA-Forge or Workbench. No `domainforge pack` use in
the justfiles, CI, scripts or package manifests of the three. No pack file found.

## 6. Deduplication and rename list, for the interaction models as they stand

| Name | Where | Finding | Proposal |
|---|---|---|---|
| `Operator` | SEA-Forge role; Workbench role | Same name, different thing. The Workbench role is the agent, against ledger N3. | SEA-Forge keeps Operator. The Workbench role is renamed; the ledger leaves that name as an owner decision (A3, `rename-impact.md` step 5). |
| `CaseRecord` | Horizon entity; Workbench flow and resource | Same name, different thing. | Horizon entity becomes **Case View** (N2). Workbench takes a Local Change Case name. |
| `Approver` | SEA-Forge role; Workbench role | Same idea. | One definition with SEA-Forge, imported by Workbench. |
| `CanonicalJourney` | entity in all three | Same idea, different shapes and id grammars (Horizon J01 to J06; SEA-Forge CJ01 to CJ12; Workbench J-F-..., J-CAP-...). | One shared shape, per-product id patterns. Owner decision. |
| `deepseek-harness.interaction` | Workbench `@namespace` | The namespace names a reconstruction origin, not the product. | Owner decision; a namespace change changes pack identity. |

| `grant` | SEA-Forge kernel proof; Workbench record; Horizon frozen record; Workbench task-axis grant | One word, four mechanisms. The owner's decision of 2026-11-20 names only the first. | Four names with owners. |

The larger gap is the reverse of a name clash: the ideas in section 4 that have no shared name, and
identity absent from Horizon's model altogether.

## 7. Effect on the artifact concept

1. Withdrawn: the file-backed variant recommended in chat on 2026-12-03, in which Horizon writes a
   file on a desk agent's `show_surface`. Reasons: H3, H4, M3, M4, M5, S3. The desk key holds no
   grant; SEA-Forge's and Workbench's models both require an automated actor to be sponsored or to
   hold a covering grant; on the local profile the file would be, to every other tool, a file the
   operator wrote (H8); in the separated-account install a bearer key would cause writes under
   `godspeed-horizon` (H11).
2. A local agent process already runs under the operator's login and can write the operator's files
   by itself. The harm of the withdrawn variant is not new operating-system power. It is a
   catalogued, recorded write path with no grant behind it, which would teach the records to carry
   an unsponsored agent's effect as an ordinary operation.
3. Desk agents therefore stay with panel tools, which write only to Horizon's store under the key's
   name, until a desk agent can act under a grant. Files are written by the operator or by a
   Workbench run holding a grant. The read-only step is unaffected.
4. Two identity corrections belong before any person-edit path ships: (a) a request an agent
   causes, which reaches SEA-Forge, must name the agent key, because H7 leaves non-session callers
   "unchanged" and S4 would then record only the operator and the gateway; (b) a revision record
   names its actor kind with the ledger's terms.
5. The ideolect is the vehicle for (b): one identity module, definitions kept with their owners
   under ADR 0001, imported by the three models, one pack per repository pinned by hash, and the
   pack hash recorded wherever an authority decision is recorded.
6. Owner ruling R2, 2026-12-03: "add a grant for the desk door", "default off". The ungranted path
   in item 1 stays withdrawn. A granted path is the subject of the second revision of
   `concepts_brief.md`: the frozen contract in M6 is implemented for one operation family and
   stays off until the operator turns it on. The reading of "default off" (the facility exists and
   is disabled until enabled) is the lead's, not the owner's words.
7. Owner ruling R3, 2026-12-03: "the desk defaults with grant off, the human must grant use of
   it (within the human's authority)". A desk grant is the operator's own bounded grant of use.
   One verified person gives it. It gets its own row and does not follow the P3 grant rows (M8).

## 8. Limits of the ideolect, as stated to the owner

- A pack hash proves which text was in force. It does not prove two names mean the same thing
  (that is the review manifest) and it does not prove code follows the model.
- Renames in `.sea` touch accepted models; the owner's ledger classes those as high-cost changes
  approved separately.
- The three models are different sizes and generations, with their own validation harnesses.

## 9. Not verified

- Workbench's `AuthorityGrant` enforcement code; only model text and the governance adapter were
  read.
- Journey-level maturity of sponsorship: the model's note says it "remains specified". The
  engine-level requirement is verified (S9). A statement in chat that sponsorship was "declared,
  not implemented" was wrong at the engine level and is corrected here.
- Whether the Horizon launch secret is checked anywhere (investigator found no check).
- The remaining citations in the two investigator reports.
- Validation results for the three models (`validation/` directories were not run or read).
- Issues #138 and #141 beyond the investigators' summaries of the saved texts.
