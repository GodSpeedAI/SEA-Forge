# Current status

**Status revision:** 518

**Stage:** Headless bootstrap (#141 S7): godspeed pair --bootstrap

**Summary:** Implemented SEA-Forge#141 S7 (sea-rs half, R5 file seam): godspeed pair --bootstrap resolves the Horizon ingress binding via doctor's shared validation (env GODSPEED_PUBLIC_ORIGIN/GODSPEED_RP_ID over <root>/horizon.yaml, fail closed on non-HTTPS or rpId/host mismatch), mints a 32-byte OS-RNG token, writes {verifier_sha256, expires_at (now+300s, RFC3339 UTC), operator, tenant} 0600 atomically to <root>/horizon-bootstrap.json (overridable via --file / HORIZON_BOOTSTRAP_FILE; raw token never at rest), refuses overwrite of an unconsumed unexpired file (expired may be replaced; malformed refused untouched), and prints {origin}/m/pair-bootstrap#t=<hex token> as the sole stdout line. Horizon redeem consumer is a later lane (NOT_RUN).

**Verified:**

- TDD red first: remote-build job 20261212-171429-66b7cb (cargo test --locked -p sea-forge-godspeed --test pair_cli) failed 9 of 11 with unrecognized subcommand 'pair' before implementation (2 vacuous refusal passes).
- Remote green: job 20261212-171938-7501ef exit 0 - cargo test --locked -p sea-forge-godspeed (29 passed: doctor_cli 18, pair_cli 11, 0 failed) and cargo clippy --locked -p sea-forge-godspeed --all-targets -- -D warnings clean; --check-current fresh=true on the submitted code tree (this status append is the pre-commit-hook-required companion change in the same commit).
- cargo fmt --check -p sea-forge-godspeed clean (local rustfmt only; no local compilation). graft build completed (14881 nodes); graft/ is git-ignored local cache.
- Deps: getrandom 0.4 / sha2 0.11 / hex already workspace-pinned and in Cargo.lock (moved onto sea-forge-godspeed only; lock diff is 3 dependency-edge lines, no version changes).
- Contract for the Horizon lane (config.rs HorizonBootstrapFile + pair.rs module doc): default path <cell-root>/horizon-bootstrap.json (0600, atomic tmp+link/rename; --file > HORIZON_BOOTSTRAP_FILE > default); JSON string fields verifier_sha256 = lowercase hex SHA-256 of the 32 raw token bytes (URL token is lowercase hex of those bytes; redeemer hex-decodes, hashes bytes, compares), expires_at = RFC3339 UTC string at mint+300s (valid only while now < expires_at), operator, tenant; Horizon deletes the file on redeem (single-use).

**Limits:**

- Carried forward: with no RealityTrace source configured on a SEA cell, observation verification is skipped (pre-#213 path) and SEA judges the caller-presented chain (cep_authority.rs) — the RT-configured cell is the qualified path; config.rs states evidence packets are taken as stated when RealityTrace is absent.
- Carried forward: the observation's `run` reference is carried/readable but not matched against SEA-Forge state (the chain carries no run identity).
- Carried forward: WP-33 key custody and trust-root provisioning (Q53 residuals O5/O6) must be revisited before any production use; revocation is forward-only in sxr, retroactive unqualification is SEA-side reliance revalidation (#223).
- Record-only admission consumes no program-execution decision by design (nothing executes; R7 binds an execution) — its authority is the protected identity, the approved assignment and the freeze. The admitted run joins the settlement executor set under the delegate principal, exactly like a delegate run.
- L2 (Workbench delegate-first establishment) and L3 (Horizon admission call, verify gate, StartAssignedRun) are not in this slice; Horizon remains the first admission caller and the Go delegate producer is unchanged.
- The joined Cognate journey test stays opt-in (#[ignore], needs WP23_COGNATE_DIR, Bun and the real server binary): NOT_RUN end to end in this lane, as in rev 509.
- conformance_m16 SWE-seed tests (5) remain NOT_RUN under the remote-build snapshot harness (git rev-parse HEAD precondition at conformance_m16.rs:434; prebuilt CLI at :393), classified environmental in revision 508; slice-untouched.
- Not run: full-workspace just ci / just proof gates, clippy, other-platform tests. PR CI will run them.
- Restored from rev 509: the execution-episode-ref golden frame agent_run.delegate.fde.with_episode_ref (accepted, no assignment) remains schema-validated only and byte-identical, classified as a stale pre-WP-23 expectation — its frame test checks schema validity, not acceptance, and the Field Case gate requires an assignment approval; do not mistake it for current behavior.
- CEP export is internal-only (R5/Q42): no SFWP verb, CLI, or public schema; the public invocation interface waits for a named consumer. No FDE schema or DIGESTS changes.
- External references are carried as recorded (R4): no RealityTrace bridge resolution this slice; every synthesized envelope states the limitation, and AC2 resolvability holds fully only for SEA-Forge ledger references (entry ulid + payload_hash).
- benchmark-result and reality-gap-answer are never synthesized (R2); the profile gap and CEP-core leakage are recorded in cep-standards-note.md instead of being filled by invention.
- Contradicted criterion decisions are excluded from qualifying export (R1) and remain ledger-resident, readable via the existing run views; unsettled/incomplete records are never exported as settlements.
- The CEP_REPO-gated python conformance test is NOT_RUN on the remote-build worker (no CEP checkout there) and skips honestly when CEP_REPO is absent; full schema parity is not claimed until it runs where a CEP checkout exists.
- Not run: full-workspace just ci / just proof gates and clippy locally (PR CI), other-platform tests; pg0 n/a for this slice.
- PR #242 review-fix: profile enforcement in the export path is equivalent item-level validation of the pinned settlement_packet profile, not a vendored full-schema run; sections absent from a committed packet (obligation packets' evidence/questions) remain absent and re-emitted as committed (R1 precedence).
- Lineage resolution checks declared revision only where the stored record establishes one (comparison payload); criterion decision records establish no self-revision, so none is fabricated for them (kind+identity exact).
- S6 is the SEA half only: Cognate S2/S3 (traceparent header + authority trace_id producer), Horizon S1, WB S5 and sxr S4 are separate lanes; end-to-end trace correlation is not claimed until they land together and the live leg runs.
- Live gateway leg NOT_RUN: owner sudo install of the restaged gateway pending; m16 env class and the #[ignore]d joined Cognate journey (WP23_COGNATE_DIR, Bun, real binary) remain NOT_RUN in this lane, as in rev 513.
- Not run: full-workspace just ci / just proof gates and clippy locally (PR CI), other-platform tests; pg0 n/a for this slice.
- R3 derivation is scoped to the equality-evaluation record (cep.rs evaluate()) only; the other case_id:"cognate" sites (evaluate_gate, approval resolution) and the ["cognate", operation] subject-refs are unchanged by design.
- Span enablement is config-only at the server today (no server path opens a span; 14828-node graft/native grep shows no tracing span macros in server dispatch), so span_list adds no lines at info level — correlation rides explicit event fields instead.
- The cep_authority.rs proof-failure log site carries no correlation fields (it has no request context); all lib.rs dispatch sites above carry them.
- Vendored-schema amendment only: SEA emitters do not yet emit correlation.trace_id (emission is the Cognate/WB lanes' S3/S5 work); this revision claims schema-acceptance parity with sxr, not end-to-end emission.
- scripts/check-fde-contract-digests.sh --update assumes the contracts/fde layout (oracle-codes.json present); regenerating contracts/cep/DIGESTS through it writes the correct manifest but exits 1 on the missing oracle file. Check mode (ok on both dirs) and the vendored_extension_schema_matches_the_cep_digest parity test are the gates.
- S7 is the sea-rs producer half only: Horizon's bootstrap redeem consumer, desk passkey enrolment and the rest of #141 (S1-S6, S8) are separate later lanes; end-to-end headless enrolment is not claimed until they land together and the live leg runs.
- Live tailnet leg NOT_RUN: no real tailscale serve origin or real passkey was exercised; pair_cli tests use tempdir Cells with env/horizon.yaml fixtures on the remote-build worker only.
- Operator/tenant provenance: godspeed pair records --operator/--tenant (or GODSPEED_BOOTSTRAP_OPERATOR/GODSPEED_BOOTSTRAP_TENANT env) verbatim; Horizon must verify them against its configured desktopOperator/tenant mapping and refuse mismatches (R5) - that verification is Horizon-lane work, not done here.
- Not run: full-workspace just ci / just proof gates; only the sea-forge-godspeed suite plus clippy ran remotely (job below). The 0600 bootstrap-file mode is Unix-only (pair_cli is cfg(unix)); non-Unix writes use default permissions.

**Next:** Coordinator: review ticket/141-godspeed-pair (local commit, unpushed, no PR). Horizon lane implements the /m/api/bootstrap/redeem consumer against the config.rs/pair.rs contract verbatim.

**Evidence:**

- crates/sea-forge-godspeed/src/pair.rs
- crates/sea-forge-godspeed/src/doctor.rs (raw_ingress_binding, validate_ingress_binding, IngressValidationError)
- crates/sea-forge-godspeed/src/config.rs (HorizonBootstrapFile)
- crates/sea-forge-godspeed/src/main.rs (Command::Pair)
- crates/sea-forge-godspeed/tests/pair_cli.rs
- remote-build jobs 20261212-171429-66b7cb (red), 20261212-171826-4636fb (green), 20261212-171938-7501ef (green, fresh=true)
