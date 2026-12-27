# Contracts for this closure (names are fixed so parts can be built side by side)

## A. SEA-Forge decides about work between cells (Workbench `src/institutions/authority.ts`, `cells.ts`)
- Every operation goes through the existing `SeaForgeAuthority.decide / submitEvidence / settle`. No rule about who may do what is written in Workbench.
- Operations (kind capability): `cell.work.send` (before a request leaves; resource `cell:<host>`), `cell.work.accept` (before a case is opened
  for another cell; resource `cell:<guest>/institution:<id>`), `cell.work.step` (before every step of such a case; same resource).
  Claims: request digest, permission id, expiry, case, step. Operation ids derive from the case, so a repeat is the same operation.
- allow -> go on, keep {operationId, decisionId, ledgerEntry, worldRef} on the case. deny -> refused, with reason. escalate -> waits; appears in
  Needs You through the existing governance approvals; approval is bound to that operation. No answer -> waits, never allowed.
- Sending or accepting work between cells needs governance on. Without it `cell.invite` and `cell.join` say how to turn it on. One machine alone is untouched.
- When the case ends: evidence and settlement for `cell.work.accept`; the signed answer carries decision, evidence and settlement references; the asker
  settles `cell.work.send` with the signed answer as evidence.
- A cell that gives up or loses a case tells the other (`kind: "ended"` on the same signed channel) and also says so when next asked.

## B. Changes agents propose (Workbench `src/institutions/changes.ts`)
- An agent proposes only as part of its typed return: `expert_return({..., proposal})`. It grants nothing.
- Record: `Change { id, kind, by {institution, case, step, holder}, target?, terms?, reason, evidence: CaseRef[], answers, digest, status: proposed|refused|waiting|approved|declined|applied|withdrawn }`
- kind: `duty.new | duty.revise | duty.reassign | duty.retire | team.form | team.dissolve | routine.change | resource.change | capability.need`
- `answers` (worked out from records, never taken from the agent): coveredBy, teamsAble, temporaryEnough, standingCheaper, needsAuthority - each {value, because}.
- Refused without a person: fewer than 3 cited cases that exist and show the concern; concern already covered (names who); same proposal declined within 30 days.
- Applied without a person only when a standing permission covers it (`allows` in a mandate's terms) and it narrows or ends something of the same team.
- Otherwise a matter in the existing attention list: `kind: "change"`, digest-bound.
- Capabilities: `change.list`, `change.answer` (the attention answer path), and read-only `organization.overview` for agents and people.

## C. Conflicts between duties (Workbench `src/institutions/conflicts.ts`)
- Terms gain `effects: [{subject, change: "raise"|"lower"|"keep"|"set", value?}]`, `relies: [{subject, expects}]`, `windows: [{subject, from, to, use: "needs"|"blocks"}]`.
  Subjects are names of the approved .sea model where it has them (measures, resources, steps, policies).
- Found by index, not by comparing all pairs. `Conflict { id, class, standing: "observed"|"inferred"|"hypothetical", between, subject, because, evidence, certainty?, decidedBy, recommend }`
- Classes: competing-resource, incompatible-state, conflicting-commitment, inconsistent-priority, contradictory-policy, incompatible-schedule, downstream-effect,
  broken-assumption, local-gain-global-loss, conflicting-obligation, duplicate-work, missing-owner, authority-conflict, unintended-change.
- An agent may report an inferred one in its typed return (`conflict` with evidence and certainty). It becomes a matter; it never acts.
- A person's answer is kept as a priority and settles the same question from then on. Who decides comes from the model's authority.
- Attention `kind: "conflict"`.

## D. Attention item, as both products show it (additive)
`kind` adds "change", "conflict", "authority", "ended". Every item has: title, asks, because, who (institution, holder), stake, choices[{id,label,then}],
recommend|null, ifNothing, evidence[], since, digest. `standing` where a fact is not observed.

## E. Words people see (both products)
standing responsibility · team · case · Needs You · proposed / working / asleep / waiting for you / paused / ended. "Asleep" replaces dormant. No: mandate,
dispatch, episode, event subscription, substrate, projection.
