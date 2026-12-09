# Convergent Referential Interaction Environment

**Prepared for** Sam Prime  
**Date** 2026-12-05  
**Status** Owner approved the first-slice scope and Workbench source custody for EGM Draft.

## Overview

A person investigating a case should be able to take a passage from a browser, use it while thinking or writing in Horizon Desk, and recover the original source observation later. The Horizon notebook case, Workbench source capture, authored content, and independent evidence each keep their own identity and owner. The initial problem is the handoff between a selected source and a purposeful action in a case. Horizon Desk is the candidate flagship surface. Cognate Workbench's Browser Inspect is the starting point for the first handoff.

LiquidText informs source inspection and spatial comparison. Diigo informs capture and annotation while browsing. Magic Pointer informs how a person indicates a target and supplies an intent. In Desk, source, free-thinking, and flow-composition regions should be able to stand alone or work together. The same source-backed content should remain inspectable across placements, authoring, derivation, and revision.

## Analysis

John Boyd's *Destruction and Creation* decomposes a mental pattern into particulars, recombines them into a candidate pattern, and tests the new account against observation. Here the observed system is the installed software, its persistence and authority boundaries, and the operator's real handoffs. The test of a recombination is whether it preserves those boundaries while removing steps from the work. [Boyd's essay in the US Marine Corps archive](https://www.usmcu.edu/Portals/218/HD/Digitized%20Collections/COLL_2062%20John%20Boyd/COLL%202062_John%20Boyd_Box%207/110119%20%20A%20Discourse%20on%20Winning%20and%20Losing%20outline%20and%20notes.pdf?ver=AmBD3GYg6qzVglGmGZkElg%3D%3D#page=22)

| Assumption to break apart | Behavior to preserve in the recombination |
| --- | --- |
| Sources, canvases, and documents each need their own copy of a thing. | A source record keeps its identity. A placement or document occurrence refers to it. The content owner handles any content edit. Source excerpts and authored paraphrases remain independently inspectable. |
| The user's latest point or hover tells the system what to write to. | Local attention can support exploration and explanation. Explicit selection wins when naming a target. A write binds the source, destination, and applicable capability. Consequential ambiguity requires user correction. |
| Saving a quote makes it evidence for every use. | A capture records an observation. The authored claim, its support, and any independent evidence or settlement remain separate records. A live source can change while the captured observation stays recoverable under its original access and retention rules. |
| Moving between products forces a common resource model or a common shell. | Transfer the identifying information an existing owner needs to resolve a resource, along with the operation context needed by the destination. Compare the existing route before sharing any type across products. |

The [GodSpeed glossary map](../2026-11-20-godspeed-domain-modeling/GLOSSARY-MAP.md) routes names to owners. Use Horizon Case View, Workbench Local Change Case, Cognate Case Anchor and SEA Forge Managed Case where those distinctions affect the operation. Cognate's `SemanticRef` identifies a DomainForge object in a specific source digest and projection version. `CaseContext` identifies a case-associated run. Neither field currently expresses a selected browser excerpt plus a destination in an authored note. Cognate's artifact service already retains bytes, hashes, access, and alternate representations. The run wrapper and public artifact read are narrower, so support in the service alone does not establish a usable boundary in the products. See the [reuse and convergence ledger](reuse-and-convergence-ledger.md).

## Goals and exclusions

The first slice carries one explicitly captured paragraph into one note revision in an authorized Horizon notebook case. The user can recover the original Workbench observation from the saved occurrence. Workbench owns capture and access. Horizon owns the note revision and destination authorization. The proof uses the existing owners and normal user entry points.

Free and flow projections, source-backed derivation, images, general revision workflows, and governed pointing and language remain separate slice candidates. Their design follows the continuity evidence. Exclude a universal resource model, a new storage or event service, a new revision engine, and speculative shared references from the experiment. Keep pointer movement local. A later deictic slice must show zero durable events, remote requests, or model calls caused by movement alone.

## Alternatives weighed

| Alternative | What it would reuse | Strongest objection and decision test |
| --- | --- | --- |
| A. Horizon-owned, with later extraction | Desk's user-facing flow, notes and revisions, scoped persistence, proposal handling, and source display. Workbench supplies a capture to import. | Fast to demonstrate in Desk. If the import mints a second source identity or reconstructs provenance in Horizon, it preserves the current handoff burden. Keep this option only if the Workbench record and its historical capture still resolve under their existing owner. |
| B. Minimal Cognate contracts, product-owned records | Cognate runtime, capabilities, existing reference contracts where they already fit, and app-specific persistence and projections. A very small shared extension is possible after a demonstrated common gap. | The obvious candidate, `SemanticRef`, is already scoped to model identity. Broadening it to every UI target would change its meaning and couple releases. B earns a shared change only if the same required boundary semantics cannot be expressed through existing contracts in each consumer and both consumers can verify the extension. |
| C. Workbench-centered shell | Browser Inspect, Cognitive Case focus, Workbench's conversational attention, declarative surfaces, and current capability runtime. Horizon's case and writing surfaces would be reached from Workbench. | Browser capture is already native here, but the Workbench read connection and session deep link do not provide a Desk write or historical note revision path. Workbench Files is read-only. The human editors cover configuration and task contracts. A single shell could remove some switching while adding ownership churn and leaving the reference problem intact. Revisit only if the actual Desk and case-authority paths can be reused without another composition or persistence implementation. |
| D. Existing-record handoff with no shared contract change | Workbench's annotation record, its current read connection and owner navigation seams, and Horizon's existing case-scoped note write and revision path. Each side uses the other side's existing identifier where the read contracts can carry it. | This is the cheapest test of the preferred direction. The current read path may not expose an exact browser annotation or capture, especially across installations. D fails if it needs a cloned source record, an approximate selector match, or a special unchecked write. Measure that gap before deciding whether it belongs in an existing product seam or a shared Cognate contract. |

Run D first. A pass establishes that existing shared contracts can support this journey. A failure calls for diagnosis against aligned, supported builds. Identify the exact failing read, field, or write, then compare a product-owned extension to the current contract. Consider B only when both consumers demonstrate the same missing semantics and an owner-scoped solution would duplicate them. Require a further concrete use before generalizing beyond that boundary. The smallest experiment does not determine the full referential grammar.

## Smallest consequential interaction

1. In a real Workbench Browser Inspect session, the operator explicitly selects and records one fixture paragraph whose complete text fits the existing capture limit. The Workbench record names the page, observation, and time of capture. The test retains the expected text and its digest so a wrong occurrence is detectable.
2. In Desk, the same operator chooses an existing notebook case and a note destination. The normal write affordance shows the captured source and names the destination case and note before the operator commits. The resulting note revision retains the owner reference to the specific observation. The operator avoids retyping or pasting the paragraph. Workbench checks source access and Horizon checks authority to write the destination.
3. Open the saved occurrence after both products restart. The operator can inspect the original observation and see its capture time and source. Reading the retained capture and opening the current page are separate actions. If the page changed or contains multiple plausible matches, show the retained observation if permitted and report the live target as unresolved. Never silently substitute a similar passage.
4. Exercise a stale destination, distinct source and write revocations, duplicate selections, and interrupted acknowledgments. Identify which choice needs correction, retain the valid choice, and revalidate before committing. Inspect the authoritative owner records at each effect boundary. Repeated submission of one authorized intent must produce exactly one intended note effect.

The proof ends at one durable authored occurrence and one recoverable source observation. A browser capture does not independently verify an authored claim or settle a case. Rendering an excerpt, or correctly matching a live selector, can pass while the original observation is lost.

### Recovery and availability

| Condition | Required result |
| --- | --- |
| Exact capture available, live match verified | Present the retained observation and the distinct action to open the verified live match. |
| Exact capture available, live match changed or ambiguous | Present the retained observation with capture time and live status. Allow explicit reselection on the live page. Reselection can create a new capture while the original association keeps its own identity. |
| Capture cannot be verified before the proposed insertion | Preserve the remaining choices and identify the missing source. Defer or refuse the source-backed insertion before commit until the source is resolved and authorized. Unrelated note editing remains available. |
| Workbench temporarily unavailable after commit | The Desk note remains readable. Its source shows as temporarily unavailable, with an explicit bounded retry. |
| Capture missing, expired, or no longer readable | Preserve the historical link under its access rules. Identify unavailable or denied access without exposing protected payload or metadata. |
| Destination changed, denied, or ambiguously selected | Keep the valid source choice. Ask for a fresh destination selection where permitted and validate the actual destination before any write. |

## Conditions for the experiment

- Workbench has a durable annotation UUID and live selector candidates. Its screenshot locator is currently a local path. First determine whether the existing owner can expose the original observation to the same operator after restart. If a captured payload needs durable shared readback, try the existing content-addressed artifact boundary and its access rules, with the anchor and capture record still owned by Workbench.
- Horizon has note revision and case placement writes. Establish whether its existing link or revision data can retain the source owner's identity and pinned observation. Rendering a note or panel with a URL alone cannot meet that proof.
- Desk attention manages interruption and personal pins. Workbench conversational attention resolves prompt context. Workbench Cognitive focus resolves case/world neighborhoods. The visible overlap is precedence, context freezing, and changed/unavailable presentation. Their persistence, access and effects differ. Share a demonstrated rule after parity tests, then remove the superseded implementation. Preserve separate domain lifecycles.
- Rebind both products to a documented, supported configuration before an executable claim. Record checkout and installed package versions. Existing component tests and upstream reports identify useful mechanisms. The local install errors and the lack of a joined run leave the browser-to-Desk boundary open.
- Verify the existing source retention and read rules for the authorized fixture. Measure the text, metadata and screenshot bytes retained or transferred. Test Workbench failure before insertion, after note commit and during reopen. Bind a retry to the original request and verify state before repeating an uncertain effect. The proof must connect the Workbench annotation, the attempted destination write, and the Horizon note revision using readbacks the operator is permitted to see. Reuse existing correlation and request identifiers if they carry that chain. Keep diagnostic results free of source text and credentials. Expand capture size, quota and retention commitments only against observations and the source owner's rules.

## Key decisions and staging

Carry forward product ownership, explicit selection precedence, immutable captured observations, destination-side authority, and restart recovery. The recommended first slice keeps the observation under Workbench's permissions and retention. Desk exposes a recoverable reference to it. When authorized access or availability changes, the note can retain its historical association while the capture is withheld or unavailable. Creating a second durable copy would require its own access and retention policy.

After owner alignment, EGM Draft can specify the sequence for the four slices. It should define the intended record shape, old-reader and rollback behavior, and an authorized reconciliation path for uncertain commits. An unlinked legacy note keeps its existing meaning. The [Goldfish review](goldfish-review.md) records the critique and how it changed this brief.

| Question the experiment answers | Evidence required | Failure disposition |
| --- | --- | --- |
| Can Workbench serve the exact original capture? | The same owned annotation resolves after restart to the expected retained text or bytes, under the authorized source read. See the ledger’s browser capture and artifact rows. | Diagnose the source read, locator, capture payload, or access rule with the Workbench owner. A URL plus a similar live match fails. |
| Can Desk write and recover the association? | The normal note operation binds the named case and note, with the existing source owner key and pinned observation recoverable from the saved revision. See the ledger’s case transfer, authoring and authority rows. | Diagnose the destination capability or revision field with the Horizon owner. An unauthorized, duplicate or wrong-target effect stops the proof. |
| Can the operator understand and recover an interrupted handoff? | An allowed operator can distinguish refusal, unavailable read, completed write, and uncertain write from scoped status and owner readbacks. Readback or deduplication prevents a repeated revision. See the ledger’s restart and proposal rows. | A missing acknowledgment remains uncertain. Reconciliation precedes retry. An unclassified failure does not justify a shared contract. |
| Is the existing-record handoff sufficient? | All of the above hold on aligned builds, and the paired baseline shows less context reconstruction and manual transfer. | A local install failure or one missing owner seam cannot justify B. Compare bounded owner extensions before considering shared semantics needed in multiple situations. |

## Evaluation

The source audit identifies the current control path. Record or inspect the passage in Workbench, manually transfer the needed text and citation into a Horizon note, and return through Workbench using the owner context a person retained. Desk can also show separate source-library citations. Neither product exposes a verified case-note round trip in the audited source. Timing and user effort are still to be measured. Use the existing workflow as the control. Compare paired runs with the same source, case, starting state and access before measuring the proposal. Exercise repeat runs, restart, source change, duplicate text, known-good selections, denied users, and supported dependency combinations. Record timing and outcome separately for exact live reattachment, pinned recovery, and unresolved recovery.

| Measure | Observation |
| --- | --- |
| Context reconstruction and manual transfer | Count searches, navigation steps, reopened context, copy and paste operations, intermediate files, and repeated field entry. Separate deliberate edits from transfer overhead. |
| Discovery to usable artifact | Measure elapsed time from the passage becoming the user's target to a usable Desk artifact with a recoverable source link after reload. |
| Return to evidence | Measure from opening the authored occurrence to seeing the correct live passage or the exact retained capture with its condition stated. Count unresolved returns separately. |
| Referent accuracy | Count correct source and destination pairs, explicit asks for correction, and silent wrong targets against a known selection oracle. Include conflicts between hover and selection. |
| Provenance and history | Compare owner ID, selector, pinned version or digest, and capture provenance after replay, source change and document revision. Compare historical bytes and lineage. |
| Authority and recovery | Observe the authoritative stores after denied and uncertain operations, case switches, restarts, repeats, and retries. Check that proposals require adoption and duplicate submissions produce one intended effect. |
| Maintenance burden | Record changed packages and interfaces, additional version coupling, migration obligations, duplicate reducers and resolution logic, and any additional always-running component. |

Compare the handoff against both manual transfer and an existing owner deep link if the latter actually reaches the same capture. Pair timing and outcome checks on the same source, destination and access. The first slice earns expansion only if it reduces manual transfer and context reconstruction, adds no silent wrong targets or unauthorized effects in the reviewed matrix, and meets restart and historical readback. Preregister the fixture matrix, measurement windows, repeats, change cases, and known-answer checks. Record remaining availability and maintenance costs. A passing component test is evidence for its boundary. Use independent evidence where the governing operation requires settlement.

## Subsequent experience review

The approval above records the original scope and custody. The later [EGM Review revision](design_draft.md) proposes a work-centered Desk, an elastic composer and inspectable authored connections. It keeps the first source-to-note proof narrowly scoped. New experience choices and implications for later slices are recorded in the [review](consolidated_review_report.md) and [next decision frontier](grill-me.md#frontier-for-the-next-grill-me).
