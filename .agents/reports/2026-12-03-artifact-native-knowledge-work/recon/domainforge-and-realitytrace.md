# Recon: DomainForge and RealityTrace — artifact-native human–agent knowledge work

Date: 2026-12-03. Read-only reconnaissance. No repositories were modified; no project code was executed; the `graft` tool was not run. All commands used absolute paths; only read-only git/shell was used.

---

## 1. Baseline inspected

| Repo / worktree | Branch | Commit | Notes |
|---|---|---|---|
| `/home/sprime01/projects/domainforge` | main | c79de94 (2026-11-27) | matches stated baseline |
| `/home/sprime01/projects/_wt/df-chrono` | fix/chrono-to-time | 02ae30e (2026-11-28) | replaces chrono with `time`, "keeping every serialized byte"; 5 commits ahead of main incl. `00c8740 feat(core)!: replace chrono with time` (merged from main lineage #188) |
| `/home/sprime01/projects/_wt/df-leap` | fix/leap-second-order | 95aec4a (2026-11-29) | merges main (which already carries the chrono→time change) + one leap-second ordering fix |
| `/home/sprime01/projects/_wt/df-rp-minor` | ci/release-please-minor-pre-major | 7d5a309 (2026-11-28) | on top of the chrono→time commit |
| `/home/sprime01/projects/_wt/domainforge-chrono` | fix/replace-chrono | 0226b50 (2026-11-19) | older, parallel chrono-migration candidate (based on pre-#188 main) |
| `/home/sprime01/projects/domainforge-lsp` | main | 062011b (2026-11-16) | separate repo; pins `sea-core = { package = "domainforge-core", version = "=0.19.0" }` |
| `/home/sprime01/projects/domainforge-vsc-extension` | main | 82370eb (2026-11-16) | separate repo; syntaxes + LSP client |
| `/home/sprime01/projects/cognate/packages/domainforge` | main (86fb45d1) | 0.11.0 | adapter; depends on npm `@godspeedai/domainforge` **0.22.2** |
| `/home/sprime01/projects/sxr` (RealityTrace) | main | e314487 (2026-11-27) | matches stated baseline; workspace version 0.5.0 |
| `/home/sprime01/projects/_wt/fde-sxr-integration` | HEAD (fde/integration) | da47df5 (2026-11-18) | clean; contains WP-16/17/18 (`sxr-observed`) work later merged to main via #18 |
| `/home/sprime01/projects/_wt/realitytrace-world-ref` | fix/nt07-world-ref | da47df5 (2026-11-18) | **not merged**: 2 commits ahead of main (`55e496b fix(evidence): persist the pinned world in envelope scope`, `da47df5 test(evidence): persist the joined NT-07 proof fixture`) |
| `/home/sprime01/projects/_wt/realitytrace-chrono-030` | fix/realitytrace-chrono-030 | 7be5d8c (2026-11-19) | **not merged**: removes sxr-core chrono dependency, enforces timestamp year bounds; based on 0.3.0-era main |
| `/home/sprime01/projects/cognate/packages/realitytrace` | main (86fb45d1) | 0.11.0 | observation port + outbox delivery + `sxr` CLI adapter |

Important version fact: the `realitytrace-world-ref` (nt07) worktree and `realitytrace-chrono-030` are at the 0.3.0-era codebase (da47df5 / 7be5d8c); sxr main has since moved to 0.5.0 with substantial new surface (sxr-observed, agent-event ingest, observed derive/compare). The nt07 world-ref fix is **not** in main as of e314487.

---

## 2. Inventory

### DomainForge repo (single workspace crate + binding dirs)

| Component | Purpose | Rough LOC |
|---|---|---|
| `domainforge-core` (`/home/sprime01/projects/domainforge/domainforge-core`) | canonical Rust core: Pest grammar, parser, graph, policy engine, projections, application contract, canonical envelope, world identity, CLI, PyO3/napi/WASM bindings | src 76,638 lines (215 files incl. EGM docs); tests 23,826 lines (130 files) |
| `grammar/sea.pest` | authoritative PEG grammar | 582 lines |
| `domainforge-python` | maturin distribution package | 131 lines |
| `domainforge-typescript` | napi distribution package (`@godspeedai/domainforge` 0.22.2) | 1,533 lines (incl. generated `.d.ts`) |
| `domainforge-lsp` (separate repo) | tower-lsp server + MCP proxy binary | src 6,622 lines |
| `domainforge-vsc-extension` (separate repo) | VS Code grammar, LSP client | 1,260 lines |

### RealityTrace repo (sxr)

| Crate | Purpose | Rough LOC |
|---|---|---|
| `sxr-core` | pure domain types, CEP-0008 envelope builder + embedded schema validator, 26-kind record registry, SHA-256 chain algebra, thresholds, E7 proof_ingest / E8 evidence_emit, world_ref syntax check | src 3,294; tests 2,619 |
| `sxr-ledger` | append-only SQLite (STRICT, WAL) ledger, writer flock, transactional outbox, CAS store, commit queue, generation/history | src 2,405; tests 456 |
| `sxr-git` | ULID identity minting, rev-parse discovery | 632 |
| `sxr-df` | `SemanticSourcePort` over a DomainForge binary (pin 0.22.0) | src 820; tests 873 |
| `sxr-verify` | VerifierPort (cargo-test JSON + generic command), tree digest | 963 |
| `sxr-observed` | interaction-event classification, observed representation derive/compare (WP-16/17/18) | src 3,121; tests 2,651 |
| `sxr-cli` (bin `realitytrace`) | 26 top-level commands, projections, daemon, diagnostics | src 9,818; tests 5,085 |
| cognate `packages/realitytrace` | TS observation port, committed-outbox delivery, receipts, sxr CLI adapter | src 672; tests 806 |

---

## 3. Findings by question

### Q1. What is `.sea`?

[VERIFIED] `.sea` is the source language of DomainForge, a "Semantic Executable Abstraction" DSL. DomainForge is described as "a semantic compiler and projection engine for the `.sea` domain modeling language" (`/home/sprime01/projects/domainforge/README.md:16-18`).

**Grammar.** Authoritative syntax is a Pest PEG grammar at `/home/sprime01/projects/domainforge/domainforge-core/grammar/sea.pest` (582 lines), referenced by `#[grammar = "grammar/sea.pest"]` at `/home/sprime01/projects/domainforge/domainforge-core/src/parser/mod.rs:6`. Top-level declarations (sea.pest:25-27): `dimension | unit | record | enum | operation | entity | resource | flow | pattern | role_binding | role | relation | instance | policy | conceptchange | metric | mapping | projection | cell | systemdependency | runtime | tool | dependencyset | service | mount | endpoint | networkflow | credential`. File annotations: `@namespace`, `@version`, `@owner`, `@profile` (sea.pest:21-24); `import ... from "..."` (sea.pest:13-19). Policies embed an expression language with `forall`/`exists`/aggregations (`count|sum|min|max|avg`), `group_by`, member access, comparison ops including `contains|startswith|matches|before|after|during|has_role` (sea.pest:343-459). ADR-013 added first-class `record`/`enum`/`operation` declarations with typed operation contracts (`direction`, `actor`, `access policy_governed by ... at precondition fails with ...`, `input/output`, `state`, `effect creates|mutates|reads`, `transaction`, `failure`, `idempotency`, `concurrency`, `evidence operation_trace`, `lifecycle synchronous_request_response`) (sea.pest:296-334; `/home/sprime01/projects/domainforge/docs/reference/sea-application-contract.md:1-10`).

**Trimmed real example** (README payment example, README.md:53-77 — the canonical prose example; structural grammar matched at the cited rules):

```sea
@namespace "payments"
@version "1.0.0"
@owner "payments-team"

Dimension "Currency"
Unit "USD" of "Currency" factor 1 base "USD"

Entity "Buyer"
Entity "Supplier"

Resource "Money" USD

Flow "Money" from "Buyer" to "Supplier" quantity 100

Policy transfer_limit
    per Constraint Obligation priority 5
    @rationale "Modeled money transfers must not exceed the direct-transfer limit"
    as:
        forall f in flows:
            (f.resource != "Money" or f.quantity <= 10000)

Metric "money_flow_count" as:
    count(f in flows where f.resource = "Money": f.quantity)
    @unit "flows"
```

A real committed typed-contract example (fixture used in sea-forge interaction tests):

```sea
@namespace "sea_forge.interaction"

export enum Maturity {
    specified = "specified",
    exercised = "exercised"
}

export entity "CanonicalJourney" {
    key journey_id: string (min_length 1)
    maturity: Maturity
    verified: bool
    title: string optional
}

export entity "JourneyBinding" {
    key binding_id: string
    journey: ref<CanonicalJourney>
    verified: bool
}
```
(`/home/sprime01/projects/domainforge/fixtures/sea_forge_interaction_i1_i3/types.sea:1-17`)

**Semantic model.** Parsed declarations lower into an in-memory `Graph` of primitives: Entity, Resource, Flow, Instance, ResourceInstance, Role/RoleBinding, Relation, Metric, Pattern, Dimension/Unit, Policy (`ast_to_graph()` at `/home/sprime01/projects/domainforge/domainforge-core/src/parser/ast_convert.rs`, primitive structs under `src/primitives/`; table in `/home/sprime01/projects/domainforge/docs/source-map.md:13-27`). A second, stricter surface is the **Application Contract** (`domainforge-application-contract/v1`, `/home/sprime01/projects/domainforge/domainforge-core/src/application/resolve.rs:16`) resolved from a `ResolvedModuleSet` (single symbol table; "Every reference resolves through `ResolvedModuleSet::symbols`; nothing scans the AST by name", resolve.rs:1-4). The most resolved carrier is the **Canonical Semantic Envelope Document** (`domainforge-semantic-envelope/v1`, `ENVELOPE_SCHEMA_VERSION` at `/home/sprime01/projects/domainforge/domainforge-core/src/application/envelope.rs:15-16`) containing modules, import graph, namespace bindings, semantic pack refs, semantic declarations, resolved references, and the application contract (envelope.rs:25-54). Entity identity is `ConceptId`, a deterministic UUIDv5 over `"{namespace}::{name}"` in a fixed namespace (`/home/sprime01/projects/domainforge/domainforge-core/src/concept_id.rs:9-18`); application-only declarations get `ApplicationSymbolId` (contract.rs:34 area; reference doc sea-application-contract.md:29-30).

**Document→entity linking.** A multi-file model is bound by (a) the `.sea-registry.toml` namespace registry mapping path globs to namespaces (`/home/sprime01/projects/domainforge/.sea-registry.toml`; `NamespaceRegistry` at `src/registry/mod.rs:13-19`, discovery at :152-246), (b) `import` declarations resolved through the module resolver (`src/module/resolver.rs`), and (c) the source map (entry logical path + sources) that the resolution API takes as input (`resolve_semantic_envelope(entry_logical_path, sources_json, ...)` at envelope.rs:929-940, invoked for the CLI by `source_map_from_filesystem` in `src/module/resolver.rs`, called from `src/cli/envelope.rs`). Each resolved declaration carries its `logical_module_id` (envelope.rs:62-67). The entry file's logical path is embedded in emitted CEP envelopes as `boundary_record.scope` / representation `scope` (`build_representation` at envelope.rs:1574-1580; references section at envelope.rs:1433-1446 where `target_uri_or_id` is the entry logical path and `target_hash` is `source_set_hash`).

**Storage.** Plain files. `.sea` sources live in the consuming repository; DomainForge itself has no database and no persisted model store. The only file artifact DomainForge maintains in-tree is the std library (`domainforge-core/std/core.sea`, `http.sea`, `aws.sea`) and the registry TOML. Projections are written to an output directory via `ArtifactSink` (`src/projection/sink.rs:1-32`). [VERIFIED]

### Q2. World and World Reference

[VERIFIED] The single canonical definition is `/home/sprime01/projects/domainforge/domainforge-core/src/application/world.rs` (475 lines), normatively restated in the reference doc (`/home/sprime01/projects/domainforge/docs/reference/sea-application-contract.md:936-957`):

- **ID grammar** (world.rs:8-10, 192-214; contract doc :945-950):
  - `world_ref = "world:" name "@" digest` where `digest = "sha256:" + 64 lowercase hex`, exactly `DomainModelIdentity::canonical_digest()`.
  - `world_alias = "world:" name` — mutable selector, never identity (world.rs:229-258).
  - `name = [a-z][a-z0-9]*([._-][a-z0-9]+)*`, 1..=64 chars (world.rs:101-138).
  - `world_label` is presentation metadata only (world.rs:260-283).
- **How `scope.world_ref` is formed.** The CLI `domainforge envelope --emit cep --world-name <n>` resolves the model, builds `DomainModelIdentity::from_document(doc, registry_content_hash)` (world.rs:289-306), mints `WorldRef::from_identity` (world.rs:157-166), and `build_cep_envelope` inserts `scope.world_ref` **only when the model is valid and a canonical D exists** — an invalid model is flagged instead of pinned (`/home/sprime01/projects/domainforge/domainforge-core/src/application/envelope.rs:1350-1381`). Alias and label are inserted alongside as `scope.world_alias` / `scope.world_label` (envelope.rs:1382-1394). Tested end-to-end by CLI tests: `scope.world_ref` stable across runs apart from `envelope_id` (`/home/sprime01/projects/domainforge/domainforge-core/tests/cep_snapshot_world_tests.rs:184-188`).
- **Identity preimage.** `DomainModelIdentity` has 11 fields (scheme version `v2-full-preimage`, producer name+version, language schema version, compiler interpretation version, canonicalization version, `source_set_hash`, `content_hash` (= document `self_hash`), `semantic_closure_hash`, optional `semantic_pack_set_hash` and `registry_content_hash`) (world.rs:285-335; contract doc :936-943). `canonical_digest()` is SHA-256 over canonical JSON of these fields (contract doc :936).
- **Verification.** `WorldRef::verify_identity` recomputes the digest and requires equality, failing closed with `DigestMismatch` (world.rs:177-190). `WorldCatalog` is an in-memory append-only registry: `register` (idempotent, one canonical name per digest, `NameConflict` otherwise), `lookup` (unknown fails closed), `verify`, `retarget_alias` (history-append), `resolve_alias`, `pin` (must be known before consequential use) (world.rs:340-433). JSON entry points shared by the Python/TS/WASM bindings: `domain_model_identity_json`, `world_ref_from_identity_json`, `verify_world_ref_json`, `canonical_world_ref` (world.rs:440-474). The TS binding exposes `Graph.worldRefFromIdentityJson`, `Graph.verifyWorldRef`, `Graph.parseWorldRef` (`/home/sprime01/projects/domainforge/domainforge-typescript/index.d.ts:120-125`).
- **What makes it tamper-evident.** The digest binds the exact source set, producer release, language/interpretation/canonicalization versions and packs, so "a comment-only source edit or a DomainForge upgrade therefore mints a new `world_ref`"; `semantic_closure_hash` is the field that proves two revisions mean the same thing (world.rs:17-21; contract doc :955). Golden vectors: `domainforge-core/tests/fixtures/world_ref/golden-vectors.json` generated by a stdlib-only `world_ref_reference.py` and checked by Rust/Python/TS/WASM suites (contract doc :957; tests `world_ref_tests.rs` 264 lines, `world_ref_golden_tests.rs` 90 lines).
- **Downstream independent re-verification exists**: SEA Forge "never trusts a sender's `world_ref`": `sea-forge-domainforge::WorldRegistry` recomputes the identity digest from the carried `DomainModelIdentity` with the pinned DomainForge, refuses unknown/malformed/mismatched, and keeps current-vs-prior identity roles (`/home/sprime01/projects/sea-rs/crates/sea-forge-domainforge/src/world.rs:1-20, 100-304`). Horizon pins a **closure-based** ref instead: it compares `world:<name>@semantic_closure_hash` against a configured pin — a different equality criterion, documented as intentional in the DomainForge glossary (`/home/sprime01/projects/Horizon/src/adapters/semantic.ts:45-60`; `/home/sprime01/projects/domainforge/GLOSSARY.md:37-40`).

### Q3. References to external artifacts/files; does DomainForge have its own artifact/document/knowledge object?

- **Inside the semantic model: no external artifact reference exists.** The grammar has no URI/path/digest rule (searched `sea.pest` for `uri|digest|file_path`: only `before|after|during|has_role` matched, sea.pest:374). Declarations reference each other by name; `ref<T>` is a typed reference to another declaration (`field_type` rule, sea.pest:289-303). Resolved references in the envelope are declaration/namespace targets only (`CanonicalReferenceTarget::{Declaration,Namespace}` at envelope.rs:113-127). [VERIFIED]
- **At the CEP emission boundary, DomainForge does express external references**, but only to its own inputs: the emitted `semantic_snapshot` envelope carries (a) `provenance_refs: ["source-set:<hash>"]`, (b) a `references` section with exactly one record — `{ref_id: "source-set:<hash>", ref_type: "source_set", target_uri_or_id: <entry logical path>, target_hash: <source_set_hash>, ...}` (envelope.rs:1403-1447), and (c) representation `content_ref: "cas://sha256:<self_hash>"` when the canonical document exceeds `--inline-threshold-bytes` (default 65,536; CLI flag at `src/cli/envelope.rs:52-55`; emission at envelope.rs:1574-1583). There is no mechanism to reference an arbitrary external artifact, working file, or document. [VERIFIED]
- **DomainForge has no first-class artifact/document/knowledge-object concept.** The word "artifact" appears only in the projection sink (where emitted projection files are called artifacts, `src/projection/sink.rs:1-11`) and the ai-learning projection counters (`src/cli/project.rs:1762-1792`). The nearest things to "documents" it owns are: the `.sea` source set itself, the Application Contract document, the Canonical Semantic Envelope Document, and the emitted CEP `semantic_snapshot` / `work_request` (verification contract) envelopes. All of these are **about declared meaning**, not about working documents. [VERIFIED] Searches run: `grep -rni "knowledge object|knowledge_object|KnowledgeObject"` over `domainforge-core/src` (no matches), `grep -rni "artifact-native"` over the repo (no matches), `grep -n "uri|digest|file_path"` over `sea.pest` (no matches).

### Q4. Validation surfaces, versioning, storage, tests

- **CLI subcommands** (clap enum at `/home/sprime01/projects/domainforge/domainforge-core/src/cli/mod.rs:34-69`): `parse`, `validate` (file or directory; `--application` for APP001-APP015 diagnostics, file-only — `src/cli/validate.rs:17-41`), `import`, `project`, `format`/`fmt`, `test`, `validate-kg`, `normalize`, `registry`, `authority`, `pack`, `contract` (Application Contract document — `src/cli/contract.rs:14-23`), `envelope` (Canonical Semantic Envelope / CEP snapshot; emit modes `representation|cep|both|verification-contract` — `src/cli/envelope.rs:74-83`), `evaluate`. The `envelope` subcommand takes `--world-name/--world-alias/--world-label`, `--pack id=hash`, `--scope`, `--inline-threshold-bytes` (envelope.rs:33-55). [VERIFIED]
- **LSP** (separate repo): text sync (full), formatting, completion (triggers `"`, `@`, `.`), hover, definition, references, quick-fix code actions (`/home/sprime01/projects/domainforge-lsp/src/capabilities.rs:15-49`); semantic index/diagnostics/completion modules exist (`src/semantic_*.rs`). It consumes the published crate `sea-core = { package = "domainforge-core", version = "=0.19.0" }` (`/home/sprime01/projects/domainforge-lsp/Cargo.toml:14-15`) — i.e. **three minor versions behind main's 0.22.x**. A second binary `domainforge-mcp` proxies to the LSP over stdio with a path-guardrail (`src/mcp/main.rs:41-60`). [VERIFIED] (features verified against capability declarations; hover/semantic behavior not executed.)
- **Library API**: Rust lib `domainforge_core` (crate-type rlib+cdylib, `domainforge-core/Cargo.toml:99-102`) with feature-gated `python` (PyO3), `typescript` (napi), `wasm`, `cli`, `shacl`, `formatting`, `json-schema`, `signing` (Cargo.toml:104-120). Cross-surface invariant: core primitive changes must update Rust + PyO3 + napi + WASM surfaces (root `AGENTS.md:74-80`).
- **Versioning of `.sea` worlds**: language evolution is governed by `/home/sprime01/projects/domainforge/docs/reference/sea-language-evolution-policy.md:1-57` (10-condition bar incl. ADR, fixtures, migration; CI script `scripts/check-sea-language-change.sh`). Model revision identity is the `DomainModelIdentity`/`world_ref` system of Q2; `ConceptChange` declarations carry `@from_version/@to_version/@migration_policy/@breaking_change` (sea.pest:178-192). Envelope schema versions are constants: `domainforge-semantic-envelope/v1`, `domainforge-canonicalization/v1` (envelope.rs:15-16), `domainforge-ast/v3`, `domainforge-interpretation/v1` (resolve.rs:16-18). [VERIFIED]
- **Storage**: plain files, in-memory graph; no database anywhere in DomainForge. The npm package ships a prebuilt `.node` binary; the repo also contains committed built binaries at the root (`sea-core.linux-x64-gnu.node` 4.7 MB, `index.node` 22 MB — stale build outputs committed at repo root, see Observations). [VERIFIED]
- **What the tests prove**: `world_ref_tests.rs` + `world_ref_golden_tests.rs` + `cep_snapshot_world_tests.rs` (677 lines total) prove ref grammar, golden-vector equality across surfaces, CLI/library world_ref agreement, and pin stability. `fixtures/cell_env/invalid/01..08*.sea` prove rejection of unknown profiles, duplicate declarations, version weakening, resource increase, wildcard endpoints, expired unsafe, unknown override keys. 130 test files / 23.8k test LOC cover parser, graph, policy/3VL, units, projections, application contract. (Not executed in this session; counts measured by file scan.) [PARTIAL — test contents read, not run]

### Q5. How DomainForge is used by the other repos

- **sea-rs**: first-party adapter crate `sea-forge-domainforge` depends on `domainforge-core = "=0.22.0"` (`/home/sprime01/projects/sea-rs/crates/sea-forge-domainforge/Cargo.toml:14`) and exposes `load_validate / evaluate / project` plus the `WorldRegistry` world-binding gate (src/lib.rs:1-13, world.rs). Consumed by 8 crates: `sea-forge-authority`, `sea-forge-self-model`, `sea-forge-artifact-ip`, `sea-forge-cli`, `sea-forge-server`, `sea-forge-thoth`, `sea-forge-spec-pipeline`, `sea-forge-capability` (their Cargo.tomls list `sea-forge-domainforge = { path = "..", version = "0.5.0" }`). Wired end to end in-repo via those path deps and tests (`tests/prior_identity.rs`, `tests/projection.rs`). [VERIFIED]
- **Horizon**: two-channel usage. (a) CLI gate: `justfile:142-146` pins binary 0.22.0 and runs `domainforge validate .sea/interaction/interaction-model.sea --application --format human`; `gate-t01` additionally runs `python3 scripts/world-ref.py --expect "{{world_ref}}"` (justfile:139-143). (b) Runtime: `@godspeedai/cognate-domainforge` 0.10.0 (package.json:22); `loadWorld()` reads all `.sea` files under `domain/`, calls `loadSemanticWorld`, and fails closed unless the **closure-based** canonical ref equals the configured pin (`/home/sprime01/projects/Horizon/src/adapters/semantic.ts:24-60`). Stored `world_ref` fields appear in config types and adapters (`src/config/types.ts:80`, `src/adapters/navigation.ts:20,107,156-164`). [VERIFIED]
- **cognate-workbench**: maintains its own `.sea/interaction` model with committed validation evidence (`.sea/interaction/validation/domainforge-output.txt`) and a `setup-domainforge` recipe installing `domainforge-core 0.22.0` CLI via cargo (`/home/sprime01/projects/cognate-workbench/justfile:64-65`); uses `@godspeedai/cognate-domainforge` 0.10.0 (package.json:23). [VERIFIED for wiring; runtime invocation of the adapter inside the workbench app not traced further]
- **cognate**: the adapter package `packages/domainforge` maps every DomainForge Graph kind to read-only `SemanticProjection` objects and `SemanticRef`s; `loadSemanticWorld` requires `Graph.parseSourceMap` and computes `worldRef = Graph.worldRefFromIdentityJson(worldName, identityJson)` from DomainForge's own identity (`/home/sprime01/projects/cognate/packages/domainforge/src/index.ts:21-55, 99-107`). Pinned to npm `@godspeedai/domainforge` **0.22.2** (package.json dependency). [VERIFIED]
- **Where the wiring stops**: the LSP repo pins 0.19.0 while everything else is on 0.22.x — a split-version surface. Horizon's startup pin uses `semantic_closure_hash` as the digest component while DomainForge/SEA-Forge use the full-preimage digest; both behaviors are documented as intentionally different (`/home/sprime01/projects/domainforge/GLOSSARY.md:37-40`). DomainForge's CLI `envelope --emit verification-contract` produces the CEP work_request that RealityTrace imports (see Q7) — that is the only DomainForge→RealityTrace direct channel; RealityTrace never links the DomainForge crate.

### Q6. RealityTrace observation record

- **Record row (the durable unit)** is `LedgerRow`, 15 frozen fields: `ledger_id, append_ordinal, entry_ulid, record_kind, record_version, idempotency_key, subject_refs, canonicalization, hash_algorithm, payload, payload_hash, previous_entry_hash, entry_hash, committed_at, writer_identity_ref` (`/home/sprime01/projects/sxr/sxr-core/src/types.rs:64-83`; SQLite DDL at `/home/sprime01/projects/sxr/sxr-ledger/src/schema.rs:13-29`, STRICT tables, `record_version` const `sxr-record/v1`). The row comment states field names mirror `sea-forge-ledger::LedgerEntry` (types.rs:64-65). [VERIFIED]
- **Payload** is a CEP-0008 semantic envelope validated in-process against an embedded schema pinned from the CEP repo at commit `008034e` with source sha256 `4b42bfdd…` (`/home/sprime01/projects/sxr/sxr-core/src/embedded_schema.rs:1-10`). Envelope top-level fields: `envelope_id` (UUIDv7), `cep_version` "0.1.0", `envelope_version` "1.0.0", `envelope_kind` (must equal the record kind's mapping), `created_at`, `created_by`, `scope`, `boundary_record` (closed 10-key vocabulary), `completeness_status`, `provenance_refs`, `omission_status`, `lineage_refs`, `validation_status` (always "validated" for the envelope itself), plus entity sections from the closed 22-key §9 vocabulary (`references, relations, distinctions, representations, states, transformations, observations, questions, claims, evidence, settlements, authority, affordances, capabilities, metrics, benchmarks, omissions, uncertainty, contradictions, debt, conformance, extensions`) and an optional `integrity` block carrying `content_hash` / `semantic_hash` with `verification_method: sha256-canonical-json` (`/home/sprime01/projects/sxr/sxr-core/src/envelope.rs:41-64, 149-217`). [VERIFIED]
- **Provenance fields**: `scope` keys are closed to `{repo_id, checkout_id, filesystem_path, git_commit, semantic_root, model_ref, run_id}` (`runtime_scope`, envelope.rs:244-268); actor enters via `created_by` (e.g. `sxr <version>`) and per-record producer vocabulary in `record_kinds.csv`. A verifier observation (`observation.recorded` via `sxr verify run`) carries in `inline_content`: `verifier_id`, `invocation {argv, launcher, timeout_s}`, **`target_digest`** = `sha256` tree digest of the enrolled working tree taken **before** the verifier runs (`sxr-verify/src/digest.rs:11-20`; walk skips `.git`, includes symlinks by target hash), `started_at`/`completed_at`, `exit_code`, `crashed`, `stderr_ref`, parsed summary (`/home/sprime01/projects/sxr/sxr-cli/src/commands.rs:1034-1092`), plus `content_hash` = stdout digest; raw stdout bytes are persisted to `artifacts/<sha256>.stdout` (commands.rs:2889-2893). `case`/`assignment`/`trace_id` naming does **not** exist in sxr main's runtime records; correlation arrives only via (a) Cognate's `extensions.cognate` on `ingest --extensions` (reserved-key check at commands.rs:2811-2819), and (b) the WP-16 `godspeed.interaction_event` extension classified by `sxr observed ingest` (`/home/sprime01/projects/sxr/sxr-cli/src/main.rs:119-124`). `world_ref` is stamped only in the E8 `EvidenceRecorded` payload (evidence_emit.rs:414-415) and, on the nt07 branch, into `scope.world_ref` of the persisted `evidence.recorded` row (see Q7). [VERIFIED]
- **Hash chain**: `payload_hash = sha256(payload bytes as-is)`; `entry_hash = sha256(canonical_json({ledger_id, append_ordinal, entry_ulid, record_kind, record_version, idempotency_key, subject_refs, canonicalization, hash_algorithm, payload_hash, previous_entry_hash, committed_at, writer_identity_ref}))` — payload excluded, bound via its hash; `previous_entry_hash` NULL only at ordinal 1 (`/home/sprime01/projects/sxr/sxr-core/src/chain.rs:7-47`). Verification: `verify_entry_hashes` (per row), `chain_verify` (dense gapless ordinals + linkage), `chain_verify_from(anchor, rows)` for windows ("a tail check is a partial check by design", chain.rs:74-90). Ledger-level `verify_tail(n)` / `verify_full()` at `sxr-ledger/src/ledger.rs:442-454`. [VERIFIED]
- **Storage**: SQLite per enrolled repo at `$XDG_DATA_HOME/sxr/repos/<repo_id>/ledger.db`, STRICT + WAL; single writer via `flock` on `repos/<repo_id>/writer.lock` (30 s timeout) (`writer_lock.rs:2-30`; architecture.md:136-147). Append-only: `append` / `append_batch` with idempotency-key dedup (`ledger.rs:264-390`). Transactional outbox drains to derived projection tables with per-projector watermarks (`schema.rs:31-50`). SXR never writes inside the enrolled repo (AC-SECURITY-001, `architecture.md:155-156`). [VERIFIED]
- **Retrieval**: (a) CLI `ledger verify|export|history`, `query evidence --repo --entity` (the only generic query subcommand, main.rs:600-607), `projections status|rebuild|export|export-anti-collapse-corpus` (main.rs:610-636), `explain` (record provenance), `context` (failure pack), `observed derive|compare` (main.rs:113-209); (b) library: `Ledger::read/read_all/head/count/verify_*` (ledger.rs:220-460); (c) derived read model: relational tables `sxr_snapshot, sxr_run, sxr_question, sxr_threshold, sxr_evidence(+_target), sxr_settlement, sxr_decl_node/edge, sxr_claim, sxr_obs_node/edge, sxr_residual, sxr_hypothesis, sxr_diag_settlement, sxr_proposal` plus an FTS5 external-content index (`sxr_fts` over `sxr_fts_content`) at `/home/sprime01/projects/sxr/sxr-cli/src/projections.rs:19-219`. Rebuilds are byte-identical (AC-REPLAY-002). [VERIFIED]

### Q7. Evidence packet from DomainForge / SEA-Forge; nt07 world-ref

- **From DomainForge, RealityTrace accepts two packet shapes**, both CEP-0008 envelopes:
  1. `semantic_snapshot` — produced by `domainforge envelope --emit cep|both`; `sxr snapshot create` runs the pinned binary through `CliDomainForgeAdapter::resolve` and classifies **by envelope shape, never exit code**: D constructed → `SemanticContext::Resolved{cep_envelope_json, representation_json, content_hash, semantic_closure_hash, resolution_inputs, declarations, diagnostics, model_validation_status}`; D not constructed → `ValidationFailed{cep_envelope_json, invalid_declared_checkpoint_hash, resolution_inputs, diagnostics, representation_omission}` (`/home/sprime01/projects/sxr/sxr-df/src/adapter.rs:1-25, 119-160`; `sxr-core/src/types.rs:126-165`). The checkpoint hash is the closure hash when resolved, else the §14.4 invalid-declared checkpoint hash (types.rs:167-176). DomainForge's failure-side identity formula is implemented identically on both sides (`invalid_declared_checkpoint_hash` over 8 canonical fields: `/home/sprime01/projects/domainforge/domainforge-core/src/application/envelope.rs:1666-1700`; mirrored constants in sxr). CAS-carried representations (`content_ref: cas://sha256:…`) are materialized into the repo CAS store when `cas_root` is set (adapter.rs:38-47, 121-126). [VERIFIED]
  2. `work_request` verification contract — `domainforge envelope --emit verification-contract` emits profile `domainforge-semantic-verification/v1` with content-derived `obligation_id`/`claim_id`/`question_id` (`/home/sprime01/projects/domainforge/domainforge-core/src/application/verification_contract.rs:1-24, 26-62`); RealityTrace `sxr contract import` schema-validates it, requires `envelope_kind == "work_request"` and the exact profile, requires a committed `semantic.snapshot` with the matching `semantic_hash` (predecessor rule), stores the producer envelope producer-preserved, and materializes question rows (`/home/sprime01/projects/sxr/sxr-cli/src/commands.rs:348-430`). [VERIFIED]
- **From SEA-Forge**, the frozen edges are E6/E7/E8: SEA Forge's `OperationalSettlement` plus a `ProofCompleted` (7 required payload fields: `work_request_id, proof_result_id, proof_contract, proof_status, expected_outcome, operational_settlement_ref, domain_model_ref`; statuses `passed|failed`) are admitted by `sxr_core::proof_ingest` (`/home/sprime01/projects/sxr/sxr-core/src/proof_ingest.rs:32-60, 195-215`), and `sxr_core::evidence_emit` produces the `EvidenceRecorded` (E8) with a `difference` object carrying `expected_sha256`, `observed_sha256`, verdict, and up to 256 RFC-6901 JSON-Pointer field differences (`/home/sprime01/projects/sxr/sxr-core/src/evidence_emit.rs:56-70, 210-260`). RealityTrace is the exclusive authoritative producer of EvidenceRecorded; GodSpeed-Agent is provisional-only consumer (evidence_emit.rs:1-6). sea-rs consumes exactly this library contract via a git pin `sxr-core = "0.3.0", rev = 42879a8…` (`/home/sprime01/projects/sea-rs/crates/sea-forge-realitytrace/Cargo.toml:15`; 42879a8 exists on sxr main history) and holds a registered contract row + schema at `/home/sprime01/projects/sea-rs/crates/sea-forge-realitytrace/contracts/evidence-recorded.record-kind.psv` and `evidence-recorded.v1.schema.json`, conformance-tested at `tests/evidence_recorded_contract.rs:33-77`. [VERIFIED]
- **What nt07 world-ref changed** (branch `fix/nt07-world-ref`, commits `55e496b` + `da47df5`, NOT on main e314487): `evidence_recorded_parts` now reads an optional `payload.world_ref` from the E8, refuses a non-pinned value (`is_world_ref`), refuses a `scope.world_ref` claim that disagrees with the payload, and persists the pinned world into the committed envelope's `scope` (`git diff e314487..da47df5 -- sxr-core/src/evidence_record.rs`, +30 lines); adds the NT-07 cross-repo proof fixture example `sxr-cli/examples/nt07_persist.rs` (145 lines: enforces `ledger.db` path shape, enrollment agreement, E8 schema version, pinned `payload.world_ref`, lowercase-sha256 idempotency key, then appends under the writer lock) and a test proving "recorded world survives ledger append and export" (`sxr-cli/tests/ledger_read_only.rs`, +~108 lines). Effect: an `evidence.recorded` row becomes world-stamped in storage; E7 ingestion **already required** a pinned `world_ref` in the payload and drift-checks it against the locally pinned world (proof_ingest.rs:195-215; `local_world_ref` equality in evidence_emit.rs:338-342). On main today, non-E8 runtime records carry no world stamp (`runtime_scope` has no world field, envelope.rs:244-268). [VERIFIED]

### Q8. Independence guarantees — covered vs not covered

- **Explicitly covered** (all [VERIFIED] from code/tests): immutable expectation frozen before observation (README core principle, README.md:82-120; enforced by predecessor rules in `record_kinds.csv` — `evidence.created` requires a committed observation plus predeclared binding/rule; `claim.made` is "asserted, not evidenced"); dense hash chain with per-row and tail verification; single-writer durability; envelope validation against a pinned external schema; classifier-by-shape (never exit code) for DomainForge output; re-submission with different expectations refused (`Refusal::ClaimMismatch`, proof_ingest.rs:26); projections byte-identical across rebuilds; content digests of the **enrolled working tree** (`tree_digest`) recorded before verifier execution; raw verifier stdout digested and persisted; CAS-verified materialization of large representations; first-claim-wins idempotency (`ledger.rs:385` "concurrent duplicate append under idempotency_key … writer lock must be held").
- **Explicitly NOT covered**:
  - No artifact/document knowledge object: RealityTrace records **run observations**, verifier streams, interaction events, and comparison digests. There is no notion of an arbitrary working file or document being tracked as a first-class evidence object. The only file-level content digests are (a) the whole-tree `target_digest` of the enrolled repo at verification time and (b) `stdin_sha256` / stdout digests of ingested streams. Per-file or per-document digests of human/agent work products are absent. [VERIFIED — searches: `grep -rn "working file|working_file|document"` over sxr-core (no semantic hits); observation/envelope builders read in full]
  - No verdict authority: "RealityTrace owns the structured comparison … The auditor owns the verdict" (`/home/sprime01/projects/sea-rs/crates/sea-forge-realitytrace/src/lib.rs:5-9`); the Settlement Receipt is issued by SEA-Forge and "RealityTrace defines no receipt contract" (`/home/sprime01/projects/sxr/GLOSSARY.md:27-30`).
  - Identity independence: repo/checkout identities are minted ULIDs, never derived from Git properties (AC-IDENTITY-001, architecture.md:157).
  - Unsigned in S1: interaction events are explicitly unsigned (`emitter` absent by design, `/home/sprime01/projects/cognate/packages/realitytrace/src/interaction-event.ts:1-3`); `writer_identity_ref` is only `'sxr@<host>/<pid>'` or a daemon id (schema.rs:26) — there is no cryptographic signer identity on records.

### Q9. Tests and CLI subcommands

- **CLI subcommands** (bin `realitytrace`, `/home/sprime01/projects/sxr/sxr-cli/src/main.rs:38-114`): `repo`, `semantic`, `snapshot` (create), `question`, `threshold`, `run`, `plan`, `contract` (import), `verify` (run), `evidence`, `claim`, `settlement`, `ingest` (stdin; formats cargo-json family + `agent-event-v1`), `ledger` (verify/export/history), `query` (evidence), `projections` (status/rebuild/export/export-anti-collapse-corpus), `spool`, `await`, `doctor`, `queue`, `daemon`, `delta`, `diagnostic`, `residual`, `explain`, `context`, `observed` (ingest/derive/compare). [VERIFIED]
- **Tests**: sxr-core 8 files (envelope build, chain, thresholds, E7/T07, E8/T08, evidence.recorded, world-loop e2e, FDE contracts, AC-CORE-001 purity); sxr-ledger 3 (append/chain, tail windows, destructive recovery); sxr-df 3 suites where `real_binary_tests.rs` is **opt-in via `SXR_TEST_DOMAINFORGE_BIN`** and otherwise committed fixtures pin the binary output contract (real_binary_tests.rs:1-9); sxr-cli 11 (slice3/4/5/6 proof parity, e2e, read-only ledger, agent event, observed, compare, revision, command verifier); sxr-observed 3 (WP16/17/18). Proof scripts exist under `/home/sprime01/projects/sxr/proof/` (gate1, red-green, slice0b-gate1, slice3-6) but were not run. [PARTIAL — read, not executed]

### Q10. Versioning and compatibility rules for records

- [VERIFIED] The ledger row schema is **frozen at v1**: `SCHEMA_VERSION = 1`, guarded by SQLite `user_version`; "The `ledger` table shape is frozen at v1; only derived tables may evolve (`projection_version`)" (`sxr-ledger/src/schema.rs:5-10`). `record_version` is `const "sxr-record/v1"` in the JSON schema (`/home/sprime01/projects/sxr/schemas/sxr-record-v1.json:23`) and `SXR_RECORD_VERSION` in code (types.rs:4). Canonicalization is const `sxr-canonical-json/v1`, hash algo const `sha256`.
- [VERIFIED] The record-kind registry is a **closed enum of 26 kinds** compiled from `sxr-core/src/record_kinds.csv`; unregistered kinds are rejected (`validate_record_kind_conformance`, envelope.rs:222-242; registry doc `/home/sprime01/projects/sxr/docs/reference/record-kinds.md:53-56`). Each kind pins `envelope_kind`, required subject-ref prefixes, allowed predecessors, and authority class (record_kinds.csv).
- [VERIFIED] The CEP envelope schema itself is consumed, never edited, pinned to an upstream commit (embedded_schema.rs:1-10). Because `entry_hash` covers `record_version` and the hashed field set (chain.rs:24-41), **adding a field to the hashed struct or changing record_version breaks hash verification for old rows** — the chain is preserved across versions only by keeping the v1 formula and `record_version` fixed; there is no dual-version read path in the code. New optional payload content rides inside `payload` (e.g. `extensions`) without touching the chain, since only `payload_hash` binds the payload bytes — this is the de-facto mechanism the nt07 branch used to add `world_ref` to `evidence.recorded` payloads and scope without a schema bump. [PARTIAL — the mechanism is established from the hash formula and the nt07 diff; no written compat policy document was found stating "add optional fields only inside payload/extensions" (searched `docs/reference/schemas.md`, `docs/architecture/data-storage.md`, `docs/subsystems/*` — they describe the frozen schema but not a field-evolution rule). What would settle it: a maintainer statement or a spec in `contracts/` / `schemas/cep-semantic-envelope.mapping.md` lineage.]

---

## 4. Evidence index (claim → anchor → tag)

| # | Claim | Anchor | Tag |
|---|---|---|---|
| 1 | `.sea` grammar is Pest, 582 lines, 28 declaration kinds | `domainforge-core/grammar/sea.pest:1-582`; `src/parser/mod.rs:6` | VERIFIED |
| 2 | README canonical payment example | `/home/sprime01/projects/domainforge/README.md:53-77` | VERIFIED |
| 3 | Typed contract fixture example | `fixtures/sea_forge_interaction_i1_i3/types.sea:1-17` | VERIFIED |
| 4 | Envelope schema versions `domainforge-semantic-envelope/v1` etc. | `src/application/envelope.rs:15-16`; `src/application/resolve.rs:16-18` | VERIFIED |
| 5 | ConceptId = UUIDv5(namespace::name) | `src/concept_id.rs:9-18` | VERIFIED |
| 6 | world_ref grammar + verification + catalog | `src/application/world.rs:8-10, 101-138, 157-190, 340-433` | VERIFIED |
| 7 | 11-field identity preimage, scheme `v2-full-preimage` | `world.rs:285-335`; `docs/reference/sea-application-contract.md:936-943` | VERIFIED |
| 8 | `scope.world_ref` pinned only for valid models | `src/application/envelope.rs:1350-1381` | VERIFIED |
| 9 | world_ref golden vectors + cross-surface tests | `tests/world_ref_tests.rs`, `tests/world_ref_golden_tests.rs`, `tests/cep_snapshot_world_tests.rs:184-188` | VERIFIED (read) |
| 10 | No external-artifact references in grammar/model | `sea.pest` (no uri/digest rules); `envelope.rs:113-127` | VERIFIED (absence) |
| 11 | CEP emission references only its own source set + cas:// self | `envelope.rs:1403-1447, 1574-1583`; `src/cli/envelope.rs:52-55` | VERIFIED |
| 12 | CLI subcommands | `src/cli/mod.rs:34-69` | VERIFIED |
| 13 | LSP capabilities + 0.19.0 pin | `domainforge-lsp/src/capabilities.rs:15-49`; `domainforge-lsp/Cargo.toml:14-15` | VERIFIED |
| 14 | Language evolution 10-condition policy | `docs/reference/sea-language-evolution-policy.md:1-57` | VERIFIED |
| 15 | sea-rs adapter pins `=0.22.0`; 8 consumer crates | `crates/sea-forge-domainforge/Cargo.toml:14`; consumer Cargo.tomls | VERIFIED |
| 16 | sea-rs world binding recomputes digest, fails closed | `crates/sea-forge-domainforge/src/world.rs:1-20` | VERIFIED |
| 17 | Horizon closure-based pin, not full-preimage | `Horizon/src/adapters/semantic.ts:45-60`; `domainforge/GLOSSARY.md:37-40` | VERIFIED |
| 18 | cognate adapter pinned 0.22.2, requires `Graph.parseSourceMap` | `cognate/packages/domainforge/package.json`; `src/index.ts:99-107` | VERIFIED |
| 19 | workbench installs DF CLI 0.22.0, keeps `.sea` + validation evidence | `cognate-workbench/justfile:64-65`; `.sea/interaction/validation/domainforge-output.txt` | VERIFIED |
| 20 | LedgerRow 15 frozen fields; STRICT SQLite v1 | `sxr-core/src/types.rs:64-83`; `sxr-ledger/src/schema.rs:5-29` | VERIFIED |
| 21 | Envelope builder: closed sections, integrity block | `sxr-core/src/envelope.rs:41-64, 149-217` | VERIFIED |
| 22 | Scope key closure (no case/assignment/trace_id) | `sxr-core/src/envelope.rs:244-268` | VERIFIED |
| 23 | tree_digest before verify; stdout persisted by digest | `sxr-verify/src/digest.rs:11-41`; `sxr-cli/src/commands.rs:1034-1041, 2889-2893` | VERIFIED |
| 24 | Chain formula + tail semantics | `sxr-core/src/chain.rs:7-90`; `sxr-ledger/src/ledger.rs:442-454` | VERIFIED |
| 25 | Writer flock, outbox, CAS, XDG layout | `sxr-ledger/src/writer_lock.rs:2-30`; `architecture.md:136-147` | VERIFIED |
| 26 | sxr CLI subcommands | `sxr-cli/src/main.rs:38-114` | VERIFIED |
| 27 | Retrieval: query evidence / projections tables / FTS5 / ledger read API | `sxr-cli/src/main.rs:600-636`; `sxr-cli/src/projections.rs:19-219`; `sxr-ledger/src/ledger.rs:220-460` | VERIFIED |
| 28 | Adapter classification by shape, not exit code | `sxr-df/src/adapter.rs:1-25`; `sxr-core/src/types.rs:126-176` | VERIFIED |
| 29 | Verification contract import (profile + predecessor rule) | `sxr-cli/src/commands.rs:348-430`; `domainforge/src/application/verification_contract.rs:1-24` | VERIFIED |
| 30 | E7 required fields + ClaimMismatch first-claim-wins | `sxr-core/src/proof_ingest.rs:32-60, 195-215, 26` | VERIFIED |
| 31 | E8 difference object digests + world pin equality | `sxr-core/src/evidence_emit.rs:210-260, 338-342, 414-415` | VERIFIED |
| 32 | sea-rs pins sxr-core 0.3.0 rev 42879a8 + registered contract | `crates/sea-forge-realitytrace/Cargo.toml:15`; `contracts/evidence-recorded.*`; `tests/evidence_recorded_contract.rs:33-77` | VERIFIED |
| 33 | nt07: world persisted into evidence.recorded scope; not on main | `sxr@fix/nt07-world-ref (da47df5):sxr-core/src/evidence_record.rs` diff; `sxr-cli/examples/nt07_persist.rs`; `sxr-cli/tests/ledger_read_only.rs` | VERIFIED |
| 34 | Ledger schema frozen at v1; record kinds closed at 26 | `sxr-ledger/src/schema.rs:5-10`; `docs/reference/record-kinds.md:53-56`; `sxr-core/src/record_kinds.csv` | VERIFIED |
| 35 | No written field-evolution/compat policy doc | searches listed in §5 | PARTIAL/absence |
| 36 | No per-document/working-file digest capability in sxr | builders read in full; absence searches | VERIFIED (absence) |
| 37 | RealityTrace digests whole enrolled tree only at verify time | `sxr-cli/src/commands.rs:1034-1036` | VERIFIED |
| 38 | Records unsigned; writer identity is host/pid | `sxr-ledger/src/schema.rs:26`; `interaction-event.ts:1-3` | VERIFIED |
| 39 | sxr-df pin `0.22.0` frozen constant + version gate | `sxr-df/src/lib.rs:11-24`; `adapter.rs:79-99` | VERIFIED |
| 40 | Real-binary sxr-df tests opt-in via env | `sxr-df/tests/real_binary_tests.rs:1-9, 28-60` | VERIFIED (read) |

---

## 5. Absent / unverified

Searched and found **absent** in DomainForge (evidence of absence):
- Any artifact / document / knowledge-object entity, ID grammar, or storage: `grep -rni "knowledge object|knowledge_object|KnowledgeObject"` and `artifact-native` over `domainforge-core/src` and docs — zero hits; "artifact" only in the projection sink sense. No URI/digest/path rule in `sea.pest`.
- Any database or persisted model store in DomainForge.

Searched and found **absent** in RealityTrace main (e314487):
- `case`, `assignment`, or `trace_id` fields in scope or payloads (`runtime_scope` closure; builders). Correlation exists only via `extensions.cognate` and `godspeed.interaction_event`.
- `world_ref` on runtime records other than E8 (and on the nt07 branch, the persisted `evidence.recorded` scope). `snapshot create` on main does not pass `--world-name` — the DomainForge world-pinning flag exists but the sxr main snapshot path never sets it (`grep world_ref sxr-cli/src/commands.rs` → zero hits; `SnapshotCmds` has only `--repo`).
- Any signature/actor identity beyond `created_by` strings and `writer_identity_ref` host/pid.
- A per-file/per-document digest mechanism (only whole-tree `target_digest` and stream digests).

Unverified / would be settled by:
- Test execution (forbidden in this task): DomainForge suites (23.8k LOC), sxr suites, proof scripts in `/home/sprime01/projects/sxr/proof/`.
- Whether the nt07 and chrono branches will be merged, and whether sxr 0.5.0 main re-adopts the world-stamp work (the branch predates the 0.5.0 refactor).
- The record-field evolution policy (claim 35 above).

---

## 6. Observations

1. **Duplication of the world_ref grammar in three codebases, sanctioned.** DomainForge `world.rs` defines it; sxr-core `world_ref.rs` re-implements syntax/equality only, explicitly disclaiming digest verification (`sxr-core/src/world_ref.rs:1-7`); SEA-Forge recomputes digests via the real crate (`sea-rs/crates/sea-forge-domainforge/src/world.rs:1-7`). Horizon deliberately uses a different (closure-only) equality (`semantic.ts:52-59`). Three equality regimes coexist by design, per `domainforge/GLOSSARY.md:37-40` — an architecture step must not assume one uniform world-pinning semantics.
2. **Version skew is real**: domainforge-lsp pins 0.19.0, sea-rs pins 0.22.0, sxr-df pins 0.22.0, cognate pins 0.22.2 npm, Horizon/workbench gate on the 0.22.0 binary. The chronolo→time migration is merged into df-leap/df-rp-minor lineage (#188) but the checked-out main of `/home/sprime01/projects/domainforge` (c79de94) still uses chrono 0.4 (`domainforge-core/Cargo.toml:31`).
3. **Stale build artifacts committed at the DomainForge repo root** (`index.node` 22 MB dated 2025-11-07, `sea-core.linux-x64-gnu.node` dated 2025-06-16) — dead weight, not referenced by current package layout.
4. **The nt07 world-stamp and the sxr chrono removal both sit unmerged on 0.3.0-era branches** while sxr main advanced to 0.5.0 with a large new `sxr-observed` surface; any design that assumes `evidence.recorded` rows carry a persisted `scope.world_ref` is describing branch behavior, not main.
5. **CEP is the actual interchange contract, and it is one-way typed**: DomainForge emits `semantic_snapshot` + `work_request`; sxr consumes both and emits records/observations; SEA-Forge consumes sxr's E8 via the pinned `sxr-core` library. There is no channel in which DomainForge consumes RealityTrace or SEA-Forge state.
6. **The evidence chain is content-digest-based, not document-based**: working documents are never first-class; only tree digests, stream digests, and canonical-model digests are recorded. Anything "artifact-native" at the document level would be new surface in both systems.
7. **Envelope schema strictness differs by side**: DomainForge envelope Rust structs use `deny_unknown_fields` (envelope.rs:27 etc.), sxr refuses unknown agent-event fields (agent_event.rs:7-9), but the CEP envelope itself allows producer extensions only in `extensions` (sxr refuses caller `--extensions` claiming the reserved `domainforge` key, commands.rs:2811-2819).
8. **RealityTrace's read API is thin**: one generic query (`query evidence --repo --entity`); everything else is projections/FTS5 tables rebuilt from the ledger, or library reads. Any richer retrieval for knowledge work would build on the projection layer, not on existing query commands.
