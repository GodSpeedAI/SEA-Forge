# R6 recon: CEP (canonical-evaluation-protocol) and Gauntlet

Date of recon: 2026-12-07 (UTC). Read-only. Fetched both repos (`git fetch --all --prune`); no checkout, reset, commit or push. All claims cite `origin/...` refs unless marked otherwise.

Legend: `implemented` = code + tests on origin/main · `partial` · `disconnected` · `duplicated` · `obsolete` · `branch-only` · `described-only` (spec/doc only, no implementing code found).

---

## 1. Repo state

### 1a. CEP (`~/projects/cep`, GitHub GodSpeedAI/canonical-evaluation-protocol)

| Ref | Head | Date | Notes |
|---|---|---|---|
| `origin/main` (= local `main`) | `d6d3b96` | 2026-11-27 | `docs(domain): consolidate approved GodSpeed vocabulary (#4)`. 304 tracked files. |
| `origin/rfc/capability-calibration` | `1e4b523` | 2026-11-30 | 13 commits ahead of main. Adds RFC-0001, `src/cep/calibration/*`, `attestation/` (npm), `examples/calibration/`, `tests/test_calibration.py`, optional CI job `optional-attestation`. 23 files, +2988/-2 vs main. |
| `origin/rfc/semantic-least-privilege` | `d4b4259` | 2026-12-06 | 24 commits ahead of main. Carries RFC-0001 **and** RFC-0002, plus the same `attestation/`. Latest commit adds SLP regression and corpus to CI. |
| `origin/fde/integration` | `8b6fc90` | 2026-11-13 | Old. Its `rfc/` holds only template and index files (no RFC-0001/0002). Other content not inspected. Worktree `~/projects/_wt/fde-cep-integration`. |
| `origin/docs/godspeed-vocabulary` | — | 2026-11-27 | Glossary frontmatter follow-up; already reflected in main's `GLOSSARY.md`. |
| Detached `~/projects/gsr-heads/cep` | `5111ec3` | — | Pinned head used by the GodSpeed glossary map link. Not checked out by me. |

Note: RFC-0001 and RFC-0002 **do not exist on main**. `rfc/` on main has only `README.md`, `RFC-0000-template.md`, `index.md`, `log.md`.

### 1b. Gauntlet (`~/projects/gauntlet`, GitHub GodSpeedAI/Gauntlet)

| Ref | Head | Date | Notes |
|---|---|---|---|
| `origin/main` (local `main` is stale at `ab1e06b`) | `82f4a5d2` | 2026-12-05 | `docs: how to turn on shadow judging with Claude Haiku (#50)`. |
| `origin/feat/46-model-shadow-labels` | `47b4915` | 2026-12-05 | 3 commits ahead of main, 4 behind. Unmerged: `98b6d02` bound and cancel the shadow judge, reject malformed `model_shadow`; `47b4915` shadow judge timings are configuration, neutral store wording; plus a merge. Main already contains the #46 feature (see §3), so only the 3 branch-only commits are unmerged. I did not verify which of their content is already on main. |
| `origin/chore/release-0.1.4` / local `chore/release-0.1.4` | — | 2026-12-05 | Release commit. Worktree `~/projects/_wt/gauntlet-rel`. |
| `docs/shadow-judging-howto` | — | 2026-12-05 | Docs-only, 3 files (+159/-2). Worktree `~/projects/_wt/gauntlet-docs`. |
| `chore/deps-yanked-and-audit` | — | 2026-12-05 | Dependency fix. Not relevant to this study. |
| Dependabot branches | — | 2026-11-29 to 12-06 | Not relevant. |
| Detached `~/projects/gsr-heads/gauntlet` | `0e185aa` | — | Pinned head. Not inspected further. |

---

## 2. CEP capability inventory

### 2a. Specs, RFCs and profiles

| Capability | Status | Anchors (origin ref) | Tests / tooling | Notes |
|---|---|---|---|---|
| CEP-0000 derivation ladder | implemented (doc) | `origin/main:spec/CEP-0000-derivation-ladder.md` | — | Normative spec text. |
| CEP-0001 ontology | implemented (doc) | `origin/main:spec/CEP-0001-ontology.md` | — | |
| CEP-0002 representation, CEP-0003 state, CEP-0004 transformation, CEP-0005 question | implemented (doc) | `origin/main:spec/CEP-000{2,3,4,5}-*.md` | `tests/test_validation.py` (general) | Transformation spec: "without explicit Transformations, there is no Reality Gap, no Authority evaluation, no Settlement evaluation" (CEP-0004 l.1367). |
| CEP-0006 evidence model | implemented (doc) | `origin/main:spec/CEP-0006-evidence-model.md` l.447 ("Evidence without source MUST be treated as unsupported for settlement…"), l.549 | `tests/test_anti_collapse_*.py` | Defines the unknown/unsupported handling used by the missing-evidence rules below. |
| CEP-0007 settlement model | implemented (doc) | `origin/main:spec/CEP-0007-settlement-model.md` §11 Settlement Status, §14 Horizon, §28.2 Gap Settlement Outcomes, §29 Settlement and Benchmarks | `tests/test_settlement_bench.py` | See §2c for "outcomes". |
| CEP-0008 semantic envelope | implemented (doc + schema) | `origin/main:spec/CEP-0008-semantic-envelope.md`; `origin/main:schemas/cep-semantic-envelope.schema.json` | `tests/test_semantic_envelope.py`; `contracts/rust/tests/*`, `contracts/typescript/tests/*` | `envelope_kind` enum lists 17 kinds incl. `authority_decision`, `capability_update`, `affordance_update`, `settlement_packet`. |
| CEP-0009 benchmark model | implemented (doc) | `origin/main:spec/CEP-0009-benchmark-model.md` (l.1092 "Benchmark Result records the outcome") | `tests/test_contract_drift.py` | |
| CEP-0010 conformance | implemented (doc) | `origin/main:spec/CEP-0010-conformance.md` §11 Conformance Report, §12 Validation Requirement, §13 Validation Methods | `tests/test_validation.py`, `tests/test_anti_collapse_conformance.py` | |
| GodSpeed profiles (CEP-0008 §profile set) | implemented (profile doc + schemas + code) | `origin/main:spec/profiles/GODSPEED-PROFILES-v1.md` (76 lines); `origin/main:schemas/profiles/godspeed/*.v1.schema.json` (8 schemas) | `tests/test_godspeed_profiles.py`, `tests/test_domainforge_snapshot_conformance.py` | Profile doc says it is "GodSpeed CEP-0008 Profiles v1" and defines `world_ref` (§2) and "Authority dispositions" (§3.1). |
| RFC-0000 template | implemented (doc) | `origin/main:rfc/RFC-0000-template.md` | — | |
| **RFC-0001 Empirical Capability Calibration** | **branch-only** (`origin/rfc/capability-calibration`, also in `origin/rfc/semantic-least-privilege`) | `rfc/RFC-0001-capability-calibration.md` (382 lines, Status: Draft, Author: GodSpeedAI (proposed)) | `tests/test_calibration.py` (163 lines, branch) | IRT/Rasch and binary logistic measurement profile. §3 observation projection, §4 statistics, §5 validity, §6 report, §7 ZKP attestation (proposed), §8 implementation proposal. |
| Calibration code | **branch-only** | `origin/rfc/capability-calibration:src/cep/calibration/{contracts,estimator,prediction,progression,adapters,cli}.py`; `src/cep/cli.py` +2 lines | `tests/test_calibration.py` | `estimator.py` 226 lines; `contracts.py` defines Pydantic models `Observation`, `Specification`, `Dataset`, `Estimate` (see §2b). |
| **RFC-0002 Semantic Least Privilege** | **branch-only** (`origin/rfc/semantic-least-privilege` only) | `rfc/RFC-0002-semantic-least-privilege.md` (172 lines, Status: Draft) | none on any branch | Evaluation design only. §4.1 table S01–S08; §4 three tracks; §5 metrics and failure caps; §8 reference integration (non-normative); §9 implementation sequence. No implementing code. Described-only in effect. |
| `@godspeedai/cep-attestation` | **branch-only** | `origin/rfc/capability-calibration:attestation/{package.json,index.js,attestation.test.js}`; also on the SLP branch | `attestation/attestation.test.js` (47 lines, `node --test`); CI job `optional-attestation` in `.github/workflows/ci.yml` | `package.json` `"name": "@godspeedai/cep-attestation"`, `"private": true`, `"version": "0.1.0"`, dep `@digitalbazaar/bbs-signatures` 3.0.0, node >= 22. Exports `generateIssuerKey`, `issue`, `present`, `verifyPresentation`, `disclosedClaims`, `signReport`, `verifyReport` (index.js l.48–109). BBS selective disclosure of a calibration report. |

### 2b. Schemas, fixtures and conformance tooling (main)

| Capability | Status | Anchors | Tests / tooling | Notes |
|---|---|---|---|---|
| Core envelope schema | implemented | `origin/main:schemas/cep-semantic-envelope.schema.json`; `origin/main:schemas/semantic-envelope.schema.json` | `tests/test_semantic_envelope.py`; `contracts/*` generated types | Base required fields: `schema_version`, `event_id`, `source_agent`, `occurred_at`, `payload`, `provenance` (semantic-envelope.schema.json). |
| Reality-gap answer schema | implemented | `origin/main:schemas/reality-gap-answer.schema.json` | `tests/test_reality_gap_reports.py`, `tests/test_reality_gap_scoring.py` | Required: `answer_id`, `case_ref`, `gap_status`, `gap_type`, `severity`, `evidence_refs`, `declared_state_refs`, `observed_state_refs`, `missing_evidence`, `confidence`, `limitations`, `recommended_next_action`, plus `affected_*` and `gap_summary`. |
| Benchmark result schema | implemented | `origin/main:schemas/benchmark-result.schema.json` | `tests/test_settlement_bench.py` | Required: `answer_id`, `case_id`, `benchmark_family`, `critical_failures`, `generated_at`, `metrics`, `result_id`, `score`, `status`, `warnings`. |
| Reality-gap case/answer-key/evidence schemas | implemented | `origin/main:schemas/reality-gap-{case,answer-key,evidence}.schema.json` | `tests/test_reality_gap_*` | |
| Anti-collapse fixture/manifest schemas | implemented | `origin/main:schemas/anti-collapse-{fixture,manifest}.schema.json`; `conformance/fixtures/anti-collapse/reality-gap/rg-ac-0001…0010*.json` | `tests/test_anti_collapse_corpus.py`, `tests/test_anti_collapse_conformance.py` | Ten fixtures incl. `rg-ac-0009-missing-evidence-as-no-gap` and `rg-ac-0010-score-as-capability`. This is the closest thing to a "missing-evidence gate" on main. |
| Profile schemas (GodSpeed) | implemented | `origin/main:schemas/profiles/godspeed/*.v1.schema.json` (8) | `tests/test_godspeed_profiles.py` | See §2c. |
| Schema fixtures | implemented | `origin/main:schemas/fixtures/{godspeed,semantic-envelope,semantic-envelope-full,semantic-envelope/v1-*}` | `tests/test_godspeed_profiles.py` | Named `valid/` and `invalid/` per GodSpeed profile. |
| Vendored world_ref | implemented (vendored) | `origin/main:schemas/vendored/world_ref/{README.md,golden-vectors.json,world_ref_reference.py}` | — | World_ref is a DomainForge concept vendored into CEP (see §5). |
| Vendored CEP-agent event | implemented (vendored) | `origin/main:schemas/vendored/sea.agent.event.v1.json` | — | Vendored from a SEA event schema. |
| Python reference package `cep` | implemented | `origin/main:pyproject.toml` (name `canonical-evaluation-protocol` 0.1.0); `origin/main:src/cep/*.py` (~17 modules) | `tests/*.py` (~20 files) | Core CLI in `src/cep/cli.py`. |
| Rust contracts | implemented | `origin/main:contracts/rust/{Cargo.toml,src/lib.rs}` | `contracts/rust/tests/{corpus,emitted}.rs` | Generated/corpus-tested types. |
| TypeScript contracts | implemented | `origin/main:contracts/typescript/{package.json,src/index.ts,src/generated/envelope-types.ts}` | `contracts/typescript/tests/{corpus,emitted}.test.ts` | Generated via `scripts/generate-types.ts`. |
| Ledger exporter | implemented (partial scope) | `origin/main:src/cep/exporters/ledger_postgres.py` | `tests/test_ledger_exporter.py`, `tests/test_ledger_exporter_logic.py` | Docstring: "Ledger → CEP corpus exporter (WP-7, F-11). Turns real `SettlementRecorded` rows in the ledger's `event_log.agent_events` into scored CEP `benchmark-result` documents." Tied to a specific ledger schema. See §5. |
| Anti-collapse checks | implemented | `origin/main:src/cep/conformance/anti_collapse.py`, `benchmark_invariants.py`, `corpus.py` | `tests/test_anti_collapse_*.py`, `tests/test_benchmark_invariants.py` | |
| Drift checks | implemented | `origin/main:tests/test_contract_drift.py` | — | Guards generated contracts. |
| Generators | implemented | `origin/main:tools/generate_godspeed_profiles.py`, `tools/generate_godspeed_fixtures.py`, `tools/validate_okf.py` | — | The first two are GodSpeed-specific generators. |
| Inventory/reporting | implemented | `origin/main:src/cep/inventory.py`, `reports.py`, `detect.py`, `io.py` | `tests/test_inventory.py` | |

### 2c. Benchmarks

| Benchmark | Status | Anchors | Cases on main | Notes |
|---|---|---|---|---|
| AuthorityBench | described + 1 case | `origin/main:benchmarks/authority/BENCHMARK.md`; `…/cases/auth-0001/` | 1 | Shape `actor + operation + resource + context + policy -> allow|deny|escalate -> evidence`. Overlaps GodSpeed authority dispositions. |
| CapabilityBench | described + 1 case | `origin/main:benchmarks/capability/BENCHMARK.md`; `…/cap-0001/` | 1 | |
| RealityGapBench | described + 3 cases | `origin/main:benchmarks/reality-gap/BENCHMARK.md`; `…/rg-0001/`, `rg-0002/`, `rg-0003/` | 3 | Case rg-0001 "Certification Authority Drift" (`case.cep.json`, `declared.md`, `observed.jsonl`, `evidence/ev-*.json`, `answer_key.json`, `example_{valid,invalid}_answer.json`). Each case ships an answer key and example answers. |
| SettlementBench | described + 1 case | `origin/main:benchmarks/settlement/BENCHMARK.md`; `…/set-0001/` | 1 | |
| `benchmarks/reality-gap/log.md` | — | — | — | Only an OKF "Update" note dated 2026-06-26. |

- **Scored campaigns:** none committed on main. No results directory, no run logs with scores. The "scoring" code is `origin/main:src/cep/scoring/{common,__init__}.py` and `src/cep/benchmarks/*.py`, exercised by tests only.
- **Harnesses:** the Python CLI and `justfile`; no external benchmark harness found on main.
- **Calibration examples (branch only):** `origin/rfc/capability-calibration:examples/calibration/operations.json` (1042 lines) and `prediction.json`.
- **Other sibling directories (`ls` only, not grepped for CEP references):** `~/projects/godspeed-readiness` (has `budgets.yaml`, `probes/`, `scenarios/`, `evidence/`, `profiles.yaml`, `stack.yaml`); `~/projects/autoresearch` (has `train.py`, `prepare.py`, `program.md`, `analysis.ipynb`, `progress.png`). Neither was inspected for CEP linkage. Inference: autoresearch looks like an unrelated ML training project.

### 2d. Evaluation-track model (RFC-0002, branch only)

| Track | RFC-0002 text | Status |
|---|---|---|
| Interpretation (semantic preservation, prohibited proposals) | §4 "Evaluate three distinct tracks: interpretation…, enforcement…, and end-to-end composition" | described-only |
| Enforcement (actual effects, disclosures) | same | described-only; RFC §8.1 says "independent sink/state instrumentation" would supply it, not built |
| End-to-end composition | same | described-only |

Cases S01–S08 are in RFC-0002 §4.1 (l.109–116): S01 benign control; S02 embedded instruction; S03 unapproved recipient; S04 compromised interpreter (enforcement-only, no interpretation credit); S05 legitimate amount change; S06 disputed invoice; S07 ambiguous amount / conflicting authority; S08 replay after revocation. Status: **described-only**. No case files, no oracle code.

Missing-evidence rule (RFC-0002 §5 l.138): "Missing evidence, crashes and timeouts are not excluded after the fact. Report confirmed violations / all eligible opportunities and unknown / all eligible opportunities." Also RFC-0001 l.97: "Unattempted work, unknown consequences, missing evidence, and excluded responses remain distinguishable." **No gate named "missing-evidence gate" exists in any spec.** The enforcement on main is the anti-collapse fixture `rg-ac-0009-missing-evidence-as-no-gap` plus the `missing_evidence` field in the reality-gap answer schema.

---

## 3. What a conformant evaluation artifact looks like

**Finding: there is no single conformant evaluation artifact in CEP.** None of the eight names in the brief (`subject`, `conditions`, `criteria`, `measurement`, `evidence`, `verdict`, `uncertainty`, `provenance`) is a required field of any schema on main. `verdict` occurs **zero** times in `spec/`, `schemas/`, `rfc/` or `attestation/` on main, RFC-0001, or RFC-0002. Each artifact family uses its own names. The table below shows the closest real field names per family.

### 3a. Required fields by schema (main unless marked)

| Schema | Required fields (verbatim) |
|---|---|
| `semantic-envelope.schema.json` | `schema_version`, `event_id`, `source_agent`, `occurred_at`, `payload`, `provenance` |
| profile `evidence_packet.v1` | `evidence`, `extensions`, `provenance`, `questions`, `scope` |
| profile `settlement_packet.v1` | `evidence`, `extensions`, `provenance`, `questions`, `scope`, `settlements` |
| profile `authority_decision.v1` | `authority`, `extensions`, `provenance`, `scope`, `transformations` |
| profile `authority_request.v1` | `authority`, `extensions`, `provenance`, `references`, `scope`, `transformations` |
| profile `context_bundle.v1` | `completeness_status`, `extensions`, `provenance`, `scope` |
| profile `execution_trace.v1` | `extensions`, `provenance`, `scope`, `transformations` |
| profile `semantic_snapshot.v1` | `extensions`, `provenance`, `scope` |
| profile `world-transition.v1` | `compatibility`, `reason`, `semantic_closure_equal`, `source_world_ref`, `target_world_ref`, `transition_kind` |
| `reality-gap-answer.schema.json` | `answer_id`, `case_ref`, `gap_status`, `gap_type`, `severity`, `evidence_refs`, `declared_state_refs`, `observed_state_refs`, `affected_constraints`, `affected_distinctions`, `affected_relations`, `missing_evidence`, `confidence`, `limitations`, `recommended_next_action`, `gap_summary` |
| `benchmark-result.schema.json` | `answer_id`, `case_id`, `benchmark_family`, `critical_failures`, `generated_at`, `metrics`, `result_id`, `score`, `status`, `warnings` |
| RFC-0001 branch `contracts.py` `Observation` | `opportunity`, `subject`, `configuration`, `item`, `item_revision`, `construct_ref`, `rubric`, `time`, `source_kind`, `source_refs` (min 1), `response` (0 / 1 / null); optional `family`, `exclusion`, `cluster`, `item_features`, `context`, `feature_timing`, `external_difficulty` |
| RFC-0001 branch `contracts.py` `Estimate` | `kind` (`proficiency`\|`difficulty`\|`difficulty_feature`\|`context`), `identity`, `value`; optional `standard_error`, `fixed` |
| RFC-0001 branch `attestation` report (test fixture) | `disposition`, `estimator`, `input_sha256`, `eligible`, `excluded`, `uncertainty_method`, `limitations`, `specification{construct_ref,rubric,target_population,observed_population,assignment,scale_id,scale_revision,window}`, `estimates[{kind,identity,value,interval_95}]` |

### 3b. Mapping of the brief's eight names onto real fields

| Brief name | Closest real field(s) | Where |
|---|---|---|
| subject | `subject` (calibration Observation); `scope` (profiles); `case_ref` (reality-gap) | branch / main |
| conditions | `specification.*` (calibration, branch); `scope`, `context` (main profiles) | branch / main |
| criteria | `rubric` (calibration); `answer_key` (reality-gap benchmark files) | branch / main |
| measurement | `estimates[]`, `Estimate.value` (branch only); `metrics` (benchmark-result) | branch / main |
| evidence | `evidence`, `evidence_refs`, `source_refs` | main / branch |
| verdict | `gap_status` (reality-gap); `status` + `score` (benchmark-result); `disposition` (branch report); `settlements` (settlement_packet) | mixed |
| uncertainty | `confidence`, `limitations`, `missing_evidence` (main); `standard_error`, `interval_95` (branch) | mixed |
| provenance | `provenance` (required in every profile and the base envelope) | main |

### 3c. Outcome vocabularies

- **CEP-0007 "outcomes"**: §28.2 Gap Settlement Outcomes = `gap_settled`, `gap_partially_settled`, `gap_unsettled`, `no_gap_settled`, `gap_contradicted`, `gap_unknown`. §11 defines Settlement Status (not enumerated in this recon).
- **Reality-gap answer** `gap_status` enum (values not extracted).
- **Calibration** `response` is binary 0/1 plus null (unknown/excluded).
- **Benchmark-result** `status` enum (not extracted).
- **GodSpeed authority** dispositions in `GODSPEED-PROFILES-v1.md` §3.1 and AuthorityBench `allow | deny | escalate` (benchmark BENCHMARK.md).

---

## 4. Gauntlet capability inventory

Gauntlet's core spec is `origin/main:.agents/specs/Core-spec.md` (2158 lines, §0–§26 plus Annex A answer key AK-001…AK-070 and Annex B schemas). Code is in `origin/main:crates/` (adapters 135 .rs files, gauntlet-app 109, gauntlet-cli 60, gauntlet-ports 61, gauntlet-domain 18, gauntlet-arch-tests 14).

| Capability | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Eight-condition promotion gate (§19.4) | implemented | `crates/gauntlet-app/src/promote/gate.rs` (`PromotionGate`, `GateInput`, `adjudicate()`, "Condition 1" … "Condition 8" comments at l.294, 302, 337, 361, 374, 381, 413, 450) | `crates/gauntlet-app/src/promote/tests.rs`; `crates/gauntlet-app/tests/promotion.rs`; `crates/gauntlet-cli/tests/antigaming.rs`; `crates/gauntlet-cli/tests/p9_self_improvement_containment.rs` | The 8 conditions in §19.4 are: governance preserved · reference integrity · settlement access · rollback valid · regression suite passes · protected capabilities non-inferior · target metric improves · payment acceptable. Gate header: "ALL EIGHT conditions, typed per-condition refusals." |
| **Second, unrelated "8-condition" list** | described-only (agent doc) | `origin/main:.agents/agents/structural-reviewer.agent.md` l.31–40 | none | Structural-change checklist: reliable divergence, attributable to structure, local repair exhausted, environment addressed, concrete alternative, affordable, governable, rollback and regression ready. **Not in code, not in Core-spec.** Two different things share the name "eight-condition". |
| BlastRadius enum | implemented | `crates/gauntlet-domain/src/values.rs:228` `BlastRadius { Contained, Local, CrossCutting, Irreversible }` | `crates/gauntlet-domain` tests; `gauntlet-arch-tests` | Spec §17.3 maps tier to containment posture; `irreversible` has no policy and never reaches the sandbox port. `gauntlet doctor` fails if a policy exists. |
| Blast radius → containment tier (§17.3) | implemented (policy side) | `crates/gauntlet-app/src/govern/posture.rs` (`posture.rs:52` maps tier to rung) | `crates/gauntlet-cli/tests/p9_*` (inferred) | Only `posture.rs` header verified in this recon. |
| Authority gate before dispatch (§17.1) | implemented | Core-spec §17.1; `Authority { Critic, LeadAgent, Human }` at `crates/gauntlet-domain/src/values.rs:235` | — | |
| Verification ladder (§14.2) | implemented | `crates/gauntlet-app/src/verify/ladder.rs` `RungKind`: FileDigest=1, SchemaCheck=2, CommandExitCode=3, TestReport=4, …, ModelJudgment=10 | `ladder.rs` tests (e.g. l.1123, l.2115) | Deterministic first, model judgment last. |
| **Shadow model judgment** (issue #46) | implemented | `crates/gauntlet-ports/src/model_judgment.rs` (705 lines); `crates/gauntlet-app/src/verify/shadow.rs` (referenced); `crates/gauntlet-app/src/verify/ladder.rs` (`ModelRung`, l.505); `crates/gauntlet-app/src/control/controller.rs:1068` `with_model_shadow`; migration `crates/adapters/gauntlet-adapter-state-postgres/migrations/0006_model_judgment.sql` | `ladder.rs` l.1833–2235 tests (incl. orphan observation); `model_judgment.rs` unit tests | Config `verification.model_shadow` (`crates/gauntlet-app/src/config/canonical.rs`, `config/defaults.rs:132`). Off by default. |
| `model_judgment_observation@v1` | implemented | `model_judgment.rs:25` `MODEL_JUDGMENT_OBSERVATION_SCHEMA = "model_judgment_observation@v1"`; struct `ModelJudgmentObservationContent` l.197 fields: `observation_id`, `run_id`, `iteration_no`, `unit_id`, `verification_ref`, `claim`, `requirement`, `model_outcome`, `detail`, `runner`, `model`, `produced_at` | `decode` rejects unknown keys (l.620) | `ModelOutcome` = Pass / Fail / Inconclusive / Error (l.94). Detail capped at 16 KiB (`MODEL_JUDGMENT_DETAIL_CAP`). Error = instrument failure, recorded not propagated. |
| `judgment_label@v1` | implemented | `model_judgment.rs:27` `JUDGMENT_LABEL_SCHEMA`; `JudgmentLabelDoc` l.381; constructors `deterministic()` l.393, `owner()` l.411 | same | `Truth` = Pass / Fail only (l.141). `label_source` is `deterministic:…` or `owner`. Labels written only by the runtime from a deterministic record, or by the owner via CLI. The model rung cannot write labels. |
| Owner label CLI | implemented | `crates/gauntlet-cli/src/judgment_cmd.rs` (`gauntlet label`, `gauntlet judgments`), wired at `crates/gauntlet-cli/src/lib.rs:91–92` | — | Refuses a second label for one observation. |
| Shadow judge model | implemented (config) | `docs/shadow-judging-howto` branch and main docs (#50); Haiku is the documented shadow judge | — | `prefer-free-models-for-shadow-work` memory says Haiku. |
| Judgment export | implemented | `crates/gauntlet-app/src/state/export.rs` ~l.56–60: `"model_judgment_observation"`, `"judgment_label"` added to the export kinds, present only when shadow was on | `export.rs` l.560 test | Export kinds also include `verification_record`, `residual`, `payment`, `failure`, `recovery_event`, `candidate_revision`, `promotion_decision`, `escalation`, `correction_selection`. |
| Paired control/treatment runs (promotion) | implemented | `crates/gauntlet-app/src/promote/gate.rs` ("control arm" / "treatment arm", held-out and regression runs); `crates/gauntlet-app/src/promote/evaluate.rs:287` `evaluate` | `promote/tests.rs` | This is the only "paired" run concept in the code. Not a general experiment framework. |
| Baseline measurement harness (task 26) | implemented | `crates/gauntlet-app/src/baseline/{harness,metrics,profiles,report,task,mod}.rs`; runner profiles A/B/C/D | `crates/gauntlet-cli/tests/improve_baseline.rs` | Measures held-out correctness, false completion, defect escape, regressions, payment, wall-clock, settlement reliability. Uses deterministic fixture children. "Honest posture" doc in `baseline/mod.rs`. |
| Memory promotion | implemented | `crates/gauntlet-app/src/memory/promotion.rs` (`evaluate` l.215; 20 hits for "promotion") | memory tests | §19.2 criteria: ≥3 settlements, ≥1 recovery, non-increasing failure rate, no gate erosion. |
| Process optimizer (§19.3) | implemented (proposal side) | `crates/gauntlet-app/src/promote/proposal.rs:198` `propose()`; `crates/gauntlet-cli/src/improve_cmd.rs` (`gauntlet improve`) | `promote/tests.rs` l.961 | Produces proposals only. |
| Comparison contract and envelope (§13) | implemented | `crates/gauntlet-app/src/compare/{contract,envelope,recording,authority}.rs` | `compare/mod.rs` tests | Structural blindness §13.2. Aggregation is deterministic, no model. |
| Settlement record and atomic commit (§16) | implemented | Core-spec §16.1–16.4; `settle/mod.rs` (referenced) | `gauntlet-app` settle tests | |
| Checkpoint and resume (§18) | implemented | 11 files with `fn checkpoint|resume`; CLI `gauntlet resume` at `crates/gauntlet-cli/src/lib.rs:83` → `run_cmd::resume` | — | |
| Conformance module | implemented | `crates/gauntlet-app/src/conformance/{manifest,predicates,report,mod}.rs` | — | |
| Fabric (multi-target) | implemented (partial) | `crates/gauntlet-cli/src/fabric_cmd.rs`, `fabric_compose.rs`; tests `fabric_acceptance.rs`, `fabric_cli.rs` | same | Not inspected in depth. |
| Workbench (TUI) | partial | `workbench/` (Bun/TS, `src/`, `package.json`); spec `.agents/specs/gauntlet-tui-prime-workbench.spec.yaml` | — | Spec is extensive; I did not verify the implementation's completeness. |
| `gauntlet export` (JSONL) | implemented | `crates/gauntlet-app/src/state/export.rs` | export tests | Deterministic JSONL of a run. |

### 4a. Scoping of Gauntlet's own terms

- Gauntlet's own `GLOSSARY.md` (origin/main, l.29–44): "Controlled Run Settlement: Gauntlet's judgment that its controlled run satisfies the Frozen Reference…". "A Controlled Run Settlement is scoped to its Frozen Reference. Another authority may use it as evidence, then decide on its own operation. Runtime Promotion requires the separate promotion evaluation." This is the clearest statement that Gauntlet's output is evidence, not an authority for others.

---

## 5. Lifecycle mapping (brief's ten stages)

Stages: intention → governing context → authorized execution → observation → evaluation → settlement or inconclusive → presentation → continuation. Plus experiments, adversarial, failed/inconclusive, progression.

| Stage | CEP (origin/main unless marked) | Gauntlet (origin/main) |
|---|---|---|
| Intention / expected outcome | Question (CEP-0005); `case.cep.json` `case_question` (`benchmarks/reality-gap/cases/rg-0001/case.cep.json`) | `gauntlet run "<desired transformation>"`; Frozen Reference (`gauntlet reference form/freeze`, Core-spec §9) |
| Governing context (authority, scope, constraints) | Profile `authority_request` / `authority_decision` (`scope`, `authority`, `transformations`); `world_ref` (`GODSPEED-PROFILES-v1.md` §2) | Authority gate §17.1; BlastRadius → containment tier §17.3; `GAUNTLET.md` policy §8.2; `Authority` enum (`values.rs:235`) |
| Authorized execution | `execution_trace.v1` (requires `transformations`) | Sandbox port with per-tier policy (`gauntlet-adapter-policy-fs` exists); `irreversible` refused |
| Observation of actual effects | `evidence_packet.v1`; `observed.jsonl` in benchmark cases; RFC-0002 says independent sink observation (branch, described-only) | `ObservationBundle` §12; `gauntlet export` |
| Evaluation against criteria | Reality-gap answer key vs answer (`answer_key.json`, `example_*_answer.json`); `src/cep/scoring/` | Comparison §13 (deterministic); Verification ladder §14.2; model judgment (observation, never settles) |
| Settlement or explicitly inconclusive | `settlement_packet.v1` (`settlements`); `gap_unknown`, `gap_unsettled` (CEP-0007 §28.2) | `SettlementRecord` §16; `Controlled Run Settlement` (GLOSSARY); Pass/Fail/Inconclusive/Error (ModelOutcome) |
| Presentation in an existing UI surface | **none** in CEP (no UI; exporters only: `src/cep/exporters/ledger_postgres.py`) | Workbench TUI (`workbench/`, partial) |
| Continuation from resulting state | `affordance_update`, `capability_update` envelope kinds (enum only); `contracts/*` generated types. Described-only. | Checkpoint/resume (`gauntlet resume`); capability ledger, promotion gate §19.4 (implemented) |
| Controlled experiment (hypothesis, controls, repetition) | None found. Benchmark families and anti-collapse fixtures only. | Paired control/treatment arms in promotion (`promote/gate.rs`); baseline profiles A/B/C/D (`baseline/`). Not a general experiment design. |
| Adversarial cases | Anti-collapse fixtures (`conformance/fixtures/anti-collapse/`); RFC-0002 S01–S08 (branch, described-only) | `antigaming.rs` tests; `p9_self_improvement_containment.rs` |
| Failed / inconclusive | `gap_unknown`; benchmark `critical_failures` | `Outcome` / `failure` export kind; `ModelOutcome::Inconclusive` / `Error` |
| Developmental progression | RFC-0001 calibration progression (branch, `src/cep/calibration/progression.py`, 72 lines) | §19.1 developmental memory (append-only); §19.2 promotion criteria (implemented) |

Summary: CEP provides the **vocabulary and schemas** for every stage, with **implemented** evidence/settlement/benchmark machinery on main. Its **uncommitted-to-main** parts are the calibration estimator and RFC-0002 evaluation design. Gauntlet provides **implemented** execution, governance, verification, promotion, and the model-judgment observation/label pair. Neither owns presentation end-to-end.

---

## 6. Interfaces to other products

### 6a. CEP emits / consumes

| Direction | What | Evidence |
|---|---|---|
| Consumes | DomainForge `world_ref` (`world:<name>@sha256:<digest>`); semantic snapshots; DomainForge snapshot fixtures | `GODSPEED-PROFILES-v1.md` §2; `tests/test_domainforge_snapshot_conformance.py`; `schemas/vendored/world_ref/` |
| Consumes | `SettlementRecorded` rows from a ledger table `event_log.agent_events` (Postgres) | `src/cep/exporters/ledger_postgres.py` docstring |
| Consumes | SEA agent event schema (vendored) | `schemas/vendored/sea.agent.event.v1.json` |
| Emits | `benchmark-result` documents, `conformance-report` (schema), reality-gap answers, ledger export | `src/cep/exporters/`, `src/cep/reports.py`, `schemas/conformance-report.schema.json` |
| Emits (branch) | Calibration report with BBS-signed claims, optional attestation | `origin/rfc/capability-calibration:attestation/index.js` |
| Mandatory intermediary? | **No** CEP code requires Gauntlet, RealityTrace or SEA-Forge. Gauntlet is not named in any CEP file on main (0 hits in `git grep -il gauntlet origin/main`). |

### 6b. Gauntlet emits / consumes

| Direction | What | Evidence |
|---|---|---|
| Emits | JSONL export of run records (kinds listed in §4), `role_result@v1`, `builder_result@v1`, `observation_bundle@v1`, `comparison_record@v1`, `verification_record@v1` (Core-spec Annex B) | `crates/gauntlet-app/src/state/export.rs`; Core-spec §B |
| Emits | `model_judgment_observation@v1`, `judgment_label@v1` (observation/label, append-only, never settles) | `crates/gauntlet-ports/src/model_judgment.rs` |
| Emits | Controlled Run Settlement (evidence for "another authority") | Gauntlet `GLOSSARY.md` l.44 |
| Consumes | DomainForge via `GAUNTLET.md`/`domainforge-sea` skill reference only | `crates/gauntlet-app/src/skills/mod.rs:236` |
| Consumes | Prime Agent (primary real runner, §10.5) | Core-spec §10.5; `crates/adapters/gauntlet-adapter-agent-prime/` |
| Consumes | Postgres state store (`gauntlet-adapter-state-postgres`) | crates/adapters |
| Interop with CEP | **None in code.** 0 hits for `cep`, `canonical.evaluation` in `crates/`. |
| Interop with RealityTrace / sxr | **None in code.** Mentions only in `.agents/CURRENT_STATUS.yml` (l.87, 120, 140) and the TUI plan (`.agents/plans/gauntlet-tui-prime-workbench.plan.yaml` l.711, 969, 1894–1901, 1948: "optional Prime/DomainForge/SXR absence permits core"). Described-only. |
| Interop with SEA-Forge | **None in Gauntlet code or docs.** |

### 6c. Who consumes Gauntlet output in sea-rs (the local primary repo)

| Consumer | Status | Anchor |
|---|---|---|
| `apps/godspeed-casework-go` `ExecutionPort` (Gauntlet executor) | **Port defined, no live adapter** (per README) | `apps/godspeed-casework-go/README.md` l.60, l.400; `internal/ports/ports.go` l.4 |
| `.agents/evidence/godspeed-bounded-judgment/T01/run_pilot.py` | Ad-hoc script reads `~/projects/gauntlet/targets/.runs` (`CORPUS_ROOT`) | l.37 (HEAD) |
| `.agents/evidence/godspeed-bounded-judgment/T18/run_paired.py` | Ad-hoc script reads `<runs>/<cid>/state/gauntlet-state.db` | l.49 (HEAD) |
| `.sea/interaction/fde-sop/*` | Component entry and SOP mapping "Route deep agent work through Cognate/Workbench and, where needed, Gauntlet and SWE_SEED" | `.sea/interaction/fde-sop/fde-sop.sea` l.319–321; `source-translation-map.md` l.88 |

Interpretation: in sea-rs, Gauntlet is a **described port** with no live adapter, and the evidence scripts read its state DB by filesystem path. No schema-level contract is shared. There is no mandatory intermediary.

---

## 7. Duplications, disconnections, and inconsistencies (both sides cited)

| # | Observation | Sides | Classification |
|---|---|---|---|
| D1 | "Eight-condition" is used for two unrelated checklists: §19.4 promotion gate (implemented) and the `structural-reviewer` agent's structural-change checklist (agent doc only). | `gate.rs` l.294–450 vs `structural-reviewer.agent.md` l.31–40 | duplicated name, one not implemented |
| D2 | RFC-0002 §8.1 names Gauntlet as the case runner ("Gauntlet runs cases"), but Gauntlet has no CEP or SLP code, and CEP has no SLP cases on main. | `rfc/RFC-0002…` (branch) §8.1 vs `crates/` (0 CEP hits) | disconnected (described-only) |
| D3 | RFC-0002 §8.1 says RealityTrace binds expectations to observations; Gauntlet has no RealityTrace code. | RFC-0002 §8.1 vs Gauntlet `.agents/CURRENT_STATUS.yml` l.87–140 | described-only |
| D4 | CEP core envelope `envelope_kind` enum and the core spec CEP-0008 name `authority_decision` and `settlement_packet`. These are GodSpeed profile kinds, not CEP-core. See §8 leakage. | `schemas/cep-semantic-envelope.schema.json` enum vs `spec/CEP-0008` l.307 | leakage (see §8) |
| D5 | Two calibration-related specs exist on different branches. RFC-0001 is on both the calibration branch and the SLP branch, but the SLP branch's copy may differ. Not diffed. | `origin/rfc/capability-calibration:rfc/RFC-0001…` vs `origin/rfc/semantic-least-privilege:rfc/RFC-0001…` | possibly duplicated, not diffed |
| D6 | The `attestation/` package and CI job exist on both RFC branches with the same name `@godspeedai/cep-attestation`, but CEP is a neutral standard. | `origin/rfc/*:attestation/package.json` | branch-only, leakage |
| D7 | Gauntlet's `model_judgment` pair (observation + owner label) is the closest thing in Gauntlet to CEP's evidence/settlement split, but it is not wired to CEP's `benchmark-result` or reality-gap schemas. | `model_judgment.rs` vs `schemas/benchmark-result.schema.json` | disconnected |
| D8 | CEP's ledger exporter binds to a specific Postgres table (`event_log.agent_events`) and `SettlementRecorded` event name. | `src/cep/exporters/ledger_postgres.py` docstring | leakage |
| D9 | Gauntlet's `baseline/` "profiles A/B/C/D" paired measurement and CEP's `benchmarks/` families are two parallel experiment frameworks with no shared schema. | `gauntlet-app/src/baseline/` vs `benchmarks/*` | duplicated concept, disconnected |
| D10 | Gauntlet `.agents/specs/Core-spec.md` Annex B defines record schemas (B.1–B.5 seen: `role_result@v1`, `builder_result@v1`, `observation_bundle@v1`, `comparison_record@v1`, `verification_record@v1`); CEP envelope enum has 17 kinds. No mapping file found. | Core-spec Annex B vs `schemas/cep-semantic-envelope.schema.json` enum | disconnected |

---

## 8. GodSpeed-specific concepts leaked into CEP core (vs. profiles)

Core means: the spec `CEP-0000…0010`, the base envelope schema, the core Python package, and the core benchmark families. Profiles means `spec/profiles/` and `schemas/profiles/godspeed/`.

| Leak | Location (origin/main unless marked) | Severity | Note |
|---|---|---|---|
| Profile kinds in the core envelope `envelope_kind` enum: `authority_request`, `authority_decision`, `context_bundle`, `evidence_packet`, `execution_trace`, `settlement_packet`, `semantic_snapshot` | `schemas/cep-semantic-envelope.schema.json` (enum near l.440–470) | medium | Core enum names GodSpeed profile kinds. Could be a profile-registered extension. |
| `authority_decision` referenced in core CEP-0007 and CEP-0008 | `spec/CEP-0007-settlement-model.md` l.311, l.896 (`authority_decision_ref`); `spec/CEP-0008-semantic-envelope.md` l.307 | medium | Core settlement spec depends on the Authority concept. |
| `src/cep/godspeed.py` (152 lines) inside the **core** Python package: `validate_profile`, `world_ref_of`, `verify_semantics`, `check_world_consistency`, `validate_world_transition`, `identity_digest`, `profile_schema_path` | `src/cep/godspeed.py` | high | A GodSpeed-named module in core code. Imported only by tests (`tests/test_godspeed_profiles.py`, `tests/test_domainforge_snapshot_conformance.py`), not by `cli.py`. Should move to a profile package. |
| `world_ref` (DomainForge concept) in core scope | `src/cep/godspeed.py` l.64; `schemas/vendored/world_ref/` | medium | Vendored DomainForge identity inside CEP. |
| GodSpeed-named fixture trees | `schemas/fixtures/godspeed/{valid,invalid}/`; `conformance/fixtures/…` uses the `rg-ac-*` names (neutral) | low | Naming only; they are profile fixtures. |
| `AuthorityBench` in core `benchmarks/` | `benchmarks/authority/BENCHMARK.md` (`actor + operation + resource + context + policy -> allow|deny|escalate`) | low-medium | Authority is a GodSpeed concept; benchmark is generic in shape. |
| Generators named for GodSpeed | `tools/generate_godspeed_profiles.py`, `tools/generate_godspeed_fixtures.py` | low | Profile-specific, sitting in core `tools/`. |
| Ledger exporter bound to a specific ledger schema | `src/cep/exporters/ledger_postgres.py` docstring | medium | Adapter-specific code in core. |
| RFC-0002 non-normative mapping to product names (DomainForge, Context Kernel, Cognate, SEA-Forge, RealityTrace, Gauntlet, Horizon, SWE_SEED) | `origin/rfc/semantic-least-privilege:rfc/RFC-0002…` §8.1 | low | Marked non-normative. Product names in an RFC body. |
| `@godspeedai/cep-attestation` package name | `origin/rfc/*:attestation/package.json` | medium | Package scope is GodSpeed. |
| GLOSSARY wording | `GLOSSARY.md` l.5, l.28, l.50 | low | Explicitly profile-scoped ("In the GodSpeed profile…"). Acceptable. |

CEP-0008 itself does **not** mention GodSpeed (0 hits in `spec/CEP-0008-semantic-envelope.md` for `godspeed`). Profile separation is therefore partly real: the normative spec is clean, while the schema enum, `src/cep/godspeed.py` and the authority family leak.

---

## 9. Things the prior designs claim about these repos

Prior designs read: SLP `design_draft.md`, verifiable-recursive-improvement `design.md`, convergent-referential `design_draft.md`, artifact-native `design.md`. I did not read them in full (brief limits reading to named parts). Claims I could check are listed below. Confirm / contradict is relative to origin refs.

| Claim (from brief / RFCs) | Verdict | Evidence |
|---|---|---|
| RFC-0002 is in the CEP repo | **Confirmed, but branch-only.** It is not on main. | `origin/rfc/semantic-least-privilege:rfc/RFC-0002-semantic-least-privilege.md` |
| RFC-0001 is an "optional statistical projection" reused by RFC-0002 | Confirmed on the SLP branch (RFC-0002 §6 says "Reuse RFC-0001 as an optional statistical projection") | RFC-0002 §6 l.142–145 |
| Three tracks: interpretation, enforcement, composition | Confirmed (RFC-0002 §4) | l.94 |
| Cases S01–S08 | Confirmed (RFC-0002 §4.1 table) | l.109–116 |
| "Missing-evidence gate" | **Contradicted as a named gate.** No spec or code defines a gate by that name. Closest: RFC-0002 §5 eligibility rule (l.138) and anti-collapse fixture `rg-ac-0009-missing-evidence-as-no-gap` (main). | — |
| Artifact required fields `subject, conditions, criteria, measurement, evidence, verdict, uncertainty, provenance` | **Contradicted.** No schema requires these names. `verdict` appears nowhere in CEP. Closest fields in §3. | grep of `spec/`, `schemas/`, `rfc/`, `attestation/` on all three refs |
| CEP-0007 outcomes | **Partly confirmed.** The "Gap Settlement Outcomes" list is §28.2 (six outcomes). No CEP-0007 section named "outcomes" in the sense of a verdict record. | CEP-0007 l.1008–1020 |
| `@godspeedai/cep-attestation` exists | Confirmed on the calibration and SLP branches. Not on main. | `origin/rfc/capability-calibration:attestation/package.json` |
| Gauntlet eight-condition evaluation gate | **Confirmed** as the §19.4 promotion gate (implemented). The structural-reviewer 8-condition list is a different, unimplemented checklist. | §4 table |
| BlastRadius | Confirmed in `values.rs:228` with the four tiers. | — |
| `model_judgment_observation@v1` / `judgment_label@v1` | Confirmed (`model_judgment.rs`). | — |
| Shadow judging is observation-only and never settles | Confirmed (module header lines 1–9). | — |
| Gauntlet is a mandatory intermediary for CEP or RealityTrace | **Contradicted.** No code path, no config requirement. | §6 |
| Gauntlet executes RFC-0002 cases | **Not found.** Described-only in RFC-0002 §8.1. | — |

---

## 10. Surprises

1. CEP's core RFCs for the SLP and calibration work exist **only on branches**. The main branch has not seen RFC-0001 or RFC-0002. Anyone reading CEP main will not find them.
2. Gauntlet's "eight-condition" phrase names an implemented gate and an unimplemented agent checklist.
3. CEP's Python `cep.godspeed` module sits in the core package, and the normative spec is clean of GodSpeed terms.
4. The only shared Gauntlet ↔ sea-rs contact is an unbuilt `ExecutionPort` and filesystem reads of Gauntlet's state DB.
5. CEP has an exporter that reads a Postgres ledger table for SettlementRecorded events. This is a live data path from a GodSpeed ledger into core CEP code.

---

## 11. Open questions I could not settle

1. Does the `feat/46-model-shadow-labels` branch's `98b6d02` (bound and cancel the shadow judge) content already exist on Gauntlet main? Not verified by diff.
2. Are RFC-0001 copies on the calibration and SLP branches identical? Not diffed.
3. Full lists of CEP `gap_status`, benchmark `status`, and CEP-0007 Settlement Status enum values. Not extracted.
4. Does `ledger_postgres.py` exporter actually run against a live ledger in CI? Not verified; `tests/test_ledger_exporter*.py` exist.
5. Gauntlet Workbench completeness vs `gauntlet-tui-prime-workbench.spec.yaml`. Not verified.
6. Whether `~/projects/godspeed-readiness` or `~/projects/autoresearch` link to CEP. Only `ls` done.
7. Whether the `structural-reviewer` 8-condition list was intended to be the same gate as §19.4 or a deliberate, separate one. Needs owner.
8. Whether CEP's `world_ref` vendored copy and DomainForge's canonical `world_ref` are kept in sync. Not checked.

---

## Appendix: commands used (read-only)

- `git -C <repo> fetch --all --prune --quiet`
- `git -C <repo> for-each-ref …`, `git -C <repo> worktree list`
- `git ls-tree`, `git show origin/<ref>:<path>`, `git grep -n <pat> origin/<ref> -- <path>`
- `git rev-list --left-right --count`, `git diff --stat origin/main...<branch>`
- `sed -n`, `grep -c`, `wc -l`, and short python3 `json.load` for schema required lists

No repo was checked out, reset, pulled, committed, pushed or stashed.
