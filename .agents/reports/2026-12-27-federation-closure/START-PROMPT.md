# What to paste to the next agent

> Continue the mission "Full Closure of the Federated Agent-Native Organization" for GodSpeedAI. It is **incomplete**, and you must not call it complete unless `matrix.py check` passes at 123 of 123.
>
> Repositories, all under `~/projects`: SEA-Forge (`sea-rs`), Cognate-Workbench, Horizon, DomainForge. Work in new git worktrees made from `origin/main`. Leave other checkouts and running programs alone.
>
> 1. In SEA-Forge on `main`, read `.agents/reports/2026-12-27-federation-closure/HANDOFF.md`, then GitHub issue GodSpeedAI/SEA-Forge #318 and the tickets it lists.
> 2. Run `python3 .agents/reports/2026-12-27-federation-closure/matrix.py report`. For the requirement you take, read its entry in `verify/verdicts.json`: every clause, whether it was proved, and what is missing.
> 3. Take the "Independent check" tickets in the order HANDOFF.md gives. For each requirement: decide whether the code is wrong or only the proof is missing, fix the one cause behind related findings, and add a test that fails without the fix.
> 4. After the changes are merged and released, have the requirement judged again by a model that built nothing, as described in HANDOFF.md under "Checking again". You never settle your own work and never edit a verdict.
>
> Rules: never change `requirements.json` or `FROZEN.json`. The kinds of evidence in `assurance.json` do not replace one another; a simulated user is never a person. 21 requirements also need the owner's own words (#317). Merge your own pull requests only when every check is green and no review comment is open, and wait for the checks on `main` before publishing. Send nothing private to a model or service. Tell the owner plainly what failed.
>
> Start with a short summary of the state and the first ticket you will take, then begin.
