# Fold: W1T plan STOP rulings (P2-P5, I-1, I-2, M-1, M-2)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Fold commit: see `git log` on plan/w1t-tui (pushed).

## Changes (file:line, after the fold)
Spec `design/SPEC_w1t_mr_sitting_tui.md`:
- 1484-1486 §T18 build order (P2, quoted).
- 1133 ST-PR-08 row text cell, appended (P3, quoted).
- 1216-1218 §T16 placement sentence (P4/I-1, quoted).
- 1238 plate_skipped `frame: `; 1263 wrong_seat `frame: `; 1265 and 1267 record_over_seat(_only_filled) `frame: `, Run cell ends "; then line mode, the same, an empty line at ST-W-L1, then `skip`", Expected ends with the line-mode clause (P5, quoted); 1293-1294 library_current and coverage_complete `unit: `.
- 1326-1327 `ms_w1t_line_plates_password` keeps the seam leg; new row `ms_w1t_line_plates_password_eof` (I-1, quoted).
Plan `design/PLAN_w1t_tui.md`:
- 109, 190, 524: S15 row list, printed filter (13 rows), FILTER `w1t_line` 29 -> 30.
- 235-236: old row's wrong-way drops the end-of-input clause; new row at S15 in `tests/w1t_line.rs`.
- 284-285: wrong-way cells gain "ST-CI-09 missing in line mode".
- 351-353: `ms_w1t_x_practice_start_body` Expected (P3, quoted); the "driver hands the session its current folder" sentence is appended there.
- 378: S25 `Tests (86)` -> `(87)`, `ms_w1b_valve_unlocks` appended at the list's end (M-2).
- 395-396: frame driver bullet gains the line-mode sentence (M-1).
- 177-178: P5 ruling sentence in the Run-marker paragraph; 566, 569, 572, 576: "Ruled" sentences in §10 STOP-P2..P5.
- 22, 40, 534: counts 117 -> 118 spec rows, 123 -> 124 new tests (mechanical consequence of the added row; not named in the brief).
TSV `design/PLAN_w1t_tui-coverage.tsv`: spec lines 1216-1218 and 1484-1486 re-quoted (section/owner copied from the old rows), ST-PR-08 quote now the new full cell, row `ms_w1t_line_plates_password_eof` added after `ms_w1t_line_plates_password`.

## Gate
Before: PASS (1777 coverage rows, 117 spec rows). After: `RESULT: PASS (0 misses; 1781 coverage rows; 1515 spec lines; 147 texts; 118 spec rows; 6 plan rows; 21 items; 8 filters; mode plan)`. Planted bad quote in a TSV copy: exit 1.

## Judgement calls (no STOP)
- Placement of the "current folder as a parameter" sentence (row entry, not the driver bullet) and of `ms_w1b_valve_unlocks` (end of the list) were not fixed by the report; both are text placement only.
- The 117 -> 118 / 123 -> 124 count edits.

## STOPs
None.

Counts: Critical 0, Important 0, Minor 0.
