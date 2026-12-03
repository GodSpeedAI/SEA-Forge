# Domain Docs

How the engineering skills should consume this repo's and ecosystem's domain documentation when exploring the codebase.

## Before exploring, read these

- **`.agents/reports/2026-11-20-godspeed-domain-modeling/GLOSSARY-MAP.md`**: federated ecosystem glossary map linking each owning product's `GLOSSARY.md`.
- **`.agents/reports/2026-11-20-godspeed-domain-modeling/semantic-concordance.md`** and **`semantic-convergence-ledger.md`**: canonical cross-product distinctions, equivalences, and current identifier drift.
- **`.agents/reports/2026-11-20-godspeed-domain-modeling/docs/adr/0001-federate-vocabulary-by-semantic-owner.md`**: accepted ADR establishing federated vocabulary ownership by semantic owner.
- **`docs/reference/terminology.md`**: SEA-Forge's local terminology reference.
- **`docs/decisions/`** (`ADR-001`+): SEA-Forge architecture decision records touching the area you are about to work in.
- **`GLOSSARY.md`** / **`docs/adr/`** at the repo root if present.

If `GLOSSARY.md` or `docs/adr/` do not exist at the root, **proceed silently** using the federated map, concordance, `docs/reference/terminology.md`, and `docs/decisions/`. Don't flag their absence; don't suggest creating them upfront. The `/domain-modeling` skill (reached via `/grill-with-docs` and `/improve-codebase-architecture`) creates them lazily when terms or decisions actually get resolved.

## File structure

Federated multi-context ecosystem (per `ADR-0001` and `GLOSSARY-MAP.md`), with SEA-Forge owning its local terminology and decision records under `docs/`:

```text
/
├── .agents/reports/2026-11-20-godspeed-domain-modeling/
│   ├── GLOSSARY-MAP.md
│   ├── semantic-concordance.md
│   ├── semantic-convergence-ledger.md
│   └── docs/adr/0001-federate-vocabulary-by-semantic-owner.md
├── docs/reference/terminology.md
├── docs/decisions/ADR-*.md
└── crates/
```

## Use the glossary's vocabulary

When your output names a domain concept (in an issue title, spec, refactor proposal, hypothesis, or test name), use the canonical term from `GLOSSARY-MAP.md`, `semantic-concordance.md`, and the owning context's glossary. Don't conflate distinct concepts (e.g., **World Reference** vs. **Closure Digest** vs. **Execution State Digest**, **Case Assignment** vs. **Case-Step Correlation** vs. **Expert Assignment**, **Operational Settlement** vs. **Controlled Run Settlement** vs. **Candidate Promotion**, **Tool** vs. **Capability Contract** vs. **Action Grant** vs. **Capability**).

If a concept you need isn't defined yet, that's a signal: either you're inventing language the project doesn't use (reconsider) or there's a real gap (note it for `/domain-modeling`).

## Flag ADR conflicts

If your output contradicts an existing ADR (`docs/decisions/ADR-*.md` or `0001-federate-vocabulary-by-semantic-owner.md`), surface it explicitly rather than silently overriding:

> _Contradicts ADR-0007 (event-sourced orders), but worth reopening because…_
