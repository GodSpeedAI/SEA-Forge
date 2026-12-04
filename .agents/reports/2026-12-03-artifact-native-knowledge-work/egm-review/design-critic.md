# Goldfish report: egm-design (Cost, Quota and Token Economics; architectural bottlenecks)

Date: 2026-12-03. Mode: BRAINSTORM. Dispatched directly from the main context because this
harness cannot nest subagents. Fresh context; persona
`/home/sprime01/projects/elephant-goldfish-model/agents/design_critic.md`. Report text as
returned, unchanged. The lead investigator's reconciliation is in `review-record.md`.

---

**1. Severity: Blocker. Dimension: store read scaling.**
Risk Description: Every panel command full-scans the answers collection. `listAnswers` resolves via `store.listRecords(PANEL_ANSWERS_COLLECTION, {tenant})` and filters in memory (`horizon-int src/capabilities/panel-answers.ts:112-124` [VERIFIED]). One person edit under HC2/A2 triggers at least three scans per round trip: `loadBoard` (`panel-records.ts:193`), `boardWrites` (`:223`), `stateWrites` (`:245`), each [VERIFIED]; `recordAnswer` rescans per retry (`panel-answers.ts:147-153`). Answer records are append-only (`:160-171`, `n` increments) and panel records are never deleted ("Nothing is deleted", `panel-records.ts:219`; closed panels keep records, `:7`). Per-edit cost therefore grows O(total answers ever) on a single-desk SQLite store. Mitigation Requirement: increment A must require an indexed or per-panel `listRecords` query and a retention rule for closed-panel records before HC2 is catalogued; the concepts brief must state a per-command scan ceiling.

**2. Severity: Blocker. Dimension: token economics of the edit round trip.**
Risk Description: The agent's observation half of journey 1 is unbounded in payload and tokens. `read_responses` calls `listAnswers` over the whole desk scope and returns every unreplied answer owned by the key (`horizon-int/src/app.ts:2434` [VERIFIED]). K person edits without an intervening poll produce K records in the next poll; an agent that stops polling grows the backlog forever. HC2's acceptance ("`read_responses` returns the change") rides this path with no quota. Mitigation Requirement: scope `read_responses` per panel, cap the returned payload with explicit overflow words, and set a poll/clear cadence per proactive agent in the panel catalogue guidance (A1).

**3. Severity: Major. Dimension: storage growth per recorded edit.**
Risk Description: Each edit rewrites the whole panel record, not a delta: `boardWrites` compares whole-panel `JSON.stringify` and commits the full stored value with a version bump (`panel-records.ts:220-229` [VERIFIED]). The grammar allows 500 rows x 12 cells (`grammar.ts:372-373` [VERIFIED]) and request bodies to 500,000 bytes (`app.ts:2526` [VERIFIED]); worst case ~500 KB rewritten per edit plus a conversation row per publish. Mitigation Requirement: state the per-edit byte cost and a record-size budget for person-edited `rows` blocks below the grammar maximum.

**4. Severity: Major. Dimension: ledger read scaling for the producer (A6).**
Risk Description: SEA-Forge ledger reads are whole-stream: `read_entries` reads and parses the entire stream `entries.jsonl` under a shared lock (`sea-int crates/sea-forge-ledger/src/types.rs:1577-1586,1443` [VERIFIED]), and artifact-ip checks such as `load_pending_transition` scan all entries (`sea-forge-artifact-ip/src/lib.rs:589-631` [VERIFIED of the scan shape]). A6 appends `artifact_evidence` per registered revision to streams the P3 checks then scan; append is O(1) with fsync, each check is O(stream length). Mitigation Requirement: specify stream partitioning or checkpoint use and an expected entries-per-stream bound before A6 is built.

**5. Severity: Major. Dimension: token budget for proactive panels.**
Risk Description: The concept's headline behaviour has no token model anywhere in the package. Fixed cost per publishing agent: the catalogue returns the schema name, `vocabulary()` and `CATALOGUE` (`app.ts:3512` [VERIFIED]; catalogue source ~8.2 KB, `catalog.ts` [VERIFIED]), roughly 2-3k tokens. Variable cost: publish payloads bounded only by the 500 KB body cap, plus per-poll costs from finding 2. A1's acceptance ("five or more items") implies this fires repeatedly per session. Mitigation Requirement: the concepts brief must carry a token budget per proactive panel and per edit round trip, and a per-session panel-creation quota.

**6. Severity: Major. Dimension: single point of serialization.**
Risk Description: All panel writes run through one queue, one command at a time (`panel-answers.ts:126-130` [VERIFIED]); the code already guards "so a slow client never holds the queue" (`app.ts:2575` [VERIFIED]), evidence of existing contention. A2 adds person content edits, and migrations (`migrateQuestionStates`, `panel-records.ts:135-147`) to the same queue. Mitigation Requirement: state the ops/s ceiling of the desk queue under A2 and keep migrations off the hot path.

**7. Severity: Major. Dimension: unbounded write path (A3).**
Risk Description: Reads are bounded (512 KiB per read, 500 entries per listing, `first-hand-checks.md` H11.4), Horizon notes are refused above 1,000,000 characters (H17), but A3's `workspace.file.write` and save-to-file set no byte cap, no rate limit, and the digest-before-write precondition forces a full read-and-hash per write; digest-on-open hashes every file rendered at the desk on each board load. Mitigation Requirement: define a write size cap, mtime/size-keyed hash caching, and refusal behaviour above the cap.

**8. Severity: Nit. Dimension: board capacity and eviction thrash.**
Risk Description: `MAX_OPEN_PANELS = 8` (`panels-model.ts:9` [VERIFIED]) with eviction of the oldest unpinned panel without an open ask (`panel-records.ts:271-282` [VERIFIED]); with eight pinned panels an add refuses and nothing evicts. Proactive agents across sessions will churn the board. Mitigation Requirement: A1 must define behaviour at the all-pinned limit.

**9. Severity: Nit. Dimension: monotonic growth, no retention anywhere.**
Risk Description: Panel records, answers, per-day notes and conversation rows all accumulate in one SQLite file with no compaction named in the package; findings 1 and 2 slow proportionally. Mitigation Requirement: one retention row per record class in the concepts brief.

**10. Severity: Nit. Dimension: conditional cost claims.**
Risk Description: "Stores, services, databases: none added" (`convergence-ledger.md` section 8) is stated unconditionally, but increment B's durability rests on #139 (SQLite cutover, no code) and #143 (replay, no code); synthesis section 1.8 lists both as unbuilt. Mitigation Requirement: mark increment B's storage claims conditional on those tickets.

**Strongest counter-argument.** The FeatureConcept prices the missing human edit path as P1 catalog rows on existing surfaces, with no new mechanism. The code says otherwise: the Horizon panel store is built for a board of eight question cards per person, with full-collection scans per command, append-only answer history, whole-record rewrites, one serialization queue, nothing ever deleted. A2 turns that store into the system of record for co-edited content and multiplies its write rate; the first journey's per-edit cost grows with accumulated history, and the observation round trip's token cost grows with the unreplied backlog. This is the canon's "output inflation at rung one" failure (`representational-settlement.md:236`) realized as storage and scan cost rather than attention. Evidence that would overturn it: seed a desk store with a realistic year of panels, answers and closed records, then measure an A2 edit round trip and a `read_responses` poll before and after adding a per-panel indexed query, a payload cap and a retention rule. If latency and poll payload stay flat and bounded, the P1-only pricing holds; if the fix requires a storage-layer change, increment A must be re-priced and the "no new mechanism" claim withdrawn.
