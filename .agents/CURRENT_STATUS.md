# Current status

**Status revision:** 456

**Stage:** #117: SEA-side receipt port audit and acceptance tests

**Summary:** Current state: v0.6.0 is released; #180 (#168), #186, #187, #188 are open. This change audits the 16 receipt and replay commits on ticket/117-replay-access: 15 are already on main, 1 is superseded (12f1f28c, a draft replaced by d244b6ca's receipt_of), and 0 are missing, so no production code changes. It adds three socket tests to conformance_cep_authority.rs: a governed attempt without settlement is not a receipt, while a genuine receipt binds to a committed row; a receipt preserves producer, subject, issuer, disposition and finality; historical decisions missing fields (4 shapes) cannot be reclassified into a receipt. The RealityTrace half is already on Cognate main through Cognate #98.

**Verified:**

- remote job 20261205-194145-342d22: cargo test -p sea-forge-server --test conformance_cep_authority, 30 passed, 0 failed

**Limits:**

- Receipt acceptance in Cognate stays fail-closed: the Cognate client cannot authenticate the SEA socket peer, pending an owner decision on a host-managed SEA service principal. No joined receipt proof. The interaction-event outbox replay was not audited against the historical-missing-fields criterion.

**Next:** Merge after CI; audit the interaction-event outbox replay; owner decision on the SEA service principal; joined proof.
