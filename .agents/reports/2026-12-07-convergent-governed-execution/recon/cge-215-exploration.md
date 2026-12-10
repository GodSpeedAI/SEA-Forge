# CGE #215 exploration — verifier/containment/settlement seams (condensed transcription)

> Transcribed 2026-12-10 from the #215 exploration lane's full report (298 lines,
> read in-session). The original `/tmp/opencode/cge-215-exploration.md` copy was
> lost in a server restart; this condensed copy preserves every load-bearing
> finding, pointer and the slice plan. Line numbers are as cited by the lane
> (Workbench main 907b548 / lane aa52570 / Cognate 0.18.0 unless noted).

Ticket: SEA-Forge#215 (blocked by #209, #213, #214 — all since closed).

## Blockers found

**B1 — No pinned SXR path mints a SEA-acceptable "qualified" observation.**
SEA requires an `observation.recorded` row with `qualified:true` +
`producer_standing:"verified"` when RT is configured
(`sea-forge-server/src/realitytrace_source.rs:155-215`; decision path
`cep_authority.rs:803-925`). At the then-pin `54df5503`: `verify run` writes no
qualification extension; `observed ingest` hardcodes
`references_authenticated=false` + `UnsignedOnly` (WP-33, now implemented —
see DECISION-LOG Q53 and sxr `.agents/reports/2026-12-10-wp33-...md`). With RT
unconfigured on SEA, the decision judges the caller-presented chain.

**B2 — 0.18 bubblewrap provider mounts workspace RW; read-only showing impossible.**
`--bind workspace /workspace`; filesystem fact requires `rw`
(Cognate `containment.ts:127,133-136`). Fixed by Cognate PR #126
(`readOnlyWorkspace` + ro fact derivation).

**B3 — Pinned runtime client cannot send/receive criterion decisions.**
`SeaForgeAuthority.settle()` sent no `criterion_evidence`; `interpretSettlement`
dropped `criterion_decision`. `process.exec` capability dropped `invocation`.
Fixed by Cognate PR #126 (additive settle arg + typed decision fields +
capability passthrough).

## Seams (condensed pointers)

- **Selection today**: workspace-proof declared via `workspace.proof.declare`
  (`src/capabilities/settlement.ts:98-119`); `settleRun` takes latest
  `PROOF_DECLARED` for workspace (`src/settlement/orchestrator.ts:110-128`).
  Hook-in: resolve Task via `run.started.metadata.admissionBinding` + approved
  criterion row before the proof scan; approved ⇒ pinned instrument, else
  legacy path unchanged. Pre-step: approval view drops instrument
  `executable`/`controlledInputs`/`materialUnderTest`
  (`src/workbench/criterion.ts:212-228`) — extend before launch.
- **Verifier today**: SXR forks launcher (`src/settlement/launcher.ts:43`
  ro-bind at host path; `realitytrace.ts:108-132`);
  `containedProvenance` is a stamp, not a showing. #215 path: host-side
  `registry.get(worldId).process.exec({..., invocation})` (PR #126), capture
  `ExecResult.showing`, sink via `onShowing` host options at both provider
  constructions (`executionWorlds.ts:108-116`, `containedWorkspace.ts:311`;
  `validateContainmentConfig` rejects `onShowing` in config JSON — ride as
  host option). SEA chain wants `attempt-<runId>` string; provider attempt is
  numeric — record mapping in evidence event.
- **SEA reconciliation today**: orchestrator `settleRun` (`orchestrator.ts:110-203`)
  on committed terminal runs + boot `sweep()`; per-op `submitEvidence` +
  `settle` (receipt mode pin `receiptAdmission.ts:14-26`). Criterion decision
  consumed nowhere pre-#126. Seam: extend `SETTLEMENT_RECORDED` payload with
  `criterionDecision` block (no new event type); UI via `settlement.status`
  → `SettlementCard`.
- **Failures/idempotency/restart (reuse all)**: done-set from final records,
  evidence reuse, receipt mode pin, SEA `commit_typed_once` per attempt
  (`sea-forge-settlement/src/criterion.rs:285-310`), boot sweep. Timeout must
  surface from `ExecResult.timedOut`; criterion presentation gated on
  `showing.evidenceEligible`.
- **Test seams**: `J-SW01-SETTLEMENT` (real SEA+SXR+bwrap, gated),
  `J-SW02-PROOF-CONTRACT`, `liveSettlement.ts` harness
  (`COGNATE_REQUIRE_SEA_STACK=1` fails instead of skips),
  `receipt-orchestrator.test.ts` (fake SEA socket). Labelling precedent:
  gated live tests with headers naming the real stack; fixture journeys named
  separately; `integration/baseline.json` pins (stale — bump with #215).

## Slice plan (as recommended; B2/B3 now landed via Cognate #126, B1 via WP-33)

1. Selection in `settleRun` + approval-view instrument fields.
2. Host-side contained launch (`readOnlyWorkspace`, invocation), showing sink.
3. Measurement into SXR via observed ingest with `sxr.observation_references`
   (expectation, criterion, run, instrument, invocation, attempt, showing),
   signed per Q53 (WP-33 binding, host key).
4. Present `CriterionEvidenceChain` via `settle(..., criterionEvidence)`;
   attach decision/refusal to `SETTLEMENT_RECORDED`; retry-safe (done-set +
   SEA once-per-attempt).
5. Unsettled preservation (missing/ineligible showing, timeout, SEA refusal)
   with reasons; non-final only where retry can succeed.
6. `SettlementCard` renders the block; tests `J-CGE-verifier-settlement`
   dual-mode (fixture + live-gated).
