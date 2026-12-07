# Semantic Least Privilege (2026-12-06)

Order of authority among the files in this directory. When two disagree, the higher one governs.

1. `grill-me.md`: the owner's decisions. Each of the 35 questions, its recommendation, its source findings and the answer, and one default taken without asking (D26, flagged for the owner to overturn). If the brief and this record disagree, the owner's answer governs and the brief needs correcting.
2. `concepts_brief.md`: the brainstorm brief, revised after the Goldfish review and after four rounds of grilling. Input to `/egm-draft`.
3. `goldfish-review.md`: reviewer status, deduplicated findings, dispositions, and the corrections to the working record.
4. `working-record.md`: the pre-review working hypothesis and grounded inventory. Historical where the review record corrects it. Its fact tables with line anchors remain the evidence base. Re-check line numbers before use.
5. `egm-review/`: the six reviewer reports as returned from fresh contexts. Only scratch-mirror path prefixes were replaced by repository names.

Superseded in the lower files: the review record ("the first path carries no case key") and the brief as it stood before grilling both name a case-assignment-bound session as the first path. Decision Q13 replaced it with a composer run bound to a Task Contract, because the handoff source exists only in tests.

Method: read-only. Remote `main` of each repository was read from scratch mirrors. No repository, ticket, branch or pull request was changed, and no test, build or benchmark was run. Every anchor cited in `grill-me.md` and in the revised brief was re-read on 2026-12-06.
