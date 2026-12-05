# Runbook: the insurance triage demonstration (owner only)

Everything in the demo is synthetic. One script does all of it and asks you only for the things a
machine cannot do: your `sudo` password and your judgment on one claim.

## Before you start

- Use the integration worktree, not your main checkout: `~/projects/_wt/158/integration`. (Any checkout of
  branch `feat/158-verifiable-improvement` works; so does `main` once #177 has merged. Plain `main` today does
  not contain the demo files.)
- Have about 2.5 GB of free memory and 40 GB of free disk on `/` and `/mnt/c`. The script checks and stops if not.
- You need `sudo` on this machine, and `sudo` must ask for a password.

## The one command

    cd ~/projects/_wt/158/integration
    bash .agents/evidence/improvement/insurance-triage-1/run-demo.sh

It prints `Step N/11`, stops at the first problem with the exact error and what to do, and is safe to
run again: steps already done are skipped.

## What it will ask you

1. First run only: a build of `sea-forge` from this checkout (several minutes; no input needed).
2. Whether it should run three `sudo` commands that create the `godspeed-contracts` account and its
   directory. That account is not a login: you never use its password. You type YOUR sudo password.
   Answer `r` to let the script run them, or `m` to run them yourself.
3. `y` to freeze the decision-class policy and the contract (each asks for your sudo password).
4. Your name and `accept` or `reject` for claim C3: is the note's coverage conclusion right under
   clause 4.1 of `policy-document.md`? The note is `triage-note.json`.

## What success looks like

- `PASS reviewer absent`: C1 supported, C2 supported, C3 unresolved, escalated, no receipt.
- `PASS accepted, with a receipt and residue_sha256` (or `rejected` if you rejected).
- A card at `results/owner-run-card-reviewer-present.md`. Commit the `run-absent/`, `run-present/`,
  `owner-claim-inputs.json` and `results/owner-run-card-*.md` files beside this runbook.

To start over, delete `~/.local/state/sea-forge-demo/insurance-triage-1`. A frozen contract is never replaced.

## If something goes wrong

| What you see | Why | Fix |
|---|---|---|
| `godspeed-contracts: command not found` | It is an account name, not a program. | Never type it as a command. The script creates it for you in step 4. |
| `error: unrecognized subcommand 'contract'` | The `sea-forge` on your PATH is v0.3.0, which predates these commands. | Do not call it. The script builds and uses its own `target/release/sea-forge`. |
| `this checkout does not have the demo` | You are in `~/projects/sea-rs` on `main`. | Run the script from `~/projects/_wt/158/integration`. |
| `only N MB of memory is free` | The build needs 2500 MB. | Close browsers and other builds; check `free -m`; re-run. |
| `only N GB free on /mnt/c` | A full disk crashed this machine before. | Free space (compact the WSL disk from Windows); re-run. |
| `sudo must ask for a password` | `sudo -n true` succeeded. | Remove NOPASSWD for your account, then re-run. |
| `'sudo ...' failed` | Wrong password or the name already exists. | Read the message above it and re-run. |
| `already frozen but with a different digest` | An earlier attempt froze other files. | Only if you know it is stale: `sudo -u godspeed-contracts rm -rf /var/lib/godspeed/contracts/owner/insurance-triage-1`, then re-run. |
| `policy ... has no 'improve.open' row` | A different decision-class policy is frozen. | Follow the command the script prints, or add the row and re-freeze. |
| `python3 has no 'yaml' module` | The demo runner needs PyYAML. | `python3 -m pip install --user pyyaml`. |
| `FAIL reviewer absent ...` | The system did not behave as designed. | Stop; send the output to the engineer. |

Do not set `SEA_FORGE_CONTRACTS_ROOT` or any override: release binaries ignore them by design.
