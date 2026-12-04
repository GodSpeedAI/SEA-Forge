# M2: Mechanism extraction, Harness² and Self-HPO

- Date (UTC): 2026-12-04 16:02 (from `date -u`)
- Scope: arXiv 2610.14224 (Harness², Google / Northwestern) and arXiv 2610.22791 plus `MSR-Orchard/Self-HPO` README (Microsoft Research)
- Method: arXiv HTML fetched in the sandbox and read for method, analysis, appendix and ablation sections. The Self-HPO README was read. No code was cloned and no run was reproduced. Verification of existence was taken from R7 and not repeated.
- Labels: **[D]** demonstrated in the paper (setting and numbers given). **[C]** claimed by the paper without a demonstrated number here. **[I]** my inference.
- Section numbers refer to the arXiv HTML. Table and Figure numbers are as printed in the paper.

---

## Part A. Harness² (arXiv 2610.14224)

### Framing: what the paper is about

The paper separates two things that most harness-optimization work merges:

- **Task-level adaptation**: refine the execution harness for the current task.
- **Harnessing-level adaptation**: update the *improvement* procedure (here, a library of adopted harnesses and lessons) that guides every later refinement.

The model is fixed. Weights never change. Ground-truth answers and labelled validation feedback are absent during the stream (§2.1, "We study harness evolution over a stream of N open-world tasks ... without ground-truth answers or labeled validation feedback"). The paper's stated gap is that existing recursive-improvement work either fixes the improvement procedure and edits only the execution harness, or depends on verifiers (Abstract; Appendix A, Table 4).

The execution harness is K=8 editable file components: system prompt, guardrails, memory, skills, tool guidance, scripts, subagents, middleware plugin (§2.1; Table 5, App. D.3).

### H2-M1. Two nested recursions with a frozen improvement procedure

- **Source:** §2.1 (definition box), Eq. 1 (task step returns `H'`, `e'`, `ξ` given `R_t` fixed), Eq. 4 (`R_{t+1} = Update(R_t, H*_t, D_t)`), §2.3.
- **Essential mechanism:** Task step `Φ(q_t, H, E; R_t)` is run with improvement harness `R_t` held constant for the duration of the task. After the task, `R` is updated from the adopted harness and the full improvement record `D_t`. The next task starts again from the common base `H_0`, and `R_{t+1}` guides its proposals.
- **Inputs → transforms → outputs:** task q_t, base harness H_0, library R_t → refined harness H'_t + execution record + step record ξ → updated library R_{t+1}.
- **Problem resolved:** a per-task refinement loop with no memory discards what it learned. A global loop over the library without per-task execution evidence has nothing new to learn from.
- **Assumptions:** the improvement record `D_t` includes reference executions, candidate probes, and composition decisions (§2.3). Lessons are kept only when supported by execution contrasts.
- **Evidence [D]:** Figure 7 (left). Refining the base harness directly, without library, probes or reference executions, drops Code from 73.4 to 63.2 and Web from 69.9 to 65.0 (Gemini 3.5 Flash, OpenCode). A library built at k=1 restores base. A library built at k=5 gives +0.9, +4.4, +5.1 on Code, Web, Office. Figure 7 (right): a JobBench-derived library improves one-step WorkBuddy-Bench by +0.6, +0.5, +2.9.
- **Limitations [D/C]:** the library transfer test is retrospective (App. E.2 "offline reuse analysis rather than an estimate of online gains"). Leave-one-out re-run goes 77.5→79.4 on WorkBuddy and 36.0→37.7 on JobBench, and the paper notes "repeated execution may also contribute".
- **Pseudocode / state sketch:**
  ```
  for task q_t in stream:                # labels never shown
      H_t', e_t', xi_t = Phi(q_t, H_0, E; R_t)   # R_t frozen during task
      deliver e_t'
      lessons = Reflect(D_t)             # D_t = refs, candidates, probes, decisions
      R_{t+1} = Update(R_t, H_t*, D_t)   # keep only if contrast-supported
  ```
- **Dependence on weights:** none. Model weights, stage instructions and decision rule stay fixed (§2.3, last paragraph). Works with API models; the paper's editor is an API model run as an agent session.
- **Minimal record fields for an existing evidence/case store:** task id, base-harness id, step id, reference-execution id, candidate-harness ids, probe-execution ids, composition decision, adopted-harness id (or none), lesson text, lesson-to-contrast evidence pointers, library-entry id, library version at time of use.
- **Independent verification:** compare outcomes with R_t frozen vs with R_t updated, on held-out tasks drawn from the same domain, scored by a grader the improver never sees. The paper's own grader is external to the improver (App. D.2 guard, see H2-M5).
- **Realization type:** independent realization of the two-level principle, using existing case-store records as `D_t`.

### H2-M2. Contrastive Propose–Probe–Compose step

- **Source:** §2.2.1, Eq. 1, Figure 3, Appendix H (Editor and Composer prompts).
- **Essential mechanism:**
  1. **Propose.** Draw one reference execution `e0` of the current harness on the task. From `e0`, the current harness, earlier history and the library, produce two candidate harnesses by editing the component files: an **invariant** candidate (agentic weaknesses: planning, tool use, context, delegation) and a **domain-specific** candidate (knowledge, procedures, constraints of this domain). Each candidate is an executable harness, not a text suggestion.
  2. **Probe.** Run each candidate on the *same task* under *matched* model and environment settings. Compare its trajectory and deliverable with the reference. The output is a **behavioral contrast**: the targeted deficiency was mitigated, left unchanged, or regressed.
  3. **Compose.** Read the reference, the candidates, their diffs against the current harness, and all execution evidence. Choose one of: merge supported edits across candidates, revise conflicting edits, adopt one candidate whole, or KEEP_BASE. Each choice must cite an observed moment, "rather than a presumed score gain" (§2.2.1). The composed harness is then executed (`e'`) and the decisions are recorded in `ξ`.
- **Inputs → transforms → outputs:** (q, H, E, R) → (e0, {H_inv, H_dom}, {e_inv, e_dom}) → contrasts + decisions → H', e', ξ.
- **Problem resolved:** no verifier means no direct gradient or accept/reject signal. The probe substitutes a within-task *comparison against a reference run*, which avoids needing an absolute correctness judgment.
- **Assumptions [D/C]:** candidates are sampled separately under matched configs. The paper says this "establishes no correctness" (§2.2.1, "inform subsequent composition rather than verify task correctness, as execution stochasticity and shared model biases limit the reliability of the evidence").
- **Evidence [D]:** Table 3 ablation (WorkBuddy-Bench average over three domains; JobBench; Gemini 3.5 Flash, OpenCode, k=1):
  - w/o library: −3.1 WorkBuddy, −1.8 JobBench.
  - w/o scoping (generic editors instead of invariant/domain): −2.9, −3.7.
  - w/o composition (probe both, then return the better-supported one): −1.6, −1.9.
  All three components contribute. Single-seed ablation at k=1; no interval is given for the ablation deltas.
- **Limitations [D]:** one rollout per candidate. The Composer prompt itself says "Each candidate has ONE rollout, so a single good or bad outcome is weak evidence either way" (App. H). Failure analysis (App. E.6) reports nine regressions; "selection can prefer a weaker candidate" (WB-code: 55 chosen over 95).
- **Pseudocode:**
  ```
  def contrastive_step(q, H, E, R):
      e0 = run(H, q)                                  # reference, behaviour not correctness
      C = {inv: propose(q,H,e0,E,R), dom: propose(q,H,e0,E,R)}   # edited component files
      P = {c: run(C[c], q) for c in C}                # probe: same task, matched config
      H2 = compose(q, H, e0, C, P, E, R)              # merge | revise | adopt one | KEEP_BASE
      e2 = run(H2, q)
      return H2, e2, {refs:e0, cands:C, probes:P, decisions:...}
  ```
- **Dependence on weights:** none. The probe is an execution of the same frozen model with a different harness.
- **Minimal record fields:** reference execution id; candidate ids with scope (invariant or domain); per-candidate probe execution ids; contrast label per targeted deficiency (mitigated, unchanged, regressed, plus "deliverable produced y/n"); composition action; cited trajectory moment; uncertainty note; adopted-harness id.
- **Independent verification:** run the adopted harness against a held-out grader on tasks the improver never saw. Probes are not the measurement (see the closing note).
- **Realization type:** independent realization. The probe-compose pattern is the main thing to reproduce, and it works with API models directly.

### H2-M3. Parallel vs sequential recursion with blind final selection

- **Source:** §2.2.2, Eq. 2 (parallel composition), Eq. 3 (sequential chaining), "Final Selection", Figures 4 and 5, Figure 6.
- **Essential mechanism:**
  - **Parallel** (`k` independent compositions): collect `k` reference executions, then `k` invariant and `k` domain candidates. Each of `k` composition sessions gets the full pool and produces its own successor `H'_j`, which is then executed. A selector then picks one deliverable. The paper says `k` controls *width* of one population update, not depth. Follows the RSA aggregation idea, applied to executable harnesses.
  - **Sequential** (`k` chained steps): `H^(r) = Φ(q, H^(r-1), E^(r-1))`. Each step sees the accumulated execution history, so it can revise or correct earlier edits. Follows iterative self-refinement (Madaan et al., cited).
  - **Final selection** (`k>1`): an agentic selector compares *anonymized deliverables* with the request and source materials. It returns an existing output and never sees the originating harness. "Selection adds no harness revision."
- **Inputs → transforms → outputs:** budget k → k composed harnesses (parallel) or a chain of k harnesses (sequential) → selected deliverable and its harness `H*_t` (starred to mean "adopted", "rather than verified optimality").
- **Problem resolved:** more test-time exploration alone does not help. The paper contrasts this with Harness Scaling and ReasoningBank, which show smaller or erratic gains as `k` rises (Figure 5 text).
- **When each helps [D]:**
  - Figure 5 (Gemini 3.5 Flash, WB-code and WB-office): both forms improve monotonically for k=1 to 5. Parallel goes 76.5→80.8 on Code and 79.5→83.4 on Office.
  - Sequential is higher on Code at k=2. Parallel finishes higher at k=5 on both domains.
  - At k=2, both forms beat every plotted baseline at k=5.
  - Figure 6 (compute): on JobBench k=1→5 moves gains over base from 4.5 to 7.5. On WorkBuddy, 5.1 to 8.4. Both Harness² configurations lie on the empirical Pareto frontier of performance against total tokens, which include improvement cost. Meta-Harness costs more at k=5 for lower score.
- **Limitations [D/C]:** the paper "characterize[s] this trade-off over a bounded range of budgets rather than establishing a universally optimal allocation" (App. F). Latency depends on concurrency (§4). Selection error is a listed failure mode (E.6).
- **Pseudocode:**
  ```
  parallel(k):  B = [run(H, q) for _ in k];  P = pool(propose+probe, k per scope)
                H_j = [compose_j(q,H,B,P,R) for j in 1..k];  pick = select(deliverables)
  sequential(k): H = H0; E = base_runs
                 for r in 1..k: H, e, xi = contrastive_step(q, H, E, R); E += xi
  ```
- **Dependence on weights:** none. Selection uses an LLM judge over deliverables and source material. The paper's selector and editor are fixed API models.
- **Minimal record fields:** budget k, form (parallel or sequential), the k candidate ids, the selector's input set (deliverable ids only), selected deliverable id, and the record that the selector saw no originating-harness metadata.
- **Independent verification:** vary k on held-out tasks, with the selected output scored by an external grader. Compare parallel vs sequential at matched total token budget (see Part C).
- **Realization type:** independent realization; the choice between forms is a budget decision and can be reproduced directly.

### H2-M4. Improvement library with evidence-gated retention

- **Source:** §2.3, Eq. 4, App. D.2 ("Library"), App. E.2 (provenance and reuse), App. G (future directions on managing the library).
- **Essential mechanism:** after each task, reflection reads the full record `D_t`. It extracts lessons about "which changes addressed the observed deficiencies, under what conditions, and with what consequences." **Lessons are retained only when supported by execution contrasts.** "When evidence is insufficient, reflection adds no new experience entry." An entry is the full adopted tree plus `EXPERIENCE.md` (applicable situation, lessons, supporting evidence). An index lets later sessions inspect entries on demand. Executable components are stored as components, not summarized prose. Later tasks reuse or adapt entries through Propose, and do not inherit them automatically.
- **Inputs → transforms → outputs:** `D_t`, `H*_t`, `R_t` → lessons filtered by contrast support → `R_{t+1}` (indexed entries).
- **Problem resolved:** tasks in a stream would otherwise each rediscover the same workspace fact or failure pattern.
- **Evidence [D]:**
  - Table 3: removing library lowers WorkBuddy by 3.1 and JobBench by 1.8 (k=1).
  - Figure 10 (App. E.2): library provenance appears in 22% of modified files on LAB and WB-office and 47% on JobBench. Only 2–10% of modified files retain at least half their lines from an entry. The paper reads this as "adaptation is more common than extensive copying."
  - Figure 12 (App. E.3): a harness refined for Gemini 3.5 Flash, applied unchanged to GLM-5, gives +17.3 on Code (58.5→75.8). Gemini 3.7 Flash gains +0.3 on Code and +6.4 on Office. Opus 4.8 gains +2.6 and +1.1. The benefit varies with executor and domain.
- **Limitations [D]:** "The current improvement harness ... is a simple indexed library" (App. G). The paper names consolidation of overlapping components and revision of outdated experience as future work.
- **Dependence on weights:** none.
- **Minimal record fields:** entry id, scope, adopted-harness component diff, EXPERIENCE text, the contrast evidence pointers that justify each lesson, situation descriptor (domain, task type), creation task id, and a "supporting evidence" flag. For a case store this maps onto an existing evidence record with an explicit `supports` link to the probe/settlement evidence.
- **Independent verification:** leave-one-out re-run of the stream (App. E.2) and cross-task transfer on a held-out set. Note the paper's own caution that the leave-one-out result is offline.
- **Realization type:** independent realization of "store experience only when supported by evidence." The records are natural fits for an evidence store.

### H2-M5. Editable surface, validators, fallbacks, and blindness to scores

- **Source:** §2.1 (eight components), App. D.1 (surface under OpenCode and Codex), App. D.2 ("A guard refuses to hand over any working directory that contains a grader verdict, rubric, or score"; "retried once with the validator's message; if it fails again the stage inherits the tree it started from, and the fallback is recorded"), App. D.3 (Table 5), App. H (no prompt names a rubric, score or grader).
- **Essential mechanism:** the improver works in a file workspace holding task, current harness, trajectories, deliverables and library. The workspace is filtered so that grader outputs are absent. Candidates must pass a validator (e.g., a skill without a trigger sentence, a script that does not compile, a helper a skill calls but does not ship). A failed validator triggers one retry, then falls back to the starting tree.
- **Problem resolved:** the editor cannot overfit to the score it is measured on, and invalid edits cannot silently reach execution.
- **Evidence [D]:**
  - Table 6 / App. E.1 (ablation of component groups from the improved harness, three-domain average): skills −5.3, scripts −3.7, prompt-related −1.5. "Removing skills causes the largest loss on Code and Web (3.6 and 6.9 points), while removing scripts has the largest effect on Office (7.4 points)." The paper adds: "The results support contributions from multiple component groups, but do not establish additive effects."
  - App. E.2: skills and scripts account for about half of all edits on each benchmark.
  - Case studies (Figures 15–19) show single-task examples: a tool-guidance edit forbidding pseudo-calls raises one task from 60.0 to 100.0. These are illustrations, not averages.
- **Limitations [D]:** the validator checks structure, not usefulness. The App. D.2 guard relies on file filtering, not on separate processes or permissions; the paper does not describe an OS-level sandbox for candidate execution. Candidate harnesses include TypeScript plugins that "act inside the tool loop" (App. D.1). The paper caps rollouts at 200 model turns and 3,600 s (App. D.1).
- **Dependence on weights:** none.
- **Minimal record fields:** component file list, validator result and message, retry count, fallback-taken flag, "grader material excluded" attestation for the workspace.
- **Independent verification:** check that the workspace given to the improver contains no grader fields (a mechanical check, reproducible), and that edits validate. Separately measure outcomes with a grader outside the improver's workspace.
- **Realization type:** design-informing and directly implementable. The filter-and-validate pattern is independent of the paper's stack.

### Harness² execution and security model, weaknesses (summary)

- **What the paper says:** rollouts run in benchmark containers; "every rollout is a fresh container", and the executor's harness is mounted into it (App. B). Grading is by the benchmark's own rubric, using an LLM judge (Gemini 3.5 Flash or Claude Sonnet 4.6). Editing sessions are agentic runs under OpenCode, with the guard in App. D.2.
- **Not described in the paper text I read:** a permission model for the editor, a network policy for executors, or a threat model for harness content. R7's README-based note that executor network access is unrestricted was not rechecked here.
- **Weaknesses [D/I]:** the editor and selector are the same model family as the judge (shared biases, §2.2.1). Plugins and scripts added to the harness run in the execution path with no described restriction. Improvement cost grows with k (App. F).

### Harness² failure modes, including probes that reward the wrong thing

- **Paper-reported [D]:**
  - Selection error: "an output scoring 55 is chosen over one scoring 95" (WB-code); narrower coverage drops LAB from 54 to 26 (App. E.6).
  - Incorrect premise spreads across candidates: a literal-key assumption or an unchecked cache assumption loses 2–11 points (App. E.6).
  - Process over-correction: a plugin added after a fixed number of calls without an artifact (Figure 19). In Table 7, JobBench calls rose 27.4→32.8 (+19.7%) and LAB 20.8→25.2 (+21.2%), while tool-error rate fell (JobBench 14.4%→9.1%).
  - Research expands to fill the budget and files go unwritten near the deadline (Figure 19 description, Opus 5 executor).
- **Probes rewarding the wrong thing [I]:** a probe measures *change relative to the reference on the same task*. Any edit that makes the trajectory look more systematic (more checks, more verification calls, longer runs) will look like an improvement in a contrast unless the probe also checks the deliverable against an external criterion. The Composer prompt's rule that an edit whose rollout produced nothing is UNSAFE is a partial guard against this, but it is text, not a measurement.

---

## Part B. Self-HPO (arXiv 2610.22791; MSR-Orchard/Self-HPO, MIT)

### B-framing: what the paper is about

Self-HPO alternates two updates on a coding agent: the harness (H-step) and the policy's weights (P-step, RL). The policy that is trained also proposes the next harness (self-proposer). The paper's claim is that optimizing each one alone is suboptimal (Abstract, §1). Base model: Qwen3.5-35B-A3B. Seed harness: mini-SWE-agent. Verifier: SWE-bench test execution (binary). Training data: 2,484 tasks (§3.1).

### B-M1. Alternating H-step / P-step loop

- **Source:** §2.1 (problem setup, `J(H,P)`), Algorithm 1, Figure 2, §2.2, §2.3.
- **Essential mechanism (Algorithm 1):**
  ```
  H0 seed, P0 base, D training, K candidates
  S0 <- random subset of D
  while not converged:
      # H-step: policy fixed, used as proposer
      H_best <- H_t
      for k in 1..K:
          H_k <- ProposeHarness(H_best, P_t, experience E)
          v_k, T_k <- Eval(H_k, P_t, S_t);  E <- E + {(H_k, T_k)}
          if v_k > v_best: H_best <- H_k
      # P-step: harness fixed, policy trained
      P_{t+1}, T_RL <- RL(H_best, P_t, D)
      S_{t+1} <- SelectHardTasks(T_RL)        # never resolved in the P-step
      t <- t+1
  ```
- **Inputs → transforms → outputs:** (H_t, P_t, S_t) → H_{t+1} (search-selected) and P_{t+1} (RL-updated) and S_{t+1} (hard tasks).
- **Problem resolved:** harness tuned to one checkpoint may miss failure modes of an updated policy; policy learning is limited to trajectories a fixed harness elicits (§1).
- **Evidence [D]:** Figure 3 and Table 1. Two rounds. Each H-step gives a further gain, and each P-step adds more. Self-Harness (harness-only) drops from 55.0 to 54.3 on SWE-Multi in its second step. Final Self-HPO pair surpasses single-component baselines on every benchmark (§3.2).
- **Limitations [D]:** two rounds only (§3.1). "Stopping criterion (§2)" is described as "the hard-task set stabilizes between rounds." The paper's Figure 3 shows only two rounds, so convergence is not demonstrated.
- **Dependence on weights:** the H-step does not change weights. The P-step does. The fixed-weight part of the loop is therefore the H-step only (see Section B-4).
- **Minimal record fields (for an evidence store):** round id, H-step candidate ids with parent id and score on S_t, accepted flag, the search-set id and its membership rule, the P-step rollout outcome per task, and the hard-task membership derived from those outcomes.
- **Independent verification:** replay the same H-step on a fixed search set with a fixed proposer, and compare with a re-run on a different seed.
- **Realization type:** the alternation is a design principle. The H-step half is directly portable. The P-step half is not (weights).

### B-M2. Failure-conditioned, evolving search set

- **Source:** §2.2 ("Evolving search set"), §2.3 (`S_{t+1}`), App. A ("a task is hard if it is never resolved in any of its rollouts in that P-step"), Table 2.
- **Essential mechanism:** the next H-step searches on tasks the *updated* policy still fails, so the failure evidence is fresh. Initial `S_0` is 300 random training tasks. Later sets are hard tasks from the preceding P-step. The H-step regenerates trajectories on those tasks under the new policy-harness pair.
- **Evidence [D]:** Table 2 (SWE-Verified, HPO reference 71.6): fixed initial search set 70.1 (−1.5). The paper reads this as "failures relevant to an earlier policy need not remain the most useful targets for its successor." Single run per ablation cell.
- **Limitations [D/I]:** a hard task is defined from a single P-step's rollouts. The paper does not give variance for the ablation. Hard-task definition depends on RL rollouts.
- **Dependence on weights:** the set-evolution rule can be used with API models. The "hard" label needs repeated rollouts of the current agent on the training tasks, which API models can produce.
- **Minimal record fields:** search-set id, task ids, the rollout outcomes that define membership (count of attempts, count resolved), the round that generated them.
- **Independent verification:** compare fixed vs evolving search sets with matched H-step budgets on a held-out set, with at least three repeats.
- **Realization type:** independent realization. This one maps well onto case-record data (failure set = unresolved cases).

### B-M3. Self-proposer: failure experience and single-mechanism constraints

- **Source:** §2.2 ("Self-proposer for harness optimization"), App. A ("including failed trajectories"), App. D (Figure 7 harness proposer system prompt; diagnostics list), Table 2 (ablation "w/ Self-proposer in H-step").
- **Essential mechanism:** the proposer is the frozen current policy running as a coding agent with shell access to:
  - the parent harness;
  - its trajectories on the search set;
  - **reference fixes for search-set tasks** (App. D, "reference fixes for search-set tasks");
  - outputs of earlier candidates and notes from earlier proposals.
  The proposer is told to keep every parent method verbatim, add exactly one new mechanism, and never inject reference patches or task-specific facts into the agent's context. Diagnostics computed from the starting harness are: coverage gap (files required by the reference fix vs. files touched), precision gap (all required files edited but fix wrong), submission loss (real source edit present but final patch empty or malformed), and reference-fix archetypes.
- **Inputs → transforms → outputs:** (parent harness, failure trajectories, reference fixes, diagnostics, notes) → one candidate harness as a Python subclass of the seed agent that overrides `step()` or adds prompt text.
- **Problem resolved:** self-generated harness changes without an external model.
- **Evidence [D]:**
  - Table 2: HPO with Opus 4.8 proposer 71.6; the same pipeline with the current policy as proposer 69.5 on SWE-Verified (−2.1).
  - Table 1, averages across SWE-Verified, SWE-Multi, SWE-Pro: HPO 66.3±0.4; Self-HPO 64.8±0.6 (−1.5 average).
  - Figure 5 and §3.5 show an example of a self-proposed harness that adds a budget valve, an empty-patch guard, an API-check hold, and a fallback that submits the sandbox git diff. Figure 9 and Figure 8 show the messages and the diff.
- **Limitations [D/I]:** the proposer sees reference fixes of its search tasks. The paper states that the mechanism must not inject reference patches into the agent's context; it does not discuss whether proposer access to reference patches can overfit the search set. Candidates change "prompt templates or executable runtime logic" (§2.2), so a candidate may alter submission handling (the paper's Figure 5 harness does).
- **Dependence on weights:** the proposer role is fixed-weight. The Self-Harness baseline (harness-only, self-proposer, frozen weights) reaches 60.1 average vs base 57.8 (Table 1). Meta-Harness (external Opus 4.8, harness-only, frozen weights) reaches 63.5 average (Table 1). These two rows differ in algorithm as well as proposer, so they do not isolate the proposer effect.
- **Minimal record fields:** candidate id, parent id, one-line purpose ("diagnosed cause → mechanism"), the diagnostic values shown to the proposer, search-set id, per-task outcome vs parent, accepted flag, and whether the candidate retained all parent methods (a mechanical check).
- **Independent verification:** same search set, same proposer under two seeds. Compare self-proposer with an external proposer on matched budget (see Part C).
- **Realization type:** the self-proposer with failure experience is independently realizable with API models. The reference-fix diagnostics are a case-store analog (gold = accepted settlement outcome).

### B-M4. Joint vs single-component evaluation design

- **Source:** §3.2 (Table 1; "Setting 2: Self-improving setup"), §3.4 (Table 3: "Cross-evaluating Self-HPO policies and harnesses"), App. B (evaluation details).
- **Essential mechanism:** the paper evaluates the four cells of the harness × policy design: base, harness-only (Self-Harness: H changes, P fixed), policy-only (RLVR: P changes, seed H fixed), and both (Self-HPO). Table 3 further crosses the two rounds' harnesses (H_0, H_1, H_2) with the policy checkpoints (P_0, P_1, P_2).
- **Evidence [D]:**
  - Table 1 (self-improving setup, avg over 3 benchmarks): base 57.8; Self-Harness 60.1; RLVR 61.9; Self-HPO 64.8.
  - Table 3 (SWE-Verified): H_2 on P_0 = 64.5 (+3.5 over base 61.0). P_2 with H_0 = 64.4 (+3.4). H_2 with P_2 = 69.5 (+8.5). The paper states the joint gain "exceeds the sum of their individual gains (3.5+3.4=6.9 points) by 1.6 points."
- **Limitations and noise handling [D/I]:**
  - The ± values are over three evaluation runs (avg@3). Table 1's caption says "standard deviations over three runs". The paper does not say whether training was repeated with different seeds. The authors' own text reads these as "resolve rates over three evaluation runs", so the variance is over evaluation, not over the training that produced each policy or harness.
  - The interaction (1.6 points) is a single contrast with no interval given. Using the printed ± values as per-cell SD of three-run means (my inference, see Section B-5), the contrast SE is about 1.2 points, so 1.6 is roughly 1.3 SE. This is not evidence of a synergy distinct from noise at conventional thresholds, and it excludes training-seed variance.
  - Pass@k is reported with 95% bootstrap intervals (Figure 6 in App. B) and with "eight attempts per task" (§3.4). Pass@1 by difficulty bucket is reported (Figure 4(b)).
- **Dependence on weights:** the design requires training in the P-step, so the full factorial cannot be run with API-only models. The harness-only row (Self-Harness, frozen weights) can be run with API models.
- **Minimal record fields:** cell id (harness version × policy version), run id, evaluation seed, per-task outcome, attempt index, and whether the cell is from training seed 1 or 2.
- **Independent verification:** see Section C (factorial design).
- **Realization type:** design-informing. The factorial cross-evaluation is a method to reuse; the RL component is not.

### B-M5. Greedy acceptance rule and single-round selection (weakness)

- **Source:** Algorithm 1 (`if v_k > v_best`), §2.2, App. D (proposer constraints).
- **Mechanism:** a candidate replaces the current best if its search-set score is strictly higher. There is no noise margin, no held-out check, and no cost rule. Compare Meta-Harness's acceptance margin of 0.01 (App. C: "accepts the best only if it beats the frontier by a margin") and RRSI's noise floor (see R7).
- **Evidence:** none. The paper does not ablate acceptance rules.
- **Limitations [I]:** greedy acceptance on a single search set with a single evaluation per candidate ("each run once per search task", App. A) invites selection on noise. Table 1's Self-Harness second-step drop (55.0→54.3 on SWE-Multi) is the only visible sign in the paper of a harness step that did not help out of distribution.
- **Realization type:** design-informing. The fix (margin, repeated evaluation) is independent of this paper.

---

## Part C. Self-HPO's proposer question and experimental designs

### C1. What the paper's numbers say about the 66.3 vs 64.8 result

- **Table and setting:** Table 1, "Setting 1: External-model setup (Opus 4.8)", row HPO, average 66.3±0.4. Self-HPO row in "Setting 2: Self-improving setup", average 64.8±0.6. The same row values are in the MSR-Orchard README table (the README also lists SWE-Verified 71.6 vs 69.5).
- **Authors' interpretation:** §3.2 "The same pattern holds with external supervision". §3.3 "Self-proposal retains strong performance without an external proposer", "Although external proposals provide an advantage, Self-HPO still exceeds both self-improving single-component baselines in Table 1. Therefore, an external model is helpful but not required for our method." §1 says a stronger external proposer "further raises the resolve rate on SWE-Bench Verified to 71.6%."
- **What the data support [I]:**
  - The matched comparison (Table 2: same pipeline, only the proposer swapped) shows −2.1 on SWE-Verified, with no average reported for that ablation.
  - The 66.3 vs 64.8 average gap is 1.5 points, and both are three-evaluation-run means. The paper gives no test for this gap, and the training-seed variance is not in the reported ±.
  - The comparison is not matched on proposer compute: Opus 4.8 is a larger model run as a separate editor, so the cost side is not in the paper.
  - The authors' interpretation ("helpful but not required") is consistent with the numbers. The strength of "not required" depends on what the paper's noise would allow, which is not established.

### C2. Factorial design to separate synergy from independent gains (inference)

Design (I recommend this for any fixed-weight version, where "policy" is replaced by a second editable layer):

| Cell | Execution harness (A) | Improvement procedure or policy analog (B) | Outcome |
|---|---|---|---|
| 0 | base | base | y00 |
| A | updated | base | y10 |
| B | base | updated | y01 |
| AB | updated | updated | y11 |

- Interaction term: `I = y11 − y10 − y01 + y00`. Synergy is `I > 0`. Independent gains are the main effects.
- Sample size from the paper's printed spreads [I]: if per-run SD is σ and each cell has n runs, `Var(I) = 4σ²/n`, so `SE(I) = 2σ/√n`. For 80% power at α=0.05 (two-sided), need `δ ≥ 2.8·SE`, which gives `n ≥ (5.6σ/δ)²`. With σ=1.2 and δ=1.6 (Self-HPO's observed interaction), `n ≈ 18` per cell. With σ=1.0 and δ=2.0, `n ≈ 8` per cell.
- Noise handling: repeat training (seed) as well as evaluation. Self-HPO's ± reflects evaluation repeats only. Include at least two independent improvement sessions per arm, so that improvement-session variance is in the error bar.
- Matched budget: equalize total tokens across cells, or report the Pareto frontier as Harness² does (Figure 6).
- Held-out: outcomes must come from a grader the improver cannot see (the Harness² App. D.2 guard, applied to the grader too).

### C3. Fixed-weight analog of the coupling (inference)

Self-HPO's coupling is between harness and weights. With frozen weights, the analog that survives is between two editable layers:

- **Alternating skill ↔ tool guidance.** A skill that encodes a procedure changes which tool calls the agent makes. Tool error rates and call counts (Harness² Table 7) can then be measured per round. Harness² gives the component ablation for skills vs scripts vs prompts, which is the right starting grid.
- **Alternating context assembly ↔ verification.** The verification step's failures (e.g., "submission empty", "API not checked") indicate what context should be assembled next. Self-HPO's own example, an API-check hold and empty-patch guard, is in this family (Figure 5).
- **Failure set ↔ improvement harness.** The hard-task set (Self-HPO B-M2) defines the next improvement search. Harness² B-M4 holds the lessons that make the next search better. Together they form a fixed-weight version of the "policy learns from harness, harness learns from policy" loop.

What does not survive: the RL step that changes the model and makes the self-proposer better is absent. A fixed-weight system can only improve the proposer by improving its prompt, context, or the library it reads.

---

## Part D. Probe signal vs settlement evidence

What a Harness² probe can establish:
- Whether a candidate harness changed a specific behavior on this task relative to a reference run: the targeted deficiency was mitigated, unchanged, or regressed (§2.2.1).
- Whether a deliverable was produced at all (App. H, empty-output rule).
- Which candidate's trajectory looked more like the intended process, as judged by an LLM reading both (App. H, Composer).

What a Harness² probe cannot establish (the paper's own statements):
- Correctness of the deliverable. "They do not guarantee correctness or establish that an adopted change will transfer to a different task" (App. F).
- Transfer to other tasks or domains. Transfer is tested separately, retrospectively (Figure 7 right, Figure 12).
- Robustness to noise: one rollout per candidate (App. H). "Agreement is support, not independent proof" (App. H).
- Freedom from shared model bias: the editor, the probe reader and the judge are the same model family (§2.2.1).

What settlement evidence needs in addition (my inference): an outcome label produced by a process the improver cannot read or influence (the Harness² grader is LLM-judged against a rubric, so it is not a deterministic verifier either); repeated runs to separate noise from effect; held-out tasks; and a record that links each adopted edit to the outcome it is credited with. Probe signals can rank candidates and propose edits. Settlement evidence decides whether an edit is kept, and it must come from outside the probe loop.

---

## Summary table of realization

| Mechanism | Source | Needs weights? | Realization |
|---|---|---|---|
| H2-M1 two-level recursion | §2.1, Eq. 1, 4 | No | Independent realization |
| H2-M2 contrastive Propose-Probe-Compose | §2.2.1, Eq. 1 | No | Independent realization |
| H2-M3 parallel vs sequential, blind selection | §2.2.2, Eq. 2–3 | No | Independent realization |
| H2-M4 evidence-gated library | §2.3, Eq. 4, App. D.2 | No | Independent realization |
| H2-M5 surface, validator, score-blind workspace | §2.1, App. D | No | Design-informing, directly implementable |
| SH-M1 H/P alternation | §2.1, Alg. 1 | P-step yes | H-step portable; P-step not |
| SH-M2 evolving failure set | §2.2, §2.3, App. A | No (rule) | Independent realization |
| SH-M3 self-proposer with experience | §2.2, App. D | No | Independent realization |
| SH-M4 factorial cross-evaluation | §3.2, §3.4 | Partly | Design-informing |
| SH-M5 greedy acceptance (weakness) | Alg. 1 | No | Design-informing (fix it) |

Notes: no code was copied from either repository. Harness² is Apache-2.0 per R7 and Self-HPO is MIT per R7. Neither is needed for the mechanisms above.
