# Current status

**Status revision:** 443

**Stage:** #167: foolproof owner wizard for the insurance triage demo

**Summary:** run-demo.sh wizard (build, init, freeze, open, absent/present runs, card) plus short RUNBOOK and demo input files

**Verified:**

- bash -n + shellcheck run-demo.sh: clean
- wizard refusals (v0.3.0 binary, missing --bin, wrong checkout, no tty) exercised locally; CLI flags checked via rb.sh job 20261205-034611-422fb0: pass

**Limits:**

- sudo steps and real freeze not run; end-to-end wizard run is the owner's

**Next:** owner runs run-demo.sh in the integration worktree
