# R9 — CognitiveOS canon digest for verifiable recursive improvement

- Generated: 2026-12-04T16:02Z (UTC)
- Role: read-only recon. No source file was modified.
- Source root: `/home/sprime01/projects/godspeed-growth/` (cited below as relative paths, e.g. `new_world/glossary.md:30`).
- Quotes are verbatim, trimmed to at most two sentences. Ellipses mark omissions. No new terms are introduced.

## 0. Authority and status of the sources

Per `new_world/README.md:71-76` ("How These Documents Work", rule 1: "One owner per concept") and `GLOSSARY-MAP.md`:

| Source | Status | Use in this design |
| --- | --- | --- |
| `new_world/glossary.md` | Canonical vocabulary for CognitiveOS and doctrine (`GLOSSARY-MAP.md` and `new_world/glossary.md:3`) | Default for every term. Wins on definitions. |
| `new_world/cognitive-os.md` | Canonical CognitiveOS framework page (`README.md:35`) | Canonical summary. Its affordance list is shorter than the glossary (see D1). |
| `new_world/cognitive-os-math-layer.md` | Canonical math page (`README.md:36`) | Canonical formulas. Preferred over the draft below. |
| `new_world/Purposeful Case Navigation and the Observer–Case–Settlement Model.md` | Linked from the glossary as a Case reference (`glossary.md:111`). Not in the README map. | Canonical for Case, Intention, Settlement status vs disposition, and OCS lifecycle. Treat as canonical, but flag the README gap. |
| `new_world/The_Representational_Genesis_v0.2.md` | In `new_world/`, **absent from the README map**. v0.2 ("restructured… following adversarial review", header lines 1-12) | Has a "Term Registry" (line 36) and a settlement definition (line 255). Use with caution. |
| `world/cognitive_os_manifesto_v17.md` | Source theory, "unfrozen" (`glossary.md:5`) | Primary source for the invariants, typed errors, gates, and governance. |
| `world/cognitiveos_math_layer_v2_3.md` | "draft" (`glossary.md:5`; header line 2) | Differs from the canonical math page. Use only where the canonical page is silent (D5). |
| `world/Governed_Structural_Revision_Theory (2).md` | Not in the README map. Claims marked `[HYP]` and "Initial Experimental Program" (§17). | Hypothesis document. Its vocabulary is **not** canonical. |
| `world/Transformation-Route_Measurement_Theory (2).md` | Not in the README map. Labels `[DER]`, `[CANON]`, `[ENG]`, `[HYP]`. | Measurement theory. Replaces some v0.1 terms (§6 header, line 333). Not canonical. |
| `world/developmental_cybernetics_manifesto_v0_2.md` | File name says v0.2; header line 4 says "Version: 0.1", "Canonical consolidation draft". Not in the README map. | Older framing ("positive disintegration of CognitiveOS", line 5-6). Not canonical. |
| `new_world/cybernetic-development.md`, `representational-settlement.md`, `godspeed-ai.md` | Canonical doc set (`README.md:34-51`) | Supporting paradigm vocabulary. |
| `world/product-language.md` | Product naming and claim discipline (`product-language.md:454`) | Governs how terms may be used in product and claims. |

Other canonical-set rules that matter here:
- `new_world/README.md:74`: "A claim without proof is not a control — it is a wish with formatting."
- `new_world/README.md:73` names the glossary as owner of CognitiveOS and doctrine terms and says "Operational Settlement and Developmental Assessment identify different judgments."
- `world/product-language.md:454` on claim words: "Use *verified* only for the claim and evidence actually checked." Also "Use *settled* for consequence evaluated against a predeclared criterion."

## 1. Settlement, case, outcome, evidence, claim, authorization, conformance

**Case**
- `new_world/glossary.md:111`: "A bounded object of purposeful judgment that connects a situation, an intention, a relevant world, and the conditions under which progress can be evaluated."
- `new_world/Purposeful Case…md:130`: "A **Case** is a bounded purposeful situation: C=(id, W_C, T_C, I_C)". Line 133 adds "A case is therefore not another world. It is a **bounded representation of what presently matters**."
- Distinct from "case management" (`glossary.md:112`, the project form) and "Case file" (`glossary.md:113`).

**Bounded case**: no separate canonical term. `glossary.md:111` and `…Model.md:130` define the bounded case. Bounded observer is `glossary.md:52` ("Observer").

**Intention**
- No glossary entry. The word appears only generically (`glossary.md:44`, `:46`).
- OCS `…Model.md:355`: "An intention is a versioned evaluative contract: i_t ∈ I_C." Line 362: intention is `(v_t, S_t, F_t, N_t)` with success region, failure region, constraints. Line 367: "Require: S_t ∩ F_t = ∅." Line 375: "Revision creates a new intention version."
- Do not confuse with **Direction** (`glossary.md:55`): "A typed pressure that makes some paths relevant to an observer, such as a goal, need, problem, or obligation." Direction is pressure. Intention is the contract that defines progress.

**Outcome** (`glossary.md:31`): "The concrete result of an attempted transformation." Manifesto §10 (`manifesto_v17.md:320-323`): "An **outcome** is a concrete result of an attempted transformation. It is evidence, not purpose." Invariant 7 (`manifesto_v17.md:~765`): "Outcomes are evidence, not purposes."

**Attempt** (`glossary.md:32`): "An action undertaken to produce a transformation, whose effect is still a matter for evidence."

**Settlement**
- `glossary.md:30` (owner-canonical): "The registration of an outcome’s consequence by a source outside the observer being updated. A settlement can be assigned different epistemic statuses and warrants an update only to the extent its evidence supports one."
- Manifesto §10 `manifesto_v17.md:325`: "**Settlement is not truth.**" Line 327 onward: "Settlement must be registered outside the observer being updated."
- OCS `…Model.md:936-986`: "an evidence-warranted status plus an authorized disposition." Line 986: "Settlement does **not** necessarily mean case closure."
- Genesis §5 (`The_Representational_Genesis_v0.2.md:255-270`) defines "settled" as four joint conditions: evidence exists, verification passed (proof obligation defined before action), reliability weighting applied, and authority to declare by a component that "is never the acting agent evaluating its own work." This is a stricter definition than the glossary. See D2.

**Completion vs settlement; success vs settlement**
- Manifesto §10 typed statuses (`manifesto_v17.md:331-336`): "execution does not entail operational settlement; operational settlement does not entail proof; proof does not entail correct observation; observation does not entail developmental consequence; developmental consequence does not entail capability; capability does not entail current affordance."
- Manifesto `:~343`: "Something ran. That is not the same as the governed act having satisfied its contract."
- Genesis `:269`: "An agent asserting completion is not settlement (no authority separation)."
- `new_world/syntelligent-coe.md:70`: "A completion claim is not enough."
- OCS `…Model.md:1640`: "**Completion** → disposition under settlement criteria" (CMMN mapping, §24).
- Success: OCS status **S** = "success established" (`…Model.md:~918`). Glossary has no "success" entry. No canonical "completion" term exists. The closest canonical pair is **status** vs **disposition**.

**Evidence**
- `glossary.md:80`: "Relevant observations and representations, with provenance, that bear on a stated expectation, question, or claim."
- OCS `…Model.md:854`: "Evidence is therefore neither: the consequence itself nor merely: raw observation." The boxed form is "observer-accessible information interpreted as bearing on a consequential question."
- Genesis `:50`: evidence is "a durable, inspectable record bound to an action". This is a different, narrower sense. See D2.

**Claim**
- No canonical definition. "Claim" is used in `glossary.md:78`, `:80`, `:85`, README rule 2 (`README.md:74`), `product-language.md:454`, and in the manifesto §13. Treat it as an undefined ordinary word, and use "claim strength" only with that caveat (manifesto §10 "Claim strength propagates downward only by being earned", `:362`).

**Authorization**
- `glossary.md:77` "Authority check": "Policy evaluation of whether an identified actor may perform a specific consequential operation under the stated conditions."
- `glossary.md:78` "Approval": "An attributable decision by a party with standing to authorize or accept the stated action or claim within its scope."
- Manifesto §7 conjunct `authorized` (`manifesto_v17.md:253`): "governance permits it".
- OCS `…Model.md:713` "authorized disposition".
- No term "authorization" appears in the glossary by itself. Use "authority check" and "approval".

**Conformance vs truth**
- `glossary.md:87`: "Canonical Evaluation Protocol (CEP)… The specification and conformance system for exchanging and evaluating semantic claims across producers and consumers."
- `product-language.md:90`: "Validation establishes conformance to the declared language and model rules; settlement still tests the representation against reality."
- `product-language.md:332`: "Conformance to CEP does not prove an event happened, authorize it, or establish capability."
- OCS `…Model.md:15`: "mathematical formalization proves empirical truth" is listed as a claim the model does **not** make. Line 38: formalization "does not convert premises into empirical truths".

**Representation vs reality**
- `glossary.md:23`: "The situation whose changes and consequences can answer an observer’s action independently of the observer’s representation."
- `glossary.md:25`: "The structure through which an observer distinguishes a situation, relates those distinctions, and makes transformations thinkable."
- Manifesto invariant 8 (`manifesto_v17.md:~764`): "Representation changes what is visible, not what is real."
- OCS `…Model.md:267`: "Representation is not reality."
- `product-language.md:33`: "representation ≠ reality".

**Canonical authority vs empirical truth**
- Manifesto §13 `manifesto_v17.md:492`: "**Canonical authority is not truth authority.** Something owns *which representation is currently authoritative*. Nothing owns *whether that representation deserves to remain authoritative*."
- Line 487-490: "**Reference integrity is not reference correctness.**"
- `manifesto_v17.md:775` (invariant 19): "Reference integrity is not reference correctness. Canonical authority is not truth authority."

## 2. Possibility, affordance, access, capability, arrangement

**Possibility vs affordance**
- `glossary.md:56`: "A potential move or destination considered before establishing that a path satisfies the affordance gates."
- `glossary.md:57`: "A path that is visible, reachable, authorized, payable in each relevant currency, executable, recoverable, and settleable for the observer in the current situation."
- Manifesto §7 (`manifesto_v17.md:247-268`): the seven-part conjunction. Line 260: "A destination with no path satisfying all seven is a **possibility**, not an affordance." Line 268: "Which gate blocked is the cheapest available information about the next move."
- Manifesto §3 `:76`: "The horizon is not the space of possibilities."
- OCS §9 (`…Model.md:469-551`) uses a different formal split: "Φ_t ⊆ A" with q (represented), cap, perm, gate (`:~482-490`). It says "These are observer-accessible decision-interface states, not claims of infallible knowledge." Here "possibility" is the set A of possible interventions, not the manifesto's pre-gate term.

**Horizon** (`glossary.md:54`): "An observer’s present perception and action boundary under its representations, capabilities, payment capacity, governance, and settlement access."

**Access vs capability**
- Manifesto §11 `:371` lists what is **not** capability: "access to a tool or resource; the ability to explain; one success under narrow conditions; imitation of a demonstration; success in simulation without contact with consequence; a single passing proof; a single favorable settlement."
- `cognitive-os.md:~38` (under "The Central Distinction", line 32): "Capability is not explanation, access, imitation, or imagination. Capability is repeated settlement under variation with reduced orchestration burden."
- `product-language.md:304`: "It must not promote access, explanation, a single successful attempt, or a passed benchmark directly into durable capability."

**Score vs capability**
- Manifesto §11 `:372`: "It is a conjunction, not a score."
- Canonical math `cognitive-os-math-layer.md:94-108` computes capability with a `min(...)` product, then a geometric mean for per-capability quality `r`. Mathematically a multiplicative conjunction, not a weighted sum. See D6.

**Capability** (`glossary.md:61`): "An observer’s demonstrated capacity to produce reliably settled outcomes under relevant variation, with transfer, recovery, declining orchestration burden, and discrimination of irrelevant cues."
- Manifesto §11 five-term conjunction (`:372-381`): reliability, transfer, recovery, declining burden, discrimination. Discrimination is the clause that "makes the definition non-trivial".
- Manifesto §11 `:~384-390` graded transfer. Constructing an intermediate structure "is not itself competence".

**Observer capability vs arrangement capability** (manifesto §11 `:392-410`)
- "**Observer capability** is what a given observer can do unaided, across situations generally."
- "**Arrangement capability** is what the observer can do *from inside a particular constructed environment*."
- Hypothesis (`:~402`): "Within a bounded domain, an arrangement built around a substantially less capable observer can equal or exceed the settled-outcome quality of a substantially more capable observer operating without that arrangement."
- Disconfirmation `:~410`: "settled-outcome quality tracks bare observer capability just as steeply inside a mature arrangement as outside one."
- `glossary.md` has no entry for arrangement. `product-language.md:298` lists "observer capability ≠ arrangement capability" as a governing distinction.

**The arrangement as the unit of development**
- No canonical sentence says "the arrangement is the unit of development". Canonical text uses "arrangement" for the object of observation and capability: manifesto §11 (`:392`) and §19 (`:798`, "navigation is frequently performed not by one observer but by an arrangement of them"). Product-language uses "arrangement" throughout.
- Manifesto §2 `:42-47`: "An observer that constructs a bounded environment for another observer is the same kind of thing as the observer it constrains."
- Glossary `:111` and OCS §3 use "case" as the bounded unit. Glossary `:21` gives the loop `sense → decide → act → prove → settle → remember → evaluate → adapt` for the system level.
- Conclusion: "arrangement" is the canonical term for the constructed system. For the unit of *analysis* in the measurement theory, see D12 (route, not arrangement).

## 3. Payment, cost, recovery, irreversible harm

**Payment** (`glossary.md:29`): "The cost of an attempt across separately constrained currencies, including time, attention, computation, money, risk, and recovery."

**Multidimensional or scalar?** Canonical answer is multidimensional, with an explicit exception.
- Manifesto §8 `manifesto_v17.md:272-306`: "The cost of attempting a transformation is a vector, not a number." Nine currencies (table at ~`:276-286`): steering attention, orchestration, machine and compute, verification, recovery, structural maintenance, representational formation, risk and irreversibility, opportunity.
- Line 291: "**Currencies are non-fungible.** There is no stable exchange rate…"
- Line 293 (boxed): "Do not scalarize distinctions whose non-fungibility is load-bearing, unless evidence shows the scalarization preserves the decisions those distinctions were introduced to protect."
- Line 295: "This is a testable condition, not a prohibition." Line 296: "Scoring among paths that have already passed every gate is ordinarily fine. Scalarizing inside a gate is not."
- Manifesto §9 `:307-318`: "Gates admit or refuse. They are not weighed." Line ~313: "Implementing a gate as a heavily weighted term in a score is not a strong preference. It is the removal of the gate."
- Canonical math `cognitive-os-math-layer.md:67-76` ("Gates Before Scores"): "Gates run first and are binary… Irreversible harm and capability collapse are gates — never costs traded against upside. Compensable risk is a penalty inside the objective."
- Canonical math `cognitive-os-math-layer.md:112-118` selects `argmin` over a scalar objective (error + burden + Risk + Debt − HorizonGain − DirectionScore) **after** gates. This is a scalar, but only over paths that passed gates.
- Draft `world/cognitiveos_math_layer_v2_3.md:§15` (`:1677-1706`) defines the payment vector (`time, money, energy, attention, risk, reputation, coordination, technical_debt, emotional_labor, opportunity_cost`) and computes payment fit as a min: "A path is only as affordable as its most constrained payment currency." Note this is a min over currencies, not a sum. It is the strictest non-scalar aggregator in the set, but still a single number.

**Cost** (`cognitive-os.md:~106`, "Payment and Settlement"): "Every transformation costs something: time, attention, money, risk, review burden, orchestration effort." Note this list differs from the glossary (D3).

**Recovery** (`glossary.md:59`): "Restoring sufficient function and future capacity after a disruption or failed attempt."
- Manifesto §8 table row Recovery; §9 gates list. GSRT G6 (`Governed_Structural_Revision_Theory (2).md:591-615`): "A revision is blocked when it would consume the capacity required to recover from its own failure."
- Math draft `world/cognitiveos_math_layer_v2_3.md:§10.3` (`:1035-1046`): a failure is hard-gated if "expected_recovery_cost(a) > irreversibility_threshold(context)".

**Recovery capacity**: canonical wording is "Recovery" with "recoverable" as an affordance conjunct (`glossary.md:57`), and "recovery reserve" appears in GSRT G6 only. No separate glossary term "recovery capacity" exists.

**Irreversible harm**
- `cognitive-os.md:~133-140` ("Governance"): "Irreversible harm and capability collapse are gates, not costs. They are never traded against upside; paths that cross them are simply not allowed."
- `glossary.md:93` names "Degraded mode" but no "irreversible harm" entry. Manifesto §8 includes "Risk and irreversibility" as currency.

## 4. Match / mismatch / undefined; missing evidence by modality

- Manifesto §5 (`manifesto_v17.md:126-130`): "The comparison of expectation to observation yields `match`, `mismatch`, or `undefined` — and `undefined` is not `match`."
- Disposition table (`:~132-136`):

| Modality | Form | Undefined means |
| --- | --- | --- |
| Obligation | X will be observed | failure — an occurrence was asserted and cannot be supported |
| Prohibition | X will not occur | unresolved — absence is not established by failure to find |
| Permission | X may or may not matter | inert — no information, correctly producing none |

- Line ~137: "A prohibition requires a declared search scope before its empty result…" This is the exact rule: an empty search for a prohibition is `undefined` (unresolved), not confirmation.
- Invariant 16 (`manifesto_v17.md:772`): "Undefined is not zero, and its disposition depends on the modality of the expectation."
- Error types (§15.3, `:636-650`): Match, Calibration, Blind spot, Spurious, Misattribution, Vacuous. "Vacuous: could not have failed, or its null is uninterpretable: no signal — exclude from every rate."
- Canonical OCS status (`…Model.md:901-935`): S, F, U (unresolved), C (inconsistent). See §8 below for the full table and a probable defect.
- Glossary `:81` "Usable / partial / unusable" are reliability classes for consequence signals, not match values.
- Contrast: the manifesto is about expectations and modality; the OCS is about grounds (G_t) and status. The two do not collide but they are at different levels (D9).

## 5. Developmental memory, residue, earned capability, promotion, demotion, transfer

**Developmental memory** (`glossary.md:40`): "Consequence-bearing traces incorporated into later representation, judgment, action, or verification."
- Manifesto §12.4 `:467-485`: four forms: Episodic, Developmental, Structural, Parametric. "Its function is not retrieval. Its function is **provenance of representation**."
- `:479` "A stored lesson is developmental memory only if it changes subsequent behavior." Otherwise "archival". Invariant 23 (`:~1319`): "Memory distinguished from archive — a record counts only if it changes behavior."
- OCS §19 `…Model.md:1133-1216`: the trace ζ_t, update m_{t+1} = μ_t(m_t, ζ_t), and "Persistence alone is insufficient". Operators Θ updated by U_t.

**Developmental residue**
- Canonical term: **Residue** (`glossary.md:34`): "What a settlement leaves behind: the lesson, trace, template, or scar. Captured residue is the raw material of development; uncaptured residue is redone work."
- Also canonical: "developmental topology" (`glossary.md:35`): "The structured accumulation of an observer's residue — what has actually been settled — which determines what is reachable next."
- The phrase "developmental residue" is used in `world/developmental_cybernetics_manifesto_v0_2.md:355` ("Developmental residue is the persistent reorganization left by settlement."). That document is not canonical (see §0). Use "residue" (glossary) and "developmental memory" (manifesto/glossary).
- Operational semantic residue (`glossary.md:94`) is a different, infrastructure-level term. Do not conflate.

**Earned capability**
- Manifesto invariant 5 (`manifesto_v17.md:~760`): "Capability comes only from repeated settlement under variation."
- Invariant 6: "Compression must be earned; a shortcut is licensed only after the path it skips has been verified."
- `product-language.md:387`: "A capability contract is not earned capability."
- Canonical math `cognitive-os-math-layer.md:94-110`: promotion only when "evidence multiplies through, and any factor at zero zeroes the whole claim".

**Capability promotion**
- Canonical math section "Capability Promotion" (`cognitive-os-math-layer.md:94`). Glossary `:61` says product promotion thresholds record evidence within their own scope, and links to this section.
- Canonical runtime (`cognitive-os.md:112-120`): "keeps a capability in `active_evidence` status until at least three usable settlements, then metabolizes it." This is a product threshold, not a math threshold (D11).
- Draft `world/cognitiveos_math_layer_v2_3.md:§14.6` (`:1584-1600`): `r_i ≥ 0.70` metabolized, `0.50 ≤ r_i < 0.70` active, `r_i < 0.50` latent.
- TRMT T7 (`Transformation-Route…(2).md:275-287`): "unseen → discovered → query_required → query_confirmed → direct_monitored → direct_metabolized." Not canonical.

**Demotion**
- Canonical wording: none in `glossary.md`. "Demote" appears in manifesto invariant text only indirectly. In non-canonical sources: TRMT T8 `:289-296` ("Op: move route back one or more states; recalibrate Θ") and GSRT §9.1 (`:1023-1035`): "All affected routes must be demoted and revalidated."
- Canonical "criterion for earned compression" is in math `world/…v2_3.md:§12.3`. Canonical page does not state a demotion rule. Treat "demotion" as **no canonical term**.

**Transfer**
- Glossary `:61` (Capability): "with transfer". Manifesto §11 `:382-388`: "Transfer is graded." Manifesto §16 `:720-735` (error frontier) gives transfer as a route for observer replaceability. No separate glossary entry for "transfer".

**Metabolization / substrate**
- `glossary.md:38`: "The process by which repeated settled action becomes reliable at lower orchestration cost while preserving settlement reliability."
- `glossary.md:39`: "Metabolized capability available at low orchestration cost."
- Manifesto §12.2 `:448-453`: "developmental evidence may deepen operational substrate freely, and may never automatically rewrite normative representation."

## 6. Governed Structural Revision Theory (draft, `world/Governed_Structural_Revision_Theory (2).md`)

Status: not in the README map, and the document labels its own claims `[HYP]` (e.g. H1-H9 at `:1162-1354`). Vocabulary here is **not** canonical. Use only where it names a mechanism the canon lacks.

**Conditions for structural revision.** Permission rule (§5, `:411-426`): "Structural revision is not triggered by a scalar threshold." Formula:
`STRUCTURAL_REVISION_PERMITTED = G1 ∧ G2 ∧ G3 ∧ G4 ∧ G5 ∧ G6 ∧ G7` (`:418-421`).

| Gate | Requirement (short) | Location |
| --- | --- | --- |
| G1 Reliable divergence | ≥ k divergent settlements with ρ ≥ ρ_min across ≥ m situation classes; defaults k=5, m=2, ρ_min=0.70 (bootstrap only) | `:428-463` |
| G2 Structural attribution | Plausibility(structural defect) > Plausibility(competing); or cheaper explanations failed discriminating tests | `:465-495` |
| G3 Local repair exhausted | repairs ≥ n_local or payment ≥ B_local_max, and held-out performance still out of tolerance | `:497-532` |
| G4 Candidate exists | a concrete G' with semantic diff, causal correction, migration map, salvage manifest, rollback, expected payment, acceptance criteria, regression suite | `:534-555` |
| G5 Drift addressed | environmental drift excluded, modeled, or incorporated (δ̂ below threshold) | `:556-589` |
| G6 Payment and recovery sufficient | estimated_revision_payment × safety_factor ≤ available capacity, keeping a recovery reserve | `:591-615` |
| G7 Governance and reversibility | authority, rollback or compensation, approval | `:617-634` |

Quotes:
- `:493-495`: "Attribute the failure to the earliest declared expectation that was violated, unless independent evidence shows that expectation itself was invalid."
- `:552`: "No candidate means no structural experiment."
- `:630-634` (G7 close): "A technically superior representation is not automatically normatively acceptable."

**Competing causes of repeated failure** (G2, `:465-480`, nine tests in order):
1. incorrect situation classification
2. incorrect route selection
3. capability implementation defect
4. authority decision defect
5. missing or corrupted evidence
6. insufficient payment
7. environment or requirement drift
8. transformation-contract defect
9. topology or distinction defect

Compare the manifesto six-locus list at `manifesto_v17.md:652-668` (§15.4 "Failure locus"): Representation, Capability, Payment, Authority, Settlement, Environment. The draft list is finer (nine) and includes drift as a separate test. Canonical wording is the six loci. Keep the canonical six and treat the nine as a draft refinement.

**Divergence** (`:267-282`): "Divergence is a reliable mismatch between what the declared structure predicts or permits and what settlement evidence shows." Line 282: "Divergence is not yet proof of structural error."

**Subtraction and removal**
- Canonical: manifesto §17 `:737-755`: "Retirement is co-equal with acquisition and is the half that does not happen by itself." Line ~745: only "the *spurious* error type generates the evidence licensing removal".
- Canonical: manifesto §25 `:1073-1083`: "Semantic deletion removes a distinction or state from the admitted space." Contrasts with "Compression preserves a region of the representational space and reduces the cost of traversing it."
- Canonical glossary `:37` "Positive disintegration": "Dissolving obsolete projection structure while preserving developmental continuity: keep the residue, retire the compression, recompose."
- Draft GSRT §8.2 (`:977-996`): retire an element when it "encodes a disproven distinction", "creates recurring exceptions", "permits invalid transformations", etc. Line 935: "A governed revision must identify what to preserve before specifying what to remove."
- Draft GSRT §3.7 (`:308-326`): "Dissolution without salvage analysis is uncontrolled destruction, not governed revision."
- Draft GSRT §9.3 (`:1048-1066`): "exploration reserve" against Einstellung.

**Safe structural revision** (canonical manifesto §17, `:~746`): "Safe structural revision is the controlled dissolution of an entrenched representation that has become load-bearing and wrong."

## 7. Transformation-Route Measurement Theory (draft, `world/Transformation-Route_Measurement_Theory (2).md`)

Status: not canonical. Labels `[DER]`/`[HYP]`.

**Unit of analysis** (`:94-100`): route `r = (c, τ)`: "an ordered pair of situation class and transformation, with a promotion state, an evidence record, and a burden history."

**What is measured** (selection burden, `:110-129`): `B = B_frame + B_search + B_validate + B_execute + B_verify + B_recover`. Line 117: "Declare one unit per substrate before evaluation and never pool across substrates." Units for LLM agents are "model tokens *and* tool calls *and* graph expansions".

**Metabolization index** (`:131-151`): `m_r(t) = clamp(1 − (B_search(t) + B_validate(t)) / (B_search(0) + B_validate(0)), 0, 1)`, credited only if gates G1-G5 hold on a frozen held-out set H.

**Representational debt** (`:153-171`): `D_rep(G) = [L(G) + L(E_G)] − min over G' of [L(G') + L(E_G')]` (description length). Canonical equivalent: none (see D12).

**Calibration** (`:173-185`): conformal prediction for "Activation ambiguity", calibrated on held-out settled episodes. §11.4 (`:523-530`): "Replace similarity thresholds with calibrated abstention." Canonical calibration vocabulary is in the math layer: "calibration tiers" (`cognitive-os-math-layer.md:42-54`, Implementation Tiers 0-4, by usable-settlement count) and the draft schedule (`world/cognitiveos_math_layer_v2_3.md:§17`, `:1798-1838`, "Recalibrate when"). Both are about **parameter maturity**, not measurement validity.

**Improvement measurement**: canonical manifesto §12/§16 (`:713-735`): "Progress is poorly measured by counting failures. It is better measured by where failures now occur." and "repeat failure at the same depth ↓ / depth at which failures are found ↑".

**Settlement** (TRMT §3.5, `:102-108`) uses the math-layer reliability classes "usable ≥ 0.70, provisional, quarantined, pending". Note "execution success ≠ settlement success" (`:106-108`).

**Replacements the TRMT declares** (`:333`): it replaces "affordance plasticity" and "positive disintegration" with governed structural revision. This conflicts with the canonical glossary, which keeps "positive disintegration" as a term (D12).

## 8. Observer–Case–Settlement (OCS) lifecycle, roles, authority separation

Canonical document: `new_world/Purposeful Case Navigation and the Observer–Case–Settlement Model.md`.

**Lifecycle** (episode, §12 `:704-732`): "1. a bounded observer operates within a bounded case; 2. an evaluative contract is frozen; 3. an admissible commitment is selected; 4. the commitment is exposed to a world transition; 5. the observer receives consequence-bearing evidence; 6. the episode produces an evidence-warranted status and authorized disposition."

Boxed chain (`:716-728`): `Possibility → Commitment → Reality → Evidence → Settlement`.

Stages with sections:
1. Case: bounded, §3 (`:130`).
2. Intention: frozen evaluative contract, §7 (`:353-393`). "The evaluative contract should normally remain frozen from commitment through evaluation."
3. Possibility and affordance field: §9 (`:469-551`).
4. Judgment: commit / defer / blocked, §10 (`:552`, "Judgment is the functional role by which the observer commits, defers, or remains blocked.").
5. Action boundary: transition relation, §13 (`:733-802`).
6. Prediction: optional, preregistered, §14 (`:803-831`). "Where learning from discrepancy matters, the prediction should be fixed before consequence exposure." (`:~826`).
7. Evidence: e_t = η_t(r⁻, r⁺, i_t, u_t, p̂_t, m_t), §15 (`:832-900`).
8. Settlement: status z_t and disposition ℓ_t = δ_t(z_t, e_t, i_t, m_t), §16 (`:901-989`).
9. Outcome nonclosure: §18 (`:1082-1132`).
10. Developmental memory and update: §19 (`:1133-1216`).
11. Error and horizon: §20 (`:1217-1303`). "Failure itself contains no guaranteed lesson." (`:1219`).

**Roles and authority separation**
- OCS §16 (`:968-976`): "Status ≠ Disposition. The evidence tells us what is warranted. Authority and policy determine what we do about it."
- Manifesto §2 three roles (`manifesto_v17.md:49-60`): Authoring ("authority to establish or revise the criterion under which action is judged"), Executing, Observing.
- Manifesto §13 (`:503-520`): "Frozen during, revisable between." Authority relation and time boundary must separate roles.
- Manifesto §19.3 (`:873-884`) rules: "A running bounded execution cannot revise the criterion under which that execution is judged." and "A substantive criterion revision produces a new identity; never an invisible mutation."
- Staged workflow (`new_world/staged-agent-workflow.md:58-64`): reviewer "Approve its own work; substitute for the verifier" is a prohibition. Verifier "Judge whether prose sounds right — only whether gates pass" is a prohibition.

**Disposition set** (OCS `:~958-963`): close-satisfied, close-failed, continue, revise, escalate, suspend.

**Probable defect in OCS §16 (flag):** the piecewise status (`…Model.md:~927-934`) reads `C` when `G_t = ∅`, `S` when `G_t ≠ ∅ ∧ G_t ⊆ S_t`, `F` when `G_t ≠ ∅ ∧ G_t ⊆ F_t`, and `U` otherwise. As printed, *no grounds* yields **C (inconsistent)**, not **U (unresolved)**. That looks wrong. Check with the document owner before using it.

## 9. Existing terms for the investigation vocabulary

| Concept | Canonical term(s) | Citation | Note |
| --- | --- | --- | --- |
| Verification / proof procedure | "Proof" = "the result of applying a declared verification procedure to the claim it was designed to test" | `glossary.md:79` | "Verification" alone is a payment currency (`manifesto_v17.md:~278`) and a stage in the loop (`glossary.md:21`, "prove"). |
| Evaluator or evaluation contract | "Intention" (frozen evaluative contract) | `…Model.md:355-375` | Not in the glossary. |
| Experiment | "preregistered prediction" (OCS); "disconfirming test" / "discriminating test" (manifesto invariant 13, §15.6, §16.1) | `…Model.md:828`; `manifesto_v17.md:694-702`; `math…v2_3.md:1735-1750` | "Experiment" is used only in non-canonical GSRT §17. |
| Candidate | "candidate revision" (of normative representation) | `manifesto_v17.md:~447, ~1047` | "Candidate structure" (GSRT §3.6) and "candidate set" (math §13.1) are non-canonical. |
| Promotion | "capability promotion" (canonical math) and "product promotion thresholds" (glossary `:61`) | `cognitive-os-math-layer.md:94`; `glossary.md:61` | TRMT T7 is non-canonical. |
| Rollback | **No canonical term.** Nearest: "interrupt or terminate the current bounded run → preserve its evidence → revise → new identity" | `manifesto_v17.md:522-535` | "Revision supersedes prospectively" (`:537`). |
| Evaluator independence | "Settlement must be registered outside the observer being updated" | `manifesto_v17.md:327`; `glossary.md:30` | Also "independence" as a settlement-reliability factor (`glossary.md:63`). |
| Separation of duties | Three roles: Authoring / Executing / Observing | `manifesto_v17.md:49-60` | Also `staged-agent-workflow.md:58-64`. |
| Criterion revision | "criterion change" needs a new run and new identity; "Authoring Observer" holds standing | `manifesto_v17.md:503-537`, `:877`; `glossary.md:53` | No term "criterion revision" in canonical text. |
| Recursive improvement | "recursive control hierarchy" and "recursively adaptive, not recursively sovereign" | `manifesto_v17.md:798`; `:1064-1067` | Use the phrase "recursively adaptive, not recursively sovereign" as the canonical wording. |
| Cognitive compilation / compression | "Compression" (earned) and "metabolization depth" (invariant to deterministic gate) | `manifesto_v17.md:428-447`, `:756-760`, `:1073-1083`; `cognitive-os-math-layer.md` (Capability Promotion) | "Compile" is used only for DomainForge (`glossary.md:92`). No canonical "cognitive compilation" term. |

## 10. Mapping table: investigation-prompt concepts → canonical terms

| Investigation concept | Canonical term(s) and citation | Status |
| --- | --- | --- |
| Verification contract | "Proof" (`glossary.md:79`) for the procedure; "Intention" as the frozen evaluative contract (`…Model.md:355`) | **Partial.** No single term. |
| satisfied / unsatisfied / undetermined | OCS status **S** (success established), **F** (failure established), **U** (unresolved), **C** (inconsistent) (`…Model.md:~918-921`). Manifesto error values: match, mismatch, undefined (`manifesto_v17.md:126`) | **Mapped at two levels.** "Undetermined" ≈ U (status). "Undefined" is an error value whose meaning depends on modality. Do not merge them. |
| Verification outcome vs disposition | **Status** vs **Disposition** (`…Model.md:943-985`) | Canonical. |
| Developmental residue | **Residue** (`glossary.md:34`); **developmental memory** (`glossary.md:40`; `manifesto_v17.md:467`) | Canonical. "Developmental residue" phrase is only in non-canonical v0.2. |
| Changed future affordances | "changed future affordance field" (`manifesto_v17.md:~347-357`, return edge); **Horizon** (`glossary.md:54`) | Canonical. |
| Operational / capability / structural loops | Manifesto §19.1 five layers and §19.2 "dual movement" (`manifesto_v17.md:828-870`). Metabolization feeds back to governance tests and to adaptive intelligence (`:~838`). | **Partial.** No "three loops" term. |
| Minimum sufficient intervention | "Cheapest sufficient layer" (`manifesto_v17.md:703-711`, marked OPEN CANDIDATE); "cheapest available discriminating test" (`:694-702`); GSRT G3 "bounded local repair" (non-canonical) | Canonical phrase is the cheapest sufficient layer. It is explicitly open. |
| Verification compression | "Earned compression" (`manifesto_v17.md` invariant 6; math `:94`); "metabolization depth" (`manifesto_v17.md:428-447`) | **No canonical term** for verification compression. Nearest is earned compression. |
| Subtraction | "Semantic deletion" (`manifesto_v17.md:1078`); "retirement" (`:742`); "positive disintegration" (`glossary.md:37`); GSRT §8.2 (non-canonical) | Canonical: semantic deletion and retirement. |

Other concepts asked for, not in the list above:
- "Settlement criteria": canonical wording is "declared settlement criterion" in TRMT (non-canonical) and "predeclared criterion" (`product-language.md:454`). Canonical manifesto uses "a settlement criterion" (`:~525`).
- "Completion vs settlement": see §1 above.
- "Possibility vs affordance", "access vs capability", "score vs capability", "observer vs arrangement capability": see §2 above.
- "Payment multidimensional?": yes, with the scalarization caveat in §3.

## 11. Disagreements between documents (D-list)

- **D1 Affordance conjunction.** Glossary `:57` and manifesto §7 `:251-258` give seven gates (visible, reachable, authorized, payable, executable, recoverable, settleable). `cognitive-os.md` (Affordances section, ~line 92) gives **five** (visible, reachable, payable, governable, settleable), dropping executable and recoverable. Canonical glossary and manifesto win (README rule 1); `cognitive-os.md` is a short form. Use seven.
- **D2 Settlement definition.** Glossary `:30` (registration by an outside source). OCS (`…Model.md:936-986`): status plus authorized disposition. Genesis §5 (`:255-270`): four joint conditions including a proof obligation defined before the action and authority to declare. Canonical per README rule 1: glossary. The OCS and Genesis definitions are stricter and sit at different levels. Genesis is not in the README map.
- **D3 Payment currencies.** Glossary `:29` lists six: time, attention, computation, money, risk, recovery. Manifesto §8 lists nine (adds orchestration, verification, structural maintenance, representational formation, opportunity). `cognitive-os.md:~106` lists six (different: review burden, orchestration effort). Draft math `world/…v2_3.md:§15` lists ten keys. Canonical currency set is not fixed. Use the manifesto nine as the most complete canonical list, and cite the source for each choice.
- **D4 Settlement reliability factors.** Glossary `:63` names attribution, confounding, delay, independence, exposure to influence. Canonical math `cognitive-os-math-layer.md:78-84` names timeliness, attribution clarity, independence, noise. Draft math §8.1 names seven symbols T, A, I, K, D, X, N (`world/…v2_3.md:§8.1`). Thresholds: canonical math says "usable" for ρ ≥ 0.70 implicitly; draft gives 0.70 usable / 0.40 provisional / quarantined below 0.40 (`:756-760`). GSRT and TRMT also use 0.70.
- **D5 Spendability formula.** Canonical math `cognitive-os-math-layer.md:58-66` defines spendability φ as a **product** (allowed × continuous fitness × expected reliability). Draft math §7.3-7.5 uses a **weighted sum** σ_cont = 0.20V + 0.25R + 0.35F + 0.20C with a threshold of 0.50. Canonical wins. Do not use the draft weights.
- **D6 Capability as conjunction vs score.** Manifesto `:372`: "a conjunction, not a score". Canonical math computes capability with `min()` and a geometric mean (`:94-110`). These are consistent only if read as a conjunction implemented multiplicatively. Note it.
- **D7 Gates.** Manifesto §9 lists governance, payment per currency, settlement access, irreversible-harm ceilings, and capability-collapse risk. Canonical math gates are governance, settlement_access, payment_capacity, hard_direction, risk_ceiling, debt_ceiling, with no explicit irreversibility or capability-collapse entry. The draft math §10.3 adds both. Canonical manifesto plus `cognitive-os.md` governance rule 1 say irreversible harm and capability collapse are gates. Use manifesto.
- **D8 Intention vs direction.** Glossary has `Direction` (pressure) but no `Intention`. OCS has `Intention` (evaluative contract). Genesis §1 `:~39` defines "Direction" as "a value gradient". The word "intention" in the glossary (`:44`, `:46`) is generic. Treat OCS intention as the canonical contract term, and say so explicitly, since the glossary does not define it.
- **D9 Undefined vs unresolved.** Manifesto `undefined` is an error value, dispositioned by modality. OCS `U` is a settlement status. Their words are close but at different levels (error value vs grounds status). Keep both, and do not map one onto the other without a note.
- **D10 Residue.** Glossary `Residue` (`:34`) vs v0.2 "Developmental residue" (`developmental_cybernetics…v0_2.md:355`). Use the glossary.
- **D11 Capability-promotion threshold.** Runtime: three usable settlements (`cognitive-os.md:112-120`). Canonical math: r_i ≥ 0.70 plus baseline and ρ_avg ≥ 0.70 (`world/…v2_3.md:§14.6`, draft). Glossary: "Product promotion thresholds" are scoped per product (`glossary.md:61`). The three rules differ, and the glossary says the product rule governs within its scope.
- **D12 Positive disintegration and "affordance plasticity".** Canonical glossary keeps "positive disintegration" (`glossary.md:37`). The TRMT draft replaces "affordance plasticity" and "positive disintegration" with governed structural revision (`Transformation-Route…(2).md:333`). Canonical wins. Do not adopt the replacement.
- **D13 Developmental cybernetics v0.2.** Its header says both "Version: 0.1" and "Canonical consolidation draft" (lines 4-5), while the file name says v0.2. It declares itself a "positive disintegration of CognitiveOS into a broader developmental framework" (line 5-6). It is not in the README map. Do not treat it as canonical.
- **D14 Genesis not indexed.** `The_Representational_Genesis_v0.2.md` is in `new_world/` but absent from `new_world/README.md:32-53`. Its Term Registry (`:36`) says "Agents consuming this document should treat these definitions as canonical." That claim conflicts with README rule 1 and with the README map. Escalate before relying on it.
- **D15 Undefined vs "no evidence" for prohibitions.** Manifesto (`:131-137`) makes an empty search for a prohibition unresolved. The draft GSRT and TRMT do not state this rule. Canonical is the manifesto rule.

## 12. Items not found in canon

- No canonical term for: rollback, demotion, verification contract, experiment, candidate promotion (as distinct from capability promotion), verification compression, three-loop architecture, completion (as distinct from settlement), claim, criterion revision, cognitive compilation.
- No canonical "minimum sufficient intervention" term. Nearest is "cheapest sufficient layer" (open candidate).
- Use the nearest canonical term with a note, or flag the gap. Do not coin a term where one of the rows above applies.

## 13. Files read

All paths relative to `/home/sprime01/projects/godspeed-growth/`:
- `GLOSSARY-MAP.md`
- `new_world/README.md`, `new_world/glossary.md`, `new_world/cognitive-os.md`, `new_world/cognitive-os-math-layer.md`
- `new_world/Purposeful Case Navigation and the Observer–Case–Settlement Model.md` (targeted sections §1, §3, §7, §9, §12-16, §19-20, §24)
- `new_world/The_Representational_Genesis_v0.2.md` (§0-1, §5)
- `new_world/cybernetic-development.md` (Payment, Settlement, Residue, :62-70), `new_world/staged-agent-workflow.md` (`:36-66`), `new_world/syntelligent-coe.md` (`:70`), `new_world/case-management.md` (`:133`), `new_world/representational-settlement.md` (`:142`)
- `world/cognitive_os_manifesto_v17.md` (targeted: §2-3, §5, §7-13, §15-19, §24-25; invariants)
- `world/cognitiveos_math_layer_v2_3.md` (targeted: §1, §7, §8, §10.3, §12, §14.6, §15, §16, §17)
- `world/Governed_Structural_Revision_Theory (2).md` (targeted: §3, §5, §6, §8-9, §19)
- `world/Transformation-Route_Measurement_Theory (2).md` (targeted: §3, §5-7, §11)
- `world/developmental_cybernetics_manifesto_v0_2.md` (header, §10, §31 header)
- `world/product-language.md` (`:25-95`, `:296-310`, `:380-390`, `:440-460`)

Not fully read (noted as residual): `new_world/godspeed-ai.md`, the rest of `cybernetic-development.md`, `representational-settlement.md`, the full manifesto §§21-24 and §§27-33, the full GSRT §§10-18, the full TRMT §§2, 4, 8-10, and the OCS §§4-6, 10-11, 17, 21-27. Items from those sections should be verified before citation.
