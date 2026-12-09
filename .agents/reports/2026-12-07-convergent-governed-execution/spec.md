## Problem Statement

The operator is the person who asks for work, watches it run and decides whether to accept it. Today the
operator cannot tell, on one authority, what an agent accomplished.

- **A passed check has several meanings.** Workbench Task acceptance, the cognitive Case's checks and
  SEA-Forge's operation settlement run on separate paths. Workbench declares one proof command per
  workspace and reuses its run-level result when settling consequential operations, so no record can say
  which frozen Task criterion a particular measurement satisfied. A pass written by the acting agent can
  appear as criterion closure in the Task ledger. Deciding whether to accept means reconciling records
  that carry different authority.
- **Independence and containment are not part of the result.** A hash preserves an approved input; the
  identity that approves it gives the criterion standing. A trace confirms what its producer recorded.
  A favourable-looking output can be an assertion, or an observation of an uncontained execution, and
  nothing on the surface says so. At the reviewed baseline the pinned bubblewrap provider returns only
  exit code, output and timeout, with no record bound to the measured execution, so a settled Task
  cannot be shown today.
- **The same evidence, shown twice, becomes two truths.** Workbench and Horizon have different surface
  formats, local status vocabularies and ways of identifying material. The operator cannot select a
  finding, return to the exact evidence later or carry it between products without silently receiving a
  newer version. An agent can move the operator's focus.
- **Repeating work is a different burden from completing one Task.** Earlier studies can run repeated
  checks, but the product does not connect an approved comparison, qualified rounds, aggregate settlement
  and capability promotion. An incomplete run, an available score and an established improvement have
  different consequences, and the operator cannot see which comparison opportunities counted or why.

## Solution

Converge on one path, prove it end to end on one backend, then reuse it. No new product, service,
ledger or authority.

1. **One Task, one settlement path.** The Workbench Task absorbs the cognitive Case. The operator approves the first effective criterion and its pinned scoring instrument, and every later revision. SEA-Forge alone establishes a consequential outcome, on RealityTrace evidence from a trusted producer for an identified execution with a containment showing for that exact measurement. A Task runs standalone or under a verified Case Assignment.
2. **Prove both outcomes in Workbench.** On Linux bubblewrap only, one Task with one required test settles on qualified evidence, and the same journey with a measurement that lacks a valid showing stays visibly unsettled. Both show in Conversation and the inspector. The operator asks "why?" about the pinned evidence; a governed read-only lookup appends its result beside the original, which survives refresh and replay.
3. **One view of what the records establish.** A derived outcome ladder (Proposed → Authorised → Attempted → Observed → Verified → Settled → Disposed; exits Refused, Failed, Contradicted, Inconclusive) replaces `DoneLevel`. An agent-written pass is an assertion. Accepting with a required test unsettled is an explicit override, shown "accepted, not settled".
4. **The same evidence in Workbench and Horizon.** One owner-qualified reference with pinned revisions and one shared surface contract with trusted renderers in Cognate. Horizon, the second slice, opens a SEA-Forge managed case and shows the same settlement.
5. **Repeat, compare and promote on the same evidence path.** An experiment is a Task whose contract freezes baseline, intervention, measurement, repeats, budget and decision rule. Workbench runs the rounds, RealityTrace observes them, SEA-Forge settles the comparison, and only `sea-forge-capability` records improvement.
6. **Keep history through replacement.** Original events stay readable, agent-written passes replay as assertions, and each superseded mechanism is deleted in the change that lands its replacement.
7. **Show the conformance.** Demonstrate that an unauthorised consequence and an unqualified measurement cannot establish an outcome, that authorised work remains available, and export qualifying records through existing CEP profiles.

Delivery is four increments: **(0)** qualify evidence and preserve source identity; **(1)** the combined Workbench slice, which is the acceptance boundary; **(2)** reuse the evidence in Horizon; **(3)** repeat, settle and record improvement.

The full design is `.agents/reports/2026-12-07-convergent-governed-execution/design.md` in this repository, with every owner ruling (Q0–Q49) in `DECISION-LOG.md` and the post-review qualification plan in `egm-review/consolidated_review_report.md`.

## User Stories

One Task and one settlement path (increment 1)

1. As an operator, I want the Workbench Task and the cognitive Case to be one object named Task, so that I work through one lifecycle and vocabulary.
2. As an operator, I want the Task's intent and proposed criteria to stay editable drafts, so that I can shape the work before anything is frozen.
3. As an agent, I want to draft a criterion and its scoring instrument for the operator, so that I can propose how my work is judged without deciding it.
4. As an operator, I want to approve the first effective criterion and pin its scoring instrument myself, so that nothing I did not approve can settle my Task.
5. As an operator, I want every later criterion revision to need my approval, so that changing how work is judged is always my decision.
6. As an operator, I want each approval to record the approver, Task and contract revision, criterion identity and digest, and requirement source, so that any result traces to its authority.
7. As an operator, I want the approved criterion to state its kind, expected property, units, required status, measurement inputs, effective invocation, containment scope and `unobserved` limits, so that a result is never read beyond its measurement.
8. As an operator, I want the scoring instrument to name its executable identity and independently controlled inputs, with the material under test declared separately, so that the work cannot influence its own judge.
9. As an operator, I want a change to the criterion or instrument to end the old approval for future runs while old runs stay readable, so that no result is judged under terms that changed afterwards.
10. As an operator, I want an admitted run to keep the approved criterion and context it ran under, so that its result is explained by the terms in force then.
11. As an operator, I want a consequential outcome established only by SEA-Forge settling on RealityTrace evidence, so that one authority decides what my Task achieved.
12. As an operator, I want review readiness derived from required criteria and applicable settlements, so that "ready for review" reflects settled evidence, not a local verdict.
13. As an operator, I want to run a Task with no managed case behind it, so that ordinary work does not need a case.
14. As an operator, I want a Task delegated from a managed case to carry its verified Case Assignment, so that it runs under exactly the authority the case issued.

Bound before any effect

15. As an operator, I want my authenticated principal and the Task binding resolved at run start, so that a start request cannot name another operator or Task.
16. As an operator, I want the approved criterion's digest bound to the governing context and the allow decision through SEA-Forge's existing criteria-binding seam, so that the allow names the one criterion the run may satisfy.
17. As an agent, I want a missing or mismatched required binding refused before any governed effect, with the reason, so that I cannot act under a criterion nobody approved.
18. As an operator, I want a delegated start to verify the Case Assignment and take the case, Task scope and agent identity from the assignment admission, so that an expired, forged or widened delegation cannot start work.
19. As an operator, I want the Task and criterion fixed once a run is admitted, so that no start request, surface, agent or researcher can choose a different one.
20. As an operator, I want a retry to open a fresh attempt and authority record in the same approved revision, and a new approval when the revision changed, so that retries never reuse spent authority.
21. As an operator, I want ordinary work to continue within its existing authority when settlement is unavailable, and work needing that authority to stay blocked, so that an outage neither stops ordinary work nor lowers the bar.

Qualified observation and containment (increment 0)

22. As an operator, I want a measurement to count as evidence only when its observation carries a containment showing for that execution, so that an uncontained result cannot close a criterion.
23. As an operator, I want a measurement without a valid showing, and any missing, mismatched or degraded reading, kept for diagnosis and excluded from settlement and comparison, so that I can diagnose it without mistaking it for proof.
24. As an operator, I want each observation bound to the admitted operation, run or attempt, the approved criterion revision, the instrument identity and the measured material revision, so that evidence cannot be borrowed from another execution.
25. As an operator, I want a producer's standing established at the authenticated boundary and by the permitted-producer rules, not by any field the record claims, so that a record cannot vouch for its own author.
26. As an operator, I want the exact RealityTrace source row verified and its digest preserved under hash-chain checks, so that the evidence I see is the evidence recorded.
27. As an operator, I want the containment showing produced at the trusted runtime boundary and linked to the measured process for that attempt, so that it describes how that execution actually ran.
28. As an operator, I want the verifier run through the qualified provider with the pinned instrument, keeping its read-only workspace and restricted environment, so that the measurement itself is contained.
29. As an operator, I want the showing recorded for the verifier execution from kernel-backed facts, and a separate showing for any agent operation the claim depends on, so that each showing reflects what was enforced on its own execution.
30. As an operator, I want launch configuration, provider name and process-tree reports kept as separate inputs, so that configured or labelled containment is never presented as observed.
31. As an owner, I want the first slice to target only Cognate's Linux bubblewrap path, so that one backend is proven properly before any wider claim.
32. As an owner, I want the settled journey kept open and the unsettled journey shown if bubblewrap cannot qualify, with a separate decision before any second backend, so that a missing qualification is visible and scope does not grow by default.

Three scopes and the criterion decision

33. As an operator, I want the operation (with its own attempt and effect records), the measurement of one criterion for one approved execution, and the settlement of the declared outcome kept as three distinct records, so that I can tell what was permitted, measured and decided.
34. As an operator, I want a successful command, a settled operation or an execution with no applicable admitted effect unable to close unrelated criteria or create a settled effect by inference, so that success cannot leak or be inferred.
35. As an operator, I want operations without eligible evidence to stay inspectable, so that I can see what was attempted even when nothing qualifies.
36. As an operator, I want a criterion decision persisted in SEA-Forge's existing settlement ledger, linked to its operation receipts and qualifying observation and projected through the run view, so that Workbench and Horizon inspect the same record.
37. As an operator, I want acceptance to require agreement among admission binding, attempt, material under measurement, observation, producer and containment showing, so that one broken link cannot yield acceptance.
38. As an operator, I want a completed check that disagrees recorded as a qualified contradiction, and a check that cannot complete recorded with its own failure or inconclusive reason, so that I can tell a real failure from a broken measurement.
39. As an operator, I want SEA-Forge's accepted settlement of the required criterion to be the positive evidence in the Task summary, so that "done" means settled, not asserted.

Human review and continuation

40. As a human reviewer, I want to close directly only criteria declared for human judgment, so that my judgment is recorded where it belongs and nowhere else.
41. As an operator, I want acceptance blocked while any required non-human criterion is unsettled, so that unsettled work cannot pass as accepted.
42. As an operator, I want an explicit override that records my reason and the unsettled criteria and is shown "accepted, not settled", never upgraded or counted as proof or capability evidence, so that I can accept on my own judgment without it looking like measurement.
43. As an operator, I want my acceptance bound to the exact material revision measured, so that it applies only to what was measured.
44. As an operator, I want a later material revision to need its own measurement and settlement before it counts as settled, so that an edit after acceptance does not inherit the old result.
45. As an operator, I want the approved criterion and instrument reusable for a later revision when unchanged, with the override still available, so that a small edit neither forces re-approval nor blocks an honest urgent acceptance.
46. As an operator, I want accept, rework and override recorded as my disposition over settled evidence, with prior decisions kept in history, so that local verdict paths stop deciding outcomes.

Outcome ladder and Conversation (increment 1)

47. As an operator, I want one outcome ladder (Proposed, Authorised, Attempted, Observed, Verified, Settled, Disposed) with exits Refused, Failed, Contradicted and Inconclusive, derived from attributed records in an identified scope, so that status shows how far work got and why it stopped.
48. As an operator, I want the Task summary to count closure only for required criteria of the currently approved revision, with per-attempt and per-criterion detail on demand, so that progress is honest and the summary stays compact.
49. As an operator, I want an operation's refusal to stay attached to that operation, so that one refusal neither masks nor is masked by a run-level outcome.
50. As an operator, I want evidence written by the acting agent, including a historical agent-written pass, shown as an assertion that never closes a criterion or counts toward done, so that the claim is visible and the past is readable without being promoted.
51. As an operator, I want an unqualified observation to appear in Conversation with its reason and never close a required criterion, so that I see the measurement and why it does not count.
52. As an operator, I want Conversation to sort records into communication, operation, observation, verification and decision by producer authority and record meaning, in one chronology with routine operations folded reversibly, so that I can tell what each item is and the feed stays readable.
53. As an operator, I want refusals, failures, inconclusive evidence, approval requests and settlement conditions kept in view until resolved, so that what needs me does not scroll away.
54. As an operator, I want a late or duplicate record unable to fabricate a decision or erase provenance, and a reclassification to change the view while the older record stays and the change is explained, so that the projection is honest under replay.
55. As an operator, I want the `DoneLevel` authority surface replaced by this projection, with historical Workbench, SEA-Forge and RealityTrace states mapped explicitly, so that there is one ladder.
56. As an operator, I want claim and legacy rows unable to advance the authoritative view, under the same producer rule at emission and at rebuild, so that a rebuild cannot change standing.

Shared references and surfaces

57. As an operator, I want one owner-qualified reference shape that distinguishes live references from pinned revisions or digests and names an owner and an anchor, so that a finding identifies one place in one owner's material.
58. As an operator, I want every evidence-bearing representation to hold pinned references, so that reopened evidence shows what it was built on, never a newer version.
59. As an operator, I want a deleted, stale or unauthorised referent to give an explicit unavailable result, so that a broken reference is never silently replaced.
60. As an operator, I want one versioned surface contract with trusted renderers shared by Workbench and Horizon, so that both present evidence the same way.
61. As an operator, I want capabilities to contribute only validated representation data and declared contextual operations bound to referent kinds, with the runtime checking eligibility and authority on invocation, so that no capability runs its own rendering code and an affordance is never a grant.
62. As an operator, I want source labels and badges taken from the governed record projection and never set by capability content, so that a capability cannot badge itself as verified.
63. As an operator, I want an unknown or unsupported surface version shown as visible unavailable material with a safe historical read path, so that a newer record never renders as something it is not.
64. As an operator, I want Workbench to keep construction, execution and experiments and Horizon to keep intention, case continuity, decisions and settlement review, so that each product stays fit for its job.
65. As an operator, I want Flow and Viewer supported first and Freeform added only when a journey earns it, so that pane work follows need.

Operator attention

66. As an operator, I want my focus changed only by my own explicit action, with agents limited to proposing through the existing focus path, so that no agent, page or capability moves it for me.
67. As an operator, I want the human-only focus guards wired into the UI request and focus publish paths, with the authenticated origin preserved through the Workbench transport, so that the rule is enforced and a page-mediated proposal cannot arrive as if it were mine.
68. As an operator, I want approvals, overrides and attention actions to pass the same identity boundary, so that neither agent nor transport can act as me.
69. As an operator, I want Workbench's workspace navigation and Horizon's desk case navigation preserved, so that I resume work through my usual entry points.

The "why?" interaction

70. As an operator, I want the settled or unsettled criterion rendered as a surface in Conversation, so that the result appears where I already work.
71. As an operator, I want to select an addressable evidence item and ask "why?" from the composer, so that explanation is one action from the result.
72. As an operator, I want "why?" to run a governed, read-only provenance lookup through normal authority, so that what I am shown is a record lookup I am permitted to make.
73. As an operator, I want the result to link the criterion, the observation, the containment basis and the recorded settlement or unsettled reason, so that I see the whole chain.
74. As an operator, I want the result appended as an attributed item beside the original, whose reference and revision stay available after refresh and replay, so that I can return to the exact evidence.
75. As an operator, I want a denied lookup to show the authority decision and its reason, so that I know it was refused, not merely empty.
76. As an operator, I want the lookup limited to permitted source summaries and identifiers, so that it exposes no raw output, private artifact or model context.
77. As an operator, I want each "why?" recorded as a governed invocation and its result keyed by admitted invocation and evidence revision, with a fresh inspection adding a new result and keeping earlier ones, so that replay and retry are idempotent and my question history is preserved.
78. As an operator, I want the composer to attach the selected evidence reference and show the operation's authority feedback and pending result, with detail in the existing inspector, so that I can follow my request without a new tool.

Horizon (increment 2)

79. As a Horizon operator, I want to open a SEA-Forge managed case through keeper preflight and commit, with preflight side-effect free and showing the real blockers, so that governed cases have one identity and one authority.
80. As a Horizon operator, I want delegated Tasks to start under the managed case identity and the verified Case Assignment, so that work handed to Workbench carries the case's delegation.
81. As a Horizon operator, I want to inspect the same qualifying evidence and human disposition that Workbench shows, with references resolving to the same recorded revisions, so that two surfaces do not present two truths.
82. As a Horizon operator, I want my historical local cases preserved as readable history with their original keys and a labelled legacy path, so that retiring `horizon-cases` loses nothing.
83. As a Horizon operator, I want old surface payloads read by a versioned reader and new writes to target the shared contract, so that the switch loses no prior desk.

History, cutover and recovery

84. As an owner, I want history readable and never rewritten, with original events, their bytes and their identity surviving replay through supported readers, so that a projection rebuild is not a rewrite.
85. As an owner, I want each superseded live mechanism deleted in the change that lands its replacement, with a coverage test, so that two mechanisms never decide the same thing.
86. As an integrator, I want the old/new cutoff defined by a version or writer boundary and tested across restart and duplicate delivery, so that classification does not depend on a hand-typed date.
87. As an integrator, I want compatible Cognate readers published before either product switches writers, adjacent live versions supported during rollout and historical reads preserved after, so that no consumer meets a record it cannot read.
88. As an integrator, I want a workspace switched only after compatible readers are deployed and pending work drained or its prior admission invalidated, with exactly one active settlement writer, so that nothing crosses on old authority and no two writers decide one scope.
89. As an operator, I want pending work that could start or resume under an earlier authority decision or governing context to block a mode change until drained or invalidated, while queue entries may remain if dispatch obtains fresh authority, so that stale authority cannot be spent and my queue is not discarded.
90. As an integrator, I want pause or rollback to disable new admission on the affected path, keep recorded outcomes and newer evidence readable and stop the paused writer for that workspace, so that stopping is safe and loses nothing.
91. As an owner, I want the rollout and rollback proven unable to promote a legacy verdict, accept stale authority, lose a qualified evidence link or apply the same effect twice, so that mixed-version replicas and resumed work are safe.
92. As an operator, I want prior decisions restored by stable identity and qualification resolved for the current material revision on reconnect, so that a restart neither re-decides settled work nor presents stale qualification as current.
93. As an operator, I want fresh admission required before retrying an operation whose authority or evidence binding changed, and completed operations recovered by their existing records, so that retries reuse no stale grant and recovery neither re-executes nor re-settles.
94. As an operator, I want continued work after the cutover to need current admission, so that old pending admission cannot start in the new mode.

Loss of qualification

95. As an operator, I want prior decisions, artifacts and reliance history preserved when supporting evidence loses qualification, so that a later finding never rewrites history.
96. As an operator, I want the disqualification and its reason linked to the affected evidence and affected dependencies flagged on inspection, so that I can see which decisions leaned on it and how far it reaches.
97. As an operator, I want current qualification rechecked before a new consequential action relies on that evidence, so that stale evidence cannot support new work.
98. As an operator, I want current capability standing recomputed from the remaining qualified evidence through the existing contraction and rebuild path, so that standing reflects what still qualifies.

Experiments (increment 3)

99. As an operator, I want an experiment to be a Task whose frozen contract declares a pinned baseline, the intervention, repeats, a budget and a decision rule, so that I need no second object to run repeated work.
100. As an operator, I want the scoring command, repeat and allocation rules, eligibility, the fixed rule and its parameters, the observable property, comparison conditions, budget and the set of comparison opportunities frozen before evaluation, so that the comparison cannot be reshaped after results are seen.
101. As an operator, I want Workbench to schedule the declared rounds, RealityTrace to observe each under containment and SEA-Forge to settle them and evaluate the fixed rule once over the linked inputs, so that rounds qualify on the same evidence path as ordinary Tasks and there is one comparison judge.
102. As an operator, I want an incomplete, refused or budget-interrupted round recorded with its reason and affecting the comparison only as its rule says, so that a missing round is visible.
103. As an operator, I want retries to belong to the same round or comparison with earlier attempts preserved, so that repeat runs are never counted as independent comparisons.
104. As an operator, I want each round's qualification inspectable, so that I can see which rounds counted and why.
105. As an operator, I want SEA-Forge to refuse a mismatched criterion digest at experiment settlement and to record the result's lineage, exclusions and unresolved conditions, so that a comparison is judged under its frozen terms and is auditable.
106. As an operator, I want the six fixed rules (paired non-inferiority, static ratio, regression majority, reference match, fields present and human judgment) validated at freeze, with an invalid rule, threshold or scope refused, so that every contract is judged by known code.
107. As an operator, I want missing required input to leave the applicable rule unresolved, so that absence is never success.
108. As an operator, I want the seed and, where the selected rule needs them, the paired repeat and bootstrap parameters visible in the result, so that the evaluation can be reproduced.
109. As an operator, I want McNemar's test reported but never deciding, so that I see it without it overruling the fixed rule.
110. As an operator, I want each comparison judged under its own approved frozen parameters, so that the documented examples are not mistaken for defaults.
111. As an agent or local round scorer, I want my measurements and assertions accepted within my authority as inputs, while local round judging and `world.settle` verdicts become replayable but not authoritative, so that I can contribute without being the judge.
112. As an owner, I want the A/A calibration requirement kept where a comparison depends on A/A-produced regression rows, so that noise is measured before a candidate is judged.
113. As an owner, I want Loop 1 (#166) run as the first experiment Task on the converged path once that path is qualified, so that the first real demonstration uses the new evidence path.
114. As an owner, I want Loop 1's prior A/A attempt kept as an unresolved study record and its old runner not re-run, so that the earlier result is neither rewritten nor misread.

Capability improvement (increment 3)

115. As an owner, I want improvement recorded only by `sea-forge-capability` and only from settled experiment Tasks under declared meaningful variation, so that no other component can claim it.
116. As an owner, I want independent units of variation declared in the experiment contract before evaluation, so that "independent" is fixed before results are seen.
117. As an owner, I want promotion to need at least three supporting settlements from separate independent units, with each unit contributing at most one, so that repeated success on one task never counts as variation.
118. As an owner, I want the rate's denominator to count each eligible comparison declared before evaluation exactly once, including refused, failed, incomplete and inconclusive ones and retries within their original comparison, so that failures and re-runs cannot move it.
119. As an owner, I want only a qualifying SEA-Forge settlement that supports the claim to enter the numerator, at most once per comparison, so that the numerator cannot be padded.
120. As an owner, I want exclusions made only under the frozen eligibility rules, each with a recorded reason, so that dropping a comparison is never discretionary.
121. As an owner, I want the observed rate to meet at least 0.70 under this accounting, so that "improved" means what the canon says.
122. As an owner, I want the numerator, denominator, outcome breakdown and uncertainty published with the rate, with uncertainty reported at the level the sample supports, so that I can judge how strong a claim is.
123. As an owner, I want a binomial interval reported only for comparisons justified as independent with a common rate, whole groups preserved where units share tasks or conditions, and the number of independent groups named, so that the interval does not overstate the evidence.
124. As an owner, I want a sample that cannot support an informative interval shown as observed counts with an explicit limitation, and uncertainty reporting to add no promotion gate, so that a small sample is not dressed up as a result and the thresholds stay as ruled.
125. As an operator, I want to trace a capability record to its contributing settlements, rule and outcome breakdown, so that I can audit a claim.
126. As a GodSpeed-Agent user, I want the agent to validate a cited SEA-Forge capability record and interpret it rather than issue its own verdict, so that interpretation and judgment stay separate.
127. As a reader of the canon, I want the glossary to cite the math layer for the metabolization conditions, so that the thresholds have one home.

CEP export and conformance evidence

128. As an evidence consumer, I want qualifying SEA-Forge settlement records exported through the existing CEP profiles with resolvable provenance and labelled limits, so that I can consume them without a new protocol.
129. As an owner, I want the export read-only and validated against the applicable existing profiles, with no new public export command until a named consumer needs one, so that it alters no source ledger, invents no schema and follows a real workflow.
130. As an owner, I want a demonstration that an unauthorised consequence or an unqualified measurement cannot establish an outcome on the covered path, and that authorised work remains available, so that the fail-closed property is shown and not asserted.

Acceptance and operability

131. As an owner, I want one reproducible fixture driving both Workbench outcomes through normal product entry points, so that acceptance is the same test every time.
132. As an owner, I want the qualification result saved with its run manifest, receipt and observation identities, verifier showing reference, SEA-Forge criterion decision and evidence of both UI outcomes, so that the claim can be audited later.
133. As an owner, I want a generic provider result, a passing contract test or an old per-operation receipt refused as a stand-in for a journey, so that acceptance cannot be met by proxies.
134. As an integrator, I want an isolated integration workspace pinning exact compatible SEA-Forge, Cognate, Workbench and RealityTrace revisions in a run manifest, with published-package compatibility required before rollout, so that qualification is reproducible and an isolated run never stands in for a release.
135. As an operator, I want the existing and converged journeys compared for locating a refusal, tracing a claimed result to its source, asking "why?" and resuming the original item, so that the change is shown usable and not only correct.
136. As an operator, I want Conversation reads bounded, evidence detail loaded on demand, and execution time, retries, settlement lag, budget use and qualification gaps tracked, so that I can see where the path is slow or incomplete.
137. As an operator, I want a reconnect, a repeated delivery or a late evidence record to cause no duplicate execution, duplicate capability claim or acceptance by default, so that the system is safe under retries.

## Implementation Decisions

**Ownership**

- **Workbench owns the immutable operator-approved criterion** (the approved criterion snapshot), established through its authenticated record source, plus Task authoring, experiment scheduling and the operator's disposition.
- **SEA-Forge owns the versioned admission and settlement binding**: it validates the approved snapshot before the evidence-eligible path is allowed, binds the criterion digest at allow, writes the criterion decision, and keeps operation authority and consequential settlement.
- **Cognate owns trusted run identity**: the authenticated invocation principal, the Case Assignment admission, permitted producers at emission and at fold, the containment showing authored at the trusted runtime boundary, and the shared surface contract.
- **RealityTrace owns observations** with verifiable provenance and never issues the verdict (ADR-012). `sea-forge-capability` alone records improvement. Horizon reads the governed case, the Task link and the same settlement and evidence. Only the SEA-Forge managed case is a governed case; a Task with no Case Assignment is valid.
- Cross-repository rule (Q47): the approval reference, criterion and instrument digests, attempt and measured material revision are each bound at their own point in the run and must agree before settling.

**Identity hierarchy**

- An **identifier** names a record or scope. A **revision** names an immutable snapshot. A **digest** verifies a snapshot's bytes under a versioned encoding. A digest never stands in for an identity, and a claimed digest proves nothing without its authenticated source.

| Record (owner) | Required links |
| --- | --- |
| Approved criterion snapshot (Workbench) | Task, approved contract revision, criterion identity and digest, pinned instrument digests, approval reference, approving principal. The approved snapshot bytes and version determine the digest. |
| Admission binding (SEA-Forge) | Version, workspace, Task and criterion references, approval reference, criterion and instrument digests, admitted invocation and attempt, authenticated principal, governing context. |
| Containment showing (Cognate runtime) | Identifier, trusted runtime producer, provider and profile identity, the measured execution with its invocation and attempt, the observed containment facts. |
| Observation (RealityTrace) | Identity, authenticated producer, admitted invocation, attempt and verifier execution, matched criterion and instrument digests, pinned measured material revision, the measurement, the showing reference when one exists. |
| Criterion decision (SEA-Forge) | Task, contract and criterion revisions, instrument digest, attempt and measured material revision, decision identity and outcome, operation receipt references, observation reference, the matching showing where accepted, reasons. |
| Disposition (Workbench or Horizon) | Operator, approved material identity, the authoritative decision reference or an explicit override, historical provenance, current qualification. |

- Operation receipt, criterion decision and disposition stay three distinct facts, and neither product's view supplies missing authority. Each wire schema belongs to its owner and changes with its replay test. The shared encoding and cross-language digest vectors are an entry gate, frozen and checked at both ends before any writer is enabled.

**Author and freeze.** The approved declaration records the approving principal, the approval, the Task identity, the contract revision, the stable criterion identity, the canonical criterion digest and the requirement source, with kind, expected property, units or result shape, required status, measurement inputs, effective invocation and `unobserved` limits. Existing Task stores and SEA-Forge criteria and origin references are reused.

**Bind before effects.** A delegated start verifies the Case Assignment and takes the case, Task scope and agent identity from the assignment admission. The criterion is resolved from the approved Task revision, and its digest is bound to the governing context and the allow through the existing SEA-Forge criteria-binding seam, which keeps the grant's scope. Task moves follow the SLP binding-and-moving guard (row 8).

**Three scopes.** A measurement may also cover an explicitly identified set where later criteria support it. The first slice has one required test and a bounded governed invocation; there is no general multi-criterion scheduler.

**Qualify the observation.** Emitter standing is established separately from the claimed producer field. The exact RealityTrace row is verified through the existing correlation and ledger references, with hash-chain checks giving membership and integrity. The containment showing is produced at the trusted runtime boundary, linked to the measured process for that attempt, and persisted.

**First backend by proof.** Cognate's Linux bubblewrap provider is the only target for the first slice. The verifier's separate read-only launcher moves to the qualified provider boundary with the pinned instrument and keeps its read-only workspace and restricted environment. Kernel-backed facts are read for the exact execution (SLP G9). Qualification establishes isolation of the integrity-critical store, configuration, projection and authority surfaces; effects limited to the workspace; authority access isolated over network and sockets; and execution ending with the run. A candidate qualifies only when its trusted runtime can bind policy and configuration identity and observed containment to that exact execution.

**Verify and settle.** The criterion decision is persisted in the existing settlement ledger, linked to the applicable operation receipts and qualifying observations, and projected with its scope through the run views that Workbench and Horizon already read. Execution, termination and settlement facts stay separate in the run view. Existing refusals, rejections, escalations and the no-criterion escalation stay available with their reasons, and unrelated callers' behaviour is unchanged.

- Consequence of ADR-016: the minimal settlement receipt's export allowlist and its first-call, final-only and gate-first rules are not extended. The criterion decision is a separate record read through the run view, and a receipt reference still grants no read access.

**Crate boundary.** The Workbench connector keeps sending an authority request, evidence and settlement to the CEP authority route for each consequential invocation. The server coordinates Task and experiment verdicts because it already depends on both authority and settlement: it passes the admitted criterion or comparison and the exact evidence chain to the settlement crate, where evaluation stays. The dependency direction stays settlement → authority → core, and no new crate is added.

**Outcome ladder**

| Rung or exit | Evidence required and display |
| --- | --- |
| Proposed | Task intent or a requested operation exists, showing what was proposed and by whom. An actor's assertion alone stays communication. |
| Authorised | An applicable allow names the operation and governing context. An approval request stays visible until resolved. |
| Attempted | A linked execution start record establishes the attempt. |
| Observed | A record linked to the execution says what was observed and who supplied it. Uncontained or unqualified observations show their reason. |
| Verified | A producer with standing evaluated the approved criterion on qualified evidence. The result and scope are preserved. |
| Settled | The applicable SEA-Forge settlement establishes the displayed result, with its basis. |
| Disposed | A human disposition names the Task revision and the evidence considered. An override shows "accepted, not settled" beside the actual evidence stage. |
| Refused | Authority withheld the operation. The reason and any remaining available action show. |
| Failed | The admitted operation or measurement did not complete as intended, kept distinct from a qualified contradiction. |
| Contradicted | Qualified evidence disagrees with the approved expectation. The verification and settlement disposition stay accessible. |
| Inconclusive | The recorded reason an attempted outcome is unresolved: insufficient evidence, uncontained measurement, unresolved conflict or unavailable settlement. A Task awaiting its first action stays at its last established rung. |

- Projection runs in three steps: verify the source and scope of each fact; join only records whose bindings agree; render the highest established stage and any applicable exit.
- Execution lifecycle, criterion standing, settlement and disposition are retained independently, an operation's refusal stays with that operation, and disposition attaches after evidence progress is computed. A historical local pass has no edge into the join.
- One new pure projection in Workbench turns attributed events and receipts into stages and exits. Conversation and Task review both read that one fold, replacing the `DoneLevel` authority surface with historical Workbench, SEA-Forge and RealityTrace states mapped explicitly.
- Conversation classes are communication (assertion), operation (attempt plus gate decision), observation, verification and decision, derived from existing events and the SLP producer table.
- Cognate's projection standing resolver is wired at the running host, so claim and legacy rows cannot advance the authoritative view. The same producer rule applies at emission and at rebuild.

**References and surfaces.** Cognate's owner-qualified `SemanticRef` gains owner namespace, material kind, stable material identity and anchor, plus a selector: live resolves at the time of an authorised read; pinned carries an immutable revision or digest and resolves exactly that value. A semantic surface revision carries its schema version, stable surface identity, owner, bounded validated blocks, references and declared operation bindings. Placement and attention state stay outside it, a block's trusted producer and status come from the linked record, and copying or moving a placement preserves identity and provenance.

- The common versioned data contract and the trusted closed renderer dispatch live in `@godspeedai/cognate-ui-astryx`. There are no executable capability-supplied renderers, and the capability panel slot is retired. Unknown or unsupported versions render as visible unavailable material with a safe historical read path.
- One pane mechanism, two panes, per-role state. Flow and Freeform are arrangements of the same placement records; Viewer is renderer dispatch for a reference. Flow and Viewer come first.
- Release order: Cognate publishes the contract and a compatible runtime reader first, Workbench adopts, then Horizon with a compatible package upgrade.

**Operator attention.** The human-only focus guards are wired into the UI request and focus publish paths, the authenticated origin is preserved through the Workbench transport, and approval, overrides and attention actions share one identity boundary. A governed-event warning may stay salient without moving focus, and opening a view or approving a capability action remains distinct from moving focus.

**The "why?" interaction.** The composer resolves the pinned reference, and the guarded runtime invokes a read-only provenance operation using the existing query and evidence readers. The submission is recorded as an existing governed invocation with caller, pinned referent and operation arguments. Its linked result is appended through the runtime's existing result path and keyed by admitted invocation and evidence revision. A later model interpretation, if one is added, is communication.

**Horizon.** The live local governed-case writer in `horizon-cases` is retired with the keeper replacement, keeping local case history, original keys and a labelled legacy read path. Notebook case places remain note organisation, and Horizon history stays readable when keeper settlement is unavailable. The Cognate verified-assignment branch is adopted on the shipping release baseline: an entry gate for the Horizon increment, not a first-slice dependency.

**Transition and recovery**

- *Drain and admission.* The SLP drain gate holds for an authoritative mode change or projection rebuild. A workspace containing the store is rejected, and authenticated human steering is preserved with a runtime-derived origin.
- *Replay and cutoff.* Original ledgers and historical readers are kept. Actor-written passes replay as assertions, and historical local settlements keep the label "settled locally (before convergence)". The old/new cutoff is a version or writer boundary.
- *Loss of qualification.* An append-only fact through the existing authority path. Dependencies are tracked through recorded evidence links, and at the next consequential admission current qualification is resolved from the recorded dependency. The capability owner recomputes current standing from the remaining eligible evidence.

**Experiments**

- Terms: a **campaign** is the declared set of comparison opportunities for a capability claim. A **comparison** is an eligible predeclared unit under identified conditions. A **pair or repeat** can contribute within a comparison under its fixed rule. An **attempt** is one run with its execution, observation, verification and settlement history. Dependence between paired observations is preserved.
- The rule set is implemented once, in the existing settlement owner: `paired_noninferiority`, `static_ratio`, `regression_majority`, `reference_match`, `fields_present` and `human_judgment`, from the 12-04 specification, with McNemar report-only. A substitution is a new approved revision, and report-only metrics stay separate from the rule output.
- The documented parameters are examples, not defaults: margin .05 at a one-sided .90 level, a .90 maximum static ratio, a 2-of-3 regression majority, and 10,000 resamples with the recorded seed where the paired protocol applies.
- The older Python study runners stay as history, and Gauntlet stays standalone.

**Capability progression**

- `sea-forge-capability` quotes the contributing settlement references and the rule. The admitted capability declaration gains settled comparison lineage and reporting; the existing declaration and rebuild mechanism is reused.
- Uncertainty names the independent sampling unit in the frozen protocol and is reported with its method and assumptions.

**CEP export, GodSpeed-Agent and the canon**

- The export is a read-only projection of existing SEA-Forge settlements, validated against the applicable existing profile (evidence or settlement packet, execution trace, benchmark result or reality-gap answer). The profiles keep their different schemas, and CEP core is not changed.
- CEP-core leakage, unresolved profile limits and the branch-only RFC-0002 status go to a separate standards note. GodSpeed-Agent's developmental interpretation loses independent verdict authority. The canon's math layer carries the two metabolization conditions and the rate accounting, and the glossary cites it.

**Retired with its replacement.** Each goes in the change that lands its verified replacement, with a coverage test: workspace-wide proof selection as evidence (the legacy reader stays for history); the `DoneLevel` authority surface; local verdict authority in `world.settle` and `task.review.decide`; local authoritative round judging; Workbench's private surface writer and Horizon's local block grammar; the `horizon-cases` live governed-case writer; the Workbench projection prefix filter. The WP-22 promotion saga in the case runner is retired only when the per-artifact pin path covers its active callers, pending cases and recovery behaviour.

**Baseline and acceptance**

- Work happens in an isolated integration workspace from the reviewed source refs. Before a qualification run, the resulting commits and dependency resolution are frozen together in a run manifest. An isolated run may precede package publication; rollout may not.
- The paired acceptance fixture, from the post-review qualification plan, is a standalone Workbench Task that migrates a small local configuration schema from version 1 to version 2. The starting material is `config.json` containing `{"schemaVersion":1,"name":"sample"}` followed by a line feed. The expected material is the same file with `schemaVersion` the integer `2` and `name` intact. The one operator-approved criterion tests that the file parses as JSON and that the numeric version and preserved name match. The instrument and its dependencies are frozen outside the editable material. Each journey gets a fresh workspace instance, Task and attempt identities; fixture bytes, criterion semantics, toolchain and operator action are the same.
- Fixture check: the starting file has SHA-256 `68fcb1b937f93b023c3eed2dd42a39f2488b9b5040780c01a770084fb4f8e972`, and the expected version 2 file has SHA-256 `15a230cb36af531a3599ca34a125cd98ad1107add9a2d9ac109f627add317254`. Record both the byte checksum and the product's canonical pinned material reference.

**Governing spec and ADRs**

- When the approved interface is promoted, SEA-Forge's governing specification is updated in the same change (requirement origin and settlement-criteria provenance; settlement authority and declaration; the capability record), and an ADR for convergent governed execution records the accepted interface, delegated ownership, evidence and recovery guarantees.
- ADR-012 stands: no new ingest surface, daemon or store. ADR-017 stands: SEA-Forge binds the execution-profile digest the host claims and cannot verify it, so the trusted runtime authors the showing for the exact execution and SEA-Forge verifies the showing's producer standing and links.
- ADR-018 applies to SEA-Forge's public interfaces (SFWP routes and bodies, CEP record shapes, CLI output): additive first, a compatibility shim for at least one minor release for any break, and a reader forever for any written record shape. This is narrower than a literal reading of Q22 and is flagged under Further Notes.

## Testing Decisions

- **A good test drives behaviour at the highest existing seam and asserts only what a consumer observes**: a decision envelope, a settlement result, a ledger row, a run view, a rendered Conversation or inspector state, a rule's verdict from fixed inputs. No test inspects private helpers.
- **Denied paths prove absence**: no side effect and no child execution. Cover allow, deny, escalate, malformed input, timeout, nonzero exit and false success.
- **Every new refusal and unsettled reason has a test that produces it**, at the seam where it is observable. The conditions, by behaviour rather than reason code: missing containment showing; stale evidence; mismatched instrument; unsupported producer; missing verifier; attempt mismatch; changed criterion digest at allow or at settlement; wrong or expired delegated assignment; pending admission from before a mode boundary; unauthorised producer at emission; stale binding inside a run; revalidation refusing stale, missing or invalid qualification; unsupported surface version; unavailable referent; denied lookup; a writer refused for a workspace it no longer owns.
- **The defect test is written and run first** and fails for the expected reason, before the implementing change.

**Seams.** One primary seam per repository, existing seams throughout. These were proposed to the owner before publication and not separately confirmed. Raise a seam objection on this issue.

| # | Seam | Status | Owns |
| --- | --- | --- | --- |
| 1 | SEA-Forge: the booted server over its socket. The CEP authority verbs Workbench's connector sends (request, evidence, settle), the run view read back on the same socket, assertions on ledger rows. | Existing, primary | Criterion binding at allow; qualified-observation settlement; the criterion decision and its run-view projection; refusals; replay, restart and duplicate delivery; revalidation at reliance; a comparison settled through the same route. |
| 2 | SEA-Forge: crate-public functions, and the `sea-forge` CLI on a temporary Cell. | Existing | Golden vectors for the six fixed rules; the rate and variation-floor accounting; experiment declarations refused at freeze; contraction after loss of qualification; CEP profile validation. |
| 3 | SEA-Forge: the governed execution boundary (authorised invocation, admission, observation). | Existing | Producer standing and exact-slot mechanics only. Every behaviour is also asserted at seam 1. |
| 4 | Cognate Workbench: the product end-to-end journey through normal entry points, against real SEA-Forge and RealityTrace on the nominated backend. | Existing. **Acceptance seam** | The paired fixture's settled and unsettled journeys; Conversation and inspector states; "why?"; focus; override; refresh and replay. |
| 5 | Cognate packages: governed operation, execution provider, projection standing, the new surface contract. | Existing, one new test module | Admission and drain; the execution-bound showing; producer standing at fold; surface envelope versions. |
| 6 | Horizon desk tests with the fake case keeper; RealityTrace's observed tests. | Existing | Managed case open and read; observation source references. |

**Prior art**

- Seam 1, in `sea-forge-server`: `conformance_cep_authority` (boots the server and drives verbs over the socket) and `conformance_run_views` (execution, termination and settlement as separate facts).
- Seam 2: `criteria_provenance` and `no_criterion` in `sea-forge-settlement`; `conformance_m4a` in `sea-forge-capability`; `cep_contract_binding` in `sea-forge-authority`.
- Seam 3, in `sea-forge-server`: `convergence_t05_authorized_execution`, `convergence_t05_execution_observation` (late observation, wrong producer, duplicate delivery) and `convergence_t06_operational_settlement`.
- Seam 4, in Cognate Workbench at `6a0eab15`: `E2E-red-journeys-evidence`, `J-SW01-SETTLEMENT`, `J-SW02-PROOF-CONTRACT`, `J-COG-settlement-provenance`, `ui-settlement`, `E2E-ui-shell`, and the `just test-containment` and `just test-authority-settlement` recipes.
- Seam 5, in Cognate at `7eeac555`: `governed-operation`, `governed-system-reads`, `observation`, `standing`, `bubblewrap`. The verified-assignment suites exist only on the unmerged branch.
- Seam 6: Horizon `sea-forge-wire`, `workshop-case-handoff`, `desk-migrations`, `desk-grammar-closed`, `desk-blocks` at `3394453c`; RealityTrace `sxr-cli` observed tests and `convergence_t08_evidence_emission` at `1151d0b3`.

**The paired acceptance journeys (Q45)**

| Journey | Controlled condition | Asserted |
| --- | --- | --- |
| Qualified settlement | Approve the criterion, start the Task through Workbench, make the authorised change, run the approved verifier on the nominated provider under its reviewed execution profile. | Criterion and instrument match the admission and attempt. The trusted observation identifies the measured file and links the verifier's matching showing. SEA-Forge appends the criterion decision with its receipts and qualifying observation. Conversation shows the criterion settled for that revision. "Why?" shows the linked decision and provenance, and a replay preserves the pinned reference. |
| Missing showing | The same allowed path under the same isolation, with matching trusted showing evidence unavailable to settlement. Isolation is not changed. | The attempt and measurement are kept with an explicit missing-showing reason, and no accepted criterion decision can be derived. The Task shows unsettled for that revision. "Why?" explains the missing showing and preserves the original observation and authority links. |
| Scope and idempotency | After a qualified result, reopen review on changed material and replay the original measurement and decision records. | The previous decision stays bound to its original revision, and new material needs its own qualifying measurement. Duplicate delivery preserves one logical decision. |

**What each kind of evidence can establish.** A unit or schema test establishes contract compatibility only. Evidence of actual containment requires the supported execution check: **a skipped execution cannot qualify the slice.** Synthetic fixtures and runtime evidence are labelled separately. Run the journey on the real backend, record platform support, and qualify each further backend separately.

**Rule vectors** (entry gate for increment 3): fixed seeds and golden inputs for all six rules, covering ties, drift, exhausted budget, incomplete pairs, invalid rule or input and late evidence, pinned to frozen experiment contracts and checked against exact comparison references.

**Replay and mixed-version fixtures**: pre-convergence events and mixed-version surfaces (current, adjacent, historical, unsupported). Assert that original bytes and identity survive, that agent-written passes replay as assertions, that local verdicts keep their label, and that restart, rollback and duplicate delivery across the cutover behave as specified.

**Digest vectors**: cross-language golden digest vectors at the SEA-Forge end and at the Cognate and Workbench end, before any writer is enabled.

**Cutover checks**: explicit reliance followed by later disqualification; partial loss with a replayed update and a new decision; reader-first readiness; drain and switch; pause and roll back. Each expects the result stated in the post-review plan.

**Verification-to-seam map** (check → seam): approve and admit → 1, 4; observe, verify and settle → 1 (mechanics at 3); two Workbench journeys → 4, against a build proven at 1; evidence, focus and review → 4, refusals at 1; measured revision and later edit → 1, 4; late disqualification → 1, standing at 2; historical and mixed-version replay → 1, 4, 5, 6; operator usability → 4; Horizon reuse → 6; experiment and promotion → 2, one through-route case at 1; CEP conformance → 2.

**Gates**

- SEA-Forge: `just crate-check` and `just crate-test` in the loop; `just check`, `just test`, `just ci` and `just proof` before completion; `just no-async-kernel` if any dependency boundary changes; `just workbench-contracts-generate`, `just workbench-contracts-gate` and the SFWP conformance suite whenever a run-view body or verb changes; `just status-check` for the handoff.
- Cognate and Cognate Workbench: `just verify` on the owning revisions, and Workbench's `just test-containment` and `just test-authority-settlement` on the qualified backend.
- One compile writer per build directory. Build jobs and test concurrency are not raised to mask slowness on the memory-constrained development host.

## Out of Scope

- A new product, orchestration platform, experiment service, proof ledger or governing authority.
- A product merge, a broad UI redesign, executable capability-supplied renderers, or choosing a Freeform library.
- DomainForge formalisation of surfaces, which follows the first two slices and arrives later as a capability that drafts a governed revision.
- Rewriting historical events, re-running Loop 1 on its old runner, extending the old study scripts, or putting Gauntlet on the Task path.
- Changes to CEP core. Standards issues go to the separate standards note.
- A second execution backend before an explicit owner decision, and any platform-wide claim beyond the qualified backend.
- A general multi-criterion scheduler.
- A new public CEP export command before a named consumer exists.
- A new promotion gate derived from uncertainty, and McNemar's test as a decider.
- Horizon, experiment execution and capability promotion inside the first Workbench slice. They are later increments of this spec, not part of its acceptance boundary.
- The artifact-native stages S7 to S9 of #158 (#175, #176) and the CognitiveOS convergence tickets under #108 and #135, which keep their own specs.

## Further Notes

- **Design and decisions.** `.agents/reports/2026-12-07-convergent-governed-execution/` holds `design.md` (governs), `DECISION-LOG.md` (owner rulings Q0–Q49), `working-record.md`, the recon and the EGM review. The directory is not yet committed, so this issue is ahead of `main`.
- **Related issues.** #158 is the prior specification: its fixed rule set, contract binding (#163, closed) and paired runner (#164, closed) are reused, and #166 (Loop 1) becomes the first experiment Task. #108 is the CognitiveOS convergence specification (#116, #117 and #118 closed; #120, the WP-23 binding, open). #154 builds the real-bubblewrap containment proof lane. #190 publishes the authority decision; Horizon's governed runtime refuses to start until its third slice, an entry condition for the Horizon increment. #135 is the environment specification.
- **Seams** were proposed to the owner and not separately confirmed before publication. Raise a seam objection on this issue.
- **Open gates, in order.**
  1. First slice: bubblewrap must produce a trusted showing bound to the exact verifier execution (review finding R1; the reviewed provider returns none today).
  2. First slice: the compatible product baseline and run manifest must be recorded (R9).
  3. Before any writer: the wire schemas, shared encoding and cross-language digest vectors (R2).
  4. Horizon increment: a reachable integrated Cognate source for the verified-assignment branch. The cited integrated commit does not resolve in the primary Cognate repository (R10).
  5. Experiment increment: golden vectors pinned to frozen experiment contracts (R6).
- **Source anchors.** SEA-Forge code at `origin/main` (`10c34d8e`) is identical to the design's `77fdd9ce` for crates, contracts and recipes; only documentation commits separate them. A local checkout at `188a823b` lacks several files the design names, among them the contract-binding module, the no-criterion suites and the contract CLI command. Read anchors from `origin/main`.
- **Flagged for the owner: Q22 against ADR-018.** Q22 rules that interfaces may break freely provided history stays readable. ADR-018, accepted two days earlier, requires a compatibility shim for breaking changes to SEA-Forge's SFWP routes, CEP record shapes and CLI output. This spec follows ADR-018 for SEA-Forge's public interfaces and Q22 for product-internal ones. That reading has not been confirmed.
- **Flagged for the owner: SLP defaults.** Q31 accepts SLP draft rows 8, 12, 22, 23 and 24 as drafted. That ruling is recorded in the local decision log; the status on `origin/main` still lists the five defaults as awaiting ruling.
- **Not confirmed at runtime.** Nothing in this workstream is verified under effective containment. The host and provider smoke passes cover launch, permitted I/O and the configuration guard only.
- **Terminology gaps** for domain modelling, noted rather than silently coined:
  - **Task** as the merged unit of work is absent from SEA-Forge's terminology, which speaks of Managed Case, Plan Item and Execution Episode. Their relation is unstated.
  - **Criterion decision** is a new record kind beside Operational Settlement and Settlement Receipt.
  - **Containment showing** is defined in the SLP design and not in SEA-Forge's terminology.
  - **Disposition** already carries three vocabularies (improvement, case-record and governance), and this spec adds the operator's accept, rework and override.
- **Not changed by this spec.** No ticket merges, closes or deferrals are proposed. Tickets come from a separate decomposition.
