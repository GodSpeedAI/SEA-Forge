# R5 — RealityTrace (sxr), SEA-Forge evidence bridge, GodSpeed-Agent

*Recon by a Haiku investigator, 2026-12-07, read-only. Saved verbatim-in-substance by the lead from the agent's hand-back (the agent could not write the file). Line anchors are the agent's; not re-read by the lead unless marked.*

## Vocabulary correction (contradicts the 12-04 design's glossary)

The verdict set "supported / contradicted / inconsistent / unresolved" is **not** RealityTrace's vocabulary.

- sxr observed classes (`CLASSES` in `revision.rs`): `confirmed`, `contradicted`, `observed_undeclared`, `declared_unobserved`, `insufficient`; the matrix adds `absent`.
- Basis values include `not_evaluable`, `below_minimum_support`, `structural_satisfied`, `structural_violated`, `policy_false`, `executor_only_evidence`, `evidence_source_silent`.
- `unresolved` appears only in the SEA-Forge crate (absent records reported as unresolved) and in the obligation settlement path.
- There is no `record_category` in sxr. The SEA-Forge crate has `record_category(kind)` with categories `expectation`, `decision`, `claim`, `enforcement`, `observation`, `settlement`.

## Data model

- Doctrine (README): expectation frozen before the action; observation captured independently; comparison yields match / discrepancy / unresolved; evidence and provenance attached. Expectations are revised as new versions (v2 governs later acts) and never rewrite evidence produced under the old one.
- Claim = agent assertion; evidence = tool output; provenance = what produced it.
- Observed representation: declared vs undeclared nodes and edges, with coverage and uncertainty fields. Uncertainty in `derive.rs` is only rejected and unverified counts.
- Expectation and comparison artifacts: frozen reference `{episode_ref, body}`, a comparison profile pinned by digest, `compare-mapping.v1` (key and expectation mapping), `world_ref` = `world:<name>@sha256:<hex>`.
- Thresholds (`sxr-core/threshold.rs`): minimum support counts; a confirmed residual needs ≥1 occurrence and evidence. Units and measurement criteria are declared per profile, not free-form.

## Ingest

| Source | Path | Notes |
| --- | --- | --- |
| `agent-event/v1` NDJSON | `--stdin-format agent-event-v1` | carries `payload_ref` only; rejects unknown fields. Cargo/libtest JSON parsers share the entry point |
| `godspeed.interaction_event` extensions | `sxr observed ingest` (`sxr-observed/ingest.rs`) | classified `observation.recorded` or `ingest.rejected`; producer named "Cognate" in an outbox comment |
| CEP `execution_trace` envelopes, `EvidenceRecorded` (E8), `ProofCompleted` (E7) | `sxr-core` `proof_ingest`, `evidence_emit` | |
| SEA-Forge `OperationalSettlement` (E6) | | |

- No Workbench, Claude Code or TokenEconomizer adapter found in sxr. *(Lead note: the 12-04 design says TokenEconomizer events reach RealityTrace "through the existing TE tap"; that tap may live in TokenEconomizer, not sxr. Unverified.)*
- `main.rs` commands: Repo, Semantic, Snapshot, Question, Threshold, Run, Plan, Contract, Verify, Evidence, Claim, Settlement, Ingest, Ledger, Query, Projections, Spool, Await, Doctor, Queue, Daemon, Delta, Diagnostic, Residual, Explain, Context, Observed (`ingest` / `derive` / `compare` / `propose` / `regression` / `capability-delta`). No `diagnose-and-propose`; `observed propose` is closest.
- Extensions passthrough: `--extensions` must be a JSON object and must not use the reserved `domainforge` key (`commands.rs` ~2827-2843). Lands under `meta/sections["extensions"]`.
- Storage: SQLite ledger (rusqlite, WAL). Hash chain `sxr-core/chain.rs` (sha256 `payload_hash`, `entry_hash`, `previous_entry_hash`). CAS store, writer flock, outbox, quarantine, generation files.

## Comparison, repeatability, baselines

- Core comparison: `observed compare` — expectation vs observed per episode.
- Revision (WP-18): held-out rule and a regression matrix across old and candidate worlds. `capability-delta`: `GAIN` / `NO_GAIN` against a control variant.
- Paired / A-B support lives in `~/projects/sxr/ablation/eval` (arms, governed, acquisition, attribution, v2 evidence_revision, integrity_check, a contract ablation) — Python study code, **not** a generic primitive in the Rust crates.

## Integrity — can the observed actor alter its observations or criteria?

- Hash-chained append-only ledger with startup tail-chain verification; `observed derive` fails `CHAIN_VERIFY_FAILED` on a broken chain. Canonical JSON + SHA-256 on envelopes; pinned profile and world digests.
- **Signatures not enforced.** `SignatureCheck` trait (`ingest.rs:120`) has only the `UnsignedOnly` default, recording events as unsigned/unverified. Comment says WP-33 "supplies a real implementation"; none found. Emitter-claimed signatures never count as verified.
- Criteria: compare profile pinned by digest; held-out episodes chosen by a frozen rule digest, not the proposer; reference frozen. Emitter identity recorded, not authenticated.
- **Gap:** an actor that controls its own emitted events can still write them (unsigned path). Integrity rests on the chain and pinned digests, not on emitter identity.

## Consumers

- sxr README: "Diagnosis happens downstream"; "consumers may reach different conclusions". No in-repo consumer of verdicts.
- **SEA-Forge does read back:** `sea-forge-authority/cep/obligation.rs` settles obligations from the RealityTrace ledger — threshold at position T, ledger head at window close, the discrimination run. **Contradicts** the 12-04 design's "nothing reads RealityTrace's verdicts back" (true for skills/tools/harness; false for obligation settlement).

## SEA-Forge crate `crates/sea-forge-realitytrace` (origin/main)

- Not a duplicate of sxr: an evidence bridge and consumer. Depends on `sxr-core` at a pinned git rev; emits `sea-forge.security-trace/v1` (`expectation_record`, `project`, `proof_completed`, `record_evidence`, `record_category`, `project_attempts`).
- ADR-012 ownership split: SEA-Forge owns authority and enforcement; RealityTrace owns expectation-vs-observation comparison; the auditor owns the verdict. Crate decides nothing, infers no missing evidence; only verdict string is `unresolved`.
- Dependents: `sea-forge-authority` (cep, obligation), `sea-forge-server` (schema registry), `deny.toml`.

## GodSpeed-Agent (`~/projects/godspeed_agent`, Python `godspeed_nav`)

- `developmental_events.py`: five E9 event types — `SettlementRecorded`, `CapabilityUpdated`, `RepetitionPlanned`, `LearningProposalCreated`, `CoherenceBreakDetected`. Required fields: `work_request_id`, `source_evidence_refs`, `developmental_decision`, `domain_model_ref`.
- `developmental_memory.py` (1207 lines) is the admission gate; append-only `developmental_events` ledger, idempotent `append_event_if_absent`. Promotion targets `active`, `repeated`, `metabolized`. I9 substance gate (`_evaluate_promotion`) rejects `CapabilityUpdated` unless cited `variation_evidence` resolves to real settlements for that capability. Observer identity validated as a string, not authenticated.
- Capability progression measurement: `settlement_score`, `metabolization_score` (`runtime.py` ~593-880; `reports.py`). Thresholds are a known confound and marked so in code.

## Lifecycle mapping (lead summary)

| Stage | RealityTrace / GS-Agent provides |
| --- | --- |
| Expectation | frozen expectation/reference, digest-pinned compare profile, world_ref |
| Execution | none (ingests only) |
| Observation | agent-event/v1, interaction_event, CEP E7/E8, SEA-Forge E6 ingest |
| Evaluation | `observed compare`, thresholds, regression matrix, capability-delta |
| Settlement | none itself; SEA-Forge obligation settlement reads the ledger |
| Repetition / development | ablation/eval (Python study code); GS-Agent E9 `RepetitionPlanned`, I9 variation gate |
