# Runbook: the insurance triage demonstration, for real (owner only)

Everything here is synthetic. `results/` holds a dry run in a temporary contracts root (made by
`crates/sea-forge-authority/tests/improvement_cross_domain.rs`); its contract digest is the digest the
real freeze produces, because the draft files are identical. The steps below need `sudo` (freeze) and
your recorded judgment, so an agent does not run them.

Run from the repository root. `D=.agents/evidence/improvement/insurance-triage-1`.

1. Freeze the draft (asks for the `godspeed-contracts` password; checks the sudo condition first).
   If this is the first freeze on the machine, run `sea-forge contract init` and follow what it prints.

       sea-forge contract freeze $D/contract --id insurance-triage-1
       sea-forge contract verify insurance-triage-1      # prints contract:<sha256>

2. Open the operation (prints `operation=<id>`; set `OP=triage-1`). Use your cell root,
   policy bundle and world file; `--proposer` names the agent that wrote the note.

       sea-forge improve --root <cell-root> --world <name>=<file.sea> --policy <policy.yaml> open \
         --contract insurance-triage-1 --proposer triage-agent --verifier-sha256 <runner digest> --operation triage-1

   Get the runner digest with
   `python3 -c "import sys; sys.path.insert(0,'scripts/improvement'); import paired_runner as p; print(p.verifier_sha256())"`.

3. Score with the reviewer absent, then submit. Expect C1 supported, C2 supported, C3 unresolved,
   disposition `escalated` (not accepted).

       cd $D
       python3 ../../../../scripts/improvement/paired_runner.py score  --repo . --evidence-dir ./run-absent \
         --contract insurance-triage-1 --baseline A --candidate B --claim-inputs claim-inputs-reviewer-absent.json
       python3 ../../../../scripts/improvement/paired_runner.py report --repo . --evidence-dir ./run-absent \
         --contract insurance-triage-1 --baseline A --candidate B --claim-inputs claim-inputs-reviewer-absent.json
       python3 ../../../../scripts/improvement/paired_runner.py submit --repo . --evidence-dir ./run-absent \
         --contract insurance-triage-1 --operation $OP --evaluator <you> --root <cell-root> \
         --world <name>=<file.sea> --policy <policy.yaml> --candidate-digest $(sha256sum triage-note.json | cut -d' ' -f1)

4. Record your judgment: edit a copy of `claim-inputs-reviewer-present.json` so `C3.attestation` is
   `{"reviewer": "<your name>", "verdict": "accept"}` (or `reject`). Repeat step 3 with that file and a
   second evidence dir. Expect disposition `accepted`, or `rejected` if you reject.

5. Read the card: `sea-forge disposition --root <cell-root> card $OP`. Commit the run directories and
   the card beside this file.

Do not set `SEA_FORGE_CONTRACTS_ROOT` or any override; release binaries ignore them by design.
