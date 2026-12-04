# R7: Recursive self-improvement and experimentation mechanisms

- Date (UTC): 2026-12-04 15:52
- Scope: 8 sources (Karpathy autoresearch, 6 arXiv papers, Microsoft Self-HPO)
- Method: arXiv abs and HTML pages fetched via the sandbox; GitHub READMEs, LICENSE files and repo metadata fetched from raw.githubusercontent.com and api.github.com; autoresearch read from the local clone.
- Verification legend: VERIFIED = arXiv page resolves and title/authors match the request. "Not read" = I did not read the source code. Claims are marked as paper claims unless the paper or code shows a demonstrated result.

---

## 1. Karpathy autoresearch

**Verified.** Local clone at `~/projects/autoresearch`.
- Remote: `git@github.com:karpathy/autoresearch.git`. Branch `master`. HEAD `c2450ad` ("Guard against infinite loop when no training shards exist, fix README typo"). Recent log: c2450ad, 0be1e4f, ebf3578, 09ebea4, c12eef7.
- **License: the README says MIT, but there is no LICENSE file in the clone.** Treat the license as unverified until the upstream LICENSE is checked. Do not absorb code on the README claim alone.
- Files: `prepare.py` (~15 KB, constants, data, tokenizer, `evaluate_bpb`), `train.py` (~26 KB, the single file the agent edits), `program.md` (~7 KB, agent instructions), `README.md`, `analysis.ipynb`, `pyproject.toml`, `uv.lock`.

**Mechanism.** A coding agent edits `train.py` by hand, commits it, runs `uv run train.py > run.log`, and greps `val_bpb:` from the log. If `val_bpb` is lower, the commit stays and the branch advances. If it is equal or worse, the agent runs `git reset` to the start. Crashes are logged and the run continues. Each run is logged as a row in an untracked `results.tsv` (commit, val_bpb, memory, keep/discard/crash, description). The loop is "LOOP FOREVER" with no human stop.

**Evaluator protection.** `prepare.py` is marked "do not modify" in `program.md`. `TIME_BUDGET = 300` and `evaluate_bpb` are defined there. The agent is told not to edit it and not to add dependencies. **I found no enforcement in the files I read.** No hash check, file lock or separate evaluator process. The only control is the instruction. `train.py` imports the constants and the evaluator from `prepare.py`, so the agent could edit `train.py` to change the metric path.

**Demonstrated results.** The repo has a `progress.png` and an `analysis.ipynb`, and the README shows one sample summary with `val_bpb: 0.997900`. I did not reproduce or verify any run. There are no published aggregate results in the repo beyond that sample.

**Implementation requirements.** One NVIDIA GPU (README says tested on H100), Python 3.10+, `uv`, PyTorch. About 2 minutes of data prep. About 12 experiments per hour at 5 minutes each. Each run is a full small LLM training run.

**Limitations (from the repo and my read).**
- Metric is wall-clock-budgeted, so results are not comparable across hardware (the README says this).
- Single file, single metric, single GPU. No held-out evaluation beyond the fixed val split.
- Keep rule is strict greedy on one scalar with no noise floor. Small val_bpb differences within run-to-run noise can be kept.
- No memory of failed attempts beyond the TSV and git history.
- No protection against the agent editing the evaluator path.

**Smallest absorbable piece.** The keep/discard ratchet is a few lines of shell and git. There is no code worth copying. The pattern is the ratchet itself plus the TSV ledger. Absorbing it requires no license obligation if written fresh. Copying `program.md` text would need the license resolved first.

**Relevance.**
- (a) Bounded experiment loop: high. It is the simplest form: fixed budget, one metric, ratchet.
- (b) Recursive improvement of the process: low. The owner edits `program.md` by hand. The process does not improve itself.
- (c) Protecting the evaluator: low. It relies on an instruction only.

---

## 2. Dream-RSI (arXiv 2609.14858)

**Verified.** Title "Dream-RSI: Recursive Self-Improvement through Evolving Worlds". Authors Tong Zheng, Xidong Wu, Zheng Zhang and others (17 authors, Google/UMD/UVA affiliations). Submitted 14 Sep 2026, v2 6 Oct 2026. arXiv page and HTML both resolve.
- **Discrepancy:** the repo README (`zhengkid/Dream-RSI`) says the arXiv badge is "coming soon". The arXiv record exists, so the README is out of date.
- Repo: `github.com/zhengkid/Dream-RSI` (pushed 2026-10-23, ~1.6k stars). **No LICENSE file** (LICENSE, LICENSE.txt and NOTICE all 404 on `main` and `master`), and GitHub reports no license. Do not copy code.

**Mechanism.** A discovery process is recorded as a tree (each node keeps its generation history, filesystem snapshot and evaluation score). A lightweight orchestration layer makes exploration explicit (branching, parallel groupings, stopping). The key move is "replay": a new exploration policy is evaluated by traversing the already-recorded trees in different orders and with different subsets, without re-running the coding agent or the evaluator. The paper describes a budget-preference parameter rho in {0, 0.25, 0.5, 0.75, 1}, and each policy version is evaluated on every historical tree. The improved policy is redeployed online, which adds a new tree to the replay pool. The coding agent's weights are not changed.

**Evaluator protection.** Not a focus. The replayed outcomes are the evaluator outputs recorded earlier, so replay trusts past evaluations. I did not find a held-out or anti-gaming mechanism in the abstract or the README sections I read.

**Demonstrated results (paper).** 9 tasks in 4 domains. Algorithm engineering: 1.22x faster downstream runtime, 1.74x less discovery compute, 162x fewer calls than SimpleTES (on Gemini-3.1-Pro, per the figure alt text). GPU kernel engineering (KernelBench): 1.79x to 2.43x fewer generations at similar speed, or up to 2.09x higher performance at comparable budget. Harness optimization: over 8 points on Terminal-Bench 2.1 over the seed harness. The README says the comparison is against "Recursive Fixed Exploration unless a published system is named".

**Implementation requirements.** Compute is the discovery runs themselves (not reproduced). The orchestration layer is lightweight. Replay is cheap because it reads records.

**Limitations (my read).** I found no explicit limitations section in the HTML. Replay is only as good as the recorded trees. Outcomes are conditioned on the original policy's choices (off-policy). Gains are reported against the authors' own baselines and one set of models.

**Smallest absorbable piece.** The replay idea is a concept, not code. Nothing is licensed for copying.

**Relevance.**
- (a) Bounded loop over prompts/skills/tools: medium. The tree and replay idea applies if the owner records every attempt with its outcome.
- (b) Recursive improvement of the process: high. It tunes the exploration policy using history, with no online cost.
- (c) Evaluator protection: low to medium. Replay reuses past evaluator outputs, so it does not fix evaluator gaming, and it may amplify it.

---

## 3. Harness² (arXiv 2610.14224)

**Verified.** Title "Harness²: Recursive Agent Harnessing for an Open World". Authors Ruiyao Xu, Yanfei Chen, Zhongying CuiZhu and others (Google Cloud AI Research, Northwestern). Submitted 9 Oct 2026. arXiv and HTML resolve. HTML shows "License: CC BY 4.0".
- Repo: `google-research/harness2`. **Apache-2.0** (LICENSE fetched; GitHub API confirms). Pushed 2026-11-02. About 27k stars.

**Mechanism.** Two nested recursions, with model weights fixed. (1) Task-level recursion refines the current task's harness with a contrastive Propose-Probe-Compose step: propose edits, probe their behavior on the same task, and compose a refined harness from the behavioral contrasts. This works without ground-truth verifiers. It can be run in parallel or sequentially (budget k). (2) Harnessing-level recursion updates a persistent "improvement harness" with adopted harnesses and lessons from each task. The execution harness is decomposed into K=8 components (system prompt, guardrails, memory, skills, tool guidance, scripts, subagents, middleware).

**Evaluator protection.** Says explicitly that it does not assume ground-truth verifiers. It uses execution traces and model judgments. The paper notes that model judgments and traces "can guide revision without establishing correctness". Its baselines (pairwise output judgments, RHI) are described as weaker proxy signals.

**Demonstrated results (paper).** Across three professional benchmarks and four model-harness configurations (GLM-5 and Gemini 3.5 Flash). Single step gains: up to 11.5 points on WorkBuddy-Bench, 4.5 on JobBench, 11.8 pp on LAB (partial pass rate). Parallel recursion adds up to 3.9, 4.2 and 6.7 points on those benchmarks. Gains grow with the task-level recursion budget k. The paper says Harness² beats Meta-Harness in every domain at k=5.

**Implementation requirements.** Agent executor, a harness editor, probes, a composer and an experience reflector. The repo has benchmark guides (`docs/BENCHMARKS.md`) and a CLI (`harness2 --bench jb --k 1 --mode parallel`). Per the README, executor network access is unrestricted and Codex runs with its sandbox. Compute cost scales with k. I did not run it.

**Limitations (my read).** I read the README and abstract, not the full limitations section (which exists in the paper under "Limitations" and "Future Directions"). Gains are reported on the authors' benchmarks. Budget grows cost linearly with k.

**Smallest absorbable piece.** The Propose-Probe-Compose step and the improvement-harness pattern are design ideas. Apache-2.0 permits copying with attribution and the NOTICE file if one exists. I did not check for a NOTICE file in this repo.

**Relevance.**
- (a) Bounded loop over prompts/skills/tools with fixed-weight models: high. This is the closest match to the owner's setting: harness components (prompt, memory, skills, tools) edited with a fixed model.
- (b) Recursive improvement of the process: medium-high. The harnessing level stores lessons across tasks.
- (c) Protecting the evaluator: low. Ground-truth is avoided, which means it is exposed to judge bias.

---

## 4. Self-Improvement Memory, SIM (arXiv 2611.18856)

**Verified.** Title "Self-Improvement Memory Enables Continual Recursive Self-Improvement". Authors Xin Yu, Fei Xia, Jiaqi Pan and others. Submitted 13 Nov 2026, v2 29 Nov 2026. arXiv and HTML resolve.
- **Code: no repo link found in the HTML.** I did not search for a repo. Not verified as released.

**Mechanism.** Continual Recursive Self-Improvement (CRSI) continues an existing harness optimizer across compatible benchmarks or policy models. SIM is memory for the optimizer, not the task-solving policy. It groups harness edits by recurring harness problem and records each edit's rationale, predicted outcome, observed outcome and evaluation context. New attempts extend the history. Memory is inherited on transfer and updated during the target optimization.

**Evaluator protection.** The ethics statement names the risk directly: "A self-modifying harness could satisfy an evaluator without solving the intended task." Mitigations described: held-out feedback is kept away from the optimization agents, each benchmark's verifier or judge is identified, and an accepted edit that failed to repair its target tasks is reported (Appendix F.2). It also notes LLM-judge bias in workspace scores.

**Demonstrated results (paper).** Four domains. Paired continuations with SIM over ten independent coding source runs: +2.36 points average final score over harness-only continuation, p=0.003 (paper's stated test). It also reports higher final scores than harness-only and root-cause-only continuation in cross-dataset and cross-model comparisons. Independent repetitions were only run for coding; other domains used one run per condition.

**Implementation requirements.** Budget not fully reproduced. The paper uses a fixed optimizer and planning procedure. Memory is a structured store of edits.

**Limitations (paper's own).** Single run per condition outside coding. Planning, token allocation and tool interfaces are fixed. Future work named by the authors: more repeated runs and longer transition sequences.

**Smallest absorbable piece.** The memory schema (recurring problem, rationale, predicted vs observed, evaluation context) is a data design, not code. It is straightforward to reimplement.

**Relevance.**
- (a) Bounded loop: medium. Memory of failed attempts is the piece that matters.
- (b) Recursive improvement of the process: high. The memory is for the optimizer, which is the "improve the improvement process" part.
- (c) Protecting the evaluator: medium. It states the risk and keeps held-out feedback away from the optimizer, but does not describe a mechanism beyond that.

---

## 5. RRSI (arXiv 2609.24972)

**Verified.** Title "RRSI: Regularized Recursive Self-Improvement of Agent Harnesses". Authors Peng Xia, Rujun Han, Zifeng Wang and others (includes Tomas Pfister and Chen-Yu Lee; affiliations not checked). Submitted 21 Sep 2026, v3 4 Oct 2026. arXiv and HTML resolve.
- Repo: `google-research/rrsi`. **Apache-2.0** (LICENSE fetched; GitHub API confirms). Pushed 2026-09-23. About 1.9k stars.

**Mechanism.** Harness edits are proposed and selected in rounds. Proposal side: an annealed budget caps how many independent edits one candidate can bundle; the proposer sees the full edit history so a falsified hypothesis is not redrawn; a stalled run is pushed toward components never exercised. Selection side: a critic screens each candidate for suite-specific logic before it is evaluated (a domain regex denylist plus LLM review, with bounded repair); a noise-adjusted floor blocks gains within evaluation variance; a cost rule requires added inference tokens to be paid for by measured gain; a pruner removes components that stop helping. Candidates are drafted and evaluated in git worktrees off `evolve/<domain>`; an accepted candidate fast-forwards the branch, so the incumbent is always a commit. Each edit is logged with its component, hypothesis, score and cost change, and verdict.

**Evaluator protection.** Explicit and the most concrete of the set. The critic is a leakage screen that runs before evaluation. Splits are fixed (`evolve_ids`, `heldout_ids`, `smoke_ids`). A held-out set (40 tasks in workspace) is run once with the champion. Task-level paired bootstrap and an independent repetition of the search are used to check reliability (Appendix E.2).

**Demonstrated results (paper).** Eight benchmarks across coding, agentic workspace and engineering design (Terminal-Bench 2.1, SWE-bench Verified, Harvey LAB, JobBench, GDPval, APEX-Agents, EngDesign, Frontier-Eng). Up to +6.0 points on the evolve split, up to +4.3 on five out-of-distribution benchmarks. Harness uses about 30% fewer policy tokens than unregularized evolution. Example in README: Harvey LAB ID held-out 86.9 to 89.2 (+2.3).

**Implementation requirements.** Git, worktrees, domain adapters (`Domain` class), an LLM proposer, analyst and critic. Benchmark runs are the cost driver. Not reproduced.

**Limitations.** Appendix A ("Limitations") exists; I did not read its content. Gains are reported against the authors' domains. The noise floor depends on repeated evaluation, which costs compute.

**Smallest absorbable piece.** Three pieces are useful and small: the noise-adjusted acceptance floor, the annealed edit-bundle budget, and the worktree-plus-fast-forward ratchet. Apache-2.0 requires keeping the license and any NOTICE. Copy only with attribution.

**Relevance.**
- (a) Bounded loop: high. It is a fixed-model harness loop with acceptance rules, held-out checks and a ledger.
- (b) Recursive improvement of the process: medium. The proposer uses history and the pruner removes stale edits, but the meta-level is not tuned.
- (c) Protecting the evaluator: high. Leakage screen, held-out split, noise floor, token cost rule.

---

## 6. RSI-Env (arXiv 2611.01736)

**Verified.** Title "RSI-Env: An Open-Ended Environment for Recursive Self-Improvement of Agents". Authors Wanying Qu, Zhiyuan Fan, Jiyao Liu and others. Submitted 1 Nov 2026. arXiv and HTML resolve.
- **Code: no repo link found in the HTML.** Not verified as released.

**Mechanism.** A persistent environment where the target model's weights and its executable harness (prompts, tool policies, context, memory, runtime logic) are both modified. An independent Host Controller manages services, evaluation and versioning. It checks whether a candidate is valid and executable before registering it as the successor. Under the "Self" setting, each accepted model-harness version becomes the improver for the next round. Failed attempts and diagnostics are kept as state. Acceptance means "valid and executable". Capability changes are measured independently and are not used to accept intermediate updates. Three settings vary goal specificity and access to benchmark feedback: Open-General, Capability-Directed, Benchmark-Guided. Two fixed external Teachers are compared with Self.

**Evaluator protection.** Partial but explicit separation: the Host Controller owns evaluation and versioning. The improver does not accept its own updates on capability. Benchmark feedback access is varied across settings, which is a useful experimental control.

**Demonstrated results (paper).** Starting from Qwen3.8-27B with a minimal harness (as written in the abstract). Open-General Self: GPQA Diamond 65.2 to 73.2; AIME 2026 53.3 to 56.7. Knowledge Self: SimpleQA 82.0 to 85.0 to 88.0 across successive updates. The abstract says all three Capability-Directed runs gained, and that benchmark guidance and Teacher benefits vary by task. I did not check the number of runs or the variance.

**Implementation requirements.** Model training and harness modification in one environment. Requires training compute for the model side. Heavier than the other sources.

**Limitations (paper's own).** "challenges in preserving gains across capabilities". Gains are described as "within the studied runs".

**Smallest absorbable piece.** The Host Controller separation (validity check vs capability measurement) is a design pattern, not code.

**Relevance.**
- (a) Bounded loop over prompts/skills/tools with fixed weights: low to medium. It assumes training is available.
- (b) Recursive improvement of the process: high. The accepted system is the next improver.
- (c) Protecting the evaluator: medium. The Host Controller and the split between acceptance and measurement are relevant.

---

## 7. The Last AI Built by Humans (arXiv 2609.11873)

**Verified.** Title "The Last AI Built by Humans: Toward Genuine Recursive Self-Improvement". Authors Yi Duan, Ying Liu, Zirui Tang and about 30 others. Submitted 10 Sep 2026, v3 22 Sep 2026. arXiv and HTML resolve.
- **No code. This is a survey and position paper.**

**Mechanism.** No mechanism of its own. It defines RSI as "an autonomous, closed-loop process in which an AI system identifies its own limitations, develops and validates improvements, and uses the resulting capabilities to improve the improvement process itself". It lays out a roadmap of autonomy levels (improvement execution, improvement strategy, experience acquisition, environment adaptation, recursive meta-improvement) and a Headroom-Closed Index (HCI) for diagnosing LLM limits.

**Evaluator protection.** Not addressed as a mechanism.

**Demonstrated results.** "Preliminary empirical evidence" is referenced but not presented here. The paper cites vendor claims (for example, OpenAI reporting 100x growth in research compute on coding inference, and GPT-5.6 Sol designing experiments). **These are secondhand claims from the paper's citations. I did not verify them.**

**Implementation requirements.** None.

**Limitations.** It is a framing paper.

**Smallest absorbable piece.** None.

**Relevance.** Framing only. The autonomy-level taxonomy is useful vocabulary for the owner's document. It does not change any design decision.

---

## 8. Microsoft Self-HPO (arXiv 2610.22791 and MSR-Orchard/Self-HPO)

**Verified.** Title "Self-Evolving Coding Agents via Harness-Policy Optimization". Authors Zhepei Wei, Wenlin Yao, Baolin Peng and others (the repo org and LICENSE indicate Microsoft; the paper's affiliations were not checked). Submitted 16 Oct 2026. arXiv and HTML resolve.
- Repo: `github.com/MSR-Orchard/Self-HPO`. **MIT, Copyright Microsoft Corporation** (LICENSE fetched; GitHub API confirms). Pushed 2026-10-19. About 72 stars. I read the README only; I did not clone the repo or read the scripts.

**Mechanism.** Alternating rounds. H-step: the current policy analyzes its own failures and proposes harness revisions; the best candidate becomes the harness. P-step: RL updates the policy under the selected harness. Tasks that the policy never solves become the search set for the next H-step. HPO (the variant with Claude Opus 4.8 as proposer) is compared against Self-HPO (the policy proposes its own harness).

**Evaluator protection.** Not a focus. The evaluation is SWE-bench resolve rate on fixed splits. I did not find a leakage or held-out mechanism in the README.

**Demonstrated results (paper and README).** Qwen3.5-35B-A3B, average resolve rate across SWE-Bench Verified, Multilingual and Pro: base 57.8; Self-HPO 64.8 (abstract and README). **The README table also shows HPO with the external Opus proposer at 66.3**, which is higher than Self-HPO's 64.8. The paper's claim is that the self-proposer "consistently outperforms harness-only and policy-only baselines", and that a stronger external proposer gives a further boost. The README table therefore shows the self-proposer is not the best configuration in the released numbers.

**Implementation requirements.** 8 B200 GPUs for evaluation and training (README). SGLang serving. Sandbox service via Orchard (`SANDBOX_BASE_URL`, `SANDBOX_API_KEY`). Heavy.

**Limitations.** Requires RL training (P-step), so not usable with fixed-weight proprietary models. The README table is the only result I checked.

**Smallest absorbable piece.** The "search set = tasks the policy failed" rule is a one-line idea. MIT allows copying with the copyright notice.

**Relevance.**
- (a) Bounded loop with fixed-weight proprietary models: low. The P-step needs weight updates.
- (b) Recursive improvement of the process: high. The policy proposes its own harness and the failure set is updated each round.
- (c) Protecting the evaluator: low. No mechanism.

---

## Cross-source mechanism table

| Mechanism | Sources that use it | Notes |
|---|---|---|
| Fixed time or compute budget per trial | autoresearch (5 min wall clock); Dream-RSI (budget-control rho); Harness² (recursion budget k); SIM (fixed optimization budget); RRSI (annealed edit budget); RSI-Env (compute budgets via benchmarks) | autoresearch is the only one with a fixed wall-clock trial. Others budget by edits, rollouts or recursion steps. |
| Keep/discard ratchet (advance only on improvement) | autoresearch (strict, greedy); RRSI (accept only above noise floor, fast-forward branch); RSI-Env (accept if valid and executable); Self-HPO (best H-step candidate kept) | autoresearch has no noise floor. RRSI is the most careful version. |
| Discovery tree / replay of history | Dream-RSI (replays recorded trees); RRSI (edit history and proposer bookkeeping); autoresearch (git history and TSV as a linear chain) | Dream-RSI reuses outcomes without re-running. |
| Held-out evaluation split | RRSI (heldout_ids, OOD benchmarks); SIM (held-out feedback withheld from optimizer); Harness² (benchmarks, held out by design); Self-HPO (fixed benchmark splits only) | Only RRSI and SIM state the separation clearly. |
| Memory of failed attempts | autoresearch (TSV only); SIM (structured edit memory with predicted vs observed); RRSI (proposer conditioned on edit history, falsified hypotheses not redrawn); Harness² (improvement harness with lessons); RSI-Env (failed attempts retained as state); Dream-RSI (full node history) | SIM is the most explicit about why an edit was made. |
| Meta-optimization of search strategy | Dream-RSI (replay tunes exploration policy); Harness² (harnessing-level recursion); SIM (memory for the optimizer, not the policy); RSI-Env (Self makes the improver the target system); Self-HPO (policy is its own proposer) | This is the "recursive" part. |
| Leakage / gaming screen before evaluation | RRSI (critic with denylist and LLM review); SIM (names the risk, withholds held-out feedback); RSI-Env (acceptance separated from capability measurement) | Only RRSI has a concrete pre-evaluation screen. |
| Noise-adjusted acceptance / variance floor | RRSI; SIM (paired test across runs, p=0.003) | autoresearch and most others accept on raw score. |
| Cost or token rule on accepted edits | RRSI (added tokens must be paid for by gain) | Relevant to the owner's bounded-cost goal. |
| Separate validity check from capability measurement | RSI-Env (Host Controller); RRSI (critic vs evaluate) | Pattern for protecting the evaluator. |
| Weight updates required (RL) | Self-HPO (P-step); RSI-Env (model side); Dream-RSI (no, zero gradient steps on the agent) | Excludes fixed-weight use for these. |

## Summary of what matters for the owner

- Closest to fixed-weight, bounded-loop work: Harness² (Apache-2.0) and RRSI (Apache-2.0). RRSI is the strongest on evaluator protection and acceptance rules.
- Simplest absorbable pattern: autoresearch's ratchet and ledger (license unresolved, no LICENSE file in the clone).
- Memory design: SIM (no code verified).
- Do not absorb: Self-HPO and RSI-Env (need weight updates). Dream-RSI has no license on its repo.
- Verification gaps: SIM and RSI-Env have no verified code. The Last AI Built by Humans paper's vendor claims are unverified. Dream-RSI's README says "coming soon" for arXiv, but the arXiv record exists.
