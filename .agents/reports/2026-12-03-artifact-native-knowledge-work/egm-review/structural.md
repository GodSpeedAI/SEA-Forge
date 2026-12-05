# Goldfish report: egm-structural (Long-Term Tech Debt and Maintainability)

Date: 2026-12-03. Mode: BRAINSTORM. Dispatched directly from the main context because this
harness cannot nest subagents. Fresh context; persona
`/home/sprime01/projects/elephant-goldfish-model/agents/structural.md`. Report text as
returned, unchanged. The lead investigator's reconciliation is in `review-record.md`.

---

Abbreviations used by the reviewer: `hz-int` = `/home/sprime01/projects/_wt/cog-os/horizon-int`
@ `14be523`, `cwb-int` = `/home/sprime01/projects/_wt/cog-os/cwb-int` @ `0b9c572`, `sea-int` =
`/home/sprime01/projects/_wt/cog-os/sea-int` @ `9bce7acd`.

The weakest points: the concept runs two incompatible revision identities under one invariant, and its single load-bearing write rule has no shared home in a codebase whose only shared channel is already drifting.

**F1. Severity: Blocker. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: Two meanings of "revision". Invariant 1 defines a revision as a content digest, but A2's panel content version is a counter ("the record advances to n+1", `cross-reference-synthesis.md:299-300`) and A3's file revision is a sha256. One invariant, two identity schemes, no defined comparison between them. Save-to-file, the A4 consolidation and the A6 producer all eventually compare a panel version to a file digest; today that relation is undefined, and every future consumer re-decides it.
Maintainability Requirement: Fix one revision representation, the content digest, in the concepts brief. Panel record versions stay transport-level concurrency details and are never named a revision in any contract, catalogue text or frontmatter.

**F2. Severity: Blocker. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: digest-before-write has no shared home. A3 needs the rule in two TypeScript repositories plus the Rust producer, whose content-match check already exists (`sea-int/crates/sea-forge-artifact-ip/src/lib.rs:1400`, verified via `first-hand-checks.md` H14.1). Horizon and Workbench share only Cognate SDK packages (`hz-int/package.json:19-28`), and that channel already drifts: Horizon vendors `@godspeed/identity` 0.1.0 from a tarball while both consumers pin 0.11.0. A3 claims "one shared rule" (`cross-reference-synthesis.md` line 314) without saying where it lives, so it gets copied three times and rots unevenly. A check-then-rename sequence is also a TOCTOU window against native editors.
Maintainability Requirement: State the rule once as normative text with shared conformance vectors, implement it only at each platform's capability choke point, make it atomic (digest and rename decided under one open), and gate all implementations on the same fixture set.

**F3. Severity: Major. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: The A4 mapper is a vocabulary in the making. It translates shapes, not names: Workbench `table` has `columns: string[]` (`cwb-int/src/cognitive/surface.ts:12`), Horizon's has keyed columns and a required source (`hz-int/src/ui/surface2/grammar.ts:425-438`); `intent`, `lifetime`, `purpose`, `relatedCase` (`surface.ts:21-30`) have no Horizon equivalent and are dropped, so a mapped surface is not the same surface. The twice-mapped test catches name errors, not semantic drift, and a third implicit mapping, grammar types to the five drawable panel shapes, sits outside it. The D5 trigger is a growth condition, never a deletion plan.
Maintainability Requirement: Version the mapper against both pinned grammars, extend its test to the panel-shape projection, and write its retirement as a dated deletion plan.

**F4. Severity: Major. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: A file-backed panel is two artifacts with one name. After save-to-file, the panel record and the file hold divergent content on independent clocks; A3 defines neither re-binding nor write-through, and invariant 8's "pinned to a file" is undefined for panels. D8's merge is equally thin: "the agent merges and writes again" names no tool, authority or diff basis, the exact place silent loss happens.
Maintainability Requirement: Make save-to-file a one-way export that severs the link and stamps the produced digest on the panel record; any continuing binding makes the file canonical and the panel a digest-checked view; specify the merge as a catalogued P1 step based on the person's revision.

**F5. Severity: Major. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: OKF extension keys are a contract on sand. `x-godspeed-*` case and trace identifiers enter exchanged files under a spec that permits breaking minor bumps before 1.0 (`/tmp/egm-artifact-research/okf/latest/SPEC.md:699`), has moved homes twice and shipped two breaking changes in v0.3 (`SPEC.md:728-734`), with no registry of extension names (`SPEC.md:168-169`). The ~100-line validator plus "revalidate at each minor release" (synthesis A7; ledger EXT-04) is a permanent monitoring tax on a benefit the package itself calls unproven until a second consumer exists.
Maintainability Requirement: Pin the validator to a spec revision, treat extension keys as internal and strip them before external exchange, and attach an abandonment trigger to the absent second consumer.

**F6. Severity: Major. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: Assignment and the tier ladders ride into the contract unnamed. `assignment_id` in the T6 tuple names three things, Case Assignment, Case-Step Correlation, Expert Assignment (`recon/convergence-baseline-digest.md:33-41`), and RealityTrace main records no assignment field at all (`recon/domainforge-and-realitytrace.md:167,227`). A6 must still choose what identifies a person-written file. Tier debt compounds on the same files: `Intellectual` is rung 2 in code (`sea-int/crates/sea-forge-core/src/types.rs:694-699`) and rung 4 in the canon (`first-hand-checks.md` H14.3), with OKF `status` as a third vocabulary. D1's remedy, a prose mapping in a vocabulary ledger, is the first artifact to rot.
Maintainability Requirement: Qualify the field in every cross-system contract, encode the tier mapping as a tested profile or fixture set, never display OKF status beside a stage.

**F7. Severity: Major. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: The convergence ledger books movement as reduction. CW-01's minus is a non-build of code that does not exist; CW-02's minus is contingent on D5; HZ-09 moves persistence responsibility into panel records that are separately "+ one operation" (HZ-04); SF-08 waits on #150, which has no code. Against these are plus rows at HZ-03, HZ-04, HZ-05, HZ-11, SDK-05, CW-04, SF-02, SF-03. Live surface grows; the reduction column is partly bookkeeping.
Maintainability Requirement: Count only reductions of live surface, attach a deletion or stop rule to every plus row, and re-baseline after #150.

**F8. Severity: Major. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: The concept's load-bearing preconditions are tickets, not code: #140 (Project roots), #139, #143, T6, #146 (synthesis sections 1.8 and 10). A6 has no degraded mode: without T6, a registration either blocks or silently loses trace identity.
Maintainability Requirement: Each adoption names its degraded mode in the concepts brief; A6 must define a valid registration without trace correlation, labelled as such.

**F9. Severity: Nit. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: The person's text gains a third home. Notes and drafts are store records (H17), panels are records, and save-to-file adds files, while D2 remains undecided; two years on, content sits in all three with no default rule.
Maintainability Requirement: Decide D2 before increment B ships save-to-file.

**F10. Severity: Nit. Dimension: Long-Term Tech Debt & Maintainability.**
Tech Debt Description: Invariant 11's "changed outside GodSpeed" note is written by whoever opens the file next; two surfaces opening after one native edit write two notes for one change.
Maintainability Requirement: Make the annotation idempotent per (path, from-digest, to-digest).

**Strongest counter-argument.** The FeatureConcept makes exact identity rest on the one store with no write discipline: the uncommitted working tree, changeable by any native tool with no actor, no precondition and no record. The brief itself demands that provenance survive exactly those edits (brief section 6), and the synthesis concedes the guarantee is "honest and weaker" there (section 6). If most real edits happen outside GodSpeed paths, the digest precondition guards the minority of writes and the artifact handle points at content whose history Git alone holds, a thinner guarantee than the Horizon store the concept demotes. Evidence that would overturn the counter-argument: increment B's acceptance exercised to exhaustion, one file edited in interleaved native, terminal, Horizon and Workbench sessions over weeks, with digest-on-open reconciliation and commits, showing zero unattributed or lost changes and every accepted revision's digest equal to a reachable git blob id. Any nonzero loss rate on uncommitted content would force D2 back toward store-backed working artifacts and break the concept's central claim.
