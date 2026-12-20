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
| `contract freeze <draft-dir> --policy` | Freezes the decision-class policy (a draft directory holding only `decision-classes.md`) into `<root>/policy/` as `godspeed-contracts`; prints `contract:<sha256>`. Refuses an unknown condition or blast radius and an existing policy. |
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
| `paired_noninferiority` | `margin`, `level`, both in (0,1). A task's score in an arm is the share of its repeats that passed |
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

## Improvement operations: open, settle, card, digest

`sea-forge improve --root <cell> --world <name>=<file.sea> [--policy <bundle>]` drives one operation through
the CEP authority on the Cell root. The contracts root and the contracts account are never options.

| Command | Effect |
|---|---|
| `improve open --contract <id> [--scope owner\|global] --proposer <actor> --verifier-sha256 <runner digest>` | Resolves the contract (digest from the verified directory), sends the request with `contract_ref` and `claims` `{improvement, verifier_sha256, proposer}`. Prints `operation=<id>`; exit 1 unless allowed (`contract_unbound` denies). |
| `improve settle --operation <id> --report <report.json> --evaluator <actor> [--problem-key --cause-hypothesis --generation --owner-minutes --candidate-digest]` | Checks the report, submits one evidence item per claim and settles with a residue. Prints `disposition=accepted\|rejected\|escalated`. |
| `disposition card <operation>` | One Markdown page: outcome per claim, paired difference and interval, regressions, cost difference, prediction, rollback reference, residue. |
| `disposition digest --week 2026-W49 [--out-dir .agents/dispositions]` | Writes `<out-dir>/<week>.md` with every settled improvement card committed that ISO week (UTC). |

Report to evidence: `supported` becomes one supporting item, `contradicted` one contradicting item,
`unresolved` (or absent) no item. Each contract claim is a settlement question. Only mandatory claims decide:
a mandatory claim contradicted rejects (final); every mandatory claim supported accepts (final); otherwise the
settlement stays unsettled, which is `escalated` (not final, and a later report can settle it). A contract
with no mandatory claim never accepts.

Refusals, all before any evidence is committed: `verifier_digest_mismatch` (the report's `verifier_sha256` is
not the one recorded at open), `evaluator_not_independent` (evaluator is the proposer), `report_refused` (wrong
contract, unknown claim or outcome, residue scope differs), `not_an_improvement_operation`,
`contract_digest_mismatch` (the contract changed).
A plain `settle` of an operation `improve open` allowed is refused with `improvement_requires_improve_settle`;
only `improve settle` judges it.

`--proposer` and `--evaluator` are recorded, not authenticated. Independence (`evaluator_not_independent`) is a
string comparison between the two names the caller typed, so it stops an honest mistake, not a caller who
lies. It becomes a real check only when the actor identity comes from the transport rather than a flag.

Residue: an optional `residue` object on the settlement packet (`extensions.godspeed.settlement_packet.residue`,
with `residue_sha256` beside it): `problem_key`, `cause_hypothesis`, `candidate_digest`, `prediction` (the frozen
`prediction.md`), `observed` (rule outputs), `cost`, `applicability`, `generation`, `proposer`, `evaluator`,
`scope`, `evidence` (digests), `rollback_ref`. The receipt carries `residue_sha256` (the digest of the
canonical JSON of that object); receipts of other operations are unchanged. Readers that do not know the field
ignore it.

## Decision triage and scope (S6)

`policy/decision-classes.md` under the contracts root maps each operation type to a blast radius and the
conditions under which it may be decided without the owner. The loader verifies the directory like a contract
(owned by `godspeed-contracts`, not group/other-writable, manifest equals the files) and records
`decision-classes:<sha256>` in the decision. Triage runs in `decide` on an allow of an improvement operation (a
request that carries `contract_ref`, or operation type `library_activate`) and only raises:

- the operation type is the request's `operation_type` (default: its `operation_name`); a type missing from the
  policy, a missing or unverifiable policy file, a `cross_cutting` or `irreversible` class, or a condition without
  a settled claim gives `Escalate` with reason `owner_class` (the owner approves it through the normal approval
  path); a stated class (`stated_class`) is used only if higher than the policy's;
- otherwise the allow stands with `class:auto` and `decision-classes:<sha256>` in `policy_refs`, and
  `disposition digest` lists it under "Automatic decisions";
- a condition (closed set: `disposition_supported`, `regression_passed`, `rollback_ref_present`, `lab_only`,
  `tests_not_weakened`, `lockfile_patch_minor`, `zero_callers_on_main`, `reversible_toggle`, `scope_narrowing`,
  `within_spend_ceiling`, `ci_green`, `standing_authorization:<name>`) holds when the request cites, in
  `condition_receipts: {"<condition>": "<ledger entry>"}`, the final settled packet of another operation, which
  must itself be an improvement settlement (bound to a contract, residue on the packet), that settled a claim of
  that name as supported, in the request's scope. A receipt that does not exist or has no readable scope denies
  the request `scope_violation`.

Scope: `scope` in the request (default: the contract's, else `owner`). `client:<id>` is denied
`client_scope_unavailable`; `library_activate` outside `global` scope, or citing client evidence, is denied
`scope_violation`. `improve open` takes `--operation-type`, `--stated-class` and repeated
`--condition-receipt <condition>=<ledger entry>`; a rollback adds `--reverts <operation_id> --reverts-cause
regression|rollback_check_failed|owner_objection`, and a hold clear `--operation-type decision_class_hold_clear
--clears-hold <operation_type>`.

### Owner runbook: freeze the real policy

The draft is `docs/reference/decision-classes/decision-classes.md` (14 classes). Review it, then run as the
owner (needs sudo; agents never run this):

```sh
sea-forge contract freeze docs/reference/decision-classes --policy
```

It prints `contract:<sha256>`; that digest appears as `decision-classes:<sha256>` in every automatic decision.
To change the policy later, remove `<root>/policy` as the contracts account
(`sudo -u godspeed-contracts rm -r /var/lib/godspeed/contracts/policy`), edit the draft, and freeze again.
Until the policy is frozen every improvement operation escalates `owner_class`.
