# egm-structural (Long-Term Tech Debt & Maintenance Brainstormer): raw findings

Reviewer: egm:egm-structural, Mode: BRAINSTORM, 2026-12-04. Status: completed.
Saved verbatim by the synthesizer.

## Findings (BRAINSTORM, structural lens)

**F1. Blocker. Q3, rollback. Dimension: long-term tech debt and maintainability.**
- **Tech debt:** The design relies on a saga step that cannot do what it assumes. WP-22 `Rollback` only recovers a saga that crashed partway, restoring the bytes from before the saga began. Once `Complete` is logged, a later `Rollback` makes the saga classify as `Uncertain`, not reverted. Synthesis 6.2 (331-332), 6.4 (retirement, 380-383) and G5 (528) all assume "Rollback to the previous pin". The saga also keeps its own store (`pins.jsonl`, `case_guard::commit`). That is neither the governed write nor the SEA-Forge ledger, so "pin file written through the governed write" needs two writers or a rewrite of the saga.
- **Requirement:** Treat revert and retirement as a new forward saga that pins the earlier version, opened as its own case. Make `pins.jsonl` the one source of truth for pins; every other pin representation is a projection of it.
- **Evidence:** `crates/sea-forge-case-runner/src/promotion.rs:5-15`, `:632-646`, `:666-668`.

**F2. Blocker. AN-C3, the pin file. Dimension: maintainability.**
- **Tech debt:** No pin exists today.
  - Skills are symlinked from the `~/.agents/skills` working tree (strategy `symlink_farm`). Any edit, by the owner or by an agent, is live in every client immediately and never passes through a pin.
  - `~/.claude/skills` (14 entries) and `~/.codex/skills` (31 entries) are separate real directories. The plugin caches are another skill home. At least four homes are outside the pin.
  - A pin only means something if `agy-sync` copies pinned content at its digest instead of symlinking. That puts `agy-sync` on the trusted path: TypeScript, about 12 adapters, deep-equality status checks, and it already reports drift on `graft`.
  - Manual edits by the owner become a second writer to activated content.
- **Requirement:** Projection copies content at a digest, never a symlink. The saga's `Stamp` step checks the projected digests in each client and fails as `Uncertain` on a mismatch. An owner edit is a new candidate version: registered explicitly, or reported as drift. Either bring the per-client skill directories under the pin or declare them out of scope.
- **Evidence:** `~/.agents/architecture.md:169`; `~/.agents/manifest.json:198-216`; R1:23-25.

**F3. Blocker. G2, the "structural" separation claim. Dimension: maintainability.**
- **Tech debt:** "No grant may name the contract directory" covers only writes through Horizon's desk door.
  - Claude Code, Codex and GodSpeed-Agent run under the owner's user account with their own file tools, so they can write that directory directly.
  - Under the `hardened` profile only the Horizon runtime runs as a separate account.
  - A grant names "one directory under" a Project. Nothing says a grant on a parent directory excludes a contract subdirectory, or that the issuer refuses such a grant. Today the guarantee is a policy, not a structure.
- **Requirement:** Enforce it at the OS: the contract directory is mounted read-only inside the lab (bubblewrap, #154) and owned by a different account. Add issuer-side refusal of any selector that contains the directory, with tests. Describe the guarantee as "prevented at the OS in the lab, detected by digest everywhere", not "impossible".
- **Evidence:** design.md:363, :420-422; synthesis.md:385-392.

**F4. Major. Q2, "settlement registers the file". Dimension: maintainability.**
- **Tech debt:** This is a second record of facts the settlement already holds (digest, decision, grant, run).
  - "One changed byte gives a different id", so a contract list file edited 50 times becomes 50 `cognitive` artifacts.
  - The ledger is append-only. Retirement has no runtime writer and no CLI. The catalog is rebuilt from the whole stream.
  - The only readers are `synthesize` and lineage queries.
  - `register_verified` requires a uri under `artifacts/` and a matching `run_id`, which neither files in `~/.agents/skills` nor person-authored files satisfy.
  - The concept brief itself asked for a cap on entries per stream.
- **Requirement:** Derive the `cognitive` stage as a view over settlement records. Append a registration only at the first stage transition, or at an `accepted` disposition. If eager registration stays: set a retention rule, a per-stream bound, and a named reader.
- **Evidence:** R12:23, :34, :62, :106, :109, :125.

**F5. Major. Q3, state machines that disagree. Dimension: maintainability.**
- **Tech debt:** Five state machines, none reconciled across stores: the case lifecycle (it has no activation state); settlement; the saga (`PreSaga`/`InProgress`/`Promoted`/`Uncertain`); Gauntlet's own write-once decision ledger (`Promoted`/`Rejected`/`Provisional`, with a re-ask floor: a later passing re-run of a rejected revision is still `Rejected`); artifact-IP stage and lifecycle.
  Cases where they disagree:
  - `accepted` + saga `Uncertain`, while the lifecycle shows `residue_recorded` as if finished.
  - Gauntlet records `Promoted` in its ledger while SEA-Forge rejects.
  - A revised contract is re-evaluated, but Gauntlet's `Rejected` stays permanent for that revision.
  - The stage says `capital` after a revert for a regression. Retirement keeps the stage; lifecycle status has no caller.
  `reconcile` covers only the saga's own store.
- **Requirement:** Add `activation ∈ {pending, active, uncertain, reverted}` to the case lifecycle. SEA-Forge is the single reconciler and reads `classify()`. Gauntlet emits evaluation records only; its decision ledger is not used. A revert for cause writes `Quarantined`.
- **Evidence:** `gauntlet/crates/gauntlet-app/src/promote/gate.rs:52-64`, `:114-125`, `:249`; `promotion.rs:607-649`; R12:23, :74.

**F6. Major. Residue held in two places. Dimension: maintainability.**
- **Tech debt:** `case_id` already exists in sxr `agent_event`, as an opaque TE-assigned value of up to 200 characters. Joining by "case id" therefore mixes two id spaces under one name. "Settlement" means three things across GodSpeed-Agent, sxr and SEA-Forge. The drainer is stalled with about 32k pointers queued, so `residue_recorded` cannot be atomic with `disposed`. TE pins sxr at `4d154b1` while sxr HEAD is `e314487`, and four sxr builds are provisioned. Schema drift is already present.
- **Requirement:** One writer for residue. Put it in the SEA-Forge disposition record, written atomically with the disposition, and cite sxr diagnostics by digest. Give the join keys distinct namespaces (`trace_case_id` vs `case_ref`).
- **Evidence:** R4:111, :191; R1:31, :72; synthesis.md:35.

**F7. Major. Q7, client isolation. Dimension: maintainability.**
- **Tech debt:** "Clones per client" is a policy, and it covers only the lab. The skill library is machine-global and symlinked into every client. G1 builds task sets from one repository's sessions. The TE spool and the sxr ledger are global. So a skill accepted on client A's tasks, possibly with A's examples in it, goes live in B's sessions. The Elephant's derived view spans the whole portfolio.
- **Requirement:** Add a scope field to case, residue and registration. Before a candidate enters the shared library, check its provenance: no client-scoped evidence embedded. Filter the derived view by scope in code, not by prompt.
- **Evidence:** synthesis.md:324, :484; `manifest.json:198-216`.

**F8. Major. The first experiment collides with an existing controller. Dimension: maintainability.**
- **Tech debt:** The G1 candidate is TE `untool.json` state, not a Git-tracked file. TE's own probe/demotion controller applies it (`MAX_DEMOTIONS_PER_TASK`, `FIRST_PROBE_AT`), which is a sixth promotion path. Running the governed pin alongside it means two controllers act on the same tools. The proposals are stale (newest 2026-10-28). The source ablation shows pass@1 dropping.
- **Requirement:** Turn off TE's autonomous demotion for the experiment repository, or make TE's apply the saga's activation effect. Regenerate the proposals before freezing the contract.
- **Evidence:** M5:174, :185, :287-293.

**F9. Major. Cross-repo contracts. Dimension: maintainability.**
- **Tech debt:** About 14 contracts must stay in lockstep across 7 repositories and 3 languages: (1) case id; (2) criteria record and contract digest; (3) judge outcome; (4) disposition; (5) residue schema; (6) `agent_event/v1`; (7) Gauntlet paired result mapped to evidence; (8) `HorizonDelegationGrant`; (9) pin file format, read by `agy-sync`; (10) OKF list-file format; (11) registration descriptor; (12) Context Kernel packet hash; (13) THOTH/`propose_item`; (14) payment vector and `horizon.surface/4`. Gauntlet has no reference to SEA-Forge today. Step 5 depends on AN-1 (effort L, behind #141) and AN-3, so the first loop waits on the largest increment.
- **Requirement:** Loop 1 keeps contracts 1, 2, 3, 4, 7 and 9 only. Cut THOTH, GodSpeed-Agent selection (G1 is chosen by the owner), Context Kernel, AN-1 and AN-3 from the critical path.
- **Evidence:** synthesis.md:462; R12:87.

**F10. Major. Destruction plan. Dimension: maintainability.**
- **Tech debt:** The vocabulary count is low. Gauntlet adds `Promoted`/`Rejected`/`Provisional`. artifact-IP adds terminal `Rejected`/`Expired`/`Completed`, plus a hard-coded `GateResult "accepted"`. Value evidence requires a `settlement_event` with status `accepted`. These strings sit in append-only ledgers, so readers must accept old and new values forever, and convergence will end with five vocabularies, not one. Four of the "five promotion paths" live in other repositories; SEA-Forge cannot delete them, only stop calling them.
  Likely to stall: the four criteria shapes (stored records need migrating); the five telemetry stores; Workbench `experiment.round` (TypeScript).
  Highest payoff: the empty-criteria fix; deleting E9/E10 outright (no production caller), since building a derived view keeps a schema no one reads; deleting the stale sxr checkout; collapsing SEA-Forge's internal promotion paths.
- **Requirement:** Write one canonical vocabulary for new records. Decode old values through a versioned mapping at the read boundary, with a tested sunset; never rewrite the ledgers. Each deletion gets a done-test: zero callers, checked with `graft`.
- **Evidence:** R12:39, :71, :84-89; gate.rs:52-56; R4:27, :126.

## Alternatives the design should record as rejected (or adopt)

1. **Adopt: a minimal first loop.** SEA-Forge, Gauntlet (evaluation-only output), Git and `agy-sync`, with an experiment chosen by the owner. Contract and task files are edited in Git by the owner and pinned by digest. Residue lives inside the disposition record. Reason: it cuts the critical path from about 14 contracts to 6 and removes the AN-1 L-effort dependency.
2. **Reject: registering on every settlement.** Adopt a registration derived from settlement and written at the first stage transition. Reason: no reader, unbounded growth, and a duplicate of facts the settlement already holds.
3. **Reject: "Rollback restores the previous pin".** Adopt revert as a forward saga. Reason: `Rollback` after `Complete` is `Uncertain` by construction.
4. **Reject: symlink projection for activated skills.** Adopt copy-at-digest, verified in `Stamp`. Reason: with symlinks the pin is decorative.
5. **Reject: describing the evaluator separation as "impossible" because of grants.** Adopt an OS read-only mount plus the digest pin. Reason: agents write the directory under the owner's account through their own tools.
6. **Reject: turning E9/E10 into a derived view in loop 1.** Delete it or freeze it. Reason: no production caller; building the view keeps a third vocabulary alive.
7. **Reject: Gauntlet's write-once `Promoted` decisions in this loop.** Reason: Gauntlet would be a second authority, and its re-ask floor conflicts with contract versioning.
8. **Narrow: "one write path for every agent-written durable file".** Narrow it to "every activated candidate, pin, and contract". Reason: CLI agents write most files directly. A universal claim cannot be enforced and will quietly decay.
