# Current status

**Status revision:** 301

**Stage:** CognitiveOS #108 patched dependencies and Cognate verification

**Summary:** DomainForge merged the signing security update, and Cognate’s exact hosted PostgreSQL run passed. The DomainForge release, final SEA migration gates, Cognate review, and joined runtime proof are open.

**Verified:**

- DomainForge #192 merged as 750ce0255419a1a978a150094b2e441286aedc0d. Its exact PR head 5436e9b passed 47 checks including Security Audit, and had no unresolved review threads.
- DomainForge Release Please regenerated the 0.23.0 changelog on 755febc with both the leap-second and signing fixes. The regenerated branch required reapplying five previously verified expectations because the version is part of the digest.
- SEA ledger signing patch 4460b23 preserved RFC 8032 public-key and signature bytes on both old and patched dalek versions. All 71 ledger tests passed with the patched signing dependency.
- SEA pinned RealityTrace main at 1151d0b as sxr-core 0.5.0 in the isolated migration. Adapter test targets compiled, and all four evidence record contract tests passed against that pin.
- Cognate #94 at 2fbbf6a passed hosted run 46576403775 including the PostgreSQL suite. No review threads remain open. The new local PostgreSQL cases exercised concurrent restart and erasure against the same durable job.
- Workbench integration at b59e547 has green required authority and containment CI. The authority job ran three suites with zero skips, and the missing-binary control failed.

**Limits:**

- DomainForge 0.23.0 needs a fresh green release head and registry confirmation before SEA can use it.
- SEA needs the registry pin, final advisory and workspace gates, and real PostgreSQL goldens. The local RealityTrace SEC12 process aborted inside wait-timeout on the runner’s permission error and requires qualified rerun evidence.
- The approved SEA dalek major upgrade changes the Rust identity of the two re-exported key types. Two type and constructor expressions in the timestamp golden had to change for the time migration. Its expected bytes, assertions and fixture files are preserved.
- Cognate’s first independent review of 2fbbf6a exited at the usage limit and produced no findings report. A fresh independent run and the exact local full model and suite are still in progress.
- The dedicated receipt listener, metered Workbench egress and same-ref #108 investigation proof remain open.

**Next:** Verify and publish DomainForge 0.23.0, then run the final SEA migration gates. Finish the Cognate model and review, and complete the receipt and egress proof.
