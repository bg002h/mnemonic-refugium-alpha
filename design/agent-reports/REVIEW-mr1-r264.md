# REVIEW-mr1-r264: spec fold "Journeys round 8 build: Parts C and D" (after r263)

- Diff: `git diff c7be00c5 c525b3c4`. The r263 fold itself is
  `git diff 0093d4e4 c525b3c4` (design/SPEC_refugium_mr1.md,
  design/FOLLOWUPS.md), branch `claude/spec-thread-4-vlz8ap`, head
  `c525b3c4`. Line numbers are at `c525b3c4`.
- Build checked: `claude/project-thread-o0042a` at `8dfd13b4`. md-cli
  0.20.3: descriptor-mnemonic `9ec3610`.
- Scope, under the owner's ruling (2026-10-06 21:25 UTC): Critical and
  Important only.
- Method: read only. Nothing was run.

## r263 Importants: are they fixed?

### I-1 (the md route's XPUB_i): fixed

- §5c (L13860 to L13863) now has `mr` fill each XPUB_i in from the
  md1, for the run's network, with no `--key` for a seat the md1 does
  not key. That removes both failures:
  - `md descriptor`'s mainnet default, and `md encode --network
    testnet` refusing those xpubs;
  - `md descriptor` refusing a partly keyed md1.
- §7 `upgrade`'s keyed-seat refusal fills in XPUB_i and FP_i
  (L19840 to L19842).
- Item (5), build impact (5) and FOLLOWUPS (4) and (5) say the same.
  Build impact (5)'s shell test now runs on mainnet and on testnet.
- TEMPLATE still comes from `md inspect`, which takes no network. Its
  `origins:` form and the double quotes were already checked in r263.

### I-2 (the keyed seat the md1 declares `00000000` for): fixed

- The keyed-seat ending now applies only when <C> is not `00000000`
  (L19830 to L19831).
- The closing carve-out adds "and so is any key at a keyed seat the md1
  declares `00000000` for, the card keeping that value and the seat
  seated by its xpub, step (a0)" (L19849 to L19852).
- A real-fingerprint plate at such a seat therefore matches one rule
  only, is checked by its xpub and is issued, as built. Nobody is told
  to rewrite the md1's `00000000`.
- Build impact (4) adds "at a seat whose declared fingerprint is not
  `00000000`" and the matching issue test. Item (4) and FOLLOWUPS (4)
  agree.

### I-3 (§6's shared co-signer line): fixed

- The shared line and its "THEIR_DEVICE_RECORD" switch are unchanged.
  After it, each `00000000` seat that a co-signer's or open heir's seed
  fills gets a line of its own, naming its holder by seat and giving
  `"[00000000/<path>]XPUB"` with its gloss (L16981 to L16991).
- A holder at a real-fingerprint seat still gives the device record,
  which passes. They are no longer told to write `00000000`, which
  `fingerprint_differs` refused.
- The holder of the `00000000` seat follows their own line. With the
  seed and that record, `declared_fp_check` passes the seed and the
  record fills the seat.
- Build impact (2) adds the two-co-signer test. Item (2) and FOLLOWUPS
  (2) agree.

## New Critical or Important from the r263 fold

None.

What was checked:

- **Run what you print.** The per-seat §6 line, the keyed-seat refusal
  with XPUB_i and FP_i filled in, and the mixed-md1 route were each
  followed by hand against the build's seating code and md-cli 0.20.3.
  None of them now dead-ends.
- **Keyed-seat refusal.** It is not widened to refuse a missing or
  `00000000` fingerprint, carried or declared. It still cannot be used
  to accept a wrong key, because the xpub check comes first.
- **§2 against the new keyed carve-out.** §2 (L8648 to L8656) says
  `upgrade`'s binding check compares a declared `00000000`. §7 limits
  §4's rule to "every seat the md1 does not key" (L19793 to L19794), and
  the carve-out is the specific rule for keyed seats, so the two do not
  contradict each other.
- **Rulings.** The fold agrees with Q38, R8-1, R7-1, "Refuse mixed md1",
  "Defer both" and the "highest rating decides" default. The deferral
  of r262 I-5 is unchanged and accurate.
- **Citations.**
  - Every "Cited by" range in the new entry points at the text it
    names. These include L8677 to L8680, L12217 to L12229, L12245 to
    L12263, L13843 to L13887, L15222 to L15230, L16976 to L16991,
    L17948 to L17952, L19195 to L19209, L19647 to L19651, L19817 to
    L19858 and L20689 to L20703.
  - In the rest of the file, all 814 line citations the fold renumbered
    map exactly from `0093d4e4` to `c525b3c4`. The exceptions are 5
    range ends at the two ranges the fold itself lengthened (L16991 and
    L19858), and they point at the right text.
  - The build line numbers are unchanged from those r263 checked. The
    `satisfies` citation is now L1096, which is right.

r264: C/I = 0/0
