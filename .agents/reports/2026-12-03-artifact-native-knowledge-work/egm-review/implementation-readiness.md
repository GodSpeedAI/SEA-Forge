# Goldfish report: egm-implementation-readiness (Migration and Backward Compatibility)

Date: 2026-12-03. Mode: BRAINSTORM. Dispatched directly from the main context because this
harness cannot nest subagents. Fresh context; persona
`/home/sprime01/projects/elephant-goldfish-model/agents/implementation_readiness.md`. Report
text as returned, unchanged. The lead investigator's reconciliation is in `review-record.md`.

---

The reviewer tagged `[V]` for a line it read at the cited revision.

**1. Severity: Blocker. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: A2's entire compatibility note is one line, "the panel record gains a field; older records read as version one" (`cross-reference-synthesis.md`, A2). It ignores three record families in the same store: answers (`horizon-panel-answers`, keyed `answer:<scope>:<panel>:<n>`), notes (`horizon-notes` plus `horizon-note-revisions`) and drafts (`horizon-ui-state`, `draft:<tenant>:<operator>`) (`recon/horizon-panels-artifacts-and-navigation.md`, storage section). Person edits must surface through `read_responses`, which today returns unreplied answers filtered to `owner_key === keyId` (same inventory, "Do human edits flow back"). If edits ride the answer collection they inherit a deliberate contract: answers are fingerprint-pinned agreements closed only by `answer.route`, itself frozen out at the door (inventory, open issues item 2); so on current clients person edits would accumulate as permanently unreplied answers.
Migration Requirement: a distinct record kind for content changes with its own lifecycle; additive optional `content_version` defaulting to 1, carried through the existing versioned panel-write migration gate (inventory cites `app.ts:2273-2281`); a file-linkage field for saved notes; the agreed-answer fingerprint contract changes only by explicit owner ruling.

**2. Severity: Blocker. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: the agent-stale case is untested. `show_surface` on an existing id merges by replacing non-question blocks wholesale (same inventory, "How updates are applied"). A `rows` block is non-question, so an agent build, or a rolled-back Horizon, predating the precondition silently overwrites a person's edit. A2's acceptance covers only a stale person edit.
Migration Requirement: enforce the precondition server-side, independent of what the client sends: once a panel's content version exceeds an agent's last publish, a put naming no version or a stale one is refused. The check survives rollback.

**3. Severity: Blocker. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: HC1 fixes person content edits at P1. The manifest's own P2 definition covers operations that "change shared state or another principal's holding" (`recon/first-hand-checks.md` H1); the panel is agent-owned (`owner_key`, inventory); every existing person op on the board is P2 with verification evidence (H3). The closure rule forbids weakening and permits strengthening (`operations.yaml:10-14` [V]), so a later P1-to-P2 move strands clients relying on `offline_allowed: true`, and #141 will put P2 behind per-action UV on phones.
Migration Requirement: settle the class now with the owner; either P2 matching the board's graduation, or P1 with written justification against the manifest's definitions; no reclassification after release.

**4. Severity: Major. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: the synthesis calls HC1 and HC7 "new rows", but `operations.yaml` is a frozen binding: `manifest_version: horizon.identity.operations/2`, `contract_version: 2.0.0`, `frozen_at: 2026-11-09`, a pinned spec sha256 and an `owner_decision` field (`operations.yaml:1-8` [V]).
Migration Requirement: each catalog change bumps the manifest version and records a fresh owner decision and spec reference. HC7 itself is cheap: the door map already carries `answer.route: ask.route` and `ask.withdraw` (`operations.yaml`, agent-panels route block [V]). Removed rows stay listed as refused, never deleted, so rollback fails closed.

**5. Severity: Major. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: `FILE_ROOTS` is a closed six-value enum (`grammar.ts:176` [V]) and strict schema validation fails the whole panel put, so an agent publishing a block sourced at a registered Project root against an older Horizon gets the entire panel refused, not degraded. The grammar already has the remedy: `SURFACE_SCHEMA_PREVIOUS = "horizon.surface/2"` is accepted and down-converted (`grammar.ts:27-29, 713, 782-783` [V]).
Migration Requirement: bump to `/4` with a previous-version reader that maps unknown roots to the typed binder refusal or `unavailable`; key roots to the identity #140's registry will use so panels survive the config-to-registry cutover.

**6. Severity: Major. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: the synthesis ties panels, notes and drafts restart survival to "#139 SQLite cutover" (`cross-reference-synthesis.md` section 10). #139 switches Cognate Workbench from pg0 to SQLite (`recon/convergence-baseline-digest.md` section 2.6); Horizon already runs `@godspeedai/cognate-store-sqlite` 0.11.0 (Horizon inventory, storage section). The stated dependency does not exist, and it hides the real one: increment B's digest-before-write baselines live in Workbench's store, which #139 replaces while OQ4 (export versus clean start) is unresolved; a lost baseline makes the first post-cutover write wrongly refused or unpreconditioned.
Migration Requirement: correct the synthesis row; on a missing baseline recompute from the file or Git and record the reconstruction; never accept a no-baseline write silently.

**7. Severity: Major. Dimension: Rollout Safety.**
Compatibility Hazard: increment B changes Horizon and Workbench together while the exact-version gate requires one SDK version in both consumers, and Horizon's alignment is an open checkpoint (`14be523`, "preserve incomplete Cognate alignment"; digest section 4, #137).
Migration Requirement: land A7 (sea-rs only) and increment A (Horizon store operations, no SDK surface) before the gate closes; hold B until #137 completes. No mixed-version B rollout; component-level rollback is safe because new operations fail closed as PX.

**8. Severity: Major. Dimension: Rollout Safety.**
Compatibility Hazard: ordering against #136 to #150. A collides with #138 (its Horizon branch already points at the integration head), #140 (the `/desk` rename touches `/desk/panels/op`) and #141 (UV gating on desk routes). B waits on #137, #139, #140. C must follow #136's joined proof: adding a sea-forge-server verb mid-proof is a change to the active convergence architecture (brief section 10) and must be documented, not implemented; it also waits on #142 (partially landed) and #138 socket mediation. D's Decide card touches `POST /desk/decide`, which #141 also changes. #145 proves a disposition can reverse mid-programme (Gauntlet dropped on integration, reopened by #135).
Migration Requirement: pin assumed ticket states at implementation time. Rollback: A removes rows (PX) and keeps the tolerant reader; B removes operations, written files remain ordinary Git-tracked files, blocks degrade to refusals; C's ledger is append-only, so written `artifact_evidence` and registrations stay (identity is content-bound; attestation does not transfer, H14.1): disable the verb, older servers reject it (precedent `108.md:130`); D removes the mapper.

**9. Severity: Nit. Dimension: Migration and Backward Compatibility.**
Compatibility Hazard: A3's configuration stand-in for #140's registry can orphan saved files at cutover if the key shapes differ.
Migration Requirement: key the stand-in by the registry's future identity; dual-read during transition; retire the config.

**Strongest counter-argument to the FeatureConcept.** The concept holds that the missing piece is a human edit path over the existing closed vocabularies. The migration evidence points elsewhere: the panel system is the one place where an edit path collides with a deliberate frozen contract (fingerprint-pinned answers), a one-way class decision, a spec-pinned manifest, and three active tickets on the same routes; and panels are themselves a second content store beside files, which the concept forbids in D4. The file path (HC3, a Workbench write, one digest precondition) adds no record schema and no immutability conflict. Evidence that would overturn this: demonstrate that a conversation-scale list that must die within minutes cannot live in a registered Project root without Git and attention clutter, that the ephemeral tier has no file home, or that #140's registry slips indefinitely, leaving panels the only durable surface a person can reach.
