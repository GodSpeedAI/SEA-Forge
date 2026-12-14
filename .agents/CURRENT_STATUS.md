# Current status

**Status revision:** 552

**Stage:** #117 #253: Go live tests read the actor-scoped correlation record

**Summary:** Hosted go live tests failed because they read requests/<request_id>.json; the kernel now stores requests/<sha256(actor 0x00 request_id)>.json. The livetest harness and the sfwp adapter live tests compute that file name for the live cells' admitting actor (operator_local).

**Verified:**

- go vet of internal/livetest and internal/adapters/sfwp; remote cargo job 20261214 (352 passed) for the Rust changes; hosted go tests re-run pending

**Limits:**

- Go live tests need the hosted stack; verified by CI only

**Next:** Hosted CI green, CodeRabbit.

**Evidence:**

- apps/godspeed-casework-go/internal/livetest/harness.go
- apps/godspeed-casework-go/internal/adapters/sfwp/live_test.go
- apps/godspeed-casework-go/internal/adapters/sfwp/live_recovery_test.go
