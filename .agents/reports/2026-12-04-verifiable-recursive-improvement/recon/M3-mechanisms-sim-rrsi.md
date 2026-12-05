# M3: Mechanism extraction for SIM (arXiv 2611.18856) and RRSI (arXiv 2609.24972)

- Date (UTC): 2026-12-04 16:03
- Input: R7 verification pass (`recon/R7-research-recursive-improvement.md`), not redone.
- Method: arXiv HTML fetched in the sandbox (`https://arxiv.org/html/2611.18856`, `https://arxiv.org/html/2609.24972`), math alttext preserved, then section-by-section extraction. Section numbers below refer to the paper's own numbering.
- Labels: **[D]** demonstrated (setting and numbers given), **[C]** claimed by the paper without a shown result, **[I]** my inference, **[G]** gap or not found in the paper.
- Code is not inspected. Both papers are fully described by their text, tables and equations, which is enough for reconstruction.

Correction to R7: R7 said RRSI's critic uses "a domain regex denylist plus LLM review, with bounded repair". I did not find a regex denylist or a repair step in the RRSI paper body or appendices. The critic is an LLM (Claude Opus 4.8, §4.1) that rejects task-specific content in the diff (§3.3, App. D.3). Treat the denylist and repair as unverified and possibly from the repo. Also, R7's "about 30% fewer policy tokens" matches the abstract's framing, but Table 2 gives 2.42M vs 3.80M tokens per trial for the workspace instance, which is 36% fewer. Both numbers are in the paper.

---

## Part A: SIM (Self-Improvement Memory)

Setting: harness optimization around a fixed policy model (weights frozen). Continual RSI (CRSI) continues optimization after a benchmark change (cross-dataset, policy fixed) or a policy change (cross-model, benchmark fixed). SIM is memory for the optimizer, not for the task-solving policy (§1, §3).

### A1. Problem-indexed improvement record (SIM record structure)

- **Source:** §3.2 Eq. (2), App. D.1, App. D.3 (JSON schema), Fig. 8–9 (stored examples).
- **Essential mechanism:** Experience is organized by root-cause hypothesis c_i, not by task or by round. Each entry is m_i = (c_i, [(a_ij, o_ij, p_ij)]_j). Attempts are indexed by j.
  - Per attempt, stored fields (App. D.3): `round`, `sample`, `accepted`, `backfilled`, `what` (edit description), `files`, `predicted` (task IDs expected to be fixed, recorded before evaluation), `fixed`, `missed`, `passed`/`total` (evolve-set trials), `domain`.
  - Per entry: `id`, `name` (the root-cause hypothesis), `opened_round`, `attempts[]`.
  - Per run: `next_id`, `carried_from` (source run, target run), `aliases` (merged IDs, e.g. P6 → P5).
- **Inputs → transformations → outputs:** Proposer names an existing root cause or a new one (§3.2) → after selection only the chosen candidate is written → entry is appended or created → merged into the existing entry if root-cause text is identical (D.1).
- **Problem resolved:** Target optimization "may repeat earlier attempts or change inherited components without knowing their purpose" (§1). The record gives the why, the predicted effect, and the measured effect.
- **Assumptions:** Root-cause text can be compared. The paper uses the proposer LLM to decide matches with no similarity model (D.1) [D].
- **Evidence [D]:** Cross-dataset (6 transitions), Figure 2 and Table 5. Full SIM finishes highest in all six, exceeding Harness Transfer by 2.43–4.35 points. Cross-model (Opus 5.5 → Gemini 3.8 Flash, 4 domains, Figure 3, Table 6): Full SIM beats Harness Transfer by 3.60–11.33 points. Workspace: 84.75 (Full SIM) vs 73.42 (Harness Transfer), both starting at 68.41.
- **Limitations/failure modes:**
  - The record is only the chosen candidate. "After selection, only the chosen candidate is recorded in e_t" (§3.2). **Rejected alternatives are not stored in SIM** [D, from text]. A candidate that was proposed and rejected leaves no entry in SIM. The "round's change manifest" is saved separately (D.1), but it is not part of SIM.
  - All entries are read in full each round with "no retrieval or truncation" (§3.2). This works at paper scale. It is an unexamined scaling limit [G].
- **Pseudocode / state sketch:**
  ```
  M = { c_i : [ {mod a_ij, rationale, predicted P_ij, fixed F_ij, missed X_ij, passed/total, domain, round, accepted} ... ] }
  round t:  C_t = Propose(H_t, F_t, D_t, M_t)        # proposer sees full M_t
            H_t+1, e_t = Select(H_t, C_t, ...)       # selector sees the same M_t
            M_t+1 = U(M_t, e_t)                       # append chosen attempt only; e_t = {} if none accepted
  ```
- **Works with API models?** Yes. Policy and optimizer were API models with frozen weights: Gemini 3.8 Flash as policy, proposer and selector; Claude Opus 5.5 as source policy and as an ablation proposer (§4.1, C.1, Table 7).
- **Minimal record fields for our evidence store:** entry_id, root_cause_text, opened_at, attempts[] with (edit_ref, rationale, predicted_task_ids, observed_fixed_ids, observed_missed_ids, pass_count, trial_count, eval_context{benchmark, policy_model, split, domain}, accepted, round_or_run_id). Store all accepted and regressing attempts. Rejected candidates are a deliberate extension (see Part C).
- **Independent verification:** Compare predicted vs fixed sets per attempt on the same evolve split. Re-run the cross-model/cross-dataset pairs with and without the record, matched budgets.
- **Realization:** **adaptation** (data design; no code is needed).

### A2. Predict-then-check outcome logging

- **Source:** §3.2 ("Predictions of which tasks an edit will fix are recorded before evaluation and checked afterward"), D.3 (`predicted`, `fixed`, `missed`), §4.4 (P3 "new outcomes add evidence to an existing diagnosis"), F.2 / Fig. 9 (P8: two selected attempts, neither fixed its predicted tasks; predictions "remain marked as unresolved").
- **Essential mechanism:** Each edit carries a falsifiable prediction at the task level. Prediction and observation are stored as separate fields. Predictions for the same task in different rounds are separate observations (D.3).
- **Inputs → outputs:** (edit, predicted task set) → after evaluation → (fixed ⊆ predicted, missed = predicted \ fixed, pass/total). Accepted status is recorded independently of whether predictions held: "accepted … even if some predicted fixes failed" (D.3).
- **Problem resolved:** Separates "the edit was accepted" from "the edit did what it said". This is the evidence that lets later rounds distinguish a repaired diagnosis from a mis-targeted edit.
- **Evidence [D]:** Figure 8 (P5, three source attempts, two with full fixes, one with 1/3 of predictions missed); Figure 9 (P8, 0 of 2 predicted fixed in each of two selected rounds). Qualitative only; no aggregate hit-rate reported [G].
- **Limitations:** Prediction is LLM-generated and not calibrated; no aggregate precision/recall of predictions is reported [G].
- **Pseudocode:**
  ```
  attempt = {predicted: P, fixed: F∩P, missed: P\F, passed: n_pass, total: n_total, accepted: bool}
  ```
- **Works with API models?** Yes.
- **Store fields:** predicted_task_ids, observed_fixed_ids, observed_missed_ids, pass/total, accepted.
- **Verification:** Compute per-attempt prediction precision and recall over the held-out split (not the evolve split, which is optimizer-visible).
- **Realization:** **independent realization** (simple to implement; the paper gives no formula beyond the sets).

### A3. Retain / revise / replace / remove, with prompt-level reuse rules

- **Source:** §3.3 ("They can retain, revise, replace, or remove harness modifications while keeping the earlier memory records"), App. D.2 (eight prompt rules), F.5.1 (predicates "that no longer fire are pruned rather than re-tuned"), F.5.4 Table 8 ("assumptions and heuristics that require reassessment in a new setting").
- **Essential mechanism:** The optimizer treats each entry as prior experience, not as a directive. D.2 rules (paraphrased from the paper's list, reproduced in order):
  1. Treat entries as prior experience, with flexibility to choose a different edit.
  2. Check the domain, benchmark and model behind each entry.
  3. Start with an existing diagnosis when it explains the current failure.
  4. Reuse the rationale and reassess the edit after a benchmark or model change.
  5. Revise, replace or override a harness modification when new evidence warrants it.
  6. Revisit a tested direction only when new evidence justifies it.
  7. Create a new problem entry when existing diagnoses do not explain the failure.
  8. Give task-specific evidence more weight in similar settings and less when both benchmark and model change.
- **Inputs → outputs:** (existing entries, current failures, inherited harness) → per-edit decision {retain, revise, replace, remove} → the record keeps the old attempts and appends the new one.
- **Problem resolved:** Inherited edits can be wrong for a new setting. Rule 8 is the explicit weighting rule: same-benchmark same-model evidence counts more.
- **Staleness/obsolescence [G]:** No timestamp decay, expiry or automated validity test. Staleness is handled by prompt rules 2, 4 and 8. The paper's own description of how inherited edits fail is in F.5 (e.g., "SMILES normalization … remains inactive on the target suite"; "Source predicates that no longer fire are pruned"). Detection is manual or by the LLM reading the entry's domain and model fields.
- **Evidence [D]:** Coding continuation with SIM "guides reuse and revision": with SIM the proposer keeps the completion gate's requirement and changes its implementation; without SIM, the run "tightens the gate, twice repairs completion deadlocks, and misattributes the inherited gate to its own first round" (§4.4, F.3). Qualitative, one pair.
- **Limitations:** Depends on the LLM reading the record correctly. No measure of how often it misclassifies an entry as still-valid.
- **Works with API models?** Yes.
- **Store fields:** eval_context (benchmark, model, split) on every attempt, so a reassessment rule can compare contexts.
- **Verification:** Hold the inherited harness fixed and vary benchmark/model; check whether retained edits stay useful on the held-out split.
- **Realization:** **adaptation**. Use the eight rules as the reassessment prompt. Staleness detection is an addition we would have to build [I].

### A4. Full-record vs root-cause-only ablation (what carries the benefit)

- **Source:** §4.2 ("Keeping the edit history and evaluation evidence thus helps beyond retaining the diagnosis alone"), §4.3.1, App. E.4.1, Tables 5–6.
- **Mechanism:** Three memory conditions from the same H_S: Harness Transfer (no SIM), Problem-Only Memory (root causes only, no modifications, outcomes or provenance), Full SIM (complete record, updated on target).
- **Evidence [D]:**
  - Cross-dataset: Full SIM beats Problem-Only Memory by 0.20–6.06 points in all six. Problem-Only vs Harness Transfer ranges from 1.82 below to 2.40 above (mixed).
  - Cross-model: Full SIM beats Problem-Only in all four domains.
  - Coding paired study (Table 3, §4.4): ten independent TB2.1 source runs, each continued to TB4 with and without SIM for 10 rounds. Start mean 18.36; No SIM 19.33; SIM 21.70; mean paired Δ = +2.36 (95% CI [1.05, 3.68]; t(9)=4.06, p=0.003; signed-rank p=0.006; d_z=1.28). SIM higher in 9 of 10 pairs (one −0.61).
  - Generation chain (Table 1, TB2.1 success rates): Gemini 2.5 Flash seed 17.8 → fresh RSI 21.4 → CRSI 22.4; 3.5 Flash 70.2 → 73.3 → 76.8; 3.8 Flash 87.2 → 88.9 → 90.5; **4 Argon 89.7 → 95.6 (fresh) → 94.8 (CRSI)**. CRSI loses on 4 Argon by 0.8. Report this.
- **Limitations:** Single run per condition outside coding (§Limitations). Coding is the only domain with repeated runs. The paper reports the "NoMemory" text-classification case as a counterexample to the early-gain story: Cold Start gains more (3.40 vs 2.20) but finishes lower (72.00 vs 73.60) (§4.2).
- **Works with API models?** Yes.
- **Store fields:** the full A1 record; a root-cause-only projection is a useful control.
- **Verification:** Run the same four-arm comparison in our stack. Use the paired-study design (independent source runs, paired continuations). Report 9/10-style counts, not just means.
- **Realization:** **independent realization** of the experimental design; the data design is **adaptation**.

### A5. Task memory vs improvement memory (distinction)

- **Source:** §1 (SIM is for the harness optimizer), §3, App. A subsections "Memory for task solving" and "Memory for harness optimization" (the paper's own split).
- **Mechanism:** Two memory classes. *Task memory* (Reflexion, Voyager, ExpeL, ReasoningBank, ACE) supports the agent executing tasks. *Improvement memory* (Meta-Harness, RRSI, Causal Improvement Graph, SkillHone, Turbo Harness, HarnessBank, and SIM) records why an optimizer edit was made, its predicted and observed effects, and evaluation context. SIM is in the second class.
- **Evidence:** The paper gives no head-to-head of task memory vs improvement memory [G]. The distinction is a framing choice.
- **Realization:** **design-informing only**. Keep the two stores separate so that the improvement store is never injected into the task policy's prompt.

### A6. SIM caveats relevant to our reconstruction

- Entries are merged on identical root-cause text, judged by the proposer (D.1). No similarity model.
- Single-run evidence outside coding; no repeated runs in the other three domains (§Limitations; C.4).
- Interfaces must be compatible across transfers; planning, token allocation and tool interfaces are held fixed (§Limitations).
- LLM-judge bias in workspace scores is acknowledged (Ethics Statement).
- Gain ranges vary by domain; a negative case exists (4 Argon; NoMemory text classification).

---

## Part B: RRSI (Regularized Recursive Self-Improvement)

Setting: iterative harness evolution with frozen policy; evolve split and held-out split; edits proposed by an LLM and selected by measured score. The paper's frame is regularization of the search trajectory, not restriction of the edit space (§3, §3.1). The L0 / L1 / L2 labels are analogies, not penalized objectives (§3.2, D.2).

### B1. Annealed edit-cardinality budget (proposal side, "L0-style")

- **Source:** §3.2 Eq. (4); App. D.2 Eq. (9) (‖z_t‖₀ ≤ b_t); Algorithm 1 line 4; E.1 (values).
- **Formula:**
  ```
  b_t = ceil( b_min + (b_max - b_min) * 0.5 * (1 + cos(pi * t / T)) )
  ```
  z_t ∈ {0,1}^|E_t| marks which atomic edits from the drafted pool E_t go into a candidate. Constraint: ‖z_t‖₀ ≤ b_t.
- **Parameters [D, Table 5]:** coding b_max=4, b_min=1, T=20; agentic workspace b_max=3, b_min=1, T=20; engineering design b_max=4, b_min=1, T=40. Pool size is about 80 edits per round (E.1).
- **Inputs → outputs:** (round t, horizon T, pool E_t) → candidate subset with ≤ b_t independently attributable edits.
- **Problem resolved:** An unconstrained proposer bundles unrelated edits, so a measured change cannot be attributed and the candidate can fit feedback idiosyncrasies (§3.2).
- **Assumptions:** Edits can be tagged with a component and hypothesis (Algorithm 1 line 11; D.2). Attribution improves as b_t → 1.
- **Evidence:** The budget is not ablated on its own. It is part of the proposal-side group in Table 2. Table 2 (agentic workspace; RRSI row: evolve 90.5, ID held-out 89.2, OOD avg 43.6, 2.42M tokens/trial):
  - Unregularized evolution: evolve 92.8, OOD 40.3, 3.80M tokens (both groups removed).
  - w/o acceptance regularizers: evolve 91.5, OOD 41.0, 3.59M tokens.
  - w/o proposal regularizers: evolve 90.7, OOD 41.9, 2.69M tokens. The text says this "costs only 0.2 points on the evolve split but 1.7 out of distribution".
  The group ablation cannot separate the budget from the stall reserve and the pruning targets.
- **Limitations:** Group ablation only [G]. Budget schedule is fixed in advance; not adaptive to measured noise.
- **Pseudocode:** see the rule set at the end.
- **Works with API models?** Yes. The proposer is an API model (Claude Opus 4.8 for the main experiments, Table/§4.1).
- **Store fields:** candidate_id, edit_ids[], round t, b_t value, component tag and hypothesis per edit.
- **Verification:** Count edits per candidate in the ledger; check that ‖z‖₀ ≤ b_t holds for every candidate. Ablate budget alone (fixed b=4 vs annealed).
- **Realization:** **independent realization** (a few-line schedule plus a per-candidate counter). The principle is directly portable.

### B2. Evidence-aware history and credit assignment

- **Source:** §3.2 ("Evidence-Aware Credit Assignment"); App. D.2 Eq. (10) (history record per edit: round, component, hypothesis, diff, ΔS, ΔC, accepted flag a_i ∈ {0,1}).
- **Mechanism:** Every evaluated candidate's edits are logged with their component ℓ, hypothesis h, diff d, measured ΔS and ΔC, and a_i = 1 iff the candidate won its round. Rejected mechanisms "remain negative evidence", and successful ones "retain explicit credit" (§3.2). The proposer conditions on the log.
- **Problem resolved:** Each evaluation is "another adaptive look at the same finite evolve set" (§3.2, citing Dwork et al. 2015). Repeatedly testing a falsified hypothesis spends search capacity and adds overfitting risk.
- **Inputs → outputs:** (L_t, evaluation results) → proposer context for round t+1, and the per-component summaries T_t and g_t (B4).
- **Evidence:** Qualitative (Table 8: R0-B rejected by cost; R8-B rejected by floor; the accepted R0-A is the only coding edit in its direction). No isolated ablation [G]. Table 9 compares accumulated final harnesses across methods on Harvey LAB but is not an ablation of this mechanism.
- **Limitations:** Attribution weakens while b_t > 1 (bundled edits share the candidate's measurement; D.2).
- **Works with API models?** Yes.
- **Store fields:** edit_id, component, hypothesis, diff_ref, ΔS, ΔC, accepted, round, candidate_id.
- **Verification:** Check whether a rejected hypothesis is re-proposed in later rounds (count repeats) with and without the log.
- **Realization:** **directly portable principle**; the log schema is **adaptation**.

### B3. Stall-triggered exploration reserve (diversity)

- **Source:** §3.2 ("Structured Exploration"); App. D.2 Eq. (13) (σ_t, U_t, m_draft); Algorithm 1 lines 5–8; App. D.3 Eq. (15–17) (novelty ν_t for structural components only); E.1 (w=3, m_draft=1 of m=2).
- **Mechanism:**
  - Stall test: σ_t = 1[Ŝ_t − Ŝ_{t−w} ≤ δ] (progress over the last w rounds within noise).
  - Unexercised components: U_t = K \ T_t, with K = {prompt, control_flow, config, output_plumbing, context_mgmt, client_tool, skill, memory, subagent} (Eq. 12).
  - When stalled, reserve m_draft candidate slots for edits in U_t.
  - Novelty bonus ν_t(H') counts structural component types (K_str = {client_tool, skill, memory, subagent}) touched by H' that have never appeared in a winning edit (Eq. 16). It applies only inside the noise band (B6).
- **Problem resolved:** Proposer collapse onto one edit family (e.g., repeated prompt rewrites) when the score stops moving (§3.2).
- **Evidence:** Not ablated separately [G]. Table 8, R2 (engineering): a "bounded recovery hint" for a recurring tool error was accepted, 122/244 → 128/244 passes, +1.6% tokens. The paper calls this a "small, task-agnostic control-flow fix" [D, single example].
- **Limitations:** Stall window w=3 is short relative to T=20; noise band δ is a noisy estimate. The novelty bonus is restricted to four structural types, so prompt and control-flow edits get no novelty credit (D.3).
- **Works with API models?** Yes.
- **Store fields:** round, σ_t flag, U_t list, reserved slot IDs.
- **Verification:** Track component coverage per round with and without the reserve; check whether reserved slots produce accepted edits.
- **Realization:** **independent realization** of the principle (diversity/entropy-style reservation). The exact novelty formula is directly portable.

### B4. Pruning of unproductive components ("L1-style")

- **Source:** §3.2 ("Lasso/L1-Style Structural Pruning"); App. D.2 Eq. (11) and (14); Algorithm 1 line 9; E.1 (n_prune = 4 coding and agentic, 5 design); Table 5.
- **Formula:**
  ```
  T_t  = { ℓ_i : i ≤ n_t }                         # components with at least one measured edit
  g_t(ℓ) = max{ ΔS_i : ℓ_i = ℓ, t − t_i ≤ n_prune }   # max(∅) = −∞
  B_t  = { ℓ ∈ T_t : g_t(ℓ) ≤ 0 }                  # delete targets
  ```
  The proposer receives B_t and any previously accepted edits tied to those components, and is instructed to remove unproductive machinery (D.2).
- **Inputs → outputs:** (edit history, window n_prune) → deletion targets for the next round.
- **Problem resolved:** Score-only evolution has no incentive to remove mechanisms, so harnesses accumulate. Removal is applied to discrete structure, not to a continuous penalty (§3.2).
- **Evidence:** Not ablated separately [G]. The pruner is one of the four mechanisms that act on cost, but the paper's claim that "the pruning rule removes growth that has stopped being paid for" is supported only by the combined Figure 4 comparison (RRSI lightest harness: 2.42M tokens/trial, 26.3 steps vs 27.3–34.6 for prior methods) [D].
- **Limitations:**
  - g_t uses ΔS measured on a candidate that may bundle several edits; attribution is only clean when b_t = 1 (D.2). A component could be deleted because its gain was masked by a co-bundled edit [I].
  - A component exercised once with a zero or negative measured gain is pruned. The window is short (4–5 rounds) so noise can drive deletion [I]; the paper argues the window is long enough (E.1).
  - "Strictly positive" is the threshold; the paper does not test a margin of δ.
- **Works with API models?** Yes.
- **Store fields:** component label per edit, ΔS per candidate, round index, deletion-target list per round.
- **Verification:** Log every deletion with its pre/post held-out score. Check that deletions do not reduce held-out score beyond δ.
- **Realization:** **directly portable rule** (≈10 lines).

### B5. Leakage critic before evaluation

- **Source:** §3.3 ("Leakage Screening"); Algorithm 1 line 12 ("the critic reads the diff, not the proposal"); §4.1 (critic is Claude Opus 4.8); App. D.3 (critic before full evaluation); §4.3 discussion of "the separation the leakage critic actually enforces" (accepted verdicts, round 19 example: predicted task names appear only in the rationale, not in the code).
- **Mechanism:** Read each candidate diff before evaluation. Reject edits that explicitly encode task names, entity names, task-specific values, answers, or logic specific to the evolve benchmark, and reject inert machinery. Generic prompt or tool-description improvements remain valid. Candidates that name the tasks they expect to fix are allowed if the diff does not contain that content.
- **Problem resolved:** Leaking candidates receive inflated evolve-set scores that would make them attractive to later rounds (§3.3).
- **Inputs → outputs:** (candidate diff, evolve-benchmark identifiers) → {admit, reject} before rollouts. Rejected candidates get no evaluation score (§4.1 "Proposals screened out before execution receive no rollout scores").
- **Evidence [D]:** 38 candidates screened in the coding run (§4.3, round-by-round verdicts). No false-positive or false-negative rate reported [G]. No ablation with the critic removed [G]. Table 9 shows accumulated harnesses of prior methods (Meta-Harness, TTHE) that "name no task" but are fitted to the evolve suite's grading genre. This is the failure mode the critic does not catch, which the paper states as "they would pass a check that only looked for [task names]" (§4.3).
- **Limitations:** A keyword check is not enough by the paper's own argument. Genre-level overfitting (rubric vocabulary, deliverable type) passes a name-only screen (§4.3, Table 9). The paper's critic is an LLM and has no published accuracy.
- **Pseudocode:**
  ```
  admit(diff) := not contains_task_specific_content(diff, evolve_ids, entity_names, answers, values)
                 and not inert(diff)
  ```
- **Works with API models?** Yes, the critic is an API model.
- **Store fields:** candidate_id, diff_ref, verdict, reason_code, reviewer model ID.
- **Verification:** Hand-label a sample of accepted and rejected diffs; measure precision and recall. Add a genre-level check (Table 9 failure mode) as a separate test.
- **Realization:** **independent realization** (LLM critic with a rubric). The principle is directly portable. The regex denylist in R7 is not in this paper [G].

### B6. Noise-adjusted acceptance floor and within-band rule

- **Source:** §3.3 ("Stability-Aware Acceptance") Eq. (5); App. D.3 (stability floor, within-band rule Eq. 17); Algorithm 2; E.1 (δ measured, not tuned); Table 5 (δ values); Table 6 (paired bootstrap); Table 8 (R8-B rejected by floor).
- **Formulas:**
  ```
  S*  = best evolve score so far (never decreases)
  δ   = empirical noise tolerance, measured from repeated evaluation of the unchanged base harness
  floor:        Ŝ(H') ≥ S* − δ                                         (Eq. 5)
  gain branch:  if ΔS = Ŝ(H') − Ŝ(H_t) > δ  →  require Eq. 7 (cost rule, B7)
  in-band:      if ΔS ≤ δ                    →  require w_s·ΔS − w_c·ΔC + w_n·ν_t(H') > 0   (Eq. 17)
  ```
  Coding sets w_s = 0, so a score rise within δ cannot alone make a coding candidate admissible.
- **δ values [D, Table 5]:** coding 0.017, agentic 0.004, design 0.020. E.1 gives their derivation in trials: coding = 3 passes of 89×k=178 trials; agentic = 60 criterion verdicts of ~14,100; design = 5 passes of 61×k=244. Design δ is the first percentile of a null built by half-splitting the base evaluation's own trials.
- **Problem resolved:** "The floor prevents the search from walking downhill through a sequence of regressions that are individually small enough to be mistaken for noise" (§3.3).
- **Evidence [D]:** Table 8, R8-B: "Rejected by floor: −2.81 points despite −13.6% cost". Table 6 gives paired bootstrap CIs for the gains (e.g., Harvey LAB evolve +1.1, CI [0.8, 2.1]; EngDesign +4.9, CI [1.8, 9.8]). Table 7: two independent repetitions agree within 1.8 points on TB2.1, and OOD average is 43.6 vs 43.7.
- **Limitations:**
  - δ must be measured on the same evolve set. The paper says it "must not be tuned" (E.1).
  - The floor is non-compensatory on score, but the within-band term allows cost or novelty to admit a candidate with ΔS slightly negative in agentic and design instances (w_s > 0). Check w_s, w_c, w_n values: they are not in the extracted Table 5 (see G below).
  - No ablation of the floor alone; the acceptance-side group ablation (Table 2) includes it along with the cost rule.
- **Works with API models?** Yes; needs repeated evaluations of the base harness (cost).
- **Store fields:** base_eval_runs[] (for δ), candidate score Ŝ, incumbent score, S*, δ, admission reason.
- **Verification:** Re-estimate δ from a fresh base run; check that accepted edits exceed δ on a second independent run.
- **Realization:** **directly portable rule** (the floor is one comparison; δ needs a measurement harness).

### B7. Token-cost rule (gain must pay for added cost)

- **Source:** §3.3 Eq. (6)–(7) ("Ridge/L2-Style Complexity-Aware Acceptance"); App. D.3 ("Acceptance when the gain exceeds the noise tolerance"); E.1 (calibration); Table 5 (β values); Table 2 and Figure 4 (cost evidence).
- **Formulas:**
  ```
  ΔS = Ŝ(H') − Ŝ(H_t)                               # scores are fractions in [0,1]
  ΔC = (Ĉ(H') − Ĉ(H_t)) / Ĉ(H_t)                    # relative change in policy tokens per trial
  if ΔS > δ:  admissible-on-cost iff  ΔC ≤ β0 + β1·ΔS          (Eq. 7)
  ```
- **Parameters [D, Table 5]:** β0 = 0.10 (coding), 0.10 (agentic), 0.15 (design); β1 = 44.5 (coding), 35.4 (agentic), 24.4 (design).
- **Calibration [D, E.1]:** β1 is expressed as a percentage allowance per additional pass (coding ≈ 25% per pass, 100 criteria for agentic, 10% per pass for design). Worked example: a candidate worth 7 passes gets 10 + 7×25 = 185% allowance; its measured 130% growth is admitted. A one-pass candidate gets 35%, and the same cost is refused.
- **Problem resolved:** "Additional inference cost must be justified by measurable performance improvement" (§3.3). Prevents unchecked growth in aggregate resource footprint.
- **Evidence [D]:** Table 2, workspace instance: RRSI 2.42M tokens/trial vs unregularized 3.80M, with OOD avg 43.6 vs 40.3. Removing the acceptance group: 3.59M tokens, OOD 41.0. Table 8, R0-B: rejected by cost rule (+1.69 points, +26.1% cost). Figure 4: RRSI lightest harness among evolved arms. Trajectory steps: 26.3 (RRSI) vs 27.3–34.6 (prior) (§4.3).
- **Limitations:**
  - The cost proxy is policy tokens, not wall time, tool calls or dollars. The paper says tokens are "a common measurable proxy" (§3.3).
  - β values were chosen on the evolve set and fixed; sensitivity not reported [G].
  - Cost rule applies to gain above δ only; within-band candidates use Eq. 17 instead.
- **Pseudocode:** see the rule set.
- **Works with API models?** Yes; token counts are returned by API calls.
- **Store fields:** candidate_id, Ĉ before/after (tokens/trial), ΔC, ΔS, β0, β1 used, admit/refuse.
- **Verification:** Re-run the unregularized-vs-regularized pair on our stack and compare tokens/trial and held-out score. Recompute the allowance from the candidate's own ΔS.
- **Realization:** **directly portable rule**; β values are task-specific and need calibration in our stack.

### B8. Selection: admissible set, best-of, incumbent fallback, monotone floor

- **Source:** Algorithm 2 (lines 14–19); App. D.1 Eq. (8); App. D.3 "Final round selection".
- **Mechanism:** Candidate H' is admissible iff floor (B6) ∧ cost branch (B7 or Eq. 17) ∧ domain guard g(H_t, H') (instance-specific, not described in the paper [G]). Among admissible, select argmax Ŝ. If none is admissible, H_{t+1} = H_t. Then S* ← max(S*, Ŝ(H_{t+1})).
- **Evidence:** The "incumbent always remains a commit" property (fast-forward branch) comes from the R7 summary of the repo, not from this paper; not verified here [G].
- **Realization:** **directly portable**.

### B9. Independent-run, held-out and bootstrap reliability checks

- **Source:** §3.3 and App. E.2 (task-level paired bootstrap, 10,000 resamples, percentile CI; independent repetition of search with only the proposer's randomness redrawn); Table 6; Table 7.
- **Mechanism:** Two sources of uncertainty are separated: evaluation uncertainty (resample tasks) and search uncertainty (repeat the full evolution run from the same base). Held-out and OOD sets are never consulted during configuration (E.1: "we never consult held-out or out-of-distribution benchmarks").
- **Evidence [D]:** Table 6 CIs (above). Table 7 repetition: TB2.1 evolve H0 74.2, run 1 80.2, run 2 82.0. The paper says the two runs differ by at most 1.8 points on any split, and by 0.6 or less on the other eight. OOD average 43.6 (run 1) vs 43.7 (run 2).
- **Realization:** **directly portable** principle; **independent realization** of the bootstrap is trivial.

### B10. Policy and backbone robustness of the evolved harness

- **Source:** §4.3 Table 3 (harness evolved separately with Claude Opus 4.8 and Gemini 3.5 Flash), Table 4 (harness evolved with Gemini 3.5 Flash run unchanged on Gemini 3.1 Flash Lite).
- **Evidence [D]:** Table 3: Opus 4.8 TB2.1 74.2 → 80.2 (+6.0), SWE-bench 82.0 → 83.8 (+1.8); Gemini 3.5 Flash TB2.1 64.6 → 78.7 (+14.1), SWE-bench 76.8 → 79.0 (+2.2). Table 4: unseen Gemini 3.1 Flash Lite TB2.1 11.2 → 14.6 (+3.4).
- **Limitations:** Small unseen-model sample (one model). Gains are reported on the authors' suites.
- **Realization:** **design-informing** (validation design). It is the transfer test we would reuse.

### B11. Accumulated-complexity observations (harness length vs performance)

- **Source:** §4.3 Table 9 (final harness of prior methods vs RRSI, Harvey LAB evolve → OOD); §4.3 "RRSI produces the lightest harness".
- **Data [D, anecdotal]:**
  - Meta-Harness: evolve 93.0 → OOD 40.6; a "730-word mandatory work method" injected as a standing system message. Best arm on evolve, +0.9 OOD over H0 (per the paper's text).
  - TTHE: evolve 91.1 → OOD 38.0; "roughly 8,500 words" in ten protocol blocks; ends 1.7 points below its start on OOD.
  - RRSI: evolve 90.5 → OOD 43.6; four accepted edits out of 32 evaluated candidates over 20 rounds.
  - Token cost: AHE 3.82M tokens/trial, 58% more than RRSI (2.42M) for 4.4 points less OOD (Figure 4 text).
- **Limitations:** Four data points, one benchmark. No controlled length-vs-performance curve [G]. The paper's claim is that accumulated content fits the evolve suite's genre; length is a proxy.
- **Realization:** **design-informing**. The paper gives no formula. Measuring harness length against OOD score on our own suites is a cheap check.

---

## Part C: Mechanisms not in the paper, to design around

- **Rejected alternatives in the improvement store.** SIM does not record rejected candidates (A1). RRSI logs a_i = 0 for admissible losers and records rejected edits in the history (B2, D.2). For our store, keep rejected candidates with their rejection reason. This matches the owner's requirement for unsuccessful alternatives.
- **Staleness.** SIM has no expiry; RRSI has no re-validation. We would add a reassessment trigger on any change to benchmark, model or harness interface (A3 rule 4).
- **Measured noise per evaluation context.** δ is per instance (B6). Re-measure δ when the benchmark or model changes.

---

## Part D: Synthesis

### D1. Minimal "improvement memory entry" field list (inference from SIM)

Marked **[I]**: synthesized from SIM Eq. (2), App. D.3 and the rules in App. D.2. Not a field list from the paper.

```
entry {
  entry_id            # stable ID; aliases[] for merged entries
  root_cause_text     # the diagnosis; proposer-judged match (no similarity model)
  opened_at           # round or run ID where first diagnosed
  attempts[] {
    attempt_id
    edit_ref          # pointer to the diff (not inline)
    rationale         # why the edit was proposed
    predicted_ids[]   # task IDs expected to be fixed, recorded BEFORE evaluation
    fixed_ids[]       # observed, subset of predicted
    missed_ids[]      # observed, predicted minus fixed
    pass_count, trial_count
    accepted          # selector chose it; may still have failed predictions
    eval_context {    # provenance: needed for reassessment (App D.2 rules 2, 4, 8)
      benchmark, split (evolve|held_out|ood), policy_model, harness_agent, domain
    }
    round_or_run_id
    cost { tokens_per_trial_before, tokens_per_trial_after }   # [I] from B7
    status            # retained | revised | replaced | removed (A3)
  }
  carried_from { source_run, target_run }   # transfer provenance
}
```

Additions beyond SIM, all **[I]**: `rejected_candidates[]` (Part C), `stale_reason` and `reassessed_at` (Part C), `contains_task_specific_content` verdict from the critic (B5).

### D2. RRSI acceptance and subtraction rule set (pseudocode)

Parameters are as in Table 5 and must be measured in our stack (E.1). The rules are the paper's; the grouping and the names are mine.

```text
# ---------- Calibration (before any run; never tuned on held-out or OOD) ----------
δ  := measured spread of repeated evaluations of the unchanged base harness
      (coding 0.017, agentic 0.004, design 0.020 in the paper; instance-specific)
T  := evolution rounds; k := trials per task per evaluation
b_max, b_min := initial and final edit budgets (paper: 4→1 coding/design, 3→1 agentic)
w  := stall window (3); n_prune := pruning window (4 or 5)
β0, β1 := cost allowances (paper: β0=0.10; β1=44.5 coding, 35.4 agentic, 24.4 design)
w_s, w_c, w_n := in-band weights (not extracted; coding paper uses w_s = 0)
S* := score of H0; history L := []

# ---------- Proposal side, each round t ----------
b_t  := ceil( b_min + (b_max − b_min) · ½ · (1 + cos(π·t/T)) )            # Eq. 4
σ_t  := 1 if (Ŝ_t − Ŝ_{t−w}) ≤ δ else 0                                   # stalled
T_t  := { component ℓ with ≥1 measured edit in L }
U_t  := K \ T_t                                                            # unexplored components
B_t  := { ℓ ∈ T_t : g_t(ℓ) ≤ 0 }, where g_t(ℓ) = max{ΔS_i : ℓ_i = ℓ, t − t_i ≤ n_prune}
        # delete targets: exercised, no positive measured gain in window
propose pool E_t (≈80 atomic edits) conditioned on L, F_t, B_t, and
        reserve m_draft slots for edits in U_t when σ_t = 1
candidates = { subsets of E_t with ‖z‖₀ ≤ b_t }                            # Eq. 9
for each candidate: tag each atomic edit with component ℓ and hypothesis h

# ---------- Pre-evaluation screen (leakage critic) ----------
for each candidate H' (read the DIFF, not the proposal text):
    if contains_task_specific_content(diff, evolve_ids, entity_names, answers, values)
       or inert(diff):
        reject(H'); continue            # no rollout score is produced

# ---------- Selection side, each round t ----------
A_t := ∅
for each surviving candidate H' (in parallel):
    Ŝ', Ĉ' := evaluate(H', evolve_set, k)
    ΔS := Ŝ' − Ŝ_t
    ΔC := (Ĉ' − Ĉ_t) / Ĉ_t
    ν  := #{ ℓ ∈ {client_tool, skill, memory, subagent} :
               ℓ touched by H' and never in an accepted edit before round t }   # Eq. 16

    # gain branch (clears noise band)
    if ΔS > δ:
        cost_ok := ΔC ≤ β0 + β1·ΔS                                  # Eq. 7
    # in-band branch (no credit for score alone)
    else:
        cost_ok := (w_s·ΔS − w_c·ΔC + w_n·ν > 0)                     # Eq. 17

    dom_ok := DomainGuard(H_t, H')                # instance-specific; not described in paper

    if (Ŝ' ≥ S* − δ) and cost_ok and dom_ok:     # floor, cost/novelty, domain
        A_t := A_t ∪ { H' }

H_{t+1} := argmax_{H' ∈ A_t} Ŝ'     if A_t ≠ ∅
         := H_t                      otherwise
S*      := max(S*, Ŝ(H_{t+1}))       # floor never moves down

# ---------- Record (evidence for later rounds) ----------
for each measured edit i in the round:
    L += (t, ℓ_i, h_i, d_i, ΔS_i, ΔC_i, a_i)  with a_i = 1 iff candidate was H_{t+1}
# rejected candidates are logged with a_i = 0 (the paper logs admissible losers with a_i = 0;
# rejected candidates are logged in the change manifest, not stated as part of L)

# ---------- Removal (subtraction) ----------
# Pruner: deletion targets B_t are reported to the proposer in round t+1, with the
# accepted edits tied to those components. The proposer is instructed to remove them.
# No separate acceptance test is applied to a deletion in the paper [G]. Its effect is
# measured by the next round's floor and cost tests.

# ---------- Final ----------
return H_T   (the incumbent; evaluated once on held-out tasks, not visible to the optimizer)
```

Notes on the rule set:
- The paper's text says the held-out set is run once with the champion (§3.3 and Table 6 bootstrap). The optimizer never sees its scores (E.1).
- Deletion acceptance is not gated by a separate test in the paper [G]; I flag this as a gap to close in our reconstruction.
- SIM's rules sit on top of this: its prompt rules (A3) decide whether to reuse or reassess an inherited edit, and its record (A1) supplies the evidence that the proposer reads.

---

## Gaps and items not verified

- RRSI regex denylist and "bounded repair" (R7) — not in the paper. Possibly in the repo; not checked.
- RRSI Table 5 does not list w_s, w_c, w_n. The paper says they are "reported in Table 5", but the extracted table lacks them.
- RRSI DomainGuard g(H_t, H') — not described.
- SIM staleness detection — none beyond prompt rules.
- SIM rejected-candidate recording — none in the record; the change manifest is a separate file.
- No isolated ablation for: budget annealing, stall reserve, novelty bonus, pruning, leakage critic, cost rule alone, floor alone (RRSI). Only the grouped ablation (Table 2) and the qualitative cases (Table 8) are reported.
- No false-positive or false-negative rate for the leakage critic.
- No precision or recall of SIM predictions.
- No numbers for SIM's scaling with entry count (full record is read every round).
- Repository code was not inspected. Realization types above are from the paper text alone.
