# Implementation-plan preparation

Date: 2026-12-03, evening. Status: research only. Nothing on this page is part of `design_draft.md`,
except where section 4 says a line of the draft changed.

Written while the Alternatives section of `design_draft.md` waited for its approval gate. The
Technical Plan holds three questions "for the implementation plan" (part 11 and Open Questions).
Each needs facts before it can be put to the owner as options. The anchors were read by the lead in
the integration worktrees at Horizon `42f37bd`, SEA-Forge `8ba5e432` and Cognate Workbench `738b3f5`,
and are recorded as H22.1 to H22.9 in `first-hand-checks.md`.

The options below are not ranked. Each is the owner's to choose.

## 1. Under which security profile a desk grant is admitted

### Facts

- SEA-Forge has two profiles. `hardened` is the default; `rootless_dev` is opt-in, "so a Cell never
  silently downgrades". `rootless_dev` cannot be combined with `socket_gid`, and a reload that
  changes the profile is refused: it needs a restart (`config.rs:251-282, 494-497, 704-710`).
- `hardened` means "multi-UID standing": gateway and runtime are system accounts, and the kernel
  tells callers apart by socket uid. On a rootless Cell one account stands for the operator, the
  gateway and every agent.
- Each of SEA-Forge's eight authority verbs takes a `require_hardened` flag from the caller. Under
  `rootless_dev`, a request that asks for hardened standing is refused with
  `authority_profile_refused` and `no_side_effect: true` (`lib.rs:3250-3262`;
  `cep_authority.rs:26-38`). A request that does not ask proceeds.
- On a rootless Cell a settlement receipt carries its authority profile, set to `rootless_dev`, "so
  `rootless_dev` receipts are distinguishable and refused where hardened standing is required"
  (`cep_authority.rs:491-517`).
- Horizon reads the profile from `HORIZON_AUTHORITY_PROFILE`, or treats it as `rootless_dev` when
  approval assurance is `INSECURE` or `unisolated-development`. Under `rootless_dev` the phone
  listener binds to loopback only, unless overridden (`src/remote/settings.ts:34-45, 47-60`).

### Options

| Option | Mechanism | Trade-off | Fails when |
|---|---|---|---|
| A. `hardened` only | Horizon sends the three grant verbs and every granted operation with `require_hardened`. Under `rootless_dev` SEA-Forge refuses them with the class it already has, and Horizon accepts an issuer section only when the profile is `hardened`. | One profile carries the grant, and nothing new is built to say so. | A developer wants to exercise the grant on a rootless Cell and cannot. |
| B. Both profiles, tagged | Admitted under both. A grant record and every receipt of a granted operation carry the authority profile, as settlement receipts already do. | The grant can be tried in development. | A `rootless_dev` grant record is read elsewhere as hardened standing, with the tag as the only guard. On a rootless Cell the separation of operator, gateway and agent rests on configuration, because one account stands for all three. |

## 2. What evidence a grant uses before issue #141 lands

### Facts

- Accepted on 2026-12-03: the operator verifies with a passkey when giving the grant.
- A P2 row's class default is a fresh passkey (`human_evidence: A3-UV`); its interim Stage 0B
  evidence is `A3-T`, a terminal receipt (`operations.yaml:87-92`).
- One passkey path exists in Horizon today: device enrolment. "The operator authorizes one enrolment
  with the active controller's own passkey, and the signature requires user verification on that
  phone. The challenge is the enrolment's operation digest" (`operations.yaml:694-712`;
  `src/remote/enrollment.ts:2`). The same text says: "A browser cannot produce it, and a terminal's
  typed text cannot either."
- The catalog refuses `A3-T` as a substitute where a person's presence is the point, for
  `device.recover` and for `trust.rotate`, and says of `answer.route`: "an interim A3-T receipt
  cannot stand in for the grant or for the person's evidence" (`operations.yaml:1393-1414`).
- Issue #141 is open (T5, "Single Horizon Remote Ingress, device:<id> P2 UV Gate & Headless
  Bootstrap"). Its acceptance list says phone sessions "succeed on P2 Decide approvals only with a
  fresh per-action WebAuthn UV=true assertion bound to action digest and context", and that
  "Workstations enroll a loopback desk passkey first". So it builds the per-action passkey that
  part 5.3 of the Technical Plan names. It also consolidates "the duplicate WebAuthn, CBOR, pairing
  and legacy token modules" onto `@godspeed/identity`. Read on GitHub on 2026-12-03.

### Options

| Option | Mechanism | Trade-off | Fails when |
|---|---|---|---|
| A. The paired phone's passkey | The grant's operation digest is signed by the active controller's passkey on the paired phone, with user verification, and checked against the stored key and sign count, as device enrolment does. | Built already; one ceremony to verify. | The operator has no paired phone. The enrolment proof may not fit a grant digest without change; that is not yet read. |
| B. Wait for #141 | The facility cannot be turned on until the per-action passkey on the desk routes lands. | Nothing interim to remove later. | #141 slips, and increment 1 cannot start. |
| C. The interim terminal receipt | The grant is confirmed at a local terminal under Stage 0B's `A3-T`. | No phone needed. | The contract's own text: an interim `A3-T` receipt "cannot stand in for the grant or for the person's evidence". |

## 3. How a write whose settlement call did not reach SEA-Forge is settled later

### Facts

Read on 2026-12-04; the first version of this section said no later attempt existed, which was wrong.

- Horizon stages the settlement of a navigation move. After execution the pending record moves to
  "executed", a timer is set for the moment the move's window closes, and at close Horizon records
  the closure and settles. It waits while SEA-Forge answers pending, to the close plus a grace
  (`hz-int/src/app.ts:1129-1176`; `settle-awaiting-closure.ts:1-8`).
- A later attempt exists and a person starts it. `settleNavigationIntent` returns the recorded
  reference when it is final and otherwise runs the settlement again (`app.ts:915-925`). The desk
  calls it when the person acts on a settlement card (`app.ts:2183-2195`).
- An `unavailable` answer, when SEA-Forge cannot be reached, is recorded as not final and returned.
  Nothing repeats it by itself (`app.ts:1159-1167`). A reference has the statuses `settled`,
  `unsettled`, `rejected`, `refused`, `unavailable`, `not_required`, `pending`
  (`navigation-settlement.ts:33-45`).
- SEA-Forge replays a repeated `authority.settle` from its correlation store after running
  settlement authorization again: "Nothing is re-executed." A repeated `settle_receipt` is refused
  as a replay (`sea-int/crates/sea-forge-server/src/lib.rs:2224-2246, 2436-2462`).
- The timers live in memory (`windowTimers`), so a restart drops them.

### Options

| Option | Mechanism | Trade-off | Fails when |
|---|---|---|---|
| A. A person's action at the desk, as for a navigation move | When a write's reference is not final, the panel says so and offers one control, to settle again. It calls the same settle for that operation. | The pattern Horizon already has. Nothing runs unattended. | Nobody looks at the panel. The file is written and the operation stays unsettled in SEA-Forge. |
| B. On the panel's next render | When the panel reads its file and finds a reference that is not final, Horizon repeats the settle before it renders. | No control to learn, and one path. | Nobody opens the panel. Every render of an unsettled panel costs a call to SEA-Forge. |
| C. A bounded retry after the failed call | Horizon repeats the settle with backoff, to a deadline, as it already waits for a closure that is pending. | Covers the case where nobody returns. | A long SEA-Forge outage leaves every write of the outage repeating, and a restart drops the retries. |

## 4. What this reading changed in the draft

- Goal G7 said a granted agent closes one of its own answered questions. The `answer.route` row keeps
  a fresh passkey as its human evidence, so the person approves each call. G7, part 5.5 and part 5.8
  now say so (H22.1 to H22.3).
- Part 5.5 now states the new write row's human evidence: none for an agent under a live grant,
  because the grant carries the operator's receipt. The contract has that shape already in
  `grant.redelegate` (H22.3).

## 5. Not read yet, and needed for the implementation plan

- What `content_hint` means to the authority engine today.
- The identity package's CBOR and WebAuthn code, for the credential's encoding. #141 removes
  duplicate modules and consolidates onto `@godspeed/identity`, so the issuer module should take
  its encoding from there and not add a copy.
- Horizon's agent door, binder, grammar, catalogue and configuration loader, file by file, for the
  list of files touched.
- The manifest's change protocol, and the grammar of a catalog row.
- Workbench's `workspace.file.write` surface, and its file browser's protected-path list.
- SEA-Forge's conventions for naming ledger streams, and its enrollment and reload commands.
- Whether the enrolment proof fits a grant digest (section 2, option A).
