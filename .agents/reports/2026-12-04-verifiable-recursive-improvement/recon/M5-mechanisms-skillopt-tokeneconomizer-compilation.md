# M5: Mechanism extraction, SkillOpt / SkillOpt-Sleep, TokenEconomizer + RealityTrace, cognitive compilation

Generated: 2026-12-04 16:11 UTC (from `date -u`)
Scope: functional mechanisms only, for reconstruction in an agent ecosystem that uses fixed-weight API models, case records, evidence records (RealityTrace, `~/projects/sxr`) and governed settlement. Not a code-reuse assessment.
Prior pass read: `recon/R8-research-optimization-neural.md` (source verification, licenses). `recon/R1-global-environment.md` does not exist yet and was not used.

## Method and labels

- Public sources: `microsoft/SkillOpt` at `main` (raw files and tree via GitHub API, fetched in a sandbox), arXiv abstract and HTML for 2605.23904, 2610.22732 (TokenEconomizer paper) and 2606.29522, and the Weight-Space Programming blog.
- Local sources: `~/.agents/tokeneconomizer` (branch `agents-fork`, HEAD `67ec53c`), `~/.agents/lib/te-rt/` (the TE to RealityTrace drainer), `~/.agents/state/te/` and `~/.agents/state/rt/` (stores), `~/.claude/settings.json` (hook wiring, names only), `~/projects/sxr/sxr-cli/src/agent_event.rs`, and `~/.agents/state/build/adr/ADR-002`, `ADR-005`.
- No recorded data, transcripts, prompts or credentials were copied. Store checks report schemas, field names, counts and newest timestamps only.
- No code was run and nothing was installed or re-run. Every "demonstrated" below means the code or data text was read, not that a behavior was executed.
- Labels: **[demonstrated]** = read in source or local data (structure and counts); **[claimed]** = authors' paper, README or blog result, not reproduced; **[inference]** = my reasoning.
- `~/.agents/hooks/` is empty. `~/.agents/hooks` gives no signal.

---

## Part A. SkillOpt and SkillOpt-Sleep

### A0. Corrections and additions to R8

1. **The ungated collapse has a specific cause.** R8 says "ungated run collapses 0.554 to 0.026". `docs/sleep/RESULTS.md` section 1 and section 5 show the setting: GPT-5.4-nano target, SearchQA, optimizer GPT-5.5, **single-sample (degraded) reflection**, one seed, five nights. Section 5 says the early engine collapsed the K dream rollouts into one cached sample, so contrastive reflection never fired. After the fix, the same gate-free cell goes 0.554 to 0.586 (+2.7) **with no gate** [claimed, single seed]. The collapse is therefore evidence that an ungated loop plus a weak feedback signal is harmful. It is not evidence that every ungated loop collapses.
2. **The held-out set is reused for every accept decision.** R8 describes "accept only if it strictly improves a held-out validation score". Code: in `skillopt_sleep/consolidate.py`, each accepted trial sets `base_score = cand_score` and `current_pairs = pairs` (lines 635-636), so the baseline ratchets on the same validation tasks. The final decision then reuses the same validation tasks (lines 728-736: `final_pairs = current_pairs`). The only independent measure is the optional test split, and its default is `test_fraction: 0.0` (`skillopt_sleep/config.py:48`). The research loop has the same shape: the selection split is reused at every step (`skillopt/engine/trainer.py:1164`, `sel_cache`). **[demonstrated, code] [inference: selection overfit on validation is the default risk]**.

### A1. Online optimization loop (research repo `skillopt/`, paper 2605.23904)

**Source:** arXiv 2605.23904 (section 4.2 "Gate strictness"; Table 3); `skillopt/engine/trainer.py`; `skillopt/evaluation/gate.py`; `skillopt/gradient/*.py`.

**Essential mechanism.**
- Trigger: a fixed schedule, not an event. `steps_per_epoch = ceil(train_size / (batch_size * accumulation))` (trainer.py:946). Each step runs rollouts on a training batch, reflects, merges patches, selects, builds a candidate skill, and evaluates it on the selection split (trainer.py:1608-1629).
- Edit proposal: a separate optimizer model turns scored rollouts into bounded `add | delete | replace` edits on one document (`best_skill.md`, about 300 to 2,000 tokens). Edits are hierarchically merged and ranked (`gradient/aggregate.py`, `optimizer/clip.rank_and_select`).
- Acceptance: `evaluate_gate` (gate.py:205) accepts a candidate iff `cand_score > current_score` (strict). `accept_new_best` is set when `cand_score > best_score`. Ties are rejected (paper section 4.2: "ties are rejected and the deployed skill never silently drifts").
- Textual learning-rate budget: `max_lr = edit_budget`, `min_lr = min_edit_budget` (default 2), with an optional scheduler (trainer.py:970-972). Paper: `L_t` swept over {1,2,4,8,16}; "any moderate, bounded edit budget already beats" unbounded rewrites [claimed].
- Rejected-edit buffer: rejected edits are written into a per-epoch step buffer (`_format_step_buffer`, trainer.py:639-680) and shown to later steps as negative feedback.
- Epoch-wise slow/meta update: a markup-fenced protected region that step-level edits cannot overwrite (paper 4.2). The meta skill lives only in optimizer context and is not shipped.
- Provenance: `edit_apply_report.json` per step records per-edit accept or skip (paper 4.2) [claimed as design; code path not traced in full].

**Inputs → transforms → outputs.** (training tasks, current skill, rollout traces) → reflect → bounded edit list → apply → selection rollout → gate → (new skill, step buffer, history). Output: one skill document and an audit trail.

**Problem resolved.** Skill documents drift or overfit when a model rewrites them freely. The gate and the budget bound per-step damage.

**Assumptions.** Selection tasks are representative of the deployment distribution; a usable scalar score exists; the optimizer model is stronger than or different from the target.

**Evidence.**
- Paper: best or tied on 52 cells (6 benchmarks, 7 target models, 3 harnesses); +23.5 (direct chat), +24.8 (Codex loop), +19.1 (Claude Code) on GPT-5.5 average no-skill accuracy [claimed].
- Ablation (Table 3, as printed in the HTML text, three benchmark columns, default row first): default 87.1 / 77.5 / 61.3; without rejected buffer 85.5 / 72.9 / 58.9; without meta+slow 86.3 / 55.0 / 59.7 [claimed].
- Edit economy: committed edits per benchmark between 1 and 4, median 2.5; two benchmarks' largest gains come from one accepted edit each [claimed].
- Transfer (Table 4, authors): cross-model, cross-harness and cross-benchmark transfer of the exported skill with no further optimization. Cross-model gains range about +3 to +9 points on SpreadsheetBench and about +4.5 to +5.6 on LiveMath [claimed].

**Limitations and failure modes.** Single-seed sensitivity studies in the repo (RESULTS.md section 7: seeds give -1.9, +3.6, +4.7 on one cell). Gate reuses the selection set (A0.2). Paper's benchmarks are procedural with checkable answers; benefits on saturated tasks are flat (RESULTS.md section 7).

**Pseudocode.**
```
skill = S0; base = score(skill, D_sel); buffer = []
for step in steps:
    rollouts = run(skill, batch_train)
    edits = optimizer.propose(rollouts, buffer, budget=L_t)   # add|replace|delete, bounded
    cand = apply(skill, edits)
    s = score(cand, D_sel)
    if s > base:  skill, base = cand, s; record accept
    else:         buffer.append(edits, reason="rejected"); record reject
export skill                                                  # zero inference-time calls
```

**Minimal record fields.** `step_id, parent_skill_hash, candidate_skill_hash, edit_ops[{op, content_hash, rationale_hash, source_task_ids}], D_sel_id, D_sel_task_ids_hash, metric, base_score, cand_score, decision ∈ {accept, accept_new_best, reject}, budget_L_t, buffer_ids, seed`.

**Independent verification.** None by me. The repo includes checked-in `ckpt/*/gpt5.5_skill.md` artifacts and data splits, and `tests/fixtures/reproducibility/results.jsonl`, so spot checks are possible later.

**Realization type.** Independent realization of the principle (strict held-out acceptance, bounded edit budget, negative-feedback buffer, protected region). Code reuse is not needed.

---

### A2. Offline "sleep" consolidation (SkillOpt-Sleep, `docs/sleep/`, `skillopt_sleep/`)

**Source:** `docs/sleep/README.md` (sections "How it works", "Optimizer feedback boundary", "Nightly token budget"); `skillopt_sleep/cycle.py` (`run_sleep_cycle`, lines 765+); `consolidate.py`; `mine.py` (`assign_splits`, line 275); `gate.py`; `budget.py`; `config.py` (DEFAULTS, lines 40-75); `prompts.py` (lines 93-114).

**What triggers a night.** Time-based: `skillopt-sleep schedule` installs a nightly cron entry (README:205). Manual `run` and `dry-run` also exist. Not event-driven.

**What experience is replayed.**
- Harvest: local transcripts (Claude Code by default; Codex, Copilot, Cursor, Pi, OpenCode) within `lookback_hours` (default 72) and `max_tasks_per_night` (default 40) (`config.py`).
- Mine: recurring tasks are extracted with an intent/outcome label; `assign_splits` (mine.py:275) makes a deterministic hash-stable split of **real** mined tasks into `train` (drives reflection), `val` (gates updates) and `test` (final measure, optional). Synthetic tasks are never placed in val or test.
- Leakage check: `_split` (consolidate.py:90-129) sets `holdout_leaked` if val and train overlap by normalized content key. Leakage forces `reject_unverified` (consolidate.py:781-783): the night stages edits but abstains from a verdict.

**How experience becomes skill edits.**
- Reflect: the optimizer gets failing and succeeding train tasks, a skill document, and an edit budget (`edit_budget`, default 4). The prompt asks for a JSON array of `{op: add|replace|delete, content, anchor, rationale}` (prompts.py:93-114). Content must be "GENERAL, reusable", never task-specific, never a verifier regex or check expression. Edits append to a "Learned preferences" block and cannot delete the original instructions.
- Optimizer feedback boundary: raw judge evidence (`fail_reason`, `judge_rationale`) stays in audit files; reflection sees a semantic projection. The README says this is "not a universal sanitizer" (README:143-175).
- Mined checks (`regex`, `tool_called`, outcome) are used by the replay judges. Their descriptions are projected into optimizer feedback.

**How edits are validated (the gate).**
- Per trial: `improved = cand_score > base_score and not blocked_by_regression` (consolidate.py:603). `blocked_by_regression` applies only when `gate_no_regression: true` (default false, config.py:70), and then any validation task that loses score blocks the trial.
- Ratchet: an accepted trial sets `base_score = cand_score` and `current_pairs = pairs` (635-636).
- Final verdict: compares the final document with the original baseline on the same validation tasks (728-763). `accepted = bool(all_applied) and final_score > base_gate_score and not final_blocked_by_regression`.
- Metric: `gate_metric` default `mixed` (`(1-w)*hard + w*soft`, w = 0.5). The README says mixed is "best for tiny holdouts".
- Edit ablation (`gate_edit_ablation`, default false): leave-one-out replay of each accepted edit, report-only, run after all decisions (consolidate.py:409-550; README:38-85). The README says each row is "observed change on one replay, not a causal attribution".

**Budget.** `max_tokens_per_night` default 400,000 (config.py:45). Checked before consolidation, each edit step, the final validation replay, the test replay and each fan-out group (cycle.py:820-833; README:499-520). Skipped steps are listed in the report. `plan_depth` (budget.py) picks nights (1 to 4) and k (1 to 5) from a token budget with a 1,500-token-per-rollout constant [inference: a crude planning constant, not measured].

**What is sent to providers.** Truncated excerpts from harvested sessions and derived tasks go to the selected provider for mining, replay, judging and reflection. "Outbound prompts are not currently guaranteed to be secret-free" (README:96-100). Raw audit `evidence.jsonl` is kept locally, best-effort redacted, and is sensitive (README:135-141).

**Staging and adoption.** A proposal is staged; a human runs `skillopt-sleep adopt` (README:200-203). Nothing is adopted automatically unless configured.

**Problem resolved.** Turns repeated personal workflow failures into reviewable, gated text rules without a training loop.

**Assumptions.** Recurring tasks exist and have a checkable signal; the validation split is representative; the user reviews staged proposals.

**Evidence.** Authors' controlled recipe, 5 nights by 10 tasks, GPT-5.5 optimizer, one seed (RESULTS.md). SearchQA gated: +3.1 (recall_k 10) and +4.5 (recall_k 20). Nano target +11.9. Sweep across 18 cells: mean +0.53, worst -2.4 with the recipe. Seeds 42/43/44 on one cell: -1.9, +3.6, +4.7 [all claimed]. gbrain-evals end-to-end 0.00 to 1.00 with Claude Code and Codex [claimed, external benchmark].

**Limitations and failure modes.** Preview status. Validation reuse (A0.2). Test split off by default. Single seed. Mined checks can leak into text if projection fails (README acknowledges). Sensitive-data path through provider retention.

**Pseudocode.**
```
night(cfg):
  txs  = harvest(transcripts, lookback)              # local only
  tasks = mine(txs) ; split = hash_split(tasks)      # train | val | test (test optional)
  if holdout_leaked(train, val): abstain
  base = replay(val, doc) ; budget.check()
  for trial in reflect(train, doc, edit_budget):     # ops add|replace|delete
      cand = apply(doc, trial)
      s = replay(val, cand)
      if s > base and not regression(val): doc, base = cand, s  # ratchet
      else: rejected.append(trial)
  verdict = (replay_final(val) > base_original) ; stage(doc, rejected, report)
  # human: adopt(doc)
```

**Minimal record fields.** `night_id, source_ids_hash, task_id, split ∈ {train, val, test}, origin ∈ {real, synthetic}, leak_flag, edit_budget, gate_metric, base_score, cand_score, decision ∈ {accept, reject, reject_unverified, budget_skipped}, tokens_spent, tokens_cap, staged_proposal_id, adopted_by ∈ {null, human}`.

**Independent verification.** None by me. Tests exist in the repo (`tests/test_optimizer_feedback_flow.py` is the one cited).

**Realization type.** Adaptation. The gate, budget, staging and leak-abstention patterns reconstruct directly over the ecosystem's case and evidence records. The engine itself (about 800 KB of Python, 45 files) is design-informing only.

---

### A3. Mechanism list for the ecosystem (SkillOpt)

| # | Mechanism | Source | Realization |
|---|---|---|---|
| S1 | Strict held-out acceptance with ratchet | gate.py:205; consolidate.py:603, 635 | independent realization |
| S2 | Bounded edit budget (textual LR) | trainer.py:970-972; prompts.py:93 | independent realization |
| S3 | Rejected-edit buffer as negative feedback | trainer.py:639-680 | independent realization |
| S4 | Protected slow/meta region | paper 4.2 | design-informing |
| S5 | Nightly harvest, replay, consolidate, stage, human adopt | cycle.py; README:200-203 | adaptation |
| S6 | Leak check, abstain as `reject_unverified` | consolidate.py:90-129, 781 | independent realization |
| S7 | Report-only leave-one-out edit ablation | consolidate.py:409-550 | design-informing (not causal) |
| S8 | Per-night token cap with named skipped steps | cycle.py:820-833; budget.py | independent realization |

---

## Part B. TokenEconomizer and RealityTrace: operational signal inventory

### B1. Architecture as read

- Hooks (`~/.agents/tokeneconomizer/plugin/hooks/hooks.json`): the TE plugin subscribes to SessionStart, UserPromptSubmit, PostToolUse, PostToolUseFailure, Stop and SessionEnd through `scripts/te-hook`. The plugin is enabled (`enabledPlugins` has `tokeneconomizer@tokeneconomizer: true`).
- The RealityTrace tap is separately wired in `~/.claude/settings.json` (SessionStart, SessionEnd, PostToolUse, PostToolUseFailure, Stop) as `tap.py`. It writes pointers to `~/.agents/state/rt/spool/<runtime>.ndjson` (`te-rt/tap.py:222-232`). Pointers carry ids, names, exit status and times; no tool input or output is copied (tap.py docstring).
- Drainer: `~/.agents/lib/te-rt/drain.py` reads spool offsets, streams native transcripts through TE's readers, converts to `agent-event/v1` (ADR-002), and delivers in chunks via `rt ingest`. TE ledger records become `te_injection` and `te_overhead` events (drain.py:486-510).
- Event identity: `event_id = sha256(runtime | native_session_id | native_event_ref | kind | sha256(canonical stable_fields))` (drain.py docstring, lines 25-35). Tokens are excluded from identity so a re-delivery is a no-op.
- sxr side: `~/projects/sxr/sxr-cli/src/agent_event.rs` parses `agent-event/v1` (461 lines, validation, batch parse, idempotency key). `sxr-core` and `sxr-ledger` CHANGELOGs mention the event schema.
- Note: no file in `~/projects/sxr` references TokenEconomizer by name in source. The coupling is through the `agent-event/v1` schema and the `rt` binary.

### B2. Signal inventory

Counts and newest timestamps are from local stores as read on 2026-12-04. Values were not copied.

| Signal | Captured where (hook or command) | Stored (path, format) | Sent to RealityTrace? | Records (count, newest) |
|---|---|---|---|---|
| Tool completion (name, tool_use_id, status, exit code) | tap.py via PostToolUse and PostToolUseFailure | `~/.agents/state/rt/spool/{claude,codex}.ndjson`; keys: v, runtime, event, sid, cwd, root, ts, transcript, tool, tool_use_id, status, exit_code | Yes: `tool_post` / `tool_fail` with tool name and exit code only (drain.py:247-256, 512-530) | 45,030 lines; newest 2026-12-04T16:07:51Z. Event mix: PostToolUse 43,376, PostToolUseFailure 317, Stop 1,106, SessionEnd 86, SessionStart 145. `exit_code` present on 238 lines (sparse) |
| Session start, stop, end | tap.py | spool (above) | Yes: `session_start`, `stop`, `session_end` (`stable={}`) | as above |
| Native token usage per message (model, input, output, cache tokens) | transcript read by TE readers in drain | transcripts only (not copied); emitted as RT events | Yes: `usage` per native usage record, tokens + model (drain.py:259-266, 390, 476) | per-record; not counted here |
| Per-repo session ledger (tokens, effective tokens, priced_by, injection chars, untool applied, overhead) | TE `fold` writes it (fold.py:625) | `~/.agents/state/te/repos/<repo>/<host>/ledger.jsonl` (996 files) | Partly: only `injected_chars` (as `te_injection`, chars/4) and `overhead` (as `te_overhead`) | 4,010 `session` records; newest ended 2026-12-02T21:28Z. All `shadow: false`. `untool_applied` non-empty in 0 records. `injected_chars > 0` in 24 records |
| TE overhead jobs (optimizer, judge, nudge writer tokens) | TE judge and jobs (judge.py:108) | same ledger, `kind: overhead` | Yes: `te_overhead` (drain.py:506-510) | 125 records; newest 2026-12-01T15:50Z |
| Per-turn behavior (tool_calls, edits, verifications, judge_tokens, writer_tokens, nudges, aborted, resolved_proxy, turn_key) | TE controller `_log` (controller.py:89) | `~/.agents/state/te/repos/.../events.jsonl`, 12 files | No (not in drain.py) | 620 records: turn 579, inject 34, nudge 4, abort 3; newest turn 2026-12-04T16:04Z |
| Fact injection (chars, facts, source, profile) | `inject` (inject.py; controller.py:125) | `injection.json` per repo-host (995 files), plus `envfacts_state/` directories (995) | No content sent; only `te_injection` from ledger | injection.json: `rendered` non-empty in 4 of 995; profile `envfacts` 981, `envfacts+distiller` 14; newest 2026-12-02T21:25Z |
| Distiller candidates and facts (manual microskills) | distiller (`microskills/distiller.py`) | `manual_state/` (14 repo dirs) | No | 14 repos |
| Unused-tool streaks and tool-prune proposals | `untool` / toolprune (`controller.py:224`) | `untool.json` per repo (21 files): capability blocks with loaded_sessions, unused_sessions, used; proposal, new_in_proposal | No | 21 files; `proposal` non-empty in 12; `new_in_proposal` in 4; newest update 2026-10-28T02:24Z; applied in 0 ledger sessions |
| Loop-guard envelope (turns, edit_churn, repeated_fail_sigs, stagnation, error_outputs, test_runs, distinct_edit_files; 4 percentile snapshots) | loopguard (`envelope.py:188`) | `envelope.json` per repo (11 files), level `default` | No | newest 2026-12-04T16:08Z |
| Nudges and aborts | controller events | `events.jsonl` | No | nudge 4 (newest 2026-11-12), abort 3 |
| Journey and SEA question checks | `te-rt/journeys.py` sync, `journey_pass` in drain | `~/.agents/state/rt/journeys/*.json` (6 files; journeys 0 to 78, questions 0 to 109 per repo) | Yes: `journey_check` with qid and exit code (drain.py:870-876) | 6 state files |
| Delivery health | drain.py | `rt/drain-state.json` (counters, last_drain, repos 16, sessions 76); `rt/acked/` (3 files); `rt/queue/` (48 files) | not applicable | last drain 2026-12-04T16:04:48Z: delivered 76, rt OK, errors none; counters ingested_new 48,317, recon_mismatch 126 |
| Errors | TE code paths | `~/.agents/state/te/errors.log` (303 lines; about 23 tracebacks) | No | Most lines are Codex usage-limit errors. A traceback quotes a git-conflict-marker line; I did not trace it further (unverified) |
| Repeated file reads and per-tool token spend | none | none (the spool has no paths or inputs; tokens are per message, not per tool call) | No | **Gap.** Not captured as a counter |

Other observations (demonstrated from the above):
- Tool names in the spool are dominated by Bash (31,295) and Read (2,101), then Edit, Grep, Write, Agent, MCP tools. The counts come from the spool, so they show tool mix only.
- Fact injection is rare: 34 inject events against 4,010 session records, and 4 of 995 repo injection files hold a non-empty rendered text [demonstrated]. Inference: the firing gate (`FIRE_GATE = 0.40`, `FIRE_MIN_N = 4`, lifecycle.py:40-41) may suppress injection in most repos.
- Tool pruning has produced proposals in 12 repos but applied none in ledger sessions [demonstrated]. Inference: pruning is proposal-only in this install, or its gate is never met.

### B3. Signals that could seed a bounded improvement experiment (inference)

Each candidate is labelled with what it would need. None is run yet.

1. **Repeated-operation rate per repo.** TE's paper says 14% of calls match an earlier task's action at tasks 2 and 3, rising to 30% after five tasks, versus 7% cross-repo [claimed, paper section 2.2]. The owner's spool has no inputs, so this needs a transcript-side counter. Compute it on the owner's machine and keep only counts. Privacy: no transcript text leaves the machine.
2. **Injection starvation.** The fire gate may block almost all facts. A bounded experiment: on a few repos, lower `FIRE_GATE` for a fixed window and compare session cost and failure counts against control. Needs pre-registration and a budget cap (the paper uses a 30-turn budget before 5 tasks, `paper section 4.3`).
3. **Unused-tool proposals never applied.** 12 repos propose removals. A bounded experiment: apply one reversible removal (`untool` can restore) and measure tool-failure and turn-count changes. Risk: removing a tool the agent later needs.
4. **Failed-tool hot spots.** The spool carries `PostToolUseFailure` events (317), tool name and status. Exit codes are sparse (238 lines). Inference: a per-tool failure share is usable as a trigger for a SkillOpt-style text edit to the tool's usage note, gated on replaying the same tasks. Needs more exit-code coverage first.
5. **Overhead versus savings.** The ledger holds injection chars (as an attribution, chars/4, not consumption) and TE overhead (optimizer, judge, nudge tokens). A bounded experiment: check whether overhead per session exceeds the injected-chars attribution. Note that `te_injection` is marked `ESTIMATED` and `attribution-not-consumption` in drain.py:491-497.
6. **Loop-guard thresholds.** `envelope.json` holds per-repo percentile snapshots of turns, churn and repeated failures. Inference: thresholds could be tuned on a held-out set of repos. The envelope keeps only aggregates, so a turn-level replay would need new capture.

### B4. Gaps in current capture

- No per-tool token attribution, and no per-file read counter. Both are needed for any cost-per-operation experiment.
- `events.jsonl`, `envelope.json`, `untool.json` and `injection.json` are not sent to RealityTrace. Only ledger-derived `te_injection` and `te_overhead` events, plus tool and usage events, reach the evidence store.
- The drainer's `recon_mismatch` counter (126) and `conflicting_redeliveries` path are findings to look at before trusting totals (drain.py docstring, INV-06, FI-13).

---

## Part C. Cognitive compilation: capability transfer between forms

Forms in the requested chain: reasoning, then skill text, then executable tool, then deterministic check, then structural constraint, then learned adapter, and back to an inspectable procedure. The table records what each source used as survival evidence.

| Transfer | Source | Survival evidence used | Fixed-weight API? |
|---|---|---|---|
| Recurring experience (transcripts) to skill text | SkillOpt-Sleep; TE micro-skills (`lifecycle.py`, `distiller.py`) | Held-out validation gate (sleep); paper: test set and 3-seed ablation (TE, Table: micro-skills -11.8 +/- 2.1 cost, pass@1 77.3 +/- 0.4 vs default 74.7 +/- 1.3, Sonnet 5) [claimed] | Yes |
| Skill text to another model | SkillOpt paper Table 4a | Direct-transfer scores on held-out benchmarks, +3.0 to +9.4 SpreadsheetBench, +4.5 to +5.6 LiveMath [claimed] | Yes |
| Skill text to another harness (Codex and Claude Code) | SkillOpt paper Table 4b | Direct transfer, large gains in both directions [claimed] | Yes |
| Skill text to a nearby benchmark | SkillOpt paper Table 4c | OlympiadBench from Omni-MATH: +1.3 to +3.7 [claimed] | Yes |
| Text rule to mined executable check (regex, tool_called, outcome) | SkillOpt-Sleep `mine.py`, `judges.py` | Deterministic integration test `tests/test_optimizer_feedback_flow.py`: a synthetic rule score moves 0 to 1 and the proposal stays free of the regex. README says this proves only that signal survives this path (README:161-175) | Yes (checks run locally) |
| Executable check to structural constraint (loop guard, output contract) | TE loop guard (`loopguard/`); SkillOpt prompt "HARD CONSTRAINT" (prompts.py:108-112) | TE failure-loop guard: cost -7.1 +/- 2.2 with pass@1 76.2 +/- 0.9 vs 74.7 default [claimed]. Output-contract rule is prompt-level, with no test found | Yes |
| Structural constraint back to an inspectable procedure | Facts rendered into session start (TE); `best_skill.md` export (SkillOpt); staged proposal and human adopt (sleep) | Provenance: per-edit application report (SkillOpt), per-fact state in `folded.json` and `manual_state` (TE). Survival check: re-score the adopted text (sleep test split, off by default) | Yes |
| Text to learned adapter (LoRA, RL harness adapters, EnvOpt) | YouTube 4NzM2hcWp1s, EnvOpt (R8) | Needs open weights and RL training | No |
| Weight-space edit by an LLM | Weight-Space Programming blog | Qwen3.5-0.8B: 0.016% of weights edited; MATH-500 7.9 to 48.1; IFEval about 3x [claimed, blog; authors' own; the named model "GPT-6 Astra" was not verifiable from R8] | No (needs open weights and edit access) |
| Activation steering | arXiv 2606.29522 | Transplant and patching experiments on open models. The main result: "behavioral equivalence does not imply mechanistic equivalence" (abstract). Steering at one layer gives under 2% of the margin gain of patching all remaining layers [claimed] | No (needs activations) |

### C1. What transfers with fixed-weight API models

- **Transfers that stay in text form, with a gated evaluation, are the viable set.** Experience to skill text, skill text across models and harnesses, text to mined checks, and checks to guard rules. Each stage needs a held-out or regression signal and a rollback path. Evidence is mostly the authors' own.
- **Transfers that write weights or activations are out of scope** for the ecosystem (EnvOpt, harness adapters, the blog, the activation paper).
- **The principle from 2606.29522 applies to text.** An output-level pass does not prove the artifact carries the capability. Test with mechanism-proxy checks: the TE "exercised" and "contradicted" states (paper, Appendix on need detector and exercised/contradicts; `lifecycle.py` `FIRE_GATE`, `CONTRADICT_STREAK`) and the SkillOpt leave-one-out ablation. The ablation is report-only and not causal (README:48-52), so it can only suggest.
- **Weakest links.** Single-seed and author-run evidence; no independent replication of the transfer tables found; "contradiction retirement" (TE) is claimed but its numbers were not separated in the paper text I read.
- **TokenEconomizer's own scope limit.** On the security benchmarks, micro-skill injection was disabled because each task was a different repo and no later same-repo task existed to apply a skill to (paper section 4.3). The mechanism needs same-repo recurrence.

---

## Part D. Per-mechanism summary for the ecosystem

Each row follows the required fields. Realization types: direct reuse, independent realization, adaptation, generalization of a principle, design-informing only.

### D1. Gated acceptance over a held-out set (S1, S6)
- **Source:** SkillOpt `gate.py:205`; sleep `consolidate.py:603, 635, 728-783`.
- **Mechanism:** accept a candidate only on strict improvement over the current score on a held-out set, ratchet the baseline, abstain on detected leakage.
- **Inputs → transforms → outputs:** (candidate, validation scores, baseline) → strict comparison, optional regression block, leak check → decision in {accept, reject, reject_unverified}.
- **Problem resolved:** harmful rewrites accumulate without a gate (the ungated collapse, RESULTS.md section 1).
- **Assumptions:** validation tasks are representative and disjoint from training.
- **Evidence:** gated run held 0.570; ungated fell to 0.026 (single seed, nano target) [claimed].
- **Limitations:** validation reuse for selection and the final verdict; test split off by default; ties rejected.
- **Pseudocode:** see A1 and A2.
- **Minimal record fields:** see A1 and A2.
- **Independent verification:** none by me; a gate test would replay a fixed validation set with a known-bad candidate and check rejection.
- **Realization type:** independent realization.

### D2. Bounded edit budget and negative-feedback buffer (S2, S3)
- **Source:** trainer.py:970-972, 580-680; prompts.py:93-114.
- **Mechanism:** cap edits per step (`L_t`, default `edit_budget` 4); keep rejected edits and show them to later proposals.
- **Inputs → outputs:** (rollouts, buffer) → at most L_t edits → buffer updated.
- **Problem resolved:** unbounded rewrites and repeated failed edits.
- **Assumptions:** edits are small and separable.
- **Evidence:** budget sweep and buffer ablation (paper Table 3) [claimed].
- **Limitations:** the optimal `L_t` depends on the task; the paper found flat results across a range.
- **Minimal record fields:** `edit_id, op, content_hash, budget_L_t, buffer_entry_id, decision`.
- **Independent verification:** check that every edit applied is at most L_t and that rejected edits never reappear as accepted.
- **Realization type:** independent realization.

### D3. Nightly harvest, replay, consolidate, stage (S5, S8)
- **Source:** `docs/sleep/README.md`; `skillopt_sleep/cycle.py`; `config.py`.
- **Mechanism:** a time-triggered batch over local transcripts, with a per-night token cap, staged output and human adoption.
- **Inputs → outputs:** (transcripts within lookback, config) → mined tasks, splits, staged proposal, report with skipped steps.
- **Problem resolved:** repeated personal workflow failures become reviewable rules.
- **Assumptions:** recurrence exists; the user reviews proposals.
- **Evidence:** RESULTS.md (authors, one seed).
- **Limitations:** provider data boundary (README:96-100); preview status; default test split off.
- **Minimal record fields:** see A2.
- **Independent verification:** check that a dry-run stages nothing and that a capped night lists skipped steps.
- **Realization type:** adaptation. The engine itself is design-informing only.

### D4. Mining, fact lifecycle and retirement (TE micro-skills, S-like)
- **Source:** `microskills/distiller.py:29-36` (PROPOSE_EVERY 8, WINDOW 8, MAX_CANDS 4, MIN_CITE 2, ABSTAIN_GATE 0.5); `microskills/lifecycle.py:35-41` (K_PROMOTE 3, GAMMA 0.8, LAMBDA 5.0, SCORE_FLOOR 0.0, FIRE_GATE 0.40, FIRE_MIN_N 4); `envfacts.py:49-50, 162` (MAX_FACTS 4, MAX_TOKENS 150, CONTRADICT_STREAK 2); paper section 3.1 (candidate, confirmed, retired).
- **Mechanism:** a proposer reads a compact digest every 8 sessions and proposes up to 4 facts; a fact must cite at least 2 confirming tasks; it is promoted after 3 confirmations, decays with recency (0.8 per task), is retired when contradictions outweigh (weight 5.0), and is injected only when it fires on at least 40% of at least 4 exercised tasks.
- **Inputs → transforms → outputs:** (digests of finished sessions, fact states) → candidate facts → lifecycle updates → injectable block (150 tokens max).
- **Problem resolved:** repository-specific operational knowledge recurs and costs tokens. Paper: 14% to 30% of calls repeat an earlier action within a repo [claimed].
- **Assumptions:** the same repo recurs; facts are checkable against later tasks.
- **Evidence:** micro-skills ablation -11.8 +/- 2.1 cost with pass@1 77.3 vs 74.7 (Sonnet 5), -14.3 +/- 2.3 (Opus 4.8) [claimed, three seeds, SWE-bench, 277 tasks].
- **Limitations:** needs same-repo recurrence (paper 4.3). In this install, injection is rare (B2). Retirement numbers not separated in the text read.
- **Minimal record fields:** `fact_id, claim_hash, state ∈ {candidate, confirmed, active, retired}, confirm_task_ids, contradict_task_ids, exercised_count, fire_count, decay_score, source_session_ids, injected_chars`.
- **Independent verification:** check that a fact cannot reach active on backfill only (`origin` field) and that a contradicted fact is removed.
- **Realization type:** adaptation (the lifecycle and gating are reconstructible from the constants above with the ecosystem's own case records).

### D5. Unused-tool pruning with reversible restore (TE toolprune)
- **Source:** `toolprune/tools.py` (PROTECTED_TOOLS, INAPPLICABLE_TOOLS); `toolprune/codex.py:248-278` (MAX_DEMOTIONS_PER_TASK 2, RECENT_WINDOW 3, FIRST_PROBE_AT 24, INITIAL_PROBE_GAP 32, PROFILE_VERSION); `untool.json` schema.
- **Mechanism:** count a loaded tool's unused sessions; propose removal only after several unused sessions and a minimum count; never propose tools ever seen in use or in the protected set; restore on request.
- **Inputs → outputs:** (per-capability loaded and unused counts, history) → a proposal (capped) → an applied set in the agent's settings.
- **Problem resolved:** "most loaded tools remain unused" (paper section 2.2) and tool schemas cost tokens every turn.
- **Assumptions:** an unused tool is unneeded in this repo; restore is cheap.
- **Evidence:** tool-pruning ablation -13.2 +/- 1.3 cost, pass@1 74.3 (Sonnet 5); -17.7 +/- 1.5 cost, 73.5 (Opus 4.8) [claimed]. Pass@1 falls slightly in both rows.
- **Limitations:** pass@1 drops in the ablation. In this install, proposals exist in 12 repos but none were applied (B2).
- **Minimal record fields:** `capability, loaded_sessions, unused_sessions, used_ever, proposal_id, applied, restore_id`.
- **Independent verification:** check that a tool with any use is never proposed; check that restore brings it back.
- **Realization type:** adaptation.

### D6. Failure-loop guard (TE loopguard)
- **Source:** `loopguard/envelope.py:148, 188` (ENVELOPE_HISTORY 500; percentile snapshots); `loopguard/state.py:29-32` (edit and content tools); `loopguard/judge.py` (STUCK_JUDGE_SYSTEM, NUDGE_WRITER_SYSTEM); paper section 3.3.
- **Mechanism:** track per-turn edits, churn, repeated failure signatures and stagnation. When a turn runs past the repo's learned length and churns the same edits through the same failures, send it to a judge; the judge writes a nudge. The guard redirects and reports; it does not stop the turn.
- **Inputs → outputs:** (turn state, per-repo envelope) → judge decision → nudge text (or none).
- **Problem resolved:** "failed trajectories consume disproportionate cost" (paper Fig. 3c) [claimed].
- **Assumptions:** the judge is reliable; a stuck turn is detectable from edits and errors.
- **Evidence:** failure-loop guard -7.1 +/- 2.2 cost, pass@1 76.2 +/- 0.9 (Sonnet 5); -5.4 +/- 1.8 cost, 72.6 +/- 0.5 (Opus 4.8) [claimed]. Pass@1 falls in the Opus row.
- **Limitations:** the judge is a model call (cost); the envelope is aggregate-only in the store (B2).
- **Minimal record fields:** `turn_id, edit_count, churn, repeated_fail_sigs, stagnation, judge_verdict ∈ {ok, stuck, redirect}, nudge_id, judge_tokens`.
- **Independent verification:** replay a logged stuck turn and check the verdict; check that the guard never stops a turn.
- **Realization type:** generalization of a principle (judge-gated intervention on repeated failure), with the thresholds as design inputs.

### D7. Telemetry to evidence bridge (tap, spool, drain, agent-event/v1)
- **Source:** `~/.agents/lib/te-rt/tap.py`, `drain.py` (docstring lines 1-60; event identity lines 25-35); ADR-002 and ADR-005 in `~/.agents/state/build/adr/`; `~/projects/sxr/sxr-cli/src/agent_event.rs`.
- **Mechanism:** hooks write pointers (no content) to a spool; a drainer reads spools and transcripts read-only, converts to `agent-event/v1` events with a content-free identity and a stable dedup key, and delivers in chunks. Unacknowledged events queue. Delivery failure never blocks the agent.
- **Inputs → outputs:** (hook pointers, transcripts, ledger) → events with owner, token quality and payload_ref → RealityTrace ingest, acks, queues.
- **Problem resolved:** an evidence record of agent work that is idempotent, content-free and independent of the agent's own writes.
- **Assumptions:** the native transcript is complete and stable once a message is closed (drain emits a Claude message only once its stream is closed).
- **Evidence:** drain-state counters (ingested_new 48,317; last drain delivered 76; rt OK) [demonstrated locally]. No external validation.
- **Limitations:** `recon_mismatch` counter (126); duplicate-but-different copies produce `conflicting_redeliveries` by design; `observed_at` is volatile.
- **Minimal record fields:** `schema, event_id, source ∈ {hook, te_file, continuity, owner_output}, runtime, native_session_id, native_event_ref, kind, ts, observed_at, case_id, unit_id, tokens{input,output,cache_write,cache_read}, token_quality ∈ {EXACT, DERIVED, ESTIMATED, UNAVAILABLE}, owner, payload_ref`.
- **Independent verification:** feed a fixed set of pointers twice and check that the second delivery is a no-op; check that no tool input or prompt text appears in any event.
- **Realization type:** direct code reuse is already installed locally (`te-rt`). For the ecosystem, the event schema is the reusable part; the drainer is an adaptation.

### D8. Transfer tests for text artifacts (Part C)
- **Source:** SkillOpt Table 4 (cross-model, cross-harness, cross-benchmark) [claimed]; TE exercised and contradicted states (paper appendix); 2606.29522 (equivalence is not mechanism).
- **Mechanism:** after an artifact is accepted, re-score it on a different model, harness or benchmark, and on mechanism-proxy checks (did the artifact get exercised and did it hold up).
- **Inputs → outputs:** (artifact, transfer target, proxy checks) → transfer scores, exercised and contradicted counts.
- **Problem resolved:** an artifact that scores well once may not carry the capability.
- **Limitations:** author-run evidence; no independent replication found.
- **Minimal record fields:** `artifact_hash, target_model, target_harness, benchmark, score_base, score_transfer, exercised_count, contradicted_count, seed`.
- **Independent verification:** require at least two seeds before any transfer claim.
- **Realization type:** generalization of a principle.

---

## Gaps and open items

- Paper 2606.29522: R8 flagged this as a mismatch (interpretability, not an agent optimizer). Its abstract matches the activation-steering topic the owner named. It is used here only as a caution about equivalence tests.
- The TE paper section 3.1 text on candidate, confirmed and retired states was read from the HTML only; the exact retirement numbers were not separated.
- The SkillOpt research `trainer.py` (about 124 KB) was read only at the gate call and acceptance branch (lines 1608-1700) and the step buffer. The full loop, including `lr_autonomous.py`, was not read.
- Sleep `staging.py` (about 130 KB) and `replay.py` were not read in full.
- The `errors.log` traceback that quotes a conflict-marker line is unverified. It was not found in HEAD of the fork's `.py` files, and I did not trace the installed copy.
- No run was made, so every "demonstrated" item is a reading of code or data structure.
- `~/.agents/hooks/` is empty; no signal comes from it.
