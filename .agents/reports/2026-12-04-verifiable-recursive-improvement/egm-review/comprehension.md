# egm-comprehension (UX & Ergonomics Brainstormer): raw findings

Reviewer: egm:egm-comprehension, Mode: BRAINSTORM, 2026-12-04. Status: completed.
Saved verbatim by the synthesizer.

## Findings

**1. Blocker (Q5). §3.3 maps the judge vocabulary to the wrong level of the canon, and one rule contradicts it.**
- §3.3 maps supported, contradicted, inconsistent and unresolved onto the canon's match, mismatch and undefined. R9 (D9 and §10) says not to do this. match, mismatch and undefined are error values from comparing an expectation with an observation. The four judge words are settlement statuses, the OCS S/F/U/C. (OCS is the canon document on cases and settlement; the synthesis never names it.)
- §3.3 says "missing evidence for an obligation is `unresolved`". The canon (R9 §4) says that for an obligation, undefined means failure.
- A reader comparing the two documents finds a contradiction the synthesis never mentions.
- Fix: map the judge words to OCS S/F/U/C. Then either adopt the canon's obligation rule or argue against it openly.

**2. Blocker (Q5). The disposition set is a new vocabulary, which §3.3 says it avoids.**
- accepted, rejected, escalated and deferred appear in no source.
- The canon already has a disposition set: close-satisfied, close-failed, continue, revise, escalate, suspend (R9 §8).
- SEA-Forge already uses "rejected" as a settlement value (§3.3 table).
- No table shows what each outcome means for the operator:
  - "Supported but rejected": nothing says when that is allowed or why. Supported already covers the gain, regression and cost conditions, so a rejection can only be owner discretion. Is a reason required?
  - "Unresolved, deferred": who re-runs, when, and does it expire?
  - "Inconsistent": no default disposition at all.
- Fix: add one table with four columns: outcome, default disposition, who acts, and the owner's next action. Require a reason code whenever the disposition goes against the default. Map the four dispositions to the canon set or adopt it.

**3. Major (Q3). The synthesis blurs disposition, activation and stage transition outside the §6.4 table.**
- §5.2 step 6 puts "accept" and the saga's Freeze/Pin steps in one step.
- §6.1 has a row called "Operator decisions on promotion".
- §2.1 calls Gauntlet's gate a "promotion gate". G2 says "fail to promote". §8 says "five promotion mechanisms".
- D12 says "promotion" is informal, yet the document uses it in formal positions.
- §6.4 says retirement uses the saga's `Rollback`, so rollback and retirement become one action.
- Nowhere does it say whether activation follows acceptance automatically or needs its own approval.
- Fix: drop "promotion" completely (D12's second option). Rename the gate "evaluation gate". Give retirement its own name. State one sentence: "accepted ⇒ activation runs automatically unless the risk class requires owner approval."

**4. Major. "Settlement" has a third meaning in the design, and the synthesis does not say which meaning it uses.**
- §3.5 counts "three meanings of settlement" as redundancy.
- §6.4 then adds another: every governed file write is "settled" and registered.
- So a candidate file is settled and registered before anyone evaluates it. A reader will see "settled" next to "unresolved, deferred" on the same candidate.
- Fix: call write settlement a "write receipt". Keep "settlement" for the case outcome plus disposition, and state that once in §5.1.

**5. Major. The owner's role in the first loop is undefined, and the decision load is never counted.**
- §2.1 says Horizon has "no candidate or promote/reject object". §6.1 says "no new cockpit". Nothing says what the owner actually sees.
- §5.1 says disposition is "SEA-Forge's alone". §12 L1 says a person acts "at disposition". These two statements are never reconciled.
- For one G1 candidate, the owner may need to:
  - write the task set, held-out split, regression set, prediction (X%), margin, cost ceiling and invariants as one-line pipe-table cells (design §6.2: one table per file, one line per cell);
  - approve the disposition with a passkey;
  - possibly approve activation;
  - give the separation-of-duties approval for a stage transition;
  - set the lab budget after week one.
- No frequency is given. If edit budgets resemble SkillOpt's (up to 4 per night), the load is unsustainable.
- §13 resolves 11 of 12 decisions "as recommended" when unanswered, so silence approves them, including D7, which edits the canon.
- Fix:
  - Define a minimum disposition card: outcome, paired delta, regressions, cost delta, prediction against what was observed, rollback pin, residue link.
  - Set a target, for example at most N decisions per week, with low-risk reversible acceptances batched or auto-accepted.
  - Say that ordinary governed writes need no per-write approval. Design G7 already says this.
  - Exclude D7 from default-on-silence.

**6. Major. Who writes the held-out split is contradictory.**
- §5.2 says "controller only". §4 row 5 says "the controller". §10 G1 says "split by the controller".
- §6.4 says only a person at the desk may write the contract directory.
- "Controller" is never defined. It could be SEA-Forge, Gauntlet or the person.
- Fix: name the controller. Have the person write only a task-set reference and a seed, and have Gauntlet derive the split from them deterministically and record it.

**7. Major. Statements presented as settled that a reader would expect to see argued.**
- **D9 / OI-GSA1:** the owner marked GodSpeed-Agent's role "not a final ruling", yet it is D9 "as recommended" and the target of Loop C.
- **D3:** Gauntlet is the only experiment executor, yet its positive path is "not demonstrated" (§2.1). The only demonstrated procedure is T18, which was run by hand.
- **§6.4:** "turns weakened evaluator into an impossible one" overclaims. Any process with filesystem access can still write the contract directory before freeze. Person edits at P1 leave no decision record. Uncommitted earlier versions are not kept (design D11), which conflicts with §5.1's "evidence keeps the version".
- **§6.4:** "Lab output is never registered" conflicts with AN-C2, which lets a grant name a lab-proposals directory outside the clone.
- **AN-C1:** registers every governed write, including residue notes, with no argument against registering only candidates.
- **§6.3:** "None added" dependencies sits beside §4 row 27, which wires in the Jetson now.

**8. Major. Identifiers collide.**
- Synthesis D1–D13, design D3/D11/D13, R9's D1–D15 and the brief's D6 all use D-numbers.
- Synthesis G1–G5, design G1–G14 and the revision-theory draft's (GSRT) G1–G7 all use G-numbers.
- Recon R1–R12 and the design's rulings R1–R3 both use R-numbers.
- §6.4 cites "G2's weakened evaluator" and "design D11", which are ambiguous as written.
- §13 is out of order: D8 comes last.
- Fix: prefix by source (VRI-D, AN-D, CANON-D, VRI-G) and sort the table.

**9. Major. Terms that are undefined or used inconsistently.**
- **Never defined in the synthesis:** CEP, CEP-0007, RFC-0001, WP-22, sxr, OCS; TE (used in §4 row 10 before TokenEconomizer appears); SoD, THOTH, Horizon, Gauntlet, Workbench, SWE_SEED, Context Kernel; EGM, Elephant, Goldfish; the desk, panel, desk-door, grant, increments 0–3, P1/P2/P3, Cell, OKF, "option C", "brief rule 11"; arrangement, intention, residue, generation, L1–L5, E9/E10; the canon itself (CognitiveOS is never named); the source of the "five grounds"; ticket numbers without a repository.
- **Inconsistent:** problem_key (§5.2) vs "repeated residual key" (step 7). Residue lives in four places: sxr (step 6), SEA-Forge settlement (D2), a granted residue directory (AN-C2) and "residue notes" (§6.4). "Elephant" is GodSpeed-Agent here, but the EGM persona uses it for whichever root agent orchestrates.
- **Drop rather than define:** Elephant/Goldfish (say "selector agent" and "fresh-context evaluator"), desk-door (say "agent file-write grant"), lab (say "sandbox"), generation (the pin version already is one), promotion.
- **Define in a short glossary at the top:** disposition, activation, stage transition, write receipt, residue, controller, stage names.

**10. Nit (Q4). Leaving the five verification grounds unencoded is right, but the synthesis undercuts its own reasoning.**
- §3.4 says no consumer of a ground field exists. §11 then uses a consumer: "referential, pinned source by digest".
- Authoring inconsistency is driven by free-form contract tables, not by ground labels.
- Fix: give a one-line definition of each ground and state where the five come from. Ship a contract template with required columns: evaluator identity, method, on_insufficient. Make the ground a heading in that template, not a field.

**11. Nit. The §12 autonomy rubric (L1–L5) contradicts "not a new ontology" and is not needed for loop 1.** Defer it.

## Alternatives the design should record as rejected (or adopt)

- Adopt OCS S/F/U/C as the canonical mapping for the judge words. Do not map to match/mismatch/undefined. That mapping crosses canon levels.
- Adopt the canon's disposition set, or record why a fifth set is better. Inventing accepted/rejected/escalated/deferred adds vocabulary.
- Adopt one owner action that records both disposition and activation for loop 1 (two records, one click). This halves owner decisions without merging the concepts.
- Adopt dropping "promotion" entirely. Keeping it "informally" guarantees drift.
- Adopt "write receipt" for governed-write settlement. This removes the fourth meaning of settlement.
- Adopt auto-acceptance for supported, reversible, low-risk candidates, with the owner reviewing a batch. Reject per-candidate passkey approval as unsustainable once the Elephant proposes continuously.
- Adopt person-authored task references and seeds with a split derived by Gauntlet. Reject hand-editing 20–40-row held-out splits in one-line pipe cells.
- Record (or adopt) T18's manual procedure or the Workbench round as the loop-1 executor until Gauntlet's positive path is demonstrated.
- Record registering only candidates and activated artifacts against registering every governed write.
- Reject encoding grounds as a field, and adopt them as template headings.

Files reviewed: synthesis.md, DECISION-LOG.md, recon/R9-cognitiveos-canon-digest.md, recon/R3-open-tickets-ledger.md (searched only), 2026-12-03-artifact-native-knowledge-work/design.md (lines 1–170 and 570–604 read; the rest searched). Other recon files were not read.
