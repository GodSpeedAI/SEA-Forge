# Current status

**Status revision:** 480

**Stage:** 190 slice 1: verifiable authority decision (SEA-Forge)

**Summary:** 190 slice 1 (PR #191), CodeRabbit round 1 fixed at the mechanism. Slice 1: the authority decision envelope is its own committed ledger entry (authority_decision_envelope, once per decision entry), carries action_request_hash and identity_binding_hash, and authority_request answers with proof {entry, checkpoint, inclusion, mmr} from a checkpoint signed by the gateway ledger_signing key; the golden vector authority-decision-proof-v1.json is unchanged. Round 1: (A) create_checkpoint holds the exclusive stream lock end to end and checkpoint_and_prove builds checkpoint and inclusion proof from one snapshot, so the PROOF_ATTEMPTS retry is gone; (B) the envelope is redaction-checked before the decision commits, replay seals the binding hash stored in the committed decision, and a retry after a failed envelope append recovers the approval-use decision without consuming the approval again; (C) the reference verifier binds the request hash, operation and leaf position, and the fixture README states the test-bundle shape and the pinned-key rule; (D) the trust file is per socket, <socket stem>.ledger-trust.json; (E) this snapshot is complete. #166: the contract is frozen (contract:7572d5e1...). The A/A arm ran from 09:21 to about 10:15 UTC and STOPPED fail-closed with outcome=unresolved basis=usage_unknown at A-T020-3 because the account hit its usage limit; with owner go-ahead, attempt 2 started at 14:24 UTC in a fresh scratch and evidence directory (attempt 1's evidence is kept); the candidate arm still needs owner go-ahead. The envelope-append failure seam is compiled only into tests (cargo feature test-seams).

**Verified:**

- cargo test -p sea-forge-ledger (remote job 20261206-100917-468fb8): 82 passed, 0 failed (two new concurrency tests)
- cargo test -p sea-forge-authority (remote job 20261206-101105-8f8872): 451 passed, 0 failed, 7 ignored
- cargo test -p sea-forge-server --lib (remote job 20261206-101400-19f61e): 213 passed, 0 failed, 1 ignored
- cargo test -p sea-forge-server --test conformance_cep_authority (remote job 20261206-101551-122389): 32 passed, 0 failed
- Slice 1 before round 1 (remote): server full 533 passed, 5 failed, all conformance_m16 (non-git worker tree), unrelated

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- Worker-environment server-test failures on the remote worker (no Postgres, no git repo): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.
- The proof reaches the MMR peak, so a verifier also needs proof.mmr (peaks, leaf_count) to bind it to the signed checkpoint root; ledger inclusion alone does not reach mmr_root.
- The Cognate verifier, trust pinning and the Horizon publication are later slices of #190; without ledger_signing authority_request answers proof_unavailable and Horizon refuses.
- #166: A/A arm stopped fail-closed (outcome=unresolved basis=usage_unknown at A-T020-3, usage limit); restart and the candidate arm need owner go-ahead.
- Cognate#102 carries a byte-identical copy of the golden vector; it is unchanged in round 1.
- #166 contract is frozen as contract:7572d5e1... (2026-12-06).

**Next:** Push round 1 and resolve the 13 review threads; merge slice 1 and release 0.7.0; owner decides on restarting the #166 A/A arm; then Cognate slice 2 against the golden vector.
