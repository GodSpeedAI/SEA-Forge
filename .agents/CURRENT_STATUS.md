# Current status

**Status revision:** 540

**Stage:** #111 SEA slice: workload previews refused, verb documented

**Summary:** authority_preview now refuses workload-authenticated connections (authority_preview_refused_for_workload) before the single-use grant is consumed; a test shows the grant unconsumed and no workload authentication record, then a real call succeeds. The verb is specified in docs/subsystems/authority-fabric.md and its doc comment says read-only means no authority-ledger write.

**Verified:**
- Remote jobs: conformance_authority_preview 9/9 (new workload test failed before the fix)

**Limits:**
- Three-pass review limit reached with high findings open (see PR 248 comment)
- Delegated previews append the delegation audit record and direct previews append nothing; transport authentication is audited for every verb by design, so read-only means no authority-ledger write
- Reused service instances: the preview engine does not carry preloaded opaque constraints (the server builds a fresh service per request)
- decide replay is not bound to the authenticated actor (inherited, unchanged)
- A malformed on_behalf_of falls back to direct identity (inherited, unchanged)
- subject_actor_ref is an envelope assertion (inherited, unchanged)
- Ledger containment is path-based; symlink and rename races need filesystem write access to the cell root
- Authenticated configuration failures return an error object, not an authority_preview body; clients treat a missing body as indeterminate
