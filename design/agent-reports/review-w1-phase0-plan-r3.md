**⚠ r3: 0C/1I/3M/0N**
(line 1 is the counts: `r3: 0C/1I/3M/0N`)

# W1 phase-0 plan, review r3 (final)
Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), reviewer, medium effort. Tree: `design/refugium-os` b854d790f; scratch `git archive` of 4e927cc7 at /scratch/cache/r3-scratch/mr, own CARGO_TARGET_DIR /scratch/cache/r3-scratch/target.
Source tally: [fold-r2] 0 (the two edits of 0c213a7de, Claude Haiku 5.5, read and fine); [fold-r1] 0; [pre-fold] 1I + 3M; [spec] 0.

## What I ran
- `plan-w1-phase0-gate.sh` plan mode: PASS (185 rows, 32 spec, 40 plan, 5 filters). `--built` on the unbuilt tree: FAIL with 45 misses, all "0 tests" / `sitting/` empty (fails as it should). `--built --full` not run (needs a build). Lint with the gate's own arguments (`MR_BIN` = the 4e927cc7 `mr`) on the unmodified toolkit 9069ad83: `[lint] OK`, flag-coverage and root-shaped included.
- Plant-a-fault in plan mode, each gave one MISS line and RESULT FAIL: CHANGE line number shifted (`fj2_root.rs L157: needle ... is not on that line`); a plan row dropped from the TSV (`ms_rr_letters_none_root is in no TSV owner cell`); FILTER count 21 for 22 (`expects 21 but the plan's rows table has 22`); a TSV quote altered (`quote not in the spec`).
- Every CHANGE needle and its twins: grepped all of `crates/` at 4e927cc7 for the six old spans (K75, K76 both spans, K77, K78, K13 text). The tests holding them are exactly the CHANGE lines (fj2_root 156/550/1497, w14s1 1385/1407, fj2_t21 88, fj1_guard 206, w14s2 1685/2020/2242, fi3 67). Other "rehearse yearly" literals are the base form or `starts_with` heads (fj2_t21:671, w14s1:1414), untouched by ST-C-07. `CHILD_WORDS_END` is used at `child.rs:166` only, so ST-C-01 reaches no other print site; the `carry no passphrase` hits in runs.json/fi6/fi7/root_procedures.in are K16 and prose, not K13.
- `mr child` literals in the plan (`letter D (seat @i): not a child of this root as read: no words printed`, K70 line, the `--seeds` text ending `drop it or fix it`) equal `child.rs:277-287` and `error.rs fills_no_seat_cause`. ST-C-04, ST-C-01 first 30 bytes ("load these words with the pass" = 30) checked.
- Case tables read for `ms_child_pass_both_letters_own`, `_two_seats_one_differs` (three cases), `_default_walk`, `ms_rr_*` legs against §14.2/14.5/14.9 and `child.rs` (any_match / is_named branches): decided, consistent.
- r2's ungraded concern (record run's seating refusals rest on one card): the plan pins them: `ms_rr_same_refusals_as_root_run` loops the shipped scenarios (shared letter, T11m, co-signer/executor/no-role letter, T10, G5/G6/G11, no-seat), plus the `--seeds` pair on J1p and the J1/other-seed case, plus legs 4 (two wrong keys, exclusions) and 5. No missing case.

## Not runnable before the build (reason)
Every `w1p0_*` and `sitting` row (no flag, no module); `git worktree add ... 4e927cc7` (would modify the repo; the C0 baseline build itself I ran as a scratch build); `ms_rr_root_dash_refuses_grown_passphrase` REG claim (needs the J1p fixture, a test-tree build); the full-suite count 4712/34 (not re-run); `--built --full`; the toolkit PR CI.

## Findings

### I-1 [pre-fold] Baseline `mr` can be overwritten by the build's own binary; its target dir is undecided. design/PLAN_w1_phase0.md:44-46
Section 1 requires `CARGO_TARGET_DIR` under /scratch for the build; C0 builds the baseline with plain `cargo build --locked --bin mr` "there" and says nothing of where its target directory lives or when the literals are taken. With `CARGO_TARGET_DIR` exported once for the session (the plan's own instruction), baseline and branch share `<dir>/debug/mr`; the next build of the branch (C1, C4, C6...) replaces the "baseline". `ms_child_pass_unchanged` and `ms_child_pass_no_card` take their oracle from it ("literals recorded from the C0 baseline binary"), so literals recorded at C5 or later come from a changed `mr`, and the funds-path REG test then pins the new bytes, not 4e927cc7's. The implementer must choose the directory and the moment.
Fix (old text occurs once, line 46; applied to a scratch copy, plan gate re-run PASS; the build command run as printed in a scratch tree):
old: `` `cargo build --locked --bin mr` there): the legs of `ms_child_pass_unchanged` and `ms_child_pass_no_card` record ``
new: `` `CARGO_TARGET_DIR=/scratch/cache/wt-mr-w1p0-baseline-target cargo build --locked --bin mr` there: its own target directory, never the build's, so no later build of the branch replaces the baseline binary): the legs of `ms_child_pass_unchanged` and `ms_child_pass_no_card` record ``
(The binary is then `/scratch/cache/wt-mr-w1p0-baseline-target/debug/mr`; literals may be recorded at C5 from it.)

### M-1 [pre-fold] design/PLAN_w1_phase0.md:30 says "184 rows"; the TSV has 185 data rows (gate prints 185; file is 186 lines with header). Fix: `(184 rows, every quote` -> `(185 rows, every quote` (occurs once; gate PASS after).
### M-2 [pre-fold] The plan never states how many tests must fail at C3/C5/C7 (22 − 1 REG − the passing legs). The "every failure must be a row of the printed set" rule cannot catch a row that wrongly passes at RED (a RED row that is green would go unseen). Suggest one line per RED command: expected fail count (C3: 21 of 22 rows plus `fj2_flag_root_first_card_needs_root`, `ms_rr_label_set_id` and `ms_rr_root_dash_*` noted as MIX/REG).
### M-3 [pre-fold] TSV row for "A letter with a matching seat is never asked" maps to `ms_child_pass_unchanged; ms_child_pass_default_walk`, but the row that actually asserts it is the third case of `ms_child_pass_two_seats_one_differs` (mixed card). Add that row to the owner cell.

Not graded (design): the lint's `root-shaped` check on the new `create --root-record texts` subsection of 45-mr.md could trip on ms1-looking example strings; C10 does not warn the implementer, but `--built` with TOOLKIT_DIR would show it.

0 Critical; the plan, TSV and gate otherwise hold: every printed filter and CHANGE needle resolves, every checked output text equals shipped code or the spec.

C / I / M / N = 0 / 1 / 3 / 0
