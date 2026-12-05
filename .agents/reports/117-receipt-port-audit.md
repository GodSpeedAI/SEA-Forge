# #117 receipt and replay port audit (SEA side)

Branch audited: `origin/ticket/117-replay-access` (16 receipt/replay commits). Main audited: 559ded64.
Verified: remote job 20261205-194145-342d22, `conformance_cep_authority` 30 passed, 0 failed.

Result: **15 ALREADY on main, 0 MISSING, 1 SUPERSEDED.** Main took these changes through the 108 integration (#151) with the same test names.

| Commit | Behaviour | Verdict | Main evidence |
|---|---|---|---|
| d244b6ca | receipt bound to committed ALLOW + verified history | ALREADY | `cep.rs:2148` `receipt_of`, `:2036` `packet_receipt_fields` |
| ffe8357b | pinned, locked, chain-verified snapshot | ALREADY | `ledger/src/types.rs:1916`; `ledger/tests/verified_snapshot.rs`; used `cep.rs:2114,2168` |
| 0b7a2eca | hardened settle_receipt contract, effect flag | ALREADY | `server/src/cep_authority.rs:482,525`; `conformance_cep_authority.rs:987,1031,1104` |
| e94d160f | obligation receipts, preflight | ALREADY | `cep.rs:2108` `receipt_preflight`, `:2686`; tests `:1366,:1382` |
| 758e836c | one receipt predicate pre/post commit | ALREADY | tests `:1434`, `:1507` |
| b1e90a9c | closure gate before configuration | ALREADY | test `:1507`, `:1583` |
| 805b644d | replay re-authorizes | ALREADY | `cep.rs:2461` `authorize_settlement_replay`; `cep_settlement.rs:200`, `cep_obligation.rs:353` |
| 19e5d9f4 | closure replay gated | ALREADY | `cep/obligation.rs:368`; `cep_obligation.rs:370` |
| 92da0f9e | server re-check before stored outcome | ALREADY | `cep_authority.rs:648`; `lib.rs:2250`; test `:596` |
| 059834d5 | status existence oracle closed | ALREADY | `lib.rs:2290-2309`; `admission_crash_tests.rs` |
| 38d0f79b | uniform non-owner status, spent-id flag | ALREADY | `request_admission_claim.rs`, `lib.rs:2432` |
| 65bca530 | request ownership, exact-request audit | ALREADY | `authority/src/lib.rs:3053`; `tests/request_status_audit.rs`; `conformance_sfwp.rs:458` |
| ab015781 | crash-recovery proof | ALREADY | `admission_crash_tests.rs:147` |
| e3fe1471 | `no_side_effect:false` after commit | ALREADY | `cep_authority.rs:482` (`!appended`) |
| 46bae538 | aliased correlation ids | ALREADY | `sfwp/correlation.rs:424` |
| 12f1f28c | incomplete receipt draft | SUPERSEDED | its `receipt_projection_*` tests never landed even on the branch; replaced by d244b6ca's `receipt_of` and the socket tests above |

## Gap against #117 acceptance criteria
No production code is missing. Three acceptance statements had no direct test on main, so this PR adds tests only (`conformance_cep_authority.rs`, end of file):
- `a_governed_attempt_without_a_settlement_is_not_a_receipt_and_the_genuine_one_is_distinguishable`
- `a_receipt_preserves_producer_subject_issuer_disposition_and_finality_of_the_committed_row`
- `historical_decisions_missing_fields_cannot_be_reclassified_into_a_receipt` (4 shapes)

## Not covered here
The RealityTrace ingestion half is already on Cognate main through Cognate #98 (Cognate #97, which carried it separately, was closed as superseded). The Cognate client still does not authenticate the SEA socket peer: receipt acceptance stays fail-closed until the owner decides on a host-managed SEA service principal with peer verification (issue #117, 2026-11-25). A joined receipt proof is not claimed. The interaction-event outbox replay (`sfwp/interaction_events.rs`) was not audited against the "historical missing fields" criterion; only the receipt path was.
