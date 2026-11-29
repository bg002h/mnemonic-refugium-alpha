# Build fold J slice J1: stop 2 (step S, two rows)

Written by the implementer at step 5 (GREEN S). WIP code is committed
(`WIP GREEN S`); step S is not closed. Step A is closed (`1bce3f2b`, gate
`3930 tests run: 3783 passed, 147 failed, 34 skipped`, `step-ok`), with the
STOP 1 rulings applied (`fj1_add_at4_text` re-homed to S at `eb78529b`, the two
accepted deviations in the GREEN A message).

## Where S stands

Gate at the WIP head (`target/gate/S-step.txt`): build, fmt, clippy, rustdoc
exit 0; nextest `3930 tests run: 3819 passed, 111 failed, 34 skipped`;

```
rows homed at or before S that fail: ['fj1_succ_carry_over_shape_flags_usage', 'fj1_succ_room_successor_makes_card']
other failing tests: none
step-FAIL
```

38 of the 40 S rows pass (including `fj1_add_at4_text`). The other 109 failures
are rows homed after S (H, V, X, K, P).
Applied without a question: D12 (six new `Failure::usage` sites in
`chainrun.rs` added to `m12_fold_usage_error_closed_list`'s list, as the
scanner reads them), and one fix of A's code that S surfaced: the step-10
"chain-wide checks with the new card in the chain" (`create.rs`) now skips
the contiguity findings and AT7 (steps 5 and 6 took them), as step 6 does;
without it a room successor that had warned of an overlap was refused at the
end (`fj1_succ_contiguity_by_kind`).

## Question 1: `fj1_succ_room_successor_makes_card` is homed at S but runs `decode --card`

Plan lines: §4.3 `| fj1_succ_room_successor_makes_card | fj1_succ.rs | S |`
(line 1045) and its row cell (line 4645) "`decode R --card N` lines
from section C's report"; step 7 (V) builds `--card` on `decode`
(`fj1_decode_flag_card` is homed at V, line 1107). §4.2: "A row homed at or
before the current step that fails only because something a later step builds
is missing: stop and ask (this plan homed it wrongly)."

Measured (`cargo nextest run --locked -E 'test(/fj1_succ_room_successor_makes_card/)'`):
every assertion before the `decode` leg passes (seat map B, C, F; rounds 1 at
every seat; S_total 18; link Successor); then `mr decode <R> --network testnet
--card <N>` exits 2:

```
error: unexpected argument '--card' found
Usage: mr decode --network <NETWORK> <mr1>...
```

Options (no choice made):
1. Re-home the row to V (as STOP 1 re-homed `fj1_add_at4_text`).
2. Keep it at S and move `--card` on `decode` into S (a plan change to steps 5
   and 7).

## Question 2: `--replace` beside `--room` (`fj1_succ_carry_over_shape_flags_usage`)

Plan lines: the row cell (line 4643) pins the room remedy "run as printed": S's
command (which holds `--replace @2`, `--word1 @2=H1`, `--keys ... @2=H2r1`,
`carol=cosigner:H`) with `--room 16 --shapes <N.shapes>` added and keys @0, @1
at round 1: "exit 0, a room successor". S-3 item 3 (line 4439): the AT89
fingerprint test applies to "a kept seat (not in `--replace`; on a room
successor every seat the chain has)". S-2 item 7 (line 4425, step 7(f))
validates `--replace` values on both kinds; nothing says what a `--replace`
seat does on a room successor (letter, AT88, AT15, AT77, kept or not). Spec
§5d says only that `--replace @<h>` may accompany `--room` for the hot seat
(AT81); it is silent for other seats.

Measured at the WIP head: that run exits 1 with

```
mr: seat @2: this key's fingerprint d07494bc is not seed F's (c022b94b), which seat @2 keeps: export it from seed F's signer, or give `--replace @2`
```

because the room successor keeps seat @2 as N's seed F and the given key is
seed H's. Measured experiment, not committed: treating the `--replace` seats of
a room successor like a carry-over's (their kept letter open so `--word1 @2=H1`
names H, AT88/AT15/AT77 applied to them, no AT89 kept-seat test for them) turns
this row green and leaves `fj1_succ_room_*` green; the card then has seat map
B, C, H and rounds 1 at every seat.

Options (no choice made):
1. A room successor treats a `--replace` seat as replaced (the experiment);
   the plan then needs S-2 item 4/5 and S-3 item 3 reworded for it, and a
   decision on AT77 for such a seat.
2. A room successor ignores `--replace` for letters (the key test refuses this
   row's remedy; the row's pinned command must change: drop `--replace @2` and
   `--word1 @2=H1`, `H2r1` for `F2r1`, `carol=cosigner:F`).
3. A room successor refuses `--replace` of a non-hot seat (a new usage text and
   row).

## State

Branch `build/fold-j1`, WIP commit then this file. Nothing pushed beyond the
branch. Remaining after the two answers: close S (re-run the gate), then steps
6 to 13.
