# sea-forge-settlement

## Overview

SEA Forge settlement evaluation. Turns settlement claims — authority verdicts
plus execution results — into `SettlementEvent`s, and owns the settlement
declaration ledger: hash-computed, append-only JSONL declarations with
pluggable settlement authority (local, or SWE-seed via an external transport
command).

## Interface

- Crate contract lives in [./src/README.md](./src/README.md) (modules
  `lib.rs`, `declaration.rs`, `experiment_rules.rs`).
- Key entry points, cited from source:
  - `settle(claim, workspace, run_dir)` — `src/lib.rs:settle`.
  - `evaluate_agent_output` / `validate_response_schema` / `evaluate_batch` —
    `src/lib.rs:evaluate_batch`.
  - Declaration ledger: `append_declaration`,
    `append_declaration_ledgered`, `append_declaration_ledgered_once`,
    `compute_declaration_hash`, `load_declarations` —
    `src/declaration.rs:append_declaration`.
  - Authority: `SettlementAuthority`, `LocalSettlementAuthority`,
    `SweSeedSettlementAuthority<T>`, `SweSeedTransport`,
    `CommandSweSeedTransport` — `src/declaration.rs:SettlementAuthority`.
  - Experiment rules: the six fixed 12-04 decision rules — `Rule`,
    `RuleInput`, `RuleDecision`, `RuleEvaluation`, `ReportMetric` —
    `src/experiment_rules.rs:Rule`.

## Invariants

- Write-only items settle on the honest `write_only` basis, never a fabricated
  process result (F-10, `src/lib.rs:settle`).
- Fail closed (#160): after the authority-verdict checks, a claim whose
  `SettlementCriteria::declares_criterion()` is false settles `Escalated` with
  basis `["authority_allow", "no_criterion"]` and `review_required = true`,
  never `Accepted`. This covers completed runs and write-only claims, through
  both `settle` and `settle_with_captured_criteria`. An authority deny still
  wins (`src/lib.rs:settle_inner`).
- Declarations are append-only and canonically hash-chained (hash excludes
  `declaration_hash`) (`src/declaration.rs:compute_declaration_hash`).
- Each experiment rule validates its frozen parameters before evaluation and
  leaves the rule `Unresolved`, naming what was missing, when required input is
  absent; McNemar is report-only (`src/experiment_rules.rs:Rule::evaluate`).

## Side Effects

- Appends settlement declarations to JSONL ledgers under the run directory
  (`src/declaration.rs:append_declaration`).
- Spawns the external swe-seed transport command when the SWE-seed authority
  is used (`src/declaration.rs:CommandSweSeedTransport`).

## Verification

- Run: `cargo test -p sea-forge-settlement` (repo-wide: `just test`)
