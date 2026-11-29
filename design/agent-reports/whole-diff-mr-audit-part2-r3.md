# Whole-diff review: process audit Part 2 (items A-D), r3

Reviewer: Opus, r3

Scope:
- mnemonic-refugium `ee69202..bf35551` (whole diff, with master c7be00c merged in), focusing
  on the r2 fold bf35551.
- refugium-wallet f92a9ed, which changes only the test file. Not built.

C/I/M/N: 0 Critical / 1 Important / 1 Minor / 2 Nit

The owner's rule for this round is that Minors and Nits will not be folded, so they are
listed briefly.

## r2 findings: status

| r2 | Status at r3 |
|---|---|
| I1 inner quote marks give fragments | **Fixed for the rows r2 named.** The quote now runs from the first quote mark to the last unescaped one. r2's demonstration was re-run: spec L11057 `as built, for a row with no spending path` → `as minted, for a row lacking a spending path`. It now fails with `NEW: TRACE L7081 pr44_policy_warning_no_path_ending`, exit 1. **But the fold's new "first phrase of 24+ characters" reading re-opens the same hole on 21 other rows (I1 below).** |
| I2 allowlist policy | **Fixed.** The rule reads the same in four places: CLAUDE.md, plan header + §6 item 2, the allowlist header (which `write_allowlist` emits) and the script docstring. A PR that changes quoted spec text adds an entry per stranded row; a PR that writes or changes TRACE rows fixes them and never adds. No "only shrinks / never add" text remains in the docs. Telling the spec and fix-list threads happens outside this repo and is the owner's step. |
| M1 neither split matches | **Fixed.** Such a row is now UNPARSED, and a test covers it. |
| M2 pyc | **Fixed.** No `.pyc` is tracked, and `__pycache__/` is in `.gitignore`. |
| M3 / M4 wording | **Fixed.** The plan says the `owed-to-build` lines don't exist yet and where the state lives until they do, and names PR 59 as having no note. The README says what `-dirty` means for `mr`, for `cargo install --git` and for `mr-gui`. |
| N1 / N4 | **Fixed** in both repos: the tests take HEAD's first 8 digits, and the docs name every `(unknown)` cause. |

## What I ran

- `python3 -B scripts/test_trace_quote_check.py`: 22 tests, OK.
- `python3 -B scripts/trace-quote-check.py`: 3,092 rows (2,579 quoted, 513 uncited), 186
  rows / 188 pieces missing, all allowlisted. 0 new, 0 stale, 0 unparsed. Exit 0.
- The allowlist went from f38be59 to HEAD with its count unchanged at 188. One entry changed
  (pr48_export_q10_range_written_form_keeps_card now holds the whole quote), and the
  header was reworded.
- `cargo test --locked -p mr-cli --test cli_tests -- version_stamp`: 3/3 pass.
- Edge cases: a Quote cell of `"."` is UNPARSED, and a bare cell of ``` `` ``` is uncited.
  Neither crashes.
- The working tree is clean after every run.

## Important

**I1. The second reading (a first "..." phrase of 24+ characters) lets a stale quote pass
on 21 rows. It is r2-I1's class, re-opened by the fold, and no row needs it.**

`check` passes a row when *any* of its readings is found. `cell_quotes` adds the cell's
first `"..."` phrase as a reading whenever that phrase is 24 characters or longer. On
every row where this fires today, that phrase is just the quote's text up to its first
inner quote mark. So the text after the inner quote mark is unchecked, and that text is
usually the quoted output string the row tests.

A scan at HEAD:
- 21 rows have two readings, all of this prefix kind.
- On every one of them, the full quote is found too (0 rows rely on the first phrase
  alone, at HEAD or on PR 66's TRACE).
- So the reading currently buys nothing. It only removes coverage.

The rows: L3332, 5907, 5910, 6060, 6061, 6062, 6081, 6082, 6083, 6101, 6104, 6446, 6447,
6448, 6453, 6798, 6809, 7079, 7093, 7102, 7328.

Demonstrated on a copy of the spec:
- L21929 `"skipped: slot <s> of` → `"dropped: slot <s> from`
- L12284 `"<m> mk1 plates and the (0, 0) md1` → `"<m> plates with no md1`

`trace-quote-check.py --spec <copy>` gives 0 new, exit 0. Both rows quote the old wording:
- L7093 pr44_export_skip_line_stdout_stderr
- L7328 pr43_upgrade_bag_label_names_md1

So both pass silently, because their prefixes (`epochs, on stdout and as a warning on
stderr: `, `one, and, on an `upgrade` run, `) are still in the spec.

The test `test_a_long_first_phrase_with_a_note_after_it` covers a shape that no TRACE row
has.

Fix:
- Drop the second reading (`MIN_FIRST_PHRASE`) and its test.
- If the "quote, then a quoting note" shape ever appears, it shows as a visible NEW miss,
  and the row is rewritten (escape the inner marks as `\"`, or move the note to the
  description).
- Add a test where only the tail after an inner quote mark changes, and assert that it
  fails.

## Minor

- **M1.** A row that fails the column-count check is reported as "its Quote cell opens a
  quote that cannot be read", under "(no test)". `Row(n, "", [], True)` drops the test name,
  and the message does not say why. That is accurate enough to act on, but the cause is
  the column count.

## Nit

- **N1.** One assertion message in `test_trace_quote_check.py` (L230) still says "the list
  only shrinks".
- **N2.** The quote ends at the cell's last quote mark. A row whose quote is followed by a
  note that itself quotes therefore gives a span with the note inside it. That shows as a
  visible miss and is allowlisted as such (pr48_export_q10_range_written_form_keeps_card is
  an honest example of an inner-quote quote, not this shape). It is not silent, so it is
  noted only.

## PR 66 (fix-list, `claude/project-thread-o0042a` @ 4ce6874)

Its TRACE checked against the current master spec (c7be00c) and this allowlist gives exit
1, with 8 NEW, 0 stale and 0 unparsed. These are the same 8 rows as at r2:

| TRACE line | Test | Missing piece |
|---|---|---|
| L4974 | `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` | `the seat's note on the same stream drops its ": rerun with` |
| L5013 | `jf8_pr64_9_keyed_upgrade_prints_each_seats_command_filled_in` | `with mk encode --xpub XPUB … filled in from the md1 it holds, STUB as above` |
| L5015 | `jf8_pr64_9_mixed_md1_takes_the_cards_fingerprint` | `where the md1 declares no fingerprint for the seat` |
| L5016 | `jf8_pr64_9_fps_added_card_takes_the_cards_fingerprints` | `filled in from the md1 it holds` |
| L5017 | `jf8_pr64_9_md1_declared_zero_prints_origin_fingerprint_00000000` | `filled in from the md1 it holds` |
| L5019 | `jf8_pr64_9_mixed_md1_declarations_form_is_refused` | `where the md1 declares no fingerprint for the seat` |
| L5021 | `jf8_badv_m2_current_years_given_back_answer` | `years, in tenths` |
| L5022 | `jf8_badv_m2_current_days_given_back_answer` | `else whole days when it is a day or more` |

Against its own branch's spec:
- L5013/15/16/17/19 also fail, so they are wrong at the source.
- L3854 `jf3_mi_no_fingerprints_check_names_record` (`typed letters`) also fails there,
  but passes against master.
- L4974, L5021 and L5022 are stranded by spec PR 67.

Under the new rule, PR 66 writes these rows, so it must fix all 8 quotes rather than
allowlist them.
