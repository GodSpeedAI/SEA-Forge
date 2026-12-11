# Tickets (published 2026-12-07)

Spec: GodSpeedAI/SEA-Forge#201. Tickets are its sub-issues with native blocking links. Each ticket names its repository; the program spans SEA-Forge, Cognate, Cognate Workbench, Horizon, RealityTrace, GodSpeed-Agent and the growth canon.

Startable today (no blockers): #203, #204, #205, #206, #207, #208.

| Ticket (repository) | Issue | Blocked by | Label |
|---|---|---|---|
| 01 Freeze the evidence-chain contracts and golden digest vectors (Cognate Workbench, SEA-Forge, Cognate, RealityTrace) | #203 | none | ready-for-agent |
| 02 One restartable server test driver for the evidence-path suites (SEA-Forge) | #204 | none | ready-for-agent |
| 03 Pin the integration baseline and record the run manifest (Cognate Workbench (integration tooling)) | #205 | none | ready-for-agent |
| 04 Reference selector and shared surface contract (Cognate) | #206 | none | ready-for-agent |
| 05 Make operator focus operator-only (Cognate Workbench) | #207 | none | ready-for-agent |
| 06 Evaluate the six fixed rules with golden vectors (SEA-Forge) | #208 | none | ready-for-agent |
| 07 Emit an execution-bound containment showing (Cognate) | #209 | #203 | ready-for-agent |
| 08 Bind the approved criterion at allow (SEA-Forge) | #210 | #203, #204 | ready-for-agent |
| 09 Approve a Task criterion and pin its instrument (Cognate Workbench) | #211 | #203 | ready-for-agent |
| 10 Settle a criterion on qualified evidence (SEA-Forge) | #212 | #210 | ready-for-agent |
| 11 Carry the qualified measurement's references into SEA-Forge (RealityTrace, then SEA-Forge) | #213 | #203, #212 | ready-for-agent |
| 12 Bind the approved criterion into the governed run (Cognate (runtime API), then Cognate Workbench) | #214 | #210, #211 | ready-for-agent |
| 13 Run the approved verifier contained and reconcile the settlement (Cognate Workbench) | #215 | #209, #213, #214 | ready-for-agent |
| 14 Project the criterion decision through the run view (SEA-Forge) | #216 | #212 | ready-for-agent |
| 15 Derive the outcome ladder from attributed records (Cognate Workbench) | #217 | #215 | ready-for-agent |
| 16 Gate review on settled evidence (Cognate Workbench) | #218 | #217 | ready-for-agent |
| 17 Render Conversation on the shared surface contract (Cognate Workbench) | #219 | #206, #215, #217 | ready-for-agent |
| 18 Ask "why?" about pinned evidence and open it in the inspector (Cognate Workbench) | #220 | #216, #219 | ready-for-agent |
| 19 Prove both Workbench journeys on the supported backend (Cognate Workbench) | #221 | #205, #215, #218, #220 | ready-for-human |
| 20 Cut a Workbench workspace over to the converged path (Cognate Workbench) | #222 | #218, #221, #223 | ready-for-agent |
| 21 Revalidate qualification at reliance (SEA-Forge) | #223 | #212, #216 | ready-for-agent |
| 22 Open a SEA-Forge managed case from Horizon (Horizon) | #224 | #190 | ready-for-agent |
| 23 Show the same settlement and pinned evidence in Horizon (Horizon) | #225 | #206, #216, #224 | ready-for-agent |
| 24 Hand delegated work to Workbench under the managed case identity (Horizon) | #226 | #224 (#120 closed) | ready-for-agent |
| 25 Retire the local governed-case writer with the keeper replacement (Horizon) | #227 | #225, #226 | ready-for-agent |
| 26 Settle an experiment comparison and account per eligible comparison (SEA-Forge) | #228 | #208, #212 | ready-for-agent |
| 27 Schedule an experiment Task's rounds (Cognate Workbench) | #229 | #221, #228 | ready-for-agent |
| 28 Record capability improvement from settled varied comparisons (SEA-Forge) | #230 | #223, #228 | ready-for-agent |
| 29 Export qualifying settlements through existing CEP profiles (SEA-Forge) | #231 | #216, #222 | ready-for-agent |
| 30 Interpret a cited capability record (GodSpeed-Agent, growth canon) | #232 | #230 | ready-for-agent |

## Existing-ticket changes applied 2026-12-07 (owner approved)

- Wired #166 (Loop 1): native blocked-by edges to #228, #229 and #230, plus one comment recording that Loop 1 now runs as the first experiment Task on the converged path. Its body and its `ready-for-human` label are unchanged.
- #190 and #120 are native blockers of #224 and #226. Neither was modified.
- No ticket was merged, closed or deferred.
- Update 2026-12-11: #120 is closed (WP-23 verified-assignment substrate landed in #240), so #226's blocked-by no longer waits on it; #226 proceeds under the Round 12 Route A ruling (DECISION-LOG) with its built-in blocker now only #224. The 2026-12-07 line above is the historical record and stands.

## Dependencies that are not tickets here

- **SLP's own implementation chain** (Cognate PRs; continuation record in `.agents/reports/2026-12-06-semantic-least-privilege/`): the binding-and-moving guard and runtime admission gate #214; the Workbench policy and standing resolver at the host gate #217; the drain gate gates #222. Owner decision 2026-12-07: these stay in SLP's chain and are named as entry conditions.
- **Owner step before #221 can start:** qualify the provenance of the exact bubblewrap binary the deployed verifier will use. The reviewed fixture covers temporary provider validation only.
- **Review finding R10 before #225:** a reachable integrated Cognate source carrying the shared contract and the verified-assignment branch.
- **Release order:** Cognate must release before Workbench pins it, for #209 and #214.

## Breakdown decisions (owner approved 2026-12-07)

- Granularity: 30 tracer-bullet tickets, each sized for one fresh context window.
- Labels: `ready-for-agent` on 29; #221 is `ready-for-human` for the owner step above.
