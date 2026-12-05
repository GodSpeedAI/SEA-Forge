# Current status

**Status revision:** 442

**Stage:** #170: circuit breaker

**Summary:** decision-class-holds stream; a for-cause rollback of a class:auto decision holds its type (owner class) until an owner-approved decision_class_hold_clear

**Verified:**

- cargo test -p sea-forge-authority --test cep_decision_class: 13 passed (job 20261205-033433-621570)

**Limits:**

- improve CLI has no --reverts/--clears-hold flag yet

**Next:** #175
