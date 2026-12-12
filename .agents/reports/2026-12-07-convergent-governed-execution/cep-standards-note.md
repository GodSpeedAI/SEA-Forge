# CEP standards note — export increment (#231)

Date: 2026-12-11. Scope: the read-only CEP export projection of qualifying SEA-Forge settlements
(`crates/sea-forge-server/src/sfwp/cep_projection.rs`), exercised through its internal interface
only. CEP core is not changed by this increment (AC5); everything below is recorded here, outside
the product export, per `design.md:424` and Q7.

## Profile mapping used by this export (R2)

Everything exports as `godspeed.settlement_packet@1.0.0` envelopes only: final settlement packets
re-emitted as-is, plus synthesized envelopes for Accepted criterion decisions and eligible
Supported comparison settlements. `benchmark-result` and `reality-gap-answer` are **never
synthesized**: SEA-Forge never produces them (CEP core's `ledger_postgres.py` exporter reads a
different Postgres ledger, not SEA-Forge's), and neither profile has SEA-side source values for
`score`/`gap_status`. The gap is an unresolved profile-limit item, recorded below — not filled by
invention. Contradicted criterion decisions are excluded from qualifying export (R1); they stay
ledger-resident and readable through the existing run views.

## CEP-core leakage (from recon `recon/R6-cep-gauntlet.md` §8, cep `main` `d6d3b96`)

GodSpeed-specific concepts inside CEP core (core = specs CEP-0000…0010, base envelope schema, core
Python package, core benchmark families; profiles = `spec/profiles/` + `schemas/profiles/godspeed/`):

| Leak | Location | Severity |
|---|---|---|
| Profile kinds (`authority_request`, `authority_decision`, `settlement_packet`, …) in the core envelope `envelope_kind` enum | `schemas/cep-semantic-envelope.schema.json` | medium |
| `authority_decision` / `authority_decision_ref` referenced in core CEP-0007 and CEP-0008 | `spec/CEP-0007-settlement-model.md`, `spec/CEP-0008-semantic-envelope.md:307` | medium |
| `src/cep/godspeed.py` (`validate_profile`, `world_ref_of`, `verify_semantics`, …) inside the core Python package; imported only by tests | `src/cep/godspeed.py` | high |
| DomainForge `world_ref` vendored into core scope | `src/cep/godspeed.py`, `schemas/vendored/world_ref/` | medium |
| Ledger exporter bound to one specific Postgres schema (`event_log.agent_events`, `SettlementRecorded`) | `src/cep/exporters/ledger_postgres.py` | medium |
| `@godspeedai/cep-attestation` package name on the RFC branches | `origin/rfc/*:attestation/package.json` | medium |
| `AuthorityBench` in core `benchmarks/`; GodSpeed-named generators in core `tools/`; GodSpeed-named fixture trees | `benchmarks/authority/`, `tools/generate_godspeed_*.py`, `schemas/fixtures/godspeed/` | low–medium |
| RFC-0002 §8.1 names products (DomainForge, Cognate, SEA-Forge, RealityTrace, Gauntlet, Horizon) in a non-normative mapping | `origin/rfc/semantic-least-privilege:rfc/RFC-0002-…md` §8.1 | low |

CEP-0008 itself does not mention GodSpeed; the normative spec is clean while the schema enum,
`src/cep/godspeed.py`, and the authority family leak.

## Unresolved profile limits

- **RFC-0001 (Empirical Capability Calibration) and RFC-0002 (Semantic Least Privilege) are
  branch-only**: RFC-0001 on `origin/rfc/capability-calibration` (also carried by the SLP branch),
  RFC-0002 only on `origin/rfc/semantic-least-privilege`. Neither exists on CEP `main`; RFC-0002
  has no implementing code or cases on any branch (described-only, cases S01–S08). No parity claim
  in this increment depends on either RFC.
- **No "missing-evidence gate" exists by that name** in CEP specs or code. The closest enforcements
  are RFC-0002 §5's eligibility rule (branch-only) and anti-collapse fixture
  `rg-ac-0009-missing-evidence-as-no-gap` on main. This export instead carries missing data as
  explicit `missing_evidence` / `limitations` / exclusion reasons (AC3).
- **Full outcome vocabularies were not extracted** in recon (CEP-0007 Settlement Status,
  `gap_status`, benchmark `status` enums); this export uses only the SEA-Forge settlement statuses
  (`settled`/`rejected`) the existing packets already carry.
- **Public invocation interface deferred (Q42/R5).** No named consumer for exported
  criterion/comparison artifacts exists in Workbench, Horizon, or Cognate today (they consume the
  live packet/receipt and the run view). The projector is internal-only; a public verb is deferred
  until a consumer establishes its workflow.

## Limits of the parity claim

- Validation in the export path is structural (profile declaration, pinned `world_ref`, lineage,
  final settled/rejected extension, and the pinned profile's item-level required fields for every
  section a packet carries — evidence items, questions, settlements, provenance) plus reuse of the
  authoritative `packet_receipt_fields` predicate against the committed ALLOW. A final packet whose
  items fail those requirements is excluded as `profile_validation_failed`, never emitted. Full
  JSON-schema validation against the CEP repository's
  own schemas runs only as the env-gated `CEP_REPO` python conformance test (same pattern as
  `cep_settlement.rs`): it is honestly skipped when `CEP_REPO` is absent. On the remote-build
  worker it was **not run** (no CEP checkout there); locally, a hand-built mirror of the
  synthesized criterion envelope validated clean (`errors: []`) against the CEP python validator —
  a shape check, not a projector-output gate run.
- External references (e.g. RealityTrace observations) are carried as recorded. This slice performs
  no RealityTrace bridge resolution, so `AC2` "resolvable" holds for SEA-Forge ledger references
  (entry ulid + `payload_hash`) and only as recorded shape for external owners; every synthesized
  envelope states this in `boundary_record.limitations`.
- Q48-at-export: qualification is re-resolved at export time over the union of the run-view
  dependency set, the governing admission's `relies_on`, and (for comparisons) linked-round
  dependencies. The projector **skips qualification for rejected packets regardless of whether
  their governing ALLOW has nonempty `relies_on`** — a rejection relies on no qualified support,
  so it is re-emitted on revalidation alone; settled packets are gated over the union above.

## CEP core changes requested by this increment

None. No profile or envelope kind was added, and no file under the CEP repository was edited.
