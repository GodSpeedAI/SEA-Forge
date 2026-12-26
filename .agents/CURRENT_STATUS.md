# Current status

**Status revision:** 619

**Stage:** Withdrawn authority ends what runs under it

**Summary:** The authority engine asks the policy file again before every grant and while a command or a delegated agent runs. When the file no longer allows the action on the same terms, or cannot be read, no grant is issued and the running effect is ended and recorded as withdrawn. All four sandbox kinds share one wait. A digest pin limits authority and no longer preserves a withdrawn right. Stopping an agent no longer waits for its provider to answer. Runs that failed only because GitHub had no Mac free are started again.

**Verified:**

- cargo test core, authority, sandbox, runtime, settlement, agent, server, case-runner, extension, thoth and cli: all pass but four tests that depend on this machine
- The four: a 300 ms timing test under load, two that need a closed port to refuse (WSL drops the connection), one that compares a relative target path
- The retry decides correctly on nine past attempts of CI, without starting any

**Limits:**

- The new macOS and Windows paths are compiled and tested only by CI.
- An OPA verdict given with the original request is not asked for again.

**Next:** Merge this pull request, then let Horizon and Workbench call the retry workflow.
