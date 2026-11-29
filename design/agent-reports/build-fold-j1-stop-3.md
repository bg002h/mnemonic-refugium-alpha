# Build fold J slice J1: stop 3 (Q2 ruling meets a case it does not decide)

Written by the implementer at the start of the STOP 2 rulings. Applied so
far: ruling 1 (Q1), commit `8605ce80` (`fj1_succ_room_successor_makes_card`
re-homed S to V, plan §4.3 line 1045 only). Ruling 2 (Q2) is NOT applied: no
code, plan §6 note or FOLLOWUPS entry has been written for it, because the
rule as stated does not decide the case below, and the brief says to stop.

## Question: `--replace @i` of a seat the room successor drops

The ruling: "A room successor treats a `--replace` seat exactly as a
carry-over successor treats a replaced seat: its kept letter is open, AT88,
AT15 and AT77 apply to it, and the AT89 kept-seat fingerprint test does not
apply to it."

The case: `--supersedes N --room 16 --shapes <file> --replace @i`, where seat
`@i` is one of the chain's seats ABOVE `max(kept)` that `<file>` leaves out
(AT89's dropped seat, printed "seat @i (letter L): dropped by this card").
The new card has no seat `@i`, so "its kept letter", its round, AT88's letter,
AT15 and AT77's line have no seat to attach to.

Plan lines: S-2 item 7(f) (line 4425) validates `--replace` only against the
chain's seats (`i >= chain_m` → `replace_no_seat(i)`, twice → `replace_twice(i)`);
a dropped seat `i < chain_m` passes it. S-2 item 7(g) (line 4426) makes the
dropped seats the chain's seats above `max(kept)`. S-2 item 8(c) (line 4431)
and S-3 item 7 (line 4443) loop "per `--replace` seat"; the new card's `rounds`
and letters are defined only for `0 .. m`. Spec §5d (AT81, *Dropping a seat*,
*A kept seat's key*) says nothing about `--replace` of a dropped seat.

Measured at the current head (`42e39f13` plus the Q1 commit; a temporary
probe test, not committed: row `fj1_succ_room_dropped_top_seat`'s command with
`--replace @2` appended; seat @2, letter F, is the dropped top seat):

```
PROBE exit Some(0)
seat @2 (letter F): dropped by this card
```

So today a room successor ignores `--replace` entirely and the run succeeds,
`--replace @2` having no effect. Under the ruling's code, every loop over
`replace` that indexes `rounds[&i]` or `kept_letters[i]` (`i >= m`) would
need a decision, or panic.

Options (no choice made):
1. A `--replace` of a dropped seat is ignored for the new card (no letter,
   AT88, AT15, AT77 for it); the seat still prints its AT89 dropped line, and
   the run exits 0 as today.
2. A `--replace` of a dropped seat is refused, exit 2 (usage), with a new
   `chain_text` text (and a new row); the text is for Brian or the spec thread
   to word.
3. A `--replace` of a dropped seat is refused at exit 1 (a data refusal) with
   a new text, same wording question.

## State

Branch `build/fold-j1`. Step S is still WIP (`2ab17dfe`); the Q1 commit is
`8605ce80`. Remaining after the answer: apply the Q2 ruling (code, plan §6
note, FOLLOWUPS `mr-fold-j1-build-stop2-replace-beside-room`), close S, then
steps 6 to 13.
