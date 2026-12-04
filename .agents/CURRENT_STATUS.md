# Current status

**Status revision:** 428

**Stage:** #171: scope for THOTH ask and library activation

**Summary:** Scope filter in THOTH ask, improvement_scope gate (library_activate, client_scope_unavailable)

**Verified:**

- cargo test -p sea-forge-thoth --test conformance_m11_service: 11 passed
- cargo test -p sea-forge-core --lib improvement_scope: 4 passed
- cargo test -p sea-forge-server --test conformance_m11_ask: 6 passed

**Limits:**

- gate not yet called from CEP authority; Go/TS callers edited but their suites not run

**Next:** wire check_operation into authority (#175/S7)
