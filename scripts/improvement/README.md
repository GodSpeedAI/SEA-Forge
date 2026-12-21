# scripts/improvement

The paired runner for verifiable improvement (spec #158, design section 6). It generalizes the T18
procedure (`.agents/evidence/godspeed-bounded-judgment/T18/run_paired.py`, which stays as T18's
record). Python 3, standard library plus `yaml`.

- `rules.py`: the six frozen rules (`paired_noninferiority`, `static_ratio`, `regression_majority`,
  `reference_match`, `fields_present`, `human_judgment`) and the exact McNemar test. Pure functions.
- `paired_runner.py`: phases `build-tasks`, `pilot`, `run`, `regression-draft`, `score`, `report`, `submit`.
- The test command receives the task's test files in `IMPROVEMENT_TEST_FILES` (`;`-separated), so it can run just those files when `{package}` resolves to the repository root. `build-tasks --until` bounds the history window.
- `claude-agent.sh`: an `--agent-cmd` that runs `claude -p` and writes the token usage to `$IMPROVEMENT_USAGE_FILE`: input, output and cache-creation tokens count toward the per-run cap; cache reads are recorded separately as `cache_read_tokens`. Permission mode defaults to `auto` (override with `CLAUDE_AGENT_PERMISSION_MODE`).

## What it decides and what it does not

It computes each claim's rule outcome (`supported`, `contradicted`, `unresolved`) from observations
and reports it. It does not decide the disposition: SEA-Forge does. McNemar is reported for
information and never decides. `submit` hands `report.json` to `sea-forge improve settle`; SEA-Forge
checks the report's `verifier_sha256` against the one recorded at `sea-forge improve open`, maps each
claim's outcome to evidence and settles. Open first, with the digest this runner reports
(`report.json`, `verifier_sha256`), and settle with an evaluator other than the proposer.

## Contract access

The contract is read only through `sea-forge contract show <id> --scope <s> --json`, and
`sea-forge contract verify` runs before every run, before `score` and before `report`. The runner
never writes under the contracts root. Set the binary with `--sea-forge` or `SEA_FORGE_BIN`.
`show --json` carries the parsed rows as `tasks` and `regression` (objects keyed by column name),
read from the files whose digest it just verified, so no copy of the task files is needed.

## Pilot and token ceilings (#166)

`pilot --tasks tasks.md --exclude-tasks <contract tasks.md>` runs the baseline arm once on the first 5
tasks (`--count`) whose commit is not in the excluded file (matched by SHA), under the per-run caps and
with no contract. It writes `<repo>/.agents/evidence/improvement/pilot-<UTC date>/pilot.json` (per-run
tokens, highest per-run spend, ceilings) and no `observations.jsonl`, so it is never an arm result.
Ceiling per arm = runs x highest per-run spend, rounded up to the next 100,000 (A/A 180 runs, candidate
90 runs); a run that hit the token or time cap counts at the cap. `run --arm-max-tokens N` stops an arm
with `unresolved` / `arm_token_ceiling` before any run that could pass N; it is never raised mid-arm.
A run whose usage file is missing or unparsable is `usage_unknown` (tokens null, stops the run), and the
pilot refuses to compute ceilings if any run lacks usage.

## Run rules

- One pinned model and agent command; `run-config.json` pins them, a change is refused.
- Sequential. Each run gets its own repository with one commit: the files at the task's parent, the
  arm's agent configuration (`--config-paths`), and the task's finished test files (with any test files
  deleted by the task commit removed). It shares no history with the source, so the finished
  commit cannot be found in it. Just before grading, the task's test files are restored from the task
  commit so editing or deleting them during the session does not help. `claude-agent.sh` runs the agent
  with only the system's programs, its workspace, Claude Code's setup and the toolchains in view (bwrap),
  ends every process it leaves, and keeps its transcript beside the usage file. The network stays open,
  so check the transcripts for a fetched solution.
- The agent is asked to make the task's tests pass: `PROMPT` in `paired_runner.py`, the list of test
  files (noting they are restored before grading), and the commit message without its trailers. A bare
  commit message is not a request; agents often answered it with a question and stopped.
- Agent contract: reads the instruction from stdin or `$IMPROVEMENT_INSTRUCTION_FILE`, works in the
  current directory, and writes `{"tokens": N}` to `$IMPROVEMENT_USAGE_FILE`.
- Ceilings: 150,000 tokens and 900 seconds per run (`--max-tokens`, `--max-seconds`), plus
  `--experiment-max-tokens`. A hit records the run, writes `outcome.json` with outcome
  `unresolved`, the basis and the cost so far, and exits 3. A stopped-by-ceiling run is not resumed.
  Tokens are read after the agent exits, so the token ceiling is checked after the fact.
- A/A gate: `--aa A,B --candidate C` checks the two baseline arms before the candidate arm runs; if
  the difference's one-sided lower bound is below the margin (or too few tasks), the candidate does
  not run (`aa_noise_too_large`).
- Resume: observations are keyed by contract, arm, task and repeat and appended with fsync to
  `observations.jsonl`; a rerun skips keys already present and tolerates a torn final line.
- A contract that differs at any verify stops the run (`contract_digest_mismatch`).

Evidence goes to `<repo>/.agents/evidence/improvement/<contract-id>/`: `observations.jsonl`,
`run-config.json`, `outcome.json` (only on a stop), `scores.json`, `report.json`
(with `contract_sha256` and `verifier_sha256`, the digest of the files in this folder).

Tests: `python3 -m unittest scripts/tests/test_improvement_rules.py scripts/tests/test_improvement_runner.py`
(from `scripts/`: `python3 -m unittest tests/test_improvement_rules.py tests/test_improvement_runner.py`).

## Converged path: the paired design (#166)

`sea-forge experiment run-arm --arm A --arm B` runs both arms as adjacent pairs: for each task and repeat
one run per arm, in an order drawn from sha256(comparison, task, repeat), so a drift over time hits both
alike. A task's score in an arm is the share of its repeats that passed, not a 2-of-3 vote. Both arms share
the contract's `ceiling_candidate`. Both arms and their commits must be named. A run cut off inside a pair
starts with the missing partner when it resumes. `prediction.md` states `repeats`; `ceiling_aa` is only needed for an A/A.

## Converged path: attribution, controls and stops (#166)

`arm_run_once.py` stores every run under `<evidence>/<run_id>/` as `run.json` (run id, arm, task,
repeat, arm and task commits, oracle exit, workspace head, oracle log sha256, tokens, status, pass) and
`oracle.log` (the oracle's output ending in `ORACLE_EXIT=<n|none>`). `sea-forge experiment
verify-evidence <dir> [--contract C --kind K]` re-hashes each log, re-reads its exit code, re-derives
pass/fail and the run id, and with a contract also matches the settlement ledger; any mismatch exits 4.
`--control pass|fail` runs the oracle with no model at the solution commit (must record a pass) or at the
parent with the commit's tests applied (must record a fail). `run-arm` runs both before its first run
(`--controls-only` runs just them). Stops, all recorded and with evidence kept: more than 3 consecutive
infrastructure failures (`agent_failed`, `oracle_error`, `workspace_failed`), an invalid control, and an
experiment token ceiling that the next run would cross (estimated at the largest per-run spend so far).

Infrastructure failures (`agent_failed`: the agent process exited nonzero, e.g. a rate limit or CLI
error; `oracle_error`; `workspace_failed`) are never a task result. They do not finish their slot: `run-arm`
retries the slot as a new attempt (`--attempt N`, run id suffix `-aN`, its own evidence directory), a
resumed run re-runs it, and `decide` and `verify-evidence` leave them out of the pass/fail tally (a slot with
only infrastructure failures is unresolved). Their unknown usage is charged at the per-run cap. A fourth
consecutive failure stops the experiment, and that stop is resumable (rerun the same command after the limit
resets). A run that hits the per-run token or time cap, or has unknown usage, is not infrastructure: it is a
recorded stop with outcome unresolved, as in the legacy runner, and is not retried.
