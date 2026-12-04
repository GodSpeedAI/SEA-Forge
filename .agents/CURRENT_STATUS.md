# Current status

**Status revision:** 433

**Stage:** #165: improve open/settle, residue, card, digest

**Summary:** Improvement operations on the CEP path: improve open/settle, residue on the settlement packet with its digest on the receipt, disposition card and weekly digest, runner submit phase

**Verified:**

- cargo test -p sea-forge-authority --test improvement_loop --test cep_contract_binding --test cep_authority --lib: pass
- cargo test -p sea-forge-cli --test improve_loop: 5 pass
- scripts python3 -m unittest tests/test_improvement_runner.py: 19 pass
- cargo clippy -p sea-forge-core -p sea-forge-authority -p sea-forge-cli --lib --bins --tests -D warnings: clean

**Limits:**

- CLI uses one --world file and default settlement criteria; no RealityTrace corroboration on the CLI path

**Next:** #167/#169/#173 read residue from the settlement packet
