# Current status

**Status revision:** 536

**Stage:** #111 SEA slice: authority_preview hardening pass 2

**Summary:** Second independent review (Codex gpt-6.3-astra) found 7 high, 8 medium, 2 low. Fixed in preview: a stray request_id binds no admission claim; only an unconditional allow is would_allow (boundary/degraded are indeterminate); a recorded decision is reported only while a fresh evaluation agrees; missing entries beside surviving stream artifacts are a damaged stream, and decision holds are read verified; null or empty lineage refs refused; settle-forgery test reaches settlement.

**Verified:**
- Remote jobs: cep_preview 17/17, conformance_authority_preview 8/8, cep_authority 33/33, authority lib 65/65, cep_decision_class 15/15, cep_settlement 85/85, conformance_sfwp 26/26

**Limits:**
- Delegated and workload-authenticated previews still append the transport authentication audit; documented on the verb, not removed
- Inherited and unchanged: decide's own replay is not actor-bound; malformed on_behalf_of falls back to direct identity; subject_actor_ref is an envelope assertion; ledger path-based containment
- Authenticated configuration failures return error objects, not an authority_preview body; clients treat a missing authority_preview as indeterminate
