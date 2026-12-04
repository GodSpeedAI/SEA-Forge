# Current status

**Status revision:** 426

**Stage:** #162: contract library and sea-forge contract CLI

**Summary:** Core contract module (list-file parser, manifest/digest, six rules, scope), sea-forge contract init/freeze/show/verify with injectable sudo, reference page.

**Verified:**

- cargo test -p sea-forge-core --test contract: 14 passed
- cargo test -p sea-forge-cli --bin sea-forge contract: 6 passed
- cargo clippy -p sea-forge-core -p sea-forge-cli --lib --bin sea-forge --tests -- -D warnings: clean

**Limits:**

- No real sudo or account creation was run; freeze exercised only against a fake sudo and a temp root

**Next:** #163 binds contract:<sha256> at allow using verify_frozen
