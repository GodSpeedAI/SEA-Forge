# Current status

**Status revision:** 588

**Stage:** PR #280: no case ledger commit lands between a decision's check and its write (#268)

**Summary:** The dispatcher commits to the case ledger without the case lock. The guarded path now holds the ledger's append lock from the check to the write; record_completion holds the case lock across its writes. The pinned-commit test dispatches one episode on each execution branch.

**Verified:**

- Remote build worker: affected server targets passed (job 20261222-135556-0100f9, pinned test fixed in 20261222-140616-aad7cf)
- Remote build worker mutations: removing either branch's pin, the ledger hold, or checking before the locks fails the matching test (20261222-141105-6740ec, 20261222-141555-69a555)

**Limits:**

- Ledger crate tests and clippy not yet run for this revision
- macOS and Windows not run

**Next:** Episode publication of the cell policy, and approvals on versioned cases.

**Evidence:**

- jobs 20261222-135556-0100f9, 20261222-140616-aad7cf, 20261222-141105-6740ec, 20261222-141555-69a555
