# M0 (#161): one ordinary case settled through the CEP path

Recorded command sequence (run from the repository root; one cargo at a time):

```
cargo test -p sea-forge-authority --test cep_m0_ordinary_case
cargo test -p sea-forge-authority --test cep_settlement --test cep_obligation
```

The first test file drives, in process and against a real file-backed authority ledger:
`decide` (committed allow, criteria digest bound) -> `submit_evidence` -> `settle_for_receipt`.

| Case | Receipt / outcome |
|---|---|
| supporting evidence on every mandatory question | `settled`, epistemic `supported`; receipt carries `criteria_sha256` and `evidence_refs` |
| a mandatory question (default) with no evidence | `unsettled`, epistemic `unresolved`; no receipt (`NonFinal`) |
| a question declared `"mandatory": false` with no evidence | does not block |
| contradicting evidence | `rejected`, epistemic `contradicted` |
| support and contradiction on one question | `rejected`, epistemic `inconsistent` |
| no evidence at all | refused, nothing settled |

Not covered (needs a live stack): the same flow over the authenticated HTTP ingress and the Workbench
outbox. Those stay with #118.
