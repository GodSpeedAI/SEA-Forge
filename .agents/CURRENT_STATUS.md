# Current status

**Status revision:** 428

**Stage:** #163: bind contract into allow

**Summary:** bind_contract in CEP decide, contract: in policy_refs, deny contract_unbound, settlement refuses contract_digest_mismatch

**Verified:**

- cargo test -p sea-forge-authority --test cep_contract_binding/cep_settlement/cep_approvals/cep_authority: 7/85/17/33 passed
- cargo clippy -p sea-forge-authority --lib --test cep_contract_binding -D warnings: clean

**Limits:**

- declaration-side contract_sha256 not added (no field in core types)

**Next:** #165 improve open/settle
