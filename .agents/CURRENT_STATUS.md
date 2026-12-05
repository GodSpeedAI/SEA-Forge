# Current status

**Status revision:** 451

**Stage:** fix: cross-domain test freeze race

**Summary:** improvement_cross_domain's two tests both copied the contract into one shared temporary root; a parallel copy truncated criteria.md while the other test read it (CI: 'criteria.md: missing frontmatter'). The draft is now installed once.

**Verified:**

- remote job 20261205-154503-342c43: improvement_cross_domain 3 runs, 2 passed each

**Limits:**

- Test-only change.

**Next:** Merge; release 0.6.0 (#134) after #179.
