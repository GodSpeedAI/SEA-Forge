# R7 recon: DomainForge and CognitiveOS canon

Date: 2026-12-07 (UTC). Read-only. Repos were fetched (`git fetch --all --prune`), nothing checked out, reset, committed or pushed.
Conventions: `repo:path:line` from `origin/main` unless a branch is named. "described-only" = claimed in docs with no implementing code found. "not found" = a grep at origin/main returned nothing.

## 1. Repo state

### DomainForge (`~/projects/domainforge`)

| Ref | Head | Date | Note |
|---|---|---|---|
| origin/main | `5e77c68` | 2026-12-01 | `chore: release 0.23.0 (#185)` |
| local main | `c79de94` | 2026-11-27 | 5 commits behind origin/main, 0 ahead. Stale. |

Unmerged remote branches (checked with `git diff --stat origin/main...<branch>`):

| Branch | Adds |
|---|---|
| `origin/fix/chrono-to-time` (local `fix/chrono-to-time`) | 80 files, +22487/-299. Chrono to time migration with golden timestamp tests. Large, not semantic. |
| `origin/fix/leap-second-order` | 3 files, `timefmt.rs` leap-second ordering. |
| `origin/fix/curve25519-advisory` | 5 files, ed25519 signing deps, `Cargo.lock`. |
| `origin/ci/release-please-minor-pre-major` | 1 line in `release-please-config.json`. |
| `origin/dependabot/cargo/domainforge-core/jsonschema-0.64` | 1-line bump. |
| `origin/docs/godspeed-vocabulary` | GLOSSARY.md +48 lines. Looks superseded by merged #187 (`docs(domain): consolidate approved GodSpeed vocabulary`). Not verified line by line. |

Worktrees under `~/projects/_wt/`: `df-chrono`, `df-leap`, `df-rp-minor`, `domainforge-chrono`. None adds evaluation or settlement semantics.

### Other repos (heads from origin/main, for interface context)

| Repo | origin/main | Relevant state |
|---|---|---|
| godspeed-growth | `266c542` (2026-12-04) | Canon. Local checkout has an untracked/local-only `GLOSSARY-MAP.md`, absent from origin/main tree. |
| Horizon | `3394453` (2026-12-05) | `.sea/interaction/*.sea`, 5 files. CI pins DomainForge 0.22.0. |
| cognate-workbench | `6a0eab1` (2026-12-05) | `.sea/interaction/interaction-model.sea` (896 lines). Plans gate on `domainforge validate` and `fmt --check`. |
| sea-rs | `77fdd9ce` (2026-12-07) | `crates/sea-forge-domainforge` pins `domainforge-core = "=0.23.0"`. 17 `.sea` files. |
| cognate | `8b00d6d3` (2026-12-06) | `packages/domainforge` TS binding. CI pins 0.22.2. 14 `.sea` files. |

Version drift: DomainForge origin/main is 0.23.0. sea-rs pins =0.23.0. cognate CI pins 0.22.2. Horizon CI pins 0.22.0 (`Horizon:.github/workflows/ci.yml:27`). Horizon desktop loads `@godspeedai/domainforge` 0.22.2 (`Horizon:.github/workflows/desktop.yml:12`).

## 2. Capability inventory: DomainForge

| Capability | Status | Anchors | Tests | Notes |
|---|---|---|---|---|
| `.sea` grammar: entity, flow, resource, instance, role, relation, dimension, unit, record, enum | implemented | `domainforge-core/grammar/sea.pest:34` (`declaration_inner`), `:9` (`program`) | `domainforge-core/tests/parser_*`, `parser_integration_tests.rs` | Core parse path. |
| Operation with `intent`, `direction`, `actor`, `access policy_governed by ... at <precondition|invariant|postcondition> fails with`, `state`, `effect` | implemented (parse) | `sea.pest:292-310` (`operation_decl`, `intent_clause` :300, `policy_binding` :306, `enforcement_point` :307, `state_clause` :310) | `application_parser_tests.rs` | Application contract subset. |
| Policy: `policy <id> per Constraint|Derivation|Obligation <Obligation|Prohibition|Permission> priority N as: <expr>` | implemented | `sea.pest:337-343` (`policy_decl`), `domainforge-core/src/policy/core.rs:260` (`Policy::evaluate`), `:264` (`evaluate_with_mode`), `:487` (`evaluate_expression_three_valued`) | `domainforge-core/tests/` policy tests | Three-valued logic: true/false/unknown. |
| `evaluate` CLI: policies vs. a facts JSON, per-binding tri-state | implemented | `domainforge-core/src/evaluate.rs:153` (`evaluate_model`), header `:1-6` ("No evaluation semantics live here"), `cli/mod.rs:65` (`Evaluate`), `docs/reference/evaluate.md`, schemas `evaluate-facts.v1.json` / `evaluate-output.v1.json` | `domainforge-core/tests/evaluate_tests.rs`; fixtures `tests/fixtures/evaluate/facts_{a..d}*.json`, `golden_*.json` | Only runtime evaluator of declared rules against observed-like data in DomainForge. Details in section 3. |
| Authority decision engine: `AuthorityResolver`, `FinalDecision` Allow/Deny/Escalate/NotApplicable/Reject, specificity ordering, fail-closed unknown handling | implemented | `domainforge-core/src/authority/` (`resolver.rs`, `policy.rs:92` `ConditionPredicates::evaluate`, `environment.rs:141` `AuthorityEnvironment::evaluate`, `authority/EGM.md` Overview) | `domainforge-core/tests/authority_conformance_tests.rs` | Evaluates requests against fact envelopes. Separate from `policy/`. Consumed by `cli/authority.rs`. |
| Fact envelope with provenance: `FactEnvelope{path,value,source_class,source_id,observed_at,expires_at,evidence_ref,signature,confidence,lineage}` | implemented | `authority/types.rs:163`, `is_fresh` `:187` | authority conformance tests | The closest thing in DomainForge to an observation record with freshness and provenance. Not linked to the `evaluate` facts file. |
| Authority trace and evidence sink | implemented | `authority/trace.rs:11` (`AuthorityTrace`), `:79` (`AuthorityTraceEmitter`), `:87` (`EvidenceSink`) | authority tests | Records each resolution step. Not a settlement record. |
| Metric declaration `metric "name" as: expr @threshold N @target N @window N @refresh_interval N "unit" @severity "..."` | **partial, parse and export only** | grammar `sea.pest:518-542` (`metric_decl`, `metric_annotation`); exported at `domainforge-core/src/calm/export.rs:122-157`, `:290`; packed at `cli/pack.rs:289` | `metric_tests.rs` (referenced by `fix/chrono-to-time` diff) | **No evaluator.** Grep for `Metric`/`all_metrics` in `policy/`, `evaluate.rs`, `authority/` returned nothing. Threshold and target are stored as data only. |
| Expected state transitions | **not found** as a declaration | grammar: `operation` has `state_clause` and `effect_clause` (`sea.pest:296`, `:310`), `precondition`/`postcondition` enforcement points (`:307`) | `evaluate_tests.rs` | `evaluate` doc: postconditions and invariants are rejected (`docs/reference/evaluate.md`, "Operation-bound policies are precondition-only (0.21.2 rejects `at postcondition` and `at invariant`)"). `pre_state` is never supplied (`evaluate.rs:249` sets `pre_state: None`). `state.*` policies are not verified (same doc). |
| Standalone `invariant` declaration | **not found** | `invariant` only as `enforcement_point` (`sea.pest:307`) and in `parser/ast.rs:301` | n/a | Invariants exist as structural validation checks (`application/validate.rs:1`, "Structural invariant checks ... (reference §5)"), not as runtime-checked declared invariants. |
| Projections (targets) | implemented | `cli/project.rs:104-190` (`ProjectFormat`: Calm, Kg, Protobuf, Proto, AiLlm, AiGraphMl, CepEval, AiLearning, Lean, Rdf, Bpmn, Cmmn, Archimate, OtelSemconv, Baml, Dspy, Zenml, CloudEvents, AsyncApi, Devbox, Cell, Dagger, Cedar, Rego, OpenShell, Gauge, Alloy, Tla, DomainPython, DomainTypescript, DomainRust). Directory list: `domainforge-core/src/projection/` | `projection/*/` tests; `calm/export.rs` | Projection is one-way: model to artifact. No projection reads observed state. |
| CEP eval projection (`ai_learning`) | partial | `projection/ai_learning/cep_eval.rs:10-11, 88, 105, 132, 632-633` | `ai_learning` tests | v0 families: AuthorityBench, ConformanceBench. RealityGap, Settlement, Affordance, Capability benches deferred (see section 3). |
| Cell projection (`projection/cell/`) | implemented, no settlement | `projection/cell/evidence.rs:1-2` ("No settlement contract in v1") | cell fixtures `fixtures/cell_env/*` | Environment-proof probes only. |
| Verification contract | implemented, settlements excluded | `application/verification_contract.rs:156-158` (`excluded_sections: ["benchmarks","settlements"]`) | n/a | Explicit exclusion. |
| Application contract (v0.1, Accepted) | implemented | `docs/reference/sea-application-contract.md`: grammar §2 (:40), validation invariants §5 (:300), canonicalization §6 (:336), world identity §14 (:931), `world_ref` §14.1 (:941). Code: `application/resolve.rs`, `application/envelope.rs`, `application/world.rs` | `application_parser_tests.rs`, `cli_application_tests.rs` | This is the contract Horizon/Workbench/sea-rs depend on for `world_ref`. |
| CLI | implemented | `cli/mod.rs:34-65`: Parse, Validate, Import, Project, Format, Test, ValidateKg, Normalize, Registry, Authority, Pack, Contract, Envelope, Evaluate | `cli_tests.rs`, `cli_binary_check.rs` | Single `domainforge` binary (`domainforge-core` with `cli` feature). |
| LSP (language server) | **not found** | `git grep` for `tower-lsp`, `lsp-server`, `language_server` in Cargo.toml, `src/bin/`, `src/` returned nothing | n/a | `docs/diagnostics.md` and `docs/plans/canonical-normalizer.md` mention LSP as text only. Treat as described-only. |
| Language bindings | implemented | napi/TS (`domainforge-typescript`, `index.d.ts`), Python (`domainforge-python`), WASM (`README_WASM.md`) | `typescript-tests/`, `tests/` | cognate and Workbench build the napi cdylib from the pinned tag (`cognate-workbench:.github/actions/domainforge-binding/action.yml:21-27`). |
| Canonical `world_ref` identity | implemented | `application/world.rs`, `application/envelope.rs`, `GLOSSARY.md:46` | `cli/envelope.rs`, envelope tests | Owned by DomainForge per `godspeed-growth:GLOSSARY-MAP.md` (see section 4). |

## 3. Can a .sea model declare measurable properties, transitions, invariants as acceptance criteria?

Short answer: partly. Declarations exist for some criteria. Evaluation exists for policies only. Observed-state settlement does not exist.

- **Declarable:** policies with a Constraint, Derivation or Obligation kind and an Obligation, Prohibition or Permission modality (`sea.pest:337-343`). Metrics with `@threshold`, `@target`, `@window`, `@severity`, `@refresh_interval` (`sea.pest:520-542`). Operations with `intent`, `precondition` and `postcondition` enforcement points (`sea.pest:292-310`).
- **Evaluable at runtime:** only policies, through `domainforge evaluate --model M.sea --facts F.json` (`evaluate.rs:153`). It binds the outermost quantifier per instance and returns true, false or unknown (`docs/reference/evaluate.md`). Facts are instances and operation inputs. Output is deterministic and hashes the model and facts.
- **Not evaluable:** metrics (no evaluator, section 2). Postconditions and invariants on operations (rejected, `evaluate.md`). `state.*` and `pre_state` (not supplied, `evaluate.rs:249`). Nested-quantifier failures (`evaluate.md`, "What it does not do"). Role-bound policies, multi-module models, `group_by` (not verified, `evaluate.md`).
- **Authority path:** `authority/policy.rs:92` evaluates fact conditions with freshness and provenance (`types.rs:163-186`). This is the only path that takes observed facts with timestamps, source class and signatures. It is not wired to the `.sea` policy declarations of the `evaluate` path (the two evaluators are separate: `policy/core.rs` vs `authority/policy.rs`).
- **Settlement:** not in DomainForge. `docs/ai-learning-projections.md:144-148` lists SettlementBench, AffordanceBench and CapabilityBench as **Deferred**, unblocked only when "DomainForge accepts an observed-state or settlement-trace input alongside the `.sea` model" (`:150`). `cep_eval.rs:632-633` says the same in code. RealityGapBench is "first follow-up" and uses synthetic mutation as observed state (`ai_learning-projections.md:143`).

Inference: a `.sea` file can carry the criteria (policy, metric target, precondition) for an acceptance check. The check today can only be run as a precondition or policy truth value over supplied instances. Nothing records an observed outcome, compares it to a metric target, or emits a settlement.

## 4. Interfaces and consumers

| Consumer | How it uses DomainForge | Evidence |
|---|---|---|
| Horizon | `.sea/interaction/*.sea` (5 files: `interaction-model.sea`, `product-integration-contract.sea`, `research-artifacts.sea`, `products/godspeed-research.sea`, `products/strategist.sea`). Pins DomainForge via CI env and desktop npm. Server loads `@godspeedai/domainforge`. | `Horizon:.github/workflows/ci.yml:27`, `desktop.yml:12`, `.github/actions/setup-horizon/action.yml:106` (fetches release binary). `Horizon:.agents/candidates/horizon/T04-CR-001/ledger.yaml:2380` ("DomainForge alone MUST own canonical semantic compilation and world_ref identity"). |
| cognate-workbench | `.sea/interaction/interaction-model.sea` (896 lines, Entity/Flow/Policy/Metric/Role decls). CI and plan gates run `domainforge validate` and `domainforge fmt --check`. Builds the napi binding from tag `v$DF_VERSION`. | `cognate-workbench:.agents/plans/20261014_experts-debt-closure.plan.yaml:23-24`, `.github/actions/domainforge-binding/action.yml:21-27`. |
| sea-rs (SEA-Forge) | `crates/sea-forge-domainforge` is the first-party semantic adapter. Pins `domainforge-core =0.23.0`. 17 `.sea` files: `models/seaforge-system@0.1.0.sea`, `models/adlc-odi-case@0.1.0.sea`, `.sea/interaction/*`, `.agents/evidence/*`. Imports `application::resolve_semantic_envelope`, `envelope`, `world::WorldRef`, `kg::KnowledgeGraph`, `calm::export`, `parser::parse_source`. | `sea-rs:crates/sea-forge-domainforge/src/lib.rs:1-6` (contract doc: `load_validate`, `evaluate`, `project`), `Cargo.toml` pin. `sea-rs:.sea/interaction/validation/application-contract-harness.rs:67,81`. |
| cognate | `packages/domainforge` TS binding. CLI installed by `cargo install domainforge-core --features cli --version 0.22.2`. 14 `.sea` files (`examples/refund-desk`, `tests/e2e/domain/refund.sea`, `templates/starter`). | `cognate:.github/workflows/verify.yml:18,43`, `packages/domainforge/`. |
| CEP (`canonical-evaluation-protocol`) | Named in GLOSSARY-MAP as carrying DomainForge semantic identity across product boundaries. Not checked (repo not in my scope). | `godspeed-growth:GLOSSARY-MAP.md` Relationships. |

Output contracts (DomainForge side): `domainforge.evaluate-facts.v1` and `domainforge.evaluate-output.v1` (`evaluate.rs:22-23`). Envelope and `world_ref` (`cli/envelope.rs`). Projection artifacts per `ProjectFormat`. Authority `FinalDecision` and trace. No event kinds named `SettlementRecorded` or `EvidenceRecorded` were found in `domainforge-core/src` or `grammar/`.

## 5. Duplications and disconnections

| Item | Side A | Side B | Status |
|---|---|---|---|
| Two policy evaluators | `policy/core.rs:260` (`Policy::evaluate`, three-valued over graph) | `authority/policy.rs:92` (`ConditionPredicates::evaluate` over `FactEnvelope`) | Duplicated job (rule evaluation over facts). Different inputs, different result types. `evaluate` CLI uses only the first (`evaluate.rs:153`). Authority CLI uses only the second. |
| Metric vs. policy threshold | `metric_decl` `@threshold/@target` (`sea.pest:524-535`) | `policy` three-valued expression | Disconnected. Metrics have no evaluator. |
| Observed facts | `evaluate` facts file (no provenance, no freshness) | `FactEnvelope` (provenance, freshness, signature) | Disconnected. Two fact models. |
| `sea-forge-domainforge` `evaluate` | Doc comment: `evaluate(DomainModel, CanonicalActionRequest, TrustedFacts) -> GovernanceVerdict` (`sea-rs:crates/sea-forge-domainforge/src/lib.rs:1-6`) | `git grep 'fn evaluate'` in `crates/sea-forge-domainforge/src` at origin/main: no match | Described-only in that crate. Contradiction to check. |
| `ai_learning` settlement benches | Named in `docs/ai-learning-projections.md:144-148` | Deferred in `cep_eval.rs:632-633` | Described and deferred. Consistent. |
| Cell environment-proof vs settlement | `projection/cell/evidence.rs:1-2` | `GLOSSARY.md` / canon `Settlement` | Disconnected by design (no settlement contract in v1). |
| Glossary | `GLOSSARY.md` (DomainForge), `docs/glossary.md` in others | `godspeed-growth:new_world/glossary.md` (CognitiveOS) | Vocabulary overlap; DomainForge glossary has no Observer, Horizon, Affordance or Settlement. `docs/explanations/root.md:279-387` uses "settlement" and "next affordable settlement" in prose only (described-only). |

## 6. Confirm or contradict prior claims

Not assessed. The brief lists prior design docs as "read only the parts named in your task." My task did not name any, so I did not read them. Items for the design owner to check against this report:

- Any claim that DomainForge `evaluate` checks metric targets: contradicted (section 2, metric row).
- Any claim that DomainForge ingests settlement traces or observed-state with provenance: contradicted for `evaluate`, and only partly supported for `FactEnvelope`, which is not wired to `.sea` policies.
- Any claim that DomainForge owns `world_ref`: supported (`GLOSSARY.md:46`, `Horizon:.../ledger.yaml:2380`).
- Any claim that a `.sea` file declares invariants evaluated at runtime: contradicted. Invariants are structural checks plus operation `invariant` enforcement points that `evaluate` rejects.

## 7. CognitiveOS concepts (canon, concepts only)

Canon files read (origin/main of `~/projects/godspeed-growth`):
- `new_world/glossary.md` (130 lines)
- `new_world/README.md` (76 lines)
- `new_world/Purposeful Case Navigation and the Observer–Case–Settlement Model.md` (1998 lines, "OCS")
- `world/cognitive_os_manifesto_v17.md` (1367 lines, "M")
- `world/cognitiveos_math_layer_v2_3.md` (1925 lines, "MATH")

Line numbers are from origin/main. `GLOSSARY` = `new_world/glossary.md`.

### 7.1 Definitions

| Concept | Definition (short quote) | Source | Class |
|---|---|---|---|
| **Governing question / next affordable move** | "what is the next affordable move that can reduce error, settle against reality, preserve recovery capacity, and expand what becomes spendable next?" | M:31-35 (quote at :34). Closing: "The next move is not the most impressive destination. It is the next affordable, governable, recoverable, settleable act — taken against a prediction stated in advance, judged by something that cannot be argued with." | Operational (it is the decision target). |
| **Observer** | "any system that discriminates states, retains state across time, selects among actions, spends from a bounded and non-fungible cost vector, receives consequence measured outside itself, updates, and thereby alters its own future behavior." | M:42-46. GLOSSARY:45: "Any bounded actor navigating through projections: a person, a team, an organization, or an AI agent". | Operational as a role spec. "Observer is a role, not a substrate class" (M:45) is interpretive. |
| **Horizon** | "the observer's current perception-action boundary: the portion of possibility that this observer can presently make consequential under its representations, capabilities, resources, authority, and settlement access." | M:71-75. "The horizon is not the space of possibilities." (M:76). GLOSSARY:46: "what is spendable from here". | Operational. It is a computed set (visible, affordable, governed, settleable). |
| **Direction** | "what selects pressure — what makes some paths worth considering over others." | M:91-93 | Interpretive except as a selector among gated paths. |
| **Representation** | "the structure through which an observer renders a situation navigable: what it distinguishes, how those distinctions relate, and what transformations they make thinkable." "Representation determines visibility, not reality." | M:158-162. GLOSSARY:23. | Operational. |
| **Affordance** | "A path is an affordance only under the full conjunction: visible, reachable, authorized, payable, executable, recoverable, settleable." | M:247-262 (conjunction :248-258; "A destination with no path satisfying all seven is a possibility, not an affordance." :260). GLOSSARY:47: "Drop one and it is a wish, not an affordance". OCS:469-480 defines admissible affordance field Φ_t ⊆ A. | Operational. |
| **Destination vs affordance** | "A destination with no spendable path is not an affordance." (M:758). "They do not spend possibilities. They spend affordances." (M:1345). | M:758, :1345. | Operational rule. |
| **Payment** | "Every attempt spends. The cost of attempting a transformation is a vector, not a number." Six currencies: steering attention, orchestration, machine/compute, verification, recovery, structural maintenance. "Currencies are non-fungible." | M:272-300 (table :277-282; non-fungible :291). GLOSSARY:27: "What acting costs: time, attention, money, risk, computation, review burden." MATH:1677-1690 defines Payment as a vector {time, money, energy, attention, risk, reputation, coordination, technical_debt, …}. | Operational. The currency split is the strongest design input. |
| **Governance** | "the set of constraints determining what an observer is permitted to attempt, independent of what it wants and what it can afford." Gates admit or refuse and "are not weighed." | M:307-318 ("Implementing a gate as a heavily weighted term in a score ... is the removal of the gate." near :313). MATH:553-566 encodes it as a hard AND-gate with `governance_allowed`, `settlement_accessible`, `payment_required ≤ capacity`, `Risk ≤ ceiling`, `Debt ≤ ceiling`. | Operational. |
| **Settlement** | "the event by which an outcome registers consequence that can update the observer." "Settlement is not truth." "Settlement must be registered outside the observer being updated." | M:320-330 (not truth :325; outside :327; reliability assessed before update :329). OCS:901-915 gives status z ∈ {S, F, U, C}. OCS:976-986: "an evidence-warranted status plus an authorized disposition." OCS:985 (approx.): "Settlement does not necessarily mean case closure." GLOSSARY:28 (two altitudes: human judgment and `SettlementRecorded`). | Operational. "Registered outside the observer" and "authorized disposition" are the design constraints. |
| **Settlement reliability (ρ)** | "a property of the settlement event and must be assessed before the event updates anything." Low-reliability settlements are "quarantined — retained, recorded, excluded from update." | M:329-330. GLOSSARY:51. MATH:627-690 (ρ definition and modes), :691-755 (T, A, I, K, D, X, N rubric). | Operational. Math layer gives a computable rubric. |
| **Evidence** | GLOSSARY:67: "The recorded bundle of proof results (`EvidenceRecorded`)". OCS:832-845: evidence e_t = η_t(r_t⁻, r_t⁺, …), built from pre- and post-action representations. M:1309: "Evidence from superseded acts preserved, with provenance intact." M §29 "The evidence requirement" at M:1184. | GLOSSARY:67; OCS:832; M:1184-1205. | Operational for the record shape. |
| **Capability** | "the demonstrated ability to produce settled outcomes under variation. It is a conjunction, not a score": reliability, transfer, recovery, declining burden, discrimination. | M:371-385 (definition :372; conjunction :373-378). None-of list follows (access, explanation, one success, imitation, simulation, single proof, single favorable settlement). GLOSSARY:49: "One success is evidence; repeated settlement is capability." | Operational. The discrimination term (M:381-385) is the non-obvious one. |
| **Capability radius** | r_i = reliability × … (MATH:1433-1441). Thresholds: r ≥ 0.70 metabolized; 0.50 ≤ r < 0.70 active; r < 0.50 latent, do not promote (MATH:1584-1590). | MATH:1433, :1584. | Operational (numeric rule), with the note that all values are defaults until calibrated (MATH:9-31). |
| **Capability transfer** | "Transfer is graded." Progression from failure on variation to "reopening a constructed representation when settlement shows its assumptions no longer hold." | M:386-393. | Interpretive except for the held-out-instance test in the capability conjunction (M:374). |
| **Metabolization** | "the process by which repeated settled action becomes something the observer can stand on rather than something it must orchestrate." "Metabolization converts a previously expensive relation with reality into a cheaper future affordance." | M:415-420. GLOSSARY:33: "promotion of a capability after ≥3 usable settlements" (this is the runtime rule and conflicts with the math layer threshold, see 7.3). | Operational. |
| **Case** | "A piece of work treated as a living thing — discovered and adapted as you go, with evidence, decisions, constraints, and settlement criteria." Formal: C = (id_C, W_C, T_C, I_C). | GLOSSARY:98. OCS:130-140. | Operational as the container. |
| **Case file** | "The heart of a case: the accumulating, governed body of artifacts the work produces and navigates by." | GLOSSARY:100. OCS:1632-1633 ("Case File → representational and evidential state"). | Operational. |
| **Intention** | "a versioned evaluative contract: i_t ∈ I_C ... At minimum it distinguishes what counts as relevant progress." Revision creates a new version. | OCS:353-362, :387-389. GLOSSARY:113 ("intention" in constraint-via-template). | Operational: frozen per episode. |
| **Observer–Case–Settlement (OCS)** | "Purposeful knowledge work can be represented as the navigation of a bounded case by an observer." OCS is "the action–consequence–settlement kernel" for a commitment exposed to a world not fully controlled by the representation. | OCS:20-24 (quote :20; factorization :24), :704-712 (episode: bounded observer, frozen evaluative contract, admissible commitment, world transition, consequence-bearing evidence, settlement). OCS:17 "The formalization establishes conditional structural consequences from explicit definitions and premises." | Operational for the episode shape. The "universal" claim is interpretive. |
| **Action boundary** | Transition relation T_t ⊆ W × A × W × … | OCS:733-745 | Operational. |
| **Navigation loop** | DIRECTION → … → SETTLEMENT → next move. Compact form. | M:1206-1292 (§30). | Operational checklist. |
| **Representational settlement** | "The process by which a representation is transformed, through role-shaped human-agent control loops, into an artifact that produces consequences, generates evidence, and becomes available for future cognition." | GLOSSARY:24 | Operational. |
| **Metabolization (glossary)** | "Absorbing what works ... into reliable, lower-cost capability." | GLOSSARY:33 | Same as M §12. |
| **Governance theater** | "The appearance of governance without enforcement: policy that cannot act before consequence." | GLOSSARY:123 | Interpretive (pain-naming). |

### 7.2 Operational versus interpretive

**Operational (would change a system design):**
1. Affordance conjunction of seven gates (M:248-258). A path failing any one is not executable. Implement as gates, not weights.
2. Gates are not weighted (M:313-315). Governance, payment per currency, settlement access, harm ceilings, collapse risk.
3. Payment is a vector, non-fungible (M:277-291). Track per currency. No single cost number.
4. Settlement registered outside the updated observer (M:327). A system must not let the actor grade its own outcome.
5. Settlement reliability assessed before update; low reliability is quarantined, not discarded (M:329-330; MATH:627-690).
6. Settlement is an evidence-warranted status plus an authorized disposition, not closure (OCS:976-986).
7. Capability is repeated settlement under variation, with a discrimination term (M:372-385; GLOSSARY:49). One success is evidence only.
8. Metabolization threshold (MATH:1584-1590): promotion only at r ≥ 0.70. GLOSSARY:33 says ≥3 settlements. These two rules conflict and must be reconciled before implementation.
9. Evidence from superseded acts preserved with provenance (M:1309).
10. Representation is paid for and must expose a new affordable move (M:786; M:209 "representational overpayment").
11. Projection validity rules: measurable inputs, justified form, bootstrappable defaults, calibration path, failure criteria; otherwise label "structural only" and do not use as a live rule (MATH:9-16).

**Interpretive (no code consequence, or doctrine):**
- "Observer is a role, not a substrate class" (M:45).
- Doctrine stance: "doctrine, not metaphysics" (GLOSSARY:39; README:76).
- Arrangement-capability hypothesis: "an arrangement built around a substantially less capable observer can equal or exceed..." (M:387-410, labeled HYPOTHESIS). Testable, but a hypothesis.
- Ethics "required but not derived" (M:316).
- Work archetypes and control modes (GLOSSARY:116-117).
- "The formalization establishes conditional structural consequences ..." (OCS:17). This is a statement about the model's status.

### 7.3 Internal inconsistencies noted

- Metabolization: GLOSSARY:33 (≥3 usable settlements) vs MATH:1584-1590 (r ≥ 0.70 on a radius). Different criteria.
- The math layer is "production-hardening" v2.3 (MATH:3); the manifesto is "unfrozen v17" per GLOSSARY-MAP. Both are current; no version pin links them.

## 8. Mapping to the lifecycle (DomainForge only)

| Stage | DomainForge provides | Anchors | Status |
|---|---|---|---|
| Intention / expected outcome | `operation ... intent "..."`, `metric ... @target`, `policy ... priority` | `sea.pest:300`, `:520-535`, `:337-343` | implemented (declaration); metric target not evaluated |
| Governing context (authority, scope, constraints) | `access policy_governed by ... at precondition fails with ...`, `actor`, `direction` | `sea.pest:300-306` | implemented (declaration) |
| Authorized execution | `authority` decision engine: Allow/Deny/Escalate | `authority/environment.rs:141`, `authority/types.rs` | implemented; not wired to `.sea` `policy` |
| Observation of actual effects | `evaluate --facts` instances; `FactEnvelope` with provenance | `evaluate.rs:153`; `authority/types.rs:163` | partial: no provenance on `evaluate` facts; no timestamp freshness on `evaluate` |
| Evaluation against explicit criteria | policy three-valued evaluation (not metrics, not postconditions) | `policy/core.rs:260`; `evaluate.md` | partial |
| Evidence-bearing settlement or inconclusive | `unknown` result (three-valued) only; no settlement record | `evaluate.md` (`unknown` is "a NULL that nothing else resolved") | **none** for settlement; `unknown` maps to inconclusive |
| Presentation in an existing UI surface | none in DomainForge (`wasm_demo.html` only) | `wasm_demo.html` | none |
| Continuation from resulting state | none; `pre_state` not supplied | `evaluate.rs:249` | none |
| Controlled experiments (hypothesis, initial conditions, intervention, measurement, comparison, repetition) | `ai_learning` CEP eval families: AuthorityBench, ConformanceBench; RealityGapBench is "first follow-up" | `projection/ai_learning/cep_eval.rs:10-11`; `docs/ai-learning-projections.md:143` | partial (benchmarks, no observed-state runs) |
| Adversarial cases | `ai_learning`: "anti-collapse rules" (benchmark ≠ prompt, answer ≠ score, generated ≠ reviewed) | `docs/ai-learning-projections.md` (approx. :130-139) | partial (described and partly enforced) |
| Developmental progression | none | not found | none |

## 9. Interfaces (contract files and event kinds)

- Schemas: `schemas/evaluate-facts.v1.json`, `schemas/evaluate-output.v1.json` (referenced by `docs/reference/evaluate.md`).
- Application contract: `docs/reference/sea-application-contract.md` (v0.1, Accepted).
- Output schema IDs: `domainforge.evaluate-facts.v1`, `domainforge.evaluate-output.v1` (`evaluate.rs:22-23`).
- Authority: `FinalDecision`, `AuthorityTrace` (`authority/trace.rs:11`).
- Event kinds named in canon but not present in DomainForge code: `SettlementRecorded`, `EvidenceRecorded` (GLOSSARY:28, :67). Not found in `domainforge-core/src` or `grammar/`.
- CEP exchange: out of scope; `GLOSSARY-MAP.md` says DomainForge owns the semantic and exchange contracts, and CEP carries them across boundaries.

## 10. Open questions

1. Should a `.sea` `metric` with `@target` be evaluated against an observed value? DomainForge does not do this today (section 2). Owner decision needed. It is a DomainForge change, and DomainForge's own docs defer it to "observed-state or settlement-trace input."
2. Which policy evaluator is authoritative for a rule: `policy/core.rs` (three-valued over graph) or `authority/policy.rs` (fact envelopes)? Two evaluators exist, neither calls the other.
3. Metabolization threshold: GLOSSARY:33 (≥3 settlements) vs MATH:1584-1590 (r ≥ 0.70). Which governs the runtime?
4. Does `sea-forge-domainforge` implement `evaluate(DomainModel, CanonicalActionRequest, TrustedFacts) -> GovernanceVerdict` (its doc comment)? No `fn evaluate` found at origin/main. Check on a branch or in another crate.
5. `GLOSSARY-MAP.md` is in the local godspeed-growth checkout but not in origin/main at 266c542. Confirm whether it is committed upstream.
6. DomainForge version pins are split (0.22.0, 0.22.2, 0.23.0). Which pin is the release contract?
7. `docs/explanations/root.md` uses "next affordable settlement" in prose (:881) and frames DomainForge as the owner of "Payment Authorization" as a canonical example (:887). Described-only; not verified against code.
8. I did not read the sea-rs design drafts named in the brief. Section 6 is therefore incomplete.
