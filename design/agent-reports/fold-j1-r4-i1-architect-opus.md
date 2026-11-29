# Fold J1, review r4 I-1: architect answer (Opus, independent)

Branch `spec/fold-j1`, head `1feb9f1c`, read-only. SPEC and TRACE line
numbers are at `1feb9f1c` unless marked "scratch" (the folded copy in
`/scratch/code/shibboleth/scratch-r4i1-opus/`, where the new text sits).

## Verdict

r4 I-1 is real, and r4's direction is right: a "replaced" line must
never name a card whose shapes do not use the seat. But r4's fix names
**one** card (the first given), which still leaves a funds hole. The
seed is needed for every retired card whose shapes use the seat, and
late deposits can reach each one. With one line, a holder who learns
that the named card is swept can discard the seed while another retired
card still holds funds under it.

**The rule:** mirror the "still live" clause.
- When an input fills a seat on no live card whose shapes use it, print
  one "replaced" line per retired card on which it fills the seat and
  some shape of that card uses it.
- A card whose shapes do not use the seat gets no line.
- The existing order rule (MD-Q1, r3 I-5) orders these lines unchanged:
  "in the order their <d old> cards were given".

The line's wording is unchanged. "Newest" goes away, so the undefined
case ("two retired cards, unlinked to each other") goes with it.

AT12 is not in code yet. `grep -rn "replaced on\|still live\|belongs to
your set\|pred_digest\|parent_set_id" crates/ --include='*.rs'` matched
only a test comment (`fi_final.rs:231`). So there is no build behaviour
to keep, and no command can settle the output. Rows pin it for the build.

## Why (grounded)

- **What the seed guards.** The input fills a seat on a retired card D
  and on no live card. So D's letter or round at that seat differs from
  the live chain's, and the seat is changed. D's shapes that use the
  seat are therefore never carried (SPEC L20608-20611: "carried (AT8)
  when it uses no changed seat"). They hold funds until swept.
- **Every such card can hold funds.**
  - Retired cards still take late deposits. AT53 step 2 (L21068): "keep
    this card too: late deposits can still arrive on it".
  - AT14 (L21042-21045): "keep until `mr export` with the whole chain
    finds nothing in its swept or dropped shapes".
  - The design note J-C1 (DESIGN L892): "An empty shape is not a
    reason to destroy anything".

  So "keep it" advice must cover each retired card that uses the seat,
  not one of them.
- **Cards whose shapes do not use the seat hold none of its funds.**
  - Only an addendum can have such a seat. A base card (first or
    successor) uses every seat: "A card's seats are 0 … m − 1, each
    used (§3 canonical rule 5)" (L20065-20066).
  - An addendum's m covers only its highest used seat (L10683-10689),
    and it repeats every parent seat (L19940-19944).
- **Symmetry with the settled still-live clause.** That clause is
  already per card and already excludes cards that do not use the seat
  (L20662-20666). MD-Q1 already moved AT12 from "one line per seat" to
  per-card lines, and the order sentence (L20659-20661) already speaks of
  several "replaced" lines in one seat. The frozen design note's AT12
  row (DESIGN L1782) fixes the wording, which is kept verbatim. It did
  not decide multi-card chains: "newest" was the spec's own extension.
- **The live condition is restricted to cards that use the seat.** The
  new condition reads "on no live card some shape of which uses it".
  - This makes AT12 independent of whether a seed "fills" an addendum's
    unused parent seat. The Fingerprints TLV is per shape (L20623), so
    that seat has no fingerprint there (r4's open point).
  - In a correct live chain this changes no outcome. A live addendum
    repeats the live base card's letter and round (chain check 7,
    L20540-20548). The live base card uses every seat. So a plate that
    fills the live addendum's seat fills the live base card's too, and a
    right seed does the same.
- **Why r4's "first given" fails (case 3 below).** Take chain N → R
  (room successor) → RS (carry-over replacing @2). Seed F's key guards
  N's shape 0 at round 0 and R's shapes at round 1. Given `--card N
  --card R`, r4's rule names only N, so R's funds are unnamed. The old
  rule names only R (the newest), so N's late deposits are unnamed.

## Replacement spec text (SPEC L20667-20672)

Replace:

```
  as AT11's forms read); and when it fills the seat on a
  retired card and on no live card, "seat @<i> (letter <L>): replaced
  on card <d live>; your seed still spends card <d old>'s funds until
  they are swept: keep it", <d live> the live base card and <d old> the
  newest retired card on which it fills the seat. A chain run with
```

with:

```
  as AT11's forms read); and, when it fills the seat on no live card
  some shape of which uses it, for each retired card on which it fills
  the seat and some shape of that card uses it, "seat @<i> (letter <L>):
  replaced on card <d live>; your seed still spends card <d old>'s funds
  until they are swept: keep it", <d live> the live base card, <d old>
  that retired card and <L> the seat's letter on it. That is one line per
  such retired card, since late deposits can reach each of them and the
  seed spends each one's funds until they are swept (review r4 I-1). A
  retired card whose shapes do not use the seat, such as an addendum's
  parent seat, gets no line, since the seed spends none of its funds; so
  an input that fills the seat only on cards whose shapes do not use it
  prints no line for that seat. A chain run with
```

The order sentence (L20659-20661) is unchanged.

**AT11:** no change. When the positional card is a retired addendum,
AT11 still says "sits in no shape of this card" for its parent seat.
AT12 then names the parent, when the parent is given and uses the seat.
That is coherent.

**AT53:** no change. Its "whether your seat is still live on it" is
answered. Several "replaced" lines each say "keep it".

## Build impact addition: (33)

At SPEC L9821, replace "`fj1_verify_at12_replaced`. (19), (20) and"
with:

```
> `fj1_verify_at12_replaced`;
> (33) AT12's replaced lines: when an input fills a seat on no live card
> whose shapes use it, one line per retired card on which it fills the
> seat and some shape of that card uses it, in the order the cards were
> given, and none for a card whose shapes do not use the seat; the
> fixture RS in `fj1_common` (review r4 I-1; mr-cli `verify`); rows
> `fj1_at12_replaced_names_a_card_that_uses_the_seat`,
> `fj1_at12_replaced_one_line_per_retired_card`,
> `fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and
```

**FOLLOWUPS `mr-fold-j1-build`:**
- In its Surfaced line, after "(3) extended by the r3 Q1 fold,
  `design/agent-reports/fold-j1-r3-q1-fold.md`", add "; (33) by the
  review r4 I-1 fold, from
  `design/agent-reports/fold-j1-r4-i1-architect-opus.md`". The
  controller substitutes the fold report's name.
- After the (32) line, add:

```
  - **(33)** (review r4 I-1) AT12's replaced lines: when an input fills a seat on no live card whose shapes use it, one line per retired card on which it fills the seat and some shape of that card uses it, in the order the cards were given, and none for a card whose shapes do not use the seat; the fixture RS in `fj1_common` (mr-cli `verify`); rows `fj1_at12_replaced_names_a_card_that_uses_the_seat`, `fj1_at12_replaced_one_line_per_retired_card`, `fj1_at12_replaced_none_when_no_card_uses_the_seat`: `owed-to-build`.
```

## TRACE

**Fixtures.**
- After the **R** bullet (TRACE L6129-6130), add:

```
- **RS** (carry-over successor of R; review r4 I-1): `mr create
  --network testnet --supersedes R --card N --no-other-addenda
  --replace @2 --word1 @2=H1 --keys @0=B0r1 @1=C1r1 @2=H2r2 --role
  alice=creator:B --role bob=heir:C --role carol=cosigner:H
  --hot-cold-seed`. Seat @2: letter H, round 2 (R has 1, N 0); seats
  @0 and @1 kept at round 1. Seed F fills @2 of N (round 0) and of R
  (round 1), both retired, and no seat of RS.
```

  RS mirrors the `fj1_succ_rounds_computed` successor of S (TRACE L6297:
  `--supersedes S --card N --no-other-addenda …`, @2 round 2). It
  carries N's two blocks, so it also belongs in r4 I-2's
  `--hot-cold-seed` list.
- After "… and the like name the same plates." (L6170), add:

```
  **SA's @2 plate** is SA's mk1 plate for seat @2 (letter H, round 1),
  printed by SA's "kit mk1 plate for seat @2" line's command; **R's @0
  plate** and **R's @1 plate** are R's mk1 plates for seats @0 (letter
  B) and @1 (letter C), round 1, printed by R's "kit mk1 plate for seat
  @0" and "@1" lines' commands (review r4 I-1).
```

**Rows.** Three new rows, after `fj1_at12_replaced_after_still_live`.
No existing row changes:
- L6242 and L6245: their one retired card, N, uses @2.
- L6284: it pins no "replaced" line.

Line numbers are the scratch SPEC's.

```
| §5d | L20684 | "A retired card whose shapes do not use the seat, such as an addendum's parent seat, gets no line, since the seed spends none of its funds" | (review r4 I-1) Bob at his N and A kit when SA arrives: `mr verify SA --network testnet --card N --card A --seeds "<C words>" --keys B-plate F-plate G-plate "<SA's @2 plate>"`: exit 0; exactly one line contains "replaced on card", and it is exactly "seat @2 (letter F): replaced on card <dSA>; your seed still spends card <dN>'s funds until they are swept: keep it" (F-plate fills @2 of N and of A, both retired; only N's shape 0 uses @2; A's only shape uses @0 and @3); no line contains "card <dA>'s funds"; the same with `--card A --card N`. Carol's form, `mr verify SA --network testnet --card N --card A --seeds "<F words>" "<H ms1>" --keys B-plate C-plate G-plate`: exit 0, the same one "replaced on card" line exactly, and no line contains "card <dA>'s funds" | O | FJ1 | fj1_at12_replaced_names_a_card_that_uses_the_seat | |
| §5d | L20677 | "for each retired card on which it fills the seat and some shape of that card uses it" | (review r4 I-1) Carol at her N and R kit when RS arrives: `mr verify RS --network testnet --card N --card R --seeds "<F words>" "<H ms1>" --keys "<R's @0 plate>" "<R's @1 plate>"`: exit 0, AT12's seat lines exactly, in this order: "seat @0 (letter B): still live on card <dRS>, in shapes 0 and 1", "seat @1 (letter C): still live on card <dRS>, in shapes 0 and 1", "seat @2 (letter H): still live on card <dRS>, in shape 0", "seat @2 (letter F): replaced on card <dRS>; your seed still spends card <dN>'s funds until they are swept: keep it", "seat @2 (letter F): replaced on card <dRS>; your seed still spends card <dR>'s funds until they are swept: keep it"; with `--card R --card N`: the same five lines, the last two in the other order (<dR>'s line, then <dN>'s) | O | FJ1 | fj1_at12_replaced_one_line_per_retired_card | |
| §5d | L20686 | "an input that fills the seat only on cards whose shapes do not use it prints no line for that seat" | (review r4 I-1) `fj1_at12_replaced_names_a_card_that_uses_the_seat`'s first command without N (A links to SA through SA's `pred_set_id`): `mr verify SA --network testnet --card A --seeds "<C words>" --keys B-plate F-plate G-plate "<SA's @2 plate>"`: exit 0, and no line contains "replaced on card" (F-plate fills @2 of A alone, whose shapes do not use it); the negative control is that row's run with `--card N`, which prints the line naming <dN> | O | FJ1 | fj1_at12_replaced_none_when_no_card_uses_the_seat | |
```

**Where each pinned output comes from.** Scratch lines first, then
lines at head.

- **Row 1, exit 0.**
  - Every seat of SA is filled:
    - @0 by B-plate (SA keeps @0 at round 0; SA = S's `--keys @0=B0r0`
      plus `@3=G3r0`, TRACE L6127-6128);
    - @1 by seed C;
    - @2 by SA's @2 plate;
    - @3 by G-plate.
  - Each plate passes the chain-wide stub check. SA's shapes print
    <N0>, <N1> and <A0> (TRACE L6101-6103; SPEC scratch L20566).
  - F-plate fills no seat of SA, but it fills one of another card
    given, so it is "neither refused nor named by today's lines"
    (scratch L20689-20693, head L20674-20678).
  - Carol's form: H fills SA's @2. F fills N's @2 by letter and
    fingerprint (scratch L20662-20664), so it is not refused either.
- **Row 1, the one line.**
  - The definition of "fills" (scratch L20662-20666): F-plate's path is
    @2 at round 0 on N and A. SA's @2 is H at round 1.
  - Live: SA only (L20426-20431). F-plate fills no live card.
  - N's shape 0 `multi(2,@0,@1,@2)` uses @2 (TRACE L6104). A's
    `multi(2,@0,@3)` does not (TRACE L6115).
  - So there is one line, for N (scratch L20676-20681), and none for A
    (scratch L20684-20686).
  - Every other input fills SA in a shape that uses its seat, so it gets
    still-live lines only (scratch L20670-20675).
  - Card order does not matter, because there is only one line.
- **Row 2, exit 0.**
  - R's @0 and @1 plates fill RS's @0 and @1, because a carry-over keeps
    seats outside `--replace` at their round (L20598-20599). H fills
    RS's @2.
  - F fills no seat of RS, and is not refused (scratch L20689-20693).
- **Row 2, the five lines.**
  - Still live: RS's shapes are R's, which are N.shapes. Shape 0 uses
    @0, @1 and @2; shape 1 uses @0 and @1. Hence "in shapes 0 and 1"
    for @0 and @1, and "in shape 0" for @2 (scratch L20670-20675).
    These are the same forms as the settled row L6242 on S.
  - R's plates (round 1) do not fill N (round 0), and an input that is
    still live prints no replaced line.
  - Replaced: F fills @2 on N and on R (letter F and F's master
    fingerprint; R is `@2=F2r1`, TRACE L6129). Both are retired: RS
    names R, and R names N (L20426-20431). Both are base cards, so both
    use @2 (L20065-20066). That gives two lines (scratch L20676-20681).
  - Order: still-live lines first, then replaced lines "in the order
    their <d old> cards were given" (scratch L20667-20669): N then R,
    or R then N when the cards are given the other way round.
- **Row 3.**
  - The links: A links to the given successor whose `pred_set_id` is
    its `parent_set_id` (L20404-20409), and A is retired (L20429-20431).
  - F-plate fills A's @2. It passes the stub check through SA's shape
    0, which prints <N0>.
  - A's shape does not use @2, so there is no line (scratch L20684-20687).
  - Exit 0: as in row 1, and F-plate fills a seat of another card
    given.
  - Row 3 uses a plate, not seed F, on purpose. Whether seed F "fills"
    A's unused @2 is the open point in must-decide 1, and if it does
    not, F would fill no card given and might be refused today. A plate
    keeps the row's exit status independent of that point.

## Case table

D = decided by the new text. Old = the text at head. r4 = r4's fix.

| # | case | old | r4 | new rule |
|---|---|---|---|---|
| 1 | seat used on one retired card (N; S live) | N | N | D: one line, N (rows L6242, L6245 unchanged) |
| 2 | filled on retired N (uses) and retired addendum A (does not); SA live | A (wrong) | N | D: one line, N (row 1) |
| 3 | base plus successor, both use it (N, R; RS live; seed F) | R only (N's late deposits unnamed) | first given only | D: two lines, given order (row 2) |
| 4 | base plus addendum, both use it (B r0 plate on N and A, with a room successor live) | A only | first given only | D: two lines, given order |
| 5 | two retired cards using it, unlinked to each other (A and SA for G's @3 after a later replacement of @3) | U | first given only | D: a line for each, given order |
| 6 | filled only on retired cards that do not use it (SA live, A given, N not) | names A (wrong) | no line | D: no line (row 3); AT11 says "sits in no shape" if A is positional |
| 7 | filled on a live card that uses it, and on retired cards that use it | still live only | same | D: still live only; the seed is kept as live (unchanged) |
| 8 | filled on a live addendum that does not use it, and on a retired card that does | no line | no line | D: replaced lines. Unreachable in a correct chain (chain check 7 plus canonical rule 5); the wording keeps AT12 free of the "fills" ambiguity (must-decide 1) |
| 9 | the live base card has no seat @i (AT89 dropped it, or a successor did not absorb an addendum's new seat) | one line | one line | D: a line per retired card that uses it; the advice is right, "replaced" reads loosely. Default, no change |
| 10 | seed F and F-plate on the same seat and card | one line | one line | D: identical lines once |
| 11 | different letters in one seat (F on N, H on S, a later successor live) | one line each | one line each | D: separate lines, by <d old>'s given order |
| 12 | shape carried N→S, then swept on S2 (seat changed only on S2) | S only | first given | D: lines for N and S. Redundant, both say keep: harmless |
| 13 | plate input: "your seed" | — | — | r2 M-10, re-graded: still Minor (the wording is not touched) |
| 14 | no Fingerprints TLV (NP chain): a seed fills by letter alone | — | — | unchanged; fold I's no-fingerprint caveat applies |

## Must-decides raised

1. **Does a seed fill an addendum's parent seat that its shapes do not
   use?** The text: "on a card with the Fingerprints TLV, its master
   fingerprint" (L20655-20656). The TLV is per shape (L20623), so that
   seat has no fingerprint on the addendum (r4's open point). The new
   AT12 text does not depend on the answer. Two other things still do:
   - AT11's seed form, "sits in no shape of this card": row L6237 tests
     plates only.
   - Whether a seed that fills only such a seat is refused, as filling
     no card given.

   Recommendation, for the spec or the build plan: the seed fills the
   seat when it has the seat's letter and the master fingerprint the
   seat has on any card given that carries one, else by letter alone. It
   does not block this fix.
2. **Optional, not needed:** a row for case 9 (fixture RD, a room
   successor of N with one shape `multi(2,@0,@1)` that drops @2). The
   general clause decides the case. Add the row only if the owner wants
   "replaced" for a dropped seat pinned.

## Gate

Scratch copy `/scratch/code/shibboleth/scratch-r4i1-opus/`: SPEC, TRACE
and FOLLOWUPS from head with the text above applied, plus the script and
its allowlist. Diffs are saved there as `*.diff`.
`python3 scripts/trace-quote-check.py`:
- before: "3856 rows … (194 pieces: 0 new, 194 allowlisted); 0 stale
  allowlist entries; 0 unparsed", exit 0;
- after: "3859 rows with a Quote column: 3238 quote spec text, 621 cite
  none; 192 rows with a quote the spec does not hold (194 pieces: 0 new,
  194 allowlisted); 0 stale allowlist entries; 0 unparsed", exit 0.

The three new rows' quotes are found in the spec, and no existing quote
is stranded.

Not covered by the gate: the fixture `create` commands and the row
commands. AT12, the chain flags and RS are unbuilt, so they cannot run
at this head. The build's RED step runs them.
