# Current status

**Status revision:** 492

**Stage:** Convergent governed execution: the approved criterion is bound into the CEP allow (#210)

**Summary:** SEA-Forge now binds the approved Task criterion to operation authority before any effect. A Workbench authority request on the evidence-eligible path carries the frozen admission binding (cge.admission-binding.v1 from #203) at extensions.godspeed.authority_request.admission_binding. The decider validates it against the frozen contract, checks that its principal is the authenticated caller, and resolves its approval_ref to a committed approved approval; on an allow it records criterion-binding:<sha256> beside settlement-criteria: and contract: and the authority_decision envelope exposes the binding under criterion_binding. A missing/mismatched/unapproved binding or a principal that is not the caller is a committed deny with a distinct reason (admission_binding_invalid, admission_binding_principal_mismatch, admission_binding_unapproved) and appends nothing but that refusal. Settlement refuses a criterion digest that changed after the allow (criterion_digest_mismatch); the same operation id replays the recorded decision and a retry is a fresh attempt in the same approved revision. Requests without an admission binding, the existing no-criterion escalation and unrelated callers are unchanged, and the minimal settlement receipt export allowlist (ADR-016) is not extended. The governing spec gains the admission/criterion-binding section and docs/decisions/convergent-governed-execution.md records the ADR, additive under ADR-018.

**Verified:**

- `cargo test -p sea-forge-authority --locked`: every authority test binary passes (0 failed); the new `crates/sea-forge-authority/tests/cep_criterion_binding.rs` is 12/12 (allow records and exposes the binding; missing link, wrong claimed digest, unknown approval, unapproved approval and non-caller principal each refuse with a distinct reason and no criterion binding; the bound digest settles when the evidence agrees and refuses a changed digest; replay and retry).
- `cargo test -p sea-forge-server --locked`: 0 failed, including conformance_cep_authority 34/34 with the new `an_admitted_request_binds_the_approved_criterion_over_the_socket` driving the real socket (allow exposes the binding; an unknown approval reference denies with no `criterion_binding` exposed).
- `cargo test -p sea-forge-authority -p sea-forge-server --locked`: no failure (one `--lib` flake, `admission_crash_tests::a_second_server_cannot_own_the_same_cell_root`, passed on immediate re-run and in isolation; filesystem-lock contention, unrelated to `cep.rs`).
- `cargo clippy -p sea-forge-authority -p sea-forge-server --all-targets --locked -- -D warnings`: clean (only pre-existing manifest license warnings).
- `cargo fmt --all`: no diff.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- #210 binds the criterion digest SEA-Forge is shown and validates the shape, principal and approval it can see; the approved snapshot bytes live in Workbench, so SEA-Forge does not recompute the criterion digest itself.
- The settlement-side criterion decision (#212) and the run-view projection (#216) build on this binding; they are not part of #210.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Settle a criterion on qualified evidence (#212) on top of the binding, then the run-view projection (#216) and the experiment comparison (#228).

**Evidence:**

- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-authority/tests/cep_criterion_binding.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
- .agents/specs/spec-full.md
- docs/decisions/convergent-governed-execution.md
- contracts/convergent-governed-execution/
