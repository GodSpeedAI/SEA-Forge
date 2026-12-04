# Recon: godspeed_agent, Context_Kernel, gauntlet, cep — artifact-native knowledge work

Read-only reconnaissance, 2026-12-03. No repo was modified; the only file written is this report.

## 1. Baseline inspected

All repos inspected on their local `main` worktree checkout; none is on the active convergence integration branch, so `main` is the baseline throughout.

| Repo | Branch | Commit | Commit date | Note |
| --- | --- | --- | --- | --- |
| /home/sprime01/projects/godspeed_agent | main | ff8230e | 2026-11-27 | "docs(domain): consolidate approved GodSpeed vocabulary (#5)" |
| /home/sprime01/projects/_wt/fde-godspeed-agent-integration | fde/integration | e141876 | 2026-11-13 | git worktree of godspeed_agent (`.git` is a gitdir pointer; `git worktree list` confirms) |
| /home/sprime01/projects/Context_Kernel | main | 53471ff | 2026-11-27 | same docs commit series |
| /home/sprime01/projects/gauntlet | main | ab1e06b | 2026-11-27 | same docs commit series |
| /home/sprime01/projects/cep | main | d6d3b96 | 2026-11-27 | same docs commit series |

Branch delta godspeed_agent: `git diff --stat ff8230e e141876` = only `.agents/CURRENT_STATUS.md`, `.agents/current_status.yml`, `GLOSSARY.md` (41 lines). Code is identical between main and fde/integration. [VERIFIED]

Orientation docs read first: each repo's AGENTS.md (godspeed_agent AGENTS.md; Context_Kernel AGENTS.md; gauntlet AGENTS.md; cep AGENTS.md), plus godspeed_agent CLAUDE.md / CURRENT_STATE.md / GLOSSARY.md, Context_Kernel README.md / GLOSSARY.md, gauntlet README.md, cep README.md.

## 2. Inventory per repo

| Repo | One-line purpose | Rough size | Storage |
| --- | --- | --- | --- |
| godspeed_agent | Python "settlement and navigation runtime": local-first developmental loop over append-only JSONL ledgers (AGENTS.md:11) | 141 tracked code files, 55,639 lines total; `godspeed_nav/` 6,708 py lines, `agentic_capability_loop/` ~850, `mcp/` ~230, tests 41 files, scripts 55 files | Append-only JSONL ledgers + JSON indexes + storage manifest under `.godspeed-harness/` (default); repo-level `state/*.jsonl` handoff ledgers |
| Context_Kernel | Rust single-binary MCP "evidence-bearing context assembly service" (README.md:22, AGENTS.md:13) | 70 tracked code files, 20,945 lines; 20-crate workspace (Cargo.toml:2-23); largest: ck-mcp 4,277, ck-app 2,944, ck-bin 2,750, ck-storage-sqlite 2,528 | SQLite (bundled rusqlite, WAL) + FTS5 virtual tables + filesystem artifact payloads + optional vector tables + append-only context-effect JSONL |
| gauntlet | Rust constrained-execution harness for long-horizon agent work (README.md:17) | 638 tracked code files, 357,835 lines (incl. tests); crates: gauntlet-app 87.5k, adapters 65k, gauntlet-cli 49k, gauntlet-ports 37k, gauntlet-arch-tests 19k, gauntlet-domain 8k | PostgreSQL (`gauntlet-adapter-state-postgres` migrations: event_log, runs, checkpoints, settlements, records, capability/revision tables) |
| cep | Canonical Evaluation Protocol: vendor-neutral spec/schemas/conformance repo for evaluating represented transformations (README.md:7-9) | 200 tracked files, 21,204 lines (py/rs/ts/json/yaml); Python src 2,741 lines in 47 files; profile schemas 1,254 lines in 8 files | No runtime store: spec/, schemas/, conformance fixtures, and Python/Rust/TypeScript validator contracts |

## 3. Findings by question

### godspeed_agent

#### Q1. "Representational navigation" and "developmental navigation"

Neither phrase is a module name. Both are doctrine vocabulary realized in specific code.

**Representational navigation** — implemented as a state surface plus a transition gate:

- Definition (docstring): `RepresentationalCoordinates` — "Position in the default two-axis projection (scope, givenness). ``scope``: 0 = maximally general, 1 = maximally specific. ``givenness``: 0 = maximally abstract, 1 = maximally concrete." godspeed_nav/cognitive_model.py:36-41.
- Continuous burden kernel: `compute_representational_burden` — "Compute representational burden (Section 5 of the math spec)", quadratic form `sqrt(ΔRᵀ(M+δI)ΔR)` plus scope-overflow penalty (cognitive_model.py:86-124).
- Discrete transition review: `review_representational_transition` over `PHASE_ORDER = ["general", "abstract", "specific", "concrete"]`; blocks "opposition jumps" (phase gap == 2) unless the shortcut is in `metabolized_shortcuts`, and blocks when `distance_cost > capacity` (godspeed_nav/metrics.py:212-282). Policy wrapper `enforce_representational_transition_policy` maps blocked→`block`, else `allow` (godspeed_nav/policies.py:72-87).
- Persisted state: `RepresentationalState` dataclass with `scope_position`, `mode_of_givenness_position`, `embodiment_position`, `phase`, `quadrant` (godspeed_nav/schemas.py:71-94); runtime writes `representational_states` ledger (godspeed_nav/runtime.py:66-89) and `representational_transitions` (runtime.py:423-446).
- Entry points: CLI `set-representational-state` and `review-representational-transition` (godspeed_nav/cli.py:76-82, 127-136, 197-203, 242-251); MCP tool `cybernetic_nav.review_representational_transition` (mcp/cybernetic_nav_server/server.py:33, 85-91); `validate` runs both surfaces end to end (godspeed_nav/validation.py:158-176, 265-276). Reports surface the latest state (godspeed_nav/reports.py:96-99).

Chain: producer (CLI/MCP/runtime) → JSONL ledger → snapshot/report retrieval → validate check. [VERIFIED]

Gap inside the capability: the continuous `compute_representational_burden` is consumed only by tests (tests/test_computation.py:365-380). The runtime transition gate uses the discrete phase/adjacency model (metrics.py:219-233), not the 2D continuous coordinates; `rank_candidates_by_controller` takes `burden` as a candidate input field but `review_horizon` fills it from payment burden, not representational burden (runtime.py:188-215). Wiring stops: continuous burden kernel → no production consumer. [PARTIAL]

**Developmental navigation** — the whole `NavigationRuntime` loop, not a navigation module:

- Doctrine definition: "The project is developmental rather than arrival-centric: agents should optimize for horizon expansion through the next affordable affordance, not for static outcome completion." (AGENTS.md:11). Term used in docs: "GodSpeed-Agent = developmental navigation and capability-formation loop" (docs/explanations/SWE_SEED_to_godspeed_agent.md:9).
- Code: `NavigationRuntime` — "Coordinates the developmental loop over local ledgers" (godspeed_nav/runtime.py:25-26): start_direction → review_horizon (potential/possibility/affordance classification + payment + policy) → record_settlement (scored before/after, trajectory, capability evidence, repetition schedule) → self-critique. Entry points: CLI `start-direction`, `review-horizon`, `record-settlement`, `runtime-snapshot`, `cognitive-surfaces`, `developmental-report` (cli.py:115-170, 232-276) and 21 MCP tools (server.py:26-48). [VERIFIED]

#### Q2. Developmental memory: storage, schema, lifecycle, written vs planned

**Storage location and format.** `LedgerStore` — "Append-only JSONL developmental memory store" (godspeed_nav/storage.py:35-36). Default root `.godspeed-harness` (config.py:126), configurable via HARNESS.md frontmatter; layout `ledgers/*.jsonl`, `indexes/*.index.json`, `config/storage_manifest.json`, `cache/quarantine/` (storage.py:41-44, 427-440). Event records are wrapped in checksum envelopes: `{schema_version, sequence, timestamp, ledger, record, checksum}` with SHA-256 over canonical JSON (storage.py:159-171, 366-369); appends are flock-guarded and fsynced (storage.py:57-66, 465-469); corrupt lines are quarantined, never trusted (storage.py:74-101, 314-318). Idempotent append via `append_event_if_absent` dedup under one flock (storage.py:120-157). Schema version 1 with migration gate (storage.py:24, 246-254). Secret redaction on write (storage.py:15-22, 304-312).

**Ledgers written by the runtime** (runtime.py:751-767 snapshot enumerates them): desired_directions, horizons, representational_states, representational_transitions, affordance_paths, affordances, possibilities, potentials, payments, settlements, trajectories, repetition_schedules, capabilities, horizon_reviews, critique_findings, execution_evidence, canonical_execution_evidence, agentic_outbound_events (outbox, adapters.py:410-454), agentic_learning_proposals (learning_proposals.py:18), developmental_events.

**Canonical developmental (E9/E10) memory.** Separate, stricter seam:
- Five event types exclusively produced by godspeed_agent: SettlementRecorded, CapabilityUpdated, RepetitionPlanned, LearningProposalCreated, CoherenceBreakDetected; four common required payload fields (work_request_id, source_evidence_refs, developmental_decision, domain_model_ref); causality required (`caused_by:` parents) (godspeed_nav/developmental_events.py:60-88, 210-278).
- Durable ledger `developmental_events` (developmental_memory.py:74-75); fail-closed gate before any write (developmental_memory.py:294-474); I9 promotion gate: `active` needs ≥1 successful recorded settlement; below-metabolized needs the 2×0.7 bar from `Capability.from_settlements` (schemas.py:219-234); `metabolized` additionally needs ≥2 distinct declared variation contexts and recomputed lifecycle == metabolized (developmental_memory.py:184-291). Restart = replay-through-the-gate of the durable ledger; failing rows are quarantined out of history (developmental_memory.py:477-504).
- E10 retrieval seam: `DevelopmentalMemory` envelope (producer `memory-ledger`) derived on demand from durable truth; `capability_state` honestly recomputed via `infer_capability_lifecycle` + `compute_metabolization` (developmental_memory.py:586-588, 687-783, 901-1083); memory influences candidates only as a boost, "gate-evaluation-after-memory" — never flips governance/payment gates (developmental_memory.py:1086-1156; runtime.py:308-421).

**Written vs planned.** All of the above is written code with tests (tests/test_convergence_t09_developmental_memory.py, tests/test_convergence_t10_developmental_memory_feedback.py, tests/test_convergence_t11_whole_loop.py, tests/test_convergence_t12_variation.py). What stops at [PARTIAL]:
- The E9 emit / E10 memory seam methods (`emit_developmental_event`, `request_capability_promotion`, `get_developmental_memory`, `ingest_developmental_memory`, `review_horizon_with_memory`, `rank_candidates_with_memory`, `ingest_canonical_evidence_recorded`) exist only as `NavigationRuntime` methods; grep shows no caller in `godspeed_nav/cli.py`, `mcp/`, `bin/`, or `scripts/` — the MCP tool list (server.py:26-48) has `read_developmental_memory` and `search_developmental_memory` but none of the seam methods. Producers/consumers wired in production today: none outside tests. Chain: projection+gate+persistence [VERIFIED]; retrieval into the live navigation loop [PARTIAL — code exists, reachable only programmatically/tests].
- `search_developmental_memory` (RuVector semantic search) IS wired: CLI `search-developmental-memory` (cli.py:178-182, 284-287), MCP tool (server.py:140-144), LedgerStore builds documents from settlements/critique_findings and calls the Node sidecar (storage.py:289-364). Requires Node.js + `tools/ruvector` npm install; raises typed errors otherwise (ruvector_bridge.py:26-36). [VERIFIED, optional dep]
- Repo-level handoff ledgers `state/*.jsonl` (milestones, lessons, missing, decisions + current_state.json) are a separate, project-management memory, not runtime developmental memory (CURRENT_STATE.md:37-52). [VERIFIED]

#### Q3. Artifact / document / knowledge-object primitive

**Absent.** Searches run over godspeed_nav/, agentic_capability_loop/, mcp/, schemas/, tests:
- `rg -i 'class .*Artifact|class .*Document|class .*Knowledge|artifact_id|document_id|knowledge_object|artifact'` → only godspeed_nav/validation.py:450, 467-468 (a note string: "configuration evidence only; built-artifact proof lives in ...") and agentic_capability_loop/adapters.py:1 (docstring "event adapters", matched "artifact" nowhere meaningful — the file's only hit is the word in a comment context; no type, field, or persistence).
- `rg -i 'document'` in godspeed_nav → only search-document construction for RuVector over ledger records (storage.py:289-364, ruvector_bridge.py:16). Documents are ephemeral search payloads, not persisted objects.
- `schemas/*.json` holds 9 domain schemas (affordance, capability, desired_direction, horizon, live_shadow_run_event, payment, settlement, substrate, trajectory) — no artifact/document/knowledge type.
- The nearest thing to artifact persistence is the outbox `agentic_outbound_events` JSONL and the CEP envelopes (which can carry `context_packet_id` as a string reference, adapters.py:271-284) — references to CK packets, not artifacts.
No names, types, persistence, or retrieval for artifacts/documents/knowledge objects exist in godspeed_agent. [VERIFIED absent]

#### Q4. Dependency weight

Declared (pyproject.toml:9-18): core deps `numpy>=1.26`, `pandas>=2.2`, `pyyaml>=6.0`, `datasets>=2.19`; optional extra `ml = ["scikit-learn>=1.4", "lightgbm>=4.6"]`; console script `godspeed-nav`.

- **Hard imports on the runtime path:** `godspeed_nav/runtime.py` imports `cognitive_model` at module level (runtime.py:9); `cognitive_model.py` imports numpy at module level (line 17) and pandas at module level (line 365). So instantiating `NavigationRuntime` requires numpy+pandas. The MCP server and CLI both import runtime (cli.py:19; server.py:20). `datasets` (HuggingFace) is a core declared dependency but is imported nowhere in godspeed_nav/agentic_capability_loop/mcp — only in experiment scripts (scripts/settlement_datasets/hf_stream.py:9, scripts/agenttrove/ingest_agenttrove.py:94). [VERIFIED]
- **NATS:** strictly optional one-way drain. `SettlementPublisher` is disabled unless `GSA_NATS_URL` is set or the `nats` package is installed; otherwise "the publisher is a no-op that logs once" (agentic_capability_loop/publisher.py:14-15, 53-56, 80-84). The JSONL outbox remains source of truth; a failed publish never breaks persistence (publisher.py:7-12; adapters.py:441-453). [VERIFIED]
- **Python ML:** sklearn adapter is registered but dormant behind dependency checks and event thresholds (≥200 settlements for ml stage, ≥1000 for simulation; ml.py:123-148, 287-311). lightgbm is used only by offline calibration experiment scripts (scripts/settlement_datasets/run_v006_experiments.py:76, run_v007_experiments.py:116). torch/transformers: no matches. [VERIFIED]
- **RuVector:** optional Node.js sidecar for semantic memory search; off by default in Docker (`INSTALL_RUVECTOR=0`, Dockerfile:11-13, 32-39); raises typed errors when Node or the npm package is missing (ruvector_bridge.py:26-36). Core (FTS-less keyword storage, JSONL) works without it. [VERIFIED]

Implication of the convergence exclusion "Python ML/NATS (godspeed_agent)": what is actually excluded is (a) the offline calibration experiment scripts (datasets/lightgbm/pandas pipelines) and (b) the optional NATS drain. Reusing the runtime itself still requires Python with numpy+pandas (hard imports), and losing NATS costs nothing (offline-first by design, JSONL is canonical). [VERIFIED]

#### Q5. Relation to Context_Kernel

- No imports, no shared schema files, no subprocess calls to `context-kernal` anywhere in godspeed_agent. Relations are:
  1. **Shared envelope vocabulary:** canonical agent registry accepts `context-kernel`/`context_kernel` as a producer id (godspeed_nav/developmental_memory.py:88-89; godspeed_nav/evidence_ingest.py:85-86). `ContextPacketCreated` (CK's egress event) appears ONLY in convergence tests as inbound envelopes (tests/test_convergence_t11_whole_loop.py:234, 366-369, 572; tests/test_convergence_t12_variation.py:179; tests/fixtures/t11_canonical_golden.json:37-67). No production ingestion path for CK packets in the CLI/MCP/runtime.
  2. **One-way JSONL export for CK:** `export_learning_proposals_for_ck` writes durable `LearningProposalCreated` envelopes to a JSONL file "CK's ``AclContextAgent.resolve_from_learning_proposals`` reads" (godspeed_nav/developmental_memory.py:1159-1207). Called from tests only (tests/test_convergence_t10_developmental_memory_feedback.py:53, 601, 651). CK side consumer exists: `AclContextAgent` with `learning_proposals_ledger: Option<PathBuf>` (Context_Kernel crates/ck-mcp/src/agentic_capability_loop.rs:239-244) and a `learning_proposals_jsonl` source adapter (crates/ck-adapter-filesystem/src/learning_proposals.rs).
  3. **Indirect coupling via sea-rs convergence tests:** sea-rs `justfile:213-216` runs CK's `acl_context_agent` test and SWE_SEED's `context_kernel_client` test in the same recipe that runs godspeed-related ingress gates.

Chain GSA→CK: producer (learning proposals) → export helper → CK adapter exists → wired end to end only in tests. [PARTIAL — the file handoff format matches on both sides, but no production caller invokes the export and no deployment pipes the file into CK]

### Context_Kernel

#### Q6. What it is; memory/knowledge model; documents/artifacts; persistence; APIs

- **Purpose:** "evidence-bearing context assembly service for agents. It turns task-relevant context needs into bounded, cited, provenance-preserving material" (README.md:22); a "Rust, ports-and-adapters, single-binary MCP service" unifying documentation retrieval, context persistence/continuity, and reference retrieval (AGENTS.md:13-17). 20-crate workspace (Cargo.toml:2-23). ~21k tracked LOC. Binary name is `context-kernal` (misspelled; ck-bin/src/main.rs `#[command(name = "context-kernel")]` sets the clap display name, but Horizon's config and tests invoke the `context-kernal` binary — Horizon src/config/types.ts:32, test/retrieval-debugger-teeth.test.ts:45,367-369).
- **Memory/knowledge model:** three distinguishable context kinds — reference context (retrieval problem), session context (continuity problem), large context artifacts (storage/addressability problem) (README.md:219-283). Glossary terms: Context Need, Context Packet, Reference Citation, Context Access (data-access verdict, never action authority), Session Context, Retrieval Completeness (GLOSSARY.md:7-25). Retrieval = resolve identity → FTS5/BM25 + optional embeddings → rank (intent-aware, trust, freshness) → dedup → compact excerpts with citations (README.md:400-414). Session memory: SQLite session_events with pinning; retention GC removes unpinned old events/inactive sessions/old artifacts; pinned survives (README.md:449-487, 1149-1161).
- **Documents/artifacts:** first-class. Core entities (crates/ck-core/src/entities/): `Document` with stable content-derived id `doc_<32hex>` = first 128 bits of SHA-256 over (source_id, external_id, uri) with a golden test (document.rs:12-44), plus corpus/source/library/version/mime/checksum/superseded_by; `Artifact` = "Large payload stored out-of-band": artifact_id, session_id, kind, mime_type, storage_uri, size_bytes, summary, checksum (artifact.rs:7-18); plus Chunk, Corpus, Library, Session, Job, Retrieval types. SQLite schema (ck-storage-sqlite/src/lib.rs:1233-1423): sources, corpora, corpus_sources, library_identities, library_aliases, documents, chunks, artifacts, sessions, session_events, refresh_jobs + chunks_fts/session_events_fts/library_aliases_fts (FTS5). Artifact payloads live on the filesystem under `<data_dir>/artifacts/` (README.md:68); session records refer to the artifact instead of inlining the payload (README.md:491-517).
- **Persistence:** SQLite default `kernel.db`, WAL, per-operation connections (README.md:67); snapshot-before-replace ingestion invariant (README.md:62); append-only per-world context-effect JSONL ledger (`CK_CONTEXT_EFFECT_LEDGER`) with settlement-backed demotion of sources, evidence_ref + world_ref + bundle hash required, penalty cap 0.50 (README.md:63; ck-app/src/context_effect.rs:10-247).
- **APIs:** CLI `context-kernal serve|migrate|doctor|export-schema|rebuild-index` (ck-bin/src/main.rs:27-38, 54-64). MCP tools: `get_status`, `store_context`, `recall_context`, `ingest_source`, `refresh_source`, `query_reference` (aliases `get-library-docs`, `query-docs`), `resolve_reference` (alias `resolve-library-id`), `context_required`, `ingest_context_effects` (ck-mcp/src/lib.rs:123-134). Transports: stdio JSON-RPC and SSE (axum, bearer token, tool+corpus authorization) (README.md:676-741).
- **CEP egress:** `context_required` returns a sealed, hash-verified `godspeed.context_bundle` CEP envelope (canonical) with legacy `ContextPacketCreated` dual-read (ck-mcp/src/lib.rs:471, 554-567; cep_bundle.rs:31 `PROFILE_ID = "godspeed.context_bundle"`, :408 `project_context_bundle`, :575+ structural fail-closed validator). No-context outcomes are explicit machine-readable `NoContextReason` codes; unexplained incompleteness refused (README.md:60).
- **Wiring subset of the workspace:** ck-bin registers only the `filesystem` (default) and `learning_proposals_jsonl` source adapters; github/web adapters and ck-scheduler are implemented+tested but not composed into the binary (README.md:64). OpenTelemetry/metrics exporter wiring not implemented; PDF ingestion not implemented (README.md:1195-1203). [VERIFIED; the "not implemented" claims are from README and consistent with crate LOC]

#### Q7. Who uses it (search for `context-kernel` / `context_kernel` across the 8 repos)

Search: `rg -i 'context[-_]kern[ae]l'` per repo excluding node_modules/target/.venv/dist/.git. Match totals: Horizon 65, sea-rs 23, godspeed_agent 12, sxr 1, cognate 0, cognate-workbench 0, gauntlet 0.

- **Horizon (not in the question's list but the only real consumer found):** full end-to-end wiring. Config table `[context_kernel]` with `command` (argv) and `corpus_id` (src/config/types.ts:32, 87; src/config/load.ts:82-86, 276-286); boot-registered capability `horizon.context.query_reference` wrapping `createContextKernelAdapter` which spawns the CK subprocess and speaks the server's JSON-RPC line protocol for `query_reference`/`get_status` (src/capabilities/context.ts:41-77; src/adapters/context-kernel.ts:20-110 outcome set, 152 argv, 240-330 transport+query; src/runtime/create.ts:376 wires `contextReferenceComponent`). Zod wire contracts CitationV1/ReferenceResultV1, closed outcome set {results, no-match, unavailable, denied, invalid_response, invalid_argument, absent, scope_denied}, answer authority literal `{canonical:false, grants_authority:false}` (context-kernel.ts:37-110). Tests exercise the adapter with a fake transport and assert no UI import leaks (test/retrieval-debugger-teeth.test.ts:16, 366-369). [VERIFIED]
- **sea-rs (SEA-Forge):** production ingress gate code requires that a governed work request's context binding "must genuinely come from context_kernel": `check_producer(context_packet, "ContextPacketCreated", "context_kernel")` plus model-hash binding, same work_request_id, world_ref equality, causal-parent recording (crates/sea-forge-server/src/governed_work_ingress.rs:16-22, 54, 525-545). Also `governed_execution_boundary.rs:72` maps the producer alias. Cross-repo test recipes: justfile:213-216 runs CK's `ck-mcp --test acl_context_agent`; scripts/e2e-world-loop.sh:17, 25, 65 runs CK e2e tests. In sea-rs's own tests the CK packets are synthetic fixtures, not a live CK (convergence_t04_governed_ingress.rs:255; convergence_t12_variation.rs:223). [VERIFIED as gate code + tests; the deployed producer pipeline CK→SEA-Forge was not observed running here]
- **godspeed_agent:** alias vocabulary + one-way learning-proposal JSONL export; ContextPacketCreated only in tests. See Q5. [PARTIAL]
- **sxr (RealityTrace):** one alias entry accepting "context-kernel" as a known producer id in `proof_ingest.rs:79`. Normalization only; no retrieval or transport code. [PARTIAL — recognition without traffic]
- **gauntlet:** zero code references. The only mention is the conceptual architecture diagram in README.md:1224 ("Context Kernel / supplies bounded relevant context"), the same diagram CK's README:924 prints. CK's README claims a "Gauntlet integration" section (README.md:988-1018) describing a conceptual pattern — no gauntlet-side code exists. [VERIFIED absent]
- **cognate / cognate-workbench:** zero matches. [VERIFIED absent]

Where the wiring stops: CK↔anything deployed live is observable only in Horizon (subprocess spawn of `context-kernal serve`). SEA-Forge's gates consume CK-shaped envelopes but the envelope stream in-repo is test-synthesized. GSA↔CK is a file-format contract on both sides with no production caller.

### gauntlet (artifact-relevant only)

#### Q8. Outputs, records, settlement labels

- **Persistence:** PostgreSQL via `gauntlet-adapter-state-postgres` (workspace dep, Cargo.toml:23). Migrations define: `event_log` (gapless offsets, the durability spine, migrations/0001_initial.sql:9-19); `runs` (run_id, reference_id/version/digest, intent, config/environment fingerprints, budget, parent_run, :35-47); `checkpoints` (:49-59); `settlements` keyed (run_id, unit_id, verification_ref) with evidence_ref + reference_digest + event_log_offset + settled_at (:61-71); `records` with a 14-value record_type CHECK: iteration, role_invocation, reference_version, observation, comparison, verification_record, residual, payment, failure, recovery_event, candidate_revision, promotion_decision, escalation, correction_selection (:73-99); `frozen_reference_evidence` (:101-107); `observation_bindings` (:109+); `evidence_productions` (+`evidence_production_content` BYTEA) (:124-160); `capability_observations` with class CHECK (attempt/failure/correction/comparison/payment/settlement/recovery) (:152-171) and `capability_transitions`, `revision_proposals/evaluations/decisions/restores` (:175-219+).
- **Settlement labels:** `Outcome` enum parses/serializes exactly `"PASS" | "FAIL" | "INCONCLUSIVE"` (crates/gauntlet-domain/src/values.rs:334-336, 356-358). INCONCLUSIVE is distinct and never treated as PASS (AGENTS.md:140; conformance report counts all three, gauntlet-app/src/conformance/report.rs:180-182).
- **Capability ledger semantics:** promotion requires configured minimum settlements (distinct runs), recorded variation axes, and a recovery event; duplicate settlement of one run is a typed error (gauntlet-domain/src/capability.rs:114-175, 204-225). [VERIFIED]
- **Repo-process outputs (not runtime):** task reports, IN-FLIGHT.md, `.agents/CURRENT_STATUS.yml` (AGENTS.md:77-79). `.gauntlet/` in the repo holds only comparison-contract.yaml, policies, reference.lock (frozen ruler material), not run outputs. [VERIFIED]

### cep (artifact-relevant only)

#### Q9. What CEP is; profiles; record schema; where records live; relation to artifacts/knowledge

- **What it is:** "vendor-neutral protocol for evaluating represented transformations: what changed, what evidence supports the change, whether the result settled, and whether repeated settled performance can support a capability claim" (README.md:7-9). Spec series CEP-0000..CEP-0010 under spec/ (derivation ladder, ontology, representation/state/transformation/question/evidence/settlement models, CEP-0008 semantic envelope, benchmark model, conformance).
- **Profiles:** `spec/profiles/GODSPEED-PROFILES-v1.md` defines GodSpeed CEP-0008 profiles. Its §3 table (lines 38-48) enumerates **seven** envelope profiles: `godspeed.semantic_snapshot`, `godspeed.context_bundle`, `godspeed.authority_request`, `godspeed.authority_decision`, `godspeed.execution_trace`, `godspeed.evidence_packet`, `godspeed.settlement_packet` — plus `world_ref` scope pinning (§2) and a world-transition record (§5). Generated schemas in `schemas/profiles/godspeed/`: exactly 7 profile schemas + `world-transition.v1.schema.json` (8 files, 1,254 lines). So the "seven CEP profiles plus one record schema" reading matches the schema directory. Note the internal contradiction: the file's frontmatter description says "Six CEP-0008 envelope profiles and the world_ref scope pin" (GODSPEED-PROFILES-v1.md:7) while its own table lists seven. [VERIFIED with contradiction flagged]
- **Record schema:** `schemas/cep-semantic-envelope.schema.json` — "CEP-0008 Semantic Envelope (canonical full profile)"; required: envelope_id, cep_version, envelope_version, envelope_kind, created_at, created_by, scope, boundary_record, completeness_status, provenance_refs, omission_status, lineage_refs. Authority dispositions are a closed set `allow|deny|escalate|unknown|constrained_allow|boundary|degraded`, "never a boolean" (GODSPEED-PROFILES-v1.md:50-55). Profile schemas are generated by tools with `--check` modes enforced by tests; a shared conformance corpus under `schemas/fixtures/godspeed/` must make the Python (`src/cep/godspeed.py`), Rust (`contracts/rust`), and TypeScript (`contracts/typescript`) validators reach identical verdicts (GODSPEED-PROFILES-v1.md:74-76). [VERIFIED as spec+schemas+validators]
- **Where records live:** cep itself is not a runtime store — it publishes spec, schemas, fixtures, and validator contracts. Records are produced by the subsystems: CK emits `godspeed.context_bundle` (ck-mcp/src/cep_bundle.rs); SEA-Forge handles authority/execution/settlement envelopes (sea-rs governed ingress/execution code referenced from godspeed_agent docs). Vendored: `schemas/vendored/sea.agent.event.v1.json` + `world_ref/` pinned to DomainForge golden vectors (GODSPEED-PROFILES-v1.md:31-34). [VERIFIED]
- **Relation to artifacts/knowledge:** the `godspeed.context_bundle` profile is the knowledge-artifact contract: retrieved cited context with `retrieval_completeness` (complete/partial/none), mandatory omissions for partial, "Partial or empty retrieval is never presented as complete" (GODSPEED-PROFILES-v1.md:41-48); `semantic_snapshot` carries world identity via `domainforge.identity` + `semantic_closure_hash` (:39-40). [VERIFIED]

## 4. Evidence index

| Claim | Anchor | Tag |
| --- | --- | --- |
| godspeed_agent main = ff8230e, fde/integration = e141876, worktree of same repo, code-identical except status+GLOSSARY | git log/diff --stat ff8230e e141876; `git worktree list`; `.git` gitdir pointer | VERIFIED |
| Representational state persisted; transition review gated; CLI+MCP+validate wired | godspeed_nav/runtime.py:66-89, 423-446; cli.py:76-82, 127-136, 197-203, 242-251; mcp/cybernetic_nav_server/server.py:33, 85-91; validation.py:158-176 | VERIFIED |
| Continuous burden kernel (`compute_representational_burden`) has no production consumer | godspeed_nav/cognitive_model.py:86-124; only tests/test_computation.py:365-380 calls it; runtime fills `burden` from payment (runtime.py:203) | PARTIAL |
| LedgerStore = append-only JSONL, checksum envelopes, flock, dedup, quarantine, redaction, manifest v1 | godspeed_nav/storage.py:24, 35-66, 103-157, 159-171, 314-318, 366-369, 427-440, 465-469 | VERIFIED |
| E9 five event types, exclusive producer, four required fields, causality | godspeed_nav/developmental_events.py:60-88, 210-278 | VERIFIED |
| E9/E10 durable gate + replay restart + I9 promotion bars | godspeed_nav/developmental_memory.py:74-75, 184-291, 294-474, 477-504 | VERIFIED (code+tests) |
| E9 emit / E10 memory methods not exposed via CLI or MCP | runtime.py:938-1012 (methods); grep over cli.py/mcp/bin/scripts = no callers; server.py:26-48 tool list lacks them | PARTIAL |
| No artifact/document/knowledge-object primitive in godspeed_agent | searches listed in §3 Q3; schemas/*.json inventory | VERIFIED (absent) |
| NATS optional no-op drain; JSONL outbox canonical | agentic_capability_loop/publisher.py:7-15, 53-56, 80-84, 178-206; adapters.py:441-453 | VERIFIED |
| numpy+pandas hard imports on NavigationRuntime path; datasets/lightgbm scripts-only; sklearn dormant behind thresholds | runtime.py:9; cognitive_model.py:17, 365; ml.py:123-148, 287-311; scripts/settlement_datasets/run_v006_experiments.py:76; pyproject.toml:9-18 | VERIFIED |
| RuVector optional Node sidecar, off by default in Docker | ruvector_bridge.py:26-36; Dockerfile:11-13, 32-39; storage.py:289-302 | VERIFIED |
| GSA↔CK = shared alias vocab + one-way learning-proposal JSONL export, tests only | developmental_memory.py:88-89, 1159-1207; evidence_ingest.py:85-86; ck-mcp/src/agentic_capability_loop.rs:239-244; ck-adapter-filesystem/src/learning_proposals.rs | PARTIAL |
| CK = 20-crate Rust single-binary MCP service, SQLite+FTS5+filesystem artifacts | Cargo.toml:2-23; AGENTS.md:13; README.md:22, 44; ck-storage-sqlite/src/lib.rs:1233-1423 | VERIFIED |
| CK Document stable id `doc_<32hex>`; Artifact out-of-band entity | ck-core/src/entities/document.rs:12-44; artifact.rs:7-18 | VERIFIED |
| CK APIs: CLI serve/migrate/doctor/export-schema/rebuild-index; 9 MCP tools + aliases | ck-bin/src/main.rs:27-38; ck-mcp/src/lib.rs:123-134 | VERIFIED |
| CK emits canonical godspeed.context_bundle; legacy ContextPacketCreated dual-read; NoContextReason fail-closed | ck-mcp/src/lib.rs:60-63, 471, 554-567; cep_bundle.rs:31, 408, 528-533 | VERIFIED |
| ck-bin composes only filesystem + learning_proposals adapters; github/web/scheduler unwired | README.md:64 | VERIFIED (README invariant consistent with code layout) |
| Horizon = only real end-to-end CK consumer (subprocess JSON-RPC, closed outcomes, capability-only path) | src/adapters/context-kernel.ts:20-110, 152, 240-330; src/capabilities/context.ts:41-77; src/config/types.ts:32, 87; src/runtime/create.ts:376; test/retrieval-debugger-teeth.test.ts:366-369 | VERIFIED |
| SEA-Forge production gate requires context_kernel-produced ContextPacketCreated for governed work | sea-rs crates/sea-forge-server/src/governed_work_ingress.rs:16-22, 54, 525-545; justfile:213-216 | VERIFIED (gate+tests; live stream not observed) |
| gauntlet: PostgreSQL persistence spine; settlements keyed (run, unit, verification); 14 record types; capability ledger | gauntlet-adapter-state-postgres/migrations/0001_initial.sql:9-19, 35-47, 61-71, 73-99, 152-171; gauntlet-domain/src/capability.rs:114-175 | VERIFIED |
| gauntlet settlement labels exactly PASS/FAIL/INCONCLUSIVE | gauntlet-domain/src/values.rs:334-336, 356-358; gauntlet-app/src/conformance/report.rs:180-182 | VERIFIED |
| gauntlet has no CK code; README diagram only | gauntlet/README.md:1224; rg totals (gauntlet 0 matches) | VERIFIED (absent) |
| CEP: 7 GodSpeed profile schemas + world-transition schema; canonical envelope required fields; authority disposition closed set | spec/profiles/GODSPEED-PROFILES-v1.md:38-48, 50-55; schemas/profiles/godspeed/ (8 files, wc -l 1,254); schemas/cep-semantic-envelope.schema.json:1-30 | VERIFIED |
| CEP spec self-contradiction: frontmatter says "Six ... profiles", table lists seven | GODSPEED-PROFILES-v1.md:7 vs :38-48 | VERIFIED (contradiction) |
| cep = spec/schemas/validator repo, no runtime record store; Python/Rust/TS validators share one conformance corpus | README.md:7-9; GODSPEED-PROFILES-v1.md:74-76; src/cep 2,741 py LOC | VERIFIED |

## 5. Absent / unverified

Absent (searched, not found):
- Artifact/document/knowledge-object types or persistence in godspeed_agent (Q3 searches listed in §3 Q3).
- Any CK client code in gauntlet, cognate, cognate-workbench (rg `context[-_]kern[ae]l` = 0 matches; only README diagram).
- NATS/torch/transformers as hard requirements in godspeed_agent (optional no-op / no matches).
- Any CLI/MCP exposure of the E9 emit or E10 memory seam methods in godspeed_agent.

Unverified / what would settle it:
- Whether a `context-kernal` binary is actually deployed and running for any Horizon or SEA-Forge environment on this machine (would need: process/service inspection or an operator question; in-repo evidence shows the Horizon adapter spawns it from config, and sea-rs justfile runs CK's own test suite, not a server).
- Whether the CK→SEA-Forge ContextPacketCreated stream flows in any live deployment (sea-rs gate code is production code, but all in-repo envelopes are test-synthesized).
- CK's "implemented" list (README.md:1167-1194) was spot-checked via crate structure, dispatch table, and schema, not by running the service (builds/tests out of scope for this read-only recon).
- godspeed_agent E10 `DevelopmentalMemory` producer is declared as `memory-ledger` (a different subsystem); whether a memory_ledger implementation exists elsewhere that actually emits E10 envelopes was not in scope (no memory_ledger repo in the inspected set; sea-rs convergence tests synthesize them).

## 6. Observations

- Duplication: the canonical-agent alias map (`context-kernel|context_kernel => context_kernel`, plus 8 more components) is repeated at least four times: godspeed_nav/developmental_memory.py:85-105, godspeed_nav/evidence_ingest.py:82-102, sea-rs governed_work_ingress.rs:47-58 (+governed_execution_boundary.rs:72), sxr proof_ingest.rs:79. Drift risk if a component is renamed.
- Dead/dormant path: `compute_representational_burden` (the math-spec continuous model) is test-only, while the shipped transition gate is the discrete phase model — two different formalizations of "representational distance" coexist, and docs/source-map.md markets the continuous one (docs/source-map.md:47-48).
- Naming inconsistency: CK's binary is spelled `context-kernal` while the product is "Context Kernel"; Horizon's own test asserts the misspelling must not leak into Horizon source (test/retrieval-debugger-teeth.test.ts:366-369) — an acknowledged wart.
- CEP internal mismatch: GODSPEED-PROFILES-v1.md frontmatter "Six ... envelope profiles" vs its seven-row table vs seven generated schemas; whatever a design step assumes ("seven profiles plus one record schema") should cite the schema directory, not the frontmatter.
- Two "developmental memory" concepts share one repo: the runtime JSONL ledgers under `.godspeed-harness/` and the project-handoff ledgers under `state/` plus `.agents/` — different schemas, different lifecycles, both called "memory" in docs (CURRENT_STATE.md:37-52 vs AGENTS.md:120-126).
- godspeed_agent's developmental memory gate is unusually strict for its integration level: the E9/E10 seams enforce exclusive producers, hash drift pins, variation-declared promotions, and idempotent replay, yet nothing in CLI/MCP/scripts invokes them — the most engineered surface is the least exposed one.
- Size asymmetry relevant to reuse: gauntlet is ~358k LOC (Rust+Postgres), CK ~21k (Rust+SQLite), godspeed_agent runtime ~7k Python (+ 48k of tests/scripts/eval assets), cep ~3k Python of validators around schemas. The artifact-native primitives (documents, artifacts, citations, bundles) already live in the smallest service, CK.
