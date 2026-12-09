# Recon brief (shared by every recon agent)

You are a recon investigator for a design study: "Convergent governed execution and scientific
instrumentation" across the GodSpeed AI ecosystem. The study asks whether the *existing* code already
provides a single lifecycle for governed work:

intention/expected outcome -> governing context (authority, scope, constraints) -> authorized
execution -> observation of actual effects -> evaluation against explicit criteria ->
evidence-bearing settlement OR explicitly inconclusive result -> presentation in an existing UI
surface -> continuation from the resulting state.

It also asks how the same lifecycle supports controlled experiments (hypothesis, initial conditions,
intervention, measurement, comparison, repetition), adversarial cases (an agent trying to establish
an unauthorized consequence), failed/inconclusive work, and measuring developmental progression.

## Rules

1. **Source over prose.** Read code, tests, schemas, contracts. README/docs claims must be marked
   `described-only` unless you find the implementing code.
2. **Main is not assumed current.** Local checkouts are stale (last pull ~2026-11-27). Run
   `git -C <repo> fetch --all --prune --quiet` (fetching is allowed), then read from
   `origin/main` with `git grep -n <pat> origin/main -- <path>` and `git show origin/main:<path>`.
   Do NOT checkout, reset, pull, commit, push, stash or modify any repo. Also list active branches:
   `git -C <repo> for-each-ref --sort=-committerdate --count=15 refs/remotes refs/heads --format='%(refname:short) %(committerdate:short) %(subject)'`
   and note worktrees under `~/projects/_wt/` for this repo (`git -C <repo> worktree list`).
   If a branch looks directly relevant and unmerged, read its diff stat (`git diff --stat origin/main...<branch>`) and say what it adds.
3. **Classify every capability** as one of: `implemented` (code + tests on origin/main),
   `partial`, `disconnected` (exists but nothing calls/consumes it), `duplicated` (same job exists
   elsewhere — name where), `obsolete`, `branch-only` (unmerged), `described-only`.
4. **Cite** `repo:path:line` (from origin/main unless you name a branch) and symbol names for every
   claim. Name test files that exercise it. No citation = say "not found" explicitly.
5. **Facts vs inference.** Prefix inferences with "Inference:". Never invent paths or symbols.
6. **Output:** write your report to the file path given in your task (markdown, aim 250-600 lines max,
   dense tables preferred). Then reply with ONLY a summary of <= 250 words: top findings,
   biggest surprises, and anything that contradicts the prior design docs.
7. **Context hygiene:** do not cat whole large files; use `git grep -n`, `sed -n 'a,bp'` on
   `git show` output, `wc -l`. Never print secrets, tokens, `.env` contents or credentials.
8. Today is 2026-12-07 (check with `date -u`). Do not write future dates.

## Vocabulary orientation

The ownership map is `~/projects/godspeed-growth/GLOSSARY-MAP.md` (read it, 40 lines). Each repo has
its own glossary (root `GLOSSARY.md` or `docs/glossary.md`); read the glossary of your repo first.

Key prior designs (read only the parts named in your task, they are large):
- SLP: `~/projects/sea-rs/.agents/reports/2026-12-06-semantic-least-privilege/design_draft.md`
- Verifiable recursive improvement: `~/projects/sea-rs/.agents/reports/2026-12-04-verifiable-recursive-improvement/design.md`
- Convergent referential interaction (Horizon Desk + Workbench): `~/projects/sea-rs/.agents/reports/2026-12-05-convergent-referential-interaction/design_draft.md`
- Artifact-native knowledge work (desk-door grant): `~/projects/sea-rs/.agents/reports/2026-12-03-artifact-native-knowledge-work/design.md`

## Required report sections

1. Repo state: origin/main head (sha + date), relevant branches/worktrees, what each adds.
2. Capability inventory table: capability | status | anchors | tests | notes.
3. Lifecycle mapping: for each lifecycle stage above, what this repo provides (or "none").
4. Interfaces to other products (what it emits/consumes, contract files, event kinds).
5. Duplications / disconnections you observed (with both sides cited).
6. Things the prior designs claim about this repo that you could confirm or contradict.
7. Open questions you could not settle.
