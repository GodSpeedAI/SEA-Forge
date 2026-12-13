# Current status

**Status revision:** 523

**Stage:** PR #245 CodeRabbit fixes (#147): OS file lock protocol, rename-failure preserves predecessor, lock-timeout tests

**Summary:** All 3 unresolved CodeRabbit threads on PR #245 fixed. (1) MAJOR file_lock.rs: the per-file directory lock (stale-steal by pathname deletion, ownership-unsafe) is replaced by an OS advisory file lock on the <target>.lock FILE via std File::try_lock (ledger with_exclusive_lock precedent, MSRV 1.92): kernel owns contention and releases on holder death, Drop only unlocks its own handle and never unlinks the pathname, same bounded 5s deadline -> Contended, foreign directory at lock path -> typed Io refusal contents-preserved; FileLockError taxonomy and PairError/SafeModeError mappings unchanged, DirLock renamed FileLock everywhere (pair+safe-mode+config doc). (2) MAJOR safe_mode.rs commit_tmp: the existed-branch rename fallback (remove predecessor, rename again) is deleted - any rename error returns the original error with the predecessor byte-identical; identical fallback found and removed in pair.rs commit_tmp (replace_expired branch). Regression: cross-device commit_tmp unit tests in both modules (rename denied while unlink would succeed). (3) Lock-timeout tests added for both CLIs: a fresh std File lock held by the test process makes the binary exit 2 bounded (<20s assert), stdout empty, counter/bootstrap unchanged or unminted, lock file preserved, and a post-release invocation succeeds. Stale-lock sentinel tests rewritten to foreign-directory-at-lock-path form; concurrent tests unchanged in outcome.

**Verified:**

- TDD red first: remote rb.sh job 20261213-013046-b78798 exit 101 - both new commit_tmp unit tests failed (predecessor deleted by the fallback) before the fix; the held-lock CLI cases also failed against the old directory protocol (post-release invocation still refused).
- Remote green: job 20261213-013256-4836d0 exit 0 - cargo test -p sea-forge-godspeed --locked: 54 passed, 0 failed (doctor_cli 24, pair_cli 18 incl. held-lock timeout, safe_mode_cli 10 incl. held-lock timeout, 2 commit_tmp units); job 20261213-013337-7b9cfb exit 0 - cargo clippy -p sea-forge-godspeed --all-targets --locked -- -D warnings clean, --check-current fresh=true on the submitted code tree (status append is the same-commit companion, per precedent).
- cargo fmt -p sea-forge-godspeed -- --check clean (local rustfmt only). graft build completed; graft/ is git-ignored local cache. Grep confirms no DirLock/remove_dir remnants in the godspeed crate.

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
- Slice 4 is the sea-rs godspeed half only: the WB outer shell (its journal writer/replay, slice 2) and the offline gate (slice 3) are separate parallel lanes; the WB outer shell itself and the live legs are NOT_RUN in this lane. End-to-end outer safe mode is not claimed until they land together.
- godspeed safe-mode records the counter only; it writes no audit-journal entry and performs no repair (R3 queue-only execution is WB-lane work).
- Doctor outer-safe-mode missing counter is degraded, not ok, by design: doctor's taxonomy has no info tier and absent subsystems (store, ingress, provider keys) are degraded, so a Cell that never recorded an outer safe-mode attempt reports degraded until a valid counter exists in the cell root or COGNATE_WORKBENCH_HOME.
- Counter reads tolerate unknown JSON fields (forward compatibility, the pair-file precedent); a rewrite by godspeed safe-mode emits exactly {count, last_attempt_at, last_failure}.
- The 0600 counter mode is Unix-only (safe_mode_cli is cfg(unix)); non-Unix writes use default permissions.
- Not run: full-workspace just ci / just proof gates and other-platform tests; only the sea-forge-godspeed suite plus clippy ran remotely (jobs below) with tempdir fixtures.
- Lock-protocol upgrade note: a leftover <target>.lock DIRECTORY from a crashed pre-fix holder now fails closed (typed Io, exit 2, contents preserved) under both pair and safe-mode until an operator removes it manually; normal post-fix runs leave only an empty .lock file. This is the same fail-closed guarantee the old protocol gave for foreign lock dirs, now also covering crashed-holder residue.
- commit_tmp rename semantics changed on both writers: any rename error is returned as-is with the predecessor preserved (no remove-then-rename fallback). Platforms whose rename refuses an existing destination therefore fail closed instead of replacing via unlink+rename; that loss window was traded away deliberately per PR #245 review.
- The cross-device commit_tmp unit tests skip where /dev/shm shares a filesystem with the tempdir; the remote worker exercised them (separate devices), and the same-directory control commit runs everywhere.
- Not run: full-workspace just ci / just proof gates and other-platform tests; only the sea-forge-godspeed suite plus clippy ran remotely (jobs below). File::try_lock semantics are exercised on Linux via the worker; non-Unix lock behavior is std-documented but untested here.

**Next:** Push completes this fix on ticket/147-godspeed-safemode; coordinator resolves the 3 PR #245 threads with the evidence replies and merges when CI is clear (no merge by this lane).

**Evidence:**

- crates/sea-forge-godspeed/src/file_lock.rs (FileLock OS file-lock protocol)
- crates/sea-forge-godspeed/src/safe_mode.rs (commit_tmp rename-error preservation + unit test)
- crates/sea-forge-godspeed/src/pair.rs (identical commit_tmp fix + unit test, FileLock adoption)
- crates/sea-forge-godspeed/tests/safe_mode_cli.rs (held-lock timeout, foreign lock dir, concurrent file-lock release)
- crates/sea-forge-godspeed/tests/pair_cli.rs (held-lock timeout, foreign lock dir)
- remote-build jobs 20261213-013046-b78798 (red), 20261213-013256-4836d0 (green tests), 20261213-013337-7b9cfb (green clippy, fresh=true)
