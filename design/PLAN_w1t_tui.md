# PLAN: W1T build — the `mr-sitting` TUI, practice mode, the wider closing check, the sealed plates file

Slim build plan for `design/SPEC_w1t_mr_sitting_tui.md` (draft 3, spec head c67260527: the walk-folds review's I-1 folded), the delta over W1
(`design/SPEC_mr_sitting.md`, "the base"). Step order, RED rows with expected output and the wrong implementation each catches,
a spec-sentence coverage map, the tests that change, and a gate. The spec decides every text, exit code and expected output; where
plan and spec disagree the plan is the defect. Plan author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-18.

Status: for review. Open questions to the coordinator are section 10 (STOP-P1 … STOP-P6); the plan is written to the recommendation
of each and says which step it touches. The plan decides no product point: it names no holder-visible text, key, order or layout
that the spec does not give, and where a row needed a fill the spec leaves open the row asserts only what the spec says (STOP-P3).

**Class A + B (by judgement; no diff exists yet, so `scripts/review-class.sh` cannot be run).** A: `crates/mr-cli/src/` help text
(`--hot-record`, S4), `mr-sitting`'s every printed text; B: `crates/mr-codec/src/hotrecord.rs`, `app/verify.rs` (the card form reads a
passphrase), `crates/mr-codec/src/sitting/sealed.rs` (AES-256-GCM seal of the plates file, PBKDF2 key from the plates password),
`crates/mr-sitting/src/` (makes seeds from typed draws, prints them, writes the sealed plates file and the hand-back, checks the wallet
card). The whole-diff review (`agent-reports/whole-diff-mr-w1t.md`) is mandatory, by a model other than the builder; the coordinator runs
`coordinator/scripts/mutation-gate.sh <worktree> origin/master` before it (not part of this plan's gate).

## 1. Inputs, base and tools

- Spec: all of it (§T1-§T21); its gate `scripts/spec-gate-w1t.sh` (15 checks, header) is run by this plan's gate first and stays green
  (147 texts, 118 rows, 21 build items). The base `design/SPEC_mr_sitting.md` stays normative where the delta does not replace it.
- Code base: this branch `plan/w1t-tui` is cut from `origin/design/w1t-tui-spec` at c67260527. The spec's base was `build/w1-sitting`
  c4778669f; W1 has since merged to master (`crates/mr-sitting` is in this tree), and master holds 22 commits this branch lacks, among them
  W1b (the memory lock: `crates/mr-sitting/src/valve.rs`, the changed `hardening.rs`, `wipe.rs`, `main.rs`, `tui.rs` and tests `closing.rs`,
  `rootchild.rs`, `tui.rs`, `walk.rs`). STOP-P1 asks the coordinator to merge `origin/master` into `plan/w1t-tui` before the build is cut;
  the plan reads either way (S0 checks which). The build branch is `build/w1t-tui`, cut from the merged plan branch; one PR carries all
  of it, merged never rebased (as W1's STOP-5). `BUILD_BASE` in the gate is the commit the build branch was cut from.
- Rulings: the spec's §T1, §T20, §T19.5-§T19.8 and the coordinator's `status/w1t-wording-walk.md` bind; nothing is re-opened here.
- Toolchain: `$HOME/.cargo/bin` first in PATH; `cargo --version` = 1.85.0 (`rust-toolchain.toml`); always `--locked`;
  `cargo nextest run --locked`, never `--release`; worktree and `CARGO_TARGET_DIR` under `/scratch`, never `/tmp`. Capture each gate run
  once to a file and grep it. Tools the rows need, checked at S0: `unshare -rnm true` (exit 0), `prlimit --memlock=8388608 true` (exit 0),
  `script` (util-linux), `python3`, a host network device other than `lo` (base rows `ms_net_*`), the toolkit checkout
  `/scratch/code/shibboleth/mnemonic-toolkit` (S37).
- New dependencies (S10, S16): `aes-gcm` 0.10.3 (`default-features = false, features = ["aes", "alloc", "zeroize"]`) in `mr-codec`; `pbkdf2` and `hmac`
  move to `[dependencies]` of `mr-codec`; `getrandom` 0.3 as a direct dependency of `mr-sitting`. Each lands with `cargo vendor --locked vendor/`
  committed and `bash ci/repro/vendor-freshness.sh` passing; the gate's built mode refuses a TUI crate in `Cargo.lock`; the other crates S10 and S16 add are listed in their commit messages and read by the whole-diff review (not machine-checked).
- Baseline measured at plan time on c67260527: 5024 tests listed (`cargo nextest list --locked --workspace`; re-measured at S0 if STOP-P1 (a) merges master, the increment below is the same). The finished build
  lists baseline + 126 - 3 (the three tests §T17 withdraws at S25, section 5); no other test is added or deleted (the 126 are the 118 spec rows and the
  eight plan rows; the existing tests that change are rewritten in place).

## 2. Phases and step order (one implementer, one worktree)

Phase A (S1-S12) is the codec and `mr` work (T18 items 1, 3, 16, 20a, 19a, 21a), each landable alone: after each GREEN the whole
`codec_tests`, `cli_tests` and `sitting_tests` suites pass but for the tests the step lists. Phase B (S13-S35) is `mr-sitting`, in the
order the rows need what they assert on (each row sits in the first step after everything it reads exists). Close-out S36-S38.
**One departure from T18's build-order paragraph** (STOP-P2): item 2 (the I8 grammar) is built at S25 with the wallet check that reads
it, not in the first group, because `closing::parse` is read by `mr-sitting`'s closing check and a stricter grammar alone breaks the
`ms_sit_closing_*` rows with no change listed for them at that step.

Every RED commit is tests, test data, the TRACE rows (appended to `design/TRACE_mr_sitting.md`, the four columns Row | Covers | Run |
Expected, copied verbatim from §T16, plan legs appended to the Rule cell: section 4) and, where a step says so, a compiling skeleton
(bodies `unimplemented!()`), never a production behaviour. Every GREEN commit makes exactly its RED set pass and leaves the whole suites
unchanged apart from the tests a step lists. A RED row is run with the printed command (section 3) and seen to fail for the stated reason
before its GREEN commit is written; the failing output goes in the build report. Existing tests that a step changes are rewritten in that
step's RED commit (section 5), never edited to pass. Every commit message ends with the three trailers of RULES and names the builder's
model and id. `Part-of: <id>` in a commit message marks a FOLLOWUPS line closed in parts; `Closes: <id>` the closing GREEN (section 7).

A RED commit whose rows name an item that does not exist yet adds that item as a compiling skeleton (`unimplemented!()` bodies, or a seam parameter that the production path ignores): S15 the session's RNG parameter `fn(&mut [u8]) -> io::Result<()>` and the driver's `rng` setter; S25 `ClosingIn`'s `handback_sha256`, `cards`, `records` fields (the parser fills them empty); S27 the driver's lock-result and swaps-path setters; S29 the driver's run-hold channel and rename function; S33 `practice::tags`, the case loader and `practice::values`, with bodies `unimplemented!()`. A row whose stated reason is that an item 'does not exist' fails on that skeleton's panic.

**S0.** Preflight, no commit. Read `CLAUDE.md` and `AGENTS.md`. `bash scripts/plan-w1t-tui-gate.sh` is PASS on the starting head (plan mode);
a FAIL means an input moved: stop and report. Check `git merge-base --is-ancestor origin/master HEAD` and report which of STOP-P1's states
holds; check `crates/mr-sitting/src/valve.rs` exists (W1b; the third leg of `ms_w1t_wait_text_lock` needs it). Run the tool checks of
section 1. Record the baseline listed count. Record `git rev-parse HEAD` in the build report as BUILD_BASE.

**S1.** RED, item 1 (`mr_codec::sitting::handback`, the `hot` line's `<C>` and the `practice` line, §T11.1, §T11.2). Skeleton in this commit: a `practice: bool` field is added to `HandBack` (the parser sets it false and refuses the `practice` line as today; the writer ignores it). Every `HandBack { .. }` literal gains `practice: false` in the same commit (`crates/mr-codec/src/sitting/handback.rs:299`, `crates/mr-sitting/src/session.rs:1959`, `crates/mr-codec/tests/sitting.rs:40` and `crates/mr-cli/tests/root_fixtures/mod.rs:831`); that mechanical edit is not a STOP. `Hot.word1` keeps its name and its `String` type through the whole build (no rename, so every site that reads or builds it, `crates/mr-sitting/tests/closing.rs:266` included, compiles at every step); from S2's GREEN it holds the child's letter, one character `A`-`P` (§T17: the word field becomes the child's letter), and S1's rewritten tests compare it with the letter as a string. The rows fail on behaviour, not on a compile error: `ms_w1t_hot_line_letter` because the writer still writes word 1, `ms_w1t_hot_line_bad_letter` because the parser accepts `orbit`, `ms_w1t_practice_line` because `practice yes` is an unknown line. (Rows read no `Hot` field, so they compile.) Rows: `ms_w1t_hot_line_bad_letter`,
`ms_w1t_practice_line`, `ms_w1t_hot_line_letter`. Tests rewritten here: the hot-letter group of section 5. `Part-of: w1t-bi-01`.

**S2.** GREEN: the reader and writer take `hot <L> <12|24> <i> <C>` (A-P) and the optional `practice yes` line; `mr-sitting`'s `sit` and
`verify` write and read the letter (the child's letter ST-HOT-04 gives), phase 0's reader takes the same parser. Closes `w1t-bi-01`. Tests this step lists: from this GREEN the hot field holds the letter, so the helper `mr_create` of `crates/mr-sitting/tests/closing.rs` (line 266, not edited) passes `--hot-record B/24/<i>=<letter>`, which `mr create` refuses until S4 (`its word is not in the BIP-39 English list`); `ms_sit_closing_ready_pass`, `ms_sit_closing_ready_fail`, `ms_sit_closing_tmp_link_removed` and `ms_w1b_valve_unlocks` fail from this GREEN through S3 and pass again at S4's GREEN (both shown in the build report). `Part-of: w1t-plan-r3-i2`.

**S3.** RED, item 3 (`mr --hot-record` letter form, §T19.1). Rows (`crates/mr-cli/tests/w1t_hot_letter.rs`, listed in `tests/all.rs`):
`ms_w1t_hot_record_letter_form`, `ms_w1t_hot_record_bad_child`, `ms_w1t_verify_hot_record_letter`. Each runs the real `mr` binary.

**S4.** GREEN (the four `closing.rs` tests S2 lists pass again; `Closes: w1t-plan-r3-i2`): `hotrecord::split_value` returns the child's letter or word (§T19.1); `create` (`app/create/hotrun.rs`) and `verify`'s parentage
form (`app/verify/parentage.rs`) take a letter as the child's letter and a word through `word_letter` as today; ST-MR-01 … ST-MR-03; the
`--help` doc lines of `create.rs`, `upgrade.rs`, `verify.rs`; the mr spec §5c erratum text of §T19.1 in `design/SPEC_refugium_mr1.md`. Because
the erratum changes spec text that `design/TRACE_mr_v0_1.md` rows may quote, run `python3 scripts/trace-quote-check.py`, add allowlist
entries only for rows the edit strands (`--write-allowlist`, then check the diff adds only those, CLAUDE.md "Process gates"), and run
`python3 scripts/trace-runs-check.py`. Manual lockstep: section 11 (the toolkit PR is S37; this PR's `ci/toolkit-manual.rev` moves at S37).
Closes `w1t-bi-03` except its manual part (`Part-of` at S4, closed at S37).

**S5.** RED, item 16 (the card form reads `VerifyRequest::passphrase`, §T19.4). Row `ms_w1t_verify_card_passphrase`. **S6.** GREEN:
`crates/mr-codec/src/app/verify.rs` reads the `passphrase` field in the card form as `create` reads `--passphrase` (§T19.4's change) and the
field's doc in `app/request.rs`; the mr spec §7 erratum text of §T19.4 in `design/SPEC_refugium_mr1.md` with the same allowlist rule as S4. No
CLI flag, text or manual change (§T19.4: `mr verify`'s `--passphrase` still requires `--hot-record`). Closes `w1t-bi-16`.

**S7.** RED, item 20a (the `record-seed` block, §T19.7). Skeleton: `Plan` gains `records: Vec<RecordSeed>` and `RecordSeed { person, role,
seats }`, `parse` unchanged. Rows `ms_w1t_plan_record_seed_*` (five), and `ms_plan_block_rules`'s rewrite (section 5), plus the fixture
`crates/mr-sitting/tests/fixtures/plan-c-rec.txt` as §T19.7 gives it. **S8.** GREEN: parse, its rules and `write`. `Part-of: w1t-bi-20`.

**S9.** RED, item 19a (`mr_codec::sitting::sealed`, §T19.6). Skeleton: `sealed.rs` with the public items of T18 item 19a, bodies
`unimplemented!()`, `mod.rs` gains `pub mod sealed;`. Rows `ms_w1t_plates_sealed_vectors`, `ms_w1t_plates_sealed_open`, `ms_w1t_plates_words`.
**S10.** GREEN: the module; `aes-gcm`, `pbkdf2`, `hmac` as section 1 says, vendored. `Part-of: w1t-stop-t6-plates-sealed`.

**S11.** RED, item 21a (`public_data_hash`, `format_hash`, `plate_digest`, §T19.8), skeleton in `sealed.rs`; row `ms_w1t_plates_digest_vectors`.
**S12.** GREEN. `Part-of: w1t-q3-plates-digest-line`.

**S13.** RED, item 4 (the frame model, renderer, key parser, buffers; §T2, §T3, §T4) and the test seam of section 6. Skeleton: `tui::frame(model, w,
h) -> Zeroizing<String>`, `tui::keys::parse`, the frame driver `w1t_tests::Driver` (in-process: a plan fixture, injected keys, an injected clock and
size, the temp folders; it returns the frames), bodies `unimplemented!()`; `common::Term` gains the body-region read (§T17). Rows
`ms_w1t_too_small`, `ms_w1t_wrap_body`, `ms_w1t_scroll_hint`, `ms_w1t_keys_parser`, `ms_w1t_frame_zeroizing`. Tests rewritten here: the `tui.rs` pty
group of section 5. **S14.** GREEN: the session is re-cut as a key-driven screen model that the TUI draws through `tui::frame` (line mode keeps
its prompt flow); the fd-2 `write(2)` writer, `Zeroizing` buffers, `ESC[3J` restore; the step-list region is drawn from the step model of the
base's order (no navigation yet). Closes `w1t-bi-04`.

**S15.** RED, item 19b with 21b (the `Plates password` row, §T9.2; the Payload Digest line). The RNG seam (section 6). Rows: the `ms_w1t_plates_*`
rows from `ms_w1t_plates_count` to `ms_w1t_plates_rng_fail` that section 3 puts at S15, `ms_w1t_line_plates_password`, `ms_w1t_line_plates_password_eof`, `ms_w1t_plates_digest_line`,
`ms_w1t_line_plates_digest`, plus plan legs L1, L3 and L4 (section 4). Tests rewritten here: the plates-answers group of section 5 (every test that
reaches a plate row with a usable RAM folder gains the plates answers; the I3 readers open with `sealed::open`). **S16.** GREEN: the row's seven
screens, the N-bit draws with base §9's readers (ST-D-01, ST-D-09 … ST-D-12 as §T15.1 restates them), the session's `PlatesKey`, I3 sealed before
`ram.put`, ST-PL-01's new text, ST-PL-21 after ST-PL-01, `getrandom` 0.3. Closes `w1t-stop-t6-plates-sealed` and `w1t-q3-plates-digest-line`.

**S17.** RED, item 5 first half and items 7, 20b (the step list and going to a step, §T5.1, §T5.2, §T6, §T7.1, §T7.2; ST-HARD-01 on `Start`, §T9.1, §T9.2's
refusal that stays; ST-START-12). Rows from `ms_w1t_layout_80x24` to `ms_w1t_start_no_record_seats` that section 3 puts at S17, plan row
`ms_w1t_x_step_labels`. **S18.** GREEN: the step model with marks, selectable rows, kept answers (ST-T-11), stale marks, `Plates password` in the list,
ST-HARD-01 kept for the `Start` screen, ST-START-12. Closes `w1t-bi-07` and `w1t-bi-20` (parts S8, S18); `w1-walk-hard-tui` is closed here (section 7).

**S19.** RED, item 5 second half before the hand-back (the cost set and the confirmation, §T7.3, §T7.4 up to the hand-back's renames). Rows
`ms_w1t_back_words_shown_confirm`, `ms_w1t_back_root_pass_grown_words`, `ms_w1t_back_hot_words_kept`, plan rows `ms_w1t_x_bk03_brought_plate`,
`ms_w1t_x_no_skip_past_stale` and (REG) `ms_w1t_x_plate_state_by_words` (build readings 5).
**S20.** GREEN: ST-BK-01 … ST-BK-03, the renames of the plates file's copy (none: only marks), no row past a row marked `!` selectable (§T5.2), a
taken answer's result kept when its row is left from the list (§T6, §T7.1), a plate row done when its check result is taken (§T7.3), `Part-of: w1t-bi-05`.

**S21.** RED, item 6 (quitting, §T8) and ST-END-03's new text: rows `ms_w1t_quit_before_handback`, `ms_w1t_sigterm_stops_at_once`; tests rewritten: the
ST-END-03 and Ctrl-C group of section 5. **S22.** GREEN: ST-Q-01, ST-END-03 (§T15.1), Ctrl-C and Ctrl-Q ask. `Part-of: w1t-bi-06` (the `ms_w1t_quit_*` rows after
the hand-back are S31's).

**S23.** RED, item 11 (`glossary`, §T13) and the overlay key lines: rows `ms_w1t_glossary_*` (four), `ms_w1t_x_overlay_key_lines`; `ms_cli_args_and_version`
gains `glossary`. **S24.** GREEN: the verb (no hardening, no lock), the entries ST-G-E01 … ST-G-E21, the Ctrl-G overlay (§T13.3). Closes `w1t-bi-11`
and `w1-walk-glossary`.

**S25.** RED, items 2, 8 (line-mode half), 12, 17 (line half): the wallet check for every plan in line mode with files, refusals and texts (§T10.1, §T10.2,
§T10.4, §T14, §T15.1's ST-CL, ST-END, ST-W-L1 rows). Rows that section 3 puts at S25. Tests rewritten here: the `skip` group, the closing group and the
text group of section 5 (the largest rewrite of the build; their expected cells are unchanged unless section 5 says). **S26.** GREEN: the I8 grammar
(`closing::parse` with `handback-sha256`, `card`, `record`, `arg`), optional closing paths with defaults, ST-START-08/09 withdrawn, the card form,
parentage form and seat-map runs (the worker thread hands lines and the result to the main thread), I9 written once per run, the failed I8 renamed
`.failed`, ST-W-L1 and its answers, the rewritten ST-CL-02 … ST-CL-04, ST-END-01, ST-END-02, ST-END-04. Closes `w1t-bi-02` and `w1t-i4-line-skip-red` (the planted fault is shown failing); `Part-of: w1t-bi-08`, `w1t-bi-12`.

**S27.** RED, items 8 (TUI half) and 18 first half: the `Hand-back` screen's Enter, the continuous `Wallet check` screen and its poll, ST-W-01 … ST-W-03,
ST-W-09, the memory-lock and swap texts, the lock while the hand-back waits (§T5.3, §T9.3, §T10.3). Rows that section 3 puts at S27; tests rewritten:
the TUI-hand-back group of section 5 (one Enter on `Hand-back`, one on ST-W-09). **S28.** GREEN. `Part-of: w1t-bi-08`, `w1t-bi-18`.

**S29.** RED, items 17, 18 second half and 8 (the run in flight and the result screens, §T10.2, §T10.3, §T9.5): the run-hold seam (section 6); rows that
section 3 puts at S29, plan row `ms_w1t_x_success_hot_seat`. **S30.** GREEN: the in-flight key rule, no poll under a run or the list's focus, the success
screen, the failed-I8 rename and ST-W-10's retry, ST-W-11, ST-Q-02 for every quit after the hand-back (its `<check>` and `<running>`; the quit overlay serviced in flight and kept open over a run that ends under it) and §T5.3's unlock on a pass (STOP-S30-A). Closes `w1t-bi-17`, `w1t-bi-08`; `Part-of: w1t-bi-18`.

**S31.** RED, items 5 (last part) and 18 (going back after the hand-back, §T7.4's renames, ST-BK-04 … ST-BK-07, returning after a pass) and the quits after
the hand-back: rows that section 3 puts at S31. **S32.** GREEN. Closes `w1t-bi-05`, `w1t-bi-06` and `w1t-bi-18`.

**S33.** RED, items 9 and 10 (`practice` and its library, §T12): rows that section 3 puts at S33, plan row `ms_w1t_x_practice_start_body`; `ms_cli_args_and_version`
gains `practice`. **S34.** GREEN, code: the subcommand, the case loader (it returns ST-PR-04 as `sit::Refusal(<text>, 2)`; `practice` prints a refusal and exits with its code as `sit::sit` does, `crates/mr-sitting/src/sit.rs:92-95`), pre-fills, the banner,
footers, `practice::tags`, the generator test with `MR_PRACTICE_WRITE=1`. Closes `w1t-bi-09`. Commits `crates/mr-sitting/practice/cases.in` (§T12.6's block) and, for every case it lists, the five files and `cases.txt` as empty files, so `include_bytes!` compiles. After S34 `ms_w1t_practice_unknown`, `ms_w1t_practice_mainnet_refused` (its plan text is given by the test, not read from the empty file) and `ms_w1t_practice_values` (a pure function of the labels, no file is read) pass; every other S33 row, `ms_w1t_exit_codes` included (its ST-PR-05 and ST-PR-07 legs and its quit leg, `practice one-seed` in line mode with stdin closed at the first prompt, need the case's plan to load first; ST-PR-04's exit 2 is asserted by `ms_w1t_practice_mainnet_refused`), still fails, on the empty library (shown in the build report). **S35.** GREEN, library: `bash scripts/practice-library.sh` (it runs `MR_PRACTICE_WRITE=1 cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)ms_w1t_practice_library_current$/)'`) overwrites the empty files of `crates/mr-sitting/practice/`; every S33 row passes; the script is committed with its catalog row owed to the coordinator repo's catalog (report), the committed files byte-equal to
the in-memory build; a case that `create` refuses is a STOP, never a changed case (§T12.7). Closes `w1t-bi-10`, `w1t-bi-12` and `w1t-plan-r3-i3`. The builder runs both RED commands of S33 after each of S34 and S35, as printed.

**S36.** `design/TRACE_mr_sitting.md` complete: every §T16 row and the eight plan rows with their plan legs (item 14); `BUILD_BASE=<S0's recorded head> bash scripts/plan-w1t-tui-gate.sh
--built` PASS. Closes `w1t-bi-14`. **S37.** Manual and pin (section 11): the toolkit PR, then `ci/toolkit-manual.rev`. Closes `w1t-bi-13`; `w1t-bi-03`'s
manual part. **S38.** The full gate (`BUILD_BASE=<S0's recorded head> GATE_LOG_DIR=<a folder under /scratch> bash scripts/plan-w1t-tui-gate.sh --built --full`), whole-diff review handoff, build report.


## 3. Rows (RED first)

**TRACE rows: the Rule cell and its plan legs are binding.** The rows are the spec's §T16 (columns Covers, Run, Expected: the plan does not restate
them, except for the plan legs of section 4 and the eight plan rows defined after the table). A test function carries the row name exactly; the TRACE
file is `design/TRACE_mr_sitting.md`. Fixtures are the base's §18.1 and `plan-c-rec.txt` (S7); the plates answers, the C answers and the two meanings of
**frame**, **seam**, **pty** and line mode are §T16's opening paragraphs.

Kinds: RED = fails at the RED commit for the stated reason; REG = passes at the step before and after (seen passing at the RED commit, kept to catch
the mutant; a REG row whose mutant no earlier row catches is shown failing once on its planted fault); RED-MUT = fails at its RED commit for the stated reason and, after its GREEN, is shown failing once on a planted fault (FOLLOWUPS
`w1t-i4-line-skip-red`: a scratch copy of the line-mode reader that reads the next line before the run ends; the failing output goes in the build
report); "RED (plan row)" = a row this plan adds for a spec sentence no TRACE row quotes. "Skeleton" below means the step's `unimplemented!()` bodies
(a panic, not a compile error).

Where a row's Run cell carries no marker (`frame`, `pty`, `seam`, `unit`, `codec`) it runs the binary in line mode (§T16's opening). Rows whose
Expected cell names the TUI's waiting screen though the Run cell is unmarked (`ms_w1t_wide_check_wrong_seat`, `ms_w1t_wide_check_record_over_seat`,
`ms_w1t_wide_check_record_over_seat_only_filled`) are built as frame rows (STOP-P5); the line-mode legs the spec states for the same fixtures are in
`ms_w1t_end_texts`, `ms_w1t_wide_check_seat_swapped` and `ms_w1t_x_fail_no_seat_line`. Ruled (architect 2026-11-18): frame rows; the two record-over-seat rows also run line mode
in process (the driver's line mode, M-1). `ms_w1t_end_texts` runs line mode throughout (a `tests/w1t_line.rs` row): its fail leg's `s` is
ST-W-L1's `skip` (§T14), its "no row marked `=`" holds there with no step list to read (line mode has no lock, §T5.3), and the TUI's `s`
after a fail is `ms_w1t_wide_check_wrong_seat`'s (build readings 6).

Printed RED commands (one per step and package, each run once per RED commit, output to a file):

S1 (mr-sitting, 1 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_hot_line_letter)$/)'`  
S1 (mr-codec, 2 rows): `cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(ms_w1t_hot_line_bad_letter|ms_w1t_practice_line)$/)'`  
S3 (mr-cli, 3 rows): `cargo nextest run --locked -p mr-cli -E 'test(/(^|::)(ms_w1t_hot_record_letter_form|ms_w1t_hot_record_bad_child|ms_w1t_verify_hot_record_letter)$/)'`  
S5 (mr-codec, 1 rows): `cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(ms_w1t_verify_card_passphrase)$/)'`  
S7 (mr-codec, 5 rows): `cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(ms_w1t_plan_record_seed_parse|ms_w1t_plan_record_seed_seat_twice|ms_w1t_plan_record_seed_coin|ms_w1t_plan_record_seed_order|ms_w1t_plan_record_seed_person_role)$/)'`  
S9 (mr-codec, 3 rows): `cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(ms_w1t_plates_sealed_vectors|ms_w1t_plates_sealed_open|ms_w1t_plates_words)$/)'`  
S11 (mr-codec, 1 rows): `cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(ms_w1t_plates_digest_vectors)$/)'`  
S13 (mr-sitting, 5 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_too_small|ms_w1t_wrap_body|ms_w1t_scroll_hint|ms_w1t_keys_parser|ms_w1t_frame_zeroizing)$/)'`  
S15 (mr-sitting, 13 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_plates_count|ms_w1t_plates_source_os|ms_w1t_plates_source_coins|ms_w1t_plates_source_dice_hand|ms_w1t_plates_source_dice_hashed|ms_w1t_plates_source_pills|ms_w1t_plates_check|ms_w1t_plates_file_sealed|ms_w1t_plates_rng_fail|ms_w1t_line_plates_password|ms_w1t_line_plates_password_eof|ms_w1t_plates_digest_line|ms_w1t_line_plates_digest)$/)'`  
S17 (mr-sitting, 13 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_layout_80x24|ms_w1t_step_marks|ms_w1t_forward_limit|ms_w1t_back_keeps_answers|ms_w1t_back_change_redo|ms_w1t_hard_on_start|ms_w1t_refusal_stays|ms_w1t_dice_live_nav|ms_w1t_plates_password_no_ram|ms_w1t_plates_password_back|ms_w1t_start_record_seats|ms_w1t_start_no_record_seats|ms_w1t_x_step_labels)$/)'`  
S19 (mr-sitting, 6 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_back_words_shown_confirm|ms_w1t_back_root_pass_grown_words|ms_w1t_back_hot_words_kept|ms_w1t_x_bk03_brought_plate|ms_w1t_x_no_skip_past_stale|ms_w1t_x_plate_state_by_words)$/)'`  
S21 (mr-sitting, 2 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_quit_before_handback|ms_w1t_sigterm_stops_at_once)$/)'`  
S23 (mr-sitting, 5 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_glossary_overlay|ms_w1t_glossary_all|ms_w1t_glossary_one|ms_w1t_glossary_unknown|ms_w1t_x_overlay_key_lines)$/)'`  
S25 (mr-sitting, 15 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_wide_check_passphrased|ms_w1t_wide_check_no_hot|ms_w1t_wide_check_seat_swapped|ms_w1t_wide_check_seat_other_letter|ms_w1t_wide_check_card_missing_seat|ms_w1t_closing_hot_mismatch|ms_w1t_skip_passphrased|ms_w1t_skip_regrow|ms_w1t_closing_default_paths|ms_w1t_closing_flags_any_plan|ms_w1t_line_mode_closing|ms_w1t_end_texts|ms_w1t_line_skip_during_pass|ms_w1t_line_skip_after_fail|ms_w1t_x_fail_no_seat_line)$/)'`  
S25 (mr-codec, 1 rows): `cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(ms_w1t_i8_grammar)$/)'`  
S27 (mr-sitting, 8 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_locked_while_waiting|ms_w1t_wait_text_lock|ms_w1t_wait_text_swap|ms_w1t_handback_enter_writes|ms_w1t_found_prompt_poll|ms_w1t_wide_check_record_over_seat|ms_w1t_wide_check_record_over_seat_only_filled|ms_w1t_skip)$/)'`  
S29 (mr-sitting, 19 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_success_screen|ms_w1t_success_screen_plate_skipped|ms_w1t_waiting_goes_on|ms_w1t_found_prompt_keys|ms_w1t_failed_i8_replaced|ms_w1t_fail_rename_fails|ms_w1t_success_record_seat|ms_w1t_wide_check_wrong_seat|ms_w1t_fail_then_retry|ms_w1t_handback_sha_mismatch|ms_w1t_keys_during_run_pass|ms_w1t_keys_during_run_fail|ms_w1t_quit_during_run|ms_w1t_run_ends_under_quit|ms_w1t_resize_during_run|ms_w1t_no_poll_during_run|ms_w1t_no_run_under_step_list|ms_w1t_x_success_hot_seat|ms_w1t_x_success_end_05_reverse)$/)'`  
S31 (mr-sitting, 8 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_back_handback_replaced|ms_w1t_back_rename_fails_second|ms_w1t_back_browse_free|ms_w1t_quit_after_replaced|ms_w1t_quit_after_handback|ms_w1t_back_after_pass|ms_w1t_return_after_pass|ms_w1t_fail_then_change)$/)'`  
S33 (mr-sitting, 16 rows): `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(ms_w1t_practice_list|ms_w1t_practice_unknown|ms_w1t_practice_mainnet_refused|ms_w1t_practice_dirs|ms_w1t_practice_values|ms_w1t_practice_e2e|ms_w1t_practice_e2e_tui|ms_w1t_practice_library_current|ms_w1t_practice_coverage_complete|ms_w1t_practice_changed_banner|ms_w1t_practice_footer_texts|ms_w1t_practice_prefill_line_mode|ms_w1t_exit_codes|ms_w1t_practice_plates_password|ms_w1t_practice_plates_footers|ms_w1t_x_practice_start_body)$/)'`  

<!-- rows:begin -->
| Row | Kind | Package and file | Step | RED failure (stated reason) | Wrong implementation it catches |
|---|---|---|---|---|---|
| `ms_w1t_hot_line_letter` | RED | mr-sitting tests/w1t_line.rs | S1 | I2's `hot` line ends with the phone wallet seed's word 1 | the letter written and the word also kept elsewhere in I2; the letter taken from the parent, not the child; word 1 written in the clear in a transcript |
| `ms_w1t_hot_line_bad_letter` | RED | mr-codec tests/sitting.rs | S1 | `handback::parse` accepts `hot B 12 3 orbit` (the field is still a word) | any word still accepted; lower-case `b` accepted; Q..Z accepted as letters; ST-FILE-09 text other than the spec's |
| `ms_w1t_practice_line` | RED | mr-codec tests/sitting.rs | S1 | `practice yes` is an unknown I2 line today | `practice no` accepted; the line accepted in I1; the line required in every hand-back |
| `ms_w1t_hot_record_letter_form` | RED | mr-cli tests/w1t_hot_letter.rs | S3 | `--hot-record B/12/<i>=<C>` is read as a word and refused 'not in the English list' | the letter fed to `word_letter` as if a word; the letter form accepted but a different card minted than the word form |
| `ms_w1t_hot_record_bad_child` | RED | mr-cli tests/w1t_hot_letter.rs | S3 | `=Q` exits 1 with the word refusal, not exit 2 with ST-MR-01's reason | Q..Z accepted as letters; `=b` (a word) read as a letter; a lower-case letter accepted |
| `ms_w1t_verify_hot_record_letter` | RED | mr-cli tests/w1t_hot_letter.rs | S3 | `mr verify` parentage form refuses the letter value | the letter form accepted by `create` only; `=Q` exits 1 instead of 2 |
| `ms_w1t_verify_card_passphrase` | RED | mr-codec tests/sitting.rs | S5 | leg (1) ends `verify: passed, but seat @1 is only filled` (the passphrase is ignored) | passphrase position read from 0; passphrase applied to the wrong seed; a passphrase with no seeds accepted silently; the refusal texts retyped |
| `ms_w1t_plan_record_seed_parse` | RED | mr-codec tests/sitting.rs | S7 | `plan::parse` refuses the `record-seed` line | `write` re-orders or drops the block; the seat path's coin ignored |
| `ms_w1t_plan_record_seed_seat_twice` | RED | mr-codec tests/sitting.rs | S7 | no record-seed block parses | duplicate seat checked within one block only; the first line reported instead of the second |
| `ms_w1t_plan_record_seed_coin` | RED | mr-codec tests/sitting.rs | S7 | no record-seed block parses | the coin test skipped for record seats; the wrong line number |
| `ms_w1t_plan_record_seed_order` | RED | mr-codec tests/sitting.rs | S7 | the block order is not enforced for a record-seed block | a record-seed block accepted before `key`; ST-FILE-08's old text (no record seeds) |
| `ms_w1t_plan_record_seed_person_role` | RED | mr-codec tests/sitting.rs | S7 | no record-seed block parses | ST-PLAN-19 keyed on keys only, not record seeds |
| `ms_w1t_plates_sealed_vectors` | RED | mr-codec tests/sitting.rs | S9 | `sealed::seal` does not exist (skeleton `unimplemented!()`) | the iteration field little-endian; 100_000 used where 600_000 is asked; salt and iv swapped; the header not authenticated; the title refusal dropped |
| `ms_w1t_plates_sealed_open` | RED | mr-codec tests/sitting.rs | S9 | `sealed::open` does not exist (skeleton) | `open` accepting any iteration count (a KDF denial of service); a failed tag read as NotSealed; no normalisation of the words; bytes after the container other than 0xFF accepted |
| `ms_w1t_plates_words` | RED | mr-codec tests/sitting.rs | S9 | `words_from_bits` does not exist (skeleton) | a BIP-39 checksum applied; bits read LSB first; n outside 6..=12 accepted; check positions 0-based |
| `ms_w1t_plates_digest_vectors` | RED | mr-codec tests/sitting.rs | S11 | `public_data_hash` does not exist (skeleton) | the hash taken over the whole container; sealed and unsealed K giving one digest; the 4-group format cut wrong |
| `ms_w1t_too_small` | RED | mr-sitting src/w1t_tests/frame.rs | S13 | `tui::frame` does not exist (skeleton) | the check on columns only; ST-T-02 not wrapped to the width; keys other than Ctrl-Q and Ctrl-C taking effect |
| `ms_w1t_wrap_body` | RED | mr-sitting src/w1t_tests/frame.rs | S13 | `tui::frame` skeleton | wrapping at 80 columns, not W-27; the four-word lines re-wrapped; ST-PL-17's word-24 line cut, not continued with 4 spaces |
| `ms_w1t_scroll_hint` | RED | mr-sitting src/w1t_tests/frame.rs | S13 | `tui::frame` skeleton | ST-T-05 always shown; the body showing its first rows, not the rows holding the input line; PgUp moving by one row |
| `ms_w1t_keys_parser` | RED | mr-sitting src/w1t_tests/frame.rs | S13 | `tui::keys::parse` does not exist (skeleton) | Esc read at once with no 50 ms wait; unknown CSI left in the buffer; Ctrl-Q lost to IXON |
| `ms_w1t_frame_zeroizing` | RED | mr-sitting src/w1t_tests/frame.rs | S13 | the frame is a plain `String` today | a `String` frame; an `std::io::BufWriter` over fd 2 holding a copy; the input line a plain `Vec<u8>` |
| `ms_w1t_plates_count` | RED | mr-sitting tests/w1t_line.rs | S15 | no `Plates password` row: ST-PW-01 is never printed | a count of 5, 13 or `06` accepted; the refusal not followed by ST-PW-01 again |
| `ms_w1t_plates_source_os` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the words drawn from fewer bits than 11 x n; a checksum added; the word count 12 laid out in six columns |
| `ms_w1t_plates_source_coins` | RED | mr-sitting tests/w1t_line.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the 65-flip refusal missing; base Q9's mixed-bits test skipped for the password |
| `ms_w1t_plates_source_dice_hand` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the stop at 66 bits missing; rolls counted from 0 |
| `ms_w1t_plates_source_dice_hashed` | RED | mr-sitting tests/w1t_line.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the 26-roll minimum not applied to the password draw; the wrong hash input |
| `ms_w1t_plates_source_pills` | RED | mr-sitting tests/w1t_line.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the cottonx refusal echoing the typed word; a draw count other than n |
| `ms_w1t_plates_check` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the check asked for words 1 and 2 always; case or spacing of the answer not normalised; ST-PW-08 not above ST-PW-06 |
| `ms_w1t_plates_file_sealed` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | the I3 file written in the clear; a fresh salt at each write (the key then differs); the same iv reused at `n` |
| `ms_w1t_plates_rng_fail` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no `Plates password` row: the session goes from the passphrases straight to the plate | an iv failure ending the session; ST-PL-21 shown after a failed write; ST-HARD-03 said before the TUI's name line, so the name line clears it |
| `ms_w1t_line_plates_password` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | line mode never prints ST-PW-01 | the row asked in line mode after ST-PL-01; an ST-UI-01 after ST-PW-09 in line mode |
| `ms_w1t_line_plates_password_eof` | RED | mr-sitting tests/w1t_line.rs | S15 | line mode never prints ST-PW-01 | the stop at end of input leaving the RAM folder |
| `ms_w1t_plates_digest_line` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no ST-PL-21 line on the plate screen | the line shown after a failed write; shown once only, not again after `n`; the digest wrapped at the wrong group |
| `ms_w1t_line_plates_digest` | RED | mr-sitting src/w1t_tests/plates.rs | S15 | no ST-PL-21 line in line mode | the line printed before ST-PL-01; printed twice |
| `ms_w1t_layout_80x24` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | the frame has no step list or divider (`Plates password` row absent) | the banner not in reverse video; the divider at column 25; `Plates password` listed with no usable RAM folder |
| `ms_w1t_step_marks` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | no marks are drawn | `!` and `+` swapped; a step marked `+` while a sub-step is `!`; the plates rows missing between `Seed D` and `Hand-back` |
| `ms_w1t_forward_limit` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | Enter on a later row has no effect rule (no ST-T-07) | Enter on a later row going there; ST-T-07 left on screen after the next key; the 40 coins dropped |
| `ms_w1t_back_keeps_answers` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | Esc opens nothing (no going back) | going back clearing the typed answer; ST-BK-01 shown with no change; the hand-back differing from `ms_sit_drawn_coins`'s |
| `ms_w1t_back_change_redo` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | no stale marks | a changed root passphrase not marking its grown seeds `!`; the grown fingerprints made with the old passphrase |
| `ms_w1t_hard_on_start` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | ST-HARD-01 prints to stderr | ST-HARD-01 printed to stderr before the alternate screen; ST-T-12 after ST-START-06 |
| `ms_w1t_refusal_stays` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | the refusal is redrawn away | ST-PL-20 cleared before it is read |
| `ms_w1t_dice_live_nav` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | Esc is counted as a roll | Esc counted as a roll; ST-D-03 shown; Ctrl-G counted |
| `ms_w1t_plates_password_no_ram` | REG | mr-sitting src/w1t_tests/steps.rs | S17 | none: passes at S16 (every assertion is an absence or the base ST-RAM-01); seen passing at the RED commit, and shown failing once on a planted fault (the row listed with no usable RAM folder; output in the build report) | the row listed or ST-PW-01 asked with no usable RAM folder; a KDF run |
| `ms_w1t_plates_password_back` | RED | mr-sitting src/w1t_tests/plates.rs | S17 | no going back to the row | the words redrawn different from the first draw; the row marked `!` |
| `ms_w1t_start_record_seats` | RED | mr-sitting src/w1t_tests/steps.rs | S17 | no ST-START-12 | ST-START-12 shown with no record-seed block; shown in line mode after ST-UI-01 |
| `ms_w1t_start_no_record_seats` | REG | mr-sitting src/w1t_tests/steps.rs | S17 | none: passes at S16 (no `Start` body holds `not seen here` before the text exists); seen passing at the RED commit | ST-START-12 shown for every plan |
| `ms_w1t_x_step_labels` | RED (plan row) | mr-sitting src/w1t_tests/steps.rs | S17 | labels of §T5.1's table absent | `Seed <L> (brought)` shown before its letter is read; sub-step labels `words`, `random bits`, `passphrase` mistyped; `Phone wallet` listed with no `hot` block |
| `ms_w1t_back_words_shown_confirm` | RED | mr-sitting src/w1t_tests/bk.rs | S19 | no ST-BK-01 on a changed answer | the confirmation at going back, not at the changed answer; ST-BK-02 (a) naming the wrong seed; `y` not marking `passphrase` and `Plate seed C` with `!` |
| `ms_w1t_back_root_pass_grown_words` | RED | mr-sitting src/w1t_tests/bk.rs | S19 | no cost set for a changed root passphrase | a cost line for root 1 itself; the grown seeds in the wrong order |
| `ms_w1t_back_hot_words_kept` | RED | mr-sitting src/w1t_tests/bk.rs | S19 | ST-T-11 does not exist | the 24 words shown again on the kept screen; a changed child taken with ST-BK-01 |
| `ms_w1t_x_bk03_brought_plate` | RED (plan row) | mr-sitting src/w1t_tests/bk.rs | S19 | no ST-BK-03 on a brought seed's changed words | ST-BK-03 shown when the own plate's words were never shown; ST-BK-02 shown for the seed's own new plate |
| `ms_w1t_x_no_skip_past_stale` | RED (plan row) | mr-sitting src/w1t_tests/steps.rs | S19 | Enter on a row past the first `!` row goes there (no ST-T-07) | a row past a `!` row selectable; a `+` row before the first `!` row refused; an answer taken and then left from the list dropped (`made` kept from before), for a grown seed's or a root's passphrase |
| `ms_w1t_x_plate_state_by_words` | REG (plan row) | mr-sitting src/w1t_tests/steps.rs | S19 | none: passes at S18 (the plate's check runs again); seen passing at the RED commit, and shown failing once on a planted fault (a plate whose carried state is `Checked` not asked again, build readings 5) | a plate row entered again after a change taking its carried result as its check |
| `ms_w1t_quit_before_handback` | RED | mr-sitting tests/w1t_pty.rs | S21 | Ctrl-C stops at once (ST-UI-03 era) | Ctrl-C opening the question but `n` quitting; the restore sequence missing `ESC[3J`; the hand-back written |
| `ms_w1t_sigterm_stops_at_once` | RED | mr-sitting tests/w1t_pty.rs | S21 | SIGTERM prints the base ST-END-03 text, not §T15.1's | a SIGTERM that opens ST-Q-01; the base ST-END-03 text kept; a hand-back written |
| `ms_w1t_glossary_overlay` | RED | mr-sitting src/w1t_tests/frame.rs | S23 | Ctrl-G does nothing | the terms the body holds not first; the input line lost after Esc |
| `ms_w1t_glossary_all` | RED | mr-sitting tests/w1t_line.rs | S23 | `mr-sitting glossary` is an unknown subcommand | entries out of order; ST-HARD text printed; the printed `glossary card` form not run |
| `ms_w1t_glossary_one` | RED | mr-sitting tests/w1t_line.rs | S23 | unknown subcommand | a prefix match returning two entries; case-sensitive term match |
| `ms_w1t_glossary_unknown` | RED | mr-sitting tests/w1t_line.rs | S23 | unknown subcommand | exit 1; the unknown term not named in ST-G-02 |
| `ms_w1t_x_overlay_key_lines` | RED (plan row) | mr-sitting src/w1t_tests/frame.rs | S23 | the key line is ST-T-03 under every overlay | ST-T-10 shown for the quit question; ST-T-09 shown in the glossary |
| `ms_w1t_wide_check_passphrased` | RED | mr-sitting tests/w1t_line.rs | S25 | the check runs for a plan with `hot` only (R5) | the passphrased seed given as a key record (draft 1); seeds in the wrong order; `--passphrase` positions from 0 |
| `ms_w1t_wide_check_no_hot` | RED | mr-sitting tests/w1t_line.rs | S25 | the check runs for a plan with `hot` only (R5) | ST-W-06 printed for a plan with no `hot`; the card form's run missing |
| `ms_w1t_wide_check_seat_swapped` | RED | mr-sitting tests/w1t_line.rs | S25 | the check runs for a plan with `hot` only (R5) | the swap passing; ST-W-08 naming the wrong seeds |
| `ms_w1t_wide_check_seat_other_letter` | RED | mr-sitting tests/w1t_line.rs | S25 | the check runs for a plan with `hot` only (R5) | the warning swallowed; the seat check skipped for a letter no seed fills |
| `ms_w1t_wide_check_card_missing_seat` | RED | mr-sitting tests/w1t_line.rs | S25 | the check runs for a plan with `hot` only (R5) | a card with fewer seats than the hand-back's passing; an I8 `record` for a seat the card lacks passing (build readings 8) |
| `ms_w1t_check_spawn_fails` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | (Brian 2026-11-19, P4 / I-1; added resume 28) the worker thread's start seam failing gives ST-W-12; line mode then ST-W-L2 (architect os-memlock M7/M8/I-2, 2026-11-19: resume 29) | the run going on, or `internal error`; the hand-back changed; an I9 written; line mode: ST-W-L1 or `skip` after ST-W-12 |
| `ms_w1t_closing_hot_mismatch` | RED | mr-sitting tests/w1t_line.rs | S25 | base refusals only | ST-CI-07 and ST-CI-08 swapped; checked after ST-CI-03 |
| `ms_w1t_skip_passphrased` | RED | mr-sitting tests/w1t_line.rs | S25 | ST-CL-02's old text (a key record `--keys`) | the key-record route named for a passphrased seed |
| `ms_w1t_skip_regrow` | RED | mr-sitting tests/w1t_line.rs | S25 | ST-CL-02's `<regrow>` clause absent | the printed `child` command run with a different network or letter; its 24 words differing from ST-PL-13's |
| `ms_w1t_closing_default_paths` | RED | mr-sitting tests/w1t_line.rs | S25 | ST-START-08 refuses a plan with no closing flags | the default path made from the plan-id with the wrong stem; ST-START-07 not given for an existing default closing-out file |
| `ms_w1t_closing_flags_any_plan` | RED | mr-sitting tests/w1t_line.rs | S25 | ST-START-09 refuses closing flags with a plan with no `hot` | the flags still refused for a plan with no `hot`; the session waiting on the default path |
| `ms_w1t_line_mode_closing` | RED | mr-sitting tests/w1t_line.rs | S25 | ST-CL-01 `ready` is asked | `SKIP` upper-case refused; the empty line not re-reading the file; ST-W-L1 not asked again after ST-CI-01 |
| `ms_w1t_i8_grammar` | RED | mr-codec tests/sitting.rs | S25 | `closing::parse` refuses `handback-sha256` (a line of §T10.1 unknown) | `card` after `record` accepted; no `card` accepted; `arg` lines re-joined |
| `ms_w1t_end_texts` | RED | mr-sitting tests/w1t_line.rs | S25 | base ST-END-01 … ST-END-04 texts | `failed` and `skipped` swapped; ST-END-02's `<next>` for a skip given for a pass |
| `ms_w1t_line_skip_during_pass` | RED-MUT | mr-sitting tests/w1t_line.rs | S25 | plan-c.txt with closing flags is refused by ST-START-09 (no `hot`) and ST-W-L1 does not exist; after S26 it passes, and the planted read-ahead fault makes it fail (output in the build report) | `skip` read ahead of the run, giving ST-CL-02 after a pass |
| `ms_w1t_line_skip_after_fail` | RED | mr-sitting tests/w1t_line.rs | S25 | ST-CL-02 after `skip` with a fail I9 | `skip` after a fail printing ST-CL-02; the I9 removed |
| `ms_w1t_x_fail_no_seat_line` | RED (plan row) | mr-sitting tests/w1t_line.rs | S25 | a card that does not decode ends the run with ST-W-08 or none of ST-W-11, ST-CL-04, ST-W-07 | ST-W-11 shown together with an ST-W-08 line; the I9 `pass` |
| `ms_w1t_locked_while_waiting` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | no lock marks | `=` on `Wallet check` itself; Esc closing the overlay and the next key not closing it; a rename at Enter on a locked row |
| `ms_w1t_wait_text_lock` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | ST-W-01 text is the base ST-CL-01's | ST-W-01c shown when the lock succeeded; W1b's valve unlock not re-read; a file written before Enter |
| `ms_w1t_wait_text_swap` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | one text for every case | the probe run again on the `Wallet check` screen; an unreadable `/proc/swaps` read as no swap; a later zram line read as no swap |
| `ms_w1t_handback_enter_writes` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | the hand-back is written on entering the screen | the file written before Enter; ST-HB-W4 before the write; a row before `Wallet check` not marked `=` |
| `ms_w1t_found_prompt_poll` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | no poll under ST-W-09 | a deleted file leaving ST-W-09 up; a refused file leaving ST-W-09 up |
| `ms_w1t_wide_check_record_over_seat` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | the waiting screen takes `ready`, not the file | no ST-CI-09; the run made and an I9 written; ST-CI-09 missing in line mode |
| `ms_w1t_wide_check_record_over_seat_only_filled` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | the waiting screen takes `ready`, not the file | a pass `only filled` accepted; the run made; ST-CI-09 missing in line mode |
| `ms_w1t_skip` | RED | mr-sitting src/w1t_tests/wait.rs | S27 | ST-W-L1/ST-CL-02 only in line mode | an I9 written by Skip; Skip allowed while ST-W-09 is shown |
| `ms_w1t_success_screen` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | the pass ends on ST-CL-03 and ST-UI-01 | the success lines in an order other than the seats'; ST-END-01 shown after a pass; an Enter needed before the lines |
| `ms_w1t_success_screen_plate_skipped` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | the pass ends on ST-CL-03 and ST-UI-01 | the skipped-plate clause missing from ST-END-10 and ST-END-02 |
| `ms_w1t_waiting_goes_on` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | ST-W-01 …: the screen asks `ready` | the run starting at once on the file (no Enter, W1T Q7); ST-W-04 before Enter |
| `ms_w1t_found_prompt_keys` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no ST-W-09 | `s` skipping at ST-W-09; Esc moving the step list focus; the run on any key |
| `ms_w1t_failed_i8_replaced` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | the failed I8 is not renamed | a numbered `.failed-2`; the earlier `.failed` kept |
| `ms_w1t_fail_rename_fails` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no ST-W-10 | the screen polling while ST-W-10 waits; the I9 written after the rename |
| `ms_w1t_success_record_seat` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | the pass ends on ST-CL-03 and ST-UI-01 | ST-END-14 step texts holding `mr verify` or `KEY`; the `m/` prefix missing |
| `ms_w1t_wide_check_wrong_seat` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | the check runs for a plan with `hot` only (R5) | a pass; the I8 not renamed `.failed`; ST-END-02's `<next>` for a pass |
| `ms_w1t_fail_then_retry` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | a fail locks the rows or ends the screen | a second I9 numbered; the first run's lines kept above the second's |
| `ms_w1t_handback_sha_mismatch` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | base refusals only (no ST-CI-06) | the digest taken of the plan, not the hand-back; the screen stopping to poll |
| `ms_w1t_keys_during_run_pass` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | an `s` in flight giving Skip; Enter in flight queued and acted on after the release |
| `ms_w1t_keys_during_run_fail` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | Skip read in flight; ST-CL-02 after a fail |
| `ms_w1t_quit_during_run` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | the I9 written after an abandoned run; ST-Q-02 without the `<running>` clause |
| `ms_w1t_run_ends_under_quit` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | the overlay closed by the release; the I9 not written under the open overlay |
| `ms_w1t_resize_during_run` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | the run restarted by a resize; ST-T-02 not shown at 79 columns |
| `ms_w1t_no_poll_during_run` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | a second run started by the poll; the new I8 renamed `.failed` |
| `ms_w1t_no_run_under_step_list` | RED | mr-sitting src/w1t_tests/wait.rs | S29 | no run in flight state (the run blocks the screen) | the run started with the focus in the step list |
| `ms_w1t_x_success_hot_seat` | RED (plan row) | mr-sitting src/w1t_tests/wait.rs | S29 | no ST-END-07 form (b) | form (b) shown for a seat a plan key fills; the phone wallet line given the seed's word |
| `ms_w1t_x_success_end_05_reverse` | RED (plan row) | mr-sitting src/w1t_tests/wait.rs | S29 | ST-END-05 drawn as plain body text (no reverse rows) | reverse video on the first wrapped row only; the rows not padded to the body's width; another body line reversed |
| `ms_w1t_back_handback_replaced` | RED | mr-sitting src/w1t_tests/wait.rs | S31 | going back after the hand-back is refused or silent | the hand-back renamed at going back, not at `y`; `.replaced-1` reused for the second change; `verified` wrong |
| `ms_w1t_back_rename_fails_second` | RED | mr-sitting src/w1t_tests/wait.rs | S31 | no ST-BK-06 | the I9 left renamed after ST-BK-06; ST-BK-06b not naming the stuck file |
| `ms_w1t_back_browse_free` | RED | mr-sitting src/w1t_tests/wait.rs | S31 | going back after the hand-back writes again | a `.replaced-1` made when no answer changed; the hand-back written again at Enter |
| `ms_w1t_quit_after_replaced` | RED | mr-sitting tests/w1t_pty.rs | S31 | no ST-BK-04 at the plate re-check (ST-Q-02 built at S30, STOP-S30-A) | the `<replaced>` clause missing; exit 0 |
| `ms_w1t_quit_after_handback` | RED | mr-sitting tests/w1t_pty.rs | S31 | passes at RED (ST-Q-02 built at S30, STOP-S30-A): seen to fail under the plant "ST-Q-01 at every quit" | the hand-back removed at the quit; exit 0 |
| `ms_w1t_back_after_pass` | RED | mr-sitting src/w1t_tests/wait.rs | S31 | no ST-BK-04 (the §T7.4 renames are not built; the pass's unlock is S30's, STOP-S30-A) | the I8 left at its path after `y`; `Wallet check` not marked `!` |
| `ms_w1t_return_after_pass` | RED | mr-sitting src/w1t_tests/wait.rs | S31 | returning to `Wallet check` runs the check again | the I9 rewritten; ST-W-09 shown after a pass |
| `ms_w1t_fail_then_change` | RED | mr-sitting src/w1t_tests/wait.rs | S31 | no ST-BK-05 | the failed I8 renamed `.replaced-1` too; ST-CL-02 shown after Skip |
| `ms_w1t_practice_list` | RED | mr-sitting tests/w1t_line.rs | S33 | `practice` is an unknown subcommand | a hardening step run for the list; a case line missing; the printed command not run |
| `ms_w1t_practice_unknown` | RED | mr-sitting tests/w1t_line.rs | S33 | unknown subcommand | a prefix match; exit 1 |
| `ms_w1t_practice_mainnet_refused` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no case loader | a main-network case accepted; the refusal's exit code not 2 |
| `ms_w1t_practice_dirs` | RED | mr-sitting tests/w1t_line.rs | S33 | no practice folder | `-2` folder not made; mode other than 0700; the first found file not named in the list's order |
| `ms_w1t_practice_values` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no practice values | the hash input without the 0x00 separator; the coin pre-fill bits read LSB first |
| `ms_w1t_practice_e2e` | RED | mr-sitting tests/w1t_line.rs | S33 | no cases | a case whose hand-back differs only in `made-by`; ST-PP-04 printed twice |
| `ms_w1t_practice_e2e_tui` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no case through the frame model | ST-PR-01 missing on a frame |
| `ms_w1t_practice_library_current` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no committed library (the in-memory build has nothing to equal) | the generator writing a case in another order; a stale committed file passing |
| `ms_w1t_practice_coverage_complete` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | `practice::tags` is a skeleton (`unimplemented!()`) | a tag read from a file; the `full-2` copy still complete |
| `ms_w1t_practice_changed_banner` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no banner change | ST-PR-02 shown for a re-typed identical value; the closing-in file written for a changed run |
| `ms_w1t_practice_footer_texts` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no footer | a footer over 5 rows at 80 columns; `<case tags>` unfilled |
| `ms_w1t_practice_prefill_line_mode` | RED | mr-sitting tests/w1t_line.rs | S33 | no pre-fill suffix | the suffix on a prompt with no pre-fill; an empty line not taking the value; a pre-filled one-line block needing a second empty line |
| `ms_w1t_practice_banners_fit_80` | RED (architect row) | mr-sitting src/w1t_tests/practice.rs | S34 | ST-PR-01/02 longer than 80 columns (architect M-1, banners shortened 2026-11-19) | a banner of 81 characters for a case, changed or not |
| `ms_w1t_exit_codes` | RED | mr-sitting tests/w1t_line.rs | S33 | `practice` and `glossary` refusals exit as the base's | ST-PR-05 … ST-PR-07 or ST-G-02 exiting 1 |
| `ms_w1t_practice_plates_password` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no pre-filled plates password answers | the check pre-fill not the published words |
| `ms_w1t_practice_plates_footers` | RED | mr-sitting src/w1t_tests/practice.rs | S33 | no ST-PF-22 … ST-PF-27 | ST-PF-24 shown with the pills fill; a footer over 5 rows |
| `ms_w1t_x_practice_start_body` | RED (plan row) | mr-sitting src/w1t_tests/practice.rs | S33 | no ST-PR-08 on the `Start` body | ST-PR-08 after ST-START-06; shown outside practice |
<!-- rows:end -->

### Plan rows (a sentence no TRACE row quotes; each ends in the TRACE file with its Covers, Run and Expected cells as below)

- `ms_w1t_x_step_labels`. Covers §T5.1, ST-T-20, ST-T-21, ST-T-22. Run: frame: plan-full.txt, plan-root.txt and plan-k.txt at 80 x 24, the step list at `Start`,
  and for plan-k.txt again after the brought seed's words are read. Expected: every step row is one of ST-T-20's labels with `<L>` and `<n>` filled and
  every sub-step one of ST-T-21's (`words`, `random bits`, `passphrase`), in §T5.1's order and indented as §T3.3 item 3 says; `Brought seed` and
  `Plate brought seed` before its seed's letter is read and `Seed <L> (brought)` and `Plate seed <L>` after (never `Plate seed ?`; each `<L>` one of
  A to P; the plan-k.txt legs run first, build readings 4); `Phone wallet` only for a plan with `hot`; the first character of every row is one of
  ST-T-22's five marks.
- `ms_w1t_x_overlay_key_lines`. Covers §T4's last paragraph. Run: frame: plan-c.txt at ST-PP-01: Ctrl-Q; `n`; Ctrl-G; Esc. Expected: row 24 holds ST-T-09
  while the quit question shows, ST-T-03 after `n`, ST-T-10 while the glossary shows, ST-T-03 after Esc.
- `ms_w1t_x_bk03_brought_plate`. Covers §T7.3's table row for `Brought seed` / `words`. Run: frame: plan-k.txt, the brought words of base row
  `ms_sit_brought_plate_choice`, ST-PL-12 `y`, the plate shown (ST-PL-01); Esc, to `Seed K (brought)`, `words`, Enter (the list's: ST-T-11 `the words typed` shows); `c`,
  another valid brought seed of the same length whose entropy differs and whose letter `<M>` is not K (32 bytes, byte i = (i * 37 + 11) mod 256 for i = 0 … 31,
  chosen at S19, not a published pattern: byte 0 is 11, so `<M>` is A); `y`. Expected: ST-BK-01 for `Seed K (brought), words`, then ST-BK-03 with `<ST-NAME>` seed K's
  ST-NAME and `<L>` K (the kept seed's, §T7.2, build readings 4); no ST-BK-02 line for seed K; after `y` the list holds `Seed <M> (brought)` and
  `Plate seed <M>` and no row naming seed K.
- `ms_w1t_x_no_skip_past_stale`. Covers §T5.2's paragraph on rows marked `!` and §T6's "keeps its answers and results" (build readings 5). Run: frame:
  plan-root.txt, root 1's plate checked (seed B's ST-PL-16 empty), seed B's words shown (ST-PL-13), at seed D's ST-PL-02; Esc, to `Seed B`, `passphrase`,
  Enter (ST-T-11), `c`, the pair `q`, `q` (C is empty: the plan has no `hot`); Esc. Leg 1: Enter on `Words seed B`, then on `Plate seed D`; Esc; on,
  row by row. Leg 2 (a new session, the same start): Enter on `Seed D`; on. Leg 3 (a new session): before any plate, `Root 1`, `passphrase`, `c`, the
  pair `r`, `r`; Esc at the screen's ST-UI-01; to `Seed B`; on (Enter on B's ST-T-11), the plates answered (root 1's ST-PL-15 `r`). Expected: after the
  change `Plate root 1` and `Words seed B` marked `!`; leg 1: ST-T-07 on row 24 at each Enter, the list keeping its focus; legs 1 and 2: root 1's plate
  asked again and, with seed B's ST-PL-16 `q`, `it matches`; I2's `key B` `fingerprint` is seed B's (`bip85::grown`'s words) with passphrase `q`; no row
  marked `!` once the hand-back is written; leg 3: I2 `child B`/`child D` fingerprints = `bip85::grown` with root passphrase `r`.
- `ms_w1t_x_plate_state_by_words`. Covers §T7.1's plate item (a plate entered again starts at its step 1; build readings 5). Run: frame: plan-c.txt, plate
  SEED C checked and the hand-back written; Esc, to `Seed C`, `random bits`, `c`, other coins (each flip reversed), and from S20 `y` at ST-BK-01; on.
  Expected: `Plate seed C` marked `!`; its ST-PL-02 asked again; the first words typed at its check refused (`this is not the seed of`), never `it matches`.
- `ms_w1t_x_fail_no_seat_line`. Covers §T10.2 (ST-W-11) and §T10.4's last sentence. Run: plan-c.txt in line mode; the I8 of `ms_w1t_wide_check_no_hot` with its
  `card` value's last character changed (the card does not decode). Expected: the card form's own lines, then ST-W-11, ST-CL-04, ST-W-07 with its line-mode
  ending, then ST-W-L1 again; no ST-W-08 line; I9 `result fail`; the I8 renamed `<closing-in>.failed`.
- `ms_w1t_x_success_hot_seat`. Covers §T9.5 item 2 (ST-END-07 form (b)). Run: frame: the session of `ms_w1t_waiting_goes_on`. Expected: the success screen holds
  `  seat @<j>: proved: its key is made from the words of the phone wallet seed` with `<j>` the `hot-seat` seat of plan-full.txt, once, and form (e) after the
  form (d) lines.
- `ms_w1t_x_success_end_05_reverse`. Covers §T9.5 item 1 (ST-END-05 "drawn in reverse video across the body's width"; STOP-S29-B). Run: frame: plan-c.txt to the
  waiting screen at 80x100, the I8 of `ms_w1t_wide_check_no_hot`, Enter on ST-W-09 (a pass). Expected: the reverse-video rows from row 3 down, joined, equal ST-END-05; more than one
  row; each row exactly the body's width (53 at 80 columns); no other body row reversed.
- `ms_w1t_x_practice_start_body`. Covers §T9.1, ST-PR-08. Run: frame: `mr-sitting practice one-seed`, the `Start` screen. Expected: ST-PR-08 is the line above
  ST-START-06 (after any kept ST-HARD-01 and its ST-T-12), equal to `practice files go into practice-one-seed: the plan refugium-plan-70000007.txt now; the
  hand-back and the closing files as the sitting goes on` with the driver's current folder an empty temp folder; with `--dir <T>` (an absolute temp path) the same
  with `<T>` as given; no ST-PR-08 in a non-practice session. The driver hands the session its current folder as a parameter (no `set_current_dir`).

## 4. Plan legs (cases the spec decides on a sentence a TRACE row covers, that the row's Rule cell does not pin)

Each leg is appended, after "plan leg:", to its row's TRACE Rule cell by the RED commit that writes the row's test (Quote cell unchanged).

- **L1, `ms_w1t_plates_source_os` (§T9.2 step 2).** Plan leg: at ST-PW-03 the answer `x`. Decisive output: ST-PW-04, then ST-PW-03 again, then (answer empty) the
  draw proceeds. State at the RED: no ST-PW-04 exists, so the leg fails. Mutant: ST-PW-04 not followed by ST-PW-03; `x` read as the computer's source.
- **L3, `ms_w1t_plates_count` (§T9.2 step 1).** Plan leg: the answer ` 7 ` (spaces around a decimal 6-12). Decisive output: accepted as 7, ST-PW-03 with `<n>` 7
  (its text `how are the 7 words drawn?`). State at the RED: no row exists. Mutant: spaces not ignored, so ST-PW-02.
- **L4, `ms_w1t_plates_check` (§T9.2 step 5).** Plan leg: the correct two words in the wrong order (`holiday huge` at positions 1 and 5). Decisive output: the
  words screen again with ST-PW-08 first, then ST-PW-07 with the same positions. State at the RED: no check exists. Mutant: the two words compared as a set.
- **L5, `ms_w1t_hard_on_start` (§T6, §T9.1).** Plan leg: after ST-START-06's Enter, Esc, to `Start`, Enter. Decisive output: the body equal to its first
  showing (ST-HARD-01, an empty line, ST-T-12, …). State at the RED: the row is GREEN since S18; the leg is a guard added by build readings 5, seen
  passing at 0405ceae3 and failing with the goto path's kept warnings planted empty. Mutant: `Start` gone to again without its kept ST-HARD-01.

## 5. Tests that change (a rule per file)

The spec's §T17 is the list; this section gives each group its step and its rule. A test outside §T17's list that must change is a STOP (the build reports
it; never edit a test to pass). The gate checks that every existing test named in §T17 is a test function of the tree and is named below. Rule for every
group: rewrite in the RED commit of the step named; its expected cells are unchanged unless the group says so; delete only when a named new test replaces it.

- **S1: hot letter (§T11.1, §T19.1): `hot` lines read `<C>`, the field is the child's letter.** Rule: rewritten in S1's RED commit; fails there because the reader still wants a word. Tests (11): `ms_sit_hot_basic`, `ms_handback_roundtrip`, `ms_handback_pairing`, `ms_sit_hot_brought_child`, `ms_verify_hot_match`, `ms_verify_hot_letter_a`, `ms_rr_hot_record_route`, `ms_sit_hot_brought_12_words`, `ms_sit_hot_brought_parent_passphrase`, `ms_rr_handback_strict`, `ms_rr_handback_reader`. One-line change outside §T17 (a fixture helper, not a test; not a STOP): `crates/mr-cli/tests/root_fixtures/mod.rs:831`'s `HandBack { .. }` literal gains `practice: false` (S1's skeleton).
- **S7: ST-FILE-08's plan form (§T19.7).** Rule: rewritten in S7's RED commit (`late_root`, `two_hot` take the new plan form); the hand-back form's tests are unchanged. Tests (2): `ms_plan_block_rules`, `ms_rr_handback_strict`.
- **S13: TUI rows read §T3's frame through `common::Term`'s body-region read.** Rule: rewritten in S13's RED commit; each reads its text in the body region's rows joined with spaces, and no screen ends with ST-UI-03; the two `ms_walk_tui_plate_*` rows and `ms_tui_restores_terminal` send `y` after Ctrl-C at S21 (their Ctrl-C then opens ST-Q-01), not at S13. Tests (11): `ms_tui_screen_layout`, `ms_tui_dice_keys`, `ms_tui_dice_hand_bits_toggle`, `ms_tui_root_dice_hand_bits`, `ms_walk_tui_plate_pass_hidden`, `ms_walk_tui_plate_refusal_visible`, `ms_tui_restores_terminal`, `ms_tui_verify_after_restore`, `ms_tui_session_end`, `ms_tui_signal_restores`, `ms_w1b_valve_tui_once`. The last three share the helpers `to_method`, `to_dice` and `to_plate_pass`, so they read the body region from S13 too (§T17's "every `sit` row of `tests/tui.rs`"; STOP-B3, build readings 3, ruled by the architect 2026-11-19): `ms_tui_session_end`'s waits and its two screen reads take the body region (S27's group rewrites it again); `ms_tui_signal_restores` needs no edit beyond the helpers (its ST-END-03 is S21's); `ms_w1b_valve_tui_once` (W1b, in no other group) reads the body at every screen it waits on and passes iff no screen shows ST-HARD-01 `could not lock its memory in RAM (` on two rows, some screen shows it, and the screens that show it are one run, then ends by SIGTERM after ST-PL-04 (so it reaches no hand-back; its TRACE Expected cell is unchanged). S14's build report shows `ms_w1b_valve_tui_once` failing with `crate::valve::take_report` no longer called by the TUI (review r1 I-2's plant) and passing without the plant.
- **S15: the plates answers (§T16) join the C answers, I3 is opened with `sealed::open(<file>, PW6)`, ST-PL-01's new text.** Rule: rewritten in S15's RED commit: every test whose session reaches its first plate row with a usable RAM folder (through `common::live_c`, `common::live_plan`, `common::to_plate_screen`, `c_tail`, `c_run` and the helpers §T17 lists) answers the `Plates password` row first; `ms_payload_one_block`, `ms_sit_brought_12_yes`, `ms_sit_brought_plate_choice`, `ms_sit_root_fp_screen_only` compare the opened payload, not the bytes; `ms_sit_engrave_no_resends` asserts the same salt (bytes 16-31) and a different iv; constants `ST_PL_01` and `common::ST_PL_01_C` and the literals in `walk.rs`, `sit_roots.rs`, `sit_hot.rs` take the new text. The build lists the tests from the code, as the first S25 group. Tests (6): `ms_walk_root_plate_screen`, `ms_payload_one_block`, `ms_sit_brought_12_yes`, `ms_sit_brought_plate_choice`, `ms_sit_root_fp_screen_only`, `ms_sit_engrave_no_resends`.
- **S21: ST-END-03's new text and Ctrl-C asks (§T8).** Rule: rewritten in S21's RED commit: every test whose expected text holds ST-END-03 takes its new text (the constant `ST_END_03` of `sit_core.rs`, `start.rs`, `tui.rs`); a test that sends Ctrl-C then sends `y`. Tests (4): `ms_tui_restores_terminal`, `ms_tui_signal_restores`, `ms_sit_stop_at_end_prompt`, `ms_sit_hand_back_tmp_link_eof`.
- **S24: `glossary` in `--help`.** Rule: `ms_cli_args_and_version`'s subcommand `--help` loop gains `glossary` at S23's RED commit and `practice` at S33's; its `--closing-in`-without-`--closing-out` leg is unchanged. Tests (1): `ms_cli_args_and_version`.
- **S25: the `skip` line for ST-W-L1, §T10.1's I8, the rewritten ST-CL, ST-END and ST-W texts.** Rule: rewritten in S25's RED commit; withdrawn: `ms_walk_start08_paths` and `ms_start_closing_flags_first` (the consts `ST_START_08`, `ST_START_09` of `start.rs` go with them; `ms_w1t_closing_default_paths` and `ms_w1t_closing_flags_any_plan` replace them) and `ms_start_closing_flags` (withdrawn the same way); every other row of the group gains the `skip` line before its end's Enter, or §T10.1's I8, an empty line for `ready` and `skip` for `later`, and the new texts; the helpers `start`, `write_i8`, `ready_then_cl01`, `end_later`, `mr_create` change with them (`mr_create`'s `--hot-record` has taken the letter form since S2 without an edit: `hot.word1` holds the letter). Tests (87): `ms_plan_letter_a_warns`, `ms_start_stale_wipe`, `ms_ram_none_warns`, `ms_net_none_silent`, `ms_net_signet_warns`, `ms_net_main_override`, `ms_sit_drawn_coins`, `ms_sit_drawn_dice_hand_equals_coins`, `ms_sit_drawn_pills_equals_coins`, `ms_sit_drawn_dice_hashed`, `ms_sit_passphrase_prompts`, `ms_sit_brought_24`, `ms_sit_brought_12_yes`, `ms_sit_root_grown`, `ms_sit_grown_passphrase`, `ms_sit_grown_emergency_passphrase`, `ms_sit_root_fp_screen_only`, `ms_sit_plate_order`, `ms_sit_skip_ack`, `ms_sit_root_skip_covers`, `ms_sit_handback_atomic`, `ms_sit_hot_basic`, `ms_sit_hot_other_length`, `ms_sit_hot_exhausted_no`, `ms_sit_hot_brought_child`, `ms_sit_hot_brought_none`, `ms_sit_hot_brought_made_before`, `ms_sit_hot_words_screen`, `ms_start_closing_flags`, `ms_sit_closing_ready_pass`, `ms_sit_closing_later`, `ms_sit_closing_later_no_plate`, `ms_sit_closing_bad_files`, `ms_closing_files_roundtrip`, `ms_closing_i8_parse`, `ms_walk_start08_paths`, `ms_start_closing_flags_first`, `ms_sit_closing_bad_command`, `ms_sit_closing_ready_fail`, `ms_sit_closing_tmp_link_removed`, `ms_sit_stop_after_handback`, `ms_sit_transcript_drawn`, `ms_walk_closing_and_end_texts`, `ms_walk_stop_texts`, `ms_sit_handback_write_failure`, `ms_sit_hand_back_tmp_link_removed`, `ms_sit_plates_tmp_link_removed`, `ms_sit_eof_stops`, `ms_sit_start_screen_names`, `ms_sit_start_screen_hotq`, `ms_sit_wipe_on_sigterm`, `ms_start_stale_link_eof`, `ms_sit_check_screen_named`, `ms_sit_dice_hand_too_few`, `ms_sit_dice_hand_too_many`, `ms_sit_draws_bad_character`, `ms_sit_method_default`, `ms_sit_pills_counts_and_words`, `ms_sit_plates_write_failure`, `ms_sit_hand_back_tmp_file_unlinked`, `ms_sit_hand_back_tmp_folder`, `ms_sit_transcript_hot`, `ms_sit_transcript_root`, `ms_plan_hot_seat_optional`, `ms_sit_hot_brought_letter_taken`, `ms_sit_hot_brought_not_child`, `ms_sit_hot_brought_other_answer`, `ms_sit_hot_brought_refusals`, `ms_start_lock_link_removed`, `ms_start_stale_file_removed`, `ms_start_stale_link_removed`, `ms_verify_ambiguous`, `ms_verify_grown_mismatch`, `ms_verify_hot_mismatch`, `ms_verify_key_match`, `ms_verify_key_mismatch`, `ms_verify_no_block`, `ms_verify_root_match`, `ms_verify_root_mismatch`, `ms_verify_selector_absent`, `ms_verify_selector_disagrees`, `ms_verify_writes_nothing`, `ms_walk_brought_letter_and_passphrase`, `ms_walk_hot_found_text`, `ms_walk_passphrase_and_grown_lines`, `ms_walk_root_plate_screen`, `ms_w1b_valve_unlocks` (it writes an I8 through `write_i8`, `tests/closing.rs:560`).
- **S27: the TUI hand-back flow.** Rule: rewritten in S27's RED commit (`Hand-back`, `Wallet check` and `End` are three rows; `Hand-back` writes at its Enter and continues as `Wallet check`, §T9.3); every other TUI test (frame or pty), base or W1T, that reaches the hand-back types one Enter on `Hand-back` before the file exists (W1T Q3) and, from S29, one Enter on ST-W-09 before a run (W1T Q7); a TUI pass opens `End` with no ST-CL-03 and ST-UI-01 between; a fail renames the I8 `<closing-in>.failed`; line mode's answer lists do not change (§T17's W1T walk bullet). Tests (1): `ms_tui_session_end`.
- **unchanged: read and found unchanged (§T17).** Rule: not edited; the gate only checks it still exists. Tests (2): `ms_start_file_refusals`, `ms_exit_codes_pinned`.

## 6. Test seams

Where each fake gets in; nothing reaches a real node, cookie or network by accident (the base's seams stand: fresh `XDG_RUNTIME_DIR` under `/dev/shm`,
`TMUX` and `STY` removed, no `script` ancestor, the `ms_net_*` rows the only readers of the host's network device list).

- **The terminal backend.** The TUI writes to fd 2 and reads fd 0 through libc (§T2); there is no backend object to fake. The renderer is the pure
  function `tui::frame(model, w, h)`, so a **frame row** needs no pty. `mr-sitting` is a binary crate, so integration tests cannot call its internals:
  frame, seam and unit rows are `#[cfg(test)]` modules under `crates/mr-sitting/src/w1t_tests/` (`frame.rs`, `steps.rs`, `bk.rs`, `plates.rs`, `wait.rs`, `practice.rs`, declared
  from `main.rs`), as W1's unit rows are (STOP-P4). Pty rows and line-mode binary rows are `crates/mr-sitting/tests/w1t_pty.rs` and `w1t_line.rs`, each listed
  in `tests/all.rs` (the `every_test_file_is_listed` test). Pty rows use `common::Term` (200 x 50) and its body-region read.
- **The frame driver** (`w1t_tests::Driver`, built at S13): a plan fixture and a temp folder set, the injected key sequence (bytes through the real key
  parser), an injected size, and an injected clock for the 50 ms Esc wait and the 500 ms poll; it returns the frames. Rows that say "waits 1 s" or "1.5 s"
  use the real clock through the driver's `advance`, never `thread::sleep` in the row. Frame rows read the `tui::frame` text only. The driver also runs line mode in process: stdin bytes in, the stderr lines and the exit code
  out, the session's line reader and writer passed as parameters.
- **The secret screen buffers** (§T2): `ms_w1t_frame_zeroizing` is a compile-time and run-time type check (a function that takes `&Zeroizing<String>`
  for `tui::frame`'s result and the body line type, and a `Zeroizing<Vec<u8>>` input buffer) plus the fd-2 writer's type, which has no `BufWriter`,
  `LineWriter` or `Stderr` lock. Rows read frames; none reads memory, so what the terminal emulator keeps is not tested (§T2 says so).
- **Practice mode fixtures**: the library `crates/mr-sitting/practice/<case>/` (five files per case) and `cases.txt`, generated by S35 and read by
  `practice::tags` and the loader. The row `ms_w1t_practice_library_current` builds every file in memory and compares bytes; with `MR_PRACTICE_WRITE=1` it
  writes them (the generator, `scripts/practice-library.sh`, is the only caller); the env var is read by the test only, never by the binary.
- **The RNG seam** (§T9.2): `fn(&mut [u8]) -> io::Result<()>` for the words, salt and iv, replaced in the unit tests of `plates.rs`; the binary has no flag for
  it. Binary rows answer the `Plates password` row with a hand source (the plates answers), so their words are known.
- **The hardening, swap-probe and lock seams** (§T9.3): the lock result and `/proc/swaps`'s path and read are parameters in the unit test, as base row
  `ms_start_hardening_warning`'s. The third leg of `ms_w1t_wait_text_lock` runs against W1b's valve (`valve.rs`).
- **The rename seams** (`ms_w1t_fail_rename_fails`, `ms_w1t_back_rename_fails_second`): the closing-file and hand-back renames go through one function
  parameter that the unit test replaces with a failing one (read-only, as the spec words it).
- **The run-hold seam** (T18 item 17, S29): the worker, once steps 1-3 return, waits on a channel the test releases before it hands over its result; present
  only in the unit-test build (`#[cfg(test)]`), not in the binary and not in its flags; the in-flight rows are therefore frame rows (§T21 says so).
- **The mr binary** for `ms_w1t_hot_record_*` and `ms_w1t_verify_hot_record_letter` is the one the mr-cli tests already build (`assert_cmd`, as the other
  `tests/*.rs` files); the closing check's `mr create` runs of the sitting rows use `common::mr_bin()`.
- Fixture seeds are signet test seeds only; no row reads a real keystore, node or cookie. The two real-time rows (`ms_w1t_no_poll_during_run`, the polls)
  run on the driver's clock.

## 7. FOLLOWUPS

Owned by the build, closed by a named GREEN commit on the build branch: the commit's message carries `Closes: <id>` and the commit changes the line's
`(owed-to-build...)` to `(resolved <step>)`; a line closed in parts carries `Part-of: <id>` in the earlier commits. The plan adds the lines `w1t-bi-01` …
`w1t-bi-18`, `w1t-bi-20` (one per spec build item, in `design/FOLLOWUPS.md`, this commit) and finds the two the spec fold filed for items 19 and 21. Plan mode passes
only while every OWNED line is `owed-to-build`; `--built` accepts either form; `--built --full` requires every OWNED line `(resolved <step>)`. The gate maps each
spec build item 1-21 to its FOLLOWUPS id (the `ITEM` lines).

ITEM 1 w1t-bi-01
ITEM 2 w1t-bi-02
ITEM 3 w1t-bi-03
ITEM 4 w1t-bi-04
ITEM 5 w1t-bi-05
ITEM 6 w1t-bi-06
ITEM 7 w1t-bi-07
ITEM 8 w1t-bi-08
ITEM 9 w1t-bi-09
ITEM 10 w1t-bi-10
ITEM 11 w1t-bi-11
ITEM 12 w1t-bi-12
ITEM 13 w1t-bi-13
ITEM 14 w1t-bi-14
ITEM 15 w1t-bi-15
ITEM 16 w1t-bi-16
ITEM 17 w1t-bi-17
ITEM 18 w1t-bi-18
ITEM 19 w1t-stop-t6-plates-sealed
ITEM 20 w1t-bi-20
ITEM 21 w1t-q3-plates-digest-line
OWNED w1t-bi-01
OWNED w1t-bi-02
OWNED w1t-bi-03
OWNED w1t-bi-04
OWNED w1t-bi-05
OWNED w1t-bi-06
OWNED w1t-bi-07
OWNED w1t-bi-08
OWNED w1t-bi-09
OWNED w1t-bi-10
OWNED w1t-bi-11
OWNED w1t-bi-12
OWNED w1t-bi-13
OWNED w1t-bi-14
OWNED w1t-bi-16
OWNED w1t-bi-17
OWNED w1t-bi-18
OWNED w1t-bi-20
OWNED w1t-stop-t6-plates-sealed
OWNED w1t-q3-plates-digest-line
OWNED w1t-i4-line-skip-red
OWNED w1t-plan-r3-i2
OWNED w1t-plan-r3-i3
CLOSE w1t-bi-01 S2
CLOSE w1t-bi-02 S26
CLOSE w1t-bi-03 S37
CLOSE w1t-bi-04 S14
CLOSE w1t-bi-05 S32
CLOSE w1t-bi-06 S32
CLOSE w1t-bi-07 S18
CLOSE w1t-bi-08 S30
CLOSE w1t-bi-09 S34
CLOSE w1t-bi-10 S35
CLOSE w1t-bi-11 S24
CLOSE w1t-bi-12 S35
CLOSE w1t-bi-13 S37
CLOSE w1t-bi-14 S36
CLOSE w1t-bi-16 S6
CLOSE w1t-bi-17 S30
CLOSE w1t-bi-18 S32
CLOSE w1t-bi-20 S18
CLOSE w1t-stop-t6-plates-sealed S16
CLOSE w1t-q3-plates-digest-line S16
CLOSE w1t-i4-line-skip-red S26
CLOSE w1t-plan-r3-i2 S4
CLOSE w1t-plan-r3-i3 S35
NOTOWNED w1t-bi-15
MINOR w1t-i4-worker-zeroize
MINOR w1t-i4-line-enter-prompt
MINOR w1t-walk-folds-m1
MINOR w1t-walk-folds-m2
MINOR w1t-walk-folds-m3
MINOR w1t-t8-fold-minor-pl01b-v02-title
MINOR w1t-t8-fold-nit-w6-pending
MINOR w1t-plan-r1-m1
MINOR w1t-plan-r1-m2
MINOR w1t-plan-r1-m3
MINOR w1t-plan-r1-m4
MINOR w1t-plan-r1-m5
MINOR w1t-plan-r1-m6
MINOR w1t-plan-r1-n1
MINOR w1t-plan-r1-n2
MINOR w1t-plan-r1-n3
MINOR w1t-plan-r1-n4
NOTOWNED w1t-walk-mr-checklist-signer-first
DEFERRED-CLOSED w1-walk-glossary S24
DEFERRED-CLOSED w1-walk-hard-tui S18

Item 15 (rw, the W2 owner's) is not this build's: `w1t-bi-15` is `owed-to-build` with owner "W2 owner (refugium-wallet)" and is `NOTOWNED` here. Also closed by
this build (status `deferred` today; the closing GREEN changes it to `(resolved <step>)`): `w1-walk-glossary` (S24) and `w1-walk-hard-tui` (S18). The build also
decides the deferred minors that name "W1T build" as owner (`w1t-i4-worker-zeroize`, `w1t-i4-line-enter-prompt`, `w1t-walk-folds-m1` … `m3`,
`w1t-t8-fold-minor-pl01b-v02-title`, `w1t-t8-fold-nit-w6-pending`): listed, not planned; the whole-diff review reads them. `w1t-walk-mr-checklist-signer-first` is
`mr create`'s checklist text (a W-14 text change, class A) and is not this build's.


Lines the gate reads for CHANGE needles (a file, a 1-based line, a needle that is on that line at `BASE`):

CHANGE crates/mr-codec/src/hotrecord.rs 70 pub fn split_value
CHANGE crates/mr-codec/src/app/create/hotrun.rs 745 word_letter(k + 1
CHANGE crates/mr-codec/src/app/verify/parentage.rs 192 split_value(value, false)
CHANGE crates/mr-cli/src/create.rs 285 the child's word 1
CHANGE crates/mr-cli/src/upgrade.rs 207 the child's word 1
CHANGE crates/mr-cli/src/verify.rs 48 (its word 1 optional)
CHANGE crates/mr-codec/src/app/verify.rs 614 a.seeds.read(r)
CHANGE crates/mr-codec/src/app/request.rs 341 /// Seed L's BIP-39 passphrase


## 8. Filters and the finished build's counts

Machine-read by the gate: `FILTER <package> <count at the finished build> <count now> <nextest expression>`. A short or zero count is a miss; `--built` also requires
every row of section 3's table to be exactly one test of its package. Counts: codec 13; `mr-cli` 3; `mr-sitting` 110 (the spec rows and the eight plan rows
that section 3 places in `mr-sitting`). "Count now" is 0 for every line (no W1T test exists at plan time).

FILTER mr-sitting 30 0 test(/^w1t_line::ms_w1t_/)
FILTER mr-codec 13 0 test(/^sitting::ms_w1t_/)
FILTER mr-cli 3 0 test(/^w1t_hot_letter::ms_w1t_/)
FILTER mr-sitting 7 0 test(/^w1t_tests::frame::ms_w1t_/)
FILTER mr-sitting 9 0 test(/^w1t_tests::plates::ms_w1t_/)
FILTER mr-sitting 4 0 test(/^w1t_pty::ms_w1t_/)
FILTER mr-sitting 34 0 test(/^w1t_tests::wait::ms_w1t_/)
FILTER mr-sitting 11 0 test(/^w1t_tests::practice::ms_w1t_/)
FILTER mr-sitting 14 0 test(/^w1t_tests::steps::ms_w1t_/)
FILTER mr-sitting 4 0 test(/^w1t_tests::bk::ms_w1t_/)

The full gate (`--built --full`) runs, to files under `GATE_LOG_DIR`: `cargo fmt --check`; `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`;
`cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast` (expect baseline + 123 listed, 0 failed); `cargo test --locked --workspace --doc
--all-features`; rustdoc with `-D warnings` (CI's doc job); `bash ci/repro/vendor-freshness.sh`; `bash ci/code-docs-check.sh`; `python3 scripts/trace-quote-check.py`;
`python3 scripts/trace-runs-check.py`; `python3 scripts/test_trace_quote_check.py`. CI's other jobs (`test-windows`, `test-macos` build the member's non-Linux stub; `regtest` needs Bitcoin Core) run on the PR; the toolkit's
`manual` job runs on the toolkit PR; the coordinator runs the mutation gate. No `.github/` change is planned (the diff allow-list says so).

## 9. The gate and its coverage map

`design/PLAN_w1t_tui-coverage.tsv`: one row per line of the spec outside §T15 and §T16 (quote = the line, section, "covered by <row or step or FOLLOWUPS id>" |
"not this plan's: <owner>"), one row per §T15.1 text (quote = the text's first backquoted span or its cell's start, section = the ST id) and one per §T16 row
(quote = the row name). `bash scripts/plan-w1t-tui-gate.sh` checks: the spec gate passes; every quote occurs in the spec (whitespace-normalised); every row, step
and FOLLOWUPS id an owner cell names exists; every spec line outside the two tables is a quote of the map; every §T15.1 text and §T16 row is in the map; every
spec row and plan row is in the plan's table once; every T18 item 1-21 maps to a FOLLOWUPS id that is `owed-to-build`; every existing test §T17 names exists
and is named in section 5; the FILTER counts (now in plan mode, finished in `--built` mode); the CHANGE needles at CHANGE_BASE; the OWNED, NOTOWNED and MINOR lists
against FOLLOWUPS; with `--built` (and `BUILD_BASE`) the exact-one-test check per row, every row in `TRACE_mr_sitting.md`, the diff allow-list (no `.snap`, no
`.github/`, `vendor/` and `Cargo.lock` allowed, but a TUI crate in `Cargo.lock` refused; section 1), the crate's file set, `trace-quote-check.py`, and with `TOOLKIT_DIR` the toolkit's `lint.sh` against the
built `mr`.

The gate does NOT check: that a RED test fails for the stated reason or that a named wrong implementation is caught (the build shows each RED run; the whole-diff
review reads the mutants); that a test's expected output equals the spec's; that a coverage owner is the best one for its sentence (existence only; a sentence mapped
to a row is covered only as far as that row's Expected cell pins it); that the toolkit manual's words equal the spec's (the lint checks verbs and flag-table flags of
`mr` only, and nothing of `mr-sitting`); the order of steps beyond "a row's step exists"; the toolkit PR's own CI; the mutation gate; that the frame driver can be built
as section 6 says; that `mr create` mints each practice case's card (§T12.7's build STOP); that `Cargo.lock` and `vendor/` add only section 1's crates.

## 10. STOPs and questions (undecided; the spec and rulings do not decide)

The plan is written to each recommendation.

- **STOP-P1, the base moved.** `plan/w1t-tui` is cut from c67260527; `origin/master` has 22 commits it lacks, including W1b (`valve.rs`, `hardening.rs`, `wipe.rs`, tests
  `closing.rs`, `rootchild.rs`, `tui.rs`, `walk.rs`). The spec's §T17 greps were read at 1cbb2fa26 and 9d4e9a345. Options: (a) the coordinator merges `origin/master` into the
  plan branch before the build is cut (the gate's name-exists check then re-greps §T17's names); (b) the builder merges at S0. Recommendation (a). Touches S0.
- **STOP-P2, item 2's place in the build order.** §T18 puts item 2 (the I8 grammar) in the first group, "landable alone". The stricter grammar alone breaks the existing closing rows
  with no change listed for them before the wallet check is built. Options: (a) build item 2 at S25 with item 8's line-mode half (the plan); (b) land the grammar first with a shim that
  still reads the old I8 (a product point: which old grammar to keep). Recommendation (a). Touches S25-S26. Ruled (a) (architect 2026-11-18); spec §T18's build order says so.
- **STOP-P3, ST-PR-08's fills.** §T15.1 gives `practice files go into <dir>: the plan <file> now; …` but not whether `<dir>` is the path as given or made (relative) or absolute, nor
  whether `<file>` is a bare name or a path. Row `ms_w1t_x_practice_start_body` asserts only that `<dir>` ends `practice-one-seed` and `<file>` holds `refugium-plan-<plan-id>.txt`.
  Options: (a) the spec fold decides; (b) leave as asserted. Recommendation (a), before S33. Ruled (architect 2026-11-18, FYI Brian).
- **STOP-P4, where frame rows live.** §T16 puts "the rest" in `crates/mr-sitting/tests/` and defines a seam row as a unit test in `crates/mr-sitting/src/`; a frame row calls
  `tui::frame` and the session model, which a binary crate's integration tests cannot reach. Options: (a) frame, seam and unit rows are `#[cfg(test)]` modules in `src/` (the plan);
  (b) give `mr-sitting` a library target (changes the crate layout W1's gate checks). Recommendation (a). Ruled (a) (architect 2026-11-18).
- **STOP-P5, rows with no marker whose Expected cell names the TUI.** `ms_w1t_wide_check_wrong_seat` (the waiting screen stays open with ST-W-02 and ST-W-03, `s`, `End`),
  `ms_w1t_wide_check_record_over_seat` and `ms_w1t_wide_check_record_over_seat_only_filled` ("in the status line", "the screen keeps polling") have no `frame` or `line` marker in the Run
  cell. §T16 says an unmarked row runs line mode. Options: (a) build them as frame rows (the plan; S27 and S29); (b) as line-mode rows with a reading of "status line" the spec does
  not give. Recommendation (a), and the spec fold marks them. Ruled (architect 2026-11-18): frame rows; the two record-over-seat rows also run line mode in process (the driver's line mode, M-1).
- **STOP-P6, authority outside this repository.** S37 needs a toolkit PR (`docs/manual/src/40-cli-reference/45-mr.md`, `46-mr-sitting.md`) and then `ci/toolkit-manual.rev`; S35's
  `scripts/practice-library.sh` and this plan's gate each need a row in the coordinator repository's `scripts/catalog/mnemonic-refugium.tsv`. Recommendation: the build brief
  authorises the toolkit PR (merge order of CLAUDE.md: toolkit first, then the pin), and the coordinator files the two catalog rows (text in the report).

## 11. The toolkit manual (lockstep)

W1T changes `mr` printed text and the one flag value form (`--hot-record`'s `=<C>` letter, ST-MR-01 … ST-MR-03, the `--help` lines of `create`, `upgrade`, `verify`), and
`mr-sitting`'s subcommands (`practice`, `glossary`), keys, texts and closing flags. Evidence it is documented (run at plan time on toolkit `origin/master` e43333df):
`git show origin/master:docs/manual/src/40-cli-reference/45-mr.md | grep -n -- 'hot-record'` hits the prose (L1869 "its word 1") and the flag tables (L2035, L2877, L4569) and the synopsis
(L2014 `[=<word>]`); `git show origin/master:docs/manual/src/40-cli-reference/46-mr-sitting.md | grep -n -i 'closing'` hits the `sit` synopsis and flags (L12, L21, L22) and the
closing check text (L151, L155). So:

- **Manual step S37 (toolkit worktree, branch from `origin/master`):** `45-mr.md`: the `--hot-record` rows and prose take the letter form; `46-mr-sitting.md`: `practice` and
  `glossary` pages with their texts, the TUI keys (§T4), the wallet check for every plan (the texts of ST-W, ST-CL, ST-END), the optional closing flags with their defaults, the
  sealed plates file and the `Plates password` row (T18 items 13, 19c, 21c). The page follows the finished texts of S30, S32 and S35, so it is written after them.
- **Lint:** the toolkit's `docs/manual/tests/lint.sh` with `MR_BIN` the `mr` this build makes (as the gate's `TOOLKIT_DIR` leg runs it); it checks `mr`'s verbs and flag-table flags
  only, not printed text and not synopses, and not `mr-sitting` (`git grep sitting origin/master -- docs/manual/tests` has no hit: FOLLOWUPS `w1-plan-r1-m11`'s toolkit lint FOLLOWUP is still
  open), so the words are checked by the build's reviewer against §T15.1, not by a tool.
- **Pin:** after the toolkit PR merges, `ci/toolkit-manual.rev` is set to toolkit `master` (that merge commit or later) in this PR before it is offered for merge (CLAUDE.md); CI's
  `manual-mr` job refuses a pin off the first-parent history.
