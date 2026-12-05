---
type: godspeed-decision-classes
---

# Decision classes (draft for the owner to freeze)

One row per operation type (G4-Q29). `blast_radius` uses Gauntlet's four words; `contained` and `local` are
two-way doors, `cross_cutting` and `irreversible` are one-way doors and always go to the owner. A two-way
row is decided automatically only where SEA-Forge's existing policy already allows the operation and every
`automatic_when` condition is a settled claim of that name, cited by the request, in the same scope
(DR-1, DR-6). A name outside the closed set fails the load. `owner_when` is documentation for the owner;
nothing reads it. Triage only raises: removing a row makes its operation owner-decided.

| operation | blast_radius | automatic_when | owner_when |
|---|---|---|---|
| mechanical_refactor | contained | disposition_supported, regression_passed, tests_not_weakened, rollback_ref_present | it touches a public contract |
| dependency_bump | local | disposition_supported, regression_passed, lockfile_patch_minor, ci_green, rollback_ref_present | a major version, or any release or publish step |
| test_addition | contained | disposition_supported, tests_not_weakened | an existing test is weakened or deleted (a criteria change) |
| lab_skill_edit | contained | disposition_supported, lab_only, rollback_ref_present | the edit is promoted to the live library |
| tool_pruning | local | disposition_supported, regression_passed, reversible_toggle, rollback_ref_present | the removal loses an external capability or breaks a consumer |
| library_activate | local | disposition_supported, regression_passed, rollback_ref_present | the candidate changes a policy or authority envelope |
| contract_freeze | cross_cutting | none | always (contract or criteria revision) |
| local_dead_code_deletion | local | disposition_supported, regression_passed, zero_callers_on_main, rollback_ref_present | the code is unmerged or unbacked |
| convergence_deletion | cross_cutting | none | always (deleting a shared mechanism) |
| data_deletion | irreversible | none | always |
| external_publication | irreversible | none | always, unless the owner adds a standing_authorization condition |
| credential_authority_canon_change | irreversible | none | always |
| client_scope_change | irreversible | none | always (narrowing is still the owner's until S7) |
| spend | local | disposition_supported, within_spend_ceiling | the spend is above the ceiling |
