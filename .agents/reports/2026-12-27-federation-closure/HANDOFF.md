# Continue here

**State: incomplete.** `settlement.json` is empty: 0 of 123 requirements are settled. Much is built; none of it has been settled by somebody who did not build it.

The remaining work is GodSpeedAI/SEA-Forge **#305** with tickets **#306 to #318**. Each ticket lists what it waits for. Take any whose blockers are closed. The review findings are comments on #306 and #307.

## Before starting
1. Read #305, then the ticket and its comments.
2. Read `CONTRACTS.md` here for the shapes the parts share. Never edit `requirements.json` or `FROZEN.json`.
3. In this folder: `python3 matrix.py check`, then `python3 matrix.py report`.

## Branches, all pushed
| Repository | Branch | Ticket |
|---|---|---|
| Cognate-Workbench | `feat/federation-closure` | #309, integration |
| Cognate-Workbench | `feat/fc-cells` | #306 |
| Cognate-Workbench | `feat/fc-changes` | #307 |
| Cognate-Workbench | `feat/fc-ui` | #308 |
| Horizon | `feat/fc-desk` | #310 |
| SEA-Forge | `feat/federation-closure-2` | this record and the study results |

On the machine where this was made they are worktrees under `~/projects/_wt/fo/`. Private working files, never to be committed, are in `.agents/reports/2026-12-27-federation-closure-local/` of the main checkout.

## Easy to get wrong
- Two machines: use a `tailscale serve` port of its own and turn off only that one. `serve reset` would remove the owner's entries.
- `context.send` and all `cell.work.*` questions need a SEA-Forge with `resource_prefix`, 0.13.0 or a build of main.
- Independent readers need the diff and the claims inline. Give them no tools and nothing private.
- 21 requirements need the owner's own judgement (#317). No agent can settle them.
- `INCIDENT-context-disclosure.md`: what the provider kept cannot be established, so the incident is contained, not resolved.
