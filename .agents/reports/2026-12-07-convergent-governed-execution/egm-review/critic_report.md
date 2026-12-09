# Stage 7 — Critic Review

Lines 1–281. Reviewers used fresh conversation contexts.

## Design critic

# Stage 7 Design Critic Review

## Findings

### Nit — Render-read bounds are stated without an operational ceiling

- **Affected scope:** `.agents/reports/2026-12-07-convergent-governed-execution/design.md:259-262`
- **Finding:** The design requires bounded Conversation reads, lazy evidence loading, and tracking of execution/verifier time, retries, observation-to-settlement lag, and budget use, but defines no measurable read-size/latency or outstanding-work bounds. This leaves the reliability/performance requirement difficult to verify and gives implementers no limit for large histories or delayed settlement.
- **Recommendation:** Set an initial measurable budget for projection payload size and/or latency, and identify the operational threshold for surfacing settlement lag. These can be explicitly provisional and tuned from first-slice evidence.

## Review conclusion

No Blocker or Major conformance defect found in lines 1–281. The slice states the problem, goals/non-goals, architecture and data flow, evaluates material alternatives with concrete trade-offs, and names risks with mitigations. Its evidence, authority, criterion settlement, disposition, and experiment scopes are consistently separated. The first-backend fallback and release/recovery rules match the accepted Q38–Q44 rulings.

## Reading list

- `/home/sprime01/.codex/plugins/cache/egm/egm/0.2.0/agents/design_critic.md`
- `/home/sprime01/.codex/plugins/cache/egm/egm/0.2.0/resources/document_standards/feature-spec-standard.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/design.md:1-281`
- `.agents/reports/2026-12-07-convergent-governed-execution/DECISION-LOG.md:57-76` (Q38–Q44)
- `.agents/reports/2026-12-06-semantic-least-privilege/design_draft.md` (SLP backend/authority constraints, including G9)
- `.agents/specs/spec-full.md` (SEA-Forge settlement, evidence, capability contraction/rebuild contracts)
- `.agents/reports/2026-12-04-verifiable-recursive-improvement/spec.md` (prior repeatability rules)
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R4-sea-forge.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R5-realitytrace.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R10-frontier-facts.md`
- `.agents/reports/2026-12-07-convergent-governed-execution/recon/R9-unmerged-convergence-work.md`

## Structural critic

# Structural review findings

- **Severity: Major** — **Affected scope: lines 29–35, 121–123, 145–149, 161, 177** — The identity vocabulary is not fully normalized. The feature alternates among “Task revision,” “contract revision,” “criterion revision,” “approved Task revision,” and “measured material revision,” while the contract table lists Task and contract revision as separate links without defining their relationship or which revision owns criterion identity. Since admission, settlement, disposition, and projection all depend on agreeing bindings, a fresh implementer cannot tell whether these are aliases, nested revisions, or independently versioned objects. Define the identity hierarchy and the exact mapping once, then use it consistently in the contracts and prose.

- **Severity: Major** — **Affected scope: lines 47–54, 129, 197–203, 263–269** — The document calls four remaining items “implementation checks,” but they include a backend qualification whose failure leaves the settled journey open, version compatibility and rolling-upgrade proof, and uncertainty validity for experiment promotion. Those are release gates and contingencies, not merely checks after a settled design. The spec does not say which slices/releases are blocked by each result, what constitutes a passing qualification, or who decides the backend fallback. Add explicit exit criteria and rollout consequences for each slice; otherwise “first slice,” “second slice,” and “after the converged path is qualified” do not establish a usable delivery boundary.

- **Severity: Nit** — **Affected scope: lines 47–54 and 253–269** — The standard calls for explicit risks and mitigations. Failure modes and responses are present, but scattered across Open Questions, architecture, and Non-Functional Requirements; there is no navigable risk/mitigation section tying each risk to its mitigation and residual limit. A consolidated section or a short risk register would make the required constraints auditable for a new reader.

## Structural checks

The scope has a coherent H1 → H2 → H3 hierarchy and the mandatory Problem, Goals, Proposed Architecture, and Alternatives sections are present. The alternatives have concrete trade-offs and rejection rationales. No malformed Markdown tables, unclosed code fences, or broken in-scope link syntax were found.

## Style critic

## Findings

- **Severity: Major** — **Scope: lines 29–35, Goals.** Several numbered goals combine multiple acceptance conditions in long sentences, making the verifiable outcome hard to scan. Goal 1, for example, moves from Task ownership through approval, run binding, evidence qualification, and case assignment in one paragraph. Split each goal into a short outcome statement and separately enumerated acceptance conditions, or shorten it to the milestone-level result and link its detailed requirements.

- **Severity: Major** — **Scope: lines 53, 80, 213, repeated measurement and capability progression.** “Independent variation,” “meaningful variation,” and “genuinely varied” describe the same decision-relevant condition with different and partly subjective wording. Use one defined term throughout and point to the stated rule: identify the declared independent unit (for example, task or condition), and count at most one supporting settlement per unit. Replace “meaningful” and “genuinely” with that measurable condition.

- **Severity: Nit** — **Scope: lines 209–213, repeated measurement and capability progression.** The paragraph repeats that the rule is fixed/frozen and that parameters are declared, while also introducing campaign, comparison, pair, and attempt definitions in dense succession. Define these terms in a compact list or table, then state once that the rule and its parameters are frozen in the Task contract. This will make the denominator and variation rules easier to follow without changing them.

- **Severity: Nit** — **Scope: lines 41–45, Non-Goals.** “A new product, orchestration platform, experiment service, proof ledger or governing authority” groups unlike exclusions under an unclear article (“A new product” does not grammatically cover the remaining items). Rewrite as “Do not add a product, orchestration platform, experiment service, proof ledger, or governing authority.”

