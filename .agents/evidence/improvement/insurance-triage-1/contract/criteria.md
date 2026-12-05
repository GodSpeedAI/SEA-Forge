---
type: godspeed-contract-criteria
contract_version: 1
---
| claim_id | statement | mandatory | ground | rule | evidence |
|---|---|---|---|---|---|
| C1 | The clause the note cites appears verbatim in the policy document pinned by digest | yes | structural | reference_match(source=c538d2144de3aa0909338cbbacf43652b3bd4850ccd55dc01d6224f28050ca9d) | cited clause text against policy-document.md |
| C2 | The note carries every required field | yes | structural | fields_present(fields=claim_ref;policy_ref;loss_type;date_of_loss;cited_clause;coverage_conclusion;recommended_action) | triage-note.json |
| C3 | The coverage conclusion is acceptable to the named reviewer | yes | judgment | human_judgment | recorded attestation of the reviewer |
