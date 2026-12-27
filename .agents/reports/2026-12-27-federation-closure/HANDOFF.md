# Continue here

**State: incomplete.** Independent checking of the 123 requirements has begun. An independent model judged the 73 that need only code, tests or the running programs: **3 pass** (TWIN-6, ORCH-6, HUM-3, waiting for the owner to accept them), **27 fail**, **43 not proved**. The other 50 have not been judged. 0 are settled. To hand this to a new agent, paste `START-PROMPT.md`.

The remaining work is GodSpeedAI/SEA-Forge **#305** with its open tickets. Closed: #306, #307, #309, #310, #311. Each ticket's newest comment says what was done, what was found and what is left.

## What is published
| Product | Version | Carries |
|---|---|---|
| Cognate-Workbench | v0.5.2 (f8593fb) | teams, standing responsibilities, clashes, proposed changes, work between machines. **Do not use 0.5.0 or older with a model:** its Experts were never sent their instructions (#134) |
| Horizon | horizon-v0.8.1 | the organization page, words given to a team from anywhere, Needs You |

## What was shown, and by what kind of evidence
| | Result | Not shown |
|---|---|---|
| Journeys (#313) | A to H passed in one run with a real model, 55 calls, Workbench 276a408 and Horizon 76dc408 | both "machines" were one laptop; a script played the person; one model, one run. Repeated on the published versions it did **not** pass: A, C and F passed, then D/E ran out of time because each model call took about 160 s |
| Two machines (#312) | laptop and Jetson over `tailscale serve`, SEA-Forge on both | a refusal of new work by the working machine is not shown there |
| Scale (#314) | 3 to 30,000 participants, once | with and without SEA-Forge, bursts, contention, recovery, storage, slowest answers |
| Releases (#315) | Linux arm64 archives installed and upgraded on the Jetson | installers for Windows, macOS and .deb by hand |
| Critics (#316) | six personas played by one model; five did their task, one within three actions | critics are programs: this is never evidence of what people find easy |

## Next, in this order
- **The findings of the independent check**, one ticket per group, in this order:
  1. Who may do what: #326 (between machines), #323 (standing responsibilities), #329 (approving), #327 (evidence), #333 (privacy). FED-4, FED-5, FED-15, MAND-4 and BUR-2 say that something may be allowed that should not be: read those first.
  2. How it behaves: #325 (events and waking), #324 (team leads), #328 (clashes), #322 (the model of the organization).
  3. Proof and measurement: #330, #332, #331 (scale), #335, #334 (the record itself, partly done once the rows are filled in).
- Then the 29 requirements that also need a real model or a critic: repeat the journeys (#313) with a model that answers in seconds, not minutes, and have them checked (`verify/README.md`).
- The rest of #312, #314 (SCALE-2 and SCALE-3 cannot be settled without it) and #316.
- **#317**, the owner's walkthrough (`WALKTHROUGH.md`), can happen at any time. 21 requirements need it, and all of those need other evidence too.
- **#318** closes last. `accepted_by` in `settlement.json` is filled in by the owner, not by the builder or the checker.

## How to work on a finding
`verify/verdicts.json` has every clause with the place that proves it or the reason it does not. The checker is strict and can be wrong: read the code first. When it is wrong, do not edit the verdict; give it the evidence and ask again. When the proof is missing but the code is right, write the test. When several findings share a cause, fix the cause once. `verify/README.md` says how to ask again.

## Easy to get wrong
- 0.5.2 was published while two `J-CELL-GATE` tests had just failed once on `main` (Cognate-Workbench #131). They passed on the same tree before and locally afterwards; the cause is not known. Wait for `main` before publishing.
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
