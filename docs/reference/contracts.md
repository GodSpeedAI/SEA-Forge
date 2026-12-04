# Reference: Frozen contracts (`sea-forge contract`)

A contract is the set of files that say how a case is judged: criteria, task set, regression set and
prediction. It is frozen into a directory the improving agent cannot write, and identified by
`contract:<sha256>`.

## The directory and the account

* Root: always `/var/lib/godspeed/contracts`. A release build has no override: the improving agent runs
  `sea-forge` and could otherwise point the root at a directory it wrote. Test builds only (cargo feature
  `contract-test-overrides`, enabled through the crates' dev-dependencies) read `SEA_FORGE_CONTRACTS_ROOT`.
* Owner: the operating-system account `godspeed-contracts`. Directories are 0755 and files 0644, so
  everyone can read and only that account can write. `/var/lib/godspeed` is root-owned, so the owner
  account cannot rename or remove the contract directory.
* Layout: `<root>/<scope>/<contract-id>/{criteria.md,tasks.md,regression.md,prediction.md,MANIFEST.sha256}`.
  Scope directories are `owner`, `global`, `client-<id>`.
* A frozen directory is never changed. A revision is a new id.

## The sudo condition

`sudo` for the owner's account must ask for a password. If `sudo -n true` succeeds, any agent running
as the owner could freeze a contract. `contract init` checks this and refuses. `contract freeze` runs
`sudo -k` before it starts and after it ends on every exit path, so no cached credential outlives it.

## Commands

| Command | Effect |
|---|---|
| `contract init` | Checks the sudo condition, prints (never runs) the commands creating the account and directory. |
| `contract freeze <draft-dir> [--scope S] [--id ID]` | Validates, copies as `godspeed-contracts`, writes the manifest, prints `contract:<sha256>`. `--scope` defaults to `owner`; `--id` defaults to the draft directory name. |
| `contract show <id> [--scope S] [--json]` | Parsed contract, digest, per-file sha256, owner and mode. |
| `contract verify <id> [--scope S]` | Recomputes the digest, checks it against `MANIFEST.sha256`, checks that `godspeed-contracts` owns every file and nothing is group/other-writable. Exit 1 on failure. |

## Manifest and digest

`MANIFEST.sha256` has one line per regular file except itself, `<sha256>  <path>`, sorted by path.
`contract:<sha256>` is the SHA-256 of that text. Symlinks and subdirectories are refused.

## File formats

Each of the four files is a list file: frontmatter with `type:` and scalar keys, then exactly one pipe
table. Refused: a second table, a missing `type:`, a ragged row. `\|` escapes a pipe inside a cell.

| File | `type:` | Columns |
|---|---|---|
| `criteria.md` | `godspeed-contract-criteria` (+ `contract_version: 1`) | `claim_id`, `statement`, `mandatory` (yes/no), `ground`, `rule`, `evidence` |
| `tasks.md` | `godspeed-contract-tasks` | free columns; at least 30 rows |
| `regression.md` | `godspeed-contract-regression` | free columns |
| `prediction.md` | `godspeed-contract-prediction` | free columns |

A contract needs at least one claim; claim ids are unique.

## The six rules

| Rule | Parameters |
|---|---|
| `paired_noninferiority` | `margin`, `level`, both in (0,1) |
| `static_ratio` | `max` in (0,1) |
| `regression_majority` | `min` integer >= 1 |
| `reference_match` | `source` = 64-hex sha256 |
| `fields_present` | `fields` = names separated by `;` |
| `human_judgment` | none |

Any other rule, missing parameter or extra parameter is refused.

## Scope

`owner`, `global`, `client:<id>`. Freezing `client:*` is refused with `client_scope_unavailable`
until contained client labs exist.

## Refusals

parse errors (see above); unknown rule; no claims; fewer than 30 task rows; existing id; client scope;
`sudo` without a password; symlink or subdirectory in a draft; `contract_digest_mismatch` on verify.

## Binding into an allow

A CEP authority request may carry `extensions.godspeed.authority_request.contract_ref`:
`{"id": "<contract id>", "scope": "owner" (default) | "global", "sha256": "<64 hex digest>"}`.
`decide` resolves `<root>/<scope>/<id>` (id is a plain name; `..`, `/` and a leading `.` are refused), checks the
directory and every file belong to `godspeed-contracts` and are not group/other-writable, recomputes the manifest
digest and compares it with `sha256`. On an allow it records `contract:<sha256>` in `policy_refs` beside
`settlement-criteria:`. Any failure (malformed reference, client scope, unknown id, wrong digest, other owner,
non-Unix host) denies with reason code `contract_unbound`. Settlement re-resolves the bound contract and refuses
with `contract_digest_mismatch` if it changed. The contracts account's uid always comes from the
account lookup. Only test builds (feature `contract-test-overrides`) honor `SEA_FORGE_CONTRACTS_ROOT` and
`SEA_FORGE_CONTRACTS_UID_OVERRIDE`; the sea-forge binary does not get the feature.
