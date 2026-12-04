# egm-implementation-readiness (Migration & Rollout Readiness Brainstormer): raw findings

Reviewer: egm:egm-implementation-readiness, Mode: BRAINSTORM, 2026-12-04. Status: completed.
Saved verbatim by the synthesizer.

## Findings

**F1. Blocker (Q1), §9 steps 3–5 and §3.2.** The CEP "criteria" is not a per-case contract. It is one service-wide threshold pair, `min_supporting` and `min_reliability`, hashed explicitly (`crates/sea-forge-authority/src/cep.rs:59-92`). It is bound into every allow as `settlement-criteria:<sha>` (`:1073-1078`) and compared with the *current* service criteria at settlement (`:2175-2181`). Step 3 ("add contract fields to the CEP criteria record") has two outcomes, both bad:
- If the new fields are hashed, one contract applies to every operation, and any change strands every pending settlement with "criteria changed". Horizon's write retries (design.md:531-536) would then hit a definitive refusal.
- If they are not hashed, they are not frozen.

**Fix:** for loop 1, keep the criteria record as it is. Bind the contract *file* digest into the allow's `policy_refs` (`contract:<sha>`, the same pattern), and compare against the digest stored with the decision, not against current config. Re-estimate step 3 as M–L. Drop step 4's criteria-shape convergence from the critical path.

**F2. Blocker (Q1), §6.4 AN-C2 vs §9 step 5.** AN-C2 says no grant may name the active-pin file. Step 5 says activation writes the `~/.agents` pin "via the governed write", and that path exists only for a grant-holding agent (design.md:317-348, 505). Two more problems:
- The WP-22 saga writes pins inside its own store (`promotion.rs:10-15`, `pins.jsonl`). It cannot call Horizon's agent door without reversing the call direction (today Horizon calls SEA-Forge).
- Under `hardened`, the `godspeed-horizon` account cannot read the operator's home without ACLs the design refuses to add for reads (design.md:420-424, 445-453).

**Fix:** activation stays in the saga's own `pins.jsonl`. `agy-sync` (or a Git tag in `~/.agents`) reads the active pin. Add a post-activation projection check, because saga `Rollback` does not undo an `agy-sync` projection.

**F3. Blocker (Q6), §10 G1 and §6.1.** Gauntlet cannot run G1. Its candidate is a config delta limited to declared keys, fail-closed. A skill, prompt or tool set is not expressible (R6:30, R6:37). Its metrics measure economics only, with no quality metric (R6:32). The positive promotion path has never been demonstrated (R6:33). The paired runner and McNemar exist only as per-experiment Python (R6:110, 167). §9 lists none of this.

**Fix:** add an explicit step, either "Gauntlet tool-set delta type" (M–L) or a small headless paired harness (`claude -p` / `codex exec` in a worktree) as G1's executor. Defer Gauntlet unification.

**F4. Blocker (Q6), G1 regression set.** "Tasks that currently settle as supported" is an empty set. Ordinary Claude/Codex sessions never pass through SEA-Forge settlement. `supported` exists only on the CEP obligation path (R2:144). An empty regression set makes "no task moves supported→contradicted" pass vacuously. That is the §3.1 fail-open defect again, at the experiment level.

**Fix:** refuse to freeze a contract whose regression set has fewer than N tasks (N stated in the contract). The regression set must be built deliberately (see F5).

**F5. Major (Q6), G1 data.** Recorded sessions cannot be replayed as tasks with an oracle today:
- The spool holds no inputs or paths (M5:180).
- Prompts exist only in private transcripts.
- Sessions have no outcome record. Only `resolved_proxy` exists, in 620 turn records across 12 files (M5:171).
- Journeys score whether a session ran tests, not whether it passed them (`~/.agents/lib/te-rt/journeys.py:21-60`).
- `untool` proposals are stale: newest 2026-10-28 (M5:174).
- Codex pruning is not wired to configuration: "mapping it onto Codex's configuration is the caller's job" (`toolprune/stage.py:11-13`).

**Fix:** build tasks from Git history in one repo with fast tests (not sea-rs, given 7.9 GB RAM). Task = parent commit plus the commit message; oracle = the tests that commit added. This needs no transcript access. Refresh the proposal before freezing. Budget it as M–L; §9 does not list it.

**F6. Major (Q6), G1 statistics.**
- Exact McNemar needs at least 5 discordant pairs, all in one direction, to reach p<0.05 one-sided. With 10–20 held-out tasks it has almost no power.
- G1's real claim is non-inferiority. A non-significant McNemar is not evidence of no regression.
- Hosted agents are non-deterministic, and §5.2's "same seeds" is not available. If identical runs flip on roughly 10–15% of tasks (an inference, not measured), a "zero supported→contradicted" rule rejects a no-op candidate about 90% of the time at n=30.

**Fix:**
- (a) Run an A/A calibration (baseline against baseline) first. It gives the noise floor and must not reject.
- (b) Run k=3 repeats per task per arm and judge pass-rate per task.
- (c) State non-inferiority as an upper bound. With 0 regressions in n, the 95% bound is about 3/n, so 30 clean tasks supports only "<10%".
- (d) Use a paired Wilcoxon on priced tokens for cost.
- (e) Measure the cost side deductively as well: removed tool-schema tokens × turns, read from usage on a one-turn probe. It needs no agent runs.

Cost: 30 tasks × 2 arms × 3 repeats = 180 runs, plus about 90 for A/A, so about 270 runs. Tokens = 270 × the median session size from the TE ledger (4,010 session records, collectable). At about 10 minutes per run with 2 in parallel, that is about 22 hours of wall time. Codex usage-limit errors dominate `errors.log` (M5:179), so provider quota is the binding constraint.

**F7. Major (Q1), dependency claims in §9 are partly wrong:**
- **AN-1 → #141:** the design says #141 is *not* a dependency. Grant evidence uses Horizon's existing phone-passkey confirmation (design.md:290, 473-477). Remove it.
- **AN-1 → step 0:** the governed write settles through Horizon's adapter on the authority path (design.md:524-528), not through local `settle()`. Remove it.
- **Missing AN-1 dependencies:** identity 0.12.0, which is blocked behind #137 and the 16-file conflict between Cognate #98 and main (R3:41, 79-80); #117 receipt transport, whose branch is unmerged and 130 commits ahead (R3:30, 81); and a running `hardened` Cell on this WSL host, which no recon verified.
- **AN-2 "before a person edits a contract":** D11 already makes a person's edit a plain local write (design.md:292), so a contract can be authored in an editor and committed to Git. AN-2 is not on the G1 path. Defer it.
- **G2.3 / step 0 conflation:** step 0 changes `settle()`, but "cannot be *frozen*" is a separate refusal at freeze time (F8).
- **"First independently useful settlement" (§9):** it needs judge-vocabulary outcomes on an ordinary case. That requires step 4 or the CEP obligation path, not steps 0–2 alone.

**F8. Major, migration of step 0.** There are 104 constructions with default criteria across 36 files. Production code is among them:
- `sea-forge-planner/src/templates.rs:700, 720, 814` (including "Evidence gate" items)
- `cli/commands/manager.rs:313`
- `cli/commands/approve.rs:178`
- `server/src/delegation.rs`, `agent_probe.rs`, `swe_seed_reconciliation.rs`

The core `SettlementStatus` is `Accepted|Rejected|Escalated` (`sea-forge-core/src/types.rs:920-926`) and has no `unresolved` variant. Adding one breaks older readers of persisted `settlement.json` (`commands/resume.rs`), and reverting the code then leaves files nothing can read.

**Fix:**
- **0a (S):** for empty criteria, return `Escalated` with basis `no_criterion`. No schema change; revert is clean.
- **0b (M):** refuse at freeze time in warn mode for one release, then enforce. Update the templates and manager to carry explicit criteria first. Existing plans resume under 0a semantics.
- **Historic records:** past "accepted with only `authority_allow` in the basis" settlements are identifiable. Flag them in a derived view and never rewrite them.

**F9. Major, outcome vocabulary (step 4) across repos.** There is version skew between SEA-Forge, sxr, Gauntlet (`SettlementOutcome`), Horizon (`expectation.ts`, plus a settlement adapter that passes SEA-Forge's answer through unchanged) and SWE_SEED.

**Fix:** make the change additive. Add `outcome` and `disposition` fields and keep the old status. Upgrade readers first and SEA-Forge, the writer, last. An unknown value is read as not accepted. Remove the old field only after every repo pins the new reader. Rollback = stop writing the new fields.

**F10. Major, step 1 premise is contradicted.** R1:175 says the drainer is stale since 2026-12-02 with about 32k queued pointers. M5:178 reads `drain-state.json`: last drain 2026-12-04T16:04:48Z, errors none. The spool's 45,030 lines are an append-only log (M5:166), not a queue.

**Fix:** verify the drain offset before doing work. Step 1 may be zero effort. It is not on G1's path if the harness records usage itself.

**F11. Major, §12 baselines.** What can be collected today:

| Baseline | Collectable today? |
|---|---|
| Maintenance size | Yes |
| Spend per session (TE ledger) | Yes |
| Settlement rate (`settlement.json`) | Yes, but contaminated by fail-open accepts; filter by basis |
| Time to settlement | Unverified |
| Tokens per settled *case* | No: usage is keyed by session; needs #142 or harness tagging |
| Outcome distribution incl. `unresolved` | No: the local path never emits it |
| Human interventions | No counter exists |
| Regression pass rate | No: no regression set exists |

**Fix:** collect each baseline before the step that changes it. Label each with the step it starts at.

**F12. Nit, §6.4 AN-C2 vs design.** "One operation family, one directory" per grant (design.md:279) conflicts with a grant that names both a lab-proposals directory and a residue directory. It needs two grants, or a change to the design.

**F13. Nit, rollback of the rollout.** Each step needs a named kill switch:
- AN-1: issuer config absent, which is already the off state (design.md:283).
- AN-3: stop the producer. Registrations are append-only, and nothing may read registration as capability.
- §8 deletions: read old shapes through adapters and never migrate stored data, so a code revert is enough.

## Proposed critical path to G1 (as reordered)

1. Step 0a (S) → contract-file digest bound in the allow (S–M, F1) → existing CEP obligation judge for the outcome.
2. In parallel: tasks built from Git history plus oracles (M–L), headless paired harness (M), A/A calibration run (S of effort; tokens per F6).
3. Then: G1 paired run → SEA-Forge disposition → activation as a saga pin plus `untool` apply/restore (S–M).

Effort: about 3–5 weeks, with no external blockers.

The path as written in §9: #137/Cognate #98 and #117 → AN-1 (L) → AN-3 (M) → step 5 (M), plus #145 from zero and the unlisted Gauntlet delta type and task authoring. That is roughly 2–3 months and gated by other teams. AN-1/AN-3 become necessary at step 7, the first loop where an agent proposes.

## Alternatives the design should record as rejected (or adopt)

- **Adopt:** G1 without AN-1, AN-3, the Elephant or #145. A person authors the contract in Git, TE's refreshed proposal is the candidate, and SEA-Forge decides. This is the fewest moving parts.
- **Adopt:** bind the contract digest instead of converging the four criteria shapes before loop 1.
- **Adopt:** A/A calibration and a non-inferiority bound; McNemar only for superiority claims.
- **Adopt:** measure the cost side deductively from schema tokens.
- **Reject:** activation by a governed write to the `~/.agents` pin. It contradicts AN-C2, `hardened` account access, and the saga's call direction.
- **Reject:** recorded sessions as G1 tasks. There is no oracle, and it needs private transcript content.
- **Reject:** "same seeds" for hosted models. Use repeats instead.
- **Consider and record:** deterministic Jetson runs (seed, temperature 0) for cheap calibration only. The model differs from production, so results do not transfer for disposition.
