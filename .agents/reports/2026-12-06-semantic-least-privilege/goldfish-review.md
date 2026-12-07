# EGM Goldfish brainstorm review

**Date** 2026-12-06
**Target** Semantic Least Privilege on the Workbench agent path
**Stage** Brainstorm

Six reviewers ran in parallel, each in a fresh context, using the persona files of the Elephant-Goldfish Model checkout. Each received the anchored hypothesis, the owner's brief, the pre-review working record and RFC-0002, with read-only access to remote `main` of every repository. All six completed. Their reports are in `egm-review/`, with only the scratch-mirror path prefixes replaced by repository names.

The Elephant checked the anchors of each finding below against source. The line ranges here are the checked ranges. A few of the reviewers' ranges had drifted by up to six lines. No finding was contradicted by source.

**After grilling, 2026-12-06.** The disposition under "Major: the first path carries no case key" recommended a case-assignment-bound session. The owner replaced it (Q13 in `grill-me.md`): the handoff source exists only in tests, and the handoff run carries no Task Contract. The first path is now a composer run bound to a Task Contract. This record is kept as written.

| Lens | Status | Strongest finding |
| --- | --- | --- |
| Design critic | completed | Blocker. Today's records cannot pass the RFC evidence gate |
| Observability | completed | Major. The recommended first path carries no case key |
| Zoom-out | completed | Major. A purpose bound half-exists as the task contract's authority |
| Ergonomics | completed | Blocker. Nobody authors a purpose a machine can check |
| Migration | completed | Blocker. Changing the loop breaks resumed runs |
| Structural | completed | Major. Risk of a third and fourth place where rules live |

## Findings and dispositions

The 32 findings overlap. They are grouped below, most serious first.

### Blocker: today's records cannot pass the evidence gate

**Reviewers:** design critic (Finding 1), observability (3, 4, 5), structural (F5), ergonomics (3).

**Found.** An allowed `edit` or `bash` call writes no decision record (Cognate-Workbench `src/agents/agentCoding.ts:720-732`). An Expert-tool refusal and an `rlm_delegate` refusal are recorded as `tool.call.failed` with an error string (`:866-869`, `:827-830`), and the Experts audit entry is discarded when the handler throws (`src/experts/state.ts:199-201`). A governance refusal is recorded as an ordinary failure, although the runtime has a `denied` kind with a policy id (Cognate `packages/runtime-bun/src/invoker.ts:132-134`). What the model was shown exists only in the erasable `run.invocation` payload (`packages/runtime-bun/src/executor.ts:344-346`). No record observes effects at a sink over a bounded window. Usage records carry no step index or latency (`agentCoding.ts:672-676`). Nothing marks an observation as missing.

**Already in the repositories.** `requireOperator` writes `authority.decision.recorded` with a reason code before it throws (`src/workbench/operatorGuard.ts:54-67`). Cognate folds ignore unknown event kinds (`packages/runtime-bun/src/fold.ts:59-75`). The SEA-Forge ledger reader preserves unknown fields (reviewer-reported, not re-checked).

**Disposition.** Accepted. The working record's gap G11 was too narrow: it named Expert refusals only. Evidence becomes Stage 0 of the trajectory. The design critic's closing point stands: the evidence layer, not the purpose rules, is the main cost of the first proof.

### Blocker: nobody authors a purpose a machine can check

**Reviewers:** ergonomics (1, 2), zoom-out (1), structural (F1).

**Found.** On the Workbench paths people use, a purpose is free text. The chat message becomes the Assignment purpose verbatim and its acceptance criterion is a fixed default string (Cognate-Workbench `src/experts/service.ts:462-463`). A delegation takes its purpose from text the model wrote (`:474`). No field declares allowed operations, resource classes and recipients. Two reviewers searched independently and found none. The Elephant did not repeat the search.

**Already in the repositories.** `TaskContract.authority` is `AuthorityScopes` over filesystem, shell, network, packages and extensions, plus protected paths (`src/workbench/types.ts:10-18,57`), with a conservative default (`src/workbench/contract.ts:55-64`). The gate reads it (`src/capabilities/workbench.ts:410-415`) for three tools only. `goal` carries the outcome and the non-goals (`types.ts:54`). A SEA-Forge policy rule for a Cognate action or capability can be limited to named subjects and resources (SEA-Forge `crates/sea-forge-authority/src/lib.rs:850-861`).

**Disposition.** Accepted. It changes the hypothesis. The purpose is a projection of the task contract. The one new declaration is a recipients grant family.

### Blocker: changing the loop breaks resumed runs

**Reviewers:** migration (1), structural (F3) on the state surface.

**Found.** Run steps are numbered by position, and a resumed run reads a recorded result back by step number and event type (Cognate `packages/runtime-bun/src/executor.ts:82-87,256`). Cognate's documentation states that a new conditional `invoke` changes the numbering and the run takes a different path (`docs/explanation/why-replay.md:44-45`). Resume re-running the agent body is open debt (`.agents/DEBT.md:302-304`). The reviewer found no drain procedure for unfinished runs. The Elephant found drain references in Cognate's docs; they concern outbox dispatch.

**Already in the repositories.** A flag read once per run as a recorded step (Cognate-Workbench `src/agents/agentCoding.ts:485-509`).

**Disposition.** Accepted. It adds a rollout requirement: drain unfinished runs before activation, flag flip and rollback, and add a cross-version replay test to the gate.

### Major: the Assignment brief was the wrong anchor

**Reviewers:** ergonomics (2), migration (2), zoom-out (1).

**Found.** The `assignment.v1` brief is free text and reaches Workbench only through the case-assignment handoff (Cognate-Workbench `src/capabilities/sessionCaseAssignment.ts:66,97`). Expert runs use a local Assignment type (`src/experts/service.ts:201,239`). The contract is closed, digest-pinned and vendored by Cognate. ADR-018 requires a compatibility shim for a breaking change and a reader for every stored record (SEA-Forge `docs/decisions/ADR-018-public-interface-versioning.md:27-31`). RFC-0002 calls the purpose profile-local (`rfc/RFC-0002-semantic-least-privilege.md:50`).

**Disposition.** Accepted. The "one new field on the Assignment brief" is withdrawn. The first slice does not touch the FDE contracts.

### Major: the first path carries no case key

**Reviewers:** observability (1, 2).

**Found.** The composer starts a run with `caseId` in its input and no `caseContext` (Cognate-Workbench `src/ui/App.tsx:5187`). A case key rides every event only when it is supplied at run start (Cognate `packages/runtime-bun/src/executor.ts:155-156`). The interaction-event projection reads eight event types (`packages/realitytrace/src/interaction-event.ts:29`).

**Disposition.** Accepted. The instrumented path becomes a Workbench session bound to a case assignment, which supplies the case key (`src/capabilities/sessionCaseAssignment.ts:95-100`).

### Major: two engines, and the risk of a third rule store

**Reviewers:** structural (F1), design critic (2, 3, 6).

**Found.** Rules live in Workbench's local check and in SEA-Forge's engine, with different decision records. The local check re-reads task rows on every call. The socket path opens a connection per exchange with a 5 second default timeout (Cognate `packages/runtime-bun/src/sea-forge-authority.ts:369,630`). SEA-Forge is reached after a run and for approval polling (Cognate-Workbench `src/capabilities/governance.ts:51-54`). Latency is unmeasured on both paths.

**Disposition.** Accepted as an open owner decision with these cost facts. One evaluator and one record shape for this path.

### Major: references, not copies; a vocabulary, not a moved type

**Reviewers:** design critic (4), zoom-out (3), structural (F2, F6).

**Found.** A Context Kernel reference carries target version, hash, scope and limitations (Context-Kernel `crates/ck-mcp/src/cep_bundle.rs:463-473`). DomainForge's TypeScript binding exports `evaluateAuthority` and the source-class enum, with JSON-string payloads (`domainforge-typescript/index.d.ts:558,670`). `FactEnvelope` is used only inside the authority module and its bindings. Cross-binding goldens embed the release version (SEA-Forge `.agents/DEBT.md:26-30`).

**Disposition.** Accepted. A copy-based record is rejected because it would place secrets in evidence. The hypothesis narrows to the seven source-class values on a reference.

### Major: what a typed boundary does not cover

**Reviewers:** zoom-out (4), design critic (6).

**Found.** The `subagent` prompt is model-written free text (Cognate-Workbench `src/agents/agentCoding.ts:870-889`). Team inbox and capability discovery already carry prose labels (`:630-660`). Recall indexes raw run output (Cognate `packages/runtime-bun/src/cognition.ts:30`).

**Disposition.** Accepted. The first slice covers the document message, tool results and proposals. Recall and child-run prompts are declared uncovered.

### Major: world-reference churn

**Reviewers:** structural (F4).

**Found.** A `world_ref` changes with every DomainForge release and every source edit. This is open by operator decision (SEA-Forge `.agents/DEBT.md:32-37`).

**Disposition.** Accepted with a narrower answer than the reviewer asked for. SLP adds no world binding of its own: a purpose inherits the case's pinned world from `CaseContext`. M-04 remains the owner's decision.

### Major: people, refusals and load

**Reviewers:** ergonomics (3, 4).

**Found.** The refusal text names no alternative (Cognate-Workbench `src/agents/agentCoding.ts:725`). One existing refusal text does (`src/domain/approvalGate.ts:65-67`; range corrected after grilling, the earlier range was wrong). The task contract needs eight fields (`src/workbench/contract.ts:5-49`). One operator already answers several approval surfaces.

**Disposition.** Accepted. A refusal template, a ceiling on new human decisions per run, and person-minutes measured.

### Major: compute and quota for a shadow model

**Reviewers:** design critic (5), zoom-out (5).

**Disposition.** Accepted. Shadow judging is a standing measurement after the slice, not a gate.

### Nit: undefined terms and range nits

**Reviewers:** ergonomics (5), observability (5).

**Disposition.** The terms are defined in the brief. The working record's range for the authority plane runs to `:756` and its range for `subagent` to `:889`. The observability reviewer checked the working record's anchors for the two named files line by line and found no other mismatch.

## Corrections to the working record

| The working record said | Source shows |
| --- | --- |
| The purpose binds through "the Assignment brief that Cognate already validates" | That brief is free text and is not on the Experts or composer paths |
| One new field on the Assignment brief is the only contract extension | The field belongs in `AuthorityScopes`. The Assignment contract is closed and pinned |
| Move the fact-trust model from authority facts to context items | Reuse the seven source-class values. Leave `FactEnvelope` in place |
| An inspectable record of what the model was shown | References only. A copy would place secrets in evidence |
| G11: Expert refusals leave no typed decision | Allowed `edit` and `bash` calls leave no decision record either |
| G12: local decisions show no revision, expiry or use counter | Enforcement recomputes on every call and the authority index has expiry and revocation. The gap is in the records |
| "A ceiling is stated to arrive with the authority index" | It has shipped (`src/workbench/authorityIndex.ts`) |
| The first proof runs on "the Workbench `agent.coding` loop" | The free composer loop has no case key. Use a case-assignment-bound session |

## What the review did not settle

- Horizon source, including the dispatch behavior of #83.
- Whether RealityTrace ingestion and Gauntlet judgment records tolerate new shapes.
- Cognate's `rlm` implementation in `runtime-bun`.
- The SEA-Forge side of #142.
- How generic `tool.*` capabilities other than the Expert tools are bounded.
- Whether `run.invocation` payloads survive a compaction pass.
- The latency of either evaluator path.
- A procedure for draining unfinished runs before a deploy.

## Remaining owner choice

The review moved three questions to the owner and recommended an answer for each: the first path, the evaluator for the first proof, and the default for a task with no contract. They are listed in the brief under "Remaining decisions for the owner".
