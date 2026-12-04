# egm-design (Skeptical Architect Brainstormer): raw findings

Reviewer: egm:egm-design, Mode: BRAINSTORM, 2026-12-04. Status: completed.
Saved verbatim by the synthesizer.

## Findings

**1. Blocker. Contract-directory guarantee (Q: "never grantable"; synthesis 6.4 lines 385-392, 5.1 line 236, 5.2 lines 251-260, section 9 step 0)**
- **Claim:** The improving agent cannot write its evaluator "not by policy, but because no credential exists that reaches it."
- **Evidence:** `crates/sea-forge-cli/src/commands/manager.rs:310-313`: a proposal (PlanItem) carries `settlement_criteria`, `entry_criteria` and `exit_criteria`. Step 0 requires "manager proposals must carry criteria", and the Elephant proposes through `propose_item` (step 7). Synthesis 5.2:258 puts the proposer's `prediction` inside the frozen contract. In design.md:363 a grant's `resource_selectors` is "one directory under" a Project.
- **Failure mode:** The Elephant authors the criteria in the proposal, so the contract content never passes through a file write. The directory guarantee covers the wrong channel. Two more gaps: a grant that names an ancestor directory reaches the contract subdirectory, and refusing it is an issuer-side policy check, not a structural one; the Elephant runs as the same OS user with a shell, so the credential is not the real boundary for direct filesystem writes.
- **Alternative:** Freezing a contract is a separate act. A person, or a fixed controller process that is not the Elephant, performs it through P2. SEA-Forge computes the digest from the protected directory. The proposal may cite a contract by digest but may not carry criteria. The protected directory is bound read-only in the sandboxes of the Elephant and the lab. The grant issuer refuses any selector equal to or containing a protected path, with a test.

**2. Major (Q3). Activation through the WP-22 saga is new integration, not reuse (6.4 line 360; step 5; matrix row 19)**
- **Evidence:** The saga moves *world* pins in its own `pins.jsonl` (`crates/sea-forge-case-runner/src/promotion.rs:10, 918`). The saga has no production caller (R12:127). `~/.agents/schema/manifest.schema.json` has only `version`, `mcpServers` and `skills`; there is no per-skill pin or digest. Skills are symlinked from the working tree (R1:24), so the "manifest pins" in row 19 do not exist.
- **Failure modes:** Activation needs a new pin file, a change to `agy-sync` so it projects by digest, and the saga's first production use. Rollback is whole-world ("Re-pin to an earlier world", `promotion.rs:918`), so it undoes unrelated activations that came later. The base-world check (`:707`) serializes all improvement cases against one arrangement.
- **Alternative:** Activation is a governed write to one pin entry per artifact. The governed write already does compare-and-swap on the superseded digest (synthesis:347-350). Rollback is a governed write of that entry's previous digest. Keep disposition and activation as two records, but use one mechanism. Drop the saga from loop 1.

**3. Major (Q3). The stage transition adds a second capability source of truth (6.4 lines 363-366; section 8 line 444)**
- **Evidence:** `crates/sea-forge-capability/src/promotion.rs:113-117, 485` already derives demonstrated capability from independent, qualifying settlement declarations with a non-empty `criteria_ref`. THOTH consumes it (`sea-forge-thoth/src/service.rs:16`). The synthesis never mentions this crate. Capitalize requires a rights profile, semantic anchors to a `DomainModelRef`, and a license (R12:31, 130). Moving a skill from cognitive to capital takes three settling cases.
- **Alternative:** Earned capability is the existing `CapabilityRecord`. Keep artifact-IP out of the improvement loop until IP maturity has a consumer. This is R12's own recommendation (R12:118).

**4. Major (Q2). "Settlement registers the file" makes an edit journal and duplicates lineage (AN-C1, D13)**
- **Evidence:** The governed-write decision already records the SHA-256 and the superseded digest (synthesis:348-350). One changed byte gives a new identity (R12:106). design.md:391 says the settlement reference is "not a journal of edits", and the concept brief asks for a bound on entries per stream (R12:106). `register_verified` requires a URI under `artifacts/` and a matching `run_id` (R12:34, 109). Desk files fail both, so the evidence writer must be generalized. That is hidden work.
- **Failure mode:** Every desk edit, residue note, pin write and rejected candidate becomes a registration. Lineage then lives in two streams that can disagree.
- **Alternative:** Register lazily, derived from the settled-write record, on an accepted disposition or the first stage-transition request. Rejected candidates keep their identity through the case residue, the digest and Git.

**5. Major (Q5). The judge vocabulary is not adequate as implemented (3.3; 5.2 lines 270-275; step 0)**
- **Evidence:** `cep/obligation.rs:297-305` is existential over runs: any pass plus any fail gives `inconsistent`. The same function couples the epistemic outcome to a settlement outcome (`unresolved` gives `rejected`, `:304`). That contradicts "disposition is separate" and section 11's "unresolved, deferred". The local `settle()` status type is `Accepted | Rejected | Escalated` (`sea-forge-core/src/types.rs:922-926`), with no unresolved state, so the step 0 rule "→ unresolved" cannot be expressed there. Disposition is itself three enums: `types.rs:922`, `cep.rs:2797`, and the obligation's settled/rejected/unsettled.
- **Failure modes:** With repeated stochastic LLM runs, nearly every case becomes `inconsistent`. The pseudocode folds four gates (gain, regression, cost, invariants) into one value, so the record loses which gate failed.
- **Alternative:** Judge per claim using a statistical rule frozen in the contract. `inconsistent` means independent sources conflict, not that runs varied. Disposition comes from a deterministic aggregation rule recorded in the contract. Step 0 now: `Rejected` with basis `no_criteria`, one line. Move to `unresolved` after the vocabularies converge.

**6. Major (Q7). Cross-client leakage is covered by one sentence (synthesis:324)**
- **Evidence and vectors:** The Elephant is portfolio-wide by definition. D2 demotes only E9/E10; GodSpeed-Agent also writes `settlements`, `capabilities`, `payments` and `horizon_reviews` ledgers (R4:124), which is leakage and another source of truth. THOTH denies `CustomerPrivate` by default (`protocol.rs:52, 79`), but classes are typed by the question: an answer to "what was tried for problem_key" is classed as `FailureCondition`, yet it carries client-derived free-text residue ("cause hypothesis", "applicability conditions"). Accepted skills project to every CLI (`agy-sync`); a skill mined from client A's tasks runs on client B. G3 check mining has the same problem. The external proposer (D8) receives task sets and residue. The TE agent-event stream is a single stream.
- **Alternative:** Tag every residue entry, task set and candidate with a client scope at write time. THOTH filters by the scope of the asking execution. Activation into global `~/.agents` requires a global-scope contract and a provenance check that the candidate contains no client-scoped material. External proposers receive only global or redacted material.

**7. Major. Loop C cannot be evaluated at the expected volume (G4; D9)**
- **Evidence:** The unit is a cycle, and each cycle needs an owner disposition. The case serialization in finding 2 caps throughput further. Replay is deferred (matrix row 12).
- **Failure modes:** Sequential P1-then-P2 is confounded: P1 uses up the easy wins, and the environment drifts. Nothing pairs the comparison. The Elephant is both the selector and the subject of Loop C, so P2 can raise "validated gain per payment" by choosing easy problems.
- **Alternative:** Make no Loop C claim in v1. Record the policy version per cycle now, which is cheap. Evaluate later by reveal-only replay on a fixed problem pool the Elephant does not choose. Limit early Loop C to parameters that can be A/B-tested inside one paired Loop B run, such as the edit budget.

**8. Major (Q6). The first experiment lacks oracles (G1)**
- **Evidence:** "Regression set: tasks that currently settle as supported." But settlement is fail-open, and manager items carry empty criteria (`manager.rs:310-313`). Few recorded tasks have a settlement or a replayable oracle. Tools marked "unused" show no regressions on the sampled tasks by construction; the risk sits in rare tasks that 20-40 samples miss. Under a zero-tolerance flip rule, T18-level noise (2 and 9 regressions) refuses the change, or forces a lenient margin.
- **What is measurable:** The cost side is nearly deterministic (injected tokens).
- **Alternative:** Frame G1 as a cost demonstration with a canary and a rollback window, not a statistical safety claim. Or start with an experiment that has a deterministic oracle, such as a sea-rs skill checked by `cargo test`, or G3 on known answers.

**9. Major (Q1). The first loop is gated on the largest work (section 9)**
- **Evidence:** Step 5 depends on AN-1 (effort L, needs #141), AN-3, steps 2-4, #145 and a first saga integration.
- **Alternative:** A smaller loop: step 0; step 2; a contract file in a directory that is read-only to the agents at OS level; a Gauntlet paired run; a CEP disposition; the operator commits the activation. The desk door and registration come later.

**10. Nit (Q4).** Agreed: no ground field. But section 11's "a referential claim must pin its source by digest" is already a policy branch. Encode it as a field on the criterion, not as a ground.

## Alternatives the design should record as rejected (or adopt)
- **Adopt:** activation as a per-artifact governed write with compare-and-swap. The WP-22 saga is rejected for loop 1: it uses world pins, rolls back the whole world, and has no production caller.
- **Adopt:** `CapabilityRecord` as the record of earned capability. Artifact-IP stage transitions as a capability record are rejected because they duplicate it and their capitalize prerequisites are heavy.
- **Adopt:** lazy or accepted-only registration. Registration on every settled write is rejected because it is noise and duplicates lineage.
- **Adopt:** a freeze act by a person or a fixed controller, plus OS read-only binds. A grant-scope-only guarantee is rejected because criteria travel in proposals.
- **Adopt:** per-claim outcomes with a frozen aggregation rule. A single case-level outcome from the existing existential `judge` is rejected.
- **Adopt:** client-scope tags on residue, tasks and candidates, and a global-scope gate for `~/.agents`.
- **Record as rejected for v1:** Loop C claims. Record the policy version per cycle and nothing more.
- **Consider:** a deterministic-oracle first experiment instead of TE pruning, or keep TE pruning framed as cost-only.
