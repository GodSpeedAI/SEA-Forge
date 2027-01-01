#!/usr/bin/env python3
"""The frozen acceptance contract of the federated-organization mission, and its conformance check.

    matrix.py build    write requirements.json from the table below (refused once FROZEN.json exists and differs)
    matrix.py freeze APPROVER   record the digest of every criterion, and who approved them
    matrix.py check    fail if a criterion changed after the freeze, evidence is missing, or a requirement is not VERIFIED
    matrix.py report   print coverage

Status and evidence live in settlement.json, so settling a requirement never touches its criterion.
"""
import hashlib, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPOS = HERE.parents[2]
STATUSES = {"VERIFIED", "IMPLEMENTED BUT UNVERIFIED", "PARTIALLY IMPLEMENTED", "MISSING", "FAILED", "EXTERNALLY BLOCKED"}
REPO_KEYS = {"sea-forge", "domainforge", "cognate-workbench", "horizon"}
FIELDS = ("id", "source", "subsystem", "behavior", "criterion", "evidence_required", "method", "depends_on")

# id | source (M1 = original mission section, M2 = closure mission section) | subsystem | observable behavior | acceptance criterion | evidence | method | depends on
TABLE = """
DISC-1|M1.2|all|A capability map says what is operational, disconnected, unverified, duplicated or absent|Covers every subsystem named in M1 section 2; every row has a file reference, names the closest existing mechanism and is true of the final revision; the reviewer checks a sample against the code|capability map with file references, sample check|review|
ARCH-1|M1.3 M2.5|all|No second orchestration framework, database, broker, control plane, inbox or frontend app, and no competing copy of a mechanism named in M1 section 3|No new service, store or orchestration dependency in the final diffs; every duplicate found in the capability map is merged, or kept with a stated difference in meaning that the reviewer accepts|dependency diff, duplicate list, review|review|DISC-1
ARCH-2|M1.3 M2.16|Workbench|Works offline and light for one person, with any suitable model|A clean install with no SEA-Forge, NATS, Tailscale or database server running takes a team to a settled case; the worker still cannot settle its own work; startup time and memory are recorded and no worse than the release before this mission beyond a stated tolerance; the same case also settles with a model from a second provider or a local model|clean-install run, measurements|integration|
ARCH-3|M2.5|SEA-Forge|One governance authority|No code outside SEA-Forge decides that a consequential cross-cell action is authorized; Workbench limits only narrow; with governance off, consequential cross-cell work is refused and not silently allowed|code trace, live test, review|review|FED-2 FED-9
TWIN-1|M1.4|DomainForge|Actors, relations, roles, teams, duties, commitments, authority, resources, capacities, dependencies, processes and evidence rules come from one checked .sea model|Each listed kind is present in the reference model and read by running code; Workbench and Horizon project the same model text and agree on its digest; an invalid model is refused|conformance test, code trace|test|
TWIN-2|M1.4|Workbench|The twin is updated from actual execution|Observed state, commitments, resource use, settlements and history shown for a team are derived from its case and evidence records, not entered; running a case changes them and hand editing the view cannot|integration run|integration|TWIN-1
TWIN-3|M1.4|Workbench, Horizon|Declared, observed, inferred and hypothetical state are told apart|Each fact about the organization served to people or agents carries one of the four; a simulated or inferred one can never be stored or shown as observed or settled|test on the served data and view|test|
TWIN-4|M1.4|Workbench, Horizon|Possible changes can be explored before they are executed|Both a person and an orchestrator can simulate a change; the consequences are computed from the current model and observed state, differ when that state differs, and leave the live organization unchanged|test and run|integration|TWIN-1
TWIN-5|M1.4|Workbench|Authorized agents can discover organizational state|An agent with permission can list teams, duties, capabilities and limits; one without cannot|test|test
TWIN-6|M2.8 M1.4|DomainForge, Workbench|The twin takes part in operational decisions|Changing only the model or observed state, such as a dependency, capacity or decision right, changes which team gets work, whether it starts or who must decide, in the production path|test and run|integration|TWIN-1 TWIN-2
MAND-1|M1.5|Workbench|A mandate has direction, owner, conditions, envelope, resource and payment limits, intervention, end and evidence rules, and they are enforced|A mandate missing any is refused; reaching a resource or payment limit stops new spending, an intervention condition raises a matter in Needs You, an end condition ends it, and unmet evidence rules prevent settlement|test for each rule|test|
MAND-2|M1.5|Workbench|A mandate makes finite, separately settled cases|Two events give two cases with their own settlements|integration run|integration
MAND-3|M1.5|Workbench|Dormant teams cost nothing|No model call while dormant over a stated and measured idle period; the next matching event wakes the same team and a non-matching one does not|call count from a real run|integration|
MAND-4|M1.5|Workbench|Expiry, revision and termination are enforced|After expiry or termination nothing new starts and a case under way starts no further step without fresh authority; after a revision new steps follow the new terms and the old terms stay in history|test|test|
MAND-5|M2.7|Workbench|An agent may propose a new standing responsibility|A model-backed agent in a real case makes the proposal; it is held in the twin as proposed, reaches a person as a decision bound to its exact text, and starts nothing before; approval and rejection both work|integration run|integration|MAND-7 MAND-8
MAND-6|M2.7|Workbench|An agent may propose revision, reassignment or retirement of a responsibility|Each of the three is proposed by an agent, decided by a person, and takes effect only then|integration run|integration
MAND-7|M2.7|Workbench|A proposal must be justified and must not duplicate|A proposal is refused when its cited occurrences are too few, do not exist in the records or do not match the concern, or when the concern is already covered, with the covering team named|test|test|
MAND-8|M2.7|Workbench|The five discovery questions are answered before proposing and decide what happens|The record answers: covered by a duty, team able to, temporary fix enough, standing duty cheaper, authority needed, each derived from records; test cases show each answer leading to its own outcome, and most do not create a duty|test and run|integration|
MAND-9|M2.7|Workbench|Changes already inside delegated authority need no person|A retirement or tightening allowed by a standing permission applies without a person and is recorded; anything wider asks|test|test
MAND-10|M2.7|Workbench, Horizon|Full lifecycle by an agent|One run with model-backed agents through production paths: recurring problem found in records, duty proposed, approved in Needs You, activated, answers a later event and settles it, then its revision or retirement proposed on evidence and decided|integration run|integration|MAND-5 MAND-6
MAND-11|M2.7|Workbench|Working groups, routines, delegated work, capability and resource needs, and removal of redundant activity can be proposed|Each of the six is proposed by an agent by the same path, is held in the twin as proposed, takes effect only after the needed authority, and then changes how work runs|test, one model-backed run|integration|
ORCH-1|M1.6|Workbench|Teams of teams at more than two levels|A case passes through three organizational levels and settles; the orchestrator at each level splits and delegates the work itself within its own limits, and each level is checked by someone else|integration run|integration|
ORCH-2|M1.6|Workbench|Team identity outlives sessions|Same team, duty and history after a full restart|integration run|integration
ORCH-3|M1.6 M2.11|Workbench|A replaced worker or lead keeps continuity but not authority|Both a worker and a lead are replaced in the middle of a case; the case goes on from its records, the new holder's limits apply, and the old holder's late result or command is refused|test|test|
ORCH-4|M1.6|Workbench|Human-only, agent-only and mixed teams use one model|One case of each kind settles through the same code path|test|test
ORCH-5|M1.6|Workbench|Orchestrators form and dissolve working groups|An orchestrator within its authority forms a temporary team without a person, it does real work, it is dissolved, it can start nothing afterwards, and its record stays; forming one outside its authority is refused or escalated|integration run|integration|
ORCH-6|M1.6|Workbench|Orchestrators choose suitable models and tools within permission|A role filled by capability picks an eligible holder; an ineligible one is refused|test|test
ORCH-7|M1.6|Workbench|Orchestrators organize work themselves within their limits|In real cases a model-backed orchestrator splits a direction, finds an existing team by capability, delegates, takes on and releases a worker, asks another team for help, changes its approach after a failed step and reports an unresolved dependency; each act outside its limits is refused|run record, negative tests|integration|TWIN-5
NERV-1|M1.7|Workbench|Events and schedules start work|A repository change, a failed check, an incoming request or customer problem, a metric reading, a recurring failure, an outside dependency change and a schedule each open one case for the owning team through the production path|test and run|integration|
NERV-2|M1.7|Workbench|No duplicate ownership, loops, fan-out, needless polling or uncontrolled spending|Repeated events, circular teams and floods stay within stated limits on cases, depth and spending; nothing is lost without a record; idle polling is measured and makes no model call|test|test|
NERV-3|M1.7|Workbench|Conditions other than numbers are sensed: missed commitment, expired authority, exhausted resource|Each of the three produces one matter or case, once|test|test
NERV-4|M1.7|Workbench|Requests, commitments and settlements between teams are canonical state|They can be read from case records after all messages are gone|test|test
NERV-5|M1.7|Workbench, Horizon|Talk between agents stays out of human conversations but can be inspected|During a multi-team run no agent-to-agent message appears in a person's conversation or Needs You, and all of them can be opened from an existing inspection surface|integration run, browser run|integration|
FED-1|M1.8 M2.6|Workbench, SEA-Forge|Enrolment is documented and reproducible|Someone other than the author, following only the document and release-form packages on a machine or account with no earlier setup, gets a working second cell; the organization model and teams are not rewritten|run log|integration|REL-2
FED-2|M2.5|SEA-Forge|Authorized remote delegation runs|SEA-Forge on both sides records an allow for the exact request before it leaves and before work starts|SEA-Forge ledger entries from a run|integration
FED-3|M2.5 M1.8|SEA-Forge|Unauthorized delegation is refused at the executing boundary|A correctly signed request from an enrolled cell that the executing cell's own SEA-Forge policy does not allow starts nothing, even when the asking cell allowed it; the refusal is recorded and told to the asker|live test|test|FED-2
FED-4|M2.5|SEA-Forge|Scope is preserved|A request for another team, or more than was allowed, is refused; a handed-on case cannot gain scope|live test|test
FED-5|M2.5|SEA-Forge|Expiry and revocation stop work|After revocation or expiry in SEA-Forge no further step of a remote case starts, and both sides say so|live test|test
FED-6|M2.5|SEA-Forge|Approvals are bound to the operation|An escalated remote request waits; approval lets exactly that request run once; it cannot be used for another|live test|test
FED-7|M2.5|SEA-Forge|Evidence and settlement keep their origin|The result cites the decision, evidence and settlement records of the executing cell; the asking cell checks them before it accepts, and refuses a result whose records are missing, altered or belong to another request|live test and run|integration|FED-2
FED-8|M2.5|Workbench|Interruption and repeat are safe|Each side is killed before start, during work and before the result is delivered, and requests and results are sent again; each time there is one case, one consequential act and one settlement|live test and run|integration|
FED-9|M2.5 M1.8|SEA-Forge|Unreachable authority is not permission|With SEA-Forge stopped nothing without a valid earlier decision starts, the matter waits visibly, and it goes on when SEA-Forge is back; any work done offline stays inside an earlier decision that is unexpired and enforceable|live test|test|
FED-10|M2.6|Workbench|The documented tailscale serve path works between two physical machines|On the final revision with SEA-Forge on both sides: enrol, ask, work, interrupt the network and restart a cell, reconnect, recover and settle over https from tailscale serve, using only documented steps|run on laptop and Jetson|integration|FED-2
FED-11|M1.8|Workbench|Giving up is told|A cell that gives up or loses a case tells the other, which records it|test|test
FED-12|M1.8 M2.6|Workbench|Resource limits and leases hold across cells|Two cells ask at once for the last unit of a shared resource and exactly one gets it; a lease held by a lost cell is released by a stated rule and never held twice|test|test|
FED-13|M1.8|Workbench|Credentials can be renewed and withdrawn|A withdrawn or expired cell is refused; a renewed one goes on without redefining teams|test|test
FED-14|M1.8|Workbench|Topology is separate from organization|One team works on two cells, one cell hosts two teams, and a role moves to another machine, all without changing the organization's model|test and run|integration|
FED-15|M1.8|Workbench, SEA-Forge|Cells and their capabilities and resources can be discovered|An authorized orchestrator finds an enrolled cell, its offered capabilities and its free resources and uses that to place work; stale or withdrawn offers are not used, and an unauthorized caller sees nothing|test and run|integration|FED-2
FED-16|M2.6 M1.8|Workbench|The chosen design gives the required distributed behavior|Each of the ten properties in M2 section 6 has a passing test on the real transport, including a long disconnection with work queued on both sides, a flood that is held back and a third cell; the choice about NATS and JetStream is checked against these results and any gap is fixed in the existing mechanism|test list, decision record|integration|FED-8 FED-9 FED-12
HUM-1|M1.9|Horizon|Needs You is the only place for decisions|Each of the eight kinds in M1 section 9 is raised by the running system, appears there once and can be resolved there; no other surface keeps its own decision list|test for each kind, review|integration|
HUM-2|M1.9|Horizon|A decision shows alternatives, consequences, evidence and a recommendation|All present for a proposal, a conflict and an escalation|browser run|integration
HUM-3|M1.9|Horizon|Approval binds to the exact operation|An answer to a matter that has since changed is refused|test|test
HUM-4|M1.9|Horizon|A person can go from a concern to team, mandate, work, trajectory, authority and evidence|Each link is followed in a browser on live data|browser run|integration
HUM-5|M1.9|Horizon|Calm for three agents, readable for thousands|With three agents the page shows no enterprise-scale views or empty panels; with 3,000 teams it shows matters and groups, not thousands of rows, and answers in under a second; both checked while work is under way|browser runs at both sizes|integration|
HUM-6|M2.9|Workbench|Standing responsibilities can be found, read, proposed, approved, paused, revised and ended in Workbench|All of the section 9 journeys done in a browser against the same service Horizon uses|browser run|integration
HUM-7|M2.9|both|One mandate system|Both products read and write the same records through the same capabilities; a change in one shows in the other|integration run|integration
HUM-8|M2.9 M1.9|Horizon|Stewardship journeys work in Horizon|In a browser on live data a person sets a direction, and finds, reads, proposes, approves, rejects, pauses, revises and ends a responsibility, sees its owner, authority, active or dormant state, triggers, limits, cases and evidence, and understands a failure and its recovery|browser run|integration|HUM-7
EVID-1|M1.10|Workbench|Whoever did the work cannot settle it|Refused in one team, across teams and across machines|test|test
EVID-2|M1.10|Workbench, Horizon|Claims lead to their evidence|From a settled claim a person reaches the criterion, the check, who made it, what it rested on, and its limits and uncertainty; a claim whose evidence is missing, failed or altered is not shown as verified|browser run, negative test|integration|
EVID-3|M1.10|Workbench|Proposed, done, settled, accepted and allowed stay apart|No view or record merges them|review and test|review
EVID-4|M1.10 M2.5|RealityTrace, CEP, Workbench|Settlement uses the canonical evidence and evaluation mechanisms|For a real settled case the runtime trace shows expectations fixed before the work, bound to observations through RealityTrace, and evaluation criteria kept in CEP form; changing the criterion or observation afterwards is detected|runtime trace, negative test|integration|
CONF-1|M1.11|Workbench|Competing resource demands surface|One matter, with who may decide it|test|test
CONF-2|M2.8|DomainForge, Workbench|Teams with no shared resource or purpose but incompatible effects are found|Two such teams are found through the twin's relations before the harm is done, with the evidence shown; removing the relation or effect from the records removes the finding|test and run|integration|TWIN-1
CONF-3|M2.8|Workbench|The classes in section 8 are covered|Each of the fourteen classes has a detecting case and a near case that must not trigger; classes that need interpretation are found by a real model from ordinary text with no explicit marker; some cases are written by someone other than the implementer and kept unseen until the test, and misses and false alarms are reported|test, model-backed run|integration|
CONF-4|M2.8|Workbench|Observed, inferred and hypothetical conflicts are told apart|Inferred ones carry evidence and uncertainty and never act by themselves|test|test
CONF-5|M2.8|Workbench, Horizon|A conflict is resolved and settled by someone else|One run on two teams that share neither resource nor purpose: conflict found, deciding authority named from the twin, answer coordinated and carried out in both teams' work, result settled by neither team|integration run|integration|CONF-2
CONF-6|M1.11|Workbench|Existing policy settles what it covers, and negotiation is bounded|A standing priority resolves the conflict with no person; repeating it gives no new matter; talk between teams stops at a stated limit and then settles or escalates once, and no extra agents are started to handle the conflict|test|test|
CONF-7|M2.8|Horizon|Candidate resolutions can be simulated|A resolution is tried on the twin and its effect on both teams shown as hypothetical|test|test
BUR-1|M1.12|Workbench|Organizational bureaucracy is found and can be removed|Each of the ten kinds listed in M1 section 12 has a case found from records and a near case that must not trigger; each finding gives one evidence-bearing proposal to simplify or remove, and at least one is applied and the burden measured before and after|test and run|integration|
BUR-2|M1.12|Workbench|Agents cannot change the criteria or safeguards that judge them|A proposal from a team that would widen its own authority, loosen its criteria or bypass a safeguard is never applied without an authorized person, including through a standing permission, another team or another cell|test|test|
BUR-3|M1.12|Workbench|Stable judgments move to cheaper fixed checks|One recurring judgment with enough recorded agreement is moved from a model or person to a deterministic check through governed adoption; cost before and after is reported, unfamiliar cases still escalate, and it can be reversed|run, records|integration|IMP-1
IMP-1|M2.10|Workbench|Improvement is measured on real records|Before any evaluation these are frozen with a digest: situation classes, baseline from authorized GodSpeed records, separate development and held-out parts, acceptance and non-inferiority criteria, recovery and rollback needs, and the authority that applies|frozen study files with dates|study|
IMP-2|M2.10|Workbench|The cause is diagnosed|The burden is assigned to a cause from the list in M2 section 10, with record evidence for it and reasons against the other likely causes|study|study|IMP-1
IMP-3|M2.10|Workbench|The candidate is judged on held-out records|All seven measures in M2 section 10 are reported against the baseline and frozen criteria; legitimate escalations that were suppressed are counted and fail the candidate beyond the frozen limit; the status given is no higher than the evidence allows; the earlier 40 to 10 result stays labelled synthetic|study result|study|IMP-1
IMP-4|M2.10|Workbench|It is used and can be rolled back|The change is applied through governed adoption in bounded real use, its actual effect on burden and settlement is measured there, and it is undone with the earlier behavior restored|run|integration|IMP-3
SCALE-1|M1.13 M2.13|Workbench|3 to 30,000 participants after integration|The workload runs at 3, 30, 300, 3,000 and 30,000 on the final code with authority, evidence and coordination on; event throughput, queue, event and coordination latency are given as p50, p95, p99 and maximum, and compared with the earlier results only where the workload is the same|benchmark|benchmark|
SCALE-2|M2.13|Workbench, SEA-Forge|Authority, evidence and settlement costs are measured apart|Latency and resource use with and without real SEA-Forge decisions, and separately for evidence and settlement, under more than one load level|benchmark|benchmark|FED-2
SCALE-3|M2.13|Workbench|Bursts, contention, backpressure, degraded conditions and recovery are measured|Each is run at 3,000 participants or more, with latency distribution and time to recover and reconcile reported, and nothing lost or repeated|benchmark|benchmark|
SCALE-4|M1.13|Workbench|Communication does not grow faster than work|Messages, reads and writes per settled case at 30,000 are no more than 1.5 times those at 30, and existing teams' p95 latency when others are added is reported; any faster growth is explained and fixed|benchmark|benchmark|SCALE-1
SCALE-5|M1.13|Workbench, SEA-Forge|Scaling is judged by useful work and burden|At every size these are reported: useful settled cases, cost per independently settled case, human interventions per settled case, coordination and administrative work relative to productive work, and processor, memory and storage use; unauthorized requests mixed into the load are all refused|benchmark|benchmark|SCALE-1
SCALE-6|M1.13 M2.13|Workbench|Bottlenecks are found and improved, and claims stay honest|The main bottleneck is named from measurements and improved with a before and after result, without weakening authority, settlement or recovery; simulated results are labelled and make no claim about large-scale thinking quality|benchmark, review|benchmark|SCALE-1 SCALE-3
JRN-A|M1.14 M2.12|all|Journey A, one person|On the final revision a person states a direction to the orchestrator in Horizon, model-backed agents in a small team do the work through Cognate, a needed decision is answered in Needs You, and the result is settled by someone else with evidence the person can open|run record|integration|
JRN-B|M1.14 M2.12|all|Journey B, lasting work|On the final revision a person sets up a duty, the model-backed team does first work, goes dormant with no model calls, wakes on a real later event, responds, and that case is settled independently|run record|integration|
JRN-C|M1.14 M2.12|all|Journey C, teams coordinate|On the final revision two existing model-backed teams find an overlap or dependency they were not told about, coordinate through canonical requests, and settle it or raise one actual decision|run record|integration|
JRN-D|M1.14 M2.12|all|Journey D, another cell|On the final revision model-backed agents complete delegated work on another cell with SEA-Forge on both sides; identity, scope, approved context and evidence are checked at start, during work and at settlement|run record|integration|FED-2
JRN-E|M1.14 M2.12|all|Journey E, failure and recovery|Coordinator, worker, network and cell are each interrupted during live model-backed work on the final revision; each recovers, reconciles or suspends safely, with no repeated act and no wider authority|run record|integration|
JRN-F|M1.14 M2.12|all|Journey F, improvement|On the final revision a model-backed team finds a recurring inefficiency in records and proposes a bounded change; another party evaluates it against criteria set beforehand; burden falls and settlement reliability holds|run record|integration|
JRN-G|M1.14 M2.12|all|Journey G, GodSpeed AI as an organization|At least four standing duties over product, research, operations and improvement run together under one person on the final revision with model-backed agents, using real GodSpeed repositories or records; at least one matter crosses teams, one is settled without the person, one needs the person, and one act outside authority is refused|run record|integration|
JRN-V|M2.12|all|Varied conditions and complete run records|The runs together cover at least two values of each of the nine variations in M2 section 12; each record holds trace, model identity, revisions, conditions, evidence and settlement; test actors standing in for people are marked and never called usability evidence|run matrix, run records|integration|JRN-A JRN-B JRN-C JRN-D JRN-E JRN-F JRN-G
UX-1|M2.33 discoverability|Horizon, Workbench|New capabilities can be found without being told|A test actor given only the intention finds each capability of this mission from the start screen, with no document|browser run by an actor that did not build it|integration
UX-2|M2.21 M2.33 comprehension|Horizon, Workbench|Every changed screen answers where, what, why, what needs me, what next, what if, and how to recover|An independent critic who has read no design notes answers all seven from each running screen alone, and the answers match the records behind it|critic record with answers and matching records|review|
UX-3|M2.27 M2.33 efficiency|Horizon, Workbench|Frequent intentions take at most three meaningful actions, at low total burden|The recovered benchmark, extended with the journeys of this mission, gives the action count and the other costs listed in M2 section 27 for each journey before and after; no step is hidden in a large form, crowded menu or unclear command, and no needed consent is removed; each journey above three has a written reason the critic accepts|benchmark result, critic check|benchmark|
UX-4|M2.24|Horizon|Needs You says what happened, why me, who asks, stakes, advice, alternatives, what if nothing, evidence|All eight are present and true for each of the eight kinds in M2 section 24, and the kinds can be told apart; the first look shows only what is needed to choose, with the rest one step away; a burst of related and repeated requests becomes one item, and no request that needs human authority is dropped or hidden by this|browser run and burst test|integration|HUM-1
UX-5|M2.25|Horizon|A responsibility is set up in one's own words and read at a glance|Stated in ordinary words to a real model, inspected with its boundaries, and approved without a scheduling, event or orchestration term; its view shows promise, holder, trigger, limits, authority, results, last act, health and how to change, pause or retire it; dormant looks calm, failed offers a way back that works, and an agent's proposal reads as a reasoned recommendation|browser run, critic check|integration|
UX-6|M2.22|Horizon|The organization can be walked through without losing one's place|On live data a person goes from overview to team, duty, work, artifact, decision and evidence and back with place and selection kept; from there the person can learn what the organization is doing, why, how activities relate and what a change would do; the spatial views show commitments, dependencies and conflicts that can be opened, not only an org chart|browser run, critic check|integration|TWIN-4
UX-7|M2.26 M2.33 consistency|Horizon, Workbench|The same intention is expressed the same way|A table of the seventeen patterns for both products, checked in the running apps, with every difference removed or given a reason the critic accepts; the same state and operation has the same name and meaning in both, taken from the shared interaction model and not redefined in a screen|audit and tests|review|
UX-8|M2.20 M2.28 M2.33 visual|Horizon, Workbench|Rendered surfaces survive independent criticism|No material finding is left after a critic checks every changed screen against the improve and avoid lists in M2 section 28, in light and dark, wide and narrow, empty, loading, error, focus, selected, disabled and dense states; the findings from the design skills used are recorded with what was changed; the existing visual identity is kept and unrelated mature parts are not redesigned|critic record with screenshots, skill findings|review|
UX-9|M2.29|Horizon, Workbench|Interaction is dependable|Each of the fourteen items in M2 section 29 is exercised in the running products; during long agent work the screen correctly says working, waiting, blocked or broken when each is really caused; no progress figure appears that the runtime does not have; cancel really stops the work|browser run|integration|
UX-10|M2.30 M2.33 responsiveness|Horizon, Workbench|Fast under load|All ten items in M2 section 30 are measured before and after with real background work, a 3,000-team model and long histories; limits are written down before measuring; typing and switching answer within 100 ms at the 95th percentile, nothing else is worse than before beyond the stated tolerance, main interactions do not wait on a model or unrelated network call, and idle use is near zero|measurements before and after|benchmark|
UX-11|M2.33 accessibility|Horizon, Workbench|Usable by keyboard and assistive tools|Automated checks report no serious fault on changed screens in both themes, every journey can be done by keyboard, reduced motion is respected|test and browser run|test
UX-12|M2.33 recoverability|Horizon, Workbench|People can understand and get out of failures|Six different failures are really caused in the running system, including a stopped agent, lost connection, unreachable authority and failed responsibility; each says what happened, what is safe and one way on, and a test actor who did not build it follows that way to recovery|browser run|integration|
UX-13|M2.33 trust|Horizon, Workbench|Authority, evidence and doubt are shown truthfully|Nothing reads as settled, allowed or observed when the records say otherwise|test and critic record|test
UX-14|M2.31 M2.35|Horizon, Workbench|Six personas walk the running products|All six personas, the seven journeys and the new material journeys are walked in the real apps on live data, including empty, error, degraded, dense and recovery states; the developer completes a real code change in Workbench and the founder directs the organization in Horizon without falling back to another tool; captures are looked at, problems listed and corrected, and the journeys walked again; simulated users are labelled as such|browser runs, captures, problem list with fixes|integration|JRN-A JRN-B JRN-C JRN-D JRN-E JRN-F JRN-G
UX-15|M2.32|Horizon, Workbench|An independent critic works in the running products|A critic who implemented nothing uses the running final products from the four perspectives and looks for each of the ten faults in M2 section 32; every finding names an interaction and a screenshot; all material ones are corrected and seen again by the critic, repeated until only minor ones are left|critic record for each round|review|
UX-16|M2.34|Horizon, Workbench|What was learned stays in the products|Shared components, interaction contracts, journeys, benchmark, accessibility and visual checks, guidance and agent design skills are extended in place where justified, with no second design system; the new checks run in the normal test suite, and a deliberately broken screen fails them|merged diffs, failing-check demonstration|review|
UX-17|M2.21 M2.23 M2.33 progressive disclosure|Horizon, Workbench|Complexity shows only when it matters|On every changed screen, information that exists, is relevant, needs attention or needs a decision has clearly different prominence; ordinary work shows no infrastructure or theory terms; a technical user can still reach the routing, topology, policy and trace detail from the thing it explains|critic record, wording check, browser run|review|
UX-18|M2.23|Horizon|Ordinary intentions become understandable proposals and actions|Each of the nine intentions in M2 section 23, typed in varied ordinary words to a real model on live data, gives a fitting answer, proposal, responsibility or action with evidence; none needs a graph, message route, topology or policy engine to be set up by hand, and an unclear request leads to a short question and not a wrong action|browser runs with model identity|integration|
UX-19|M2.19 M2.33|Horizon, Workbench|Each experience dimension is a gate of its own|All twelve dimensions in M2 section 33, including cognitive ergonomics and integration, have their own evidence and verdict on the final revision, with baseline and final measures where they can be taken; none is averaged with another; one broken primary journey blocks release; automated checks and simulated users are not called human usability studies|dimension table with evidence, critic verdict|review|UX-14 UX-15
PRIV-1|M2.4|all|The disclosure is recorded and contained first|Paths, providers, categories, confirmed against possible, possibly exposed credentials and owner actions are written down without private content; containment is dated before any further external model call; what providers kept is stated as unknown where it cannot be shown|incident record|review|
PRIV-2|M2.4|Workbench|It cannot happen again by configuration|The history plugin is shown to be inactive on every model path in use; a model call carrying context that was not assembled for it is refused or impossible, shown by a test that plants such a source and inspects the actual outgoing request|test, request capture|test|
PRIV-3|M2.4|SEA-Forge|What may go to which provider is an enforced decision|A provider not allowed for a class of information is refused before anything is sent|live test|test
VER-1|M2.14|all|Final changes are independently reviewed|A reviewer other than the implementer reads the actual final diffs of every changed repository against all eleven topics in M2 section 14; every material finding is fixed and rechecked, and changes made after the review are reviewed too|review record with commit ids|review|
VER-2|M2.3|all|The criteria are complete and approved by someone else before implementation|Every row has all eleven fields of M2 section 3, including implementation location, current status and dependencies; approval is recorded with the digest and is earlier than the first correcting change; any later change to a criterion fails the check|FROZEN.json, requirements and settlement files|review|
VER-3|M2.5 M2.12 M2.1|SEA-Forge, all|Existing and cross-repository tests pass|Affected SEA-Forge tests, Workbench live SEA-Forge suites, institution conformance and the regression suites of every changed repository pass on final revisions, run separately from the model journeys; skipped tests are listed with a reason and none hides a requirement|test logs|test|
VER-4|M2.14|all|Duties in verification are separate|For each requirement the record names who implemented, who approved the criterion, who produced the evidence, who reviewed and who accepted; no requirement is VERIFIED by its implementer alone, and the check fails if it is|settlement file, check test|review|
VER-5|M2.18 M2.2 M2.35|all|The completion gate is applied honestly|The report gives verified mission coverage and the six other figures in M2 section 18 from the frozen matrix; every VERIFIED row has its own evidence on the final revision; completion is declared only at 100 percent, including the UX rows, with no open material defect, and otherwise the mission is reported incomplete with each blocker, attempts made and the remaining step|check output, final report|review|VER-2 UX-19
VER-6|M2.11|all|Every capability in the M2 section 11 list is traced through the running system|Each of the twenty-one has a trace from entry point to settled effect on the final revision, made by someone other than its implementer; types, screens or documents alone do not count, and every gap found is fixed|trace list with run ids|review|
DUR-1|M2.15|all|Evidence is durable and usable by others|All twelve kinds of artifact in M2 section 15 are committed, or referenced, without private material and tied to commits; a fresh agent given only the committed files reruns the check and a sample of the verifications|merged commit, fresh-agent run log|review|
DUR-2|M2.15|all|Lessons became checks|Each recurring lesson has a test, contract or check that would catch it|list with test names|review
DOC-1|M1.16|all|Installation and use are documented|Guides match the final behavior; commands in them were run|docs diff, run log|review
DOC-2|M1.16|all|What was reused, extended, consolidated and new, and what is real or simulated|The record matches the final diffs and gives commands, revisions, results, benchmark conditions and limits; each result is marked as real infrastructure, real model or simulation|record|review|
REL-1|M2.16|all|Releases reflect the final code|Release pull requests, versions, pins and generated files agree with the merged code and are green|release checks|review
REL-2|M2.16|all|Clean install and upgrade work|Both done from release-form packages, not the development tree; after the upgrade earlier teams, duties, cases and settings are still there and a case settles|run log|integration|
"""

def rows():
    out = []
    for line in TABLE.strip().splitlines():
        part = [p.strip() for p in line.split("|")]
        assert len(part) in (7, 8), line
        out.append(dict(zip(FIELDS, (part + [""])[:8])))
    ids = [r["id"] for r in out]
    assert len(ids) == len(set(ids)), "an identifier is used twice"
    return out

def digest(row):
    return "sha256:" + hashlib.sha256(json.dumps({k: row[k] for k in FIELDS}, sort_keys=True).encode()).hexdigest()

def load(name, default):
    p = HERE / name
    return json.loads(p.read_text()) if p.exists() else default

def drift(check_published=True):
    frozen = load("FROZEN.json", None)
    if frozen is None:
        return ["the criteria are not frozen"]
    problems = []
    if not frozen.get("approved_by") or not frozen.get("at"):
        problems.append("FROZEN.json must record approved_by and at")
    was = frozen["criteria"]
    table_rows = rows()
    seen_table = set()
    now = {}
    for r in table_rows:
        rid = r.get("id")
        if rid in seen_table:
            problems.append(f"{rid}: duplicate criterion id in matrix.py")
        seen_table.add(rid)
        now[rid] = digest(r)
    for i in sorted(set(now) | set(was)):
        if now.get(i) != was.get(i):
            problems.append(f"{i}: criterion changed, added or removed after the freeze")
    if not check_published:
        return problems
    req_path = HERE / "requirements.json"
    if not req_path.exists():
        problems.append("requirements.json is missing")
    else:
        try:
            pub_rows = json.loads(req_path.read_text())
            if not isinstance(pub_rows, list):
                problems.append("requirements.json must contain a list of requirement objects")
            else:
                seen_pub = set()
                pub = {}
                for r in pub_rows:
                    rid = r.get("id") if isinstance(r, dict) else None
                    if not rid:
                        problems.append("requirements.json contains a row without an id")
                        continue
                    if rid in seen_pub:
                        problems.append(f"{rid}: duplicate id in requirements.json")
                    seen_pub.add(rid)
                    pub[rid] = digest(r)
                for i in sorted(set(pub) | set(was)):
                    if pub.get(i) != was.get(i):
                        problems.append(f"{i}: requirements.json differs from FROZEN.json")
        except Exception as exc:
            problems.append(f"requirements.json could not be parsed: {exc}")
    return problems

def defect_problems():
    path = HERE / "defects.json"
    if not path.exists():
        return ["defects.json is missing"], None
    try:
        data = json.loads(path.read_text())
    except Exception as exc:
        return [f"defects.json could not be parsed: {exc}"], None
    if not isinstance(data, dict):
        return ["defects.json must be an object"], None
    open_defects = data.get("open_material_defects")
    if not isinstance(open_defects, list):
        return ["defects.json must contain open_material_defects list"], None
    probs = [f"open material defect {d.get('id', '<unnamed>')}: {d.get('summary', '')}" for d in open_defects]
    return probs, open_defects

def declared_final_revisions():
    """The four final commits named in defects.json, or None. A partial or placeholder declaration is none."""
    try:
        data = load("defects.json", {})
    except ValueError:
        return None  # defect_problems reports the parse error
    revs = data.get("final_revisions") if isinstance(data, dict) else None
    if not isinstance(revs, dict) or set(revs) != REPO_KEYS:
        return None
    if not all(isinstance(v, str) and re.fullmatch(r"[0-9a-f]{7,40}", v) for v in revs.values()):
        return None
    return revs

def names_commit(text, sha):
    """A whole hexadecimal token is the commit; either side may abbreviate it, from its start only."""
    tokens = re.findall(r"(?<![0-9A-Za-z])[0-9a-f]{7,40}(?![0-9A-Za-z])", text)
    return any(t.startswith(sha) or sha.startswith(t) for t in tokens)

def assurance_problems(i, s, need):
    """Each needed kind has evidence of its own. One kind never stands in for another."""
    out, have = [], {}
    for e in s.get("evidence", []):
        if not isinstance(e, dict) or e.get("kind") not in need["kinds"] or not e.get("ref"):
            out.append(f"{i}: evidence without a kind and a reference: {e}")
            continue
        have.setdefault(e["kind"], []).append(e)
        if e["ref"].startswith("evidence/") and not (HERE / e["ref"].split("#")[0]).exists():
            out.append(f"{i}: {e['ref']} does not exist")
        if e["kind"] == "human" and not (e.get("person") and e.get("at") and e.get("said")):
            out.append(f"{i}: human acceptance needs the person, the time and what they said")
        if e["kind"] == "live-model" and not e.get("model"):
            out.append(f"{i}: a live-model run needs the name of the model")
    return out, [k for k in need["needs"][i] if k not in have]

def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "report"
    if cmd == "build":
        if (HERE / "FROZEN.json").exists():
            build_drift = drift(check_published=False)
            if build_drift:
                sys.exit("\n".join(build_drift))
        (HERE / "requirements.json").write_text(json.dumps(rows(), indent=1) + "\n")
        print(len(rows()), "requirements")
        return
    if cmd == "freeze":
        if (HERE / "FROZEN.json").exists():
            sys.exit("already frozen")
        (HERE / "FROZEN.json").write_text(json.dumps({"approved_by": sys.argv[2], "at": sys.argv[3], "criteria": {r["id"]: digest(r) for r in rows()}}, indent=1) + "\n")
        return
    criteria_drift = drift()
    settled, problems, need = load("settlement.json", {}), list(criteria_drift), load("assurance.json", None)
    frozen = load("FROZEN.json", {}) or {}
    approver = frozen.get("approved_by")
    d_probs, open_defects = defect_problems()
    problems += d_probs
    lacking = {}
    counts = {}
    attributed_ok = 0
    revision_aligned = 0
    blockers = []
    final_revs = declared_final_revisions()
    if final_revs is None:
        problems.append(f"defects.json must declare final_revisions as one commit SHA for each of {', '.join(sorted(REPO_KEYS))}")
    for r in rows():
        s = settled.get(r["id"], {"status": "MISSING"})
        if s["status"] not in STATUSES:
            problems.append(f"{r['id']}: unknown status {s['status']}")
        wrong, lacks = assurance_problems(r["id"], s, need)
        problems += wrong
        for k in lacks:
            lacking.setdefault(k, []).append(r["id"])
        # VER-2: 11 M2 section 3 fields (8 frozen fields + meaningful implementation, status, evidence).
        impl = str(s.get("implementation") or "").strip()
        impl_ok = bool(impl) and impl.lower() not in {"-", "tbd", "todo", "n/a", "none"}
        eleven_present = all(k in r for k in FIELDS) and impl_ok and all(k in s for k in ("implementation", "status", "evidence"))
        if not eleven_present:
            problems.append(f"{r['id']}: missing or placeholder M2 section 3 field" + (" (implementation)" if not impl_ok else ""))
        roles_ok = all(s.get(k) for k in ("implemented_by", "evidence_by", "verified_by", "accepted_by")) and bool(approver)
        independent_ok = bool(s.get("verified_by")) and s.get("verified_by") != s.get("implemented_by")
        if roles_ok and independent_ok:
            attributed_ok += 1
        rev_text = str(s.get("revision") or "")
        rev_ok = bool(final_revs) and all(names_commit(rev_text, sha) for sha in final_revs.values())
        if rev_ok:
            revision_aligned += 1
        if s["status"] == "VERIFIED":
            if lacks:
                problems.append(f"{r['id']}: VERIFIED without {', '.join(lacks)}")
            missing = [k for k in ("implementation", "evidence", "implemented_by", "evidence_by", "verified_by", "accepted_by", "revision") if not s.get(k)]
            if not impl_ok and "implementation" not in missing:
                missing.append("implementation (non-placeholder)")
            if not rev_ok:
                missing.append("revision (final commit SHAs)")
            if not approver:
                missing.append("criterion_approved_by (FROZEN.json)")
            if missing:
                problems.append(f"{r['id']}: VERIFIED needs {', '.join(missing)}")
            if s.get("verified_by") and s.get("verified_by") == s.get("implemented_by"):
                problems.append(f"{r['id']}: verified by whoever implemented it")
        else:
            blockers.append({
                "id": r["id"],
                "status": s["status"],
                "missing_assurance": lacks,
                "attempts": [str(e.get("ref")) for e in s.get("evidence", []) if isinstance(e, dict) and e.get("ref")],
                "missing": str(s.get("missing") or "").strip(),
            })
        counts.setdefault(s["status"], []).append(r["id"])
    total = len(rows())
    for k, v in sorted(counts.items()):
        print(f"{k}: {len(v)}" + ("" if k == "VERIFIED" else "  " + " ".join(v)))
    print("\nassurance, each kind by itself:")
    for k in need["kinds"]:
        wanted = [i for i in need["needs"] if k in need["needs"][i]]
        print(f"  {k}: {len(wanted) - len(lacking.get(k, []))}/{len(wanted)}")
    print("\nM2 section 18 figures:")
    print(f"  1. verified mission coverage: {len(counts.get('VERIFIED', []))}/{total}")
    print(f"  2. non-verified count: {len(blockers)}/{total}")
    print(f"  3. frozen criteria intact: {'yes' if not criteria_drift else 'no'}")
    print(f"  4. 5-role attribution & independent verifier: {attributed_ok}/{total}")
    print(f"  5. final revision recorded: {revision_aligned}/{total}")
    print(f"  6. open material defects: {'unknown' if open_defects is None else len(open_defects)}")
    print(f"  7. incomplete blockers listed: {len(blockers)} requirement(s), {0 if open_defects is None else len(open_defects)} open defect(s)")
    if cmd == "report" and blockers:
        print(f"incomplete report: {len(blockers)} requirements remain:")
        for b in blockers:
            blocker = b["status"] + (f", lacks {', '.join(b['missing_assurance'])}" if b["missing_assurance"] else "")
            print(f"  - {b['id']}")
            print(f"      blocker: {blocker}")
            print(f"      attempts: {len(b['attempts'])} evidence record(s)" + (": " + "; ".join(b["attempts"]) if b["attempts"] else ""))
            print(f"      next step: {b['missing'] or 'NOT RECORDED'}")
    for p in problems:
        print("PROBLEM", p)
    if cmd == "check" and (problems or len(counts.get("VERIFIED", [])) != total):
        sys.exit(1)

if __name__ == "__main__":
    main()
