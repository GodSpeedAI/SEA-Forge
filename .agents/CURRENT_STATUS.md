# Current status

**Status revision:** 539

**Stage:** #111 SEA slice: authority_preview review closed at three passes, holds read for every preview

**Summary:** Three independent review passes (Codex gpt-6.3-astra: 0/5/5/2, 0/7/8/2, 0/6/9/3 critical/high/medium/low) with fixes after each; the three-pass limit is reached with high findings open. CodeRabbit follow-up: preview now reads the holds stream for every operation type, so damaged hold history is indeterminate for plain actions too. Rebased on main; hosted CI is authoritative.

**Verified:**
- Remote jobs: cep_preview 19/19 (new damaged-holds test failed before the fix), conformance_authority_preview 8/8, cep_authority 33/33, authority lib 65/65, conformance_sfwp 26/26
- Remote clippy -D warnings stops first on pre-existing dead-code errors in sea-forge-sandbox socket_policy.rs on aarch64; none in sea-forge-authority

**Limits:**
- Three-pass review limit reached with high findings open (see PR 248 comment)
- Delegated and workload-authenticated previews still append the transport authentication audit, and a workload grant is consumed; documented on the verb, not removed
- Reused service instances: the preview engine does not carry preloaded opaque constraints (the server builds a fresh service per request)
- decide replay is not bound to the authenticated actor (inherited, unchanged)
- A malformed on_behalf_of falls back to direct identity (inherited, unchanged)
- subject_actor_ref is an envelope assertion (inherited, unchanged)
- Ledger containment is path-based; symlink and rename races need filesystem write access to the cell root
- Authenticated configuration failures return an error object, not an authority_preview body; clients treat a missing body as indeterminate
- Normative SFWP spec and ADR text for the new verb not amended
