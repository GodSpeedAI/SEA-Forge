# Stage 9 — Implementation Readiness

Lines 282–461. Reviewers used fresh conversation contexts.

## Source recheck

The raw codebase review flagged both Workbench qualification recipes as absent. They are absent from local Workbench HEAD `eab0dc2e` and present in `justfile` at the named source pin `6a0eab15` (lines 26 and 30). The recipe mismatch is therefore evidence of checkout drift. Recipe presence does not establish that either recipe exercises the new Q32 Task/criterion path.

Cognate's `01bdd4b2` object is absent from the primary Cognate repository checked by the reviewer. It resolves in the detached integration checkout `.tmp/cog108-cognate-wp23-verified`. Keep this as a later Horizon reproducibility issue until a shipping ref or deterministic integration route is recorded.

## Implementation readiness

# Stage 9 Implementation Readiness — REVIEW

## Findings

### [Blocker] The first-slice journeys are not reproducible from the plan

**Affected scope:** `design.md:290–301`, `design.md:340–345`, `design.md:358–372`, `design.md:430–446`, especially Q32 success criteria at `design.md:436`.

**Finding & guidance:** The plan requires one supported Linux bubblewrap journey with qualified settlement and one without a valid showing, and correctly distinguishes fixture evidence from runtime evidence. It does not specify the reproducible scenario inputs or execution recipe: exact runtime/backend and dependency pins for the Workbench/Cognate pair, verifier/instrument revision, Task and required criterion fixture, expected measurement and showing references, and the stable observable Conversation/inspector/settlement states for each journey. “Supported backend”, “nominated contained verifier run”, and “correct … states” still require implementer decisions. Add a compact acceptance vector for each journey (pinned revisions and fixture/task, invocation steps, expected record/link assertions and user-visible states), plus the separately captured actual-runtime evidence artifact and environment metadata. Keep synthetic contract fixtures explicitly distinct from the required real supported-backend run.

### [Major] The schema and authority contract is described by intent, not a fully specified interface

**Affected scope:** `design.md:297–302`, `design.md:322–345`, `design.md:354–383`.

**Finding & guidance:** The plan asks engineers to “define” the versioned owner-qualified reference, Task criterion/adoption binding, trusted observation inputs, shared surface, and evidence stages, but does not give their versioned fields, identity/digest inputs, allowed selectors/states, validation and failure semantics, or compatibility rules. The listed paths do not resolve these choices. Specify the concrete wire/data contracts and owning schema source (including exact link identity and required-vs-optional semantics), the state transitions for qualified/unqualified observation, and the version/read behavior before asking implementers to connect them. Otherwise multiple repositories can independently invent incompatible contracts.

### [Major] Dependency sequencing does not state enforceable cutover gates between increments

**Affected scope:** `design.md:290–302`, `design.md:308–312`, `design.md:337–383`.

**Finding & guidance:** Increment 0 includes the SLP showing, increment 1 is the Workbench acceptance boundary, while sequence steps connect Task transition/admission/authority before wiring the verifier and observation in step 3. The plan does not say which components must remain disabled or fail closed until the producer, schema readers, and authority path are all deployed, nor give a precise compatible release/package pin matrix for the first-slice Cognate Workbench + Cognate versions. “Use existing events and durable stores” and “preserve existing authorities until their verified replacement lands” leave rollout ordering and ownership transitions to the implementer. Add per-increment entry/exit gates and a reader-first release matrix naming exact package/revision pins, minimum compatible reader/writer versions, active writer owner, and rollback/drain behavior. This is needed to make the declared replay, mixed-version and single-owner properties actionable.

### [Major] Replay and rollback criteria lack a concrete compatibility matrix and assertions

**Affected scope:** `design.md:291`, `design.md:300–301`, `design.md:365–372`, `design.md:430–446`, especially `design.md:440`.

**Finding & guidance:** “Historical replay”, “mixed-version read”, “adjacent live versions”, “rollback”, “original event bytes and identity survive”, and “duplicate delivery” are named, but the plan gives no version pairs, event fixture set or byte/identity invariants, nor the expected behavior for a newer immutable record seen by an old reader/writer. The single proposed Workbench fixture is not described beyond categories. Specify supported version pairs across rollout and rollback, representative legacy/current/unknown-version fixtures, exact invariants (preserved bytes/IDs and no re-authorization), and expected read/write/admission behavior at each boundary. This also provides a deterministic check that one settlement owner remains active.

### [Major] Q43 revision acceptance lacks a defined revision identity and acceptance binding

**Affected scope:** `design.md:354–359`, `design.md:364–370`, `design.md:438`, `design.md:457`.

**Finding & guidance:** Q43 says acceptance applies to the “exact material revision” and criterion/instrument may be reused if unchanged, but the implementation plan never defines what material comprises the revision, its canonical digest/version source, or the acceptance record fields that bind operator, measured revision, criterion/instrument, and settlement. Without that contract, implementers must decide whether edits to e.g. task instructions, test fixture, or criterion invalidate settlement. Specify the revision boundary and canonical identity, acceptance binding, and the rule for reusing criterion/instrument. Add assertions that A remains historically accepted after B is edited, and that B cannot inherit A’s settled status.

### [Major] Q44 disqualification propagation and capability recomputation are underspecified

**Affected scope:** `design.md:327–331`, `design.md:415–418`, `design.md:435–440`, `design.md:457`.

**Finding & guidance:** The plan requires preserving history, flagging affected dependencies, blocking consequential reliance pending revalidation, and recomputing current capability standing, but does not identify the qualification-loss event/source, dependency graph or traversal boundary, recomputation algorithm/owner, cache invalidation behavior, or policy for partially qualified capability records. These are independent architectural decisions. Define the append-only reclassification representation, dependency edges, current-standing derivation (including what happens when only some supporting evidence remains), and the exact gate that forces revalidation. Add deterministic chain and partial-loss cases to verification.

### [Major] Replayable rule evaluation is not fully pinned despite naming fixed seeds

**Affected scope:** `design.md:411–418`, `design.md:426–428`, `design.md:443`.

**Finding & guidance:** The rule names and some example thresholds are present, and prior design context gives the paired bootstrap method. However, this plan requires “fixed seeds and golden inputs” without specifying seed values, canonical input vectors, expected output/golden results, tie and drift semantics, or a frozen schema/version for rule parameters. It says each comparison has its own approved parameters, so the prior example cannot serve as a universal default. Add golden vectors for all six rules, parameter validation bounds and expected states/results; pin the prior paired-task semantics and clarify which parameters are examples versus required defaults. Otherwise different implementations can pass locally while disagreeing on settlement.

### [Nit] Workbench task-level verification is distributed across ambiguous test scopes

**Affected scope:** `design.md:367–372`, `design.md:430–437`.

**Finding & guidance:** Several focused tests and one E2E file are named, but the plan does not map each acceptance assertion to its owning test or distinguish mandatory execution-backed checks from fast contract tests in a per-increment checklist. Add an assertion-to-test mapping for the first-slice journeys and required gate; this will make the explicit runtime qualification gate easier to audit.

## Reading list

- `/home/sprime01/.codex/plugins/cache/egm/egm/0.2.0/agents/implementation_readiness.md`
- `/home/sprime01/.codex/plugins/cache/egm/egm/0.2.0/resources/document_standards/implementation-readiness-standard.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/design.md:282–461`
- `.agents/reports/2026-12-07-convergent-governed-execution/concepts_brief.md` (first-slice semantics and evidence limits)
- `.agents/reports/2026-12-07-convergent-governed-execution/DECISION-LOG.md` (Q5, Q32, Q37, Q40, Q43–Q44)
- `.agents/reports/2026-12-04-verifiable-recursive-improvement/spec.md` and `design.md` (prior fixed-rule/bootstrap context)
- `/tmp/sea-egm-review-etfcym04/linked-context.txt` (source inventory)

## Codebase details

# Stage 9 Codebase Details Review — Mode REVIEW

## Findings

### 🔴 Blocker — integrated Cognate source pin is not reproducible

**Affected scope:** `.agents/reports/2026-12-07-convergent-governed-execution/design.md:309,395-396`.

The baseline table cites integrated Cognate source `01bdd4b2` for Horizon, but that object is absent from the checked Cognate repository (`git cat-file -t 01bdd4b2` fails). The branch-only assignment ref `695c9f30` does resolve. Since the plan says to adopt this integrated source and preserve its branch wire/store changes, the missing source identity leaves the exact integration target unreviewable and prevents a first-attempt implementation from establishing which combined source is intended. Supply a reachable commit/ref or identify the exact patch/branch that produced the integrated source before implementation.

**Evidence:** Cognate `feat/wp23-verified-assignment-start` resolves to `695c9f301d7d6de642456cf249491c26b4794d7b`; `01bdd4b2` does not resolve in that repository. The design itself cautions to verify branch compatibility at lines 286 and 309.

### 🔴 Blocker — source paths differ between the named SEA-Forge baseline and implementation worktree

**Affected scope:** `.agents/reports/2026-12-07-convergent-governed-execution/design.md:310,318,322-333,412-420`.

The plan cites SEA-Forge `77fdd9ce` for current source seams, while the implementation source tree is `188a823b`; these refs do not have the same file inventory. For example, `crates/sea-forge-authority/src/contract_binding.rs` exists at `77fdd9ce` and is named as a Modify target, but does not exist at `188a823b`. Conversely, `crates/sea-forge-settlement/src/experiment_rules.rs` and `crates/sea-forge-server/src/sfwp/cep_projection.rs` are explicitly Create targets and correctly absent from the baseline. The plan notes that some files postdate the checkout, but it does not state how the implementation branch is to receive/rebase the source-only additions before modifying them. The plan’s general refresh warning is insufficient to determine whether to port, cherry-pick, or recreate an existing target; that is a material source-selection decision. Name the intended implementation base and source-integration operation for these drifted files.

**Evidence:** `git cat-file -e 77fdd9ce:crates/sea-forge-authority/src/contract_binding.rs` succeeds; the same check at `188a823b` fails. `77fdd9ce` is an available historical commit, while the checked-out branch is `188a823b` and `origin/main` is `10c34d8e`.

### 🟡 Major — required Cognate Workbench verification recipes are not present at the named baseline

**Affected scope:** `.agents/reports/2026-12-07-convergent-governed-execution/design.md:446`.

The verification plan requires Cognate Workbench `just test-containment` and `just test-authority-settlement`. Neither recipe name appears in `cognate-workbench/justfile` at the cited `6a0eab15` baseline or in the checked repository. That justfile has `verify` and `test`; Cognate itself has `verify`, `check`, and `test`. Thus an engineer cannot run two specifically required gates as written, and there is no mapping from those gates to existing package scripts or a named test command. Define the recipes (with their owning package/backend prerequisites) or replace them with existing executable commands before the verification plan is actionable.

**Evidence:** `rg` over Cognate Workbench and Cognate found no `test-containment` or `test-authority-settlement`; Cognate Workbench `justfile:11,21` defines `test` and `verify`. SEA-Forge's own `crate-check`, `crate-test`, `check`, `test`, `ci`, `proof`, `no-async-kernel` and `status-check` recipes do exist in the root `justfile`.

### 🟡 Major — criterion/adoption contract remains a design choice at its schema owners

**Affected scope:** `.agents/reports/2026-12-07-convergent-governed-execution/design.md:297-300,322-328,339-345,354-359`.

The plan requires a “versioned owner-qualified reference,” “Task criterion/adoption binding,” “trusted observation inputs,” and an SLP producer resolver, but it does not specify the contract fields or the authoritative schema owner/file for those new identities and links. Existing SEA-Forge criteria binding is narrower: `SettlementCriteria` is the generic minimum-support/reliability policy, while approval/declaration paths already bind a criteria ref and digest. The plan does not state how the new per-criterion instrument/revision, Task/adoption identity, issuer standing, and exact execution showing compose with those existing records, nor define the versioned wire shape shared between Cognate, Workbench and SEA-Forge. Implementers must choose the contract and ownership model despite the readiness standard’s zero-decision rule. Specify the schema and ownership/wire transition before treating the subsequent file edits as deterministic.

**Evidence:** At `crates/sea-forge-authority/src/cep.rs:58-63`, current `SettlementCriteria` has only `min_supporting` and `min_reliability`; criteria approval records in `cep.rs` bind `criteria_ref`/`criteria_sha256` (e.g. around lines 1827-1866). The described richer contract is proposed, but no concrete contract file/field list is assigned in the plan.

## Source evidence versus inference

- **Source evidence:** The commit resolution and file-inventory checks above; recipe inventory in the named Cognate Workbench/Cognate checkout; SEA-Forge source definitions and approval/declaration fields.
- **Inference:** These gaps block or materially delay first-attempt implementation because the plan’s selected source cannot be completely reproduced, existing versus proposed files have different dispositions across refs, required commands cannot be invoked, and the shared contract is not frozen. These are readiness conclusions, not claims that the proposed behavior is impossible.

## Reading list

- `.agents/reports/2026-12-07-convergent-governed-execution/design.md:282-461`
- `.agents/reports/2026-12-07-convergent-governed-execution/working-record.md` (repository heads and source identity)
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R1-cognate-runtime.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R4-sea-forge.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R5-realitytrace.md`
- `crates/sea-forge-authority/src/cep.rs:58-63,1827-1866`
- `crates/sea-forge-server/src/governed_execution_boundary.rs:280-380`
- `crates/sea-forge-settlement/src/lib.rs:15-44,186-214`
- `crates/sea-forge-capability/src/promotion.rs:190-270`
- `justfile:82-90,130-150,370-390,433-450,800-820,863-875`
- `cognate-workbench/justfile:1-30`
- `cognate/justfile:25-55`

## Style critic

# Stage 9 style review

## Findings

1. **Severity: Major — Lines 290–293, 339–345, 426–428, 434–446.** The implementation scope uses dense project shorthand without expanding it at first use: “SLP G9,” “CEP,” “T05,” “Q37,” “Q30,” “Q5,” “I9,” and “Loop 1.” The concepts brief gives some of the underlying definitions, but this implementation section should either expand the first occurrence or link directly to the specific definition. A new implementer should not need to search multiple reports to tell whether these labels name a requirement, artifact, test, or process.

2. **Severity: Major — Lines 290–302, 322–345, 354–399, 408–424.** Repeated safeguard instructions make the target/action table hard to scan: “preserve,” “keep,” “retain,” and “verify” recur across rows, often without identifying the concrete record or behavior that is at risk. Examples include preserving scope, history, identity, attribution, chronology, and replay across multiple adjacent rows. Consolidate shared invariants into a short paragraph per repository/slice, then leave each row with its unique implementation delta and acceptance evidence. Keep a row-level caveat only where it changes that row’s work.

3. **Severity: Major — Lines 286, 290–293, 297–302, 322–345, 354–399, 408–428.** Many table cells combine several distinct actions and acceptance conditions in long strings of imperative clauses. For example, line 325 combines matching observations, propagating authority and evidence, orchestration, dependency direction, and scope preservation. Split multi-part rows into discrete bullets or separate rows so reviewers can map each obligation to an owner and verification signal. The current compact prose obscures sequencing and ownership.

4. **Severity: Major — Lines 290–293, 322–345, 354–399, 408–424.** Terminology shifts between related concepts without clear distinction: “showing,” “proof,” “evidence,” “observation,” “measurement,” “result,” “verdict,” and “settlement”; likewise “surface,” “reference,” “representation,” and “envelope.” The concepts brief distinguishes several of these (for example, observation vs. settlement and reference vs. surface), but the implementation plan does not consistently preserve those distinctions. Use the brief’s defined terms consistently, and reserve “showing” for the defined containment record if that is intended.

5. **Severity: Nit — Lines 286, 291–293, 300, 339–345, 357–363, 371, 408–419, 434–446.** The document alternates British and American spelling: “behaviour” (286, 327), “authorisation” (298), “unauthorised” (380, 435), alongside “behavior” (329), “authorized” (330), and “unauthorized” (380, 435). Choose one spelling convention for the report and apply it consistently.

6. **Severity: Nit — Lines 286, 291, 297, 300, 325, 329–330, 354–363, 371, 383, 389–399, 408–424, 435–446.** “Exact” is used repeatedly as an intensifier (“exact result,” “exact evidence,” “exact slot,” “exact attempt,” “exact revision,” “exact source,” “exact links”) without always stating the matching rule. Replace it with the relevant identity or relation, such as matching invocation ID, attempt ID, revision digest, or source row. Keep “exact” only where it is part of a defined protocol term.

7. **Severity: Nit — Lines 286, 291–293, 300, 324–326, 335, 347, 354–363, 365, 378–383, 389–399, 408–424, 435–446.** Several abstract verbs obscure the concrete change: “wire,” “connect,” “adopt,” “carry,” “surface,” “project,” “qualify,” and “settle.” These are useful domain terms in places, but repeated use makes the scope read as a sequence of generic integration claims. Prefer the observable operation where known (for example, “add the criterion ID to the admission request” or “render the receipt reference in the inspector”).

8. **Severity: Nit — Lines 446, 459.** The verification caveats are useful but broad. At line 446, separate the concrete claim boundaries: unit/schema tests establish compatibility; only the supported-backend journey establishes containment for that backend; other backends require separate qualification. At line 459, “must qualify under Q5” and “reader-first release policy” rely on shorthand; link Q5 and name the specific release rule or give its section anchor.

## Editorial summary

The plan is technically specific but difficult to use as an implementation checklist because its repository tables repeat general preservation language, compress several obligations into single cells, and assume familiarity with acronyms and internal labels. Standardize the glossary terms and spelling, then make each row state one unique change and its observable verification condition.

