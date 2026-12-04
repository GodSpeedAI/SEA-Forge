# M4: Mechanism extraction from "The Last AI Built by Humans" (arXiv 2609.11873) and AutoResearch

- Date (UTC): 2026-12-04 16:03
- Scope: decompose the survey's measurement concepts and the AutoResearch experiment loop into functional mechanisms, separated from the authors' stack. Target: reconstruction with fixed-weight API models, case records, evidence records and governed settlement.
- Prior pass: R7 (`recon/R7-research-recursive-improvement.md`) was read first. Source verification was not redone. R7 gaps I closed: the paper's full HTML text, the level definitions, the evaluation subsections, and the AutoResearch loop as written.
- Method: paper HTML fetched through the sandbox (`https://arxiv.org/html/2609.11873`), converted to text, and read at the sections cited below. AutoResearch read from `~/projects/autoresearch` (HEAD `c2450ad`; `program.md`, `prepare.py`, `train.py`, `README.md`, `.gitignore`).
- Labels: **[paper-claim]** = the survey asserts it. **[code-shown]** = read directly in AutoResearch source or program.md. **[inference]** = my reasoning, not stated by a source. **[not run]** = I did not execute any loop or measurement.
- Licensing: the AutoResearch clone has no LICENSE file (checked with `ls -la`), although README.md:91 says MIT. This report describes behavior and does not copy text or code. Realization types below are therefore independent.

Note on naming. The request used four labels plus "recursive meta-improvement". The paper uses different names. Mapping: improvement-execution = L1; improvement-strategy = L2; experience-acquisition = L3 (paper: "Learning-Signal or Experience-Acquisition Autonomy", §1.4); environment-adaptation = L4 (paper: "Environment Adaptation Autonomy", §1.4); recursive meta-improvement = L5 (paper: "Recursive Inheritance Autonomy", §1.4). B0 (§3.1) is the paper's non-RSI reference level. The phrase "new kinds of experience" does not appear in the paper. Its closest concept is L3, "determine the experience needed for its next improvement round" (§1.4).

---

## Part A. The Last AI Built by Humans (survey, arXiv 2609.11873)

### A.1 Improvement-loop anatomy (P1)

- **Source:** §2.2.1 "Anatomy of an Improvement Loop"; Figure 2 (loop patterns of five levels).
- **Essential mechanism [paper-claim]:** A loop is a recurring process in which the system uses experience to propose a modification to a target, evaluates it under an acceptance rule, retains accepted changes in its state, and starts the next round from that state. Components: AI system, system state, experience, target, improver, strategy, verifier, improvement (an accepted and inherited state change), successor.
- **Cross-cutting questions [paper-claim]:** (1) Where does the loop close? (does an apparent improvement return to the system). (2) What is updated and inherited? (3) Which decisions remain external (human or fixed infrastructure)?
- **Inputs → transformations → outputs:** experience + current state → improver proposes candidate → verifier applies acceptance rule → accepted candidate becomes state → state is inherited by successor.
- **Problem resolved:** gives a neutral unit of analysis so that "automation" and "self-improvement" can be compared on the same terms.
- **Assumptions:** the verifier is a distinct role from the improver; state is explicit and persistent.
- **Evidence:** conceptual; the paper gives illustrations (automated code optimization, §2.2.1) but no measurement.
- **Failure modes:** the paper's own "autonomy attribution" problem (see A.5). A loop can close on the wrong component.
- **Pseudocode:** `state_k+1 = accept(candidate, verifier_k) ? retain(candidate, state_k) : state_k`, with `candidate = improver(state_k, experience_k)`.
- **Minimal evidence-store fields:** round id; parent state id; target id; improver id/version; experience refs; candidate id; verifier id/version and acceptance-rule id; decision; retained-state diff; successor id.
- **Independent verification:** replay the ledger; recompute each decision from recorded inputs and the named rule; confirm that the retained diff is the one that the next round read.
- **Realization type:** generalization of a principle (record schema and loop vocabulary). Direct use as the evidence-record vocabulary is recommended.
- **Ecosystem mapping [inference]:** case record = target + experience; evidence record = candidate + verifier output; governed settlement = accept/reject plus retained-state write.

### A.2 RSI closure criterion and the B0 boundary (P2)

- **Source:** §2.2.2 (definition); §3.1 (B0).
- **Mechanism [paper-claim]:** RSI requires (a) experience turned into persistent change to the system (parameters, harnesses, or improvement policies), and (b) that change affects how later improvements are generated, evaluated, selected, or consolidated. B0 is output improvement with no persistent system change: "the defining criterion of B0 is output change without persistent system change" (§3.1).
- **Problem resolved:** separates "better output for this task" from "better system for future tasks".
- **Pseudocode / test:** `is_RSI(round) = retained_change(round) AND affects_future(generate|evaluate|select|consolidate)`. A run that only changes the answer returns false.
- **Evidence:** definitional. The claim is conceptual.
- **Failure mode [inference]:** a retained change that does not in fact affect future rounds (e.g., a memory that is never retrieved) passes a naive "persisted" check. The test needs a "later invocation" record (see Part C).
- **Minimal evidence-store fields:** task id; output id; whether any state write occurred; state write ids; the later round in which each write was read or invoked.
- **Independent verification:** count writes and count later reads of each write from logs. A write without a later read is not evidence of the second clause.
- **Realization type:** direct use of the criterion as a gate. Independent implementation of the check.

### A.3 Autonomy ladder L1 to L5 (P3)

Definitions below quote the paper's §1.4 bullets. Only the first sentence of each is quoted verbatim.

| Level | Paper name (§1.4) | Verbatim core (§1.4) | Decision that moves to the AI |
|---|---|---|---|
| B0 | In-task improvement (§3.1) | no persistent system change | none persistent |
| L1 | Improvement Execution Autonomy | "Humans specify what should be improved, how it should be improved, and what constitutes success, while AI executes candidate updates." | how to execute only |
| L2 | Improvement Strategy Autonomy | "The objective, task boundary, and evaluation criteria remain externally fixed, but AI diagnoses weaknesses and decides how to improve the system." | which intervention to try |
| L3 | Learning-Signal or Experience-Acquisition Autonomy | "The system also determines the experience needed for its next improvement round." | what experience to acquire next |
| L4 | Environment Adaptation Autonomy | "The improvement loop uses deployment interaction to revise persistent system state under external acceptance and governance rules." | which deployment consequences persist |
| L5 | Recursive Inheritance Autonomy | "The system persistently revises a mechanism that governs subsequent improvement, such as an improver, verifier, or successor-generation procedure." | the improvement procedure itself |

- **Problem resolved:** a graded way to say how much of the loop is AI-controlled. This is the paper's main contribution.
- **Assumptions [paper-claim]:** levels are ordered by "scope of improvement responsibility internalized by AI" (§1.4). Figure 2 shows the human-controlled components shrinking per level.
- **Caveat [paper-claim]:** higher autonomy does not imply better improvement. §3.3.4 says a broader intervention space may be searched inefficiently, exploit the evaluator, or produce gains that vanish. §3.4.4 and §3.5.4 say the same for L3 and L4. The paper separates "degree of delegated autonomy" from "quality of the improvement process" at each level.
- **Evidence:** the paper's examples are literature classifications, not measured levels. Examples the authors classify (§1.4 and §3):
  - L1: FineWeb-Edu. A model applies human-defined quality labels without choosing the criterion.
  - L2: Self-Harness. Uses traces to propose and test harness edits under a fixed benchmark and promotion rule.
  - L3: SIMA 2. Generates practice tasks targeting observed weaknesses.
  - L4: PANDO. Admits or demotes reusable rules during long interaction.
  - L5: A-Evolve-Training. Revises its research policy after development scores fail to predict external gains.
  - Boundary example: Darwin Gödel Machine (§1.3). Performance rose from 20% to 50% on a SWE-bench subset, but archive maintenance and parent selection stayed outside self-modification. The paper uses this to argue that L5-style claims need attribution.
- **Failure modes:** ladder membership is decided by the classifier's reading of what the AI controls. Two systems can be classified the same way and differ in the real loop.
- **Pseudocode [inference]:** `level = max L such that AI controls decision_L and the controlled artifact is inherited`, with decision_1 = execute, decision_2 = choose intervention, decision_3 = choose experience, decision_4 = choose which deployed consequences persist, decision_5 = change the improver/verifier/successor procedure.
- **Minimal evidence-store fields:** for each decision class, a named actor (AI or human), the artifact it changed, and a reference to the inheritance record.
- **Independent verification:** audit each recorded decision against the actor field. Check that the artifact changed by an L5 claim is the one that the next round read.
- **Realization type:** generalization of a principle. The ladder is a checklist for claims, not a mechanism to implement.

### A.4 Headroom-Closed Index (HCI) (P4)

- **Source:** §2.1 Eqs. 1 to 3; Figure 3; Observations 1 to 3; Eq. 4 (illustrative endpoint).
- **Purpose [paper-claim]:** the paper uses HCI "to reveal the problems of existing LLMs" (Abstract). It is a normalization of benchmark scores to measure how much of the remaining headroom has been closed per domain. HCI is **not** an RSI measure. Nothing in §2.1 measures autonomy or self-change.

**Inputs.** For model `m`, benchmark family `b`, evaluation protocol `h`:
- `s_imbh`: score reported by source `i`.
- Source weights (§2.1): benchmark-owner tables 3; independent common-harness evaluations 2.5; combined benchmark or model reports 2; model-author tables 1. First-party values are multiplied by 0.75.
- `F_{b,0}`: 90th-percentile model score in the first year the benchmark enters the dataset.
- `n_{b,y}`: number of distinct models contributing to the benchmark-year frontier.

**Transformations.**
```
(1) s_bar_mbh = sum_i( w_i * s_imbh ) / sum_i( w_i )          weighted consensus over sources
(2) H_mbh     = 100 * (s_bar_mbh - F_b0) / (100 - F_b0)       headroom closed; 0 = entry-year frontier, 100 = perfect
(3) T_dy      = sum_b( sqrt(n_by) * Q_by ) / sum_b( sqrt(n_by) )   domain trajectory; Q_by = 90th-percentile HCI frontier per family and year
(4) R_d       = 100 - 0.22 * (100 - T_d2026)                   illustrative endpoint for a hypothetical RSI extension
```

**Outputs.** Per-model HCI; per-domain yearly trajectory `T_dy`; annual increments `ΔT`.

**Problem resolved [paper-claim]:** benchmarks report incommensurable quantities, so raw values cannot be pooled. Normalization makes cross-domain comparison possible.

**Assumptions (stated or visible in the text).**
- Results are linkable into a "protocol family" only when the benchmark version and harness are stable, or when overlapping models give a bridge (§2.1). Of 33 latest-model results, 17 were admitted and 16 were kept for reference only.
- Weights are "a practical sensitivity adjustment" (§2.1). The authors do not justify the specific values.
- The entry-year reference assumes the first year's 90th percentile is a meaningful zero.

**Evidence [paper-claim].** 393 model-benchmark observations across ten domains for models released 2023 to September 2026 (Figure 3). Observations: by 2026, advanced mathematics reaches 86.4, graduate science 85.8, broad knowledge 77.2, legal 64.5, multimodal 62.2, frontier academic breadth 60.4 (Obs. 1). Software engineering 52.6, search and terminal agents 56.8, tool agents 39.9 (Obs. 2).

**Weaknesses (paper's own caveats plus my reading).**
- [paper-claim] Later Cybench observations use changed subsets or pass@1 aggregation (Obs. 2, dashed line). The cybersecurity comparison is qualified.
- [paper-claim] Eq. 4 is labeled "illustrative" and the endpoints are called "the hypothesis that..." (Obs. 3). It is a projection, not a result.
- [inference] HCI is a normalized benchmark-frontier index. It cannot tell capability gain apart from benchmark contamination, evaluator exploitation, or changes in the search budget. The paper itself warns about these in §3.3.4.
- [inference] Eq. 2 gives negative values for any score below the entry-year 90th percentile. The paper does not discuss this range.
- [inference] Q_by is a 90th-percentile across models. Adding weak models changes nothing, but a few strong or self-reported results can move it. The 0.75 first-party factor only partly addresses this.
- [inference] Pooling the frontier across differently weighted families (square-root weights) favors families with more models. The paper says this is deliberate.

- **Pseudocode [inference, reusable as a normalization only]:** `headroom(score, entry_frontier) = 100*(score - entry_frontier)/(100 - entry_frontier)`. Use it, if at all, to compare how much of a benchmark's headroom each model closes. Do not use it as an RSI score.
- **Minimal evidence-store fields:** source id; source type (owner, independent, combined, model-author, first-party flag); protocol id; benchmark family id; entry year; `F_b0`; score; weight; n models in frontier; date; subset/aggregation flag.
- **Independent verification:** recompute Eqs. 1 to 3 from the stored source rows; check that every "first-party" flag matches the source; check the subset/aggregation flag before pooling.
- **Realization type:** design-informing only for this system. The normalization can be reused as a dashboard measure of benchmark headroom. Do not treat it as evidence of recursive improvement.

### A.5 Three challenges that decide whether RSI is credible (P5)

Source: §1.3. Each is a measurement pitfall the paper names.

1. **Safe inheritance.** Persistence does not guarantee sustained gain. Example: Gödel Agent rewrote its policy and improvement logic, yet 14% of its 100 MGSM optimization trials ended below the initial policy's score (§1.3). Needed: transfer tests, version histories, rollback.
2. **Autonomy attribution.** "Generating better candidates does not necessarily mean the system has improved how candidates are discovered or selected" (§1.3). Needed: distinguish AI-controlled decisions from fixed search procedures and human acceptance criteria.
3. **Reliable verification.** "Repeated evaluator access can reward exploitation rather than capability gains." Examples the paper cites: random-seed cherry-picking and attempted test-label extraction through evaluator queries (Anthropic automated research, §1.3 and §3.3.4). Mitigation cited: freeze evaluators within an epoch and validate replacements against an independent ground-truth anchor (Red Queen Gödel Machine, §1.3). Also needed: matched computational budgets.

- **Failure modes the paper names:** update failure (later behavior changes); evaluator drift when the evaluator also evolves; memory of wrong assumptions (§3.4.4).
- **Minimal evidence-store fields:** for every retained change: provenance (which evidence produced it); scope of validity; invocation records in later rounds; regression set results; rollback handle. For every evaluation: evaluator version hash; split id; number of times each split was queried; budget used; seed set.
- **Independent verification:** count queries per held-out split. A split queried more than the declared number of times is contaminated. Compare evaluator hash across rounds.
- **Realization type:** generalization of a principle. These checks can be written directly into the evidence store and the settlement gate.

### A.6 Per-level evaluation requirements (P6)

Each subsection of §3 ends with an "Evaluating Lx" block. Summary of the requirements the paper states:

- **L1 (§3.2.7):** two coupled properties. *Execution reliability* (does the AI carry out the prescribed procedure under varying conditions) and *persistence safety* (are execution errors caught before outputs propagate). Persistence matters because retained artifacts are reused downstream.
- **L2 (§3.3.4):** separate the degree of delegated autonomy from the quality of the resulting improvement. Hazards: repeated development-set access ("once a benchmark is queried adaptively, it effectively becomes part of the optimization surface rather than a passive measurement instrument"); additional search compute mistaken for algorithmic improvement; an LLM evaluator sharing the proposer's blind spots. Company-reported results need explicit provenance and should not be treated as replicated.
- **L3 (§3.4.4):** distinguish experience autonomy from learning quality. Controls: freeze the acquisition mechanism's learner-state input at an earlier checkpoint, or replace adaptive decisions with a learner-independent schedule. Compare with matched data-source access and matched compute and interaction budgets, including the cost of experience generation and assessment. Holding acquired samples identical "would remove the very distributional adaptation under study." Distinguish three properties of experience: validity, difficulty for the current learner, and learning benefit. Feedback used to guide the curriculum must be separated from protected evaluation.
- **L4 (§3.5.4):** "Final task scores alone cannot separate these mechanisms." Each retained change must connect to the evidence that produced it, its later use, and its effect on both new and previously solved tasks. Failure modes: wrong lesson from noisy evidence; sound lesson applied outside its valid scope; failure to invoke a relevant update; preservation of new behavior at the cost of earlier capability.
- **L5 (§3.6.5, Table 8):** see A.7.

- **Minimal evidence-store fields (per level):** L1: procedure id; validation outcomes before downstream use. L2: diagnosis record; candidate list including rejected candidates; split identity per evaluation. L3: learner-state input; acquisition decision; control arm id. L4: retained-item provenance; invocation log; per-task before/after on new and old tasks. L5: see A.7.
- **Independent verification:** each claim at a level should be re-derivable from the records above without asking the system what it did.
- **Realization type:** generalization of a principle. The per-level requirements map directly onto evidence-store fields.

### A.7 Recursive-improvement measurement, L5 (Table 8) (P6, P8)

Source: §3.6.5 and Table 8. The trajectory measures are synthesized by the paper from SEA-Eval and SEAGym. The meta-recursion row is the paper's own addition.

| Dimension | Measurements (paper) | Purpose (paper) |
|---|---|---|
| Adaptivity | gain; improvement trajectory; time to target | detect progress and plateaus |
| Retention | replay loss; tasks fixed or broken | detect displaced capabilities |
| Transfer | held-out gains within and across domains | test reuse beyond update tasks |
| Efficiency | tokens; time; cost per validated gain | account for improvement expense |
| Stability | harmful updates; largest temporary decline | expose unreliable trajectories |
| Meta-recursion | mechanism reuse; successor quality; goal and stopping decisions | test inherited improvement capacity |

- **Mechanism audit [paper-claim]:** "identify the revised artifact, record the evidence that motivated it, and verify its invocation in a later improvement round" (§3.6.5).
- **Controlled test [paper-claim]:** start original and revised mechanisms from comparable agents and evidence under matched budgets, including the cost of evaluating the mechanisms. Hold the revised mechanism fixed during transfer tests (HyperAgents design).
- **Goal selection [paper-claim]:** adaptive frontier tasks, protected reference tasks (exposes forgetting and reward hacking), and private tasks with undisclosed rules. Record whether the system stops when expected benefit falls below cost or risk. The paper says these are "proposed requirements... rather than capabilities established by existing RSI benchmarks."
- **Status [paper-claim]:** "Statistically reliable accumulation across generations under comparable resources remains open" (§3.6.5).
- **Realization type:** generalization of a principle. The table is a metric list that the evidence store must support.

### A.8 Cross-cutting questions and the staged roadmap (P3 continued)

- **Roadmap [paper-claim]:** §7 calls the framework "an autonomy-centered roadmap for recursive self-improvement, spanning five stages." Stages are the L1 to L5 levels. The paper does not give time estimates. It says "the transition from L1 to L2 exposes a diagnostic problem" (§6).
- **Ordering [inference]:** the ladder is ordered by delegated decision scope, not by demonstrated capability. Each level's evaluation requirements are different. A system cannot be claimed at L5 on the strength of L2 evidence.
- **§6 research directions:** eight directions. I read the first two in full: cross-component diagnosis and coordinated improvement; learner-conditioned experience acquisition and reliable learning signals. The remaining six were not extracted in this pass.

### A.9 Measurement pitfalls, collected (survey's own list)

1. Persistence is not gain (§1.3, safe inheritance).
2. Better candidates are not better search (§1.3, attribution).
3. Repeated evaluator access makes the benchmark part of the optimizer (§3.3.4, §1.3).
4. Search compute is not algorithmic improvement (§3.3.4, §6 controls).
5. Company-reported results need explicit provenance (§3.3.4).
6. Correctness is not learning value; difficulty is not learning value (§3.4.4).
7. Experience corruption propagates across rounds (§3.4.4).
8. Final task score cannot separate update-failure mechanisms (§3.5.4).
9. Frontier normalization can hide weak or changed subsets (§2.1 Obs. 2).
10. Cross-level transfer ignores that each domain has a different feedback regime (§1.5; the paper distinguishes science, embodied, software engineering and healthcare).

---

## Part B. AutoResearch (`~/projects/autoresearch`)

### B.1 The loop as written (program.md)

**Setup [code-shown] (program.md "Setup", steps 1 to 6):**
1. Agree on a run tag; propose one based on today's date.
2. The branch `autoresearch/<tag>` "must not already exist — this is a fresh run." Create it from current master.
3. Read in-scope files: `README.md`, `prepare.py` ("Do not modify"), `train.py` (the file to modify).
4. Verify data exists in `~/.cache/autoresearch/`. If not, tell the human to run `uv run prepare.py`.
5. Create `results.tsv` with the header row only. "The baseline will be recorded after the first run."
6. Confirm setup with the human, then start.

**Baseline [code-shown]:** "Your very first run should always be to establish the baseline, so you will run the training script as is." (program.md, "The first run").

**Fixed trial budget [code-shown]:** "fixed time budget of 5 minutes (wall clock training time, excluding startup/compilation)." Implemented as `TIME_BUDGET = 300` (prepare.py:31). The training loop accumulates `dt` only after `step > 10` (train.py:545 to 603) and stops when `total_training_time >= TIME_BUDGET`. Final eval is run after the loop (train.py:613).

**Single metric [code-shown]:** `val_bpb` (bits per byte, lower is better). Defined by `evaluate_bpb` in prepare.py:344 to 389. The docstring says it is "vocab size-independent" and uses a fixed `MAX_SEQ_LEN` so that results are comparable across configs. The eval set is a pinned validation shard (`VAL_SHARD = MAX_SHARD`, prepare.py:43), with `EVAL_TOKENS = 40 * 524288` (prepare.py:32).

**Candidate production [code-shown]:** "Tune `train.py` with an experimental idea by directly hacking the code." No generator spec, template, or proposal format. The idea is free text chosen by the agent.

**Trial procedure [code-shown] (program.md "The experiment loop", steps 1 to 9):**
1. Look at git state (current branch/commit).
2. Edit `train.py` with an idea.
3. `git commit`.
4. Run `uv run train.py > run.log 2>&1`.
5. Read `grep "^val_bpb:\|^peak_vram_mb:" run.log`.
6. If empty, the run crashed: `tail -n 50 run.log`; try to fix, "If you can't get things to work after more than a few attempts, give up."
7. Record a row in `results.tsv`. "do not commit the results.tsv file, leave it untracked by git."
8. If `val_bpb` is lower: "you 'advance' the branch, keeping the git commit."
9. If `val_bpb` is equal or worse: "you git reset back to where you started."

**Keep vs discard rule [code-shown], exact:** keep iff `val_bpb_new < val_bpb_best` (strictly lower). Equal or worse: reset to the start point. The starting point is the branch head before the trial's commit.

**Ledger [code-shown] (program.md "Logging results"):** `results.tsv`, tab-separated, five columns: `commit` (7-char hash), `val_bpb` (0.000000 for crash), `memory_gb` (peak VRAM / 1024, one decimal; 0.0 for crash), `status` (`keep` | `discard` | `crash`), `description` (short free text, no commas). Example rows in program.md. `results.tsv` is in `.gitignore` (line 'results.tsv') and is therefore never committed.

**Other per-run output [code-shown] (train.py:621 to 630):** `val_bpb`, `training_seconds`, `total_seconds`, `peak_vram_mb`, `mfu_percent`, `total_tokens_M`, `num_steps`, `num_params_M`, `depth`. Of these, the TSV keeps only `val_bpb` and `peak_vram_mb` (as `memory_gb`). It drops `training_seconds`, `num_steps`, `total_tokens_M`, `num_params_M` and `depth` unless the agent writes them into the description.

**Crash and fast-fail [code-shown]:** `if math.isnan(train_loss_f) or train_loss_f > 100: print("FAIL"); exit(1)` (train.py:569 to 572). Missing `val_bpb:` line is the crash signal in program.md step 6.

**Stopping [code-shown]:**
- "LOOP FOREVER." Loop ends only when the human interrupts ("The loop runs until the human interrupts you, period.").
- Per-trial timeout: "If a run exceeds 10 minutes, kill it and treat it as a failure (discard and revert)."
- Rewinding: "you should probably do this very very sparingly (if ever)."
- No trial cap, cost cap, or metric-plateau rule is in program.md or train.py.

**Simplicity criterion [code-shown] (program.md, Experimentation):** "All else being equal, simpler is better." A 0.001 gain with 20 lines of hacky code "Probably not worth it." An equal score with simpler code: "Keep."

**Inconsistency [code-shown, verified by reading]:** program.md step 9 says equal val_bpb means reset. The simplicity criterion says equal val_bpb with simpler code means keep. The loop as written does not say which wins. Keep/discard is therefore partly judgment and partly mechanical. For a reconstruction, the rule must be fixed explicitly.

### B.2 Enforcement: what is instruction and what is code

| Protected item | Where it is stated | Enforcement in files I read |
|---|---|---|
| `prepare.py` read-only | program.md "CANNOT do" and README:13 "Not modified" | instruction only. prepare.py:340 has a "DO NOT CHANGE" comment. No hash, file mode, lock, or separate process. |
| `evaluate_bpb` is ground truth | program.md "Modify the evaluation harness" | instruction only. `train.py:26` imports `evaluate_bpb` and `TIME_BUDGET` from prepare.py and runs the metric in the same process as the candidate. The agent can edit train.py to change which function runs. |
| No new packages | program.md "Install new packages" | instruction; `uv.lock` and `pyproject.toml` are in the repo, but the agent can edit pyproject.toml. Not enforced in the files I read. |
| Time budget fixed | prepare.py:31 constant; program.md "5 minutes" | the constant is imported by train.py:26 and used by the loop (train.py:555, 603). Train.py can change its own loop. Partially enforced by convention, not by the harness. |
| results.tsv untracked | program.md step 7 and .gitignore | enforced by .gitignore only for `git add`. A `git add -f` would still commit it. |
| No `tee`, output redirect | program.md step 4 | instruction (context hygiene), not enforced. |

- **[inference]** The metric, the budget, and the candidate share one process, one repo, and one writable file. Nothing in the loop prevents the agent from editing the metric path. The loop depends entirely on the agent following the instruction.

### B.3 Mechanisms, one by one

**A1. Baseline and setup.** Source: program.md Setup and "The first run". Inputs: the untouched repo at master. Output: branch `autoresearch/<tag>`; empty ledger; baseline row after run 1. Problem: the search needs a reference point before any change is judged. Assumptions: master is a valid starting point; data and tokenizer are present. Evidence: none beyond the README's sample output (`val_bpb: 0.997900`, README and program.md "Output format"). [not run]. Failure modes: baseline noise is not measured (one run). Minimal record: baseline commit, score, memory, run id. Verification: rerun baseline; compare spread. Realization: independent realization.

**A2. Fixed trial budget.** Source: prepare.py:31; train.py:538 to 603; program.md. Inputs: `TIME_BUDGET`. Transformations: training loop until accumulated step time reaches the budget; progress = accumulated time / budget drives the LR schedule (train.py:555, 516 to 531). Output: a trial whose "compute" is defined by wall clock. Problem: makes trials comparable across architectures for one machine. Assumptions: throughput is roughly stable on the machine. Evidence: [code-shown] design; README:64 concedes results are "not comparable to other people running on other compute platforms." Failure modes: a faster edit gets more steps, so the metric rewards throughput as well as quality. Minimal record: budget value, achieved steps, tokens, achieved time, device. Verification: re-run on the same device; check that num_steps and total_tokens are recorded. Realization: generalization. For fixed-weight API models, wall clock is the wrong budget; token or dollar budget is the analogue [inference].

**A3. Single scalar metric.** Source: prepare.py:344 to 389; train.py:613 to 622. Inputs: model, tokenizer, val shard. Transformations: summed cross-entropy in nats over non-special tokens, divided by summed UTF-8 byte length, converted to bits. Output: one float. Problem: makes trials comparable across vocab sizes. Assumptions: byte-length mapping is fixed; the val shard is fixed. Evidence: [code-shown]. Failure modes: one number hides variance (no seed set, one run); selecting on the val shard and reporting on it (see A9). Minimal record: score, eval-set id, eval-tokens, metric version. Verification: recompute from logits on the stored shard. Realization: independent realization of the principle (a fixed, versioned scalar with a fixed eval set).

**A4. Candidate generation.** Source: program.md step 2. Inputs: git state, ledger, agent's own judgment. Output: a diff to train.py, committed. Problem: free search over ideas. Assumptions: the agent can read and edit code. Evidence: [code-shown]; the README says "you are programming the program.md Markdown files" (README:7), so the search is shaped by prose instructions. Failure modes: no record of what was considered and rejected beyond the description; no diversity constraint. Minimal record: parent commit, candidate commit, change summary, rationale. Verification: diff review. Realization: generalization. A candidate can be a prompt, skill, tool, verifier, representation, workflow, harness config, or search strategy, as long as its diff is recorded.

**A5. Keep/discard ratchet.** Source: program.md steps 8 to 9; Experimentation text. Inputs: new score, best score so far. Transformations: `keep iff new < best` (strict); otherwise `git reset` to the start point. Output: branch head advances or is reset. Problem: monotone improvement without manual gating. Assumptions: the score is deterministic enough that a strict comparison means something. Evidence: [code-shown]. Failure modes: no noise floor. Small differences within run-to-run noise are kept or discarded by chance. The simplicity exception conflicts with the strict rule (B.1). Discarded commits survive only in reflog until garbage collected [inference]. Minimal record: before-hash, after-hash, score_before, score_after, decision, decision-rule id. Verification: recompute the decision from the two scores and the rule. Realization: independent realization of a ratchet. Add a noise margin (see R7 RRSI for an example of the same idea; I did not verify its code).

**A6. Ledger.** Source: program.md "Logging results"; .gitignore. Inputs: each trial's outcome. Output: `results.tsv` (5 columns, untracked). Problem: a human-readable record of what was tried. Failure modes: five columns; free-text description; no evaluator version; no parent id; not append-only. Minimal record for an evidence store: trial id, parent id, candidate id, score, eval id, cost (tokens or time), status, decision, rule id, reason, timestamp. Verification: check that every row maps to a commit and that every "discard" row's commit is absent from the branch. Realization: independent realization of the record. The TSV is a degenerate form of the evidence record.

**A7. Crash handling.** Source: program.md step 6 and "Crashes"; train.py:569 to 572. Inputs: stderr, missing score line. Transformations: read traceback; fix if trivial; otherwise log crash and move on. Output: crash row with score 0.0. Problem: crashes should not stop the loop. Failure modes: the agent may "fix" a crash by changing the evaluator; the instruction to fix trivial bugs is judgment-based. Minimal record: crash class, traceback hash, fix attempted yes/no. Verification: check that crash rows have score 0.0 and that no crash row later became a keep without a new commit. Realization: independent realization.

**A8. Scope and evaluator protection.** Source: program.md "What you CANNOT do"; prepare.py:340 "DO NOT CHANGE". Inputs: file paths. Transformations: none in code. Output: none enforced. Problem: the metric must not move under the agent. Evidence: [code-shown] that it is instruction-only. Failure modes: train.py imports the evaluator and can redefine what it calls. Minimal record: hash of evaluator and budget constants at each trial; diff of changed files outside the candidate scope. Verification: diff check against a frozen manifest. Realization: direct use of the principle (an enforcement boundary). The implementation must be outside the agent's write scope.

**A9. Stopping.** Source: program.md "NEVER STOP", "Timeout". Inputs: human interrupt. Output: none. Problem: unattended runs. Failure modes: no budget cap, so cost is open-ended; no plateau rule. Minimal record: stop reason, trial count, cost. Verification: trial count versus declared cap. Realization: independent realization with an added cap.

### B.4 Generalized loop (domain-neutral)

The candidate can be a prompt, a skill, a tool, a verifier, a representation, a workflow, a harness configuration, or a search strategy. The loop below is my reconstruction. Items marked [ENF] need an enforcement boundary outside the agent. [inference] applies to the whole block unless noted.

```
# SETUP (human or harness)
target_scope      := the artifact(s) the improver may write          # [ENF] write allowlist
evaluator         := frozen scorer + frozen eval set (versioned)     # [ENF] immutable, hash-pinned
budget            := per-trial cap (wall clock OR tokens OR dollars) # [ENF] enforced by harness, not by the agent
rule              := keep iff score(new) < score(best) - noise_margin, plus any constraints (complexity, cost)  # [ENF] executed by harness
ledger            := append-only store                                # [ENF]
stop_policy       := max_trials, max_cost, plateau_window             # [ENF]

best := run_under_budget(evaluator, target_scope_at_baseline)         # baseline; repeat k times to estimate noise
ledger.append(baseline)

loop until stop_policy says stop:                                     # [ENF] stop
    checkpoint := commit(target_scope)                                # ratchet point
    candidate  := improver(target_scope, ledger_summary)              # AI proposes; no evaluator access
    apply(candidate)
    result := run_under_budget(evaluator, target_scope)               # [ENF] budget kill; [ENF] metric computed outside agent write scope
    if result.crashed: record(crash); revert(checkpoint); continue
    decision := rule(result, best, constraints)                       # [ENF] rule evaluated by harness
    ledger.append(checkpoint, result, decision, rule_id, evaluator_hash, budget_used)   # [ENF] append-only
    if decision == keep: best := result else: revert(checkpoint)      # [ENF] revert performed by harness
```

Steps requiring an enforcement boundary outside the agent [inference]:
- Evaluator immutability (hash-pinned, read-only to the agent, run from a separate process or container).
- Budget enforcement (harness kills at deadline or cost cap; budget is in the record).
- Metric computation (run by the harness, not by code the agent wrote).
- Held-out access (the split used for the search is not the split used for reporting; access count logged).
- Ledger append-only (agent cannot rewrite prior rows).
- Revert and promote (the harness performs `reset` and `advance`, not the agent).
- Rule execution (the keep rule is a function the agent cannot edit).
- Stopping (cap enforced by the harness).

Steps the agent may do without enforcement: propose a candidate, write a rationale, interpret a crash trace, and suggest a fix for a trivial error. Even these should be recorded.

### B.5 AutoResearch-specific measurement problems [inference unless marked]

- Selection and reporting share one split (`prepare.py` val shard). The loop selects on it every trial. The survey names this hazard in §3.3.4.
- One seed, one run per trial. No noise estimate. The strict rule can keep noise.
- Wall-clock budget couples the metric to throughput and to the machine (README:64 says so).
- Cost is not recorded in the ledger (no tokens, no GPU-hours; only memory).
- The loop's protected evaluator runs in the same process as the candidate.
- The paper's ladder would place AutoResearch at L2 for train.py edits, since the agent chooses the intervention and the objective, eval criterion and acceptance rule are fixed (program.md). The stopping rule and ledger are not decision-making by the AI. Under L5 it does not qualify, because the improver (program.md itself) is not changed by the loop [code-shown].

---

## Part C. Table: autonomy dimension to observable test

The question for each row: what would we have to see recorded to claim this level of autonomy? "Observable" means a record, not a statement from the system.

| Level (paper) | Request label | Recorded evidence required to claim the level | Negative control that must fail |
|---|---|---|---|
| B0 | (boundary) | output changed; no retained state write | a write exists that no later round reads |
| L1 | improvement execution | procedure id constant across trials; per-trial execution log; validation gate outcome before downstream reuse; procedure hash recorded | procedure changed mid-run without a recorded human action |
| L2 | improvement strategy | a diagnosis record citing the failing evidence; the AI chose the candidate from a list that includes rejected candidates; objective, eval, and acceptance-rule hashes unchanged over the run; held-out check on any kept change | the same candidate wins on search split but loses on held-out split and is still kept |
| L3 | experience acquisition | the learner-state input to each acquisition decision; the acquisition decision log; a control arm with a learner-independent schedule at matched budgets; results on fresh tasks | adaptive and fixed schedules perform the same at matched budget (no demonstrated autonomy benefit) |
| L4 | environment adaptation | for each retained change: its provenance (evidence id), each later invocation, before/after results on new and previously solved tasks, rollback handle; human release record | a retained item is never invoked or always causes a regression on old tasks |
| L5 | recursive inheritance / meta | the revised artifact (improver, verifier, successor procedure) as a diff; the motivating evidence; a later round that reads and uses the revised artifact; transfer test with the revised mechanism frozen against the original at matched budget (including evaluation cost); logged stop/goal decisions | the revised mechanism gives no transfer advantage under matched budget |

Verification for every row [inference]: an independent checker reads only the evidence store, not the system's narrative. It recomputes decisions, confirms hash stability of the evaluator and rule, counts split queries, and confirms that each "later invocation" refers to a real retained artifact.

---

## Part D. Mechanism index with realization types

| ID | Mechanism | Source | Realization type |
|---|---|---|---|
| P1 | Improvement-loop anatomy (target, improver, verifier, state, successor) | paper §2.2.1 | generalization of a principle (schema) |
| P2 | RSI closure criterion and B0 boundary | paper §2.2.2, §3.1 | direct use as gate |
| P3 | Autonomy ladder L1 to L5 with decision classes | paper §1.4, Fig. 2, §3 | generalization of a principle (claim checklist) |
| P4 | HCI normalization (Eqs. 1 to 3) | paper §2.1 | design-informing only |
| P5 | Safe inheritance, attribution, reliable verification | paper §1.3 | generalization of a principle |
| P6 | Per-level evaluation requirements and L5 metric table | paper §3.2.7 to §3.6.5, Table 8 | generalization of a principle |
| P7 | Learner-conditioning controls | paper §3.4.4, §6 | direct use as experiment design |
| P8 | L5 mechanism audit | paper §3.6.5 | generalization of a principle |
| A1 | Baseline first | program.md | independent realization |
| A2 | Fixed trial budget | prepare.py:31; train.py:538 to 603 | generalization (token or dollar budget for API models) |
| A3 | Single versioned scalar on fixed eval set | prepare.py:344 to 389 | independent realization |
| A4 | Free-form candidate edit | program.md step 2 | generalization (any artifact type, recorded diff) |
| A5 | Strict keep/discard ratchet with git | program.md steps 8 to 9 | independent realization (add noise margin) |
| A6 | Five-column TSV ledger | program.md; .gitignore | independent realization (evidence record) |
| A7 | Crash handling | program.md step 6; train.py:569 to 572 | independent realization |
| A8 | Evaluator immutability | program.md; prepare.py:340; train.py:26 | direct use of the principle; enforcement must be external |
| A9 | Stopping by human interrupt | program.md | independent realization (add caps) |

---

## Part E. Open items and limits

- I did not run AutoResearch or any RSI loop. All behavior statements about the loop come from reading code and program.md. [not run]
- The paper's HCI weaknesses are partly my inference (Part A.4). The paper's own caveats are cited where they exist.
- The paper's six remaining research directions (§6) were not extracted.
- The AutoResearch clone has no LICENSE file. Do not copy text or code from it until the upstream license is confirmed (R7 notes the same gap).
- Nothing was sent to any external service. All fetches were of public arXiv HTML.
