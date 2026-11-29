# Fold J1, the AT11 must-decide: ratification of the consensus text (Fable, ratifier)

Branch `spec/fold-j1`, head `97790378`, read-only but for this file.
Inputs: `fold-j1-at11-consensus-text.md`, `fold-j1-at11-architect-{opus,fable}.md`,
`fold-j1-r4-i1-consensus-text.md` and its ratify, SPEC, TRACE, FOLLOWUPS,
`crates/mr-cli/src/verify.rs`, `crates/mr-codec/src/{error,kits,header,seating}.rs`,
`crates/mr-cli/src/seat.rs`, `crates/mr-cli/tests/jf2_items.rs`, and the writer's
scratch at `/scratch/code/shibboleth/scratch-at11-consensus/`. My gate is at
`/scratch/code/shibboleth/scratch-at11-ratify/` (`apply_at11_ratify.py`, diffs
`ratify-<file>.diff` against the writer's result and `at11-plus-ratify-<file>.diff`
against the r4 I-1 base). SPEC line numbers are the writer's scratch's unless marked.
Nothing is committed.

## Verdict

**Points 2, 3, 5: ACCEPT. Point 1: ACCEPT but for one clause, OBJECT (I-1).
Point 4: ACCEPT on the defect and its grade; OBJECT on the fix text as written
(I-2); the completed texts are below and gated.** Option B sharpened is not
reopened. Both objections are text defects with exact replacements, applied on my
scratch and passing the quote gate (0 new, 0 stale, allowlist identical to head).

- **I-1 (new; in the AT11 bullet).** The bullet's parenthetical "a `--seat-check`
  value cannot confirm it, since it is not a seat of the addendum's check" asserts
  what §7 `--seat-check` (scratch L23041-23044) contradicts: "a value that matches
  in both halves, whatever seat it names, confirms each seat a given seed or that
  seed's hot child fills that nothing else confirms". The build does the latter:
  `crates/mr-codec/src/seating.rs:1711-1720` `confirm_seeds_by_values` pushes
  `Confirmation::SeatCheck` onto every seed-filled seat with no confirmation when
  any value matches. §7's reason ("its wallet half hashes that seat's key") was
  true until *Its seat checks* (r1 I-6) took an addendum's unused parent seats out
  of the wallet half. So at Carol's AP kit, her matching AP value (for @0 or @3)
  would confirm her seed F at @2, whose key no value hashes: a wrong-passphrase F
  passes her own check when the record is left out and only AP's values are given.
  A false PASS of a seed check, and a direct conflict an implementer hits: Important.
  Fixed by E-1 (the bullet) and E-2 (§7), below.
- **I-2 (§4).** The fix text gives the command exactly but the printed glosses only
  piecewise ("PARENT_CARD the parent card's strings … and THEIR_KIT_MK1_PLATES
  …"): where PARENT_CARD's gloss sits in the printed sentence, and the sentence's
  words, are left to the implementer. Today's line is given in full at §5c
  L16729-16735; the addendum's must be too. Replaced by the full sentence (E-3).

## 1. §1: the bullet, AT11 pointer, AT12 fill clause, (34), FOLLOWUPS, the row

**ACCEPT, with E-1 applied.** The texts implement the agreed rule, every case decided:

| case | decided by |
|---|---|
| Carol's AT53 run, `verify A --card N --seeds F --keys B C G` | N is the first card given whose @2 has letter F in a shape with an entry: F confirmed; exit 0 |
| wrong F-letter seed, N given | refused as a seat declaring N's fingerprint: §5c's text, <card fp> bound |
| no card given uses the seat (A alone, or with a successor that replaced it) | by letter, unconfirmed; `verify` fails on the positional card; `member`/`address` per §7 |
| two seeds of the letter, no fingerprint | "as (c) says" |
| declared `00000000` on the source card | "`00000000` and their refusals apply unchanged": only a plate seats it, as on the source card |
| cards disagree (hand-made chain) | "first" fixes it; a seed matching only a later card gets the wrong-seed refusal, fails closed |
| the addendum given as `--card`, positional card elsewhere | "in every verb" plus AT12's delegating clause: the same rule |
| plate or record for the seat | "by its origin path, as on any card"; AT10 unchanged |
| the empty-seat check | "filled for the 'no seed and no plate given' check" (r3 I-2 unchanged) |

- **"First card given":** right. On a chain `mr` made the cards cannot disagree
  (*Fresh letters*, AT15 at create; chain check 6, scratch L20590-20596), so the
  order only breaks ties on a chain that breaks this, and the positional card
  (the addendum itself, whose seat is unused) never qualifies.
- **Difference 4 ("a shape of that card that carries a Fingerprints entry"):
  right and needed.** A chain can hold cards with and without the TLV: a later
  card may not drop it (AT30), but "a room successor writes it unless given
  `--no-fingerprints`" after a parent without it (scratch L21399-21405). A
  retired no-TLV card given first with the same letter has no entry to take;
  without this condition the rule would pick it and define nothing. A card that
  declares `00000000` carries an entry and is a source, consistently with its own
  behaviour.
- **AT11 pointer, AT12 clause, (34), FOLLOWUPS (34):** (34)'s text equals the
  FOLLOWUPS line word for word; the surfaced clause's placeholder name is the
  controller's to fill.

**E-1 (applied).** In the bullet, replace

```
  it is given (a `--seat-check` value cannot confirm it, since it is not
  a seat of the addendum's check, above), and `member` and `address`
```

with

```
  it is given (a `--seat-check` value cannot confirm it: it is not a
  seat of the addendum's check, above, and a value confirms only a seat
  whose key its wallet half hashes, §7 `--seat-check`), and `member` and
  `address`
```

**E-2 (applied).** §7 `--seat-check` (scratch L23040-23044): replace

```
confirms that seed, as below; a value that matches in both halves,
whatever seat it names, confirms each seat a given seed or that seed's hot
child fills that nothing else confirms: its wallet half hashes that seat's
key, which a wrong seed or passphrase changes, and no one who printed the
value chose that key (*default*, journeys r8 R8-5, J4 M2, reversing review
```

with

```
confirms that seed, as below; a value that matches in both halves,
whatever seat it names, confirms each seat a given seed or that seed's hot
child fills on the card the value names, that nothing else confirms and
whose key its wallet half hashes (every seat of that card, except, on an
addendum, a parent seat no shape of it uses, which is not a seat of the
check, *Its seat checks*, §5d, so no value confirms it; review r4 I-1,
the AT11 must-decide): its wallet half hashes that seat's
key, which a wrong seed or passphrase changes, and no one who printed the
value chose that key (*default*, journeys r8 R8-5, J4 M2, reversing review
```

"On the card the value names" is today's chain rule (*`--seat-check` in a chain
run*: checked "as a one-card run of that card checks it"), stated once. TRACE
L5078's quote "confirms each seat a given seed" is kept. The build change is named
in (35) below (`seating.rs` `confirm_seeds_by_values`), and the row below pins it.

## 2. The row `fj1_at11_unused_parent_seat_seed`: ACCEPT

Every pinned output has a producing line, and each run can fail as claimed. Cited
code, checked at head:

- `verify.rs:802-827`: the "not confirmed" failure; `at` is "" when
  `card.descriptor().tlv.fingerprints` is `Some` (AX has the TLV), so the text is
  "seat @0 is not confirmed: give its device record or mk1 plate with `--keys`, or
  your kit notes' `--seat-check` values" (`seat::seats_text` prints "@0",
  `seat.rs:1078-1083`); `main.rs:401` prefixes "mr: "; the "seeds not confirmed
  against any key" warning precedes it, which "holds" allows.
- `error.rs:5078`: `seat_no_fp_seed_tail` returns "" when `card_fp` is empty, so
  option C's refusal has no tail and the B′ pin fails there, as claimed. The tail
  (L5101-5102) is "; seed <n> has this letter but fp <seed fp>, not the card's
  <card fp>: a wrong seed or a wrong passphrase?" followed by the no-passphrase
  note and the typo clause, so the "line beginning" pin through "?" is robust.
- `crates/mr-cli/tests/jf2_items.rs:946` (a test, not `src/`; N-1) pins today's
  format for `verify`, `member` and `address`.
- `kits.rs:2600`: the one-card check line is inside
  `if !card.fingerprints && holds_seed && matches!(r.role, Cosigner | Heir)`.
- `header.rs:1101`: `Error::ReservedFlag("addendum")`; `verify --help` at head
  (exit 0) lists `--network`, `--seeds`, `--keys`, `--seat-check` and no `--card`.

Runs: run 1's four AT11 lines and exit 0 (B-plate, C-plate, G-plate by path, F by
N's fingerprint; the filter "): sits in" matches no AT12 or seat line); run 1
without seeds, "seat @2, letter F: no seed and no plate given" (`seat.rs:826`'s
form, `others` empty); run 2 B′ refused at AX's @0 with N's fingerprint, B seated;
run 3 by letter, unconfirmed, failed by §7; run 3 plus `"<B0r0>"` filled by path and
agreed with (§5c (a)). No fixture is new; nothing joins r4 I-2's list.

## 3. The §3 erratum: ACCEPT

Under (C) nothing fills A's @2, and the empty-seat check runs on the positional card
over every card seat (r3 I-2), so `fj1_add_order_commands_run` and
`fj1_kit_at53_runs` exit 1 there; my r4 I-1 ratify §5(c) repeated the error. The
one-card claims ("behaves as (A)", exit 0) are wrong in the same way. The fold
report records it; no file line changes.

## 4. §4, N-2 as Important

**The defect: CONFIRMED, at AP; grade Important: CONFIRMED.**
- Premise corrected as the writer says: A carries the TLV, so its kits print no
  check line (`kits.rs:2600`). AP carries none: "When the card a later card follows
  carries no Fingerprints TLV, an addendum and a carry-over successor write none"
  (scratch L21402-21404).
- `covered(r)` (`kits.rs:1125-1135`) is every seat whose seed the role lists, so
  Carol's is {@2} and Dan's {@3}; `own` is non-empty, the kits are open, and each
  prints the line with MR1_CARD = AP alone.
- As printed at Carol's kit (NP's @0 and @1 plates, AP's @3 plate): AT10, exit 1,
  since NP's plates carry no stub of AP's shape; without NP's plates, "seat @0,
  letter B: no seed and no plate given". Dan's kit: his new-kit @0 plate carries
  AP's stub, his @1 and @2 plates do not, so AT10 names @1; exit 1 either way.
- A printed command that fails at a kit exactly as `create` made it, and §7's
  "passes when … the device record is given too" unmet on every addendum kit; no
  wrong result passes. Important, not Critical.

**The fix's command:** runnable in shape. `--card` is J1's declared flag (SPEC
*Giving the chain*), placed as AT53 places it (`mr verify NEW_CARD --card MR1_CARD
--network <net> …`); the other flags are at head. At Carol's kit, filled in, the
run passes: NP's plates pass the chain-wide stub check with NP given, her record
at m/270028'/1'/2' fills @2 and seed F agrees, G's plate fills @3, her AP values
match (AP's check counts @0 and @3 with the keys that fill them in the run), her NP
values match NP (F fills NP's @2 by letter and by the record).

**Placeholders:** THEIR_KIT_MK1_PLATES, THEIR_DEVICE_RECORD and THEIR_KIT_SEAT_CHECKS
are defined by today's line (§5c L16729-16735) and re-glossed by E-3; PARENT_CARD is
defined by E-3 only, so E-3 must carry its gloss, which it does.

**Composition with AT53's THEIR_SEEDS gloss (r3 I-4):** composes. AT53 takes every
seed of the kit (THEIR_SEEDS) and "this kit's mk1 plates and those that came with
the new card"; the check line takes the holder's one seed (THEIR_OWN_SEED, today's
gloss) and, by E-3, "this kit's mk1 plates of this card and of its parent". At
Carol's AP kit both name NP's @0 and @1 plates and AP's @3 plate, and the kit holds
no plate for her own seat (r3 I-4), which is why the record is the only confirmer of
a seat AP's check leaves out.

**E-3 (applied), the fix text in full.** In *Kit notes and pages*, first bullet,
after "carries AT1 or AT2 and AT54 only.", in place of the writer's text:

```
  On an addendum, today's check line (§5c) names the parent too, and
  reads "your check: `mr verify MR1_CARD --card PARENT_CARD --network
  <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES
  "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this
  card's strings, PARENT_CARD the parent card's strings (one quoted
  value; a chunked card's strings together), THEIR_OWN_SEED your seed's
  words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of
  this card and of its parent (one quoted value each), THEIR_DEVICE_RECORD
  your signer's record and THEIR_KIT_SEAT_CHECKS the `--seat-check`
  arguments this kit's notes give, each with its flag"; ` "THEIR_DEVICE_RECORD"`
  and `, THEIR_DEVICE_RECORD your signer's record` are printed where
  today's rule prints them, and also where the holder's own seat is one
  no shape of the addendum uses, which no `--seat-check` value confirms
  (*Its unused parent seats*; §7 `--seat-check`). Without the parent, a
  parent seat's plate meets AT10, and without its plates the seat is "no
  seed and no plate given" (review r4 I-1, Fable architect N-2).
```

**Build impact (35) (applied).** Replace "> `export`); row
`fj1_at11_unused_parent_seat_seed`. (19), (20) and" with:

```
> `export`); row `fj1_at11_unused_parent_seat_seed`;
> (35) an addendum's kit check line (§5c) names the parent: "your check:
> `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds
> "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"
> THEIR_KIT_SEAT_CHECKS`", with PARENT_CARD's gloss, THEIR_KIT_MK1_PLATES
> glossed as this kit's mk1 plates of this card and of its parent, and
> "THEIR_DEVICE_RECORD" printed also where the holder's own seat is one
> no shape of the addendum uses; and a `--seat-check` value confirming
> only a seat of the card it names whose key its wallet half hashes,
> never an addendum's unused parent seat (§7 `--seat-check`; review r4
> I-1, Fable architect N-2; mr-codec `kits.rs`, `seating.rs`
> `confirm_seeds_by_values`); row
> `fj1_kit_addendum_check_line_names_parent`. (19), (20) and
```

**FOLLOWUPS `mr-fold-j1-build` (applied).** Surfaced line: "(34) by the AT11
must-decide fold, `…fold-j1-at11-fold.md`" becomes "(34) and (35) by the AT11
must-decide fold, `…fold-j1-at11-fold.md`" (if (35) goes in a fold of its own,
"; (35) by the kit check line fold, `<name>`" instead). After the (34) line:

```
  - **(35)** (review r4 I-1, Fable architect N-2) an addendum's kit check line (§5c) names the parent: "your check: `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`", with PARENT_CARD's gloss, THEIR_KIT_MK1_PLATES glossed as this kit's mk1 plates of this card and of its parent, and "THEIR_DEVICE_RECORD" printed also where the holder's own seat is one no shape of the addendum uses; and a `--seat-check` value confirming only a seat of the card it names whose key its wallet half hashes, never an addendum's unused parent seat (§7 `--seat-check`; mr-codec `kits.rs`, `seating.rs` `confirm_seeds_by_values`); row `fj1_kit_addendum_check_line_names_parent`: `owed-to-build`.
```

**TRACE row (applied), after `fj1_kit_at53_runs`.** The quote is at scratch
L21160 (after E-1, E-2 and E-3; the AT11 row's L19987 is unmoved).

```
| §5d | L21160 | "On an addendum, today's check line (§5c) names the parent too" | (run what you print; review r4 I-1, Fable architect N-2) AP's kit sheets: Carol's (cosigner:F; seat @2 is in no shape of AP; her AP notes give values for @0 and @3, the seats AP's check counts and her kit holds no seed for, so today's rule alone prints no record) notes hold exactly one line beginning "your check: `mr verify", and it is exactly "your check: `mr verify MR1_CARD --card PARENT_CARD --network testnet --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this card's strings, PARENT_CARD the parent card's strings (one quoted value; a chunked card's strings together), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of this card and of its parent (one quoted value each), THEIR_DEVICE_RECORD your signer's record and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag"; Dan's (cosigner:G; @3 is in AP's shape; his AP notes give a value for @0) is that line with ` "THEIR_DEVICE_RECORD"` and `, THEIR_DEVICE_RECORD your signer's record` left out. Carol's line run at her kit, filled in (THEIR_KIT_MK1_PLATES B's @0 and C's @1 plates of NP, from her NP kit, and G's @3 plate of AP, from this sheet; THEIR_DEVICE_RECORD her record at m/270028'/1'/2', `F2r0`; THEIR_KIT_SEAT_CHECKS the values her AP and NP notes give, each naming its card's set id): `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> "<F2r0>" <her values>`: exit 0, and stdout holds "seat @2 (letter F): sits in no shape of this card" (NP's plates pass the stub check with NP given; the record fills @2 by its path and seed F agrees, §5c (a)); the same with "<F2r0>" left out: exit 1, stderr holds "seat @2 is not confirmed: give its device record, exported at m/270028'/1'/2', or mk1 plate with `--keys`" (her AP value matches and confirms no seat whose key its wallet half does not hash, §7 `--seat-check`; her NP values confirm NP's seats only; the "exported at" clause, since AP has no Fingerprints TLV); today's line, the same run with `--card <NP's strings>` left out: exit 1, stderr holds "seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10); the same without `--card <NP's strings>` and without NP's two plates: exit 1, stderr holds "seat @0, letter B: no seed and no plate given" | O | FJ1 | fj1_kit_addendum_check_line_names_parent | |
```

Producing lines (scratch SPEC after the errata), per pin:
- Carol's and Dan's kit text: E-3 (the sentence; the record placeholder printed
  where today's rule prints it, L16736-16737, `kits.rs:2632-2638`, and where the own seat
  is unused); Carol's values: *Its seat checks* L19966-19972 and L16948 (a value
  for every seat the card does not key and the kit holds no seed for), as row
  `fj1_add_seat_check_wallet_half` reads them for A; Dan's @0 value: the same, his
  seed G filling @3.
- Fixtures: NP, AP, F2r0, "<B's @0 and C's @1 plates of NP>", "<G's @3 plate of
  AP>" and "<her values>" are the preamble's and row `fj1_add_at5_seat_checks_no_fingerprints`'s
  forms (TRACE L6137-6141, L6286). None new.
- Run with the record, exit 0: stub check across a chain (L20608-20614); the record
  fills @2 by path and the seed agrees (§5c (a), L16259-16270, `verify`'s records
  as keys); §7 "Every seed-supplied seat must be confirmed … by a device record"
  (L26374-26378); AT11's no-shape form (L20690-20699). Values: the chain rule
  (L20747-20753).
- Record left out: E-2 (no value confirms an unused parent seat), §7's text with
  the "exported at" clause (`verify.rs:808-816`; `jf2_items.rs:3227` pins the
  form).
- Without `--card`: AT10 (L20617-20623), lowest failing seat @0.
- Without `--card` and NP's plates: the empty-seat check over every card seat (r3
  I-2; `seat.rs:826`).

Each run can fail: the kit-text pin fails under today's `kits.rs` (no `--card`,
today's plates gloss); the record-left-out pin fails under today's
`confirm_seeds_by_values` (exit 0: the @3 value confirms @2); the exit-0 run fails
under a build that prints a check line but not the record for an unused own seat;
the AT10 run fails under a build that skips the stub check on an addendum alone;
the last fails under the r3 I-2 alternative.

## 5. The writer's gate: ACCEPT, re-run

`design.orig/` equals head's three files; `design.r4i1/` equals
`scratch-r4i1-consensus/design/`; `scripts/trace-quote-check.py` and the
allowlist equal head's. My re-application of `apply_at11.py` on a fresh copy of
`design.r4i1/` is byte-identical to the writer's `design/` for all three files.

```
$ python3 scripts/trace-quote-check.py        # r4 I-1 base
3859 rows with a Quote column: 3238 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 apply_at11.py
row line 19987
$ python3 scripts/trace-quote-check.py        # r4 I-1 + AT11 (the writer's result)
3860 rows with a Quote column: 3239 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 apply_at11_ratify.py                # E-1, E-2, E-3, (35), FOLLOWUPS (35), the row
row line 21160
$ python3 scripts/trace-quote-check.py        # r4 I-1 + AT11 + §4 completed
3861 rows with a Quote column: 3240 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ cmp scripts/trace-quote-allowlist.txt <head>/scripts/trace-quote-allowlist.txt
identical (no allowlist entries)
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md design/FOLLOWUPS.md
0 / 0 / 6 (head's 6)
$ cargo run --locked -q -p mr-cli -- verify --help    # head
exit 0: --network, --seeds, --keys, --seat-check present; no --card (J1)
```

Diffs of my additions over the writer's result: SPEC 72 lines, TRACE 10,
FOLLOWUPS 19 (`ratify-<file>.diff`); over the r4 I-1 base, 136 / 18 / 20
(`at11-plus-ratify-<file>.diff`). Not covered by the gate: every row command
(`--card`, addenda, A, AX, AP and `kits.rs`'s new line are unbuilt; the J1 build's
RED step runs them).

## 6. Residuals

- **I-1** (§1, the bullet's parenthetical against §7 `--seat-check` and
  `confirm_seeds_by_values`): fixed by E-1 and E-2, applied and gated.
- **I-2** (§4, the printed sentence not given in full): fixed by E-3, applied and
  gated.
- **M-1.** E-2's clause has no row of its own; its pin is the record-left-out run
  inside `fj1_kit_addendum_check_line_names_parent`. One rule one row would cite
  that run again at §7's line (quote "whose key its wallet half hashes"), as
  `fj1_seat_check_confirms_only_hashed_seats`. Optional.
- **M-2.** The consensus text's "scratch L21092" for the AT53 tie is L21140 in the
  writer's own scratch; harmless, the texts are anchored by content.
- **N-1.** `jf2_items.rs:946` is `crates/mr-cli/tests/jf2_items.rs`, a test.
- **N-2.** The writer's §5 M (§7's remedy offers `--seat-check` values for a seat
  none confirms) and N (the tail's "the card's <card fp>") stand as graded; E-2
  makes the M's "fails again with the same text" exact.

**Counts:** 2 Important (both text defects, both fixed in exact text and gated),
0 Critical, 2 Minor, 2 Nit.
