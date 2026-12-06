# Decision log: verifiable recursive improvement brainstorm

Decisions the owner took during the brainstorm. Each one is an input to the design, not a question
in it.

| Id | Date (UTC) | Decision | Consequence for the design |
|---|---|---|---|
| OD-RV1 | 2026-12-04 | RuVector, if adopted, is a rebuildable index over records that already exist. It does not become an authoritative store. | Every graph or vector entry must be derivable from an authoritative record (SEA-Forge ledger, RealityTrace evidence, Git-tracked files, CEP artifacts). Deleting the RuVector data and rebuilding it from those records must lose nothing. No settlement, disposition or promotion may read RuVector as its evidence of record. |

| OD-RO1 | 2026-12-04 | Research orientation corrected: extract functional mechanisms and reconstruct them in the existing ecosystem. Released code and licenses are not the organizing principle; a paper is not dismissed for lacking code, a license or a matching stack. Licensing stays a separate consideration for actual code incorporation. | R7/R8 findings are retained, but every paper gets a mechanism-level pass (inputs, transformations, outputs, assumptions, evidence, failure modes, pseudocode). Each mechanism is classified as direct code reuse, independent realization, adaptation, generalization of a principle, synthesis, or design-informing only. Exploratory probes are never sufficient evidence for settlement or promotion. Subtraction is a first-class improvement operation. A stronger external proposer is acceptable. Neural surfaces are retained as future options, not prerequisites. |

| OI-GSA1 | 2026-12-04 | Owner input (not a final ruling): the main role envisioned for GodSpeed-Agent is the main agent in Horizon acting as the owner's Elephant (EGM) / chief of staff / portfolio manager. The owner is not sure whether GodSpeed-Agent's developmental memory has another role. | GodSpeed-Agent becomes the selector and proposer of work and improvement across the portfolio; it reads a derived developmental view and THOTH, and proposes through `propose_item`. Authoritative residue stays in RealityTrace + SEA-Forge (D2). Goldfish-style fresh-context executions serve as independent evaluators. Recorded as D9 in `synthesis.md`. |

| OD-LAB1 | 2026-12-04 | The Elephant may experiment without asking in a sandbox: a clone or copy, prototypes, a full development and science lab. | Autonomy is unrestricted inside containment; the owner-facing boundary is promotion (anything leaving the lab). Lab results are exploratory evidence only: promotion needs a fresh paired evaluation by an independent evaluator outside the lab against a frozen contract. The lab holds no production credentials, writes nothing outside its clone, and is bounded by a spend ceiling and model egress (#115). Default budget, if the owner does not set one: per experiment and per week token ceilings, enforced by SEA-Forge's cumulative payment, with the Elephant asking before exceeding them. |

| OD-AN1 | 2026-12-04 | The artifact-native knowledge-work design (`2026-12-03-artifact-native-knowledge-work/design.md`), including the artifacts-to-IP registration path it defers as increment 3, will be implemented. Treat it as part of this design and change it freely. | One design, not two: the desk-door grant, the file-backed panel, the governed settled write and the registration bridge into SEA-Forge's artifact-IP pipeline are components of this architecture. Increment 3 is designed here rather than in a later document. Changes to that design are listed in `synthesis.md` with reasons. |

## Standing inputs from the owner's prompt

- Open SEA-Forge tickets (#108-#121, #135-#155) and `2026-12-03-artifact-native-knowledge-work/design.md` may be modified, merged or dropped. None is fixed.
- Recon and research work is done by Haiku subagents.
- Another agent is implementing tickets concurrently. The brainstorm writes only inside this directory.

| Id | Date (UTC) | Decision | Consequence for the design |
|---|---|---|---|
| OD-CV1 | 2026-12-04 | Licence to propose altered designs for the best way to do this; prefer convergence over expansion. The five Goldfish-review responses (K1, reuse relabelled as new code, K6, K3/K4, K2) are the working direction. | `concepts_brief.md` "Revision 1" records the changes. |
| OD-AN2 | 2026-12-04 | The whole artifacts-to-IP work (artifact-native increments 0-3 and the artifact-IP pipeline's registration, stage transitions, verbs and lifecycle) is covered by this design, not implemented separately. | Stage S9 and items IP-1 to IP-9 in `concepts_brief.md`. Capability (`sea-forge-capability`) and IP maturity (artifact-IP) answer different questions and stay separate. |

## Grilling round 1 (2026-12-04): all recommendations accepted

| Id | Decision |
|---|---|
| G1-Q1 | Loop 1 runs before AN-1/AN-3. Person picks the candidate; contract files OS-protected; activation by Git commit or TE apply, rollback by revert/restore. AN-0 to AN-3 arrive in S7/S9 (OD-AN1/AN2 unchanged). |
| G1-Q2 | K1: contract, task set, held-out split and regression set in a directory owned by a separate OS account, read-only to agents; `contract:<sha256>` in the allow; evaluator re-hashes; only the owner or a fixed controller freezes; proposals cite contracts by digest only; the grant's refusal of those paths is a second layer from S7. |
| G1-Q3 | Missing evidence for an obligation gives outcome `unresolved`; an unresolved mandatory claim can never yield acceptance (escalate or defer). OCS §16 corrected: no grounds maps to U, not C. |
| G1-Q4 | K3: 0a `Escalated` + basis `no_criterion` now; 0b refusal at freeze after one warn release; historic empty-criteria accepts flagged, never rewritten. |
| G1-Q5 | D9 final: GodSpeed-Agent is the Horizon Elephant (selects, labs freely per client, proposes via `propose_item`; never judges or decides). Person picks in loop 1; Elephant selects from S7. E9/E10 authoritative store frozen, then deleted after a caller audit. |
| G1-Q6 | K5: generalized T18 paired runner is the loop-1 executor; Gauntlet unification in S8; Workbench `experiment.round` keeps only the person's view. |
| G1-Q7 | K8: residue fields live in the SEA-Forge disposition record and cite RealityTrace by digest. D2 (sxr + SEA-Forge joined by case id) dropped. |
| G1-Q8 | K9: client-scope tag on every case, residue entry, task set, candidate and registered artifact; THOTH filters in code; global-scope gate + provenance check before `~/.agents`; external proposers see only in-scope material. |
| G1-Q9 | K11: "promotion" dropped. Disposition / activation / stage transition; "evaluation gate"; "write receipt"; artifact-IP `Promote` mode renamed; glossary at the top of the design. |
| G1-Q10 | OD-AN2 confirmed: `sea-forge-capability` owns demonstrated capability; artifact-IP owns identity, lineage and IP maturity; `capitalize` may cite capability records, never creates them; a stage transition is an ordinary governed case. |
| G1-Q11 | Amended by the owner: one disposition card per decision, and decisions are **triaged by class**. Reversible (two-way door) engineering and mechanical classes may be decided automatically under policy without the owner; one-way-door and canon-level decisions stay with the owner. The class table is settled in round 2. |

## Grilling round 2 (2026-12-04): all recommendations accepted

| Id | Decision |
|---|---|
| G2-Q12 | Automatic-decision principle: classes keyed on reversibility and blast radius. Two-way doors (reversible, scoped to one repository or lab, inside the spend ceiling) are decided by policy when the evidence supports them and a rollback reference exists, each leaving a disposition card in a weekly digest. One-way doors (data deletion, external publication, credential or authority change, contract or criteria revision, canon change, client-scope change) always go to the owner. A class moves from owner to automatic only by an owner decision; the system cannot promote its own decision classes. |
| G2-Q13 | First experiment repository: `cognate` (80-item TE proposal, 145 test+source co-change commits, `bun test`, no Docker). Fallback: Horizon. Proposal regenerated before the contract is frozen. |
| G2-Q14 | First experiment thresholds: ≥30 regression tasks from Git history (parent commit + message; oracle = tests that commit added); A/A run first; 3 repeats per arm; accept only if pass rate is no more than 5 percentage points below baseline (one-sided 90% interval); cost: static tool-schema tokens per session fall by ≥10%. The claim is stated as "regression rate below about 10%". |
| G2-Q15 | K7: activation is TE `toolprune apply` for `cognate`, committed in Git; rollback is `restore` or `git revert`, opened as its own case and recorded in the disposition record. Per-artifact compare-and-swap pins in S7. |
| G2-Q16 | IP-6 rights: owner-authored artifacts default to the owner's proprietary rights profile; absorbed code keeps upstream licence and NOTICE; client artifacts carry a per-engagement rights profile that includes the client-scope tag; no rights profile means no registration. |
| G2-Q17 | D11: a caller-held API key on llama-swap before any GodSpeed component calls the Jetson; tailnet-only and unused until then. |
| G2-Q18 | Index: nothing until a loop needs retrieval (expected S8). Then pgvector on pg0 with the Jetson's Qwen3-Embedding; RuVector only on a demonstrated graph or performance need pgvector cannot meet. Always a rebuildable index (OD-RV1). |
| G2-Q19 | Cross-domain demonstration (insurance claim triage note vs policy document) runs after loop 1 (S5) and before S7. |

## Grilling round 3 (2026-12-04): all recommendations accepted

| Id | Decision |
|---|---|
| G3-Q20 | IP-8: the WP-22 saga is deleted after per-artifact compare-and-swap pins land and a caller audit shows zero callers; untouched until then. |
| G3-Q21 | IP-9: Gauntlet's eight-condition gate is the evaluation gate and records no acceptance of its own; its write-once `Promoted` ledger is retired for GodSpeed use. SWE_SEED keeps its gates for its own software-work qualification; for GodSpeed skills its `SkillProposal` fields become the improvement-case template headings. |
| G3-Q22 | Convergence deletions approved in principle (section 8 + reviewer list), each only after a zero-caller audit and a retained-invariant test, each batch as its own reviewed PR (one-way door). |
| G3-Q23 | Artifact-native changes, revised: AN-C1 register at accepted disposition; AN-C2 Elephant grants only on lab-proposal and residue directories, issuer refuses the contract directory, its ancestors and activation files (second layer behind K1); AN-C3 `~/.agents` attached Project; AN-C4 contract/task/regression files in list-file format, edited at the desk as the operator under OS ownership; AN-C5 non-goal removed; AN-C6 AN-0, AN-1, AN-3 in S7, AN-2 before the first desk-edited contract, remaining IP work in S9. |
| G3-Q24 | Ticket dispositions: merge #143→#153, #112→#144, #110→#147, #109→#137, #119→#142, #111→#117; close #152, #154 after verification; defer #121, #146, #148, #149, #150; re-scope #118 (M0 end-to-end settlement) and #145 (Gauntlet escalation with per-case token ceiling, no escrow); verify #113-#116, #120 first. New work as new tickets under an amended #108; #135 keeps environment work. Changes are drafted for the owner's `/to-tickets` run, not applied to the tracker by the brainstorm. |
| G3-Q25 | G3 verification compression: mine a recurring `ModelJudgment`/NeatCode judgment into a deterministic check; accept only if false acceptance does not rise on held-out known-answer cases with seeded failures; judgment retained for `unresolved`; runs in S6 after the cross-domain demonstration. |
| G3-Q26 | Loop C: no claims in v1; record improvement-policy version, proposer identity, prediction vs observed and cost per cycle from the first cycle; replay and L2+ claims after ≥10 dispositions under one policy version. |

## Grilling round 4 (2026-12-04): all recommendations accepted

| Id | Decision |
|---|---|
| G4-Q27 | One reversibility vocabulary: Gauntlet `BlastRadius` (`contained` / `local` / `cross_cutting` / `irreversible`). SEA-Forge policy adopts the same four words. Horizon class decides who holds authority; SEA-Forge `escalate` enforces. Two-way door = `contained` or `local`; one-way door = `cross_cutting` or `irreversible`. |
| G4-Q28 | Policy maps each operation type to a class; the proposer can never set or lower it; any component may raise it; unrecognized operations default to the owner (fail closed). The policy file lives in the OS-protected contract directory, pinned by digest (K1 protection). |
| G4-Q29 | Class table adopted as presented (14 rows: mechanical refactor, dependency bump, test addition, lab skill edit, tool pruning, activation of an accepted candidate, contract freeze, local dead-code deletion, convergence deletion of a shared mechanism, data deletion, external publication, credential/authority/canon change, client-scope change, spend). Weakening or deleting a test is a criteria change. Convergence deletion of a shared mechanism is always the owner's (`cross_cutting`), consistent with G3-Q22. Evidence: `recon/R14-decision-classes.md`. |
| G4-Q30 | Circuit breaker: an automatic decision later reverted for cause returns its whole class to owner-decided until the owner reviews it. Every automatic decision appears in the weekly digest as a disposition card. |

Defaults applied without a separate question (owner may reopen): D6 (five grounds as template headings; referential digest pinning as a criterion field), D8 (any model may propose; evaluator is a different execution with recorded identity), D10 (lab token ceilings per experiment and per week, set from the first week's measured spend, enforced by SEA-Forge cumulative payment).

## Draft reconciliation (2026-12-04): DR-1 to DR-8

`/egm-draft` compared `design.md` with `concepts_brief.md`. The owner delegated the resolution
("reconcile the contradictions ... use your best judgement"; "close the gaps with your best
judgement too"). `design.md` governs; the brief is amended in place with "DR-n" marks.

| Id | Was (brief) | Now (design.md) | Why |
|---|---|---|---|
| DR-1 | Two-way doors "decided automatically under policy" | Triage only raises. It never turns an existing SEA-Forge deny or escalate into an allow; a two-way door is automatic only where existing policy already allows it. More automation means changing that policy, which is an owner decision. | Otherwise the class table could lower a policy decision, against G4-Q28. |
| DR-2 | Scope "enforced at the `~/.agents` gate" | Governed activation into `~/.agents` requires `global` (`library_activate`). Direct writes by owner-account agents are closed by order of work: no `client:<id>` operation or contract is allowed before S7 (`client_scope_unavailable`); from S7 client labs run in hardened Cells under their own accounts with no write access to `~/.agents`, and outputs leave only through the governed write. A `~/.agents` pre-commit hook is a backstop, not the boundary. | The gate alone could not stop agents that write as the owner; keeping client material out of their reach can. |
| DR-3 | Contract directory owned by a separate account | Also: `sudo` for the owner must ask for a password (checked 2026-12-04: it does); `contract freeze` runs `sudo -k` before and after, so no cached credential outlives a freeze. | Closes the two ways an owner-account agent could freeze a contract. |
| DR-4 | (no CLI named; earlier drafts said `godspeed`) | Contract, improvement, disposition and audit commands are subcommands of the existing `sea-forge` binary. | The `godspeed` CLI is in unmerged draft PR #156; no dependency on it. |
| DR-5 | Scope is a client identifier or `global` | Three values: `owner`, `global`, `client:<id>`. Records without a scope read as `owner`. | Pre-existing records need a value; owner material is neither client nor shared. |
| DR-6 | "Automatic when" conditions under policy | Each condition is a name from a fixed set and holds only when the request cites a settled claim of that name in the same scope. | A requester asserting its own conditions would lower the bar. |
| DR-7 | 0b: "refusal at freeze" | 0b is enforced at plan validation (`sea-forge-planner/src/criteria.rs`), where items are fixed in the code. | Same rule, placed where the code freezes items. |
| DR-8 | Decision-class policy file in S3 | Created and first loaded in S6. | S3 has no reader for it. |

## Owner decisions (2026-12-05): recommendations accepted

| Id | Decision |
|---|---|
| OD-5-1 | #166 token ceiling: the lowest sufficient amount. Per-arm ceiling = runs in the arm × the highest per-run spend measured in a pilot, rounded up to the next 100,000. An arm that reaches its ceiling stops `unresolved`; the ceiling is never raised mid-arm. Details on #166. |
| OD-5-2 | #166 pilot order: the 5-task pilot runs on `cognate` tasks outside the contract's 30, before the freeze. The ceilings go into the frozen prediction, so the contract stays frozen before any experiment run. Pilot runs count toward neither arm. |
| OD-5-3 | Shadow judging (#173) uses Claude Haiku (`claude-haiku-5-5`) on Gauntlet's verifier role. Because the verifier role also decides model-rung claims, Haiku is the baseline the shadow is measured against. |
| OD-5-4 | IP-5: `ArtifactType::Other` stays so stored records read. Registration refuses it. |
| OD-5-5 | IP-4: demotion is a new transition kind, `Demote`, appending a record that lowers the stage. It is not a lifecycle status. Retirement keeps `LifecycleStatus::Retired`, reached through a transition record. |
| OD-5-6 | IP-2: `register`, `transition`, `verify` and `attest` are SFWP routes. The CLI calls them and has no separate path. |
| OD-5-7 | REL-01: SFWP, CEP records and the CLI are public, and the Rust crates are internal. A public break ships a shim for at least one minor release. 1.0.0 follows one minor release under that rule. See `docs/decisions/ADR-018-public-interface-versioning.md`. |
