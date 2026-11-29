# W14S2 S2 spec fold 3 (architect round-3 rulings S18-S23)

Brief: coordinator `briefs/w14s2-s2-spec-fold3.md`. Worktree
`/scratch/cache/w14s2-s2-spec`, branch `spec/w14s2-s2` at 5d2dfb30. Input:
`design/agent-reports/architect-w14s2-s2-stops-3.md` (S18-S23, six edges,
four readings). `mr` = `target/debug/mr` (built at afac5572; `git diff
afac5572 HEAD -- crates` is empty).

## What the fold did

- Status and *What binds it*: fold 3 cited; **Open** is now "none"; the STOPs
  block is removed.
- S18: item 6 gains *Also in the creator's kit notes* (place, text, several
  shapes, heirs unchanged, no fallback); help text and the five no-flag
  warning texts (item 5 prose, two rows) read "the creator's kit notes".
- S19: *Value grammar*. S20: *Refusals and their order* (five steps, least
  seat, one-seat text) and *Seats* (card seats mapped by `set_to_local`).
  S21: item 4's endings. S22: *The warning's place*. S23: the flag's place
  and the unchanged usage line.
- API §3.9: `Query::heir_seats` local numbering and the no-refusal-in-`answer`
  sentence. E68, FOLLOWUPS (items 3, 4, 5, 9, 10 and the Surfaced line).
- Rows: 22 new, all RED today (47 red, 16 green, 63 in all). The fixtures gain
  CARD_ONE. Gate script: decodes `{empty}` and `{sp}` in a row's words (an empty
  value and `@2, @3` cannot be written otherwise), its coverage line updated.
- `scripts/trace-quote-allowlist.txt`: one stale entry dropped (`jf3_r2_evaluator_debug_does_not_show_the_memo`,
  quote "evaluator"): §16's new text holds the word, and the check's rule is to drop
  a stale line.

## Measured (run, not read)

- Position of a bad value: `--slot xx` as the flag after `--lead 30d` gives
  "at position 13", and `--min-lead 30d --accept-tip --slot xx` gives 16,
  so the `--heir-seats` rows' 13 and 17 follow the same count.
- A bad `--slot 5` is refused in the loop, after the "tip = " and "shape 0" lines
  (`mr: slot 5 does not exist: …`, rc 1), so it comes after S20's steps 3 and 4;
  the row `…_order_before_slot` pins that. `--shape 3` on a one-shape card is
  refused at exit 2 ("mr: this card has 1 shapes: give `--shape` 0 … 0") in step 2.
- CARD_ONE: `create 'wsh(pk(@0))' …` (inputs in §16's prose) prints
  `mr1q2syqgyq74anyqyqpqqxpzstgz5xmtjg9h4c2c9438x3l`; `current CARD_ONE TIP
  --lead 30d` answers rc 0 today.
- The choose line's head copy is unindented at stdout line 20 today; the new
  rows expect the 4-space copy.

## Gate output

- default: `gate: 63 rows, 36 fixtures, 0 not as expected (mode today)` rc 0
- `--built`: `gate: 63 rows, 36 fixtures, 47 not as expected (mode built)` rc 1 (the 47 RED rows)
- `--self-test`: `self-test: 4 of 4 plants caught` rc 0
- printed-command checks: 4 OK, 0 FAIL
- trace-quote-check rc 0 (after the allowlist line), its tests OK; trace-runs-check rc 0;
  code-docs-check ok, 41 passed; run-decision 52 passed; pr-merge-check 23 passed;
  shared-ci sha256 OK; vendor-freshness OK
- `cargo nextest run --locked`: 4470 passed, 0 failed, 34 skipped, rc 0

## Choices for the architect to confirm (names and mechanics, not product text)

- Row names for the 22 new rows are mine (the ruling gave none); they follow
  the existing `w14s2s2_` pattern and are listed in Build impact (9).
- `{empty}` / `{sp}` are gate-script spellings, not holder text.
- S19's `@9` and S20's out-of-shape seats: `@9` has its own row; out-of-shape
  seats are unrowed (no two-shape fixture).
- S22 gets no new row (the ruling names the existing row; order is the build's test).
- The `--slot` placement after steps 3-4 is derived from the measured loop, not
  stated in the ruling's text.

## STOPs

None.

Counts: sentences added/changed by script 77 (43 removed or changed, of 224 old and 259 new §16 prose sentences); RED rows 22 new (47 in all) / GREEN rows 0 new (16 in all); STOPs 0.
