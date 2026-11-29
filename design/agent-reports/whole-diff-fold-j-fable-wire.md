fable wire: 0C/0I/1M/2N

# Fable whole-diff review, fold J (J1+J2+J3), slice `wire`

Reviewer: Fable, effort medium, 2026-10-18. Range `git diff 29d99ab8 cae95c26`
(mnemonic-refugium), binary `mr 0.1.0-dev (cae95c26)` in the shared worktree.
Slice: crates/mr-codec/src/{chain, header, card, seating, paths, history,
chunked, seatcheck, eval, guard}.rs and crates/mr-cli/src/{decode, verify,
seat, current}.rs. Question: does every decoder/verifier agree on which card,
seat and epoch a string is, across every chain shape?

## Progress
- [x] diff surveyed (all 14 files; chain.rs read whole)
- [x] fixtures built: a dump test in my own worktree (`review-fj-wire`,
  removed) wrote every J1/J2/J3 fixture card (N, NP, A, A2, AX, S, SA, R, AP,
  A2P, N1P, S1P, X, HN, HS, HN1, AH, NT, AQ, AE, R2, R5, SC2, S′, the
  sixteen-letter chain, RN, RA, RS, RSA, RS2, RRM, RNR, NA, NS, AY, RV, SB),
  its seeds and records, to `target/review-wire/fixtures.json`; kit mk1
  plates minted with the installed `mk` (`plates.json`); ~45 runs of the real
  binary via `target/review-wire/probe.py` (outputs in that dir)
- [x] findings written

## Method and what was measured

Spec §5d *Reading a chain* (links, not-linked, live/retired, AT7, AT74,
chain-wide checks 1-7, stub check across a chain, AT8/AT9 and the kind rule,
AT11/AT12, `--seat-check` in a chain run, the room signal) was read against
`chain.rs`, `common.rs`'s chain glue, `verify.rs`, `decode.rs`, `seat.rs`,
`seating.rs` and the header wire (link fields, shape-0 mapping, canonical
rules 1, 2, 5 at read and write). Identity: the set-id form keeps the link
fields and the rounds field (clears HORIZON, BUNDLE, SEAT_LETTER), so a
successor's and an addendum's set ids differ from their predecessor's/parent's;
B_k carries the shape-0 mapping on an addendum, so a carried addendum shape
keeps its display id (measured: A's 7bf08123 = SA shape 2's).

Runs that agreed with the spec, every one: `decode S|SA|R|SC2|S′ --card N
[--card A]` (AT8/AT9 carry-over and room readings, dropped forms, a
carry-over with every seat replaced read as room); `decode A|A2 [--card …]`
(link line, σ range, new seats, AT2 room 15/14/16 by chain); `verify A --card
N|S`, `verify S|N --card A|S`, `verify R --card N --card A`, `verify RSA --card
RS --card RN`, `verify RA --card RS [--card RN]`, `verify HN --card AH --card
HN1`, the 16-letter chain (AT12 link lines, "still live"/"replaced" per seat
and per input, retired-through-`pred_set_id` naming "card <pred digest>",
unused parent seats "sits in no shape", "in no shape of this card, which needs
no key there"); not-linked (`--card X`, two addenda without their parent),
AT7, AT74 gap and overlap (refuse in `verify`, warn in `decode`), a card given
twice (read once, no AT7, no shared-prefix refusal); `--seat-check` positional
rule (a value without a set id names card 0; a parent's value checked at the
parent only when the run holds every parent key, wrong value refused, unused
seat warned, "the card has no seat @3" refused); plates: AT10 (`verify A
--keys N@0 A@3` alone and with `--card S`), stub check across a chain (`--card
N`), replaced-seat plates at the old round giving the "replaced on card …"
line, round-1 plates on R; `current A --card N`, `current N --card A --card
A2`, `current AQ [--card NT]` (set-wide e_hi path runs); two-string `--card`
value split across two flags refused as "card 2: this string is chunk 0 …";
reversed chunk order accepted.

## Findings

### Minor

- **M-1 [J1] `chain.rs:245-269` links an addendum to the first base card given
  whose set id is its `parent_set_id`; two successors of one card can share a
  set id.** The set-id form leaves out the seat map (SEAT_LETTER cleared), so
  two carry-over successors of one predecessor that replace the same seat at
  the same letter with different seeds, on a card without the Fingerprints
  TLV, have one set id and two digests. An addendum of the first, given with
  only the second (`verify ADD --card S2`), links to S2, passes chain check 7
  (letters and rounds equal) and prints AT12 "card <ADD> is an addendum of
  card <S2>: it belongs to your set". Unusual conditions (all three needed):
  `--no-fingerprints`; two successors of one card both replacing the same seat
  at the same letter (AT15 only sees the chain given); the addendum of the
  discarded one given with the kept one and without the discarded one. With
  the discarded successor given too, AT7 refuses. Not measured (needs a
  hand-built pair of successors; the fixture set has none); the reasoning is
  from `encode_form`'s SET_ID_CLEARED_FLAGS and `read_all`'s link search. Fix,
  if wanted: when several base cards given share the set id, prefer the one
  whose `pred_digest`/digest the addendum's run order names, or refuse as AT7
  does ("two cards with set id <id>").

### Nit

- **N-1 [J1] `chain.rs:461-481` `room_line` on a retired addendum read with
  its successor and without its parent** (`decode A --card S`): AT2's <r> is
  the live chain's (S's 16; A alone says 15) while its <parent set id> is A's
  own `parent_set_id` (N, retired), so one sentence names two chains; an
  addendum of the live chain would name S's set id. Spec-literal (*The room
  signal*: "<parent set id> the addendum's `parent_set_id`"); design text, not
  code.
- **N-2 [J1] `verify.rs` X5.1** a replaced seat's seed given alone on the
  successor (`verify S --card N --seeds F`) is removed from the positional
  inputs and the run then refuses "seat @0 … no seed and no plate given", so
  the holder never reaches the AT12 "replaced on card S … keep it" line
  without also giving every other seat's input. Same as the one-card run and
  as the spec's *Seating in a chain run* says; documentation at most.

## Deferred minors re-graded
None of the open `deferred-minor` items in `design/FOLLOWUPS.md` for J1-J3
was shown C or I by these runs; none re-graded.

## Not covered
`member`, `address`, `export`, `child --check`, `lost-or-stolen` and `create`
paths (other slices); `upgrade` cards without the path convention (UK) as
predecessors; hand-crafted headers (a successor whose `pred_set_id` disagrees
with its `pred_digest` card, an addendum naming an addendum) — `mr create`
cannot make them, and `Chain::read_all` would mis-link only on such input.
