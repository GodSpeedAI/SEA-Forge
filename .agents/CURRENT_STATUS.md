# Current status

**Status revision:** 454

**Stage:** #183: improve open replays

**Summary:** A retried improve open (same request, any later second) now returns the stored authority decision as a replay with no new ledger entry, instead of failing with ledger_integrity_error idempotency key payload conflict; a different request for the same operation is refused. Cause: AuthorityDecision.decided_at and audit timestamps come from the engine clock, so re-evaluating wrote a different payload under cep:<op>. Fix: CepAuthorityService::decide looks up the committed decision for the operation key before evaluating and replays it when the recorded action equals the request's (request_action extracted from evaluate). First-time decision clock semantics unchanged. Carry forward: v0.6.0 published; #168 refusal landed or landing in #180; REL-01 in .agents/DEBT.md; #182 settle replay; Gauntlet shadow verdicts judged by Claude Haiku.

**Verified:**

- remote rb job 20261205-174107-47f891 (cargo fmt --check; cargo test -p sea-forge-authority -p sea-forge-cli): all test results ok; new open-replay tests red in job 20261205-173846-fa5723 first

**Limits:**

- Postgres/isolation-gated tests NOT_RUN on the worker; sea-forge-server not run

**Next:** Merge the #183 PR when CI is green
