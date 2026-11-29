# Build fold J slice J1: stop 8 (step K, six rows fail on test/plan conflicts)

Written by the implementer at step 9 (GREEN K). Step K's code is written and
committed as a WIP (this commit's parent); the re-anchor of K1 and K2 (STOP 7,
option 1) is `ddcd465f`. Gate at the WIP, measured:

- `cargo build --locked --all-targets` exit 0; `cargo fmt --check` exit 0;
  `cargo clippy --locked --all-targets -D warnings` exit 0 (1.85.0).
- `cargo nextest run --locked --no-fail-fast` (`target/gate/K.log`): `3931
  tests run: 3915 passed, 16 failed, 34 skipped`.
- Re-pin (P.6) run: 12 snapshot files plus `verify_oh_seeds.snap`;
  `fold-j1-repin-check.py 4fc748a6` prints `repin-check: OK`; each create
  snapshot gains exactly AT1/AT2 +1, AT53 +1, AT54 +1 (the slot line is step
  P's).
- The 16 failures: 10 are P rows (`fj1_proc::*` 9, `fj1_guard::
  fj1_first_card_outputs_gain_only_j1_lines`), as expected. The other 6 are
  homed at or before K and fail; the plan's step-ok script prints `step-FAIL`.
  Each is a conflict between the committed RED test and the plan or the
  codec's behaviour. No printed text was changed to make any of them pass.

Plan lines: step 9 "What to build" K.1-K.5, the rows table (plan lines
7100-7120 at `ddcd465f`), "Step 9's run" ("a failure that this step's text
does not explain: stop and ask"); TRACE rows named below.

## Q1. `fj1_kit_upgrade_room_lines` expects AT53 in a sealed heir's kit

The test (`crates/mr-cli/tests/fj1_kits.rs:~545-570`) loops over UK's kits
`alice`, `bob`, `carol` and requires each to hold AT1 (4 slots), an AT53 line
(`at53(net(), false)` or a note starting "When a newer card"), and AT54. UK's
roles are N_ROLES (`bob=heir:C`, no `--heir-card`, so sealed). K.2 item 2:
AT53 "unless the kit is closed (a sealed or executor-mode heir's)", and the
summary after it: "a sealed or executor-mode heir AT1/AT2, AT54". The passing
row `fj1_kit_room_line_at53_at54` pins the same for N's bob (AT1, AT54, no
AT53). Failure: `kit bob: AT53` (`fj1_kits.rs:567`). The plan's table and
code for this row (plan lines ~7123, 7150-7190) name only kit `alice` and use
`Up`, not `uk()`; the committed test is not that text.

Options (no choice made):
1. The test's loop skips `bob` for the AT53 assertion (AT1 and AT54 still
   asserted), per K.2.
2. The test is replaced by the plan's own code for this row (kit `alice` of
   `Up::new(OH)` with `--room 4`, and the same `Up` without `--room`).
3. K.2 changes so a sealed heir's kit carries AT53 (contradicts the spec
   summary above and the passing row; a printed-text change).

## Q2. `fj1_kit_addendum_check_line_names_parent` expects Carol's AP kit to hold the check line

The test loops `["carol", "dan"]` and requires each kit's "your check: `mr
verify" lines to equal exactly `[addendum_check_line(net(), false)]`
(`fj1_kits.rs:~242-253`); it then reads Carol's line with `note_with(&ap,
"carol", ...)`. Measured: Dan's AP kit holds exactly that line (passes);
Carol's holds none (`left: []`). Cause: the check line is printed inside `if
!card.fingerprints && holds_seed && matches!(r.role, Cosigner | Heir)` and
`holds_seed` is "some `Ms1Plate::Seed` in the kit". AP's command (`a_args`)
has no `--seeds`; only `--word1 @3=<G>`, so only Dan (letter G, the new seat
@3) holds a plate. Carol (`cosigner:F`, seat @2, unused by AP's shape
`wsh(multi(2,@0,@3))`) holds no plate, so no check line, before and after K3.
K.3 says "unchanged condition, `own` non-empty, kit not closed". Her AP kit
notes were printed in full and hold the new-card lines (AT1/AT2, AT53, AT54)
and no seed plate.

Options (no choice made):
1. The test checks Dan's kit only (and Carol's has no check line), then runs
   the check with Dan's values.
2. The fixture changes so Carol holds a seed plate in AP (e.g. `--seeds` F's
   words in `a_args`), which changes A, AP, A2 and every row built on them.
3. The condition changes so a co-signer without a plate gets the line (a
   printed-text/behaviour change to today's rule; not K.3).

## Q3. `fj1_kit_at53_runs` asserts the refusal quotes the changed value

`fj1_kits.rs:~196-205`: after changing one hex digit of Carol's value `i` the
run must exit 1 and `holds(&err(&o), &bad)`, where `bad` is the whole changed
value. Measured (i = 0): exit 1 as required, and stderr is (from
`mr-codec/src/seating.rs:2069`) "mr: seat @0: this run's keys give sc:...65c5,
not `--seat-check` value 1: the key half matches, ..."; it names the position
(value 1) and the correct value (...65c5), not the changed one (...65c0). The
plan's table says "so the refusal names position 1: stderr holds "not
`--seat-check` value 1"". TRACE says "exit 1, today's refusal naming that
value" (ambiguous: position or text).

Options (no choice made):
1. The test asserts "not `--seat-check` value {i+1}" (the plan table's text).
2. The refusal prints the given value (a printed-text change to
   `seating.rs`, a non-test mr-codec change).

## Q4. Three earlier rows collect AT5 lines with `contains` and now also see the kit copies

K.2 item 3 (and `fj1_kit_cosigner_at5`, which passes) puts each AT5 line also
in a co-signer's kit notes, printed with the notes' four-space indent. Rows
`fj1_add_at5_text` (S), `fj1_add_at5_hot_shape_runs` (X) and
`fj1_succ_at4_at5` (S) were passing at X (`66b7037b`) and now fail: they call
`fj1_common::lines_with(&made, "to sign for shape...")`
(`fj1_common/mod.rs:1434`, `l.contains(needle)`), so the result now holds the
create-stdout AT5 lines and the kit-note copies (`fj1_add.rs:821, 858, 959,
967, 971`; `fj1_succ.rs:1235`): e.g. `fj1_add_at5_text` gets the two A lines
plus Dan's copy first, indented; `fj1_add_at5_hot_shape_runs` gets 3 lines for
shape 1 where it wants 2. The plan row for `fj1_kit_cosigner_at5` speaks of
"the stdout lines of A's run that start "to sign for shape "" (start, not
contain).

Options (no choice made):
1. `lines_with` (or only these calls) keeps lines that start with the needle
   (no indent), so only the unindented create lines match.
2. The three rows' calls are changed to a new helper for unindented lines.
3. K.2 item 3 is dropped or restricted (changes printed output; contradicts
   `fj1_kit_cosigner_at5`).

## Decisions made while writing K (for the lead to confirm)

- `RemintInputs { .., chain: None }` was added to the one literal in
  `create.rs` `remint_inputs` (compile error otherwise; mechanical).
- `remint_chain`'s `replace` is parsed from `a.replace` (all `--replace`
  seats given, ascending, `typed_j`), not from `ChainRun.changed`: `ChainRun`
  has no field for them and `changed` is every seat on a room successor. It
  differs from the filtered set only when a room successor is given a
  `--replace` seat it drops; the note then names that seat too (the card
  re-minted is the same either way).
- `remint_chain`'s `letter_seats` and `unused` follow K.5 item 1's docs
  (`kept_letters[i].is_none()` minus the hot seat; addendum only,
  `kept_letters[i].is_some() && !used`).
- `#[allow(dead_code)] // step K's binding` on `chainrun::chain_cards` was
  left in place (harmless; the plan says nothing about it).
- Not done, because of this stop: steps P, 11, 12, 13 (no PRs opened).
