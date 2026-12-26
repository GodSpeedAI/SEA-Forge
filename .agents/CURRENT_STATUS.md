# Current status

**Status revision:** 625

**Stage:** Withdrawn authority ends what runs under it

**Summary:** The authority engine asks the policy file again before every grant and while a command or a delegated agent runs. When the file no longer allows the action on the same terms, or cannot be read, no grant is issued and the running effect is ended and recorded as withdrawn. All four sandbox kinds share one wait. A digest pin limits authority and no longer preserves a withdrawn right. Stopping an agent no longer waits for its provider to answer. Runs that failed only because GitHub had no Mac free are started again. One watch, on a thread of its own, asks for whoever carries an effect out; a question without an answer for 30 seconds counts as a no and never delays a time limit. OpenShell commands, approvals and cancellations are asked for in the same way, and an approval holds only while the rule that asked for it is the same. Ending an effect and preventing one are now told apart: a watched effect goes on for an interval after the withdrawal, while a final step asks and acts under the lock that a withdrawal takes. Promotion is such a step, and its record names the guard.

**Verified:**

- the retry for jobs without a machine refuses a run that would wait for its own end
- the retry for jobs without a machine also takes a run that asks for itself; tried without starting anything on five real states of runs
- tests for withdrawal while an approval is awaited, for approvals and cancellations under required assurance, and for a branch checked out before the last step pass on this computer
- the sandbox tests type-check for macOS and Windows on this computer; they run in CI
- cell_episode: 26 passed; a promotion under way does not move the branch once its policy is replaced, and is recorded as atomic when it is not
- standing: 40 races between withdrawals and final steps, none done late
- cargo test core, authority, runtime, sandbox, agent, case-runner and the affected server suites: all pass; clippy clean for these, cli, extension and thoth
- sandbox_command_routing: an OpenShell command does not begin once its authority is withdrawn, and one that runs is ended
- sfwp_case_mutations: a right withdrawn after the policy was loaded approves, completes and adds nothing
- CI on macOS and Windows for the previous commit: only two model tests failed, which expected the old behaviour, on every system
- The retry decides correctly on nine past attempts of CI, without starting any

**Limits:**

- An OPA verdict given with the original request is not asked for again.
- A running effect goes on for up to half a second and the time to stop it after a withdrawal. What it does then has happened.
- A policy file other than the active one, and an active one edited by hand, take no lock: a final step under them is asked for right before, not atomic.

**Next:** Merge this pull request, then let Horizon and Workbench call the retry workflow.
