# Current status

**Status revision:** 423

**Stage:** SFWP: the supervisor test waits for the case.json projection it asserts

**Summary:** supervisor_enabled_auto_advances_ready_sandboxed_task_without_a_client waited for case_closed in case-events.jsonl and then read case.json once. case.json is a projection written after the terminal append, so on a loaded runner the read caught the previous state and the assertion saw active instead of completed. The test now polls the projection with a deadline, so the assertion is unchanged and only the moment of the read moves.

**Verified:**

- `cargo test -p sea-forge-server --test sfwp_supervisor`: 7 passed, 0 failed locally.

**Limits:**

- The projection still lags the terminal append, so the guard's documented requirement that `case.json` agree with the log is eventual, not immediate. Recorded for the owner to decide whether the projection write should be reordered before the append.
- This revision changes test synchronisation only; the product-side guarantee is unchanged.

**Next:** T5 (#141) consolidates remote WebAuthn ingress in Horizon and has the gateway client pass `require_hardened` on authority and settlement calls.
