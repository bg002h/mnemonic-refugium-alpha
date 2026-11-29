architect Claude Opus 5.5 (claude-opus-5-5): 4 answered; 0 prior rulings changed

# Architect W1 s1 I-1/I-2 planted links (Claude Opus 5.5, claude-opus-5-5)

Brief coordinator/briefs/architect-w1-s1-links.md; standing brief architect-standing.md. Head 670797c8e (mr PR #193).
Worktree /scratch/cache/arch-w1-s1-links-wt (detached, uncommitted). Box load 250-320 throughout.
Deliverables: design patch /scratch/cache/arch-w1-s1-links.patch (spec, plan, TRACE, coverage TSV; `git apply` on
670797c8e); code /scratch/cache/arch-w1-s1-links/src.diff (production + wipe.rs unit tests), tests.diff (integration
tests), red-tests-only.diff (what the RED copy ran). Nothing committed or pushed.

## Q1. Errata E-SIT-45 (I-1) and E-SIT-46 (I-2): FOLD-READY
Answer (texts in the patch, §20 after E-SIT-44; body §3.5, §3.7, §15):
- One new text, **ST-LINK-01** (T): `warning: <path> was <what>, and mr-sitting never makes one there: another program or
  person made it, as an attacker does to make mr-sitting overwrite or delete other files; mr-sitting deleted it without
  following or opening it, so no other file was changed`, `<what>` = `a link to <target>` (read_link) or `a file`, then
  ST-UI-01. No may/might/maybe; it names the path, what was there, who makes such a thing, what was done.
- **Acknowledgement**: ST-UI-01 then one answer line, in BOTH modes: the ST-NET-01/ST-LOG-01 mechanism (§3.4; start.rs:34-46),
  not E-SIT-36's hold, which line mode skips (session.rs:217-220 "line mode has no wait"). E-SIT-36's list does not grow.
  End of input there is the existing stop: at start ST-END-03 exit 1, no start screen (§3.7 sentence extended); after
  ST-HB-W1 ST-END-04. **Exit codes unchanged.**
- **E-SIT-45, step 3** (before any input file, pre-TUI, printed as line mode prints): a link at the lock file's path is
  unlinked first and the lock opened with `O_NOFOLLOW` (the open followed a link: a dangling one made its target, run RED);
  at `refugium-sitting`: a folder of this user is wiped + ST-START-01 as before; ANY other entry (link of any kind, file,
  fifo, socket, device) is unlinked, never followed or opened, ST-LINK-01 in place of ST-START-01 (**M-5: ST-START-01 is
  not printed** unless a folder was wiped; its §15 row says "(a folder only)"). Why unlink a file too: mr-sitting never makes
  one there, unlinking never touches another name of it (row ms_start_stale_file_removed with a hard link), and leaving it
  makes the later `mkdir` fail silently (session.rs:261 `Ram::create(&rt).ok()`).
- **A folder of another user** at the path: neither wiped nor used: `runtime_dir()` returns None, so no lock, no stale
  check, and ST-RAM-01 at the start screen with a third `<why>`, `holds refugium-sitting, a folder of another user` (its
  start-screen ST-UI-01 is the acknowledgement). Why: the old wipe zeroes every file of it this user can write (that user's
  files); an honest second user on a shared tmpfs XDG_RUNTIME_DIR makes exactly this folder, so no attacker text; warn and
  go on (memory warn-not-refuse) costs the holder nothing but the plates file.
- **E-SIT-46, every atomic write** (I3 `plates`, I2, I9; wipe.rs `write_atomic`): at `<path>.tmp` a link is unlinked
  (ST-LINK-01); any other entry but a folder is unlinked silently (the honest case: a crash between create and rename leaves
  it; never opening it also keeps a hard link's other name intact, RED row); a folder fails the write with `<os error>`
  `<path>.tmp is a folder`; then `create_new` (O_EXCL). This answers the review's STOP: the only `.tmp` obstacle left that
  "fix the drive" must act on is a folder, and ST-HB-W2/ST-CL-07 now name it. ST-LINK-01 prints after the success text
  (ST-HB-W1, ST-CL-06; I3's before the plate screen, so `Tui::begin`'s clear cannot erase it), then the acknowledgement;
  writing first keeps the hand-back if the holder ends input there (ST-END-04, not a lost session). The one-file wipe
  (E-SIT-21, `Ram::wipe_one`) zeroed through a link at `plates` (run RED): it now unlinks it with ST-LINK-01.
- Brian's ruling binds as given; no prior ruling changed. Tie note: one text for all sites (smaller spec) over per-site texts.

## Q2. Plan rows, TRACE rows, coverage TSV: FOLD-READY
- 11 plan rows, step **S32** (plan §2 paragraph, printed RED command, rows table, definitions under "plan rows", FILTER
  start 12->16, sit_core 20->23, closing 7->8, unit 8->11). Spec §18.2 not touched: plan-w1-sitting-gate.sh check 3 pins
  "expected 112 phase-1-3 rows in the spec". TRACE: the same 11 rows, "(plan row)" in Covers. TSV: 17 new lines, 4 re-quoted
  (lines 68, 109, 115, 116, whose spec sentences changed).
- Rows: start.rs `ms_start_stale_link_removed`, `ms_start_stale_link_eof`, `ms_start_stale_file_removed`,
  `ms_start_lock_link_removed`; sit_core.rs `ms_sit_hand_back_tmp_link_removed`, `ms_sit_hand_back_tmp_file_unlinked`,
  `ms_sit_hand_back_tmp_folder`; closing.rs `ms_sit_closing_tmp_link_removed`; wipe.rs units `ms_runtime_foreign_folder`,
  `ms_ram_put_tmp_link`, `ms_ram_wipe_one_link`. Expected outputs are in the plan definitions and TRACE rows.

## Q3. Fold-ready code: FOLD-READY
- wipe.rs: `foreign_folder`, `st_link_01`, `remove_link`, `enum Stale` + `wipe_stale -> Stale`, `write_atomic ->
  io::Result<Option<String>>`, `Ram::put` likewise, `Ram::wipe_one -> Option<String>`, `Lock::take` O_NOFOLLOW,
  `runtime_dir` owner check. sit.rs: step 3 collects ST-LINK-01s, one ST-UI-01 + `net::ask_line()`, EOF -> ST-END-03 exit 1;
  ST-RAM-01's third why. session.rs: `ack_links` after ST-HB-W1, after ST-CL-06, before a plate screen.
- The reviewer's diffs amended: I-1 diff's owner check moved to `runtime_dir` (a foreign folder now gets ST-RAM-01, not
  `remove_file` -> ST-HARD-02 "Is a directory"); I-2 diff kept (create_new before the closure) plus the pre-open entry rule.
- RED on 670797c8e + tests only (/scratch/cache/arch-w1-s1-links-red), the S32 printed command:
  `10 tests run: 0 passed, 10 failed` (/scratch/cache/arch-links-red.txt), each on its stated reason, e.g.
  `ms_sit_hand_back_tmp_link_removed` "the linked file is untouched" left = the hand-back's bytes; `ms_ram_wipe_one_link`
  left `[0, 0, 0, 0, 0, 0, 0]`; `ms_sit_hand_back_tmp_folder` left `(Is a directory (os error 21))`;
  `ms_start_lock_link_removed` "nothing is made through the link"; `ms_start_stale_file_removed` left = ST-START-01.
  `ms_runtime_foreign_folder` (new function) under the plant `m.uid() != euid` -> `false`: FAIL "another user's folder".
- GREEN: `cargo nextest run --locked -j 6 -p mr-sitting --no-fail-fast` `204 tests run: 204 passed, 0 skipped`;
  `cargo fmt -p mr-sitting -- --check` exit 0; `cargo clippy --locked -p mr-sitting --all-targets --all-features -- -D
  warnings` exit 0. Toolchain cargo 1.85.0 = rust-toolchain.toml.
- **Toolkit manual: no diff.** 46-mr-sitting.md (toolkit 567a8a0f) lists only the texts a holder answers (E-SIT-42's closed
  list): ST-UI-01 (L27-29), ST-HB-W2 (L147), ST-CL-07 (L155) keep their words; ST-LINK-01 and ST-RAM-01 are not answered
  texts. No flag changes. So no `ci/toolkit-manual.rev` move.

## Q4. Gates
- Spec gate on the patched tree: `RESULT: PASS (0 misses)` (/scratch/cache/arch-links-specgate-new.txt; base also PASS).
- Plan gate, plan mode, own CARGO_TARGET_DIR: patched worktree `RESULT: FAIL (34 misses; 947 coverage rows; 112 spec rows;
  163 plan rows; 17 filters; mode plan)` (/scratch/cache/arch-links-plangate-new2.txt); unpatched 670797c8e (a `--shared`
  clone, /scratch/cache/arch-w1-s1-links-base2) `RESULT: FAIL (34 misses; 930 coverage rows; 112 spec rows; 152 plan rows)`
  (/scratch/cache/arch-links-plangate-base.txt). MISS sets identical except the four FILTER lines' counts (12->16, 20->23,
  7->8, 8->11, the new tests): all 34 = 16 FILTER "expected 0" (tests built) + 18 OWNED w1-bi "resolved" = build progress.
  No quote, coverage, row or step miss. FOLD-READY.
- GREEN re-run after all tree switches: `204 tests run: 204 passed` (/scratch/cache/arch-links-green-suite2.txt).

## Findings of my own (not in s1; grades provisional, see open question 1)
- M-a (build; folded in S32): `Ram::wipe_one` (wipe.rs:117-124 at 670797c8e) zeroes through a link at `plates`: RED row
  `ms_ram_wipe_one_link` left `[0, 0, 0, 0, 0, 0, 0]`. Needs a same-uid link inside the 0700 folder made this session plus a
  failed I3 write: Minor (narrower reach than I-1), fixed anyway since the ruling covers it.
- M-b (build; folded): `Lock::take` (wipe.rs:51-57) opens the lock path through a link (`O_CREAT`, no `O_NOFOLLOW`): a
  dangling link makes its target file (RED `ms_start_lock_link_removed`). No byte of an existing file changes: Minor.
- M-c (build; NOT folded, file it): E-SIT-21's texts are erased in the TUI at once (session.rs:1443-1448 then `named` ->
  tui.rs:214-223 ESC[2J). Read only, not run on a pty. ST-PL-01b still tells the right step.
- N-a (plan): §8's prose "`mr-sitting` 114 non-family rows" is stale at 670797c8e (the table holds 125 non-family
  mr-sitting rows; 136 after S32, counted by script); the gate does not read it. Not changed.
- N-b (tooling): plan-w1-sitting-gate.sh:74 defaults CARGO_TARGET_DIR to the shared /scratch/cache/target-w1sit; and two
  trees on one target dir gave a stale count once (papercuts row added).

## Residuals (not decided here; for FOLLOWUPS)
- Links INSIDE the RAM folder at the session's last wipe are skipped (wipe.rs `is_file` test), so `remove_dir` fails and
  ST-HARD-02 names the folder: fail-safe, no ack possible after ST-END-01. Follow-up, not this fold.
- A step-3 ST-LINK-01 is not printed when the run then refuses at the lock (ST-START-02/11: a race only).
- Same-uid swap between check and use (the review's N-2) remains for `wipe_stale` and the `.tmp` check; `O_EXCL` closes it
  for the write itself.
- The review's N-1 (`RuntimeDir` Drop follows links) unchanged; the S32 rows leave no link behind on GREEN.

## Open questions
1. The brief quotes no likelihood test; M-a and M-b are graded Minor by reach alone (same-uid plant; M-b changes no byte).
   The coordinator confirms or regrades. Both are folded in S32 whatever the grade. Nothing is Brian's alone.

## Notes as found
- Base spec gate on 670797c8e: `bash scripts/spec-gate-mr-sitting.sh` -> `RESULT: PASS (0 misses)` (/scratch/cache/arch-links-specgate-base.txt).
- Facts read (670797c8e): stale check sit.rs:108-114 prints ST-START-01 for any entry; wipe.rs:221-243 wipe/wipe_stale;
  write_atomic wipe.rs:170-193 (create+truncate follows a link); callers session.rs:477 (I9), :1722 (I2), wipe.rs:113 (Ram::put);
  Lock::take wipe.rs:47-69 opens `refugium-sitting.lock` with O_CREAT and no O_NOFOLLOW (follows a link; writes nothing);
  Ram::wipe_one wipe.rs:117-124 `zero()` follows a link at `plates` (metadata+open follow).
  Pre-TUI ack precedent: start.rs:34-46 (ST-LOG-01, ST-UI-01, one line), §3.4 "ST-NET-01, then ST-UI-01 (TUI: a key; line
  mode: one line)", §3.7 EOF at the start's ST-UI-01 = ST-END-03 exit 1. E-SIT-36 holds are TUI-only (session.rs:217-220).
- Decision draft: one text ST-LINK-01 for every site; ack = ST-UI-01 + one line in both modes (the ST-NET-01 mechanism,
  not the TUI-only hold, because the ruling requires acknowledgement and line mode has no hold).
- Code written in /scratch/cache/arch-w1-s1-links-wt (wipe.rs, sit.rs, session.rs) + tests (start.rs 4, sit_core.rs 3,
  closing.rs 1, wipe.rs unit 3). Spec patched (§3.5, §3.7, §15 ST-LINK-01/ST-RAM-01/ST-START-01/ST-HB-W2/ST-CL-07, §18.2 11
  rows, §20 E-SIT-45/46): spec gate on patched tree `RESULT: PASS (0 misses)` (/scratch/cache/arch-links-specgate-new.txt).
- Manual (toolkit 567a8a0f 46-mr-sitting.md): lists only answered prompts (E-SIT-42 closed list); ST-UI-01 (L27-29), ST-HB-W2
  (L147), ST-CL-07 (L155) keep their words; no line changes -> no manual diff.
- Build under box load ~320 (fresh target /scratch/cache/arch-w1-s1-links-target).
- Rows moved from spec §18.2 to plan rows (the plan gate pins "expected 112 phase-1-3 rows in the spec",
  plan-w1-sitting-gate.sh check 3); plan S32 + 11 rows + definitions + FILTER counts; TRACE 11 rows; TSV 17 new + 4 re-quoted
  lines (68, 109, 115, 116: their spec sentences changed).
- Observation (read only, not run on a pty; outside this brief): session.rs:1443-1448 prints E-SIT-21's texts (ST-HARD-02,
  "could not write the plates file") with `self.say` BEFORE `self.ui.named(&name, "")`, whose `Tui::begin` (tui.rs:214-223)
  writes ESC[2J and clears the body: in the TUI those lines are erased at once. ST-PL-01b still tells the holder to engrave
  from the screen, so it fails safe: Minor for the coordinator to file. The S32 link warnings do not share it: `ack_links`
  waits on ST-UI-01 before `named`.
- GREEN (worktree, src+tests): `cargo nextest run --locked -j 6 -p mr-sitting --no-fail-fast` -> `204 tests run: 204 passed,
  0 skipped` (/scratch/cache/arch-links-green-suite.txt; base 193 + 11). fmt --check exit 0; `cargo clippy --locked -p
  mr-sitting --all-targets --all-features -- -D warnings` exit=0 (/scratch/cache/arch-links-clippy.txt).
- RED (archive copy /scratch/cache/arch-w1-s1-links-red = 670797c8e + tests only): the S32 printed command ->
  `10 tests run: 0 passed, 10 failed` (/scratch/cache/arch-links-red.txt), each for its stated reason (victim/precious bytes
  lost, target made through the lock link, ST-START-01 for a file, `Is a directory (os error 21)` for the .tmp folder).
- Hazard: plan-w1-sitting-gate.sh:74 defaults CARGO_TARGET_DIR to the shared /scratch/cache/target-w1sit; my first gate
  run used it (killed). All later runs set my own target dir.
- Plant (ms_runtime_foreign_folder, a new function, so its RED is a plant): wipe.rs:39 `m.uid() != euid` -> `false` ->
  `1 test run: 0 passed, 1 failed` panicked "another user's folder"; file restored (cmp equal)
  (/scratch/cache/arch-links-plant.txt). GREEN: PASS in the 204 run.

## Essential files
- /scratch/cache/arch-w1-s1-links.patch (design: SPEC §3.5 L158-185, §3.7 L211-215, §15 L1169-1170/1190/1286/1297, §20
  L1830-1831; PLAN L166-176 S32, L366-376 rows, L480-512 definitions, §8 FILTER lines; TRACE last 11 rows; TSV L68, 109,
  115, 116, 932-948)
- /scratch/cache/arch-w1-s1-links/src.diff, /scratch/cache/arch-w1-s1-links/tests.diff (on 670797c8e)
- patched tree: crates/mr-sitting/src/wipe.rs:30-70 (foreign_folder, st_link_01, remove_link), 220-262 (write_atomic),
  305-345 (Stale, wipe_stale); src/sit.rs:98-170 (step 3), 250-262 (ST-RAM-01 why); src/session.rs:1740-1765 (ack_links)
- agent-reports/whole-diff-w1-sitting-s1.md (I-1, I-2, M-5, STOPs) in the coordinator repo
- /scratch/cache/arch-links-red.txt, /scratch/cache/arch-links-plant.txt, /scratch/cache/arch-links-green-suite2.txt,
  /scratch/cache/arch-links-plangate-new2.txt, /scratch/cache/arch-links-plangate-base.txt

Counts: 4 answered (4 FOLD-READY, 0 STOP); 0 prior rulings changed; 11 RED rows (10 seen failing at 670797c8e, 1 under its plant), all GREEN in 204/204; new findings 0 Critical, 0 Important, 3 Minor, 2 Nit; 1 open question.
