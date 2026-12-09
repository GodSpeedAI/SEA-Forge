# Current status

**Status revision:** 491

**Stage:** Convergent governed execution: evidence-chain contracts (#203) merged onto main carrying the evidence-path driver (#204) and the experiment rules (#208)

**Summary:** The SEA-Forge integration branch now carries the frozen evidence-chain contracts (#203: versioned admission-binding and criterion-decision shapes with cross-language golden digest vectors) on top of main, which the #235 squash added the restartable evidence-path driver (#204) and the six fixed experiment rules (#208) to. The merge auto-merged every code file; only the append-only status ledger conflicted.

**Verified:**

- #203: crates/sea-forge-authority/tests/convergent_evidence_chain.rs 17/17 pass on this branch; the contract vectors reproduce byte-for-byte from an independent encoder.
- #204/#208 arrived via the merged origin/main (squash 05762ed6); PR #235 passed every required check (gate, MSRV, lint, ubuntu+macos+windows verify) before merge.
- The merge of origin/main into the integration branch produced no source conflicts; only .agents/CURRENT_STATUS.{yaml,md} conflicted and are resolved here.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Bind the approved criterion at allow (#210), then settle a criterion on qualified evidence (#212) and its branches (#216, #228).

**Evidence:**

- crates/sea-forge-authority/src/evidence_chain.rs
- crates/sea-forge-authority/tests/convergent_evidence_chain.rs
- contracts/convergent-governed-execution/
- crates/sea-forge-settlement/src/experiment_rules.rs
- crates/sea-forge-server/tests/support/authenticated.rs
