# Current status

**Status revision:** 429

**Stage:** #171: clippy fix for ask CLI

**Summary:** Bundle ask CLI args in Question struct (too_many_arguments)

**Verified:**

- clippy -D warnings server+cli lib/bin/tests: clean
- conformance_identity: 15 passed
- go test ./internal/adapters/sfwp/...: ok

**Limits:**

- workbench tsc skipped: no node_modules

**Next:** lead merge
