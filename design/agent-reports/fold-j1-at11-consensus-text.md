<!-- Persisted verbatim by the controller from the agent's hand-back: the harness refused the agent's own write ("Subagents should return findings as text, not write report files"). -->

# Fold J1, the AT11 must-decide: consensus text (Opus architect + Fable architect)

Branch `spec/fold-j1`, head `d180fc3e`, read-only. SPEC, TRACE and FOLLOWUPS are unchanged since `1feb9f1c`.

Inputs:
- `fold-j1-at11-architect-opus.md`
- `fold-j1-at11-architect-fable.md`
- `fold-j1-r4-i1-consensus-text.md`
- `fold-j1-r4-i1-consensus-ratify.md`

The texts apply on top of the r4 I-1 consensus text. The ratify's M-1 erratum touches only the must-decide text, so it changes no file.

Gated on `/scratch/code/shibboleth/scratch-at11-consensus/`:
- `design.orig/` is head.
- `design.r4i1/` is head plus the r4 I-1 diffs. It is byte-identical to `scratch-r4i1-consensus/design/`.
- `design/` is that plus these texts, applied by `apply_at11.py`. Every replacement is asserted to match once.
- Diffs: `at11-<file>.diff` against `design.r4i1/`, and `total-<file>.diff` against head.

The agreed points are not reopened: option B sharpened, it occurs, §3 is wrong, Build impact (34), one row.

## 1. Exact texts

### 1a. SPEC §5d, new addendum bullet

Insert it right before "- Shape 0 of an addendum carries an explicit mapping (fields (j) and", after *Its seat checks* (scratch L19973).

```
- **Its unused parent seats** (review r4 I-1, the AT11 must-decide). A
  parent seat that no shape of the addendum uses repeats the parent's
  letter and round on the addendum but has no Fingerprints entry there,
  since each shape writes the entries of the seats it uses (§3 canonical
  rule 11). On an addendum with the Fingerprints TLV, in every verb,
  such a seat @<i> takes the master fingerprint declared for seat @<i>
  by the first card given, in the order given (the positional card
  first, then each `--card` in order), whose seat @<i> has the same
  letter and is used by a shape of that card that carries a
  Fingerprints entry for it (the parent, a successor that kept the
  seat, or another addendum that uses it). On a chain `mr` made, every
  such card declares the same fingerprint, since a letter names one
  seed within a chain (*Fresh letters*, AT15) and chain check 6 makes
  the live chain's entries equal; "first" only fixes the choice on a
  chain that breaks this. The seat is then seated, confirmed and
  refused exactly as a seat declaring that fingerprint is: the given
  seed of its letter with that fingerprint fills it and is confirmed by
  it (§7 `verify`), and §5c (a), (b) and (e), `00000000` and their
  refusals apply unchanged, <card fp> in the tail of "seat @<i>, letter
  <L>: no given seed has its fingerprint" being that fingerprint. When
  no card given has such a seat (the addendum alone, or with cards none
  of which gives seat @<i> that letter in a shape that uses it), the
  seat has no fingerprint: the given seed of its letter fills it as §5c
  (c) fills a lettered seat on a card without the Fingerprints TLV (two
  given seeds of its letter: as (c) says), and a seat a seed so fills
  is unconfirmed: on the positional card, `verify` fails it with §7's
  "seat @<i> is not confirmed: …" unless a plate or device record for
  it is given (a `--seat-check` value cannot confirm it, since it is not
  a seat of the addendum's check, above), and `member` and `address`
  treat it as any unconfirmed seed-filled seat (§7). A plate or record
  fills such a seat by its origin path, as on any card. A seat a seed
  fills by this rule is filled for the "no seed and no plate given"
  check, which covers every card seat of the positional card (review r3
  I-2), and AT11 reports it "sits in no shape of this card".
```

### 1b. AT11 pointer

Replace:
```
  addendum whose shapes do not use that parent seat, "seat @<i> (letter
  <L>): sits in no shape of this card". A run with neither `--seeds`
```
with:
```
  addendum whose shapes do not use that parent seat (a seed fills it as
  *Its unused parent seats* says, above), "seat @<i> (letter <L>): sits
  in no shape of this card". A run with neither `--seeds`
```

### 1c. AT12's fill definition (needed)

Replace:
```
  seed fills seat @<i> of a card when that seat has its letter, and, on
  a card with the Fingerprints TLV, its master fingerprint; a plate or
```
with:
```
  seed fills seat @<i> of a card when that seat has its letter, and, on
  a card with the Fingerprints TLV, its master fingerprint (at an
  addendum's parent seat that no shape of it uses, as *Its unused parent
  seats* says, above); a plate or
```

### 1d. Build impact (34)

This sits on top of r4 I-1's (33). Replace "> `fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and" with:
```
> `fj1_at12_replaced_none_when_no_card_uses_the_seat`;
> (34) an addendum's unused parent seats: on an addendum with the
> Fingerprints TLV, such a seat takes the master fingerprint declared
> for it by the first card given whose same seat has the same letter
> and is used by a shape of that card, and is seated, confirmed and
> refused as a seat declaring it; with no such card, the seed of its
> letter fills it by letter and the seat is unconfirmed (`verify` fails
> it with §7's "not confirmed" text on the positional card); a seat so
> filled counts for the "no seed and no plate given" check; AT11's and
> AT12's pointers to the rule (review r4 I-1, the AT11 must-decide;
> mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`,
> `export`); row `fj1_at11_unused_parent_seat_seed`. (19), (20) and
```

### 1e. FOLLOWUPS `mr-fold-j1-build`

**Surfaced line.** After r4 I-1's "(33) by the review r4 I-1 fold, `design/agent-reports/fold-j1-r4-i1-fold.md`", insert "; (34) by the AT11 must-decide fold, `design/agent-reports/fold-j1-at11-fold.md`". The controller puts in the real name. If one fold report covers both, write "(33) and (34) by the review r4 I-1 and AT11 fold, `<name>`".

**After the (33) line, add:**
```
  - **(34)** (review r4 I-1, the AT11 must-decide) an addendum's unused parent seats: on an addendum with the Fingerprints TLV, such a seat takes the master fingerprint declared for it by the first card given whose same seat has the same letter and is used by a shape of that card, and is seated, confirmed and refused as a seat declaring it; with no such card, the seed of its letter fills it by letter and the seat is unconfirmed (`verify` fails it with §7's "not confirmed" text on the positional card); a seat so filled counts for the "no seed and no plate given" check; AT11's and AT12's pointers to the rule (mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`, `export`); row `fj1_at11_unused_parent_seat_seed`: `owed-to-build`.
```

### 1f. TRACE row

Insert it after `fj1_verify_at11_addendum_parent_seats`. The quote is at scratch L19987.
```
| §5d | L19987 | "seated, confirmed and refused exactly as a seat declaring that fingerprint is" | (review r4 I-1, the AT11 must-decide) Carol at her N kit when A reaches her (`fj1_add_order_commands_run`'s second run: THEIR_SEEDS her seed F; her kit holds no plate for seat @2, review r3 I-4; G-plate came with A): `mr verify A --network testnet --card N --seeds "<F words>" --keys B-plate C-plate G-plate`: exit 0; of the stdout lines containing "): sits in", exactly these, in this order: "seat @0 (letter B): sits in shape 0", "seat @1 (letter C): sits in no shape of this card", "seat @2 (letter F): sits in no shape of this card", "seat @3 (letter G): sits in shape 0" (seed F fills A's @2 with the fingerprint N declares for its seat @2, which N's shape 0 uses); the same run with `--seeds "<F words>"` left out: exit 1, stderr holds "seat @2, letter F: no seed and no plate given" (nothing fills A's @2, and the check covers every card seat, review r3 I-2). Alice at AX, whose shape does not use seat @0 (letter B), with B given without its passphrase: `mr verify AX --network testnet --card N --seeds "<B′ words>" --keys C-plate F-plate`: exit 1, stderr holds a line beginning "mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp <B′'s fp>, not the card's <B's fp>: a wrong seed or a wrong passphrase?" (AX's @0 takes N's @0 fingerprint); with "<B words>" in place of "<B′ words>": exit 0, and stdout holds "seat @0 (letter B): sits in no shape of this card". With no card given that uses @0: `mr verify AX --network testnet --seeds "<B words>" "<C words>" "<F words>"`: exit 1, stderr holds "mr: seat @0 is not confirmed: give its device record or mk1 plate with `--keys`, or your kit notes' `--seat-check` values" (seed B fills AX's @0 by letter, unconfirmed; AX's own fingerprints confirm C and F); the same with `--keys "<B0r0>"` added, the device record that text asks for: exit 0, and stdout holds "seat @0 (letter B): sits in no shape of this card" | O | FJ1 | fj1_at11_unused_parent_seat_seed | |
```

**Fixtures: none new.** The row uses N, A, AX, B′, B0r0, B-plate, C-plate, F-plate and G-plate (TRACE L6100-6170).
- AX is `multi(2,@1,@2)`, so its unused parent seat is @0, letter B.
- B′ is the existing "seed of letter B that is not B".
- Nothing joins r4 I-2's `--hot-cold-seed` list.

**Producing lines** (scratch SPEC):
- **Run 1, exit 0.**
  - B-plate fills A's @0, C-plate @1 and G-plate @3, each by path. A repeats N's letters and rounds, and the chain stub check passes them because N is given.
  - Seed F fills @2 by the bullet. N is the first card given whose @2 has letter F and is used by a shape with an entry (N's shape 0).
  - F has that fingerprint, so it is confirmed, and the seat counts as filled for the empty-seat check.
- **Run 1, the four AT11 lines.** They follow AT11's forms in ascending seat order. A's only shape uses @0 and @3, so @1 and @2 take the "no shape" form. AT12's lines do not contain "): sits in".
- **Run 1 without seeds.** Nothing fills A's @2, and the empty-seat check covers every seat (r3 I-2). The form is the one `fj1_kit_at53_runs` pins for @3.
- **Run 2, B′.**
  - AX's @0 takes N's @0 fingerprint by the bullet.
  - B′ has the seat's letter but not its fingerprint, and fills no seat of AX or N, so *Seating in a chain run* does not exempt it.
  - §5c's refusal and tail apply, with <card fp> = B's fingerprint. The format is today's, pinned at `jf2_items.rs:946`.
- **Run 2, B.** Seed B fills @0 by N's fingerprint, and AT11 prints the no-shape form.
- **Run 3.**
  - No card given uses @0, so the else branch applies: B fills @0 by letter and the seat is unconfirmed.
  - §7 fails it, with the text from `verify.rs:802-827`. Its ", exported at" clause applies only to a card without the TLV, and AX has one.
  - The warning "seeds not confirmed against any key" comes first, which "holds" allows.
  - No plate is given, so AT10 cannot fire.
- **Run 3 plus `"<B0r0>"`.**
  - The record fills and confirms @0 by path (§5c (a): "The same holds for a seat a device record fills (`verify`…)").
  - Seed B agrees with it.
  - This is the advice lens on the newly reachable "not confirmed" text.

**Each run can fail:**
- **Run 1:** fails under C (exit 1), under A read literally ("not confirmed"), and under a build that exempts unused seats from the empty-seat check (no "seat @2 … sits" line).
- **Run 1 without seeds:** fails under a build that exempts unused seats, the r3 I-2 alternative the owner declined. No row pins this today; `fj1_kit_at53_runs` pins only @3, a used seat.
- **Run 2, B′:** fails under A (seated by letter, no refusal) and under C, because `seat_no_fp_seed_tail` returns "" when `card_fp` is empty (`error.rs:5078`), so the pinned tail is missing.
- **Run 2, B:** fails under C (exit 1).
- **Run 3:** fails under C (B fills nothing) and under the ratify's reading of B as "behaves as (A)" (exit 0).
- **Run 3 plus record:** fails under a build in which a record cannot confirm an unused seat.

## 2. Differences resolved (one line each)

1. **Placement:** Opus's, in §5d's addendum list after *Its seat checks*. The rule is a property of the addendum in every verb, not only of `verify`. AT11 and AT12 point "above".
2. **Name:** Opus's *Its unused parent seats*, which matches its sibling *Its seat checks*.
3. **"FIRST card given" (Opus) against "a card given" (Fable):** the first card, in the order given (positional, then each `--card`).
   - On a chain `mr` made, the cards cannot disagree: Fresh letters and AT15 at create, kept seats keep their fingerprint, replaced seats take a fresh letter, and chain check 6 holds at verify.
   - On a hand-made chain that disagrees, the first card decides. A seed that matches only another card gets today's wrong-seed refusal, so the run fails closed and needs no new text or row.
   - Fable's uniqueness reason is kept in the bullet.
4. **New in neither architect:** the source card must carry a Fingerprints entry for the seat. A card without the TLV is skipped, and a declared `00000000` follows §5c.
5. **Else branch:** Opus's, as agreed: unconfirmed, and `verify` fails it on the positional card with §7's text. Fable's "nothing confirms it" left `verify`'s outcome implicit.
6. **`member` and `address`:** Opus's "refuse it" is corrected to "treat it as any unconfirmed seed-filled seat (§7)". §7 decides between refusal and `--accept-unconfirmed-seeds` (SPEC L16941ff).
7. **"Filled for the empty-seat check":** Fable's explicit sentence is kept. It is what gives run 1 exit 0.
8. **`--seat-check` cannot confirm:** Opus's N-1 is folded in as one parenthetical. §7's printed remedy is unchanged (see §5).
9. **AT12 fill clause:** needed, in a delegating form.
   - The r4 I-1 *Seating in a chain run* sentence asks whether an input fills a seat of a card whose shapes do not use it, and only AT12 defines "fills" for a non-positional card.
   - Without the clause, F fills A's @2 when A is positional but not when A is a `--card` (`verify SA --card A --seeds F`), where it would be refused as "derives no seat's key".
   - Fable's "taking the chain's" left out the else branch.
10. **AT11 pointer:** the two architects' forms agree. Opus's parenthetical is used.
11. **Build impact and FOLLOWUPS:** merged. Opus's code list, with `export` added ("in every verb"), plus Fable's empty-seat clause. Fable's F′ clause is dropped.
12. **Fixtures:** Opus's (0 new) over Fable's F′ (1 new). AX with B′ is the wrong-seed control.
13. **Run 2 pin:** a prefix through "a wrong seed or a wrong passphrase?", in place of Opus's byte-for-byte comparison with `verify N`. It pins the spec's own text and also separates C, whose refusal has no tail.
14. **Run 1 pin:** Opus's four AT11 lines, filtered by "): sits in" so a test separates them from AT12 lines mechanically.
15. **Fable's no-seed run:** kept, at no fixture cost, to guard the premise. Fable's AT12 still-live pin is dropped, because `fj1_add_order_commands_run` already pins it.
16. **Opus's run 3 plus record:** kept, as the advice-lens run.

## 3. Erratum to the r4 I-1 consensus text §3, applied by the fold

> Erratum (AT11 consensus): in `fold-j1-r4-i1-consensus-text.md` §3 (and the ratify's §5(c), which repeats it), "their exit 0 holds under every option, because F fills N's @2" is wrong. F filling N's @2 only spares the seed from refusal. The "no seed and no plate given" check runs on the positional card A over every card seat (review r3 I-2), so under (C) A's @2 is empty and rows `fj1_add_order_commands_run` and `fj1_kit_at53_runs` exit 1. They hold exit 0 only under the AT11 rule (*Its unused parent seats*).

The fold report records this erratum; no SPEC, TRACE or FOLLOWUPS line changes. §3's option texts and the ratify's M-1 text are superseded by the decision. Their one-card claims ("behaves as (A)", exit 0) are wrong in the same way: the else branch is unconfirmed, and `verify` fails it.

## 4. Fable's residual N-2: graded IMPORTANT (premise corrected)

**Fable's premise is wrong for A.**
- Today's one-card check line is printed only on a card without the Fingerprints TLV. In the spec, SPEC L16716-16718's "On such a card" follows `--no-fingerprints`'s consequences. In code, `crates/mr-codec/src/kits.rs:2600` (`if !card.fingerprints && holds_seed && matches!(r.role, Cosigner | Heir)`) encloses the push at L2632-2635.
- A carries the TLV, so Carol's A kit prints no check line, and AT11 does not bear on it.

**The defect is real on AP**, the no-TLV addendum of NP ("A's command with `--addendum-to NP`").
- `card.covered(r)` gives Carol (cosigner:F) @2 and Dan (cosigner:G) @3. Each AP kit therefore prints "your check: `mr verify MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES …`", with MR1_CARD being AP alone.
- J1 keeps that line and ties AT53 to it (scratch L21092).
- As printed, at a kit exactly as `create` made it, the line fails either way:
  - with the kit's NP plates in THEIR_KIT_MK1_PLATES: AT10 ("…give the parent card with `--card`"), exit 1;
  - without them: "seat @0, letter B: no seed and no plate given" (r3 I-2), exit 1.

**Why Important:**
- A J1-new printed command fails at a correct kit (run what you print; the advice lens's "unrunnable command").
- §7's "`verify --seeds <own seed> --keys <the kit's plates>` passes when … the device record is given too" is unmet for addendum kits.
- It is not Critical: no wrong result passes, and AT10's remedy leads to a run that passes.

It is independent of AT11 and needs its own Build impact (35), FOLLOWUPS line and row, run as printed at Carol's and Dan's AP kits. The controller or owner decides whether it goes in this fold.

**Fix text** (SPEC *Kit notes and pages*, first bullet), appended after "carries AT1 or AT2 and AT54 only.":
```
  On an addendum, today's check line (§5c) names the parent too: "your
  check: `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds
  "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"
  THEIR_KIT_SEAT_CHECKS`", PARENT_CARD the parent card's strings in one
  quoted value (a chunked card's strings together) and
  THEIR_KIT_MK1_PLATES this kit's mk1 plates of the addendum and of its
  parent (one quoted value each); "THEIR_DEVICE_RECORD" is printed where
  today's rule prints it, and also where the holder's own seat is one no
  shape of the addendum uses, which no `--seat-check` value confirms
  (*Its unused parent seats*).
```

Derivation at Carol's AP kit:
- NP's @0 and @1 plates fill AP's @0 and @1, and the stub check passes because NP is given.
- Her F record fills @2, and seed F agrees.
- G-plate fills @3.
- Result: exit 0.

This fix text is not gated: it is outside the AT11 text and not applied on scratch.

## 5. Residual (not blocking)

- **M:** §7's "not confirmed" remedy also offers "your kit notes' `--seat-check` values", which cannot confirm an unused parent seat (Opus N-1). Following it fails again with the same text, so nothing passes silently. The bullet now says a value cannot confirm the seat. Dropping that clause for this seat is documentation only.
- **N:** In a chain run, the wrong-seed tail's "not the card's <card fp>" is a fingerprint declared by another card (Opus N-2). The bullet binds it, and the wording is harmless.

## 6. Gate

```
$ cd /scratch/code/shibboleth/scratch-at11-consensus
$ patch each of SPEC/TRACE/FOLLOWUPS with ../scratch-r4i1-consensus/<f>.diff; cmp against ../scratch-r4i1-consensus/design/<f>
  each: applied, equal to the r4 I-1 consensus scratch
$ python3 scripts/trace-quote-check.py        # after r4 I-1 only
3859 rows with a Quote column: 3238 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 apply_at11.py                        # every replacement asserted unique; quote asserted unique
row line 19987
$ python3 scripts/trace-quote-check.py        # after r4 I-1 + AT11
3860 rows with a Quote column: 3239 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md design/FOLLOWUPS.md
design/SPEC_refugium_mr1.md:0
design/TRACE_mr_v0_1.md:0
design/FOLLOWUPS.md:6      (head's 6, unchanged: the `mr-fold-j1-open-questions` entry and disposition lines)
$ cmp scripts/trace-quote-allowlist.txt <head>/scripts/trace-quote-allowlist.txt
identical (no allowlist entries)
```

- The new row's quote is found, and no existing quote is stranded.
- Diffs against r4 I-1: SPEC 86 lines, TRACE 10, FOLLOWUPS 19.
- **Not covered by the gate:** the row's commands. `--card`, addenda, A and AX are unbuilt (`header.rs:1101` refuses the addendum flag), so the J1 build's RED step runs them. §4's fix text is also ungated.

**Counts:** 0 Critical and 0 Important in the AT11 text. One Important outside it: §4, N-2 regraded.
