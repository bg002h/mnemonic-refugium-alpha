# Build fold J slice J1: stop 9 (step K, `fj1_kit_addendum_check_line_names_parent` fails at two later legs)

Written by the implementer after applying the STOP 8 rulings. Head before this
file: `7b044c5c`. Commits: `d6219ef3` (Q2 code and test leg), `7b044c5c` (Q1,
Q3, Q4 tests and the plan note).

Stop rule: STOP 8 recommend, Q2 (d): "If this row fails at a later TRACE leg
(Carol's filled-in run), STOP and quote the output." Plan §6 item 1 (a FAIL a
step does not explain).

## What was measured

- After the Q2 code (`kits.rs`: `seeded` gate, `card.unused` skip) and K.4's
  leg, the row's first loop and K.4's three-note leg PASS (Carol's AP kit holds
  exactly the one check line, `NOFP_LETTER_NOTE`, no `PASSPHRASE_TEST_NOTE`, no
  "your own seat is confirmed only by your device record" line).
- The row's five other rows of STOP 8 now pass: `fj1_kit_upgrade_room_lines`,
  `fj1_kit_at53_runs`, `fj1_add_at5_text`, `fj1_add_at5_hot_shape_runs`,
  `fj1_succ_at4_at5` (5 of 5, `target/gate/Q134.log`).
- Full suite after the Q2 code (`target/gate/Q2-full.log`, before the Q1/Q3/Q4
  test edits): `3931 tests run: 3915 passed, 16 failed, 34 skipped`. The 16 are
  the same set as at STOP 8; none outside the six STOP 8 rows and the ten P rows
  fails, so the Q2 code broke no other test and no snapshot moved
  (`fold-j1-repin-check.py` not re-run yet).
- The Q2 row then fails at two later legs of Carol's AP run, both unreached
  before. Found by letting the first leg fall through (the test file was
  restored; nothing of this is committed).

## Leg 1: Carol's record added to `--keys` (`fj1_kits.rs:324-336`)

TRACE L6372 (plan table, row `fj1_kit_addendum_check_line_names_parent`): "the
first run with her record at m/270028'/1'/2', "<F2r0>", added to `--keys`:
exit 0, and stdout holds a line beginning "seat @2: confirmed by" (the record
fills @2 by its path and seed F agrees, §5c (a))".

Measured: exit 1. The verify report on stdout is complete ("verify: passed"
path: `plate 1 → seat @0 ...`, `record 4 → seat @2`, `seed 1 → seat @2 (agrees
with record 4)`, `seat @2: confirmed by seed 1 (record 4 agrees)`), then stderr:

    mr: record 4: `export` takes mk1 plates as keys, and record 4 is seat @2's key, which seed 1 already fills: drop record 4 (in `member` and `address` a record confirms a seed; `export` needs none)

The text is `Error::RecordSeedFills` (`crates/mr-codec/src/error.rs:1842`), built at
`crates/mr-codec/src/seating.rs:2434` from the `RecordNotAKey` that
`plates::keys_for_card(inputs.keys, verb, ...)` returns; `verb` here is
"export" although the command is `mr verify`. So `verify` refuses a record
that a given seed already fills, with `export`'s wording, where TRACE and §5c
(a) want the record to confirm the seed (exit 0, "seat @2: confirmed by").

Options (no choice made):
1. The codec is changed so `verify` (an addendum chain run) takes the record
   as a confirmer: a non-test mr-codec change, outside the plan and rulings.
2. The test's leg is changed to the codec's behaviour (exit 1 and the text
   above): contradicts TRACE and §5c (a); a printed-text question (the verb
   "export" in a `verify` run) stays open.
3. The leg is dropped from the row and filed as a FOLLOWUP for the spec/TRACE.

## Leg 2: A2P without `--card <AP>` and without G's plate (`fj1_kits.rs:~397-405`)

TRACE: "the same without `--card <AP's strings>` and without G's @3 plate: exit
1, stderr holds "seat @3, letter G: no seed and no plate given" (A2P's shape
uses @3)".

Measured (this leg alone, leg 1 skipped): exit 1, stderr is exactly

    mr: σ_base 3 of card 6db101dd305c17a6 is not the chain's next slot 2: a card of this set using slots 2 … 2 was not given: give every card of this set with `--card`; if you have none more, ask the sender

The chain-gap refusal fires before the seat check, so the quoted TRACE text
never prints.

Options (no choice made):
1. The test asserts the gap refusal (exit 1, the line above): contradicts
   TRACE's text for the leg.
2. The codec reads the seats before the chain gap: a non-test change.
3. The leg is changed to use a fixture where the chain has no gap (for
   example A2P given with AP's `--card` but without G's plate), with TRACE
   corrected: a TRACE/plan change.

## Not done

Steps P, 11, 12, 13 (no PRs opened); the step K gate and its GREEN commit.
Everything else of STOP 8 is applied: Q1, Q3, Q4 and the plan §6 note are in
`7b044c5c`.
