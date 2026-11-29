**⚠ 2 Important (I-1 a binary leg placed in a `src/` unit row cannot compile; I-2 STOP-P5's recommendation drops the line-mode run of the C-1 refusal).**
architect w1t-plan-stops: 4 answered (P2-P5); 0 prior rulings changed

Model: Claude Opus 5.5 (claude-opus-5-5). Head read: 7ced6490a (plan/w1t-tui). Probes in a `git archive` copy under /scratch/cache/arch-w1t-stops.

## Working notes (appended as found)
- Brief names the spec `design/SPEC_w1t_tui.md`; at 7ced6490a it is `design/SPEC_w1t_mr_sitting_tui.md` (2064 lines). Nit, brief only.
- P4 probe 1 (copy, `crates/mr-sitting/src/version.rs` + `#[cfg(test)] mod arch_probe` using `env!("CARGO_BIN_EXE_mr-sitting")`):
  `error: environment variable `CARGO_BIN_EXE_mr-sitting` not defined at compile time` (bin "mr-sitting" test), rc=101.
  So a `src/` unit row cannot name the binary the way `tests/common/mod.rs:14` does. Spec row `ms_w1t_line_plates_password`
  (spec L1325, "then the binary ... ST-END-03, exit 1, the RAM folder wiped") is placed by plan L234 in `src/w1t_tests/plates.rs`.
- P4 probe 2: `current_exe()/../mr-sitting --help` from a bin unit test passes under `cargo nextest run -p mr-sitting` (the bin is built
  for the `sitting_tests` target), but under `--bin mr-sitting` alone cargo builds only the bin's test harness, so a stale binary
  could be run: rejected as a route.
- P4: `crates/mr-sitting/Cargo.toml` has only `[[bin]] path = "src/main.rs"` and `[[test]] sitting_tests` (autotests = false): no
  library target, confirmed. The author's second reason ("changes the crate layout W1's gate checks") I could not find: no
  check in `scripts/plan-w1-sitting-gate.sh`, `scripts/trace-runs-check.py` or `ci/` names mr-sitting's targets. The ruling
  does not rest on it. `trace-runs-check.py` reads only `crates/*/tests` and only `design/TRACE_mr_v0_1.md` rows, so src/
  rows lose nothing there.
- P2 plant (copy, `crates/mr-codec/src/sitting/closing.rs` `IN` made §T10.1's: `handback-sha256` and `card` required, `record`
  and `arg` optional; nothing else changed). `cargo nextest run --locked -p mr-sitting -p mr-codec --no-fail-fast -E
  'test(/closing|i8|ms_close|closing_in/)'`: unmodified `Summary 15 tests run: 15 passed`; planted `Summary 15 tests run: 8 passed,
  7 failed`: `ms_closing_files_roundtrip` (`I8 parses: FileError { line: 1, reason: "this block has no handback-sha256 line" }`),
  `ms_sit_closing_bad_command`, `ms_sit_closing_bad_files`, `ms_w1b_valve_unlocks`, `ms_sit_closing_ready_fail`,
  `ms_sit_closing_tmp_link_removed`, `ms_sit_closing_ready_pass` (each times out waiting for its closing text). Logs:
  /scratch/cache/arch-w1t-stops-p2-base.log, /scratch/cache/arch-w1t-stops-p2.log. The author's reason holds, and more than
  fixtures: W1's `crates/mr-sitting/src/closing.rs:17` `argv(i8)` builds the whole `mr` command from the `arg` lines
  (`tests/closing.rs:105`, `:149` put the card string in `args`); under §T10.1 a no-`hot` I8 has no `arg` line at all, so item 2
  without item 8 leaves W1's check nothing to run.
- `ms_w1b_valve_unlocks` (`tests/closing.rs`, W1b, came with the P1 merge) fails under the plant and is named in neither the spec
  (0 hits) nor the plan (0 hits); plan §5 L365 makes such a test a mid-build STOP. Of the 5 W1b tests the merge added
  (`git diff c67260527 5e30c443 -- crates/mr-sitting`), none is in plan or spec: `ms_w1b_lock_holds_8m`,
  `ms_w1b_sit_locked_at_start` (rootchild.rs), `ms_w1b_signals_spawn_fails` (src/wipe.rs), `ms_w1b_valve_tui_once` (tui.rs L747,
  a pty run that reaches `common::ST_PL_01_C`, so S15's from-the-code rule catches it), `ms_w1b_valve_unlocks`.

## STOP-P2: item 2 (the I8 grammar) in the build order
**Answer: (a), as planned: item 2 is built at S25-S26 with item 8's line-mode half. Spec erratum to §T18's build order.**
Why: the plant above (15/15 pass, 8/15 under §T10.1's grammar alone) shows item 2 cannot land alone: W1's closing check
(`src/closing.rs:17`) reads the old `arg` lines as the whole command, and §T10.1 removes them for a no-`hot` plan. (b)'s shim
would keep a second I8 reader, which §T10.1's "no reader of the old grammar exists" (version stays 1) rules out; rejected.
Changes. Spec §T18 "Build order" (L1482-1483), replace the first sentence's list with:
> Items 1, 3, 16, 19a and 20a (codec and `mr`) first, landable alone; then 2 with 8, 4-12, 19b and 20b (`mr-sitting`; item 2's
> grammar ends W1's closing check, which runs the old `arg` lines as the whole command, so it lands with item 8's line-mode half);
> 13-14 and 19c with the items they document.
Plan §10 STOP-P2: "Ruled (a) (architect 2026-11-18); spec §T18's build order says so." Plan §5 S25 group: add
`ms_w1b_valve_unlocks` (Tests 86 -> 87; it writes an I8 through `write_i8`, `tests/closing.rs:560`). Fold: yes (spec erratum, plan §5, §10).

## STOP-P3: ST-PR-08's `<dir>` and `<file>` (product point, ruled for Brian: FYI)
**Answer: (a). `<dir>` is the folder exactly as mr-sitting names it to the holder: `--dir`'s value as typed, or the name it made,
`practice-<case>` or `practice-<case>-<n>`, with no leading path; `<file>` is the bare file name `refugium-plan-<plan-id>.txt`.**
Why: every path W1 prints is `Path::display()` of the path as given or joined, never canonicalised (`sit.rs:182`, `:204`,
`session.rs:1992` `hand-back written: {}`), so the later lines read `practice-one-seed/refugium-handback-70000007.txt` and the
start line agrees with them; the folder is already in the sentence, so a bare file name is the shortest exact form (tie on
correctness; smaller text wins). The made name is relative to the folder mr-sitting was started in, which is where the holder is.
Spec erratum, §T15.1 ST-PR-08 row (L1133), append to the text cell:
> (`<dir>`: `--dir`'s value as given, or the folder made, `practice-<case>` or `practice-<case>-<n>`, as named in the current
> folder, with no leading path; `<file>`: `refugium-plan-<plan-id>.txt`, the name alone)
Holder-visible forms for `one-seed` (plan-id 70000007, spec L894, L1288): no `--dir`, empty folder:
`practice files go into practice-one-seed: the plan refugium-plan-70000007.txt now; the hand-back and the closing files as the sitting goes on`;
second run there: `... into practice-one-seed-2: ...`; `--dir /x/y`: `... into /x/y: ...`; `--dir ./p/`: `... into ./p/: ...`.
Plan: row `ms_w1t_x_practice_start_body` (L348-350) Expected becomes: "ST-PR-08 is the line above ST-START-06 (after any kept
ST-HARD-01 and its ST-T-12), equal to `practice files go into practice-one-seed: the plan refugium-plan-70000007.txt now; the
hand-back and the closing files as the sitting goes on` with the driver's current folder an empty temp folder; with `--dir <T>`
(an absolute temp path) the same with `<T>` as given; no ST-PR-08 in a non-practice session." The driver hands the session its
current folder as a parameter (no `set_current_dir`). Plan §10 STOP-P3: "Ruled (architect 2026-11-18, FYI Brian)". Fold: yes.

## STOP-P4: where frame rows live
**Answer: (a), frame, seam and unit rows are `#[cfg(test)]` modules under `crates/mr-sitting/src/w1t_tests/`; and no row in
`src/` has a binary leg (I-1).** Spec erratum to §T16's placement sentence.
Why: `Cargo.toml` has `[[bin]] src/main.rs` and no `[lib]` (checked), so `tests/` cannot call `tui::frame` or a seam; W1's
precedent `ms_start_hardening_warning` is at `src/hardening.rs:130`. (b), a library target, makes the session's internals `pub`
for one test convenience and re-cuts a 17-module binary; rejected. The author's other reason (W1's gate checks the layout) is
not borne out (notes above) and is not needed.
**I-1 (Important).** Probe 1: a bin unit test cannot compile `env!("CARGO_BIN_EXE_mr-sitting")`. Spec row
`ms_w1t_line_plates_password` (L1325) is "seam, line mode ...; then the binary ..." and plan L234 puts it in
`src/w1t_tests/plates.rs`: its second leg cannot be built there. Fix, spec erratum to §T16: split the row. L1325 keeps the seam
leg (Run cell ends at `huge holiday`; Expected ends at `(no ST-UI-01 after it)`); new row after it:
> | ms_w1t_line_plates_password_eof | §T14, §T9.2 | line mode: plan-c.txt, stdin ending after ST-PW-01 | ST-END-03, exit 1, the RAM folder wiped |
Plan: the new row at S15 in `tests/w1t_line.rs` (RED: "line mode never prints ST-PW-01"; wrong-way: "the stop at end of input
leaving the RAM folder"), S15's filter and FILTER counts +1, the old row's wrong-way cell drops that clause.
Spec §T16 L1216-1217, replace "the rest in `crates/mr-sitting/tests/`." with:
> frame, seam and unit rows in `#[cfg(test)]` modules under `crates/mr-sitting/src/` (`mr-sitting` has no library target, so its
> integration tests cannot reach `tui::frame` or a seam); pty rows and rows that run the binary in `crates/mr-sitting/tests/`.
> A seam or frame row has no binary leg.
Minor M-1: plan §6's frame driver (L389-391) runs frames only, yet src rows run line mode in process (the line legs of
`ms_w1t_success_screen`, `ms_w1t_success_screen_plate_skipped`, `ms_w1t_line_plates_digest`, `ms_w1t_plates_password_no_ram`, P5's
new legs). Add to that bullet: "The driver also runs line mode in process: stdin bytes in, the stderr lines and the exit code
out, the session's line reader and writer passed as parameters." Plan §10 STOP-P4: "Ruled (a) (architect 2026-11-18)". Fold: yes.

## STOP-P5: unmarked rows whose Expected names the TUI
**Answer: frame rows, as the plan has it, and the two C-1 refusal rows also run line mode (I-2).** Spec erratum marks the Run cells.
Why: §T16 L1214 makes an unmarked row line mode, but "status line", "the screen keeps polling", `s` and `End` exist only in the
TUI (§T10.3 L637-645; line mode re-asks ST-W-L1, §T14 L1019-1021), so the cells were meant as frame. **I-2 (Important):** taking
them to frame alone leaves no row that runs §T10.4's ST-CI-09 refusal in line mode (the only §T10.4 rows are these two, the frame
row `ms_w1t_handback_sha_mismatch` and `ms_w1t_closing_hot_mismatch`; awk over §T16's Covers cells). For
`_only_filled` the unrefused run ends `verify: passed, but seat @2 is only filled`, exit 0 (spec L1266): a line-mode miss of the
refusal is a pass the guard exists to stop. `ms_w1t_wide_check_wrong_seat` needs no line leg: `ms_w1t_line_skip_after_fail`
(L1310) runs its I8 in line mode.
Spec erratum, §T16 Run cells: L1262 starts "frame: plan-c.txt, ..."; L1264 and L1266 start "frame: " and end "; then line mode,
the same, an empty line at ST-W-L1, then `skip`"; their Expected cells end "; line mode: ST-CI-09, then ST-W-L1 again, no run's
lines, no I9; after `skip`: ST-CL-02 and ST-END-01 `Wallet check: skipped: make no deposit until it is done`, exit 0"; L1237
(`ms_w1t_success_screen_plate_skipped`, same class, not in the author's list) starts "frame: " (its Expected already says "line mode
the same"); L1292-1293 (`ms_w1t_practice_library_current`, `ms_w1t_practice_coverage_complete`, in-process) start "unit: ".
Plan: L174-177 and §10 STOP-P5 say "Ruled (architect 2026-11-18): frame rows; the two record-over-seat rows also run line mode
in process (the driver's line mode, M-1)"; their wrong-way cells gain "ST-CI-09 missing in line mode". Fold: yes.

## Other findings
- M-2 (Minor): `ms_w1b_valve_unlocks` missing from plan §5 S25 (above, in the P2 fold). The other four W1b tests: the builder
  lists them from the code at S13/S15/S21/S27 as §5's rules say; none is a §T17 name, so the gate does not see them.
- N-1 (Nit, brief): the spec file is `design/SPEC_w1t_mr_sitting_tui.md`, not `design/SPEC_w1t_tui.md`.
- N-2 (Nit): STOP-P4's "changes the crate layout W1's gate checks" cites no check that exists.
- FYI Brian (product point ruled overnight): P3's printed forms of `<dir>` and `<file>`.

Model: Claude Opus 5.5 (claude-opus-5-5).

## Essential files
- design/SPEC_w1t_mr_sitting_tui.md:1133 (ST-PR-08), 1200-1217 (§T16 opening), 1237, 1262-1266, 1292-1293, 1310, 1325, 1480-1484 (§T18 order)
- design/PLAN_w1t_tui.md:172-177, 234, 282-292, 348-350, 363-375 (§5), 384-391 (§6), 553-576 (§10)
- crates/mr-sitting/Cargo.toml:1-30; crates/mr-sitting/src/closing.rs:17-40; crates/mr-codec/src/sitting/closing.rs:46-60
- crates/mr-sitting/tests/closing.rs:70-80, 560; crates/mr-sitting/tests/common/mod.rs:14

Counts: 0 Critical / 2 Important / 2 Minor / 2 Nit; 4 STOPs ruled (P2-P5), 1 FYI product point (P3)
