# JF8-C review r2 fold report

Folds `whole-diff-mr-JF8-C-r2.md` (C=0 I=0 M=2 N=2), persisted at `1aa5aef3`.
Owner ruling "Refuse mixed md1" (ST-B8) in force: nothing built for an md1
whose Fingerprints TLV covers only some seats; the mixed-md1 rows are untouched.

## Shas

Refugium (branch jf8m):
- RED `69490605` (4 rows `jf8_c_r2_*`, `jf8_c_r1.rs` helpers made `pub`)
- GREEN `5617a61e`
- docs `526ec479` (TRACE, errata E58 "Part C: re-check r2 fold", FOLLOWUPS)
- this report: the commit that follows `526ec479`

Toolkit (branch claude/project-thread-o0042a): manual `96ecb74f`.

## Gate and Core

- `mr-gate` on the GREEN code, once: exit 0. fmt 0, nextest **3310 run: 3310
  passed, 31 skipped**, doctest 0, clippy 0, rustdoc 0, vendor 0 (wall 83 s).
  (The first run, before the RED test helper was fixed, had 1 failure: the
  sealed row's own `@I=sc:X` scrape, a test defect, below.)
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): **31 run: 31
  passed, 0 skipped**.
- New rows: 4 run, 4 passed. `make lint` (docs/manual, `MR_BIN` this
  worktree's `target/debug/mr`): exit 0.
- Vectors: `mr vectors --out` + `diff -r` against
  `crates/mr-codec/tests/vectors`: identical. **No snapshot line moved**
  (gate green with no snapshot change), so nothing to classify.
- TRACE counts re-summed by script: 25 phase rows, each row's columns equal
  its Rows, columns equal the Total; JF8 156 -> 160, Total 2,628 -> 2,632 (P
  1,024 -> 1,028); 169 `jf8_` fns, all TRACE names.

## RED evidence (against 1aa5aef3, `69490605`)

4 run, 4 failed, each for its own reason:

| Row | Failure |
|---|---|
| `jf8_c_r2_m1_a_sealed_heir_adds_no_record_to_a_holder_whose_kit_gives_a_value` | seat 0 line: `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS` |
| `jf8_c_r2_m1_a_executor_heir_adds_no_record_to_a_holder_whose_kit_gives_a_value` | the same line, carol `executor:dave` |
| `jf8_c_r2_m1_b_an_executor_heir_triggers_no_leave_keys_out_clause` | the line ends ", leaving `--keys` out when their kit holds no plate and no value," |
| `jf8_c_r2_m2_a_seat_check_placeholder_after_seeds_or_as_the_card_names_the_seat_checks` | "`--seeds` value 4: ... put your seed's words or its ms1 plate, in quotes there" |

A first RED run of the (a) rows failed at `create` (exit 1: `--no-fingerprints`
needs `--accept-typed-letter @0 @1 @2`); the helper was fixed before the RED
commit. The sealed row's alice block also holds a generic
`--seat-check ID:@I=sc:X` form (from the bag sheet lines that follow it), which
the row's `values_of` leaves aside; that was found after RED and fixed in the
GREEN commit's test file (same rows, same assertions).

## Advice followed

Review's M-1 fix direction (leave closed-mode heirs out of `holders`) and M-2
fix direction (seat-check remedy in `--seeds` and the card position, one
source). Its Q-method (follow the printed line literally per holder) is the
rows' method: alice's and bob's lines are followed literally and exit 0.

## Findings -> changes

- **M-1** `kits::unverified_keys`: `.filter(|(r, _)| !card.card_mode(r).is_some_and(|m| m.closed()))`
  on `holders`. Rows (a) sealed, (a) executor:dave (`--no-fingerprints`), (b)
  executor:dave (fingerprinted): no `"THEIR_DEVICE_RECORD"` where alice's kit
  gives a value, no leave-keys-out clause from a closed heir; alice's and bob's
  lines exit 0. A seed held only by closed heirs has no holders and takes the
  form for a kit not known, as before.
- **M-2** `guard::placeholder_text` (the one source) returns the seat-check
  remedy for any value ending `_SEAT_CHECKS`; the `--keys` branch in
  `keys.rs` now just calls it. `--seeds` and the card position already called
  it, so they now give the same text. Row: alice, fingerprinted,
  `creator:A,B,C`, THEIR_KIT_SEAT_CHECKS after `--seeds` and as the card.
  (The row builds argv from the printed line; it does not run `bash -c`:
  the Rust harness has no shell step, and the argument vector is what a shell
  would pass for the quoted words.)
- **N-1** not changed: the clause covers `--keys` only, the run passes with
  and without the record, the base printed the same line, and a second clause
  lengthens every shared line for nothing. FOLLOWUPS ST-C13.
- **N-2** manual `45-mr.md` (`96ecb74f`): the no-`--keys` form is scoped to a
  kit with no mk1 plate and no record to name (on a card with fingerprints, a
  kit holding every seed); closed-mode heirs not counted; the placeholder row
  says the seat-check remedy applies after `--seeds` and in the card
  position too.

Code bans in the added non-test lines: none (checked by grep).
