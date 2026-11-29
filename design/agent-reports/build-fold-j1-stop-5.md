# Build fold J slice J1: stop 5 (step V, three rows)

Written by the implementer at step 7 (GREEN V). WIP code is committed
(`WIP GREEN V`); step V is not closed. Step H is closed (`4fd13a1e`, gate
`3931 tests run: 3843 passed, 88 failed, 34 skipped`, `step-ok`; STOP 4 ruling
applied in `843f5b8f`).

## Where V stands

All 16 V edit blocks applied (`plan-edits.py --step V`, 16 edits) and V1 to V8
written. Gate at the WIP head (`target/gate/V.log`): build, fmt, clippy, rustdoc
exit 0; nextest `3931 tests run: 3881 passed, 50 failed, 34 skipped`;

```
rows homed at or before V that fail: ['fj1_decode_report_carried_and_swept', 'fj1_export_at75_and_inactive', 'fj1_read_room_line_handout_stderr']
other failing tests: none
```

The P.6 re-pins are done (see "Applied without asking"); `repin-check: OK`.
The 47 other failures are rows homed at X, K, P. 29 of the 32 V rows (table count) pass.
Each of the three failing rows asserts something the plan's own V text (or the
existing code) contradicts; no code change is needed to see why, and I changed
none.

## Q1: `fj1_read_room_line_handout_stderr` demands AT1 as stderr's FIRST line on runs that pass `--seeds`

Plan lines: row text ("stderr's first line is AT1 exactly", rows table, V) and
TRACE L6238 ("stderr's first line is AT1"); V1/Edit V2 doc for `first_notes`:
"Only the seed prints, which `Report::write` always prints first, come before
them"; V4 step 3: "(stderr, before any other line; `Report::write` prints
notes before warnings, and only seed prints before notes)". The test's four
verbs (`four_verbs`) give `member`, `address` and `export` `--seeds` (three
seeds).

Measured (probe, reverted): stderr lines of the three seeded verbs begin
`seed 1 read as English: ...`, `seed 2 ...`, `seed 3 ...`, then AT1 (index 3);
`current` (no seeds) has AT1 at index 0. The test fails at `member` with
`left: Some("seed 1 read as English: ...")`, `right: Some(AT1)`. AT1 is
before every other line but the seed prints, as V1 says; the assertion is
`stderr_lines(&o).first()`. Same shape as STOP 4.

Options (no choice made):
1. The row compares the first line other than "seed N read as ..." lines (a
   test change, as STOP 4's `stderr_is_but_seed_prints` is; the plan's row
   text says "first line, but for the seed prints").
2. `Report::write` prints the notes passed to `first_notes` before the seed
   prints (a change to every verb's stderr order; outside J1).
3. The row's `member`, `address` and `export` runs drop `--seeds` (they
   cannot: they need keys; `--keys` plates would replace them, a fixture
   change to the row and the plan's "Decided" cell).

## Q2: `fj1_decode_report_carried_and_swept` counts a second `shape 2 ` line that `decode` has always printed

Plan lines: TRACE L6245 (`mr decode SA --card N`: "... and 'shape 2 (id
<idSA2>): its chain card was not given', no other line for shape 2");
rows table V. The test counts stdout lines starting `shape 2 ` and wants 1.

Measured (probe, reverted): `decode SA --card N` stdout holds both
`shape 2 (id 7bf08123): its chain card was not given` (AT9 text, V2 step 4)
and, further down, `shape 2 (id 7bf08123)` (the per-shape block heading
`decode` prints for every shape, plan D9 (c); `decode.rs`, `shape.label()`;
present before J1 on every multi-shape card). The test fails
`left: 2, right: 1` with `["shape 2 (id 7bf08123): its chain card was not
given", "shape 2 (id 7bf08123)"]`. V2 prints the heading as before ("Then
today's lines from `network:` on, unchanged").

Options (no choice made):
1. The row counts lines starting `shape 2 (id <id>): ` (with the colon), i.e.
   report lines, and wants 1 (the heading has no colon).
2. The row excludes the exact line `shape 2 (id <id>)` and wants 1 other.
3. `decode` drops the heading for a shape the report names (a change to
   `decode`'s printed text: not J1's).

## Q3: `fj1_export_at75_and_inactive` asserts `importdescriptors` calls on runs that print none

Plan lines: TRACE L6270 ("every `importdescriptors` entry of both runs has
`\"active\": false`"); rows table V ("`importdescriptors` entry" = every
`"active":` in the run's stdout is `"active": false`). The test runs `export
S --card N ...` and `export N ...` without `--history`, then `assert!(!
calls(&text, "importdescriptors").is_empty())`.

Measured: `importdescriptors` is printed only by `history_calls`
(`export.rs:3717`, run under `--history`); a plain `export` prints
`scantxoutset` calls only, so the test's `!calls.is_empty()` fails at
`fj1_read.rs:1505` with no AT75 or AT13 assertion in doubt (those lines pass
before it). `m12_export_bundle.rs:554` reaches `importdescriptors` with
`--history`.

Options (no choice made):
1. Both runs of the row get `--history` (a test change; AT13/AT75 print for it,
   the "before the first call" and "right after AT13" asserts stay as they are).
2. The loop keeps its entries check but the `!calls.is_empty()` assert goes
   (vacuous for a run with no import: the row text then says "if any").
3. A third run with `--history` is added for the inactive check, the two runs
   keep their AT75 asserts without the calls loop.

## Applied without asking (V so far)

- `common.rs` `read_chain_cards`: when `--card` is given every card read
  failure is prefixed "card <n>: " (positional = card 1), as `export`
  does; with no `--card` the positional card's refusal is unprefixed, as today.
- Plan V prose names `chain::report(&ch, &cards, i)` and `Chain::report`
  lines; step C's real API is `chain::report(&cards, i) -> Option<Report>`
  (`lines`, `carried`); `decode` prints `lines`, `export` builds
  `export_carried` from `carried` (`holder` is the older card's digest).
- `decode_link_addendum` takes `u16` slots and `&[u8]` seats; the `u8`/`u32`
  header values are cast.
- `common::chain_handout_steps` shares V4 steps 3 and 4 (AT1/AT2, AT6, AT3)
  between `member` and `address`. AT3 refuses when (`link` is `Some` or
  `--kits-updated` is given) and `--kits-updated` is not this card's digest.
- Rustdoc: `<n>` in the `read_chain_cards` doc is written `\<n\>` (the plan's
  doc comment fails `-D warnings`).
- P.6 re-pins by hand (no snapshot changed; listed in `target/gate/repins.txt`):
  `b1_items` `compromised()` helper asserts AT1 first on stderr and strips it
  (4 rows: later_shape_hot_seat, later_shape_letters, row_paths_braces,
  shape_without_hot_seat); `fi4_shapes::
  fi_verify_one_shape_card_output_byte_unchanged` gains AT1 after
  `card digest:`. `repin-check: OK`.

## State

Branch `build/fold-j1`, WIP commit then this file. Remaining after the
answers: fix the three rows, close V (re-run the gate), then steps 8 to 13.
