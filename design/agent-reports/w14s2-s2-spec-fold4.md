# W14S2 S2 spec fold 4 (owner's W103: drop `mr current --heir-seats`)

Brief: coordinator `briefs/w14s2-s2-spec-fold4.md`. Worktree `/scratch/cache/w14s2-s2-spec`,
branch `spec/w14s2-s2`, from 1c3a01c6; fold commit 93eb704a. `mr` = `target/debug/mr`
(crates unchanged since afac5572). Draft only.

## What the fold did

- Item 6 removed whole (flag, help, grammar, three refusals and their order, seats mapping,
  `Query::heir_seats`, the choose-line words, the creator-kit reprint). The choose line is
  as today. Status and *What binds it* cite W103 (`handoffs/w14s2-gui-walk.md@7be2a560:L824`);
  S17-S20, S23 and S18's reprint are named as withdrawn, S21 and S22 stand.
- Item 4: heir paths are item 3's in `create`/`upgrade`; in `current` j is any
  height-`after()` path. `Answer.boundary` is the least pair whenever one exists, reached or not
  (V at 371,179 and at 371,180: `Some(Boundary { 371180, 3, 4 })`, both epoch 0).
- Item 5 rewritten: the answer never moves; one warning when the value is at or below the tip,
  now ending "; to keep path <i> first, pass `--epoch <e'>` to `mr address`", with the no-remedy
  form defined. Values measured: V at AT_B gives `--epoch 1` (B(1) = 423,740); VCR at TIP gives
  `--epoch 1` (step 52,560 read from `mr current` deadlines at epochs 0, 2, 4, 6; B(1) =
  371,180 > 323,000). W97 reads "the default warns when it might hand out an epoch whose order
  flips" (VL from 371,181; V never). The override paragraph stays; S22's place stays.
- API §3.9 retitled and cut to `Answer.boundary`; E68 items 4-5 rewritten with a closing W103
  paragraph; FOLLOWUPS `w14s2-s2-build-impact` items (3), (4), (5), (8), (9) rewritten, (10)
  removed; coverage map, *Tests that change* (now "none by this text"; the thirteen
  choose-line files dropped), Build impact 3-5 and 8-10 updated.
- Gate script: plant 4 (the printed `--heir-seats` words) removed, as no row's text prints a
  `mr current` command with a placeholder; the printed-command code is kept, unexercised, and
  the coverage header says so. Self-test is 3 of 3.
- `scripts/trace-quote-allowlist.txt`: fold 3's dropped line `evaluator` restored (§16 no
  longer holds the word).

## Rows

Removed 32 (all RED): `current_past_boundary_next_epoch`, `current_before_boundary_with_seats`,
`current_long_lead_with_seats`, `current_heir_seats_none_silent`, `current_creator_after_with_seats`,
`choose_line_heir_seats`, `choose_line_heir_seats_upgrade`, `creator_kit_choose_line`,
`creator_kit_choose_line_upgrade` and the 23 `heir_seats_*` rows. Changed 2 (new warning text):
`w14s2s2_current_no_seats_warns`, `w14s2s2_current_creator_after_no_seats_warns` (names kept).
Added 0. The typed row `w14s2s2_current_answer_boundary` is rewritten. No-remedy form: unrowed
(no fixture's later epochs all sit at or below the tip).
Total 31 rows: 15 RED, 16 GREEN (unchanged guards).

## Fold 3's open points for the architect

Dropped (concerned only `--heir-seats`): the row names for the 22 new rows, `{empty}`/`{sp}`
as gate spellings (the script still decodes them; no row uses them now), S19's `@9` and
out-of-shape seats unrowed, the `--slot` placement after steps 3-4, and the FOLLOWUPS "Not this
build (stage S3)" item on `Query::heir_seats` (removed with the field). Nothing carried to the
architect.

## Gate output

- default: `gate: 31 rows, 36 fixtures, 0 not as expected (mode today)` rc 0
- `--built`: `gate: 31 rows, 36 fixtures, 15 not as expected (mode built)` rc 1 (the 15 RED rows)
- `--self-test`: `self-test: 3 of 3 plants caught` rc 0
- trace-quote-check rc 0, trace-runs-check rc 0, their tests OK; run-decision 52, code-docs-check
  41, pr-merge-check 23 passed; vendor-freshness OK. The run-decision test prints a regex
  warning line (`^design/(`) on stderr, as before this fold.
- `cargo nextest run --locked --workspace --all-targets --all-features`: 4470 passed, 0 failed,
  34 skipped

## STOPs

**STOP 1 (undecided, needs the coordinator).** Item 4's `create`/`upgrade` boundary line ends
"so `mr current` answers epoch <e+1> or later from then on", and its two endings say
"(`mr current --beyond-horizon` answers it)". With `current` never moving its answer, that
claim is false. W103 does not give new text, and I may not choose a wording. Left unchanged:
item 4's line, endings and reached form, E68 item 3's copy, and rows `w14s2s2_boundary_create_line`,
`_upgrade_line`, `_tie_smallest_i`, `_reached_inverted`, `_reached_short`, `_reached_capped`
(and the "or later at a long lead" claim, now only guarded by
`w14s2s2_current_long_lead_no_seats_unchanged`). The spec's Status and FOLLOWUPS name it as open.
Needed: the line's new text (or its removal), and the two endings' texts.

Also for the coordinator, not a STOP: *Without the old default, the "hand-out floor" sentence in
item 4 ("the boundary line says `current` answers later") is also stale; it falls with STOP 1.*

Counts: sentences removed or changed 118 of 259 old §16 prose sentences (49 new or changed, 189 now); rows removed 32 / changed 2 / added 0; RED 15 / GREEN 16 (31 in all); STOPs 1.
