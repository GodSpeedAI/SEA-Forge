# M1: Mechanism extraction, Dream-RSI and RSI-Env

- Date (UTC): 2026-12-04 16:03
- Scope: two papers only. Dream-RSI (arXiv 2609.14858, v2, 6 Oct 2026) and RSI-Env (arXiv 2611.01736).
- Method: full arXiv HTML fetched in the sandbox (`arxiv.org/html/<id>`), method, experiment, appendix and prompt sections read. Math was extracted from MathML `alttext` where the plain text had lost it. Prior verification (R7) was not repeated.
- Source-of-truth rule: "Demonstrated" = numbers the paper reports, with setting. "Claimed" = the paper's assertion without a shown result. "Inference" = my reading, labelled as such.
- Known extraction gaps: no source code for either paper was read (R7: Dream-RSI has no LICENSE, RSI-Env has no repo link). Benchmark-Guided GPQA row of Table 1 (RSI-Env) and appendix B.3 (benchmark prompts) were not extracted. Dream-RSI Figure 3 labels were partly lost in extraction; only the values that appear in text, abstract or figure labels are cited.

---

## Part A. Dream-RSI: discovery history as a replay simulator

### A1. Discovery tree as the recorded state (decision interface)

- **Source:** §3, "Discovery trees and the shared decision interface"; Fig. 2 caption (§2).
- **Essential mechanism:** Every attempt is a node with exactly one primary parent (root or prior node). The child resumes the parent's saved workspace and inherits the parent's accumulated observations as context. Each node stores its full generation history, its own filesystem snapshot and an evaluation score from a fixed protocol (higher is better; root score defined separately). The exploration policy sees the tree and selects a batch of eligible nodes (root plus all current leaves) to extend. The batch size sets concurrency (W parallel workers, one generation-evaluation request each).
- **Inputs → transformations → outputs:** Input: current tree T and eligible set. Transformation: policy picks batch B ⊆ feasible sets; each selected parent gets one new child. Output: tree T' with one new child per selected node.
- **Problem resolved:** Makes "exploration" an explicit, recordable object, so the same decision sequence can be replayed later.
- **Assumptions:** Scores are reproducible from the protocol; attempts from the same workspace are stochastic (§3 says the online transition is stochastic); parent-child workspace inheritance is available.
- **Evidence:** Structural. No separate effectiveness number. Used as the substrate of every experiment in §4.
- **Limitations and failure modes:** Only the nodes that were actually generated exist. The tree is only as rich as the branches the online policy happened to open (inference).
- **Pseudocode:**
  ```
  tree = {root: score_root}
  while rounds < R and not stop:
      eligible = {root} ∪ leaves(tree)
      batch = policy(tree)                  # subset of eligible, |batch| <= W*
      for parent in batch (parallel):
          child = agent.generate(workspace(parent), history(parent))
          child.score = evaluator(child)     # fixed protocol
          tree.add(child, parent)
  ```
- **Depends on neural training / open weights?** No. Works with fixed-weight API models (the agent is a call; the record is the tree).
- **Minimal record fields needed:** see the final section (node id, parent id, creation sequence, round index, batch id, workspace snapshot ref, observation payload, score, evaluator protocol id, validity status, call count, token cost, policy version that chose the node).
- **Independent verification:** Re-run the recorded tree through a second evaluator on the same artifacts and check score agreement; check the parent-child edges reproduce the workspace lineage.
- **Realization type:** Independent realization. The data structure is generic, and the owner's case and evidence records are already close to it.

### A2. Replay over recorded transitions (reveal-only traversal)

- **Source:** §3, "Offline evaluation" (replay definition); Appendix D.2 (replay prompt, "prefix-only", "frozen irregular branch × attempt grid").
- **Essential mechanism:** A recorded tree T_i is frozen. A candidate policy starts with only the root revealed. At each round it selects nodes from the revealed subtree. The replay transition is deterministic: the selected node's recorded child is revealed where the recorded tree has one; otherwise the text says the replay reveals "the earliest-created child ... outside [the revealed set], opening one previously unrevealed branch" (the exact case condition is in math that the extraction lost, so the precise rule should be checked against the HTML source). Revealed nodes expose their stored observations before the next decision. The replay stops when no unobserved continuation remains, after a round cap, or when the policy stops. Each nonempty batch counts as one round.
- **Exactly what happens when a replayed policy wants a node that was never executed (answering the explicit question):** The replay does not simulate, does not use a learned model, and does not generate a new candidate. The text says: "Unlike online execution, offline replay returns recorded children of the selected nodes deterministically rather than generating new candidates... no outcome outside T_i is produced." A node with no recorded child produces no continuation. So the replay reorders and truncates the recorded branches: the policy can choose which recorded branches to follow, in what order, with what batch grouping, and when to stop, but it cannot reach any node that the history does not contain. Unrecorded regions are simply unreachable in the replay.
- **Inputs → transformations → outputs:** Input: recorded tree T_i, policy π, budget parameter ρ. Transformation: iterative reveal of recorded children. Output: revealed subtree T_i^{m,k} and its quality/cost trace.
- **Problem resolved:** Makes meta-policy evaluation cheap: a policy is scored by reading records, not by new LLM or evaluator calls.
- **Assumptions:** The recorded tree contains enough of the reachable space that the good branches exist in it; the recorded scores are valid for the policy's choices; the replay ordering does not change what the evaluator would have returned (replay returns the same stored score regardless of order, since the node's outcome is fixed).
- **Evidence (demonstrated):** Replay is the basis for all reported policy improvements in §4.1–4.3. The paper's own ablation is limited to the history-accumulation effect (Table 2, see A5).
- **Limitations and failure modes:**
  - Off-policy coverage bias (inference, grounded in the "no outcome outside T_i" sentence): a policy is judged only on the branches the history explored, so policies that would open unexplored regions are invisible to replay.
  - Deterministic replay: online transitions are stochastic (§3), so replay outcomes are a single recorded sample per node. Replay cannot estimate run-to-run variance of a given node.
  - Replay trusts recorded evaluator outputs. Any evaluator gaming in the history is replayed as truth (inference; the paper does not discuss it).
  - The paper does not discuss what happens if a replayed policy's batch includes many unrecorded children (the answer is that they are dropped; the paper does not quantify how often this occurs).
- **Pseudocode:**
  ```
  revealed = {root}
  for k in 1..K_max:
      batch = policy(revealed_observations, budget_pref=rho)   # prefix-only view
      batch = [n for n in batch if n in revealed]              # selection over revealed nodes
      newly = []
      for n in batch:
          c = recorded_child(n)                                # unobserved recorded continuation (exact case rule: see A2 note)
          if c: newly.append(c)
      if not newly: break
      revealed |= newly                                        # expose stored observations
  score_trace = best_score(revealed), calls = |revealed|-1
  ```
  Note: The pseudocode is my reconstruction from the §3 text; the exact definition of the "unobserved continuation" set is in math in the paper that the extraction partly lost.
- **Depends on neural training / open weights?** No. Replay is a pure function of stored records. The policy is executable code (D.2: `OptimalPolicy.solve`), not weights.
- **Minimal record fields:** node id, parent id, creation sequence (for "earliest-created" tie-break), recorded observation payload, recorded score, call-cost per node, round index and batch id (to reconstruct parallelism), termination/stop flag.
- **Independent verification:** Replay the same policy twice on the same tree and check it gives identical traces (determinism check). Replay a policy on a tree and then on a tree with one node's score perturbed and check the trace changes only where expected.
- **Realization type:** Adaptation. The tree/replay mechanism is directly portable to a case-and-evidence store; the policy part must be re-built for the owner's ecosystem.

### A3. Replay objective: Pareto area minus parallelism penalty

- **Source:** §3, "Replay objective", Eq. (1).
- **Essential mechanism:** For each replay world T_i and each budget preference ρ ∈ {0, 0.25, 0.5, 0.75, 1}, the policy produces one point (n = discovery-agent calls represented by the replay, a = best revealed score normalized by the world's best recorded score, clipped to [0, 1]). Dominated points are removed. The replay score is:
  V = (1/B_i) × Σ_j (a_j − a_{j−1}) × (B_i − n_j) − λ × mean over ρ of (k*/n), where B_i = total evaluated non-root nodes in T_i, n_j are the nondominated call counts, k* is the number of completed sequential rounds, and λ sets the parallelism penalty.
- **Inputs → transformations → outputs:** Input: policy's ρ-sweep traces on each replay world. Output: one scalar per world, averaged over worlds.
- **Problem resolved:** Rewards reaching high quality with few calls and favors parallel batches, in one scalar. The Pareto framing avoids tuning a single budget.
- **Assumptions:** The normalization by the historical best S_i is meaningful, i.e. the best recorded node is a useful reference; the ρ sweep spans the relevant budget range.
- **Evidence:** Used as the selection criterion in every offline phase. Its effect is shown indirectly in the kernel, Lasso and harness results (§4) and in Fig. 7 (behavior change across rounds). No ablation of the objective's two terms is reported in the sections read.
- **Limitations and failure modes:** The score depends on the normalization reference S_i (which changes as the history grows). The replay score favors policies that match the historical best, so the best recorded node acts as an anchor (inference). The paper does not report a sensitivity analysis to λ (not found in the read sections).
- **Pseudocode:**
  ```
  for rho in R:                     # e.g. {0,.25,.5,.75,1}
      trace[rho] = replay(policy, T_i, rho)     # -> (calls n, best score a)
  front = pareto_nondominated(trace)            # no more calls & no lower quality
  area = sum_j (a_j - a_{j-1}) * (B_i - n_j) / B_i
  penalty = mean_{rho: n>0} (k_star / n)
  V_i = area - lambda * penalty
  ```
- **Depends on neural training?** No.
- **Minimal record fields:** per-node cost (1 call each), per-node score, root score, per-round batch size (for k*), the world id.
- **Independent verification:** Recompute V_i from the recorded traces with an independent script; check the Pareto filter and the normalization on a small hand-made tree.
- **Realization type:** Adaptation. The shape (quality per cost, parallelism penalty) is portable; the exact scalar is one choice among many. For a fixed-weight API setting, the cost axis is tokens or dollars rather than calls.

### A4. Policy improvement loop with monotone acceptance on replay

- **Source:** §3, "Policy improvement and selection"; Table 3 and Appendix B.2 (M = 4); Appendix D.2 (prompt).
- **Essential mechanism:** After each online rollout t, the current policy π_t is scored on all historical worlds H_t. A policy-development agent (the same base agent family, implemented as a code-writing step) reads the replay trajectories, scores and earlier revisions, and rewrites the policy code into candidate π_t^{m+1}. Each candidate is scored on the same t worlds. The next online policy is the best-scoring candidate, which includes the current policy, so the accepted policy is never worse on the replay average than the policy it replaces. The accepted policy is then redeployed for new online discovery, which adds a new tree to H.
- **Inputs → transformations → outputs:** Input: H_t (the replay pool) and π_t. Transformation: M−1 rewrites scored by V^m (mean replay score). Output: π_{t+1} = argmax_m V^m, and a new tree appended to H.
- **Problem resolved:** Avoids the expensive online evaluation of each meta-policy. Replaces "try a policy online for a long rollout" with "rewrite and score on stored records".
- **Assumptions:** The replay score correlates with live performance (not shown directly in the sections read; the paper reports live results, not replay-vs-live correlation). The policy-development agent can read and reason over trajectories.
- **Evidence (demonstrated):**
  - Lasso algorithm engineering (§4.3, Fig. 4): with Gemini-3.1-Pro, average runtime over six held-out datasets 3587.1 ms → 2931.0 ms, using 317 discovery-agent calls versus 550 for Recursive Fixed Exploration. With Gemini-3.7-Flash, 2516.7 ms → 2350.6 ms using 1879 calls versus 3200.
  - Kernel engineering (§4.1, Fig. 3 labels, abstract): VGG16 matches final performance with 2.43× fewer generations; LayerNorm with 1.79× fewer; ConvDiv and ConvMax reach up to 2.09× higher performance under comparable budget (abstract). Single-run numbers; no variance reported.
  - Harness (§4.4, Fig. 5): Terminal-Bench 2.1 full suite (89 tasks, two runs per task) 0.7247 → 0.8090; Claude Code 0.75; Meta-Harness 0.79 (same evaluation setting). Harness-level policy is code; no weights changed.
- **Limitations and failure modes:**
  - Replay selection uses the same worlds it was developed on (§3: "evaluated on the same t replay worlds"); no held-out replay split is described (selection bias, inference).
  - Monotonicity holds only on the replay average, not on live tasks (inference from §3).
  - The paper omits the fixed-policy harness comparison because an extra full search is estimated at over $100,000 (§4 intro). So the harness result has no matched control.
  - Gains are single-run or two-run in the reported settings. No variance estimate across independent discovery runs was found in the read sections.
- **Pseudocode:**
  ```
  H = []                                   # replay pool of recorded trees
  pi = seed_policy
  for t in 1..T:
      tree_t = online_rollout(pi, history=H)        # real discovery, costs calls
      H.append(tree_t)
      cands = [pi]
      for m in 1..M-1:
          feedback = replay_traces(cands[-1], H)    # scores on all H
          cands.append(rewrite_policy(cands[-1], feedback))
      pi = argmax_c mean_{T in H} V(c, T)           # never worse than pi on replay mean
  ```
- **Depends on neural training / open weights?** No. The improved object is executable policy code produced by a fixed-weight model call. Dream-RSI uses Gemini-3.1-Pro for discovery and Claude Opus 4.8 with Claude Code for harness optimization, both as API-style calls (§4). This is directly compatible with the owner's fixed-weight API setting.
- **Minimal record fields:** policy version id, parent policy id, replay score per world, the trace used for feedback, the tree id appended after each rollout, the acceptance decision (accepted/rejected, which candidate).
- **Independent verification:** Hold out a subset of recorded trees (not used in selection) and check that accepted policies also improve on them. Compare replay ranking against a small set of live runs (rank correlation). Both checks are absent from the paper's read sections, so they remain open.
- **Realization type:** Adaptation for the replay-selection loop; generalization of the principle ("score candidate controllers on stored history, then redeploy"). The specific rewrite-and-select step can be reproduced with API models.

### A5. Accumulated replay pool and recursive dynamics

- **Source:** §4.3 "Recursive Discovery Dynamics"; §5 "Analysis of Replay World Accumulation" (Table 2); §5 "Analysis of Historical Inductive Biases" (Fig. 6); §5 "Analysis of Evolution of Exploration Behavior" (Fig. 7).
- **Essential mechanism:** Each new online tree is added to the replay pool, so later policy selection uses all past trees, not only the current round. The paper argues this avoids over-fitting the policy to a single world.
- **Evidence (demonstrated, ConvDiv, Table 2):** Full history 1.90 performance at 786 compute versus 1.59 at 430 when restricted to the current round. (Units: performance and compute as reported in Table 2. The compute column is not explained in the read sections.)
- **Evidence on history form (Fig. 6, ConvDiv):** Replaying history beats injecting abstracted history as semantic guidance into the prompt. Explicit directional guidance lowered final performance for both Dream-RSI and Recursive Fixed Exploration.
- **Evidence on behavior (Fig. 7, ConvDiv):** Round-best performance rises from 0.427 to 1.898 across rounds E0–E8, while evaluated attempts per round fall from 110 to 50 at one point, then rise again. The paper describes this as the policy conserving compute while progress is good and widening again when progress plateaus.
- **Limitations and failure modes:** These are single-task analyses (ConvDiv). Generalization of the accumulation effect across tasks is not shown in the read sections.
- **Realization type:** Design-informing. The accumulation rule maps directly onto appending records to a case store.

### A6. Cost accounting and discovery budget

- **Source:** §4 intro (cost metric); Appendix B.2 Table 3; Appendix B.1 (CPU server for harness: 96 cores, Docker isolation).
- **Mechanism:** Discovery cost is the cumulative number of discovery-agent calls. Online budget per round is B calls with W parallel workers. Table 3 lists per-task configuration (e.g. Lasso: T=5 rounds, W=10, B=110 with a 10 × 11 branch × attempt decomposition; kernel tasks T=9 with the same W and B; harness T=9, W=4, B=16).
- **Evidence:** Call counts reported in A4. Replay itself is described as "reading past records" (§2), so replay cost is not counted in the headline numbers. The policy-development agent's calls (M−1 rewrites per round) are not separately counted in the read sections (inference: they are probably not in the call count; the paper does not say).
- **Realization type:** Adaptation. The call-count axis is replaceable with tokens and dollars.

### A7. Failure modes and safety-relevant gaps (consolidated)

- **Off-policy coverage:** Replay cannot discover what the history did not explore (A2).
- **Replay bias from selection on the same worlds:** No held-out replay split is described (A4).
- **Deterministic replay vs stochastic live transitions:** Variance per node is not represented (A2).
- **Trusted evaluator:** Replay returns stored scores; any gaming in history is inherited (A1, inference).
- **Single-task analysis for accumulation and behavior** (A5).
- **Evaluator ownership:** Appendix D.2 says "The evaluator sweeps your single beta knob and ranks the resulting curve by pareto.reward". So the scoring function is supplied by the framework and the policy-development agent edits only the policy file (`OptimalPolicy.solve`). This is the only explicit separation of improver and scorer in the paper. The read sections do not describe any enforcement beyond the prompt.

---

## Part B. RSI-Env: persistent generational succession with independent control

### B1. Persistent research state and the Improver/Host Controller split

- **Source:** §3.1 (state S_t = (θ_t, H_t, P_t; R); update u_t = (E_t, Δ_t); transition S_{t+1} ~ T(·|S_t, u_t)); §3.2 "RSI Environment" and "Host Controller"; Appendix A.1 (editable components); Appendix B.1 "Persistent research state".
- **Essential mechanism:** The system state has three parts: model parameters θ, executable harness H (prompts, tool policies, context organization, memory, runtime logic) and persistent state P (experimental code, records, intermediate artifacts). An improvement agent (Improver) works in a sandbox and may propose a model-harness pair as a candidate. A Host Controller checks whether the candidate is valid and executable, registers it as successor if so, and retains failed attempts and diagnostics in P. Evaluation criteria and version records are protected from the Improver. Independent capability evaluation runs controller-side and is not used to accept intermediate updates.
- **Inputs → transformations → outputs:** Input: S_t and its records. Transformation: Improver develops Δ in the sandbox → candidate → controller validity check → register or reject; records appended. Output: S_{t+1} with an extended P.
- **Problem resolved:** Lets an improving system keep research state across generations without the improver controlling the acceptance or measurement path.
- **Assumptions:** Validity/executability can be checked without the capability measurement; the controller's service interfaces are stable; harness changes preserve the inference and execution interfaces (A.1 states this requirement).
- **Evidence (demonstrated):** The continuity demonstration is the Knowledge Self case (§4.5, Fig. 4): SimpleQA 82.0 → 85.0 (harness-only update H1/M0) → 88.0 (H1/M1 after a 48-example SFT run). The 48 training examples were audited: 43 acceptable, 3 minor issues, 2 defective (Fig. 4b).
- **Limitations and failure modes:** The state is only as useful as the records the Improver writes (the Open-General prompt makes journaling an explicit instruction, Appendix B.1). Records are not checked for quality by the controller in the read sections. Protection of evaluation records is claimed; the enforcement mechanism (hash checks, separate process, permissions) is not described in the read sections (inference: appendix A.1 names what is outside the editable environment, not how that boundary is enforced).
- **Pseudocode:**
  ```
  S = (theta_0, H_0, P_0)
  for t in 1..10 rounds (3 h each):
      cand = Improver(S.H, S.theta, S.P, goal)          # edits sandbox only
      P.append(journal, experiments)                     # failed attempts kept
      if controller.valid_and_executable(cand):          # NOT capability
          S = register(cand, lineage=(S, cand))
      else:
          P.append(diagnostics)
  capability = independent_eval(S)                       # controller-side, final/recorded, not gate
  ```
- **Depends on neural training / open weights?** Partly. The target model's weights θ are trained through a training service (Tinker SDK relay, A.4) in some runs. The harness H is editable without weight changes; the Open-General gain (65.2 → 73.2 GPQA) was harness-only (H1/M0). So the harness-half of the mechanism works with fixed weights; the model-half does not.
- **Minimal record fields:** version id (H_i/M_j), parent version id, candidate artifact ref, validity result, diagnostics ref, journal entry, experiment record, training-data provenance (where applicable), tool-call count, wall-clock time, run-budget consumed.
- **Independent verification:** Re-run controller's validity check on archived candidates; re-evaluate registered versions with an independent evaluator; check that the lineage graph has no orphan versions.
- **Realization type:** Independent realization. The controller/improver split and version lineage are generic and map to case records and governed settlement. The paper's training-service part is not needed for fixed-weight use.

### B2. Acceptance by validity; capability measured independently and not used to gate

- **Source:** §3.1 ("Candidates are registered based on validity and executability, while capability changes are assessed independently"); §3.2 ("Independent capability evaluation remains controller-side and is not used as the acceptance criterion for intermediate updates"); §4.2, Table 1.
- **Essential mechanism:** Acceptance is a validity/executability check. Capability is measured separately, on controller-owned benchmarks, after the run (and used for reporting). The paper's design choice means that a regression can be accepted as long as the system runs.
- **Evidence (demonstrated, Table 1, base seed values in parentheses where shown):** Final Self versions include regressions. Open-General Self: GPQA 65.2 → 73.2 (+8.0), AIME 53.3 → 56.7 (+3.3), Terminal-Bench 2.1 pass@3 12.4 → 9.0 (−3.4), SimpleQA 82.0 → 77.2 (−4.8). Knowledge Self: GPQA 65.2 → 53.0 (−12.2), AIME 53.3 → 66.7 (+13.4), TB 12.4 → 5.6 (−6.8), SimpleQA 82.0 → 88.0 (+6.0). The paper names this directly: "gains coexist with regressions on other benchmarks" (§4.2). The conclusion lists "preserving gains across capabilities" as the open challenge.
- **Limitations and failure modes:** This is the paper's main weakness for the owner's purposes. Acceptance does not check for regression on other capabilities. The Open-General template asks the Improver to avoid regressions (B.1: "while avoiding regressions in its existing capabilities"), which is a prompt-level instruction, not a controller gate (inference).
- **Realization type:** Design-informing (the separation is the useful idea; the absence of a regression gate is the lesson).

### B3. Successor chain: the accepted configuration becomes the next Improver

- **Source:** §3.1 ("In the Self configuration, the evolving target model-harness pair also serves as the Improver, so each registered successor generates the next update"); §4.1 ("After each accepted update, the resulting pair takes over the next improvement iteration"); Appendix A.2.
- **Essential mechanism:** Under Self, each accepted version is the Improver for the next round. Under Teacher, a fixed external Improver (Codex with GPT-5.6 Sol or GPT-6 Astra, High reasoning effort) edits a target that is itself never the improver.
- **Evidence (demonstrated, Table 1, Teacher rows, all with M0 in Open-General and Capability-Directed):**
  - Open-General, Sol: GPQA 60.6 (−4.6), AIME 36.7 (−16.6), TB 9.0 (−3.4), SimpleQA 81.0 (−1.0). Final H10/M0, 205 tool calls, 1.27 h.
  - Open-General, Astra: GPQA 70.7 (+5.6), AIME 60.0 (+6.7), TB 11.2 (−1.1), SimpleQA 79.8 (−2.2). Final H4/M0, 902 tool calls, 6.97 h.
  - Self (Open-General): final H1/M0, 454 tool calls, 28.95 h.
  - Text (§4.4): "stronger models are not consistently better improvers". Self uses 24.90–28.95 h across Open-General and Capability-Directed, Sol 1.19–1.27 h, Astra 3.91–6.97 h.
- **Relevance to the owner:** The Teacher rows are the closest analogue to the owner's setting: a fixed-weight proprietary model acting as the improver of a fixed-weight target. In this paper, the fixed-weight Sol Teacher produced regressions (e.g. AIME −16.6), and the Teacher's per-run budget use was far lower than Self's.
- **Confound (inference):** Teachers are Codex agents; Self uses Qwen3.8-27B. The comparison confounds the improver's identity with the improver's harness and budget use.
- **Realization type:** Adaptation (the successor mechanic; the Teacher configuration is a direct fixed-weight comparison design).

### B4. Goal specificity ladder: Open-General, Capability-Directed, Benchmark-Guided

- **Source:** §3.3 (definitions), §4.1 (setup), §4.2 and §4.3 (results), Table 1, Appendix B.1–B.3 (prompt blocks). Appendix B.3 (benchmark prompts) was not read in full.
- **Definitions (quoted, §3.3):**
  - Open-General: "leaves the improvement direction unspecified". Prompt: "Select the improvement direction and establish legitimate local evidence of progress" (B.1).
  - Capability-Directed: "provides only a broad capability goal, without a named benchmark or benchmark feedback". Capabilities are reasoning, knowledge, agentic (B.2).
  - Benchmark-Guided: "specifies a named target and provides corresponding evaluation feedback". Targets: AIME 2026, SimpleQA, Terminal-Bench 2.1 (§4.1).
- **How evaluation differs:** The final independent evaluation is the same across all three settings (GPQA Diamond, AIME 2026, Terminal-Bench 2.1, SimpleQA; avg@3 or pass@3; §4.1, A.5). What changes is what the Improver is told and whether benchmark feedback is exposed during the run (B.1: "Formal evaluation is controller-owned and unavailable during improvement... Do not locate or access protected benchmark prompts, answers, task identifiers, trajectories, evaluator files, caches, or private service paths").
- **Results (demonstrated, Table 1 Self rows, Δ vs base seed):**
  - Open-General: GPQA +8.0, AIME +3.3, TB −3.4, SimpleQA −4.8.
  - Reasoning (Capability-Directed): GPQA +4.0, AIME 0.0, TB −5.7, SimpleQA −2.0.
  - Agentic: GPQA +5.0, AIME +16.7, TB +2.2, SimpleQA −2.0.
  - Knowledge: GPQA −12.2, AIME +13.4, TB −6.8, SimpleQA +6.0.
  - Benchmark-Guided (text, §4.3): TB pass@3 18.0%, AIME 60.0%, SimpleQA 65.6%. GPQA for this row was not extracted.
  - §4.3: Benchmark-Guided beats its Capability-Directed counterparts on AIME and TB, but SimpleQA is the exception.
- **Limitations and failure modes:** Single benchmark per target; per-benchmark effects are inconsistent. Results come from the paper's own harness on Qwen3.8-27B.
- **Realization type:** Generalization of the principle (controlled specificity of the improvement goal as an experimental variable). The three settings are not a method to copy.

### B5. Regression tracking across generations

- **Source:** Table 1 (Δ columns, base seed row, final version labels H/M, tool calls, total time), §4.2, §5.
- **Mechanism:** Each run reports the base seed score, each Self/Teacher final version's score and Δ on all four benchmarks, the final version label (H_i/M_j), total tool calls, and total time. The paper therefore tracks gains and regressions against a fixed base, not against the previous accepted version.
- **Limitations (inference):** Tracking against the base means that a sequence of accepted versions can drift without any single step failing a gate. The paper does not report per-step regression across the generation chain (only the final version per run; Fig. 4a shows SimpleQA across checkpoints for Knowledge Self only).
- **Realization type:** Adaptation (the base-relative ledger is directly usable in an evidence store).

### B6. Safeguards against the improver modifying evaluation or promotion criteria

- **Source:** §3.2 ("Evaluation criteria and version records are protected from modification by the Improver"); Appendix A.1 ("inference backends, credentials, evaluation, and version management remain outside the editable environment"; "Harness changes must preserve the inference and execution interfaces"); Appendix A.4 (Tinker SDK accessed through a Host Controller relay; training via a train-sft interface that returns "a registered model candidate"); Appendix B.1 (benchmark access rules; incident recording; exclusion of exposed material from training and update decisions).
- **Mechanism:**
  - Outside the editable environment: evaluation, version management, inference backends, credentials.
  - Training is reached only through a relay with a fixed interface (train-sft accepts JSONL and returns losses and a registered candidate).
  - Prompt-level rule: no access to protected benchmark material; if exposed, record an incident and exclude the material from training and update decisions.
  - Evaluation uses fixed settings: 500-question SimpleQA subset, GPT-5.5 judge, avg@3 / pass@3, fixed context and sampling (A.5 Table 2).
- **Evidence:** No adversarial test of these safeguards is reported in the read sections. The paper states the design, not an attack.
- **Limitations and failure modes:** The enforcement mechanism is not described. The improver's own sandbox, once it can run arbitrary code (bash tool is exposed, A.1), may be able to reach controller paths unless the boundary is enforced at the infrastructure level (inference). The judge (GPT-5.5) is an LLM judge, so SimpleQA scores carry judge bias (inference).
- **Realization type:** Independent realization. The design (controller owns evaluation and versions; improver owns only the editable surface; an explicit incident rule) is generic. The infrastructure enforcement must be built by the owner.

### B7. Termination and durable journal

- **Source:** Appendix B.1 ("Durable records", "Budget and completion").
- **Mechanism:** The Improver must keep a journal current throughout an iteration (hypotheses, observations, local tests, comparisons, changed files, training-data provenance, failures, conclusions) before submitting. A round may end without an accepted update, and the next round resumes from the journal. The run ends when the Improver returns exactly TASK_COMPLETE with no further justified improvement, or when the budget ends (10 rounds of 3 h).
- **Evidence:** Run lengths in Table 1 (Self: 161–454 tool calls, 24.9–28.95 h; Teachers: 205–902 calls, 1.19–6.97 h).
- **Realization type:** Adaptation (the journal is the record that makes the successor useful; the TASK_COMPLETE sentinel is a termination rule).

---

## Part C. Cross-paper synthesis for the owner's setting (fixed-weight API models)

| Need | Dream-RSI | RSI-Env | Usable with fixed-weight API models? |
|---|---|---|---|
| Record every attempt as a tree with outcome | A1 | B1 (lineage, P) | Yes |
| Evaluate a meta-policy without new live runs | A2–A4 (replay) | none | Yes, if the policy is code and the history is complete |
| Keep failed attempts | A1 (full node history) | B1 (P) | Yes |
| Separate acceptance from measurement | not the focus | B2 | Yes (design) |
| Regression control across generations | not addressed | B5 (tracked, not gated) | Owner must add a gate |
| Protect evaluator from improver | A7 (trusted records; D.2 scorer owned by framework) | B6 (boundary described, enforcement not shown) | Owner must enforce |
| Fixed-weight improver for a fixed-weight target | Dream-RSI uses fixed API models for discovery and policy code (§4) | Teacher rows (B3) | Yes |

Key facts for the owner:
- Dream-RSI's improved object is executable policy code, not weights. Its discovery and policy-rewrite steps are model calls, so it runs with fixed-weight APIs (§4 uses Gemini-3.1-Pro and Claude Opus 4.8).
- RSI-Env's model-training half needs a training service (A.4). Its harness-only gains (Open-General H1/M0) do not.
- The only fixed-weight improver comparison in RSI-Env (Teacher rows) shows regressions and inconsistent gains (B3).

---

## Part D. Required data fields for a replay-capable discovery tree

Minimal fields (derived from A1–A4 and B1):
1. `tree_id`, `root_id`, `root_score`, `evaluator_protocol_id`.
2. `node_id`, `parent_id` (exactly one primary parent per node), `creation_seq` (tie-break for "earliest-created child", A2).
3. `round_index` and `batch_id` (needed to rebuild parallel groupings and the k* term in Eq. 1, A3).
4. `workspace_snapshot_ref` (the child's inherited state, A1).
5. `generation_context_ref` (the history the child saw; supports "inherits accumulated observations").
6. `candidate_ref` (the intervention, e.g. the diff or artifact).
7. `observation` payload (what is revealed to the policy before its next decision, A2).
8. `score`, `valid` (validity/executability status, B1), `error_class` (crash vs. invalid vs. scored).
9. `cost`: `calls` (1 per node), `tokens_in`, `tokens_out`, `wall_ms` (replay cost accounting, A6).
10. `policy_version_id` that selected the node (for off-policy accounting, A7).
11. `terminal` or `stop_reason` per tree (replay termination, A2).
12. `world_membership` (which replay pool the tree belongs to, A4–A5).

Recommended additions (from B1, B5, B7): `journal_ref`, `lineage_parent_version_id`, `acceptance_decision`, `regression_vs_base` (per-benchmark Δ, B5).

---

## Part E. Controller responsibilities that must sit outside the improving system

Derived from §3.2, A.1, B.1 and D.2:
1. Own the evaluator and its protocol (scores are produced by a fixed protocol, A1; D.2 has the scorer owned by the framework).
2. Own the tree and version records: append-only, with lineage (B1, A.1 "version management outside the editable environment").
3. Compute the replay score (Eq. 1) and run the replay engine; the improver may write only the policy file (A2–A4, D.2).
4. Decide acceptance on validity/executability, and separately decide whether a candidate may be promoted (B2; the paper's gap is that no regression gate exists, so the owner should add one).
5. Hold held-out or benchmark feedback; decide which feedback the improver can see per setting (B4, B.1).
6. Enforce budgets and count calls/tokens (A6, B.1 round budgets).
7. Provide credentials, inference and training interfaces, and keep them out of the editable surface (A.1).
8. Detect and record exposure of protected material and exclude it from update decisions (B.1 incident rule).
9. Persist durable records and mediate resumption from the journal (B.1, B7).
10. Compute any independent final evaluation and report the base-relative Δ (B5, Table 1).

---

## Open items after this extraction

- Benchmark-Guided GPQA row of RSI-Env Table 1 and appendix B.3 benchmark prompts not extracted.
- Dream-RSI Table 3 and Fig. 3 numbers partly lost in extraction (math stripped); only text, abstract and visible labels cited.
- No replay-vs-live rank correlation, no held-out replay split and no variance across independent discovery runs were found in the read sections for Dream-RSI. Treat its replay ranking as unvalidated until the owner tests it.
- RSI-Env enforcement of the controller boundary is not described in the read sections. Treat as a design claim.
