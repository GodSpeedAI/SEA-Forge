# Current status

**Status revision:** 478

**Stage:** 190 slice 1: verifiable authority decision (SEA-Forge)

**Summary:** CI on PR #191: the ledger_signing config test used /var/lib/k, which is not absolute on Windows; it now builds the path from the temp dir. The macOS admission crash test timeout is unrelated to this change (run admission path) and is rechecked by CI.

**Verified:**

- cargo test -p sea-forge-server --lib config::tests (remote, after the Windows path fix): 26 passed, 0 failed
- cargo test -p sea-forge-authority (remote job 20261206-035916-ece4a3): 446 passed, 0 failed, 7 ignored
- cargo test -p sea-forge-server --test conformance_cep_authority (remote job 20261206-040821-37638d): 32 passed, 0 failed
- cargo test -p sea-forge-server --lib (remote job 20261206-040500-f68411): 213 passed, 0 failed
- cargo test -p sea-forge-ledger (remote job 20261206-040614-5eeef9): 80 passed, 0 failed
- cargo test -p sea-forge-server (remote job 20261206-040958-09d900): 533 passed, 5 failed, all conformance_m16 (git rev-parse HEAD in the non-git worker tree), unrelated

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- The contract is not frozen yet; the owner runs the freeze (sudo).
- Worker-environment server-test failures on the remote worker (no Postgres, no git repo): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.
- The proof reaches the MMR peak, so a verifier also needs proof.mmr (peaks, leaf_count) to bind it to the signed checkpoint root; ledger inclusion alone does not reach mmr_root.
- The Cognate verifier, trust pinning and the Horizon publication are later slices of #190; without ledger_signing authority_request answers proof_unavailable and Horizon refuses.

**Next:** Review and merge slice 1, release 0.7.0, then Cognate slice 2 against the golden vector.
