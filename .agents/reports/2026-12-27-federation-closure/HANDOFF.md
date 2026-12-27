# Continue here

**State: incomplete.** `settlement.json` is empty: 0 of 123 requirements are settled. The products are built, merged and published; nobody who did not build them has settled anything against the frozen criteria.

The remaining work is GodSpeedAI/SEA-Forge **#305** with its open tickets. Closed: #306, #307, #309, #310, #311. Each ticket's newest comment says what was done, what was found and what is left.

## What is published
| Product | Version | Carries |
|---|---|---|
| Cognate-Workbench | v0.5.2 (f8593fb) | teams, standing responsibilities, clashes, proposed changes, work between machines. **Do not use 0.5.0 or older with a model:** its Experts were never sent their instructions (#134) |
| Horizon | horizon-v0.8.1 | the organization page, words given to a team from anywhere, Needs You |

## What was shown, and by what kind of evidence
| | Result | Not shown |
|---|---|---|
| Journeys (#313) | A to H passed in one run with a real model, 55 calls, Workbench 276a408 and Horizon 76dc408 | both "machines" were one laptop; a script played the person; one model, one run; not repeated on the published versions |
| Two machines (#312) | laptop and Jetson over `tailscale serve`, SEA-Forge on both | a refusal of new work by the working machine is not shown there |
| Scale (#314) | 3 to 30,000 participants, once | with and without SEA-Forge, bursts, contention, recovery, storage, slowest answers |
| Releases (#315) | Linux arm64 archives installed and upgraded on the Jetson | installers for Windows, macOS and .deb by hand |
| Critics (#316) | six personas played by one model; five did their task, one within three actions | critics are programs: this is never evidence of what people find easy |

## Next, in this order
1. **#317**: the owner's walkthrough (`WALKTHROUGH.md`), 21 requirements that no agent can settle.
2. The missing evidence: the rest of #312, #314 (SCALE-2 and SCALE-3 cannot be settled without it) and #316, and the journeys repeated on the published versions.
3. **#318**: settle row by row. A row whose evidence exists need not wait for the others. Whoever verifies a row did not build it. Read `assurance.json` first: the kinds of evidence do not replace each other.

## Easy to get wrong
- Never edit `requirements.json` or `FROZEN.json`. `python3 matrix.py check`, then `report`.
- Workbench has no release bot: a version pull request, then `gh workflow run package.yml --ref main -f publish_release=true`. Horizon's release pull request must be closed and reopened to start its checks.
- A macOS job that failed after exactly 15 minutes with no steps never got a machine: `gh run rerun <id> --failed`.
- Two machines: use a `tailscale serve` port of its own and turn off only that one. `serve reset` would remove the owner's entries.
- `context.send` and all `cell.work.*` questions need a SEA-Forge with `resource_prefix`, 0.13.0 or later.
- On an 8 GB computer run one heavy test group at a time; several together time out and look like failures.
- `scripts/organization-federation.ts --hold FILE` in Horizon keeps an organization at work open for a critic or a look around, until FILE is deleted.
- Independent readers need the diff and the claims inline. Give them no tools and nothing private.
- `INCIDENT-context-disclosure.md`: what the provider kept cannot be established, so the incident is contained, not resolved.

Private working files, never to be committed, are in `.agents/reports/2026-12-27-federation-closure-local/` of the main checkout.
