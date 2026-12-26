# ADR-019: Who may decide what an organization's records mean

**Status:** Accepted, 2026-12-26

## Context

SEA-Forge can describe its records in the terms of any organization's world, using a map DomainForge generates and a *binding* that says which record means which declared step. A binding is consequential: whoever controls it decides what the evidence appears to say. A wrong or hostile one could report an unreviewed run as an approval.

The first version read two files from the cell root and an `approved_by` field that nothing checked. With one trusted operator that is weak; with several people it is no control at all.

## Decision

A binding has effect only while an approval by an authenticated, authorized person stands in the ledger.

1. **Identity comes from the kernel.** Both acts are protected SFWP requests. The actor is the one the socket's peer credentials resolve to (U-07). Nothing in a request or file can name the approver.
2. **Authority is granted explicitly, for each world.** The policy surface `event_bindings` denies by default. A grant names one role, the worlds it covers by name, and the acts it allows: `propose`, `approve`, `withdraw`. There is no wildcard. A policy without the surface allows nothing.
3. **A program cannot approve.** The roles `agent`, `service`, `system` and `R-AA` may propose. A policy that lets them approve or withdraw does not load.
4. **Nobody approves their own proposal.** The approver must be a different actor from the proposer. A one-person cell can set `sole_operator: true`; every approval then carries that fact, and so does every event that rests on it. An approval given by someone who had already proposed that content stands only while the setting stays on. Whether it was their own is fixed when they decide.
5. **An approval covers exact content.** It names the digest of the world, map and binding together. A changed byte, a new world version or another world has no approval.
6. **At most one binding is in force for a world.** A later approval replaces the earlier one. The decider names the last approval or withdrawal they saw for that world, not its content: the same content approved again is another decision. So nobody overwrites or withdraws an approval they have not seen. A request without a grant is refused before anything is written.
7. **Authority must still stand when it is used.** Each delivery or recovery pass asks the active policy again whether the approver's role still holds `approve` for that world, and for a self-approval whether the cell still has a sole operator. If not, or after a withdrawal, the record becomes an `unmapped` gap with its reason. The gap becomes an event once a standing approval exists. An approval that no longer stands can be given again, for the same content, by someone who may give it now. `event_binding_list` says when a world's binding no longer stands.
8. **History is not rewritten.** Withdrawal and replacement affect later events only. Each event names the approval it rests on.
9. **Files alone have no effect.** Content placed in the cell root without a ledger approval is ignored, and the gap says so. The built-in FDE map stays compiled in and cannot be overridden.

## Relation to other approvals

| Act | Who decides | Where |
| --- | --- | --- |
| This is our organization | The organization's own operator, confirmed at a terminal | Horizon |
| This arrangement may start work | The same, naming the exact holders | Horizon, Workbench |
| These records mean these steps | A person this policy grants `approve` for that world | SEA-Forge |

None implies another. Approving a model in Horizon does not approve a binding here.

## Limits

- Any process of a user can open the socket as that user. People who must be kept apart need different operating-system users, or the gateway (U-07).
- An actor removed from the identity bindings can no longer act, but an approval they gave stands while their role still holds the grant. Withdraw it to end it.
- Whoever can write the ledger's files can forge an approval: the `event-bindings` stream is hash-chained, not signed. The cell root must be writable by the server's user only.
