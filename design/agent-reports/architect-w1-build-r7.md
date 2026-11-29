architect w1-build-r7: 2 answered; 0 prior rulings changed (Q1: 4 S25 REG pty rows, 6 paths to the review; Q2: 3 manual-page readings CONFIRMED; Claude Opus 5.5, claude-opus-5-5)

# Architect (Claude Opus 5.5, claude-opus-5-5): W1 build r7 (Q1 S25 pty rows; Q2 S27-S31 readings)

Head 0e152eaad (origin/build/w1-sitting). Copy /scratch/cache/arch-w1-r7 (detached worktree).

## Working notes (appended as found)
- 08:55 Q2 poll: builder worktree at aae12fe45 (S26 RED), build report L346-355 = Resume 10 S26 readings (ruled by r6, Q2 08:31). Nothing new.
- Q1 code read at 0e152eaad: verify's TUI result path sit.rs L316-333 (result `print!` after `drop(tui)`; refusals said after `run()`),
  tui.rs L16-18 (enter/leave sequences), L31-43 `restore_terminal`, L171-175 panic hook chained before mr_cli's (main.rs L157),
  L188-212 `draw` (no ST-UI-03 when `verify`), L336-339 `hold`, L444-502 `pl17_lines` (root: `pre` 19, `the mask` in words 1-2),
  session.rs L1418-1420 (`root` flag from `Kind::Root`), L615-651 (root live dice 237, rolls kept), wipe.rs L353-385
  `stop_on_signal` (restore first, then wipe, ST-END-03/04, `_exit(1)`). Hold call sites session.rs L574 (K11/K12), L746
  (ST-HOT-03), L757 (ST-HOT-04), L1055 (ST-BR-06/-10), L1207 (ST-PP-06), L1329 (ST-PL-04), L1342 (ST-PL-05/-06) = E-SIT-36's
  list exactly. End screen: one `self.ui.screen()` at session.rs L1724 before ST-HB-W1 (L1739); no `named`/`screen` after it.
- Term (tests/common/mod.rs L645-780) ignores `ESC[?1049h/l`, so "on the terminal after the restore" must be read from the bytes
  (text after the last `ESC[?1049l`), as ms_tui_restores_terminal does.
- Q1 rows drafted in the copy (tests/tui.rs +4 rows, common/mod.rs `Pty::pid`); plan table/defs/FILTER 4->8 and TSV owner cells
  (L135, L901, L902, L910, L919) patched. Spec gate on the patched copy: `RESULT: PASS (0 misses)` (spec unchanged).

## Q1. S25's unrowed TUI paths: which get a row (ruled)

Test for "needs a row": a result or a run-ending text the holder must see is at stake (a check's result, a final status
line, the terminal left usable), or a holder-visible text whose form the spec fixes and that only one branch builds. Texts
already rowed in line mode whose TUI risk is only layout go to the whole-diff review, with the machine check named.

Rowed (4 REG plan rows, `tests/tui.rs`; they pass on S25's code and each is shown failing under its plant):
1. `ms_tui_verify_after_restore`: r6's open point. ST-V-02/-03 (match), ST-V-04 (mismatch) and ST-V-09 (Ctrl-C) must be in
   the bytes after the last `ESC[?1049l`; a result printed inside the alternate screen is erased by the restore, so the
   holder sees no result (a check that reports nothing). Also no ST-UI-03 anywhere, termios restored, exits 0/1/1.
   Plant: sit.rs L324-328 prints before `drop(tui)`.
2. `ms_tui_root_dice_hand_bits`: r6's open point. The `the mask` forms come from one branch (tui.rs `pl17_lines` `root`,
   fed by session.rs L1418-1420); the 24 lines are the holder's hand check of the root's entropy. The test builds them from
   `0000 ‖ mask_of_letters(B,D) ‖ rolls` independently (spec §9.1 L591). Plant: `false` for the `Kind::Root` test.
3. `ms_tui_session_end`: the holds' mechanism (one site, ST-PL-04, a plate check's result), the end screen (one unnamed
   screen, ST-HB-W1 on line 1, ST-END-01), and the normal-end restore with ST-END-02 (the hand-back path) after it. Plant:
   `Tui::hold` returns without reading.
4. `ms_tui_signal_restores`: §3.7 "every exit path (… signal …)": SIGTERM at the method screen leaves the terminal restored
   and ST-END-03 after the restore. Plant: no `restore_terminal()` in `wipe::stop_on_signal`.

Whole-diff review (no row), each with its check:
- The other six hold sites (K11/K12, ST-HOT-03, ST-HOT-04, ST-BR-06/-10, ST-PP-06, ST-PL-05/-06): `grep -n 'self.hold()'
  crates/mr-sitting/src/session.rs` must give exactly E-SIT-36's texts (7 sites at 0e152eaad: L574, L746, L757, L1055,
  L1207, L1329, L1342); the mechanism is row 3's.
- ST-HB-W2's retry screen and the closing check on the end screen: the same one-screen code as row 3 (session.rs L1724
  `screen()` once; no `named`/`screen` call on the path from L1724 to ST-END-01, L333): review greps that; each text is
  rowed in line mode (S20 rows, ST-HB-W2's rows). The closing result stays on screen because ST-END-01 waits.
- A root's live dice keys: the same `dice_live` as the key's (n = 237 the only difference, session.rs L624); row 2 drives it to
  ST-D-04 at 237.
- The panic hook's restore: no public way to cause a panic in `sit`; tui.rs L171-175 chains `restore_terminal` before the
  previous hook (mr_cli's, main.rs L157), so the internal-error line prints after the restore. Review reads it.
- `verify`'s other screens (ST-BR refusals at ST-V-01 in the TUI): row 1 covers the screen kind; texts are S22's rows.

### Q1 runs (copy /scratch/cache/arch-w1-r7 at 0e152eaad + `/scratch/cache/arch-w1-r7-tui-rows.diff`; logs /scratch/cache/arch-w1-r7-logs/)
Command each time: `cargo nextest run --locked -p mr-sitting --no-fail-fast -E 'test(/^tui::/)'`.
- GREEN, unmodified code (`tui-green.txt`): `8 tests run: 8 passed, 182 skipped` (the S24 four and these four).
- Plant A (`plantA.diff`: sit.rs verify prints before `drop(tui)`; session.rs `pl17_lines(…, false)`; wipe.rs no
  `restore_terminal()`), `plantA.txt`: `8 tests run: 5 passed, 3 failed`:
  `ms_tui_signal_restores` `no leaving sequence in "…\u{1b}[?1049h…"`; `ms_tui_verify_after_restore` `ST-V-02/ST-V-03 not
  after the restore`; `ms_tui_root_dice_hand_bits` `no "word 1: 00001010000 from letter A and the mask" on the root's words
  screen`. The other five pass (the plants are independent).
- Plant B (`plantB.diff`: `Tui::hold` returns `Some(())` after ST-UI-01), `-E 'test(/^tui::ms_tui_session_end$/)'`
  (`plantB.txt`): `1 test run: 0 passed, 1 failed`: `waiting for ST-PL-04 and ST-UI-01; the terminal shows: hand-back
  written: …/hb` / ST-END-01 (the hold did not wait; the end screen replaced ST-PL-04).
- `cargo fmt -p mr-sitting --check` 0; `cargo clippy --locked -p mr-sitting --tests -- -D warnings` exit 0.
- Design patch `git apply --check` on a fresh `git archive 0e152eaad design`: OK; code diff on `git archive 0e152eaad
  crates/mr-sitting/tests`: OK.
- One learning for the builder: key B's screen name is `Seed B (alice, creator), grown from root 1` (line 1 is matched by
  prefix in the row).

## Q2. Builder readings S27 on (E-SIT-45 on)
- 09:25 poll: builder at bf6aef4d3 (merged 0e152eaad; S27 GREEN 9c8a216dc, S28 goldens, S26-1 fold 7b0c46985, E-SIT-43 RED
  bf6aef4d3). Build report L359-363 "S27 GREEN and S28 goldens": no reading, "Rows waiting" unchanged (both now ruled by r6's
  fold). Nothing to rule.

## Q1 what changes (fold needed: yes; design patch + one code diff)
- Patch `/scratch/cache/arch-w1-r7.patch` (plan + TSV, no spec change: rows only, no holder text): plan §3 table +4 rows
  (Kind `REG (plan row)`, step S25, the plant in the wrong-implementation cell); §3 row definitions (one bullet with the four
  rows and the "after the restore = bytes after the last `ESC[?1049l`" rule); S25's step text "After it, the four S25 REG
  rows (section 3), each shown failing under its plant."; `FILTER mr-sitting 8 0 test(/^tui::ms_/)` (was 4). TSV owner
  cells: "Every exit path …" + ms_tui_session_end, ms_tui_signal_restores; E-SIT-36 holds and the one-screen sentence
  `covered by ms_tui_session_end, S25`; E-SIT-38 verify TUI `covered by ms_tui_verify_after_restore`; E-SIT-41
  + ms_tui_root_dice_hand_bits.
- Code for the builder (test only, own commit before its next step; RED = each plant's run, pasted in the build report):
  `/scratch/cache/arch-w1-r7-tui-rows.diff` (tests/tui.rs four rows and helpers `after_restore`, `start_verify`,
  `pl17_root`; tests/common/mod.rs `Pty::pid`); plants `/scratch/cache/arch-w1-r7-logs/plantA.diff`, `plantB.diff`. The
  builder adds the four TRACE rows (Rule cells = the plan definitions).

## Gates (Q1 patch)
- `bash scripts/spec-gate-mr-sitting.sh` on the patched copy (`spec-gate.txt`): `RESULT: PASS (0 misses)`.
- `bash scripts/plan-w1-sitting-gate.sh`, plan mode, BUILD = the copy at 0e152eaad's code (test diff removed for the runs):
  head's design (`plan-base.txt`): `RESULT: FAIL (25 misses; 930 coverage rows; 112 spec rows; 148 plan rows; 17 filters; mode
  plan)`; patched (`plan-q1.txt`): `RESULT: FAIL (25 misses; 930 coverage rows; 112 spec rows; 152 plan rows; 17 filters;
  mode plan)`; sorted MISS lines identical (`diff` empty): no new miss. The 25 = 16 FILTER now-counts of built steps + 9 OWNED
  ids resolved (build progress; r6 had 18 at 086bbd022).

FOLD-READY: Q1
- 09:38 poll: builder at 9cc0149c2 (E-SIT-43 GREEN 209e3d7ae, E-SIT-44 00bc2efc4, S29 parity job 9cc0149c2). Build report
  L364-375 "Fold applied: architect r6" and "S29": "Rows waiting: none"; no reading recorded. Nothing to rule.
- 09:55 poll: builder at 19452287a ("Resume 11": S30 toolkit manual, draft toolkit PR 167, gate, FOLLOWUPS closures).
  "Readings (Resume 11, for the review; not holder-visible prints, a manual page)", build report L382-385, ruled against
  spec §21 item 15 (E-SIT-42, L1845-1857) and the page as written (`/scratch/cache/wt-tk-w1-sitting/docs/manual/src/40-cli-
  reference/46-mr-sitting.md`, read only):
  - (1) Flags tables `| Flag | Purpose |`, the purpose = clap's help line; `--from`'s values in one cell; `-h, --help` rows.
    **CONFIRMED**: 44-mk-cli.md L32 has that header (E-SIT-42 "takes 44-mk-cli.md's form") and L655 lists `--help`; item 15
    says "each flag with its clap help as `--help` prints it", and `--help` prints `-h, --help  Print help`.
  - (2) `**ST-xx:**` labels over a blockquote with `<`/`>` escaped; ST-NET-02/-03 one block; ST-BR-08 with Q4 spliced;
    ST-HOT-02 as `<the error's text> Try <12 or 24> words? (y/n)`; ST-PL-10's fill unexplained; ST-D-01's line-mode note;
    item 15's order. **CONFIRMED**: item 15 names "ST-NET-02 with ST-NET-03"; ST-BR-08's §15 form (L1213) is `this seed has
    12 words. ` + Q4 + ` Was word 1 …`, and the page's text = that with Q4 (L1359), = session.rs L1037; ST-HOT-02's §15 form
    (L1242) is "the error's text (K9), then ` Try <12 or 24> words? (y/n)`"; item 15 asks the texts "verbatim with their
    `<…>` fills", no gloss; ST-D-01's note is §15 L1218's own parenthesis; item 15's list is the ruled run order.
  - (3) `child` has no `### What it asks`, one sentence "`child` asks nothing of its own: its prompts are `mr child`'s."
    **CONFIRMED**: item 15 gives `What it asks` to `sit`, `verify` and `root` only and says "`child` none of its own (its
    prompts are `mr child`'s)"; the sentence is that parenthesis (no new fact).
  No erratum (all confirmed).

FOLD-READY: Q2 (through S30)
- 10:00 poll: builder at 25bbe0060 ("Resume 11 gate result, resume-at"), build report L389-394: no reading; gate `--built
  --full` `RESULT: FAIL (2 misses; … 148 plan rows …; mode built)` = `w1-bi-12`, `w1-bi-15` (close at S31); "Resume at: nothing
  in S0-S30 left". Note for the coordinator: this fold's four S25 REG rows (152 plan rows) are not in that build; the next
  builder resume writes them (the code diff, the TRACE rows, the plants' runs) and the `--built` gate's FILTER `tui` count
  then expects 8.
- 10:21 / 10:24 polls: builder still at 25bbe0060 (= origin/build/w1-sitting); no change to the build report since 10:00.
  Both deliverables `git apply --check` OK on a fresh `git archive 25bbe0060` too (plan, TSV, spec, tests/tui.rs and
  tests/common/mod.rs unchanged 0e152eaad..25bbe0060, so the gate runs above stand).

## Stop
10:24: Q1 done and folded-ready; the builder's last reading (Resume 11, ~09:54) is ruled; no new reading for 30 minutes and
the builder reports "nothing in S0-S30 left". S31 readings, if any, need a fresh dispatch.

## FYI Brian (holder-visible wording ruled)
None changed. Q2's three readings are on the toolkit manual page and all CONFIRMED as written.

## For the coordinator
- Fold: apply `/scratch/cache/arch-w1-r7.patch` (design/ only). A builder resume then applies
  `/scratch/cache/arch-w1-r7-tui-rows.diff` in its own commit, adds the four TRACE rows (Rule = the plan definitions), runs
  each plant once (`/scratch/cache/arch-w1-r7-logs/plantA.diff`, `plantB.diff`) and pastes the failures, then the `--built`
  gate (FILTER tui now 8).
- The builder's stale-stamp observation (build report L392: `version_stamp` and `ms_cli_args_and_version` fail when the
  binary was built at an older HEAD) is for the mutation gate: rebuild the final head, don't trust the stamp.

## Essential files
- /scratch/cache/arch-w1-r7.patch (plan L141-142, L345 +4 rows, L437 +definitions, L760 FILTER; TSV 5 owner cells)
- /scratch/cache/arch-w1-r7-tui-rows.diff (tests/tui.rs L354-642 at the patched copy; tests/common/mod.rs L862-865)
- crates/mr-sitting/src/sit.rs:316-333; src/tui.rs:16-43, 171-175, 188-212, 336-339, 444-502; src/session.rs:1418-1420,
  1724-1739; src/wipe.rs:353-385 (at 0e152eaad)
- design/SPEC_mr_sitting.md:185-216 (§3.7), 617-624 (E-SIT-41), 1845-1857 (§21 item 15)

Counts: 2 questions answered (Q1: 4 rows ruled, 6 paths to the review; Q2: 3 readings, 3 confirmed, 0 replaced, no new
erratum); 0 prior rulings changed; 0 Critical, 0 Important.
