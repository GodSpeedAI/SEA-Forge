# Lessons

Durable, verified, project-specific lessons that improve future agent work or
prevent easy or repeated mistakes belong here. Keep entries concise, dated, and
linked to evidence. Do not use this file as a task log or scratchpad.

## 2026-07-10: Keep executable operations narrower than authority actions

The minimum conformance matrix requires authority to classify reserved and
malformed surfaces that the planner must never execute. A closed `Operation`
cannot serve both roles. `AuthorityAction` is therefore the canonical broad gate
input, while `Operation` remains the two-variant executable planner contract.

## 2026-07-11: Keep settled attempts separate from proven capability

The minimum envelope records a governed attempt and kernel-local verification.
It cannot prove durable capability by itself. Full-spec promotion must consume
independent, reliability-weighted declarations and require evidence of variation,
recovery, and reduced orchestration burden; otherwise identical successes can
manufacture confidence without demonstrating transfer or resilience.

## 2027-01-01: Unlock flocks explicitly in multithreaded processes

Closing a locked file does not release its `flock` while any copy of the open
file exists, and a child spawned by another thread holds one until it execs. A
relock right after drop then fails with "already owned". Call `File::unlock` on
drop. Evidence: #302; test `dropping_the_owner_releases_its_locks_despite_an_inherited_copy`.

## 2026-12-30: `horizon-server` has no standalone `--version` or `--help` flag

Verified against `horizon-v0.9.2` (commit `bf18c818`): invoking `horizon-server --version`,
`horizon-server --help`, or `horizon-server version` runs `createApplication()` → `loadConfig()`
before argument handling and exits with
`ConfigError: CONFIG: cannot read config config/horizon.toml: ENOENT` unless `HORIZON_CONFIG` or
`config/horizon.toml` exists. To identify a downloaded release binary, verify its archive against
the release `SHA256SUMS` and check `qualification-<target>.json` (`commit` and
`status: "QUALIFIED"`).
