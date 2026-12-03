# ADR-015: Ledger signing key dependency version

## Status

Accepted

## Date

2026-12-01

## Context

SEA's ledger exports the `ed25519-dalek` signing and verifying key types in its
Rust API. Version 2 depends on `curve25519-dalek` 4, which does not meet the
current advisory remediation target. The owner approved changing the exposed
Rust key types to the version 3 dependency.

## Decision

Use `ed25519-dalek` 3 with default features disabled and `alloc`, `serde`, and
`rand_core` enabled. The resolved implementation uses `curve25519-dalek` 5.1.0.
Existing 32-byte private key files and the `ed25519:` base64 signature format
remain the ledger contract; the RFC 8032 empty-message vector pins their
compatibility. Continue to enforce the key handling and checkpoint requirements
in spec-full sections 6.3 and 7.0c.

The exported types have a new Rust type identity. Callers that name or pass
`ed25519-dalek` 2 keys must migrate to the version 3 types; this is a breaking
Rust API change. A trait facade would itself change the existing signatures,
and retaining the version 2 types would retain their curve 4 dependency.

## Evidence and limits

The fixed vector and the ledger tests pass on the isolated dependency upgrade.
The combined workspace and other platform gates remain to be run. Dependency
resolution and advisory checks must be repeated against the final combined lockfile.
