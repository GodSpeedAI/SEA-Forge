# Stage 8 — Intermediate Zoom Out

Lines 1–461, with initial zoom-out, comprehension and critic reports. Reviewers used fresh conversation contexts.

## Intermediate zoom-out

# Stage 8 — Intermediate Zoom Out (REVIEW)

## Assessment

The root problem and intended outcome are clear: Workbench's current workspace-level proof does not establish which approved Task criterion a measurement satisfies, and local status paths can imply authority they do not have. The design's first slice directly addresses this with an approved criterion, execution-bound evidence qualification, SEA-Forge settlement, and both settled and visibly unsettled Workbench journeys (design.md:9–23, 127–155, 430–437). Its ownership model also reuses existing Task, admission, observation, settlement, inspector, and capability seams (design.md:96–111). The conceptual design is therefore appropriately grounded and not a case for a new product or authority.

## Findings

### Major — Later-slice implementation inventory overcommits detail and breadth

**Affected scope:** design.md:282–420, especially source baselines at 304–314 and target-file inventories thereafter.

**Simplicity rationale:** The design already stages the Workbench slice, Horizon follow-on, and experiment/promotion/export work (design.md:282–302, 448–459). The subsequent cross-repository tables specify dozens of exact files, edits, tests, versions, and sequencing across repositories with explicitly mixed or branch-only baselines. This is a plan-level commitment beyond what is needed to define architecture or first-slice acceptance, and risks making later work stale before those baselines are qualified. This substantially repeats the Stage 5 Zoom Out finding; the earlier proposed resolution remains apt.

**Resolution:** Keep first-slice files and checks only where they are needed to prove the two Workbench outcomes and governed lookup. Keep later responsibility seams and milestone outcomes here, but put later per-file/test inventories into milestone plans after their source baselines are selected and checked. This does not reduce the approved end-state scope.

### Major — Essential qualification and rollout checks need explicit release consequences

**Affected scope:** design.md:47–54, 128–135, 282–302, 304–314, 430–459.

**Simplicity rationale:** The design correctly identifies bubblewrap qualification as a gate to the settled journey and the implementation sequence is staged. However, several checks are still framed as open implementation checks or later checks without a compact map from passing/failing result to the slice/release that may proceed. This is especially consequential for effective containment (design.md:149–155, 459), adjacent-version support and mixed-version readers (design.md:185, 201, 440, 446), and the experiment qualification needed before capability promotion (design.md:209–215, 443). Stage 7's structural review independently identified this as a Major release-boundary issue. Clarifying the gates is a small governance improvement; adding more technical machinery would not help.

**Resolution:** For each staged increment, name the minimum pass evidence, the paths held open if it fails, and the owner/decision needed to proceed. Explicitly keep the settled first-slice claim blocked if the exact backend showing does not qualify; the design already states this fallback. Keep experiment promotion and Horizon rollout gated on their own evidence rather than implying the first slice establishes them.

### Nit — First-slice surface scope could be stated once

**Affected scope:** design.md:181–195, 282–293.

**Simplicity rationale:** The first “why?” journey clearly calls for Conversation, a pinned evidence selection, governed lookup, and the existing inspector (design.md:189). Nearby prose introduces a shared two-pane host, Flow/Viewer, expanded composition affordances, and future arrangements (design.md:191–193). The staged table defers much of this, but a reader could still mistake the broader substrate for a first-slice prerequisite. This repeats the Stage 5 Nit and the comprehension report's scope-label finding.

**Resolution:** Add one first-slice boundary sentence naming the required Conversation interaction and existing inspector, and identify pane arrangements and expanded composer affordances as later unless an approved journey requires them.

## Essential vs. scope drift

Essential to the approved outcome: criterion identity and operator approval; pre-effect admission binding; exact execution/measurement and producer qualification; an execution-bound containment showing; a criterion-scoped SEA-Forge settlement; visible unsettled reasons; human disposition kept separate; governed read-only “why?”; preservation of history; and a real supported-backend demonstration (design.md:127–179, 189, 430–440, 459). These enforce the kernel's core rule that consequential effects are authorized and settled from qualified evidence.

The shared reference/surface contract and operator-owned focus are approved cross-product directions, but only the minimal pinned reference and trusted read needed by the Workbench slice are first-slice essentials (design.md:181–195; Q8–Q13 mapping at 453). Keeper-backed Horizon, migration of its live writers, repeatable comparison machinery, capability promotion, uncertainty reporting, and CEP export are approved later outcomes, not scope drift as end-state commitments (design.md:197–215, 282–302, 442–459). They become scope drift if pulled into first-slice acceptance or implemented before their stage gates. The pane host, Freeform/library selection, broad renderer substrate beyond required representations, and exhaustive later repository file/test inventory are the clearest candidates to defer or move to milestone plans (design.md:191–193, 316–420).

## Priority gates and blockers

1. **First-slice blocker:** Qualify the nominated Linux bubblewrap boundary for the exact verifier execution, including the containment facts and limits required by SLP G9. If it fails, show the unsettled journey; do not claim the settled journey or silently add a second backend (design.md:149–155, 459; Stage 5 Zoom Out finding and Stage 7 critic review).
2. **First-slice blocker:** Demonstrate the full frozen-criterion → admission → attempt/material → observation/showing → SEA-Forge settlement linkage through restart/replay, then exercise both outcome journeys and governed inspection (design.md:127–167, 430–439). A schema/unit pass cannot substitute for the actual containment demonstration (design.md:446; Stage 7 critic).
3. **Rollout gate:** Define the version compatibility and cutoff/recovery pass criteria before retiring any legacy writer or enabling adjacent-version rollout. Preserve readable history and prove safe continuation under current admission (design.md:185, 200–203, 440, 446; Stage 7 structural review).
4. **Later-stage gate:** Qualify Horizon's keeper/assignment path before its second slice; qualify comparison validity, declared independent units, and denominator/uncertainty rules before capability promotion. Neither is a first-slice blocker unless the implementation expands its scope (design.md:197–215, 442–443, 455).
5. **Later export gate:** Validate read-only exports against existing CEP profiles and preserve source links/limitations; defer any public invocation surface until a named consumer establishes it (design.md:444, 459).

## Prior findings and reuse

The earlier Zoom Out review's Main finding (Stage 5) is reaffirmed: exact file/test plans for later slices should move to baseline-specific plans. Its surface-boundary Nit is also reaffirmed. The comprehension report's Stage 6 Major on qualification evidence is materially addressed by the design's detailed SLP G9/backend requirements, but should remain an explicit pass/fail first-slice gate. Its terminology and identity hierarchy findings, along with the Stage 7 structural identity finding, concern clarity and contract precision rather than YAGNI; retain them for resolution. The Stage 7 release-gate finding is reaffirmed above. The critic's render-read bound Nit is a measurable non-functional requirement to settle from first-slice evidence; avoid inventing a premature universal ceiling absent observed payload/latency data.

Reuse review: the prior codebase-grounded Zoom Out review found no defensible equivalent projection implementation and found the design generally reuses existing owners and seams (Task store, SEA-Forge settlement, RealityTrace, Cognate reference/UI, Horizon keeper, existing CEP profiles). I found no basis in the supplied artifact/prior evidence to recommend a parallel service or authority. Keep projection logic at existing ownership seams and validate reuse against the selected implementation baselines when each milestone plan is written.

