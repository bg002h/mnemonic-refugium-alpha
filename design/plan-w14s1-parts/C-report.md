# W-14 stage 1 plan, section C report: printed `mr child --check` names `--letters`

Branch `sec/w14s1-c` on `af5fc21b`. Commits: `adf0081b` (tests), `0ea33c76`
(TRACE and lint lists), and this report. Counts: 11 rows new, 8 rewritten,
0 deleted, 0 added. STOPs: 0.

## (a) Rows

Mutations (each applied alone, the 19 rows run, then reverted with `git
checkout`; logs in `/scratch/cache/w14s1-sec-c-gate/mut-<X>.txt`):

- **A** `crates/mr-codec/src/error.rs:682`: `` `mr child --check --network {net} --letters {letters} MR1_CARD` `` -> `` `mr child --check --network {net} MR1_CARD` `` (T8)
- **B** `crates/mr-codec/src/error.rs:780`: the same change in the rehearsal line
- **C** `crates/mr-codec/src/error.rs:411`: `` `mr child --network {network} --letters {letter}` `` -> `` `mr child --network {network}` ``
- **D** `crates/mr-codec/src/chain_text.rs:1385`: `v.sort_unstable();` -> `v.reverse();` (`letters_csv`)
- **E** `crates/mr-codec/src/root_procedures.in:141`: `LETTERS as at step 2,` -> `LETTERS as at step 1,`
- **F** `root_procedures.in:165`: ``the `--letters` of the root's T8 line there,`` -> `the letters of the root's T8 line there,`
- **G** `root_procedures.in:269`: `(LETTERS as in "The first` -> `(LETTERS as at "The first`
- **H** `root_procedures.in:575`: `To tell the plates apart, run` -> `To tell plates apart, run`
- **I** `root_procedures.in:572`: ``prints the words of `--letters` alone)`` -> ``… only)``
- **J** `root_procedures.in:634`: ``(`--root-letters …` and`` -> ``(`--root-letters` and``
- **K** `root_procedures.in:754`: `kit notes' rehearsal line gives for root N,` -> `notes' rehearsal line gives for root N,`
- **L** `crates/mr-codec/src/error.rs:846`: `` `{} --grown none` `` -> `` `{}` `` (the later-card line)

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| w14s1_t8_line_names_letters | w14s1_cli.rs | new | A (also D) | runs |
| w14s1_t8_letters_rule | w14s1_cli.rs | new | D (also A) | runs |
| w14s1_root_rehearsal_line_names_letters | w14s1_cli.rs | new | B (also D) | runs |
| w14s1_has_no_key_root_tail_letters | w14s1_cli.rs | new | C | runs |
| w14s1_proc_first_sitting_step_3 | w14s1_cli.rs | new | E | runs |
| w14s1_proc_first_sitting_step_7 | w14s1_cli.rs | new | F (also A) | runs |
| w14s1_proc_refuses_root_step_2_2 | w14s1_cli.rs | new | G | runs |
| w14s1_proc_restoring_two_root_plates | w14s1_cli.rs | new | H (also B, D) | runs |
| w14s1_proc_restoring_own_letters_only | w14s1_cli.rs | new | I | runs |
| w14s1_proc_restoring_later_cards | w14s1_cli.rs | new | J (also L, D) | allowlisted "runs nothing printed" (P) |
| w14s1_proc_rehearsing_root_step_1 | w14s1_cli.rs | new | K (also B) | runs |
| fi_create_root_has_no_key_tail | fi6_create_root.rs | rewritten | C | runs (line dropped) |
| fi_kits_root_rehearsal_line | fi7_kits.rs | rewritten | B | runs (line dropped) |
| fi_kits_creator_notes_t8_destroy_history_off_wipe_lines | fi7_kits.rs | rewritten | A | runs (line dropped) |
| fi_kits_later_card_line | fi7_kits.rs | rewritten | L | not listed (unchanged) |
| fi_kits_named_lines_identical_with_and_without_passphrase | fi7_kits.rs | rewritten | B | runs (line dropped) |
| fi_checklist_t8_line | fi8_checklist.rs | rewritten | A | runs (line dropped) |
| fi_checklist_t8_root_plate_as_ms1_and_words | fi8_checklist.rs | rewritten | A | runs |
| fi_checklist_remake_after_t20_failure_same_strings | fi8_checklist.rs | rewritten | A | runs |

On the base `af5fc21b`, the last two passed as they were. The rewrites
now pin T8 equal to the spec's `--letters B,D` text, and the args of the
printed command, so text A fails them (measured). The other six failed
already on the base, before the rewrite.

`fi7_kits` helpers `t8_line`, `root_rehearsal` and `later_card_line` take
the new parameters. Four were added: `printed_child`, `root_plate_of`,
`printed_note`/`t8_note`/`rehearsal_note` and `run_check`. `index_of` is
untouched. `fi8_checklist::t8` takes `letters`.

## (b) STOPs

None. Every pinned text is the spec's, and the program prints it.

## (c) TRACE row-text changes

- `fi_create_root_has_no_key_tail` (Rule): the tail now names `mr child
  --network <net> --letters D`, and the cell adds the run (no card): exit
  0, D's words only. Why: stage 1's text, and the dropped runs entry.
- `fi_kits_root_rehearsal_line` (Line L27186, Quote, Rule): the quote now
  reads "`mr child --check --network <net> --letters <letters> MR1_CARD`".
  The Rule gives the letters per root and the run (exit 0). Why: stranded
  quote, and the dropped runs entry.
- `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines` (Rule): T8 per
  root "with that root's `--letters`", plus its run. Why: as above.
- `fi_kits_later_card_line` (Rule): it ends with stage 1's "this set has 1
  root: … `--root-letters B,D --grown none`, and `mr lost-or-stolen` …"
  form. "as printed" is written as "…" so the runs lint's advisory check
  does not list the row as printed. The cell says its flags are run by
  `w14s1_later_card_line_root_run`. Why: stage 1's text; that run is
  section L's row.
- `fi_kits_named_lines_identical_with_and_without_passphrase` (Rule): the
  rehearsal line with `--letters B,D`, plus a run on each card, the root
  typed with that run's passphrase. Why: the dropped runs entry.
- `fi_checklist_t8_line` (Line L27344, Quote, Rule): the quote now holds
  `--letters <letters>`. The Rule gives each fixture's letters and the run.
  Why: stranded quote, and the dropped runs entry.
- `fi_checklist_t8_root_plate_as_ms1_and_words` (Line L27346, Quote, Rule):
  the quote now reads "every letter of `--letters` matches its seat". The
  Rule adds `--letters B,D` and "letter B/D: matched". Why: stranded quote.
- `fi_checklist_remake_after_t20_failure_same_strings` (Rule): "T8
  (`--letters B,D`)". Why: the test now pins it.

The 11 new rows are built as written; no cell replacement is needed.
`w14s1_t8_letters_rule` stays as written (review r4 S1 M3, as the brief
decides). No input can make "other than the hot seat" fail: the hot
child's letter is fresh of every seat, and a mask letter is a seat's.
Mutation D (unsorted letters) shows the row still checks its ascending,
once-each part. The row runs J4's T8 command with FX1's plate: exit 0.

Readings, each within the row's words:

- "its root's plate" and "with FX3/FX4" are the ms1 plate strings that
  `create` printed on stderr for that root.
- "RN's command without @1's key" drops the `@1=…` value from `--keys`.
- `w14s1_proc_first_sitting_step_3` and `w14s1_proc_refuses_root_step_2_2`
  fill LETTERS with `B,D` (FX1's mask). This is step 2's value, which no
  printed text gives.

## (d) Added rows

None. Rule 7 is covered by existing rows:

- T8's inputs: <net> is testnet in the w14s1 rows and mainnet in fi7/fi8;
  <letters> has one root (RN, J4) and two roots (R3, J3b).
- Ascending against seat order: R3's root 1 seats B,C,D,H,G print
  B,C,D,G,H.
- The disagreeing leg of T8's match: a swapped plate exits 2, in
  `w14s1_t8_line_names_letters` and `w14s1_proc_restoring_two_root_plates`.

## (e) Deferred minors naming these rows or texts

- **r2 N4** ("The first sitting"'s worked example prints a bare `mr child
  --network mainnet`): stays Minor. A bare `--letters` defaults to every
  mask letter, so the example prints B's and D's words, the same as step
  3's form with LETTERS B,D. Nothing goes wrong and no command fails. It
  is a text-consistency fix for the next spec PR that touches §5c's "The
  first sitting". `w14s1_proc_first_sitting_step_3` runs step 3's form.
- **r4 S1 M3** (row 24 `w14s1_t8_letters_rule` has no failing input for
  "other than the hot seat"): kept as written, per the brief. See (c).
- **r4 S1 M1** (R3's stdin): built here. Rows 23, 25, 28 and 30 use
  `w14s1_common::r3()`, whose stdin is `r3_stdin()` (decided).
- **r1 M2** (a swapped root plate exits 2, and three remedies do not cover
  that exit): stays Minor. The refusal fails closed: it exits 2 and names
  "this root's mask does not list B". `w14s1_t8_line_names_letters` and
  `w14s1_proc_restoring_two_root_plates` pin the exit and the text.

## (f) Allowlisted "runs nothing printed" rows

Each of these now runs its printed `mr child` command, and its line is
dropped:

- `fi_checklist_t8_line`
- `fi_create_root_has_no_key_tail`
- `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines`
- `fi_kits_named_lines_identical_with_and_without_passphrase`
- `fi_kits_root_rehearsal_line`

FOLLOWUPS `w14s1-runs-owed` marks one row (P):
`w14s1_proc_restoring_later_cards`. Its owed line was replaced by
`["w14s1_proc_restoring_later_cards", "runs nothing printed"]`. It runs
RA's own command with the flags taken from RN's later-card line, which the
lint cannot judge.

## (g) Commands and results

Toolchain 1.85.0, `CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-c-target`,
`MR_REQUIRE_TOOLS=1`.

- Section C's 19 rows: `cargo nextest run --locked -p mr-cli -E
  'test(/fi_checklist_t8|fi_create_root_has_no_key_tail|fi_kits_creator_notes_t8|fi_kits_later_card_line|fi_kits_named_lines|fi_kits_root_rehearsal_line|fi_checklist_remake_after_t20|w14s1_t8_|w14s1_root_rehearsal|w14s1_has_no_key|w14s1_proc_/)'`
  gives `19 tests run: 19 passed, 3065 skipped`.
  On the base, before the rewrites, the 8 fi rows gave `8 tests run: 2
  passed, 6 failed`.
- `python3 scripts/trace-runs-check.py`: `762 printed-command rows …: 143
  run a printed command, 597 run nothing printed, 22 name a test not
  found; 619 misses: 0 new, 619 allowlisted; 0 stale allowlist entries; …
  0 not listed; 0 unparsed` (exit 0).
- `python3 scripts/trace-quote-check.py`: `… 208 rows with a quote the
  spec does not hold (211 pieces: 0 new, 211 allowlisted); 0 stale
  allowlist entries; 0 unparsed` (exit 0).
- `cargo fmt --check`: exit 0.
- `cargo clippy --locked -p mr-cli --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` (workspace): exit
  101. All 37 errors are in `crates/mr-codec/tests/fi2_root.rs`, which
  already fails to build at `af5fc21b`: it uses the removed
  `bip85::chain`, `ChainMiss`, `ROOT_CHAIN_BASE` and `ROOT_WINDOW`. This
  section does not touch that file; it is the walk-2b codec section's.
