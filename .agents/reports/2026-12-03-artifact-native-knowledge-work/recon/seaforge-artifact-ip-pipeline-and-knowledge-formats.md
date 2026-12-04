# Recon: SEA Forge artifact-IP pipeline and knowledge formats

Read-only reconnaissance for "artifact-native human-agent knowledge work in the GodSpeed environment".
All paths absolute; `sea-int` = /home/sprime01/projects/_wt/cog-os/sea-int (branch integration/cognitiveos-108 @ 9bce7acd, primary/newest); `main` = /home/sprime01/projects/sea-rs @ 2f2ef65c (branch main). No repository was modified; the only file written is this report.

## 1. Baseline inspected

- main: `git rev-parse` = 2f2ef65c2cc961e3451421d28895e764edeee27b, branch `main`, commit 2026-11-19 "docs(egm): add CognitiveOS convergence design package". [VERIFIED, git log -1]
- integration: 9bce7acda691522214a5f089406793d71a158944, branch `integration/cognitiveos-108`, commit 2026-12-03 08:35 "chore(agents): configure skills tracker/domain docs and convergence records". [VERIFIED]
- `git log --oneline main..integration/cognitiveos-108` = 147 commits. [VERIFIED]
- Other worktrees present but not needed: t1a-sea, t2-sea, .tmp/cog108-116-sea, .tmp/cog108-sea-replay.
- Root AGENTS.md: main 175 lines / 10,495 bytes; integration 189 lines / 10,945 bytes. Both state at line 133: "Hard cap for this file: fewer than 150 lines and no more than 32 KiB" — both files exceed the stated line cap (the graft block appended at the end is the likely cause). Contradiction, see Observations.

## 2. Crate inventory (integration worktree unless noted; LOC = non-blank lines in *.rs)

| Crate | LOC main | LOC int | Purpose (from Cargo.toml description + code) |
|---|---|---|---|
| sea-forge-core | 4,926 | 5,945 | Kernel types and lifecycle: Case, PlanItem, EvidenceRecord, ArtifactDescriptor/Type/Stage, SemanticEnvelope (types.rs) |
| sea-forge-cli | 14,529 | 14,888 | One-shot CLI: run, artifact synthesize/productize/capitalize/attest, receipt-relay, ledger verify/repair/prove/replay |
| sea-forge-case-runner | 6,648 | 14,650 | Case mutation ops + advancement shared verbatim by CLI and SFWP server; cell episodes; WP-22 promotion saga (promotion.rs, integration only) |
| sea-forge-authority | 21,237 | 25,886 | Authority fabric: policy, identity, verdicts; CEP module with world_pin (integration) |
| sea-forge-server | 51,139 | 66,664 | Concurrent case server; SFWP v1 over Unix socket; field-case verbs; authority_settle_receipt |
| sea-forge-artifact-ip | 6,916 | 6,915 | Artifact-to-IP registration and transition validation (M8 overlay). Single lib.rs (~151 KB), 2 files |
| sea-forge-sandbox | 15,761 | 15,972 | Sandbox backends (Landlock/Seatbelt), workspace path safety, safe_write_within |
| sea-forge-ledger | 5,063 | 5,438 | Append-only hash-chained ledger, MMR-committed, signed (sha256-v1 domains) |
| sea-forge-changeset | 1,470 | 1,470 | Git-backed transactional workspaces: capture_base/export_base/collect/validate/promote |
| sea-forge-cell | 1,577 | 1,576 | SeaCell federation: cell identity, bundle export/import (spec-full §7.4) |
| sea-forge-domainforge | 1,683 | 1,683 | First-party adapter over pinned external domainforge-core; load_validate/project; WorldRegistry |
| sea-forge-spec-pipeline | 1,159 | 1,159 | Spec-to-code pipeline and DomainForge projections |
| sea-forge-self-model | 1,850 | 1,849 | Genesis self-model: bundles models/seaforge-system@0.1.0.sea, snapshots (spec-adlc-thoth E11) |
| sea-forge-thoth | 2,455 | 2,455 | Typed governed epistemic interface; `thoth.ask` SFWP verb |
| sea-forge-realitytrace | 1,672 | 3,777 | Evidence consumer bridging SEA-Forge ledger to RealityTrace (sxr-core) |
| sea-forge-evidence | 181 | 229 | JsonlEvidenceWriter + capture_file/capture_bytes/record_captured_digest |
| sea-forge-settlement | 1,642 | 1,917 | Settlement evaluation + declarations (LocalSettlementAuthority, SweSeed) |
| sea-forge-trace | 444 | 493 | Trace event recording (trace.jsonl) |
| sea-forge-planner | 4,662 | 4,747 | Case plan construction |
| sea-forge-capability | 2,878 | 2,878 | Capability memory and extension validation (promotion policy used by M8) |
| sea-forge-extension | 1,615 | 1,631 | Extension descriptor and registry contracts |
| sea-forge-runtime | 1,002 | 1,002 | Command execution runtime |
| sea-forge-agent | 3,882 | 3,882 | Governed HTTP agent provider adapters |
| sea-forge-os | 2,342 | 2,767 | Windows FFI; only crate allowed unsafe |
| sea-forge-domain | 39 | 39 | Intent vocabulary placeholder (39 LOC, nearly empty) |

Workspace members: 25 on both branches (Cargo.toml:3-29 integration).

## 3. Findings by question

### Q1. Artifact IP pipeline

Everything lives in `sea-int/crates/sea-forge-artifact-ip/src/lib.rs` (single ~151 KB file; module doc lines 1-2: "Artifact-to-IP recognition overlay (M8). Ledger records are the only truth; catalog and capital files are deterministic views rebuilt from them."). Types it consumes from sea-forge-core:

- `ArtifactType {SeaModel, GeneratedContract, EvidenceFile, Other}` — sea-int/crates/sea-forge-core/src/types.rs:686-691.
- `ArtifactStage {Cognitive, Intellectual, Product, Capital}` — types.rs:694-699. This is the real tier progression matching the question's "cognitive/intellectual/product/capital".
- `ReviewStatus {Draft, Reviewed, Approved, Capitalized}` — types.rs:702-707.
- `ArtifactDescriptor {artifact_id, artifact_type, stage?, producer{entity,process,run,plan_item}, owner, license, review_status, source_refs, content_sha256, pre_mint_identity}` — types.rs:716-727.

Registration [VERIFIED code+tests / PARTIAL wiring]:
- Pure construction: `register` (lib.rs:1303-1357) canonicalizes derived_from, refuses path separators in artifact_id ("must be a safe single-segment filename", lib.rs:1310-1323), requires non-empty source_evidence_refs and source_run_ids ("verified work-product evidence is required", lib.rs:1324-1329).
- `register_verified` (lib.rs:1369-1417) accepts only an `EvidenceRecord` with `kind == EvidenceKind::Artifact`, `uri` starting `artifacts/`, a sha256, an `artifact` descriptor in metadata, and run/digest agreement with the descriptor.
- Ledger append: `append_registration` (lib.rs:1419-1496) opens the `artifact-ip` ledger stream, verifies it, then resolves the EvidenceRecord **from any verified ledger on disk** by record kind `artifact_evidence` (lib.rs:1429-1445, comment: "the pipeline is the sole producer of artifact_evidence").
- **Trigger: explicit only.** Nothing registers automatically. The wiring break: grep over all non-test crates finds **no production writer of the `artifact_evidence` or `run_evidence` ledger record kinds** — they are committed only inside M8 tests (`crates/sea-forge-artifact-ip/tests/conformance_m8.rs:37-64`, `crates/sea-forge-cli/tests/conformance_m8_artifact.rs`). Run evidence produced by real runs is file-based (`evidence.jsonl` per run, `JsonlEvidenceWriter`, sea-int/crates/sea-forge-evidence/src/lib.rs:46-126) plus `authority_evidence` ledger records (sea-int/crates/sea-forge-cli/src/pipeline.rs:414-420). The chain producer->contract->consumer->persistence breaks at producer: registration cannot be driven end-to-end from a real run today.

Identity and ID grammar [VERIFIED]:
- `content_identity(artifact_type, content_sha256) = hash_canonical({artifact_type, content_sha256})` — lib.rs:1296-1301.
- `identity_scheme: "artifact-identity-v2"` — lib.rs:1340.
- `lineage_id`: for root artifacts equals content_identity (lib.rs:1337, invariant lib.rs:3611-3617); a derived artifact inherits the single shared lineage of its sources — all derived_from must resolve to registered artifacts sharing one lineage, else `artifact_lineage_error` (lib.rs:1454-1489).
- artifact_id itself has **no minted grammar**: any safe single-segment string (lib.rs:1310-1323). Run-time capture mints `art_<6 hex>` ids via `random_id("art")` (sea-int/crates/sea-forge-evidence/src/lib.rs:203; core ids.rs:38-40). Other ids are timestamped (`run_YYYYMMDDTHHMMSSZ_<6hex>` 27 chars, ids.rs:28-53, validator ids.rs:57-79).

Lineage / derivation [VERIFIED]:
- Registration-level: derived_from with single-lineage rule above.
- Transition-level: `TransitionKind {Synthesize, Productize, Capitalize}` (lib.rs:32-36), `TransitionMode {Derive, Promote}` (lib.rs:40-43). Legal edges enforced: Synthesize Cognitive->Intellectual, Productize Intellectual->Product, Capitalize Product->Capital (`validate_transition_shape`, lib.rs:1558-1630). Derive requires exact source set == derived_from, new result artifact id, new output content identity, no self-source (lib.rs:1593-1616). Promote must preserve exactly one artifact and its content identity (lib.rs:1580-1592). Capitalize additionally requires Promote mode + non-empty value_evidence_refs + rights_profile_ref + semantic_refs + semantic_model_ref (lib.rs:1617-1628), and approver != actor plus strong settlement declarations (lib.rs:1637-1642). Each token carries `stage_gate_results` with basis "governed_case_settled" (lib.rs:1520-1524) and a canonical `transition_hash` (lib.rs:1548-1556). "No-teleport" boundary: `validate_before_transform` / `validate_proposal_before_transform` (lib.rs:1654-1680) must be called before any transform.

Maturity tiers and transitions [VERIFIED code+tests; CLI end-to-end tested]:
- CLI subcommands: `sea-forge artifact synthesize|productize|capitalize <input-json>` and `sea-forge artifact attest <artifact_id>` — declared sea-int/crates/sea-forge-cli/src/main.rs:368-391, dispatched main.rs:887-935.
- A transition runs a **normal settling case**: `transition_command` (sea-int/crates/sea-forge-cli/src/commands/artifact.rs:21-236) writes a proposal plan under `artifact-transition-plans/`, runs it through plan_pipeline, optionally with an approval extension that seals a `PendingArtifactTransition` before awaiting approval (artifact.rs:109-156; resume path commands/resume.rs:166-1282 with terminal statuses Rejected/Expired/Completed, lib.rs:490-516).
- Gate profiles: `ArtifactGateProfile` (lib.rs:1271-1294) with required_metadata, evaluator_refs/thresholds, semantic_reference_classes, required_rights_review, required_settlement_strength, qualifying_value_evidence_kinds, requires_approval, attestation_mode; stored/read via store/resolve/read_gate_profile (lib.rs:3336-3430).

Rights [VERIFIED code+tests]:
- `RightsProfileRecord` (lib.rs:185-197) with authority decision ref/hash and action hash; canonical reserved action `review_artifact_rights` (lib.rs:199-212); `authorize_rights_profile` requires an Allow `authority_decision` ledger record whose payload hash matches (lib.rs:227-262); append_rights_profile lib.rs:2145-2209.

Attestation and digest binding [VERIFIED]:
- `authorize_attestation` matches an exact reserved action `attest_artifact_identity` carrying `{artifact_id, content_identity, descriptor_hash, ledger, degraded_mode}` (lib.rs:3462-3514) — the attestation binds to the registration's content digest and descriptor hash by construction.
- `DefaultArtifactAttestor` commits record kind `artifact_identity_attestation` into the requested ledger stream and returns ref `ifl:token:{ledger_id}:{append_ordinal}` (lib.rs:3519-3532). `AttestationPolicy::{Required, PreMintOnly}` (lib.rs:3535-3538); Required forbids degraded mode; PreMintOnly degrades to `IdentityStatus::PreMint` with explicit controls (lib.rs:3545-3578). Rebuild cross-checks every attestation against the registration (content_identity + descriptor_hash must match; lib.rs:3908-3924). CLI attest: commands/artifact.rs:250-303. So identity assurance rises `ifl:hash` (pre-mint) -> `ifl:token` (attested), as spec-full E10 states (sea-int/.agents/specs/spec-full.md:106).

Lifecycle [VERIFIED]:
- `LifecycleStatus {Active, Superseded, Retired, Quarantined}` (lib.rs:47-52); `ArtifactLifecycleRecord` bound to an authority decision (lib.rs:82-96); `rebuild_with_lifecycle` enforces append-order previous==current transitions (lib.rs:3844-3871). Test: conformance_m8.rs:1048 "retirement preserves capital maturity and ignores forged view".

Value evidence [VERIFIED code / PARTIAL producer]:
- `ValueEvidenceRef/Record/SourceRecord` (lib.rs:152-182). Stated invariant lib.rs:149-150: "Capital value must be demonstrated outside the case that produced the artifact, never by a mutable counter." `validate_value_evidence_source` (lib.rs:2315-2385) requires a different case, ledgered `run_evidence` records whose metadata carry `canonical_value_evidence_kind`, and an accepted `settlement_event` in the source case. As with `artifact_evidence`, no production writer of `run_evidence` exists (grep across crates: only artifact-ip lib.rs and tests).

Persisted form and views [VERIFIED]:
- Truth: `artifact-ip` ledger stream (LedgerStream::open(root, "artifact-ip", actor)) holding record kinds `artifact_registration`, `artifact_transition`, `artifact_lifecycle`, `artifact_identity_attestation`, gate profiles, rights/value records (lib.rs:3885-3891, 3969-3985).
- Deterministic views: `artifacts/catalog.jsonl` (state lines) and `ip/capital/<artifact_id>.json` for Capital-stage artifacts, fully rebuilt and overwritten by `rebuild_materialized_views` (lib.rs:3875-3967); stale `artifacts/state.json` is deleted (lib.rs:3941-3945). spec-full.md:162-164 documents these paths.

Working object vs governed artifact revision [VERIFIED]:
- A **working object** is a run-scoped captured artifact: bytes under `runs/<run_id>/artifacts/`, an `EvidenceRecord` (kind Artifact, uri `artifacts/<name>`, sha256) in the run's `evidence.jsonl`, with an `ArtifactDescriptor` embedding `pre_mint_identity = "ifl:hash:" + sha256(canonical identity_input)` (sea-forge-evidence src/lib.rs:191-235) and an `ArtifactRef {evidence_id, artifact_id, pre_mint_identity}` in the run's `semantic-envelope.json` (core types.rs:1299-1324; checked by `just proof`, justfile:906-908).
- A **governed artifact revision** is a ledgered `ArtifactRegistrationRecord` in the `artifact-ip` stream (version "0.2", lineage_id, content_identity, descriptor_hash, owner, license, review_status, case_id, derived_from; lib.rs:99-120). The step from working object to governed revision is exactly `append_registration`, and it is not reachable from a live run because nothing produces the required `artifact_evidence` ledger records outside tests (see Registration above).

Server exposure [VERIFIED absence]:
- sea-forge-server does **not** depend on sea-forge-artifact-ip (grep of server Cargo.toml and src: exit 1). The SFWP catalog (sea-int/crates/sea-forge-server/src/sfwp/mod.rs:117-296) has no registration/transition/attest verb. The server's `artifact.get` (sfwp/mod.rs:292, impl sfwp/case_mutations.rs:650-716) is a different, unrelated capability: content-addressed read by 64-hex sha256 over evidence records already committed in the cell, 4 MiB ceiling, integrity re-check.

### Q2. Governing specs and ADRs

Under `sea-int/.agents/specs/` (artifact/evidence/settlement/identity-relevant, one line each):

- `spec-minimum.md` — minimum governed lifecycle slice (plan -> authority -> sandbox -> trace -> evidence -> settlement -> semantic envelope); §12.2 defines proofs P1-P4b.
- `spec-full.md` — full substrate; §E10 (line 106) normatively defines the artifact-to-IP pipeline (stages, synthesize/productize/capitalize, derive/promote, IFL attestation, SoD capitalization, value evidence, no teleport); persisted paths (lines 162-164); SOD rules incl. `capitalization_requester_approver` (line 325).
- `spec-adlc-thoth-minimum.md` — Genesis self-model .sea + Thoth governed epistemic interface (E11/E13); requires spec-full green through M8.
- `Shell-SPEC.md` — project shell/foundation (gates, secrets, CI), no runtime.
- `spec-server-request-admission.md` — server request admission contract.
- `cep-world-ref-migration.spec.md` — migration of world_ref verification onto DomainForge WorldRegistry (Stages; world.rs cites "Stage 4", server world_pin.rs cites "Stage 9").
- `fde-field-case-storage.spec.md` — WP-21B storage: readers pin one published generation for their whole view; ADR-015 companion.
- `security-acceptance-v1.spec.md` / `security-implementation-v2.spec.md` — frozen security obligations feeding RealityTrace proofs.
- `godspeed.casework-cognitive-environment-spec.yaml`, `casework-live-cursor-v4-spec.yaml` — cognitive environment UI + live cursor journal (design plane).
- `atomic-ui-model/views/artifact_maturity_pipeline.yaml` — UI view spec for the maturity pipeline (design only).
- `behavioral-interaction-proof/` — journey catalog CJ01-CJ12 + python proof engine (spec-side).
- `e2e-preregistration.yml`, `sea-forge-trusted-daemon-target-spec_v0.1.0.yml`, `frontend/*` — support specs.
- `spec/CEP-0008-semantic-envelope.md` (Draft 0.1.0) — CEP semantic envelope: envelope identity/boundary/profile/completeness; §16.5 RFC 8785 canonical-JSON digest vectors referenced by contracts/fde.
- `spec/CEP-0009-benchmark-model.md` (Draft) — CEP benchmark model.

`contracts/fde/` (integration): 11 frozen hand-authored JSON Schema contracts + fixtures + `DIGESTS` (`contracts/fde/README.md`): frozen-reference.v1, anchor.v1, case-record-append.v1/v2, case-record-kinds.v1, field-case.v1, execution-episode-ref.v1, delegation-link.v1, continuation.v1, reserved-operation.v1, assignment.v1. Hash rule: "every digest is SHA-256 over the RFC 8785 canonical JSON of the stated value" (contracts/fde/README.md, "Hash rule"). Consumers vendor by digest (`scripts/check-fde-contract-digests.sh`).

ADRs under `sea-int/docs/decisions/` (main has ADR-001..014 only; integration adds three):

- ADR-001 DomainForge as semantic engine; ADR-002 audit-remediation dependencies; ADR-003 public/persisted contract deltas; ADR-004 Workbench stack; ADR-005 SFWP schema generation; ADR-006 replace GodSpeed casework UIs (removal only after parity/conformance gates); ADR-007 core renderer three dependency; ADR-008 casework Live Cursor V4; ADR-009 semantic cell execution (DomainForge+OPA+OpenShell+SEA-Forge); ADR-010 security acceptance v1; ADR-011 security enforcement boundaries; ADR-012 RealityTrace security evidence contract; ADR-013 workload boundaries/lifecycle; ADR-014 unix-socket containment.
- ADR-015 exists twice on integration: `ADR-015-ledger-signing-key-version.md` and `ADR-015-versioned-field-case-storage.md` (duplicate ADR number; the latter is the Field Case atomic publication ADR, "readers and staged publisher implemented, production activation awaits OS-reset qualification").
- ADR-016 `minimal-settlement-receipt.md` — fail-closed `authority_settle_receipt` CEP verb: first-call, final-only, integrity-checked receipt projection.
- ADR-017 `execution-profile-boundary.md` — bind a Cognate capability allow to one execution-profile digest (`execution_profile_digest` claim; `launchPlanDigest` vs stable `executionProfileDigest`).

Also `docs/sop/GS-FDE-SOP-001-v0.4.1.md` (Field Case SOP; its sha256 is pinned in code at sea-int/crates/sea-forge-core/src/field_case.rs:13).

### Q3. `.sea` semantic representations and DomainForge inside sea-rs

- `.sea` sources in the repo (integration): `models/seaforge-system@0.1.0.sea` (Genesis self-model, "shipped content; installations reference, never edit", file head), `models/adlc-odi-case@0.1.0.sea`, `.sea/interaction/interaction-model.sea` (119,849 bytes plus README/journey grammar/canonicalization matrix — the GodSpeed interaction model corpus; +1,792 lines new on integration), `.agents/specs/adlc_odi_seaforge_case_kg_seed.sea`.
- Crate `sea-forge-domainforge`: first-party, side-effect-free adapter over the external pinned crate `domainforge-core`. Version pin: main Cargo.toml:13 `=0.22.0`; integration `=0.23.0`. API: `load_validate(SeaSourceSet) -> DomainModel` and `project(model, kind)` into CALM/RDF/KG maps (crates/sea-forge-domainforge/src/README.md Interface section). Input bounds MAX_SOURCE_COUNT 64 / 1 MiB / depth 16 / 10k AST nodes.
- `DomainModelRef.world_ref: Option<String>` — sea-int/crates/sea-forge-domainforge/src/lib.rs:74. Note: `scope.world_ref` is **not** a field of sea-forge-core's SemanticEnvelope (types.rs:1305-1324 has no scope/world_ref); it lives on the DomainForge model ref and in FDE contract bodies (`body.world_ref` pattern `world:<name>@sha256:<64hex>`, contracts/fde/README.md frozen-reference table).
- Tamper checks: `crates/sea-forge-domainforge/src/world.rs` — SEA-Forge "never trusts a sender's world_ref": recomputes the identity digest from the carried `DomainModelIdentity` with the pinned DomainForge, requires the world in the append-only `WorldRegistry` (keyed by canonical `world:<name>@sha256:<digest>`), refuses unknown/malformed/tampered/mismatched (`WorldBindingError`, world.rs:20-39; registry world.rs:101-120; parse_identity_json rejects unknown fields world.rs:66-80).
- Two enforcement points: CEP authority path uses the full registry (authority/src/cep.rs); the legacy convergence chain has a syntax-only gate in sea-int/crates/sea-forge-server/src/world_pin.rs:1-27 ("does NOT verify the digest — that needs a registry ... Holding a pinned string here means 'well formed and consistent', not 'verified'").
- Production of .sea: the canonical demo pipeline generates and validates a `.sea` model inside a governed run (`just proof` intent "Generate and validate a simple DomainForge .sea model", justfile:880). Consumption: load_validate in M8 conformance (conformance_m8.rs:23-34), spec-pipeline projections, self-model validation (cli self_model validate).

### Q4. graft node format

- graft/ is **untracked, regenerable local output**: `.gitignore` line `/graft/` ("graft's local graph cache — regenerable, not committed (run `graft build`)"). `git ls-files graft/` = 0 files on both worktrees. It is absent entirely from the integration worktree. It exists only on main because the tool was run there.
- The tool is external: binary at `/home/sprime01/.agents/bin/graft` (outside the repo). No spec in this repo defines the node format; the usage contract is the graft block in root AGENTS.md (AGENTS.md:135-183) and `.agents/skills/graft/SKILL.md`. Node content is produced by `graft build`.
- Counts: 874 markdown files under main's graft/ (excluding .cache): INDEX.md + 873 per-file wiring cards, of which 821 carry extracted symbols (INDEX.md:13).
- Format, exactly: directory tree mirrors the source tree (`graft/crates/<crate>/src/<file>.md`, also apps/, docs/, scripts/, tests/, workbench/). Each node is an H1 with the source file path, then one bullet per definition:
  `- <symbol name> · <kind> · L<start>-L<end> — <signature snippet>`
  Kinds observed: `constant`, `enum`, `struct`, `function`, `method`, `class` (python), `interface` (rust trait). Spans are `L21-L21` style line ranges. No YAML frontmatter, no cross-links between nodes. Edges (call graph) are deliberately not in the files — they live in `graft/.graph/wiring.json` and are reachable only through the graft CLI / MCP tools (INDEX.md:5-8, AGENTS.md graft block).
- Representative node (graft/crates/sea-forge-cli/src/commands/artifact.md, complete, 8 lines):

```
# crates/sea-forge-cli/src/commands/artifact.rs

- transition_command · function · L21-L236 — pub fn transition_command(
- AttestOptions · struct · L238-L248 — pub struct AttestOptions<'a>
- attest_command · function · L250-L303 — pub fn attest_command(options: AttestOptions<'_>) -> Result<u8, ForgeError>
- transition_plan · function · L305-L369 — fn transition_plan(
```

- INDEX.md head (graft/INDEX.md:1-13):

```
# graft — repo map

Small markdown nodes summarising this repo. `grep` any term, symbol, or
filename here, or run `graft ask "<task>"`. Each node carries prose plus exact
`file:line`; open a source file only to edit the named span.

The same graph is queryable as MCP tools (`graft_find_code`, `graft_find_all`,
`graft_trace_calls`, `graft_file_api`, `graft_repo_map`) where a host exposes them, and
as the `graft` CLI everywhere else. Edges — who calls what — live only in the
graph, not in these files: `graft callers <symbol>` is the only way to read them.

## Files

873 per-file wiring cards mirror the source tree under `graft/` (821 carry extracted symbols). They are deliberately not enumerated here —
`grep` a symbol or `find`/`ls` a filename under `graft/` to land on the card for that file.
```

### Q5. `.agents/` conventions as a knowledge format

- `AGENTS.md` structure: numbered sections 1 Scope and Precedence, 2 Instruction Topology & Routing, 3 Investigation and Retrieval, 4 Universal Change Boundaries, 5 Commands and Repository Verification, 6 Testing & Development Discipline, 7 Git, Handoff, and Completion, then an appended `<!-- graft:start --> ... <!-- graft:end -->` block. Self-declared cap "fewer than 150 lines and no more than 32 KiB" (AGENTS.md:133) — actual 175/189 lines (see Observations).
- `CURRENT_STATUS.yaml` (integration, `.agents/AGENTS.md:15`): append-only history; each update appends `---` plus one JSON-compatible YAML object that is a complete snapshot; never edit previous entries. Field names from the last line (revision 419, recorded 2026-12-03T13:34:25Z): `revision, recorded_at, stage, summary, verified, limits, next, evidence, spec, ledger`. `CURRENT_STATUS.md` is the human view of only the latest snapshot, updated in place (`.agents/AGENTS.md:17`). Handoff validity checked by `just status-check` (scripts/check-agent-context.sh).
- Directory roles (`.agents/AGENTS.md:5-11`): `specs/` normative source of truth; `plans/` non-normative execution scratch; `evidence/` immutable settlement records ("never rewrite, delete, or fabricate"); `reports/` read-only audits/investigations; `skills/` procedural workflows. Additional dirs on integration: `preregistrations/` (frozen pre-registration yamls hashed before measurement, e.g. godspeed-bounded-judgment-T01.prereg.yaml "FROZEN ARTIFACT ... hashed and recorded in the append-only decision log BEFORE the first harness run"), `status/`, `status-archive/`, `prompts/`.
- Evidence naming example: `.agents/evidence/fde-field-case/s1-20261114T234200Z/{claim-ledger.json, claim-ledger.md, raw-manifest.sha256, wp-19-gate.md, operational/, verification/}`; top-level dirs are topic-scoped (security-v1, security-v2, casework-live-wiring, e2e, fde-field-case, godspeed-bounded-judgment, godspeed-casework-cognitive-environment, bootstrap-config-remediation, branch-reconciliation-20261021).
- Ledgers:
  - `OBSERVED_DEBT.md` entry format: `## Open: <title>` + bullets `Observed: <date>`, `Evidence: <paths>`, `Impact: <concrete impact>`, `Next move: ...`, optional `Scope:`.
  - `LESSONS.md`: `## YYYY-MM-DD: <imperative lesson title>` + short prose; header demands lessons "backed by executable evidence, commands, or tests".
  - `OPEN_QUESTIONS.md`: `## Question: <decision needed>` + bullets Context / Recommendation / Trade-off / Needed by (template in a comment block); resolved entries are removed and recorded canonically elsewhere (comment cites the 2026-07-17 summarized-transcript decision).

### Q6. Evidence and provenance

Production chain (per run):
1. `JsonlEvidenceWriter` appends `EvidenceRecord` JSON lines to `runs/<run_id>/evidence.jsonl` with flush + `sync_data` per line (F-25.r kill-9-safe note) — sea-int/crates/sea-forge-evidence/src/lib.rs:46-126.
2. `capture_file` copies bytes into `artifacts/` through `safe_write_within` (no-follow), hashes with SHA-256 (lib.rs:18-36, 128-148); `capture_bytes`/`record_captured_digest` for caller-sealed bytes (lib.rs:150-189).
3. Work products get an `ArtifactDescriptor` with `pre_mint_identity = ifl:hash:<sha256>` and `metadata["artifact"]` (lib.rs:191-235); CLI one-shot pipeline captures stdout/stderr/model.sea this way and builds `artifact_refs` (sea-int/crates/sea-forge-cli/src/pipeline.rs:558-610).
4. Authority decisions and their evidence are ledgered: record kinds `intent`, `case_plan`, `authority_evidence`, `authority_policy`, `authority_decision` in a `case-<id>` stream (pipeline.rs:231-233, 414-420; case-runner case_ops/mod.rs:939-980).
5. Settlement: `sea_forge_settlement::settle` evaluates criteria (require_exit_zero, required_artifacts present/observed, stdout_must_contain, evaluator scores) and writes `settlement.json` + ledger `settlement_event` (sea-int/crates/sea-forge-settlement/src/lib.rs:28-121; cell_episode.rs:722-740). Declarations via `append_declaration_ledgered_once` with `LocalSettlementAuthority` or `SweSeedSettlementAuthority` (settlement/src/declaration.rs:82, 186-207, 585+).
6. Receipts: `authority_settle_receipt` (ADR-016) — implemented at sea-int/crates/sea-forge-server/src/cep_authority.rs:478-530: settlement-authority precheck, obligation handling, RealityTrace corroboration option, first-call/final-only, stored receipt never re-released; `no_side_effect` flag derived from ledger byte comparison.

RealityTrace (sxr) integration:
- `sea-forge-realitytrace` is an evidence **consumer**: "Evidence consumer only: no execution crate depends on this one" (crates/sea-forge-realitytrace/Cargo.toml:10-11). External dependency `sxr-core 0.5.0` pinned to git rev 1151d0b3361a0c839f23b4e5da705d633c64ac40 of GodSpeedAI/RealityTrace (Cargo.toml:15).
- Contract (ADR-012; src/lib.rs:1-31): SEA Forge owns authority/enforcement/observation/settlement in its hash-chained ledger; RealityTrace owns expectation-vs-observation comparison; the auditor owns the verdict. Record kind `security_frozen_expectation` is committed **before** the attempt (lib.rs:27-28); the E7 proof producer must be `sea-forge-security-acceptance`, never `sea-forge` itself (lib.rs:30-31); `sxr_core::proof_ingest` admits E6 OperationalSettlement + E7 ProofCompleted, `sxr_core::evidence_emit` produces the E8 `EvidenceRecorded` difference (lib.rs:13-20, 285-330). Absent records are reported `unresolved`, never inferred (lib.rs:7-8).
- Hash chain: ledger hashes are domain-separated SHA-256 (`HASH_ALGORITHM "sha256-v1"`, domains `sea-forge/payload/v1`, `sea-forge/ledger-entry/v1`, `sea-forge/mmr-root/v1`, `sea-forge/global-root/v1` — sea-int/crates/sea-forge-ledger/src/types.rs:19-104); MMR checkpoints, Merkle proofs, witness receipts exported (types re-export types.rs in lib.rs:12-17). Ledger CLI: `sea-forge ledger verify|repair|prove|replay` (main.rs:316-333).

`just proof` (justfile:865-924, integration): runs spec-minimum §12.2 P1-P4b as one script — a governed run under a permissive policy must leave plan.json/authority.json/trace.jsonl/evidence.jsonl/settlement.json/semantic-envelope.json; settlement accepted; semantic-envelope artifact_refs[0].pre_mint_identity matches `^ifl:hash:[a-f0-9]{64}$`; every artifact evidence line re-hashed with sha256sum -c; every authority decision/evidence ref cross-checked; a denied policy run must exit 3 with no `command_started` trace and an empty workspace; a generated-zone write must be refused with reason `generated_zone_denied`.

### Q7. Case runner and retiring UIs

- `crates/sea-forge-case-runner` exists on both branches. Main: 10 rs files / 6,648 LOC. Integration: 25 files / 14,650 LOC — the growth is the WP-21b field-case guarded store and the WP-22 promotion saga (`src/promotion.rs`, integration only) plus `case_ops/` expansion. Role unchanged: "governed case mutation operations ... shared verbatim by the CLI and the SFWP server" (crates/sea-forge-case-runner/README.md).
- `apps/godspeed-cognitive-ui` (TS/React 2.5D world UI, nine lazy artifact renderers, incl. `src/artifacts/{registry.tsx,service.ts,model.ts,renderers/}`) and `apps/godspeed-casework-go` (Go gateway over the SFWP socket, HTTP+SSE) are **present on BOTH main and integration — not removed** (directory listings; apps/README.md). Integration casework-go gained ~719 lines including request.get_status actor-claim authentication (commit 35d71230). ADR-006 gates removal on parity/conformance gates passing (docs/decisions/ADR-006: "Removal occurs only after the plan's parity and conformance gates pass").
- `workbench/` (Bun workspace, React 19 web renderer) present on both; Tauri shell removed 2026-10-13 (workbench/README.md:4-5). Integration change: contracts README + regen (small; the T1a workbench lane lives in a separate cognate-workbench repo per CURRENT_STATUS last line).

### Q8. Native file and Git integration

- **File watching: absent.** No notify/inotify/FSEvents dependency anywhere in the workspace (Cargo.toml workspace deps list none; searches `rg -ri "watch|inotify|notify"` over crates hit only sea-forge-os FFI text, sandbox socket policy docs, and server `notify_command` startup-hook tests). Out-of-band modifications by native tools are detected only at capture/collect/settle time, not continuously.
- **Digest algorithms: SHA-256 only.** Ledger domain-separated sha256-v1 (ledger types.rs:19-104); artifact `content_sha256`/descriptor sha256 (evidence lib.rs); `content_identity` canonical-JSON sha256 (artifact-ip lib.rs:1296-1301); FDE contract digests are RFC 8785 canonical-JSON sha256 (contracts/fde/README.md hash rule); git tree/commit identities via git object store in changeset.
- **Git-backed workspaces** (`crates/sea-forge-changeset/src/lib.rs:1-40`): `capture_base` pins commit+tree; `export_base` materializes the tree as a plain directory (no .git) for sandbox upload; `collect` diffs the returned directory against the pinned base into a proposed tree + explicit Changeset in a staging repo; `validate` applies path/type/protected rules; `promote` moves the authoritative ref with compare-and-swap for exactly the authorized changeset. All git invocations ignore user/system config; `.sf-staging-` leftovers refuse collection. This is the mechanism that preserves exact content identity when native tools modify exported workspace files: their bytes come back as the proposed tree diffed against the pinned base.
- **World snapshots and pins** (integration):
  - CEP world pin: `crates/sea-forge-authority/src/cep/world_pin.rs` — ledger record kinds `world_pin`, `world_pin_attempt`, `world_promotion_declined` (world_pin.rs:23-31); promote/repin/decline run through the existing approval-gated `semantic_change` transition with claims `proposal_digest`, `matrix_id`, `held_out_rule_sha256`, `repin_digest` (world_pin.rs:33-47); current pin = `to_world_ref` of last `world_pin` or host baseline (module doc world_pin.rs:1-16); per-root in-process lock + per-position ledger key (world_pin.rs:60-75); attempts capped 50/actor/hour (world_pin.rs:35).
  - WP-22 promotion saga ("wp22-snapshot-pin"): `crates/sea-forge-case-runner/src/promotion.rs` — one state machine over an append-only step log; steps Begin/Freeze/Pin/Stamp/Complete/Rollback with crash fault injection; layout `pins.jsonl`, `frozen/<id>.json`, `stamps/<id>.json`, `evidence/<name>.json` (immutable, world_ref inside the digest), `promotions/<id>/steps.jsonl`, `locks/<proposal>.lock` (promotion.rs:1-14, 30-90); `repin` (promotion.rs:919), `pin_case`/`case_pin` (promotion.rs:942-964); reconciler is the same machine in Mode::Recover with outcomes resume/rollback/uncertain (sticky terminal; world then refused as promoted).
  - Versioned Field Case storage (ADR-015b + fde-field-case-storage.spec.md): readers pin one published generation for their entire view; staged publisher writes atomic generation directories; "production activation awaits the remaining OS-reset qualification" (ADR-015b status line).
  - Server-side world pin syntax gate for the legacy chain: server/src/world_pin.rs:1-27.

### Q9. Diff main...integration summary

`git diff --stat main...integration/cognitiveos-108` total: 1,331 files changed, 163,202 insertions(+), 1,194 deletions(-). Largest areas by added lines:

| Area | files | +add |
|---|---|---|
| contracts/fde (frozen FDE schemas+fixtures) | 714 | +53,350 |
| .agents/evidence | 224 | +51,425 |
| crates/sea-forge-server | 55 | +19,222 (−362) |
| .agents/reports | 84 | +9,652 |
| crates/sea-forge-case-runner | 20 | +8,592 (−74) |
| crates/sea-forge-authority | 22 | +5,187 (−215) |
| scripts/fde-s1 + fde-proof.d + fde scripts | ~60 | +3,880 |
| crates/sea-forge-realitytrace | 3 | +2,192 |
| .sea (interaction corpus) | 10 | +1,792 |
| crates/sea-forge-core | 10 | +1,104 |
| apps/godspeed-casework-go | 13 | +719 |
| .agents/preregistrations | 6 | +587 |
| crates/sea-forge-cli | 20 | +472 (−99) |
| crates/sea-forge-os / ledger / settlement / sandbox / planner / docs / .github | — | +400/+302/+240/+100/+246/+80 each |

Commit grouping (147 commits, conventional-commit scopes): `feat(fde-s2)` x23, `fix(fde-s2)` x17, `feat(fde)` x9, `docs(status)` x8, `test(fde-s2)` x7, `test(fde)` x7, `fix(server)` x7, `docs(fde)` x7, `fix(authority)` x5, plus authority execution-profile work (#116: commits 0f3d16f5..b1e90a9c, ADR-017), settlement receipt replay ownership (#117: 3ccf5a9c merge, 92da0f9e, ab015781), receipt-relay (6c6d13d1), timestamp/signing dep migration (#133: 9247a85b), DomainForge 0.22->0.23 pin (d2f8189e re-mint, f6ad220c merge), WP-18 world pin (69357a5d), WP-21a/b Field Case contracts and guarded store, WP-22 promotion saga (d0264ca8..a199ed3e), FDE S1/S2 proofs, workbench TS contract regen (cefa10a1).

Narrative: the integration branch is overwhelmingly the "Field Case / FDE" line of work — frozen contracts, a guarded case store, promotion saga, world pins, settlement receipts — plus authority hardening. It barely touches the artifact-IP crate (+7/−8 lines).

### Q10. Crate inventory

See the table in section 2.

## 4. Evidence index (claim -> anchor -> tag)

| # | Claim | Anchor | Tag |
|---|---|---|---|
| 1 | Artifact-IP is one 151 KB lib.rs; ledger is sole truth, views rebuilt | sea-int/crates/sea-forge-artifact-ip/src/lib.rs:1-2, 3875-3967 | VERIFIED |
| 2 | Stages Cognitive/Intellectual/Product/Capital; types SeaModel/GeneratedContract/EvidenceFile/Other | sea-int/crates/sea-forge-core/src/types.rs:686-699 | VERIFIED |
| 3 | Legal transition edges + derive/promote constraints | sea-int/crates/sea-forge-artifact-ip/src/lib.rs:1558-1630 | VERIFIED |
| 4 | Capitalize requires promote+rights+semantics+value evidence and approver!=actor + strong declarations | lib.rs:1617-1628, 1637-1642 | VERIFIED |
| 5 | content_identity = canonical hash of (artifact_type, content_sha256); scheme artifact-identity-v2 | lib.rs:1296-1301, 1340 | VERIFIED |
| 6 | Lineage: root = content identity; derived must share one source lineage | lib.rs:1337, 1454-1489, 3611-3617 | VERIFIED |
| 7 | artifact_id grammar: safe single segment; no minted grammar | lib.rs:1310-1323 | VERIFIED |
| 8 | Registration consumes ledger record kind `artifact_evidence` | lib.rs:1429-1445 | VERIFIED |
| 9 | No production writer of `artifact_evidence`/`run_evidence` record kinds (tests only) | grep over sea-int/crates: writers only in tests/conformance_m8*.rs | VERIFIED (absence, searched rg+grep over all rs) |
| 10 | Working object: evidence.jsonl artifact + ifl:hash pre-mint identity | sea-int/crates/sea-forge-evidence/src/lib.rs:191-235; justfile:906-908 | VERIFIED |
| 11 | CLI subcommands artifact synthesize/productize/capitalize/attest | sea-int/crates/sea-forge-cli/src/main.rs:368-391, 887-935 | VERIFIED |
| 12 | Transitions run a settling case; approval parks PendingArtifactTransition; resume terminates Rejected/Expired/Completed | sea-int/crates/sea-forge-cli/src/commands/artifact.rs:21-236; commands/resume.rs:166-1282; lib.rs:490-516 | VERIFIED |
| 13 | Attestation binds content_identity+descriptor_hash; ref `ifl:token:<ledger>:<ordinal>` | lib.rs:3462-3532 | VERIFIED |
| 14 | Server does not depend on artifact-ip; no SFWP registration/transition verbs | server Cargo.toml grep exit 1; sfwp/mod.rs:117-296 | VERIFIED (absence) |
| 15 | `artifact.get` is a separate sha256-addressed read over run evidence | sea-int/crates/sea-forge-server/src/sfwp/case_mutations.rs:650-716 | VERIFIED |
| 16 | Value evidence must be external to originating case, with accepted settlement | lib.rs:149-150, 2315-2385 | VERIFIED |
| 17 | M8 conformance tests cover registration, teleport, capitalization SoD, retirement, resume | sea-int/crates/sea-forge-artifact-ip/tests/conformance_m8.rs; sea-forge-cli/tests/conformance_m8_artifact.rs (7+ tests) | VERIFIED |
| 18 | spec-full E10 normatively defines the pipeline | sea-int/.agents/specs/spec-full.md:106, 162-164, 325 | VERIFIED (spec text; implementation matches) |
| 19 | WorldRegistry recompute + fail-closed tamper checks | sea-int/crates/sea-forge-domainforge/src/world.rs:1-120 | VERIFIED |
| 20 | Server legacy-chain world check is syntax-only | sea-int/crates/sea-forge-server/src/world_pin.rs:1-9 | VERIFIED |
| 21 | domainforge-core pin: main =0.22.0, integration =0.23.0 | both crates/sea-forge-domainforge/Cargo.toml:13 | VERIFIED |
| 22 | graft/ untracked, regenerable, absent on integration; binary external at ~/.agents/bin/graft | sea-rs/.gitignore `/graft/`; git ls-files graft = 0; ls integration graft = ENOENT | VERIFIED |
| 23 | graft node format: H1 + `- name · kind · Lx-Ly — signature`; edges only in .graph/wiring.json | graft/INDEX.md:5-8; sample nodes read | VERIFIED |
| 24 | CURRENT_STATUS.yaml append-only; fields revision/recorded_at/stage/summary/verified/limits/next/evidence/spec/ledger | sea-int/.agents/AGENTS.md:15; tail -n 1 of yaml (rev 419) | VERIFIED |
| 25 | Directory roles specs/plans/evidence/reports/skills | sea-int/.agents/AGENTS.md:5-11 | VERIFIED |
| 26 | Ledger entry formats (OBSERVED_DEBT/LESSONS/OPEN_QUESTIONS) | heads of the three files read | VERIFIED |
| 27 | Evidence writer durability flush+sync_data | sea-int/crates/sea-forge-evidence/src/lib.rs:113-119 | VERIFIED |
| 28 | authority_settle_receipt implemented, fail-closed, first-call/final-only | sea-int/crates/sea-forge-server/src/cep_authority.rs:478-530; ADR-016 | VERIFIED |
| 29 | RealityTrace bridge is consumer-only; sxr-core pinned git rev | sea-int/crates/sea-forge-realitytrace/Cargo.toml:10-15; src/lib.rs:1-31 | VERIFIED |
| 30 | just proof covers P1-P4b incl. ifl:hash checks and denial paths | sea-int/justfile:865-924 | VERIFIED |
| 31 | Ledger sha256-v1 domain-separated hashes, MMR, signatures | sea-int/crates/sea-forge-ledger/src/types.rs:19-104 | VERIFIED |
| 32 | No file-watching mechanism in workspace | workspace Cargo.toml deps; rg watch/inotify/notify | VERIFIED (absence) |
| 33 | changeset capture/export/collect/validate/promote CAS over pinned base | sea-int/crates/sea-forge-changeset/src/lib.rs:1-40 | VERIFIED |
| 34 | WP-22 saga: pins.jsonl/frozen/stamps/evidence/steps/locks, 6 steps, repin | sea-int/crates/sea-forge-case-runner/src/promotion.rs:1-96, 919-964 | VERIFIED |
| 35 | CEP world_pin record kinds and claims | sea-int/crates/sea-forge-authority/src/cep/world_pin.rs:23-47 | VERIFIED |
| 36 | Case-runner and both apps exist on integration (not removed) | directory listings both worktrees; ADR-006 | VERIFIED |
| 37 | ADR-015 number reused by two ADR files on integration | sea-int/docs/decisions/ADR-015-*.md | VERIFIED |
| 38 | AGENTS.md exceeds its own 150-line cap | AGENTS.md:133 vs wc -l = 175 (main) / 189 (integration) | VERIFIED |
| 39 | scope.world_ref absent from SemanticEnvelope; lives in DomainModelRef and FDE bodies | sea-int/crates/sea-forge-core/src/types.rs:1305-1324; domainforge lib.rs:74; contracts/fde/README.md | VERIFIED |
| 40 | "Which servers/endpoints expose registration": none; only CLI | searches in Q1 | VERIFIED (absence) |

## 5. Absent / unverified

Absent (searched, not found):
- Any automatic artifact registration trigger (only explicit `register`/`append_registration`); searched rg "artifact|register" across server, case-runner, cli.
- Any production writer of ledger record kinds `artifact_evidence` or `run_evidence` (tests only).
- Any server/SFWP verb for artifact registration, transitions, attestation, rights, lifecycle.
- Any file-system watcher (inotify/notify crate) in any workspace crate.
- Any graft spec/format definition inside the repo; graft/ tracked files (0).
- Any `.sea` runtime store besides shipped models and the `.sea/interaction` corpus; .sea consumption is via load_validate at run/projection time.
- A "semantic envelope scope.world_ref" in sea-forge-core (only DomainModelRef.world_ref and FDE body.world_ref).

Unverified (what would settle it):
- Whether another repo (Cognate host, receipt-relay counterpart, cwb-int workbench) commits `artifact_evidence` records into the cell ledger, which would close the Q1 wiring gap. Settle by grepping the Cognate/Workbench repos for `artifact_evidence`.
- Whether `sea-forge artifact synthesize` has been executed against a real (non-fixture) ledger outside tests. Settle by running the CLI in a scratch root (not done: read-only constraint).
- Runtime behavior of the WP-22 saga and Field Case staged publisher on hosts other than Linux (ADR-015b says OS-reset qualification pending — declared, not proven here).
- graft edge data semantics (wiring.json schema) — would require running graft or reading tool docs outside this repo.

## 6. Observations

- **Dead-end producer (duplication of evidence models):** two parallel evidence representations exist — per-run `evidence.jsonl` files (with `authority_evidence` ledger mirrors) and the ledger record kinds `artifact_evidence`/`run_evidence` that the artifact-IP pipeline exclusively consumes. Nothing converts the first into the second, so the M8 pipeline's entry point is only reachable from test-fabricated ledgers (Observation 1 anchors: #8/#9/#10).
- **Server/kernel split:** the governed artifact-IP capability is CLI+library only; the SFWP server (the surface Workbench/casework-go consume) has no path to it. Any design that assumes server-mediated artifact governance assumes something that does not exist (anchor #14).
- **Naming collision:** `artifact.get` (server) and the artifact-IP pipeline share the word "artifact" but are unrelated subsystems (anchor #15); a design step should not conflate them.
- **ADR numbering:** two ADR-015 files on integration (anchor #37).
- **AGENTS.md cap violation:** both worktrees exceed the file's own hard cap (anchor #38); the cap text predates the graft block.
- ** graft is disposable:** because graft/ is gitignored regenerable output from an external binary, treating graft nodes as durable project knowledge would be wrong; they are a rebuildable index (anchor #22).
- **Knowledge formats are already artifact-native in miniature:** append-only JSON-lines status history with hash-referenced evidence, frozen pre-registration yamls with corpus hashes, SOP sha256 pinned in code (`field_case.rs:13`), contract `DIGESTS` vendoring — the repo already practices digest-pinned knowledge artifacts; the artifact-IP pipeline is the unused generalization of that practice.
- **Sizes:** artifact-ip lib.rs 150,923 bytes; server src 66,664 LOC (integration) vs 51,139 (main); .sea/interaction corpus ~120 KB single .sea file; CURRENT_STATUS.yaml 2.2 MB (per task note; read only tail).
