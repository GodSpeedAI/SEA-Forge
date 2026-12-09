# R8 recon: Context Kernel, SWE_SEED, and cross-repo vocabulary sweep

Date: 2026-12-07 (UTC). Method: `git fetch --all --prune` on every repo in scope (fetch only, no checkout, reset, pull, commit, push, or stash). All reads are from `origin/main` via `git show` and `git grep`. Citations are `repo:path:line` on origin/main unless marked otherwise.

## 1. Repo state

| Repo | origin/main head | Date | Local state | Notes |
|---|---|---|---|---|
| Context_Kernel | 53471ff8 `docs(domain): consolidate approved GodSpeed vocabulary (#14)` | 2026-11-27 | local main == origin/main | 45 commits since 2026-10-01 |
| SWE_SEED | 737f0b34 `docs(egm): add README contracts ... (#15)` | 2026-11-16 | local main is 1 ahead, 0 behind (commit 2c5903f, 2026-11-20, `docs(domain): consolidate approved GodSpeed vocabulary`, unpushed) | 22 commits since 2026-10-01 on origin/main |

Branches and worktrees:

- Context_Kernel `origin/docs/godspeed-vocabulary` (2026-11-20): 1 commit not on origin/main, diff 2 files, +34 lines. Same subject as main's #14. Inference: likely superseded by the squash-merge #14. Not verified line by line.
- Context_Kernel worktree `~/projects/gsr-heads/context-kernel` at detached 36bd8c8. That is a pinned head, not origin/main, and was not read (per brief rule 2).
- SWE_SEED worktree `~/projects/gsr-heads/swe-seed` at detached 232e02d. Same treatment.
- SWE_SEED has no remote branches beyond main.

Sweep repo origin/main heads (all fetched, rc=0): cognate 8b00d6d3 (2026-12-06), cognate-workbench 6a0eab1 (2026-12-05), Horizon 3394453 (2026-12-05), sea-rs 77fdd9ce (2026-12-07), sxr 1151d0b (2026-11-30), gauntlet 82f4a5d (2026-12-05), cep d6d3b96 (2026-11-27), domainforge 5e77c68 (2026-12-01), Context_Kernel 53471ff (2026-11-27), godspeed_agent ff8230e (2026-11-27).

---

## 2. Context Kernel (ck-core, ck-app, ck-mcp, ck-memory)

### 2.1 Identity and role (from docs and code)

Context Kernel is a Rust ports-and-adapters MCP service (`crates/README.md`, `crates/ck-app/src/context.rs:3`). It answers "what portion of the represented world is made available" for a bounded demand. Its own doc comments say it does not decide authority: `ContextAccess` is "data-access only ... NOT an action-authorization verdict" (`crates/ck-app/src/context.rs:114-117`), and `ContextRequirement.risk_classification` is "informational; authority classification belongs to SEA-Forge" (`context.rs:95-96`). `docs/agentic_loop_boundaries.md:39-67` says "Context is bounded relevance with provenance."

Crates on origin/main: ck-adapter-filesystem, ck-adapter-github, ck-adapter-web, ck-app, ck-artifacts, ck-auth, ck-bin, ck-config, ck-core, ck-embeddings, ck-mcp, ck-memory, ck-observability, ck-ranker, ck-scheduler, ck-search-fts, ck-storage-sqlite, ck-transport-sse, ck-transport-stdio, ck-vector.

### 2.2 Capability inventory

| Capability | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Typed context demand (`ContextRequirement`) | implemented | `crates/ck-app/src/context.rs:69` (fields: `world_ref`, `purpose`, `query`, `mode`, `required_concepts`, `corpora`, `constraints`, `freshness`, `max_results`, `budget`, `expected_refs`, `risk_classification`, `trace`); `docs/concepts.md:92-94` | `crates/ck-mcp/tests/context_pipeline.rs` | `world_ref` must match `world:<name>@sha256:<64hex>` (`crates/ck-core/src/types/context.rs:1-3`). Wire form `ContextRequiredPayload` at `crates/ck-mcp/src/agentic_capability_loop.rs:86`. |
| Context access (data-access only) | implemented | `ContextAccess` `crates/ck-app/src/context.rs:120`: `Accessible`, `Inaccessible{corpus_id, reason}`, `RequiresScope{corpus_id}` | `crates/ck-mcp/tests/acl_context_agent.rs` | Explicitly not action authority. Scope claim required for private corpora (POL-ACL-002, `agentic_capability_loop.rs:109-112`). |
| Retrieval completeness | implemented | `RetrievalCompleteness {Complete, Partial, None}` `crates/ck-core/src/types/context.rs:18`; projected in `crates/ck-mcp/src/cep_bundle.rs` (19 refs) | `crates/ck-mcp/tests/context_bundle_conformance.rs`, `context_pipeline.rs` | Doc rule: only `Complete` may read as "everything matched is here" (`types/context.rs:12-15`). |
| No-context reasons | implemented | `NoContextReason` `crates/ck-core/src/types/context.rs:29`: corpus_root_unconfigured, corpus_not_found, no_matching_content, corpus_unavailable, scope_unresolved, corpus_excluded, budget_exhausted, stale_content | `context_pipeline.rs` | Doc rule: "Zero-citation outcomes MUST NOT silently settle as successful" (`types/context.rs:25-27`). |
| Omissions | implemented | `RetrievalOmission {code, detail}` `crates/ck-app/src/context.rs:146`; `required_concepts` absent becomes an omission, "never silently dropped" (`context.rs:81-83`) | `context_pipeline.rs` | Projected to CEP `omissions` at the boundary. |
| Context resolution (bounded observer view) | implemented | `ContextResolution` `crates/ck-app/src/context.rs:179` (results, access, completeness, omissions, no_context_reason, budget, corpora) | `crates/ck-app/src/lib.rs` tests | "what was made available (never everything that exists)" (`context.rs:177`). |
| Budget usage | implemented | `BudgetUsage` `crates/ck-app/src/context.rs:168` (requested vs consumed results and tokens, `more_available`) | same | |
| Citations | implemented | `Citation {citation_id, source, content, fetched_at, truncated}` `crates/ck-mcp/src/agentic_capability_loop.rs:191` | `acl_context_agent.rs`, `context_bundle_conformance.rs` | No content digest field in the struct (checked the five fields). Provenance is `source` + `fetched_at` + `truncated`. |
| Context packet (wire event) | implemented | `ContextPacketCreatedPayload` `agentic_capability_loop.rs:202` (`retrieval_completeness`, `omissions`, `citations`, `authority_decision_id: Option`, `authority_reference: Option`); `context_packet_envelope` in `crates/ck-mcp/src/README.md:19` | `e2e_world_loop.rs`, `context_bundle_conformance.rs` | This is the nearest existing record of what context was made available. It is created at retrieval time and is not a record of what was placed in a model prompt. |
| Acquisition outcome | implemented | `ContextAcquisitionResult` `agentic_capability_loop.rs:251`; `outcome(required)` (~line 260): "only `cited` is a successful acquisition" (frozen E3 naming) | `acl_context_agent.rs` | Multi-state outcome, distinct from SWE_SEED's binary `OperationalOutcome`. |
| ACL context agent (loop-facing `context_required` tool) | implemented | `AclContextAgent` `agentic_capability_loop.rs:239`; attached in `crates/ck-bin/src/main.rs:128-135` | `crates/ck-mcp/tests/acl_context_agent.rs`, `crates/ck-bin/tests/cli.rs` | Binary entry `context-kernel` (`ck-bin/src/main.rs:25`). |
| Provenance chain on envelopes | implemented | `agentic_capability_loop.rs:515` (causal-parent prefix), `:639` (`"provenance": {origin, chain}`) | `crates/ck-mcp/src/lib.rs:810` | Envelope-level causal chain. Not a per-item provenance record. |
| CEP `godspeed.context_bundle` projection | implemented | `crates/ck-mcp/src/cep_bundle.rs` (provenance_sources, `provenance_refs`, `"provenance":[...]` at ~298-303) | `crates/ck-mcp/tests/context_bundle_conformance.rs` | CEP owns the profile (`cep:schemas/profiles/godspeed/context_bundle.v1.schema.json`). |
| Session memory (persistence and recall) | implemented | `SessionMemoryPort` `crates/ck-core/src/ports/session_memory.rs:7`; `StoreContextRequest` `crates/ck-app/src/lib.rs:185`, `RecallContextRequest` `lib.rs:322`; impl in `crates/ck-storage-sqlite/src/lib.rs` | `ck-app` lib tests | This is session context retention, not developmental memory. |
| Retention policy | implemented | `SessionRetentionPolicy` `crates/ck-memory/src/lib.rs:17`; `EventRetentionClass` (lib.rs:2); `MemoryRecallScope` (lib.rs:41) | not located in this pass | |
| Context effects (retrieval calibration) | partial (implemented in CK, no producer found) | `ContextEffectKind` `crates/ck-app/src/context_effect.rs:24` (7 kinds); `ContextEffect` `:56` (evidence_ref REQUIRED, self-reports rejected per module doc at lines 5-6); `ContextEffectStore` `:200` (append-only JSONL, idempotent); demotion weights 0.20 and 0.10 (`:45-51`) | `crates/ck-mcp/tests/context_calibration.rs`, `crates/ck-app/src/README.md` | Only settlement-backed effects may be ingested. No producer of `ContextEffect` found in any other repo (grep: 0 code hits in godspeed_agent, cognate, cognate-workbench, gauntlet, sxr, Horizon; 1 hit each in sea-rs and Horizon, both in docs/reports). See section 2.5. |
| Learning proposals ingestion | implemented | `LearningProposalsAdapter` `crates/ck-adapter-filesystem/src/learning_proposals.rs:11`; `AclContextAgent.learning_proposals_ledger` `agentic_capability_loop.rs:242-244` (GodSpeed-Agent JSONL ledger) | `crates/ck-adapter-filesystem/tests/learning_proposals.rs` | Ledger source is GodSpeed-Agent. Producer not verified in this pass. |
| Context receipt (record of what was shown to a model) | **not found** | grep for `shown`, `delivered`, `presented`, `injected`, `sent_to_model`, `prompt_context` in `crates/` and `docs/`: 0 code hits. `receipt` appears in 1 file across crates+docs. | n/a | Nothing in CK records model-prompt consumption. |

### 2.3 Lifecycle mapping (CK)

| Stage | What CK provides | Status |
|---|---|---|
| Intention / expected outcome | `ContextRequirement.purpose`, `expected_refs` (`context.rs:75, 93-94`) | partial: caller-supplied, not validated against an outcome |
| Governing context (authority, scope, constraints) | `SourceConstraints`, `exclusions`, `ScopeUnresolved` (`types/context.rs:41`), `is_private`/`scope_claim` | partial: access only; authority explicitly deferred to SEA-Forge |
| Authorized execution | none (by design, `context.rs:114-117`) | none |
| Observation of actual effects | `ContextResolution` and `omissions` (what was made available) | implemented as retrieval observation; no observation of model use |
| Evaluation against explicit criteria | `ContextEffect` (settlement-backed) | partial: implemented in CK, no producer found |
| Settlement / explicit inconclusive | `NoContextReason` and `RetrievalCompleteness::None` give explicit absence; no settlement type | partial: absence is explicit, but settlement belongs to CEP and SEA-Forge |
| Presentation in a UI surface | none found | none |
| Continuation from resulting state | `SessionMemoryPort` recall (`RecallContextRequest`) | partial |

### 2.4 Interfaces and consumers

| Consumer | Evidence (origin/main) | Classification |
|---|---|---|
| **SEA-Forge (sea-rs)** | `crates/sea-forge-server/src/governed_work_ingress.rs:18-19` requires a `ContextPacketCreated` envelope to be "genuinely produced by `context_kernel`" and correlated to the same `work_request_id`; `:54` producer-name normalization; `:92` `CrossWiredContextPacket` error. Tests: `crates/sea-forge-server/tests/convergence_t04_governed_ingress.rs`, `convergence_t11_whole_loop.rs`, `convergence_t12_variation.rs`. Last touched 2026-10-22. | **Live consumer of the packet envelope.** The strongest real consumer. |
| **SWE_SEED** | `crates/swe-seed-core/src/federation/context_client.rs:434` `ContextKernelClient`; `:484` `from_env()` (env `SWE_SEED_CONTEXT_KERNEL_URL` or `SWE_SEED_CONTEXT_KERNEL_BIN`); `:538` `spawn()`. Re-export at `federation/mod.rs:35`. | **Disconnected in production.** No non-test constructor call sites in `crates/swe-seed/src` or `crates/swe-seed-core/src`. Used only by tests: `crates/swe-seed-core/tests/context_kernel_client.rs`, `convergence_t02_context_slice.rs`, `context_bundle_adjudication.rs`. Federation master switch is off by default (`federation/flags.rs:80-98`). |
| **GodSpeed-Agent** | Code hits only in tests (`tests/test_convergence_t11_whole_loop.py`, `test_convergence_t12_variation.py`, `test_convergence_t10_developmental_memory_feedback.py`) and name normalization `godspeed_nav/developmental_memory.py:88`, `godspeed_nav/evidence_ingest.py:85` (`"context-kernel" -> "context_kernel"`). README `:1845` says CK and GodSpeed-Agent "solve different memory problems" (described-only). | **Test-only consumer.** Not a runtime client in the code grep. |
| **CEP** | Owns the `godspeed.context_bundle` profile (`schemas/profiles/godspeed/context_bundle.v1.schema.json`, plus valid and invalid fixtures). CK emits to it via `ck-mcp/src/cep_bundle.rs`. | Contract owner. CK is the producer. |
| Workbench (cognate-workbench) | 0 hits. | No consumer found. |
| Horizon | 0 code hits on the targeted pattern (the 92-file count was docs, reports, and evidence). An earlier broad-pattern match in `src/ui/surface2/reducer.ts` did not reproduce under the narrower grep. | No consumer found. |
| Cognate, sxr, gauntlet, domainforge | 2 to 9 hits each, all in docs, status files, or unrelated pattern matches. | No consumer found. |

Who consumes Context Kernel, in one line: SEA-Forge consumes the packet envelope at governed ingress. SWE_SEED has a client that nothing in production calls. GodSpeed-Agent uses it only in tests. Workbench and Horizon do not consume it in code.

### 2.5 Status classification (CK)

- **implemented**: ContextRequirement, ContextAccess, RetrievalCompleteness, NoContextReason, omissions, ContextResolution, citations, the packet envelope, the ACL agent, the CEP profile projection, session memory.
- **partial**: session retention policy (`ck-memory`, lookup not completed); learning-proposal ingestion (producer not verified); intention and expected-outcome fields (caller-supplied only).
- **disconnected**: ContextEffect calibration. Implemented and tested (`context_calibration.rs`) but no producer or ingest path exists in any other repo. The GodSpeed settlement loop does not appear to write `ContextEffect` records.
- **not found**: context receipt (what was shown to a model). This matters for SLP Context Receipts, see section 6.
- **described-only**: "Context Kernel and GodSpeed-Agent solve different memory problems" (README `:1845`), and the claim that CK feeds Horizon and Workbench (README `:1350`, not verified in code).

Inference: the Context Kernel Rust crates are live and have tests. The calibration and developmental-memory story is mostly designed and tested in isolation, not wired end to end.

### 2.6 Glossary (CK `GLOSSARY.md`, "Context Kernel retrieval")

Defined terms: Context Need, Context Packet, Reference Citation, Context Access, Session Context, Retrieval Completeness. CK's glossary has no `inconclusive` term (0 hits in CK code and docs). Its explicit "unresolved" state is `ContextAccess::RequiresScope` (`context.rs:128-130`), described as "an explicit unresolved condition".

---

## 3. SWE_SEED (work qualification, proofs, proposals, seed spec)

### 3.1 Identity and status

SWE_SEED is a Rust workspace (`crates/swe-seed-core`, `crates/swe-seed`) plus Python tests and a spec: `SWE_SEED_SPEC_v0.2.0.md`, `HARNESS_SPEC.md`, `FABRICATOR_SPEC_v0.1.0.md`, `architecture.md`. It is live on origin/main: the CLI has command modules for federation, learning, skill, seed, gate, gateway, hooks, eval, doctor, trace, provenance, and context (`crates/swe-seed/src/*.rs`). Last origin/main commit 2026-11-16. Local main has one unpushed docs commit.

Status: live (CLI and core), with the federation plane off by default. Not obsolete on the evidence, but roughly three weeks stale relative to the other sweep repos.

### 3.2 Capability inventory

| Capability | Status | Anchors (origin/main) | Tests | Notes |
|---|---|---|---|---|
| Work qualification (the ownership map's name) | partial, under a different name | Term `qualif` appears in 1 file repo-wide; the glossary at `.agent-harness/memory/glossary.md` (30 lines) does not define it. Closest code: `WorkRequestContract` `crates/swe-seed-core/src/federation/work_ingress.rs:18` (T03 "spendable work contract accepted at the ingress"). | `crates/swe-seed-core/tests/convergence_t03_work_ingress.rs` | Inference: the ownership map's "work qualification" corresponds to this ingress contract. The term does not appear in the code. |
| Governed submission (frozen E4 inputs) | implemented | `GovernedSubmission` `crates/swe-seed-core/src/federation/governed_submission.rs:95`; `ProofContract` `:84` | `crates/swe-seed-core/tests/convergence_t01_envelope.rs` | Comment at `:80-82`: the proof contract is "deliberately its own type ... distinct facts" from route settlement criteria. |
| Proof records and disposition | implemented | `ProofRecord` `crates/swe-seed-core/src/eval/proof.rs:10`; `ProofDisposition {Required, Optional, SkippedWithReason}` `crates/swe-seed-core/src/contracts/harness.rs:58`; `DeclaredProof` `crates/swe-seed-core/src/eval/declared_proof.rs:22`; `FabricatorProofRecord` `crates/swe-seed-core/src/fabricator/artifacts.rs:866` | `crates/swe-seed-core/src/eval/README.md` lists tests; `crates/swe-seed/tests/` | `ProofRecord` has 13 call sites. |
| Operational settlement | implemented | `OperationalOutcome {Accepted, Rejected}` `crates/swe-seed-core/src/federation/operational_settlement.rs:206`; `OperationalSettlementFacts` `:219` | `convergence_t*` tests | Doc (`:202-204`): "NOT a proof verdict, NOT a developmental settlement". Consuming it cannot promote anything (I6/I7). |
| Authority verdict consumption | implemented | `AuthorityVerdict {Allow, Deny, Escalate}` `crates/swe-seed-core/src/federation/flags.rs:143`; `GateOutcome` `:151` | federation tests | Verdict is carried by a consumed `AuthorityChecked` envelope, so authority stays with SEA-Forge. |
| Federation master switch | implemented, off by default | `FederationConfig` `federation/flags.rs:80`; `standalone()` `:96-98`; `is_standalone()` `:132` | `federation_cli` | `enabled=false` forces every plane local or off. |
| Federation CLI | implemented | `crates/swe-seed/src/federation_cli.rs:7`: `Status`, `Keygen`, `Sign` (ProofCompleted envelope), `Verify` | `crates/swe-seed/tests/` | |
| Context client to Context Kernel | **disconnected** | `ContextKernelClient` `crates/swe-seed-core/src/federation/context_client.rs:434` | `context_kernel_client.rs`, `convergence_t02_context_slice.rs`, `context_bundle_adjudication.rs` | No production constructor call site. See section 2.4. |
| Context bundle adjudication | implemented, test-only in practice | `federation/context_bundle.rs`, `federation/context_client.rs` | `context_bundle_adjudication.rs` (13 refs) | Depends on the disconnected client. |
| Learning candidate promotion gate | implemented | `PromotionOutcome {Allow{into}, Block{reason}}` `crates/swe-seed-core/src/learning/candidate.rs:59`; `can_promote_candidate` `:67` (requires non-empty claim, evidence, and regression case id when required) | `crates/swe-seed-core/tests/learning_loop.rs`; `crates/swe-seed/tests/learning_cli.rs` | Called from `crates/swe-seed/src/learning_cli.rs:185`. |
| Learning CLI | implemented | `crates/swe-seed/src/learning_cli.rs`, `Promote` subcommand (line 13-14: "Promote a LearningRecord into a SkillProposal or RegressionCase") | `learning_cli.rs`, `cr_review_learning_cli.rs` | Last touched 2026-07-28. |
| Gated skill proposal | partial | `SkillProposal` `crates/swe-seed-core/src/learning/proposal.rs:14`. Module doc: "no proposal without a rollback" (lines 1-3). Fields: evals, rollout_plan, rollback_plan. | `learning_loop.rs` | 24 references. Inference: the production path from `learning_cli Promote` to a validated `SkillProposal` was not traced to a constructor. |
| Skill scan gate and waivers | implemented | `skill_cli` `Scan`, `Approve` (waive a finding), `List` (`crates/swe-seed/src/skill_cli.rs:7-25`); `security/skillspector.rs`, `security/gate.rs`, `security/exceptions.rs` | not traced | Waivers are the "approve" path. |
| Seed spec and artifact status | implemented | `SeedArtifactStatus {Draft, Candidate, Active, Deprecated, ...}` `crates/swe-seed-core/src/seed/mod.rs:46`; `ProjectSeed` `seed/project_seed.rs:9`; `SeedPackageManifest` `seed/manifest.rs:14`; spec `SWE_SEED_SPEC_v0.2.0.md`; `docs/concepts.md:23` | `crates/swe-seed-core/tests/baml_parity.rs` | |
| Proof disposition and command map | implemented (docs) | `docs/dev-harness/references/proof-command-map.md`; default proof command `just ci` (glossary line 24) | | |
| Trace and provenance | implemented | `crates/swe-seed-core/src/trace/` (lifecycle, record, schema), `provenance/` (hash, record, verify) | `crates/swe-seed/src/trace_cli.rs`, `provenance_cli.rs` | Not traced further. |

### 3.3 Lifecycle mapping (SWE_SEED)

| Stage | SWE_SEED provides | Status |
|---|---|---|
| Intention | `WorkRequestContract` at ingress (`work_ingress.rs:18`) | implemented |
| Governing context | `context/` modules, `ContextKernelClient` (disconnected) | partial |
| Authorized execution | `GovernedSubmission` plus `AuthorityVerdict` from SEA-Forge (`flags.rs:143`) | implemented, depends on SEA-Forge envelopes |
| Observation | `trace/`, `ProofRecord` | implemented |
| Evaluation against explicit criteria | `ProofContract`, `ProofDisposition` | implemented |
| Settlement or explicit inconclusive | `OperationalOutcome {Accepted, Rejected}` (`operational_settlement.rs:206`). There is no inconclusive state. | partial |
| Presentation | CLI only (`crates/swe-seed/src/*_cli.rs`). No UI surface found. | none |
| Continuation | learning candidate, then `can_promote_candidate`, then `SkillProposal` | partial (gated, not presented) |

### 3.4 Outcome vocabulary (SWE_SEED)

- `OperationalOutcome`: two values, Accepted and Rejected. Operational only.
- `ProofDisposition`: Required, Optional, SkippedWithReason.
- `AuthorityVerdict`: Allow, Deny, Escalate.
- `GateOutcome`: `flags.rs:151`, not read.
- `PromotionOutcome`: Allow and Block.
- `ContextClientError`, `ContextPacket`, `adjudicate_context_response`: context adjudication.

No `inconclusive` or `unresolved` value appears in the SWE_SEED outcome enums. Inference: SWE_SEED represents an unsettled proof as a non-accepted or skipped state, not as a separate inconclusive value.

---

## 4. Cross-repo vocabulary sweep

Method: `git grep -I -i -c -E <term> origin/main` per repo, excluding lockfiles. Counts are raw grep lines, which overstate prose because they include generated JSON, evidence logs, and `validation/reconstructions/` copies in cognate and cognate-workbench. "f" is files, "l" is matching lines. Declaration sweep: `(struct|enum|trait|interface|type|class|def|record) <Name>` patterns.

### 4.1 Totals per term (all 10 repos)

| Term | Total files | Total lines | Heaviest repos (lines) |
|---|---|---|---|
| expectation | ~966 | ~3,645 | Horizon (2112), sea-rs (743), sxr (346) |
| hypothesis | ~244 | ~1,257 | sea-rs (536), sxr (307), gauntlet (224) |
| experiment | ~916 | ~3,266 | sxr (1754), godspeed_agent (632), sea-rs (302) |
| acceptance criteria / acceptance_criteria | ~150 | ~443 | Horizon (98), cognate-workbench (61), cognate (52) |
| criteria | ~1,700 | ~8,717 | sea-rs (7485), gauntlet (212), Horizon (269) |
| settle / settlement | ~6,000+ | ~87,913 | sea-rs (40162), godspeed_agent (19230), gauntlet (14163) |
| outcome | ~4,500 | ~23,724 | sea-rs (9662), gauntlet (4797), Horizon (2624) |
| verdict | ~3,100 | ~10,791 | sea-rs (6589), gauntlet (1885), Horizon (1108) |
| observation | ~6,300 | ~28,472 | sea-rs (14778), gauntlet (6263), sxr (3287) |
| measurement | ~180 | ~939 | gauntlet (234), Horizon (141), sea-rs (397) |
| baseline | ~3,800 | ~8,970 | godspeed_agent (2357), gauntlet (2377), sea-rs (3020) |
| trajectory | ~1,100 | ~2,882 | sea-rs (1227), godspeed_agent (672), cognate (351) |
| inconclusive / unresolved | ~3,000 | ~1,741 + ~8,117 (see split) | inconclusive: gauntlet (1582). unresolved: sea-rs (2345), sxr (3025), godspeed_agent (1684) |
| residue | ~120 | ~676 | sea-rs (520), gauntlet (59) |
| promotion | ~1,000 | ~3,284 | sea-rs (1658), gauntlet (1141), godspeed_agent (223) |

Context Kernel and SWE_SEED are not in the sweep table, but their hits are reported in sections 2 and 3. The per-repo line counts for the Context Kernel and godspeed_agent rows: expectation 12/108, hypothesis 4/60, experiment 4/632, acceptance criteria 11/73, criteria 14/338, settle 228/19230, outcome 173/3173, verdict 59/303, observation 23/1288, measurement 4/37, baseline 49/2357, trajectory 93/672, inconclusive 0/12, unresolved 48/1684, residue 15/18, promotion 2/223.

### 4.2 Term table: definitions, users, and conflicts

Definition column: the repo and path that declares the type or spec for the term. "prose only" means no declaration was found by the declaration sweep.

| Term | Defining repo:path | Other repos using it | Conflicting meanings |
|---|---|---|---|
| expectation | Horizon `.sea/interaction/interaction-model.sea:239` (`enum ExpectationModality`); test `Horizon/test/expectation-settlement.test.ts`. cognate `validation/reconstructions/deepseek-harness/tests/drivers/types.ts:31` (`Expectations`, reconstruction copy). | Horizon (dominant), sea-rs (743 lines, mostly `.agents` evidence and `sea-forge-realitytrace/src/lib.rs`), sxr (346), gauntlet (181), godspeed_agent (108), cognate (83), cep (25), domainforge (22), Context_Kernel (12, `expected_refs`) | Horizon "expectation" is a modality (what the user expects). Lifecycle "expected outcome" and CK `expected_refs` are artifact references. Not the same object. |
| hypothesis | **none** (declaration sweep empty). Prose in cognate `cognitive.ts`, sea-rs `models/adlc-odi-case@0.1.0.sea`, sxr-cli `projections.rs` (59), gauntlet `diagnosis.rs` (19). | sea-rs, sxr, gauntlet, Horizon (mostly `.agents/reports`) | No shared type. Used as prose in every repo that touches it. |
| experiment | Horizon `.sea/interaction/research-artifacts.sea:11` (`enum ExperimentOutcome`). godspeed_agent `godspeed_nav/config.py:52` (`class ExperimentSettings`). cognate-workbench `src/capabilities/cognitive.ts` imports `ExperimentRound` (defining file not traced). | sxr (1754 lines, mostly `ablation/runs/*/matrix.json`), godspeed_agent (632), sea-rs (302), gauntlet (207), cognate (93), cognate-workbench (93), Horizon (174), domainforge (7), cep (0) | Horizon `ExperimentOutcome` versus godspeed_agent `ExperimentSettings` versus sxr "ablation" (no `experiment` type). Three different objects under one word. |
| acceptance criteria | No single definition. Closest typed objects: `SettlementCriteria` (see criteria). Prose in gauntlet `.agents/agents/contract-guardian.agent.md`, cognate-workbench `.sea/interaction/interaction-model.sea`. | Horizon (98), sea-rs (79), cognate-workbench (61), cognate (52), gauntlet (38), domainforge (26) | Prose term. Used interchangeably with "criteria" and "done conditions" (SWE_SEED glossary line 15, "done conditions"). |
| criteria | sea-rs `crates/sea-forge-planner/src/criteria.rs` (planner criteria, 104 hits); sea-rs `crates/sea-forge-authority/src/cep.rs:69` (`SettlementCriteria`); gauntlet `crates/gauntlet-domain/src/reference.rs:303` (`SettlementCriteria`); sea-rs `EntryCriteriaMode` (plan file, not src). | sea-rs (7485 lines), gauntlet (212), Horizon (269), cognate (170), cognate-workbench (136), cep (23), domainforge (45), sxr (25), Context_Kernel (14), godspeed_agent (338), SWE_SEED (proof-contract `criterion` at `governed_submission.rs:86`) | **Two `SettlementCriteria` types** (sea-rs and gauntlet) with the same name in different repos. SWE_SEED deliberately keeps `ProofContract.criterion` distinct from route settlement criteria (`governed_submission.rs:80-82`, "frozen E4"). |
| settle / settlement | cep `spec/CEP-0007-settlement-model.md` (spec, 379 hits). sea-rs `crates/sea-forge-authority/src/cep.rs:2196` (`SettlementReceipt`), `:2513` (`SettlementOutcome`), `:3672` (`SettlementGate`), `:3735` (`SettlementStatus`). gauntlet `crates/gauntlet-app/src/settle/mod.rs:274-633` (`SettleRequest`, `SettlementOutcome`, `SettlementService`) and `crates/gauntlet-domain/src/settlement.rs:35` (`SettlementRecord`). | sea-rs (40162 lines), godspeed_agent (19230, `SettlementPublisher` at `agentic_capability_loop/publisher.py:38`), gauntlet (14163), sxr (4868, `SettlementCmds` at `sxr-cli/src/main.rs:542`), cognate (1598, `OutboxSettlement`), cognate-workbench (1807, `SettlementCondition` at `src/cognitive/case.ts:41`), Horizon (3807), cep (1796), domainforge (254), Context_Kernel (228, as "settlement/evidence artifact" in `context_effect.rs:1-5`), SWE_SEED (`OperationalOutcome` at `operational_settlement.rs:206`, explicitly "NOT a developmental settlement") | **Heavy overload.** `SettlementOutcome` is defined in sea-rs `cep.rs:2513` and gauntlet `settle/mod.rs:296`. `SettlementCriteria` appears in two repos (see above). SWE_SEED uses "settlement" for a two-valued operational verdict. CEP uses it for an evidence model. CK uses it to mean any evidence artifact. Comparing these is a real collision risk for SLP. |
| outcome | No shared type. Typed uses: sea-rs `crates/sea-forge-authority/src/improvement.rs:254` (`enum Outcome`) and `crates/sea-forge-case-runner/src/promotion.rs:236` (`enum Outcome`), gauntlet `crates/gauntlet-app/src/control/diagnosis.rs:472` (`DiagnosisOutcome`), cognate-workbench `src/aggregateContainment.ts:39` (`ContainmentOutcome`), sxr `ablation/eval/v2/decision.py:74` (`ParseOutcome`), Context_Kernel `crates/ck-mcp/src/agentic_capability_loop.rs:276` (`EnsureOutcome`), `ContextAcquisitionResult::outcome` (`cited`), SWE_SEED `OperationalOutcome` `operational_settlement.rs:206`. | sea-rs (9662), gauntlet (4797), godspeed_agent (3173), Horizon (2624), cognate (1365), cognate-workbench (975), sxr (668), domainforge (203), cep (84), Context_Kernel (173), SWE_SEED (via above) | **Two `Outcome` enums in one repo** (sea-rs, two crates). "outcome" means success or failure in SWE_SEED, "cited" in CK, a diagnosis in gauntlet, a containment label in cognate-workbench. |
| verdict | No shared type. Typed uses: SWE_SEED `AuthorityVerdict {Allow, Deny, Escalate}` `crates/swe-seed-core/src/federation/flags.rs:143`; cognate-workbench `src/agents/agentCoding.ts:97` (`interface AuthorityVerdict`), cognate `validation/reconstructions/deepseek-harness/cognate/src/agents/agentCoding.ts:70` (reconstruction copy); sea-rs `crates/sea-forge-authority/src/lib.rs:49` (`GovernanceVerdict`); gauntlet `crates/gauntlet-app/src/baseline/harness.rs:153` (`HeldOutVerdict {passed: bool, detail}`). | sea-rs (6589, most in fixtures), gauntlet (1885, `improve_cmd.rs:96`), Horizon (1108), sxr (417, `ContinuityVerdict` at `docs/subsystems/sxr-git.md:48`), cognate-workbench (166), cognate (166), domainforge (74), godspeed_agent (303), cep (24) | **`AuthorityVerdict` name collision.** SWE_SEED's enum (3 values, consumed from SEA-Forge) and cognate/cognate-workbench's interface share a name. Shapes not compared in this pass. |
| observation | cep `spec/CEP-0001-ontology.md` (36 hits, the spec defining the term; the defining definition not read in depth). Typed uses: cognate-workbench `src/cognitive/criterion.ts:53` (`interface Observation`); sxr `ablation/eval/v2/channel.py:91` (`class Observation`); gauntlet `crates/gauntlet-domain/src/observation.rs:72` (`ObservationBundle`), `:41` (`ObservationFailure`); cognate `packages/realitytrace` (`ObservationDelivery`). | sea-rs (14778, mostly Go `apps/godspeed-casework-go` run_observation_*), gauntlet (6263), sxr (3287), godspeed_agent (1288), Horizon (1197), cognate (1001), cognate-workbench (394), cep (211), domainforge (30), Context_Kernel (23) | **Four `Observation` types** (cognate-workbench, sxr, gauntlet, cognate realitytrace) with different shapes. Lifecycle "observation of actual effects" is closest to gauntlet `ObservationBundle` and RealityTrace. |
| measurement | gauntlet `workbench/src/worker-folds.ts:894` (`interface PlacementMeasurement`). No other declaration. | sea-rs (397, `.agents/evidence/godspeed-bounded-judgment/decisions.yml`, `GODSPEED_JUDGMENT_PLANE_SPEC.yaml`), gauntlet (234), Horizon (141), cognate (41), sxr (26, ablation `eval/rescore`), cognate-workbench (28), domainforge (30), cep (1) | Mostly prose or evidence. No shared measurement schema found. |
| baseline | gauntlet `crates/gauntlet-app/src/baseline/profiles.rs:15` (`enum BaselineProfile {A, B, C, D}`) and `baseline/harness.rs:153`. cep `spec/CEP-0009-benchmark-model.md` (20 hits, benchmark baseline). | godspeed_agent (2357), gauntlet (2377), sea-rs (3020, mostly `.agents/CURRENT_STATUS.yaml` and gate logs), cognate (165), cognate-workbench (246), domainforge (221), Horizon (393), sxr (82, `ablation/harness/*.sh`), cep (60), Context_Kernel (49), SWE_SEED (not counted) | **Three meanings**: a named profile label (gauntlet enum), an experimental control (CEP-0009), and a shell-script corpus label (sxr). |
| trajectory | **prose only** (declaration sweep: no stable type). Spec and plan prose: sea-rs `.agents/specs/sea-forge-trusted-daemon-target-spec_v0.1.0.yml` (66), cognate `validation/.../cognate/src/ui/App.tsx` and `compatibility/phase0/sona/sona.test.ts` (sona trajectory), gauntlet `crates/gauntlet-app/tests/roles.rs` (19). | sea-rs (1227), godspeed_agent (672), cognate (351), gauntlet (196), Horizon (143), domainforge (95), Context_Kernel (93), cognate-workbench (84), sxr (21), cep (0) | No shared type. Meanings range from UI navigation (cognate App.tsx) to agent run history (cognate sona). |
| inconclusive | gauntlet `crates/gauntlet-app/src/compare/review.rs:1394` (`struct InconclusiveProbe`, test-only). No production type found. | gauntlet (1582, `control/diagnosis.rs` 37, `verify/authority.rs` 34), sea-rs (128, gate logs), Horizon (8), godspeed_agent (12, `docs/reflection-real-agent-pilot-report.md`), sxr (9), cognate (2), cep (0), domainforge (0), Context_Kernel (0), cognate-workbench (0) | Gauntlet uses it as a probe state. CK has no `inconclusive` value and expresses the same case as explicit absence (`NoContextReason`). SWE_SEED has no inconclusive value (section 3.4). |
| unresolved | cep `spec/CEP-0007-settlement-model.md` (14 hits) and `CEP-0003-state-model.md` (7). CK `crates/ck-app/src/context.rs:128-130`: `ContextAccess::RequiresScope` documented as "an explicit unresolved condition". | sxr (3025, `ablation/analysis/post-audit-v2/*.jsonl`), sea-rs (2345, mostly `.agents/CURRENT_STATUS.yaml` and fixtures), gauntlet (216), Horizon (309, `test/expectation-settlement.test.ts`), godspeed_agent (1684), cognate (235, `packages/agent-discovery/src/mcp.ts`), cognate-workbench (101), domainforge (96, mostly `APP014_UNRESOLVED_SPECIFIER` in `domainforge-core/src/application/diagnostic.rs:12`), cep (58) | CK and CEP use "unresolved" as a state. Gauntlet and sxr mostly use it as data. Not checked whether these are the same enum value. |
| residue | sea-rs `crates/sea-forge-core/src/residue.rs:15` (`struct ResidueCost`). Other uses: sea-rs `crates/sea-forge-authority/src/improvement.rs` (33 hits, improvement residue, not read), sea-rs `.agents/reports/2026-12-04-verifiable-recursive-improvement/design.md` (32). | sea-rs (520), gauntlet (59, `neatcode` skill `references/verbs/study.md`), domainforge (29, `neatcode` skill), Horizon (27, `neatcode` skill), cognate (5), cognate-workbench (3), godspeed_agent (18) | Mostly the neatcode skill's use of "residue". The sea-rs struct is the only declared type. Context_Kernel has 15 hits, none declaring the term. |
| promotion | gauntlet `crates/gauntlet-app/src/memory/promotion.rs:113` (`PromotionService`). sea-rs `crates/sea-forge-changeset/src/lib.rs:167` (`PromotionAuthorization`), `:175` (`Promotion`). sea-rs `crates/sea-forge-case-runner/src/promotion.rs:155` (`Promotion`), `:236` (`Outcome`). SWE_SEED `crates/swe-seed-core/src/learning/candidate.rs:59` (`PromotionOutcome`). cognate `src/cognitive/world.ts:97` (`PromotionRequest`). | sea-rs (1658), gauntlet (1141), godspeed_agent (223, "Capability Promotion" in `GLOSSARY.md:14`), domainforge (53, zenml render), Horizon (95), cognate (36), cognate-workbench (61), sxr (15), Context_Kernel (2, docs only) | **Four meanings**: changeset promotion (sea-rs), memory-entry promotion (gauntlet), learning-candidate promotion into a skill or regression case (SWE_SEED), and developmental "capability promotion" (godspeed_agent glossary). `PromotionRequest` is declared in both cognate and sea-rs `cell_episode.rs:99`. |

Count check on the "settle" row: the sea-rs `settle` total is 4280 files and 40162 lines, most of it `.agents` evidence and JSON. The typed hits are a small part.

### 4.3 Duplicate vocabulary (what this table says)

Terms defined in more than one repo with different shapes:

1. **Settlement** (cep, sea-rs, gauntlet, godspeed_agent, SWE_SEED, Context_Kernel). Two `SettlementOutcome` types (sea-rs, gauntlet). Two `SettlementCriteria` types (sea-rs, gauntlet). SWE_SEED's "operational settlement" is explicitly a different thing.
2. **Outcome** (sea-rs has two enums named `Outcome`; gauntlet, cognate-workbench, sxr, SWE_SEED, Context_Kernel each define their own).
3. **Observation** (cognate-workbench, sxr, gauntlet, cognate realitytrace).
4. **Promotion** (sea-rs has two `Promotion` structs; `PromotionRequest` in cognate and sea-rs; gauntlet `PromotionService`; SWE_SEED `PromotionOutcome`).
5. **AuthorityVerdict** (SWE_SEED enum versus cognate and cognate-workbench interface) and **GovernanceVerdict** (sea-rs). Context Kernel explicitly does not own authority verdicts.
6. **Experiment** (Horizon `ExperimentOutcome`, godspeed_agent `ExperimentSettings`, sxr ablation). No shared type.
7. **Baseline** (gauntlet profile, CEP-0009 benchmark control, sxr corpus label).

Terms with no declared type (prose only): hypothesis, trajectory, acceptance criteria, inconclusive (only a test-only struct in gauntlet). These are the strongest candidates for a shared vocabulary decision rather than duplication, because nothing implements them.

---

## 5. Things the prior designs claim about these repos

Prior designs read per brief: SLP `design_draft.md`, verifiable recursive improvement `design.md`, convergent referential interaction `design_draft.md`, artifact-native knowledge work `design.md`. Not read in full in this pass (only their existence was confirmed in the brief's paths). The claims below come from the code, the CK and SWE_SEED glossaries, and the ownership map at `~/projects/godspeed-growth/GLOSSARY-MAP.md`, which names CK as "Context Kernel retrieval" and SWE_SEED as "work qualification".

Confirmed by code:
- Context Kernel does not decide authority (`context.rs:114-117`, `agentic_capability_loop.rs:236`).
- Absence is explicit, never fabricated into context (`types/context.rs:25-27`, `context.rs:199-200`).
- Context effects require settlement-backed evidence, and self-reports are rejected (`context_effect.rs:5-6, 72-74`).
- SWE_SEED's operational outcome is not a proof verdict and cannot promote capability (`operational_settlement.rs:202-217`).
- SWE_SEED's proof contract is kept distinct from route settlement criteria (`governed_submission.rs:80-82`).
- Learning proposals require a rollback plan (`learning/proposal.rs:1-3`).

Contradicted or unsupported by code:
- The ownership map and the SLP design's "work qualification" label have no code term. The closest code is `WorkRequestContract` ingress (`work_ingress.rs:18`). Inference: the label is a design name for this ingress contract.
- The claim that Context Kernel is consumed by GodSpeed-Agent at runtime is not supported. The only code hits are tests and a name map (section 2.4).
- The claim that CK provides a record of what context was shown to a model (for SLP Context Receipts) is not supported. Nothing in CK records model consumption (section 2.2).
- The claim that SWE_SEED's context client feeds federation in production is not supported. The client has no production caller (section 2.4).
- CK README (around lines 914 and 1345-1356) describes "one canonical context service, several consumers" and an "intentionally narrow" boundary, with no named code consumer. This is described-only. No code hit in Horizon or Workbench supports a consumer relationship.

---

## 6. Implications for SLP Context Receipts (inference)

- A context receipt would have to be new. CK's closest objects are `ContextPacketCreatedPayload` (`agentic_capability_loop.rs:202`, retrieval-time, not prompt-time) and `ContextResolution` (`context.rs:179`, retrieval-time). Neither records prompt placement or model consumption.
- The packet's `authority_decision_id` and `authority_reference` (`agentic_capability_loop.rs:215-217`) are optional and echo SEA-Forge. They are the existing hooks for linking a context packet to an authority decision.
- Any receipt that uses the word "settlement" must pick one of the colliding meanings (section 4.3, item 1).
- A receipt's "outcome" must avoid the overloaded `Outcome` names (section 4.3, item 2).
- SWE_SEED's `ContextKernelClient` (`federation/context_client.rs:434`) is the only existing code path that adjudicates a context bundle against an envelope. It is disconnected in production, so it cannot be used as a live receipt source without wiring.

---

## 7. Open questions

1. Is `ContextEffect` produced anywhere? Not found in any repo on origin/main. Inference: it is waiting on the GodSpeed settlement loop. Check GodSpeed-Agent's `agentic_capability_loop/publisher.py` (`SettlementPublisher`, line 38) for a context-effect emitter.
2. Who writes `ContextPacketCreated` envelopes into SEA-Forge in production? The producer is CK `ck-mcp`, but the route from CK `context-kernel` binary to sea-rs `governed_work_ingress` was not traced end to end.
3. Is `SkillProposal` (`learning/proposal.rs:14`) constructed on the production path from `learning_cli Promote`? Not traced to a constructor.
4. Do `SettlementOutcome` (sea-rs `cep.rs:2513` versus gauntlet `settle/mod.rs:296`) and `SettlementCriteria` (sea-rs `cep.rs:69` versus gauntlet `reference.rs:303`) have compatible shapes or only the same name?
5. Are the two `Outcome` enums in sea-rs (`improvement.rs:254`, `promotion.rs:236`) intentionally separate?
6. The SWE_SEED local-only commit `2c5903f` (2026-11-20): is it on a branch anywhere else? It is unpushed on local main.
7. Context_Kernel `docs/godspeed-vocabulary` (2026-11-20): does its one commit duplicate #14?
8. The two pinned worktrees (`gsr-heads/context-kernel` at 36bd8c8, `gsr-heads/swe-seed` at 232e02d) are not origin/main. Were they read by another recon? Not read here.
9. `ck-memory` retention (`lib.rs:17`) and `MemoryRecallScope` (`lib.rs:41`): consumers not traced.
10. CEP-0001 `Observation` and CEP-0007 `unresolved` definitions were not read in depth (only counted).

## 8. Summary

- Context Kernel is a live, tested Rust retrieval service. Its strongest real consumer is SEA-Forge's governed ingress (sea-rs `governed_work_ingress.rs`). SWE_SEED has a client nothing calls in production. GodSpeed-Agent uses it only in tests. Workbench and Horizon have no code consumers.
- No "what context was shown to a model" record exists. The nearest objects are retrieval-time packets and resolutions.
- ContextEffect calibration is implemented in CK but has no producer in any repo. It is disconnected.
- SWE_SEED is live (CLI and core) with federation off by default. Its proof, operational-outcome, and learning-promotion vocabularies are the most precisely typed in the sweep.
- The biggest vocabulary collisions: settlement, outcome, promotion, observation, and the two `SettlementCriteria` types.
- Prose-only terms with no implementing type: hypothesis, trajectory, acceptance criteria, inconclusive (test-only). These are the best candidates for a shared definition.
