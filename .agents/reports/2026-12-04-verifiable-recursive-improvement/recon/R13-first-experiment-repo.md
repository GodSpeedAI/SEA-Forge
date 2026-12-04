# R13: first experiment repository (recon)

Generated: 2026-12-04 17:11 UTC (read-only; no test suites, builds, installs, or TE/repo state changes)

## Recommendation

1. **godspeedai/cognate** (`~/projects/cognate`). Strongest combined signal: 80-item Claude toolprune proposal (2026-10-21) backed by 5 sessions / 52 prompts, 145 test+source co-change commits in 6 months, and a `bun test` suite over `tests`, `packages`, and `profiles` with no Docker references. Its CI `verify` job ran about 6.8 min (one successful run in the last 30). Caveat: `node_modules` is 722 MB and the 7.6 GB working tree is mostly other content.
2. **godspeedai/horizon** (`~/projects/Horizon`). Largest co-change count (230 in 6 months), 86-item Claude proposal (2026-10-22), `bun test` plus `pytest`, CI `CI` job about 5 min. Weaker evidence (only 2 sessions behind the proposal) and 67 test files with HTTP/fetch references, so expect fixture-vs-network noise. Verify before use.

Rejected for now: **gauntlet** (Rust/nextest, CI median about 10 min, large build footprint, conflicts with the 3.6 GB available RAM limit), **product-actualizer** (only 19 commits and 10 co-change commits in 6 months, no CI), **cognate-workbench** (61 co-change commits but no TE proposal and a 7.4 GB tree), **gauntlet-game-studio** (no TE proposal).

## 1. TE proposals (read-only listing)

Source: `~/.agents/state/te/repos/*/*/untool.json`, `te --cwd <repo> --host claude toolprune show`, `te config show`, `te repos`.

Global `toolprune` is **off**. Per-repo `te --cwd ... config show` also reports `toolprune: off` for all eight checked repos. Autonomous deny-list application (`apply-pending`) is therefore not enabled. `te toolprune apply` would be a manual step.

| Repo | Host | Proposal date (UTC) | Proposed items | Evidence (sessions / prompts) |
|---|---|---|---|---|
| gauntlet | claude | 2026-10-10 | 104 | 5 / 37 (4 sessions for the unused list) |
| product-actualizer | claude | 2026-10-03 | 80 | 2 / 38 |
| cognate | claude | 2026-10-21 | 80 | 5 / 52 |
| horizon | claude | 2026-10-22 | 86 | 2 / 31 |
| sea-forge (~/projects/sea-rs, excluded) | claude | 2026-10-28 | 95 | 9 / 501 |
| sea-forge (~/projects/sea-rs, excluded) | codex | 2026-10-28 | 2 | 11 / 70 |
| wsl_rebuild | codex | 2026-08-07 | 2 | 3 / 25 |
| gauntlet | codex | 2026-09-10 | 1 | 4 / 11 |
| gauntlet-game-studio | codex | 2026-09-18 | 1 | 3 / 23 |
| cognate | codex | 2026-09-29 | 1 | 5 / 15 |
| projects (non-git) | codex | 2026-10-23 | 2 | 10 / 10 |
| others (pass2, pass3, review, tmp, dotfiles, cognate-workbench, godspeed-growth, horizon-codex) | mixed | various | 0 | 1 to 6 sessions |

Proposals are almost entirely MCP or deferred tools (Claude_Docs, Context7, Gmail, Cron*, EnterWorktree, etc.). Evidence is thin: 2 to 5 sessions per repo. Several Claude proposals were built with `catalog: observed` and no `refresh-catalog`, so always-loaded tools are missing from the evidence (TE prints this note).

## 2. Candidate repos

Test+source co-change = commits in the last 6 months (`--no-merges`) touching at least one test-like path and at least one non-test path. The test-path regex is a heuristic (`tests?/`, `spec`, `*.test.*`, `*_test.*`, `test_*.py`, `conftest.py`).

| Repo | Language / runner | Local test command | 6-mo commits | Test+src co-change | Tracked files | Disk | Recorded CI (median of successful runs, last 30) |
|---|---|---|---|---|---|---|---|
| cognate | TS/Bun (+ Rust, Playwright e2e excluded) | `bun test ./compatibility/phase0/sqlite.test.ts ./tests ./packages ./profiles` | 284 | **145** | 2,401 | 7.6 G (node_modules 722 M) | verify 6.8 min (1 run); package 1.0 min |
| horizon | TS/Bun + Python (pytest) + Tauri/Rust | `bun test && uv run --project research pytest -q` | 407 | **230** | 1,730 | 325 M | CI 5.0 min (2 runs); Desktop 11.3 min (3 runs) |
| gauntlet | Rust (cargo nextest) | `cargo nextest run --workspace` | 298 | **124** | 2,624 | 758 M | CI 10.4 min (5 runs); native package 9.0 min |
| cognate-workbench | TS/Bun (+ Tauri) | `bun test --timeout 15000 test` | 177 | 61 | 1,285 | 7.4 G (node_modules 387 M) | verify 7.0 min (10 runs) |
| gauntlet-game-studio | TS/Bun | `bun test` | 137 | 41 | 3,182 | 1.9 G | none recorded |
| product-actualizer | TS/Bun + Python check | `bun run typecheck && bun test && python3 tests/check.py` | 19 | 10 | 717 | 270 M | no CI runs |
| godspeed-growth | JS/Python | none evident | 30 | 5 | 452 | small | none |

Runtime figures come from GitHub Actions job durations, not local runs. Local suite time was not measured.

## 3. Session volume (counts only)

TE per-repo ledgers (`~/.agents/state/te/repos/<key>/<host>/`):

- cognate: claude 14 sessions (14 ledger lines), codex 8
- horizon: claude 14 sessions (51 ledger lines), codex 3
- gauntlet: claude 5, codex 4
- cognate-workbench: claude 7, codex 2
- product-actualizer: claude 2
- godspeed-growth: claude 3
- sea-forge (excluded): claude 29, codex 37

`sxr` is not installed on this host, so there are no sxr observations.

## 4. Risks

- **Horizon:** 67 test files reference http/fetch (grep, unverified). Network-dependent tests would confound A/A noise. The Python suite adds a second runner and `uv` dependency.
- **Cognate:** `test-results/` directory present. The Playwright e2e suite is excluded from `bun test`, but its inclusion would be heavy. Tests in `tests/`, `packages/`, and `profiles/` were not checked for flakiness.
- **Gauntlet:** nextest workspace build is memory-heavy. Free RAM is about 3.6 GB against the 3.5 GB full-gate threshold. Avoid as first host.
- **All:** proposal evidence is 2 to 5 sessions. A small candidate set could show noise, not signal. A/A run is required before reading results.
- **Config oddity:** `toolprune_protect` contains a literal `"a b"` entry in the global config. Not verified as harmful; noted only.
- Not verified: no test suite was run; CI median durations are based on very few runs for cognate (verify: 1 run).

## Method notes

- Scratch outputs: `/tmp/claude-1000/-home-sprime01-projects-sea-rs/d53494f9-b732-485f-ae8a-9ea437b07d28/scratchpad/r13/`
- Commands used: `te --help`, `te repos`, `te config show`, `te --cwd <repo> --host claude config show`, `te --cwd <repo> --host claude toolprune show`, `git log --since="6 months ago" --name-only`, `gh run list --limit 30` (read-only), `ls`/`grep`/`wc` on TE state.
