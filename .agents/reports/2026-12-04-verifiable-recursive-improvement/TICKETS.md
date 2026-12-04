# Tickets (published 2026-12-04)

Spec: GodSpeedAI/SEA-Forge#158. Tickets are its sub-issues with native blocking links.

| Ticket | Issue | Blocked by | Label |
|---|---|---|---|
| Record improvement baselines | #159 | none | ready-for-agent |
| Fail closed: no-criterion run held | #160 | none | ready-for-agent |
| M0: one ordinary case end to end | #161 | #160 | ready-for-agent |
| Freeze a contract (protected directory) | #162 | none | ready-for-agent |
| Bind contract into the allow | #163 | #162 | ready-for-agent |
| Paired runner | #164 | #162 | ready-for-agent |
| Improvement open/settle, residue, card, digest | #165 | #163, #164 | ready-for-agent |
| Loop 1 in cognate | #166 | #159, #161, #165 | ready-for-human |
| Cross-domain demonstration | #167 | #165 | ready-for-agent |
| Refuse planning with no criterion (0b) | #168 | #160 (+ one release) | ready-for-agent |
| Decision triage, raise-only | #169 | #163, #165 | ready-for-agent |
| Circuit breaker | #170 | #169 | ready-for-agent |
| Scope: THOTH, library gate, no client scope yet | #171 | #162 | ready-for-agent |
| ~/.agents pre-commit backstop | #172 | none | ready-for-agent |
| Verification compression | #173 | #165 | ready-for-agent |
| Canon OCS §16 correction | #174 | none | ready-for-agent |
| S7: apply X1-X11 to artifact-native work | #175 | #169, #170, #171, #141, #142, #117, #137 | ready-for-human |
| S9: artifact-IP wiring (IP-1-IP-9) | #176 | #175 | ready-for-human |

## Existing-ticket changes applied 2026-12-04 (owner approved)

- Merged (closed as duplicate, criteria copied to the target): #143→#153, #112→#144, #110→#147,
  #109→#137, #119→#142. #111 kept open: #117 does not cover its affordance field.
- Deferred (open, `ready-for-agent` removed, "not before S8"): #121, #146, #148, #149, #150.
- Re-scoped: #118 (M0 core moved to #161; comment), #145 (escrow dropped; new criteria on top,
  original kept below; retitled).
- Left open: #152 and #154, until PR #156 merges (their work is on `integration/cognitiveos-108`).
- Checked against `main`, all kept open with status comments: #113, #114, #115, #116 (SEA-side
  digest binding done), #120. Evidence: `recon/R16-verify-113-116-120.md`.
