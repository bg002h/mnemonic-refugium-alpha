# S4 report: mr-batch-2 items 6, 7, 9, 10 (test section)

Branch `sec/b2-s4` (local) on `b37ba612`: `b8cc4b8d` s4: tests,
`a9e81251` s4: TRACE and lint lists, then this report. 7 rows written
(6 in `crates/mr-cli/tests/p13s_items.rs`, block `section S4`; 1 in
`crates/mr-codec/tests/b2_row_paths.rs`), 3 existing tests changed, 2
named tests read and kept. 0 STOPs, 0 candidate B2-PLAN-OPENs. r3 I-3 (c)
measured as stated.

Fixtures (prefix `s4_`): `s4_seed` (BIP-39 vectors P ff×32, A 00×32,
H 7f×32), `s4_md1` (U and W, built by `fh_items::md_encode_in_process`
from TRACE's `md encode` command; U 5 strings, W 6, as probe c measured),
`s4_u_stub` (asserts 496ab8f2), `s4_base` (U's base `upgrade`),
`s4_stray_record` (UX's key), `s4_set_id`, `s4_line`, `s4_span`,
`S4_UX_LINE`. Made `pub(crate)` and used: `b1_items`' `hot_card` and
`compromised` (TRACE **File**), and `jf_items`' `THREE_OF_FIVE_HEIRS`
(one constant, used rather than copied; outside the brief's list, so
named here).

## (a) Rows and changed tests

D = `53b68195` src, C = `e005fd1a` src. Mutations are on C's src, each
applied alone, the 10 rows and changed tests run, then reverted.

| row | file | new/changed | (R)/(P) | RED at D (first failing assertion) | mutation | runs lint verdict |
|---|---|---|---|---|---|---|
| `p13s_help_md_network` | p13s_items.rs | new | (R) | p13s_items.rs:155, the help lacks the gloss "NETWORK `mainnet`, … (md's names: md refuses `mr`'s `main`)" after the `md encode` span | S4.M1 | runs a printed command (owed line dropped) |
| `p13s_upgrade_zero_key_text` | p13s_items.rs | new | (P) | p13s_items.rs:212 `assert_eq!`: left is today's "KEY its mk1 plate or the record its signer exports at m/48'/1'/2'/2', written `[00000000/…]XPUB` …" | S4.M2 | runs nothing printed (allowlisted) |
| `p13s_upgrade_zero_key_runs` | p13s_items.rs | new | (P) | `s4_span` panics: no "`--origin-fingerprint …" span in today's refusal | S4.M2 | runs nothing printed (allowlisted) |
| `p13s_upgrade_witness_wrong_key_text` | p13s_items.rs | new | (P) | p13s_items.rs:265 `assert_eq!`: today's line goes from "@2=record 1; " straight to "`upgrade` works only …" | S4.M3, S4.M4, S4.M5 | listed "not printed" (see (c)) |
| `p13s_upgrade_witness_right_key_runs` | p13s_items.rs | new | (P) | `s4_span` panics: no "`--keys…" span in today's witness refusal | S4.M4, S4.M6 | runs nothing printed (allowlisted) |
| `p13s_row_paths_literal_one` | p13s_items.rs | new | not printed | p13s_items.rs:355 `assert_eq!`: left "path 1: 2 of {B, D, (nobody)}" | S4.M7 | not printed (listed by the spec) |
| `p13s_row_path_words` | b2_row_paths.rs | new | not printed | b2_row_paths.rs:56: left ["2 of {B}", "(D) and B", "B", "nobody", "D alone", "2 of {B, D, (nobody)}"] | S4.M7 | not printed (listed by the spec) |
| `jf8_e_pr69_3_has_no_key_names_the_zero_record_and_followed_issues` | jf8_e_pr69.rs | changed | — | jf8_e_pr69.rs:485 `has`: missing the new "has no key" line | S4.M2 | not a runs row |
| `jf16_upgrade_unsearched_seatings_said` | jf_items.rs | changed | — | jf_items.rs:2534 `has`: the `W::Auto` run lacks "check that `--keys` holds this wallet's keys …; if it does, …" | S4.M4 | not a runs row |
| `jf16_upgrade_unsearched_bindings_hint_gated` | jf_items.rs | changed | — | jf_items.rs:2591 `has`: the `W::Auto` run lacks "… (more than 6 seats): check that `--keys` holds this wallet's keys (…) and its `@i=` bindings; if they are right, " | S4.M5 | not a runs row |
| `m13b_upgrade_unspecified_origin_refused` | m13b_upgrade_core.rs | read, unchanged | — | passes at D and C (by design) | — | — |
| `m13b_upgrade_witness_seating_refused` | m13b_upgrade_seating.rs | read, unchanged | — | passes at D and C (by design) | — | — |

The two kept tests do not pin the old remedy in a case item 9 changes.
`m13b_upgrade_unspecified_origin_refused` is refused on the origin path
before any witness check. `m13b_upgrade_witness_seating_refused`'s witness
fits a permutation (witnessed seating "@0=record 2 @1=record 1"). That is
`check_witness`' `(Some(_), _)` arm, and the spec leaves it unchanged
("when no permutation of the keys fits the witness").

Mutations (all measured; each row it kills FAILs, every other row PASSes):
- S4.M1: `crates/mr-codec/src/error.rs:85`: ``md refuses `mr`'s `main`),`` -> ``md refuses `main`),``. Kills `p13s_help_md_network`.
- S4.M2: `crates/mr-codec/src/app/create/uprun.rs:209`: `` `--origin-fingerprint 00000000` `` -> `` `--origin-fingerprint FP` ``. Kills `p13s_upgrade_zero_key_text`, `p13s_upgrade_zero_key_runs`, `jf8_e_pr69_3_has_no_key_names_the_zero_record_and_followed_issues`.
- S4.M3: `crates/mr-codec/src/upgrade.rs:904`: `.any(|l| l.starts_with("record ") || l.starts_with("plate "));` -> `.any(|l| l.starts_with("record "));`. Kills `p13s_upgrade_witness_wrong_key_text` (its plate leg).
- S4.M4: `crates/mr-codec/src/upgrade.rs:930`: `(None, _) if (searched || !bindings) && from_keys => {` -> `… && false => {`. Kills `p13s_upgrade_witness_wrong_key_text`, `p13s_upgrade_witness_right_key_runs`, `jf16_upgrade_unsearched_seatings_said`.
- S4.M5: `crates/mr-codec/src/upgrade.rs:934`: `(None, _) if from_keys => format!(` -> `(None, _) if false => format!(`. Kills `p13s_upgrade_witness_wrong_key_text` (unsearched leg), `jf16_upgrade_unsearched_bindings_hint_gated`.
- S4.M6: `crates/mr-codec/src/upgrade.rs:904`: `.any(|l| l.starts_with("record ") || l.starts_with("plate "));` -> `.any(|_| true);`. Kills `p13s_upgrade_witness_right_key_runs` (its fully keyed leg, the disagreeing leg).
- S4.M7: `crates/mr-codec/src/handout.rs:1469` (in `literal_simplify`): `k: k - m,` -> `k,`. Kills `p13s_row_paths_literal_one`, `p13s_row_path_words`.

r3 I-3 (c): `fi_every_printed_pointer_names_a_section` passes at C.
With `upgrade.rs:907` `crate::error::SEAT_KEY_POINTER` replaced by the
literal `"see \"If a seat's key is in doubt\" in `mr --help`"`, it FAILs at
`crates/mr-cli/tests/fi10_pointer.rs:487`: ``assertion `left == right`
failed: `procedure_pointer` and `SEAT_KEY_POINTER` only``, left 3, right
2. `p13s_upgrade_witness_wrong_key_text` still passes under that
mutation, because the text is the same. Reverted.

## (b) STOPs

None. At C every program text equals the spec's. The six hand-built
Counts of `p13s_row_path_words` give TRACE's six derived values.

## (c) TRACE cell changes

- `jf8_e_pr69_3_has_no_key_names_the_zero_record_and_followed_issues`
  (the stranded quote): Line `L19655-19656` -> `L29153-29156`. Quote ->
  "or the record [00000000/\<path\>]XPUB, XPUB the xpub its signer exports
  at \<m/path\> or its mk1 plate carries, written with 00000000 in place of
  its fingerprint, as the md1 declares". The Rule gains "re-quoted by
  mr-batch-2 item (7)" and "the plate minted with `--origin-fingerprint
  00000000` and". Its entry in `scripts/trace-quote-allowlist.txt` is
  dropped. Why: item 7 rewrote the quoted text.
- `p13s_upgrade_witness_wrong_key_text`, Rule: after "(today: … `upgrade`
  works only …\")", added "; the same with `--keys \"@2=<the plate of H
  with passphrase stray, minted with --origin-fingerprint 00000000 and U's
  stub>\"`: the same line with \"@2=plate 1\" in place of \"@2=record 1\"
  (the label's other prefix)". Why (rule 8): the rule names two inputs,
  labels that begin "record " and labels that begin "plate ", and no row
  had the plate leg. Measured; S4.M3 kills only this leg.
- `p13s_upgrade_witness_right_key_runs`, Rule: "(`m13b_upgrade_seating.rs`'
  fully keyed rows) keeps today's remedy" -> "(`m13b_common`'s owner-heir
  md1 fully keyed, another wallet's `--witness-descriptor`; labels \"the
  md1 card's xpub\") keeps today's remedy, \"…; `upgrade` works only when
  the funded seating is the one the rule gives: …\"". Why: that file has no
  fully keyed witness-mismatch row, so the test builds the leg itself
  (measured: exit 1, today's remedy).
- `scripts/trace-runs-rows.txt`: added `["p13s_upgrade_witness_wrong_key_text",
  "not printed"]`, and its comment now says why. Why: the advisory check
  flags the row by its test, because the U/W fixture writes an `md encode`
  literal for the in-process model. The row's remedy is advice with no
  command, which is the spec's own classing. Without this line the runs
  check fails with UNLISTED.
- `scripts/trace-runs-allowlist.txt`: dropped the four owed lines. In
  their place: `["p13s_upgrade_zero_key_text", "runs nothing printed"]`,
  `["p13s_upgrade_zero_key_runs", "runs nothing printed"]` and
  `["p13s_upgrade_witness_right_key_runs", "runs nothing printed"]`, all
  (P). `p13s_help_md_network` (R) is judged a run. Note: the runs check
  first judged the two (P) `_runs` rows as runs. That came from its known
  limit "a verb typed in a function that also runs a command": `s4_base`
  typed `upgrade` and reached `md_encode_in_process`. I passed U and W into
  `s4_base` so that it runs nothing, and the check now judges these rows
  as their class says.

## (d) Added rows

None. The plate leg went into the existing row (see (c)).

## (e) Candidate B2-PLAN-OPENs

None.

## (f) FOLLOWUPS deferred minors naming my rows or texts

- `mr-batch-2-spec-r1-deferred-minors` M-1 ("Build impact (6) … 'five
  changed lines' is wrong"): built with row `p13s_help_md_network`, plus
  `fh_1_help_prints_the_procedure_word_for_word` unedited. GREEN U's
  `error.rs` turns 2 old lines into 4 new ones, copied from the spec's
  block. The row reads the gloss off `mr --help`.
- No other r1, r2 or r3 deferred minor names an S4 row or text.

## (g) Commands and results

Environment as in common.md (toolchain 1.85.0, `CARGO_TARGET_DIR=/scratch/cache/batch2-sec-4-target`,
`MR_REQUIRE_TOOLS=1`, md at `/scratch/cache/ci-tools/bin/md`). Outputs are in
`/scratch/cache/batch2-sec-4-gate/`.

- At C (`c-final.txt`): `cargo nextest run --locked -p mr-cli -p mr-codec
  --no-fail-fast -E 'test(/(^|::)(<7 rows>|<3 changed>|m13b_upgrade_unspecified_origin_refused|m13b_upgrade_witness_seating_refused|fi_every_printed_pointer_names_a_section|b1_address_compromised_row_paths_braces|b1_address_compromised_later_shape_letters)$/)'`
  -> `15 tests run: 15 passed, 4330 skipped`.
- At D (`d-final.txt`, after `git checkout 53b68195 -- crates/mr-codec/src
  crates/mr-cli/src`; then `git checkout HEAD -- …`, and `git status
  --short crates/*/src` printed nothing): `15 tests run: 5 passed, 10
  failed`. The 10 failures are the 7 rows and the 3 changed tests. The 5
  passes are the 2 kept m13b tests, `fi_every_printed_pointer_names_a_section`
  and the two b1 row-paths controls.
- Mutations: `mut-M1.txt` … `mut-M7.txt`, `mut-I3c.txt` (results in (a)).
- `python3 -I scripts/trace-runs-check.py` -> exit 0: `796 printed-command
  rows (listed "printed"): 167 run a printed command, 603 run nothing
  printed, 26 name a test not found; 629 misses: 0 new, 629 allowlisted; 0
  stale allowlist entries; 33 rows listed "not printed"; 0 stale rows
  entries; advisory check: 820 rows flagged (…), 0 not listed; 0 unparsed`.
  The 26 not-found rows are the other sections' owed lines.
- `python3 -I scripts/trace-quote-check.py` -> `4254 rows with a Quote
  column: 3631 quote spec text, 623 cite none; 190 rows with a quote the
  spec does not hold (192 pieces: 0 new, 192 allowlisted); 0 stale
  allowlist entries; 0 unparsed`.
- `cargo fmt --check` exit 0. `cargo clippy --locked --all-targets -- -D
  warnings` exit 0.
