# Current status

**Status revision:** 430

**Stage:** #163: gate contract env overrides behind test feature

**Summary:** SEA_FORGE_CONTRACTS_ROOT and UID override only exist under feature contract-test-overrides; release binary ignores them

**Verified:**

- cep_contract_binding 7 passed; authority --lib 62; cli contract 6; clippy core/authority/cli -D warnings clean
- built sea-forge binary contains neither env var name; cargo tree -e features -p sea-forge-cli has no contract-test-overrides

**Limits:**

- not(feature) unit tests cannot run under the self dev-dependency; absence proved on the binary

**Next:** merge
