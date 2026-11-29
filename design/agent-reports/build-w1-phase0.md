# Build report: W1 phase 0 (Claude Sonnet 5.5, claude-sonnet-5-5)

Branch build/w1-phase0 (cut from origin/design/refugium-os b14987637). Target dir /scratch/cache/wt-mr-w1p0-build-target.

## C0
- Plan-mode gate on the starting head: `RESULT: PASS (0 misses; 185 coverage rows; 32 spec rows; 40 plan rows; 5 filters; mode plan)`, `GATE PASS`.
- Baseline (w1p0-plan-r3-i1): `git -C /scratch/cache/wt-mr-w1p0-baseline rev-parse HEAD` = 4e927cc7c (see below, filled at C5); binary `/scratch/cache/wt-mr-w1p0-baseline-target/debug/mr`.

## C1: scratch run for J1's values (bip85::grown on FX1's master, coin 1, empty passphrase)
- child B index 274147 fp b38db19b (with own-pass-B: e381750c)
- child D index 274131 fp fef1645d (with own-pass-D: 9b805665)
- J1 keys (root_fixtures::j1 + keys_from_children(Signet,"")): @0=[b38db19b/270028'/1'/0']tpubDCp3wZvQmRg5iEaY56JPt1xnX7nEE8xFzn8fX5yZmwTC8Qp5NAp52KnE9tbqYqSeV76iHe9TLZtQKD6xoVbwBM9jyJLNiGUEoU8Anv3saCV ; @1=[fef1645d/270028'/1'/1']tpubDC6dDj85nGwmN9agYt8kWTn5nXp59M1UEXJjT5VcsYys4XSnmxZS3YD3ygHsXLWuGh48yS34DJHg3GCcyVg146Xdddzyc2KN6rzbwxjB6VH
- Written to crates/mr-codec/tests/fixtures/j1.handback (records use `h`, §5).

## C1 (RED, codec)
Command: `cargo nextest run --locked -p mr-codec -E 'test(/^sitting::ms_rr_/)'`. Result: `2 tests run: 0 passed, 2 failed`; both panic `not implemented: sitting::handback::parse` (the stated reason). Decision recorded: the I2 value type is named `HandBack` (with `Root`, `Child`, `Key`, `Record`, `Hot`); the plan names no type name and it is no holder-visible text.

## C2 (GREEN, codec)
`text.rs` (§4.1 rules, ST-FILE reason constructors, block walker), `handback.rs` (parser, writer, the value-rule constants for ST-FILE-09: STOP-2 ruled (b), reviewer reads them). Both rows pass (`2 tests run: 2 passed`). `cargo clippy -p mr-codec --all-targets -D warnings` clean. FOLLOWUPS `w1-bi-01a` -> `(resolved C2)`.
Reading choices (spec silent, none tested by a row; for the review): an empty file is ST-FILE-01 `no line end at the end of the file` at line 1; root numbers are not forced to run 1, 2, ... by the parser; `record`, `child`, `hot-key` are zero-or-more (ms_rr_record_check (c) removes a key's only `record` line and expects ST-RR-06); a second `hot` block is ST-FILE-08; the ST-FILE-09 `<key> <value>` is the whole line text.

## C3 (RED, create)
Command (once, output /scratch/cache/w1p0-c3-red.txt): `cargo nextest run --locked -p mr-cli -E 'test(/^w1p0_root_record::/) | test(/(^|::)fj2_flag_root_first_card_needs_root$/)'` -> `23 tests run: 1 passed, 22 failed`. The 22 failures = 21 of the 22 rows (every one fails at `code(&o, ...)` / a text assertion because `--root-record` is an unknown flag, clap exit 2) + `fj2_flag_root_first_card_needs_root` (old clap text `--root <->`). The one pass is the REG row `ms_rr_root_dash_refuses_grown_passphrase`. `ms_rr_matches_root_run`'s J1 byte-equality assertion (builder == j1.handback) passes at RED (w1p0-plan-r2-m6). `ms_rr_label_set_id` (MIX) fails on its first command; its second passes.
Extra commit before C3 ("Fix C2"): the I2 reader no longer checks a record's xpub kind against the header network (ms_rr_file_refusals needs J1's file with `network main` to reach ST-RR-03).
Plan deviations (tests, for the review): `ms_rr_same_refusals_as_root_run` runs T11m, G5 (with and without `--accept-grown-cosigner`), G11, "no role lists D" and G6; NOT "two roots sharing a letter" (unreachable in a record run: a letter with `child` lines in two roots is ST-RR-05 form (f), a root with a shared mask letter and no child line is form (a)), nor T10 (needs a given card) nor the no-seat refusal. `ms_rr_hot_record_route` checks exit 0, no `engrave this ms1 string` line and `@2` in stdout; it does not yet decode the card's hot seat key (to be tightened at GREEN if the card API allows).

## C4 (GREEN, create, class B)
`--root-record` (clap group `root_source`, conflicts, ST-RR-14 help), `rootrun::{read_record, together, record_roots, record_check, hot_search_check}`, record roots (`RootRun.record`, `Child.seed: Option<Seed>` + `fp`), ST-RR-01..19 builders in `error.rs` (spans of shipped texts replaced, never retyped), kits/checklist/destroy/T20 print sites switched for a record run. Full workspace run (`cargo nextest run --locked --workspace --no-fail-fast`, /scratch/cache/w1p0-c4-full.txt): `4736 tests run: 4736 passed, 34 skipped` (= 4712 + 24 rows). `cargo clippy --locked --all-targets -D warnings` clean. FOLLOWUPS `w1-bi-21` -> `(resolved C4)`; `Part-of: w1-bi-16`.
Two existing source-scan tests constrain where code goes (no test edited): `m12_fold_usage_error_closed_list` reads the first literal after each `Failure::usage` site, so the new block sits at the end of `rootrun.rs`; `m13a_fold_r5_single_writer_source_scan` bans the squashed token `print!`, so `fingerprint != x` is written `.ne(&x)`.
Reading choices for the review: (1) a record run keeps `seed_set` as the `--seeds` set (an empty set when none) and puts the record-made seats into `chain_kept`, so the typed-letter lines ("seat n: letter L typed, not checked against a seed"), "seat map unverified" and "BIP-85 children cannot be detected" do not print, as in the `--root -` run (§14.6: every other line unchanged); (2) ST-RR-05's `<r>` is the root's position; (3) ST-RR-19 is tested on the letter of `--hot-child <L>:<len>` against the hand-back's `child` lines, with no `--hot-record`; (4) the T20 line (K42) is replaced in `close` after `guard::Unengraved` builds it (no new field on `Unengraved`, which tests construct by literal).
Test fixes during GREEN (my own new rows only, no existing test): `ms_rr_hot_record_route` and `ms_rr_same_refusals_as_root_run` gained the hot device-name stdin line, the T11m hand-back (`child I` + key I with no record), K43 removal and made-letters in the T8 transform.

## C0 baseline evidence (w1p0-plan-r3-i1)
`git -C /scratch/cache/wt-mr-w1p0-baseline rev-parse HEAD` = 4e927cc7cac77ca9ed9aeb7959cea838039d8d6a; the literals of `ms_child_pass_unchanged`, `ms_child_pass_no_card` and the third case of `ms_child_pass_two_seats_one_differs` were recorded from `/scratch/cache/wt-mr-w1p0-baseline-target/debug/mr` (own target dir). J1's card for them: mr1q... (the `--root -` run's), child stdin FX1's words + empty line + two empty lines.

## C5 (RED, mr child)
Command (once, /scratch/cache/w1p0-c5-red.txt, with `--no-fail-fast` added so the whole set runs): `cargo nextest run --locked --no-fail-fast -p mr-cli -E 'test(/^w1p0_child_pass::/) | test(/^fi3_root_child::/)'` -> `49 tests run: 39 passed, 10 failed`: the 9 RED/MIX rows of `w1p0_child_pass` (`ms_child_words_end_text`, `_check_matches`, `_words`, `_empty`, `_wrong`, `_default_walk` (part (b); part (a) passes today), `_no_card` (words end only), `_both_letters_own`, `_two_seats_one_differs`) and `fi3_root_child::fi_mr_child_words_carry_no_passphrase` (WORDS_END -> ST-C-01, K13 printed); `ms_child_pass_unchanged` (REG) passes. `w14s2_cli.rs` L1778/1785/1789 gained `lacks(.., "load these words with the pass")` (passes at RED).
PLAN DEVIATION to flag (not a STOP): `ms_child_pass_two_seats_one_differs` cases 1 and 2. `create` refuses two different seeds of one letter (`LetterTwoSeeds`, seating.rs: also for two seats' fingerprints), so no `create` run makes a card whose two D seats hold own-pass-D's key and another seed's key. The cards are made with both D seats from the own-pass-D seed (`--same-seed`, `--root-record`) and the other seat's fingerprint rewritten in the card to `01020304` (the `with_fps` route of the plan's third case): `mr child` reads only the card's fingerprints. The third case uses root_fixtures' FX1 journey (template J2's shape, `B,D,D`, `--same-seed`) instead of w14s3's private `ROOT1` zoo; its baseline literal is recorded for that card.

## C6 (GREEN, mr child, class B)
`child.rs`: the bare walk is computed first, its seat lines printed after the asks; a walked letter with a failing seat and no matching one is asked when `--letters` names it or no seat matched (§14.9 item 2), in ascending order, ST-C-03 through `ask_secret` (K69), the answer re-checked against every checked seat of the letter (fingerprint of the child's words with the typed passphrase; `Zeroizing`, dropped after the check), a match makes the letter matched, otherwise ST-C-04 follows the letter's line (seat = the first checked seat whose fingerprint is not the re-check's, STOP-5 (a)). ST-C-01 replaces K13 (`CHILD_WORDS_END`). Full run (/scratch/cache/w1p0-c6-full.txt): `4746 tests run: 4746 passed, 34 skipped` (= 4712 + 24 + 10); clippy and fmt clean. `Part-of: w1-bi-19`.
Review point: the end of input at ST-C-03 reads as empty and ends the prompt's stderr line with a newline (`fj2_t21::fj2_child_at27_successor`, outside section 5, reads stderr line by line and would otherwise see `seed B's own passphrase ...: mr: ...` on one line). That newline is the build's choice (the spec words none); no test was edited.

## C7 (RED, texts a run cannot tell)
`w1p0_stop7_texts.rs` (6 rows, listed in `all.rs`); the §19 B49 list rewritten: `fj2_root.rs` L156/L550/L1497 and `w14s1_cli.rs` L1385 -> ST-C-06; `fj2_t21.rs` L88 -> ST-C-05; `fj1_guard.rs` L206 and `w14s1_cli.rs` L1407 -> ST-C-07; `w14s2_cli.rs` L1685, L2023 (`regrow`), L2245 -> ST-C-08 (line numbers shifted +3 by C5's three inserted lines); `fi10_pointer.rs` L395 loop applies the 12 spans of ST-C-09..19 (whitespace-normalised) to the sections they belong to, the others compare exactly. The spans are one `SPANS` constant in `w1p0_stop7_texts.rs`, generated from the spec's rows by script (not typed), shared with `fi10_pointer.rs`.
Command (once, /scratch/cache/w1p0-c7-red.txt): the plan's C7 filter with `--no-fail-fast` -> `215 tests run: 191 passed, 24 failed`. Every failure is a test that holds a B49 text (the 5 stop7 text rows, `fi_help_prints_the_thirteen_procedures_word_for_word`, and the AT28/AT29/successor/regrow tests of fj2_root, fj2_t21, w14s1_cli, w14s2_cli); `ms_stop7_first_card_unchanged` (REG) passes. Fail reason: old text printed.
Readings: `rg1()` and `rg2()` in `w14s2_cli.rs` became `pub(crate)` (visibility only) so the refuge-regrow row runs their scenario. `ms_stop7_first_card_unchanged` checks the two pages ("The first sitting", "When create refuses a root") against the spec text; the `create --root -` golden runs are left to the unedited `fj1_guard`/`fj2_guard` golden rows (they stay green), as no helper there is shared. `fj1_guard.rs` L206's edit leaves its tests passing at RED (they do not assert the line's words).

## Resumes 1 and 2 (Claude Sonnet 5.5, claude-sonnet-5-5)

Resume 1 (see build-w1-phase0-stop-2.md): ruling A RED 8266b2689, GREEN f6bcedcdb, docs b96f1e72d; ruling B docs afbc7ed46,
RED C8 32ca6daa1 (2 passed/8 failed on C7's texts; 8 passed/2 failed at "C8 WIP"; as ruled).

Resume 2:
- Fold 9b7a14d17 (ruling C (b)): `architect-w1p0-stop2-fold.py` sha256 a733fe1e5670...8ac6 checked (matches the brief and
  the report's texts); 5 edits applied (each old string once); `cargo fmt`; `--built`: `RESULT: PASS (0 misses; 188 coverage
  rows; 32 spec rows; 40 plan rows; 5 filters; mode built)`, GATE PASS (/scratch/cache/w1p0-built2.log).
- GREEN C8 062e80e14: empty commit (production = "C8 WIP", tests = RED C8), `Part-of: w1-bi-20` (plan C8; the brief said
  Closes; w1-bi-20 closes at C11).
- Fix 0f20286c8: restored the shipped `--root-label-set-id` help (C4 had changed it; spec §14.1 says it does not change).
- C9: no commit; the gate's golden check passes (no `runs.json` or `.snap` in the diff).
- C10: toolkit worktree /scratch/cache/wt-tk-w1p0, branch manual/w1-phase0, one commit, draft PR #165
  (mnemonic-toolkit). `45-mr.md` only. markdownlint fixed once (MD038). `--built` with TOOLKIT_DIR (manual-mr lint):
  PASS. CI of #165: see the final line below.
- `--built --full` (/scratch/cache/w1p0-full.log): fmt, clippy, nextest (4752 passed, 34 skipped), doctest, rustdoc,
  vendor ok; 3 misses (`OWNED w1-bi-16/19/20` not resolved: C11's job). STOP 3; the mr draft PR is not opened.
