C=0 I=0 M=4 N=2

# Prescription check, spec PR 71 (fold G: "Spec PR 70 prescription check")

Worktree `mnemonic-refugium-presc71` at `909f6e8e`: the build through BRIEF 16
plus master with spec PRs 70 and 71. The spec is byte-identical to `cac9fa0b`.
The `mr` binary was built there (debug, opt-level 2). It implements PR 67/69
but not PR 70/71.

Method:
- Each PR 70/71 re-encode branch was followed as the amended text reads.
- The md route is `mr_codec::upgrade::md_route` with the branch's fills.
  TEMPLATE was filled from `md inspect`.
- The route was run with md-cli 0.20.3 (`/scratch/cache/ci-tools/bin/md`)
  through `jf8_e_pr69::run_md_encode`. That runs sh, bash `--norc
  --noprofile`, zsh `-f` and fish `--no-config`, asserts rc 0, and checks
  agreement with md-codec in-process.
- C-1's route was also run by hand in bash, zsh and fish. All three exit 0
  with identical stdout (md5 `a789d5d3…`).
- Each re-encoded md1 was then rerun through the current `mr upgrade` with the
  `@j=` record PR 71 requires: the signer's own record at the seat's path,
  `[fp/48'/1'/j'/2']tpub…`.
- Where the current build already has the check the amended text relies on,
  the outcome is measured: the keyed-seat xpub check ("…is another key"), the
  witness, the seed checks and check (f)'s letter guardrail.
- Where only PR 70/71 text decides, I reasoned from the spec's words. That
  covers the readings the xpub refusal will print, and check (f)'s two-branch
  form.

The probes were a throwaway test file and a one-line `all.rs` registration.
Both are removed and `all.rs` is restored. `git status` is clean, and the
target dir is deleted.

## Critical

None.

## Important

None.

Every amended branch, followed with the `@j=` record, now does one of two
things:
- it issues an accurate card where the md1's key is the signer's;
- it refuses a key mix-up at the rerun, through the xpub check at a keyed seat
  or the witness at an unkeyed one.

No amended text prints a command that cannot run. Each required record is a
cold seat's record at its own BIP-48 path, or the record the seat's FP_i came
from. A hot seat is never asked for one:
- check (f) excludes it;
- the mixed sentence leaves it out;
- a seed-derived hot child reaches `SeedKeyOtherPath`, which binds only the
  cold seat, before the letter form. Measured: "seed 0 (letter C, fp 0b99c50a)
  has seat @1's fingerprint, …".

## C-1/C-2/M-4 re-run

Fixtures: owner-heir `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` on
testnet, with m13b seeds A `472e815c`, B `bb5fc9ca`, C `44d92ec1`. The hot
child is 24/0 of seed A: G `0b99c50a`, letter C. The md1 is built with
`Up`, and seat keys are overridden in its Pubkeys TLV. The witness is the
patched wallet's descriptor.

### C-1: the BIP-85 temporary-seed mix-up on cold @1

The md1 keys @1 with the child's key at `m/48'/1'/1'/2'` and declares G at
@0 and @1. It is a record run in the `up_record` shape: `--hot @0
--hot-child A:24 --hot-record A/24/0=<w1> --hot-key <4 accounts + hot path>
--hot-parent-passphrase no --first-hot-child A`, with `--seat-map C,B`.

1. **Original.** The current build refuses with the pre-PR 70 text: "the
   record's fingerprint 0b99c50a is seat @1's (seed B) …". PR 70/71 print
   check (f)'s two-branch form instead. The records give no key at
   `m/48'/1'/1'/2'`, so the guardrail's tie does not form.
2. **Branch 1 followed.** Bob's signer shows `bb5fc9ca`, so the route is
   `md encode "wsh(or_d(pk(@0/48'/1'/0'/2'/<0;1>/*),and_v(v:pkh(@1/48'/1'/1'/2'/<0;1>/*),after(1260000))))"
   --key @0=tpubDDuX…nbS --fingerprint @0=0b99c50a --key @1=tpubDDuX…CRe
   --fingerprint @1=bb5fc9ca --network testnet`. It gives rc 0 in sh, bash,
   zsh and fish, and the strings agree.
3. **Rerun without `@1=` (PR 70 alone).** It exits 0. This is the old wrong
   card, reproduced.
4. **Rerun with `--keys @1=<Bob's record at m/48'/1'/1'/2'>` (PR 71).** It
   exits 1: "mr: `@1`: the md1 card carries this seat's xpub, and record 1 is
   another key: `upgrade` keeps the md1's keys". The record carries
   `bb5fc9ca`, which the rerun md1 declares at @1, so PR 71's continuation
   applies. Because the run holds `--hot-key` records, it names both readings.
5. **Hot reading ("… so move this md1's funds with `create`").** This is the
   guardrail's remedy and the correct outcome, risk (7).
6. **One-seed reading.** Its condition also holds, because G is seat @0's
   fingerprint (see N-1). Followed literally: the original md1 without
   `@1=`, with @0 and @1 given one letter, `--seat-map C,C`. It exits 1:
   "hot child 24/0 of seed A fills seat @1: a BIP-85 child may fill only the
   hot seat; move this md1's funds with `create`". That is again the
   guardrail, so the outcome is correct. It is the same with `bob=heir:C`.
   - Under PR 70, should its two-branch form win over the letter match, the
     user who now takes the child as @1's holder sees G, and branch 2 ends
     in the same guardrail.

The same run with the hot seat unkeyed (md1 keys only @1) gives the identical
outcome at every step: exit 0 without `@1=`, refused "…is another key" with
it, and the guardrail on the one-seed reading.

With neither seat keyed (the witness shows the child's key at @1), the rerun
with Bob's record is refused by the witness: "… the fix is a new md1 card or
`create` on a new account". The funds move, which is correct here.

The cases where the md1's key is Bob's (r268 I-2 and r270 I-1) were followed
with Bob's record bound:
- **G copied onto @1:** exit 0, card fps `0b99c50a, bb5fc9ca`.
- **Swapped (@0 declares `bb5fc9ca`, @1 declares G):** exit 0.
- **Unkeyed-cold, G copied:** exit 0.

Verdict: check (f)'s keyed and unkeyed-hot branches are **SAFE**.

### C-2: Bob's key exported from Alice's device

The md1 is fully keyed. Its @1 key is seed A's at `m/48'/1'/1'/2'`, and it
declares `472e815c` at both seats. Input: `--seat-map A,B`, no seeds.

1. **Original.** "seats @0 and @1: equal master fingerprints need one letter,
   not A and B" (the pre-PR 70 text).
2. **Route.** FP_0 `472e815c`, FP_1 `bb5fc9ca`, rc 0 in all shells.
3. **Rerun without bindings (PR 70).** Exit 0, the wrong card, reproduced.
4. **Rerun with `@0=` Alice's record and `@1=` Bob's record (PR 71).** Exit 1:
   "`@1`: … record 2 is another key". @0's record is the md1's key and
   passes.
5. **One-seed reading.** The md1 it was re-encoded from declared seat @0's
   `472e815c` for @1. Followed: the original md1, `@0=` only, `--seat-map
   A,A`. `mr` first asks for the role ("role bob lists seed B, which no seat
   of this card uses"). With `bob=cosigner:A` it exits 0. The card declares
   `472e815c` at both seats, and each key is seed A's.

This is the accurate card. It carries "letter A typed, not checked" and the
`verify` steps.

Control (r268 I-1, FP_0 copied into FP_1, Bob's key at @1): the rerun with
both records exits 0, with card fps `472e815c, bb5fc9ca`.

Verdict: the letter refusal's md1 form is **SAFE**. See M-1 for the
one-seed reading's blind spot.

### M-4: `SeedKeyOtherPath` FP_i

The md1's @1 key is seed A's at an undeclared `m/48'/1'/5'/2'`, `472e815c` is
declared at @1, and `--seeds A` is given.

1. **Original.** "seed 1 (letter A, fp 472e815c) has seat @1's fingerprint,
   but its key at m/48'/1'/1'/2' is not the md1's key …" (the as-built text;
   PR 70/71 print the two-branch form here).
2. **Branch 1 without `@1=` (PR 70).** Exit 0, the wrong card, reproduced.
3. **Branch 1 with `@1=` Bob's record (PR 71).** Exit 1, "…is another key".
4. **One-seed reading.** Followed (original md1, A,A, seed A, no `@1=`), it
   is refused by the seed check. The given seed proves the path is wrong.
   Branch 2 ("if it shows <fp> … check that this md1 is the wallet") is the
   correct end.

Controls, with seed B's record bound: PR 70's swap test exits 0 (fps
`472e815c, bb5fc9ca`), and so does FP_0 copied into FP_1.

Verdict: **SAFE**.

### Other PR 71 texts

- **Swap text (item 5).** Setup: keyed @0, unkeyed @1, shared
  `m/48'/1'/0'/2'`, fps swapped, Bob's record at @1.
  - Followed with FP_0 `472e815c`, FP_1 `bb5fc9ca` and `@0=` Alice's record
    beside `@1=`: exit 0, card fps `472e815c, bb5fc9ca`.
  - The same md1 with @0 keyed by a third key X: the rerun is refused at @0
    ("…is another key"). See M-2.
  - Verdict: **SAFE**.
- **Mixed-md1 route (item 7).** MULTI `wsh(multi(2,@0,@1,@2))`, fully keyed.
  @1 holds seed A's key, `472e815c` is declared at @0 and @1, and nothing at
  @2.
  1. The current refusal prints FP_0 and FP_1 filled in. The route with
     printed FP_1 kept, FP_2 `44d92ec1` and `@2=` bound is refused by the
     letter check ("equal master fingerprints need one letter").
  2. The letter form followed (FP_1 `bb5fc9ca`, `@0=`, `@1=` and `@2=`) is
     refused: "`@1`: … record 2 is another key".
  3. The one-seed reading on that md1 (A,A,C, no `@1=`) asks for
     `--same-seed`, then for the role. With `--same-seed` and
     `alice=creator:A,C` it exits 0, with card fps `472e815c, 472e815c,
     44d92ec1`. That is accurate.
  4. **The override clause.** FP_1 typed over with `bb5fc9ca` and no `@1=`
     is the user's deviation, and it exits 0: the wrong card, as the spec
     says. Followed as the clause says (`@1=` Bob's record, `@2=`), it is
     refused "…is another key".
  5. A mixed md1 that is right, with the route and `@2=` C's record: exit 0.
  6. Verdict: **SAFE**. See M-3.
- **Xpub check's new text (item 2).** Its refusal arm exists as built, and
  every rerun above reaches it. The readings, followed, give one letter (C-2,
  mixed), the guardrail (C-1), or a seed/witness refusal that ends at "check
  that this md1 is the wallet" (M-4, unkeyed cold). None gives a wrong card
  on the single-fault scenarios. Verdict: **SAFE**, with M-1 and N-1.
- **R7-21 "Keyed seats only": none, as built.** Confirmed:
  `jf7_items::jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats`
  passes on this build. Verdict: **SAFE**.

## Minor / Nit (filed, not fixed)

- **M-1. The one-seed reading drops the only check.** It says "rerun with
  that md1, without `@i=`, and give the two seats one letter". The rerun then
  leaves a keyed seat with no seed and no binding, which nothing checks
  (r262 M-1). The reading is chosen on the md1's history, not proved.
  - Where the md1's @i key is neither the believed holder's nor seat @k's
    seed's at @i's path, the one-letter rerun **exits 0**. The card declares
    `472e815c` for a key seed A does not derive. Measured cases:
    - a third seed's key with A's fingerprint copied (two faults);
    - A's key at an undeclared `m/48'/1'/5'/2'` (M-4's shape).
  - It is caught by the "letter A typed, not checked" lines and `verify
    --seeds`.
  - It is not a regression: the build before PR 70, and PR 70 itself, issue a
    wrong card there too.
  - Fix: in that reading, keep a binding at seat @i, the record seat @k's
    signer exports at seat @i's path (or seed <k>). In C-2's true case that
    record is the md1's key and carries the declared fingerprint, so it
    passes. The other cases are refused.
- **M-2. Swap text on a two-fault md1 loops.** The case is @0 keyed by a third
  key and its fingerprints swapped. The xpub refusal's one-seed condition
  holds by construction, because a swap declares another seat's fingerprint.
  Followed, it returns to the swap text ("bind it `@0=`"), so the user never
  reaches "otherwise, check that this md1 is the wallet". It is refused at
  every step, and no card is issued.
- **M-3. A mixed md1 never offers the one-seed reading.** The case is C-2's
  mix-up at a seat the mixed md1 leaves out. The user takes FP_1 and the
  record from Bob's signer ("as its signer exports it"), and the rerun is
  refused "…is another key". No declared fingerprint triggers the one-seed
  reading, so the text ends at "check that this md1 is the wallet seat @1's
  seed belongs to". That is true and safe, but it gives no route to the
  accurate one-letter card. Taking FP_1 from the original export, Alice's
  device's `472e815c`, reaches it through the letter form instead.
- **M-4. The one-seed reading needs flags it does not name.** Followed, it
  also needs the role changed (`role bob lists seed B …`) and, inside a
  multi, `--same-seed`. Each later refusal names its own remedy.
- **N-1. Both readings match in C-1.** In C-1, "declared another seat's master
  fingerprint for seat @i" also holds for G, the hot seat's fingerprint. So
  the one-seed reading prints first, and it tells the user to give the hot
  seat and a cold seat one letter. Followed, it ends in the guardrail anyway
  (measured). Excluding the hot seat from that reading, or putting the hot
  reading first, would remove the detour.
- **N-2. A record without a fingerprint gets no readings.** The continuation
  applies only where <key> carries <C>. A signer that exports a bare xpub or
  a fingerprint-less plate for the `@j=` record gets the bare "…is another
  key" with no readings. Where the md1 is right it passes.

## Table

| Text | How followed | Result | Verdict |
|---|---|---|---|
| check (f) keyed-hot, child on cold @1 | branch 1 FP_1 `bb5fc9ca`, md 0.20.3 in all four shells, `@1=` Bob's record | refused "…is another key"; hot reading leads to the guardrail; one-seed reading leads to the guardrail (measured) | SAFE (N-1) |
| check (f) unkeyed-hot, same md1 | same | same | SAFE |
| check (f), cold @1 unkeyed (witness) | same | witness refuses: new md1 / `create` | SAFE |
| check (f), G copied / swapped (r268, r270) | branch 1 + Bob's record | exit 0, card `0b99c50a, bb5fc9ca` | SAFE |
| letter md1 form, C-2 mix-up | FP_0/FP_1 + `@0=` `@1=` | refused at @1; one-seed reading leads to A,A accurate card (exit 0) | SAFE (M-1, M-4) |
| letter md1 form, FP copied (r268 I-1) | same | exit 0, card `472e815c, bb5fc9ca` | SAFE |
| letter form / one-seed, two-fault md1 | one-seed reading | exit 0, unverified one-letter card; `verify` catches | M-1 |
| `SeedKeyOtherPath` (M-4 shape) | branch 1 + `@1=` | refused; one-seed reading refused by the seed; branch 2 ends | SAFE |
| `SeedKeyOtherPath` swap / copy | branch 1 + `@1=` | exit 0 | SAFE |
| swap text (r267 I-1) | F, FP_0 + `@0=` beside `@1=` | exit 0 | SAFE |
| swap text, @0 third key | same | refused; one-seed reading loops | M-2 |
| xpub check's new readings | as each scenario above | one letter / guardrail / "check this md1" | SAFE (M-1, N-1, N-2) |
| mixed route, printed FP kept + `@2=` | then the letter form + bindings | refused at @1; one-seed reading + `--same-seed` gives an accurate card | SAFE (M-4) |
| mixed route, override clause (`@1=` for the overridden FP_1) | `bb5fc9ca` + Bob's record | refused "…is another key" (without `@1=`: exit 0, the deviation) | SAFE |
| mixed route, C-2 mix-up at a left-out seat | FP_1 from Bob's signer + `@1=` | refused, ends at "check this md1" | M-3 |
| R7-21 "Keyed seats only" | `jf7_r7_21_…` | passes; none, as built | SAFE |
