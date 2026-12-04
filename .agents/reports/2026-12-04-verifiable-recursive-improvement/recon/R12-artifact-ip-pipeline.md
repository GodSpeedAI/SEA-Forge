# R12: How the artifact-IP pipeline relates to experiment candidates, promotion, consolidation and residue

Header: 2026-12-04 16:40 UTC (`date -u`), HEAD of ~/projects/sea-rs on `main` (last artifact-ip change 9247a85b). Read-only. No build or test run. Evidence paths are relative to ~/projects/sea-rs unless absolute.

Classification key: Declared (spec/doc only), Implemented (code exists), Integrated (reachable from a product entry point), Demonstrated (tests or recorded runs), Inferred, Unknown.

## 0. Bottom line

- The artifact-IP pipeline is a **maturity ledger for already-registered artifacts**: `cognitive -> intellectual -> product -> capital`, moved by settled, approved, governed transitions. It answers "is this artifact durable intellectual capital, and what proves it?"
- It has **no concept of an improvement candidate, an evaluation arm, an active/pinned version, a rollback, or learning residue**. Its only "promote" is a content-preserving stage move, which is a naming collision with activation promotion.
- Its **bottom half is unwired in product code**. No non-test code writes the `artifact_evidence` or `run_evidence` ledger records that registration needs, and no non-test code calls `append_registration`. Only the CLI transition verbs and `attest` are reachable (Integrated, partial), and they need a registration that a product path cannot yet create.
- The WP-22 saga (`promotion.rs`) is **not** called by artifact-IP. It moves world pins. The two sit beside each other with no code path between them.

## 1. What the artifact-IP pipeline is

### 1.1 Stages, dimensions, edges

| Item | Evidence | Class |
|---|---|---|
| Stages `Cognitive, Intellectual, Product, Capital` | `crates/sea-forge-core/src/types.rs:694-699` | Implemented |
| Transition kinds `Synthesize (C->I), Productize (I->P), Capitalize (P->Cap)`; legal edge check | `crates/sea-forge-artifact-ip/src/lib.rs:32-36`, `:1558-1566` (`validate_transition_shape`) | Implemented |
| Modes `Derive` (new content identity, new artifact) and `Promote` (same artifact and content identity, stage move only) | `lib.rs:40-43`, `:1572-1600` | Implemented |
| Lifecycle statuses `Active, Superseded, Retired, Quarantined`, separate from stage | `lib.rs:47-52`, `:1777-1830`, `:2542-2609` | Implemented. Library-only: no CLI verb and no non-test caller |
| Identity status `PreMint` / `Attested` (IFL attestation changes identity only, not stage) | `lib.rs:25-29`, `:3462-3580`; test `conformance_m8.rs:1877` (attested cognitive stays cognitive) | Implemented, Demonstrated by test |
| Artifact type `SeaModel, GeneratedContract, EvidenceFile, Other` | `types.rs:686-691` | Implemented |
| Spec statement: stage, lifecycle and identity are independent dimensions; no teleport | `.agents/specs/spec-full.md:106` (E10), `:215` ("Partially proven") | Declared |

### 1.2 Who may authorize each step

- **Transition (any stage move).** A `TransitionInput` must carry authority decision refs, a `criteria_ref`, and a `settlement_ref` (`lib.rs:1632-1652`). The authority action is a canonical reserved `transition_artifact_stage` action (`lib.rs:1897-1927`) that the grant must match exactly (`:1959-1988`). The stage transition itself runs as a normal settling case through the plan pipeline (`crates/sea-forge-cli/src/commands/artifact.rs:21-236`, `:305` `transition_plan`).
- **Capitalize, extra rule.** Requires `Promote` mode, rights profile, semantic refs and a semantic model ref (`lib.rs:1558-1600` region, message "capitalization requires promote, rights, semantic, and value evidence inputs"). Requires an approver different from the actor and at least one strong declaration (`:1632-1651`). Value evidence must come from a different case than the originating case and must be of a qualifying kind, and "quality" is never qualifying (`:1718-1737`, inside `validate_transition_sources`, which starts at `:1682`). Tests: `conformance_m8.rs:2727` (quality-only rejected), `:2760` (approval-only rejected).
- **Lifecycle change.** Requires one Allow `authority_decision` whose operation equals the exact lifecycle action, bound to run, plan item and case (`lib.rs:1793-1828`, `:2542-2609`). No CLI.
- **Attestation.** Requires an exact reserved `attest_artifact_identity` action bound to content identity, descriptor hash, ledger and degraded mode (`lib.rs:3462-3514`). The CLI default approver role is `R-SO` (`crates/sea-forge-cli/src/main.rs:378-391`).
- **Registration.** No authority check in `register` (`lib.rs:1303-1357`). Its only gate is verified run evidence: `register_verified` requires an `EvidenceRecord` of kind `Artifact`, uri under `artifacts/`, a sha256, and a descriptor whose run matches (`lib.rs:1369-1417`).

### 1.3 Required evidence ("value evidence")

- `ValueEvidenceRecord` / `ValueEvidenceSourceRecord` (`lib.rs:152-182`). Stated invariant at `lib.rs:149-150`: capital value must be demonstrated outside the producing case, never by a mutable counter.
- `validate_value_evidence_source` (`lib.rs:2315-2385`) requires: evidence refs present; `case_id != originating_case_id`; each evidence record ledgered as `run_evidence` with a matching run, a sha256, and `canonical_value_evidence_kind`; a `settlement_event` with status `accepted` linked to the source run.
- Status: Implemented and Demonstrated by `conformance_m8.rs:2163`, `:2301`, `:2978`, `:3054`, `:3065`. The producer is missing (see section 5).

### 1.4 Semantic anchors

- Gate-selected classes `Concept` and `Class` (`lib.rs:56-61`). `validate_semantic_anchors` (`lib.rs:2478-2540`) resolves each anchor against a ledgered `DomainModelRef` (`domain_model_ref`) and requires every required class to be present.
- Tests: `conformance_m8.rs:967`, `:980`. Status: Implemented, Demonstrated.

### 1.5 Metadata

- Gate `required_metadata` selectors must resolve to `product_contract` fields in the evidence metadata of a source artifact (`lib.rs:2445-2476`). Unknown selectors are refused. Tests: `conformance_m8.rs:906`, `:922`. Implemented, Demonstrated.

### 1.6 Proposal validation before transform

- `validate_proposal_before_transform` (`lib.rs:1668-1680`) runs shape checks and source checks, then calls the transform closure. `validate_before_transform` (`:1654-1666`) is the stricter form.
- Source checks (`lib.rs:1682-1757`): profile kind matches; each source's content identity pair matches the input; source artifact type is allowed by the profile; the source's rebuilt state has `recognized_stage == from_stage` (no teleport); non-cognitive sources need an accepted parent token at `from_stage` (`:1740-1756`).
- At commit, `append_transition_inner` (`lib.rs:2018-2074`) re-derives the action and input hash and refuses a substituted transition, then validates again, then ledgers the token with `commit_typed` (or `commit_typed_once`) into the `artifact-ip` stream as `artifact_transition` (`:2059-2070`).
- Pending/resume saga for approval-gated capitalize: `PendingArtifactTransition` (`lib.rs:469`), `commit_pending_transition` (`:581`), `resume_pending_transition` (`:1025`), terminal records `ArtifactTransitionTerminal` (`:506-518`), `load_completed_transition` (`:797`). Tests: `conformance_m8.rs:1144`; CLI `crates/sea-forge-cli/tests/conformance_m8_artifact.rs:508`, `:1474`, `:1626`. Status: Implemented, Demonstrated by tests.

### 1.7 Records and where they go

- Truth lives in the `artifact-ip` ledger stream with record kinds `artifact_registration`, `artifact_transition`, `artifact_lifecycle`, `artifact_identity_attestation`, plus gate profiles and rights/value records (`lib.rs:1852-1854`, `:1889`, `:2059-2070`, `:3887-3888`). Authority decisions are read from the `authority_decision` kind.
- Gate profiles are stored content-addressed, under the workspace (`lib.rs:3336-3430`).
- Views are rebuilt from the ledger: `artifacts/catalog.jsonl` and `ip/capital/<artifact_id>.json` for Capital artifacts (`lib.rs:3875-3967`; `spec-full.md:163-164`). The rebuild rejects forked lineage, substituted transitions and forged attestations (`lib.rs:3588` onward; tests `conformance_m8.rs:2109`, `:2659`, `:2702`, `:2808`).
- Status: Implemented, Demonstrated by tests. Not dated by a recorded run I could confirm at HEAD.

## 2. Mapping: improvement-lifecycle step to artifact-IP coverage

| Improvement-lifecycle step (synthesis 5.1-5.2) | Artifact-IP stage or function | Coverage |
|---|---|---|
| Candidate created (a skill, prompt, tool guidance, verifier, check file) | `register` / `register_verified` (`lib.rs:1303`, `:1369`) at Cognitive stage. Needs run evidence of kind Artifact | Partial and unwired (no production registration) |
| Evaluated (paired fresh runs, held-out, regression) | None. Closest: value evidence from another case (`lib.rs:2315`), which is judged after the fact | None |
| Accepted | `transition` / `append_transition` (`lib.rs:1499`, `:2018`) with a hard-coded `GateResult{"artifact_gate","accepted","governed_case_settled"}` (`lib.rs:1510-1514`) | Covers acceptance of a stage move only, not of an experiment |
| Promoted to active use (pin moved, candidate becomes incumbent) | None. `LifecycleStatus::Active` (`lib.rs:47`) has no pin or activation semantics. The `Promote` mode (`lib.rs:40`) means content-preserving stage move | None. Name collision |
| Consolidated as durable capability / IP | `Capitalize` transition to `Capital`, plus `ip/capital` projection (`lib.rs:1558-1600`, `:3875`) | Covered, strictest path, gated on value evidence from another case and SoD approval |
| Demoted / retired | `LifecycleStatus` `Superseded / Retired / Quarantined` (`lib.rs:1777-1830`). Retirement keeps capital maturity (`conformance_m8.rs:1048`) | Partial: status only, no CLI, no stage demotion |
| Rolled back | None in artifact-IP. Rollback exists in WP-22 (`promotion.rs:25-74`, Step `Rollback`) and Gauntlet (`improve rollback`, `crates/gauntlet-cli/src/improve_cmd.rs:22-24`) | None here |
| Residue recorded (including rejects) | Failed or refused transitions leave an `ArtifactTransitionTerminal` with status Rejected, Expired or Completed (`lib.rs:490-518`, `crates/sea-forge-cli/src/commands/resume.rs:805`, `:1056`). This is attempt bookkeeping, not learning residue (no hypothesis, prediction, cost or applicability) | Partial |

## 3. Overlap and ownership

### 3.1 The five things called "promotion"

| Mechanism | Location | What it moves | Callers | Class |
|---|---|---|---|---|
| WP-22 promotion saga | `crates/sea-forge-case-runner/src/promotion.rs:1-15`, Steps `Begin, Freeze, Pin, Stamp, Complete, Rollback` (`:25-74`), `Promotion` (`:153-160`), `pin_case` (`:942`) | A world pin in the store (`pins.jsonl`), with frozen and stamped evidence | Tests only: `crates/sea-forge-case-runner/tests/promotion_saga.rs`. No non-test caller found | Implemented, Demonstrated by test, not Integrated |
| Artifact-IP `Promote` mode | `lib.rs:40-43`, `:1572-1600` | A stage move of one artifact with the same content identity | CLI `artifact capitalize|productize|synthesize` (`crates/sea-forge-cli/src/main.rs:896-915`) | Implemented, Integrated (CLI) |
| Capability record promotion | `crates/sea-forge-capability/src/promotion.rs:117` (`declaration_qualifies`), `:485` (`rebuild_capability`); used by artifact-IP at `lib.rs:6`, `:2229` region and by `sea-forge-thoth/src/service.rs:16` | Capability records from qualifying settlement declarations | Artifact-IP and THOTH | Implemented |
| Gauntlet `improve promote` | `gauntlet/crates/gauntlet-app/src/promote/gate.rs:1-55` (eight conditions), `gauntlet/crates/gauntlet-cli/src/improve_cmd.rs:18-24` | A revision becomes active; FAILED gives Rejected, missing evidence gives Provisional, never promoted | Gauntlet CLI; tests `gauntlet/crates/gauntlet-cli/tests/improve_promote_gates.rs` | Implemented (per its module docs); no SEA-Forge reference (`grep -rln sea.forge gauntlet/crates` empty) |
| SWE_SEED `promotion_gate` | `SWE_SEED/crates/swe-seed-core/src/learning/adaptation.rs:226`; `can_promote_candidate` in `candidate.rs` (`:59-75`); `SkillProposal` in `proposal.rs:14` | A skill, via `AdaptationDecision.promotion_allowed` | SWE_SEED `learn promote` | Implemented, separate from SEA-Forge |
| Workbench capability bundle activation | `cognate-workbench/src/capabilities/capabilityRuntime.ts:1-12` (dispatcher; activate closures; authority per invocation, `:401`). Activation requires the activation row to be active, plus ceiling and grant | Mounts a bundle's interpreter into a version-keyed table | Workbench runtime | Implemented. No link to artifact-IP or the WP-22 saga found |

### 3.2 Ownership view (inference)

Inference, based on `synthesis.md` 6.1, which assigns "promotion, rollback" to SEA-Forge via the WP-22 saga, and on the code above:

1. **Activation promotion (moving a pin, making a candidate the incumbent)** should be owned by the WP-22 saga. It is the only mechanism with pin history, freeze, stamp and rollback steps. Gauntlet's eight-condition gate and SWE_SEED's gate should be *inputs* (criteria or evidence) to the disposition, not second promoters. This is consistent with synthesis 6.1 and 6.2, and with synthesis 5.2 step 6 ("accept -> promotion saga").
2. **Registration as IP (identity, lineage, maturity, value evidence)** should be owned by artifact-IP. It is the only component that binds content identity, derive/promote lineage and separation-of-duty capitalization.
3. **Overlap risk.** Artifact-IP `Capitalize` and WP-22 `Complete` both produce an "accepted" token. If an improvement accept triggers both, the same change gets two authorities with different evidence rules (artifact-IP demands value evidence from another case; the saga demands a disposition). Keep the trigger for `Capitalize` separate from the trigger for pin movement.
4. **The word "promote" should not cross modules.** Artifact-IP `Promote` (stage move) and WP-22 `promote` (pin move) mean different things. Renaming one of them in a future document would prevent a real error.

Evidence strength for the ownership view: the code facts in 3.1 are Implemented and checked. The ownership recommendation is Inference.

## 4. Increment 3 and whether an experiment candidate can enter the pipeline

### 4.1 What increment 3 needs (from the 2026-12-03 design)

- Design text: `.agents/reports/2026-12-03-artifact-native-knowledge-work/design.md:8` and `:157` say registration is out of scope and left to a later document. The concept brief says the same at `concepts_brief.md:653` ("generalise the evidence writer to accept any file at a digest and commit `artifact_evidence`; a server verb with a P3 row; a verify operation; person-authorship for registrations; a bound on entries per stream") and at `concepts_brief.md:686-689` (a file at digest d yields an `artifact_evidence` record; registration gives Cognitive; same content gives same id; one changed byte gives a different id; verify reports drift).
- Derived requirements, against the code:
  - A producer for `artifact_evidence` (or `run_evidence`) that commits a ledger record for a file at a digest. None exists in non-test code (section 5).
  - A person-authorship path, because `register_verified` requires `producer.run_id == evidence.run_id` (`lib.rs:1369-1417`). Person-authored files have no run. Concept brief flags this as unresolved (`concepts_brief.md:714`).
  - A server or CLI verb. Server does not depend on artifact-IP (prior recon, `seaforge-artifact-ip-pipeline-and-knowledge-formats.md` Q1 "Server exposure"; I did not re-verify the server crate in this pass). CLI has no register verb (`main.rs:368-391` lists only synthesize, productize, capitalize, attest).
  - A `verify` operation for drift. Not present (no function matches; `lib.rs` public list at `:1296-3969`).

### 4.2 Can an experiment candidate enter the same pipeline?

- **Partly, at registration.** A candidate file written in an experiment run could become an `ArtifactDescriptor` (type `Other`) with an `artifact` metadata entry and an `Artifact` evidence record. Then `register_verified` would accept it (`lib.rs:1369`). This needs the missing producer.
- **Not for settling.** Synthesis 6.2 says lab output "can justify opening an improvement case, never settle one" (`synthesis.md:317-335`). Artifact-IP `transition` requires `settlement_ref`, a criteria record and a settled case (`lib.rs:1632-1652`, `:2018`). So a candidate can be registered but cannot advance through the pipeline without a settled case. That is consistent with the rule, but it means the lab cannot produce the evidence itself.
- **Capitalize is a poor fit for improvement candidates.** Its value evidence must come from a different case and a qualifying kind (`lib.rs:2315`, `:1718-1737`). The improvement case's own outcome (supported, contradicted, unresolved) is not a qualifying kind unless the profile says so. This is Inferred from the code; no profile in the repo was checked.
- **Recommended shape (Inference).** Do not route candidate evaluation through artifact-IP. Route it through the improvement case, then have SEA-Forge disposition either move the pin (WP-22) or, separately and later, register the accepted file as IP and let it progress when reuse outside its case is shown.

## 5. Gaps and unknowns

1. **Registration is unwired (Implemented but not Integrated).** Non-test code has no writer for `artifact_evidence` or `run_evidence`: `git grep -n '"run_evidence"\|"artifact_evidence"' -- crates apps`, excluding tests and the artifact-IP crate, returns nothing. `append_registration` and `register_verified` have no non-test callers. Classification: Inferred from absence of literals, strongly supported. Unknown: whether another branch or the integration worktree (the 2026-12-03 recon used `sea-int`) has a producer.
2. **Transitions are reachable only through the CLI and need unwired registrations.** `transition_command` loads registrations from the ledger (`artifact.rs:~40`), so in a fresh product workspace it cannot succeed. Classification: Integrated code path, untested end to end in product. The CLI conformance tests (`crates/sea-forge-cli/tests/conformance_m8_artifact.rs`) append registrations directly through the library.
3. **Fixed plan ids.** `transition_plan` uses `case_id "case_transition_proposal"` and `run_id "run_transition_proposal"` (`artifact.rs:~330`). Repeated transitions may collide on these ids. Inferred from the literal values. Unknown whether the plan pipeline keys by `plan_id`.
4. **Lifecycle, rollback, demotion.** Lifecycle statuses exist in library form only, with no CLI, no server verb and no rollback. Nothing lets an artifact leave a stage.
5. **Recorded runs.** The artifact-IP crate's tests exist and are conformance-tested (`crates/sea-forge-artifact-ip/tests/conformance_m8.rs`, ~70 tests). Several evidence logs mention `test-sea-forge-artifact-ip` (e.g. `.agents/evidence/security-v2/round3-20261017/gates-run6-interim/test-sea-forge-artifact-ip.log`), but I did not extract pass lines from those, and I did not verify that they match HEAD. Classification: Demonstrated at a past date, not re-verified.
6. **WP-22 saga has no production caller.** `promotion.rs` is reached only by `crates/sea-forge-case-runner/tests/promotion_saga.rs`. Whether the server or CLI should call it is Unknown. `synthesis.md` 6.1 assumes it is the owner. Classification: Implemented, not Integrated.
7. **Server and workbench exposure of artifact-IP** not re-verified in this pass. Prior recon says the SFWP catalog has no registration, transition or attest verb (`sea-forge-server/src/sfwp/mod.rs:117-296`). Classification: Inferred from prior recon.
8. **Gauntlet and SWE_SEED gate-to-SEA-Forge mapping** is Unknown. Neither repo references SEA-Forge. Their eight-condition and promotion gates are not connected to the WP-22 saga or to `CapabilityRecord` in code.
9. **Artifact type enum.** `ArtifactType` has no `Candidate`, `Skill` or `Prompt`. Candidates would be `Other`, which may fail `profile.artifact_types` checks in profiles that restrict types (`lib.rs:1682`, `artifact_types.contains`). Inferred.
10. **Rights and license.** Registration needs a license string and rights profile for capitalization (`lib.rs:185-212`, `:1558`). Whether a skill file in `~/.agents` has a license record is Unknown.
