# Fold J1 spec, review r4 I-1: architect answer (Fable, independent)

Branch `spec/fold-j1`, head `1feb9f1c`, read-only. Question: AT12's
"replaced" line names "the newest retired card on which it fills the
seat", which can be a retired addendum whose shapes never use the seat
(r4 I-1). Decide the rule and every case. Gated on a scratch copy
(`/scratch/code/shibboleth/scratch-r4i1-fable/`, `design/` and
`scripts/` copied from this head): `python3 scripts/trace-quote-check.py`
before the edit "0 new, 0 stale, 0 unparsed" (3856 rows) and after it
"0 new, 0 stale, 0 unparsed" (3859 rows). Nothing is committed.

## Verdict

**I-1 is a real design defect, and r4's fix is right in its condition
but wrong in its cardinality.** The condition "some shape of that card
uses the seat" is correct and necessary. But the line must print **once
per retired card** whose shapes use the seat, not for "the first such
card in the order the cards were given":

1. **Funds.** A replaced line's <d old> shape is always swept or
   dropped, never carried: a carried shape uses no changed seat
   (*Which kind a reader sees*, SPEC L20607-20609), so the input would
   fill the seat on the live card too and get a still-live line
   instead. Every swept or dropped shape is a distinct address set that
   "may still hold funds" and can take a late deposit (`export` "finds
   late deposits to a retired card", L20630; order of a successor step
   4, L21035-21039, keeps every old card "until `mr export` with every
   card of this set finds nothing in their swept or dropped shapes").
   A seed that fills @2 on N and on an absorbed addendum AX whose shape
   uses @2 guards two such address sets. "Keep it until card <dN>'s
   funds are swept" ends too early: N swept, AX's late deposit still
   there, seed gone. The holder's action is "keep until every card
   named is swept", so every card must be named.
2. **Order-independence.** MD-Q1 and r3 I-5 made the *set* of a seat's
   lines independent of the order given and only their *order*
   dependent on it (row `fj1_at12_replaced_after_still_live`: `verify N
   --card S` prints the same four lines as `verify S --card N`). "The
   first such card in the order given" makes the *content* flip with
   `--card` order whenever two retired cards use the seat. One line per
   card keeps the invariant, and the r3 I-5 sentence "then the
   "replaced" lines, in the order their <d old> cards were given"
   (L20660-20661) already reads as a rule over several <d old>.
3. **Symmetry.** The still-live rule prints one line per live card
   whose shapes use the seat (L20662-20667). The replaced rule now
   prints one line per retired card whose shapes use the seat.

"Newest" goes: it was never defined across unlinked siblings (r4's
second case) and is not what the holder needs.

**`<d live>` stays "the live base card"**: `verify` refuses AT7
(L20451-20453), so a verify run has exactly one live base card.

**The "on no live card" condition stays as written.** A card's seats
are "0 … m − 1, each used (§3 canonical rule 5)" (L20065-20066; `create`
refuses an unused lower seat, AT89), so the only card whose shapes may
not use a seat is an addendum at a parent seat, and a live addendum's
parent is live (L19915-19916) and uses the seat. Hence "fills the seat
on no live card" is equivalent to "got no still-live line", and the
two forms stay exclusive per input and seat.

**A seat filled only on retired cards none of whose shapes use it
prints nothing** (r4's proposal, kept). It is the mirror of the
still-live exclusion (L20664-20666), which also prints nothing. The
only way to reach it is an absorbed addendum given without its parent
(O3, `verify SA --card A`), where the run holds no card that uses the
seat and can name no funds honestly. A line such as "replaced on card
<dSA>" with no funds clause would invite the holder to read "nothing to
keep", which is worse than silence; AT54 already says never to destroy
a seed on a zero balance. The *Seating in a chain run* sentence "AT12
reports it" (L20689) becomes false in this case, so it gets a clause.

The Fingerprints ambiguity r4 raised (whether a seed "fills" an
addendum's unused parent seat, whose Fingerprints TLV has no entry for
it) is now **output-neutral**: such a card is live, in which case its
parent prints the still-live line and the addendum prints nothing
either way, or retired, in which case it prints nothing either way. No
decision is needed for J1.

r2 M-10 ("your seed" printed for a plate) stays a deferred Minor; the
line's wording is unchanged.

## Exact replacement spec text

SPEC L20667-20673 (from "as AT11's forms read); and when it fills" to
"and no seat line."), replace with:

```
  as AT11's forms read); and when it fills the seat on no live card,
  for each retired card on which it fills the seat and some shape of
  that card uses it, "seat @<i> (letter <L>): replaced on card <d
  live>; your seed still spends card <d old>'s funds until they are
  swept: keep it", <d live> the live base card and <d old> that retired
  card: one line per such card, since each such card's shape is swept
  or dropped, never carried, and may still hold funds or take a late
  deposit (review r4 I-1); a retired card whose shapes do not use the
  seat, such as an absorbed addendum's parent seat, gets no line, and
  an input that fills the seat only on such cards gets no seat line
  here. A chain run with
  neither `--seeds` nor `--keys` prints the link lines and no seat line.
```

SPEC L20677 (*Seating in a chain run*), replace "given is neither
refused nor named by today's lines; AT12 reports it." with:

```
  given is neither refused nor named by today's lines; AT12 reports it
  when some shape of a card given uses that seat on a card it fills,
  and nothing names it otherwise.
```

The r3 I-5 order sentence (L20659-20662) is unchanged and now carries
weight: replaced lines of one seat print in the order their <d old>
cards were given.

**AT11 consequence: none.** AT11 is the positional card's and names no
retired card.

**AT53 consequence: none to its text.** Its promise "whether your seat
is still live on it" holds; its run at a kit holding a base card and an
absorbed addendum now names the card whose funds the seed guards, and
never the addendum. The new row 1 is that run (Bob's).

## Build impact

New item **(33)**, inserted after (32)'s row list and before "(19),
(20) and (30) are as re-cut" (SPEC L9822):

```
> (33) AT12's replaced line only for a retired card whose shapes use
> the seat, one line per such card in the order those cards were given,
> and no seat line for an input that fills the seat only on cards whose
> shapes do not use it (review r4 I-1; mr-cli `verify`); rows
> `fj1_at12_replaced_names_a_card_that_uses_the_seat`,
> `fj1_at12_replaced_one_line_per_retired_card`,
> `fj1_at12_no_line_when_no_retired_shape_uses_the_seat`.
```

(32) is left as it is: it is about order, and its rows still hold.

FOLLOWUPS `mr-fold-j1-build`: a new line after (32)'s (L3145):

```
  - **(33)** (review r4 I-1) AT12's replaced line only for a retired card whose shapes use the seat, one line per such card in the order those cards were given, and no seat line for an input that fills the seat only on cards whose shapes do not use it (mr-cli `verify`); rows `fj1_at12_replaced_names_a_card_that_uses_the_seat`, `fj1_at12_replaced_one_line_per_retired_card`, `fj1_at12_no_line_when_no_retired_shape_uses_the_seat`: `owed-to-build`.
```

and its Surfaced line (L3110) ends "; (33) by the r4 I-1 fold)".

## TRACE

Code status, checked: `grep -rn 'still spends\|replaced on card\|still
live on card\|sits in no shape\|belongs to your set' crates/` finds no
AT11 or AT12 output (only a `kits.rs` doc comment), and
`target/debug/mr create --help` has no `--addendum-to`, `--supersedes`
or `--card`. J1 is unbuilt: these rows are RED rows of the J1 build and
run no command today, like every `fj1_` row.

**Fixtures** (TRACE *Fixtures*, after SA at L6127 and after the plate
definitions at L6170):

```
- **SB** (carry-over successor of N absorbing A, replacing @0): SA's
  command with `--replace @0 --word1 @0=J1` in place of `--replace @2
  --word1 @2=H1`, `--keys @0=J0r1 @1=C1r0 @2=F2r0 @3=G3r0`, and `--role
  alice=creator:J --role carol=cosigner:F` in place of `--role
  alice=creator:B --role carol=cosigner:H` (it passes `--hot-cold-seed`
  as SA does). Seat @0: letter J, round 1; shapes 0, 1 and 2 all use
  @0, so all three are swept (review r4 I-1).
```

```
  **HA-plate** is SA's mk1 plate for seat @2 (letter H, round 1),
  printed by SA's "kit mk1 plate for seat @2" line's command, and
  **J-plate** is SB's mk1 plate for seat @0 (letter J, round 1),
  printed by SB's "kit mk1 plate for seat @0" line's command (review r4
  I-1).
```

J is already a fixture seed (`J0r1`, `J1` at L6326, L6332) and
`fj1_common` already asserts the hot letters differ from J (L6172). SB
carries `--hot-cold-seed` because N's shape 1 (`pk(@0)`) is on it, the
defect r4 I-2 found in R4, SC and SC2.

**Rows**, after `fj1_at12_replaced_after_still_live` (L6245). Line
numbers are those of the edited spec (the scratch copy). Every pinned
output cites the spec line that produces it:

```
| §5d | L20676 | "for each retired card on which it fills the seat and some shape of that card uses it" | (review r4 I-1) Bob's N-and-A kit's AT53 run when SA arrives: `mr verify SA --network testnet --card N --card A --seeds "<C words>" --keys B-plate F-plate G-plate HA-plate`: exit 0; exactly one line contains "replaced on card", and it is exactly "seat @2 (letter F): replaced on card <dSA>; your seed still spends card <dN>'s funds until they are swept: keep it" (F-plate fills @2 of N and of A, both retired; N's shape 0 uses @2 and A's shape does not); no line contains "card <dA>'s funds"; the line "seat @2 (letter H): still live on card <dSA>, in shape 0" comes before it; the same with `--card A --card N` | O | FJ1 | fj1_at12_replaced_names_a_card_that_uses_the_seat | |
| §5d | L20680 | "one line per such card" | (review r4 I-1) Bob's N-and-A kit's AT53 run when SB arrives: `mr verify SB --network testnet --card N --card A --seeds "<C words>" --keys B-plate F-plate G-plate J-plate`: exit 0; exactly two lines contain "replaced on card", and in this order they are exactly "seat @0 (letter B): replaced on card <dSB>; your seed still spends card <dN>'s funds until they are swept: keep it" and "seat @0 (letter B): replaced on card <dSB>; your seed still spends card <dA>'s funds until they are swept: keep it" (B-plate fills @0 of N and of A, both retired, and shapes of both use @0); both come right after the one line beginning "seat @0 (letter J): still live on card <dSB>" and before the line "seat @1 (letter C): still live on card <dSB>, in shapes 0 and 1" (ascending seat order; within a seat the still-live line first); with `--card A --card N` the same two lines, the <dA> line first (the order their <d old> cards were given) | O | FJ1 | fj1_at12_replaced_one_line_per_retired_card | |
| §5d | L20684 | "an input that fills the seat only on such cards gets no seat line here" | (review r4 I-1) `fj1_at12_replaced_names_a_card_that_uses_the_seat`'s run with N left out, `mr verify SA --network testnet --card A --seeds "<C words>" --keys B-plate F-plate G-plate HA-plate` (A linked through SA's `pred_set_id`): exit 0; no line contains "replaced on card" and no line contains "letter F" (F-plate fills @2 only on A, whose shape does not use it; it is neither refused nor named, *Seating in a chain run*); the line "seat @3 (letter G): still live on card <dSA>, in shape 2" is printed | O | FJ1 | fj1_at12_no_line_when_no_retired_shape_uses_the_seat | |
```

Derivations, line by line:

- Row 1. Exit 0: F-plate carries <N0>, SA's keyless shape 0 prints <N0>
  again (TRACE L6100-6104), so the chain-wide stub check passes it
  (L20556-20559); it fills no seat of SA (SA's @2 is round 1, the plate
  round 0, L20657-20658) and so is "neither refused nor named" (L20688-
  20689); every SA seat is filled (B-plate @0, C @1, HA-plate @2, G-plate
  @3), so no "no seed and no plate given". The F line: F-plate fills @2
  of N and A (both round 0; A repeats N's round, L19940-19942); both are
  retired (L20427-20431); N's shape 0 `multi(2,@0,@1,@2)` uses @2, A's
  `multi(2,@0,@3)` does not (TRACE L6106-6119): one line, <d old> = N,
  <d live> = SA (new text L20676-20684). The H line before it: HA-plate
  fills SA's @2, SA's shape 0 uses it, still-live first within the seat
  (L20659-20661, L20662-20664). The same with the cards swapped: the
  set of lines is order-free; only the order of lines whose <d old>
  differ depends on it, and here there is one.
- Row 2. SB replaces @0 (J, round 1) and keeps @1, @2, @3 at round 0.
  B-plate (@0, round 0) fills @0 of N and A, not of SB (L20657-20658);
  N's shapes 0 and 1 and A's shape 0 all use @0: two lines, <d old> N
  then A in the order given (L20660-20661), <d live> SB. J-plate fills
  SB's @0, used by SB's shapes 0, 1 and 2 (A's shape is SB's shape 2 at
  σ 2, as SA's, TRACE L6125-6127): still-live line first within seat
  @0; the row pins only that line's beginning, since no row yet pins
  AT11's three-shape <list> form. Seat @1's line follows (ascending
  seat order, L20659). F-plate fills SB's @2 (round 0 kept) and G-plate
  SB's @3: still-live lines, no replaced line (they fill a live card).
  With `--card A --card N` the <dA> line first (L20660-20661).
- Row 3. Without N, A is retired through SA's `pred_set_id`
  (L20399-20403, L20428-20431; row L6240 already runs `verify A --card
  SA`). F-plate fills @2 only on A, whose shape does not use it: no
  line (new text L20682-20685); on SA it fills no seat, so AT11 prints
  no F line (L20636-20639) and the seating clause names it nowhere
  (L20688-20691). The G line: G-plate fills SA's @3, SA's shape 2 uses
  it (L20662-20664).

The three rows carry the fixtures' existing flags (`--network testnet`;
the create commands carry `--no-other-cards-on-these-paths`, the tip
and `--hot-cold-seed` by the preamble). r4 I-2's finding (fixture
creates that today's checks refuse) does not reach N, A, SA or SB: N, SA
and SB carry `--hot-cold-seed` by the preamble as extended above, and A
is an addendum of N made with the parent's flags.

## Case table

| case | outcome | ground |
|---|---|---|
| fills the seat on a live card whose shapes use it (N → S, B at @0) | still-live line(s); no replaced line | L20662-20664, "on no live card" |
| fills the seat on one retired card whose shape uses it, on no live card (Carol's F, `verify S --card N`) | one replaced line, <d old> N | row `fj1_verify_at12_replaced` (unchanged) |
| fills the seat on a retired base card that uses it and a retired absorbed addendum that does not (Bob's F at N+A given SA) | one line, <d old> N; A never named | new row 1 |
| fills the seat on two retired cards that both use it (base plus absorbed addendum: B at N+A given SB) | two lines, one per card, in the order given; swapped order swaps them | new row 2 |
| base plus a retired successor that both use it (N → S1 replaces @0 → S2 replaces @2; F) | two lines, <d old> N and S1, <d live> S2 | new text, "one line per such card"; the chain is always complete up to the live card, else the not-linked refusal (L20410-20420) |
| two retired cards using it, unlinked to each other (A and SA after a later replacement of @3, r4's case) | one line per card; "newest" no longer needed | new text |
| fills the seat only on retired cards whose shapes do not use it (`verify SA --card A`, N left out) | no seat line for that input; exit 0 | new row 3; seating clause amended |
| seed and its plate both given, filling one seat on one card | one line (identical lines once) | L20661-20662, unchanged |
| room successor R of N, an heir's round-0 F plate | replaced line, <d old> N, <d live> R (the seed form is still live on R) | L20657-20658; wording "your seed" for a plate is r2 M-10, deferred |
| a carried shape on the retired card uses the seat | impossible as a replaced case: carried means no changed seat, so the input fills the live card too | L20607-20609 |
| two live base cards (AT7) | `verify` refuses; <d live> is unique | L20451-20453 |
| no `--seeds` and no `--keys` | link lines only | L20685-20686, unchanged |

## Must-decide

None raised. One owner-visible choice was made here rather than left
open: a seat used on several retired cards prints **one line per
card** rather than one line listing every card ("…card <d1>'s and card
<d2>'s funds…"). Per-card lines reuse the existing line byte for byte,
match the still-live rule's shape and the r3 I-5 order sentence as
written, and dedupe by the existing identical-lines rule. If the owner
prefers a single multi-card line, the condition and the case table
stand and only the line's grammar and rows 2's expectation change.

## Full diff of the scratch copy against head `1feb9f1c`

(`diff -u` of `design/SPEC_refugium_mr1.md`, `design/TRACE_mr_v0_1.md`
and `design/FOLLOWUPS.md`; the quote check after it: 0 new, 0 stale, 0
unparsed.)

```diff
--- a/design/SPEC_refugium_mr1.md	2026-10-13 16:46:51.902156300 -0700
+++ b/design/SPEC_refugium_mr1.md	2026-10-13 17:17:26.849942778 -0700
@@ -9820,7 +9820,14 @@
 > lines; identical lines once (review r2 I-4, architect Q1, MD-Q1;
 > review r3 I-5; mr-cli `verify`); rows `fj1_at12_seat_lines_card_order`,
 > `fj1_add_order_commands_run`, `fj1_at12_replaced_after_still_live`,
-> `fj1_verify_at12_replaced`. (19), (20) and
+> `fj1_verify_at12_replaced`.
+> (33) AT12's replaced line only for a retired card whose shapes use
+> the seat, one line per such card in the order those cards were given,
+> and no seat line for an input that fills the seat only on cards whose
+> shapes do not use it (review r4 I-1; mr-cli `verify`); rows
+> `fj1_at12_replaced_names_a_card_that_uses_the_seat`,
+> `fj1_at12_replaced_one_line_per_retired_card`,
+> `fj1_at12_no_line_when_no_retired_shape_uses_the_seat`. (19), (20) and
 > (30) are as re-cut by the review r2 consensus on I-1, I-2 and M-5
 > (`design/agent-reports/fold-j1-r2-consensus-text.md`). The
 > build starts only once this spec is GREEN. The
@@ -20665,17 +20672,25 @@
   the seat, such as an addendum's parent seat, gets no line here; AT11
   reports it on the positional card), <list>
   that card's shapes that use the seat ("in shape <k>" when one does,
-  as AT11's forms read); and when it fills the seat on a
-  retired card and on no live card, "seat @<i> (letter <L>): replaced
-  on card <d live>; your seed still spends card <d old>'s funds until
-  they are swept: keep it", <d live> the live base card and <d old> the
-  newest retired card on which it fills the seat. A chain run with
+  as AT11's forms read); and when it fills the seat on no live card,
+  for each retired card on which it fills the seat and some shape of
+  that card uses it, "seat @<i> (letter <L>): replaced on card <d
+  live>; your seed still spends card <d old>'s funds until they are
+  swept: keep it", <d live> the live base card and <d old> that retired
+  card: one line per such card, since each such card's shape is swept
+  or dropped, never carried, and may still hold funds or take a late
+  deposit (review r4 I-1); a retired card whose shapes do not use the
+  seat, such as an absorbed addendum's parent seat, gets no line, and
+  an input that fills the seat only on such cards gets no seat line
+  here. A chain run with
   neither `--seeds` nor `--keys` prints the link lines and no seat line.
 - **Seating in a chain run.** `verify` runs today's checks (set id,
   digest, stubs, seating, the "no seed and no plate given" check) on the
   positional card, with one change: a given seed, plate or record that
   fills no seat of the positional card but fills a seat of another card
-  given is neither refused nor named by today's lines; AT12 reports it.
+  given is neither refused nor named by today's lines; AT12 reports it
+  when some shape of a card given uses that seat on a card it fills,
+  and nothing names it otherwise.
 - **`--seat-check` in a chain run** (review r1 I-5; `verify`, `member`
   and `address`). In a chain run a `--seat-check` value is checked
   against the card its set id names, at that card's seats, rounds and
--- a/design/TRACE_mr_v0_1.md	2026-10-13 16:46:51.911156537 -0700
+++ b/design/TRACE_mr_v0_1.md	2026-10-13 17:17:56.117733515 -0700
@@ -6127,6 +6127,13 @@
 - **SA**: S with `--card A` in place of `--no-other-addenda`, `@3=G3r0`
   added to `--keys` and `--role dan=cosigner:G`: three shapes, A's at
   σ 2.
+- **SB** (carry-over successor of N absorbing A, replacing @0): SA's
+  command with `--replace @0 --word1 @0=J1` in place of `--replace @2
+  --word1 @2=H1`, `--keys @0=J0r1 @1=C1r0 @2=F2r0 @3=G3r0`, and `--role
+  alice=creator:J --role carol=cosigner:F` in place of `--role
+  alice=creator:B --role carol=cosigner:H` (it passes `--hot-cold-seed`
+  as SA does). Seat @0: letter J, round 1; shapes 0, 1 and 2 all use
+  @0, so all three are swept (review r4 I-1).
 - **R** (room successor of N): `--supersedes N --no-other-addenda
   --room 16 --shapes N.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles
   as N): every seat round 1.
@@ -6168,6 +6175,11 @@
   command; **G-plate** is A's mk1 plate for seat @3 (letter G, round 0),
   printed by A's "kit mk1 plate for seat @3" line's command. "N's @0
   plate", "B's @0 plate of N" and the like name the same plates.
+  **HA-plate** is SA's mk1 plate for seat @2 (letter H, round 1),
+  printed by SA's "kit mk1 plate for seat @2" line's command, and
+  **J-plate** is SB's mk1 plate for seat @0 (letter J, round 1),
+  printed by SB's "kit mk1 plate for seat @0" line's command (review r4
+  I-1).
   `<H ms1>` is seed H's ms1 plate (`ms encode --phrase -` of its words),
   as `<X0 ms1>` is (review r3 I-1, I-4, N-1).
 - `fj1_common` computes X0, X1 and Y0 and asserts each differs from B,
@@ -6243,6 +6255,9 @@
 | §5d | L20456 | "A chain run with neither `--seeds` nor `--keys` prints the link lines and no seat line" | `mr verify S --network testnet --card N`: the link line, no "still live" or "replaced on" line | O | FJ1 | fj1_verify_at12_no_seat_lines_without_keys | |
 | §5d | L20647 | "within a seat, the \"still live\" lines first, in the order the cards were given (the positional card first)" | (MD-Q1) Carol's run of `fj1_add_order_commands_run` (fixtures N and A, Carol's kit): `mr verify A --network testnet --card N --seeds "<F words>" --keys <B's @0 and C's @1 plates of N> <G's @3 plate of A>`: exit 0; of the lines containing "still live on card", the first is exactly "seat @0 (letter B): still live on card <dA>, in shape 0" (A, the positional card, first) and the second is exactly "seat @0 (letter B): still live on card <dN>, in shapes 0 and 1" (N, given by `--card`, second); both come before the line "seat @1 (letter C): still live on card <dN>, in shapes 0 and 1" | O | FJ1 | fj1_at12_seat_lines_card_order | |
 | §5d | L20648 | "then the \"replaced\" lines, in the order their <d old> cards were given" | (review r3 I-5) Carol's run of `fj1_verify_at12_replaced` with the cards the other way round: `mr verify N --network testnet --card S --seeds "<F words>" "<H ms1>" --keys B-plate C-plate`: exit 0, AT12's seat lines exactly, in this order: "seat @0 (letter B): still live on card <dS>, in shapes 0 and 1", "seat @1 (letter C): still live on card <dS>, in shapes 0 and 1", "seat @2 (letter H): still live on card <dS>, in shape 0", "seat @2 (letter F): replaced on card <dS>; your seed still spends card <dN>'s funds until they are swept: keep it" (the same four lines, in the same order, as `mr verify S --network testnet --card N` with these inputs) | O | FJ1 | fj1_at12_replaced_after_still_live | |
+| §5d | L20676 | "for each retired card on which it fills the seat and some shape of that card uses it" | (review r4 I-1) Bob's N-and-A kit's AT53 run when SA arrives: `mr verify SA --network testnet --card N --card A --seeds "<C words>" --keys B-plate F-plate G-plate HA-plate`: exit 0; exactly one line contains "replaced on card", and it is exactly "seat @2 (letter F): replaced on card <dSA>; your seed still spends card <dN>'s funds until they are swept: keep it" (F-plate fills @2 of N and of A, both retired; N's shape 0 uses @2 and A's shape does not); no line contains "card <dA>'s funds"; the line "seat @2 (letter H): still live on card <dSA>, in shape 0" comes before it; the same with `--card A --card N` | O | FJ1 | fj1_at12_replaced_names_a_card_that_uses_the_seat | |
+| §5d | L20680 | "one line per such card" | (review r4 I-1) Bob's N-and-A kit's AT53 run when SB arrives: `mr verify SB --network testnet --card N --card A --seeds "<C words>" --keys B-plate F-plate G-plate J-plate`: exit 0; exactly two lines contain "replaced on card", and in this order they are exactly "seat @0 (letter B): replaced on card <dSB>; your seed still spends card <dN>'s funds until they are swept: keep it" and "seat @0 (letter B): replaced on card <dSB>; your seed still spends card <dA>'s funds until they are swept: keep it" (B-plate fills @0 of N and of A, both retired, and shapes of both use @0); both come right after the one line beginning "seat @0 (letter J): still live on card <dSB>" and before the line "seat @1 (letter C): still live on card <dSB>, in shapes 0 and 1" (ascending seat order; within a seat the still-live line first); with `--card A --card N` the same two lines, the <dA> line first (the order their <d old> cards were given) | O | FJ1 | fj1_at12_replaced_one_line_per_retired_card | |
+| §5d | L20684 | "an input that fills the seat only on such cards gets no seat line here" | (review r4 I-1) `fj1_at12_replaced_names_a_card_that_uses_the_seat`'s run with N left out, `mr verify SA --network testnet --card A --seeds "<C words>" --keys B-plate F-plate G-plate HA-plate` (A linked through SA's `pred_set_id`): exit 0; no line contains "replaced on card" and no line contains "letter F" (F-plate fills @2 only on A, whose shape does not use it; it is neither refused nor named, *Seating in a chain run*); the line "seat @3 (letter G): still live on card <dSA>, in shape 2" is printed | O | FJ1 | fj1_at12_no_line_when_no_retired_shape_uses_the_seat | |
 | §5d | L20467 | "for each live base card among the cards given" | `mr export S --network testnet --card N --seeds "<B words>" --keys C-plate H-plate F-plate` + tip: stdout begins "live card: <dS> (set <idS>)", "retired card: <dN> (set <idN>), replaced by <dS>", "carried shape: shape 1 (id <idS1>) of card <dS> is shape 1 of card <dN>: the same addresses, scanned on both cards", then the checklists | O | FJ1 | fj1_export_chain_lines | |
 | §5d | L20477 | "if a scan below finds nothing in a shape: the shape may have been moved to a newer card" | `mr export N …`: AT13 exactly, once, before its first `scantxoutset`; `mr export N` made with `--room 0`: no AT13 | O | FJ1 | fj1_export_at13 | |
 | §5d | L20482 | "the descriptors below are imported inactive" | `mr export S --card N …`: AT75 exactly, once, right after AT13; `mr export N …`: no AT75; every `importdescriptors` entry of both runs has `"active": false` | O | FJ1 | fj1_export_at75_and_inactive | |
--- a/design/FOLLOWUPS.md	2026-10-13 16:47:42.406518009 -0700
+++ b/design/FOLLOWUPS.md	2026-10-13 17:17:26.868943291 -0700
@@ -3107,7 +3107,7 @@
 
 ### `mr-fold-j1-build` — fold J slice J1: the spec's Build impact items, owed to the J1 build
 
-- **Surfaced:** 2026-10-13, the fold J J1 spec (branch `spec/fold-j1`, commit `355f6377`; spec status entry "Fold J, slice J1", its **Build impact** (1) to (18); (19) to (27) added by review r1's fold, `design/agent-reports/fold-j1-spec-r1-fold.md`; (28) to (31) by the r1 consensus fold, `design/agent-reports/fold-j1-r1-consensus-fold.md`; (19), (20) and (30) re-cut by the review r2 consensus, `design/agent-reports/fold-j1-r2-consensus-text.md`; (32) by the r2 Q1 fold, `design/agent-reports/fold-j1-r2-q1-fold.md`; (20) and (32) extended by the review r3 fold, `design/agent-reports/fold-j1-r3-fold.md`; (3) extended by the r3 Q1 fold, `design/agent-reports/fold-j1-r3-q1-fold.md`).
+- **Surfaced:** 2026-10-13, the fold J J1 spec (branch `spec/fold-j1`, commit `355f6377`; spec status entry "Fold J, slice J1", its **Build impact** (1) to (18); (19) to (27) added by review r1's fold, `design/agent-reports/fold-j1-spec-r1-fold.md`; (28) to (31) by the r1 consensus fold, `design/agent-reports/fold-j1-r1-consensus-fold.md`; (19), (20) and (30) re-cut by the review r2 consensus, `design/agent-reports/fold-j1-r2-consensus-text.md`; (32) by the r2 Q1 fold, `design/agent-reports/fold-j1-r2-q1-fold.md`; (20) and (32) extended by the review r3 fold, `design/agent-reports/fold-j1-r3-fold.md`; (3) extended by the r3 Q1 fold, `design/agent-reports/fold-j1-r3-q1-fold.md`; (33) by the r4 I-1 fold).
 - **Companion:** `mr-fold-j-rotation-loss`; `mr-fold-j1-open-questions` (the owner ruled Q1 to Q8 on 2026-10-13, folded in `6b00d5dc`; the build starts once the spec is GREEN).
 - **Where:** spec §3 *Shapes*, §4, §5a, §5d, §7; TRACE section "Fold J, slice J1" (rows `fj1_*`).
 - **What:** one `owed-to-build` line per Build impact item:
@@ -3143,6 +3143,7 @@
   - **(30)** (review r1 I-1 residual, consensus Q3; re-cut by review r2 I-1) AT5's keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` with no record, each of `--seeds` and `--keys` left out when nothing is given for it, the passphrase clause, and the hot clauses on a shape that uses the hot seat (mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_text`, `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route`, `fj1_add_at5_seat_checks_no_fingerprints`: `owed-to-build`
   - **(31)** (review r1 I-7, owner choice 6) a seat a given card's Pubkeys TLV keys at its path takes that entry as its key, and a differing key is refused (`create/chainrun.rs`); row `fj1_later_card_pubkeys`: `owed-to-build`.
   - **(32)** (review r2 I-4, architect Q1, MD-Q1; review r3 I-5) AT12's seat lines for one seat in the order the cards were given, the positional card first, the replaced lines after the still-live lines; identical lines once (mr-cli `verify`); rows `fj1_at12_seat_lines_card_order`, `fj1_add_order_commands_run`, `fj1_at12_replaced_after_still_live`, `fj1_verify_at12_replaced`: `owed-to-build`.
+  - **(33)** (review r4 I-1) AT12's replaced line only for a retired card whose shapes use the seat, one line per such card in the order those cards were given, and no seat line for an input that fills the seat only on cards whose shapes do not use it (mr-cli `verify`); rows `fj1_at12_replaced_names_a_card_that_uses_the_seat`, `fj1_at12_replaced_one_line_per_retired_card`, `fj1_at12_no_line_when_no_retired_shape_uses_the_seat`: `owed-to-build`.
 - **Why deferred:** spec first; the J1 plan and build follow once the spec is GREEN.
 - **Owning phase:** the fold J J1 build.
 - **Status:** `owed-to-build`
```
