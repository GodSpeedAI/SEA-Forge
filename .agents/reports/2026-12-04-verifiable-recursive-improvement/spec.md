## Problem Statement

The owner wants GodSpeed to get better at its work from the evidence its work produces: more
reliable, cheaper, and needing less of the owner's attention. Today that cannot happen safely.

- **Settlement accepts work nobody said how to judge.** On SEA-Forge's local settlement path, a
  completed run with no declared criterion is accepted on completion alone, and the manager and the
  built-in plan templates produce items with empty criteria.
- **Improvement machinery exists seven times and is closed nowhere.** SEA-Forge, Gauntlet, SWE_SEED,
  Workbench, RealityTrace, GodSpeed-Agent and sea-rs's preregistration routine each hold part of an
  improvement loop. None hands its result to the next.
- **The words disagree.** Four outcome vocabularies, five settlement record kinds, and "promotion"
  meaning three different acts.
- **Evidence is gathered and not used.** About 48,600 agent events are recorded; nothing reads
  RealityTrace's verdicts back into a skill, tool, check or harness.
- **An improving agent could change how it is judged.** Agents working from the command line write
  files as the owner's account, so nothing stops one from editing the task set or threshold that will
  judge its own change.
- **Every decision waits for the owner, or none does.** There is no rule for which decisions an
  agent may take on its own.

## Solution

Connect what exists instead of adding services.

1. **Fail closed.** A completed run that declares no criterion settles as `Escalated` with basis
   `no_criterion`. After one release that warns, an item with no criterion cannot be planned.
2. **One case lifecycle for three kinds of work.** Doing the work, improving how it is done, and
   improving how improvement is done follow the same states: opened, contract frozen, allowed,
   executed, observed, judged, disposed, residue recorded. Only what the candidate changes differs.
3. **A contract the improver cannot write.** The files that say how a case is judged (criteria, task
   set, regression set, prediction) are frozen into a directory owned by a separate operating-system
   account. SEA-Forge recomputes the contract's digest and binds `contract:<sha256>` into the allow,
   and refuses settlement if the contract changed.
4. **One paired evaluation procedure.** The T18 paired procedure is generalized to any contract: an
   A/A noise run, repeated paired runs, fixed rules, and a report submitted as evidence by an
   evaluator that is a different actor from the proposer.
5. **Disposition with residue.** SEA-Forge settles each contract claim through its existing CEP
   settlement. An operation is accepted only if every mandatory claim is supported. The settlement
   keeps the residue: problem key, cause hypothesis, candidate digest, prediction against
   observation, cost, applicability, generation, proposer, evaluator, scope and evidence digests.
6. **The first improvement is a removal.** Cutting the tools TokenEconomizer marks unused in the
   `cognate` repository, judged on at least 30 tasks built from Git history.
7. **Decisions triaged by blast radius.** Gauntlet's four `BlastRadius` words classify each operation
   type in a policy file inside the protected directory. Triage only raises: a two-way door
   (`contained`, `local`) runs without the owner only where existing policy already allows it and
   every condition of its class is a settled claim. One-way doors and unknown operations go to the
   owner. A revert for cause returns the class to the owner.
8. **Scope from the first record.** `owner`, `global` or `client:<id>` on every record; THOTH filters
   by it; nothing client-scoped runs until the contained per-client labs exist.
9. **Then agents propose and outputs are registered.** The artifact-native desk-door grant becomes
   the one write path for agent-made files, accepted outputs are registered as artifacts, and
   artifact-IP stage transitions run as ordinary governed cases.

The full design is `.agents/reports/2026-12-04-verifiable-recursive-improvement/design.md` in this
repository, with every owner ruling in `DECISION-LOG.md` beside it.

## User Stories

Fail closed

1. As the owner, I want a completed run with no declared criterion to be held for review instead of
   accepted, so that nothing is recorded as done without a stated way to judge it.
2. As the owner, I want the held settlement to say "no criterion was declared", so that I know why it
   reached me.
3. As the owner, I want a list of past acceptances that relied on no criterion, so that I can review
   them without the ledger being rewritten.
4. As an operator, I want items the manager proposes to state that they need my judgment, so that
   they reach me as judgments, not as silent acceptances.
5. As an operator, I want every built-in plan template to declare a criterion for each item, so that
   normal work never reaches the held path.
6. As an operator, I want a warning when I plan an item with no criterion, and later a refusal, so
   that I can fix templates before the rule becomes strict.

M0

7. As the owner, I want one ordinary case settled end to end through the governed path with a real
   criterion and evidence bound to the case, so that I know the basic path works before improvement
   is built on it.

Contracts

8. As the owner, I want to freeze a contract from a draft folder with one command, so that the
   criteria, task set, regression set and prediction are fixed before any evaluation.
9. As the owner, I want the freeze to print the contract's digest, so that I can cite it.
10. As the owner, I want a frozen contract never to change, and a revision to be a new contract with
    a new digest, so that every result stays tied to what it was judged against.
11. As the owner, I want the contract files readable by agents but writable only by a separate
    account, so that an agent running as me cannot change how it is judged.
12. As the owner, I want the setup command to refuse to proceed if my `sudo` does not ask for a
    password, so that the separation is not silently void.
13. As the owner, I want my cached `sudo` credential cleared when a freeze ends, so that an agent in
    the same session cannot reuse it.
14. As the owner, I want a contract with no claims, an unknown rule, or too few tasks refused at
    freeze, so that empty or malformed contracts never exist.
15. As an agent, I want to read a contract as structured data through one command, so that I never
    parse the contract format myself.
16. As the owner, I want SEA-Forge to check the contract's digest and ownership when it allows an
    improvement operation, so that the decider, not the runner, guards the contract.
17. As the owner, I want settlement refused if the contract changed after the allow, so that a
    result is never judged against different terms.

Paired evaluation

18. As an evaluator, I want to build a task set from commits whose new tests fail before and pass
    after, so that each task has a known answer without reading private transcripts.
19. As an evaluator, I want each task run in a fresh worktree with one pinned model and agent
    command, so that arms differ only in the candidate.
20. As an evaluator, I want an A/A run that compares the current setup with itself first, so that
    noise is measured before any candidate is judged.
21. As the owner, I want a candidate not run at all when noise already exceeds the margin, so that
    tokens are not spent on a result that cannot mean anything.
22. As the owner, I want per-run and per-experiment token and time ceilings, so that an experiment
    cannot overspend.
23. As an evaluator, I want runs recorded in an append-only file and resumed after a stop, so that an
    interrupted experiment does not restart.
24. As the owner, I want a fixed set of judging rules (paired non-inferiority, static ratio,
    regression majority, reference match, fields present, human judgment), so that every contract is
    judged by known code.
25. As the owner, I want McNemar's test reported but not deciding, so that I see it without it
    overruling a better-powered rule.
26. As the owner, I want the evaluator to be a different actor from the proposer, both recorded, so
    that no one judges their own work.
27. As the owner, I want the result tied to the runner version the operation was opened with, so that
    a swapped or fabricated report is refused.

Disposition, residue, activation

28. As the owner, I want each contract claim settled through SEA-Forge's existing settlement, with an
    unevidenced claim left unresolved, so that no new judging engine exists.
29. As the owner, I want an operation accepted only when every mandatory claim is supported, rejected
    when one is contradicted, and escalated otherwise, so that partial evidence never passes.
30. As the Elephant (later), I want every disposition, accepted or not, to keep its residue, so that I
    can see what was tried, predicted and observed before proposing again.
31. As the owner, I want one disposition card per decision and one weekly digest, so that I review
    outcomes in minutes.
32. As the owner, I want activation to be a separate, recorded act after acceptance, committed in
    Git, so that I can see and undo it.
33. As the owner, I want a rollback to be its own case that shows the baseline restored, so that
    undoing a change is as governed as making it.

Loop 1 and adversarial checks

34. As the owner, I want loop 1 to cut TokenEconomizer's unused tools in `cognate` and accept it only
    if pass rate is not more than 5 points worse and tool-schema tokens fall by at least 10%, so that
    the first improvement is a measured removal.
35. As the owner, I want a fabricated evidence file, an edit to a contract file, and an empty contract
    each refused, so that I know the boundary holds against the obvious attacks.

Cross-domain and compression

36. As the owner, I want a small insurance triage case (synthetic documents) settled through the same
    path, with a reference claim, a required-fields claim and a human judgment, so that I know the
    contract does not depend on code or tests.
37. As the owner, I want that case deferred, not accepted, when the reviewer is absent, so that a
    missing judgment never passes.
38. As the owner, I want one recurring judgment replaced by a deterministic check only if it accepts
    no more wrong answers on held-out cases with planted failures, so that cheaper checks never lower
    the bar.

Decision triage

39. As the owner, I want each operation type classed by blast radius in a policy file I freeze, so
    that the system cannot reclassify its own decisions.
40. As the owner, I want triage only to raise a decision's class, never to turn a deny or escalation
    into an allow, so that the class table cannot weaken existing policy.
41. As the owner, I want each automatic condition to be a settled claim the request cites, so that a
    requester cannot assert its own conditions.
42. As the owner, I want unknown operations and a missing policy file to send every decision to me,
    so that the default is safe.
43. As the owner, I want to approve an owner-class escalation the same way I approve a policy
    escalation, so that there is one approval path.
44. As the owner, I want a class to return to me after any of its automatic decisions is reverted for
    cause, and to stay mine until I clear it, so that automation that went wrong stops.

Scope

45. As a client, I want my material visible only in my scope, so that it never appears in another
    client's work or in the shared library.
46. As the owner, I want THOTH to answer only from the asked scope plus global material, so that
    answers cannot leak across scopes.
47. As the owner, I want activation into the shared `~/.agents` library to require global scope with
    global or owner evidence, so that client-derived skills never become shared.
48. As the owner, I want no client-scoped operation allowed until contained per-client labs exist, so
    that agents running as my account never hold client material.
49. As the owner, I want a commit to `~/.agents` refused when it adds a skill without `scope: global`,
    so that mistakes are caught even outside the governed path.

Agents propose and artifacts are registered (later stages)

50. As the Elephant, I want to write candidates only through a grant naming my lab directories, so
    that I can propose without touching contracts or activation files.
51. As the owner, I want accepted outputs registered as artifacts at their settled digest with a
    rights profile, so that every accepted output has an identity and owner.
52. As the owner, I want artifact-IP stage transitions to run as ordinary governed cases, so that IP
    maturity is judged like any other claim.

## Implementation Decisions

- **Two settlement paths stay.** The local settlement (process criteria) gains the fail-closed rule;
  improvement operations use the CEP path, which already binds criteria into an allow and refuses
  changed criteria. Two different types share the name `SettlementCriteria`; the core one gains a
  single "declares a criterion" predicate used by settlement, planner and audit.
- **Fail-closed rule.** Criterion fields that count: exit-zero, required artifacts, stdout match,
  agent-output match, approval required, evaluator, records. Checked after authority verdicts and
  before the write-only and completed-run branches. Uses the existing `Escalated` status, so stored
  readers do not break.
- **Contract module in SEA-Forge core.** Pure functions: parse a list file (frontmatter with `type:`
  and exactly one pipe table), compute a manifest (SHA-256 per regular file, sorted; no symlinks or
  subdirectories), the contract digest (SHA-256 of the manifest text), a contract and claim model, a
  closed `Rule` enum, and a `Scope` type (`owner`, `global`, `client:<id>`). The artifact-native list
  files later use the same parser.
- **Contract directory.** `/var/lib/godspeed/contracts/`, account `godspeed-contracts`, parent owned
  by root, files 0644. Layout: `policy/decision-classes.md` and `<scope>/<contract-id>/` with
  `criteria.md`, `tasks.md`, `regression.md`, `prediction.md`, `MANIFEST.sha256`. From the stage
  where the Elephant proposes, held-out files are 0640 to an evaluator group.
- **CLI on the existing `sea-forge` binary.** `contract init | freeze | show --json | verify`,
  `improve open | settle`, `disposition card | digest`, `ledger audit-no-criterion`. `init` prints the
  privileged commands and runs none; `freeze` brackets its `sudo` calls with `sudo -k`.
- **Contract binding.** An improvement operation's action carries `contract_ref`. In `decide`, an
  allow resolves the contract under the root only, checks file ownership and digest, and records
  `contract:<sha256>` in the decision's policy references beside `settlement-criteria:`. Failures
  deny with `contract_unbound`. CEP settlement recomputes the digest and refuses
  `contract_digest_mismatch`.
- **Evidence mapping.** Each contract claim is a CEP claim. Rule outcome `supported` becomes one
  supporting evidence item, `contradicted` one contradicting item, `unresolved` none. The runner's
  file digest is echoed as `verifier_sha256` and checked by the existing echo check.
- **Residue.** An optional, additive object on the CEP settlement declaration; the receipt carries
  its digest only.
- **Paired runner.** Python with the standard library and `yaml`, like T18's runner; phases
  `build-tasks`, `run`, `score`, `report`, `submit`. Reads contracts only through `contract show`.
  Never writes under the contracts root. Per task an arm passes on at least 2 of 3 repeats.
  Non-inferiority uses a paired bootstrap over tasks (10,000 resamples, seed recorded). Runs are
  sequential. Ceilings: 150,000 tokens and 15 minutes per run; an experiment ceiling set from the
  first week's measured spend.
- **Loop 1 contract.** Frozen twice: first without regression rows for the A/A run, then with the
  regression set the A/A run produced, for the candidate run.
- **Activation in loop 1.** TokenEconomizer `toolprune apply` on `cognate`, committed with the
  operation id. Rollback is TokenEconomizer `restore` or `git revert` as its own operation naming
  what it reverts and why.
- **Decision triage.** A policy loader in the authority reads the frozen policy file, checks
  ownership, and records its digest. Columns: operation, blast radius, automatic-when (condition
  names). Condition names form a closed set (`disposition_supported`, `regression_passed`,
  `rollback_ref_present`, `lab_only`, `tests_not_weakened`, `lockfile_patch_minor`,
  `zero_callers_on_main`, `reversible_toggle`, `scope_narrowing`, `within_spend_ceiling`,
  `ci_green`, `standing_authorization:<name>`); a condition holds when the request cites a settled
  claim of that name in the same scope. On an allow: unknown, one-way, or unmet becomes `Escalate`
  with reason `owner_class` (approvable like `policy_escalate`); otherwise the decision carries
  `class:auto` and the policy digest. A stated class is raised to the policy class, never lowered.
- **Circuit breaker.** An append-only `decision-class-holds` stream under the Cell. A for-cause
  rollback of a `class:auto` decision adds a hold; clearing a hold is an owner-class operation.
- **Scope.** Records without scope read as `owner`. THOTH's `ask` gains a required scope and filters
  between opening the ledger snapshot and answering. `library_activate` requires `global` and
  global-or-owner evidence (`scope_violation`). A switch keeps `client:<id>` operations denied with
  `client_scope_unavailable` until contained client labs exist.
- **Later stages** apply the changes X1 to X11 and IP-1 to IP-9 recorded in the design to the
  artifact-native knowledge-work design's own plan.

## Testing Decisions

- **Good tests check behaviour at the highest existing seam**: a settlement result from a claim, a
  decision and settlement from the CEP authority service, a CLI command's output and refusal on a
  temporary Cell and contracts root, and a rule's verdict from fixed inputs. No test inspects private
  helpers.
- **Seams used** (all existing except the runner's): the local settlement entry points; the CEP
  authority service's decide and settle (prior art: the CEP settlement, approvals and authority test
  suites in the authority crate); the `sea-forge` CLI on a temporary Cell (prior art: the CLI crate's
  integration tests); THOTH's `ask`; the planner's template derivation; the runner's rule functions
  with fixed seeds.
- **Every new refusal reason has a test that produces it**: `no_criterion`, `contract_unbound`,
  `contract_digest_mismatch`, `owner_class`, `scope_violation`, `client_scope_unavailable`.
- **The defect test is written and run first**, before the fix, to confirm at runtime that an empty
  claim is accepted today.
- **Contract digests**: stable under file order, changed by one byte, symlinks refused.
- **Ownership checks** use a test-only root override; a file owned by another uid is tested where the
  test can create one and skipped with a printed reason otherwise.
- **End to end**: loop 1 itself, the three adversarial checks against the real contract directory,
  the insurance case, and one automatic plus one owner-class decision appearing in a weekly digest.
- **Host limits**: one Rust crate built at a time with at least 2.5 GB free memory; runner runs are
  sequential.

## Out of Scope

- Any new service, database, evidence store, memory store, settlement service, dashboard or
  orchestration framework.
- Claims that the improvement process itself improved; the records are kept, the claim waits for at
  least 10 dispositions under one policy version.
- Replay over recorded experiment trees, probes, parallel candidates, novelty bonuses, changing edit
  budgets.
- A retrieval index (pgvector first, RuVector later, always rebuildable) until a loop needs one.
- Neural adapters, activation steering, weight edits, reinforcement learning.
- A field naming the five verification grounds.
- Decisions by Gauntlet, SWE_SEED or Workbench; their gates supply evidence only.
- New IP features beyond the existing artifact-IP stages.
- Use of the Jetson model endpoint before it requires a caller-held key.
- Client-scoped work before the contained per-client labs exist.

## Further Notes

- **Design and decisions**: `.agents/reports/2026-12-04-verifiable-recursive-improvement/` holds
  `design.md` (governs), `DECISION-LOG.md` (owner rulings G1-Q1 to G4-Q30 and reconciliation DR-1 to
  DR-8), the brief, the synthesis and the recon. `README.md` there gives the order of authority.
- **Related issues**: #108 (CognitiveOS convergence), #118 (M0; its remaining criteria move to the
  stage with #142), #135 (environment), and the later-stage dependencies #141, #142, #117, #137 /
  Cognate #98.
- **Not changed by this spec**: the ticket merges, closes and deferrals drafted in the brief
  ("Ticket changes") are left for the owner.
- **Seams** were not separately confirmed with the owner; the owner asked for the spec and tickets to
  be produced without further approval gates. Raise a seam objection on this issue.
- **Unconfirmed at runtime**: the fail-open settlement defect (found by reading code at `188a823b`),
  and whether `cognate` yields 30 qualifying tasks (fallback: Horizon, then a deterministic-oracle
  experiment).
