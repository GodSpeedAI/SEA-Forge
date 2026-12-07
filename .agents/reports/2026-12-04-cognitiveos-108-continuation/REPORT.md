# CognitiveOS #108 convergence — continuation (2026-12-04)

Spec: SEA-Forge #135. This continues `.agents/reports/2026-12-04-cognitiveos-108-frontier/REPORT.md`
after the frontier was re-read from the live tracker.

## Tracker state at the start

Native blocked-by edges (queried from GitHub) put the frontier at **#142 (T6)** plus the four
unblocked tickets added by the previous session: **#152 (T15)**, **#153 (T16)**, **#154 (T17)**,
**#155 (T18)**. #136/#137/#139 are still open although their increments are on the integration
branches; #141 (T5), #143 (T7), #144 (T8), #145–#150 remain open. SEA-Forge PR #151 and Horizon PR
#68 are merged to `main`; Cognate #98 and Cognate-Workbench #47 are still open.

## Landed this session

### #152 (T15) — `godspeed` dispatcher and `doctor`: LANDED on `sea-int`
`6be10573` (feature `8c25b45d`). New crate `crates/sea-forge-godspeed` builds the `godspeed` binary;
`godspeed doctor` reports the Cell authority profile, the authority socket path/mode/owning group and
admitted peer UIDs, installed Cognate SDK versions, the Tailscale HTTPS origin and bound rpId, and
provider-key presence — never a value — while the durable store, `server.sock` and provider keys are
all unavailable. Human and JSON output share one report; exit status is 0 healthy / 1 degraded /
2 broken. Added to the Linux, macOS and Windows packaging lists (`package.yml`, `packaging/`).

Verified: `cargo fmt -p sea-forge-godspeed -- --check` exit 0; `cargo clippy -p
sea-forge-godspeed --all-targets --locked -- -D warnings` exit 0; `cargo test -p
sea-forge-godspeed --locked` **18 passed, 0 failed**.

This unblocks T5 (#141, `pair --bootstrap`), T11 (#147, doctor) and T13 (#149, installer entrypoint).

### #154 (T17) — real-bubblewrap containment lane: VERIFIED GREEN on `cwb-int`
The lane already existed (`just setup-bubblewrap`, `just test-containment`, the required
`containment (linux)` CI job, `skip`-never-passes). Running it for the first time executed every
proof with **zero skips** and exposed one real failure.

**Defect found and fixed** (`8f93219`, test `bc75adf`): the cross-process aggregate-ceiling proof
depended on two 3-second in-flight HTTP executions outliving process B's boot. Under real boot
latency B was admitted and the refusal was never exercised (and, under `bun test`, the long-lived
requests were closed). The proof now reserves both slots through A's own store connection — the
same durable ledger an in-flight execution writes — asserts B is refused from it, then releases and
asserts B's work really runs. The lane is green: **39 passed, 0 skipped, 0 failed**.

Verified: `just setup-bubblewrap` exit 0 (built `containers/bubblewrap` v0.12.0 with the pinned
source commit checked and wrote `.tmp/bubblewrap/attestation.json`); `just test-containment` with
the attestation and PostgreSQL **39 pass / 0 skip / 0 fail, exit 0**.

## Not started (unchanged)

- **#142 (T6)** trace correlation: Horizon's Workshop adapter already forwards CaseContext/assertedBy/
  worldCorroboration; SEA-Forge span propagation (`with_current_span(false)` at
  `crates/sea-forge-server/src/main.rs:34`), `(trace_id, case_id, assignment_id, world_ref)` on
  authority/SFWP records, and sxr-core correlation fields are absent.
- **#153 (T16)** Connect RPC stream envelopes: `RuntimeService.StreamEvents` (`Event` already carries
  `stream_id`/`stream_sequence`) needs a caller `requestId` echo, cursor resume and one terminal
  error for an unsatisfiable cursor; it is a Cognate release plus re-vendor into Workbench/Horizon.
- #141, #143, #145, #146, #147, #148, #149, #150 remain as scoped.

### #155 (T18) — PostgreSQL precondition: LANDED on `cognate-int`
`4696e18d`. A shared `tests/support/postgres-precondition.ts` probes PostgreSQL once per suite:

- reachable database -> the gated `test` is the real `bunTest`, so the nine store-backed suites are
  unchanged;
- unreachable, not required -> one named precondition result per suite, quoting
  `COGNATE_TEST_POSTGRES_URL` and the start command, and **no per-test failures**;
- `COGNATE_REQUIRE_POSTGRES=1` and unreachable -> one named failure per suite, so a required run
  stays possible.

The probe is TCP-only; a reachable port with unusable credentials still fails in the suite's own
store open, so a real failure is never hidden.

Verified: `bun run typecheck` exit 0; with a dead port **9 files -> 9 pass / 0 fail** (one
precondition each); with `COGNATE_REQUIRE_POSTGRES=1` and a dead port **one named failure per
suite**; with PostgreSQL **87 pass / 0 fail across the nine suites** (store-postgres conformance
included), exit 0. Scoped to Cognate: the reported signal was
`packages/runtime-bun/test/rlm-recovery.test.ts`; Cognate-Workbench defaults to SQLite (T3) and only
uses PostgreSQL behind an explicit `COGNATE_POSTGRES_URL` opt-in.

## Environment notes

- Subagent delegation failed this session with a provider free-usage limit; all work was executed
  inline, so the two landed tickets are the ones that could be fully built and verified directly.
- The containment lane modifies tracked screenshots under `screenshots/containment/` as a side
  effect; they were restored, leaving only the test change committed.

## Branch heads

| repo | branch | head |
| --- | --- | --- |
| SEA-Forge | `integration/cognitiveos-108` (`sea-int`) | `bfcc7f99` |
| Cognate Workbench | `integration/cognitiveos-108` (`cwb-int`) | `8f93219` |
| Cognate | `integration/cognitiveos-108` (`cognate-int`) | `4696e18d` |
| Horizon | `integration/cognitiveos-108` (`horizon-int`) | `42f37bd` |

## Pushed and PRs (2026-12-04)

All four integration branches were pushed after a gitleaks scan of the push range. Horizon's branch
is already contained in `main` (PR #68 merged) and was unchanged.

- SEA-Forge **#156** (`integration/cognitiveos-108 -> main`, draft): the first push conflicted with
  1188 files because #151 had squash-merged the shared history. The branch was rebuilt as a clean
  delta on top of `origin/main` (`bfcc7f99`) and force-pushed with `--force-with-lease`, leaving a
  local safety branch `backup/sea-cog108-preclean`. Now mergeable, 17 files. Kept draft until the
  remaining tickets land.
- Cognate **#98** and Cognate-Workbench **#47**: bodies refreshed with the ADR-0014, T18 and T17
  evidence; both mergeable.

## Not closed

#136 (T1a), #137 (T1b) and #139 (T3) were checked against the tracker and are **not** closeable:
Cognate PR #94 (T1a), Cognate PR #98 (T1b/T3) and Cognate-Workbench PR #47 (T1b/T3) are all still
open, and neither Cognate PR #94's head nor the Cognate integration head is in `main`.

