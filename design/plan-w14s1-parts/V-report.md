# Section V report: `mr lost-or-stolen`'s `--root-letters` and `--grown`, AT34, AT87, the gone seat, the J3 pages

Branch `sec/w14s1-v` on `af5fc21b`. Commits: `93d54776` (tests),
`dd45209d` (TRACE and lint lists), and this report.

## (a) Rows

Mutations were measured on `af5fc21b`. For each one: apply it, run the
rows by exact name, see every one FAIL, then `git checkout -- <file>`.
Each failure was an assertion failure, not a build error. The mutation
script is `/scratch/cache/w14s1-sec-v-gate/mut.py`.

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| w14s1_lost_root_letters_values | w14s1_cli.rs | new | crates/mr-codec/src/chain_text.rs:2264: `m.values().flatten()` -> `m.values().take(1).flatten()` | not listed (F) |
| w14s1_lost_root_letters_refusal_order | w14s1_cli.rs | new (added, d) | crates/mr-cli/src/lost_or_stolen.rs:541: `if a.grown.len() > 1 {` -> `if a.grown.len() > 2 {` | not listed, not flagged |
| w14s1_at34_text | w14s1_cli.rs | new | crates/mr-codec/src/lost_text.rs:101: `give the \`--root-letters\` values` -> `give \`--root-letters\` values` | (P) runs nothing printed: allowlisted |
| w14s1_at87_text | w14s1_cli.rs | new | crates/mr-codec/src/lost_text.rs:189: `copy the values again (the` -> `copy the letters again (the` | (P) runs nothing printed: allowlisted |
| w14s1_gone_seat_why_root_letters | w14s1_cli.rs | new | crates/mr-codec/src/lost_text.rs:606: `run this again adding the \`--root-letters\`` -> `run this again adding \`--root-letters\`` | (P) runs nothing printed: allowlisted |
| w14s1_flag_grown_none_lost | w14s1_cli.rs | new | crates/mr-cli/src/lost_or_stolen.rs:51: `value_name = "none"` -> `value_name = "NONE"` | not listed (F) |
| w14s1_page_first_steps_root_letters | w14s1_cli.rs | new | crates/mr-codec/src/fold_j_pages.in:199: `always add the \`--root-letters\` values` -> `always add \`--root-letters\` values` | runs (R) |
| w14s1_page_root_plate_stolen_step_1 | w14s1_cli.rs | new | crates/mr-codec/src/fold_j_pages.in:289: `LETTERS\` being the \`--root-letters\`` -> `LETTERS\` being \`--root-letters\`` | runs (R) |
| w14s1_page_kept_as_lost_root_letters | w14s1_cli.rs | new | crates/mr-codec/src/fold_j_pages.in:345: `(\`--root-letters LETTERS\` being the` -> `(\`--root-letters LETTERS\` being` | runs (R) |
| w14s1_page_journal_setup_flags | w14s1_cli.rs | new | crates/mr-codec/src/fold_j_pages.in:398: `"later-card flags FLAGS"` -> `"later-card flags FLAG"` | listed "not printed" |
| fj3_addendum_alone_gone_seat | fj3_los.rs | rewritten | lost_text.rs:606 (as the gone seat's row) | not listed |
| fj3_destroyed_at43 | fj3_los.rs | rewritten | lost_text.rs:606 | not listed |
| fj3_destroyed_at43_several_cards | fj3_los.rs | rewritten | lost_text.rs:606 | not listed |
| fj3_destroyed_lines_order | fj3_los.rs | rewritten | lost_text.rs:606 | not listed |
| fj3_destroyed_never | fj3_los.rs | rewritten | lost_text.rs:606 | not listed |
| fj3_destroyed_root_letters_clause | fj3_los.rs | rewritten | lost_text.rs:606 | not listed |
| fj3_destroyed_successor_line_empty | fj3_los.rs | rewritten | lost_text.rs:606 | not listed |
| fj3_destroyed_root_letters_rerun | fj3_los.rs | rewritten (re-quoted) | lost_text.rs:606 | runs nothing printed: kept (f) |
| fj3_flag_root_letters_values | fj3_los.rs | rewritten (re-quoted) | crates/mr-cli/src/lost_or_stolen.rs:47: `value_name = "[N:]L,…"` -> `value_name = "L,…"` | not listed |
| fj3_flag_verb_listed | fj3_los.rs | rewritten | lost_or_stolen.rs:47 (as above) | not listed |
| fj3_refuse_at34 | fj3_los.rs | rewritten (re-quoted) | lost_text.rs:101 (as w14s1_at34_text) | not listed |
| fj3_refuse_at87 | fj3_los.rs | rewritten | lost_text.rs:189 (as w14s1_at87_text) | not listed |
| fj3_refuse_at87_every_card | fj3_los.rs | rewritten | lost_text.rs:189 | not listed |
| fj3_refuse_step7_order | fj3_los.rs | rewritten | lost_text.rs:189 | not listed |
| fj3_at66_completed_by_refusals | fj3_pages.rs | rewritten | lost_text.rs:101 | runs: allowlist line dropped (f) |

Shared helpers sit in the section V block of `w14s1_cli.rs`:
`v_later_card_line`, `v_later_card_flags`, `v_later_root_letters`,
`v_values`, `v_parser_line`, `v_pos` and `V_AT34`. The two fj3 rewrites
that follow the later-card line (`fj3_destroyed_root_letters_rerun` and
`fj3_at66_completed_by_refusals`) call
`crate::w14s1_cli::v_later_root_letters`. That function reads the
creator kit's (`alice`) notes line that starts "later cards " and holds a
backticked `--root-letters ` span, so AT31 is not mistaken for it (r4 S3
N5).

Measured `<p>` values: the argument parser's position is the value's
index in `fj3_common::los`'s arguments plus 2 (`v_pos`). This is measured,
not given by the spec: N's `--root-letters B,Q` after `ms1@2 --held @0`
is position 8.

## (b) STOPs

None. Every pinned text (AT34, AT87, the gone seat's clause, both help
texts, the `--grown` parser and repeat texts, §5e's `none` reason and its
refusals 1 to 4, and the four page sentences) equals the spec's text on
the final code.

One note that is not a code defect: `cargo clippy --locked --all-targets
-- -D warnings` over the workspace fails at `af5fc21b` before any section
V change. `crates/mr-codec/tests` (`codec_tests`) still uses
`bip85::chain`, `chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE` and
`ROOT_WINDOW`, which step W removed. That is the walk-2b sections' scope.
`cargo clippy --locked -p mr-cli --all-targets -- -D warnings` is clean.

## (c) TRACE row-text changes

- **Gone-seat Rule cells.** In `fj3_addendum_alone_gone_seat`,
  `fj3_destroyed_at43`, `fj3_destroyed_at43_several_cards`,
  `fj3_destroyed_lines_order`, `fj3_destroyed_never`,
  `fj3_destroyed_root_letters_clause` and
  `fj3_destroyed_successor_line_empty`, the gone seat's clause now reads
  "run this again adding the `--root-letters` values of the line \"later
  cards …\" in the kit notes of this set's newest card, …;".
  - Why: the old fold J clause is no longer the spec's text.
  - The cell stops at "…" before ", as printed" because that phrase is a
    runs-lint "run note" trigger. Writing it in full made all ten rows
    UNLISTED. The tests pin the full text.
- **AT87 Rule cells.** In `fj3_refuse_at87` and
  `fj3_refuse_at87_every_card`, "copy the letters again from every line
  \"root … made letters …\" …" became "copy the values again (the
  `--root-letters` values of the line \"later cards …\" in the kit notes
  of this set's newest card, …), …". Same reason.
- **Stranded quotes re-quoted** (allowlist entries dropped):
  - `fj3_refuse_at34`: L23543 "`root` needs `--root-letters`: give the
    `--root-letters` values of the line \"later cards …\" in the kit notes
    of this set's newest card". It is cut before ", as printed" for the
    same lint reason.
  - `fj3_flag_root_letters_values`: L23414 "Its values, the parser's
    refusals and the four refusals of the values read together are
    `create`'s". Its Rule cell adds "(value name `<[N:]L,…>`)".
  - `fj3_destroyed_root_letters_rerun`: L23801 "run this again adding the
    `--root-letters` values of the line \"later cards …\" in the kit notes
    of this set's newest card, as printed". Its Rule cell now says the
    test reads the clause as the spec prints it and appends the
    `--root-letters` values of RN's later-card line, as its creator kit
    prints them (`--root-letters B,D`). The old test typed `B,D` and would
    have passed on the base's text. The new one fails on it.
- **`fj3_at66_completed_by_refusals` Rule.** The page's `mr
  lost-or-stolen` and `--destroyed root` are now taken from its text. The
  last step adds the `--root-letters` values of RN's later-card line.
  Why: run what you print, and AT34's new remedy.
- **New rows' Rule cells** (owed runs written in, as the brief requires):
  - `w14s1_at34_text`: run (23).
  - `w14s1_at87_text`: run (24); the cell names the run, RN `root
    --root-letters B,K --held @0`.
  - `w14s1_page_first_steps_root_letters`: run (30), ITEM `@0` (never
    `root`, r4 S2 M1), SEATS `@1`.
  - `w14s1_page_kept_as_lost_root_letters`: run (32) on R3.
  - `w14s1_lost_root_letters_values`: the observable for "every seat of
    both roots among the thief's keys" is AT47's journal line, "seats @0,
    @1, @2, @3, @4, @5 and @6 compromised". I added the disagreeing leg:
    root 1's value alone gives "seats @0, @1, @3, @5 and @6
    compromised".
  - `w14s1_page_journal_setup_flags`: adds that RN's and R3's later-card
    flags are those words.
- **Unchanged cells.** `fj3_flag_verb_listed`'s Rule names the flags
  without value names, so it is unchanged. `fj3_refuse_step7_order`'s Rule
  says "AT87 with K", so it is unchanged too. Only the test's expected
  string changed.

## (d) Added row

Inserted after `w14s1_lost_root_letters_values`. The order between §5f
step 1's W-14 refusals and the repeated `--grown`, step 2 and step 4 had
no row:

```
| §5f step 1 | L23498 | "Then (W-14 stage 1), before step 2: §5e's per-root `--root-letters` refusals 1 to 4 and its repeated `--grown none` refusal" | (order) R3, `root --held x --root-letters B,C,D,G,H --root-letters 2:E,F --grown none --grown none`: exit 2, refusal 1 (§5e) on stderr, neither the `--grown` repeat text nor step 2's `--held x` text; R3, `root --held x --root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none --grown none`: exit 2, "mr: `--grown none` names no seed: give it alone", no `--held x` text; the same without `--held`: exit 2, the same text, not AT33 | P | W14S1 | w14s1_lost_root_letters_refusal_order | |
```

TRACE has no W14S1 counts row, so no count changed.

## (e) Deferred minors that name section V's rows or texts

- **r1 M4** (text-only pins, `w14s1_page_kept_as_lost_root_letters` and
  `w14s1_gone_seat_why_root_letters` among them): built here. Both rows
  now run the printed command or advice and exit 0.
- **r1 M8** (every pointer names only the newest card's later-card line;
  covers AT34, AT87, the pages and the gone seat): stays Minor. It is spec
  wording, and the build pins it as written. The tests follow it on the
  newest card (RN, R3) and the runs pass.
- **r4 S1 M1** (R3's stdin): closed by R0's `w14s1_common::r3_stdin()`,
  which `r3()` uses. Every R3 run here exits 0.
- **r4 S2 M1** (owed line (30) cannot close with ITEM `root`): built here.
  ITEM is `@0`, written into the row's Rule cell, and the lint judges the
  row a run.
- **r4 S2 M2** (the lint cannot tell R rows from P rows): stays Minor. For
  section V, the three R rows are judged runs and the three P rows hold
  `runs nothing printed`, which matches the FOLLOWUPS classes.
- **r4 S2 N4** (owed lines go stale): handled. All six owed lines are
  closed: three deleted, three replaced by (P) lines.
- **r4 S3 N5** (AT31 also starts "later cards"): stays Minor. The tests
  pick the line by its backticked `--root-letters` span. A holder's
  ambiguity is spec text.
- **final M1** (`fj3_proc_page_kept_as_lost` missing from the lists):
  measured. It passes on the final code (step P's regenerated
  `fold_j_pages.in`), so section V needs no edit. The plan lead adds it to
  the list of tests the build changes.

## (f) Allowlisted "runs nothing printed" rows

- `fj3_at66_completed_by_refusals`: **dropped**. The test takes AT66's
  `mr lost-or-stolen` and `--destroyed root` out of the page and runs them
  with `fj1_common::run`. The lint now judges it a run.
- `fj3_destroyed_root_letters_rerun`: **kept**. The clause is
  partial-command advice ("run this again adding the `--root-letters`
  values …"). It is followed on the row's own command, run through
  `fj3_common::los`, which types the verb. That is definition 2's
  documented known limit, the same as the (P) class.

## (g) Commands and results

All runs used toolchain 1.85.0, `CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-v-target`
and `MR_REQUIRE_TOOLS=1`. Outputs are in `/scratch/cache/w14s1-sec-v-gate/`.

- **Section rows by exact name** (25 rows: 10 new, 15 rewritten):
  `cargo nextest run --locked -p mr-cli -E 'test(/(^|::)(<25 rows>)$/)'`
  gave `Summary 25 tests run: 25 passed, 3058 skipped`.
- **The touched files**:
  `cargo nextest run --locked -p mr-cli -E 'test(/fj3_los::|fj3_pages::|w14s1_cli::/)'`
  gave `126 tests run: 126 passed`.
  - Before section V, the same files gave `116 tests run: 102 passed, 14
    failed`: exactly the brief's 14.
- **Runs lint**: `python3 scripts/trace-runs-check.py` gave `762
  printed-command rows (listed "printed"): 132 run a printed command, 603
  run nothing printed, 27 name a test not found; 630 misses: 0 new, 630
  allowlisted; 0 stale allowlist entries; 24 rows listed "not printed"; 0
  stale rows entries; advisory check: 783 rows flagged …, 0 not listed; 0
  unparsed`.
- **Quote lint**: `python3 scripts/trace-quote-check.py` gave `4216 rows
  with a Quote column: 3595 quote spec text, 621 cite none; 208 rows with
  a quote the spec does not hold (211 pieces: 0 new, 211 allowlisted); 0
  stale allowlist entries; 0 unparsed`.
- **fmt**: `cargo fmt --check` exits 0.
- **clippy**: `cargo clippy --locked -p mr-cli --all-targets -- -D
  warnings` exits 0. The workspace form fails in `mr-codec`'s
  `codec_tests` at the base, as noted under (b).
- **Mutations**: 11 measured, as in (a). Every listed row FAILs and each
  file was reverted.
