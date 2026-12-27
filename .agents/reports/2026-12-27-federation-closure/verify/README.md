# The independent check

A model that built none of this judges each requirement word by word against its frozen criterion. `verdicts.json` holds its answers, unchanged. `record.py` carries them into `../settlement.json`.

## Checking again
1. Make a folder with `workbench/`, `horizon/`, `sea-forge/` and `domainforge/`, each from `git archive` of the merged revision, and `results/`: the (pass) and (fail) lines of the GitHub test jobs on exactly those revisions, and the ticket texts. Only public material goes in.
2. Correct the revisions and the known failures in `prompt-head.md`.
3. `python3 make-prompts.py <new folder> ID ...`
4. `VERIFY_DIR=<folder> bash astra.sh <prompt> <folder>/out/b01.json` for each; three at a time is fine on an 8 GB computer. It needs `bwrap` and a signed-in `codex`. The checker sees only that folder, read-only.
5. `python3 record.py <folder>/out "<revisions>"`. It rewrites `verdicts.json` with the answers in that folder, so copy the earlier answers you still rely on into the folder first.

`agy --model gemini-4-neon-high --mode plan --print` is the second independent checker, for a second opinion on a pass. It gets everything inside the prompt.
