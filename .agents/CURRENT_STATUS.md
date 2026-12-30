# Current status

**Status revision:** 660
**Stage:** Fix O(N) parsed ledger cache eviction, Arc hold, and subject scan bottleneck
**Summary:** Added Entries::by_subject/with_subject and small-stream eviction preference (SMALL_STREAM_BYTES = 16 KiB) in sea-forge-ledger, dropped Arc<Entries> snapshots before commits/gates/seal across sea-forge-authority (cep.rs, obligation.rs, world_pin.rs), and replaced linear subject/key scans with indexed lookups. Live Cognate-Workbench v0.6.2 standing-scale.ts N=3000 improved authority p50 from 15.481ms to 2.759ms (5.6x) and full live governed N=30000 passed in 5m50s (3.405ms p50, 0/57,836 errors) versus a 10s request_timeout after 24m7s on v0.14.0.
**Verified:**
- `just crate-test sea-forge-ledger` (incl. `a_subject_finds_its_entries_after_appends_and_edits` and `small_streams_do_not_evict_large_hot_stream`)
- `just crate-test sea-forge-authority`
- `cargo test -p sea-forge-server --locked --no-fail-fast` (all passed except 2 host-network `CLOSED_PORT=1` tests returning `agent_endpoint_timeout` here)
- `just no-async-kernel`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo build --release -p sea-forge-server --bin sea-forge-server`
- `standing-scale.ts 3000 30 --authority=on` (`2.759ms` p50, `10.03 eps`, `1,580ms` server CPU, `eventLedger.ok=true`, `43s`)
- `standing-scale.ts 30000 30 --authority=on` full live (`3.405ms` p50, `6.74 eps`, `18.131 KB/case`, `0/57,836` errors, `eventLedger.ok=true`, `5m50s`)
**Limits:**
- Federation closure remains incomplete (never call complete until `matrix.py check` passes at 123/123 with 0 open material defects)
- 3 open material defects remain in `.agents/reports/2026-12-27-federation-closure/defects.json`: `DEF-RELEASE-PINS`, `DEF-LIVE-PROOFS`, `DEF-INDEPENDENT-RECHECKS`
- 2 host-network `CLOSED_PORT=1` tests in `sea-forge-server` (`t04_3_provider_unreachable...`, `t12_6_unreachable...`) timed out locally because this host drops port 1; CI verifies them on Linux runners
- `v0.14.1` release, remaining live proofs (`#312`–`#316`, `UX-10`, `IMP-4`, `ARCH-2`), final 102/102 independent check, and formal `#317` owner walkthrough remain pending
**Next:** Merge this fix PR, release SEA-Forge `v0.14.1`, stage Linux x64 binary, update `start-walkthrough.sh`, and complete remaining live proofs and closure.
**Evidence:**
- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-authority/src/cep/obligation.rs
- crates/sea-forge-authority/src/cep/world_pin.rs
- .agents/reports/2026-12-27-federation-closure/defects.json
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/318
**Ledger:** .agents/OBSERVED_DEBT.md
