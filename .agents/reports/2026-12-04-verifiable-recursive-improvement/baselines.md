# Improvement baselines (S0, ticket SEA-Forge #159)

Recorded 2026-12-04, read-only. No code, configuration, ledger or git state was changed. No cargo builds and no paid probes were run. Timestamps are `date -u +%FT%TZ` taken immediately before each command.

Baseline reference: SEA-Forge `188a823b`; cognate `86fb45d1`.

## Summary

| Value | Status | Result |
|---|---|---|
| Tokens per agent session (cognate) | measured from transcripts | 9 sessions, median 2,309,905, mean 2,715,772 |
| Settlement events by status and basis (local Cell) | measured, zero found | 0 runs, 0 settlement records under sea-rs `.sea-forge` |
| RealityTrace drainer state | partly measured | a `drain.py` process is running; no RealityTrace process or user unit |
| `sxr` version on PATH | not installed | no binary found |
| cognate toolprune proposal age | measured (proxy) | about 7 days 18 hours old |
| cognate qualifying commits | proxy count, upper bound | 130 (threshold 30) |

## 1. Tokens per agent session (cognate): MEASURED FROM TRANSCRIPTS

- Command or method, run at 2026-12-04T21:39:15Z: read `~/.claude/projects/*cognate*/*.jsonl`. This matched 9 directories, including the `sea-rs--tmp-cognate-*` review trees. Per file, summed `message.usage` over `input_tokens`, `output_tokens`, `cache_read_input_tokens` and `cache_creation_input_tokens`. Each `.jsonl` file counts as one session.
- Result: 9 sessions with usage. Median 2,309,905 total tokens per session. Mean 2,715,772.
- Date range from record timestamps: 2026-11-26 to 2026-11-27.
- Caveat: the 9 directories include review trees, not only the main cognate checkout. Message content was not printed.
- The earlier `te toolprune measure` route was not used. It makes paid live Claude probe requests.

## 2. Settlement events by status and basis (local Cell): MEASURED, ZERO FOUND

- `sea-forge runs` (root `/home/sprime01/projects/sea-rs/.sea-forge`), 2026-12-04T21:37:46Z: exit 0, no output, so 0 runs.
- `.sea-forge/ledgers/events` and `.sea-forge/ledgers/quarantine` are empty. Files named `settlement*.json` under `.sea-forge`: 0.
- No existing read-only CLI lists settlement events by status or basis. `sea-forge ledger audit-no-criterion` is not built yet (S1).
- Cell root: not found. Design and spec name "the local Cell root" but give no path. The only path named is the contracts root, `/var/lib/godspeed/contracts`, which does not exist here. The `SEA_FORGE_CONTRACTS_ROOT` variable covers the contracts root only.
- Counts by status (Accepted, Rejected, Escalated) and by basis: 0 each.

## 3. RealityTrace drainer state: PARTLY MEASURED

- `pgrep -af realitytrace`, 2026-12-04T21:39:15Z: no process.
- `pgrep -af drain`, same time: one process, `python3 ~/.agents/lib/te-rt/drain.py --detached`. The path is under the TokenEconomizer runtime, so it is not confirmed as the RealityTrace drainer.
- `systemctl --user list-units --all | grep -i reality`: no matching units.

## 4. `sxr` version on PATH: NOT INSTALLED

- Checked at 2026-12-04T21:39:15Z: `~/.cargo/bin/sxr`, `~/.local/bin/sxr`, `~/projects/*/target/{release,debug}/sxr` and `command -v sxr`. None found.

## 5. cognate toolprune proposal age: MEASURED (PROXY)

- `te --cwd /home/sprime01/projects/cognate toolprune show` at 2026-12-04T21:37:24Z (exit 0): 5 sessions observed, 52 prompts, no applied tools, a proposed deny list. The output has no timestamp.
- Age proxy: mtime of `~/.tokeneconomizer/repos/cognate-da655c2f03/claude/folded.json`, 2026-11-27T03:42:51Z. Read at 2026-12-04T21:38:23Z: about 7 days 18 hours.

## 6. cognate qualifying commits: PROXY COUNT (UPPER BOUND)

- Repository `/home/sprime01/projects/cognate`, HEAD `86fb45d1`, 309 commits, first commit 2026-11-27T15:06:04-05:00. The 6-month window and full history gave the same count.
- Proxy, run at 2026-12-04T21:38:08Z: non-merge commits whose changed files include at least one test path and at least one source file. Test paths match `tests/`, `test/`, `__tests__/`, `spec/`, `e2e/`, `*.test.*`, `*.spec.*`, `*_test.(go|py|rs)` or `test_*.py`. Source files are `.ts .tsx .js .jsx .mjs .rs .py .go` and similar extensions.
- Proxy count: **130**. This is an upper bound. The fail-at-parent and pass-at-commit check needs builds, so it was not run.
- 130 is at or above 30, so the fallback (Horizon, then a deterministic-oracle experiment) is not triggered on this proxy. The real figure may be lower. The R13 estimate of 145 used a different heuristic.
