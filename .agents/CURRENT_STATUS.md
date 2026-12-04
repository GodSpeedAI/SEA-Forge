# Current status

**Status revision:** 427

**Stage:** #163: contract show --json rows

**Summary:** show --json returns tasks and regression rows; paired runner reads rows from show and drops --tasks-dir

**Verified:**

- cargo test -p sea-forge-cli --bin sea-forge contract: 6 passed
- cd scripts && python3 -m unittest tests/test_improvement_rules.py tests/test_improvement_runner.py: 26 OK

**Limits:**

- binding itself not yet committed

**Next:** bind contract in CEP allow
