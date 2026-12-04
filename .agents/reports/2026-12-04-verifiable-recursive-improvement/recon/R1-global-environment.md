# R1 Global environment recon (read-only)

- Generated: 2026-12-04T16:07:01Z (`date -u`)
- Scope: what is installed globally on this WSL machine that matters for governed, verifiable, recursive self-improvement.
- Vocabulary: see `~/projects/godspeed-growth/GLOSSARY-MAP.md` (not re-read in full; the map was not needed for the inventory).
- Constraints honored: read-only; no builds or test suites; no credential, auth, token or transcript contents read or printed. Session/credential files are noted by path only.
- Evidence labels: Declared, Implemented, Integrated, Empirically demonstrated, Inferred, Unknown.

## Summary

- `~/.agents` is a real, working control plane. It holds a canonical manifest, a TypeScript reconciler (`agy-sync`) that projects MCP servers, skills and hooks into about a dozen agent clients, and a TokenEconomizer (TE) state root at `~/.agents/state/te` (symlinked as `~/.tokeneconomizer`). Claude Code, Codex and others are wired to the same hooks. Classification: Integrated.
- RealityTrace (sxr) is integrated through a passive hook (`lib/te-rt/tap.py`) that writes pointer lines to a spool, and a drainer (`lib/te-rt/drain.py`) that reads the native transcript and sends events to the `realitytrace` binary. Classification: Integrated and Empirically demonstrated (counters show about 47.9k events ingested). The drainer is stale: last drain 2026-12-02, and the Claude spool was written today with about 32k pointer lines pending. Classification of the backlog: Empirically demonstrated.
- Hard verification tools are thin. Present: `cargo-nextest`, `cargo-mutants` (27.1.0), `cargo-deny`, `cargo-llvm-cov`, `gitleaks`, Rust `proptest` (25 Cargo.toml hits in sea-rs), `insta`, `loom`, `cargo-fuzz`. Absent: Lean, TLA+/TLC, Apalache, Z3, cvc5, Kani, Semgrep, CodeQL, ast-grep, stryker, fast-check, hypothesis.
- No SkillOpt, EnvOpt, AgentOpt, self-hpo or DSPy-style optimizer is installed globally. `~/projects/autoresearch` exists (Karpathy-style autonomous training loop, commit c2450ad). Classification: Implemented as a repo, Unknown as to use.
- Local model runtimes: none (no ollama, llama.cpp, vllm, LM Studio). Remote providers only (Codex model `gpt-6.2-sol`; OpenCode provider `cline-api`). The Jetson has no ollama, nvcc or trtexec.

## ~/.agents architecture and CLI centralization

Evidence:
- `~/.agents/README.md`, `AGENTS.md`, `architecture.md`, `documentation-map.md`, `source-map.md`, `DEBT.md`, `justfile`, `manifest.json`. Read.
- `manifest.json` top-level keys: `mcpServers` (12 servers, including jollimemory, serena, context7, context-mode, cloudflare*, graft, open-design, deja), `skills` (`sourceDir`, `distribution`), `hooks` (`codex`). Declared and Implemented.
- Adapters: `tooling/src/adapters/` with `AntigravityAdapter`, `CodexAdapter`, `PrimeAdapter`, `OpenCodeAdapter`, `ClineAdapter`, `ClaudeAdapter`, `ZCodeAdapter`, `SymlinkFarmAdapter` (`architecture.md` diagram). Each implements `status(manifest)` and `apply(manifest)` and uses deep structural equality (`tooling/src/manifest.ts:67`). Implemented.
- `agy-sync status` (read-only; ran it): reported drift for Antigravity, Codex and Claude Code on the `graft` MCP entry. Prime, OpenCode, Cline, ZCode, claude, grok, kiro, factory, hermes were OK. Output: "Drift detected. Run 'agy-sync apply'". Empirically demonstrated (status only; I did not apply).
- Projection model per `architecture.md`: `skills/*` is canonical and symlinked into clients. `~/.codex/config.toml` is hybrid (its `mcp_servers` section is managed; user keys preserved). `~/.gemini/config/mcp_config.json` is fully generated. Declared and Implemented.
- `~/.claude/skills` (14 entries, real directory) and `~/.codex/skills` (31 entries, real directory) are separate from `~/.agents/skills` (69 entries). The routing doc `~/.config/agents/GLOBAL_AGENT_SKILL_ROUTING.md` says the engineering canon lives under `~/.codex/skills` and that browser and presentation skills in `~/.agents/skills` are optional. Declared.
- `~/.config/agents/AGENTS.md` exists alongside the routing doc (not inspected in detail).
- `config/` holds reference configs per client: antigravity, claude, cline, codex, opencode, prime, zcode. Declared.
- `DEBT.md` lists open debts: stale `state/te/.index.lock` (low confidence), modified `tooling/fast-jev-compaction` submodule, and others. Declared.
- `state/` holds `te`, `rt`, `antigravity-backups`, `build`, `snapshot.*`, `src`, `te-integration`. Names only; contents not read.
- `reports/` holds `GLOBAL-JUSTFILE-TE-CONTROL.md` and `INSTALLATION-REPORT.md`. Not read in detail.
- `opt/realitytrace/` holds four provisioned RealityTrace builds, keyed by commit (4d154b12..., b616335..., 60bb3c2..., 6ff3e05...). Each runs `realitytrace 0.3.0`. The SXR pin is `4d154b1` (`lib/te-rt/rtcore.py:39`). Implemented and Empirically demonstrated (`--version` ran).

## TokenEconomizer + RealityTrace integration

### Where TE lives
- Python package `~/.agents/tokeneconomizer/tokeneconomizer/` with modules: `ledger.py` (overhead and effective-exec accounting), `pricing.py`, `stage.py`, `domain.py`, `config.py`, `microskills/` (distiller, envfacts, lifecycle, observe, stage), `toolprune/` (tools, codex, stage), `loopguard/` (rules, judge, envelope, state, turn, shell_edits), `plugin/` (denylist, sidecall, toolcheck), `trace/` (claude, codex, hermes, calls, catalog). Implemented.
- Plugin: `~/.agents/tokeneconomizer/plugin/` (hooks.json, codex-hooks.json, copilot, cursor, droid, scripts `te`, `te-hook`, `te_bootstrap.py`; adapters for codex-skills, hermes, opencode, pi). Implemented.
- Experiments: `~/.agents/tokeneconomizer/experiments/` (te_bench, te_harness, scripts, tests, workloads). Implemented; not run.
- State root: `~/.tokeneconomizer` -> `~/.agents/state/te` (symlink). Empirically demonstrated.
- Claude plugin cache: `~/.claude/plugins/cache/tokeneconomizer/tokeneconomizer/0.1.0`. Installed and enabled (`tokeneconomizer@tokeneconomizer: true`). Integrated.

### Hooks that invoke TE
- `~/.claude/settings.json` `hooks.SessionStart`, `UserPromptSubmit`, `PostToolUse`, `PostToolUseFailure`, `Stop`, `SessionEnd` are declared by `tokeneconomizer/plugin/hooks.json` as `${CLAUDE_PLUGIN_ROOT}/scripts/te-hook` (timeouts 10 to 60 s). Declared and Integrated.

### What RealityTrace receives from TE/native sessions (tap and drain)
1. `lib/te-rt/tap.py` (run as `python3 -I -S`) is wired to Claude Code (`~/.claude/settings.json`: SessionStart, PostToolUse, PostToolUseFailure, Stop, SessionEnd) and Codex (`~/.codex/hooks.json`: SessionStart, PostToolUse, Stop, SessionEnd). Integrated.
   - Gate: it writes only for repos that carry `<repo>/.sea/interaction/` (`tap.py` docstring, step 2). Opt-in repos found under `~/projects`: `cognate-workbench`, `Horizon`, `sea-rs`, `gs-term`. Empirically demonstrated (`find`).
   - Output: one pointer line per event to `~/.agents/state/rt/spool/<runtime>.ndjson`, 0600, never carries prompts, tool I/O or transcript text. Spool files: `claude.ndjson` (12.9 MB, modified 2026-12-04), `codex.ndjson` (5.4 MB, modified 2026-12-02). Drop counter files per runtime. Declared (docstring) and Empirically demonstrated (file sizes).
   - Stop and SessionEnd start the drainer detached.
2. `lib/te-rt/drain.py` reads native transcripts read-only (Claude, Codex, Pi parsers at `claude_events`, `codex_events`, `pi_events`), builds events and sends batches to `realitytrace ingest` through `rt_run`. Implemented.
   - Event kinds emitted (`make_event` call sites): `session_start`, `session_end`, `stop`, `usage`, `te_injection`, `te_overhead`, `journey_check`. Plus a `tool_event` helper and `hook_event`. Implemented.
   - Event IDs are deterministic (`event_id`, `drain.py:95`). Acked event IDs are stored per session under `state/rt/acked/`. Implemented.
3. `lib/te-rt/rtcore.py` owns paths, enrollment and status. Repo enrollment writes `state/rt/repos/<repo-key>.json` with schema `rt-repo/v1`; journeys use `rt-journeys/v1`; cases use `rt-case/v1`. `QUESTION_TEXT` = "What did the coding-agent sessions in this repository do, and at what token cost?" (`rtcore.py:38`). Implemented.
4. The RealityTrace binary is found in this order: `$REALITYTRACE_BIN`, then `opt/realitytrace/<pinned>/bin/realitytrace`, then PATH or `~/.cargo/bin` or `~/.local/bin` (`rtcore.py:133-151`). On this machine PATH resolves to the mise shim `~/.local/share/mise/shims/realitytrace`. Implemented.
5. `realitytrace` subcommands (from `--help`): repo, semantic, snapshot, question, threshold, run, plan, contract, verify, evidence, claim, settlement, ingest, ledger, query, projections, spool, await, doctor, queue, daemon, delta, diagnostic, residual, explain. This is the verification-relevant surface: `contract` (imports a DomainForge contract), `verify` (cargo-test or command verifier), `evidence`, `claim`, `settlement`, `ledger`. Empirically demonstrated (help output only).

### Evidence it has run
- `~/.agents/state/rt/drain-state.json` counters: `ingested_new` 47,882; `pointers` 44,329; `recon_mismatch` 125. Empirically demonstrated (counts only).
- Last drain: `{"at": "2026-12-02T21:29:02Z", "delivered": 5, "ingested_new": 5, "orphaned_sessions": 18, "pointers": 37, "sessions": 22, "te_events": 63, "rt": "OK", "errors": []}`. Empirically demonstrated.
- Staleness: the last drain is about two days old and the Claude spool has grown since. Inferred: the drainer is not running on every Stop, or is gated. Not verified.
- Enrolled repos: 6 files in `state/rt/repos/`, enrolled 2026-10-30. `state/rt/drain-state.json` shows 76 sessions. Empirically demonstrated (counts).
- `state/rt/rejected.ndjson`: 0 lines. Empirically demonstrated (`wc -l`).
- `state/rt/queue/`: 16 per-session queue dirs, 46 files total, most recent write 2026-12-04. Empirically demonstrated.
- `state/te/errors.log`: 303 lines; date-stamped entries cluster on 2026-11-20 (23), 2026-11-26 (3), 2026-12-02 (1), 2026-12-04 (3). Not read in content. Empirically demonstrated (counts).
- Tests in `tooling/te-integration/tests/` (test_rt.py, test_journeys.py, test_provision.py) and `.github/workflows/te-cold-install.yml` exist. Declared and Implemented. Not run (rule).

### RealityTrace data store
- `~/.local/share/sxr/` is 1.2 GB across about 82,000 files, with `repos/` (559 entries), `runs.json` (modified today), `recovery/`, `releases/`, and `ledger.db` files. Empirically demonstrated (`du`, `find`). Ledger row counts not measured (SQLite binary).
- `~/.local/share/godspeed/stack/workbench/sxr-data` (240 KB, 13 files, last written 2026-10-23). The other `stack/` sxr dirs are empty.

### Source repo
- `~/projects/sxr` (crates: sxr-cli, sxr-core, sxr-df, sxr-git, sxr-ledger, sxr-observed, sxr-verify; `proof/`, `contracts/`, `schemas/`, `ablation/`, `docs/`). HEAD `e314487` (main), contains `sxr-cli/src/agent_event.rs` and `tests/agent_event.rs` (agent-event schema). The pinned commit `4d154b1` exists in this repo. Implemented.
- Note: the repo is named `sxr` and the binary is `realitytrace`. There is no `~/projects/RealityTrace` directory.

### Gap: RealityTrace is not the recursion loop
- RT records and verifies events. Nothing I found reads RT verdicts back to drive skill, tool, verifier or harness changes. The `te-rt` drain pipeline is one-way (transcript to RT). Inferred from `drain.py` and `rtcore.py` surfaces; not verified by searching for a consumer of `rt query` output.
- TE's `microskills/distiller.py` and `toolprune/` do learn from traces, but they are TE-internal. Implemented.

## Hooks and plugins

### Claude Code (`~/.claude/settings.json`)
Enabled plugins: `i-have-adhd@i-have-adhd`, `context-mode@context-mode`, `fast-jev-compaction@fast-jev-compaction`, `rust-analyzer-lsp@claude-plugins-official`, `tokeneconomizer@tokeneconomizer`, `egm@egm`. Cache dirs under `~/.claude/plugins/cache/`: claude-plugins-official, context-mode (2.1.6), egm (0.1.0), i-have-adhd (0.1.0), tokeneconomizer (0.1.0).

Hooks by event (command, abbreviated):
- SessionStart: `serena-hooks activate`; `te-rt/tap.py --runtime claude`; `deja-hook hook-context`; `graft-hooks.cjs session-start`.
- PreToolUse: `serena-hooks auto-approve` and `remind`; `deja-hook hook-tool` (Bash, PowerShell, Edit, Write, MultiEdit, NotebookEdit, Task, Agent); `graft-hooks.cjs pre-edit` (Write/Edit/MultiEdit); `graft-hooks.cjs pre-bash`.
- PostToolUse: `te-rt/tap.py`; `deja-hook hook-tool-after` (Bash, PowerShell); `graft-hooks.cjs post-edit`; `graft-hooks.cjs tool-savings` (Bash, graft, trail, Read, Grep, Glob, Skill).
- PostToolUseFailure: `te-rt/tap.py`; `deja-hook hook-tool-after`; `graft-hooks.cjs post-bash-fail`.
- Stop: `te-rt/tap.py`; `graft-hooks.cjs stop`.
- UserPromptSubmit: `deja-hook hook-prompt`; `graft-hooks.cjs prompt`.
- PreCompact: `deja-hook hook-precompact`.
- SessionEnd: `serena-hooks cleanup`; `te-rt/tap.py`; `deja-hook hook-session-end`; `graft-hooks.cjs session-end`.
- The TE plugin's own `hooks.json` adds `te-hook` on SessionStart, UserPromptSubmit, PostToolUse, PostToolUseFailure, Stop and SessionEnd (plugin-level, not in the settings file). Declared.
- Classification: Integrated (settings wiring and invocation). `deja` and `graft` hooks are the most event-dense.

### Codex (`~/.codex/hooks.json`)
- Hooks mirror Claude: `tap.py --runtime codex` (SessionStart, PostToolUse, Stop, SessionEnd); `deja-hook` (SessionStart, PreToolUse, PostToolUse, UserPromptSubmit, PreCompact, SessionEnd); `graft-hooks.cjs` (pre-bash, post-edit, codex-post-bash, session-start, prompt, stop, session-end); context-mode (SessionStart, PreToolUse, PostToolUse, PreCompact, UserPromptSubmit, Stop). Integrated.
- `~/.codex/config.toml`: `model = "gpt-6.2-sol"`. Named provider tables: none printed by my grep. Hybrid file, drifted for `graft` (per `agy-sync status`).

## Relevant skills

Claude Code skills (`~/.claude/skills`) and Codex skills (`~/.codex/skills`) are separate real directories. Items that matter for verification, review, evaluation, experimentation, optimization, memory or learning:

- `deja-search`, `deja-history` — recall of past sessions, settled decisions and banned tools. Deja binary 0.24.3 at `~/.local/bin/deja`.
- `graft` — code index and graph (graft CLI 0.17.0, `~/.cache/nub/node/26.8.2/bin/graft`). Its MCP server failed to connect this session.
- `tokeneconomizer:status`, `:config`, `:facts`, `:microskills`, `:toolprune`, `:untool`, `:repos`.
- `fast-jev-compaction` — context compaction; relevant to memory, not verification.
- `diagnosing-bugs`, `tdd`, `code-review`, `security-review`, `sea-forge-hardening-review` (uses a different model CLI for an adversarial review of a frozen diff). Relevant to verifier design.
- `governed-runtime-probing` — produces runtime enforcement evidence for SEA-Forge backends by probing forbidden side effects from outside the sandbox. Directly relevant to evidence design.
- `native-harness-roles` — routes Builder, Critic, Verifier, Researcher, Architect roles among CLI harnesses. Relevant to role separation.
- `neatcode`, `ponytail-review`, `ponytail-audit`, `ponytail-debt` — review and debt harvesting.
- `improve-codebase-architecture`, `codebase-design`, `domain-modeling` — design vocabulary; not optimization.
- `writing-for-agents`, `skill-creator`, `plugin-authoring`, `claude-api` — authoring skills, relevant if skills become the optimized artifact.
- `wizard` — generates human-only step wizards; relevant to operator gates.
- `loop`, `schedule` — recurring or scheduled runs; a possible driver for bounded experiments.
- `fewer-permission-prompts`, `claude-approvals` — approval policy; relevant to disposition authority.
- No skill named after SkillOpt, EnvOpt, AgentOpt, autoresearch or self-HPO.

## Verification tooling table

| Tool | Version | Path | Status |
|---|---|---|---|
| cargo | 1.99.0 | `~/.cargo/bin/cargo` | Present |
| rustc / rustup | 1.29.3 (rustup) | `~/.cargo/bin` | Present |
| cargo-nextest | 0.9.143 | `~/.local/share/mise/shims/cargo-nextest` | Present |
| cargo-mutants | 27.1.0 | `~/.cargo/bin/cargo-mutants` | Present |
| cargo-deny | 0.20.2 | `~/.cargo/bin/cargo-deny` | Present |
| cargo-llvm-cov | not reported (`--version` not accepted; subcommand form) | `~/.cargo/bin/cargo-llvm-cov` | Present, version Unknown |
| cargo-fuzz | not installed as binary | sea-rs has `cargo-fuzz`/`libfuzzer-sys` in Cargo.toml | Declared only |
| proptest | crate | 25 Cargo.toml hits under `~/projects/sea-rs` | Implemented in deps |
| insta / loom / arbitrary | crates | 3 / 1 / 1 Cargo.toml hits | Implemented in deps |
| gitleaks | 8.30.1 | `~/.local/bin/gitleaks` | Present |
| realitytrace | 0.3.0 | mise shim; also `opt/realitytrace/*/bin` | Present |
| domainforge | present on PATH | mise shim | Present, version Unknown |
| sccache | present | `~/.cargo/bin/sccache` | Present (not a verifier) |
| lean / lake / elan | none | - | Missing |
| TLA+ (tlc, tla2tools.jar), Apalache | none | - | Missing |
| z3, cvc5 | none | - | Missing |
| Kani | none | - | Missing |
| Semgrep, ast-grep, CodeQL | none | - | Missing |
| stryker, fast-check | none in `~/.agents/tooling` or sea-rs package.json | - | Missing |
| hypothesis, pytest, mypy, ruff | none on PATH; pytest is a dev-extra in `~/.agents/tokeneconomizer/pyproject.toml` | - | Missing on PATH |
| uv | 0.12.1 | - | Present |
| node | 26.8.2 | `~/.cache/nub/node/26.8.2/bin/node` | Present |
| bun | 1.4.0 | - | Present |
| docker | 29.7.2 | - | Present (not used per repo rule) |
| podman | none | - | Missing |

## Model runtimes

- Local: ollama, llama.cpp (`llama-cli`, `llama-server`), vllm, LM Studio (`lms`) — all MISSING. `~/.ollama` and `~/.lmstudio` absent. Empirically demonstrated.
- Listening ports on loopback (`ss -ltn`, names not resolved): 5432 (Postgres), plus several ephemeral ports. Which runtimes they belong to was not determined. Unknown.
- Remote/CLI harnesses: `claude` 2.1.336 at `~/.local/bin/claude`; `codex` at `~/.local/bin/codex` (version not reported); `opencode` v2.2.0 at `~/.opencode/bin/opencode`; `gemini` MISSING on PATH but `~/.gemini` present; `hermes` MISSING on PATH but `~/.hermes` present; `~/.prime` present.
- Provider names (no keys): Codex model `gpt-6.2-sol`; OpenCode `opencode.jsonc` provider `cline-api`, model `cline-pass/glm-5.2`. Other OpenCode json files declare no providers.

## Compute

WSL (this machine):
- `nproc` = 6.
- `free -m`: total 7,944 MB; used 3,819; free 234; available 4,124; swap 12,288 MB total, 4,455 MB used. Available RAM is about 4 GB, so the "~3 GB free" budget is comfortably met for light work only.
- `df`: `/` (sdd) 1007G, 406G available; `/tmp` tmpfs 3.9G.
- GPU: `nvidia-smi` MISSING.

Jetson (`ssh jetson`, read-only command as specified, exit 0):
- Linux `jetson` 5.15.185-tegra aarch64.
- `/etc/nv_tegra_release`: R36 (release), REVISION 5.0, JetPack-class L4T r36.x, kernel variant oot.
- Memory: 62,827 MB total, 42,550 used, 15,360 free, 19,552 available. Swap 31,413 MB.
- Disk `~`: `/dev/nvme0n1p1` 1.9T, 499G available.
- `ollama` NOT found; `python3` = `/usr/bin/python3`; `nvcc` NOT found; `trtexec` NOT found.
- Home contains `projects`, `jetson-backups`, `jetson-target-report.txt`, `worktrees`, `workbench-arm64-build`, `install-cognate-workbench.sh`, `install-context-kernel.sh`, `df-arm64`. Names only; no file contents read.
- Classification: Empirically demonstrated (command output).

## Gaps / Unknowns

1. The RT drainer is stale (last drain 2026-12-02) and the Claude spool holds about 32k unprocessed pointers. Whether the drainer is blocked or simply not triggered was not determined.
2. `agy-sync` reports drift for `graft` across Antigravity, Codex and Claude; I did not apply or inspect the diff.
3. No consumer of RealityTrace verdicts was found. The loop from verdict to skill, tool, verifier or harness change is not implemented in the global layer. Inferred.
4. `realitytrace doctor`, `ledger`, and `query` were not run (they might write state, and the rules limited me to cheap commands). Ledger record counts for `~/.local/share/sxr` are unmeasured.
5. Loopback listeners (`127.0.0.1:5432`, plus ephemeral ports) are unattributed.
6. `cargo-fuzz` and `cargo-llvm-cov` versions could not be read; the fuzz binary is not on PATH.
7. `gemini`, `hermes`, `grok`, `kiro`, `factory` CLIs are reported as synced by `agy-sync` but are not on PATH here. Only their config dirs were seen.
8. `~/.config/agents/AGENTS.md` and the `reports/` docs were not read in full.
9. `~/projects/autoresearch` is a Karpathy-style autonomous-experiment loop on LLM training. Whether it is used by this owner, or is adaptable to skill or harness experiments, is Unknown.
10. `DEBT.md` open items (`.index.lock`, submodule drift) were noted but not verified.
