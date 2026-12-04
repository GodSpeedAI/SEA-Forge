# Current status

**Status revision:** 434

**Stage:** #171 fix: ask_cli tests pass --scope

**Summary:** ask_cli tests updated for required --scope; added missing-scope usage-error test; no other CLI callers found

**Verified:**

- cargo test -p sea-forge-cli --test ask_cli: 5 passed
- clippy -D warnings on ask_cli: clean

**Limits:**

- none

**Next:** merge lane
