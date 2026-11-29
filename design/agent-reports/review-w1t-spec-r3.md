**⚠ r3: 0C/4I/3M/1N**
Claude Sonnet 5.5 (claude-sonnet-5-5), medium effort

# Review r3 (final): W1T spec, whole artifact @acaa101ce (base f1214843)

Gate re-run: `spec-gate-w1t: 113 texts, 71 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.
Also run: every base test name §T17 names resolves in the tree (111 names, none missing); `mr-sitting child --network signet --letters B`
(ST-CL-02's printed command) parses and runs (the printed flags exist: `child --help`); `mr create` with the §T12.6 Cards flags
(`--role extra0=creator:O --role bob=cosigner:C --seat-map O,C --preset none --no-other-cards-on-these-paths`) is accepted by clap and
reaches the `--keys` record check (a full mint needs the generator's extra-seed records: NOT run). `practice`/`glossary` do not exist
in this tree, so no RED row for them could be executed; each RED below is a new or amended row, to be seen failing by the build.

## Fold accounting
Fold r2 (8c5c857d5, Sonnet 5.5 medium) produced 1 I (I-2), 1 M (M-1), 1 N. Earlier text (author Opus 5.5 / fold r1) 3 I, 2 M.
Every r1 and r2 finding I re-read is fixed in the text (r2 I-1..I-5: Cards rule, two-rename undo, rows' expectations, (iv), §T5.2 done test)
except where I-2 below says the undo's own text is missing.

## Important

### I-1 Quit after a §T7.4 rename (before `Hand-back` writes the new file) tells the holder a hand-back "stays" that is not there  [earlier text, §T8 x §T7.4]
§T8: ST-Q-01 "while no hand-back is written", ST-Q-02 "after". After a `y` on ST-BK-04 the file at `<path>` was renamed to
`<path>.replaced-<k>` and the new one is written only "when `Hand-back` is next entered" (§T7.4). The holder who now quits (Ctrl-Q, `y`)
is in "after": ST-Q-02 says "The hand-back <path> stays, for mr-gui", ST-END-04 says "the hand-back <path> is kept (take it to mr-gui to make the
wallet card)". No file is at `<path>`; the only file is `<path>.replaced-<k>`, the hand-back of seeds whose plates the holder was just told
to destroy. A holder who points mr-gui at it builds a card for destroyed seeds and may deposit to it (funds loss). Reachable by: reach
ST-HB-W1, go back, change an answer with a non-empty C, `y`, Ctrl-Q, `y`.
Fix (text, owned by the build; RED row): §T8 add: "ST-Q-02 and ST-END-04 apply only while a file is at the hand-back's path. After a §T7.4
rename of it and before the new one is written, ST-Q-01 and ST-END-03 apply, each followed by `<replaced>`: ` Every file named <path>.replaced-<k> is a
hand-back of seeds that no longer exist: use none of them in mr-gui` (listing each file this session renamed, ascending), and `<replaced>` is empty
otherwise." Row `ms_w1t_quit_after_replaced` (pty): plan-c.txt to ST-HB-W1 with plate SEED C skipped-then-checked as `ms_w1t_back_handback_replaced`,
back, change, `y`; Ctrl-Q, `y` | ST-Q-01 (not ST-Q-02) with the `<replaced>` clause naming `.replaced-1`; ST-END-03 with it; exit 1; `<path>` absent, `<path>.replaced-1` present.
Kind: RED row + text (not a must-decide).

### I-2 ST-BK-06's double-failure variant has no text, and the one its prose implies contradicts ST-BK-06  [fold r2 8c5c857d5, §T7.4]
§T7.4 (fold r2): "if that undo fails too, ST-BK-06 names both paths and `n` is the only key that continues". §T15.1 ST-BK-06 has one `<path>`,
says "nothing is changed" (false here: the closing result stays at `.replaced-<k>`) and offers "press y to try again" (§T7.4 says `y` does not
continue). §T15's rule is "every text a holder sees is in §T15 by id"; the implementer would have to write this text, and the shipped one would be wrong advice.
Fix (text; add to §T15.1, gate counts it): `ST-BK-06b | T | <closing path> was renamed <closing path>.replaced-<k>, then <hand-back path> could not be renamed (<os error>), and the first rename could not be undone (<os error>): the hand-back is as it was and the closing result is now at <closing path>.replaced-<k>; press n to keep the answer from before, then fix the drive`. §T7.4: "...ST-BK-06b names both paths and `n` is the only key that continues (`y` is ignored); `n` leaves the hand-back as it was and no I9 at the closing-out path (End shows ST-CL-02)." Extend `ms_w1t_back_rename_fails_second` with a second leg: the undo seam also read-only | ST-BK-06b, `y` ignored, `n` closes; the I9 at `.replaced-1`; hand-back at its path. Kind: RED row + text.

### I-3 ST-PR-11 says "press s" and is shown in line mode, where `s` is not the command  [author, §T12.8 x §T14]
§T12.8 shows ST-PR-10/ST-PR-11 "on the waiting screen"; line mode prints them too (`ms_w1t_practice_e2e` expects ST-PR-10 in line mode). In line mode a changed
run (any non-empty line at a pre-filled prompt, §T12.2 item 2) reaches ST-W-L1; the holder follows ST-PR-11, types `s`, and §T14 says "any other answer: ST-W-L1 again" (only `skip` skips). Unrunnable advice, reachable.
Fix (text): ST-PR-11 ends "...press s to skip the check and end the practice (line mode: type skip)". Add a line-mode leg to `ms_w1t_practice_changed_banner`: `practice one-seed`, line mode, a non-empty line at ST-PP-01, then `s`, then `skip` | ST-PR-11 holds `type skip`; `s` gives ST-W-L1 again; `skip` ends exit 0. Kind: RED row + text.

### I-4 DESIGN: keys during a closing run are undecided  [author, §T10.2 x §T10.3]
§T10.2 runs on a worker thread and §T10.3 allows `s` "any time before a passing run". Not stated: what `s`, Esc, Ctrl-Q or a size change do while a run is in flight.
If `s` is taken and the run then passes, I9 `result pass` is written and §T5.3 locks while §T10.3 says Skip ended the screen with no I9 (End then shows the wrong form, or both). Ctrl-Q mid-run vs the wipe is likewise unstated.
Options for the architect: (A, recommended) while a run is in flight every key but Ctrl-Q/Ctrl-C is queued and read after the run's I9 is written (a passing run wins: the success screen, queued `s` dropped; after a fail the `s` takes effect); Ctrl-Q opens ST-Q-02 as always and `y` waits for the worker to end, then wipes; (B) `s` cancels the run and no I9 is written. A needs a row `ms_w1t_skip_during_run` (frame, a seam that holds the run open; `s`; release | End is the success screen, I9 `result pass`).

## Minor
- M-1 [fold r2] §T10.2 step 3: `fingerprint(j)` returns `Option` and `paths()` a `Result` (seating.rs L254, L244); a card without the Fingerprints TLV or an Err path is not named as "broken as (i)". Fail-closed is the only sane reading; say it: "a `None` fingerprint or an `Err` path breaks (i)".
- M-2 [earlier] ST-END-04's `<check>` is empty when an I9 `result fail` is at the closing-out path, so a holder quitting after a failed check gets no "make no deposit" line (ST-Q-02 did say it). Add `; the wallet check failed: make no deposit to this wallet` for that case.
- M-3 [earlier] ST-END-04 after a pass still says "take it to mr-gui to make the wallet card"; harmless, but stale after ST-CL-03.

## Nit
- N-1 [fold r2] Header "Status: spec draft 3" (line 3) lists folds through "fold r1"; fold r2 is not named.

Not re-reported: deferred Minors r1 M-1,2,5,6,8,9; r2 M-1..5, N-1. Design remark (ungraded): the Cards rule and §T19.4 mean the success screen's "its key is made from the words" is proved by a 32-bit master fingerprint plus path and letter, not by an xpub on the card (no Pubkeys TLV); settled by R5, wording walk may want "fingerprint".

0C / 4I / 3M / 1N
