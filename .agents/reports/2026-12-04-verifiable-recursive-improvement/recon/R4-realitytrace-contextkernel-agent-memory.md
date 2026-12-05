# R4 Recon: RealityTrace, Context Kernel, GodSpeed-Agent, memory ledgers, and the existing developmental-memory substrate

- Generated: 2026-12-04 15:50 UTC (`date -u`)
- Mode: read-only. No checkout, edits, builds, or test runs. `git log`, `git branch`, `gh issue view`, file reads, and counts only.
- Question: does existing code already provide the evidence and developmental-memory substrate, so that no new memory database or evidence store is needed?
- Classification legend: **Declared** (docs or spec only) / **Implemented** (code exists, read) / **Integrated** (a real caller or consumer exists outside tests) / **Empirically demonstrated** (on-disk data or counts observed) / **Inferred** / **Unknown**.
- Counts come from read-only SQLite and JSON reads. No record contents are copied here.

## 0. Bottom line

1. **Most of the requirement list already has a representation, but it is split across stores and not unified.** RealityTrace (sxr) holds declared questions and thresholds (frozen before observation), observations, residuals, diagnostic hypotheses, and settlements. Its agent-event channel is live on this machine. GodSpeed-Agent holds horizon reviews (with rejected candidates), settlements, capability lifecycle, and failure fields. The TokenEconomizer (TE) ledger holds per-session token usage.
2. **Three requirements have no representation at all:** transfer conditions, rollback of decisions or candidates, and BillingReservation or budget escrow. "Intervention" exists only as sxr's diagnostic hypothesis and repair-proposal path, not as a GodSpeed-Agent concept.
3. **Capability demotion is computed, not recorded.** `brittle` is derived from thresholds; `retired` has no runtime writer. The developmental-memory seam (E9/E10) is written and tested but has no production caller in the CLI.
4. **Context Kernel emits evidence-bearing context packets (citations, completeness, omissions, content hash), but does not persist packets.** It has no packet table.
5. **"Agent Machine" is not found as a term** in issue #135 or in the named repos. The only hit is a row label in a SEA-Forge spec. The closest real artifact is the TE RealityTrace tap installed under `~/.agents`.
6. **Redundancy is real:** at least six agent-event or trace stores, three "settlement" concepts, and a duplicated sxr source checkout. See §7.
7. **Caveats:** no tests were run anywhere. Counts are not deduplicated across repos, and many sxr ledgers look like fixtures (see §5.3).

## 1. Prior recon: verification

| Prior claim | Status now | Evidence |
|---|---|---|
| sxr pinned at `42f38ca`, 7 crates, no recursion or agent execution | **Partly stale.** sxr main is now `e314487` (2026-11-27, "consolidate approved GodSpeed vocabulary (#21)"). Crate list and "no agent execution" still hold. | `git -C ~/projects/sxr log -1`; `sxr-cli/src/agent_event.rs` (no execution path) |
| `agent-event/v1` ingest exists | **Confirmed and merged to main.** Commits `b616335` (feat, PR #13, agent-event-v1 ingest) and `90eff85` (PR #14, "json" spelling). | `git log -- sxr-cli/src/agent_event.rs` |
| sea-rs `CORROBORATED_FIELDS` gate | Not re-read in this pass. Taken from prior report. | prior `realitytrace-sxr-contract.md` §7b |
| Context Kernel: "no artifact/document primitive" (GSA side) | Confirmed for GSA (Q3, prior). CK has `artifacts` table and `ck-artifacts` crate, which are a file store, not a knowledge-object model. | `Context_Kernel/crates/ck-storage-sqlite/src/lib.rs:1344` (artifacts table); `crates/ck-artifacts/src/lib.rs` |
| GSA E9/E10 developmental memory written and tested, not wired to production | **Confirmed.** No change found. | prior report Q2 |
| Prior report tooling note: `rg` silently missed hits in sea-rs | Not re-tested. Counts here used `grep -r` / Python. | prior report §10 |

## 2. RealityTrace (sxr, `~/projects/sxr`, main `e314487`)

### 2.1 Crates and surfaces
- Workspace: `sxr-core`, `sxr-ledger`, `sxr-git`, `sxr-df`, `sxr-verify`, `sxr-observed`, `sxr-cli` (`Cargo.toml:2-10`). Also `ablation/`, `contracts/`, `schemas/`, `proof/`, `docs/` (outside the workspace).
- Binary `realitytrace` with subcommands including `ledger verify|export|history`, `query evidence`, `projections`, `run begin`, `plan`, `verify run`, `evidence create --derive`, `question declare`, `threshold`, `delta`, `residual`, `diagnostic enumerate|settle|propose|status` (`sxr-cli/src/main.rs:38-114`, `:479-520`; prior §2a).
- Storage: SQLite per enrolled repo at `$XDG_DATA_HOME/sxr/repos/<repo_id>/ledger.db` (STRICT, WAL), hash-chained `LedgerRow` (`sxr-core/src/types.rs:73`; `sxr-ledger/src/schema.rs:13`). Prior §1.
- Corruption quarantine: `sxr-ledger/src/quarantine.rs:1-7` ("§11.3a corruption recovery"). This is integrity recovery, not decision rollback.

### 2.2 Expectation versus observation (discrepancy analysis)
- **Declared expectation, frozen before observation.** `question.declared` and `threshold.declared` are ledger records (prior §1; ADR-005 "threshold declared at sync time, strictly before any observation (AC-SETTLEMENT-001)"). Implemented.
- **Observation.** `observation.recorded` built by `observation_sections` (`sxr-cli/src/commands.rs:2717`). Implemented.
- **Residual classifier.** `classify_declared` (`sxr-cli/src/projections.rs:2001`) emits `declared_unobserved` (info), `settled_with_debt` (warning), and `observed_undeclared` via anti-join (`projections.rs:1955-1971`). Implemented.
- **Settlement with debt.** `SettlementStatus::SettledWithDebt` (`sxr-core/src/types.rs:257`); `commands.rs:1436`. Implemented.
- **Caveat.** `declared_unobserved` is "the honest default" and never enters the diagnostic loop (`commands.rs:1829` doc). Residual kinds are the comparison outcome; there is no `match`/`mismatch` enum in sxr-core (prior R8 notes `grep` for those returns zero).
- **Journey scoring (match/mismatch/undefined) is in TE, not sxr.** `~/.agents/tooling/te-integration/rt/journeys.py` (module docstring lines 1-5) declares journey questions via `te-agents rt sea-sync` and scores sessions. sxr has only the `journey_check` event kind (4 references in `sxr-cli/src`; no scoring logic found). Classification: Implemented in TE, Integrated via the tap (§4.1).
- **Binding of expected and observed outcomes (GSA side).** `godspeed_nav/evidence_ingest.py:432-450` recomputes `expected_sha256` and `observed_sha256` from carried values and rejects a stale difference (I10 probe detection). Implemented; this is the strongest in-code expectation-vs-observation binding outside sxr.

### 2.3 Provenance and integrity
- Hash chain: `entry_hash` over canonical JSON of the row; `payload_hash = sha256(payload)` (prior §1a-c). Implemented.
- Not signatures. Actor identity is limited to `created_by` strings and `writer_identity_ref` host/pid (prior §6 point 3, "absent"). Implemented; identity is weak.
- Single writer via `flock` on `repos/<repo_id>/writer.lock`. Implemented.

### 2.4 Diagnostic attribution loop (failure attribution and intervention proposals)
- Subcommands `diagnostic enumerate|settle|propose|status` (`main.rs:479-520`); implementations `diagnostic_enumerate` (`commands.rs:2062`), `diagnostic_settle` (`:2286`, requires four §12.5a conditions, else exit 3), `diagnostic_propose` (`:2407`; locus `declared_model` yields `model_revision_proposal`, others `repair_proposal`, `:2472`), `diagnostic_status` (`:2525`). Implemented.
- Tests exist: `sxr-cli/tests/slice3.rs`, `slice4.rs`, `slice5.rs` (names only; not run).
- Docs claim a "9-locus Diagnostic Attribution Loop" (`docs/index.md:25`). Declared. Locus enumeration is in code; the count of nine was not verified.
- Empirically: 18 `diagnostic.hypothesis`, 2 `residual.computed`, 1 `debt.recorded` across all 557 local ledgers (see §5). Thinly exercised.

### 2.5 Evidence record schema and consumers
- `Evidence` (`sxr-core/src/types.rs:207`), `EvidenceRow` (`:280`), `EvidenceDirection` `Supports|Contradicts|Unknown` (`sxr-core/src/threshold.rs:7-10`). Implemented.
- `delta`, `residual`, and projections (`sxr-cli/src/projections.rs`, FTS5 tables rebuilt from the ledger). Implemented.
- Consumers:
  - SEA-Forge: `sea-forge-server/src/realitytrace_source.rs` (CLI read-back) and `sea-forge-realitytrace/src/lib.rs` (library). Integrated (prior §7). `CORROBORATED_FIELDS` gate at `sea-forge-authority/src/cep.rs:1356-1421`. Prior.
  - Horizon: `~/projects/Horizon/src/adapters/realitytrace-economics.ts` runs read-only `realitytrace` commands (`repo list`, `ledger verify`, `ledger export`, `projections export --canonical-json`; lines 5-8, 36). Integrated, read-only.
  - TE tap: the hook writes agent-event records (§4).

### 2.6 Negative results, rollback, and transfer in sxr
- **Rejected hypotheses:** no enum. `grep -rn "rejected\|refuted" sxr-core/src/types.rs` returns zero. Hypotheses that are not settled are not visibly recorded as rejected. Inferred; not fully checked.
- **Rollback:** no decision or candidate rollback. `grep` for rollback-like symbols in sxr-core returns none. Quarantine is integrity recovery (§2.1). Classification: Absent.
- **Transfer:** `ablation/` is an empirical harness "across multiple revisions of language models and autonomous agents" (`docs/subsystems/ablation.md:8`). Not in the Cargo workspace. Declared; not run; not inspected in detail.

### 2.7 Tests
- Test source exists (`sxr-cli/tests/agent_event.rs`: 12 tests incl. `reingest_is_a_noop`, `raw_transcript_text_is_never_accepted`, `builder_and_non_builder_events_never_share_a_run`, `ledger_verifies_after_agent_ingest`, `replay_is_byte_identical_across_fresh_homes`; prior §10 for others). **No test was run.** Classification for any test-based claim: Declared-by-source only.

## 3. Context Kernel (`~/projects/Context_Kernel`, main `53471ff`)

### 3.1 What exists
- Workspace of ~15 crates including `ck-core` (ports and entities), `ck-app`, `ck-mcp`, `ck-storage-sqlite`, `ck-artifacts`, `ck-search-fts`, `ck-ranker`, `ck-auth`, `ck-scheduler`, `ck-observability`. Implemented.
- README "Current status" (`README.md:1165-1205`): **Implemented** list includes SQLite, MCP over stdio and SSE, bearer auth, FTS5, BM25, trust and freshness signals, session memory, filesystem artifact storage, retention GC. **Known limits**: OpenTelemetry and metrics backend not wired, PDF ingestion not implemented, vector search for small corpora only.
- Context packets: `ContextRequirement` → `ContextResolution` (`ck-app/src/context.rs:69`, `:179`); `RetrievalOmission` (`:146`).

### 3.2 Evidence-bearing context assembly and citations
- `Citation { citation_id, source, content, fetched_at, truncated }` (`ck-mcp/src/agentic_capability_loop.rs:191-199`). Implemented.
- `ContextPacketCreatedPayload` carries `domain_model_hash`, `world_ref`, `retrieval_completeness`, `omissions`, `context_packet_id`, `context_requirement_id`, `work_request_id`, `corpus_id`, `citations`, `authority_decision_id` (`:202-215`). Implemented.
- Integrity: CEP `integrity.content_hash = sha256:<hex>` over canonical JSON (`ck-mcp/src/cep_bundle.rs:154-164`); bundle refuses incomplete packets (`cep_bundle.rs:789`) and self-contradicting packets (`:805`). Implemented.
- **Packets are not persisted.** No packet or bundle table in `ck-storage-sqlite` (tables listed at `lib.rs:1233-1383`: sources, corpora, documents, chunks, artifacts, sessions, session_events, refresh_jobs). Packet persistence symbols appear only in `ck-mcp`. Inferred from grep; citations exist only in emitted envelopes.
- Session memory exists (`session_events` table; `SessionMemoryPort`, `ck-core/src/ports/session_memory.rs:7`). Implemented.

### 3.3 Consumers
- GSA: no imports; relations are shared producer id `context-kernel` (`godspeed_nav/developmental_memory.py:88-89`), and a one-way JSONL export of learning proposals that CK's `AclContextAgent` reads (`developmental_memory.py:1159-1207`). Called from tests only (prior §3 Q5). Classification: Implemented; Integrated only in tests.
- sea-rs `justfile:213-216` runs CK tests (prior). Test-only.
- `ContextPacketCreated` appears in GSA only as inbound test envelopes (prior Q5).
- Conclusion: CK is a retrieval and citation producer with no production consumer of its packets that carries them to a ledger.

## 4. TokenEconomizer (TE) and the RealityTrace tap (owner's global install)

### 4.1 The tap (live on this machine)
- Hook entries in `~/.claude/settings.json` call `/usr/bin/python3 -I -S /home/sprime01/.agents/lib/te-rt/tap.py --runtime claude` (three hook entries; lines 49, 131, 160). Implemented and installed (classification: Integrated on this host).
- Source of truth for the tap, drainer, and journey scoring: `~/.agents/tooling/te-integration/rt/{tap.py,drain.py,rtcore.py,journeys.py}` and `te-agents`. The installed copy is at `~/.agents/lib/te-rt/` (not inspected in this pass; Unknown whether it matches source).
- Design (ADR-005, `~/.agents/state/build/adr/ADR-005-realitytrace-integration.md`): gate on `.sea/interaction/` in the repo; `agent-event-v1` ingest into sxr; `run` = one agent session; verifier `agent-tap/<runtime>`; case and unit ids from env, else `unknown` (never invented); journey clauses become sxr questions, thresholds declared before observation.
- Build report B7 (`~/.agents/state/build/reports/B7-tap-drain.md`): 24 tests reported passing, real sxr binary used; latency p50 14 ms, budget 50 ms. Self-reported by the build agent; not re-run here.
- Known issue from B7 (line 34): the real `~/.cargo/bin/realitytrace` was outdated; needed sxr `6c37573+`. Not re-checked.

### 4.2 Resource-expenditure data
- **TE per-session ledgers:** `~/.agents/state/te/repos/<repo>/claude/ledger.jsonl`, 15 repo ledgers, **141 session rows**. Of these, 63 carry token fields (`input_tokens`, `output_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`, `effective_tokens`, `model`, `priced_by`, `requests`). `priced_by`: `model` 62, `fallback` 1. Empirically demonstrated (counts). Keys include `folded_at`, `turns`, `aborts`, `injected_chars`, `untool_applied`, `overhead`.
- **sxr agent-event observations:** across 557 local ledgers (`~/.local/share/sxr/repos/*/ledger.db`), **48,595** `observation.recorded` rows carry `extensions.agent_event`. Empirically demonstrated (counts, read-only).
  - Runtimes: `claude` 37,943; `codex` 10,652.
  - Sources: `owner_output` 47,369; `hook` 1,128; `te_file` 98.
  - Kinds: `usage` 34,346; `tool_post` 12,753; `stop` 1,061; `tool_fail` 231; `te_overhead` 79; `session_end` 67; `session_start` 39; `te_injection` 19.
  - Token quality: `EXACT` 34,346 (all `usage`); `UNAVAILABLE` 14,151; `DERIVED` 79; `ESTIMATED` 19.
  - Token sums over 34,425 records with a `tokens` object (fields `input`, `output`, `cache_read`, `cache_write`): input ≈ 12.7 M, output ≈ 27.1 M, cache_read ≈ 5.76 B, cache_write ≈ 118 M.
  - Schema of `agent_event` (sxr-cli/src/agent_event.rs:104-115, 214-233, 283-320): required `event_id` (64 hex), `ts`, `observed_at`, `case_id` (opaque, max 200), `unit_id`, `te_session_id`, `role` (`user|benchmark|builder`), `token_quality`, `owner`, `tokens` (null or exactly four non-negative integers), `exit_code`; optional `arm`, `attributed_input_tokens`, `payload_ref`. Unknown fields refused.
- **Caveats on those sums:** not deduplicated across repos or sessions; not checked for double counting between `usage` and `te_overhead`; `UNAVAILABLE` rows are excluded from token sums but are counted. Treat as an upper bound for analysis, not as billing.
- **Compute and time:** readiness runs (below) record `duration_ms`. sxr does not record wall-clock or compute per run in the sampled schema. Unknown for agent compute.
- **Cost in dollars:** TE `priced_by` implies a price model; no cost-in-dollar field found in sxr or GSA. `cost_usd` has zero hits in GSA. Classification: Absent for money.

### 4.3 Caveat on sxr ledger counts
- Many of the 557 ledgers hold exactly 15 rows with six record kinds (for example, `repo.enrolled`, `question.declared`, `run.started`), which looks like test or fixture repos. The large totals likely come from a small number of repos. Not decomposed in this pass; re-run per repo before reporting volumes.

## 5. GodSpeed-Agent (`~/projects/godspeed_agent`, main `ff8230e`)

### 5.1 Developmental navigation and developmental memory
- `NavigationRuntime` (`godspeed_nav/runtime.py:25-26`): start_direction → `review_horizon` (potential, possibility, affordance; payment and policy) → `record_settlement` → self-critique. Implemented.
- Local storage: append-only JSONL `LedgerStore` (`godspeed_nav/storage.py:35-44`) under `.godspeed-harness/ledgers/`. Implemented.
- Ledgers written: `desired_directions`, `horizons`, `representational_states`, `representational_transitions`, `affordance_paths`, `affordances`, `possibilities`, `potentials`, `payments`, `settlements`, `trajectories`, `repetition_schedules`, `capabilities`, `horizon_reviews`, `critique_findings`, `execution_evidence` (prior Q2; `runtime.py:751-767`). Implemented.
- Canonical E9/E10 developmental events: five types (`SettlementRecorded`, `CapabilityUpdated`, `RepetitionPlanned`, `LearningProposalCreated`, `CoherenceBreakDetected`) with causality (`caused_by`) and a fail-closed write gate (`godspeed_nav/developmental_memory.py:294-474`), stored in ledger `developmental_events`. Implemented. Written and tested (`tests/test_convergence_t09_*`, `t10_*`, `t11_*`, `t12_*`).
- Production wiring: the E9/E10 seam methods (`emit_developmental_event`, `request_capability_promotion`, `get_developmental_memory`, `review_horizon_with_memory`, `rank_candidates_with_memory`, etc.) are `NavigationRuntime` methods with no caller in `godspeed_nav/cli.py` (prior Q2). Classification: Implemented; **not Integrated outside tests**.
- `search_developmental_memory` (RuVector sidecar via Node) is wired in CLI and MCP (prior Q2, `cli.py:178-182`; `server.py:140-144`). Optional dependency.

### 5.2 Capability promotion and demotion
- Lifecycle is computed: `infer_capability_lifecycle` (`godspeed_nav/schemas.py:15-40`) returns `retired` if flagged, `latent` if zero settlements, `active` at one, `repeated` at two, `brittle` if stability < 0.6 or metabolization < 0.5, `metabolized` at ≥ 0.75. Implemented, pure function.
- Allowed states: `latent|active|repeated|metabolized|brittle|retired` (`developmental_memory.py:592`).
- **Promotion gate (I9):** `active` requires at least one successful recorded settlement; `Capability.from_settlements` applies the 2×0.7 bar (prior Q2, `schemas.py:219-234`). Implemented.
- **Demotion:** no recorded demotion event. `brittle` is recomputed each time; there is no history of having been active. Classification: Implemented as a derived view; **Absent as a recorded transition**.
- **Retirement:** `retired=True` appears once (`grep -rn "retired=True" godspeed_nav tests` → 1, test or fixture). No runtime writer. Classification: Declared.

### 5.3 Settlements, payments, and expenditure
- Settlement schema (`schemas/settlement.schema.json`): `affordance_id`, `before_state`, `after_state`, `payment_actual`, `score`, `status`, `evidence`. Implemented; this is the before/after pair for each affordance.
- `payment_actual` is a **manual CLI input** (`godspeed_nav/cli.py:88`, `:160`, `:269`: `--payment` required JSON). No measurement source found. Classification: Implemented as declared input; **not measured**.
- Payment schema (`schemas/payment.schema.json`): `affordance_id`, `dimensions` (free object), `burden`, `capacity_norm`, `spendability`. Dimensions are unconstrained.
- Predicted versus actual totals: `cognitive_model.py:384-426` (`payment_predicted_total`, `payment_actual_total`). Implemented; this is a calibration of predicted cost against manual actual cost.
- `ml.py` heuristic predictive adapter (`:43-69`): `success_probability`, `rationale: local_heuristic_prediction`. Implemented; a prediction exists but is not recorded as an expectation that is later compared (see §6).

### 5.4 Trajectories, repetition, and critique
- Trajectories: `update_trajectory` and `detect_circular_motion` (`runtime.py:22`, `:484-494`; `godspeed_nav/trajectory.py`). Implemented; repetition schedules are written (`repetition_schedules` ledger).
- Critique findings: `self_critique` writes `critique_findings` (`runtime.py:540`). Implemented.
- **Negative results:** `review_horizon` writes a `horizon_reviews` record that includes `rejected_candidates` with reasons such as `missing_pathway` and `unaffordable` (`runtime.py:98-143`, `:221`, `:226`; `cognitive_model.py:303-358`). Implemented and persisted. Count on disk not checked.
- Failure fields: `prior_failures` = settlement references whose status is not success (`developmental_memory.py:923`); `recovery_history` is an optional input (`:696-741`). Implemented.

### 5.5 Intervention, rollback, transfer
- "Intervention": **no symbol** in godspeed_nav (zero hits). Closest: affordances and representational transitions (`review_representational_transition`, `metrics.py:212-282`). Absent as a named concept.
- Rollback: zero hits for rollback, revert, undo, supersede, compensate. Absent.
- Transfer: zero hits for transfer. Absent.
- Continuous representational burden (`compute_representational_burden`, `cognitive_model.py:86-124`) is used only by tests (prior Q1). Implemented, not integrated.

### 5.6 Status and tests
- `CURRENT_STATE.md` and `state/*.jsonl` (`milestones`, `lessons`, `missing`, `decisions`, `current_state.json`) are project-management memory, not runtime developmental memory (prior Q2). Classification: Declared and maintained by hand.
- `godspeed-readiness/docs/evidence-inventory.md:34-36` classifies `test_convergence_t11_whole_loop.py` as **synthetic** and `tests/e2e/test_settlement_roundtrip.py` as the only real-service test, which skips when services are absent. Classification: Declared by the evidence inventory; not re-verified.
- 43 test modules in `tests/`. Not run.

## 6. Requirement map

| # | Requirement | Existing representation (best match) | Classification | Evidence |
|---|---|---|---|---|
| 1 | Prior expectations vs observed consequences | sxr `question.declared`/`threshold.declared` (frozen first) + `observation.recorded` + residuals; GSA `EvidenceRecorded` digest binding; TE journey scoring | Implemented; Integrated (sxr to Horizon/SEA-Forge; TE via tap) | `sxr-cli/src/projections.rs:1955-2052`; `godspeed_nav/evidence_ingest.py:432-450`; `te-integration/rt/journeys.py:1-5`; ADR-005 |
| 2 | Verification evidence | sxr `evidence.created` (69), `run.finished` (69); readiness `evidence/runs` (411 manifests, per-criterion outcomes, `log_sha256`, `duration_ms`) | Empirically demonstrated (counts); Integrated (readiness) | `godspeed-readiness/evidence/runs/*/manifest.json`; sxr ledgers |
| 3 | Operational trajectories | sxr `observation.recorded` (agent-event sessions, 48,595); GSA `trajectories` + circular-motion detector | Empirically demonstrated (sxr counts); Implemented (GSA) | §4.2; `runtime.py:484-494` |
| 3b | Experimental trajectories | sxr `ablation/` harness (not run); GSA offline settlement-dataset scripts (`scripts/settlement_datasets/`) | Declared (ablation); Implemented but offline (GSA) | `sxr/docs/subsystems/ablation.md:8`; prior Q4 |
| 4 | Intervention hypotheses | sxr `diagnostic.hypothesis` (18), `diagnostic enumerate/settle/propose` | Implemented; Empirically thin (18 hypotheses, 0 settled counted) | `sxr-cli/src/main.rs:479-520`; `commands.rs:2062-2472` |
| 4b | Intervention (GodSpeed sense) | none named; affordances/transitions are nearest | Absent | `grep intervention` = 0 in godspeed_nav |
| 5 | Accepted candidates | GSA `affordances`, `settlements` (accepted path); sxr `plan.created` (3,093) | Implemented; Empirically demonstrated (sxr counts) | `runtime.py:158`; §4.2 |
| 5b | **Rejected candidates (negative results)** | GSA `horizon_reviews.rejected_candidates` with reasons | Implemented (persisted) | `runtime.py:98-143, 221, 226`; `cognitive_model.py:318-358` |
| 5c | Rejected hypotheses in sxr | none | Absent / Inferred | `grep rejected\|refuted sxr-core/src/types.rs` = 0 |
| 6 | Failure attribution | sxr 9-locus diagnostic loop (declared count of nine, unverified); GSA `prior_failures` | Implemented; thinly exercised | `commands.rs:2062-2525`; `developmental_memory.py:923` |
| 7 | Actual resource expenditure (tokens) | sxr `agent_event.tokens` (EXACT for 34,346 usage events); TE `ledger.jsonl` (141 session rows, token fields in 63) | Empirically demonstrated (counts; not deduplicated) | §4.2 |
| 7b | Compute and wall-clock time | readiness `duration_ms` (409 runs); GSA none; sxr none | Implemented (readiness only) | `godspeed-readiness/evidence/runs/*/manifest.json` |
| 7c | Money / budget / escrow | GSA `payment_actual` (manual CLI); TE `priced_by`; `BillingReservation` declared in issue #135 only | Declared (BillingReservation); Absent (escrow, money) | issue #135 body; `grep BillingReservation ~/projects` = 0 outside graft/.tmp |
| 8 | Transfer conditions | sxr ablation harness (not run) | Declared; Absent in GSA | `grep transfer godspeed_nav` = 0 |
| 9 | Capability promotion | GSA lifecycle `active` (I9 gate), E9 `CapabilityUpdated`, `request_capability_promotion` | Implemented; Integrated only in tests (E9/E10 seam) | `schemas.py:15-40, 219-234`; `developmental_memory.py:294-474` |
| 9b | Capability demotion | `brittle` derived from thresholds; no recorded demotion | Implemented as derived; Absent as event | `schemas.py:30-35` |
| 9c | Retirement | `retired` flag input; one `retired=True` occurrence | Declared | §5.2 |
| 10 | Rollback evidence | none for decisions or candidates. sxr quarantine = integrity recovery. AML Postgres transactions are DB-level only. | Absent (decision rollback) | `sxr-ledger/src/quarantine.rs:1-7`; `hassos-.../*.py` `db.rollback()` (DB transaction only) |
| 11 | Unresolved discrepancies | sxr residuals `declared_unobserved`, `settled_with_debt`, `attribution_status: undiagnosed`; readiness `invalidated-runs.yaml`, `docs/release-blockers.md` | Implemented; Empirically demonstrated (1 `debt.recorded`, 2 residuals) | `projections.rs:2043-2052`; `commands.rs:1829`; readiness `state/invalidated-runs.yaml` |
| 12 | Developmental memory (general) | GSA `developmental_events` (E9/E10) and JSONL ledgers; AML `memory.items` (lifecycle) | Implemented; E9/E10 not production-wired | §5.1 |
| 13 | Context and citations | CK `Citation`, `ContextPacketCreated`, CEP `content_hash` | Implemented (emitted, not persisted) | §3.2 |

## 7. Redundant and duplicated stores

| Concept | Duplicates (evidence) | Note |
|---|---|---|
| Agent-event / session telemetry | sxr `observation.recorded` (48,595 agent rows); TE `~/.agents/state/te/repos/*/claude/ledger.jsonl` (141 rows); AML `event_log.agent_events` (`agent_memory_ledger/rootfs/usr/share/agent_memory_ledger/agent_memory/001_event_log.sql:13-24`); CK `session_events` (`crates/ck-storage-sqlite/src/lib.rs:1366`); SEA-Forge `.sea-forge/events.jsonl` (`sea-forge-trace/src/lib.rs:247`) | Five stores with overlapping session data. TE and sxr both carry token usage for the same sessions (not verified for overlap). |
| Settlement | GSA `settlements` ledger and E9 `SettlementRecorded`; sxr `settlement.registered` (64) and `SettlementStatus`; SEA-Forge `TraceKind::SettlementRecorded` (`sea-forge-trace/src/lib.rs:223`, case-runner) | Same name, three meanings. Map before reuse. |
| Append-only hash-chained evidence | sxr `ledger.db` per repo; SEA-Forge integrity ledger (`sea-forge-ledger/src/types.rs:195, 1783`); GSA JSONL ledgers; readiness `manifest.json` | Four evidence chains with different hash schemes. Persistence of the SEA-Forge ledger was not traced. |
| Evidence writer | `sea-forge-evidence/src/lib.rs:46` JsonlEvidenceWriter vs `sxr` EvidenceRow | Two evidence formats in sea-rs and sxr. |
| Semantic memory | GSA RuVector index (derived from ledger, `storage.py:289-364`) | Derived index; not a second source of truth. |
| World reference grammar | DomainForge `world.rs`; sxr-core `world_ref.rs`; SEA-Forge recompute (prior §6 point 1) | Sanctioned duplication; prior report. |
| sxr source copies | `~/.agents/state/src/realitytrace` (git checkout at `4d154b1`, 2026-10-30) vs `~/projects/sxr` (`sxr-cli/src`: 4 differing files by `diff -rq`) | Stale duplicate; also `~/.agents/state/src/realitytrace-target` build tree. |
| TE source copies | `~/.agents/tokeneconomizer` vs `~/.agents/state/build/src/TokenEconomizer` | Two trees; the tap is under `~/.agents/tooling/te-integration`. |
| Project memory | GSA `state/*.jsonl` and `CURRENT_STATE.md`; `~/.agents/state/build/*` reports; readiness `evidence/REPORT.md` | Hand-maintained status, not runtime evidence. |

## 8. The "portable Agent Machine environment"

- **Search results:**
  - `gh issue view 135 --repo GodSpeedAI/SEA-Forge` returns "Spec: GodSpeed Agent-Native Computing Environment Convergence" (OPEN, created and updated 2026-12-03). The body covers Horizon `/desk`, Cognate Workbench `/workbench`, SEA-Forge server, seven prebuilt Rust CLIs (`sea-forge`, `sea-forge-server`, `sxr`, `swe-seed`, `domainforge`, lazily fetched `context-kernel`), Cell security profiles (Hardened Gateway Cell; Rootless Single-User Dev Cell), a `pg0` replacement with SQLite, and `BillingReservation` budget escrow. Declared (issue).
  - Literal "Agent Machine": not found in `~/projects/godspeed`, `gs-term`, `godspeed-readiness`, `jetson-lab`, `godspeed-growth`, or sea-rs docs or reports. The only hit in ~/projects is a row label, `P23 Agent Task | agent-task | agent machine`, in `sea-rs/.agents/specs/frontend/sea-forge-workbench-frontend-architecture-component-contract-v0.1.md:2565`. **Unknown** whether this is the intended term.
- **Closest real substrate:** the owner's global TE install plus RealityTrace tap (`~/.agents/tooling/te-integration`, `~/.agents/lib/te-rt`, hooks in `~/.claude/settings.json`), the `sxr` binary, and `~/.local/share/sxr`. Classification: Implemented and Integrated on this host. The B5 installer report (`reports/B5-portable.md`) describes a portable bootstrap with a lock file and rollback-by-backup for the TE tree (patches 0001-0003, `te.lock`). Self-reported.
- **Minimal substrate for the question asked:** sxr (ledger, questions, observations, residuals, diagnostics) + GSA settlement and horizon-review ledgers + TE token ledger. No new store is needed for the 11 requirements, except rollback and transfer, which are absent.
- **Status:** no end-to-end run of `te-agents install` or Cell bootstrap was performed here.

## 9. Gaps that would require new code

These are the only requirement gaps with no representation found:
1. Decision and candidate **rollback evidence** (no record that a decision was reverted, or why).
2. **Transfer conditions** (no record of the conditions under which a capability was expected to transfer).
3. **Recorded demotion and retirement events** (only derived lifecycle states exist).
4. **Money or budget escrow** (`BillingReservation` declared, not implemented; `payment_actual` is manual).
5. A **single expectation record with a stored prediction** that is later compared (the GSA heuristic prediction is not persisted as an expectation; sxr expectations are questions, not predictions).

Everything else maps to an existing representation, but split across stores (§7).

## 10. Unknowns and checks not done

- No tests run in any repo. All "tests" claims are source-level.
- sea-forge `ledger` persistence path not traced (only in-memory types and append API seen).
- `~/.agents/lib/te-rt/` (the installed tap) not compared with source.
- sxr ledger volumes not decomposed by repo; likely fixture-heavy (§4.3).
- Duplicate counting between TE and sxr token usage not checked.
- GSA `reports` and `developmental_memory` lifecycle transitions were read from code, not exercised.
- `godspeed-readiness` `metrics.json` (46 files) and `samples.jsonl` (39 files) exist; schema not decoded in this pass.
- Prior `rg`-over-sea-rs negatives (prior report §10) were not re-tested; this pass used `grep -r` or Python.
- `BillingReservation` zero-hit search excluded `graft` and `.tmp` directories.
