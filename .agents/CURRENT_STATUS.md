# Current status

**Status revision:** 535

**Stage:** #111 SEA slice: authority_preview hardening pass 1

**Summary:** Independent review (Codex gpt-6.3-astra) found 5 high, 5 medium, 2 low. Fixed in preview: lineage validation no longer opens a writable ledger; the read phase runs over one verified non-creating snapshot (unreadable or tampered history is indeterminate); a recorded decision previews only to its own actor; malformed lineage_refs refused; serialized decision redaction-checked; negative conformance tests snapshot storage.

**Verified:**
- Remote jobs: cep_preview 13/13 (5 new tests failed before the fix), conformance_authority_preview 7/7, cep_authority 33/33, authority lib 65/65, world_pin 21/21, cep_criterion_binding 13/13, conformance_sfwp 26/26

**Limits:**
- Inherited, not changed: decide's own replay is not actor-bound; ledger helpers read_entries/exists and shared-lock PermissionDenied fallthrough; ledger path symlink races (residual per verified_snapshot_locked docs)
- Normative SFWP spec/ADR amendment for the new verb not made
