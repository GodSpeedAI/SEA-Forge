# egm-zoom-out (Contrarian / YAGNI Brainstormer): raw findings

Reviewer: egm:egm-zoom-out, Mode: BRAINSTORM, 2026-12-04. Status: completed.
Saved verbatim by the synthesizer.

## Findings

**F1. Blocker (Q1).** Claim (§6.4, §9 step 5 deps AN-1/AN-3, G2): the improving agent "cannot write its evaluator... not by policy, but because no credential exists that reaches it."
- **Evidence:** design.md:35-37, 51 (the grant governs a *desk agent* calling Horizon's agent door). design.md:445-453 (under `hardened`, what actually stops a write is the OS ACLs the operator sets). design.md:158-160 (increment 1 is a proposal, not implemented during convergence). R3:42 (#141 not started, blocked by #152). R3:41 (needs identity 0.12.0, but #137 stops at 0.11.0 and is blocked by Cognate #98). R3:81 (#117 has no receipt transport, which blocks design G5).
- **Objection:** In loop 1 the improver is a CLI agent (Claude Code/Codex) or the Elephant in a lab clone. Either has a shell under the operator's uid and never goes through the door. For that actor the guarantee is false. What protects the contract is filesystem ownership, not grants. So AN-1 costs L plus a blocked chain of four or more tickets, and still does not deliver the guarantee for the actor that matters.
- **Smaller alternative:** Put the contract directory in its own git repo, owned by a separate OS account (or the hardened server account) and read-only to the agent's uid. Record its digest in the case at allow. The evaluator runs as that account, re-hashes the contract and refuses on mismatch.
- **What this gives up:** door-level prevention for desk agents (none of them improve anything yet), one audited write path, and lineage from registration-on-write. **What it gains:** prevention against shell agents, which the grant does not give.
- **Owner decision, stated plainly:** OD-AN1 can stand. Making it a prerequisite turns the first loop from M into L-plus-blocked.

**F2. Major (Q1).** Claim (§9 step 3: seven new contract fields; G2's "twice over").
- **Evidence:** R2:201 (CEP criteria sha bound at allow, from host config, test `cep_settlement.rs:530`). R2:147, :202 (`SettlementDeclaration.verifier_sha256`/`criteria_sha256` with echo check). R2:235 (`verifier_argv_digest`, `expectation_digest`). R6:162 (`gauntlet/scripts/prereg-check.sh`, already demonstrated in T18).
- **Objection:** Digest pinning already exists in three forms, and it is the layer G2 actually relies on.
- **Smaller alternative:** Loop 1 needs `criteria_sha256` + `verifier_sha256` + one task-set digest, all existing fields. Add `retained_invariants`, `expected_non_changes`, `held_out` and `prediction` only when a consumer branches on them.

**F3. Major (Q6).** Claim (§10 G1): the removal "is measurable" with "the signal in hand".
- **Evidence:** M5:180 (the spool has no inputs or paths, so recorded sessions cannot be replayed as tasks). M5:200 (no per-tool token attribution). M5:174 (`untool.json` last updated 2026-10-28; applied 0). M5:292 (paper: pass@1 falls slightly with pruning). §10 G1 regression set is "tasks that currently settle as supported", and none exist before steps 0–2. §14 admits the task log is unsampled.
- **Objection:**
  - The benefit, removed schema tokens, can be computed statically. No experiment is needed for it.
  - The real question is a rare-harm non-inferiority test. McNemar on 20–40 tasks cannot detect a ~1-point pass@1 drop, so "no regression" will pass simply because the test has too little power. That is a vacuous first success, the T18 error in the opposite direction.
  - No replay harness exists.
- **Smaller alternative:** Use a candidate with an uncertain effect, run on a replayable known-answer set with a demonstrated paired runner: T18's `run_paired.py` + prereg + exact McNemar (R6:140-163), or Gauntlet baselines. If removal stays, preregister a non-inferiority margin and power, and use `untool` restore (M5:288) as rollback.

**F4. Major (Q6).** Claim (§9 step 0, "No criterion → `unresolved`", effort S). Also: the first milestone should be a non-improvement one.
- **Evidence:** `sea-forge-core/src/types.rs:922-926`: local `SettlementStatus` is `{Accepted, Rejected, Escalated}`. Empty-criteria acceptance confirmed at `sea-forge-settlement/src/lib.rs:56-78, 101-135`. The governed path already errors on empty criteria (R2:176).
- **Objection:** "Unresolved" has no home in that enum. As written, step 0 silently depends on step 4's vocabulary migration.
- **Smaller alternative:** Empty criteria → `Escalated`, `review_required=true`, basis `no_declared_criteria`. No schema change. Make M0 (step 0 plus one ordinary settled case) a hard gate before any loop.
- Question whether #142 (M, not started) is needed for M0: `sxr:<ledger>:<ordinal>` evidence refs already bind (R2:236). Step 1 (drainer) is needed only if M0 evidence comes from TE telemetry.

**F5. Major.** Claim (§1: "mostly convergence... not new machinery").
- **Evidence:** §9 step 5 depends on 0, 1, 2, 3, 4, AN-1, AN-3 and #145. Transitively: #141→#152/PR #156, #137→Cognate #98, #117, and #144 needs a re-run (R3:45-46).
- **Count of what loop 1 touches:** about 11 components (SEA-Forge authority/settlement/saga/artifact-IP; Horizon door/issuer/enrollment/passkey; RealityTrace; TE drainer; Gauntlet; agy-sync; plus GodSpeed-Agent, THOTH and the Jetson (row 27 "now")); about 9 tickets; about 30 new fields (§5.2 contract keys, step 3, and step 6 residue); 7 or more new files or directories (contract, task set, held-out, regression, pin, residue, lab-proposals).
- **Cut:** SEA-Forge (existing criteria path), one paired runner, git, agy-sync. That is 4 components, 0 blocked tickets, 3 digests, 1 contract file and 1 residue record.

**F6. Major.** Claim (§4 marks 17 mechanisms "now").
- **Objection:** For one hand-picked candidate evaluated once, the whole task set is already held out. Held-out splits (5), the leakage critic (4), edit budgets (9 is trivially 1), problem-indexed memory (8), tree fields (12), the library (16), generations (19), check mining (24) and the Jetson critic (27) add nothing to loop 1.
- **Internal contradictions:** row 4 is "now" but step 8 is "Later". Row 27 is "now" but D11 says to add a key before any component depends on the endpoint.
- **Needed now:** 1, 2, 6, 7, 18. Row 3 is needed only as "baseline run twice".

**F7. Major.** Claim (§6.4 activation via WP-22 saga writing the `~/.agents` pin through the governed write).
- **Evidence:** `promotion.rs:1-15` (the saga runs over SEA-Forge's own store root: `pins.jsonl`, world pins). R12:12 (no code path between the saga and artifact-IP).
- **Objection:** Applying the saga to `~/.agents` is new wiring, not reuse.
- **Smaller alternative:** Activation = the commit SHA recorded in the case, plus agy-sync. Rollback = `git revert`/`untool` restore. This gives up the crash-safe sticky-uncertain state, which is acceptable for a single-operator loop 1.

**F8. Major.** Claim (§5.1: "three loops in one lifecycle", and the refuse-to-freeze rule applies "in every loop").
- **Objection:** The shared lifecycle is a real simplification for B and C, which have the same candidate-versus-baseline shape. But refuse-to-freeze plus a distinct recorded evaluator for every Loop A case changes ordinary flows now: manager proposals carry default criteria (R2:57), and Horizon handoffs would change too.
- **Smaller alternative:** Fail closed at settlement (no criterion → never accepted) and leave case opening unchanged. Require a distinct evaluator only for B/C.
- Loop C has no data until many B cycles exist. Defer it entirely; the existing case parent links are enough.

**F9. Major.** Premature before the first demonstrated improvement:
- **L1–L5 rubric:** there is nothing to measure yet.
- **§11 insurance case:** it shows generality before one domain works.
- **AN-3 registration:** it has no producer (R12:11). Registering rejected candidates duplicates the candidate digest residue already keeps, which makes two sources of truth.
- **Step 7, Elephant selection plus THOTH:** a person picks candidate 1.
- **Destruction plan beyond row 1:** the convergence is worth doing but is not on the loop-1 path. Don't converge five promotion paths before the kept one has been used once.
- **Decisions needed now:** D3, D5 (revised), D8 and D1's mapping only. D2, D6, D7, D9–D13 can wait.

**F10. Nit.** §10 G2.2's "twice over" double-counts. Once F1 holds, the door layer does not exist for shell agents. State one prevention (OS) and one detection (digest).

## Smallest first loop

| # | Step | Depends on | Effort |
|---|---|---|---|
| 1 | Local `settle()`: empty criteria in both branches → `Escalated`/review. Manager proposals carry criteria or are refused. Add a test. | — | S |
| 2 | **M0:** one ordinary case settled with a real criterion (exit zero + required artifact). The empty-criteria case is shown not accepted. | 1 | S |
| 3 | Contract repo (task list, regression list, metric, margin, prediction, cost ceiling), owned by an evaluator OS account and read-only to agents. Digests recorded at allow via `criteria_sha256`/`verifier_sha256`. | 1 | S |
| 4 | Evaluator: the T18 paired runner, lightly generalized (or Gauntlet), run as that account in fresh worktrees at the baseline and candidate commits. It re-hashes the contract, refuses on mismatch, and emits supported / contradicted / inconsistent / unresolved. | 3 | M |
| 5 | One candidate edit on a `~/.agents` branch, from any proposer. The evaluator is a distinct execution with a recorded id. | 4 | S |
| 6 | SEA-Forge settles the improvement case on the evaluator's declaration. On accept: merge + agy-sync. Rollback: `git revert`. Append the residue record. | 5 | S |
| 7 | Run G2: a contract edit is refused by the OS; a hand-placed change is caught by the digest. | 6 | S |

Then, driven by evidence: AN-1/AN-3, saga activation, residue in sxr, Elephant selection, Loop C.

## Alternatives the design should record as rejected (or adopt)

- **Adopt:** OS-account plus digest isolation for loop 1. It actually covers shell agents. Keep the desk door as a later uniformity layer.
- **Adopt:** git commit/revert (plus `untool` restore) as activation/rollback for loop 1. Move to the saga when a second consumer or crash recovery is needed.
- **Adopt:** a single candidate with no held-out split for loop 1. Add splits when the proposer iterates on feedback.
- **Adopt:** `Escalated`, not a new `unresolved` variant, for step 0. Converge the vocabulary later.
- **Adopt:** fail-closed at settlement for Loop A, rather than refuse-to-freeze.
- **Reject (or defer to loop 2):** removal as the first experiment, unless it is powered for non-inferiority. Its benefit is static and its risk cannot be detected at n≈40.
- **Reject:** registration on every settled write (D13) for now. It duplicates residue and floods the cognitive stage. Register at accepted disposition later.
- **Reject:** the Jetson leakage critic as "now", until D11 is resolved.
- **Reject:** a separate improvement lifecycle. Keeping one lifecycle for B and C is correct.

Files: synthesis.md, 2026-12-03-artifact-native-knowledge-work/design.md, crates/sea-forge-settlement/src/lib.rs, crates/sea-forge-core/src/types.rs, crates/sea-forge-case-runner/src/promotion.rs
