# Current status

**Status revision:** 589

**Stage:** PR #280: an episode never publishes the cell's policy; approvals on published cases resolve again

**Summary:** An escalating episode records its bundle in the case ledger only. A missing authority/active-policy.json is published from cep_authority.policy (default sea-forge-policy.yaml), under a lock, never over an existing file and never from a request's policy path. approve and reject lock a versioned case without the legacy-writer demand; plan writes stay refused. The CLI run pipeline still mirrors its own --policy into active-policy.json and is unchanged.

**Verified:**

- Remote build worker: server lib and ledger 408 passed (20261222-172941-eed62b); server targets passed (172403-bb3164, 175338-971aa4, 173334-1b8abe apart from the identity fixture fixed in 175338); case-runner and cli 236 passed (182858-92b003); conformance_m16 19 passed (183555-2918a3); server clippy 0 errors 0 own warnings (184137-bc6dda)
- Mutation job 20261222-172626-baa7df: restoring episode publication and the legacy-writer lock fails all four new tests
- security_v1_a_sec12_resource_rejection_cannot_settle_as_success fails on this worker (175732-992fc8), as before this change; it passed in CI for c7795d3d

**Limits:**

- A cell whose only policy is a caller-supplied path now fails approvals closed until the operator configures one
- macOS and Windows not run; CI not run for this revision

**Next:** Push, then answer the review threads.

**Evidence:**

- jobs 20261222-172626-baa7df, 172941-eed62b, 175338-971aa4, 182858-92b003, 183555-2918a3, 184137-bc6dda
