# Current status

**Status revision:** 446

**Stage:** #158 review fixes (laneB)

**Summary:** Improvement checks cannot be bypassed by plain settle; triage conditions need real improvement settlements; unresolvable receipts deny; CLI --reverts/--reverts-cause/--clears-hold; obligation settlement record closed; READMEs, is_sha256_hex, renames, docs; server fixtures declare criteria

**Verified:**

- cargo test sea-forge-authority (11 suites + lib, 275 tests): pass
- cargo test core --lib, cli improve_loop/conformance_m13/contract, case-runner case_guard_writers: pass

**Limits:**

- CEP validator (uv) not on worker: NOT_RUN; obligation packet still lacks evidence/questions required by the profile

**Next:** lead review and push
