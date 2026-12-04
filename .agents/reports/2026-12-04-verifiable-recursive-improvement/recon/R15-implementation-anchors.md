# R15 implementation anchors (read-only recon)

Generated: 2026-12-04T17:49Z (`date -u`). Source: `git show HEAD:` / `git grep HEAD` of
sea-rs at 188a823b, plus the gauntlet, sxr and cognate HEADs, `gh issue view`, and `--help` output
for `te`. No builds, tests, checkouts or edits were made in the working trees.

Line numbers are at HEAD. "Not found" means the search named in the item came back empty.
"Not verified" means the item was located but the body was not read.

---

## 1. Settlement (sea-forge-settlement)

- `settle` at `crates/sea-forge-settlement/src/lib.rs:22-28`: public entry; calls `settle_inner(..., None)`.
- `settle_with_captured_criteria` at `lib.rs:31-38`: public; takes `CapturedCriteria` and calls `settle_inner(..., Some(captured))`.
- `settle_inner` at `lib.rs:40` (private, to about line 202): builds `basis: Vec<String>` and the status. Order: escalate, then deny, then write-only, then process result. Returns `SettlementEvent` with `review_required` at line 201.
- `CapturedCriteria` at `lib.rs:14-18`: `stdout: Option<&mut dyn Read>`, `artifacts: &BTreeMap<String,bool>`.

Production callers of `sea_forge_settlement::settle` (exact match, excluding `tests/`):
- `crates/sea-forge-case-runner/src/cell_episode.rs:724`
- `crates/sea-forge-case-runner/src/lib.rs:335`
- `crates/sea-forge-cli/src/commands/resume.rs:560` and `:1030`
- `crates/sea-forge-cli/src/pipeline.rs:637` (`settlement::settle`)
- `crates/sea-forge-cli/src/plan_pipeline.rs:812`
- `crates/sea-forge-server/src/case_dispatch.rs:1132`

Production caller of `settle_with_captured_criteria`: `crates/sea-forge-server/src/case_dispatch.rs:1077` only.
Test callers are inline in `lib.rs` (lines 499-683) and in `tests/criteria_provenance.rs`.

`SettlementStatus` at `crates/sea-forge-core/src/types.rs:920-926` (derive at 920, enum at 922): `Accepted` (923), `Rejected` (924), `Escalated` (925).

`SettlementCriteria` at `types.rs:753`. Fields in order:
- `require_exit_zero: bool` (755)
- `required_artifacts: Vec<String>` (757)
- `stdout_must_contain: Option<String>` (759)
- `agent_output_must_contain: Option<String>` (762)
- `require_approval: bool` (764)
- `evaluator: Option<String>` (767)
- `records: Option<String>` (770)
- `per_record_evaluator`, `min_pass_ratio`: follow after 770 (not verified).

**Name collision.** `crates/sea-forge-authority/src/cep.rs:58` defines a different `SettlementCriteria` with `min_supporting: u32` and `min_reliability: String`. Its `Default` impl is at `cep.rs:65-71` (1 / "medium"), and `sha256()` is at `cep.rs:84`.

`SettlementClaim` at `types.rs:884-900`: `run_id` (885), `plan_item_id` (886), `criteria_ref` (887), `criteria` (888), `execution` (889), `authority_verdicts: Vec<Verdict>` (890), `evaluator_scores` (893), `batch` (895), `write_only` (900).

`SettlementEvent` at `types.rs:936-946`: `version` (937), `settlement_id` (938), `run_id` (939), `status` (940), `basis: Vec<String>` (941), `review_required` (942), `settled_at` (943), `criteria_ref` (945).

`Verdict` at `types.rs:455-459`: `Allow`, `Deny`, `Escalate`.

Basis strings, all defined inline in `settle_inner` (`lib.rs`):
- `authority_escalate` (48), `authority_deny` (51), `authority_allow` (54), `write_only` (60), `required_artifact_present|missing:<path>` (64)
- `spawn_failed` (82), `timed_out` (86), `jail_violation` (90), `suspected_jail_violation` (98)
- `exit_zero` / `exit_nonzero` (105)
- `stdout_match` / stdout mismatch (about 110-128)
- `evaluator_score:<name>=<score>` (138); `batch_pass_ratio`, `batch_threshold`, `batch_passed` (142-144); `batch_below_threshold` (146)
- `legacy_unattributed_criteria` (187)

Consumers (non-test):
- `crates/sea-forge-server/src/sfwp/run_views.rs:749` (`join_basis` for `exit_zero`), `:773` (`stdout_match`), `:813-821` (`authority_escalate` / `authority_allow`)
- `crates/sea-forge-server/src/delegation.rs:770` and `agent_probe.rs:357` (emit `authority_allow` directly)
- Delegation-specific basis constants: `types.rs:105-110` (`delegation_basis` module)

## 2. Default or empty SettlementCriteria (non-test, approximate)

`SettlementCriteria::default()` and struct literals in non-test code, by file (counts are file-level matches on `default()` or `SettlementCriteria {`; I did not confirm each one is outside `#[cfg(test)]`):
- `crates/sea-forge-planner/src/templates.rs`: 10 (lines 354, 670, 700, 720, 747, 814, 836, 960, 1118, 1217). Several are `::default()`, the rest are literals.
- `crates/sea-forge-planner/src/lib.rs`: 3 (40, 119, 177)
- `crates/sea-forge-server/src/sfwp/run_views.rs`: 3 literals (1267, 1279, 1311)
- `crates/sea-forge-authority/src/cep.rs`: 3 (the CEP type, not the core one)
- `crates/sea-forge-server/src/delegation.rs`: 2 (2578 literal; 2691 CEP `::default()`)
- `crates/sea-forge-server/src/cep_authority.rs`: 2 (170-172, CEP type built from config)
- `crates/sea-forge-authority/src/lib.rs`: 2 (3967, 5484; probably tests)
- Single hits: `crates/sea-forge-cli/src/commands/approve.rs:178`, `commands/artifact.rs:349` (literal), `commands/manager.rs:313`, `crates/sea-forge-planner/src/criteria.rs:384`, `crates/sea-forge-server/src/agent_probe.rs:165`, `swe_seed_reconciliation.rs:566`, `crates/sea-forge-core/src/types.rs:753` (definition)

Planner templates. The planner is `crates/sea-forge-planner/src/templates.rs`, not the CLI. `crates/sea-forge-cli/src` has no template module of its own. Its template-driven path is `crates/sea-forge-cli/src/plan_pipeline.rs:144-180`, which calls `sea_forge_planner::is_built_in_template_ref` (line 151) and `sea_forge_planner::derive_from_template` (line 168). `pipeline.rs:666` copies `template_ref`. `pipeline.rs:88-96` holds the ADLC/ODI domain-model label.

`synthesized_proposal`: `crates/sea-forge-cli/src/commands/manager.rs:292` (called at 221). The `SettlementCriteria::default()` at `manager.rs:313` sits in or next to that function (not confirmed).

## 3. CEP authority path (sea-forge-authority/src/cep.rs, 4338 lines)

- `CepAuthorityService` impl starts at `cep.rs:852`.
- `evaluate` (private): `cep.rs:1081`.
- `decide` (pub): `cep.rs:1131`. It calls `evaluate` at 1138 and `bind_criteria` at 1224 (approval path) and 1246.
- `bind_criteria`: `cep.rs:1073-1079`. On an Allow verdict it pushes `"settlement-criteria:{criteria.sha256()}"` into `policy_refs`.
- `policy_escalate`: set at `cep.rs:1153` (`reason_codes = ["policy_escalate"]`). The `policy_refs` entry `floor:semantic_closure_differs` is pushed at about 1160.
- Approval: `approval_id_for` at 811, `approvable()` at 829 (requires `policy_escalate` or `candidate_resolution`). `resolve_approval` at 1272. The approval is recorded in `policy_refs` as `approval:<id>` at 1223.
- Criteria binding read-back: `allowed_operation` at `cep.rs:1842`; `criteria_sha256` is parsed from `policy_refs` at 1866-1870. `settle_inner` (CEP) at 2161 requires it at 2175 (`bound`) and writes it at 2385.
- Verifier and criteria echo check: `verify_declaration_echoes_request` at `cep.rs:3193`, with `criteria_sha256` at 3217-3218 and `verifier_sha256` at 3241-3242.
- `settle` / `settle_with` / `settle_for_receipt` at 2117 / 2127 / 2140. `settle_obligation_for_receipt` at 2151.
- `SettlementReceipt` struct at `cep.rs:1495` (`operation_id`, `subject_refs`, `world_ref`, `authority_decision_ref`, `issuer`, `status`, `final_status`, `ledger_id`, `ledger_entry`, `payload_hash`, `envelope_id`). Built at 1739 inside `receipt_of` (1678).
- Server: `crates/sea-forge-server/src/cep_authority.rs`, 777 lines. `respond` at 413 (`pub fn respond(config, root, envelope, caller) -> Value`). Also `settle_receipt` 521, `settle` 595, `submit_evidence` 429.
- Not found: any `policy_refs` check outside `cep.rs` (grep limited to `crates/`).

## 4. Authority policy files

- Bundle load: `crates/sea-forge-authority/src/lib.rs:901` (`pub fn load(path: &Path)`, `fs::read_to_string`). Format is YAML-looking: bundle surface files are named `policies/{surface}.yaml` (line 3731, inside a test-looking block; not confirmed which code path reads them in production).
- Bundle identity: `policy_bundle_hash` / `policy_bundle_version` fields at lib.rs:375-377, checked at 1058-1089.
- Risk vocabulary: `HIGH_RISK_CLASSES` at `lib.rs:689-694` (`security_implementation`, `customer_private`, `credential_bearing`, `policy_thresholds`). `VALID_CLAIM_CLASSES` and `CELL_BINDING_DIMENSIONS` are referenced in `crates/sea-forge-authority/src/README.md:15` (definitions not located in this pass).
- Floor rule: a semantic-change transition always escalates (`cep.rs:333`, `cep.rs:1142`).
- Not found: a repo-level authority policy file (yaml/toml/json) at HEAD outside the bundle code path. Not verified in `config/` or `policies/` directories (none listed at HEAD root in this pass).

## 5. THOTH ask (crates/sea-forge-thoth/src/service.rs)

- `pub fn ask(root, actor_id, kind, subject, purpose, case_id: Option<&str>) -> Result<ThothAnswer, ForgeError>` at `service.rs:303`.
- Validations at 304-330. `case_id` is checked only for being non-empty (326-329, the message calls it a "read-scope reference").
- Answers read the whole ledger: `LedgerSnapshotView::open(root)` at 332; `load_surface_policy(root, actor_id)` at 333; `answer_question(...)` at 358.
- `case_id` is stored in the question record (343) and never used as a filter.
- Not found: any scope or tenant filter. A scope filter would go between `open` (332) and `answer_question` (358), or inside `LedgerSnapshotView`.

## 6. sea-forge-capability

- Public API (skeleton): `lib.rs:15` `validate_extension_descriptor`; `lib.rs:61` `append`; `lib.rs:76` `RecallQuery`; `lib.rs:83` `recall`.
- `memory.rs`: `compute_dedup_key` 22, `extract_from_envelope` 37, `append_memory_items` 77, `load_memory_items` 96, `MemoryRecallQuery` 156, `recall_memory` 165, `rebuild_index` 215, `query_index` 284, `recall_with_fallback` 349.
- `promotion.rs`: `default_v02_policy` 53, `save_policy` 80, `load_policy` 89, `declaration_qualifies` 117, `load_envelopes` 163, `build_capability_record` 190 (returns `CapabilityRecord`, constructed at 443), `rebuild_capability` 485, `require_proven` 516, `load_declarations` 546 (reads settlement declarations), `append_capability_record` 566.
- Answer to the question: yes, it derives demonstrated capability from ledgered settlement declarations plus envelopes (`build_capability_record`), not from `SettlementEvent` directly.
- `CapabilityRecord` type definition: not located within the capability crate's `pub` items (likely `sea-forge-core`; not verified).

## 7. T18 paired runner

- Runner: `.agents/evidence/godspeed-bounded-judgment/T18/run_paired.py` (250 lines, Python, `#!/usr/bin/env python3`). Phases via `--phase {acquire,score,report,all}` (argparse at 232-235), default providers `deepseek-clinepass,muse-spark-free`.
- Inputs: Condition A reuses `.agents/evidence/godspeed-bounded-judgment/T16/expanded-round/provider-raw-results.json` (`COND_A`); the corpus manifest is `.agents/preregistrations/godspeed-bounded-judgment-T16.expanded-corpus-manifest.yml`. It imports `run_remeasure` from `../T16`.
- Outputs: `T18/observations.jsonl` (`STORE`, append-only, 39); `T18/paired-report.yml` (written in `phase_report`, lines 203-220). Uses sqlite3 and yaml.
- Prereg hash: `PREREG_SHA = "cd2ff459..."` hard-coded at line 27 (verify before trusting).
- Prereg file: `.agents/preregistrations/godspeed-bounded-judgment-T18.prereg.yaml` (exists at HEAD).
- McNemar: the script imports `comb` (exact binomial), but the literal "mcnemar" does not appear in `run_paired.py`. Not verified where the test statistic is computed.
- Other paired-analysis scripts: `.agents/evidence/godspeed-bounded-judgment/T27/run_claim_obs.py` and `.../T28/verify_disposition.py`.
- Gauntlet `~/projects/gauntlet/scripts/prereg-check.sh` (bash). Usage `scripts/prereg-check.sh <task-number>`. Reads `.agents/research/preregistrations/task-<N>.prereg.yaml` and `task-<N>.prereg.sha256`, computes `sha256sum`, and compares. Read-only. Fails on missing prereg, missing hash file, or mismatch.

## 8. Evidence and preregistration layout (examples at HEAD)

- Evidence: `.agents/evidence/<initiative>/<task>/` e.g. `godspeed-bounded-judgment/T18/{run_paired.py, observations.jsonl, paired-report.yml}`, `godspeed-bounded-judgment/T16/expanded-round/provider-raw-results.json`, `casework-live-wiring/T10/run-<timestamp>/cell-durable/cases/case_<id>/runs/run_<id>/{authority.json, settlement.json, evidence.jsonl, trace.jsonl}`.
- Other evidence roots: `bootstrap-config-remediation`, `branch-reconciliation-20261021`, `e2e`, `fde-field-case`, `security-v1`, `security-v2`.
- Preregistrations: `.agents/preregistrations/godspeed-bounded-judgment-T<NN>.prereg.yaml`, with companions `...-T01.corpus-manifest.yml`, `...-T16.provider-substitution-addendum.yaml`. Subdirectory `.agents/preregistrations/fde-s1/`.
- Gauntlet variant: `.agents/research/preregistrations/task-<N>.prereg.yaml` plus `.prereg.sha256`, with `TEMPLATE.prereg.yaml`.

## 9. justfile (sea-rs, 1738 lines)

- `status` line 144: `tail -n 1 .agents/CURRENT_STATUS.yaml`.
- `status-check` line 149: `scripts/check-agent-context.sh`.
- `check-package` 89; `check-fast` 121; `check` 132.
- `test` line 350: `cargo test --workspace --all-features --locked --no-fail-fast`.
- `test-shard` 357 (server vs rest).
- `crate-test` line 382: `cargo test -p "{{crate}}" --locked "{{test_filter}}"`.
- `test-package` line 387: `just crate-test "{{package}}"`.
- `no-async-kernel` 443: lists `sea-forge-authority` and `sea-forge-settlement` among kernel crates.
- Per-crate commands: `just test-package sea-forge-settlement` or `cargo test -p sea-forge-settlement --locked`; the same with `sea-forge-authority`.
- CI: `.github/workflows/ci.yml:411` runs `devbox run -- cargo test -p sea-forge-authority --test opa_candidate -- --include-ignored`.

## 10. Issues (GodSpeedAI/SEA-Forge, read via gh)

- #118 "CognitiveOS convergence 7B: Settle one governed recursive operation end to end" (OPEN; parent #108). Acceptance: (1) real authenticated authority ingress; a committed allow precedes spawn, binds the host-enforced profile, and cumulative spend is independently verified. (2) Real DomainForge snapshot and World Reference; runtime exchanges validated against CEP profiles, including seven RealityTrace corroboration fields. (3) Independent corroboration followed through Child Run, evidence and a final receipt, observed via the Workbench outbox; replay preserves receipt identity. (4) Wrong lineage, unsupported profile, unknown world, changed criteria, missing corroboration or contradictory evidence block settlement; an interrupted operation with unresolved effects cannot retry. (5) Publish qualification evidence.
- #142 "T6: CaseContext Handoff & End-to-End Trace Correlation (Horizon -> Workbench -> SEA-Forge -> sxr)" (OPEN; part of #135). Acceptance: (1) Horizon's Workshop adapter forwards Actor, CaseContext (caseId, worldRef, episodeRef), assertedBy, worldCorroboration and traceparent. (2) sea-forge-server enables span propagation and records (trace_id, case_id, assignment_id, world_ref) in authority and SFWP logs. (3) sxr-core observation metadata accepts optional trace_id and assignment_id without breaking hash-chain verification on historical records. (4) Cross-process handoff, trace propagation and tampered-World-Reference negative tests pass.

## 11. TokenEconomizer toolprune (`~/.agents/bin/te`, Python CLI)

- Commands (from `te toolprune --help`): `show` (proposed deny list and its evidence), `apply [ITEM...]`, `restore [ITEM...]` (removes entries the plugin added), `refresh-catalog`, `measure`, `apply-pending` (writes a pending `auto` deny list after idle time).
- `apply` writes to the repo's settings: tools for Claude Code, capabilities for Codex, MCP servers for Copilot (per `te --help`). For Claude that is `.claude/settings.json` in the repo.
- State: `~/.tokeneconomizer/` (`config.json`, `index.json`, `repos/<repo-key>/<agent>/folded.json` and `injection.json`, `sessions/`, `locks/`, `errors.log`). The exact proposal file name for toolprune was not located.
- Config: `te config show | set KEY=VALUE [--global]`. Keys include `loopguard`, `microskills`, `repomap`, `history_import`.
- Restore: `te toolprune restore [ITEM...]`.

## 12. ~/.agents layout and ownership

- Ownership: `~/.agents` is `sprime01:sprime01`, mode 755. `manifest.json` is `sprime01`, mode 644. `~/.agents` is itself a git repo.
- Top level: `skills/` (about 70 dirs), `manifest.json` (+ `manifest.json.bak`), `schema/manifest.schema.json`, `bin/` (`agy-sync`, `te`, `te-pi`, `te-prime`, `graft`, `deja`, `serena`, `context-mode`, `od`, and others), `config/` (per-agent: antigravity, claude, cline, codex, opencode, prime, zcode), `hooks/` (empty), `instructions/`, `state/`, `tokeneconomizer/`, `tooling/`, `graft/`, `lib/`, `opt/`, `docs/`, `reports/`, `AGENTS.md`, `architecture.md`, `justfile`.
- Protected contracts: no existing directory holds policy or contracts (`find ~/.agents -maxdepth 2 -iname "*contract*" -o -iname "*polic*"` returned nothing). `config/` and `schema/` are the closest candidates.
- `agy-sync` is in `bin/`.

## 13. cognate (~/projects/cognate)

- Test commands (`package.json`): `"test": "bun test ./compatibility/phase0/sqlite.test.ts ./tests ./packages ./profiles"`, `"test:properties": "bun test ./tests/properties"`, `"test:e2e": "cd tests/e2e && bun x playwright test -c playwright.config.ts"`. Per-package runs use `bun test <path>` (not separately verified). No root `bunfig.toml`. A root `justfile` exists.
- Top level: `packages/`, `profiles/`, `tests/`, `compatibility/`, `scripts/`, `templates/`, `docs/`, `landing/`, `validation/`, `proto/`, `requirements/`, `examples/`, `brand/`, `actualize/`, `graft/`, `test-results/`, plus `AGENTS.md`, `CONTRIBUTING.md`, `EGM.md`, `GLOSSARY.md`, `README.md`, `opencode.json`, `package.json`, `bun.lock`, `tsconfig.json`, `release-please-config.json`.
- Agent config TE could change: `.claude/` (dir, `settings.json` not separately listed), `.agents/` (AGENTS.md, CURRENT_STATUS, DEBT, OPEN_QUESTIONS, plans, prompts, reports), root `AGENTS.md`, `opencode.json`. No root `.mcp.json` and no root `CLAUDE.md`.
- Commits in last 6 months touching both a test-like path and a non-test path: about 149. This is an approximate awk heuristic (path matches `test|spec`), not an authoritative count.

## 14. Gauntlet (~/projects/gauntlet)

- `BlastRadius` enum: `crates/gauntlet-domain/src/values.rs:228` (inside a `wire_enum!` block; variants `Contained, Local, CrossCutting, Irreversible` on line 229). The doc comment says ordering for raises is declaration order.
- "May raise, never lower": doc in `crates/gauntlet-app/src/govern/posture.rs:22` and `:121`, and the refusal message at `:147` ("the runtime never lowers a Unit's blast radius or authority"). Tests: `crates/gauntlet-cli/tests/antigaming.rs:1535-1568`, `crates/gauntlet-cli/tests/g7_tier_downgrade.rs:5-13`. Enforcement function itself not located in this pass.
- Eight-condition gate: `crates/gauntlet-app/src/promote/gate.rs`. Header lists the eight conditions (lines 2-62). Gate struct `new` at 200; signature `pub fn adjudicate(&self, revision: &RevisionId, input: &GateInput, deadline: Deadline) -> Result<GateVerdict, GateError>` at line 229. `target_is_governance_bearing` at 705.

## 15. RealityTrace (~/projects/sxr)

- Query: `sxr query evidence --repo <repo_id> --entity <entity>`. Clap enum `QueryCmds::Evidence { repo, entity }` in `sxr-cli/src/main.rs` (dispatch at 980-981). Implementation: `sxr-cli/src/commands.rs:2638-2648` (`query_evidence`). It requires the entity to be committed (`durability::ensure_committed`), then rebuilds projections and calls `projections::query_evidence_declared`.
- Ledger export: `sxr ledger export --repo <repo_id>` (`LedgerCmds::Export { repo }` at `main.rs:589`, dispatch at 977). A `--json` flag appears on the `ledger export` test invocations (`sxr-cli/tests/command_verifier.rs:135`). `ledger_export` function in `commands.rs` (not read).
- Evidence and observation IDs: `evidence_id` field at `sxr-core/src/types.rs:208` and `:281`; generated as `evidence:recorded:{event_id}` in `sxr-core/src/evidence_record.rs:171`.
- Observation kind: `observation.recorded` (`sxr-core/src/record_kinds.csv:16`).
- Digest: `content_digest(value: &Value) -> String` at `sxr-core/src/proof_ingest.rs:356` (body not read). Settlement content is recomputed with it at 785.
- Not verified: whether the observation record carries its own digest field, and the exact `ledger export` output shape.

## Not found or not completed

- Item 3 `respond` body, item 6 `CapabilityRecord` type location, and item 14 enforcement of "may raise, never lower" in the gate are located but not read in full.
- Item 4 production load site for `policies/{surface}.yaml` was not traced.
- Item 11 exact toolprune proposal file name not located.
- Item 13 per-package command not verified by running.
