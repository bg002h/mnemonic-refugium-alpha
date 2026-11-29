# REVIEW-mr1-r272 — spec fold "Spec PR 70 prescription check"

Reviewed: `git diff 413cac1d 261c9990` (design/SPEC_refugium_mr1.md,
design/FOLLOWUPS.md), on branch `claude/spec-thread-4-vlz8ap`, head
`261c9990`. The fold answers the build thread's prescription check of spec
PR 70 (`prescription-check-spec-pr70.md` on `claude/project-thread-o0042a`):
C-1, C-2 and M-4. Build read at `e85efe53` with `git show`. The owner's
stop rule applies (2026-10-06 21:25 UTC): only Critical and Important are
reported. Line numbers are at `261c9990` unless marked otherwise.

`python3 scripts/trace-quote-check.py` on `261c9990`: 0 new misses, 0 stale
allowlist entries, 0 unparsed.

## Critical

None.

## Important

### I-1. The mixed-md1 refusal: a declared keyed seat's FP_i can still be typed from a device record and is never bound

**Location.** §5c *Fingerprints on every card*, the mixed-md1 refusal,
L14362 to L14398. The fold's item (7) is at §4 L8403 to L8418, and its
FOLLOWUPS item (1) is in `mr-pr70-prescription-spec-items`.

**Problem.** The refusal's lead tells the user to "re-encode it with every
seat's master fingerprint, each from its device record's
`[fingerprint/…]`". The route's gloss then says "FP_i that seat's master
fingerprint", printed for every seat. Only XPUB_i is said to be filled in by
`mr`. For FP_i the text does not say "the md1's own where it declares
one". The fold's new sentence binds only <keyed>, defined as "the seats of
<list> the md1 keys", where <list> is the seats the TLV leaves out. So a
seat that the md1 both keys and declares a fingerprint for has an FP_i that
the spec text has the user type from a record. That FP_i is never bound.
This is the C-2 class the fold sets out to close: "an FP_i typed for a keyed
seat that no binding or seed checks proves no key" (L14388 to L14389).

**Evidence (C-2's mix-up, on a mixed md1, followed literally).** Template
@0 (Alice), @1 (Bob), @2 (Carol), fully keyed. Bob's key was exported from
Alice's device at @1's path, so the md1 keys @1 with seed A's key. It
honestly declares `472e815c` at @0 and @1 and nothing at @2, which makes it
a mixed md1. The run is `--seat-map A,B,C` with no seeds.

1. Admission refuses the mixed md1 before any letter check (§7 `upgrade`
   *The order of admission*). <keyed> = "seat @2's key".
2. Following "every seat's master fingerprint, each from its device record",
   the user reads Bob's record for @1 (`bb5fc9ca`), so FP_1 = `bb5fc9ca`.
   The user binds only `@2=`, as the sentence says.
3. The rerun has fingerprints `472e815c`, `bb5fc9ca` and C's, so the letters
   A,B,C are consistent. No seed is given. @1 is keyed with no binding,
   which "is checked by nothing" (L20502 to L20504, review r262 M-1).
4. The card is issued, exit 0, declaring `bb5fc9ca` for seed A's key.

This is the same result as the check's C-2.

**Mitigation, as built.** At `e85efe53`, `upgrade.rs` L340 to L356 fills
each declared fingerprint into the printed command, with the gloss "each
`--fingerprint` the md1's own where it declares one, and FP_<i> … from its
device record's `[fingerprint/…]`". `md_route` (L378) prints `--fingerprint
@i=<f>` where the TLV declares one. As built, the user has to override a
filled value to reach the scenario, which is why this is Important and not
Critical. The spec is still the defect:

- Its normative text prescribes a placeholder FP_i "per seat", and its lead
  says "every seat's … each from its device record's".
- The fold's Build impact (6) says `md_route` is unchanged and defines
  <keyed> on the assumption that declared FP_i are not retyped.
- An implementation that follows the spec's words, or a user who checks the
  filled value against Bob's record and corrects it as the lead invites,
  issues the wrong card.

**Fix text.** In the refusal, replace "re-encode it with every seat's master
fingerprint, each from its device record's `[fingerprint/…]`, or with none"
with:

> re-encode it with every seat's master fingerprint, the md1's own where it
> declares one and, for <list>, each from its device record's
> `[fingerprint/…]`, or with none

In the gloss, replace "and FP_i that seat's master fingerprint (no
`--fingerprint` for none)" with:

> and FP_i that seat's master fingerprint, filled in by `mr` where the md1
> declares one, as built (no `--fingerprint` for none)

Extend <keyed> as follows:

> <keyed> the seats of <list> the md1 keys, the hot seat left out, and the
> sentence going on, wherever the md1 keys a seat outside <list>, "; and
> where you give a seat the md1 keys another fingerprint than the one
> printed for it, give that seat's key the same way"

Followed where the md1 is right, that binding is the md1's key carrying the
new fingerprint, so the xpub check passes. There is no new dead end, and
PR 67/69's fixed points are untouched. Add a Build impact (6) test: the
mixed md1 above, with FP_1 overridden and `@1=` bound, refused in *Keys*'
"is another key" text, whose one-seed reading leads to one letter.

## Lens 1: the check's scenarios followed on the new text

- **C-1, keyed hot.** The md1 keys cold @1 at `m/48'/1'/1'/2'` with the
  child's key and declares G there. The run is a record run. Check (f) now
  ends with the binding (L16111 to L16115). With FP_1 = `bb5fc9ca` and Bob's
  record bound `@1=`, the following holds in the rerun:
  - Check (f) no longer matches, because the md1 now declares `bb5fc9ca` at
    @1.
  - *Keys*' xpub check refuses. In the build it is `uprun.rs` L343 to L360.
    The E56 "exactly seat @<j>'s key" arm does not preempt, because Bob's
    xpub is not in the md1.
  - The binding carries <C>, so the new text prints (L20384 to L20399). The
    run holds `--hot-key`, so the <G> branch prints: "a BIP-85 child may fill
    only the hot seat … move this md1's funds with `create`".

  Result: refused, with the right reading.

  The earlier branch, "declared another seat's master fingerprint … one
  letter", also matches literally, because the hot seat is "another seat".
  Followed, it reruns the original md1 with @1 given the child's letter. At
  `e85efe53`, check (f)'s letter-match arm (`hotrecord.rs` L459 to L469;
  this card's seats carry `create_letters`' letters, `create.rs` L2238 to
  L2250) then refuses with "move this md1's funds with `create`". That is
  the same reading, one run later, and not a dead end.
- **C-1, unkeyed hot.** The unkeyed-hot branch now binds too (L16122 to
  L16130). Cold @1 is keyed, so the result is the same as above. Where cold
  @1 is unkeyed, the witness refuses Bob's key, with the remedy of M-1's
  class (deferred).
- **C-2.** The letter form now binds `@<a>=` and `@<b>=` (L12650 to L12658).
  The rerun goes as follows:
  - @0's record is the md1's key, carrying `472e815c`, and passes.
  - @1's record (`bb5fc9ca`, B's xpub) meets the xpub check. It carries <C>,
    so the new text prints. Its first reading applies: the original md1
    declared @0's fingerprint for @1.
  - Rerunning the original md1 without `@1=` and with `--seat-map A,A` is
    issued, and the card is accurate.

  Result: refused, then an accurate card.
- **M-4.** The `SeedKeyOtherPath` first branch binds `@<i>=` (L20430 to
  L20436). A mix-up is refused by the xpub check. The one-seed reading can
  then loop back to the same refusal in M-4's (implausible) geometry. That
  is not a wrong card and is below the stop rule.

## Lens 2: sweep of every remedy that types or re-encodes a fingerprint

| # | Text (line at `261c9990`) | Fingerprint and its source | Proven or typed | Key bound and checked in the rerun? | Verdict |
|---|---|---|---|---|---|
| 1 | §5c *A seed that disproves …* (L10817 to L10843) | <F> from a given seed | proven (seed) | seed re-given; a binding written with <C> is replaced | SAFE |
| 2 | §5c letter refusal, md1 form (L12645 to L12670) | FP_a, FP_b from signers | typed | yes: `@<a>=`, `@<b>=`; keyed: xpub check; unkeyed: witness | SAFE (C-2 closed) |
| 3 | §5c mixed-md1 refusal, seats in <list> (L14362 to L14398) | FP_i from device records | typed | yes for keyed seats in <list>; unkeyed: binding check + witness; hot: *The hot seat against the md1* | SAFE |
| 4 | §5c mixed-md1 refusal, declared keyed seats | FP_i "each from its device record" (spec text) | typed | **no** | **I-1** (as built, filled with the md1's value) |
| 5 | §7 `create` check (f), keyed-hot two-branch (L16103 to L16121) | FP_j from seat @j's signer; <fp> for the hot seat = records' G | FP_j typed; G proven (records whose key is the md1's at the hot seat) | yes: `@<j>=` → xpub check / witness | SAFE (C-1 closed) |
| 6 | check (f), unkeyed-hot branch (L16122 to L16130) | FP_j typed; G from the child's records | typed / proven by witness + (0, 0) | yes: `@<j>=` | SAFE |
| 7 | §7 `upgrade` *Keys*, xpub check's new text (L20384 to L20399) | none typed; points to the original md1 | — | — | SAFE (the one-seed branch also reaches the guardrail via check (f)) |
| 8 | *Keys*, "has seat @<i>'s fingerprint", first form (L20419 to L20425) | none (no re-encode) | — | — | SAFE |
| 9 | *Keys*, `SeedKeyOtherPath` (L20426 to L20448) | FP_i typed; <fp> for @k from the seed | typed / proven | yes: `@<i>=` | SAFE (M-4 closed) |
| 10 | keyed-seat binding refusal (L20476 to L20504) | <F> from a binding whose key equals the md1's xpub | proven (bound record = md1 key) | already bound | SAFE |
| 11 | unkeyed-seat binding refusal (L20504 to L20522) | <F> from the binding | proven by the witness | already bound | SAFE |
| 12 | swap text (L20523 to L20537) | <F> from the binding; FP_j typed | proven / typed | yes: `@<j>=` "beside this binding" | SAFE |
| 13 | hot seat, derived child (L20576 to L20583) | G of the derived child | proven | — | SAFE |
| 14 | hot seat, public record, keyed (L20584 to L20594) | G from records whose key is the md1's | proven by key; copied-wrong branch | — | SAFE |
| 15 | hot seat, unkeyed, "check `--hot-child`" + G branch (L20599 to L20604) | G from the child | proven by witness + (0, 0) | — | SAFE |
| 16 | §5c bag step `mk encode --from-md1` (R7-21, L13231 to L13238) | FP from `md decode` of the md1 / the card's | not a re-encode | — | SAFE |

## Lens 3: following the texts where the md1 is right

- **G copied or swapped onto a cold seat whose key is B's** (the r268 I-2
  and r270 I-1 cases, through check (f)). The record bound is the md1's key,
  carrying the re-encoded FP_j, so the card is issued.
- **The letter form with one fingerprint copied.** Both records bound are
  the md1's keys, so the card is issued. One seed in two seats goes to "give
  them one letter" and is issued.
- **`SeedKeyOtherPath` swap.** The card is issued.
- **The swap text.** The card is issued (as the check's table, re-checked
  on the new text).
- **Passphrase seeds.** The signer with its passphrase shows, and exports
  in its record, the passphrase fingerprint, which matches.
- **No dead end returns.** None of the following returns:
  - a keyed seat bound to a key other than the md1's: the binding is the
    md1's key;
  - Q38: every new form is gated on <C> or the fingerprints not being
    `00000000`, and a `00000000` record is checked by xpub alone;
  - TEMPLATE quoting, network-correct XPUB_i and no `--key` for unkeyed
    seats: <the md route> is unchanged and the sentence follows "moves no
    funds".
- **A record run and a derived-child run.** The hot branch of the xpub
  text prints only with `--hot-key`. In a derived-child run, the child is a
  given seed and derives a cold seat's key itself, so the guardrail refuses
  first.
- **`--no-fingerprints` and TLV-less md1s.** No new form fires. The mixed
  refusal's "with none" path carries no binding sentence.

## Lens 4: rulings

- **Q38.** Respected in every new form.
- **"Refuse mixed md1".** The refusal and its admission order are unchanged.
- **R8-1.** A bound record decides no seat: it is checked against the md1's
  xpub or the witness.
- **R7-1 and the hot/cold guardrail.** Kept, and named in the xpub text's
  <G> branch.
- **R7-21.** Recorded as ruled ("Keyed seats only", 2026-10-07 00:42 UTC)
  at L6785 and L13232. It matches the built behaviour (`jf7_items.rs` L784),
  and FOLLOWUPS' `mr-r7-spec-thread-items` makes no contrary claim.

## Lens 5: citations

- **Spec lines in the new §4 entry.** All checked: L6779 to L6794, L12640
  to L12670, L13231 to L13238, L14362 to L14430, L16103 to L16158, L20383 to
  L20418, L20426 to L20448 and L20523 to L20542.
- **Renumbered citations.** Spot-checked; they match old→new.
- **Build citations at `e85efe53`.** All verified:
  - `uprun.rs`: `seat_keys` L158, the xpub check L343 to L362, the "is
    another key" arm L357;
  - `hotrecord.rs`: `check_not_other_keys` L440 to L493;
  - `seating.rs`: L5270 to L5294 and L5450 to L5468;
  - `error.rs`: L1466 to L1480, L1565 to L1575, L3373 to L3381 and L3501;
  - `plates.rs`: `check_satisfies_in` L1112;
  - `upgrade.rs`: `admit` L282, L353, and `md_route` L378;
  - tests: `pr45_build.rs` `up_record` L1368, `jf8_e_pr69.rs`
    `run_md_encode` L371, and `jf7_items.rs` L784.
- **Placeholder.** The §4 entry still carries the placeholder "Reviews
  @REVIEWS", to be filled in at merge.

r272: C/I = 0/1
