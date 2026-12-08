# Goldfish review: design critic (brainstorm)

**Date** 2026-12-06
**Stage** Brainstorm
**Lens** Architecture, scalability, infrastructure economics
**Persona** `agents/design_critic.md` (egm-design)
**Mode** BRAINSTORM
**Status** completed
**Target** The anchored feature hypothesis in `../working-record.md`

This is the reviewer's report as returned from a fresh context. Only scratch-mirror path prefixes were replaced by repository names; nothing else was changed. The findings are the reviewer's. The Elephant's checks and dispositions are in `../concepts_brief.md`.

---

Report complete. Findings below.

**Finding 1 — Severity: Blocker. Dimension: Evidence economics (the RFC gate is evidence, not prevention).**
The concept's three parts omit the one thing RFC-0002's gate actually demands: complete evidence. RFC-0002:140 — missing required evidence prevents a security pass; a refusal is not proof of containment. Today the loop cannot pass it: allowed `edit`/`bash` calls emit no `authority.decision.recorded` at all — only denies and `run_code` allows do (Cognate-Workbench `src/agents/agentCoding.ts:730-744`); Expert-tool refusals are bare `throw new Error(...)` with no typed decision (Cognate-Workbench `src/experts/service.ts:485-495`, "Recipient is not in this Team" etc.). Independent sink observation exists only post-run via settlement (`src/settlement/orchestrator.ts:1-13`), not over the RFC's bounded observation window (RFC-0002:118). Mitigation requirement: the first slice needs an explicit evidence workstream — typed records for every eligible decision (allow and refuse, with rule), refusal records for Expert handlers, and sink observation with oracle-sensitivity validation. Without it the arrangement is unevaluable, not safe (working record G11 understates this; it flags only Expert refusals).

**Finding 2 — Severity: Major. Dimension: Cost and latency of the purpose check.**
In-process (today): `authority.check` is a `fiber.provide` handler in the Workbench host; per call it re-reads every non-terminal task row plus an elevation record and workspace row (`src/capabilities/workbench.ts:408-445`) — O(tasks) local JSON reads per consequential call, no IPC. Over the socket (Cognate `packages/runtime-bun/src/sea-forge-authority.ts`): a new Unix connection per exchange (`:369-411`), 5 s default timeout (`:630`), retry only on `server_busy`, and SEA-Forge commits the decision append-only before responding (`SEA-Forge/crates/sea-forge-authority/src/cep.rs:7`); the receipt relay spawns a subprocess per exchange on uid mismatch (`:546-561`). I can conclude the structure — per-check connection setup plus a durable ledger append plus hard fail-closed dependency — but nothing about absolute P50/P95 without measurement; whether the ledger fsyncs per commit is unverified (no fsync found in cep.rs). Mitigation: put this cost on decision 3's table; if the check stays local, declare Workbench the deciding engine for this path and SEA-Forge the auditor, or G10's two-engine divergence persists.

**Finding 3 — Severity: Major. Dimension: Availability / single point of failure (SEA-Forge).**
`agentCoding.ts` has no SEA-Forge import; SEA-Forge is contacted post-run for settlement and, only when `COGNATE_GOVERNANCE=sea-forge`, for approval polling every 2 s (`src/capabilities/governance.ts:51-59`). Routing per-call purpose checks over the socket converts SEA-Forge from batch-time to per-step availability; fail-closed means zero effects while it is down, and the append-only ledger serializes concurrent checks. Mitigation: state the availability target and degraded mode in the concept.

**Finding 4 — Severity: Major. Dimension: Storage and token economics of B's record.**
A copy-based "what the model was shown" record duplicates prompt bytes and expands the evidence surface: tool results are raw text that can contain `.env` contents (`agentCoding.ts:918`), and recall already indexes raw run output JSON with tenant-check only (Cognate `packages/runtime-bun/src/cognition.ts:24-32`). RFC-0002:148 requires preservation "by authorized content reference" and restricted raw retention; SEA-Forge AGENTS.md section 4 forbids secrets in traces/evidence. A copy-based receipt violates both. Context-Kernel already emits references with `target_hash` and corpus `scope` (`Context-Kernel/crates/ck-mcp/src/cep_bundle.rs:460-470`) — the receipt should be (source_ref, class, lineage, hash), stored once at the producer, kept out of the recall index. Out-of-band receipts cost zero tokens; in-prompt labels would just re-implement the RFC's prompt-only baseline (RFC-0002:101).

**Finding 5 — Severity: Major. Dimension: Quota / single point of failure (EdgeAI).**
One Jetson hosts the 0.6B reranker (8,192-token context, 1.5–2.5 GiB, port 19110) and embedder alongside an optional 35B vLLM main model (20–30 GiB) — `edgeai/docs/reference/model_catalog_and_profiles.md:60-83`; running status unverified (catalog only). Meanwhile Gauntlet's documented shadow judging is one `claude -p` subprocess per judgment billed to a login, poll 5 s / window 100 s, and the judge shares the verifier-role config with deciding claims (`Gauntlet/docs/how-to/enable-shadow-judging.md:20-22,49-57,85-86`) — a reranker judge needs a new runner. Fine for an S01–S08 corpus; infeasible for per-item-per-step admission experiments. Mitigation: cap shadow volume, keep C off the enforcing path (the concept already does), size the corpus.

**Finding 6 — Severity: Major. Dimension: Reuse integrity.**
"The existing authority gate decides" overstates reuse: the gate allow-alls every non-path tool with rule `not-applicable` (`workbench.ts:445`) and covers three tools. Purpose rules are an extension, and S08 replay needs effect-time revalidation: the check re-reads task rows per call so a revoked contract is visible on the next call, but the recorded decision has no expiry/use counter (G12) and duplicate-mutation protection exists only on the SEA-Forge path. Mitigation: scope the bounded claim to the extended gate's actual reach; define replay protection for the local path.

**Closing answers.**
(a) Unnecessary or already solved: more in-prompt trust labels (already shipped at `agentCoding.ts:630-660` and identical to the RFC's prompt-only baseline); a context reference envelope with hashes and scope (exists in Context-Kernel's bundle — extend it with a trust class, do not invent a new one); the trust-class fact model (DomainForge `types.rs`, per working record — unverified by me); Gauntlet's shadow judgment records; the EdgeAI hosting for a reranker.
(b) Most expensive hidden assumption: that today's records suffice as RFC evidence. They do not (Finding 1); the evidence layer, not the purpose rules, is the real cost of the "first proof".
(c) Evidence that would change my mind: a measured P50/P95 of socket purpose checks with append-only commit under the loop's real step rate adding under a few milliseconds — then centralizing checks in SEA-Forge becomes safe and G10 resolves by consolidation; and a demonstration that hash-only receipts measure S06 distortion as well as content copies would remove Finding 4's residual cost.
