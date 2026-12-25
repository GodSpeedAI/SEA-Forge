# Current status

**Status revision:** 618

**Stage:** Shared work chain: SEA-Forge gives meaning to its rules stage

**Summary:** CEP's godspeed.semantic_trace profile carries the five-stage work chain between the systems. A test puts a decision SEA-Forge really made into a chain and shows that CEP refuses effects that still wait, or were made, after the withdrawal. The pinned CEP validator moves to the commit that has the profile

**Verified:**

- cargo test -p sea-forge-authority --test cep_authority with REQUIRE_CEP=1: 34 passed

**Limits:**

- SEA-Forge does not end a job that already runs in a sandbox when the policy changes.
- The rest of the workspace suite has not been run on this change; CI will run it.

**Next:** Merge the contract pull requests for SEA-Forge and Cognate.
