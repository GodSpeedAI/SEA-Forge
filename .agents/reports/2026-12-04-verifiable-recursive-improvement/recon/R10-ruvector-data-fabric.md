# R10 RuVector as a data fabric: recon

Generated: 2026-12-04T16:08Z (date -u). Read-only recon. No checkout, build, install or test run. No record contents were read; counts and schemas only.

Vocabulary: see `~/projects/godspeed-growth/GLOSSARY-MAP.md` (not re-read in this pass; names below follow the repo names as they appear in the code).

## Bottom line

RuVector is real, MIT-licensed, Rust-native, and already in use in several GodSpeed repos. It is not in sea-rs code. Its role in the ecosystem is a derived vector/graph index, not a system of record. That matches the owner's belief only partly: "data fabric" overstates it. The ecosystem's own rules (GS-FDE-SOP-001 and cognate DEBT-007) already place it as a non-authoritative index.

Three facts constrain adoption:
- Upstream Docker Postgres images are amd64-only. The working ARM64 build exists only as a patched source build on the Jetson.
- The Postgres extension supports PostgreSQL 14 to 17 only. It cannot load into pg0's PostgreSQL 18.
- Versions are fragmented across repos: `ruvector-core` 0.1.30, 2.3.0; npm `@ruvector/core` 0.1.32; npm `ruvector` 0.2.27, 0.3.0; upstream `ruvector-core` crate max 2.5.2.

## 1. Local presence (repo, path, role, classification)

| Repo | Evidence (path:line) | Role | Class |
|---|---|---|---|
| edgeai, setup-jetson | `scripts/lib/knowledge_store.py:2,56-100,157,371-411` (PG17 + `ruvector` type, `hnsw ... ruvector_cosine_ops`); `scripts/lib/retrieval.py:170`; `deploy/jetson/docker-compose.yml:371-372` | KnowledgeStore adapter for RAG; lexical + vector search with provenance and tombstones | **Integrated**, and **Empirically demonstrated**: `.agents/evidence/edgeai-appliance/T13/raw/knowledge-store-smoke.json` (exit 0, `ruvector: true`, `embedding_dim: 1024`, vector and lexical roundtrip, tombstone cleanup, 5 migrations, Jetson target). T13 matrix overall `all_cases_pass: false`; MA/MB pass, MC fails for an unrelated model-admission reason (`.agents/reports/t13-matrix-...-analysis.md`). Plan labels it transitional (`.agents/briefs/edgeai-appliance.implementation-brief.md:491`). |
| edgeai | `crates/edge-core/Cargo.toml:14` `ruvector-core = "2.3.0"`; `.agents/evidence/edgeai-appliance/T06/build-provenance.json`, `ruvector-arm64-build.log`, `ruvector-arm64-nightly-drift.patch` | Source-built ARM64 image `ruvector-postgres:arm64-local` on Jetson AGX Orin (L4T R36.5), 1.09 GB, nightly-toolchain patch applied | **Implemented** (ARM64, built from source) |
| cognate | `packages/cognitive-ruvector/src/index.ts`; `packages/cognitive-rvf`; `packages/runtime-bun/src/index.ts:27` (RuVector adapter is in-memory unless storagePath is set); `bun.lock` pins `@ruvector/core` 0.1.32, `@ruvector/rvf` 0.3.4 | Cognitive index adapters behind a Bun runtime | **Implemented**, with conformance tests; **Empirically demonstrated** only in phase0 fixtures (`.agents/evidence/phase0-ruvector.md`: 10/10 pass; `phase0-rvf.md`: 13 pass, 2 of 7 required behaviours FAIL). Runtime integration in the production path: Unknown. |
| godspeed_agent | `tools/ruvector/search_memory.cjs`; `godspeed_nav/ruvector_bridge.py`; `godspeed_nav/storage.py:289`; `godspeed_nav/cli.py:178,284`; `Dockerfile:11-35` (`INSTALL_RUVECTOR=0` default); `docs/agenttrove-ruvector-extension.md`; `.agents/...storage-evolution-decision-record` in `docs/plans/2026-05-30-storage-evolution-decision-record.md:13-14` (SQLite default; RuVector default vector layer) | Optional developmental-memory search over structured settlement summaries | **Integrated** (CLI `search-developmental-memory`, MCP-exposed per `validation.py:127-147`), **optional and off by default**. Embedding is a 128-dim FNV hashed bag-of-words, not a learned model (`search_memory.cjs:16-37`). The store is rebuilt in a temp file for each query. Pre-existing test failures: `cli_hooks_mcp ruvector x2` (cited in `sea-rs/.agents/evidence/e2e/T10/t10-report.md:60`). |
| godspeed-compass | `bun.lock:11` `"ruvector": "^0.3.0"`; `@ruvector/attention` etc. | Lock-file dependency; no invocation found | **Declared/Inferred** (lock only) |
| hassos-addon-agent-memory-ledger | `agent_memory_ledger/Dockerfile:26,224-228` (`ruvector-pg17:2.0.5`); `config.yaml:134` `enable_ruvector`; `rootfs/.../004_setup_agent_memory.sh:76-79,195,241` | Postgres + RuVector add-on, embeddings table `ruvector(:EMBEDDING_DIM)` | **Implemented** (image and DDL). Index DDL uses `USING ruhnsw`, which differs from the edgeai `hnsw ... ruvector_cosine_ops` form. Verify against upstream before relying on it (Unknown). |
| sentient-enterprise-architecture (not sea-rs) | `apps/sea-forge-cli/src/bin/sea-ruvector-server.rs` (402 lines, axum HTTP over `ruvector-core` 0.1.30); `Cargo.toml:19-20,57`; `.github/workflows/ci.yml:674-691` builds and starts it | Standalone HTTP vector server | **Implemented**; only CI smoke-starts it. No runtime caller found (Inferred). |
| project-template | `packages/db/src/check-ruvector.ts`; `stack.toml:41` `ruvector_pg0 = "native-extension-pg18-abi-validation-pending"`; `docs/experiments/ruvector-pg0.md` | Probe for a pg0 PG18 extension build | **Declared** (pending) |
| SEA-Forge (sea-rs) | `.agents/reports/fde-convergence-2026-11-12/sop/GS-FDE-SOP-001-v0.4.1.md:79` ("RuVector / derived indexes: search and retrieval acceleration, not the record of authority or evidence"); `.agents/evidence/fde-field-case/.../model-v1-representation.json:8149` (`component_ruvector` declaration); `.agents/DEBT.md:403`; e2e reports T03/T10 (environment failures) | Governance rule and a representation component | **Declared** only. No Cargo or code dependency. No `ruvector`, `pgvector`, `oxigraph`, `rdflib` or other vector or RDF dependency found in sea-rs tracked code. |
| cognate `.agents/DEBT.md:53-69`; `.agents/evidence/2026-10-09-ruvector-postgres-pg0.md` | Records DEBT-007 ("RuVector core supports vector search only") and the pg0 incompatibility | Governance | **Implemented** facts |
| Horizon, SWE_SEED, Context_Kernel, sxr, cep, domainforge, Workbench, gauntlet | Hits only in plans, reports, or unrelated scripts (Horizon: `.agents/plans/horizon.plan.yaml`, `.agents/specs/horizon.agent.spec.yaml`; SWE_SEED: `scripts/eval-learning-retrieval.sh`, not read). No code dependency found. | Plans/mentions | **Declared** or **Unknown** |

Not found: `~/.agents` has no RuVector config; `which ruvector` empty; no `ruvector` in `~/.cargo/bin`; no global npm package; no RuVector MCP server in Claude or Codex config was checked for this pass (config files not opened).

## 2. Upstream RuVector (verified 2026-12-04 via GitHub and crates.io APIs, sandboxed)

- What it is: "Rust native substrate for fast local decisions and agent memory" (README). Components: `ruvector-core` (vector DB with HNSW), graph and Cypher, GNN and attention layers, RVF container format, `ruvector-postgres` extension (143 SQL functions, pgvector-compatible type `ruvector(...)`, `<=>` and `<->` operators, HNSW), npm packages, WASM build, PyPI wheel.
- License: MIT (GitHub API; `ruvector-postgres` README).
- Maturity signals (not stars): created 2025-11-19; last push 2026-12-04; 305 open issues incl. PRs (search: 2 open issues labelled bug); crates `ruvector-core` max 2.5.2, updated 2026-11-11, 270,891 downloads; crate `ruvector-postgres` max 2.0.6, updated 2026-07-28, 475 downloads; latest GitHub release `ruvector-v0.2.40` (2026-07-29), plus `crates-2026-09-26`, `ruvector-wasm-v2.3.1`. Cognate's 2026-10-09 review counted 139 open issues and 176 open PRs. Its finding still stands: no pinned extension release.
- Postgres extension: README says PostgreSQL 14, 15, 16 or 17. Built with cargo-pgrx 0.12.9. Docker Hub image is "recommended" (edgeai probe: all 12 tags linux/amd64 only).
- ARM64: Postgres extension built from source on Jetson (edgeai T06 log, success). Rust core on aarch64: Inferred from the edgeai build, not separately verified.
- Native, no Docker: the Rust crate and `@ruvector/core` NAPI binding load natively (cognate phase0 under Bun 1.4.0). The Postgres extension needs a PostgreSQL server build with matching headers; Docker is the upstream recommendation.
- Risks and marketing vs evidence:
  - The README claims GNN and attention "improve results over time" and that the database "learns which execution plans work best". That is learning in retrieval, which can break deterministic rebuilds unless disabled. Not verified.
  - Metadata is stored as a JSON string only; query-time `filter` grammar is undocumented and silently ignores some expressions (cognate DEBT-007).
  - Default `storagePath` silently writes `ruvector.db` into `process.cwd()` (cognate phase0 deviation 3).
  - RVF: corrupted or truncated import is accepted by default; byte-snapshot export fails; `FsyncFailed` intermittently in cognate E2E (cognate DEBT lines 53, 155).
  - Version churn: edgeai core 2.3.0, sentient core 0.1.30, cognate npm 0.1.32, godspeed-compass npm 0.3.0, upstream crate 2.5.2.

## 3. Existing stores (candidates it would complement or duplicate)

| Store | Evidence | Vector or graph capability |
|---|---|---|
| PostgreSQL via pg0 (PG 18.1) | `cognate/.agents/evidence/2026-10-09-ruvector-postgres-pg0.md` | pgvector 0.8.5 verified installed on pg0 dev instance. **This is the in-database vector option that works today on the pg0 distribution.** |
| PostgreSQL 17 with RuVector (edgeai) | `edgeai/scripts/lib/knowledge_store.py` | Vector and lexical RAG store on Jetson (see section 1) |
| SQLite | `godspeed-compass/.godspeed/godspeed.sqlite` (tables: cases=4, plan_items=5, expectations=3, evidence=2, settlements=1, case_events=23, capability_claims=0); `SWE_SEED/.agent-harness/traces/learning-store.sqlite3` (trace_records=102, learning_reviews=102); `product-actualizer/actualize/.cockpit/cockpit.db` (entities=297, events=519); `gauntlet/targets/.runs/*/state/gauntlet-state.db` (16 run dirs) | Authoritative or near-authoritative structured stores. No vector column found. |
| Gauntlet SQLite | `.agents/reports/2026-09-16-godspeed-judgment-plane-adversarial-review.md:395` ("Gauntlet SQLite already holds the consequence chain") | Consequence record of authority |
| SEA-Forge `.sea` and representation files | sea-rs has 9,259 files under `.agents/` or `.sea` (file count, not record count) | Authoritative text models and representations |
| RealityTrace (sxr) evidence | sxr: 28 files under `.agents/.sea`; no RuVector hits | Evidence store (format not inspected) |
| Context Kernel index | Context_Kernel: 56 files under `.agents/.sea`; no RuVector hits | Scoped retrieval with citations (no vector store found) |
| Agent Memory Ledger | hassos addon: PG17 + embeddings table with ruvector type | Duplicates edgeai's store pattern |
| Horizon store, Workbench stores | Not inspected in depth | Unknown |
| Other vector or graph stores, searched in 16 repos | sqlite-vec (openclaw: 11 files), lancedb (openclaw: 7), qdrant (zeroclaw: 8, zeroclaw-sea-forge: 7), pgvector (SEA: 34, sentient-enterprise-architecture: 35, edgeai: 2, cognate: 2, setup-jetson: 2, project-template: 1), oxigraph (SEA: 61, sentient-enterprise-architecture: 60, domainforge: 5, hassos addon: 5), rdflib (SEA: 24, sentient: 24), kuzu (several, mostly docs or plugins), neo4j (WarpRoom: 1), faiss, hnswlib, chromadb (no hits), surrealdb (godspeed_agent: 1, a decision record). Not inspected in detail. |

Oxigraph and rdflib are real RDF stores in the SEA and sentient repos. They are the closest existing answer to "representation graphs (.sea / RDF projections)". sea-rs itself does not include them (grep: no hits).

## 4. Plausible uses and what already covers them

| Use | Existing coverage | Failure if RuVector were omitted |
|---|---|---|
| Developmental memory retrieval (similar past cases) | godspeed_agent already has an optional RuVector bridge, with a hashed embedding; SWE_SEED has `learning-store.sqlite3` (102 records, no vectors) | Retrieval falls back to lexical or structured filters. The bridge is off by default, so nothing breaks today. Cost is lower recall on paraphrased failure modes. |
| Similarity over past experiments or cases | cognate phase0 (fixtures); edgeai knowledge store (documents, not experiments) | Same as above. Using pgvector on pg0 covers the in-DB case on PG18 without a second vector engine. |
| Representation graphs (.sea / RDF projections) | Oxigraph and rdflib in SEA and sentient repos; Kuzu mentions; SEA-Forge `component_ruvector` declaration only | RuVector's graph layer is not evidenced in any GodSpeed code path. The representation graph is already in `.sea` files and RDF. Omitting RuVector does not remove a working capability. |
| Evidence lineage graphs | Gauntlet SQLite holds the consequence chain (judgment-plane review); RealityTrace evidence; provenance columns in edgeai (`sources.provenance` JSONB) | Lineage is already relational. A graph store would be a new authority, which the SOP forbids. |

## 5. Source-of-truth risk and the rebuildable-index fit (owner addendum)

Ecosystem rule already in place: GS-FDE-SOP-001 row "RuVector / derived indexes" says "not the record of authority or evidence". cognate DEBT-007 and cognate pg0 verdict say "RuVector must never become an unverified source of durable business truth". edgeai calls the Postgres+RuVector store "transitional" and "a replaceable adapter". So the owner's constraint matches what the repos already say.

Risk in practice: RuVector writes its own state files (`storagePath`, `ruvector.db` in cwd, `.rvf` containers, a Postgres DB). Those files can silently become a second authority unless the index is always rebuilt from the authoritative records.

Rebuildable-index fit, per the owner's four questions:

1. **Populate from existing authoritative records, rebuild from scratch?**
   - edgeai: ingestion is from source references. `ingestion.py` derives `source_id = "doc-" + sha256(source_ref)[:24]`, `chunk_id = source_id:ordinal`, and `content_hash`, with upsert and tombstone (`delete_source`). This is re-runnable. Rebuild is by re-running ingestion (Inferred); no separate bulk-rebuild command was found.
   - godspeed_agent: rebuilds the whole search state from current structured documents on each query (`search_memory.cjs:56-70`). This is already a from-scratch rebuild.
   - cognate phase0 check 5 (REBUILD) passed: two independent instances built from the same authoritative array returned identical search results.
   - Volume: the stores are small. Structured record counts are in the hundreds to low thousands (section 3). Rebuild CPU time for a hash embedder is negligible. For a learned model the cost is embedding throughput, which is not measured in any evidence (Unknown). The Qwen3-Embedding-0.6B GGUF is served on the Jetson; no throughput number was found.
2. **Deterministic or versioned rebuilds; entry carries source id and digest?**
   - Deterministic similarity for fixed vectors is verified (cognate phase0 check 2).
   - Learning or GNN features may change results over time (upstream README claim, unverified). A deterministic rebuild requires those features to be off or pinned.
   - An entry can carry a record id and metadata (cognate phase0 check 2b). Metadata must be a JSON string, so digest and source id can be stored as text. Filtering on them is not reliable (DEBT-007).
   - edgeai keeps `source_id`, `content_hash` and `version` in the relational `sources` and `chunks` tables and joins back on `chunk_id`. That is the right pattern: keep the digest in the authoritative relational row and use the vector store only for ids.
3. **Embedding-model dependency?**
   - edgeai: Qwen3-Embedding-0.6B-f16 (GGUF, llama.cpp, local), dimension 1024, fixed in the table DDL (`ruvector({dim})`). Changing the model or dimension means a full re-embed and a new table (Inferred, since the dimension is baked into the column type).
   - godspeed_agent: no learned model. Hashed bag-of-words, 128 dims.
   - Upstream: the Postgres extension notes "6 fastembed models run inside PostgreSQL" and the npm track "downloads a local embedding model" on first semantic command. Network access for the model download is therefore a first-run dependency.
4. **Embedded library or separate server?**
   - Embedded: `ruvector-core` (Rust crate, MIT), `@ruvector/core` (NAPI, loads under Bun), `ruvector` npm (used as a Node subprocess by godspeed_agent, per query).
   - Separate process: `sea-ruvector-server` (sentient repo, axum HTTP); the Postgres extension (needs a PostgreSQL server).
   - No evidence of a long-running RuVector service in any GodSpeed production path.

## Recommendation for the coordinator (not a decision)

If RuVector is adopted, put it behind a KnowledgeStore-style adapter as edgeai already does. Keep ids and digests in the relational store, rebuild the vector index from those rows, pin the embedding model and dimension, and disable learning features. Before any real use, verify the `ruhnsw` index name in the hassos addon against upstream, and confirm the RuVector version used by each repo.

## Open items (Unknown)

- Throughput of Qwen3-Embedding-0.6B on the Jetson, for rebuild time.
- Whether cognate's RuVector adapter is on any production path.
- Whether the upstream "learning over time" features can be disabled and whether results are then deterministic.
- Whether `ruhnsw` is a valid access method upstream.
- Contents of `cdaa-coherence/scripts/cdaa_core/memory.py` (sea-rs and sentient both reference RuVector there) and SWE_SEED `scripts/eval-learning-retrieval.sh`. Not read.
- Claude, Codex and Cursor MCP configs for a RuVector server. Not checked.

## Privacy

No secrets, credentials, or stored user record contents were read. Counts and schemas only.
