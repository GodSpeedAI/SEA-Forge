# AGENTS.md

Durable operating contract for coding agents in SEA Forge. Keep this file project-specific, behavior-changing, and earned; task state belongs in `.agents/`, and detailed subsystem guidance belongs in scoped specs/docs or nested `AGENTS.md`.

## 1. Scope and Precedence

SEA Forge is a governed capability-execution kernel: authorize every side effect before execution, then trace, evidence, settle, and record it. Process exit is not success unless settlement accepts the declared outcome.

Before substantial work:

1. Read this file.
2. Read `.agents/CURRENT_STATUS.yaml` (`just status`) and `.agents/CURRENT_STATUS.md`.
3. Read the governing spec under `.agents/specs/`.
4. Inspect affected code, tests, and configuration.
5. Load additional docs only when needed.

Instruction precedence:

1. Runtime/system safety and user constraints.
2. Nearest applicable scoped `AGENTS.md`.
3. This root `AGENTS.md`.
4. Governing normative spec in `.agents/specs/`.
5. Active plan in `.agents/plans/`.
6. Current implementation and tests.
7. General engineering defaults.

If instructions and a normative spec conflict, stop and report the conflict. Surface contradictions, hidden assumptions, unnecessary scope, and debt rather than encoding them silently.

## 2. Instruction Topology & Routing

Instructions live at the narrowest scope that completely governs them:

* **`crates/` (`crates/AGENTS.md`)**: Governs all 22 Rust workspace crates. Owns the synchronous kernel boundary (19 synchronous kernel crates vs 2 async edge crates: `sea-forge-server` and `sea-forge-agent`), the package-scoped feedback loop (`just crate-check`, `just crate-test`), domain invariants, SFWP contract synchronization, and Rust build/toolchain discipline.
* **`workbench/` (`workbench/AGENTS.md`)**: Governs the Workbench frontend (Bun workspace + React 19 web renderer; the Tauri desktop shell was removed on 2026-10-13). Owns renderer/host boundaries, generated schemas/tokens, and E2E testing evidence rules (`workbench-e2e-*`).
* **`.agents/` (`.agents/AGENTS.md`)**: Governs the durable agent workbench. Owns normative specs vs tactical plans, status handoff contracts verified by `just status-check` (`scripts/check-agent-context.sh`), and memory ledgers (`OBSERVED_DEBT.md`, `LESSONS.md`, `OPEN_QUESTIONS.md`).

## 3. Investigation and Retrieval

Investigate before asking. Use deterministic tools and repository utilities to settle mechanically answerable questions; do not spend reasoning effort inferring facts those tools can establish directly.

Use the cheapest tool that can settle the question:

* `graft map` for first-pass repository orientation.
* `graft ask "<question>" --source` for ranked architectural/behavioral context with source spans.
* `graft callers <symbol>` (`--direction out`, `--depth N`) for exact call-graph/blast-radius questions.
* `graft skeleton <file>` for signatures/spans without whole-file reads.
* `graft grep "<literal>"` for exhaustive literal matches across indexed files.
* `zvec_grep_search` or `zg` for semantic/conceptual discovery when wording/location is unknown.
* `rg --files` for inventory and `rg` for known paths, symbols, identifiers, literals, config keys, errors, or regexes.
* `rust-analyzer` semantics for Rust structural questions before grep-and-recompile loops.
* `$understand-chat`, `$understand-explain`, or `$understand-diff` only when relationships/blast radius would otherwise require broad reading; verify graph results against source/tests.

Use Graft/zvec to narrow the search space, then verify anchors with `rg` and read only relevant source/test/spec/history ranges. Ranked semantic results are not exhaustive. For unindexed files, fall back to `rg`/`grep`. If Graft truncates a span, open that exact range before finalizing.

## 4. Universal Change Boundaries

Always:

* Make the smallest effective change that fully satisfies the requested outcome; do not deliver MVP-like, partial, placeholder, or knowingly incomplete work unless explicitly requested.
* Read every file before editing it; inspect one nearby implementation pattern and its tests.
* Preserve unrelated worktree changes and avoid drive-by formatting/refactoring.
* Keep changes milestone-scoped and architecture-consistent.
* Change generators/source definitions instead of hand-editing generated zones.
* Run verification proportional to the claim.
* Record consequential state, evidence, debt, lessons, or open questions in `.agents/`.

Ask first before:

* adding/upgrading dependencies;
* changing persisted schemas, ID grammar, policy precedence, exit codes, public interfaces, CI, deployment, or architecture boundaries;
* deleting files or expanding the current milestone;
* destructive, publishing, external-write, or difficult-to-reverse operations.

Never:

* bypass authority, weaken a sandbox, allow unknown operations, or silently fall back when policy/jail infrastructure is unavailable;
* expose secrets, credentials, private keys, `.env` contents, or sensitive payloads in code, fixtures, logs, traces, evidence, or instructions;
* weaken/delete conformance tests or required gates merely to make checks pass;
* fabricate evidence, passing tests, proof results, or completion status;
* hand-edit `.ua/` or other generated zones;
* treat `.sea-forge/` runtime output as source.

## 5. Commands and Repository Verification

Run `just` from the repository root; it is the canonical human/agent command surface. Prefer existing recipes over equivalent raw Cargo commands; raw Cargo is for diagnostics or missing recipes and must not bypass stronger project gates.

Required gates by claim:

* handoff -> `just status-check` (read via `just status`)
* Rust quality -> `just check`
* Rust tests -> `just test`
* current-platform CI union -> `just ci`
* minimum proofs P1–P4b -> `just proof`
* Workbench -> `just workbench-check` (see `workbench/AGENTS.md`)
* dependency-boundary change -> `just no-async-kernel` (see `crates/AGENTS.md`)
* milestone/feature work -> governing spec's named gate

`just ci` does not include `just proof`, Workbench gates, or other-platform tests. Run applicable extra gates and report skipped platform tests with reasons. A fast inner loop changes when cost is paid, not what must ultimately be proven.

Do not run `just pr`, `clean`, secrets recipes, or other destructive/external-write recipes without explicit approval.

## 6. Testing & Development Discipline

Use test-driven development for logic, fixes, state transitions, and behavior when practical:

1. Identify the observable behavior distinguishing correct from incorrect.
2. Add or identify the focused test first.
3. Confirm it fails for the expected reason before implementing.
4. Implement the smallest coherent change.
5. Run the narrowest relevant crate/test recipe.
6. Broaden verification with blast radius.
7. Run every required milestone, CI, proof, or settlement gate before completion.

Global workstation tools are capabilities, not project policy. Repository toolchain pins, `justfile`, specs, configuration, CI, and verification contracts remain authoritative.

## 7. Git, Handoff, and Completion

**Merging and publishing need evidence.** Automation merges a pull request or publishes a commit only after `.github/actions/verified-commit` said yes about that exact commit. The checks that count are in `.github/release-evidence.json`. Put the `evidence` job before any new job that can publish; `release-guard` in CI refuses one without it. To merge: `python3 -I .github/actions/verified-commit/evidence.py merge --repo <owner>/<repo> --pr <n>`, and merge only on exit 0. "No check failed" is not evidence. Only the owner overrides.

**Three rounds, then the cause.** When reviews found something critical or major on three commits of a pull request, stop repairing findings one by one. Find what makes them possible, upstream or higher in the design, and change it there so that the whole class cannot occur. Then add a check that fails when somebody brings it back. The merge check refuses the pull request until its text has a part `## Root cause` with the lines `Class:`, `Allowed by:`, `Made impossible by:` and `Guard:`, and `Guard` names a test or check that the same pull request adds or changes. Record each review that finds something as the status `independent-review` = `failure` on the commit it read. A `success` has to link to that review on the same pull request, and counts only when it is newer than what it answers. Do not start a new pull request to begin the count again.

Use conventional commits: `type(scope): imperative summary`. Before committing, inspect the diff and run blast-radius-appropriate verification. Do not drive-by format/cleanup/rename/refactor, or overwrite/discard unrelated working-tree changes.

Follow `.agents/AGENTS.md` for handoff state requirements (`CURRENT_STATUS.yaml`, `CURRENT_STATUS.md`) and memory ledgers (`OBSERVED_DEBT.md`, `LESSONS.md`, `OPEN_QUESTIONS.md`).

Before declaring completion:

1. Inspect the final diff.
2. Run proof commands proportional to the claim.
3. Confirm no required gate, assertion, authority path, or sandbox was weakened/bypassed.
4. Record unresolved failures, debt, or uncertainty in `.agents/`.
5. Append to `.agents/CURRENT_STATUS.yaml` and mirror to `.agents/CURRENT_STATUS.md`.
6. Run `just status-check` before handoff.
7. Run `graft build` after code changes that affect indexing.
8. Leave the next move explicit if the case remains open.

Hard cap for this file: fewer than 150 lines and no more than 32 KiB.

## Agent skills

### Issue tracker

GitHub issues on `GodSpeedAI/SEA-Forge` via `gh`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default labels (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Federated by semantic owner (`GLOSSARY-MAP.md`, `semantic-concordance.md`, `docs/reference/terminology.md`, `docs/decisions/`). See `docs/agents/domain.md`.

<!-- graft:start -->
## Graft — repo context graph

This repo is indexed in `graft/`: small linked markdown nodes that explain each
system and carry exact file:line spans, kept in sync with the code through git.

For ANY task here — understanding how something works, finding where code lives,
or scoping a change — get context from the graph before grepping or opening
source files. Re-ask freely (it's cheap) and reuse literal identifiers you
already have (symbol, error string, file name) as the query. New to this repo?
Run `graft map` first — a token-budgeted orientation (dir clusters, hubs,
hotspots), no LLM, no key.

- Run `graft ask "<your question>" --source` → ranked nodes with the relevant
  code spans inlined (each hit's ≤8-line crux by default; `--full` for whole
  definitions when the crux isn't enough). Match the tool to the task shape:
  for understanding or editing, the top node IS the answer — cite its
  `covers:` file:line spans and edit straight from `--source`. For
  exhaustive tasks ("every occurrence / every caller of this pattern"), ranked
  results are top-N, not complete — run `graft grep "<literal>"` instead
  (exhaustive over indexed files, grouped by enclosing symbol), falling back
  to raw `grep -rn` only for unindexed files.
- `graft skeleton <file>` → every definition's signature + span, ~10× cheaper
  than reading the file; use it to skim an API surface.
- `graft callers <symbol>` gives precomputed, exact edges — who calls this.
  Add `--direction out` for what it calls, or `--depth N` to walk
  transitively for the full blast radius. For structural questions, skip
  ranking and use this directly.
- Or browse: `graft/INDEX.md` lists every node; follow the links.
- Monorepos and folders of multiple repos rank fairly across sub-projects —
  hits carry `[scope/]` labels naming which one they're from. Narrow with
  `graft ask "<task>" --in <scope>/` once you know where you're working.

If a returned span is truncated ("+N more lines"), open the file at that exact
range before finalizing. Only open source files when a node genuinely lacks a
needed detail, and then at the exact file:line the node points to — never
re-read whole files.

After big code changes, refresh the graph with `graft build` (deterministic,
no API key, $0).
<!-- graft:end -->
