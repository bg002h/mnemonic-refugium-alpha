# Build fold J slice J1: stop 4 (step H, two rows)

Written by the implementer at step 6 (GREEN H). WIP code is committed
(`WIP GREEN H`); step H is not closed. Step S is closed (`521d35a5`, gate
`3931 tests run: 3821 passed, 110 failed, 34 skipped`, `step-ok`), with the
STOP 2 and STOP 3 rulings applied in `d598bed1`.

## Where H stands

Gate at the WIP head (`target/gate/H.log`): build, fmt, clippy, rustdoc exit 0;
nextest `3931 tests run: 3841 passed, 90 failed, 34 skipped`;

```
rows homed at or before H that fail: ['fj1_hot_at17_new_child_seated_parent', 'fj1_hot_at80_seatless_no_free_letter']
other failing tests: none
step-FAIL
```

21 of the 23 `fj1_hot_*` rows pass. The other 88 failures are rows homed after
H (V, X, K, P). No test outside the rows homed later fails.

## Question: two rows demand "stderr exactly the one `mr:` line" on a run that reads `--seeds`

Plan lines: row cell 5277 (`fj1_hot_at80_seatless_no_free_letter`): STOP 3 leg,
"the same command with `--hot-child E:24 --seeds words('E', NO_SEAT)` added,
stdin the device name: the same exact stderr", the stderr being "exactly the
one `mr:` line `at17_first(NoLetterFor::HotChild, ..)`". Row cell 5278
(`fj1_hot_at17_new_child_seated_parent`): "Run 2: run 1 + `--hot-child B:24
--seeds words('B', 0)`, stdin the device name: the same stderr exactly (not a
child search refusal)". Both rows' tests use `stderr_is(&o, &[want])`
(`fj1_common/mod.rs:1131`), which compares every stderr line.

Measured (`target/gate/H-probe6.log`; the refusal itself is right in both: exit
1 and the AT17 text, step 9 item 4b, before keys):

```
seed 1 read as English: bicycle space sample core travel parrot iron fat response wealth consider dentist into boss term sugar once ripple cost record fence boost kiss snow
mr: no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N and O, retired seats included; ...
```

Every run that is given `--seeds` words prints "seed N read as <language>:
<words>" first on stderr, on a refusal as on success (`Report::write`,
`common.rs:750`: seed prints, notes, warnings; `seedrun::read` at step 8 takes
the prints, `seat.rs:343`). Step 9 needs the seeds' letters (`free`, plan H4
item 4b), so the read cannot follow it. The first run of each row (no
`--seeds`) passes exactly. No plan line says the "read as" line is left out of
"exactly".

Options (no choice made):
1. The two rows' second legs compare stderr without the "seed N read as ..."
   lines (a test change: a `stderr_is` variant that drops lines beginning
   "seed " and containing " read as "; the plan would be amended to say
   "exactly, but for the seed print").
2. A refusal drops the seed prints (a change to `Report::write` or to how
   `main` prints a failed run: it changes every verb's stderr on a refusal,
   and is outside J1).
3. Row text changed to give the second leg `has_line` and `lacks` in place of
   "exactly" (a plan change to both cells).

## Applied without asking

Code (mr-codec / mr-cli):
- `mr-codec/src/history.rs` `HistoryCard::from_card`: the hot-seat test runs on
  the shape that holds the hot seat, at the seat's own `@j` there (was: shape
  0's walk at the card seat). Without it every row that reads HN (hot seat in
  shape 1) failed "set <id>'s seat @2 ... fails the hot-seat test (rule 1)".
- `mr-cli/src/create/hotrun.rs` `own_card_questions` skips a card with
  `owner_own` set; plan H3 says "with `owner_own` set, `own_card_questions`
  asks nothing for it", and the loop did not read the flag.
- Plan H1 to H11 edits (`plan-edits.py --step H`, 9 applied), H3's
  `chain_givens` parameter and `resolve_id` generic, H5's routing, H5b's
  `chain_taken` and `TakenBy::Card`, H6's `at77_hot_line`, H7's `hot_child`
  argument of `later_kits`.

Test fixtures (each matches the plan or TRACE text, not the test it replaces):
- `fj1_common::grow_chain`: each addendum's roles list the letters of its own
  and the earlier addenda only (it passed the full list to the first addendum,
  which refuses a role that lists a seed no seat of its card uses).
- `fj1_hot_carry_over_kept_hot_key`: `--keys @0=B0r0` (the plan cell says B0r0;
  the test had B0r1, the kept seat's key at the wrong round).
- `fj1_hot_kit_sheet_new_kit_part`: the own-plate line is "kit erin: child ..."
  (TRACE L21094 and kits.rs say `kit erin:`; the test said `kit erin, `); seat
  @1's plate for the "run what you print" leg comes from `hne(&hn)` (HN's kits
  hold no mk1 plate of seat @1; HNE's eve does, same card).

## State

Branch `build/fold-j1`, WIP commit then this file. Remaining after the answer:
close H (re-run the gate), then steps 7 to 13.
