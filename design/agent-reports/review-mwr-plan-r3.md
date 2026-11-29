**⚠** r3: 0C/1I/3M/2N
# Review r3: mr wait-range plan (a5edb94c4), Sonnet 5.5 (claude-sonnet-5-5), medium

Worktree `/scratch/cache/review-mwr-plan-r3/wt` (detached a5edb94c4); scratch builds under `/scratch/cache/review-mwr-plan-r3/target`.
Findings appended as found.

## Important

### I-1 [fold e2382caf6/b608aaeec, S6 item 1] `F-PINNED all pass` after applying `s6-pinned.patch` is false: 4 of the 71 fail until the corpus is regenerated (plan :106-111)
Plan S6 step 1 says "apply `s6-pinned.patch` (71 pinned tests): F-PINNED all pass", and only step 2 regenerates
`crates/mr-codec/tests/vectors`. But `m10a_hot::m10a_hotcold_vec_{or_d_pkh_older144,sigma_in_both,thresh_same_seed,time_older2016_tie}_refused`
(all four are in section 5's rule-P list, plan :216) end with `replay_decisions("<vector>")` and
`assert_eq!(cases[i]["outcome"]["refusal"], want.to_string())` (m10a_hot.rs:1347-1352 for the tie test; the shared helper at :1115),
which read the JSON vector file. Until step 2 regenerates those four files they hold the old "after 21 hours" text.
Measured (plant code, plant tests, base vectors = the state after S5 plus step 1; mr-codec, F-PINNED built from section 5):
`16 tests run: 12 passed, 4 failed`, the four above, failing at m10a_hot.rs:1115 with
`left: ...alone spends after 144 blocks (21 to 27 hours)...  right: ...alone spends after 21 hours...`. With the plant's vectors copied in,
`16 tests run: 16 passed`. So an implementer following step 1 literally sees 4 red tests where the plan promises none and
must decide (hand-edit the vectors? suspect the code? skip?). That is an undecided point.
Fix (scripts/fold-check.sh format; both `@@ old` lines occur exactly once in the plan, checked):
@@ old
1. apply `s6-pinned.patch` (71 pinned tests): F-PINNED all pass;
@@ new
1. apply `s6-pinned.patch` (71 pinned tests): F-PINNED passes but for four, `m10a_hot::m10a_hotcold_vec_{or_d_pkh_older144,sigma_in_both,thresh_same_seed,time_older2016_tie}_refused`, which replay the corpus files (`replay_decisions`) and fail until step 2 regenerates them;
@@ old
   `m10a_kit_vec_*` rows pass; `w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` now FAILS (RED: the hash covers the four
@@ new
   `m10a_kit_vec_*` rows pass, and F-PINNED now passes in full (both packages); `w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` now FAILS (RED: the hash covers the four
Owed-to-build (text Important, r3 rule).

## Minor

- M-1 [fold b608aaeec, Haiku 5.5 folding r1's text] plan :116-122: the printed `cmp` loop is one `for f in ... ; do ...; done` wrapped across seven lines
  inside a code span. Pasted as printed (newlines in the word list) it is a syntax error in bash and zsh (`parse error near do`, run). Joined
  with `\` it runs: I ran it (from the plant, against `/scratch/cache/au2-mwr`): prints nothing, and `diff -rq` of base vs au2-mwr over
  `tests/vectors` and `tests/snapshots` lists exactly those 18 files. Fix: put the loop in a fenced block with `\` continuations, or say "joined on one line".
- M-2 [pre-existing] S1 (plan :57-64) edits `design/TRACE_mr_v0_1.md` (the "none left" row's Rule cell, TRACE :7934) but does not say to run
  `python3 scripts/trace-quote-check.py` and `trace-runs-check.py` (S2 and S6.6 do). The spec amends no quoted text, so nothing fails; fails closed (CI `trace` job). Lesson 193 asks the step to say it.
- M-3 [pre-existing] S1 RED parenthetical "(code 1 where 0 is expected)": on the unchanged code the first failing assertion is the `result`
  one (api_first_epoch.rs:951: `Err(Failure { code: 1, ... })` vs `Ok((0, None))`), measured on the plant's test against base code. Same
  reason, wording only.

## Nit

- N-1 [pre-existing] S6 item 2 (plan :109-111) does not name that `w14s1_codec`'s `assert_eq!(names.len(), 413)` (w14s1_codec.rs:783) becomes 409
  (the plant's diff changes it) and that the "414 files" comment (:770) is stale; the test fails with a clear message, so no decision is hidden.
- N-2 [fold fb19024f3, Haiku 5.5 folding r2's text] plan :281 says "The thirteen deferred-minor `mwr-*` lines"; the list below it now holds 23 DISP lines (the ten `mwr-p1-*` were added).

## Checks run and results (as printed unless noted)

- Build of the base worktree, `cargo nextest list --locked --workspace`: 5,029 tests (mr-cli 3,478, mr-codec 1,323, mr-sitting 228) = plan §8 "now".
  F-89 built from the TSV: 69 mr-cli + 20 mr-codec = 89; F-PINNED built from §5 rule P: 55 mr-cli + 16 mr-codec = 71 (plan :84-85 match).
  Test binaries are one per package (`cli_tests`, `codec_tests`), so `file::name` filters and the printed `(^|::)<row>$` form resolve; the five
  `file::name` rows and `api_first_epoch::api_first_epoch_none` each match exactly one listed test.
- `mr vectors --help`: `--out <OUT>` (required), `--network` default main; `mr vectors --out <dir>` of the base build reproduces all 441 generated files
  byte-identical to the committed corpus (only the two hand files fold_i/fold_j1_identity.json are not generated), so "exactly the six files" is reachable.
  `mr current --help` has `--lead`.
- Case table (RED before GREEN, citing runs; plant = /scratch/cache/arch-mwr-plan/plant; base + `blocks_wait_text` = S3 emulation):
  1. S1 `api_first_epoch_none`: on unchanged api.rs fails at api_first_epoch.rs:951 (Err code 1). RED ok. GREEN needs the E89 body/wrapper (api.rs:309 wraps `Some(e)`; address.rs:320 `.ok_or`), which the plant has.
  2. S2/S3 `e88_blocks_wait_text_table`: with `blocks_wait_text` present (no assert) PASS; absent, the whole `codec_tests` binary cannot compile (one binary), as the plan says.
  3. S3 `e88_blocks_wait_text_below_one_asserts`: body without `debug_assert!`: FAIL "test did not panic as expected" (run). With it, plant passes. Reason as stated.
  4. S3/S5 `e88_opens_soon_time_path_block_lock`: FAIL `left: "after 12 days"` (run on S3 emulation). GREEN by plant.
  5. S3/S5 `e88_tie_reading_block_lock`: FAIL "after 12 days" (run).
  6. S3/S5 `e88_far_lock_time_axis_height_sets`: FAIL, output "@1 path opens 2029-03-21 (5.3 years)" (run).
  7. S2/S4 `e88_current_short_block_wait_at_once` (printed command, `-p mr-cli`): FAIL at m11_current.rs:542 "missing ... 6 blocks (54 to 66 minutes) ... in: ... path @1 opens less than 1 hour after each deposit confirms" (run). Stated reason.
  8. S3 pinned: `F-PINNED` with base code: not run separately (all 71 differ from base output by construction); at S6 step 1 with plant code and base vectors: mr-cli 55 of 55 pass, mr-codec 12 of 16 pass and 4 FAIL (I-1, run).
  9. S5 "F-89 against the unchanged tests: 88 fail, w14s1 passes": plant code + base tests + base vectors: mr-codec 19 failed 1 passed (`w14s1_hdr_cards_unchanged_at_31_or_less` passes), mr-cli 69 of 69 failed: 88 + 1, as stated (run).
  10. S6.2 `w14s1` RED: the base test hashes the regenerated hotcold files (not in EXCEPT/STAGE2), so the hash differs while `names.len()` stays 413 (by reading w14s1_codec.rs:775-794; not run).
  11. S6.3 the printed insta command, as printed (`INSTA_UPDATE=always cargo nextest run --locked -E 'test(/^(m11_golden|m12_golden)::/)'`) on plant code and base snapshots: 13 tests pass, exactly the five `.snap` files change, each byte-identical to au2-mwr's (header kept). Ok.
  12. S6.4 re-bless flags: `MR_R5_BASELINE_BIN`, `MR_GS_BASELINE_BIN`, `MR_PE_BASELINE_BIN` exist in m13a_fold_r5.rs:368, gs_items.rs:74, pe_items.rs:110 and write the snapshot instead of comparing; ok (the print-the-command Minor is filed as mwr-p1-m7).
- Simulated S2's TRACE section (six-row form, header per mwr-p1-m5, Kind O for the CLI row) in a copy: `python3 scripts/trace-quote-check.py` 0 new; `python3 scripts/trace-runs-check.py` exit 0, "0 not listed", so the S2 rule (no `mr` verb/command in Quote/Rule) is sufficient.
- Toolkit cites: `45-mr.md@e43333df` lines 2226-2229, 2492-2497, 2567, 3093, 3665, 5705-5709, 5738, 5749, 5753, 6103-6104, 6118, 7620 exist and hold the old texts Build impact 6 replaces. Replacement arithmetic checked: 1,000 blocks = 6 to 8 days; 4,800 = 30 to 37; 52,560 = 328 to 402.
- BIP-68 (raw text saved, grep): 16-bit value mask 0x0000ffff, bit 22 = time flag, 512 s units, so a block `older()` is at most 65,535 (`older(65535)` 409 to 501 days = 65,535 x 540/660 s); `older(4259839)` = 4194304 + 65535 is time-based; BIP-65 threshold 500,000,000 (`after(1260000)` height, `after(1700000000)` time). The spec's fixtures are consistent with these.
- Advice lens: the plan adds no holder text; the spec's <W> forms and the "at once" threshold (N x 540 s under 3,600 s means N 1 to 6; N = 7 prints "within 7 blocks (1 to 2 hours)") follow the table; no wrong card, seat binding or unrunnable command reachable from the plan's text.
- Deferred minors (check 5): the ten `mwr-p1-*` DISP lines and r2's three resolved entries match where each finding is handled (m1 six rows S2; m2 per-directory status S6; m4/m7/m6 S6/S5; m5 S2; m8 S2); `mwr-p1-m2`'s literal S6 wording ("git status shows exactly the six files", plan :107-108) stays false after item 1's patch, graded Minor and carried by its DISP (not re-reported).
- Lesson 193: no plan step amends spec text a TRACE quote reads; S2 and S6.6 run the quote check; S1 does not (M-2).
- Not run (machine-checked per brief): the plan gate, the spec gate, mutation.

Design concern (ungraded): none beyond the architect's rulings.

Previous round's fix commit fb19024f3 (Haiku 5.5, claude-haiku-5-5): 0C/0I/0M/1N of this round's findings (N-2); e2382caf6/b608aaeec (Haiku 5.5): 0C/0I/1M (M-1); the rest pre-existing (cd9ecf0ff/303366982, Sonnet 5.5).

0 C / 1 I / 3 M / 2 N (Claude Sonnet 5.5, claude-sonnet-5-5)
