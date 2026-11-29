# Build report: W1 phases 1-3 (`mr-sitting`), Sonnet 5.5 (claude-sonnet-5-5), resume 1

Branch `build/w1-sitting`, resumed at bf39906fb (STOP-B1 ruled and folded). Plan gate at start:
`RESULT: PASS (0 misses; 867 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)`.
Tools: `unshare -rnm true` 0, `prlimit --memlock=8388608 true` 0, host devices besides `lo` present, cargo 1.85.0.

## S1 (RED, codec) and S2 (GREEN, codec)

- RED commit cdac0ba4b: skeletons `plan.rs`, `payload.rs`, `closing.rs`, `verify_code` as `unimplemented!()`;
  fixtures `plan-{full,c,c-main,k,kb,root,root-e,hotq,none2}.txt`; 23 codec rows; TRACE rows (spec rows verbatim,
  3 plan rows, legs 18-27 appended). RED command (printed): `cargo nextest run --locked -p mr-codec -E
  'test(/^sitting::ms_(plan|payload|closing|verify_code|exit_codes|fixtures)_/)'`, rerun with `--no-fail-fast`:
  23 run, 21 failed with `not implemented`, 2 passed (the REG rows `ms_exit_codes_pinned`,
  `ms_fixtures_not_published`). Output: `/scratch/cache/w1-s1-red2.txt`.
- GREEN: I1 parser/writer with the E-SIT-1/-2 line and order rules, I3, I8, I9, `verify_code`. 23 of 23 pass.
  Three of my own expected line numbers were wrong at the RED commit (arithmetic in `ms_plan_block_rules`, none in a
  plan leg) and were corrected in the GREEN commit; the code agrees with the spec at the corrected values.

### Readings applied (not in the spec or plan text; for the whole-diff review)
1. `hot-taken` letters: A to P, strictly ascending, no repeat (the spec's `<L,…|none>` has no range; A is allowed
   because a plan can have `key A`).
2. A bare line with no value (`title`, `arg`) is ST-FILE-09 with that key's rule.
3. I3 `ms1` value: refused (ST-FILE-09, reason `ms1: ms1 is a codex32 string starting ms1, in lower case with no
   space`) unless it starts `ms1` and is lower-case ASCII letters and digits; the reason does NOT echo the value (a
   secret), unlike the other ST-FILE-09 reasons.
4. A blank-line-separated second block in I8/I9 is ST-FILE-07 `unknown block <word>` (as I3's second block).
5. `ms_fixtures_not_published` (and every later row that holds a §9.6 string) keeps each string with `|` breaks (coins,
   dice) or ` zzz ` between words and removes them at run time: `crates/mr-cli/tests/fi2_scan.rs` scans every
   `crates/*/tests/**` source for letter-A phrases, 237-flip runs, 22-word pill runs and 92+ dice runs and fails on a
   tail in neither `PUBLISHED_TEST_TAILS` nor `root_fixtures::TEST_FIXTURE_TAILS`; plain §9.6 strings would trip it
   and the plan's section 5 lists no change to that list.

## S3 (mechanical, no RED) and STOP-B2

- S3 done as a WIP commit: `crates/mr-cli/src/main.rs` -> `lib.rs` (every `mod` `pub`, `#![allow(missing_docs)]`,
  `Cli`, `Command` and `run` pub, `parse_cli` and `card_out_of_variadics` pub fn, new `finish` and
  `install_panic_hook`), `main.rs` keeps `main` and `run_main`; `root::run` split into `preamble(letters)`, the shipped
  prompt and read, and `run_with_input(letters, source, draws, report)`; `[lib] name = "mr_cli"`.
  `cargo clippy --locked -p mr-cli --lib -- -D warnings` exit 0.
- Full run `/scratch/cache/w1-s3-full.txt`: 4784 run (4761 + 23), 4782 passed, 2 failed:
  `m12_fold_e45::m12_fold_usage_error_closed_list`, `m13a_fold_r5::m13a_fold_r5_single_writer_source_scan`. Both are
  outside plan section 5: STOP-B2 (`design/agent-reports/build-w1-sitting-stop-2.md`). S3 is not closed
  (`w1-bi-03` stays `owed-to-build`).
- S4's crate is drafted in a separate WIP commit (never built); resume there after the STOP is ruled.

## Resume 2 (Claude Sonnet 5.5, claude-sonnet-5-5), from a642fa1eb

- S3 closed (2ed0df35c): the STOP-B2 ruled edits (m12 L314, m13a L849/L860, trace-runs-check.py L60/L249/L269/L1344,
  its unit test L1626/L1632, trace.yml L33/L47, the two doc links). Checks: workspace nextest 4784 run, 4784 passed
  (`/scratch/cache/w1-s3b-full.txt`); `cargo doc -D warnings` 0; clippy workspace all-targets 0 and `-p mr-cli --lib` 0;
  `trace-runs-check.py` 0, its 65 unit tests OK. `w1-bi-03` resolved S3 (line edited in the S5 commit).
- S4 RED (rebuilt from the draft; workspace member; `Cargo.lock` gains the mr-sitting entry only; vendor-freshness OK):
  13 run, 13 failed: the six unit rows `not implemented`, the seven `rootchild::` rows the stub's exit 101
  (`/scratch/cache/w1-s4-red.txt`). `crates/mr-cli/src/lib.rs` gains `GIT_COMMIT`; `build.rs` watches mr-sitting.
- S5 GREEN: 13 of 13 pass (`/scratch/cache/w1-s5-green.txt`); clippy `-p mr-sitting --all-targets` 0. `w1-bi-10` resolved S5.

### Readings applied in resume 2 (spec silent; for the whole-diff review)
6. `mr-sitting root` and `child` take `--network` as a required flag (the §3.1 synopsis shows no default).
7. clap's own error text (`e.render()`) is printed for `mr-sitting`'s usage errors; values are paths, letters and cards.
8. End of input at ST-UI-01 (root/child, line mode) goes on; at ST-NET-04/05 it is "anything else": ST-NET-06, exit 1.
9. ST-D-16 `<n>` counts non-whitespace characters, 1-based (as `mr root`'s); for dice-hand the middle is `a digit 1 to 6`.
10. dice-hand with no rolls is ST-D-07 with 0 rolls and 0 bits; ST-D-16 is checked before the counts, the all-one-digit
    refusal (`RootDrawsNotMixed`) after them.
11. Stick property: `modules.dep` is read only when `/proc/modules` exists; unreadable then fails the property.
12. `#![allow(dead_code)]` in `main.rs` until `sit`/`verify` use the items (remove at S23).

- S6 RED (`/scratch/cache/w1-s6-red.txt`): 8 run, 8 failed (seven the stub's exit 101, `ms_line_mode_history_off` no ST-START-05).
- S7 GREEN (`/scratch/cache/w1-s7-green.txt`): 8 of 8 pass; clippy `-p mr-sitting --all-targets` 0. `w1-bi-04`/`-05` stay open (S11).

### Readings and open questions from S6/S7
13. An unreadable plan or hand-back file (an OS error, not a text error) prints `mr-sitting: plan <path>: cannot be read
    (<os error>)` (`hand-back` for I2), exit 2. The spec gives no text for it.
14. Order of the start refusals: lock, plan, hand-back exists (03), its folder (04), `--closing-out` exists (07),
    ST-START-08/09, network test, logger, mode, start screen. §3.1 names 08/09 "before any secret" only.
15. The start screen's brought seeds are listed once, first, as ST-NAME-03; keys in plan order after the roots.
16. End of input at ST-UI-01 of the start screen is the stop of §3.5: ST-END-03, exit 1 (the hand-back is not written).
17. QUESTION 1 (open; blocks `hot ?` plans at S19, none of S6-S18's rows): ST-NAME-05 is `Phone wallet seed (<person>), from
    seed <L>`; for `hot ?` the parent's letter is not known at the start screen (the brought seed's letter is its top 4 bits).
    `start_names` panics with `unimplemented!` for that plan; the text is the coordinator's to decide.

## Status at the end of resume 2 (Claude Sonnet 5.5, claude-sonnet-5-5)

Stopped at a step boundary (context budget), not at a STOP. Done: S1-S7 (S3 closed, S4 RED seen failing, S5 GREEN, S6 RED
seen failing, S7 GREEN). Next step for a fresh agent: S8 RED (`tests/sit_core.rs`, 17 `sit_core::` rows listed at plan
section 3 lines 246-262, plus `net::ms_net_none_silent`); S9 GREEN. Source state: `crates/mr-sitting/src/sit.rs` ends at
`unimplemented!("the session after the start screen (S9)")`; `wipe.rs` has `runtime_dir` and `Lock` only (stale wipe,
signal and panic wipes are S10-S11); `net::Ui`/`LineUi` is line mode only (the TUI is S25); `#![allow(dead_code)]` in
`main.rs` comes out at S23. FOLLOWUPS closed so far: `w1-bi-01` (S2), `w1-bi-03` (S3), `w1-bi-10` (S5); `w1-bi-04`, `-05` open to S11.
No PR opened, no toolkit worktree made, no `ci.yml` edit yet (S29), `.github/workflows/trace.yml` L33/L47 changed (S3, ruled).
Open question for the coordinator: QUESTION 1 above (ST-NAME-05 for `hot ?`).

## Resume 3 (Claude Sonnet 5.5, claude-sonnet-5-5): S8-S11

- S8 RED (b84df66c2; `/scratch/cache/w1-s8-red.txt`): 17 run, 17 failed (`sit` ends at `unimplemented!`, exit 101 / no plate screen).
  `common::Live` (talk to a running child), `c_answers()` and the §9.6 letter-C strings are in `tests/common/mod.rs`. TRACE rows + legs 1, 2, 5, 6 appended.
- S9 GREEN (7c1b8f258; `/scratch/cache/w1-s9-green.txt`): 38 of 38 pass; clippy 0. `session.rs`, `draws.rs`; `wipe::Ram`, `wipe::write_atomic`.
  RED-test fix in the GREEN commit: `ms_sit_passphrase_prompts`' want-list (the repeated ST-PP-01 has no ST-NAME prefix).
- S10 RED (014376cea; `/scratch/cache/w1-s10-red.txt`): 7 run, 5 failed, 2 passed. `ms_net_signet_warns` and `ms_net_main_override` pass at RED
  (the network test is from S5/S7 and the session from S9); the plan's RED reasons for those two are out of date. `wipe::wipe` stub was the seam for the unit row.
- S11 GREEN (048feaea0; `/scratch/cache/w1-s11-green.txt`): 45 of 45 pass; clippy 0. Closes `w1-bi-04`, `w1-bi-05`, `w1-plan-r3-i2`.

### Readings applied in resume 3 (spec silent; for the whole-diff review)
18. Words screen (§11.2 step 1): line 1 is the ST-NAME alone (no `: `: no T text starts that screen); then the words row-major, four per
    line, each `<n> <word>` (`{:>2} {:<8}`, two spaces between columns); then the ms1 string in groups of 4 on one line; then ST-PL-01.
19. A repeated prompt after a refusal (ST-M-02's ST-M-01, ST-PP-04's ST-PP-01) carries no ST-NAME prefix; only a screen's first line does.
20. ST-PL-09's answer other than a, e, s (ASCII case folded, trimmed): ST-PL-09 again, no ST-UI-02 (its text says y or n).
21. ST-PL-10's `<the keys it covers>` is the key's ST-NAME (several: to be fixed at S17 for a root).
22. Step 3 asks the plate passphrase whenever the typed plate parses as a seed, before the comparison (also when it equals another plate or none).
23. End of input after the hand-back is written (ST-HB-W2's wait, ST-END-01's Enter): the stop's text is ST-END-04; before: ST-END-03.
24. S9 builds method `3` (coins) only: methods 1, 2, 4 and ST-D-16 are `unimplemented!` until S13; a typed ms1 plate is read through `read_seeds` (S15 may share it).
25. The wipe prints ST-HARD-02 for the first failure only; a failed `plates` write to the RAM folder is silent (the screen still shows the plate).
26. Signals (SIGINT, SIGTERM, SIGHUP, line mode): a watcher thread wipes, unlinks the lock, prints ST-END-03 or ST-END-04, `_exit(1)`; installed by `sit` only.

### Resume 3, continued: S12, S13 and the readings addendum
- The coordinator's fold (866fe60cd, readings ruling E-SIT-6..16) was merged (b6c92c0dd, merge not rebase). Its REPLACE items (readings 8, 13, 14, 17)
  were built as an S10 addendum: RED e51c57836 (`/scratch/cache/w1-s10b-red.txt`: 4 run, 4 failed: `ms_sit_start_screen_hotq`,
  `ms_start_closing_flags_first`, `ms_start_unreadable_inputs`, `ms_net_eof_at_warning_stops`), GREEN 10d716006
  (`/scratch/cache/w1-s10b-green.txt`: 49 of 49 non-sit_draws tests pass). TRACE rows for the four plan rows are in the RED commit.
- S12 RED 59e34ba15 (`/scratch/cache/w1-s12-red.txt`): 8 run, 8 failed (methods 1, 2, 4 and ST-D-16 `unimplemented!`, exit 101).
- S13 GREEN 01d10ad1b (`/scratch/cache/w1-s13-green.txt`): 57 of 57 mr-sitting tests pass; clippy `-p mr-sitting --all-targets` 0.
- Readings 27-28 (spec silent): a pills run whose whole 252 bits are refused (Q9 or ST-D-17) starts again at ST-D-13a; after a refused word block only
  ST-D-13b is shown again (TOSS_RULE once per pills attempt, before the first ST-D-13b).
- Not yet run in this resume: the whole workspace nextest, `trace-runs-check.py` after S10-S12 rows (it passed after S8), doc, fmt, vendor-freshness.

Resume at (superseded by Resume 4): S14 RED (`tests/sit_brought.rs`, the S14 rows; plan section 3), then S15 GREEN (§8.2, §11.1 brought plates, §11.3). Head at this point:
the commit that carries this line. Merge `origin/build/w1-sitting` first if the coordinator pushed. S19 still needs the readings fold (it is on the
branch now: E-SIT-6 applied to `start_names`; `hot ?`'s later ST-NAME-05 keeps `from seed <L>` with the letter read at step 2).

## Resume 4 (Claude Sonnet 5.5, claude-sonnet-5-5): S14, S15

- Pre-S14 checks on a clean tree (a first workspace run failed only `rootchild::ms_cli_args_and_version` because the tree was dirty:
  version string `-dirty`; the 50 tests it did not reach were rerun: `-p mr-sitting` 57 of 57). Workspace nextest 4790 passed,
  `trace-runs-check.py` 0 new misses, `cargo doc` -D warnings 0, fmt 0. Nothing from S8-S13 needed a fix. Files: `/scratch/cache/w1-pre14-*.txt`.
- S14 RED (`/scratch/cache/w1-s14-red.txt`): 8 run, 8 failed (S9 session stops at `unimplemented!` for a brought key: exit 101 / no ST-BR-01).
- S15 GREEN (`/scratch/cache/w1-s15-green.txt`): 65 of 65 mr-sitting tests pass; clippy 0; fmt 0; trace-runs-check 0 new; fi2_scan 3 of 3.
  Test fix in the GREEN commit: `ms_sit_brought_letter_a` used entropy `0xa5..` (letter K); letter A is nibble 0 (now `0x05..`); TRACE row worded the same.
  New: `src/brought.rs` (§8.2 reader, ST-BR-02..05, shared with the typed plate), `Session::read_brought`, `make_brought`, ST-PL-12 / ST-PL-14 flow
  (`plate` / `plate_checked`), `Made.key_ix`, ST-PL-03's `12` or `24`.

### Rows waiting for a ruling (resolved in Resume 5: `ms_sit_transcript_brought` written)
- `ms_sit_transcript_brought`: the plan's list puts ST-NAME-03 after ST-BR-06 and before ST-PP-02, but §8.2 makes the key's name ST-NAME-02 from ST-BR-06 on
  and ST-NAME-03 is only the first line of the ST-BR-01 screen. Not written; needs the ordered list ruled (also: do ST-BR-06 and ST-PL-12 carry a name prefix).

### Readings applied in resume 4 (spec silent; for the whole-diff review; provisional until the architect's fold)
29. ST-BR-06, ST-BR-02..05 and ST-BR-08: no ST-NAME prefix (only ST-BR-01, the screen's first line, carries `Brought seed (<person>, <role>): `).
30. ST-PL-12 is a screen's first line: `<ST-NAME-02>: ` prefix. ST-PL-14 replaces ST-PL-03 and has no prefix (as ST-PL-03).
31. Refusal order in §8.2: a word not in the list (first by position), then the count (12 or 24), then the checksum; an empty block is ST-BR-03 with 0.
32. ST-BR-07 and ST-BR-09 end the session with the wipe and exit 1 and no ST-END-03; the brought stage runs before the RAM folder is made.
    For a clash with an earlier brought seed, the other key is named by ST-NAME-02 with its person and role.
33. ST-PL-12 `n`: the plate is titled `SEED <L>` in ST-PL-04..08 and ST-PL-10 (no payload written, no ST-PL-01/02); at ST-PL-09 `e` (engrave again)
    asks ST-PL-12 again.
34. Q4 is a constant in `session.rs` (`mr-codec`'s `seedrun` is crate-private); ST-BR-08 = `this seed has 12 words. ` + Q4 + ` Was word 1 ... (y/n)`, no full stop after Q4.


## Resume 5 (Claude Sonnet 5.5, claude-sonnet-5-5): readings-2 fold applied, readings 29-34 reconciled

Head at start f10492365 (checked). Fold = `architect-w1-build-readings2.md` (E-SIT-17..29).
- REPLACE 19, 23, 25 (the three S14-addendum rows): RED e69a56970 (`/scratch/cache/w1r5-red.txt`: 3 run, 3 failed for the stated
  reasons: ST-END-04 clause present; the plates write failure silent; ST-PL-03 unnamed); GREEN 733dc6fd6 (architect's scratch fix, the
  `session.rs` hunk applied by hand because S15 moved the code; 68 of 68 pass `/scratch/cache/w1r5-green2.txt`; clippy 0).
  `closing_due` is `false` until S19/S21.
- Reading 29 (no prefix on ST-BR-02..05, ST-BR-06, ST-BR-08): CONFIRMED-BY-ERRATUM (§15's closed screen list names ST-BR-01 only).
- Reading 30: ST-PL-12 prefixed CONFIRMED; ST-PL-14 unprefixed CHANGED: §15 lists "each check (ST-PL-03, ST-PL-14)" as screens, so it is named.
  RED dce0eed76 (`ms_sit_brought_plate_choice`, `/scratch/cache/w1r5-red2.txt`), GREEN in 733dc6fd6.
- Reading 31 (refusal order word, count, checksum; empty block = ST-BR-03 with 0): CONFIRMED-BY-ERRATUM (E-SIT-23). `brought::parse` already uses
  `is_ms1` after whitespace and `-` are removed. Pins added to `ms_sit_brought_refusals` (23 words with a bad one is ST-BR-02; `MS-1...` with a
  dash is ST-BR-05): they pass at once (REG).
- Reading 32 (ST-BR-07/09: wipe, exit 1, no ST-END-03; other key named by ST-NAME-02/03): NOT decided by the errata; §8.2 says "the wipe, exit 1". Kept.
- Reading 33 CHANGED (E-SIT-24): at ST-PL-09 `e` for an own-backup check makes the plate (§11.2 step 1, no second ST-PL-12); an own-backup check never
  gives ST-PL-05/06 (any other seed is ST-PL-07), and an own-backup key is no "other plate" for another key's check. RED bb36359dc
  (`/scratch/cache/w1r5-red3.txt`, 1 run, 1 failed: `e` went back to ST-PL-12), GREEN 47f760ad7 (69 of 69 pass). `plate_checked` returns `R<()>`.
  The title `SEED <L>` for ST-PL-04/-07/-10 was already built.
- Reading 34 (Q4 constant; no full stop after Q4): kept (no erratum touches it).
- NEW reading 35 (not in the errata): a brought key whose ST-PL-12 has not been asked yet counts as "another plate" (ST-PL-06, not engraved yet) in a
  step-4 comparison; it stops counting once its own answer is `n`. The spec's "a §11.1 plate with a payload" cannot mean a plate already shown (then
  ST-PL-06 would never print). For the whole-diff review.
- `ms_sit_transcript_brought`: WRITTEN (the errata decide it: ST-NAME-03 is only ST-BR-01's prefix; `Seed K (dave, heir): ` before ST-PP-02 and ST-PL-12; ST-BR-06
  unnamed). Passes at once (REG). Row removed from "Rows waiting for a ruling".
- Fix, unrelated to the errata: `start::ms_sit_wipe_on_sigterm` flaked 2 in 12 at 733dc6fd6 (stdin EOF and SIGTERM together: the watcher `_exit`ed while
  the main thread's wipe was half done, folder left). `Ram::wipe` now holds a `WIPING` mutex; `stop_on_signal` takes it before it prints and exits.
  40 of 40 reruns pass. No text changes.
- `design/TRACE_mr_sitting.md`: four rows added (the three S14-addendum rows and `ms_sit_transcript_brought`).

### S16 RED (resume 5)
- RED (`/scratch/cache/w1-s16-red.txt`, printed command `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_roots::/)'`, run with `-j 8 --no-fail-fast`):
  8 run, 8 failed (exit 101: `unimplemented!("roots (S17)")` at session.rs:183, "mr: internal error"). `trace-runs-check.py` exit 0, 0 new misses.
- Rows written: `ms_sit_root_grown` (legs 1, 2, 7, 11), `ms_sit_grown_passphrase`, `ms_sit_grown_emergency_passphrase`, `ms_sit_root_fp_screen_only`,
  `ms_sit_wrong_plate_checked`, `ms_sit_wrong_plate_not_yet`, `ms_sit_plate_wrong_passphrase` (leg 8), `ms_sit_root_skip_covers`. TRACE rows = the spec rows verbatim.
- The input scripts are my reading of §8.1/§11.1/§11.2 for plan-root (root plate first with ST-PL-15 then ST-PL-16 for B; key B's ST-PL-13 screen and Enter; plate SEED D;
  a typed seed that parses asks the plate passphrase(s) first, reading 22). Like S8/S14 they may need a corrected line at S17's GREEN; any such fix goes in the GREEN commit and is listed.

### Rows waiting for a ruling (Resume 5)
- `ms_sit_transcript_root` NOT written. The plan's list (line 395-400) reads `ST-NAME-01, K11, ST-NAME-04, ST-PP-05, ST-PL-13, ST-PL-15, ST-PL-16`, but §11.1 puts the
  root's plate (ST-PL-15 for the root, ST-PL-16 for its grown keys) BEFORE key B's ST-PL-13 screen, and ST-PL-15/16 are step-3 prompts of the root plate. Question for the
  coordinator/architect: the ordered list of `ms_sit_transcript_root`, and which ST-NAME prefixes ST-PL-15/-16 carry (they are `<ST-NAME>: ...` / `<ST-NAME-04>: ...` by §15's table).
  It is the 9th row of the filter `sit_roots::ms_` (plan counts 9): the count is 8 until it lands.
- Also open for S17: the root's draws screen texts ("type your 237 coin flips ...", `mr root`'s prompts) and what follows the root's coin block (I assumed nothing: an empty line ends the block, then the passphrase).


## Resume 6 (Claude Sonnet 5.5, claude-sonnet-5-5)

### S17 RED + GREEN
- Head after ff-merge: e2fbe3b8e. RED: `arch-w1-roots-test.patch` applied as is (`ms_sit_transcript_root`) plus its TRACE row; printed command
  `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_roots::ms_sit_transcript_root$/)'` failed at `unimplemented!("roots (S17)")`
  (`/scratch/cache/w1-s17-red.txt`; 1 run, 1 failed). `trace-runs-check.py` exit 0.
- GREEN: roots (§8.1 step 3, E-SIT-31 draws screens, K11/K12), grown keys (§8.4, §10: B51 and E-W2-9 asking rule), roots' plates first, ST-PL-13 screens
  (§11.1), ST-PL-15/-16 and the root-first compare (E-SIT-34), ST-PL-10's root cover text, I2 `root` blocks and a skipped root plate marking its grown keys.
  `sit_roots::` 9 of 9 pass; whole mr-sitting 78 of 78 pass (`/scratch/cache/w1-s17-all.txt`); clippy `-D warnings` exit 0. Closes `w1-bi-22`, `w1-bi-26`.
- Test fix in the GREEN commit (S16 note allowed it): `ms_sit_grown_emergency_passphrase` typed `ROOT_WORDS` at the root plate, but plan-root-e's letters
  (B,D,E,F) give another root than the B,D one; the row now derives its root, words and children from the plan's mask.
- Readings (Resume 6), none a new holder text:
  - A root's draws block that is empty (white space only): the prompt again, no text (§9.5 "Empty input (the prompt again)").
  - A root's coins are upper-cased before `root_from_draws` (§9.1); a refusal's text is `public_text` of K3's error (no `mr: `), the dice-hand refusal's
    text is `dice_hand_coins`'s message (now `pub(crate)`); after a pills refusal TOSS_RULE is not printed again (as §9.4 for a drawn seed).
  - `bip85::grown` failing (window exhausted, probability about 0) is an `expect`, so an internal-error exit; the spec gives no text.
  - ST-PL-13's screen calls the network re-test and writes no I3; the `plates` file of the previous plate stays until the next plate replaces it (§11.1 says "no I3").
  - A grown key's check of its own plate (non-creator, e.g. D) asks no passphrase and compares with the empty one.
- Rows waiting for a ruling: none.

### S18 RED (resume 6)
- `tests/sit_hot.rs` (16 rows: `ms_sit_hot_basic`, `ms_plan_hot_seat_optional`, `ms_sit_hot_words_screen`, `ms_sit_plate_order`, `ms_sit_transcript_hot`,
  `ms_sit_hot_other_length`, `ms_sit_hot_exhausted_no`, and the nine `hot ?` rows), `fixtures/w2-hot-vectors.txt` (byte copy of refugium-wallet `origin/main`
  `design/fixtures/w2-hot-vectors.txt`, sha256 1b6ceaab...5707 = the plan's VECTORS line). 16 TRACE rows (11 spec rows verbatim, 5 plan rows).
  RED (`/scratch/cache/w1-s18-red.txt`, printed command `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_hot::/)'`): 16 run, 16 failed, each exit 101 at
  `unimplemented!("the phone wallet seed (S19)")`. `trace-runs-check.py` exit 0.
- Readings (Resume 6, S18):
  - Every `hot` row passes `--closing-in` and `--closing-out` as two new paths (main.rs refuses a plan with a phone wallet without them, exit 2) and answers
    `later` just before the end's Enter; before S21 that `later` is read by ST-END-01 (any line), after S21 by ST-CL-01 (ST-CL-02, no I8 read).
  - Line mode: the phone wallet seed's step-5 screen starts with ST-NAME-05 + `: ` + ST-HOT-04 (or -02, -09), per §15's "every T text that starts a screen"; `ms_sit_transcript_hot`
    and `ms_sit_hot_other_length` assert that whole line; the `hot ?` rows only that the line ends with the text.
  - At ST-HOT-06 an ms1 string is refused as ST-BR-02 with `word 1` (it is one whitespace-free token); `ms_sit_hot_brought_refusals` asserts `word 1 is not a word of the BIP-39 English list`.
  - `ms_sit_hot_other_length` computes whether child 15 at 24 words is free (not the parent's letter, not in `hot-taken`, not B/C/D/K) and asserts `hot B 24 15` or ST-HOT-03 accordingly.
- Rows waiting for a ruling: `ms_sit_hot_taken_read_letters` (unit, `src/hot.rs`) NOT written: the plan names a function `taken` that is `unimplemented!()` but gives
  neither its module path, its arguments (plan, read letters?), nor its result type (`BTreeSet<u8>` of nibbles or of `char`?). Question for the architect: the signature of `hot::taken`.

### S19 GREEN (resume 6)
- `make_hot` (§8.5 both paths: `hot <L>` by `history::search_above` with ST-HOT-02 once for the other length; `hot ?` by ST-HOT-09, ST-HOT-06, the search by entropy
  over `bip85_child`, ST-HOT-07/-08), the phone wallet seed as a `Made` of `Kind::Hot` (its plate `HOT SEED <C>` with ST-HOT-05 before ST-PL-01 when `hot-plate yes`,
  else the §11.1 words screen with ST-HOT-05 and ST-UI-01), I2's `hot` block (`hot-key` lines at the plan's paths, `hot-parent-passphrase`, `hot-seat` only from the plan,
  `verified` iff `hot-plate yes`). `sit_hot::` 16 of 16 pass (`/scratch/cache/w1-s19-green.txt`); whole mr-sitting 94 of 94; clippy `-D warnings` exit 0.
  Closes `w1-bi-07` (its sitting parts S9, S17, S19) and `w1-bi-25` (sitting half).
- Readings (Resume 6, S19): the person in ST-HOT-05, ST-HOT-06, ST-HOT-09 and ST-NAME-05 is `hot-holder`; the taken set is `hot-taken` plus the letters of every made key
  (grown, drawn, brought as read); ST-HOT-04 is named (`<ST-NAME-05>: `) only when it is the first text of the screen (`hot <L>`, first search found), and unnamed after
  ST-HOT-02 `y` or on the `hot ?` path; ST-HOT-02's repeat after ST-UI-02 is the unnamed question.
- Rows waiting for a ruling: `ms_sit_hot_taken_read_letters` (see S18). The built `taken` is a private method `Session::taken` returning the letters as nibbles.
Resume at: S20 RED (`tests/closing.rs`), then S21 GREEN; `ms_sit_hot_taken_read_letters` once ruled.


## Resume 7 (Claude Sonnet 5.5, claude-sonnet-5-5)

Start: HEAD 7f91405e8 (S19 GREEN) = origin/build/w1-sitting; no fold had arrived (`git log HEAD..origin/build/w1-sitting` empty before S20 and S21).

### S20 RED (98b4b1b7e)
- `tests/closing.rs` (7 rows: `ms_sit_closing_bad_command`, `_bad_files`, `_later`, `_later_no_plate`, `_ready_fail`, `_ready_pass`, `ms_sit_stop_after_handback`), listed in `all.rs`;
  `sit_hot.rs`: `full_lines` and `full_child` made `pub(crate)` (`full_stdin` unchanged in output). 7 TRACE rows (4 spec rows verbatim, 3 plan rows).
  RED (`/scratch/cache/w1-s20-red.txt`, printed command `cargo nextest run --locked -p mr-sitting -E 'test(/^closing::ms_/)'`): 7 run, 7 failed:
  `ms_sit_stop_after_handback` at the ST-END-04 text (no `; the closing check was not run`); the six Live rows time out/close waiting for ST-CL-01 / ST-CL-03 / ST-CL-04.
  `ms_sit_closing_ready_pass` / `_ready_fail` run `mr create` first (RED shows it succeeds). `trace-runs-check.py` exit 0.
- `mr create` argument list I chose for the test (FOLLOWUPS `w1-spec-r3s-m1` asked for it): `create "wsh(sortedmulti(3,@0,@1,@2,@3,@4))" --network <net> --height 1000000 --time 1900000000 --preset none
  --no-other-cards-on-these-paths --seat-map <letters by seat> --root-record <hand-back> --root-first-card --same-seed --keys @j=<record>... --role <person>=<role>:<letter>...
  --hot-child L:<words> --first-hot-child L --hot-record L/<words>/<i>=<word1> --hot-key <4 records, ' paths> --hot-parent-passphrase no --hot-parent-fp <key L's fingerprint>`,
  stdin `Alice's phone`. I8's `arg` words are the `...'s parentage with seed ...` line's words after `mr verify`, `MR1_CARD` the card's strings, `KEY_n` seat n-1's record, `SEEDS_YOU_HOLD` kept.
- Readings (Resume 7, S20), none a new holder text: (1) `ms_sit_closing_later` uses plan-full (the only fixture with a phone wallet and a plate-less parent), so it asserts ST-CL-02's fixed head and
  ST-CL-01 once, and the `<source>` form (b) is asserted by `_later_no_plate` (the two rows overlap). (2) `ms_sit_closing_ready_fail`: "I8 naming another seed's words" is read as the form's `--hot-parent-fp`
  naming key D's fingerprint instead of B's (I8 holds no words; SEEDS_YOU_HOLD is filled by `sit`). (3) plan-full's hot-holder alice holds no other empty-passphrase seed, so no row shows the holder's other seeds in the seeds value.
  (4) `ms_sit_closing_bad_command`'s I8 carries `--seeds SEEDS_YOU_HOLD` and `--bogus`, so every order of the I8 checks reaches ST-CI-05.

### S21 GREEN (4fb92a3c8)
- `closing::load` (reads I8; ST-CI-01, -02 (plan-id, plan-sha256, network in that order), -03 (`--passphrase`, `--passphrase=`), -04 (adjacent `--seeds SEEDS_YOU_HOLD`), -05 / -02 `network` via `argv`),
  `closing::run_form` (`VerifyArgs::take_request`, `mr_codec::api::verify`, an `Io` that answers every secret question with seed L's passphrase and prints nothing for a question), `Session::closing_check`
  (ST-CL-01 until `ready` or `later`; other answers: ST-CL-01 again, no ST-UI-02), ST-CL-02 forms, I9 (atomic, 0600, ST-CL-07 retry), ST-CL-06, ST-CL-03/-04, ST-END-04's clause while a check is due
  (also in `stop_on_signal`: `wipe::register_closing_due`). `closing::` 7 of 7; whole mr-sitting 101 of 101 (`/scratch/cache/w1-s21-all.txt`); clippy `-D warnings` exit 0; fmt check ok; trace check exit 0.
  Closes `w1-bi-08` and `w1-bi-23` (marked `(resolved S21)` as plan section 7 says; note `w1-bi-23` also names verify rows `ms_verify_hot_letter_a`, `ms_verify_ambiguous`, which S22/S23 still owe).
- Readings (Resume 7, S21) where the spec text before the architect fold is silent; each follows the architect's pre-ruling E-SIT-37 (`/scratch/cache/architect-w1-build-r6.md`, not yet folded; re-check when it lands):
  - ST-CL-01's answer: trimmed and ASCII-lower-cased. ST-CI-01's reason for a parse refusal is `line <n>: <reason>` (FileError's reason with its line).
  - ST-CL-02's `<source>`: form (b) when the parent's plate is `show_only` (a creator's grown key), form (a) when it has a plate of its own that is not an own-backup check, else form (c).
  - "Show its lines": the verify run's immediate stderr lines, then the report's printed lines (both streams, all to stderr), then `mr: <message>` on a failure; seed-print lines are not shown.
  - A `network` that differs in the I8's own header is ST-CI-02 `network` (after plan-id and plan-sha256); a `--network` in the command that differs is the same text.
- Rows waiting for a ruling: `ms_sit_hot_taken_read_letters` (unchanged; the built `taken` is the private `Session::taken`).

Resume at: S22 RED (`tests/verify.rs`), then S23 GREEN; `ms_sit_hot_taken_read_letters` once ruled. Stopped at a step boundary to keep context small.


## Resume 8 (Claude Sonnet 5.5, claude-sonnet-5-5)

Start: merged origin/build/w1-sitting (HEAD contains 086bbd022, the r6 Q1 fold).

### Re-check of S17-S21 against E-SIT-35..42 (0b57dd961 RED, 1398a044a GREEN)
- S18/S19 (E-SIT-35): ST-HOT-02 one line K9 `Display` + ` Try <other> words? (y/n)`, asked once, second refusal ST-HOT-03 alone, ST-HOT-06 only ST-BR-02/03/04 (ms1 = ST-BR-02 `word 1`), plate `HOT SEED <C>`: already as built; no change.
- S20/S21 (E-SIT-37): (1) ST-CL-01's answer was cut with `str::trim` (all Unicode white space); now spaces and tabs only, ASCII case folded: RED in `ms_sit_closing_bad_files` (a no-break space before `ready` must give ST-CL-01 again with no ST-UI-02; ` \tREADY\t ` is accepted), GREEN. (2) `closing::run_form` dropped seed-print lines; E-SIT-37 says "the report's lines in `printed()` order whatever their stream": now all shown. No S20 row reaches a seed-print line (dump of `ms_sit_closing_ready_pass` shows none), so this part has no RED row (said in the commit). Resume 7's reading "seed-print lines are not shown" is withdrawn. ST-CI order, ST-CI-01's `line <n>: `, the questions: as built.
- `closing::` 8 of 8 (`/scratch/cache/w1-r8-green1.txt`); clippy `-D warnings` exit 0.

### S22 RED (797758cd8)
- `tests/verify.rs`: 13 rows (`ms_handback_pairing`, `ms_verify_key_match`, `_key_mismatch`, `_root_match`, `_root_mismatch`, `_selector_disagrees`, `_no_block`, `_ambiguous`, `_hot_letter_a`, `_selector_absent`, `_hot_match`, `_hot_mismatch`, `_writes_nothing`), 13 TRACE rows (10 spec rows verbatim, 3 plan rows). RED `/scratch/cache/w1-s22-red.txt` (printed command `cargo nextest run --locked -p mr-sitting -E 'test(/^verify::/)'`): 13 run, 13 failed, each at its verify run with exit 101 (`unimplemented!("verify (S23)")`); every sit setup exits 0 first.
- Readings (Resume 8, S22): `ms_verify_ambiguous`'s I2 is a real two-root session of plan-none2 (root 2's coins = root 1's with the last flip toggled; plates root 1, root 2, B's ST-PL-13, D); `ms_verify_hot_letter_a` picks, in the test, the first index whose child of seed B has letter A (12 words, else 24) and sets `hot-floor <i-1>` (omitted for i = 0) and `hot B <n>` in a plan copy; `ms_verify_writes_nothing` snapshots (names, sizes, mtimes) the runtime/hand-back folder and the fixtures folder around a matching run; `ms_handback_pairing` changes `bob` to `bab` in the plan copy the session ran on.
### Rows waiting for a ruling (Resume 8)
- `ms_verify_grown_mismatch` (spec row L1626: "plan-root I2 (key B passphrase `x`), B's words, passphrase `y` -> ST-V-04 grown form for key B"): key B of plan-root.txt has role `creator`, and §12.3 / E-SIT-27 say a creator's grown key is no candidate in §12.2, so B's words give ST-V-06, not ST-V-04. The row and the rule contradict; the grown form of ST-V-04 needs another fixture (a non-creator grown key with a plate, e.g. key D) or the rule/row changed. NOT written. `ms_verify_hot_taken`/`ms_sit_hot_taken_read_letters` still waits as before.

### S23 GREEN
- `src/verify.rs` (new) and `sit::verify`: I1, I2, ST-HB-02 (first differing of plan-id, plan-sha256, network), ST-V-08 on the hand-back's blocks, then the network test and logger check (`start::host_checks`), mode (TUI still S25), then §12.1-§12.4: ST-V-01 loop (ST-BR-02..05 via `brought::parse`), candidates (E-SIT-38 order: ST-V-06, ST-V-05, ST-V-07; then passphrases for the one block), compare, ST-V-02/03 on stdout, ST-V-04 forms, ST-V-09 at end of input. `verify::` 13 of 13 (`/scratch/cache/w1-s23-green.txt`); whole mr-sitting 114 of 114 (`/scratch/cache/w1-s23-all.txt`); clippy `-D warnings` exit 0; fmt ok; trace check exit 0. Closes `w1-bi-09` (marked resolved). `w1-bi-24` stays open: `ms_verify_grown_mismatch` waits (below).
- Readings (Resume 8, S23), none contradicted by the spec but each a choice for the review: (1) an empty block at ST-V-01 is passed to `brought::parse` (ST-BR-03 with `this has 0`, then ST-V-01 again); (2) ST-V-07 with three or more candidates reads `a, b or c` (all but the last joined by `, `, then ` or `); (3) a root's mask is compared with `seeds::mask_of` (32-byte plates only; a 12-word letter-A plate has no root candidate); (4) the hot candidate's letter is `seeds::word1_letter` of I2's `hot` word 1; (5) a key is compared with the record paths of I2's key block (not the plan's seats), ST-NAME-04 and a passphrase prompt only for a grown key §10 asks; (6) end of input at the logger's ST-UI-01 in `verify` is not a stop (the next read, ST-V-01, ends as ST-V-09); (7) no network re-test before ST-V-01.
- Rows waiting for a ruling: `ms_verify_grown_mismatch` (see S22; E-SIT-27's "a creator's grown key is no candidate" against the row's key B, creator), `ms_sit_hot_taken_read_letters` (unchanged).

Resume at: S24 RED (`tests/tui.rs` on the pty helper), then S25 GREEN; the two waiting rows once ruled.


## Resume 9 (Claude Sonnet 5.5, claude-sonnet-5-5)

Start: merged origin/build/w1-sitting (nothing new); HEAD contains bd586153d.

### S24 RED
- `tests/tui.rs` (4 rows: `ms_tui_restores_terminal`, `ms_tui_screen_layout`, `ms_tui_dice_keys`, `ms_tui_dice_hand_bits_toggle`), 4 TRACE rows (2 spec verbatim, 2 plan rows). `tests/common/mod.rs` gains the pty helper: `Pty` (stdin, stdout, stderr one pty of 50x200, keys typed as a terminal sends them, `wait_for` on bytes, `wait_screen` on what a terminal shows, `settle`, termios before/after) and `Term` (a small terminal: cursor moves, `ESC[2J`, `ESC[K`, CR/LF/BS, autowrap), so the rows read the screen, not the bytes the TUI chooses to write. Only `ms_tui_restores_terminal` reads bytes.
- RED `/scratch/cache/w1-s24-red.txt` (printed command `cargo nextest run --locked -p mr-sitting -E 'test(/^tui::/)'`): 4 run, 4 failed, each with `mr: internal error ... sit.rs:212` (`unimplemented!("the TUI (S25)")`) as the terminal's content; the line-mode halves ran first and passed.
### Readings (Resume 9, S24; spec silent, for the review)
1. Keys: Enter is sent as `\r`, Backspace as `\x7f`, Ctrl-C as `\x03` (what a terminal sends); the TUI must accept those.
2. The rows read the screen through `Term`: "line 1" = first row after `ESC[2J ESC[H`; "last line" = the last non-blank row; ST-D-02 is found as the last row containing `bits: `.
3. `ms_tui_screen_layout` also asserts the start screen (unnamed) ends with ST-UI-03 (E-SIT-39: every screen), and that after the second passphrase is typed (ST-PP-06 may follow) no `zq9` and no `*` is on the screen.
4. ST-PL-17 lines are built in the test as `word <w>: <11 bits> from <sources>` with no padding of `<w>`; word 1 `letter C and rolls 1-4`; word 2 `rolls 4 (2nd bit)-6`; word 24 `rolls 125 (2nd bit)-126 and the checksum` (SHA-256 checksum computed in the test); the letter bits `0010` come first, then each roll's bits.
5. `ms_tui_dice_keys` also asserts Backspace after the stop (spec §9.2 "before and after stop") gives `bits: 250 of 252` with the last ten of the first 125 rolls.
### Rows waiting for a ruling (Resume 9)
- `ms_verify_grown_mismatch`, `ms_sit_hot_taken_read_letters` / `hot::taken` (unchanged from Resume 8).

Resume at: S25 GREEN (§3.7's TUI, §9.2 live dice screen, ST-PL-17; closes `w1-bi-06`).

### S25 GREEN
- `src/tui.rs` (new): raw termios (no echo, no canonical input, no `ISIG`, no `ICRNL`), `ESC[?1049h ESC[?1000h ESC[?1006h ESC[2J`; every exit path (`Drop`, `restore_terminal()` from the panic hook and from `wipe::stop_on_signal`) writes `ESC[2J ESC[3J ESC[?1000l ESC[?1006l ESC[?1049l` and restores termios; the final texts print after. Screens are redrawn whole (`ESC[H ESC[J`, body, input line, ST-UI-03; none for `verify`); mouse reports and other control sequences discarded; Backspace only on the input line; passphrases hidden; ST-UI-01 holds; the live dice screen (ST-D-02..06, status line, E-SIT-40); ST-PL-17 lines (`pl17_lines`) with `b` toggling on the words screen (E-SIT-41).
- `net::Ui` gained default methods (`ask_hidden`, `named`, `screen`, `hold`, `block`, `set_toggle`, `is_tui`, `say_final`, `dice_live`); line mode's behaviour is unchanged (118 of 118 pass). `session.rs`: named screen starts via `Ui::named`, passphrases via `ask_hidden`, holds (ST-PP-06, the K12 line, ST-HOT-03, ST-HOT-04, ST-BR-06/-10 when no 12-word question follows, ST-PL-04, ST-PL-05/06), one unnamed screen from ST-HB-W1/W2 on, final texts (ST-END-02/-03/-04, ST-BR-07/-09, ST-NET-06, the last wipe's ST-HARD-02) through `say_final`, live dice for a key (252) and a root (237), `Made.rolls` for ST-PL-17. `sit.rs`: step 7 starts the TUI; `verify.rs` takes `&mut dyn Ui` and returns its stdout text, `sit::verify` prints it after the TUI is left (E-SIT-38).
- `tui::` 4 of 4 (`/scratch/cache/w1-s25-tui.txt`); whole mr-sitting 118 of 118 (`/scratch/cache/w1-s25-all.txt`); clippy `-D warnings` exit 0; fmt ok; trace check exit 0. Closes `w1-bi-06` (marked resolved).
- Readings (Resume 9, S25; spec silent or ambiguous, for the review): (1) a screen is redrawn whole on every change with `ESC[H ESC[J` after its first `ESC[2J ESC[H`; (2) the lines of a multi-line answer are removed when its input ends (E-SIT-39 "stays until the input ends"); (3) a single-line answer, a hidden one as an empty row, stays as a row; (4) ST-PL-12's repeat after ST-UI-02 is no longer prefixed with the ST-NAME in line mode either (it now goes through `ask_yn_screen`, §15 "not named again"); (5) ST-BR-06's hold is skipped when ST-BR-08's question follows (the screen's last answer is then after it); (6) Enter is `\r` or `\n`, Backspace `0x7f` or `0x08`, a bare ESC or a control sequence is discarded; (7) the dice screen's status after a refusal of the draws is the refusal's text (ST-D-17, §9.5); (8) the start screen's `ask` leaves an empty row.
- NOT rowed (S24 has no row for them; built from the spec text, untested by a pty): the holds above, ST-HB-W2's retry screen, the closing check on the end screen, `verify`'s TUI (no ST-UI-03; ST-V-02..09 after the restore; Ctrl-C = ST-V-09), a root's live dice and ST-PL-17 (`the mask`), the signal path's restore, the panic hook's restore.

Resume at: S26 RED (phase 3: `parity.rs`, `parity_refusals.list`, `w1p3_texts.rs`); the two waiting rows once ruled.

## Resume 10 (Claude Sonnet 5.5, claude-sonnet-5-5)

Start: `git fetch origin && git merge origin/build/w1-sitting` (nothing new); HEAD contains ef82c3c59.

### S26 RED
- `crates/mr-sitting/tests/parity.rs` (listed in `all.rs`): `ms_parity_preflight` (1), the matrix `ms_parity_root_<source>_<mask>_<network>` (36), `ms_parity_child_{nocard,card,check,chain}` (4), `ms_parity_refusals_<row>` (27, one per row of `parity_refusals.list`). Each case runs `mr` and `mr-sitting` in the unshare wrapper, same stdin; exit codes equal, stdout and stderr byte-equal (exit 2: code only), ST-HARD-01 lines removed from `mr-sitting`'s stderr. As the plan says the parity rows pass at once: `/scratch/cache/w1-s26-parity-pass.txt` 68 of 68; whole mr-sitting 186 of 186 (`/scratch/cache/w1-s26-all.txt`). Shown failing once on a scratch mutant (`eprint!(" ")` at the top of `rootchild::root`, reverted): `/scratch/cache/w1-s26-mutant.txt`, stderr differs on the `root` cases.
- `crates/mr-cli/tests/w1p3_texts.rs` (listed in `all.rs`): `ms_create_root_passphrase_line_text` (J1 with no passphrase and with `pw`, then J3b: the line is exactly ST-C-02, once per root; K16's sentence on neither stream). `fi6_create_root.rs` `passphrase_line` and `fi7_kits.rs` `passphrase_line` rewritten to ST-C-02 (plan section 5). RED, printed command `cargo nextest run --locked -p mr-cli -E 'test(/^w1p3_texts::/) | test(/(^|::)fi_create_root_passphrase_line_every_root_run$/)'` (+ `fi_kits_passphrase_line`, which reads the same function): 3 run, 3 failed, each because K16's text is printed (`/scratch/cache/w1-s26-red.txt`).
- TRACE: one plan row added, `ms_parity_preflight`; the four spec rows were already in the file.
- clippy `-D warnings` exit 0, fmt ok, `trace-runs-check.py` exit 0, `fi2_scan` 3 of 3.
### The refusal list (spec 13.3 leaves it to the build; STOP-2 (e) recommendation applied)
- Rule applied: a test of `fi3_root_child.rs` or `w14s3_cli.rs` that runs `mr root` or `mr child` and asserts a non-zero exit code; its refused runs are the runs it asserts non-zero for. Found mechanically, not by reading: a throwaway hook in `run_with_stdin`, `m11_common::mr`, `code`, `exit` and the w14s3 gate recorded (args, stdin, exit) of every such assertion on a passing run (reverted, never committed). Result: 28 rows; 27 listed (see below). The runs are `crates/mr-sitting/tests/fixtures/parity_refused.txt` (81 runs); the list `parity_refusals.list` has the comment line (refused command, exit codes) above each row. Long inputs are kept with `|` and ` zzz` breaks (`fi2_scan` scans fixtures), put back by `common::unbroken`.
- Rows are test names (`fi_mr_*`, `w14s3_*`); the spec rule says "rows `fi_mr_*`" and "w14s3_cli.rs".
### Readings (Resume 10, S26; spec and plan silent; for the review)
1. `mr-sitting` requires `--network` (`mr` defaults to `main`) and `child` requires `--letters`: each refused run gets `--network main` where it has none and, for `child`, `--letters B,D` where it has none; BOTH binaries get the same arguments (`as_sitting`). Rows whose refusal depends on the absence of `--letters`: `w14s3_child_no_card_usage` is left out of the list (its one refused run, `mr child --network signet`, has no identical `mr-sitting` run; the list's header says so). Every other run stays a refusal after the added flags (checked: the case asserts `mr` still exits non-zero).
2. `ms_parity_child_*` inputs (plan gives names only): `nocard` = `child --network main --letters B,D`; `card` = same plus FX1's J1 card; `check` = `--check` plus that card; `chain` = `--check` plus that card plus `--card <another set's card>`; the root typed is FX1's words (`fixtures/parity_child.txt`, dumped once from `fi3_root_child.rs`'s `j1_card()` and `j1_card_of(&FX2)` by a throwaway test, not committed), main network because the card is.
3. The matrix input is stdin = the draws, an empty line, then two empty passphrase lines; `child` stdin = the root, an empty line, two empty lines. Dice rolls are the §9.6 126 (`--from dice`), so the main and signet dice cases compare the same refusal of a published vector (if it is one) or the same words; both are parity.
4. `ms_parity_preflight` runs `unshare -rnm true` and fails with `PARITY PREFLIGHT FAILED: ...` (CI-visible only, the builder's wording per the architect's S26-S29 note).
5. Test data note: the recorded runs hold the existing mr-cli test roots (FX1, FX2, FC237, FD92, FP22 draws); they are the repo's own public test vectors, not new seeds, and not signet-only because the original rows use main.
### Earlier-step defect fixed in this commit
- `fi2_scan::fi_root_scan_every_letter_a_phrase_is_listed` failed on `sit_hot.rs` and `sit_roots.rs` (the §9.6 root's 24 words as a plain literal, `ROOT_WORDS`, from S16/S18; the scan was last run at S15). Fixed in the S26 RED commit by keeping the words with ` zzz ` breaks behind `root_words()` (`common::unbroken`), `verify.rs` uses it too; no other change. Not a plan-section-5 test; flagged for the review.
### Rows waiting for a ruling (Resume 10)
- `ms_verify_grown_mismatch`, `ms_sit_hot_taken_read_letters` / `hot::taken` (unchanged).

Resume at: S27 GREEN (ST-C-02 in `crates/mr-codec/src/error.rs`, `root_passphrase_line`; `Part-of: w1-bi-12`), then S28 goldens.

### S27 GREEN and S28 goldens
- S27 (`crates/mr-codec/src/error.rs`, `root_passphrase_line` now ST-C-02; `Part-of: w1-bi-12`): w1p3_texts and the two `passphrase_line` rows 3 of 3. Whole mr-cli + mr-codec run: only `fj1_guard` and `fj2_guard` failed (the goldens), as the plan says.
- S28 (own commit): `fj1_base/runs.json` 3 lines, `fj2_base/runs.json` 9 lines, only the one sentence changed. Whole mr-cli 3478 of 3478 pass (`/scratch/cache/w1-s28-cli.txt`). `Part-of: w1-bi-12` (r3-m6 reading: S31 closes it).

Resume at: S29 (parity job in `.github/workflows/ci.yml`; `.github/` change authorised by STOP-4), then S30 (toolkit manual), gate. `w1-bi-12` stays open until S31.

### Fold applied: architect r6 (merged origin/build/w1-sitting at 0e152eaad)
- S26-1 (own commit): `parity.rs` `as_sitting` adds `--network main` only (my Reading 1 REPLACED: `mr-sitting child`'s `--letters` is optional); row `w14s3_child_no_card_usage` listed, its run from the architect's diff. parity 69 of 69. Reading 1's exclusion no longer holds; the list is 28 rows.
- E-SIT-43: RED (`hot::taken` stub + `hot::tests::ms_sit_hot_taken_read_letters`: 1 failed at hot.rs:14, `/scratch/cache/w1-e43-red.txt`), GREEN (`hot::taken`; `Session::taken` calls it with the brought keys' letters; mr-sitting 188 of 188). The architect's GREEN diff assumed a stub and a test in hot.rs; hot.rs here held one comment line, so I wrote the stub, the test (plan-full read as `tests/fixtures/plan-full.txt`, `taken(&plan, &['K'])` = {1,2,3,10}) and the body from the report's text and diff. TRACE rows for both new rows added.
- E-SIT-44: `ms_verify_grown_mismatch` from the architect's patch; passes at once (no RED possible; S23's code already gives the grown form). verify:: 14 of 14.
- Rows waiting: none.

### S29 (the `.github/` change authorised by STOP-4 and Resume 2)
- `.github/workflows/ci.yml`: one new job `parity` (needs `decide`, same `if` and runner choice as `test`): first step `unshare -rnm true` (fails the job if it fails), then checkout, toolchain 1.85.0, rust-cache, pinned nextest, `cargo nextest run --locked -p mr-sitting -E 'test(/^parity::/)'`. No other `.github/` change. If the preflight fails on a runner: STOP (sysctls are Brian's).
- The job runs only on CI; not runnable locally. FOLLOWUPS closes owed by this step (`w1-bi-11`, `w1-bi-14`) are not yet marked.

Resume at: S30 (toolkit manual worktree, draft toolkit PR), then the gate `--built --full`; FOLLOWUPS closures (`w1-bi-11`, `w1-bi-14`).

## Resume 11 (Claude Sonnet 5.5, claude-sonnet-5-5)

Start: `git fetch origin && git merge origin/build/w1-sitting` (nothing new); HEAD contains 9cc0149c2. No fold arrived during the run.

### S30 (toolkit manual)
- Toolkit worktree `/scratch/cache/wt-tk-w1-sitting`, branch `manual/w1-sitting`, one commit (55557a08 at its push): new `docs/manual/src/40-cli-reference/46-mr-sitting.md` (E-SIT-42's title, paragraph, per-subcommand `### Synopsis` / `### Flags` / `### What it asks`, `## Exit codes`); `45-mr.md`'s passphrase-line sentence now ST-C-02; `design/FOLLOWUPS.md` gains `mr-sitting-manual-lint` (the lint extension, `deferred-minor`). `lint.sh` and `cli-subcommands.list` untouched.
- Draft PR: https://github.com/bg002h/mnemonic-toolkit/pull/167. CI on its head: `manual` job pass (10m58s), every check pass, none failing or pending (`gh pr checks 167`).
- Local: `make lint` with `*_BIN=true`: markdownlint 0 errors, cspell 0, lychee ok; the flag-coverage failures are the stub-binary noise (no real binaries here), CI's `manual` job is the real gate.
### Readings (Resume 11, for the review; not holder-visible prints, a manual page)
1. Flags tables are `| Flag | Purpose |` (44-mk-cli.md's form), the purpose being clap's help line from `mr-sitting <sub> --help`; `root`'s `--from` row folds the value list into one cell; `-h, --help` rows listed.
2. Text labels are `**ST-xx:**` (markdownlint MD036 refuses a bold-only line) with the text in a blockquote, `<` and `>` escaped as 45-mr.md does. ST-NET-02 and -03 share one block. ST-BR-08 is the table row with Q4 spliced in (matches `session.rs`). ST-HOT-02 is written `<the error's text> Try <12 or 24> words? (y/n)` (K9's two error texts are not repeated). ST-PL-10's `<the keys it covers>` fill (E-SIT-19) is not explained on the page. ST-D-01's line-mode addition is noted in the label line. Order = item 15's list order.
3. `child` has no `### What it asks`; one sentence says its prompts are `mr child`'s.
### Gate
- First `--built --full` run (`/scratch/cache/w1-gate-full.txt`, killed by my own `timeout 590` during nextest): MISS for four TRACE rows the S26 build had said were present (`ms_parity_root`, `ms_parity_child`, `ms_parity_refusals`, `ms_create_root_passphrase_line_text`; my Resume 10 line "the four spec rows were already in the file" was wrong) and for nine open FOLLOWUPS. Fixed in two commits: the four rows copied verbatim from spec 18.2; FOLLOWUPS `w1-bi-07` (S19), `-11` (S29), `-14` (S29), `-22` (S17), `-24` (S23), `-25` (S19), `-26` (S17) marked `(resolved <step>)` with `Closes:` lines.
- Second run (`/scratch/cache/w1-gate-full2.txt`): see the RESULT lines below.
- Second run RESULT (`/scratch/cache/w1-gate-full2.txt`): `RESULT: FAIL (2 misses; 930 coverage rows; 112 spec rows; 148 plan rows; 17 filters; mode built)`; the two misses are `OWNED w1-bi-12` and `w1-bi-15`, which close at S31 (not mine). full fmt ok, clippy ok, doctest ok, rustdoc ok, vendor ok, codedocs ok, tracequote ok. nextest: `4974 tests run: 4972 passed (12 slow), 2 failed, 34 skipped` (`/scratch/cache/plan-w1sit-gate-2756965/nextest.log`); the two failures, `version_stamp::audit_a_version_line_matches_this_checkout` and `rootchild::ms_cli_args_and_version`, are a stale `<commit8>` stamp (binary built at 0bdf9030, HEAD had moved by my later commits). After `touch crates/*/build.rs` both pass alone (`/scratch/cache/w1-gate-rerun.txt`, 2 of 2). The final head's stamp must be rebuilt, not trusted, in the mutation gate.
- Not done: the mr draft PR (the plan opens it on GATE PASS; the gate cannot pass before S31 closes `w1-bi-12` and `w1-bi-15`). The coordinator opens it after S31, or says so.
Resume at: nothing in S0-S30 left. S31 (coordinator, after toolkit#167 merges), then the gate to GATE PASS, then the mr draft PR `build: W1 phases 1-3 (mr-sitting)` (description: spec delta and plan from `plan/w1-sitting`, the `.github/workflows/ci.yml` `parity` job is part of this reviewed PR (S29, STOP-4), S31 follows the toolkit merge).

## Resume 12 (Claude Sonnet 5.5, claude-sonnet-5-5)

Start: `git fetch origin && git merge origin/build/w1-sitting` (fast-forward; HEAD contains 0bde0d186, the r7 fold). Logs in `/scratch/cache/w1-r12/`.

### Step 1: the r7 code fold (four REG tui rows), commit 8ff9bc922
- `git apply /scratch/cache/arch-w1-r7-tui-rows.diff` (tests/tui.rs +4 rows, tests/common/mod.rs `Pty::pid`), own commit. Command each time: `cargo nextest run --locked -p mr-sitting --no-fail-fast -j 8 -E 'test(/^tui::/)'` (logs: `green1.txt`, `plantA.txt`, `plantB.txt`, `green2.txt`).
- On the unmodified code (`green1.txt`): `Summary 8 tests run: 8 passed, 185 skipped`.
- Plant A (`plantA.diff`: sit.rs verify prints before `drop(tui)`; session.rs `pl17_lines(.., false)`; wipe.rs no `restore_terminal()`), `plantA.txt`: `Summary 8 tests run: 5 passed, 3 failed`:
  - FAIL `tui::ms_tui_signal_restores`: `no leaving sequence in "...ESC[?1049h..."` (tui.rs:525)
  - FAIL `tui::ms_tui_verify_after_restore`: `ST-V-02/ST-V-03 not after the restore` (tui.rs:399)
  - FAIL `tui::ms_tui_root_dice_hand_bits`: `no "word 1: 00001010000 from letter A and the mask" on the root's words screen` (tui.rs:636)
  - the other five pass.
- Plant B (`plantB.diff`: `Tui::hold` returns `Some(())` after ST-UI-01), `-E 'test(/^tui::ms_tui_session_end$/)'`, `plantB.txt`: `Summary 1 test run: 0 passed, 1 failed`: `waiting for ST-PL-04 and ST-UI-01; the terminal shows: ...` (common/mod.rs:925; 60 s wait timeout).
- Each plant reverted with `git checkout -- crates/mr-sitting/src` (never committed); then `green2.txt`: `Summary 8 tests run: 8 passed, 185 skipped` (all 8 `tui::` tests).
- The first GREEN run of the rows was done after the commit-less apply (a zsh word-split slip in my first runner call ran nothing, so the commit preceded its own green run; `green1.txt` is that run, same code).
- The four TRACE rows (design/TRACE_mr_sitting.md after `ms_tui_dice_hand_bits_toggle`, Rule cells = plan section 3 definitions), own commit:
  - `ms_tui_verify_after_restore` | §3.7 E-SIT-38, §12.3 (plan row) | verify on a pty three times: C words + empty passphrase; passphrase `x`; Ctrl-C at ST-V-01 | bytes after the last `ESC[?1049l` hold ST-V-02/03, ST-V-04 key form, ST-V-09; no ST-UI-03; termios after = before; exit 0, 1, 1
  - `ms_tui_root_dice_hand_bits` | §9.2 E-SIT-41, ST-PL-17 (plan row) | plan-root.txt on a pty, method 1, first 119 §9.6 dice-hand rolls, empty passphrases | the root's words screen shows the 24 lines (`word 1: ... from letter A and the mask`, `word 2: ... the mask and rolls 1-2`, `word 24: ... and the checksum`)
  - `ms_tui_session_end` | §3.7 E-SIT-33/36, ST-PL-04, ST-END-01/02 (plan row) | C answers as keys: after the plate check, Enter, Enter | ST-PL-04 + ST-UI-01 settled with no ST-HB-W1; one unnamed screen, line 1 ST-HB-W1, shows ST-END-01; ST-END-02 after the restore; exit 0
  - `ms_tui_signal_restores` | §3.7 "every exit path", §3.5 (plan row) | SIGTERM to `sit` at the method screen | leaving sequence after `ESC[?1049h`; ST-END-03 after the restore; termios after = before; exit 1
- The gate's first run (`/scratch/cache/w1-gate-full3.txt`) printed `MISS: row ms_tui_...: not in design/TRACE_mr_sitting.md` for these four until the rows were added; the second run is below.

### Step 2: S31
- `ci/toolkit-manual.rev` = `54faf070466f8f093051fbb0e13fb945b30f62a6` (the merge commit of mnemonic-toolkit#167; on toolkit master's first-parent history, checked). FOLLOWUPS `w1-bi-12` and `w1-bi-15` read `(resolved S31)`.
- `w1-root-from-help-spec-ref` (lives on mr master's FOLLOWUPS, not on this branch): NOT closed. See Readings.

### Step 3: gate and local CI
- `TOOLKIT_DIR=/scratch/cache/wt-tk-w1-sitting bash scripts/plan-w1-sitting-gate.sh --built --full` (`/scratch/cache/w1-gate-full4.txt`):
  `filter mr-sitting [test(/^tui::ms_/)] -> 8 (want 8)`; `RESULT: PASS (0 misses; 930 coverage rows; 112 spec rows; 152 plan rows; 17 filters; mode built)`; full fmt, clippy, nextest, doctest, rustdoc, vendor, codedocs, tracequote, traceruns all ok; `GATE PASS`.
- Local CI per job (`/scratch/cache/w1-ci-light.txt`, `w1-ci-heavy.txt`, `w1-ci-manual*.txt`):
  - decide job: `ci/run-decision-test.sh`, `sha256sum --check ci/shared-ci.sha256`, `ci/code-docs-check.test.sh`, `ci/code-docs-check.sh`, `scripts/pr-merge-check.test.sh`: exit 0 each.
  - test: `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`: `4978 tests run: 4978 passed (1 slow), 34 skipped`; doctests in the gate.
  - parity (S29): `unshare -rnm true` exit 0, then `-E 'test(/^parity::/)'`: `69 tests run: 69 passed`.
  - clippy, fmt, doc, vendor-freshness (+ its test): in the gate (ok / exit 0).
  - manual-mr: pin on first-parent history; built `mr`; toolkit at the pin placed inside the checkout as CI does; `lint.sh` exit 0 (markdownlint 0 errors, cspell 44 files 0 issues, lychee 0 errors, 7/7 sections). (A first run with the toolkit outside the checkout made cspell check 0 files; with the CI layout it checks 44.)
  - trace.yml: `test_trace_quote_check.py`, `trace-quote-check.py`, `test_trace_runs_check.py`, `trace-runs-check.py`: exit 0.
  - NOT run locally: `test-windows`, `test-macos` (other OSes), `regtest` (needs a bitcoind binary; bitcoin.service and ~/.bitcoin are off limits). These run on CI.

### Readings (Resume 12)
1. `w1-root-from-help-spec-ref` stays OPEN. The root `--from` help text (the `dice-hand` value doc comment `rootchild.rs:19`, "Dice, hand-checkable (§9.2): 237 bits from the rolls, no hash") quotes §9.2. SPEC_mr_sitting.md (with its errata) gives no replacement help text for `mr-sitting root --from` (it gives clap help only for `--root-record`, ST-RR-14). I did not invent one. A help-text change owes the toolkit manual lockstep in `docs/manual/src/40-cli-reference/46-mr-sitting.md` (the root Flags table row for `--from`, which reproduces the help); owed, no toolkit PR opened.
2. The S31 pin is the merge commit 54faf070 of toolkit#167 (the brief names it), not toolkit master's later head 567a8a0f (a records commit).
3. `w1-plan-r3-i1` and `w1-plan-r3-i3` still read `owed-to-build` in FOLLOWUPS; they are not in the plan's OWNED list (section 7) so the gate does not need them; I did not change them (not in this brief's closures).

Resume at: nothing left in the build. The mr draft PR is opened (see the final return); the coordinator reviews, closes plan draft mr#192 and handles `w1-root-from-help-spec-ref`.

## Resume 13 (Claude Sonnet 5.5, claude-sonnet-5-5)

Worktree `/scratch/cache/wt-mr-w1-build13` from origin/build/w1-sitting at 1131b2792 (contains the links fold). Target dir `/scratch/cache/target-w1-build13`. cargo 1.85.0.

### Step 1: S32
- RED: `red-tests-only.diff` applied alone on 1131b2792 (checked with `git apply --check`); the plan's S32 printed command, `--no-fail-fast` (`/scratch/cache/w1b13-red.txt`): `Summary [0.348s] 10 tests run: 0 passed, 10 failed, 193 skipped`. (A first run without `--no-fail-fast` stopped after 6; same failures.) Reasons:
  - `ms_start_stale_link_removed`, `ms_start_stale_link_eof`: "the linked folder's file is untouched": left `None` (the file behind the link was wiped), right `keep me`.
  - `ms_start_stale_file_removed`: left = the old ST-START-01 line, right = the ST-LINK-01 warning ("was a file, and mr-sitting never makes one there").
  - `ms_start_lock_link_removed`: "nothing is made through the link", exit 1.
  - `ms_sit_hand_back_tmp_link_removed`, `ms_sit_closing_tmp_link_removed`: "the linked file is untouched": left = the hand-back / closing bytes, right `keep me`.
  - `ms_sit_hand_back_tmp_file_unlinked`: "the other name's bytes are untouched": left = hand-back bytes, right `keep me`.
  - `ms_sit_hand_back_tmp_folder`: left `(Is a directory (os error 21))`, right `<path>.tmp is a folder`.
  - `ms_ram_put_tmp_link`: left `payload`, right `keep me`; `ms_ram_wipe_one_link`: left `[0,0,0,0,0,0,0]`, right `keep me`.
- GREEN: `src.diff` and `tests.diff` (both `git apply --check` clean), same command (`/scratch/cache/w1b13-green.txt`): `10 tests run: 10 passed, 194 skipped`.
- Plant for `ms_runtime_foreign_folder` (on the GREEN `wipe.rs`, `m.uid() != euid` -> `false`; not committed, restored by `cp`, `git diff` shows only the GREEN change): `1 test run` FAIL (`/scratch/cache/w1b13-plant.txt`, exit 100); restored: `1 test run: 1 passed, 203 skipped`.
- Commit d6bedc768 (code + tests, one commit). No FOLLOWUPS closure: plan section 7 lists none for S32 (OWNED list unchanged); nothing edited in FOLLOWUPS.
- Toolkit manual re-checked against toolkit master 567a8a0f `46-mr-sitting.md`: the lines it quotes (ST-UI-01 `press Enter to go on`, ST-HB-W2, ST-CL-07) keep their words in the spec at 1131b2792; the spec only added a `<os error>` parenthetical (E-SIT-46) to the ST-HB-W2/ST-CL-07 rows. No manual change, no pin move.

### Step 2: gate and local CI
- `TOOLKIT_DIR=/scratch/cache/wt-tk-w1-sitting bash scripts/plan-w1-sitting-gate.sh --built --full` (`/scratch/cache/w1b13-gate.txt`): `RESULT: PASS (0 misses; 947 coverage rows; 112 spec rows; 163 plan rows; 17 filters; mode built)`; full fmt, clippy, nextest, doctest, rustdoc, vendor, codedocs, tracequote, traceruns all ok; `GATE PASS`.
- Per CI job: decide (run-decision-test, shared-ci.sha256, code-docs test and check, pr-merge-check.test): exit 0 each. test: `4989 tests run: 4989 passed (2 slow), 34 skipped` (in the gate's nextest); doctests ok in the gate. parity (S29): `unshare -rnm true` exit 0, `69 tests run: 69 passed, 135 skipped`. clippy, fmt, doc, vendor-freshness (+ test): ok. manual-mr: pin 54faf070 (first-parent, unchanged), `lint.sh` exit 0 (markdownlint 0 errors, cspell 44 files 0 issues, lychee 0 errors, root-shaped 17 cases OK). trace.yml scripts: exit 0.
- NOT run locally: `test-windows`, `test-macos`, `regtest` (bitcoind off limits).

### Readings (Resume 13)
None.

Resume at: nothing left in S32; the mutation gate and the whole-diff review follow (coordinator).

## Resume 14 (Claude Sonnet 5.5, claude-sonnet-5-5)

Worktree `/scratch/cache/wt-mr-w1-build13`, branch `build/w1-sitting-local`, start HEAD 9625f2a1f (clean).

### Step 1: S33
- RED, `red-tests-only.diff` applied alone (`git apply --check` ok). The plan's printed command does not compile as a whole: the
  unit row `brought::tests::ms_walk_read_word` fails to build (E0432 unresolved import `super::read_word`, E0599 no
  `Refusal::Ambiguous`), as the plan row says ("does not compile"), so no test runs. To see the other rows fail I ran them with
  the `brought.rs` hunk reverted (same method as the architect's red.log): `12 tests run: 0 passed, 12 failed, 204 skipped`
  (10 `walk::ms_walk_*` + `tui::ms_walk_tui_plate_pass_hidden` + `tui::ms_walk_tui_plate_refusal_visible`). Reasons:
  hardening_secret_paths: `--help` printed no ST-HARD-01; brought_letter_and_passphrase, closing_and_end_texts,
  plate_refusal_reasons, word_prefixes, root_plate_screen: `no line holds "<new text>"`; passphrase_and_grown_lines,
  hot_found_text: refused run (code 1) with old stdin order/texts; start08_paths and stop_texts: old ST-START-08 and ST-END-03
  texts as `left`; tui_plate_pass_hidden: "the plate check's passphrase is shown"; tui_plate_refusal_visible:
  "the refusal's reason is not on the screen" (it FAILS on the base here, because the base's plate text differs; the plan calls it
  REG, passing on the base: a discrepancy to note for the reviewer, not a build blocker).
- GREEN: `src.diff` + `tests.diff` (`git apply --check` ok, no reject). Same command: `12 tests run: 12 passed, 205 skipped`
  (the unit row included). Full mr-sitting: `217 tests run: 217 passed, 0 skipped`. No failure outside section 5's list.
- REG plant (`self.ui.named(&name, "");` before `self.say(ST_PL_09)` in session.rs): `tui::ms_walk_tui_plate_refusal_visible`
  FAIL "the refusal's reason is not on the screen" (`1 test run: 0 passed, 1 failed`); plant reverted, not committed.
- Commit 3e42f328f (code + tests, one commit).

### Step 2: gate and local CI
- FOLLOWUPS `w1-bi-27` set to `(resolved S33)` (own commit).
- `TOOLKIT_DIR=/scratch/cache/wt-tk-w1-sitting bash scripts/plan-w1-sitting-gate.sh --built --full`: `RESULT: PASS (0 misses; 968 coverage rows; 112 spec rows; 176 plan rows; 19 filters; mode built)`; full fmt, clippy, nextest, doctest, rustdoc, vendor, codedocs, tracequote, traceruns all ok; `GATE PASS`.
- CI jobs: run-decision-test `52 passed, 0 failed`; shared-ci.sha256 ok; code-docs test `41 passed, 0 failed`; code-docs check ok; pr-merge-check.test `23 passed, 0 failed`; trace tests and checks exit 0 (4 scripts); parity (S29): `unshare -rnm true` exit 0, `69 tests run: 69 passed, 148 skipped`; test/clippy/fmt/doc/vendor-freshness inside the gate (ok). manual-mr: lint.sh on toolkit walk-words tree (cwd = docs/manual; from another cwd cspell checks 0 files and fails) exit 0, markdownlint 0 errors, cspell 44 files 0 issues, lychee 0 errors, root-shaped 17 OK. Not run: test-windows, test-macos, regtest.

### Step 3: toolkit manual
- Worktree `/scratch/cache/wt-tk-walk-words` off origin/master 567a8a0f, `manual.diff` applied clean (9 lines, 1 file), branch `docs/mr-sitting-walk-words`; `make audit` rc 0 (anchor baseline unchanged); `ci/doc-flag-lint.test.sh` `16 passed, 0 failed`. Draft PR mnemonic-toolkit#168 (lands with mr#193). The S31 pin move follows its merge (coordinator).

### Readings (Resume 14)
None. Resume at: nothing left in S33; pin (S31 repeat) after toolkit#168 merges.
