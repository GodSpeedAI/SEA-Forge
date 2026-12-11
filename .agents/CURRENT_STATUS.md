# Current status

**Status revision:** 508

**Stage:** WP-23 verified-assignment substrate: SEA slice cherry-picked onto main (#120)

**Summary:** The vetted WP-23 SEA slice from fde/wp23-delegate-verifier is cherry-picked onto origin/main 07af27e9 in lane sea-wp23 (branch ticket/120-wp23-sea-slice, local only, not pushed): bind-at-delegate in episode_gate (a Field Case delegate now REQUIRED to carry the approved assignment; resume of a legacy row without a recorded binding fails closed), the protected assignment_binding_get read verb served only to the link delegate or delegator with hidden-shape refusals for everyone else, and the assignment-binding.v1 contract with execution-episode-ref gaining the required assignment field plus DIGESTS and oracle-codes registration. Nine slice commits landed (637cbece de8f76d1 20ce2bd8 467f22ce c0f144cf be81242b 431e1fc7 a422e5a3 ac506217); the url-pin commit e118900b was skipped because main already carries url 2.5.9, and the docs commit d68c0598 was skipped. Per-commit CURRENT_STATUS and OBSERVED_DEBT hunks were dropped in favour of this revision; the identity.rs is_protected conflict resolved as a union preserving both RequestGetStatus (main) and AssignmentBindingGet (WP-23). R6 producer inventory (exhaustive grep of delegate frames): the Go casework sfwp adapter NewDelegate is updated to carry a typed AssignmentApproval with client-side fail-closed coupling (b7a13ae4); every other producer is plain/non-Field-Case and unaffected (Rust CLI agent::delegate and plan_pipeline frames carry no assignment_id; conformance_m13 Delegate literals are legacy-case plain delegates; no experts-bridge or Workbench delegate producers exist); the execution-episode-ref golden frame agent_run.delegate.fde.with_episode_ref is schema-validated only and left byte-identical, classified as a stale pre-WP-23 expectation.

**Verified:**

- scripts/check-fde-contract-digests.sh: ok, 13 contract digests match; regenerated manifest (--update ordering) is byte-identical to the committed DIGESTS. DIGESTS impact: +assignment-binding.v1.json 75be2ef9, execution-episode-ref.v1.json 2389befa -> 9965c85e, oracle-codes.json 9d8fd641 -> 38453753 (+4 ASSIGNMENT_* codes); assignment.v1.json and frozen-reference.v1.json digests unchanged (frozen Horizon fields preserved).

- Remote ARM64 worker job 20261211-022531-ca011f: cargo test -p sea-forge-server --test conformance_fde_scenarios --locked succeeded, exit 0, 50 passed / 0 failed / 1 ignored (WP-23 assignment-binding family driven, none pending; harness pending-lists otherwise unchanged from main).

- Remote job 20261211-023455-eecb93: cargo test -p sea-forge-server --test conformance_case_authoring --test conformance_cep_authority --test conformance_m13 --locked succeeded, exit 0, 81 passed / 0 failed across the 3 suites.

- Remote job 20261211-023619-776e0c: cargo test -p sea-forge-realitytrace --test fde_contracts --locked succeeded, exit 0, 34 passed (includes digests_manifest_matches_the_schemas and execution frame validation).

- Remote job 20261211-023711-47022f: cargo test -p sea-forge-server --lib assignment_binding --locked succeeded, exit 0, 6 passed.

- Remote job 20261211-023824-d1aaaf (broader): cargo test -p sea-forge-server -p sea-forge-case-runner --locked: 654 passed / 5 failed / 24 ignored across 37 suites. All 5 failures are conformance_m16 SWE-seed tests (t16_6 x2, t16_8 x3) panicking at tests/conformance_m16.rs:434 (git rev-parse HEAD in cwd) / :393 (prebuilt sea-forge CLI precondition); the slice touches no m16 or sea-forge-cli files (verified by diff name list) and the same 5 fail with the CLI prebuilt (job 20261211-025007-13fa25: 14 passed / 5 failed). Classified environmental NOT_RUN on the remote snapshot (no .git in the synced tree), not a slice regression.

- Envelope audit of the new verb on merged main: the AssignmentBindingGet dispatch arm is shape-identical to peer reads CaseFieldGet/CaseContinuation (case lock + spawn_blocking + prune, no in-arm record_outcome); request_id() and requires_durable_locator exclude it exactly like the peer reads; is_protected carries it (authenticated principals only). Gate ordering verified: every no-assignment execution-episode-ref refusal scenario refuses with its expected code before the approval check at episode_gate.rs:781.

- Go R6 fix (local): go test ./internal/adapters/sfwp/ -count=1 PASS (incl. TestEpisodeGateFrames: Field Case frame carries assignment with 5-ceiling budget; missing approval and approval-without-assignment_id both refused client-side); go build ./... exit 0; gofmt clean.

**Limits:**

- Local lane only: ticket/120-wp23-sea-slice is NOT pushed and no PR/merge was made. The Cognate cherry-pick (protocol/store substrate + service.ts port), Cognate 0.20.0 release, Workbench pin bump and verified_assignment producer (rulings R1-R4), and the joined live journey at pinned refs (AC1) remain; #226 stays blocked until then. This lands the SEA issuer/verifier substrate only; no production HandoffSource or seaAssignmentAdmission constructor exists yet (R8).

- conformance_m16 SWE-seed tests (5) are NOT_RUN under the remote-build snapshot harness (git rev-parse HEAD precondition at conformance_m16.rs:434; prebuilt CLI at :393); they are slice-untouched and classified environmental above, but a main-equivalent green for them was not obtained in this lane.

- Not run: full-workspace just ci / just proof gates, clippy, other-platform tests, Go live-tagged tests (golden capture is build-tagged live and env-gated; its freeze_incomplete delegate frame still refuses FREEZE_INCOMPLETE before the approval check by gate ordering).

- The execution-episode-ref golden frame agent_run.delegate.fde.with_episode_ref (accepted, no assignment) is now semantically stale under WP-23 but remains schema-valid and was left byte-identical from the vetted slice; recorded here as an explicit R6 classification, not a producer.

**Next:** Open the SEA PR for ticket/120-wp23-sea-slice when authorized (contract break: assignment required on Field Case delegate, DIGESTS/oracle-codes coordinated in-lane). Then Cognate cherry-pick gated on rulings R1-R4, release 0.20.0, Workbench pin bump + verified_assignment producer, and the joined SEA-Cognate live journey at selected refs to close #120.

**Evidence:**

- crates/sea-forge-server/src/sfwp/assignment_binding.rs

- crates/sea-forge-server/src/sfwp/episode_gate.rs

- crates/sea-forge-server/src/lib.rs

- crates/sea-forge-server/src/identity.rs

- crates/sea-forge-server/src/sfwp/case_records.rs

- crates/sea-forge-case-runner/src/case_ops/contract.rs

- contracts/fde/assignment-binding.v1.json

- contracts/fde/execution-episode-ref.v1.json

- contracts/fde/DIGESTS

- contracts/fde/oracle-codes.json

- crates/sea-forge-server/tests/conformance_fde_scenarios.rs

- apps/godspeed-casework-go/internal/adapters/sfwp/frame.go

- apps/godspeed-casework-go/internal/adapters/sfwp/episode_gate_frame_test.go
