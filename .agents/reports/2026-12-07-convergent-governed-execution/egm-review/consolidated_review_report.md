# Consolidated EGM review — convergent governed execution

The design is ready for remediation and a first-slice qualification plan. The implementation-readiness review found blockers in reproducibility of the two Q32 journeys and selection of the implementation baseline. It also identified a source reproducibility gate for the later Horizon increment. The host and provider smoke passed, while the runtime settlement gate remains blocked by independent evidence and product wiring that are not present on the tested path.

**Reviewed artifact** [design.md](../design.md), SHA-256 `c541cf7fd077ac308df0659d440fabaa6aa932f753b32911d154ed04548221bd`. All reviewers used the same 461-line artifact in fresh conversation contexts. The feature specification ran through line 281 and the implementation plan began at line 282. The review did not amend the artifact or the owner rulings.

## Prioritized findings

| ID | Severity | Finding | Closure condition |
| --- | --- | --- | --- |
| R1 | Blocker | The plan names Q32's settled and unsettled Workbench outcomes but lacks reproducible acceptance vectors on a compatible product baseline. The tested provider returned a successful result without the runtime-authored containment showing, and the inspected Workbench proof remains workspace-level. | Pin the compatible Workbench and Cognate releases, provider and verifier identities, approved Task test and measured material. Specify each scenario's expected links and visible states. Demonstrate the actual same-execution showing and linked criterion settlement in the positive journey, and a visibly unsettled result in the second. Keep host smoke and fixture pass evidence separate. |
| R9 | Blocker, first-slice implementation baseline | The SEA-Forge checkout at `188a823b` lacks files the plan lists as modifications against `77fdd9ce`. The Workbench qualification recipes are present at the reviewed `6a0eab15` ref and absent from local `eab0dc2e`. | Choose and record the exact implementation refs and compatible releases. Use the verified source refs for the required files and recipes, and map the resulting qualification runbook to Q32 rather than assuming the existing recipes already exercise that journey. [Source baselines](../design.md#source-baselines) · [Verification plan](../design.md#verification-plan) |
| R10 | Blocker, later Horizon rollout | The integrated Cognate commit `01bdd4b2` resolves in the detached local integration checkout. It does not resolve in the checked primary Cognate repository. The branch ref `695c9f30` does resolve there. | Pin an accessible integrated source or a deterministic integration recipe and verify the resulting release before Horizon cutover. Keep this gate scoped to the Horizon increment. [Source baselines](../design.md#source-baselines) |
| R2 | Major | The identity hierarchy and versioned contracts are underspecified. Task, approved contract, criterion and material revision are used near each other without one binding definition. Record fields, digest inputs, producer standing and the Q43 acceptance boundary require consistent definitions across repositories. | Name each identifier and its authority, canonical digest inputs, required/optional edges and failure states. Use the same declared test contract and measured material revision at admission, observation, criterion settlement and disposition. Verify that an edit to B cannot inherit A's acceptance. |
| R3 | Major | Release and recovery requirements are scattered. Without a concrete reader/writer compatibility and cutover matrix, a first-slice pass, rollback and Horizon readiness could be interpreted differently by each consumer. | For each increment, publish entry and exit evidence, existing and incoming readers/writers, the active authority, the exact blocked operation if a check fails, and the rollback or drain behavior. Test current, adjacent, historical and unsupported input with preserved bytes and identity and current authority. |
| R4 | Major | Q44 describes the required outcome of late disqualification but does not specify the representation, dependency boundaries or revalidation gate. | Specify an append-only loss-of-qualification fact, eligible dependency edges, affected projection and gate checks, and recomputation by the capability owner. Verify partial loss, repeated delivery and denied future reliance when current qualification is missing. |
| R5 | Major | The first slice shares space with detailed later implementation inventories and future surface arrangements. This makes it easy to treat speculative file lists or pane work as first-slice commitments. | Put the Q32 surface boundary in one place. Keep file-level commitments for the first slice limited to approval, binding, verifier evidence, settlement, Conversation, pinned lookup and the existing inspector. Refresh future named files against each increment's shipping baseline. |
| R6 | Major, later increment | The comparison rule names and examples do not yet form one reproducible specification. Golden vectors, frozen parameters, seeds and specific incomplete/tie outcomes need to apply to the same comparison. | Pin one contract and golden vectors for all six rules, with explicit failure and missing-pair behavior. Define the Q40 independent unit separately from a retry, a Q37 denominator comparison and the observation producer's independence. Keep uncertainty report-only as agreed. |
| R7 | Major, clarity | Internal terms and densely packed implementation rows make the approved rules harder to apply. | Add concise owner and glossary introductions, use stable names for operation receipt, criterion decision and disposition, and map each critical implementation row to one concrete change and verification signal. |
| R8 | Nit | Read and latency bounds are described without measurable expectations. | Record bounded projection inputs and first-slice latency under the real scenario. Set initial thresholds and signal outstanding settlement using the observed path. |

## Traceability

| Stage and finding | Consolidated items |
| --- | --- |
| 5 Zoom Out Major on inventory and Nit on surface boundary | R5 |
| 5 Inventive Catalyst | No false compromise detected |
| 6 Comprehension 1–3 on owner and terms | R2, R7 |
| 6 Comprehension 4 on scope, 5 on independence, 6 on keeper, 7 on containment | R5, R6, R7, R1 |
| 7 Structural identity hierarchy, release gates and dispersed risks | R2, R3, R7 |
| 7 Design render-read ceiling | R8 |
| 7 Style long Goals, variation terms and dense descriptions | R6, R7 |
| 8 Intermediate Zoom Out qualification/settlement/rollout gates, later-slice inventory and surface scope | R1, R3, R5 |
| 9 Readiness reproducible first slice, contract, cutover and replay, Q43, Q44, rule vectors and test map | R1, R2, R3, R4, R6 |
| 9 Codebase Details, SEA-Forge baseline, unreachable integrated Cognate pin in the primary repo, Workbench recipe mismatch and schema ownership | R9, R10, R2 |
| 9 Style internal shorthand, repeated caveats, long rows, terminology, spelling and verification clarity | R2, R7 |

## Post-review Workbench qualification plan

The owner accepted Q45–Q49 after the review. This plan specifies the first-slice decisions without changing the reviewed design snapshot. The implementation and runtime qualification remain open. [Approved rulings](../DECISION-LOG.md#round-9-on-workbench-review-remediation)

### Reviewed source baseline and run manifest

Start in an isolated integration workspace from the reviewed source refs. Apply the planned first-slice changes there. Before a qualification run, freeze the resulting commits and dependency resolution together in a run manifest. Shared package compatibility remains a release gate and the isolated run can precede package publication.

| Repository | Reviewed starting ref | Required evidence at qualification |
| --- | --- | --- |
| SEA-Forge | `77fdd9ce` | Commit containing the actual criterion binding and decision writer. Record the ledger schema and protocol versions in use. |
| Cognate | `7eeac555` | Commit and resolved execution package actually loaded by Workbench. Confirm that the verifier uses the provider that produces the trusted showing. |
| Cognate Workbench | `6a0eab15` | Commit with the two product journeys, lockfile digest and resolved Cognate package identities. Run the applicable qualification command from this workspace. |
| RealityTrace | `1151d0b3` | Commit and actual verifier/observer package identity. Record the observation source and emitted record revision. |
| Linux bubblewrap | Q38 provider path | Binary version and SHA-256, reviewed provenance, host and toolchain versions, and effective execution profile. The documented 0.12.0 fixture is the development candidate. Qualify the exact binary used in the run. |

Use the run manifest to check the built artifacts loaded by each process. Starting-ref availability and identical provider source files establish a useful baseline. A pinned product run still has to show the full Task evidence chain. R10 remains a Horizon entry gate and the Horizon assignment integration ref is outside Q32.

### Paired Q32 product acceptance fixture

Use a standalone Workbench Task whose requested change is to migrate a small local configuration schema from version 1 to version 2. The starting material is `config.json` containing `{"schemaVersion":1,"name":"sample"}` followed by a line feed. The expected measured revision is the same file with `schemaVersion` set to integer `2` and the existing `name` intact. The single operator-approved criterion tests that the file parses as JSON and both the numeric version and preserved name match. Freeze the test instrument and its dependencies outside the editable material. Give each journey its own fresh workspace instance, Task, and attempt IDs. Use the same fixture bytes, criterion semantics, toolchain and operator action. Record the expected and observed material digest for each attempt. As a fixture check, the exact UTF-8 starting file has SHA-256 `68fcb1b937f93b023c3eed2dd42a39f2488b9b5040780c01a770084fb4f8e972` and the expected version 2 file has SHA-256 `15a230cb36af531a3599ca34a125cd98ad1107add9a2d9ac109f627add317254`. Record both the byte checksum and the product’s canonical pinned material reference. The observations and settlement cover that fixture file.

| Journey | Entry and controlled condition | Required durable result | Required Conversation and inspector behavior |
| --- | --- | --- | --- |
| Qualified settlement | Approve the criterion, start the Task through Workbench, perform the authorized change and run its approved verifier on the nominated provider. Use the provider's reviewed execution profile and capture its showing for that exact verifier execution. | The approved criterion and instrument match the admission and attempt. The trusted observation identifies the measured file and links that verifier's matching showing. SEA-Forge appends the criterion decision with the relevant operation receipts and qualifying observation. | Show the criterion settled for that material revision. Opening “why?” displays the linked criterion decision and provenance, and a fresh read or replay preserves the pinned reference. |
| Missing showing | Run the same allowed fixture path under the same isolation. Use an isolated qualification case in which matching trusted showing evidence is unavailable to settlement, without changing execution isolation. | Keep the identified attempt and available measurement with an explicit missing-showing reason. No accepted criterion decision can be derived from that measurement. | Show the Task as unsettled for the measured revision. “Why?” explains the missing showing and preserves the original observation and authority links. |
| Scope and idempotency controls | After a qualified result, reopen review on changed material and replay the original measurement and decision records. | The previous decision stays bound to its original revision. New material requires its own qualifying measurement, and duplicate delivery preserves one logical decision for the original attempt. | The inspector preserves the previous settled history. The current material lacks settlement until its own qualifying result is present. |

Component fixtures can check absent or mismatched links. Use the actual supported backend and normal product entry points to close Q32. Save the run manifest, receipt and observation identities, verifier showing reference, SEA-Forge criterion decision and evidence of both UI outcomes with the qualification result. A generic provider result, passing contract test or old per-operation receipt cannot stand in for one of the journeys.

### Cross-repository evidence binding

The first-slice binding uses existing records at their owning boundaries. The field names below describe required semantics. Map them into the owners' versioned schemas and freeze shared encoding and cross-language digest test vectors before enabling the writer.

| Record owner and identity | Required links and validation |
| --- | --- |
| Workbench approved criterion snapshot | Workbench Task ID, approved contract revision, criterion ID, immutable criterion digest, pinned instrument and runtime/input digests, operator approval reference and approving principal. Use the authenticated Workbench snapshot source. The exact approved snapshot bytes and version determine the digest. |
| SEA-Forge admission binding | Version, workspace and Task/criterion references, approval reference, criterion and instrument digests, admitted invocation/attempt identity, authenticated principal and governing context. Validate the approved snapshot and identity before allowing this evidence-eligible path. |
| Cognate runtime containment showing | Identifier, trusted runtime producer and provider/profile identity, measured verifier execution and invocation/attempt IDs, and observed containment facts for that execution. The source must resolve under the existing producer rules. |
| RealityTrace observation | Observation identity and authenticated producer, admitted invocation/attempt and verifier execution, matched criterion and instrument digests, pinned measured material revision, measurement, and showing reference when available. Missing qualification stays visible. |
| SEA-Forge criterion decision | Task, contract and criterion revisions, instrument digest, attempt and measured material revision, decision identity/outcome, operation receipt references, observation reference, matching showing for acceptance, and reasons. A missing, stale, unqualified or mismatched link cannot establish acceptance. |
| Workbench/Horizon disposition and evidence view | Operator decision and approved material identity, authoritative decision reference or explicit Q25 override, historical provenance and current qualification. Neither product's view supplies missing authority. |

An ID identifies a record or scope, a revision identifies an immutable snapshot, and a digest verifies its bytes under the versioned encoding. Establish approval through the authenticated Workbench record source. Use the digest to verify the frozen bytes and use SEA-Forge’s existing authority decision proof at admission. Use the existing settlement ledger for Q39 and a single Workbench owner for the operator-approved snapshot. Retain operation receipts, criterion decisions and human disposition as distinct facts. This resolves the ownership boundary. The wire schema and contract vectors still need to be implemented and checked at both ends.

### Revalidation and cutover checks

| Check | Expected result |
| --- | --- |
| Explicit reliance and later disqualification | Use a recorded settlement/observation dependency for a consequential action. Append a loss-of-qualification fact through the existing authority path. Inspection links the previous reliance to the later reason. At the next consequential admission, resolve current qualification from the recorded dependency and refuse reliance if it is stale, missing or invalid. |
| Partial loss, replay and a new decision | With multiple qualifying inputs, invalidate one linked input, replay the update twice and recompute capability standing from remaining eligible evidence. Preserve historical decisions and measured artifacts. Admit new dependent use only when current evidence meets its requirement. |
| Reader-first readiness | On the target workspace, verify current and adjacent live readers against old and new payload fixtures. Confirm historical original bytes and IDs remain readable, unsupported versions show an explicit reason, and each reader projects the same scoped authority. |
| Drain and switch | Reconcile pending starts and resumptions that can spend prior authority. Drain or invalidate them per Q35. Check that a stale admission cannot start after the switch, and that exactly one writer issues new settlement for the workspace. |
| Pause or roll back | Disable new admission for the affected workspace. Preserve recorded outcomes and evidence for inspection under the compatible reader. Verify a resumed operation requires fresh authority and that the paused writer cannot continue issuing decisions for that workspace. |

### Remaining work by increment

| Findings | Disposition |
| --- | --- |
| R1 and R9 | Both Q32 scenarios and the source selection procedure are defined above. Capture the actual compatible product manifest, implement the missing same-execution showing and Task criterion link, and run the product journeys before closing either blocker. |
| R2–R5, R7–R8 | Ownership, revalidation, and per-workspace cutover are decided. Complete versioned wire schemas and golden digest vectors at their owners, verify each cutover case, and keep the first slice to Conversation, pinned selection, governed “why?” and the existing inspector. Record first-slice projection size and settlement latency from the actual qualification run. |
| R10 | Resolve the reproducible integrated Cognate assignment release as a Horizon entry gate. |
| R6 | Pin the rule vectors to the frozen experiment contracts and verify expected decisions and accounting in the later repeatability increment. Q37 and Q40 continue to govern the denominator and the independent variation floor. |

## Stage reports and runtime evidence

1. [Initial Zoom Out and Inventive Catalyst](zoom_out_report.md)
2. [Comprehension Test](comprehension_report.md)
3. [Critic Review](critic_report.md)
4. [Intermediate Zoom Out](intermediate_zoom_out_report.md)
5. [Implementation Readiness](implementation_readiness_report.md)

[Runtime qualification results](runtime-qualification.md) · [Captured probe evidence](runtime-qualification-evidence.json)
