# Current status

**Status revision:** 537

**Stage:** #111 SEA slice: authority_preview hardening pass 3 (limit reached)

**Summary:** Third independent review (Codex gpt-6.3-astra) found 6 high, 9 medium, 3 low; the three-pass limit is reached with findings open. Fixed: a hold stream carrying another ledger's chain is refused. Open and recorded on PR 248: transport authentication audit for delegated and workload previews, reused-service opaque constraints, inherited decide replay not actor-bound, path-based ledger containment.

**Verified:**
- Remote jobs after rebase on main: cep_preview 18/18, conformance_authority_preview 8/8

**Limits:**
- Three-pass limit reached with high findings open (see PR 248 comment)
- Inherited and unchanged: decide replay not actor-bound; malformed on_behalf_of falls back to direct identity; path-based ledger containment
