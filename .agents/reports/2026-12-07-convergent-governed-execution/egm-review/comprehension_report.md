## What this proposes

The design makes Workbench Task the shared unit for approved intent, execution, and review, while SEA-Forge owns consequential authority and settlement and RealityTrace supplies observations. Its first delivery is an end-to-end Workbench path that demonstrates both a qualified settled result and an explicitly unsettled result when the verifier lacks execution-bound containment evidence, with a governed “why?” lookup and inspectable provenance. Later deliveries reuse that record in Horizon, add repeatable comparisons and capability promotion, and export records through existing CEP profiles. Across the work, historical records remain readable and human acceptance stays distinct from evidence settlement.

## How the existing system works, per this document

The document describes current Task acceptance, cognitive checks, operation settlement, and local product views as separate paths with different authority and status vocabularies. Workbench has a workspace-level proof command whose result can be reused for consequential operations, but it does not bind a measurement to a frozen Task criterion; agent-written passes can appear as criterion closure. SEA-Forge already has operation authority, invocation correlation, criterion/evidence settlement seams, and capability records; RealityTrace stores observations, while Cognate supplies runtime identity and shared UI infrastructure. Horizon has managed-case and local desk paths, and Workbench/Horizon have separate presentation formats; the proposal reuses these seams while retiring local verdict authority with replay and migration coverage.

## Findings

### 1. Essential system names and their roles are not consistently introduced

- **Severity:** Major
- **Affected Scope:** Overview and Ownership and reuse, lines 9–16 and 96–111
- **Discrepancy Description & Rationale:** SEA-Forge, RealityTrace, Cognate, Workbench, and Horizon carry the core responsibilities, but the document mostly names them without a short first-use description or a direct link to an orientation page. Later text explains some responsibilities, such as RealityTrace supplying observations and Cognate carrying run identity, but a new reader must assemble the component map across sections before understanding the overview. Give each system a concise first-use role and link to its component documentation. The linked recon documents help only if readers know which one explains each named system.

### 2. Several specialized terms have no in-document definition or documentation link

- **Severity:** Major
- **Affected Scope:** Goals, Contract/admission/settlement, Shared surfaces, lines 28–38, 127–156, 193–224
- **Discrepancy Description & Rationale:** The design relies on terms such as “pinned scoring instrument,” “execution-bound containment showing,” “producer standing,” “owner-qualified reference,” “semantic surface revision,” “SLP G9,” “Cognate,” and “RealityTrace.” Some are described functionally in the prose, but important boundaries remain unclear: for example, what “standing” qualifies, what an “owner” owns, and what evidence is a “showing.” SLP is expanded only as “Semantic Least Privilege” in a link label and G9 is left unexplained. Add short definitions at first use or link directly to the governing definition for each specialized contract term, especially the G9 qualification rule.

### 3. The central “settlement” and “criterion” vocabulary spans distinct scopes without a compact glossary

- **Severity:** Major
- **Affected Scope:** Overview, “Keep three scopes explicit,” and “Verify and settle,” lines 11–12, 137–145, 161–167
- **Discrepancy Description & Rationale:** The document distinguishes operation receipts, measurements of one criterion, and a SEA-Forge settlement of a declared outcome. It also uses “criterion,” “criterion determination,” “Task result,” “operation result,” “settlement,” and “disposition.” The scope paragraphs are useful, but the terms are not consistently defined as a simple mapping, making it difficult to tell whether “settlement” means operation-level or criterion/Task-level in passages that do not restate the scope. Include a small vocabulary or consistently qualify these terms (for example, operation receipt vs criterion settlement vs human disposition) at first use.

### 4. The first-slice boundary is easy to confuse with the document’s broader commitments

- **Severity:** Nit
- **Affected Scope:** Goals 4–7, Detailed Implementation Plan, lines 31–38 and 282–304
- **Discrepancy Description & Rationale:** The first slice is described as a single-criterion Workbench proof, while goals also describe Horizon reuse, experiments, capability promotion, historical replacement, and CEP export. The delivery order later clarifies these are follow-on increments, but the overview and goals do not mark which commitments are acceptance criteria for slice one versus end-state goals. A brief scope label on each goal or a pointer to the delivery order would make the intended sequence easier to follow.

### 5. “Independent” variation and measurement independence could be confused

- **Severity:** Nit
- **Affected Scope:** Repeatability and capability progression, lines 244–250; Reconciliation, lines 457–461
- **Discrepancy Description & Rationale:** The document differentiates repeated attempts from independent comparison units and later notes that uncertainty must preserve groups sharing tasks or conditions. However, “independent variation,” “independent units,” “independent comparisons,” and “independent sampling unit” appear close together without a concise definition of the relationship among them. State whether independence refers to task identity, condition assignment, sampling, or a protocol-declared grouping, and point to the governing rule for deciding when comparisons share a group.

### 6. The managed-case “keeper” is named before its function is explained

- **Severity:** Nit
- **Affected Scope:** Ownership and reuse; Horizon, transition and recovery; Detailed Implementation Plan, lines 106–108, 230–237, 289–298
- **Discrepancy Description & Rationale:** “Keeper,” “keeper preflight,” and “keeper commit” appear as project-specific terms. The document implies the keeper creates and owns managed case identity and that preflight is a dry run followed by commit, but does not define the keeper component or link its contract. A short definition and link would clarify what authority preflight checks and what commit changes.

### 7. The meaning of “effective containment” is not fully operationalized for the reader

- **Severity:** Major
- **Affected Scope:** The Problem and “Select the first backend by proof,” lines 20–21 and 149–155
- **Discrepancy Description & Rationale:** The design correctly says a provider label or launch configuration is not sufficient, and calls for kernel-backed facts for the exact execution, isolation of specified surfaces, bounded effects, and termination with the run. But the reader is not told what exact observable facts count as a successful showing, which component attests to each fact, or how a failed/partial showing is classified. Since the settled journey depends on this predicate, link to the concrete SLP G9 acceptance definition or summarize the required evidence fields and success conditions here.
