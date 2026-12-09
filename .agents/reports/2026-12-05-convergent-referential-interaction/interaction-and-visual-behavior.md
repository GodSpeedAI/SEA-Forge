# Desk interaction and visual behavior

**Status** Proposed behavior for review. The owner approved case/device restore, composer pin behavior, connection review, explicit agent requests, protected feedback handling, and capture grant lifetime. The implementation baseline is in the [reuse ledger](reuse-and-convergence-ledger.md). The [journeys](experience-journeys.md) illustrate this behavior continuously.

## One Desk

Keep the existing Desk shell, theme, typography system, spacing scale, note presentation, and established decision and provenance surfaces. Direct attention to the working area by minimizing persistent controls and giving the three regions clear entry points. Keep the high-contrast focus treatment and the existing restrained material surfaces. Keep the active case and a concise needs-attention cue in the header. Move incidental setup and provider health status into the relevant interaction or settings. Preserve visible effect, availability, and outcome on the item they apply to. Use verbs a person recognizes from the work, such as **Add to work**, **Open details**, **Keep original**, and **Review changes**. The labels below are candidates to test in context.

```text
┌─ Available material ────┬─ Case and working area ─────────────┬─ Details ───────────────┐
│ Find in case             │  [Table] ── supports • Review ──┐  │ Connection / source    │
│ Case, notes, sources     │            [Working note] ◀─────┘  │ Basis and current      │
│ Add to work              │  [Composed document]              │ Open original · Compare│
│                          │                                   │                        │
│                          │  [Write…  Find  Ask  Hand off]     │                        │
└──────────────────────────┴───────────────────────────────────┴────────────────────────┘
```

Selecting something to inspect can open details without replacing the active work item. A view that belongs to a note or artifact remains scoped to that owner. Opening a web source can use Workbench or an approved opener. A note opens the existing editor, and a connection shows its endpoints and comparison. Show actions the current viewer actually supports. For multiple selected items show a compact selection and permitted comparison actions only where useful.

On a wide viewport use resizable left and right regions with explicit collapse and restore. On a medium viewport keep the work area stable and prefer a single temporary side pane at a time. On a narrow viewport use a named detail view with **Back to work**, restoring the work position and invocation focus. Keep the composer reachable with a physical keyboard and when the virtual keyboard opens. Validate breakpoints from content and task completion. Keep the saved arrangement with the case under the same operator scope. Pane sizes, collapse, composer pin and height use device-local preferences where possible. Persist role-safe restore hints, then revalidate access before displaying the referenced material. Restore a removed selection as unavailable or clear it visibly. An explicit navigation replaces an earlier inspection request and stale responses cannot take over the new viewer.

## Intent in small steps

| Person does | Desk response | Commit point |
| --- | --- | --- |
| Points, browses, or keyboards to an item | Local highlighting, ordinary focus movement, optional local affordance discovery. | None. At most local UI state. |
| Selects one or more items | Shows what an action will use in source order or the explicit selection order. Distinguishes work selection from detail target. | None. Explicit selection wins over inferred focus. When ambiguous or stale, show the affected target and ask for correction. |
| Opens details or changes a view | Opens the available reader or editor for this item. A representation can expose a subset of the owner's fields. | At most a saved view preference or placement if the user selects that behavior. |
| Drags, uses **Add to work**, or uses keyboard placement | Preview locally, commit the drop or move, and preserve the owning record. | Placement commit uses existing case-scoped storage and preconditions. |
| Captures, writes, inserts, or connects | Show or preserve the chosen source, destination, draft text, or endpoint order. | Capture commits at its source owner. Explicit note save commits a revision. A connection commits a user-authored label and basis in Desk. |
| Chooses **Find**, **Ask**, or **Hand off** | Find stays in the available material context. Ask shows target scope and eligible recipient. Hand off invokes the existing proposal and work entry point with typed inputs. | Query, model dispatch, and adopted effects follow their own established paths. Check recipient before each dispatch. |
| Opens a proposal or reviews a source change | Show a concise before/current comparison and available choices. | Author edits or adopts explicitly. A consequential action uses the existing authority and confirmation path. |

An inferred target is usable only for a uniquely resolved, permitted read. A stale explicit target stays stale until the user corrects it. Viewer position, current work item, keyboard focus, selected sources, and the proposed operation have separate lifetimes. Carry the minimum explicit target and revision into an action so subsequent attention cannot change its meaning.

| Event | Work and operation context | Details and keyboard focus |
| --- | --- | --- |
| Select A in work, then add B to the selection | A stays the active placement. The action selection is A then B, unless the operation explicitly defines another order. | A selection can leave the current details open. **Open details** explicitly names the item to show. |
| Inspect source C from available material | Preserve the active work and operation selection A and B. **Ask about this** in C's details names C explicitly for that action. | Open C. Keep focus on the invoking control unless the person asks to enter Details. **Back to work** restores the prior work focus. |
| Add D using **Add to work** or drop | Create or update the placement explicitly. Keep A and B selected while adding D. Select D separately if desired. | Keep C open. Provide a short placement acknowledgment and a way to locate D. |
| An item is removed or permission is lost | Mark the affected selection invalid and require correction before dispatch or save. Keep unaffected targets selected. | Clear a protected body. Show the safe unavailable state in the same region with return focus. |
| Switch case or cancel a preview | Cancel the pending binding or restore only the draft and arrangement permitted for that case. Reopening a preview resolves its target again. | Keep or clear detail hints per case. Ignore responses from the superseded case or request. |

One keyboard cursor remains active in the UI. Selection, detail display and draft are state that can outlive it. References inside a proposal retain the exact previewed scope until the person explicitly revises the proposal.

## Composer and conversation

The composer is compact at rest, at the bottom of the work area. Focused expands upward over the work area and reveals recent rows, panels, and questions from the existing conversation. Expanded uses the available work-area height for review and offers a labeled restore. Manual resize has a keyboard-adjustable control and bounded size. Remember the prior nonmaximized height. Clicking outside or pressing Escape first dismisses a temporary subcontrol, then restores an unpinned composer from its transient state and returns focus. Keep unsent text. A pinned composer stays available and can reserve space explicitly, while work pan, selection, and position stay stable. Use an overlay by default. An explicit pin reserves space on wide layouts. Use a dismissible overlay or temporary expanded view on narrow layouts, with the work position and focus restored on close. Provide sufficient scroll padding and an explicit way to reveal covered working content.

Make the intended action visible before submission. **Write** opens the existing note editor at the current case while the composer draft stays available. The editor owns its own prose and uses **Save note** and native newline behavior. The composer owns its unsubmitted text for **Find**, **Ask** or **Hand off**. Each action has its own named submit control, with the target previewed where it matters. Preserve that draft and the independent note draft when opening or leaving the composer. Keep unsent text local to the active paired operator and case where recovery can be supported safely. Discard explicitly and warn on leaving a dirty note when recovery is unavailable. A case switch never retargets a dirty note or conversation draft. Any existing note-only command must keep its effect as a note save with no model dispatch. In Workbench, **Record only** continues to record the capture without an agent message. A new note started from existing composer text uses an explicit visible transfer to the note editor. Keyboard shortcuts have visible equivalents and respect OS, browser and assistive-technology bindings.

Use one conversation projection and renderer. When past rows have scrolled out of view, show a subtle unread count or a **New activity** affordance at a stable location. Preserve the current scroll anchor and keyboard focus. Deliberately choosing the unread affordance may scroll to its first event. While actively following the latest response, stream into that surface without moving focus and stop following on manual scroll. Collapse while keeping the draft and the last conversation row in view. Show source-bearing feedback in the active scoped interaction. Once it closes, ordinary conversation history can show that the check occurred. The full feedback cannot be reopened from that history. A reload goes to the case, with recoverable conversation position when still available.

Consider a navigator only after long-session tests show repeated searching or loss of place. Prefer a compact outline for authored turns, handoffs, questions and proposals with jump landmarks, active section, and readable accessible names. It shares existing row IDs and keeps the current anchor when opened. Search or existing chronological navigation remains the control. Compare time and successful target recovery before adding a minimap-style treatment.

## Free and Flow

Free arranges work items spatially. Flow organizes a composed document and can sit beside material in Free. An active view can expose either or both. A spatial item or an authored block may show another supported representation, for example a trusted table block in an ordered document. Choose from existing closed rendering blocks and supported owner representations. Start with note, retained excerpt, and a structured table, and add graphs, timelines, schedules and images only when their owner provides a bounded renderer and an acceptance journey earns them. Start with one bounded embedded owner view. If a supported renderer would reenter the same item or cannot load, show a compact link. A broader nesting policy needs evidence from a real composed document. Keep stable identities and data access on existing records. Saved authored representations that carry source content resolve against their pinned versions. A change of view alone preserves the work and never replaces or re-authors source content.

Record original text as a native note and use the normal editor to develop it. Distinguish showing an existing table, inserting an authored reference, and writing a paraphrase with lineage through explicit actions and plain feedback. A flow-order edit that changes the authored document is a note revision. Reordering a spatial or list view that leaves the document unchanged is placement.

## Retained source and current navigation

The retained observation and current navigation have independent outcomes. From the note, **Open original** asks the source owner for the exact retained observation. **Open current page** navigates to the live source. When a current anchor is requested, verify it against the recorded scope and report missing or multiple plausible matches explicitly. The first proof may stop at current page navigation and honest unresolved anchor status.

| Original | Current | What the person sees |
| --- | --- | --- |
| Readable | Same unit or reliably changed unit | Original with capture time. Current comparison with a scoped difference when supported. |
| Readable | Unavailable, no match, or ambiguous match | Original remains inspectable. Open the page if permitted, or reselect explicitly. |
| Unavailable, expired or denied | Current material independently readable | Show that the original cannot be reopened. Current content has its own scope and cannot replace the original. |
| Unavailable, expired or denied | Current unavailable or unresolved | Keep the authored text and safe reference state. Offer a retry or explicit recapture through the owner where appropriate. |

An expired selection offers **Select again** in Workbench. An over-limit selection explains what is supported. Enrollment shows the capture grant expiry. It defaults to 90 days, capped at 90 days and shortened by applicable policy or operator choice. An expired or missing grant offers **Reconnect Workbench** while preserving the note draft. Renewal is explicit. If the destination changes or its revision is stale, show the original target and let the user choose and confirm again. While a result is uncertain show **Check save** using the original request. Keep both text and destination for safe retry. Offer ordinary note writing if the linked handoff cannot proceed, with a clear indication that the resulting note will have no source association unless the user later adds one.

A note creates a new source association only when a person deliberately adopts a new observation into a saved revision. A connection adopts a new basis only on its own explicit review action. Access revalidation can hide protected body and preview data without silently removing the reference.

## Connections and review

A thin, visually subordinate line with a reachable label is enough to express a connection. Show ordered endpoints and a free-text label. Provide **Connect…** from a keyboard-operable item menu as an alternative to dragging an arrow, a predictable cancel, and a reachable list of visible connections when lines overlap. Save only on a deliberate action. Unfinished links, proximity, pan, and sizing remain local. Display the label and a short readable condition or icon with text alternative. Use the current theme's unobtrusive accent for routine state and neutral treatment for **Unable to compare**. Test an amber review cue and reserve red for an explicitly established contradiction. Preserve contrast and readable information in monochrome. Compress visual badges to conditions on the work the user actually needs to reconsider.

For a saved connection, retain the two owner-qualified endpoints, their original reviewed versions or observations, the exact unit reviewed if available, and the operator's reviewed label. The viewer compares only those resolvable owner-backed units. A version change can be a reason to check. A trustworthy same-unit comparison can establish equal content or equality of the referenced value. It does not establish the larger claim. If the current version is ambiguous, a pinned source has expired, or access is unavailable, show only what is currently authorized and indicate the limits.

| What Desk can establish | What people see or can do |
| --- | --- |
| Same reviewed version or proven equality for the complete reviewed scope under current access | **No relevant change**. The basis and its review date are inspectable. |
| Current owner version changed and the relevant unit has not been successfully compared | **Review changes**. Show the comparison path or manual investigation. |
| A known unit changed, but the implications require judgment | **May be affected** in details. Keep any interpretation advisory in details until a named rule or a reviewed human assessment supports it. |
| A supported deterministic consistency check establishes a contradiction for that scope, or a human reviews and records one | **Contradiction** with its basis, actor or rule, and exact changed input. A model suggestion remains labeled feedback. |
| Cannot read an endpoint, compare the exact scoped unit, or establish a unique current observation | **Unable to compare** or **Unavailable** with a safe reason where allowed. Keep the original basis and offer an authorized recovery action. |

Display fewer states on the line than in details. Start with **No relevant change**, **Review changes**, and **Unable to compare**. Use the same three labels in the details summary. An extended status needs the same two resolved endpoint identities and exact input versions, the compared scope, and an attributable rule and evidence result or an explicit human assessment. The person with permission to edit the connection makes that assessment deliberately. Display a human conclusion as their assessment with its recorded basis. Reserve an unqualified contradiction label for the supported deterministic check. Add these states only after that oracle and workflow pass the same positive and negative fixtures. There is no numeric severity. A connection to historical material stays tied to that observation. A connection deliberately set to follow current material compares the latest authorized observation against the last reviewed basis. Refresh preserves that basis. Details shows original/current, permissible changed excerpts, the affected scope, and the chosen next step. Keep the saved label when the person acknowledges a changed basis without revising wording. Removing a connection removes its label and current reviewed basis from the workspace. The workspace does not keep a separate browsable review history. Endpoint and evidence history remain available under their owners’ rules. An authorized request in the composer can use the same selected endpoints as context.

For example, a user connects a review schedule to the note “We have enough time to review the draft.” Reformatting the schedule leaves the reviewed value of three available days intact. If the same readable schedule unit shows one day, the pill says **Review changes** and Details shows three beside one. A known minimum can be evaluated only when it is an explicit and supported rule for that unit. Otherwise Desk shows the change and the user decides whether their wording still holds. This is a later comparison example. Initial connection proof can use a note revision or an already supported structured value.

Use the same owner-specific read-and-compare pattern for a document's source reference and a supported table comparison where identity, reviewed scope, and version semantics match. Schedule dependencies remain with the schedule owner. They can adopt change inspection only when the owner exposes the required versions and rules.

## Calm and accessible by default

Use semantic regions and headings, a skip path to the work area, visible focus, labeled resize and restore controls, and equivalents for drag, connect and pointer-only actions. Inspect focus order across panes at wide and narrow sizes and at 200% and 400% zoom. Announce save or failure through concise status regions. Keep background updates polite, and foreground only failures of an interaction the person initiated. Honor reduced motion. Distinguish loading, empty work, filtered-out results, unavailable sources, and denied requests. Keep layout and placeholder dimensions stable. Retain the original text and target on retry, establish the prior outcome before resubmitting, and give a route back to the active work item.
