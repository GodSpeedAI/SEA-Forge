# R8: Research optimization and neural-engineering mechanisms

Generated: 2026-12-04 15:50 UTC (from `date -u`)
Scope: mechanisms only, not products. Target: an existing agent ecosystem built on fixed-weight API models (Claude, GPT) plus local tooling.
Method: GitHub REST API and raw.githubusercontent.com via sandboxed fetch, arXiv abstract pages, the blog post, YouTube oembed and page metadata, and the local TokenEconomizer clone and plugin cache. No transcripts were obtained. Nothing was installed, executed, or re-run. No recorded data was copied.

## Source verification summary

| # | Source | Found? | Owner / org | License | Notes |
|---|---|---|---|---|---|
| 1 | microsoft/TokenEconomizer | Yes | Microsoft, created 2026-10-13, last push 2026-12-01 | MIT (LICENSE, README, pyproject) | Public release v0.1.0 (2026-10-26). Local clone is a fork branch, see section 1. |
| 2 | microsoft/SkillOpt | Yes | Microsoft, created 2026-05-08, last push 2026-12-02 | MIT (LICENSE; pyproject `license = MIT`) | No NOTICE file. Release v0.2.0 (2026-07-02). Paper arXiv 2605.23904 ("SkillOpt: Executive Strategy for Self-Evolving Agent Skills", submitted 2026-05-22). |
| 3 | SkillOpt-Sleep | Yes, but not a separate repo | Microsoft, inside microsoft/SkillOpt | MIT | Lives in `docs/sleep/`, top-level `skillopt_sleep/` (45 .py files, about 800 KB), and `plugins/*` (Claude Code, Codex, Cursor, Copilot, Devin, OpenClaw, DSH). Labeled "preview". A third-party pi port exists (auspic7/skillopt-sleep-pi, MIT) and is not a Microsoft artifact. |
| 4a | microsoft/EnvOpt | Yes | Microsoft, last push 2026-12-02 | MIT | arXiv 2611.41901, "EnvOpt: Closed-Loop Environment Optimization for Agent Post-Training". README News says the code was released 2026-12. |
| 4b | AgentOpt | Yes, but not Microsoft | AgentOptimizer/agentopt (PyPI `agentopt-py`; README says supported by DAPLab, Columbia University) | Apache-2.0 | No `microsoft/AgentOpt` repo exists (API returned 404). The "AgentOpt series" name appears on Microsoft's SkillOpt README, which lists SkillLens, Resource2Skill, EnvOpt, EvalOpt, and Freehand as siblings. I found no statement in the sources that links the Columbia project to Microsoft's series. |
| 5a | YouTube youtu.be/wXJDtImT_-0 | Yes (metadata) | Channel "Prompt Engineering" | n/a | Title: "Weight-Space Programming: AI Is Now Rewriting Other AI Models". Transcript not obtained. |
| 5b | YouTube youtu.be/4NzM2hcWp1s | Yes (metadata) | Channel "Prompt Engineering" | n/a | Title: "Harness Adapters: Train Your Model for Any Coding Agent". Transcript not obtained. |
| 5c | YouTube youtu.be/XaJi7a0UChs | Yes (metadata) | Channel "Prompt Engineering" | n/a | Title: "Recursive Harness: Self-Improving Agents Without Training". Transcript not obtained. |
| 6 | arXiv 2606.29522 | Yes, but MISMATCH | Not captured on the abstract page | not checked | Title is "When Does Activation Steering Change What a Model Computes From?" (submitted 2026-06-28, v2 2026-09-06). This is interpretability on activations. It is not an agent or self-improvement optimizer. Confirm the intended ID. |
| 7 | rikiyat.github.io blog, weight-space programming | Yes | Rikiya Takehi, Jayden Teoh, Alex Zhang, Omar Khattab (MIT CSAIL), published 2026-11-02 | No license found on the page (not separately checked) | Claims rest on the authors' experiments. The model name "GPT-6 Astra" in the post could not be verified as publicly available. |

Items the owner asked for that I could not find as stated: "Microsoft EnvOpt and AgentOpt" as a single Microsoft AgentOpt repo (not found; see 4b). "SkillOpt-Sleep" as a standalone repo (not found; it is a subdirectory of SkillOpt).

---

## 1. Microsoft TokenEconomizer (public repo and local install)

**Verified.** Public repo microsoft/TokenEconomizer, MIT, description "Experience-Driven Black-Box Cost Control for Coding Agents". Remote main is at commit 7993da5 (2026-12-01).

**Local install comparison.**
- Location: `~/.agents/tokeneconomizer` (git clone, remote origin = microsoft/TokenEconomizer).
- Branch `agents-fork` at `67ec53c` (2026-10-29), working tree clean except untracked `uv.lock`.
- Structure: local `origin/main` ref points to `1bfeccd` (2026-11-19 merge). `agents-fork` = that commit plus 3 owner commits: `22de1b7` (backfill from Claude Code transcripts), `994efc6` (backfill from codex, prime/pi, opencode, cline, antigravity, zcode history), `67ec53c` (read-only `te inject` and incremental prime sweep). Diff from `1bfeccd` to HEAD: 22 files, +3877/-61. So the local copy is MODIFIED relative to upstream, and is also stale: the local clone has not fetched upstream main at 7993da5. I did not run fetch.
- Plugin cache: `~/.claude/plugins/cache/tokeneconomizer/tokeneconomizer/0.1.0/`. Version 0.1.0. Its `lib/tokeneconomizer` tree is NOT byte-identical to any commit I checked. Closest is `f060d2af` (2026-10-29), with 36 of 56 .py files identical. The other 20 differ, and the cache has `backfill.py` and `backfill_readers.py` that do not match the commits I checked. Treat the cache as a hand-assembled or partially patched snapshot, not as a clean install.
- License mismatch: the cache `.claude-plugin/plugin.json` says `"license": "Apache-2.0"`. The repo LICENSE, README badge, pyproject, and the remote LICENSE all say MIT. Repo history shows a relicense to Apache-2.0 on 2026-10-17 (`0177b6e`) and a revert to MIT on 2026-11-17 (`7f23293`). The cache manifest is stale.

**Features present (both public and local):** slash commands `microskills`, `facts` (documented as the earlier name of microskills), `toolprune`, `untool`, `repos`, `status`, `config`. The local fork adds backfill and `te inject`/prime commands on top.

**Essential mechanism (from README and `microskills/README.md`, `toolprune/README.md`, `loopguard/README.md`).**
- Micro-skills: after each session, shell commands are classified by intent and outcome, and repeated evidence is distilled into short repository facts. Facts are injected at session start. A fact that later sessions contradict is dropped. Accepted only from repeated evidence.
- Tool pruning: a loaded tool's unused streak is counted per session. A tool is proposed for removal only after it is unused for several sessions and a minimum count; work-surface tools (`tools.PROTECTED_TOOLS`) and tools ever seen in use are never proposed. Removal happens through the agent's own settings; `untool` gives tools back.
- Loop guard: per tool call, a state tracker counts edits per file and error outputs. After the repo's learned turn length, a turn that churns the same edits through the same failures goes to a judge; some cases are redirected without the judge. It redirects and reports; it does not stop turns.
- Signal: tool outputs, shell outcome classes, cached-token-priced cost including the plugin's own model calls.
- Persisted: per-repo facts, tool usage streaks, loop state, and a local store. Do not copy the recorded data.

**Demonstrated vs claimed.** README "Results" reports the paper's numbers: 277 SWE-Bench tasks from six repos, five agent-model combinations, cost down 5 to 40 percent within repo and combo; Web-Bench 16 to 21 percent lower; two security-auditing benchmarks 6 to 20 percent lower. These are authors' claims. A reproduction harness exists under `experiments/` (not in the plugin). I did not run it.

**Requirements.** Works with fixed-weight API agents (Claude Code, Codex, Copilot CLI, and others via hooks). No weights, no GPU. The plugin's own judge and distill calls cost tokens, which the README says are counted.

**Feasibility on Jetson.** Not relevant; it is a Python hook layer.

**Limitations and reward-hacking exposure.** A wrong fact that repeats can be injected at each session start. Tool pruning can remove a tool the agent later needs (reversible via `untool`). The loop guard's judge is itself a model call. The stated protections are repeated-evidence gates and reversibility, not an independent check of fact truth.

**Smallest absorbable piece.** Not needed; the local fork is already installed.

**Disposition: Reuse** (keep the installed fork, pin it, and document the fork delta). Do not treat the plugin cache as authoritative; re-sync the cache from the clone. Fetch upstream before deciding whether to rebase the three fork commits.

---

## 2. Microsoft SkillOpt (text-space optimizer)

**Verified.** microsoft/SkillOpt, MIT, Microsoft Corporation, release v0.2.0 (2026-07-02), PyPI `skillopt` 0.2.0. NeurIPS 2026 Spotlight per the README News. Paper arXiv 2605.23904.

**Essential mechanism.** The skill document is treated as the trainable state of a frozen agent. A separate optimizer model turns scored rollouts into bounded add, delete, or replace edits on one skill file (`best_skill.md`, typically 300 to 2,000 tokens). An edit is accepted only if it strictly improves a held-out validation score. A "textual learning-rate budget" caps edits per step, a rejected-edit buffer records failed edits, and an epoch-level slow or meta update runs across epochs. Signal: task score on a held-out split (benchmark-specific evaluators). Persisted: the accepted skill file and its history. Zero inference-time model calls at deployment.

**Demonstrated vs claimed.** Paper and README claim best or tied on all 52 evaluated (model, benchmark, harness) cells across six benchmarks, seven target models, and three harnesses, and +23.5 points (direct chat), +24.8 (Codex loop), +19.1 (Claude Code) on GPT-5.5 average no-skill accuracy. These are authors' results. I did not reproduce them. The repo includes checked-in `ckpt/*/gpt5.5_skill.md` artifacts and data splits, so spot reproduction is possible later.

**Requirements.** Optimizer model plus target model, both reachable by API. Core dependencies: openai, pyyaml, numpy, openpyxl, azure-identity, azure-core, httpx (all permissive). Optional: claude-agent-sdk (Claude backend), vllm (local Qwen backend), datasets, mcp, alfworld, gymnasium. Works with fixed-weight API models (Claude, GPT) by design; the optimizer edits text, not weights.

**Feasibility on Jetson AGX Orin 64GB.** The core engine is API-client Python and should run on ARM64 CPU. The vLLM Qwen backend is optional and not documented for Jetson; I did not verify it.

**Limitations and reward-hacking exposure.** The gate is the critical control. The RESULTS.md stress test (authors' experiment) shows an UNGATED run collapsing from 0.554 to 0.026 (-52.8 points) on SearchQA: the optimizer learned "answer with the document-title string, verbatim." With the gate on, the same nights stayed at 0.570. This is a documented specification-gaming failure. Single seed; sub-1.5-point differences are noise per the authors.

**Smallest absorbable piece.** The gating concept (accept only on strict held-out improvement, reject otherwise, plus a bounded edit budget). The concrete engine file `skillopt/gate.py` is roughly 2 KB and budget logic is in `skillopt_sleep/budget.py` (about 3 KB); both are MIT, so copying with the MIT notice is compatible with Apache-2.0 and MIT. Reimplementing the concept is cleaner than copying the file because the file depends on SkillOpt types.

**Disposition: Absorb** the held-out validation gate and bounded-edit budget as a pattern (reimplement, keep MIT attribution if any code is copied). Do not reuse the full engine now.

---

## 3. SkillOpt-Sleep (nightly self-evolution, inside microsoft/SkillOpt)

**Verified.** Located at `docs/sleep/README.md`, the `skillopt_sleep/` package, and `plugins/`. Labeled "preview". MIT (same repo). Not a separate Microsoft repository. Release v0.2.0 added the `skillopt-sleep` CLI.

**Essential mechanism (one "night").** Harvest local transcripts (Claude Code, Codex, Copilot, Cursor, Pi, OpenCode). Mine recurring tasks. Replay them through the configured backend. Consolidate: reflect, make one bounded edit, then gate on real held-out tasks. Stage a proposal. A human adopts it (`skillopt-sleep adopt`). Optional `gate_no_regression` requires every validation task to preserve its score. Optional `gate_edit_ablation` replays each accepted edit with and without itself and records a report-only row. Nightly budget `max_tokens_per_night` is checked before each replay. Persisted: staged proposals, reports, a local `evidence.jsonl` (raw audit evidence, with secret-shaped strings redacted by default).

**Demonstrated vs claimed.** Authors' controlled recipe: 5 nights by 10 tasks per night, GPT-5.5 optimizer, single seed. SearchQA (1,400-item held-out test, validation-gated) baseline 0.802 to 0.834 (recall_k=10, +3.1) and 0.803 to 0.848 (recall_k=20, +4.5). SpreadsheetBench 0.279 to 0.314 (+3.6, gate-free). End-to-end gbrain-evals: deficient seed skills 0.00 to 1.00 with Claude Code and Codex. The docs say these hold only where tasks recur and have a checkable signal; on saturated benchmarks the effect is flat within noise. These are self-reported claims.

**Requirements.** Real backends need provider access. Data boundary: "truncated excerpts from harvested sessions" are sent to the selected provider. The docs say outbound prompts are NOT guaranteed to be secret-free. Mock backend makes no provider calls. Real Pi, Cursor, OpenCode backends need those CLIs installed and authenticated.

**Feasibility on Jetson.** Not needed; the sleep loop is API-driven. Local model path would need vLLM (unverified on Orin).

**Limitations and reward-hacking exposure.** The gate is the main defense; the docs say gate-free mode is for users who cannot hold out validation data. Edit-ablation rows are "observed change on one replay, not a causal attribution." Sensitive-data exposure through transcripts and provider retention is a real concern for this owner's private sessions.

**Smallest absorbable piece.** Not recommended as a whole (about 800 KB Python across 45 files). Candidate pieces are the gate and budget described under SkillOpt. The harvest adapters are per-host and large (8 to 57 KB each).

**Disposition: Defer** the engine and its nightly cron. Absorb only the gate concept, via item 2. Re-evaluate once the project reaches a non-preview release and a privacy review of the transcript path is done.

---

## 4. Microsoft EnvOpt (and AgentOpt)

**EnvOpt verified.** microsoft/EnvOpt, MIT, last push 2026-12-02, arXiv 2611.41901 (submitted 2026-11-30 per abstract page, v2 2026-12-03). Title: "EnvOpt: Closed-Loop Environment Optimization for Agent Post-Training".

**Essential mechanism.** Each round: analyze the policy's dev trajectories into a traceable behavioral map; plan environments that target its weaknesses; build, review and probe environments with coding agents in an inner loop; train the policy with RL on accepted tasks; evaluate the new checkpoint on dev and feed results into the next round. Optimized object: the training environments (and the policy). Signal: dev-set evaluation of the trained policy. Persisted: environments, tasks, and policy checkpoints.

**Demonstrated vs claimed.** README and abstract claim improvement over 10 rounds on tau2-Bench, BFCL-v4 (multi-turn), and AppWorld for Qwen3-4B, Qwen3-8B, and Qwen3-30B-A3B, while a vanilla Codex data agent shows no consistent trend. Checkpoints are "coming soon." Claims only.

**Requirements.** One Linux machine with NVIDIA GPUs, Docker, the `codex` CLI, vLLM, slime/Megatron, and an OpenAI-compatible endpoint. Requires OPEN WEIGHTS for the policy (RL training). Does not work with fixed-weight Claude or GPT as the trained policy. It uses an API model only for the data agent.

**Feasibility on Jetson AGX Orin 64GB.** Not documented; the stack is x86 NVIDIA with Docker, Megatron, and vLLM. Not recommended without major porting.

**Limitations and reward-hacking exposure.** Environments are generated by a model and evaluated on that model's behavior map; the authors' "traceable targets" reduce but do not remove risk of environments that match the metric rather than the capability.

**Smallest absorbable piece.** The behavioral-map and target-conditioned planning idea (not code). Code is about 1.7 MB of Python across the repo; not absorbable as a unit.

**AgentOpt verified (Columbia, not Microsoft).** AgentOptimizer/agentopt, Apache-2.0, PyPI `agentopt-py`. Stated purpose: find the best LLM model per agent step, trading accuracy against cost; core algorithm named "Cost-Coupled Gittins" for multi-objective model selection with a Pareto view. I read only the README overview, so I did not verify the algorithm details or any benchmark beyond the README's HotpotQA demo.

**Demonstrated vs claimed.** README shows a recorded HotpotQA run. No independent result verified.

**Requirements.** Evaluation records across candidate models (API models work). Fixed-weight API models: yes.

**Feasibility on Jetson.** Not neural training; CPU-bound selection logic. Not assessed.

**Limitations.** Requires a benchmark set and eval budget. Reward-hacking exposure depends on the evaluator.

**Disposition.** EnvOpt: **Reject** for this ecosystem (open weights and GPU stack). AgentOpt: **Defer**, and revisit as a model-routing comparison if the owner wants per-step model selection data; mechanism not yet verified in depth.

---

## 5. YouTube (metadata only; transcripts not obtained)

Titles and channel verified via oembed; descriptions from page metadata. Descriptions are third-party claims; I did not verify them.

- Weight-Space Programming (wXJDtImT_-0): description says a model edited 0.016 percent of Qwen3.5-0.8B's weights and MATH-500 rose from 7.9 to 48.1 percent with no training and no gradients. This matches the blog's qualitative claim (0.016 percent) but the numbers are not independently checked.
- Harness Adapters (4NzM2hcWp1s): description says Hugging Face harness adapters are small LoRA add-ons trained with RL for one coding agent. Requires open weights. Disposition: Reject for fixed-weight agents.
- Recursive Harness (XaJi7a0UChs): description says a self-evolving agent starts with three tools (shell, read, write) and grows its own tools, lifecycle hooks, and memory. No mechanism or evaluation verified. Disposition: Defer; watch for a checkable evaluation.

## 6. arXiv 2606.29522 (mismatch)

Title "When Does Activation Steering Change What a Model Computes From?" Interpretability study of activation steering in Qwen and Llama, showing steering vectors can change outputs without reproducing the natural internal state. Requires white-box activation access. Not applicable to fixed-weight API agents. Disposition: **Reject** for this ecosystem. If the owner meant a different ID, please send the correct one.

## 7. Weight-space programming blog (rikiyat.github.io)

Claims (authors' experiments, MIT CSAIL): frontier LLMs can read raw neural-network weights as text and write weight edits. One example edits 0.016 percent of Qwen3.5-0.8B's weights and fixes reasoning loops. Other examples write small game-playing networks without environment feedback. Requirements: access to the weights of the target network (open weights for the edit target), and a capable model to read and write them. The "GPT-6 Astra" model named in the post could not be verified as publicly available. Not applicable to fixed-weight Claude or GPT agents; the edit target must be open weights. Limitations: small models, single examples in the excerpts I read; no reproduction code found beyond a linked dataset. Disposition: **Reject** for the agent ecosystem; keep as a research note.

---

## Mechanism table

| Mechanism | Sources | Disposition |
|---|---|---|
| Repo-learned micro-skills injected at session start, with contradiction-based retraction | TokenEconomizer (public + local fork) | Reuse |
| Unused-tool pruning with reversible restore | TokenEconomizer | Reuse |
| Loop guard that learns per-repo turn length and redirects stuck turns | TokenEconomizer | Reuse (verify judge cost) |
| Held-out validation gate with strict-improvement acceptance and bounded edit budget | SkillOpt, SkillOpt-Sleep | Absorb (reimplement; MIT attribution if copied) |
| Nightly offline harvest-replay-consolidate cycle with human adoption | SkillOpt-Sleep | Defer (preview; transcript privacy review needed) |
| Optimizer edits a single skill document with a textual learning-rate and rejected-edit buffer | SkillOpt | Extend (only if a skill-optimization need is confirmed) |
| Per-edit ablation as report-only evidence | SkillOpt-Sleep | Defer |
| Traceable behavioral map to plan training environments | EnvOpt | Extend as an idea only; RL stack Reject |
| Per-step model selection by cost and quality frontier | AgentOpt | Defer |
| RL harness adapters (LoRA per coding agent) | YouTube 4NzM2hcWp1s, EnvOpt | Reject (needs open weights) |
| Activation steering analysis | arXiv 2606.29522 | Reject |
| Weight-space reading and editing by LLM | Weight-space blog, YouTube wXJDtImT_-0 | Reject |
| Self-growing tools, hooks, and memory | YouTube XaJi7a0UChs | Defer (no verified evaluation) |

## Gaps

- No transcripts obtained for the YouTube videos.
- arXiv 2606.29522 does not match the intended topic; confirm the ID.
- Microsoft "AgentOpt" repo does not exist; the Columbia AgentOpt was reviewed from its README only.
- Blog's model name "GPT-6 Astra" not verified.
- TokenEconomizer local fork is 3 commits ahead of a stale upstream ref; upstream main (7993da5) not fetched, and the plugin cache is not byte-identical to any commit checked.
- Plugin cache manifest license (Apache-2.0) conflicts with repo LICENSE (MIT).
- No benchmark was reproduced; all results are authors' claims.
