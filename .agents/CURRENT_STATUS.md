# Current status

**Status revision:** 482

**Stage:** 190 slice 1: verifiable authority decision - merged to main and released as 0.7.0

**Summary:** #190 slice 1 is merged and released: PR #191 squash-merged to main as 7882c92c after CodeRabbit rounds 1-3 (17 threads, every one resolved; round 3 raised nothing new) and green CI; the standing release PR #185 merged as 1cfb0d1c, tag v0.7.0 and the GitHub Release were published at 20:42:51Z, and the linux amd64/arm64 and windows x86_64 packages built and install-tested on their own runners. What shipped: the authority decision envelope is its own committed ledger entry (authority_decision_envelope, once per decision entry), carrying policy_bundle_hash, action_request_hash and identity_binding_hash; authority_request answers proof {entry, checkpoint, inclusion, mmr} from a per-decision checkpoint signed by the gateway ledger_signing key; the trust file is <socket file name>.ledger-trust.json beside the socket, so sockets sharing a stem cannot collide; the golden vector authority-decision-proof-v1.json is unchanged, so Cognate's copy still matches. Round 2 kept every post-commit effect of an approval use in one idempotent step (complete_approval_use: hold clear, then envelope seal) shared by the first delivery and the recovery retry, added a retry-after-failed-clear test and a recovery binding-hash test, and restricted the failure-injection seam to test builds (cargo feature test-seams). Open: slice 3 of #190 (Horizon D8 publication, installer ledger_signing, owner reinstall) is next and must use the new trust file name; Cognate's doc comment at packages/runtime-bun/src/sea-forge-authority.ts:33 still names the old ledger-trust.json (code unaffected - it takes the path from its caller); #166 A/A attempt 2 stopped fail-closed at 55 of 120 runs on the account's 5-hour limit and needs owner go-ahead for another billed run.

**Verified:**

- GitHub: #191 squash-merged to main as 7882c92c (17/17 review threads resolved; CI 19 pass, 4 skipped)
- GitHub: #185 chore(main): release 0.7.0 merged as 1cfb0d1c (CI 21 pass, 4 skipped); tag v0.7.0 and the GitHub Release published 2026-12-06T20:42:51Z
- release workflow 47699322831: package (linux amd64), package (linux arm64) and package (windows x86_64) built and install-tested OK
- cargo test -p sea-forge-authority (remote job 20261206-144924-72b672): 453 passed, 0 failed, 7 ignored
- cargo test -p sea-forge-server --lib (remote job 20261206-145221-a89ee7): 214 passed, 0 failed, 1 ignored
- cargo test -p sea-forge-server --test conformance_cep_authority (remote job 20261206-145419-e0fe3a): 32 passed, 0 failed

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- Worker-environment server-test failures on the remote worker (no Postgres, no git repo): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.
- The proof reaches the MMR peak, so a verifier also needs proof.mmr (peaks, leaf_count) to bind it to the signed checkpoint root; ledger inclusion alone does not reach mmr_root.
- Horizon publication (slice 3 of #190) is what flips sea_forge.authority_decision to published; until then a governed Horizon runtime still refuses to start.
- Without ledger_signing, authority_request answers proof_unavailable and Horizon refuses; the released 0.7.0 binary needs the installer to set it (slice 3).
- #166: A/A attempt 2 stopped fail-closed (outcome=unresolved basis=usage_unknown) at 55 of 120 runs on the 5-hour limit; another run needs owner go-ahead.
- Cognate#102 carries a byte-identical copy of the golden vector; it is unchanged through round 2.
- #166 contract is frozen as contract:7572d5e1... (2026-12-06).

**Next:** Slice 3 of #190 in Horizon: publish sea_forge.authority_decision (D8) with the pinned SEA-Forge merge commit 7882c92c, set ledger_signing in the installer's generated server.yaml and print the key fingerprint, pin Cognate, then the owner reinstall; fix the stale trust-file doc comment in Cognate's sea-forge-authority.ts:33; #166 A/A needs owner go-ahead.
