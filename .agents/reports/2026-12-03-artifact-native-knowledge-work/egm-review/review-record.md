# Goldfish review record

Date: 2026-12-03. Mode: BRAINSTORM. Target: the anchored hypothesis and
`cross-reference-synthesis.md`.

## 1. How the review ran

The EGM skill's primary path is a synthesizer agent that nests the six reviewers. A capability
probe showed that subagents in this harness cannot nest, so the skill's documented fallback was
used: the main context dispatched the six reviewers directly. Each ran in a fresh context with
its persona file, the confirmed hypothesis, the brief, the research package and read-only access
to the code on the integration worktrees. The main context collected the reports, saved them
unchanged under `egm-review/`, re-read the code behind every finding that would change a
conclusion, and wrote `concepts_brief.md`.

## 2. Reviewer status

| Reviewer | Persona | Lens | Status | Blocker | Major | Nit | Report |
|---|---|---|---|---|---|---|---|
| `egm-design` | `design_critic.md` | cost, quota and token economics; bottlenecks | completed | 2 | 5 | 3 | `design-critic.md` |
| `egm-zoom-out` | `zoom_out.md` | YAGNI and code minimisation | completed | 1 | 4 | 5 | `zoom-out.md` |
| `egm-codebase-details` | `codebase_details.md` | observability and operational triage | completed | 2 | 6 | 2 | `codebase-details.md` |
| `egm-comprehension` | `comprehension.md` | UX and developer ergonomics | completed | 2 | 7 | 2 | `comprehension.md` |
| `egm-implementation-readiness` | `implementation_readiness.md` | migration and backward compatibility | completed | 3 | 5 | 1 | `implementation-readiness.md` |
| `egm-structural` | `structural.md` | long-term debt and maintainability | completed | 2 | 6 | 2 | `structural.md` |
| **Total** | | | six of six | **12** | **33** | **21** | 66 findings |

## 3. Clusters, and what was done with each

| Id | Cluster | Findings | Disposition | Effect on the brief |
|---|---|---|---|---|
| K1 | Panel editing turns a board of eight question cards into a co-editing store; files and Git already do the job | zoom-out 1 and counter-argument; implementation-readiness counter-argument; design-critic counter-argument; structural F4, F9 | accepted in part | Two homes by rung with one-way promotion. Desk records hold artifacts meant to die cheaply; Project files hold artifacts meant to be kept. A read-only step goes first. Panel editing stays because a desk agent's only output is a panel. Preconditions added (K9). |
| K2 | "Revision" means a version counter for panels and a digest for files | structural F1; comprehension 1 | accepted | One identity: a revision is a content digest everywhere. Store version numbers are a transport detail and are never called a revision. |
| K3 | A person's edit can be lost: refused and discarded, or overwritten by the agent's next publish | comprehension 1 and counter-argument; implementation-readiness 2; structural F4 | accepted | One rule set: a refused person edit is kept and can be re-applied; an agent's put after a person's edit must name the digest it saw or is refused by the server. |
| K4 | Person edits must not ride the answers collection | implementation-readiness 1 | accepted | A separate record kind for content changes with its own lifecycle. |
| K5 | Every panel command scans the whole answers collection; nothing is deleted; whole records are rewritten; one queue | design-critic 1, 3, 6, 9 | accepted | Increment 1 may not ship without a per-panel query, a retention rule per record class and a record-size budget for editable blocks. |
| K6 | `read_responses` has no scope or cap, so the agent's observation cost grows without bound | design-critic 2, 5 | accepted | Responses are scoped per panel with a cap and overflow words; the brief carries token budgets as requirements to measure. |
| K7 | "Who changed this, and on whose behalf" is unanswerable in three of four write paths; refusals are prose in a best-effort log | codebase-details 1, 2, 4, 6, 7; structural F10 | accepted | Every content write and refusal appends a durable record with actor, principal, prior and new digest. The last-seen digest gets a named store, scope and update rule, idempotent per path and digest pair. |
| K8 | Correlation key is missing on the records this concept creates; T6 does not cover them | codebase-details 1; structural F6, F8; comprehension 4 | accepted | Records carry `case_id`, digests and actor now and gain `trace_id` when T6 lands. Each adoption names its degraded mode. |
| K9 | The surface-vocabulary mapper is a vocabulary in the making and serves no journey | zoom-out 2; structural F3 | accepted | Dropped. The shape table stays as documentation. A package waits for the named trigger and must come with a deletion plan. |
| K10 | The review card on Decide is built now although called optional | zoom-out 4 | accepted | Deferred until asked for. |
| K11 | An OKF validator and extension keys are a lasting tax on an unproven benefit | zoom-out 5; structural F5 | accepted | The `type` convention is adopted; no validator is written; `x-godspeed-*` keys are internal and stripped before exchange; an abandonment trigger is attached. |
| K12 | The operation class of a person's content edit is a one-way decision | implementation-readiness 3 | accepted | New owner decision D11, to be settled before release, with a written justification recorded in the manifest. |
| K13 | Catalog and grammar changes need the manifest's own change protocol and a schema version with a previous-version reader | implementation-readiness 4, 5, 9 | accepted | Written into the increments. |
| K14 | Terms collide or are undefined: artifact, panel, surface, frame, Assignment, two tier ladders, P0 to P3 | comprehension 2, 3, 4, 5, 9, 10, 11; structural F6 | accepted | Definitions first, a glossary, kind-qualified names, one ladder with the other in parentheses. |
| K15 | The person's edit path has no concrete controls, no refusal contract, no read-only marking; the agent's rule has two homes and guessed thresholds | comprehension 6, 7, 8 | accepted | Controls, refusal fields and a single home for the agent's rule are specified; thresholds are defaults to be tuned from measurement. |
| K16 | Preconditions are tickets, not code; dependencies were misstated | structural F8; implementation-readiness 6, 7, 8; design-critic 10 | accepted | Corrected dependency table and an ordering against #136 to #150. |
| K17 | The ledger books movement as reduction | structural F7 | accepted | The brief states the honest count: live surface grows by a bounded set of operations; the reductions are things not built. |
| K18 | Unbounded write path and hash cost for files | design-critic 7 | accepted | Write cap, refusal above it, and caching keyed on size and modification time. |
| K19 | Board limit behaviour and no signal for churn or staleness | design-critic 8; codebase-details 5, 8 | accepted | Behaviour at the all-pinned limit and a minimal signal set. |
| K20 | Registration freshness is checked only at registration; no verify afterwards | codebase-details 3, 9 | accepted | A verify operation beside the registration verb. |
| K21 | Ledger reads are whole-stream; the producer adds entries to streams the P3 checks scan | design-critic 4 | accepted | A bound on entries per stream before increment 3. |
| K22 | The lifetime table lost "durable" | comprehension 11 | accepted | Four lifetimes: transient, working, durable, governed. |

## 4. Findings rejected or corrected

| Finding | Why |
|---|---|
| zoom-out 1, "increment order is wrong: do files first and decide panel editing later" | The warning about rework is accepted and the order now puts a read-only step first. The proposed alternative does not meet the first journey: a desk agent cannot write a file. Its only output is the panel door (Horizon inventory Q5 and Q8: "no tool produces or references files or artifacts"). Making files first would mean giving desk agents file write, a larger authority change than a P1 edit on a panel. The canon also asks for first-rung artifacts to die cheaply, which a file in a Project working tree does not. |
| implementation-readiness 3, "every existing person op on the board is P2 with verification evidence" | Not as stated. `human.panel.open` and `human.panel.close` are P1 with `ownership: person_owns_board` (`operations.yaml:515-527`). `human.answer` and `owner.pin` are P2. The substantive point stands and is kept: the manifest classes every person operation that changes an agent-owned panel as P2, so the class of a content edit must be settled by the owner. |
| zoom-out 7, "digest-before-write refusal is premature; warn instead of refusing" | Rejected for writes made through GodSpeed. The brief's seventh journey requires no silent loss, and Horizon already refuses stale writes to notes and drafts (H17). The rule is consistency with an existing mechanism. For changes made outside GodSpeed nothing can be refused; those are detected on open and recorded. |
| zoom-out 10 and K1's "panels are a second content store the concept forbids" | Reframed rather than rejected. The desk store and Project files are two tiers with a one-way promotion, not two copies of one content. The brief adds a stop rule: a panel never becomes the record of content meant to outlive the desk. |
| codebase-details 10 | An observation, not a finding: the reviewer checked the package's observability claims against the code and found no false statement. |

## 5. Errors in the reviewed package that the review found

| Error | Found by | Correction |
|---|---|---|
| The acceptance test for panel edits discarded a person's stale edit while the model said the person's revision wins | comprehension 1 | Rule set in `concepts_brief.md`, K3 |
| "Revision" was a counter for panels and a digest for files | structural F1 | One identity, K2 |
| Panel durability was tied to #139. #139 is Workbench's cutover; Horizon already runs `@godspeedai/cognate-store-sqlite` 0.11.0 (`hz-int/package.json:34`) | implementation-readiness 6 | Dependency table corrected |
| The ledger's net-effect table counted unbuilt code as reduction | structural F7 | Honest count in the brief |
| The person's edit path named no control and no refusal wording | comprehension 6, 8 | Specified in the brief |
| A save-to-file that kept a live link between panel and file was left undefined | structural F4 | Save-to-file is a one-way export |
| The agent's creation rule had two homes and untested numbers | comprehension 7 | One home; numbers are defaults |
| The fourth lifetime, "durable", was missing | comprehension 11 | Four lifetimes |

## 6. Code re-read for this record

All on `hz-int` (Horizon `integration/cognitiveos-108` @ `14be523`) unless noted.

| Claim checked | Result | Anchor |
|---|---|---|
| Every panel command lists the whole answers collection for the tenant and filters in memory | holds | `src/capabilities/panel-answers.ts:112-120` |
| Panel and answer writes run in one queue, one command at a time | holds | `src/capabilities/panel-answers.ts:124-131` |
| Panel records are compared and rewritten whole and never deleted | holds | `src/capabilities/panel-records.ts:216-229` |
| An agent's `show_surface` on an existing panel replaces the non-question blocks; only questions are guarded | holds | `src/ui/desk/panels-model.ts:199-226` |
| `human.panel.open` and `human.panel.close` are P1 | holds; corrects a reviewer | `contracts/identity/v1/operations.yaml:515-527` |
| `human.answer` is P2 but not enforced as P2 today | holds: `enforced_today: false`, "nothing asks for an A3-UV receipt"; missing evidence listed for a later stage | `contracts/identity/v1/operations.yaml:1378-1392` |
| P2 evidence is a WebAuthn presence-and-verification assertion bound to the exact operation | holds | `contracts/identity/v1/a3-mechanism.yaml:40-42,145-149` |
| The conversation log is best effort | holds: "Never fails the move it describes" | `src/app.ts:3198-3208` |
| Size caps: 500 rows, 12 columns, 500,000-byte request body | holds | `src/ui/surface2/grammar.ts:372-373`; `src/app.ts:2526` |
| Horizon still vendors `@godspeed/identity` 0.1.0 and already uses the SQLite store | holds | `package.json:19,34` |
| A desk agent has no tool that reads or writes a file | holds (inventory Q5, Q8) | `recon/horizon-panels-artifacts-and-navigation.md` |
| Horizon keeps a refusals collection | holds: `horizon-refusals` is referenced in `src/` | search over `src/*.ts` |

## 7. Second review, after the owner's question

Date: 2026-12-03. Target: the parts of `concepts_brief.md` that changed in its second revision,
compared with `egm-review/concepts_brief.rev1.md`. Three fresh-context reviewers, dispatched
directly from the main context. The lead re-read every anchor a finding leans on. Decisions in the
brief are numbered C1 to C14 from this revision on; the clusters below are L1 to L18, so that
neither clashes with the first round's K1 to K22.

| Reviewer | Lens | Status | Blocker | Major | Nit | Report |
|---|---|---|---|---|---|---|
| `egm-zoom-out` | YAGNI and code minimisation | completed | 0 | 6 | 3 | `round2-zoom-out.md` |
| `egm-implementation-readiness` | migration and backward compatibility | completed | 0 | 5 | 5 | `round2-implementation-readiness.md` |
| `egm-structural` | long-term debt and maintainability | completed | 0 | 7 | 1 | `round2-structural.md` |
| **Total** | | three of three | **0** | **18** | **9** | 27 findings |

| Id | Cluster | Findings | Disposition | Effect on the brief |
|---|---|---|---|---|
| L1 | The granted write cannot be P1: the record contract spends a delegation only on a governed operation, and P1 would also buy the offline window | zoom-out 1; implementation-readiness 9 | accepted | D14 and C13: the write is P2, so every desk agent's file write is a SEA-Forge decision |
| L2 | A journal beside the file duplicates records that exist; its Git treatment, renames, deletes and two-writer interlock are unsettled | zoom-out 4; structural 4 | accepted | Journal dropped. Rule 11 and C10 rewritten. A person's own uncommitted edit has no record until commit, stated |
| L3 | Child grants and the epoch's advance serve no journey | zoom-out 2, 7 | accepted in part | Root grants only (C14). `authority_epoch` is kept: the frozen record carries the field and revocation names it |
| L4 | The agent must read the file before it can merge, and the door has no read | zoom-out 5 | accepted | The grant family has a read and a write; rule 7; increment 1 |
| L5 | `answer.route` and `ask.withdraw` are in the agent tool list, and are P2 rows refused for want of the governed path | zoom-out 8; the lead's own check of `operations.yaml:543-558` and `app.ts:2630-2635` | accepted | Both leave increment 0 and join increment 1 under the grant |
| L6 | The off state was described as empty; a person can answer a question the agent asked and the agent republishes | zoom-out 3 | accepted | The two-paths table, the journeys row and 5.4 |
| L7 | Packs pinned by hash, and pack hashes in authority records, go beyond "identity first"; no repository owns the pack; a pin ages at every model edit | zoom-out 6; structural 6 | accepted | Names only for now. C12 and 5.8 |
| L8 | Four grant mechanisms; D17 named a question; two revocation regimes | structural 1, 2 | accepted | D17 names the target, the delegation grant held by SEA-Forge, and one revocation regime |
| L9 | "None of it is built" was wrong: `grant.create`, `grant.revoke` and `grant.redelegate` are reserved rows, and granting is P3 with separation of duty | implementation-readiness 1 | accepted | Three corrections. D14 now asks who may give a desk grant in a one-person Cell |
| L10 | A listed row refused for want of a grant is `grant_required`, not PX | implementation-readiness 5 | accepted | The off-state bullet and the increment 1 test |
| L11 | The record checks are contract validators with no runtime caller; the door verifier is new code; enrollment has no row; the manifest bump belongs in increment 1's gate | implementation-readiness 2, 4 | accepted | Text corrected; increment 1's gate amended |
| L12 | The statement about the SDK version gate was inconsistent, and partly stale after today's commits | implementation-readiness 3 | accepted | 5.5 corrected; the staging pins the ticket state |
| L13 | Rule 14 cannot extend the delegation audit record as it stands: it is written only for a delegated actor, and Horizon wraps only `decide` | structural 7 | accepted | Rule 14 narrowed to granted operations; two items added for `/egm-draft` |
| L14 | A file-backed panel is owned as a panel, and its record is immortal while the file can be deleted | structural 5 | accepted | 5.9; the increment 2 test: a deleted file leaves the panel unavailable |
| L15 | Two desk paths harden, and default off with an unresolved issuer host leaves rules as the only guards | structural 3 | accepted in part | Rule 16: no edit feature is added to a panel. D15 stays a gate for increment 1. The duality is the price of "default off" and is put to the owner with D13 |
| L16 | "Enrollment" already names enrolling a phone | structural 8 | accepted | The definition and D16 |
| L17 | The credential channel at the door is undecided; the reserved-field list names neither `execution_ref` nor `delegation_ref` | implementation-readiness 6 | accepted | Two items for `/egm-draft` |
| L18 | OKF frontmatter in increment 2 came before its own trigger | zoom-out 9 | accepted | Moved to the declaration of the first bundle (D6) |

Checked by the migration reviewer and found consistent with the brief, so unchanged: "default
off" is expressible with the fail-closed patterns Horizon has (`issuer.ts:6-14`;
`delegating-authority.ts:37`); the issuer profile, the policy and the record contract need no
edit; rollback is safe; the grant is the smallest in kind that the frozen contract allows.

### Errors in the second revision that the review found

| Error | Found by | Correction |
|---|---|---|
| D14 proposed class P1 for the granted write | zoom-out 1 | P2; C13 |
| "None of it is built" | implementation-readiness 1 | The contract defines three reserved grant rows; none is built |
| A refused granted call "is refused as PX" | implementation-readiness 5 | `grant_required` once a row exists |
| A journal beside each file | zoom-out 4; structural 4 | Dropped |
| Child grants | zoom-out 2 | Dropped until a journey needs them |
| `answer.route` and `ask.withdraw` as a read-only-step door fix | zoom-out 8; the lead's check | They are P2 rows; they move under the grant |
| Increment 2 "waits for the SDK version gate (#137)" | implementation-readiness 3 | The gate has partly landed; the ticket state is pinned at implementation time |
| The ideolect recommendation included packs pinned by hash | zoom-out 6; structural 6 | Names only |

### Code re-read for this section

All on `hz-int` at `1734c58` unless noted.

| Claim checked | Result | Anchor |
|---|---|---|
| An agent execution holds a delegation exactly when the operation is governed | holds | `src/contracts/identity/records.ts:616-621` |
| The offline window applies to P0 and P1; P2 and P3 are never offline; a grant over P1 and P2 operations lasts at most eight hours | holds | `contracts/identity/v1/policy.yaml:19-20, 30, 34` |
| `grant.create` and `grant.revoke` are reserved P3 rows with an independent approver; `grant.redelegate` is reserved and narrowing only | holds | `contracts/identity/v1/operations.yaml:678-679, 739-750` |
| `grant_required` and `authority_unavailable` are catalog refusal codes | holds | `operations.yaml:1914-1922` |
| `answer.route` is a P2 row executed by the registered agent, and is refused at the freeze | holds | `operations.yaml:543-558`; `src/app.ts:2630-2635` |
| A host with no qualified issuer runs without agent authority | holds | `src/contracts/identity/issuer.ts:6-14` |
| The record checks have no runtime caller under `src` | holds by search: definitions only | `src/contracts/identity/records.ts:471, 790-797` |
| The reserved-field list names neither `execution_ref` nor `delegation_ref` | holds | `src/contracts/identity/reserved-fields.ts:23-53` |
| Refusals are recorded with who was refused | holds | `src/capabilities/refusals.ts:1-26` |
| "Enrollment" is used for enrolling a phone | holds | `src/remote/enrollment.ts:1-10` |
| A panel owned by another key is refused | holds | `src/ui/desk/panels-model.ts:210, 261` |
| Workbench revokes a grant by one compare-and-swap batch of suspensions | holds (`cwb-int` at `90658c9`) | `src/capabilities/authorityGrants.ts:100-112` |
| Workbench's `verify` runs no version check | holds (`cwb-int`) | `package.json:11` |

### Owner ruling after the second review

R3, 2026-12-03: "thats why the desk defaults with grant off, the human must grant use of it (within
the human's authority)". It answers cluster L9's open question. D14 is resolved as C15 of the
brief: a desk grant is the operator's own bounded grant of use, given by one verified person, and
gets its own row rather than following the catalog's P3 grant rows. The lead's reading of the
ruling is marked as such in `recon/first-hand-checks.md`.
