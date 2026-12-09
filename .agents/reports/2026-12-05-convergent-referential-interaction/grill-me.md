# Grill Me decision record

**Date** 2026-12-05  
**Status** Original approvals retained. Both experience rounds approved. The decision frontier is closed for this design scope.

The [approved EGM draft](design_draft.md) sets the architecture and the four implementation slices. This record tracks the approved choices that affect user behavior, disclosure, and evidence acceptance. The core first-slice owner boundary remains in force. Workbench owns the retained capture and its access. Horizon owns the authored note and checks the destination write. The joined runtime proof and versioned specification review remain separate gates.

## Decision tree

| Decision | Prerequisite | Status and contingent branches |
| --- | --- | --- |
| First-slice source and destination custody | Approved concepts and detailed plan | Settled. One Workbench-held capture and one Horizon-owned note revision, with a scoped capture read and atomic destination effect. |
| Q1. What saved authoring renders when a source changes | Working placement and authored revision already have separate owners and state | Approved. Saved content keeps a pin. Live following is an explicit working-view mode. The live-embed branch is closed for this design. |
| Q2. Retention for a source that a settlement explicitly requires | Evidence and source capture are distinct; Workbench custody for ordinary notes is settled | Approved. The governing evidence policy supplies the review period and authorized owner. Missing retention or authorization leaves the required evidence unresolved. |
| Q3. Consent and recipient for AI explanation and comparison | Operator read access and provider routing are separate | Approved. The explicit action applies to the shown excerpts and permitted recipient. A change of recipient requires a new preview and confirmation under the disclosure policy. |

## Round 1

### Q1. Live content in saved documents

**Question.** Should saved authored documents show pinned source content, with live following clearly marked in working views and ordinary links opening the current source?

**Decision.** Approved. Keep the exact note revision and source observation available under their owner read rules. A live link can navigate to a current source. An older document's displayed source content still has the original pinned identity. Users who want a new excerpt need to deliberately refresh or repin it.

**Source finding.** Horizon's existing `NoteLink` is a navigation pair. Its note renderer opens links as actions and its history reads authored revisions. It has no live inline source expansion. The draft adds explicit working projections and pinned authored blocks. This decision sets the default for saved, unsettled documents as well as settled references. Horizon `src/domain/note.ts:11–15`, `src/ui/desk/NoteEditor.tsx:15–57,154–166`, `src/capabilities/notes.ts:191–200`.

### Q2. Required settlement evidence

**Question.** When the governing operation explicitly requires a Workbench capture as evidence, should settlement wait for verified retention under the applicable evidence policy?

**Decision.** Approved. An authorized source or evidence owner must be able to preserve and reopen the required observation for the applicable review period. Use the existing owner path and avoid a second copy when it already meets the rule. If approved retention cannot be established, the required evidence stays unresolved. Ownership and access rules for ordinary Desk notes stay unchanged. This can add retention obligations or leave a decision pending when retention is unavailable.

**Source finding.** Horizon preserves evidence and settlement as distinct types. SEA Forge's settlement declarations preserve evidence references. RealityTrace can verify the settlement envelope and correlation. Those mechanisms establish the historical decision record without guaranteeing availability or current authorization for each referenced payload. Horizon `.agents/specs/horizon.agent.spec.yaml:170–172,200–202,551–563,595–600,658–663`. SEA Forge `crates/sea-forge-settlement/src/declaration.rs:224–274`. RealityTrace `sxr-core/src/proof_ingest.rs:745–829`.

### Q3. Consent to send selected content to an AI model

**Question.** Should an explicit Explain or Compare action authorize sending the shown excerpts to the named, already permitted model provider, with fresh confirmation if the recipient changes?

**Decision.** Approved. Show the selected content scope and recipient at the action. Check existing disclosure policy and bind the request to that provider. Where policy permits a new recipient, confirmation follows a new preview. If the provider identity or permission is unknown, show the action as unavailable for that input. The operator gets one click on an established route, with an extra step when routing changes.

**Source finding.** Workbench currently distinguishes Record only from Send to conversation. Send inserts bounded annotation data into the active conversation. Provider activation is a separate configuration decision, and the existing page-data label has no per-send disclosure implications. The new Explain and Compare interactions need the explicit recipient rule. Workbench `src/ui/browser/BrowserPanel.tsx:185–212,368–374`, `src/browser/annotationMessage.ts:20–34`, `src/ui/App.tsx:5181–5187,6221–6228`, `src/capabilities/providerSwitch.ts:21–34`.


## Outcome

The owner approved all three Round 1 recommendations. Their dependent behavior is now defined by the authorized evidence period, the source and destination owners' existing access decisions, and the verified model route. An unavailable or unsupported dependency leaves the applicable operation unresolved or unavailable. There is no remaining owner choice in this design round. The [design](design_draft.md) carries the three decisions through to acceptance checks. Specification approval and runtime verification remain delivery gates.

## Frontier for the next Grill Me

The Round 1 approvals apply to the original design. The questions below concern new choices in the [EGM Review revision](design_draft.md). The original frontier is preserved below. [Experience round 1](#experience-round-1) records the answers and [round 2](#experience-round-2) records the follow-up approvals. The first-slice approval and Workbench custody stay in force. Any normative amendment still needs separate owner review.

| Branch | When to ask | Recommended answer and trade-off |
| --- | --- | --- |
| **Capture grant lifecycle.** What expiry and enrollment does the operator expect for the approved narrow Workbench read path, and how should a revocation during an authorized save appear? | Ready. This affects the first-slice connection setup and recovery without reopening source custody. | Use a revocable, expiring grant issued by the paired Workbench operator to the configured Desk connection with visible renewal. An already verified read may be followed by a committed association. Recheck the source on reopen and show a redacted slot after revocation. This preserves the note without distributed revocation or joint write coordination. Establish expiry and deployment defaults with the existing session owner. |
| **Case resume scope.** Which parts of the working experience follow the operator between devices? | Ready. Affects ownership, privacy and the restoration promise. | Persist the case arrangement and authored notes at Horizon. Keep pane layout, exact camera and unsaved draft local and scoped to the paired operator/client. Restore what is safely available. Cross-device exact continuity would require synchronized private draft and device-conflict behavior. |
| **Composer pin behavior.** What should pinning promise where the viewport is tight? | Ready. Normal overlay and explicit maximize/restore are reversible defaults. | Overlay by default. Let a deliberate pin reserve space on wide layouts. Prefer a restored overlay or temporary full view on narrow devices. This maintains working continuity at the cost of different pin presentation when room is limited. |
| **First current-source connection.** Which endpoint can reasonably stay current, and who can mark a relationship materially affected or contradicted? | Ready for principle. Specific owner/version and field mappings depend on the focused S3b proof. | Start fixed. Where the owner exposes exact current lineage and a reviewed unit, allow an explicit **Follow changes** choice. Browser excerpts compare to a user-selected later capture until an exact live resolver earns admission. Material effect comes from a supported rule or named human assessment. A semantic model's suggestion stays feedback. This accepts more review work in exchange for trustworthy attribution. |
| **Agent participation and spend.** May the product do more than local suggestions and explicit **Ask** or **Check connection**? | Ready for product intent. Automatic dispatch depends on a separately approved replacement or extension to Round 1 Q3. | Enable local deterministic cues and recipient-bound explicit asks first. If standing consent is desired, specify recipient, exact data and case scope, revocation, session lifetime, budget, and recipient-drift behavior before enabling it. This keeps automation modest and disclosure legible. |
| **Retention of a connection's reviewed basis after removal or source loss.** Is the user's main need to resume the current workspace, or to recover past assessments as author records? | Depends on connection ownership and the fixed/current decision. May involve retention or sharing policy. | Keep the present user-authored connection, its latest reviewed basis, and owner references. Keep historical note versions and independently governed evidence under their current owners. If real work requires audit of earlier connection reviews after removal, prove the need and use existing scoped audit/revision facilities. This avoids obliging users to interpret ordinary arrangement as permanent evidence. |
| **Persistent model feedback.** Where may a source-bearing result be reopened without a new disclosure? | Depends on participation choice and verified conversation storage/read/replay scope checks. | Start with the scoped run and existing conversation entry, keeping protected result bodies out of generic rehydration and replay. Retain durable reopening only when the owner can enforce the bound audience and separate subsequent provider sends. This can limit convenience until safe recovery is proven. |

Choose the supported renderer and initial pane defaults at verification using existing content and keyboard tests. Advance a broader representation catalog, a persistent cross-device draft, or automatic change comparison only when the corresponding real dependency is established. The next session should answer the ready branches together and then recompute the dependent frontier.


## Experience round 1

The owner accepted all five recommendations.

| Decision | Approved behavior |
| --- | --- |
| E1 · Workbench capture grant | The paired Workbench operator grants revocable, expiring capture-only access to the configured Desk connection. Renewal is explicit. If Workbench verified access before revocation and Desk is already completing an authorized note write, the association may commit. On reopen, recheck access and show a redacted **Source unavailable** entry when necessary. |
| E2 · Case resume | Under the same paired operator and case scope, arrangement and saved notes follow the operator. Pane size and visibility, exact scroll or canvas position, and unsaved drafts stay on the device. Revalidate access before restoring material. |
| E3 · Composer pin | Use an overlay by default. An explicit pin reserves room on wide layouts. On narrow layouts, offer a dismissible overlay or temporary expanded view, with restoration of the work position and focus. |
| E4 · Connections and change | Fix the reviewed basis by default. Offer **Follow changes** only with an owner-backed identity for the same relevant unit. For a browser passage, compare a later capture selected by the person until live identity is proven. A supported rule or an explicit, attributed human assessment can establish contradiction for that scope. Model feedback remains advisory. |
| E5 · Agent participation and spend | Show local deterministic cues. Only a deliberate **Ask** or **Check connection** sends the shown scope to an eligible, named recipient under the original disclosure rule. Background model dispatch and standing consent are outside this design. |

## Experience round 2

| Decision | Prerequisite | Approved behavior and trade-off |
| --- | --- | --- |
| E6 · Reviewed connection history | E2 and E4 approved. | Keep the present connection and its last reviewed basis. Remove the connection from the workspace when asked, and omit a separate history of prior reviews in the initial feature. Preserve the existing history of authored notes and required evidence. A removed connection cannot be recovered through a workspace audit view. |
| E7 · Reopening protected model feedback | E5 approved. Current session replay brings prior user and assistant text into model context. | Show source-bearing feedback in the scoped interaction. Keep only a safe activity marker in ordinary conversation history. Keep protected bodies out of generic history and later prompt replay. Defer persistent result reopening until the owner can enforce the intended audience independently of any model send. If current routing cannot isolate the result through dispatch and readback, leave the protected action unavailable. |
| E8 · Default capture grant duration | E1 approved. Workbench's existing connection session has a 90-day default and maximum. | Reuse a 90-day default and maximum for the capture-only grant, subject to a shorter owner policy or operator choice. Show expiry at enrollment and renew explicitly. This reduces repeat setup while retaining a longer access window than a short-lived default. |

**Source findings.** Workbench's current connection creates an identity session with a default and maximum of 90 days and displays expiry. Its underlying store supports expiry and revocation. Rerunning Connect issues a fresh session. An independently scoped capture credential and an explicit renewal experience are proposed. Workbench `src/capabilities/connectHorizon.ts:13–15,35–66`, `src/auth/identity.ts:137–200`, `src/ui/ConnectHorizon.tsx:24–36`.

Workbench session history selects whole-session runs and carries completed user and assistant content into replay. Its optional event IDs serve UI navigation. A protected result cannot be admitted to generic history on the strength of an event ID alone. Workbench `src/capabilities/sessionHistory.ts:17–23,30–69`. These facts do not establish an isolated result path from Desk.


The owner accepted all three recommendations. No material owner choice remains open within this design scope. The normative amendment, plan rebind, and actual proof of the owner and runtime boundaries remain separate gates. A product extension beyond this scope needs its own decision and evidence.
