# R14: Decision classes for the governed improvement loop (two-way vs one-way doors)

Date (UTC): 2026-12-04T17:18:39Z (`date -u`)
Scope: read-only fact-finding. No edits, builds or tests run in ~/projects/sea-rs or elsewhere.
Labels: Declared / Implemented / Integrated / Demonstrated / Inferred / Unknown. Paths are absolute. Lines are cited where verified.

## Summary

- The owner's "one-way / two-way door" concept exists only as a field in the `/pr` skill and as prose in `/ask-matt` and `/pr`. It is not typed anywhere and no skill routes on it. The skill mechanisms that actually decide "needs a human" are the HITL/AFK ticket split (wayfinder, triage) and the "checkpoint / push right" vocabulary (loop-me).
- The machine-enforced classes that already exist are: Gauntlet `BlastRadius` (contained, local, cross_cutting, irreversible) with a tier/authority coupling rule; Horizon operation classes P0-P3 plus PX with per-class authority writers and human evidence; SEA-Forge `Verdict` (allow, deny, escalate) with approval-resolution and separation of duties; SWE_SEED `AdaptationDecision` with a fixed list of four adaptations and a proof gate.
- Recommendation (Inference): reuse Gauntlet `blast_radius` as the reversibility axis, Horizon class (P1 = two-way, P2/P3 = owner) as the authority axis, and SEA-Forge escalate as the enforcement path. Add one typed `reversibility` field only where none exists (see section 5).

## 1. Owner skills: one-way / two-way door and AFK/HITL

Skills live at ~/.agents/skills/<name>, with ~/.claude/skills/<name> symlinked to them. No `door`, `reversible` or `two-way` term appears in ~/.claude/skills or ~/.agents/skills except in the files below. `to-spec`, `implement`, `implement-spec`, `handoff`, `chief-of-staff` and `retro` contain no door or AFK rule.

**Door (one-way / two-way)**

- `pr` (~/.agents/skills/pr/SKILL.md:26): PR template field `**Door:** <one-way or two-way>` under `## Merge Danger`.
- `pr` (~/.agents/skills/pr/SKILL.md:168): "Describe whether it's a one-way or two-way door. You can walk back through two-way doors, but not one-way doors. A PR that is cheap to roll back is lower risk. Changes that involve destructive actions or hard-to-reverse decisions are one-way doors." It is paired with `**Blast Radius:**` (SKILL.md:30 and :170).
- `ask-matt` (~/.agents/skills/ask-matt/SKILL.md:32): `/pr` "shapes the body: ... and a one-way or two-way door call." No definition here; the definition lives in `pr`.
- `ask-matt/PHASE-BOUNDARIES.md:25` uses "one-way" only for context loss ("The cost of getting this wrong is one-way"). It is not the door taxonomy.

**AFK / HITL (who decides)**

- `wayfinder` (~/.agents/skills/wayfinder/SKILL.md:75): "Every ticket is either **HITL** (human in the loop, worked _with_ a human who speaks for themselves) or **AFK**, driven by the agent alone. A HITL ticket only resolves through that live exchange; the agent never stands in for the human's side of it." Ticket types at :77-80: Research (AFK), Prototype (HITL), Grilling (HITL), Task (HITL or AFK).
- `triage` (~/.agents/skills/triage/SKILL.md:33-37): state roles `ready-for-agent` ("fully specified, ready for an AFK agent") and `ready-for-human`. Line 41: "If state roles conflict, flag it and ask the maintainer before doing anything else." Line 42-43 say the label strings are mapped per repo (see `setup-matt-pocock-skills/triage-labels.md:9`).
- `triage/AGENT-BRIEF.md:3`: the agent brief is "the authoritative specification that an AFK agent will work from."
- `ask-matt/PHASE-BOUNDARIES.md:36`: "Can the task be done AFK? ... scoped tightly enough to run with you away from the keyboard, no steering? Then send it to a subagent."
- `to-tickets` (~/.agents/skills/to-tickets/SKILL.md:50-56): "Ask the user ... Iterate until the user approves the breakdown." The human gate is the ticket breakdown itself.
- `loop-me` (~/.agents/skills/loop-me/SKILL.md:21-22): **Checkpoint** = "a human-in-the-loop point where the user is asked to verify or decide." **Push right** = "defer the checkpoint as far as it will go ... so they are asked once, late, with everything prepared." **Brief** = "a tight, decision-ready summary."
- `software-factory` (~/.agents/skills/software-factory/SKILL.md:60, :62): human review on every PR; "cap every loop of runs at a few tries before a human." EXAMPLE-TASKS.md:10, :24, :31 end failing or uncertain runs with "labelled as waiting for a human."
- `diagnosing-bugs` (SKILL.md:35, :64): "Agent-runnable" vs a HITL script as last resort.
- `chief-of-staff` (SKILL.md:53): retro candidates are chosen by the agent itself ("decide yourself which candidates are worth pursuing"). This is the only skill that lets the agent pick its own improvements without a gate.

**Gap (Inference):** none of these skills types the door. `pr` asks a human-readable question. `triage` and `wayfinder` split by who can act, not by reversibility. A one-way door is never automatically routed to HITL.

## 2. Existing authority and risk classes in GodSpeed

### 2a. Horizon P0-P3 / PX (Implemented as contract; enforcement partly referenced in code)

- Classes and class defaults: `~/projects/Horizon/contracts/identity/v1/operations.yaml:46` (`classes: [P0, P1, P2, P3, PX]`), `:59` (`class_defaults`), P0 at :60, P1 at :72, P2 at :87, P3 at :104, PX at :122.
- P1 scope rule (two-way-like): `operations.yaml:82-85`. "A P1 effect is reversible work inside the caller's own scope." Authority writer `cognate_local_policy`, human evidence `A0_OR_A1` (:74-76).
- P2 (shared or another principal's holding): `operations.yaml:97-98`. Human evidence `A3-UV`, pending expiry `10m` (:90-91), offline not allowed (:92).
- P3 (external commitment or authority change): `operations.yaml:113-120`. "every P3 row states its requester, approver and executor, and the catalog refuses a P3 row whose approver is its requester or its executor." Authority writer `sea_forge` (:106-107).
- Deployment-bound operations are never on the plain intent path: `operations.yaml:28-42`. They "may escalate for authority, spend, or an external effect."
- Authority writers: `operations.yaml:48-57`. `cognate_local_continuation`, `sea_forge` (decision, epoch, bounded grant), `issuer_root` (local console only).
- Assurance levels: `~/projects/Horizon/contracts/identity/v1/a3-mechanism.yaml:26-36`. A0 = session only, "never an external commitment" (:28). A1 = "autonomous work" within a scoped grant (:29-31). A2 = WebAuthn UP+UV on a trusted review path (:32). A3 = human-reserved (:36).
- Offline: `~/projects/Horizon/contracts/identity/v1/policy.yaml:55-57`. "P2/P3 work is refused offline; a queued P2/P3 request has no standing."
- Implementation reference (partial): `~/projects/Horizon/src/contracts/identity/manifest.ts`, `test/identity-defects.test.ts` reference the class fields. Depth of enforcement: Unknown.

### 2b. SEA-Forge authority verdicts, escalation and SoD (Implemented, with tests)

- `Verdict { Allow, Deny, Escalate }`: `~/projects/sea-rs/crates/sea-forge-core/src/types.rs:455-459`. `NormalizedDisposition` adds Boundary and Degraded (:462-468).
- Governance disposition mirrors it: `~/projects/sea-rs/crates/sea-forge-authority/src/lib.rs:36-42`.
- Escalation is only satisfiable by a policy-driven escalation: `~/projects/sea-rs/crates/sea-forge-authority/src/cep.rs:827-835`, reason code `policy_escalate` (:831, :1153). An approval "never overrides a deny" (:1208-1211).
- Separation of duties: `cep.rs:1269-1271` ("The requester can never resolve their own request ... checked here, before and independent of policy"); also `cep.rs:3812`.
- Policy-driven approval rules, e.g. external settlement escalates until an operator other than the requester approves: `~/projects/sea-rs/crates/sea-forge-authority/tests/fixtures/horizon-gateway-policy.yaml:12-29`.
- Tests: `~/projects/sea-rs/crates/sea-forge-authority/tests/cep_authority.rs:191` (`approval_required_policy_escalates`), `tests/cep_settlement.rs:1469`.
- Risk tiers: none in SEA-Forge (grep for `risk_tier`, `blast` found no hits in crates). Risk is expressed as the approval requirement on a rule.

### 2c. Gauntlet BlastRadius (Declared in spec; refusal path Implemented)

- `BlastRadius := contained | local | cross_cutting | irreversible`: `~/projects/gauntlet/.agents/specs/Core-spec.md:216`. `Authority := critic | lead_agent | human` (:217).
- Coupling rules: `Core-spec.md:295` ("`blast_radius = irreversible` ⟹ `authority = human`"); :296 ("`blast_radius ∈ {cross_cutting, irreversible}` ⟹ authority MUST NOT be `critic`"). Tier may be raised by an operator, never lowered by an agent (:298).
- Invariant I5: "Similarity never authorizes." (`Core-spec.md:127`). Invariant I9: "`irreversible` units are never automatic dispatch candidates at the scheduler level." (:131).
- No sandbox policy exists for `irreversible` (`Core-spec.md:592`).
- Implementation evidence: `~/projects/gauntlet/crates/gauntlet-cli/tests/p5_hard_gate.rs:888-911` tests `GateRefusal::Irreversible`; `~/projects/gauntlet/crates/adapters/gauntlet-adapter-sandbox-bwrap/src/lib.rs:370` branches on `BlastRadius::Irreversible`. Implemented (refusal path referenced by tests). Full scheduler coverage: Unknown.
- GLOSSARY.md: no blast-radius or tier term. Only the Core-spec defines them.

### 2d. SWE_SEED adaptation allowlist (Implemented, proof-gated, fixed list)

- Fixed set: `~/projects/SWE_SEED/crates/swe-seed-core/src/learning/adaptation.rs:65-70`: `skill_promotion`, `regression_registration`, `adr_update`, `lesson_publish`.
- Proof gate: any non-Pass `AdaptationEligibility` blocks all four (`adaptation.rs:141-147`, doc at :3-4).
- Promotion check: `adaptation.rs:114-116` (`promotion_allowed`), used at `adaptation.rs:227`.
- Spec: `~/projects/SWE_SEED/docs/specs/0016-learning-and-adaptation-loop.md:12` ("Not auto-applying changes: the loop *proposes*; promotion is gated by eval + human/policy"). :31 and :37-40: a SkillProposal needs `evals`, `rollout_plan` and `rollback_plan` ("no proposal without a rollback").
- Reversibility is not a field. The allowlist is by adaptation kind, not by blast radius.

### 2e. Owner memory: what agents may already decide alone

Source: ~/.claude/projects/-home-sprime01-projects-sea-rs/memory/ (file names as indexed in MEMORY.md).

| Memory file | Decision types already delegated (Declared, owner-authored) | Still gated |
|---|---|---|
| `standing-authorization-20261117.md` | Fix, refactor, simplify; commit, push, PRs, merge, tag; consolidate and delete obsolete branches and tags; update deps, workflows, CI/CD, release config, docs and repo settings; pick between reasonable alternatives. "Default to action, not permission-seeking." | Material product-strategy change; owner physical or privileged-credential needs; substantial irreversible external risk. Never bypass security controls, weaken frozen acceptance criteria, expose credentials, or act on human-reserved authority (OD-5, OD-6). |
| `merges-need-explicit-approval.md` | Merge own PRs once required checks pass; merge and publish as needed (2026-10-24). | No `--admin`, no bypass of rulesets; stop and report if classifier or ruleset blocks. |
| `treat-all-code-as-own.md` | Make product and engineering decisions; clean up local and uncommitted work after a verified backup. | No weakening of tests or policy, no new credentials, no destructive step without a verified backup. Never commit regenerated output over evidence. |
| `decisions-with-recommendations.md` | (Process rule) every owner decision comes with a recommendation and a default. | n/a |
| `owner-decisions-od1-od6.md` | Recorded owner rulings: OD-3 interface changes allowed ("contracts before implementations") but "never silently rewrite frozen specs or anchored evidence". OD-4 backups without rebase, force-push or delete. | Human-reserved: passkey (OD-5), anchor identity (OD-6). "Approvals never change evidence classifications automatically." |
| `approve-held-workflow-runs.md` | Approve `action_required` CI runs on bot PRs for the current head SHA. | Approval is not merge. |
| `codeql-ruleset-blocks.md` | Enable CodeQL default setup to satisfy a ruleset; no bypass actor added. | Never `--admin` a refused ruleset. |
| `unattended-split-20261117.md` | Do unattended, without asking: runtime, follow-ups, reports. | Owner-only: branch cleanup items, GitHub App for anchoring, phone passkey, Jetson root. |
| `no-delete-unmerged-branches.md` | Delete only after content is verified on main; keep and report what cannot be merged (2026-10-13). | Deletion of unmerged work is not delegated. |

**Reading (Inference):** the owner already delegates reversible engineering (refactor, tests, deps, PR merge after green CI, branch consolidation after verified backup) and reserves credentials, human-reserved assurance, product strategy, canon, and irreversible external risk. Deletion is delegated only after a verified backup. This is the closest existing door policy, but it is prose.

## 3. CognitiveOS canon terms (verbatim, with line numbers)

Source A: `~/projects/godspeed-growth/world/cognitive_os_manifesto_v17.md`. Source B: `~/projects/godspeed-growth/new_world/glossary.md`. Source C: `~/projects/godspeed-growth/new_world/cognitive-os.md`. Source D: `~/projects/godspeed-growth/new_world/staged-agent-workflow.md`.

- **Irreversibility as a gate (not a cost)** - `cognitive-os.md:137`: "**Irreversible harm and capability collapse are gates, not costs.** They are never traded against upside; paths that cross them are simply not allowed."
- **Gates** - manifesto `:310`: "**Gates** admit or refuse. They are not weighed. Governance permission, payment capacity in each currency, settlement access, irreversible-harm ceilings, and capability-collapse risk are gates."
- **Currency "Risk and irreversibility"** - manifesto `:286`: "exposure that cannot be recovered from". Non-fungibility at `:291`: "no stable exchange rate between ... structural maintenance and irreversibility risk."
- **Recovery** - glossary `:59`: "Restoring sufficient function and future capacity after a disruption or failed attempt." Manifesto `:283`: "restoring position after interruption or failure." Manifesto `:142`: "If the observer retains recovery capacity, that expenditure may buy a new distinction ..."
- **Authority (role split)** - manifesto `:54` (Authoring = "authority to establish or revise the criterion under which action is judged"), `:58` ("An observer may execute a criterion without thereby acquiring authority to redefine the criterion it is being evaluated under."), and `:780` (rule 24: "Authority to author a criterion, responsibility to execute under it, and responsibility to produce evidence against it are three roles, and an observer does not acquire the first by performing the second.").
- **Criterion change needs the authority boundary** - manifesto `:525`: "once an intervention changes anything determining how the run is judged or what it is authorized to do — the reference, a policy, a settlement criterion ... the authority envelope ... a proof obligation — then:" (escalation by time boundary, :520-535).
- **Authority rule** - manifesto `:692`: "An observer may revise representations below its authority boundary. When the contradiction reaches the representation that defines that observer's authority, it must hand the contradiction upward."
- **Safe revision keeps recovery** - manifesto `:750`: "recovery capacity is preserved throughout, so the observer can still act while revision proceeds".
- **Automation vs authority** - manifesto `:794` (rule 38): "Automation reduces intervention at lower layers; it does not reduce steering or authority."
- **Authority check** - glossary `:77`: "Policy evaluation of whether an identified actor may perform a specific consequential operation under the stated conditions."
- **Delegation by authority** - glossary `:124`: "Routing work by what is at stake if it is wrong ... and assigning the cheapest role that can safely carry that risk." Test: "blast radius on architecture, domain model, contracts, security, user promise" (glossary `:124`, staged-agent-workflow.md:66).
- **Human gates at reversal cost** - staged-agent-workflow.md:36 (invariant 3): "Reversal cost rises monotonically ... Human gates sit exactly where reversal cost jumps, and nothing irreversible happens before them." Invariant 4 (`:37`): "Authority precedes autonomy."

## 4. Declared vs implemented status summary

| Mechanism | Status | Evidence |
|---|---|---|
| `pr` Door field | Declared (template) | pr/SKILL.md:26, :168 |
| HITL/AFK split | Declared | wayfinder/SKILL.md:75; triage/SKILL.md:35 |
| Checkpoint / push right | Declared | loop-me/SKILL.md:21-22 |
| Horizon P-classes and authority writers | Declared in YAML; Implemented in code references | operations.yaml:46-122; manifest.ts |
| SEA-Forge allow / deny / escalate and SoD | Implemented with tests | cep.rs:827-835, :1269; cep_authority.rs:191 |
| Gauntlet BlastRadius and coupling | Declared in spec; refusal path Implemented | Core-spec.md:216, :295-296; p5_hard_gate.rs:888-911 |
| SWE_SEED adaptation allowlist | Implemented with proof gate | adaptation.rs:65-70, :141-147, :227 |
| Owner standing authorizations | Declared (memory) | memory/standing-authorization-20261117.md |
| Typed reversibility field across all systems | Not present | Unknown whether any repo carries it; none found in the files read |

## 5. Proposed mapping (Inference, not yet decided by owner)

Axis: reversibility (door) and authority (who decides). Enforcement reuses the mechanisms in section 2.

| Decision class | Door | Reuses | Automatic when | Owner when |
|---|---|---|---|---|
| Mechanical refactor / formatting | Two-way | Gauntlet `contained`/`local`; Horizon P1 scope | Verifier PASS (Gauntlet I3); tests unchanged | Never automatic if it touches a public contract |
| Dependency bump | Two-way if lockfile-only and tests pass | Gauntlet `local`; standing-authorization (deps) | Patch or minor, verifier PASS | Major, or release/publish step (`cross_cutting` forbids `critic` authority per Core-spec:296) |
| Test addition | Two-way | Horizon P1 | Always, provided no existing test weakened | Weakening or deleting a test: treat as criteria change |
| Skill / instruction edit in a lab | Two-way | SWE_SEED `allowed_adaptations` (lab, not promoted) | Edit confined to lab | Promotion to live: needs `skill_promotion` in AdaptationDecision (adaptation.rs:114-116) plus rollback_plan (0016) |
| Tool pruning (subtraction) | Two-way if restorable | Gauntlet tier rule (may raise, never lower); chief-of-staff retro | Reversible toggle with backup | Removal that loses an external capability or breaks a consumer |
| Activation of an accepted reversible candidate | Two-way | SWE_SEED `promotion_allowed`; Horizon A1 | Eval Pass and regression registered | Any candidate that changes a policy or authority envelope |
| Contract / criteria freeze | Mechanical (hash record) | Manifesto :525 (criterion change needs authority boundary); Horizon policy.yaml (tighten by measurement only) | Freeze of an already-accepted hash | Any revision: canon-level, one-way for evidence |
| Deletion of code | Two-way after backup | treat-all-code-as-own (verified backup); no-delete-unmerged-branches | Git-tracked, backed up, content on main | Unmerged or unbacked work |
| Deletion of data | One-way | Gauntlet `irreversible` (authority = human, Core-spec:295); cloud `deleted_classes` is irreversible (cloudflare/durable-objects/configuration.md:82) | Never | Always |
| External publication (release, package, public post) | One-way by default | Horizon P3 (approver != requester, operations.yaml:113-120); merges-need-explicit-approval (standing merge + publish) | Only when a standing memory authorization names the exact action and CI is green | Anything outside the named standing authority |
| Credential or authority change | One-way | Horizon P3 / A3-UV (human-reserved); manifesto :692 (hand contradiction upward) | Never | Always (OD-5, OD-6) |
| Canon change | One-way | Manifesto :54, :58, :692; OD-3 (no silent rewrite of frozen specs) | Never | Always |
| Client-data scope change | One-way | Horizon P2/P3 `data_labels` (policy.yaml absent-field rule); cognitive-os.md:137 (gate) | Narrowing scope only | Any widening |
| Spend above a ceiling | Two-way below ceiling, one-way above | Horizon `budget_units` (operations.yaml:57), P3 grant requires numeric budget (policy.yaml required); manifesto :310 (gate) | Within budget, Verdict allow | Above ceiling: escalate (policy_escalate, cep.rs:831) |

**Enforcement path (Inference):** a typed `reversibility` or `blast_radius` value on each proposed action, set by policy and never by the proposing agent (Core-spec:298 pattern). Values map as: `contained`/`local` = two-way; `cross_cutting` = two-way only with a rollback plan, otherwise owner; `irreversible` = owner. Route `irreversible` and `authority`-changing rows to SEA-Forge `escalate` with `policy_escalate` and separation of duties (cep.rs:827-835, :1269). Route the rest to automatic execution with an AdaptationDecision or verifier record.

## 6. Gaps and unknowns

- No repo defines the owner's door taxonomy as data. The `pr` template field is free text.
- Gauntlet and SEA-Forge use different risk vocabularies (blast radius vs approval requirement). A mapping table is needed before a single loop can use both.
- Horizon's P-class is an authority class, not a reversibility class. P1 is defined as reversible inside scope (operations.yaml:82), but no field records reversibility for P2 or P3 rows.
- SWE_SEED's allowlist is closed at four kinds. A new decision class (e.g. tool pruning) has no existing adaptation slot.
- Unknown: whether the Gauntlet scheduler enforces I9 (irreversible never auto-dispatched) end to end. Only the refusal path and its tests were checked.
- Unknown: depth of Horizon class enforcement in src/ and test/ (references found, not traced).
- I did not inspect ~/projects/sea-rs/.agents/reports/2026-12-04-verifiable-recursive-improvement/ siblings or the other agent's working tree.
