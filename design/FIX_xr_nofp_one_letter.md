# FIX: `create` refuses two seats of one letter it cannot show are one seed, on a card without the Fingerprints TLV (mr-9; architect xr-codec-refusals c3 C-A); `upgrade --no-fingerprints` joins as item B (architect xr-nofp-one-letter s1 Q3)

Decision source: coordinator report `agent-reports/architect-xr-codec-refusals-c3.md` (the
architect's rulings on mr#172 slice 1), its summary (L1-13), Q1 (L14-79: what a `00000000` record
means to `--held`) and C-A (L162-175, this item). C-A's ruling binds and is not re-decided here:
`lost-or-stolen` keeps the letter test on a card without the TLV; the fix is in `create`;
`create --no-fingerprints` refuses two seats of one letter when neither a seed nor a real
fingerprint lets it compare them; the remedy the refusal gives is to drop `--no-fingerprints` (the
TLV then carries the `00000000`s and Q1's rule fails safe); the new refusal sits beside the refusal
of two different seeds ("seat @0 and seat @3 are two different seeds with letter B …") and takes
its form. The architect's probe is `/scratch/cache/arch-xr-codec-c3/probe/nofpz.sh` (the
reviewer's keys under `/scratch/cache/whole-diff-xr-codec-refusals/s1`).

Base: mr `origin/fix/xr-codec-refusals` `bcb69496ac1e325f770c5b4b6ac1a89720e3327f` (draft PR #172;
Rust 1.85.0). mr#172 lands first, after one more fold of `lost.rs`, `kits.rs` and
`lost_or_stolen/gone.rs` (architect c3 Q1-Q3). **The builder merges master into the build branch
first** (once mr#172 has landed), then applies the blocks below; every line number below is at
bcb69496. The blocks touch none of the files that fold changes except `design/SPEC_refugium_mr1.md`
(§5f, about 8,300 lines below this FIX's §5c hunk), `design/TRACE_mr_v0_1.md` (Q1's rows replace
`fj3_zero_fp_*` rows; this FIX's rows go after `fj3_zero_fp_child_on_cold_seat`, which Q1 keeps)
and `design/FOLLOWUPS.md` (this FIX appends at the end): if a hunk then misses by offset only,
`git apply` takes it; if one fails, the builder re-anchors the hunk at the same neighbour line and
says so in the PR. The toolkit manual is read at mnemonic-toolkit origin/master
`f42e686d5442e0a53417dcebc91b653cc303146f`.

Track: small-fix. One refusal is added in mr-codec (`create_letters`, a new variant of the
existing `Error`); no flag, no type and no command is added. `upgrade --no-fingerprints` joins as
item B (architect xr-nofp-one-letter s1 Q3): the same refusal, naming `upgrade`. Printed text is added (the refusal),
so the toolkit manual changes in lockstep (section 8) and `ci/toolkit-manual.rev` is bumped as
CLAUDE.md says. Funds path: every sentence a holder could rely on has a row (section 5).

**Status: ready to build.** STOP S-1 is answered (coordinator `agent-reports/architect-xr-nofp-one-letter-s1.md`
Q1): an addendum or a carry-over names the seeds or a room successor. `upgrade --no-fingerprints`
joins as item B (s1 Q3). P-1's text stands (s1 Q2).
The places marked **[P]** are wordings or names this FIX drafts; section 3 lists them for the
reviewer. Review r1 (coordinator `agent-reports/review-fix-xr-nofp-one-letter-r1.md`, 0C/2I/4M/3N)
is folded: I-1 and I-2 (two printed levers that sent the holder back to the new refusal), M-2 (a
`built`-stage row), M-4, N-1 and N-3 here; M-1 and M-3 are FOLLOWUPS entries, unfixed; N-2 is the
build's re-anchor (build notes below). The scoped re-review of that fold (coordinator
`agent-reports/review-fix-xr-nofp-one-letter-fold-scoped.md`, 0C/0I/3M/1N) is folded: M-1 (row 24, a control), M-2 (the coverage
map names `create` only; FOLLOWUPS `xr-nofp-one-letter-upgrade-lever-row`), M-3 (the gate's BUILT skip line and
count) and N-1 (section 9's transcript).

How to build it: on a branch from this document's commit, merge master, then `git apply` each
block's text as written, in document order: A-spec, A-code, A-tests, A-trace, Z-followups. Test
first: with block A-tests alone, section 4's rows are RED as stated; with every block, GREEN.
`bash scripts/xr-nofp-one-letter-fix-gate.sh` checks that (section 9); its `built` stage checks
the build branch. The builder decides nothing: every name, text and row is below.

Build notes. (1) On mr#172's head (merged with master) two blocks need re-anchoring, as the
paragraph above allows: block A-trace (its context at `design/TRACE_mr_v0_1.md` L6937 is in rows
that mr#172's Q1 fold rewrote; `git apply -C1` takes it at about L6951) and block Z-followups (the
end of `design/FOLLOWUPS.md` has moved). Blocks A-spec, A-code and A-tests apply with offsets.
(2) Row `fj3_nofp_letter_remedy_card_lost_shape_one` (RED table row 23) is run by the gate's `built`
stage only: it fails on any tree without mr#172's `lost-or-stolen` fold, so a green `built` stage
proves that fold is in the tree.

## 1. Item A (Critical, funds; architect c3 C-A): two seats of one letter on a card without the TLV

### 1.1 What the holder sees

On the base, a creator who types a seat map with one letter at two seats and gives both seats'
records as `[00000000/…]` (a signer that exports no fingerprint), with `--no-fingerprints` and the
typed-letter consents, gets a card (exit 0), whether the two seats are one seed or two. On a card
without the Fingerprints TLV one letter means one seed (§5f *Seats and seeds of an ITEM*: "where
both … give the two seats fingerprints" never holds there, so the letter decides). When the two
seats are two seeds, `lost-or-stolen <card> --destroyed ms1@3 --destroyed signer@3 --held @0`
then prints "you hold seats @0" and "no seat is left without a plate or signer: every shape spends
as before", though shape 1 (`multi(2,@1,@3)`) has lost seat @3's only seed (architect probe, on
bcb69496 and with Q1's diff alike).

With this FIX, `create` mints a card without the TLV only when it has shown that every two seats of
one letter are one seed: a given seed (`--seeds`) derives both seats' keys, or both records carry
the same real master fingerprint (two different real ones are already refused, "… are two
different seeds with letter B …"). Otherwise it refuses, exit 1, before any line of the card, with
(for seats @0 and @3 of letter B; seat numbers are stored seats, as in the neighbouring refusal):

~~~text
mr: seat @0 and seat @3 have letter B, but `create` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, so drop `--no-fingerprints`
~~~

The neighbouring refusal it sits beside and takes its form from (`Error::LetterTwoSeeds`,
`crates/mr-codec/src/error.rs:2604-2606`):

~~~text
mr: seat @0 and seat @3 are two different seeds with letter B: make a new seed for one of them with a free letter; an heir holding both could not tell them apart
~~~

Both open with the two seats ("seat @<a> and seat @<b>") and the letter, give the reason after a
colon and the remedy last after a semicolon; the new one names why `create` cannot tell (no given
seed derives both keys; `00000000` is no fingerprint) and its one remedy (**[P] P-1**, the
wording). It is checked in the same seat-pair loop, before the typed-letter consent ("… letters
typed, not checked against a seed …"), so a holder without `--accept-typed-letter` sees this
refusal first rather than a consent whose remedy would lead to it. Followed, the remedy mints the
same card with the TLV, whose `00000000`s Q1's rule reads as two seeds (row
`fj3_nofp_letter_remedy_tlv_mints`; Q1's `fj3_zero_fp_lost_both_zero_other_seed_not_held` covers
`lost-or-stolen` on it).

A room successor given `--no-fingerprints` refuses the same way (its TLV follows the flag, so the
remedy works). An addendum or a carry-over of a card without
the TLV refuses too, with the chain form of the remedy (architect s1 Q1): "… reads one letter
as one seed, and an addendum or a carry-over of a card without them writes none: give the seed of seat
@0 and of seat @3 with `--seeds`, or make a room successor (`--supersedes` with `--room`) without
`--no-fingerprints`". `upgrade --no-fingerprints` refuses the same seats, naming `upgrade` (item B).

Two printed levers would send the holder back into this refusal, so they are withheld where the
refusal would follow (review r1 I-1, I-2). (a) The up-front capacity refusal of a card with the TLV
names `--no-fingerprints` as a lever only when the card, left without the TLV, would not meet this
refusal: while two seats of one letter are not shown to be one seed it reads "… 42 bytes over the
chunked capacity of 64 × 45 = 2,880 bytes: shrink the slot table (fewer rows or the `classic`
preset)" and nothing else (with `--seeds <z>` given for both seats it names the flag as before, and
the flag mints). (b) A seat with no master fingerprint at all (an mk1 plate made with `mk encode
--privacy-preserving`) on a card with the TLV, whose letter another seat has, is refused as "mr:
seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its
origin fingerprint", without the "or pass `--no-fingerprints`" the same refusal ends with where no
other seat has the letter (a new variant, `SeatNoFingerprintKnownLetterShared`, same prefix).

### 1.2 The case table

Every cell was run on the base binary and the fix binary (the code block below applied), by shell
probes over the reviewer's keys (`/scratch/cache/whole-diff-xr-codec-refusals/s1/keys`, signet
derivations at testnet paths): `/scratch/cache/nofp-letter-logs/first.sh` (first cards, 48 cells),
`chain.sh` (successors and addenda, 128 cells), `add.sh` (64 addendum cells adding a new seat),
outputs `first-base.txt`, `first-fix.txt`, `chain-base.txt`, `chain-fix.txt`, `add-base.txt`,
`add-fix.txt`, classified by `summ.py` into `first-table.md` and `chain-table.md` (every outcome
classified; none other). Seat @0 is seed z (letter B), seat @3 seed z again ("one seed") or seed w
of letter B ("two seeds"); seats @1 (C) and @2 (F) are other seeds, their letters consented
throughout. "real" is a record with its seed's own fingerprint, "zero" one written
`[00000000/…]`. "given" is which seats' seeds `--seeds` holds; "consent" is
`--accept-typed-letter @0 @3`. Where the two records' fingerprints differ (real/zero), alice's
role is spelled `B#<fp>,B#00000000` as `create` asks; that refusal ("role alice lists letter B,
which seats @0, @3 share with different fingerprints: write it `B#FINGERPRINT`") precedes the
letter check on both binaries and is not a cell. Keys without an origin are refused at parse on
both ("an xpub without its `[fingerprint/path]` origin"), so a seat's fingerprint is always real
or `00000000`.

Outcomes: **mints** (exit 0); **NEW** (this FIX's refusal); **two seats** ("seat @0 and seat @3
are two different seeds with letter B …"); **two given** ("seed 1 and seed 2 are two different
seeds with letter B …"); **consent** (the typed-letter refusal, "… letters typed, not checked
against a seed …" or "seat 3: letter B typed, not checked …").

**First card, `--no-fingerprints`** (48 cells; one row per fingerprint pair and seeds given, the
consent axis as two columns):

| seeds | @0/@3 | given | base, consent | base, no consent | fix, consent | fix, no consent | the rule |
|---|---|---|---|---|---|---|---|
| one | real/real | none | mints | consent | mints | consent | shown (equal real fps) |
| one | real/real | both | mints | mints | mints | mints | shown (seed) |
| one | real/zero | none | **mints** | consent | NEW | NEW | not shown |
| one | real/zero | both | mints | mints | mints | mints | shown (seed) |
| one | zero/real | none | **mints** | consent | NEW | NEW | not shown |
| one | zero/real | both | mints | mints | mints | mints | shown (seed) |
| one | zero/zero | none | **mints** | consent | NEW | NEW | not shown |
| one | zero/zero | both | mints | mints | mints | mints | shown (seed) |
| two | real/real | none, @0, @3 | two seats | two seats | two seats | two seats | refused today |
| two | real/real | both | two given | two given | two given | two given | refused today |
| two | real/zero | none | **mints** | consent | NEW | NEW | not shown |
| two | real/zero | @0 | **mints** | consent | NEW | NEW | not shown |
| two | real/zero | @3 | two seats | two seats | two seats | two seats | refused today (w's seed gives @3 a real fp) |
| two | real/zero | both | two given | two given | two given | two given | refused today |
| two | zero/real | none | **mints** | consent | NEW | NEW | not shown |
| two | zero/real | @0 | two seats | two seats | two seats | two seats | refused today |
| two | zero/real | @3 | **mints** | consent | NEW | NEW | not shown |
| two | zero/real | both | two given | two given | two given | two given | refused today |
| two | zero/zero | none, @0, @3 | **mints** | consent | NEW | NEW | not shown |
| two | zero/zero | both | two given | two given | two given | two given | refused today |

The bold cells are the hole: 10 consent cells mint on the base (3 of them one seed, which the
card cannot tell from two). The real/zero cells with one seed are the reading the architect left
open ("one real fingerprint and one `00000000`"): one real fingerprint compares nothing, so the
rule refuses them.

**Later cards** (128 cells). Parent PB is the C-A card (two seeds, both `00000000`, minted on the
base); parent PC is one seed z at B@0 and B@3, both `00000000`, `--no-fingerprints`, minted with
`--seeds z` (it mints on both binaries). Each later card retypes seats @0 and @3 as given ("real"
or "zero"); the addendum adds shape `wsh(multi(2,@0,@3))` with `--same-seed`; the carry-over
replaces @2 with seed H; the room successor re-keys every seat at round 1, with
`--no-fingerprints` ("room, flag") or without ("room, TLV"). The consent axis changes nothing
(the seats' letters are the parent's, which the typed-letter rule skips), so each row is both
consent cells:

| parent | @0/@3 | given | addendum | carry-over | room, flag | room, TLV |
|---|---|---|---|---|---|---|
| PB | zero/zero | none | **mints** -> NEW | **mints** -> NEW | **mints** -> NEW | mints -> mints |
| PB | real/zero, zero/real | none | **mints** -> NEW | **mints** -> NEW | **mints** -> NEW | mints -> mints |
| PB | real/real | none | two seats | two seats | two seats | two seats |
| PB | any | both | two given | two given | two given | two given |
| PC | zero/zero, real/zero, zero/real | none | **mints** -> NEW | **mints** -> NEW | **mints** -> NEW | mints -> mints |
| PC | real/real | none | mints | mints | mints | mints |
| PC | any | both | mints | mints | mints | mints |

("x -> y": base x, fix y; a single word: the same on both.) A new seat that takes a letter the
chain already uses is refused on both binaries by the chain's letter-reuse rule ("seed letter B at
seat @3 is already used by card … a letter is never reused within a chain while its plates are
kept", all 64 `add.sh` cells), so in a later card the two seats of one letter are always seats the
card it follows has. Every cell that mints under the fix is one seed shown by a given seed or by
equal real fingerprints, or a room successor with the TLV: the rule holds in all 176 cells.

The rows of section 1.5 take one cell of each kind: the C-A cell (two seeds, zero/zero, none), one
seed zero/zero, one seed real/zero, two seeds zero/zero with @0's seed, the no-consent order, the
three controls (one seed with its seed; one seed real/real; two seeds real/real), the remedy, and
PC's room (flag, TLV), carry-over (none, both) and addendum (none).

### 1.3 Spec delta

§5c *Checking the letters at `create`*, the list of what it refuses (L15555-15607): one new item,
after "two different seeds with the same letter" (L15555-15567) and before "a seat map that
disagrees with the keys' origin fingerprints" (L15568). The item's refusal text is P-1's. Old (L15566-15568):

~~~text
    gives `export` seeds for several cards at once. `create` cannot see
    other cards' seeds, so it prints this rule;
  - a seat map that disagrees with the keys' origin fingerprints, when
~~~

New: the same three lines with the item between the second and the third, as block A-spec
writes it. Block A-spec also (review r1 I-1, I-2) adds, after that item, the item "a seat with no
master fingerprint on a card with the TLV is refused without the `--no-fingerprints` remedy when
another seat has its letter (the item above would refuse it)"; and adds to the four places that
state the capacity lever's only exception ("`upgrade`'s shared-letter exception, below, cannot
arise in `create`, which refuses such seeds, §5c; r49 n2", "unless two of the wallet's seeds share
a letter (§5c)", three times, the third at base L33806, section 9) the clause "nor is the flag named, in `create` or `upgrade`, while two seats
of one letter are not shown to be one seed, which a card without the TLV refuses, §5c,
FIX_xr_nofp_one_letter" (inside the existing parenthesis for the second, third and fourth; after "r49 n2;"
for the first). The quoted record of an earlier PR's build impact (`> … unless two of the wallet's
seeds share a letter`, L1739) is left as it is.

**Block `A-spec`** (`git apply`):

```diff
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
index edca5ef0..b4523fc7 100644
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -15565,6 +15565,43 @@ the header cleaner than a must-be-0 flag would. With it goes
     the heir will hold together**, not just this card's, because the heir
     gives `export` seeds for several cards at once. `create` cannot see
     other cards' seeds, so it prints this rule;
+  - **two seats of one letter that nothing compares, on a card without
+    the Fingerprints TLV** (a first card or a room successor given
+    `--no-fingerprints`, and an addendum or a carry-over of a card
+    without the TLV, which writes none, §5d). Such a card reads one
+    letter as one seed (§5f *Seats and seeds of an ITEM*), so `create`
+    mints it only when every two seats of one letter are shown to be one
+    seed: by a given seed that derives both seats' keys, or by two equal
+    real master fingerprints (two different ones are the refusal above).
+    A declared `00000000` shows nothing (§9 Q38), so a seat whose record
+    declares it and whose key no given seed derives is compared with no
+    other seat. This refusal is checked with the refusal above, before
+    the typed-letter refusal (below), names both seats and the letter,
+    and reads "seat @<a> and seat @<b> have letter <L>, but `create`
+    cannot tell whether they are one seed: no given seed derives both
+    keys, and a record's `00000000` is no fingerprint to compare; a card
+    without fingerprints reads one letter as one seed, so drop
+    `--no-fingerprints`" (*default*, architect xr-codec-refusals c3 C-A:
+    such a card made from two seeds of one letter got "every shape spends
+    as before" from `lost-or-stolen` over a lost shape; with the TLV the
+    card carries the `00000000`s and §5f's test fails safe). In an
+    addendum or a carry-over, whose TLV the flag does not decide, the
+    remedy reads "a card without fingerprints reads one letter as one
+    seed, and an addendum or a carry-over of a card without them writes
+    none: give the seed of seat @<a> and of seat @<b> with `--seeds`, or
+    make a room successor (`--supersedes` with `--room`) without
+    `--no-fingerprints`" (architect xr-nofp-one-letter s1 Q1: a given
+    seed that derives both keys mints, two given seeds meet "seed <i>
+    and seed <j> are two different seeds with letter <L> …", and a room
+    successor carries the TLV). `upgrade` given `--no-fingerprints`
+    refuses the same seats with the same text, `upgrade` in place of
+    `create` (architect xr-nofp-one-letter s1 Q3: an md1 without the
+    TLV whose records declare `00000000` reached a card without it over
+    two seeds of one letter), and keeps its refusal of two different
+    real fingerprints (below);
+  - a seat with no master fingerprint on a card with the TLV is refused
+    without the `--no-fingerprints` remedy when another seat has its
+    letter (the item above would refuse it);
   - a seat map that disagrees with the keys' origin fingerprints, when
     they have them: equal fingerprint must go with equal letter, and
     different fingerprints with different letters (P), except as `upgrade`
@@ -28366,11 +28403,11 @@ register the `-tr` members
   a `--root` run, which always carries it, T2; fold I, *default*)
   (owner ruling 2026-09-29, r48 m3: the TLV is the largest payload lever after the
   table; `upgrade`'s shared-letter exception, below, cannot arise in
-  `create`, which refuses such seeds, §5c; r49 n2). For `upgrade` the slot table (fewer rows or the `classic`
+  `create`, which refuses such seeds, §5c; r49 n2; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter). For `upgrade` the slot table (fewer rows or the `classic`
   preset) is the lever the refusal names, since the template and keys
   are fixed (§7 `upgrade`); when the md1 lacked a Fingerprints TLV that
   `upgrade` is adding, the refusal also names `--no-fingerprints`,
-  unless two of the wallet's seeds share a letter (§5c) (owner ruling 2026-09-29, r47 I-1, r48 m1: this corrects the Q11
+  unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter) (owner ruling 2026-09-29, r47 I-1, r48 m1: this corrects the Q11
   fold's reason "since P is fixed", which that TLV makes false, since it
   changes P; naming the flag amends the ruled "slot table only", §9
   Q11). (The Δ a template preset
@@ -29685,7 +29722,7 @@ register the `-tr` members
   (fewer rows or the `classic` preset) as the lever, owner ruling
   2026-09-29, and `--no-fingerprints` when `upgrade` is adding a
   Fingerprints TLV the md1 lacked, unless two of the wallet's seeds
-  share a letter (§5c), §7 `create`, *default*, r47 I-1, r48 m1) work
+  share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter), §7 `create`, *default*, r47 I-1, r48 m1) work
   exactly as in `create`, except that `upgrade` admits two existing
   seeds that share a letter and seats them by fingerprint, which needs
   the Fingerprints TLV: with `--no-fingerprints` it refuses such a
@@ -33803,7 +33840,7 @@
     slot table (fewer rows or the `classic` preset), and
     `--no-fingerprints` ("(4 bytes a seat)"; *default*, E51 fix-list) when
     the card is adding a Fingerprints TLV (for `upgrade`, one the md1
-    lacked), unless two of the wallet's seeds share a letter (§5c) (§7,
+    lacked), unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter) (§7,
     r47 I-1, r48 m1, m3). **Ruled**, owner 2026-09-29 ("Also suggest
     it"): naming `--no-fingerprints` as a lever in the `upgrade` refusal
     (and in `create`'s) amends the earlier "slot table only" wording,
```

### 1.4 Code delta

`crates/mr-codec/src/seating.rs` `create_letters`, the seat-pair loop (L5752-5810): before the
`(Some(x), Some(y))` match, a pair of seats with one letter, on a card without the TLV
(`!inputs.fingerprints`), of which either fingerprint is not a
real one (`None` or `00000000`, after a given seed that derives the seat's key has replaced it with
the seed's own, L5555) is refused. A pair the hot pre-pass skips (`skip`) is not compared, as in
the loop's other checks; the hot seat of a record run (`by_record`) is compared, as the loop's
other checks do. `crates/mr-codec/src/error.rs`: the new variant
`Error::LetterNotComparedNoFingerprints { a: u8, b: u8, letter: char }` (**[P] P-2**, the name),
after `LetterTwoSeeds`. The mr-cli `mr:` prefix and exit 1 are every `Error`'s (no mapping is
added). Both `create_letters` calls (`app/create.rs:2735`, the hot pre-pass, and `:2907`) reach it.
The block also adds the variant's fixture to `every_error` in `crates/mr-codec/tests/m9_guard.rs`
(section 6), so it applies and passes alone. The variant also carries `upgrade: bool` (the verb it
names) and `follows: bool` (the chain form of the remedy). `run_numbered` sets `follows` for a chain
run that is not `--supersedes` with `--room` (`letter_follows`, architect s1 diff
/scratch/cache/arch-xr-nofp-s1/q1q3-code.diff), and the check drops `!inputs.upgrade` (item B).

Review r1 I-1: in `crates/mr-codec/src/app/create.rs`, after `let shared_letter = !by_fp.is_empty();`
(the capacity refusal's lever, `let lever = match up`), `unshown` is true when two seats of one
letter are not both real-fingerprinted (a given seed has already replaced a seat's fingerprint with
its own); the lever is then `Some(_) => fps_added && !shared_letter && !unshown` and, for `create`,
`fps_on && !unshown && …`. Review r1 I-2: in `create_letters`, where `SeatNoFingerprintKnown(i)` is
returned (the card carries the TLV), a seat `j != i`, not skipped, with seat `i`'s letter returns
the new `Error::SeatNoFingerprintKnownLetterShared(i)` instead (its text is the old one without
", or pass `--no-fingerprints`"; its fixture is in `every_error`). Review r1 M-4: the variant's
rustdoc says "`create_letters` returns `follows: false`; `create`'s chain runs set it", since
`seating::create_letters` is `pub` and a direct library caller always gets the flag form. `upgrade`
reaches the same return; see section 6 for the tests whose text changes.

**Block `A-code`** (`git apply`):

```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
index b9bef7ba..e65389ec 100644
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -1624,6 +1624,27 @@ struct MoreBuilt {
     source: String,
 }
 
+/// [`mr_codec::Error::LetterNotComparedNoFingerprints`] with its remedy for
+/// a card whose TLV follows the card it is given (`follows`).
+fn letter_follows(e: mr_codec::Error, follows: bool) -> mr_codec::Error {
+    match e {
+        mr_codec::Error::LetterNotComparedNoFingerprints {
+            a,
+            b,
+            letter,
+            upgrade,
+            ..
+        } => mr_codec::Error::LetterNotComparedNoFingerprints {
+            a,
+            b,
+            letter,
+            upgrade,
+            follows,
+        },
+        e => e,
+    }
+}
+
 fn run_numbered(
     a: &CreateRequest,
     raw: Option<&uprun::UpgradeRaw>,
@@ -1642,6 +1663,11 @@ fn run_numbered(
     let fps_on = chain
         .as_ref()
         .map_or(!a.no_fingerprints, |ch| ch.fingerprints);
+    // An addendum or a carry-over: the card follows the one it is given,
+    // so `--no-fingerprints` does not decide its TLV, and the letter refusal
+    // of a card without it names the seeds or a room successor instead
+    // (spec §5c; architect xr-nofp-one-letter s1 Q1).
+    let tlv_follows = chain.is_some() && !(a.supersedes.is_some() && a.room.is_some());
 
     // `upgrade`: the md1 card and its witness, read and admitted before
     // anything is printed (spec §7 `upgrade`).
@@ -2732,7 +2758,8 @@ fn run_numbered(
                     skip_seat: hot_seat,
                     chain_kept: chain_kept.clone(),
                 };
-                let letters = seating::create_letters(&seats, &li)?;
+                let letters = seating::create_letters(&seats, &li)
+                    .map_err(|e| letter_follows(e, tlv_follows))?;
                 Ok((0..n)
                     .filter(|&i| Some(i as u8) != hot_seat)
                     .map(|i| KnownSeat {
@@ -2904,7 +2931,8 @@ fn run_numbered(
         chain_kept: chain_kept.clone(),
     };
     // Failures and warnings are mapped once, in `run`.
-    let letters = seating::create_letters(&seats, &li)?;
+    let letters =
+        seating::create_letters(&seats, &li).map_err(|e| letter_follows(e, tlv_follows))?;
     // `upgrade`: a given seed that derives a seat's key and disproves the
     // fingerprint the md1 declares there is refused once the letters are
     // known, before any line of the card (spec §5c *A seed that disproves a
@@ -3440,10 +3468,19 @@ fn run_numbered(
         .map(|i| i as u8)
         .collect();
     let shared_letter = !by_fp.is_empty();
+    // Two seats of one letter that no given seed and no two real master
+    // fingerprints show are one seed: without the TLV `create_letters`
+    // refuses them (§5c), so `--no-fingerprints` is no lever there.
+    let real = |k: usize| letters.fingerprints[k].is_some_and(|f| f != Fingerprint::from([0u8; 4]));
+    let unshown = (0..seats.len()).any(|i| {
+        (i + 1..seats.len())
+            .any(|j| letters.letters[i] == letters.letters[j] && !(real(i) && real(j)))
+    });
     let lever = match up {
-        Some(_) => fps_added && !shared_letter,
+        Some(_) => fps_added && !shared_letter && !unshown,
         None => {
             fps_on
+                && !unshown
                 && !root_mode
                 && chain.as_ref().is_none_or(|ch| {
                     ch.kind == chainrun::Kind::Room
diff --git a/crates/mr-codec/src/error.rs b/crates/mr-codec/src/error.rs
index e0c0eccd..71430c52 100644
--- a/crates/mr-codec/src/error.rs
+++ b/crates/mr-codec/src/error.rs
@@ -2600,6 +2600,12 @@ pub enum Error {
         "seat {0}: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint, or pass `--no-fingerprints`"
     )]
     SeatNoFingerprintKnown(u8),
+    /// [`Error::SeatNoFingerprintKnown`] at a seat whose letter another
+    /// seat has: `--no-fingerprints` is no remedy there (spec §5c).
+    #[error(
+        "seat {0}: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint"
+    )]
+    SeatNoFingerprintKnownLetterShared(u8),
     /// `create`: two different seeds with one letter (spec §5c).
     #[error(
         "{a} and {b} are two different seeds with letter {letter}: make a new seed for one of them with a free letter; an heir holding both could not tell them apart"
@@ -2612,6 +2618,29 @@ pub enum Error {
         /// The letter.
         letter: char,
     },
+    /// `create` or `upgrade` of a card without the Fingerprints TLV: two
+    /// seats of one letter that no given seed and no two real master
+    /// fingerprints show are one seed (spec §5c; architect xr-codec-refusals
+    /// c3 C-A, xr-nofp-one-letter s1 Q1 and Q3). `create_letters` returns
+    /// `follows: false`; `create`'s chain runs set it.
+    #[error(
+        "seat @{a} and seat @{b} have letter {letter}, but `{verb}` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, {remedy}",
+        verb = if *.upgrade { "upgrade" } else { "create" },
+        remedy = no_tlv_letter_remedy(*.a, *.b, *.follows)
+    )]
+    LetterNotComparedNoFingerprints {
+        /// The first seat.
+        a: u8,
+        /// The second seat.
+        b: u8,
+        /// The letter.
+        letter: char,
+        /// `upgrade` rather than `create`.
+        upgrade: bool,
+        /// An addendum or a carry-over of a card without the TLV, which
+        /// writes none whatever `--no-fingerprints` says.
+        follows: bool,
+    },
     /// A seat map that disagrees with the keys' origin fingerprints (spec
     /// §5c).
     #[error("seats @{a} and @{b}: {why}")]
@@ -5162,6 +5191,20 @@ fn truncated_tail(field: &str) -> String {
     }
 }
 
+/// The remedy of [`Error::LetterNotComparedNoFingerprints`]: the flag where
+/// it decides the TLV (a first card, a room successor, `upgrade`); the seeds
+/// or a room successor where the card follows one without the TLV (an
+/// addendum, a carry-over; architect xr-nofp-one-letter s1 Q1).
+fn no_tlv_letter_remedy(a: u8, b: u8, follows: bool) -> String {
+    if follows {
+        format!(
+            "and an addendum or a carry-over of a card without them writes none: give the seed of seat @{a} and of seat @{b} with `--seeds`, or make a room successor (`--supersedes` with `--room`) without `--no-fingerprints`"
+        )
+    } else {
+        "so drop `--no-fingerprints`".to_owned()
+    }
+}
+
 /// The next step a seat-key line's seed refusal gives a holder of a
 /// passphrase seed (errata E55 R5-4 (c); journey J7 M-5): `verify` takes no
 /// passphrase yet.
diff --git a/crates/mr-codec/src/seating.rs b/crates/mr-codec/src/seating.rs
index 891188d0..7f2eb18b 100644
--- a/crates/mr-codec/src/seating.rs
+++ b/crates/mr-codec/src/seating.rs
@@ -5754,6 +5754,25 @@ pub fn create_letters(seats: &[CreateSeat], inputs: &LetterInputs) -> Result<Cre
             if skip(a) || skip(b) {
                 continue;
             }
+            // `create` or `upgrade` without the Fingerprints TLV: a card
+            // without it reads one letter as one seed (spec §5f), so two
+            // seats of one letter are minted only when a given seed or two
+            // real master fingerprints show they are one seed; `00000000`
+            // decides nothing (§9 Q38; architect xr-codec-refusals c3 C-A,
+            // xr-nofp-one-letter s1 Q3). `follows` is set by the caller.
+            let real = |f: Option<Fingerprint>| f.filter(|f| *f != Fingerprint::from([0u8; 4]));
+            if !inputs.fingerprints
+                && letters[a] == letters[b]
+                && (real(fps[a]).is_none() || real(fps[b]).is_none())
+            {
+                return Err(Error::LetterNotComparedNoFingerprints {
+                    a: a as u8,
+                    b: b as u8,
+                    letter: letter_char(letters[a]),
+                    upgrade: inputs.upgrade,
+                    follows: false,
+                });
+            }
             let (Some(x), Some(y)) = (fps[a], fps[b]) else {
                 continue;
             };
@@ -5852,6 +5871,9 @@ pub fn create_letters(seats: &[CreateSeat], inputs: &LetterInputs) -> Result<Cre
     }
     if inputs.fingerprints {
         if let Some(i) = (0..n).find(|&i| fps[i].is_none() && !skip(i)) {
+            if (0..n).any(|j| j != i && !skip(j) && letters[j] == letters[i]) {
+                return Err(Error::SeatNoFingerprintKnownLetterShared(i as u8));
+            }
             return Err(Error::SeatNoFingerprintKnown(i as u8));
         }
     }
diff --git a/crates/mr-codec/tests/m9_guard.rs b/crates/mr-codec/tests/m9_guard.rs
index b6fcc19e..01099e0c 100644
--- a/crates/mr-codec/tests/m9_guard.rs
+++ b/crates/mr-codec/tests/m9_guard.rs
@@ -5208,11 +5208,33 @@ fn every_error() -> Vec<Error> {
         },
         Error::SeatsUnconfirmed { seats: s("@1, @2") },
         Error::SeatNoFingerprintKnown(3),
+        Error::SeatNoFingerprintKnownLetterShared(3),
         Error::LetterTwoSeeds {
             a: s("seed 1"),
             b: s("seed 2"),
             letter: 'A',
         },
+        Error::LetterNotComparedNoFingerprints {
+            a: 0,
+            b: 3,
+            letter: 'B',
+            upgrade: false,
+            follows: false,
+        },
+        Error::LetterNotComparedNoFingerprints {
+            a: 0,
+            b: 3,
+            letter: 'B',
+            upgrade: false,
+            follows: true,
+        },
+        Error::LetterNotComparedNoFingerprints {
+            a: 1,
+            b: 2,
+            letter: 'C',
+            upgrade: true,
+            follows: false,
+        },
         Error::LetterFingerprintDisagree {
             a: 1,
             b: 2,
```

### 1.5 New rows

A new test file, `crates/mr-cli/tests/fj3_nofp_letter.rs`, installed in `tests/all.rs` in sorted
order (after `fj3_member`); twenty-four rows named `fj3_nofp_letter_*` (**[P] P-3**, the file and
row prefix), the first twenty each one cell of section 1.2; rows 21 and 22 are review r1's I-1 and
I-2 cells, row 23 (M-2) runs in the gate's `built` stage only, and row 24 (scoped re-review M-1; placed after row 21 in the file) is a control that passes on the base. Seeds are `fj1_common::seed` (`seed('B', 0)` and
`seed('B', 3)` are two seeds of letter B), records `record_at`, `00000000` by
`fj2_common::zero_fp`; every `create` goes through `fj1_common::create_output` (testnet, the tip,
`--no-other-cards-on-these-paths`).

**Block `A-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
index cc4f6342..b5bbedf6 100644
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -96,6 +96,8 @@ mod fj3_los;
 mod fj3_lost;
 #[path = "fj3_member.rs"]
 mod fj3_member;
+#[path = "fj3_nofp_letter.rs"]
+mod fj3_nofp_letter;
 #[path = "fj3_pages.rs"]
 mod fj3_pages;
 #[path = "fj3_zero_fp.rs"]
diff --git a/crates/mr-cli/tests/fj3_nofp_letter.rs b/crates/mr-cli/tests/fj3_nofp_letter.rs
new file mode 100644
index 00000000..de76a317
--- /dev/null
+++ b/crates/mr-cli/tests/fj3_nofp_letter.rs
@@ -0,0 +1,602 @@
+//! FIX_xr_nofp_one_letter (architect xr-codec-refusals c3 C-A): on a card
+//! without the Fingerprints TLV one letter means one seed (spec §5f *Seats
+//! and seeds of an ITEM*), so `create` mints two seats of one letter there
+//! only when a given seed or two real master fingerprints show they are
+//! one seed; `00000000` decides nothing (§9 Q38).
+
+#[allow(unused_imports)]
+use crate::fj1_common::*;
+#[allow(unused_imports)]
+use crate::fj2_common::*;
+#[allow(unused_imports)]
+use crate::fj3_common::*;
+use crate::m11_common::seeds_arg;
+use crate::m13b_common::{MULTI, Paths, TAG, Up};
+use mr_codec::corpus_m10a::SeedSpec;
+use mr_codec::seeds::Seed;
+
+/// The new refusal for seats @0 and @3 of letter B (spec §5c).
+const REFUSAL: &str = "mr: seat @0 and seat @3 have letter B, but `create` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, so drop `--no-fingerprints`";
+
+/// The refusal in an addendum or a carry-over of a card without the TLV,
+/// which writes none whatever the flag (architect xr-nofp-one-letter s1 Q1).
+const CHAIN_REFUSAL: &str = "mr: seat @0 and seat @3 have letter B, but `create` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, and an addendum or a carry-over of a card without them writes none: give the seed of seat @0 and of seat @3 with `--seeds`, or make a room successor (`--supersedes` with `--room`) without `--no-fingerprints`";
+
+/// `upgrade`'s refusal for seats @1 and @2 of letter C (architect
+/// xr-nofp-one-letter s1 Q3).
+const UP_REFUSAL: &str = "mr: seat @1 and seat @2 have letter C, but `upgrade` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, so drop `--no-fingerprints`";
+
+/// `--no-fingerprints` and the consent for every typed letter.
+const NOFP: [&str; 9] = [
+    "--no-fingerprints",
+    "--accept-typed-letter",
+    "@0",
+    "--accept-typed-letter",
+    "@1",
+    "--accept-typed-letter",
+    "@2",
+    "--accept-typed-letter",
+    "@3",
+];
+
+/// The two shapes: `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`.
+fn two_shapes() -> String {
+    shapes(&["wsh(multi(2,@0,@1,@2))", "wsh(multi(2,@1,@3))"])
+}
+
+/// `record` as typed: with its seed's real fingerprint, or `00000000`.
+fn form(record: String, real: bool) -> String {
+    if real { record } else { zero_fp(&record) }
+}
+
+/// A first card, seat map B,C,F,B: seat @0 is seed('B', 0)'s key, seat @3
+/// is `at3`'s key (seed('B', 0) again: one seed; seed('B', 3): two seeds),
+/// each record with its real fingerprint or `00000000`; alice's role spells
+/// letter B by fingerprint where the two records differ (`B#…`).
+fn first_args(at3: &Seed, real0: bool, real3: bool, extra: &[&str]) -> Vec<String> {
+    let b0 = seed('B', 0);
+    let mut a = s(&["--shapes", &two_shapes(), "--seat-map", "B,C,F,B", "--keys"]);
+    a.extend([
+        format!("@0={}", form(record_at(&b0, 0, 0), real0)),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={}", form(record_at(at3, 3, 0), real3)),
+    ]);
+    let spell = |real: bool, sd: &Seed| if real { fp(sd) } else { "00000000".to_owned() };
+    let alice = if real0 == real3 {
+        "alice=creator:B".to_owned()
+    } else {
+        format!(
+            "alice=creator:B#{},B#{}",
+            spell(real0, &b0),
+            spell(real3, at3)
+        )
+    };
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    a.extend(s(extra));
+    a
+}
+
+/// `first_args` with `--no-fingerprints`, every consent, then `extra`.
+fn nofp_args(at3: &Seed, real0: bool, real3: bool, extra: &[&str]) -> Vec<String> {
+    let mut x = NOFP.to_vec();
+    x.extend_from_slice(extra);
+    first_args(at3, real0, real3, &x)
+}
+
+/// Card PC: one seed, seed('B', 0), at seats @0 and @3, both records
+/// `00000000`, no Fingerprints TLV, the seed given: it mints.
+fn pc() -> Made {
+    let w = words('B', 0);
+    create(&nofp_args(&seed('B', 0), false, false, &["--seeds", &w]))
+}
+
+/// The C-A card: seats @0 and @3 two different seeds of letter B, both
+/// records `00000000`, `--no-fingerprints`, no seed given.
+#[test]
+fn fj3_nofp_letter_two_seeds_refused() {
+    let o = create_output(&nofp_args(&seed('B', 3), false, false, &[]));
+    exit(&o, 1);
+    has_line(&err(&o), REFUSAL);
+}
+
+/// One seed at both seats, both records `00000000`, no seed given: nothing
+/// shows they are one seed, so the card is refused as the two-seed card is.
+#[test]
+fn fj3_nofp_letter_one_seed_refused() {
+    let o = create_output(&nofp_args(&seed('B', 0), false, false, &[]));
+    exit(&o, 1);
+    has_line(&err(&o), REFUSAL);
+}
+
+/// One seed, seat @0's record with its real fingerprint and seat @3's
+/// `00000000`: one real fingerprint compares nothing.
+#[test]
+fn fj3_nofp_letter_real_and_zero_refused() {
+    let o = create_output(&nofp_args(&seed('B', 0), true, false, &[]));
+    exit(&o, 1);
+    has_line(&err(&o), REFUSAL);
+}
+
+/// Two seats, both `00000000`, seat @0's seed given: it derives seat @0's
+/// key only, so seat @3 is still not compared. Seat @0 now carries its
+/// seed's fingerprint, so alice's role is spelled `B#<fp>,B#00000000`, as
+/// `create` asks.
+#[test]
+fn fj3_nofp_letter_one_seat_seed_given_refused() {
+    let w = words('B', 0);
+    let mut a = nofp_args(&seed('B', 3), false, false, &["--seeds", &w]);
+    let i = a.iter().position(|x| x == "alice=creator:B").expect("role");
+    a[i] = format!("alice=creator:B#{},B#00000000", fp(&seed('B', 0)));
+    let o = create_output(&a);
+    exit(&o, 1);
+    has_line(&err(&o), REFUSAL);
+}
+
+/// Without `--accept-typed-letter @0 @3` the refusal is still this one,
+/// not the typed-letter consent (it is checked first, beside the refusal of
+/// two different seeds).
+#[test]
+fn fj3_nofp_letter_before_typed_letter() {
+    let o = create_output(&first_args(
+        &seed('B', 3),
+        false,
+        false,
+        &[
+            "--no-fingerprints",
+            "--accept-typed-letter",
+            "@1",
+            "--accept-typed-letter",
+            "@2",
+        ],
+    ));
+    exit(&o, 1);
+    has_line(&err(&o), REFUSAL);
+    lacks(&err(&o), "letters typed, not checked against a seed");
+}
+
+/// Control: the seed given derives both keys, so the card mints.
+#[test]
+fn fj3_nofp_letter_seed_shows_one_seed() {
+    let m = pc();
+    assert!(
+        m.card()
+            .card_seats()
+            .fingerprints
+            .iter()
+            .all(Option::is_none)
+    );
+}
+
+/// Control: two equal real fingerprints show one seed, so the card mints.
+#[test]
+fn fj3_nofp_letter_real_fps_show_one_seed() {
+    let o = create_output(&nofp_args(&seed('B', 0), true, true, &[]));
+    exit(&o, 0);
+}
+
+/// Control: two different real fingerprints keep the refusal of two
+/// different seeds, unchanged.
+#[test]
+fn fj3_nofp_letter_real_fps_differ_unchanged() {
+    let o = create_output(&nofp_args(&seed('B', 3), true, true, &[]));
+    exit(&o, 1);
+    has_line(
+        &err(&o),
+        "mr: seat @0 and seat @3 are two different seeds with letter B: make a new seed for one of them with a free letter; an heir holding both could not tell them apart",
+    );
+}
+
+/// The remedy: the C-A card's command without `--no-fingerprints` mints,
+/// and the card carries `00000000` for seats @0 and @3.
+#[test]
+fn fj3_nofp_letter_remedy_tlv_mints() {
+    let m = create(&first_args(
+        &seed('B', 3),
+        false,
+        false,
+        &["--accept-typed-letter", "@0", "--accept-typed-letter", "@3"],
+    ));
+    let card = m.card();
+    let f = &card.card_seats().fingerprints;
+    let zero = Some("00000000".to_owned());
+    assert_eq!(
+        (f[0].map(|x| x.to_string()), f[3].map(|x| x.to_string())),
+        (zero.clone(), zero)
+    );
+}
+
+/// A room successor of PC with `--no-fingerprints`, no seed given, both
+/// records `00000000`: refused, the remedy the first card's.
+#[test]
+fn fj3_nofp_letter_room_refused() {
+    let o = create_output(&room_args(&pc(), &["--no-fingerprints"]));
+    exit(&o, 1);
+    has_line(&err(&o), REFUSAL);
+}
+
+/// The room successor without `--no-fingerprints` carries the TLV and mints.
+#[test]
+fn fj3_nofp_letter_room_remedy_mints() {
+    let m = create(&room_args(&pc(), &[]));
+    assert!(
+        m.card()
+            .card_seats()
+            .fingerprints
+            .iter()
+            .all(Option::is_some)
+    );
+}
+
+/// A carry-over successor of PC (seat @2 replaced by seed H), no seed
+/// given: it writes no TLV, and seats @0 and @3 are not compared.
+#[test]
+fn fj3_nofp_letter_carry_over_refused() {
+    let o = create_output(&carry_args(&pc(), &[]));
+    exit(&o, 1);
+    has_line(&err(&o), CHAIN_REFUSAL);
+}
+
+/// Control: the carry-over with seed('B', 0) given mints.
+#[test]
+fn fj3_nofp_letter_carry_over_seed_mints() {
+    let w = words('B', 0);
+    let o = create_output(&carry_args(&pc(), &["--seeds", &w]));
+    exit(&o, 0);
+}
+
+/// An addendum of PC with shape `wsh(multi(2,@0,@3))`, no seed given: it
+/// writes no TLV, and seats @0 and @3 are not compared.
+#[test]
+fn fj3_nofp_letter_addendum_refused() {
+    let o = create_output(&addendum_args(&pc(), &[]));
+    exit(&o, 1);
+    has_line(&err(&o), CHAIN_REFUSAL);
+}
+
+/// The same addendum given `--no-fingerprints` (admitted after a card
+/// without the TLV, a no-op there): the same refusal, whose remedy is not
+/// "drop `--no-fingerprints`".
+#[test]
+fn fj3_nofp_letter_addendum_flag_same_remedy() {
+    let o = create_output(&addendum_args(&pc(), &["--no-fingerprints"]));
+    exit(&o, 1);
+    has_line(&err(&o), CHAIN_REFUSAL);
+}
+
+/// An addendum of `parent` with shape `wsh(multi(2,@0,@3))`, seats @0 and
+/// @3 seed('B', 0)'s keys with `00000000`, then `extra`.
+fn addendum_args(parent: &Made, extra: &[&str]) -> Vec<String> {
+    let p = parent;
+    let b0 = seed('B', 0);
+    let mut a = s(&[
+        "--addendum-to",
+        &p.value(),
+        "--no-other-addenda",
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@3))"]),
+        "--same-seed",
+        "--keys",
+    ]);
+    a.extend([
+        format!("@0={}", zero_fp(&record_at(&b0, 0, 0))),
+        format!("@3={}", zero_fp(&record_at(&b0, 3, 0))),
+    ]);
+    a.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:F",
+    ]));
+    a.extend(s(extra));
+    a
+}
+
+/// A room successor of `parent`, every seat at round 1, seats @0 and @3
+/// seed('B', 0)'s keys with `00000000`, then `extra`.
+fn room_args(parent: &Made, extra: &[&str]) -> Vec<String> {
+    let b0 = seed('B', 0);
+    let mut v = s(&[
+        "--supersedes",
+        &parent.value(),
+        "--no-other-addenda",
+        "--room",
+        "16",
+        "--shapes",
+        &two_shapes(),
+        "--keys",
+    ]);
+    v.extend([
+        format!("@0={}", zero_fp(&record_at(&b0, 0, 1))),
+        key('C', 1, 1),
+        key('F', 2, 1),
+        format!("@3={}", zero_fp(&record_at(&b0, 3, 1))),
+    ]);
+    v.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:F",
+    ]));
+    v.extend(s(extra));
+    v
+}
+
+/// A carry-over successor of `parent` replacing seat @2 with seed H at
+/// round 1, seats @0 and @3 seed('B', 0)'s keys with `00000000`, then
+/// `extra`.
+fn carry_args(parent: &Made, extra: &[&str]) -> Vec<String> {
+    let b0 = seed('B', 0);
+    let mut v = s(&[
+        "--supersedes",
+        &parent.value(),
+        "--no-other-addenda",
+        "--replace",
+        "@2",
+        "--word1",
+        &format!("@2={}", word1('H', 2)),
+        "--keys",
+    ]);
+    v.extend([
+        format!("@0={}", zero_fp(&record_at(&b0, 0, 0))),
+        key('C', 1, 0),
+        key('H', 2, 1),
+        format!("@3={}", zero_fp(&record_at(&b0, 3, 0))),
+    ]);
+    v.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:H",
+    ]));
+    v.extend(s(extra));
+    v
+}
+
+/// An md1 without the Fingerprints TLV, `wsh(multi(2,@0,@1,@2))` at per-seat
+/// paths, seat @0 seed A, seats @1 and @2 seeds `c1` and `c2` of letter C,
+/// every record `00000000`, every typed letter consented, `--same-seed`,
+/// then `extra`.
+fn up_nofp(c1: &str, c2: &str, extra: &[&str]) -> Up {
+    let mut u = Up::new(MULTI);
+    u.owners = vec![
+        SeedSpec::tag(0, TAG),
+        SeedSpec::tag(2, c1),
+        SeedSpec::tag(2, c2),
+    ];
+    u.paths = Paths::PerSeat;
+    u.md1_fps = false;
+    u.record_fingerprints = false;
+    u.roles = Some(if c1 == c2 {
+        vec!["alice=creator:A,C".into()]
+    } else {
+        vec!["alice=creator:A,C".into(), "bob=cosigner:C".into()]
+    });
+    u.extra = s(&[
+        "--accept-typed-letter",
+        "@0",
+        "--accept-typed-letter",
+        "@1",
+        "--accept-typed-letter",
+        "@2",
+        "--same-seed",
+    ]);
+    u.extra.extend(s(extra));
+    u
+}
+
+/// `upgrade --no-fingerprints` over two seeds of letter C, both records
+/// `00000000`: refused (architect xr-nofp-one-letter s1 Q3).
+#[test]
+fn fj3_nofp_letter_upgrade_two_seeds_refused() {
+    let o = up_nofp("m13b-c1", "m13b-c2", &["--no-fingerprints"]).run();
+    exit(&o, 1);
+    has_line(&err(&o), UP_REFUSAL);
+}
+
+/// `upgrade --no-fingerprints` over one seed of letter C at seats @1 and
+/// @2, both records `00000000`, no `--seeds`: refused, the card cannot tell.
+#[test]
+fn fj3_nofp_letter_upgrade_one_seed_refused() {
+    let o = up_nofp("m13b-c1", "m13b-c1", &["--no-fingerprints"]).run();
+    exit(&o, 1);
+    has_line(&err(&o), UP_REFUSAL);
+}
+
+/// The remedy: the same two-seed `upgrade` without `--no-fingerprints`
+/// mints, its Fingerprints TLV declaring `00000000` at seats @1 and @2.
+#[test]
+fn fj3_nofp_letter_upgrade_remedy_mints() {
+    let o = up_nofp("m13b-c1", "m13b-c2", &[]).run();
+    exit(&o, 0);
+}
+
+/// Control: two seeds of letter C whose records carry their real
+/// fingerprints keep `upgrade`'s own refusal.
+#[test]
+fn fj3_nofp_letter_upgrade_real_fps_unchanged() {
+    let mut u = up_nofp("m13b-c1", "m13b-c2", &["--no-fingerprints"]);
+    u.record_fingerprints = true;
+    let o = u.run();
+    exit(&o, 1);
+    has_line(
+        &err(&o),
+        "mr: seats @1, @2 have different seeds of letter C: `upgrade` with `--no-fingerprints` cannot seat two seeds that share a letter; keep the Fingerprints TLV",
+    );
+}
+
+/// Control: the one-seed `upgrade --no-fingerprints` with that seed given
+/// (`--seeds`) mints: the seed derives both seats' keys.
+#[test]
+fn fj3_nofp_letter_upgrade_seed_shows_one_seed() {
+    let c = SeedSpec::tag(2, "m13b-c1");
+    let sa = seeds_arg(&[&c]);
+    let o = up_nofp("m13b-c1", "m13b-c1", &["--no-fingerprints", "--seeds", &sa]).run();
+    exit(&o, 0);
+}
+
+/// A template of 16 tap leaves, each `pk(@k)` under 16 `older()` locks.
+fn big() -> String {
+    let mut leaves = Vec::new();
+    for k in 0..16 {
+        let mut inner = format!("pk(@{k})");
+        for m in 0..16 {
+            inner = format!("and_v(v:older({}),{inner})", 60000 + k * 100 + m);
+        }
+        leaves.push(inner);
+    }
+    fn tree(v: &[String]) -> String {
+        if v.len() == 1 {
+            return v[0].clone();
+        }
+        let mid = v.len() / 2;
+        format!("{{{},{}}}", tree(&v[..mid]), tree(&v[mid..]))
+    }
+    format!("tr(UNSPENDABLE(liana),{})", tree(&leaves))
+}
+
+/// 31 set-wait rows over 16 units (a file of its own per call).
+fn big_rows() -> String {
+    let rows: Vec<String> = (1..=31)
+        .map(|s| vec![format!("set-wait:{}", 1000 + s); 16].join(" "))
+        .collect();
+    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
+    let k = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
+    crate::m11_common::scratch(
+        &format!("fj3-nofp-big-{}-{k}.rows", std::process::id()),
+        &rows.join("\n"),
+    )
+}
+
+/// A 16-seat tap card with the Fingerprints TLV, over the chunked capacity
+/// by 42 bytes; seats @0 and @3 are one seed of letter B, both records
+/// `00000000`, every other seat a seed of its own letter. `seeds` gives
+/// that seed.
+fn capacity_cell(seeds: bool) -> std::process::Output {
+    use crate::m13a_common::Cr;
+    let f = big_rows();
+    let mut c = Cr::new(&big()).table(&["--slots", &f]);
+    c.owners[0] = SeedSpec::tag(1, crate::m13a_common::TAG);
+    c.owners[3] = SeedSpec::tag(1, crate::m13a_common::TAG);
+    c.owners[1] = SeedSpec::tag(0, crate::m13a_common::TAG);
+    for j in [0u32, 3] {
+        let r = zero_fp(&c.record(j));
+        c.record_over.insert(j, r);
+    }
+    let mut c = c.with(&["--accept-typed-letter", "@0", "--accept-typed-letter", "@3"]);
+    if seeds {
+        c = c.seeds_of(&[0]);
+    }
+    c.run()
+}
+
+/// The capacity refusal of a card with the TLV whose seats @0 and @3 of
+/// letter B no given seed shows are one seed: `--no-fingerprints` is no
+/// lever there (without the TLV the card would be refused for those seats),
+/// so the refusal names the slot table only. With the seed given the flag
+/// is a lever again.
+#[test]
+fn fj3_nofp_letter_capacity_lever_withheld() {
+    let o = capacity_cell(false);
+    exit(&o, 1);
+    let e = err(&o);
+    holds(
+        &e,
+        "shrink the slot table (fewer rows or the `classic` preset)",
+    );
+    assert!(
+        !e.contains("`--no-fingerprints`"),
+        "capacity refusal names the flag:\n{e}"
+    );
+    let o = capacity_cell(true);
+    exit(&o, 1);
+    holds(&err(&o), "`--no-fingerprints`");
+}
+
+/// One real fingerprint and one `00000000` on seats of one letter compare
+/// nothing: the flag is no lever (the row `capacity_lever_withheld` has both zero).
+#[test]
+fn fj3_nofp_letter_capacity_lever_withheld_real_and_zero() {
+    use crate::m13a_common::Cr;
+    let f = big_rows();
+    let mut c = Cr::new(&big()).table(&["--slots", &f]);
+    c.owners[0] = SeedSpec::tag(1, crate::m13a_common::TAG);
+    c.owners[3] = SeedSpec::tag(1, crate::m13a_common::TAG);
+    c.owners[1] = SeedSpec::tag(0, crate::m13a_common::TAG);
+    let r = zero_fp(&c.record(3));
+    c.record_over.insert(3, r);
+    let o = c.with(&["--accept-typed-letter", "@3"]).run();
+    exit(&o, 1);
+    let e = err(&o);
+    assert!(!e.contains("`--no-fingerprints`"), "names the flag:\n{e}");
+}
+
+/// Control: the same over-capacity card with the TLV, but only seat @3
+/// declares `00000000` and its letter is shared with no other seat, so no
+/// two seats of one letter are unshown and `--no-fingerprints` stays a
+/// lever. It passes on the base too.
+#[test]
+fn fj3_nofp_letter_capacity_lever_kept_distinct_letters() {
+    use crate::m13a_common::Cr;
+    let f = big_rows();
+    let mut c = Cr::new(&big()).table(&["--slots", &f]);
+    let r = zero_fp(&c.record(3));
+    c.record_over.insert(3, r);
+    let o = c.with(&["--accept-typed-letter", "@3"]).run();
+    exit(&o, 1);
+    holds(&err(&o), "`--no-fingerprints`");
+}
+
+/// Seat @0 is seed('B', 0) with its real record; seat @3 is the same seed's
+/// key as an mk1 plate made `--privacy-preserving`, so it has no
+/// fingerprint, on a card with the TLV: the refusal does not offer
+/// `--no-fingerprints`, which the new letter refusal would turn back.
+#[test]
+fn fj3_nofp_letter_no_fp_plate_no_flag_lever() {
+    let rec = record_at(&seed('B', 0), 3, 0);
+    let (_, rest) = rec.strip_prefix('[').unwrap().split_once('/').unwrap();
+    let (path, xpub) = rest.split_once(']').unwrap();
+    let kc = mk_codec::KeyCard::new(
+        vec![[1, 2, 3, 4]],
+        None,
+        path.parse::<bitcoin::bip32::DerivationPath>()
+            .expect("path"),
+        xpub.parse::<bitcoin::bip32::Xpub>().expect("xpub"),
+    );
+    let plate = mk_codec::encode(&kc).expect("mk1").join(" ");
+    let mut a = first_args(
+        &seed('B', 0),
+        true,
+        true,
+        &[
+            "--accept-stub-mismatch",
+            "--accept-typed-letter",
+            "@0",
+            "--accept-typed-letter",
+            "@3",
+        ],
+    );
+    let i = a.iter().position(|x| x.starts_with("@3=")).expect("key");
+    a[i] = format!("@3={plate}");
+    let o = create_output(&a);
+    exit(&o, 1);
+    has_line(
+        &err(&o),
+        "mr: seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint",
+    );
+}
+
+/// `built` stage only (it needs mr#172's `lost-or-stolen` fold in the
+/// tree): the remedy card of the C-A cell, with the TLV carrying
+/// `00000000` at seats @0 and @3, is read truly by `lost-or-stolen`: with
+/// seat @3's plate and signer destroyed and only seat @0 held, shape 1 is
+/// lost.
+#[test]
+fn fj3_nofp_letter_remedy_card_lost_shape_one() {
+    let m = create(&first_args(
+        &seed('B', 3),
+        false,
+        false,
+        &["--accept-typed-letter", "@0", "--accept-typed-letter", "@3"],
+    ));
+    let o = los_on(&[&m], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    holds(&out(&o), "shape 1: never spendable again");
+}
```

### 1.6 TRACE rows

Twenty-five rows, one per test, after `fj3_zero_fp_child_on_cold_seat` (L6939), Phase `XRNL`
(**[P] P-3**, the label), each quoting the new §5c item (rows 21 to 24: the clause added to the
capacity lever's sentence, the new item after it, the remedy item, and the control of the clause). `python3 scripts/trace-quote-check.py`:
0 new misses; `python3 scripts/trace-runs-check.py`: 0 new misses, 0 not listed (no row is about a
command `mr` prints, so `scripts/trace-runs-rows.txt` is not changed).

**Block `A-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
index 2672962e..2723615c 100644
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -6957,6 +6957,31 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5c | L10993 | "the hot/cold guardrail, parent confirmation" | (FIX_xr_codec_refusals E, whole-diff s2 I-1) a ONE-shape card `wsh(or_d(pk(@0),multi(2,@1,@2,@3)))`, seat map B,C,F,B, seats @0 and @3 one seed B, seat @3's record real and then `00000000` (`--accept-typed-letter @3`): `create` without `--hot-cold-seed`, each exit 1, a stderr line holding "pass `--hot-cold-seed` to accept", no "card digest:" | P | XRCR | fj3_zero_fp_hot_cold_guard_one_shape | |
 | §5c | L10991 | "it identifies no seat and is not compared" | (FIX_xr_codec_refusals E, whole-diff s2 I-2) `create` with shapes `wsh(multi(2,@0,@1,@2))` and `wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))`, seat map B,C,F,D, seat @1 (seed C) and seat @3 (seed D) both records `00000000` (`--accept-typed-letter @1` and `@3`): exit 0, stdout holds "card digest:" (two letters, two seeds: no hot/cold refusal) | P | XRCR | fj3_zero_fp_two_zeros_two_letters | |
 | §5c | L18054 | "or whose xpub at the seat's origin, belongs to a" | (FIX_xr_codec_refusals B, the fold's check of `hot::child_on_cold_seat`) fixture N's `create` with seat @2's key child 24/0 of seed B at @2's path, `--seeds <seed B>`, its record's fingerprint the child's and then `00000000` (`--accept-typed-letter @2`): each exit 1, stderr holds "seat @2 is child 24/0 of seed B: a BIP-85 child may fill only the hot seat", no "card digest:" | P | XRCR | fj3_zero_fp_child_on_cold_seat | |
+| §5c | L15580 | "seat @<a> and seat @<b> have letter <L>, but `create` cannot tell whether they are one seed" | (FIX_xr_nofp_one_letter, architect c3 C-A) a first card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, `--no-fingerprints` and `--accept-typed-letter @0 @1 @2 @3`, seat @0 seed B and seat @3 a different seed of letter B, both records declaring `00000000`, no `--seeds`: exit 1, a stderr line exactly "mr: seat @0 and seat @3 have letter B, but `create` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, so drop `--no-fingerprints`" | P | XRNL | fj3_nofp_letter_two_seeds_refused | |
+| §5c | L15572 | "mints it only when every two seats of one letter are shown to be one seed" | (FIX_xr_nofp_one_letter) the same card with one seed B at @0 and @3, both records `00000000`, no `--seeds`: exit 1, the same stderr line | P | XRNL | fj3_nofp_letter_one_seed_refused | |
+| §5c | L15576 | "A declared `00000000` shows nothing" | (FIX_xr_nofp_one_letter) one seed B at @0 and @3, seat @0's record with its real fingerprint and seat @3's `00000000` (alice's role `B#<fp>,B#00000000`): exit 1, the same stderr line | P | XRNL | fj3_nofp_letter_real_and_zero_refused | |
+| §5c | L15574 | "by a given seed that derives both seats' keys" | (FIX_xr_nofp_one_letter) the two-seed card of the first row with `--seeds <seat @0's seed>` (alice's role `B#<fp>,B#00000000`): exit 1, the same stderr line | P | XRNL | fj3_nofp_letter_one_seat_seed_given_refused | |
+| §5c | L15578 | "This refusal is checked with the refusal above, before the typed-letter refusal" | (FIX_xr_nofp_one_letter) the two-seed card of the first row with `--accept-typed-letter @1 @2` only: exit 1, the same stderr line, and no "letters typed, not checked against a seed" | P | XRNL | fj3_nofp_letter_before_typed_letter | |
+| §5c | L15574 | "by a given seed that derives both seats' keys" | (FIX_xr_nofp_one_letter, control) one seed B at @0 and @3, both records `00000000`, `--seeds <seed B>`: exit 0, the card carries no Fingerprints TLV | A | XRNL | fj3_nofp_letter_seed_shows_one_seed | |
+| §5c | L15574 | "or by two equal real master fingerprints" | (FIX_xr_nofp_one_letter, control) one seed B at @0 and @3, both records with its real fingerprint, no `--seeds`: exit 0 | A | XRNL | fj3_nofp_letter_real_fps_show_one_seed | |
+| §5c | L15575 | "two different ones are the refusal above" | (FIX_xr_nofp_one_letter, control) two seeds of letter B at @0 and @3, both records with their real fingerprints: exit 1, a stderr line exactly "mr: seat @0 and seat @3 are two different seeds with letter B: make a new seed for one of them with a free letter; an heir holding both could not tell them apart" | P | XRNL | fj3_nofp_letter_real_fps_differ_unchanged | |
+| §5c | L15586 | "with the TLV the card carries the `00000000`s" | (FIX_xr_nofp_one_letter, the remedy) the two-seed card of the first row without `--no-fingerprints` (`--accept-typed-letter @0 @3`): exit 0, the card's Fingerprints TLV declares `00000000` for seats @0 and @3 | A | XRNL | fj3_nofp_letter_remedy_tlv_mints | |
+| §5c | L15569 | "a first card or a room successor given `--no-fingerprints`" | (FIX_xr_nofp_one_letter) card PC (one seed B at @0 and @3, both records `00000000`, `--no-fingerprints`, `--seeds <seed B>`); its room successor (`--room 16`, every seat at round 1, seats @0 and @3 seed B's keys with `00000000`) with `--no-fingerprints`, no `--seeds`: exit 1, the first row's stderr line | P | XRNL | fj3_nofp_letter_room_refused | |
+| §5c | L15586 | "with the TLV the card carries the `00000000`s" | (FIX_xr_nofp_one_letter, the remedy) the same room successor without `--no-fingerprints`: exit 0, the card carries a fingerprint for every seat | A | XRNL | fj3_nofp_letter_room_remedy_mints | |
+| §5c | L15570 | "an addendum or a carry-over of a card without the TLV, which writes none" | (FIX_xr_nofp_one_letter) PC's carry-over successor replacing seat @2 with seed H (round 1), seats @0 and @3 seed B's keys with `00000000`, no `--seeds`: exit 1, a stderr line exactly the chain form ("… reads one letter as one seed, and an addendum or a carry-over of a card without them writes none: give the seed of seat @0 and of seat @3 with `--seeds`, or make a room successor (`--supersedes` with `--room`) without `--no-fingerprints`") | P | XRNL | fj3_nofp_letter_carry_over_refused | |
+| §5c | L15574 | "by a given seed that derives both seats' keys" | (FIX_xr_nofp_one_letter, control) the same carry-over with `--seeds <seed B>`: exit 0 | A | XRNL | fj3_nofp_letter_carry_over_seed_mints | |
+| §5c | L15570 | "an addendum or a carry-over of a card without the TLV, which writes none" | (FIX_xr_nofp_one_letter) PC's addendum of shape `wsh(multi(2,@0,@3))` (`--same-seed`), seats @0 and @3 seed B's keys with `00000000`, no `--seeds`: exit 1, a stderr line exactly the chain form of the carry-over row | P | XRNL | fj3_nofp_letter_addendum_refused | |
+| §5c | L15588 | "whose TLV the flag does not decide" | (FIX_xr_nofp_one_letter, architect s1 Q1) PC's addendum of the row above given `--no-fingerprints` (admitted after a card without the TLV): exit 1, the same chain-form stderr line | P | XRNL | fj3_nofp_letter_addendum_flag_same_remedy | |
+| §5c | L15596 | "`upgrade` given `--no-fingerprints` refuses the same seats with the same text" | (FIX_xr_nofp_one_letter, architect s1 Q3) `upgrade --no-fingerprints` of an md1 without the TLV, `wsh(multi(2,@0,@1,@2))` per-seat, seeds C1 at @1 and C2 at @2 of letter C, every record `00000000`, every typed letter consented, `--same-seed`: exit 1, a stderr line exactly "mr: seat @1 and seat @2 have letter C, but `upgrade` cannot tell whether they are one seed: no given seed derives both keys, and a record's `00000000` is no fingerprint to compare; a card without fingerprints reads one letter as one seed, so drop `--no-fingerprints`" | P | XRNL | fj3_nofp_letter_upgrade_two_seeds_refused | |
+| §5c | L15596 | "`upgrade` given `--no-fingerprints` refuses the same seats with the same text" | (architect s1 Q3) the same `upgrade` with seed C1 at both @1 and @2, no `--seeds`: exit 1, the same stderr line | P | XRNL | fj3_nofp_letter_upgrade_one_seed_refused | |
+| §5c | L15574 | "by a given seed that derives both seats' keys" | (architect s1 Q3, control) the one-seed `upgrade` with `--seeds <C1>`: exit 0 | A | XRNL | fj3_nofp_letter_upgrade_seed_shows_one_seed | |
+| §5c | L15586 | "with the TLV the card carries the `00000000`s" | (architect s1 Q3, the remedy) the two-seed md1 upgraded without `--no-fingerprints`: exit 0 | A | XRNL | fj3_nofp_letter_upgrade_remedy_mints | |
+| §5c | L15600 | "and keeps its refusal of two different real fingerprints" | (architect s1 Q3, control) the two-seed `upgrade --no-fingerprints` with records carrying their real fingerprints: exit 1, a stderr line exactly "mr: seats @1, @2 have different seeds of letter C: `upgrade` with `--no-fingerprints` cannot seat two seeds that share a letter; keep the Fingerprints TLV" | P | XRNL | fj3_nofp_letter_upgrade_real_fps_unchanged | |
+| §7 create | L28406 | "nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed" | (FIX_xr_nofp_one_letter r1 I-1) a 16-seat tap card (16 locks a leaf, 31 `set-wait` rows) with the Fingerprints TLV, seats @0 and @3 one seed of letter B with both records `00000000`, `--accept-typed-letter @0 @3`, no `--seeds`: exit 1, stderr holds "shrink the slot table (fewer rows or the `classic` preset)" and not "`--no-fingerprints`"; with `--seeds <seed B>` the refusal names "`--no-fingerprints`" | P | XRNL | fj3_nofp_letter_capacity_lever_withheld | |
+| §7 create | L28406 | "nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed" | (FIX_xr_nofp_one_letter whole-diff s2 I-1) the same 16-seat tap card with the Fingerprints TLV, seat @0 and seat @3 one letter with only seat @3's record `00000000` (seat @0 carries its real fingerprint), `--accept-typed-letter @3`, no `--seeds`: exit 1, stderr does not hold "`--no-fingerprints`" | P | XRNL | fj3_nofp_letter_capacity_lever_withheld_real_and_zero | |
+| §7 create | L28406 | "nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed" | (FIX_xr_nofp_one_letter scoped re-review M-1, control) the same 16-seat tap card with the Fingerprints TLV, only seat @3's record `00000000` and its letter shared with no other seat, `--accept-typed-letter @3`, no `--seeds`: exit 1, stderr holds "`--no-fingerprints`" | P | XRNL | fj3_nofp_letter_capacity_lever_kept_distinct_letters | |
+| §5c | L15602 | "a seat with no master fingerprint on a card with the TLV is refused without the `--no-fingerprints` remedy when another seat has its letter" | (FIX_xr_nofp_one_letter r1 I-2) seat @0 seed B's real record and seat @3 the same seed's key as an mk1 plate made `--privacy-preserving` (`--accept-stub-mismatch`, `--accept-typed-letter @0 @3`), with the TLV: exit 1, a stderr line exactly "mr: seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint" | P | XRNL | fj3_nofp_letter_no_fp_plate_no_flag_lever | |
+| §5c | L15586 | "with the TLV the card carries the `00000000`s" | (FIX_xr_nofp_one_letter r1 M-2, `built` stage only: needs mr#172's `lost-or-stolen` fold) the card of the two-seed cell made without `--no-fingerprints` (the TLV declares `00000000` at @0 and @3) with `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0, stdout holds "shape 1: never spendable again" | A | XRNL | fj3_nofp_letter_remedy_card_lost_shape_one | |
 | §5f | L22954 | "On each card given, a `--held` seat stands for its seed" | (review r3 I-2) S positional with `--card <N's strings>`, `ms1@0 --held @2` (S's @2 is H; H fills no seat of N): exit 0; AT48 for N's shape 0 reads "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C and F as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; no AT48 line for "shape 0 of card <dS>" holds "F" | O | FJ3 | fj3_held_binds_by_seed | |
 | §5f | L23023 | "the hot seat of `c` when `c`'s hot entry names the positional card's hot child" | HN1 (J1's HN1, the `--seeds` run of `fj1_hot_at80_flags_run`: HN's successor with child 24/1) positional with `--card <HN's strings>`, `hot --held @0,@1`: only HN1's shape 1 is compromised; HN's shapes are not (child 24/0 differs) | A | FJ3 | fj3_compute_hot_child_match | |
 | §5f | L23112 | "Not an emergency today. Whoever holds <what> cannot spend any shape alone." | (AT39) N, `ms1@2 --held @0`: stdout holds, in order, "tip = …", AT36, "you hold seats @0", "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone.", "sweep order: shape 0" | O | FJ3 | fj3_verdict_at39_no_opening | |
```

## 2. Existing cards, `upgrade`, and the other paths without the TLV

Where the TLV is left out (`grep fps_on crates/mr-codec/src/app/create.rs`, L1638-1644 and
`app/create/chainrun.rs:822-826, 1125-1133`): a first card's and `upgrade`'s `--no-fingerprints`;
a room successor's `--no-fingerprints`; an addendum or a carry-over of a card without the TLV,
whatever the flag. `--root` runs always carry it (T2). Stated, not widened:

- **`upgrade`** (item B, architect s1 Q3): `upgrade --no-fingerprints` of an md1 without the TLV
  whose seats of one letter carry `00000000` records minted a card without the TLV (the author's
  scratch run: exit 0 on the base). It now takes the same refusal, naming `upgrade`. Two different
  real fingerprints keep `UpgradeSharedLetterNoFingerprints`.
- **An existing card of this kind** (made before this FIX, two seeds of one letter, no TLV): its
  later cards are refused by this FIX (an addendum, a carry-over or a room successor with the flag;
  the table's PB rows), and a room successor without the flag carries the TLV. The card itself is
  unchanged and `lost-or-stolen` keeps the letter test on it (ruled), so it still prints "every
  shape spends as before" over a lost shape, and no read verb names such a card: FOLLOWUPS
  `xr-nofp-existing-cards-one-letter`.
- **mr-gui** (refugium-wallet) leaves `no_fingerprints`, `room`, `addendum_to` and `supersedes`
  at `CreateRequest::default()`'s (`create_request_fields_exhaustive`,
  `crates/refugium-view/tests/create_round.rs:5100-5104` at af75995), so it mints only cards with
  the TLV and never reaches this refusal; it pins mr-codec at eddde265: FOLLOWUPS
  `xr-nofp-one-letter-rw-pin`.

## 3. Open points and STOPs

- **S-1 (answered, architect xr-nofp-one-letter s1 Q1):** the seed first, then a room successor;
  text in section 1.1.
- **P-1 (for the reviewer): the refusal's words** (section 1.1). The neighbour's form: "seat
  @<a> and seat @<b> …", reason after a colon, remedy last; seats in stored numbering as the
  neighbour prints them.
- **P-2: the variant's name** `LetterNotComparedNoFingerprints`. A variant of the existing
  `Error` enum, not a new type (the brief: "no new flag, type or command"); the reviewer confirms
  that reading.
- **P-3: the names** of the test file (`fj3_nofp_letter.rs`), its rows (`fj3_nofp_letter_*`), the
  TRACE phase label (`XRNL`) and the two FOLLOWUPS slugs.
- **P-4: the manual's sentences** (section 8), drafted from the spec item.
- **Order (decided by the code, stated):** the refusal is checked in the seat-pair loop with
  `LetterTwoSeeds`, so it comes after the given seeds' "two different seeds" check and the
  seat-map checks, and before the typed-letter consent; within the loop, the first pair (a, b) in
  stored order whose check fails is named.

## 4. RED rows

Every row is one test, run by the printed command alone (it matches exactly one test). "On the
base" is the base code with block A-tests applied; a FAIL row's output then holds the text given,
which is the stated reason. "With the FIX" is every block applied: every row passes.
`bash scripts/xr-nofp-one-letter-fix-gate.sh red green` runs this table as printed, except row 23
(the gate prints `skip red row 23 (BUILT: run by the built stage only)` there, and its `red` stage fails unless exactly one row is BUILT).
Row 23 is marked BUILT, not FAIL or PASS: it is not a base-FAIL row, and the `red` and `green`
stages skip it, because it passes only on a tree that holds mr#172's fold of `lost-or-stolen`
(Q1: a `00000000` in the TLV reads as a seat of another seed), which the FIX's base lacks (on the
base it prints "every shape spends as before"). The `built` stage runs it on the build branch, so
the build fails if that fold is not in the tree (review r1 M-2).

| # | Item | Row (test) | Command | On the base | Base output holds | With the FIX |
|---|---|---|---|---|---|---|
| 1 | A | `fj3_nofp_letter_two_seeds_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_two_seeds_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 2 | A | `fj3_nofp_letter_one_seed_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_one_seed_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 3 | A | `fj3_nofp_letter_real_and_zero_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_real_and_zero_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 4 | A | `fj3_nofp_letter_one_seat_seed_given_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_one_seat_seed_given_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 5 | A | `fj3_nofp_letter_before_typed_letter` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_before_typed_letter$/)'` | FAIL | `no line "mr: seat @0 and seat @3 have letter B, but` | PASS |
| 6 | A | `fj3_nofp_letter_seed_shows_one_seed` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_seed_shows_one_seed$/)'` | PASS | — | PASS |
| 7 | A | `fj3_nofp_letter_real_fps_show_one_seed` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_real_fps_show_one_seed$/)'` | PASS | — | PASS |
| 8 | A | `fj3_nofp_letter_real_fps_differ_unchanged` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_real_fps_differ_unchanged$/)'` | PASS | — | PASS |
| 9 | A | `fj3_nofp_letter_remedy_tlv_mints` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_remedy_tlv_mints$/)'` | PASS | — | PASS |
| 10 | A | `fj3_nofp_letter_room_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_room_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 11 | A | `fj3_nofp_letter_room_remedy_mints` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_room_remedy_mints$/)'` | PASS | — | PASS |
| 12 | A | `fj3_nofp_letter_carry_over_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_carry_over_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 13 | A | `fj3_nofp_letter_carry_over_seed_mints` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_carry_over_seed_mints$/)'` | PASS | — | PASS |
| 14 | A | `fj3_nofp_letter_addendum_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_addendum_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 15 | A | `fj3_nofp_letter_addendum_flag_same_remedy` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_addendum_flag_same_remedy$/)'` | FAIL | `left: Some(0)` | PASS |
| 16 | B | `fj3_nofp_letter_upgrade_two_seeds_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_upgrade_two_seeds_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 17 | B | `fj3_nofp_letter_upgrade_one_seed_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_upgrade_one_seed_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 18 | B | `fj3_nofp_letter_upgrade_seed_shows_one_seed` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_upgrade_seed_shows_one_seed$/)'` | PASS | — | PASS |
| 19 | B | `fj3_nofp_letter_upgrade_remedy_mints` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_upgrade_remedy_mints$/)'` | PASS | — | PASS |
| 20 | B | `fj3_nofp_letter_upgrade_real_fps_unchanged` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_upgrade_real_fps_unchanged$/)'` | PASS | — | PASS |
| 21 | A | `fj3_nofp_letter_capacity_lever_withheld` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_capacity_lever_withheld$/)'` | FAIL | `capacity refusal names the flag` | PASS |
| 22 | A | `fj3_nofp_letter_no_fp_plate_no_flag_lever` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_no_fp_plate_no_flag_lever$/)'` | FAIL | `no line "mr: seat 3: no master fingerprint known` | PASS |
| 23 | A | `fj3_nofp_letter_remedy_card_lost_shape_one` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_remedy_card_lost_shape_one$/)'` | BUILT | — | PASS (`built` only) |
| 24 | A | `fj3_nofp_letter_capacity_lever_kept_distinct_letters` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_capacity_lever_kept_distinct_letters$/)'` | PASS | — | PASS |
| 25 | A | `fj3_nofp_letter_capacity_lever_withheld_real_and_zero` | `cargo nextest run --locked --workspace -E 'test(/::fj3_nofp_letter_capacity_lever_withheld_real_and_zero$/)'` | FAIL | `names the flag:` | PASS |

Measured (section 9's gate run on the fold r1 tree: the tree at ca2cbc54 with 21aaeeb1's regex,
then this fold's edits): `bash scripts/xr-nofp-one-letter-fix-gate.sh` (apply red green) printed
"GATE: PASS (apply red green)" and "extracted 5 blocks, 24 RED rows (13 FAIL on the base, 10 PASS, 1
BUILT)". On the base the thirteen FAIL rows failed for the stated text: rows 1-4, 10, 12 and 14-17
with `left: Some(0)` (the card minted, exit 0); row 5 with `no line "mr: seat @0 and seat @3 have
letter B, but …` and the base's stderr holding "mr: seats @0 (letter B) and @3 (letter B): letters
typed, not checked against a seed: …" (the consent, not this refusal); row 21 with "capacity refusal
names the flag" (the base's capacity refusal ends with the `--no-fingerprints` lever); row 22 with
`no line "mr: seat 3: no master fingerprint known: …` (the base's line ends ", or pass
`--no-fingerprints`"). Rows 6-9, 11, 13, 18-20 and 24 passed on the base. With every block, rows 1-22 and 24
passed, each run matching one test (r1c: rows 1-22 and 24 on the tree of fold r1c). Row 23 (BUILT) is run by neither stage; on the FIX-only tree it
fails with "every shape spends as before" (the whole-suite run in section 6), and on a scratch merge
of mr#172's head 499b6fff with origin/master 14312c71 (blocks A-spec, A-code and A-tests applied,
`cargo nextest run --locked --workspace -j 8 --no-fail-fast -E 'test(/::fj3_nofp_letter_/) |
test(/::fj3_zero_fp_/)'`) it passes: "39 tests run: 39 passed, 4640 skipped" (rows 1-23 and the 16
`fj3_zero_fp_*` rows; measured before row 24 was added, not re-run). An earlier draft of row 4 failed on the base for another reason (the
role-spelling refusal, its alice role bare `B` where seat @0's seed gives a real fingerprint and seat
@3 `00000000`); the row now spells the role as `create` asks, and the gate's `red` stage caught it.

Row 25 (whole-diff s2 I-1, added after the measured run above; it kills the mutant `!(real(i) || real(j))`
for `!(real(i) && real(j))` in `unshown`, which rows 21 and 24 let survive): measured on a scratch copy of master 0bc4d99e
with this test file and its `all.rs` line installed, the command above printed `FAIL ... names the flag:` and
`1 test run: 0 passed, 1 failed` (the base's capacity refusal names the flag, as it does for row 21), so it is a RED
row on the base, not a control. On the build head it passes (`1 test run: 1 passed`); on the head with
`||` for `&&` in `unshown` it fails with `names the flag:`. The gate's `red` and `green` stages were not re-run for it.

## 5. Spec-sentence to row coverage map

The new §5c item (block A-spec), sentence by sentence:

| Spec sentence (new §5c item) | Rows |
|---|---|
| "a first card or a room successor given `--no-fingerprints`" | `fj3_nofp_letter_two_seeds_refused`, `fj3_nofp_letter_room_refused` |
| "and an addendum or a carry-over of a card without the TLV, which writes none" | `fj3_nofp_letter_carry_over_refused`, `fj3_nofp_letter_addendum_refused` |
| "Such a card reads one letter as one seed …, so `create` mints it only when every two seats of one letter are shown to be one seed" | `fj3_nofp_letter_two_seeds_refused`, `fj3_nofp_letter_one_seed_refused` |
| "by a given seed that derives both seats' keys" | `fj3_nofp_letter_seed_shows_one_seed`, `fj3_nofp_letter_carry_over_seed_mints` (shown); `fj3_nofp_letter_one_seat_seed_given_refused` (a seed that derives one seat's key only) |
| "or by two equal real master fingerprints" | `fj3_nofp_letter_real_fps_show_one_seed` |
| "(two different ones are the refusal above)" | `fj3_nofp_letter_real_fps_differ_unchanged` |
| "A declared `00000000` shows nothing …, so a seat whose record declares it and whose key no given seed derives is compared with no other seat" | `fj3_nofp_letter_real_and_zero_refused`, `fj3_nofp_letter_one_seed_refused` |
| "This refusal is checked with the refusal above, before the typed-letter refusal" | `fj3_nofp_letter_before_typed_letter` |
| "names both seats and the letter, and reads "seat @<a> and seat @<b> …, so drop `--no-fingerprints`"" | every refused row asserts the whole line |
| "with the TLV the card carries the `00000000`s" | `fj3_nofp_letter_remedy_tlv_mints`, `fj3_nofp_letter_room_remedy_mints` |
| "In an addendum or a carry-over, whose TLV the flag does not decide, the remedy reads …" | fj3_nofp_letter_carry_over_refused, fj3_nofp_letter_addendum_refused, fj3_nofp_letter_addendum_flag_same_remedy |
| "`upgrade` given `--no-fingerprints` refuses the same seats with the same text" | fj3_nofp_letter_upgrade_two_seeds_refused, fj3_nofp_letter_upgrade_one_seed_refused, fj3_nofp_letter_upgrade_seed_shows_one_seed, fj3_nofp_letter_upgrade_remedy_mints |
| "and keeps its refusal of two different real fingerprints" | fj3_nofp_letter_upgrade_real_fps_unchanged |
| "nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed" (review r1 I-1; the clause at the four capacity-lever sites; the row runs `create` only, the `upgrade` lever line has no row: FOLLOWUPS `xr-nofp-one-letter-upgrade-lever-row`) | `fj3_nofp_letter_capacity_lever_withheld` (the lever withheld; named again with `--seeds`), `fj3_nofp_letter_capacity_lever_withheld_real_and_zero` (one real fingerprint and one `00000000` on seats of one letter: no lever either) |
| the same sentence, read the other way: the lever kept where no two seats of one letter are unshown (scoped re-review M-1; control) | `fj3_nofp_letter_capacity_lever_kept_distinct_letters` |
| "a seat with no master fingerprint on a card with the TLV is refused without the `--no-fingerprints` remedy when another seat has its letter" (review r1 I-2) | `fj3_nofp_letter_no_fp_plate_no_flag_lever` |
| "drop `--no-fingerprints`" read through: the remedy card is read truly by `lost-or-stolen` (review r1 M-2; `built` stage only) | `fj3_nofp_letter_remedy_card_lost_shape_one` |

## 6. Tests that change

One, found by running the whole suite with block A-code applied (the code alone, before the rows
were written; `/scratch/cache/nofp-letter-logs/suite-fix.log`):

~~~text
$ cargo nextest run --locked --workspace -j 6 --no-fail-fast
     Summary [ 661.554s] 4584 tests run: 4583 passed, 1 failed, 34 skipped
        FAIL [   0.005s] (4365/4584) mr-codec::codec_tests m9_guard::m9_guard_separators_error_display
    no fixture for ["LetterNotComparedNoFingerprints"]
~~~

`m9_guard_separators_error_display` reads every variant `Error` declares and wants a fixture for
each (`crates/mr-codec/tests/m9_guard.rs:5830-5845`). Block A-code adds three,
`Error::LetterNotComparedNoFingerprints` with `{ a: 0, b: 3, letter: 'B', upgrade: false, follows: false }`,
`{ a: 0, b: 3, letter: 'B', upgrade: false, follows: true }` and `{ a: 1, b: 2, letter: 'C', upgrade: true, follows: false }`,
after `LetterTwoSeeds`'s in `every_error` (L5211-5215), so that block alone keeps the suite green; with it the row passes and
the new text has no bare separator run (the row's second check). No other test fails, so none
other changes. That run had the refusal's first draft wording (a different sentence after the
colon); the text is read by no test but this FIX's rows and that fixture, both run with the final
wording (`cargo nextest run --locked --workspace -j 6 -E 'test(/m9_guard_separators_error_display$/) | test(/::fj3_nofp_letter_/)'`:
"21 tests run: 21 passed, 4617 skipped"). On the tree with every block applied (before review r1's fold) the whole suite
(`cargo nextest run --locked --workspace -j 8 --no-fail-fast`) printed "4604 tests run: 4604 passed
(5 slow), 34 skipped". `cargo fmt --all --check` and `cargo clippy --locked
--all-targets -- -D warnings` are clean on the tree with every block applied.

Review r1's code (I-1, I-2; `/scratch/cache/fold-xr-nofp-r1/suite.log`): the whole suite on the
tree with every block applied, `cargo nextest run --locked --workspace -j 8 --no-fail-fast`, printed
"4607 tests run: 4606 passed, 1 failed, 34 skipped"; the one failure is row 23
(`fj3_nofp_letter_remedy_card_lost_shape_one`, `built` stage only), which on this tree (no
mr#172 fold) prints "every shape spends as before" and so fails as section 4 says. No existing
test's expected text changes: the two that quote "no master fingerprint known: … or pass
`--no-fingerprints`" (`m13b_upgrade_vec_unknown_fp`, `crates/mr-cli/tests/m13b_upgrade_seating.rs:416`,
the `upgrade` path that reaches the same return, and `m10a_seat_unknown_fp_refused`,
`crates/mr-codec/tests/m10a_seating.rs:2247`) have no second seat of the seat's letter, so they
return `SeatNoFingerprintKnown` as before and pass unchanged. The one fixture added for
`SeatNoFingerprintKnownLetterShared(3)` in `every_error` is in block A-code.

## 7. TRACE

Twenty-five new rows in `design/TRACE_mr_v0_1.md` (block A-trace), Phase `XRNL` (**[P] P-3**), each
named as its test, after `fj3_zero_fp_child_on_cold_seat`. `python3 scripts/trace-quote-check.py`
and `python3 scripts/trace-runs-check.py`: 0 new misses on the tree with every block applied
(section 9's `apply` stage). The "Counts per phase" table is not extended (no phase after
W14S2PLAN is in it).

## 8. Toolkit manual delta (mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md` at origin/master f42e686d; not applied by this FIX's build)

A toolkit PR in lockstep, merged before this FIX's mr PR, then `ci/toolkit-manual.rev` set to
toolkit master (CLAUDE.md). No flag changes; printed text does (the refusal). The neighbouring
refusal ("… are two different seeds with letter …") is not described anywhere in 45-mr.md (a grep
of "two different seeds" and "could not tell them apart" at f42e686d finds nothing), so the new
refusal goes where the manual states the letter check, and the `--no-fingerprints` flag row
names it. Texts are matched ignoring line breaks; **[P] P-4**.

1. L2849, `mr create`'s flag table. Old:
   ~~~text
   | `--no-fingerprints` | Leave out the Fingerprints TLV |
   ~~~
   New:
   ~~~text
   | `--no-fingerprints` | Leave out the Fingerprints TLV (refused for two seats of one letter that no given seed or two equal real fingerprints show are one seed) |
   ~~~
2. L3443-3445, the letter check. Old:
   ~~~text
   The letter check compares no `00000000`, in `create` or `upgrade`: two
   seats that declare or carry it may take any letters (equal real
   fingerprints still need one letter, and different ones different letters).
   ~~~
   New:
   ~~~text
   The letter check compares no `00000000`, in `create` or `upgrade`: two
   seats that declare or carry it may take any letters (equal real
   fingerprints still need one letter, and different ones different letters).
   On a card without fingerprints, where one letter means one seed, `create`
   and `upgrade` refuse two seats of one letter unless a given seed derives
   both keys or both records carry the same real fingerprint, before the
   typed-letter check: ``seat @0 and seat @3 have letter B, but `create` cannot tell
   whether they are one seed: no given seed derives both keys, and a
   record's `00000000` is no fingerprint to compare; a card without
   fingerprints reads one letter as one seed, so drop `--no-fingerprints` ``
   (a first card, a room successor or an `upgrade` given the flag; `upgrade`
   names itself). An addendum or a carry-over of a card without
   fingerprints writes none whatever the flag, so there the refusal ends
   ``…, and an addendum or a carry-over of a card without them writes none:
   give the seed of seat @0 and of seat @3 with `--seeds`, or make a room
   successor (`--supersedes` with `--room`) without `--no-fingerprints` ``.
   ~~~
3. L4522, `mr upgrade`'s flag table. Old:
   ~~~text
   | `--no-fingerprints` | Leave out the Fingerprints TLV (refused for an md1 card that has one, and for a wallet whose seeds share a letter) |
   ~~~
   New:
   ~~~text
   | `--no-fingerprints` | Leave out the Fingerprints TLV (refused for an md1 card that has one, for a wallet whose seeds share a letter, and for two seats of one letter that no given seed or two equal real fingerprints show are one seed) |
   ~~~

Review r1 I-1 and I-2 add no manual item: a grep of `45-mr.md` at f42e686d (`git show
origin/master:docs/manual/src/40-cli-reference/45-mr.md`) for "no master fingerprint known", for
"pass `--no-fingerprints`" and for "chunked capacity" finds no hit, so the manual quotes neither the
capacity refusal's lever nor `SeatNoFingerprintKnown`'s sentence.

## 9. FOLLOWUPS edits and the gate

Block Z-followups appends five entries to `design/FOLLOWUPS.md` (section 2):
`xr-nofp-existing-cards-one-letter` (`open`), `xr-nofp-one-letter-rw-pin` (`open`, the
refugium-wallet pin), and, from review r1, `xr-nofp-one-letter-three-seat-pair-order` (M-1) and
`xr-nofp-one-letter-zero-reason-wording` (M-3; the wording is the architect's), both
`deferred-minor`, unfixed, and, from the scoped re-review, `xr-nofp-one-letter-upgrade-lever-row` (M-2; `deferred-minor`). No `owed-to-build` line: the build is this FIX's.

**Block `Z-followups`** (`git apply`):

```diff
diff --git a/design/FOLLOWUPS.md b/design/FOLLOWUPS.md
index 37695fc2..ed7ab7f1 100644
--- a/design/FOLLOWUPS.md
+++ b/design/FOLLOWUPS.md
@@ -8244,3 +8244,59 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 - **Source:** coordinator `agent-reports/xr-2026-11-11-s16-mr-app-export-parentage.md` Q2 (UNRESOLVED: not run; ruled: discovery scans that account); graded in coordinator `agent-reports/xr-grade-mr-2.md`
 - **Tier:** mr (code)
 - **Owed:** Run first. `discovery` (`export.rs:2906-2946`) skips (letter, len, i, purpose) whenever a child entry names it, also when that entry was rejected ("its wallet is not printed", `:2712-2719`), so the seed's child account 0 is scanned by neither. Spec L32110-32115: "the skip only avoids scanning one account twice". Owed: a run with a rejected child entry and funds at that account; if discovery does not find them, skip only for an accepted entry.
+
+### `xr-nofp-existing-cards-one-letter`
+
+- **Status:** `open`
+- **Owning phase:** ownerless (the coordinator routes it)
+- **Source:** `design/FIX_xr_nofp_one_letter.md` section 2; coordinator `agent-reports/architect-xr-codec-refusals-c3.md` C-A
+- **Tier:** mr (codec)
+- **Owed:** a card without the Fingerprints TLV minted before FIX_xr_nofp_one_letter from two seeds of one letter stays as it was: `lost-or-stolen` keeps the letter test on it (the architect's ruling) and prints "every shape spends as before" over a lost shape, and no read verb names the card. A later card of its set that keeps both seats of the shared letter in its shapes is refused by the new refusal (an addendum, a carry-over or a room successor with `--no-fingerprints`; a room successor without the flag carries the TLV); an addendum that leaves out both seats of the shared letter still mints (probe h-PB-add12, exit 0). Decide whether a read verb (`verify`, `lost-or-stolen`) warns on a card without the TLV that has two seats of one letter. No real cards exist (architect s1 Q3): revisit at v1 ship prep only if cards from before this FIX exist.
+
+### `xr-nofp-one-letter-rw-pin`
+
+- **Status:** `open`
+- **Owning phase:** refugium-wallet's next mr-codec pin bump
+- **Source:** `design/FIX_xr_nofp_one_letter.md`
+- **Tier:** rw (pin)
+- **Owed:** refugium-wallet pins mr-codec at rev eddde265 (`Cargo.toml:45`, origin/main af75995). mr-gui sets no `no_fingerprints`, `room`, `addendum_to` or `supersedes` (`create_request_fields_exhaustive`, `crates/refugium-view/tests/create_round.rs:5100-5104` asserts each is `CreateRequest::default()`'s), so it mints only cards with the Fingerprints TLV and never reaches `Error::LetterNotComparedNoFingerprints`; `Error` is `#[non_exhaustive]`, so the bump needs no rw code change. If mr-gui ever offers a card without the TLV or a chain run, it words this refusal for its own steps at that bump.
+
+### `xr-nofp-one-letter-three-seat-pair-order` — review r1 M-1: with three seats of one letter the new refusal of an earlier pair can hide a later pair's `LetterTwoSeeds`
+
+- **Status:** `deferred-minor`
+- **Owning phase:** none (ownerless residue)
+- **Source:** `agent-reports/review-fix-xr-nofp-one-letter-r1.md` M-1; `design/FIX_xr_nofp_one_letter.md` section 3 "Order"
+- **Tier:** `v0.1-nice-to-have`
+- **Owed:** with three seats of one letter (map B,C,B,B; @0 seed z with `00000000`, @2 seed z with a real fingerprint, @3 seed w with a real fingerprint) and `--no-fingerprints`, the refusal names "seat @0 and seat @2 … so drop `--no-fingerprints`"; following that remedy gives "seat @2 and seat @3 are two different seeds with letter B: make a new seed …". It fails closed and needs three seats of one letter. Either run the different-real-fingerprints check over all pairs before the new check, or state the two-step path in the FIX's section 3. Not fixed.
+
+### `xr-nofp-one-letter-zero-reason-wording` — review r1 M-3: the ruled reason "a record's `00000000` is no fingerprint to compare" is false at a seat with no fingerprint at all
+
+- **Status:** `deferred-minor`
+- **Owning phase:** none (ownerless residue)
+- **Source:** `agent-reports/review-fix-xr-nofp-one-letter-r1.md` M-3
+- **Tier:** `v0.1-nice-to-have`
+- **Owed:** an mk1 plate made with `mk encode --privacy-preserving` at seat @3, with `--no-fingerprints`, gets the new letter refusal naming a `00000000` the holder never typed. It fails closed. The refusal's wording is ruled (architect xr-nofp-one-letter s1 Q2), so the wording is the architect's: this entry asks whether the reason should read differently for a seat with no fingerprint. Not fixed.
+
+### `xr-nofp-one-letter-upgrade-lever-row` — scoped re-review M-2: the `upgrade` capacity-lever line has no row
+
+- **Status:** `deferred-minor`
+- **Owning phase:** mr minors batch
+- **Source:** `agent-reports/review-fix-xr-nofp-one-letter-fold-scoped.md` M-2
+- **Tier:** `v0.1-nice-to-have`
+- **Owed:** a row for the `upgrade` lever line `fps_added && !shared_letter && !unshown` (`crates/mr-codec/src/app/create.rs`): an md1 without the TLV, two seats of one letter not shown to be one seed, over capacity; dropping `&& !unshown` from that line alone fails no row today. Not fixed. The whole-diff s2 plant C8 (that fault) survived all 4657 tests, as expected.
+
+### `xr-nofp-one-letter-s2-m2` — whole-diff s2 M-2: the record-run pre-pass `map_err(letter_follows)` has no row and no reachable input was found
+
+- **Status:** `deferred-minor`
+- **Owning phase:** xr follow-ups
+- **Source:** `agent-reports/whole-diff-xr-nofp-one-letter-s2.md` M-2
+- **Tier:** `v0.1-nice-to-have`
+- **Owed:** the pre-pass of a hot request in `crates/mr-codec/src/app/create.rs` maps its refusal through `letter_follows`; with the map removed a chain card's pre-pass refusal would carry the first-card remedy "so drop `--no-fingerprints`", no lever on an addendum or a carry-over. The reviewer found no reachable input, two probes: `--addendum-to` with `--hot` or `--hot-child` is a usage error (clap conflict), so an addendum cannot reach it; a carry-over with `--hot-child C:24 --seeds <C>` stops earlier at "heir bob lists seed C, the hot child's parent". It fails closed (still refuses) and would need a hot child, a carry-over, an unshown letter and a parent seed that is not a heir's. Either find an input and add a row, or note the site as unreachable. Not fixed.
+
+### `xr-nofp-one-letter-s2-n1` — whole-diff s2 N-1: no row in this FIX's file kills the `SeatNoFingerprintKnownLetterShared` always-on fault
+
+- **Status:** `deferred-minor`
+- **Owning phase:** xr follow-ups
+- **Source:** `agent-reports/whole-diff-xr-nofp-one-letter-s2.md` N-1 (mutant S10)
+- **Tier:** `v0.1-nice-to-have`
+- **Owed:** only older suites kill the always-on fault of `SeatNoFingerprintKnownLetterShared`; `m9_guard` only constructs the variants. A row in `crates/mr-cli/tests/fj3_nofp_letter.rs` where a seat with no fingerprint has a unique letter and the message keeps `, or pass `--no-fingerprints`` would pin it inside this FIX's tests. Not fixed.
```

The gate, `scripts/xr-nofp-one-letter-fix-gate.sh` (committed with this document; its header
says what it does not cover): `apply` (each block alone, then all in order, then
`trace-quote-check.py`, `trace-runs-check.py` and `cargo fmt --all --check`), `red` (block
A-tests alone: section 4's rows as printed, FAIL rows failing for the stated text, BUILT rows skipped with a printed line,
and a failure unless exactly one row is BUILT), `green` (every block: every row passes, BUILT rows skipped with a printed line), `built` (on the build branch:
every row passes, BUILT rows too). `XR_GATE_BREAK=1` breaks row 8's
expected text in the extracted A-tests block; `red` and `green` must then fail. It does NOT cover:
the rest of CI (clippy, rustdoc, doc tests, the whole suite, vendor freshness, code-docs-check,
Windows, macOS, regtest), the toolkit manual delta, the mutation gate, the whole-diff review, the
refugium-wallet pin, the merge of master, the case table's cells (the author's probes,
section 1.2) and whether any prose is right.

Runs on this fold's tree (fold r1c; logs under `/scratch/cache/fold-xr-nofp-r1c/`, `gate.log`; the
transcript is the gate's own lines, abridged by dropping the "ok" lines of red and green rows 2-20
(each of them printed one, all 20 ok); the full log has all 24 rows in each stage):

~~~text
$ bash scripts/xr-nofp-one-letter-fix-gate.sh
cargo: cargo 1.85.0 (d73d2caf9 2024-12-31)
extracted 5 blocks, 24 RED rows (13 FAIL on the base, 10 PASS, 1 BUILT)
== apply: each block alone on the base
ok   A-spec applies alone
ok   A-code applies alone
ok   A-tests applies alone
ok   A-trace applies alone
ok   Z-followups applies alone
== apply: in document order
ok   A-spec applied
ok   A-code applied
ok   A-tests applied
ok   A-trace applied
ok   Z-followups applied
ok   trace-quote-check
ok   trace-runs-check
ok   cargo fmt --all --check
== red: the tests blocks on the base code
ok   red row  1 A fj3_nofp_letter_two_seeds_refused: FAIL (want FAIL)
ok   red row 21 A fj3_nofp_letter_capacity_lever_withheld: FAIL (want FAIL)
ok   red row 22 A fj3_nofp_letter_no_fp_plate_no_flag_lever: FAIL (want FAIL)
skip red row 23 (BUILT: run by the built stage only)
ok   red row 24 A fj3_nofp_letter_capacity_lever_kept_distinct_letters: PASS (want PASS)
== green: every block
ok   green row  1 A fj3_nofp_letter_two_seeds_refused: PASS (want PASS)
ok   green row 21 A fj3_nofp_letter_capacity_lever_withheld: PASS (want PASS)
ok   green row 22 A fj3_nofp_letter_no_fp_plate_no_flag_lever: PASS (want PASS)
skip green row 23 (BUILT: run by the built stage only)
ok   green row 24 A fj3_nofp_letter_capacity_lever_kept_distinct_letters: PASS (want PASS)
GATE: PASS (apply red green)

$ XR_GATE_BREAK=1 bash scripts/xr-nofp-one-letter-fix-gate.sh red
XR_GATE_BREAK: A-tests block's unchanged-refusal text broken
FAIL red row  8 A fj3_nofp_letter_real_fps_differ_unchanged: FAIL (want PASS) -- failed
GATE: FAIL
~~~

(The XR_GATE_BREAK transcript is abridged to its first two and last two lines; `gate-break.log` has the rest.) Row 24 on the tree with blocks A-code and A-tests, A-code's `unshown` closure losing its
`letters.letters[i] == letters.letters[j] &&` half (scratch, not committed): it fails with
`no "`--no-fingerprints`" in:`.

On the tree with every block applied (a scratch worktree at the FIX's base): `cargo fmt --all
--check` exit 0; `cargo clippy --locked --workspace --all-targets -- -D warnings` exit 0; the whole
suite, `cargo nextest run --locked --workspace -j 8 --no-fail-fast`: "4607 tests run: 4606 passed, 1
failed, 34 skipped", the one failure row 23 as section 6 says. The `built` stage itself was not run
(no build branch yet).

The builder's gate is the full CI of mr (CLAUDE.md "Phase close") plus the toolkit's for the
manual PR, and this script's `built` stage on the build head.

## 10. Not in this FIX

- Existing cards of this kind (FOLLOWUPS
  `xr-nofp-existing-cards-one-letter`); the mr-gui pin (FOLLOWUPS `xr-nofp-one-letter-rw-pin`).
- `lost-or-stolen` is not changed (ruled: it keeps the letter test on a card without the TLV).
- Seen while running the cells, not filed (for the coordinator): the same-seed guardrail reads two
  seats whose records both declare `00000000`, inside one `multi`, as "one seed (equal master
  fingerprints)" and asks for `--same-seed` (the addendum cells pass it). It refuses more, never
  less, so it is no funds hole.
