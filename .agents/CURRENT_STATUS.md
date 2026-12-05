# Current status

**Status revision:** 451

**Stage:** fix: improvement settle replay

**Summary:** A retried improve settle now replays: a report whose evidence packet is already stored reuses it instead of minting a new created_at; a different report on a settled operation is refused (report_refused).

**Verified:**

- remote job 20261205-162733-f2a055 (fmt check + cargo test -p sea-forge-authority): all pass; red run 20261205-162334-3d9749 failed the new tests before the fix

**Limits:**

- Retried improve open still conflicts on the engine decided_at (lib.rs evaluate_at uses wall clock); not fixed here. Postgres-gated tests NOT_RUN.

**Next:** Make AuthorityDecision decided_at replay-stable on a retried open
