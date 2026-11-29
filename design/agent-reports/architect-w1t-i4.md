Model: Claude Opus 5.5 (claude-opus-5-5)

# Architect ruling: W1T r3 I-4 (keys during a closing run)

Brief: `briefs/architect-w1t-i4.md`. Spec read: `/scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md`
at mr `7fa0e36e5` (fold r3 I-1..I-3 already committed there as `4cd2ff7a2`); base `design/SPEC_mr_sitting.md`
(identical to `c4778669f`, checked with `diff`). Every OLD anchor below was checked with `grep -c -F` on that file:
each occurs exactly once (11 anchors, count 1 each). `ST-T-14` occurs 0 times today (free id).

## Ruling (two lines)

Neither A nor B. In the TUI, while a run is in flight the waiting screen reads keys and drops all of them except Ctrl-Q, Ctrl-C, Ctrl-G,
PgUp and PgDn, so no key typed before the result appears acts on it. Ctrl-Q/Ctrl-C `y` stops at once with no I9 for that run, as a signal does. Line mode reads no input during a run.

## Why, and the rejected options

- The decision that settles the rest: the worker thread runs only §T10.2 steps 1-3. It writes nothing to the terminal or
  to disk and hands its `Io` lines and result to the main thread. The main thread draws them and writes I9. With that
  rule, "abandon the run" has a single meaning: the main thread never writes the result. A signal mid-run then writes
  no I9 either. Today the spec does not say which thread writes I9, so a quit or signal mid-run has no defined result.
- Dropping keys rather than queueing them (A): under A a queued Enter would pass ST-CL-03's ST-UI-01, and a second
  Enter would end the session on End. The holder would then never see the success screen. A queued `s` after a fail
  would skip before the holder had read ST-CL-04 and ST-W-07. With dropping, a pass always reaches ST-CL-03 and the
  success screen (the same outcome A gets on a pass). After a fail the holder sees the reason and presses `s` again.
  The key line during a run (new ST-T-14) lists only the keys that work, so a dropped key is not offered.
- Ctrl-Q `y` abandons the run rather than waiting for it: the holder's quit takes effect immediately, nothing gets
  written that the holder never saw, and it behaves like SIGTERM/SIGINT/SIGHUP, which already "stop at once".
  ST-END-04's `<check>` reads the closing-out path as it then is: with no earlier run it says "was not run", and an
  earlier fail stays on disk.
- Rejected, A (queue): explained above. A keystroke would act on a result the holder had not yet seen.
- Rejected, B (`s` cancels, no I9): `api::verify` cannot be interrupted on a Rust thread, so B waits anyway. It
  would also throw away a pass and leave an earlier fail's I9 as the final word.
- Rejected, wait-then-quit on `y`: it writes an I9 after the holder quit, which the holder never sees, and it needs a
  new "quitting when the check ends" state and text.
- Line mode reads its input in order from a pipe, so dropping lines would break scripted input. Instead, a line sent
  during a run is read by the first prompt after it. After a pass that prompt only waits for Enter (any line moves on),
  so a `skip` there does not skip. After a fail the prompt is ST-W-L1, so `skip` works.
- The terminal size during a run: the run carries on regardless. The main loop wakes at least every 500 ms (as
  §T3.2 already promises through §T10.3's poll), reads the size and redraws. Below 80 x 24 only ST-T-02 shows and keys
  follow §T3.2. Once the size is back, the run's lines and result are drawn.
- The step list and runs: Esc is dropped during a run, so the list cannot take the focus mid-run. Also, no run starts
  while the list has the focus. Otherwise a run could start under the list, and Enter on another row would leave the
  waiting screen in the middle of that run.

## Finding folded into this ruling (in scope: `s` in line mode)

- [Minor, author, §T14] Line mode's `skip` always prints ST-CL-02 ("wallet check skipped"), even after a failed run. In
  the TUI, §T10.3 and §T9.5 print no ST-CL-02 after a fail, and End says `failed`. Edit 7 below makes line mode match:
  ST-CL-02 appears only when no I9 is at the closing-out path. No existing row expects ST-CL-02 after a line-mode fail. I
  checked with grep: rows `ms_w1t_line_mode_closing`, `ms_w1t_skip_passphrased` and `ms_w1t_skip_regrow` skip with no I9.

## Exact spec text (anchor, old, new), in file order

### Edit 1: §T4, the `s` row of the key table
OLD:
```
| `s` | the wallet check's waiting screen only: Skip (§T10.3) | nothing | nothing |
```
NEW:
```
| `s` | the wallet check's waiting screen only, while no run is in flight: Skip (§T10.3) | nothing | nothing |
```

### Edit 2: §T4, after the paragraph that ends "Mouse reports are discarded (base §3.7)."
OLD:
```
as this table; those are not counted and do not show ST-D-03. Mouse reports are discarded (base §3.7).
```
NEW:
```
as this table; those are not counted and do not show ST-D-03. Mouse reports are discarded (base §3.7).

While a closing check's run is in flight (§T10.2), the waiting screen takes only Ctrl-Q, Ctrl-C, Ctrl-G, PgUp and PgDn
as this table says; every other key, `s`, Esc and Enter included, is read and dropped (§T10.3). An open overlay takes
its own keys as this table says.
```

### Edit 3: §T4, the key-line paragraph
OLD:
```
ST-T-08 on the waiting screen;
```
NEW:
```
ST-T-08 on the waiting screen (ST-T-14 while a run is in flight, followed by ST-T-05 when the body is taller than its rows);
```

### Edit 4: §T8, first paragraph
OLD:
```
restore, then ST-END-03 (no hand-back written) or ST-END-04 (written), exit 1. SIGINT, SIGTERM and SIGHUP from
another process stop at once, as base §3.5 (no question). Line mode: as the base (end of input stops).
```
NEW:
```
restore, then ST-END-03 (no hand-back written) or ST-END-04 (written), exit 1. SIGINT, SIGTERM and SIGHUP from
another process stop at once, as base §3.5 (no question). Line mode: as the base (end of input stops).

During a closing check's run (in flight, §T10.2): ST-Q-02 carries its `<running>` clause; `n` or Esc closes the
overlay and the run goes on (one that ended while the overlay was open is shown, ST-Q-02 redrawn without the clause
as it ends); `y` stops at once, without waiting for the run: the main thread writes no I9 for it (an I9 of an earlier
run stays as it was), and ST-END-04's `<check>` is read from the closing-out path as it then is. SIGINT, SIGTERM and
SIGHUP during a run, in either mode, likewise write no I9 for it; one that comes during the main thread's I9 write
leaves the atomic write's result (E-SIT-46): the new file whole or the one before it.
```

### Edit 5: §T10.2, the "Each run's result file" paragraph (append one paragraph after it)
OLD:
```
**Each run's result file** (STOP-T2b, decided): every run writes I9 to the closing-out path as its last step, and
```
NEW:
```
**Each run's result file** (STOP-T2b, decided): every run that ends writes I9 to the closing-out path as its last step (a run a stop cuts short writes none, §T8), and
```
And insert, as a new paragraph directly after that paragraph's last line ("path must not exist when the session
starts (ST-START-07), as before."):
```

**The worker and a run in flight** (review r3 I-4): the worker thread runs steps 1-3 and nothing else; it writes
nothing to the terminal or to disk, and hands each `Io` line as it comes, then its result, to the main thread, which
draws the lines (§T3.4) and writes I9. A run is **in flight** from ST-W-04 until the I9 write returns (ST-CL-06 or
ST-CL-07 drawn). What keys do then: §T10.3 (TUI), §T14 (line mode).
```

### Edit 6: §T10.3, the Skip sentence and the keys sentence
OLD (a):
```
`s` (Skip), any time before a passing run, a failed run included: the screen ends with no further check.
```
NEW (a):
```
`s` (Skip), any time before a passing run while no run is in flight, after a failed run included: the screen ends with no further check.
```
OLD (b):
```
ST-END-01 with its `failed` result and without ST-CL-02 (§T9.5). Esc, Ctrl-G, Ctrl-Q, PgUp, PgDn: §T4; going back from the waiting screen and returning starts
it again (the last-read memory cleared).
```
NEW (b):
```
ST-END-01 with its `failed` result and without ST-CL-02 (§T9.5). Esc, Ctrl-G, Ctrl-Q, PgUp, PgDn: §T4; going back from the waiting screen and returning starts
it again (the last-read memory cleared).

**While a run is in flight** (§T10.2; review r3 I-4): the closing-in path is not polled, so a closing file written
meanwhile is read at the first poll after the run, by the rule above. The main thread waits on stdin and on the
worker's lines for at most 500 ms at a time, reads the terminal size after each wake (§T3.2) and redraws; the key line
is ST-T-14. On the waiting screen itself Ctrl-Q and Ctrl-C open the quit overlay (§T8), Ctrl-G the glossary, PgUp and
PgDn scroll the body; every other key, `s`, Esc and Enter included, is read and dropped: it does nothing, then or
later. Bytes still unread on stdin when the run ends are read under this rule before ST-CL-06 or ST-CL-07 is drawn, so
no key pressed during a run acts on its result: a passing run always shows ST-CL-03 and its ST-UI-01, and after a
failed run `s` is taken from the next key on. Below 80 x 24 the run goes on: ST-T-02 alone, keys as §T3.2; the run's
lines and result are drawn when the size is back. The poll and a run go on under the quit overlay and the glossary;
while the step list has the focus the closing-in path is not polled, so no run starts until Esc gives the focus back
to the waiting screen (and Esc is dropped during a run, so the list never takes the focus in one).
```

### Edit 7: §T14, line mode's `skip`, and input during a run
OLD:
```
`skip`, ASCII case folded, trimmed: no
check, ST-CL-02; any other answer: ST-W-L1 again), in place of base ST-CL-01's `ready`/`later`; practice pre-fills
```
NEW:
```
`skip`, ASCII case folded, trimmed: no
further check, then ST-CL-02 iff no I9 is at the closing-out path (after a failed run its `result fail` stays and `End`
says `failed`, §T9.5); any other answer: ST-W-L1 again), in place of base ST-CL-01's `ready`/`later`. Line mode
reads no input while a run is in flight (§T10.2): a line sent during it is read, in order, by the first prompt after
the run's texts; after a pass that prompt only waits for Enter (any line goes on), so a `skip` sent during a passing run does not skip; practice pre-fills
```

### Edit 8: §T15.1, a new row directly after the ST-T-13 row
OLD (anchor, the start of the existing row; leave the row as it is):
```
| ST-T-13 | T |
```
NEW (insert this row on the line after the whole ST-T-13 row):
```
| ST-T-14 | T | `checking the wallet card  Ctrl-G: glossary  Ctrl-Q: quit` (the key line while a run is in flight, §T10.3; 55 characters, 74 with ST-T-05) |
```
(Widths are measured with `wc -c`. The text is 55 bytes and ST-T-05 is 19, so the key line fits W = 80 uncut. A
longer draft that named `s` and Esc measured 91 and would have lost `Ctrl-Q: quit` to the cut at W.)

### Edit 9: §T15.1, ST-Q-02 gains `<running>`
OLD:
```
mr-sitting wipes the seeds from its memory and deletes the plates file. <check>`
```
NEW:
```
mr-sitting wipes the seeds from its memory and deletes the plates file. <check><running>` (`<running>`: `; the check now running stops, and no result of it is written` while a closing check's run is in flight, §T8, else empty)
```
(Leave the existing `(`<check>`: …)` fill description that follows on that row as it is.)

### Edit 10: §T18, a new item (the next free number; 17 at `7fa0e36e5`, after item 16)
```
17. The run in flight (§T10.2, §T10.3, §T8, §T14; review r3 I-4): the worker writes nothing to the terminal or disk
    and hands its lines and result to the main thread, which writes I9; the in-flight key rule and the stdin drain
    before ST-CL-06/ST-CL-07; no poll during a run or under the step list's focus; Ctrl-Q `y` abandons the run;
    ST-T-14 and ST-Q-02's `<running>`; line mode's `skip` with ST-CL-02 only with no I9. A run-hold test seam (a
    test seam, not in the binary's flags, as base row `ms_start_hardening_warning`'s): the worker, once steps 1-3
    return, waits for the test's release before it hands over its result. Rows `ms_w1t_keys_during_run_pass`,
    `ms_w1t_keys_during_run_fail`, `ms_w1t_quit_during_run`, `ms_w1t_run_ends_under_quit`,
    `ms_w1t_resize_during_run`, `ms_w1t_no_poll_during_run`, `ms_w1t_no_run_under_step_list`,
    `ms_w1t_line_skip_during_pass`, `ms_w1t_line_skip_after_fail`.
```

### Edit 11: §T21, append to the "It does not check:" paragraph
OLD (the paragraph's end):
```
text this delta should change was found (the author's reading of base §3.7, §5, §7, §8, §15, §18).
```
NEW:
```
text this delta should change was found (the author's reading of base §3.7, §5, §7, §8, §15, §18); a quit, a
signal or a real terminal resize during a run on the binary (the run-hold seam is not in the binary, so the
in-flight rows are frame rows; a signal mid-run has no row, and its rule rests on §T10.2's worker rule).
```

## RED rows (§T16, append to the table; "held" = the run-hold seam of §T18 item 17 holds the run open)

| Row | Covers | Run | Expected |
|---|---|---|---|
| ms_w1t_keys_during_run_pass | §T10.3, §T4 (r3 I-4) | frame: plan-c.txt to the waiting screen, run held; the test writes the I8 of `ms_w1t_wide_check_no_hot`; once ST-W-04 is drawn: `s`, Esc, Enter, Enter; then the release; then Enter | while held: key line ST-T-14, the waiting screen shown, the step list without the focus, no `End`, no file at the closing-out path; after the release: ST-CL-06, ST-CL-03 and ST-UI-01 on the waiting screen (not `End`), every row before `End` marked `=`; after the last Enter: the success screen on `End`; no ST-CL-02 anywhere; I9 `result pass` |
| ms_w1t_keys_during_run_fail | §T10.3 (r3 I-4) | frame: plan-c.txt, passphrase `b`, to the waiting screen, run held; the I8 of `ms_w1t_wide_check_wrong_seat`; at ST-W-04: `s`; the release; then `s` | after the release: ST-CL-06, ST-CL-04, ST-W-07, the waiting screen open with key line ST-T-08, no `End`; I9 `result fail`; after the second `s`: `End` with ST-END-01 `Wallet check: failed: make no deposit to this wallet`, no ST-CL-02; exit 0 at its Enter |
| ms_w1t_quit_during_run | §T8 (r3 I-4) | frame: plan-c.txt to the waiting screen, run held, the I8 of `ms_w1t_wide_check_no_hot` (a run that would pass); at ST-W-04: Ctrl-Q, `n`, Ctrl-C, `y`; the test then releases the run. Second leg: the I8 of `ms_w1t_wide_check_wrong_seat` run to its fail (I9 `result fail`, its bytes kept), then a new I8 (a different mtime) whose card was minted with C's key under passphrase `b`, run held; at ST-W-04: Ctrl-Q, `y`; then the release | first leg: ST-Q-02 with `The wallet check is not done: …` followed by `; the check now running stops, and no result of it is written`; after `n` the waiting screen with key line ST-T-14; after `y` the stop: ST-END-04 with `; the wallet check was not run: run it before any deposit, as mr-gui lists it`, exit 1; after the release no file at the closing-out path and no `<closing-out>.tmp`; the hand-back kept. Second leg: ST-Q-02 with `The wallet check failed: make no deposit to this wallet` and the `<running>` clause; ST-END-04 with `; the wallet check failed: make no deposit to this wallet`; exit 1; after the release the I9 at the closing-out path is byte-identical to the failed run's (`result fail`) |
| ms_w1t_run_ends_under_quit | §T8, §T10.3 (r3 I-4) | frame: plan-c.txt to the waiting screen, run held, the I8 of `ms_w1t_wide_check_no_hot`; at ST-W-04: Ctrl-Q; the release with the overlay open; then `n` | after the release, with the overlay still open: ST-Q-02 redrawn with `The wallet check passed` and no `<running>` clause; I9 `result pass`; after `n`: ST-CL-03 and ST-UI-01 on the waiting screen, every row before `End` marked `=` |
| ms_w1t_resize_during_run | §T3.2, §T10.3 (r3 I-4) | frame: plan-c.txt to the waiting screen, run held, the I8 of `ms_w1t_wide_check_no_hot`; at ST-W-04: the frame at 79 x 24, `s`; the frame at 80 x 24; the release; the frame at 80 x 24 | at 79 x 24: only ST-T-02 at row 1; at 80 x 24 while held: ST-W-04, ST-W-05 and the card form's lines so far, key line ST-T-14; after the release: ST-CL-06, ST-CL-03, ST-UI-01, no `End` (the `s` did nothing); I9 `result pass` |
| ms_w1t_no_poll_during_run | §T10.3 (r3 I-4) | frame: plan-c.txt, passphrase `b`, to the waiting screen, run held; the I8 of `ms_w1t_wide_check_wrong_seat`; while held the test writes a new I8 (a different mtime) whose card was minted with C's key under passphrase `b`, then waits 1.5 s; the release; no key | while held: one ST-W-04 only, no second run's lines; after the release: the first run's ST-CL-06, ST-CL-04, ST-W-07; then, with no key, within 1 s, the second run: its lines, ST-CL-06, ST-CL-03; I9 `result pass` |
| ms_w1t_no_run_under_step_list | §T10.3 (r3 I-4) | frame: plan-c.txt to the waiting screen; Esc (the list takes the focus); the test writes the I8 of `ms_w1t_wide_check_no_hot`, waits 1.5 s; then Esc; no key | while the list has the focus: no ST-W-04, no file at the closing-out path, the key line ST-T-04; after Esc, within 1 s: ST-W-04 and the run; ST-CL-03; I9 `result pass` |
| ms_w1t_line_skip_during_pass | §T14 (r3 I-4) | line mode: plan-c.txt; the I8 of `ms_w1t_wide_check_no_hot` written before ST-W-L1; stdin at ST-W-L1: an empty line, `skip`, an empty line | ST-CL-06, ST-CL-03, the success screen's lines on stderr (§T9.5's line mode); no ST-CL-02; ST-W-L1 printed once only; I9 `result pass`; exit 0 |
| ms_w1t_line_skip_after_fail | §T14 (r3 I-4) | line mode: plan-c.txt, passphrase `b`; the I8 of `ms_w1t_wide_check_wrong_seat` written before ST-W-L1; stdin at ST-W-L1: an empty line, `skip`, an empty line | ST-CL-06, ST-CL-04, ST-W-07 with its line-mode ending, ST-W-L1 again; after `skip`: no ST-CL-02; ST-END-01 `Wallet check: failed: make no deposit to this wallet`; I9 `result fail`; exit 0 |

Each row fails on code built to today's spec text, for a separate reason:
- Under today's text `s` is taken "any time before a passing run", so in `keys_during_run_pass` and `keys_during_run_fail`
  the `s` (or Enter) takes effect.
- No `<running>` clause or abandon rule exists, so `quit_during_run` has nothing to match.
- ST-T-14 does not exist, so `resize_during_run` has no key line to find.
- No rule stops polling during a run or under the step list, so `no_poll_during_run` and `no_run_under_step_list` can
  start a run early.
- §T14 prints ST-CL-02 after a fail, so `line_skip_after_fail` fails.
- `line_skip_during_pass` already holds under today's text, because line mode reads input in order. It is kept as the
  line-mode statement's row, not as a RED proof. The fold should mark it so in the build's RED list, and it must still
  be seen failing once against the fault planted in the build: ST-W-L1 read while a run is in flight.

## Open questions (none blocking; no Brian STOP)

- The two new holder texts (ST-T-14, ST-Q-02's `<running>`) go to the wording walk like every §T15.1 text. This ruling
  sets what happens, not the final wording.
- Line mode: is ST-UI-01 printed after ST-CL-03? §T10.2 says it is ("then ST-UI-01; Enter: `End`"), but base E-SIT-33
  says line mode has no such wait. `ms_w1t_line_skip_during_pass` gives enough lines to pass either way. The author
  should say which reading is meant (Minor, not graded here).
- Non-gating secret-handling follow-up (operator ruling 2026-08-27): when Ctrl-Q `y` or a signal exits mid-run, the
  worker's `Zeroizing` buffers (seed words, passphrases from RAM) are never dropped, because the process exits without
  running other threads' destructors. The base signal stop already behaves the same way. Log it as a FOLLOWUPS
  Minor/Nit with that reproduction.

## Essential files

- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:147-169 (§T4 table, key line)
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:324-334 (§T8)
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:426-477 (§T10.2, "Each run's result file")
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:478-500 (§T10.3)
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:819-827 (§T14)
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:837-866 (§T15.1 ST-T-*, ST-Q-02)
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_w1t_mr_sitting_tui.md:1151-1207 (§T18), 1348-1371 (§T21)
- /scratch/cache/wt-mr-w1t-spec/design/SPEC_mr_sitting.md:160-192 (base §3.5 stop and wipe), 201-245 (base §3.7)

0C / 0I / 1M / 0N (the Minor, line-mode `skip` after a fail printing ST-CL-02, is folded into Edit 7; I-4 itself is ruled, not re-graded)
