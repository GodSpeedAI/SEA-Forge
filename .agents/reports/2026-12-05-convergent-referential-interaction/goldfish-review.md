# EGM Goldfish brainstorm review

**Date** 2026-12-05  
**Target** Convergent Referential Interaction Environment  
**Stage** Brainstorm

Six Luna reviewers ran in fresh conversation contexts using the user-designated Elephant-Goldfish Model checkout. Each completed its persona and standard reads and reviewed the same initial concepts brief and reuse ledger. The assessment is a design critique with targeted source checks. Runtime results in the ledger come from the earlier reconnaissance. The proposed cross-product experiment still needs to run.

| Lens | Completed finding |
| --- | --- |
| Design | The handoff needs bounded resource use, an explicit source dependency and separate tests for retained capture and current-page matching. |
| Codebase details | The current source does not show an exact payload guarantee, a readback join between annotation and note revision, or a diagnostic path that can reconcile an uncertain write. |
| Zoom out | A narrow handoff can establish one journey. A failure needs diagnosis before broader shared contracts earn a place. |
| Comprehension | The source and destination need to be identifiable at the point of action. Ambiguity, live status and capture access require different recovery paths. |
| Implementation readiness | A draft needs an aligned install matrix, additive compatibility, retry and partial-failure rules, and a repeatable paired baseline with hard correctness gates. |
| Structure | The brief and ledger needed reciprocal links and a direct mapping from the handoff decision to evidence and failure conditions. |

## Findings and dispositions

### Major — Exact capture recovery has an unfinished source boundary

Workbench records an annotation UUID, locator data and bounded element text. The handler returns an acknowledgment without that identifier. The projected annotation stores a local screenshot path and keeps a bounded recent list. A selector or a capture that happens to match after navigation cannot establish the exact historical observation. The Cognate artifact store can retain bytes and hashes, but the current Workbench annotation has to prove a route to those bytes or an exact existing payload. See `W:src/capabilities/browser.ts:170–219`, `W:src/workbench/state.ts:124–154`, `W:src/workbench/reducer.ts:279–303`, and `C:packages/artifacts/src/index.ts:63–161`.

**Disposition** Start with one small paragraph whose complete text fits the current inspection limit. Verify original text or bytes and authorized owner readback after restart and page change. Keep the matched live target and the retained observation visibly distinct. Measure bytes and transfer calls with the current capture behavior. Establish which existing rule permits retention and reread before claiming historical recovery. A product-owned extension remains a candidate if that rule or read path fails the experiment.

### Major — An uncertain write needs owner readback and bounded retry

Horizon has an atomic note revision save and a request deduplication mechanism. The audited note-save contract and Workbench annotation acknowledgment do not demonstrate a shared attempt outcome. A source read, a destination refusal, a write without acknowledgment, and a reopen failure need different recovery even if both products show a safe generic error. See `H:src/capabilities/notes.ts:80–131`, `H:src/capabilities/desk-requests.ts:20–59`, `H:src/ui/desk/webmcp-tools.ts:65–72`, and `W:src/capabilities/browser.ts:32–45,196–219`.

**Disposition** Use one explicit note effect on an already-recorded capture. Require operator-accessible readbacks to connect the existing owner IDs to the attempt and terminal outcome. Reuse existing request and correlation fields where they suffice. Verify the actual effect boundary before proposing a new correlation field or assuming deduplication. After a timeout, reconcile before retry. Test source unavailability before save, after commit and on reopen. Keep unrelated notes readable during a source outage. No cross-store atomicity claim follows from either owner’s local transaction.

### Major — Resolution and correction have to be visible to the operator

The working concept allowed correction but left opaque what the operator could see. The user needs to recognize the capture and the exact destination before committing, and to tell whether a saved occurrence opens live content, retained content, or an unavailable source.

**Disposition** Name the chosen capture, case and note in the existing insertion flow. If the source or destination changes, identify the unresolved choice, preserve the valid choice, and revalidate before applying. On reopen, show separately whether the original observation can be read and whether the live page can still be matched. Require an explicit choice among plausible targets. Keep pointer-frequency work outside the network, durable event and model call paths.

### Major — One handoff cannot settle the need for a shared contract

A handoff through normal user entry points can show continuity with the products’ current owners. The failure might be caused by the install matrix, a source read boundary, a note link restriction, or a retry gap. Those causes have different owners and remedies. A passing export-and-display demo could still lose authorization or exact provenance at the next boundary.

**Disposition** Try D first. On success, no shared-contract change is justified for this journey. On failure, classify the first missing seam on an aligned build. Compare a bounded owner extension before pursuing B and show the common need on both consumer sides. Further generalization must have its own concrete use. Treat later free/flow composition, historical derivation and governed deictic interaction as independent design slices. Existing-record deep linking, if it reaches the same capture, is a useful additional control.

### Major — Compatibility and performance need explicit proof conditions

The local branch, lockfiles and installed packages are not aligned across the products. The earlier focused test failures limit the executable claims. A schema change could also strand older annotations or notes if compatibility is left implicit. A control run and timing alone could overlook unrecoverable or incorrect writes.

**Disposition** Resolve the supported configuration before evaluating implementation. Specify how readers handle absent linkage and how a change is rolled back while preserving existing records. Retire any superseded path once verified parity makes it redundant. Preregister paired controls, repeat conditions, exact-known source and destination, and outcome thresholds. Any silent wrong target, unauthorized effect, duplicate note revision, or lost authorized retained capture fails the proof. Compare the operator’s steps and elapsed time only after checking those invariants.

## Remaining owner choice

The recommended first slice leaves the retained observation with Workbench. Desk persists the reference and reads the observation under the source owner’s applicable access and retention rules. The trade-off is that an intact note can show its source as unavailable or denied. A separately retained copy in Desk could help availability. It would carry independent access, retention and synchronization obligations and would need an explicit reason to enter the first slice.

The [revised concepts brief](concepts_brief.md) and [source ledger](reuse-and-convergence-ledger.md) incorporate the review. The proof, any shared contract, and later slice implementations remain open. Owner alignment on the narrowed scope and custody policy precedes EGM Draft.

## Subsequent experience review

This is the original brainstorm review. The later [EGM Review record](consolidated_review_report.md) evaluates the work-centered Desk, interactive composer, owner-backed views and explicit connections. It preserves this review's first-slice falsifiers.
