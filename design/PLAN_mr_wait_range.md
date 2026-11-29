# PLAN: mr wait-range build — block waits print the block count and a day range (spec §17, errata E88) and errata E89

Slim build plan for `design/SPEC_refugium_mr1.md` §17 (errata E88) and `design/SPEC_mr_codec_api.md` §3.10 as errata E89
amends it (spec head `7ae6c83e7`, branch `spec/mr-wait-range`, mr#198). Step order, RED rows with expected output and the
wrong implementation each catches, a spec-sentence coverage map (`design/PLAN_mr_wait_range-coverage.tsv`), the tests that
change, and a gate (`scripts/plan-mr-wait-range-gate.sh`). The spec decides every text, exit code and expected output; where
plan and spec disagree the plan is the defect. Plan author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-19.

Status: for review. Section 10's STOP-P1 to STOP-P4 are ruled (`design/agent-reports/architect-mr-wait-range-plan-stops.md`,
FYI for Brian), three by spec texts; the plan follows the rulings. It names no holder-visible text the spec does not give.

**Class A (by judgement; no diff exists yet).** `mr` printed text at sixteen sites plus one public `mr-codec` function and
one changed `api` result. The whole-diff review is mandatory, by a model other than the builder; the coordinator runs
`coordinator/scripts/mutation-gate.sh <worktree> origin/master` before it (not part of this plan's gate).

## 1. Inputs, base and tools

- Spec: §17 (items 1 to 4, *Tests that change*, *Rows*, *Build impact* 1 to 8), §6 *Block waits*, *Paths* (r45 M-6 as E88
  amends it) and *Far locks*; `SPEC_mr_codec_api.md` §3.10 (E89); `SPEC_ERRATA_mr_v0_1.md` E88, E89;
  `design/mr-wait-range-tests.tsv` (89 tests, header row excluded); its spec gate `scripts/spec-gate-mr-wait-range.sh`.
- **API reference (read only, never edited, never copied as the build):** the planted build `/scratch/cache/au2-mwr`. It
  implements E88 and E89 and passes every §17 row; the build takes from it only signatures and file placement:
  `hot::blocks_wait_text(blocks: i128) -> String` in `crates/mr-codec/src/hot.rs`; the lock tie-break in
  `crates/mr-codec/src/paths.rs` (`Reading::lock`'s pick of the first block-based tied reading); `opens_soon`'s binding lock
  in `hot.rs`; the far-lock note in `handout.rs` (`path_opens_lines`); the new rows' fixtures in
  `crates/mr-codec/tests/m9_guard.rs` (`e88_*`, from line 6141) and `crates/mr-cli/tests/m11_current.rs`
  (`e88_current_short_block_wait_at_once`, line 536; it lacks the far-lock row's fourth case and the plan row
  `e88_blocks_wait_text_below_one_asserts`, which the spec and section 3 give). Its changed source files (no others): `api.rs`, `app/address.rs`,
  `app/create/rootrun.rs`, `current.rs`, `describe.rs`, `export.rs`, `guard.rs`, `handout.rs`, `hot.rs`, `kits.rs`,
  `lost_text.rs`, `paths.rs`, `spending.rs`, all under `crates/mr-codec/src/`. The build writes its own code to §17 item 2's
  rule (Build impact 7); the plant is scratch.
- Base: `origin/master` once it holds the spec merge (it contains `7ae6c83e7`); the build branch is cut from it in a new
  worktree under `/scratch/cache/`, never under `/tmp`. Counts below were taken at `7ae6c83e7`.
- Tools: `$HOME/.cargo/bin` first in PATH (`cargo --version` 1.85.0), `cargo nextest run --locked` (never `--release`),
  `CARGO_TARGET_DIR` on `/scratch/cache`, one capture of each long run to a file, then grep it. Gate set (CLAUDE.md "Process
  gates", phase close): nextest, `cargo test --locked --doc`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D
  warnings`, the rustdoc job, `bash ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, `python3
scripts/trace-runs-check.py` (CI's `trace` workflow runs both), and the toolkit's
  `manual` workflow jobs for the manual PR (S7). Re-check md-codec and miniscript revs (CLAUDE.md) before S1; no dependency
  changes in this build, so `vendor/` is untouched.
- Spec gate: run once at S0 as `PLANT_TARGET=/scratch/cache/<build>-specgate-target bash
  scripts/spec-gate-mr-wait-range.sh /scratch/cache/arch-mwr-plan/plant` (the architect's plant: au2-mwr plus the far-lock
  row's STOP-P1 case and the plan row; au2-mwr itself fails the fold's `example:` line for that case) and paste its last
  line; this plan's gate runs the same with `--spec-gate` (`SPEC_PLANT`, default that path).

## 2. Steps (one implementer, one worktree, test first)

Commit trailers and report naming follow the brief. The suite is not green between S3 and S6 by design: the code steps change
printed text that 88 pinned tests assert, and the spec requires those tests to be re-expected in ONE commit that changes only
them and the files they regenerate (Build impact 3). From S3 to S5 the gate is the new rows plus every test outside the 89 and
the E89 test; from S6 on it is the full suite.

**S0.** Base and baseline. Cut the worktree from `origin/master`, read its `CLAUDE.md` and `AGENTS.md`, run the spec gate and
paste its last line, run `cargo nextest run --locked --workspace` once to a file (expect the 5,029 tests the list shows, all passing), run
`bash scripts/plan-mr-wait-range-gate.sh` (plan mode, must exit 0). Record the base sha as `BUILD_BASE`.

**S1.** Errata E89, its own commit (Build impact 8; FOLLOWUPS `mr-wait-range-bi-7`). Test first: rewrite
`api_first_epoch::api_first_epoch_none` to §3.10's test-list row (each `result` `Ok((0, None))`, `code()` 0, no `mr:` line;
the `addr` checks at epoch 9,488 and 9,489 unchanged), run it, and see it fail on the unchanged code at the first changed
assertion (code 1 where 0 is expected). Then change the body of `first_receivable_epoch` to return
`Result<Option<u64>, Failure>` without the `.ok_or`, its wrapper to `Ok(e) => finish(report, Ok(0), e)`, and both doc
comments to say so (the signature stub `scripts/api-stub/lib_stub.rs` is already so). The TRACE row "API first receivable
epoch: none left" (`design/TRACE_mr_v0_1.md`) takes the Rule cell of API §3.10's TRACE-rows table, in the same commit.
`bi-7` is closed in this commit. GREEN: the test passes; the whole `api_first_epoch` file passes. No `mr` command calls it.

**S2.** RED rows. Add the six new rows' tests (section 3: §17 *Rows*' five and the plan row) and a new TRACE section "Block
waits (E88)" holding their six rows (Test cell the exact name; Rule cell the §17 *Rows* bullet's expected output, for the plan
row its GREEN cell; Quote cell a sentence of that bullet, for the plan row item 1's precondition sentence, as
`scripts/trace-quote-check.py` resolves it), none listed in `scripts/trace-runs-rows.txt`. No Quote or Rule cell names an
`mr` verb or a command (`mr current`, `--lead`): the CLI row's Quote cell is "path @1 opens 6 blocks (54 to 66 minutes)
after each deposit, before your lead of 1y: use a to-deadline row (§10) or refresh each UTXO at once" and its Rule cell
the three printed texts alone, prefixed "on `older(6)`:" and "on `older(7)`:". Both `python3 scripts/trace-quote-check.py`
and `python3 scripts/trace-runs-check.py` exit 0 (0 new, no UNLISTED). Run each row's printed command and
see the RED of section 3: the CLI row fails on today's text; the codec binary does not compile (the table row's
`blocks_wait_text` does not exist). Commit the six rows and the TRACE section (a RED commit; the codec test binary does not
compile until S3, so the pinned-string RED is seen at S3).

**S3.** `hot::blocks_wait_text` (Build impact 1; `bi-1`), per item 1: doc comment states the precondition `blocks >= 1`;
the body checks it first, `debug_assert!(blocks >= 1, "blocks_wait_text: blocks >= 1, got {blocks}");` (STOP-P4, ruled).
Write the body without that line first and see `e88_blocks_wait_text_below_one_asserts` FAIL (it did not panic); add it.
Run the five codec rows: `e88_blocks_wait_text_table` and `e88_blocks_wait_text_below_one_asserts` GREEN, and the other three
codec rows now compile and are seen to FAIL on today's text (section 3, RED column). GREEN commit; `bi-1` closed here.
Then, with the tree clean at that commit and without committing, apply the TSV's new strings to the 71 pinned-string tests
(section 5, rule P), run F-PINNED once per package (`cargo nextest run --locked -p mr-cli -E '<F-PINNED>'`, 55 tests, and
`-p mr-codec`, 16), see them fail on the unchanged sites (71 of 71 fail; a test that passes here pins nothing new and is
reported, not fixed), save the edit as a patch (`git diff > <scratchpad>/s6-pinned.patch`: the clean tree holds only
those edits) and `git checkout -- crates/`.

**S4.** The sites that need no lock rule (item 3 rows 1 to 4, 6, 7, 9 to 12, 14 to 16; section 3b), each through
`blocks_wait_text`, N taken from the lock that sets the wait (item 2). Row 2's short case (N from 1 to 6: "refresh each UTXO
at once", the path still "opens <W>"); the warning's existence test stays `wait < lead` at 540 s (FOLLOWUPS `mwr-r1-n2`).
Row 10 also changes the string `tv::Opens::AfterEachDeposit` carries (API §3.7 says so; the typed value holds <W>). A wait a
time lock sets keeps its text at every site (§17 item 4). `e88_current_short_block_wait_at_once` GREEN. Commit.

**S5.** The lock rule (item 2) and the sites that use it (rows 5, 8, 13): the counting reading's lock
(`paths::Reading::lock`: among subs that tie, the first block-based one in text order, else the first; `and` form largest,
alternative or `thresh` the value it takes; §6 *Paths* r45 M-6 as E88 amends it), `opens_soon`'s binding lock (the first
block-based lock whose opening at 540 s equals the path's), the far-lock note's lock the same way, with its Form P on the
height axis and the one date where a time lock sets the opening. The count comes from the lock, never from seconds / 540.
GREEN: `e88_opens_soon_time_path_block_lock`, `e88_tie_reading_block_lock`, `e88_far_lock_time_axis_height_sets`. Commit;
`bi-2` closed here (with S4's rows already green). Then run F-89 against the unchanged tests: 88 fail, `w14s1_codec` passes
(it fails only after the corpus is regenerated).

**S6.** ONE commit that changes only the 89 tests and the files they regenerate, and names each test in its message
(Build impact 3, 4, 5; `bi-3`, `bi-4`, `bi-5`). In this order, each RED seen before its GREEN:
1. apply `s6-pinned.patch` (71 pinned tests): F-PINNED passes but for four, `m10a_hot::m10a_hotcold_vec_{or_d_pkh_older144,sigma_in_both,thresh_same_seed,time_older2016_tie}_refused`, which replay the corpus files (`replay_decisions`) and fail until step 2 regenerates them;
2. `cargo build --locked -p mr-cli`, then the built `mr vectors --out crates/mr-codec/tests/vectors`; `git status` shows exactly the
   six files of §17 and no other; `m10a_seeds::m10a_corpus_committed`, `m1_cli::corpus_drift_gate` and the two
   `m10a_kit_vec_*` rows pass, and F-PINNED now passes in full (both packages); `w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` now FAILS (RED: the hash covers the four
   regenerated `m10a_hotcold_vec_*` files); add its list `E88`, set `BASE` to the spec's value and run the guard's loop over
   `STAGE2.iter().chain(E88.iter())`, then it passes (409 files);
3. the five insta snapshots: `INSTA_UPDATE=always cargo nextest run --locked -E 'test(/^(m11_golden|m12_golden)::/)'` (the
   repo's precedent, `design/PLAN_build_fold-j1.md`), header kept; exactly the five `.snap` files change;
4. the seven golden output files: re-bless as each test's own header says, with `MR_R5_BASELINE_BIN`, `MR_GS_BASELINE_BIN`
   and `MR_PE_BASELINE_BIN` set to the build's own `mr`; exactly the seven files change;
   then check the 18 regenerated files of items 2 to 4 against the planted build, which printed §17's examples: `for f in
   crates/mr-codec/tests/vectors/m10a_hotcold_vec_{or_d_pkh_older144,sigma_in_both,thresh_same_seed,time_older2016_tie}_refused.json
   crates/mr-codec/tests/vectors/m10a_kit_vec_{heir_older2400_passes,or_i_older5000}.json
   crates/mr-cli/tests/snapshots/cli_tests__m11_golden__{current_three_older,member_hot_compromised_for_spend,member_hot_reminder,member_oh_for_spend_slot1}.snap
   crates/mr-cli/tests/snapshots/cli_tests__m12_golden__export_try_seatings.snap
   crates/mr-cli/tests/snapshots/m13a_fold_r5__{nums,older12,decaying,3of5,stress}_create.txt
   crates/mr-cli/tests/snapshots/{gs__create_height31_out,pe__create_height8_out}.txt; do cmp -s "$f" "/scratch/cache/au2-mwr/$f" || echo "DIFF $f"; done`
   prints nothing. A DIFF line is read with `git diff --word-diff`: each changed word must be an item 3 *Since E88* form
   at a block wait. Any other change (a *Not waits* text of item 2, or a wait a time lock sets, item 4) is a build defect,
   fixed in the code, and the file is regenerated again;
5. `g_unstage_e88` in `fj1_guard`, `fj2_guard`, `fj3_kits` (the three currently FAIL, RED, as the spec gate requires): each
   puts every E88 text of the head's output back to its Today form, N read from <W>, by the row's whole context as the
   table's Today column writes it, row 16 before row 8 (FOLLOWUPS `mwr-r1-m4`); in `fj3_kits` before the hash; the bases
   `tests/fj1_base/`, `fj2_base/`, `fj3_base/` are not re-captured; GREEN;
6. the TRACE Rule cells of the changed tests that state a text item 3 changes take the new text; `python3
   scripts/trace-quote-check.py` passes; the full gate (section 9) passes. `bi-3`, `bi-4`, `bi-5` closed here.

**S7.** Toolkit manual (section 11), in `mnemonic-toolkit`: a PR for `docs/manual/src/40-cli-reference/45-mr.md`, opened as a
draft and run through the toolkit's own gates; the coordinator merges it. The builder does not merge.

**S8.** After the toolkit PR merges, set `ci/toolkit-manual.rev` to the toolkit `master` merge commit (40 hex, first-parent of
toolkit master) in the mr PR; `bi-6` closed here; run `bash scripts/plan-mr-wait-range-gate.sh --built` with `BUILD_BASE` set
and the full gate once more, paste both. The coordinator merges, tags nothing.

## 3. Rows (RED first)

TRACE rows: the Rule cell and its plan legs are binding. The plan has no plan legs (section 4) and one plan row,
`e88_blocks_wait_text_below_one_asserts` (STOP-P4; its test is `#[cfg(debug_assertions)]`, as every test profile is). Each row's
printed command is `cargo nextest run --locked -p <package> -E 'test(/(^|::)<row>$/)'`; its test sits in the file named.
Quoted texts in the GREEN cell are checked against the spec by the gate.

<!-- rows:begin -->
| row | package, file | step | RED (on the code before its step) | GREEN (the spec's expected output) | wrong implementation it catches |
|---|---|---|---|---|---|
| `e88_blocks_wait_text_table` | mr-codec, m9_guard.rs | S2, S3 | codec test binary does not compile: `blocks_wait_text` not found in `hot` | "1 block (9 to 11 minutes)", "6 blocks (54 to 66 minutes)", "7 blocks (1 to 2 hours)", "159 blocks (23 to 30 hours)", "160 blocks (1 to 2 days)", "2,016 blocks (12 to 16 days)", "160,000 blocks (1,000 to 1,223 days)", every table line | unit chosen by B (N = 6 gives hours), A rounded up or B down, singular for N > 1, unit singular ("1 days"), no commas in N, A or B |
| `e88_blocks_wait_text_below_one_asserts` | mr-codec, m9_guard.rs | S2, S3 | codec test binary does not compile (as the table row); at S3, with the body written without its `debug_assert!`, the test fails: it did not panic | `blocks_wait_text(0)` panics with a message starting `blocks_wait_text: blocks >= 1` (`#[should_panic(expected = ...)]` of that text) | no check (`blocks_wait_text(0)` returns, the test does not panic); the check written `> 1` or `>= 0` (the table row's N = 1, or this row, fails); a clamp to 1 |
| `e88_opens_soon_time_path_block_lock` | mr-codec, m9_guard.rs | S2, S5 | fails after S3 on today's text: "after 12 days" | "after 2,016 blocks (12 to 16 days)" | wait kind chosen by the epoch axis (time) instead of the lock that sets it; count taken as seconds / 540 |
| `e88_current_short_block_wait_at_once` | mr-cli, m11_current.rs | S2, S4 | fails at S2 on today's text: "opens less than 1 hour" | "path @1 opens 6 blocks (54 to 66 minutes) after each deposit confirms: spend or refresh each UTXO before then (§7a)", "refresh each UTXO within 7 blocks (1 to 2 hours)" | keeps "about" or "less than 1 hour"; advises "at once" by B (7 blocks, 77 minutes) or prints "within 6 blocks" for N <= 6; no "at once" |
| `e88_tie_reading_block_lock` | mr-codec, m9_guard.rs | S2, S5 | fails after S3 on today's text: "after 12 days" | "key @0 alone spends now", "key @1 alone spends after 2,016 blocks (12 to 16 days)" | first lock in text order wins on a tie (the time `after()` carries it); count from seconds / 540 |
| `e88_far_lock_time_axis_height_sets` | mr-codec, m9_guard.rs | S2, S5 | fails after S3 on today's text: "@1 path opens 2029-03-21 (5.3 years)" | "(block 1,312,560, 312,560 blocks (1,953 to 2,388 days))", "(block 1,252,016, 2,016 blocks (12 to 16 days))", "(block 1,315,535, 65,535 blocks (409 to 501 days))", "@1 path opens <date> (<y> years)" where a time lock sets the opening | always Form P or always the one date; H taken from the template, not the moved `after()`; H = `after`'s on a block `older()` case (must be tip + v); a time lock printed as blocks |
| `api_first_epoch::api_first_epoch_none` | mr-codec, api_first_epoch.rs | S1 | code 1, value `None`, `mr:` line, on the unchanged code | `Ok((0, None))`, code 0, no `mr:` line | keeps the `.ok_or` refusal; code 0 but still prints the `mr:` line; wraps `Some(0)` |
| `w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` | mr-codec, w14s1_codec.rs | S6 | after the corpus is regenerated and before `E88` and `BASE`: the hash differs | hashes 409 files, `BASE` b74eb821923c1e78b8ef6f6604ffb97410890e9421f77472aa7296e1acc1e2ae | forgets the `E88` list (the hash moves with the corpus), or a stale `BASE` |
| `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines` | mr-cli, fj1_guard.rs | S6 | fails on the head's E88 output before `g_unstage_e88` | passes with `g_unstage_e88` | unstage ignoring row context (row 8's text inside row 16's) |
| `fj2_guard::fj2_root_outputs_gain_only_j2_lines` | mr-cli, fj2_guard.rs | S6 | fails before `g_unstage_e88` | passes | same |
| `fj3_kits::fj3_kit_outputs_gain_only_j3_lines` | mr-cli, fj3_kits.rs | S6 | fails before `g_unstage_e88` | passes (unstage before the hash) | unstage after the hash |
<!-- rows:end -->

The three captured-base rows and the `w14s1` row are existing tests re-expected (section 5); they sit here because their RED
is a distinct run. Fixtures: the spec gives each new row's template, tip and delta (§17 *Rows*); the build writes them as the
spec gives them, with the helpers the file already uses (section 6).

### 3b. Site map (item 3, rows 1 to 16)

Each site's expected output is its *Since E88* cell and its example line (the coverage map holds both); its pin is the TSV
test named. SITE lines are read by the gate.

- SITE 1 | S4 | `current.rs` relative-lock line | m11_current::m11_current_print_older_paths
- SITE 2 | S4 | `current.rs` lead warning | jf_items::jf7_current_older_warning_floored_lead, e88_current_short_block_wait_at_once
- SITE 3 | S4 | `handout.rs` `--for-spend` relative part | fj3_at47::fj3_at48_member_no_plates, fj3_at47::fj3_at48_time_and_both_forms
- SITE 4 | S4 | `handout.rs` and `guard.rs` `wait_text`, Form P | jf_items::jf15_member_forspend_paths_by_given, m11_member::m11_member_print_path_opens
- SITE 5 | S5 | `handout.rs` `path_opens_lines`, far-lock note | e88_far_lock_time_axis_height_sets, fj3_member::fj3_address_renumbered_member_lines
- SITE 6 | S4 | `handout.rs` `lock_words` | b1_items::b1_address_compromised_later_shape_letters
- SITE 7 | S4 | `handout.rs` shape summary | b1_items::b1_address_shape_summary_braces
- SITE 8 | S5 | "alone spends" family: `handout.rs`, `hot.rs` `opens_soon`, `hot.rs`, `guard.rs` | m11_address::m11_address_single_key_warn, m10a_hot::m10a_hot_open_slot_warn, e88_opens_soon_time_path_block_lock, e88_tie_reading_block_lock, m10a_hot::m10a_hotcold_vec_time_older2016_tie_refused
- SITE 9 | S4 | `describe.rs` per-UTXO deadline | m11_decode::m11_decode_print_deadlines, jf2_items::jf2_37_one_block_is_singular
- SITE 10 | S4 | `spending.rs` `tv::Opens::AfterEachDeposit` | w14s2_cli::w14s2_alone_spend_table, w14s2_plan::w14s2_plan_timing
- SITE 11 | S4 | `kits.rs` hot child's kit note | m10a_kits::m10a_kitnote_hot_empty_list_form
- SITE 12 | S4 | `guard.rs` and `export.rs` per-slot and member lines | m9_guard::m9_guard_lockup, fx_export_epoch_axis::fx_export_mixed_card_default_scan_reaches_later_shape_epochs
- SITE 13 | S5 | `kits.rs` `opens_text` | m10a_kits::m10a_hot_cold_path_locked_text
- SITE 14 | S4 | `lost_text.rs` `rel_text`, `at43_after_blocks` | fj3_los::fj3_destroyed_at43
- SITE 15 | S4 | `lost_text.rs` `spend_old`, `h_relative` | fj3_at47::fj3_at48_text
- SITE 16 | S4 | `app/create/rootrun.rs` `delay_text` | fi6_create_root::fi_create_root_report_per_shape_and_one_root_lines

## 4. Plan legs (cases the spec decides on a sentence a TRACE row covers, that the row's Rule cell does not pin)

None. FOLLOWUPS `mwr-r2-m2`'s fourth case of `e88_far_lock_time_axis_height_sets` (a block `older(v)` over a moved
`after(H)`, both block-based) is in the spec's row since STOP-P1's ruling, so it is the row's own case, not a leg.

## 5. Tests that change (a rule per file)

The 89 tests of `design/mr-wait-range-tests.tsv` (rows are pairs, an old string and a new one, not a substitution map:
`mwr-r1-n3`) plus `api_first_epoch::api_first_epoch_none`. Each is re-expected, never deleted; a test that fails for another
reason is a build defect fixed in the code. Rules: **P** pinned string (71 tests, 24 test files): rewritten to the TSV's new
string, in the S6 commit (seen RED first at S2 as an uncommitted patch); **V** corpus vector: regenerated in S6, six files; **N**
insta snapshot: accepted in S6, five files; **G** golden output file: re-blessed in S6, seven files; **H** the corpus base
hash: edited in S6; **C** captured base: gains `g_unstage_e88` in S6. A changed file's other tests are not touched.

P, pinned strings, by file (71 tests):
- b1_items: `b1_address_compromised_later_shape_hot_seat`, `b1_address_compromised_later_shape_letters`, `b1_address_compromised_row_paths_braces`, `b1_address_shape_summary_braces`, `b1_address_shape_summary_card_seats`, `b1_address_shape_summary_member_values`, `b1_address_shape_summary_open_or`, `b1_address_shape_summary_open_thresh`, `b1_address_shape_summary_presets`
- b1_summary: `b1_summary_lists_braced`, `b1_summary_paths_edges`, `b1_summary_paths_forms`
- fi6_create_root: `fi_create_root_report_per_shape_and_one_root_lines`
- fi_final: `fi_final_first_receivable_line_per_shape`
- fi_final_kits: `fi_final_kit_no_cold_owner_key_any_shape`
- fj3_at47: `fj3_at48_chain_cards_order`, `fj3_at48_member_no_plates`, `fj3_at48_text`, `fj3_at48_time_and_both_forms`, `fj3_od_at43_compromised_older_epoch`, `fj3_od_at43_older_epoch_above_e_s`, `fj3_od_at48_reads_e_s`, `fj3_om_at43_not_compromised_older_epoch`
- fj3_los: `fj3_destroyed_at43_path_words`, `fj3_destroyed_at43_several_cards`, `fj3_destroyed_at43`, `fj3_destroyed_at43_time_forms`, `fj3_destroyed_lines_order`, `fj3_destroyed_root_signer_gone`, `fj3_verdict_at38_two_items`, `fj3_verdict_opening_forms`, `fj3_verdict_relative_before_absolute`, `fj3_verdict_relative_clause`, `fj3_verdict_sweep_order_now_first`
- fj3_member: `fj3_address_renumbered_member_lines`, `fj3_current_renumbered_lines`, `fj3_decode_renumbered_shape_lines`, `fj3_member_renumbered_member_lines`
- fj3_pages: `fj3_proc_page_heir_chain`
- fx_export_epoch_axis: `fx_export_mixed_card_default_scan_reaches_later_shape_epochs`
- jf2_items: `jf2_23_quorum_in_for_spend_and_export_labels`, `jf2_37_one_block_is_singular`, `jf2_49_for_spend_wait_in_days`
- jf_items: `jf15_member_forspend_paths_by_given`, `jf7_current_older_warning_floored_lead`, `jfm_create_relative_opening_said`
- m10a_hot: `m10a_hotcold_one_template_test`, `m10a_hotcold_sigma_lowest_seat`, `m10a_hotcold_vec_or_d_pkh_older144_refused`, `m10a_hotcold_vec_sigma_in_both_refused`, `m10a_hotcold_vec_thresh_same_seed_refused`, `m10a_hotcold_vec_time_older2016_tie_refused`, `m10a_hot_open_slot_warn`
- m10a_kits: `m10a_hot_cold_path_locked_text`, `m10a_kitnote_hot_empty_list_form`
- m11_address: `m11_address_single_key_warn`
- m11_current: `m11_current_older_below_lead_warn`, `m11_current_older_hours_form`, `m11_current_print_older_paths`
- m11_decode: `m11_decode_print_deadlines`
- m11_member: `m11_member_print_path_opens`
- m13a_create_hot: `m13a_create_flag_hot_cold_seed`, `m13a_create_seat_prints_typed_beside`
- m13b_upgrade_hot: `m13b_upgrade_flag_hot_cold_seed`
- m9_guard: `m9_guard_lockup`, `m9_guard_readings_after_n_days_family`
- w14s2_cli: `w14s2_alone_spend_over_cap`, `w14s2_alone_spend_table`
- w14s2_plan: `w14s2_plan_timing`
- w14s2s2_order: `w14s2s2_order_alice_delay_silent`, `w14s2s2_plan_current_warning_place`

V, corpus vectors (4 tests): `m10a_seeds::m10a_corpus_committed`, `m1_cli::corpus_drift_gate`,
`m10a_kits::m10a_kit_vec_heir_older2400_passes`, `m10a_kits::m10a_kit_vec_or_i_older5000`.
Files: `m10a_hotcold_vec_or_d_pkh_older144_refused.json`, `m10a_hotcold_vec_sigma_in_both_refused.json`,
`m10a_hotcold_vec_thresh_same_seed_refused.json`, `m10a_hotcold_vec_time_older2016_tie_refused.json`,
`m10a_kit_vec_heir_older2400_passes.json`, `m10a_kit_vec_or_i_older5000.json`.

N, insta snapshots (3 tests): `m11_golden::m11_golden_current`, `m11_golden::m11_golden_member`,
`m12_golden::m12_golden_export_try_seatings`. Files: `cli_tests__m11_golden__current_three_older`, `__member_hot_compromised_for_spend`,
`__member_hot_reminder`, `__member_oh_for_spend_slot1`, `cli_tests__m12_golden__export_try_seatings` (`.snap`).

G, golden output files (7 tests): `m13a_fold_r5::m13a_fold_r5_nums_template_unchanged`,
`m13a_fold_r5::m13a_fold_r5_older12_template_unchanged`, `m13a_fold_r5::m13a_fold_r5_decaying_units_unchanged`,
`m13a_fold_r5::m13a_fold_r5_golden_create_unchanged`, `m13a_fold_r5::m13a_fold_r5_stress_template_unchanged`,
`gs_items::gs_create_height31_output_unchanged`, `pe_items::pe_create_height_table_output_unchanged`. Files:
`snapshots/m13a_fold_r5__{nums,older12,decaying,3of5,stress}_create.txt`, `gs__create_height31_out.txt`,
`pe__create_height8_out.txt`.

H, corpus base hash (1 test): `w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less`.

C, captured bases (3 tests): `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`,
`fj2_guard::fj2_root_outputs_gain_only_j2_lines`, `fj3_kits::fj3_kit_outputs_gain_only_j3_lines`.

E89 (1 test, its own commit S1): `api_first_epoch::api_first_epoch_none`.

## 6. Test seams

No new fake. The five rows use the helpers their files already use (the `m9_guard.rs` callers of `opens_soon`,
`handout::single_key_lines` and `handout::path_opens_lines`, with a `Tip` and a delta the row gives; `m11_current.rs`'s
`mr current` runner); the CLI row runs the real `mr`. Nothing reaches a node, a cookie or the network. The fixture shapes are
those the plant's rows use (read only); the spec's templates, tips and deltas bind.

## 7. FOLLOWUPS

ITEM lines map every Build impact item to its closing step and its FOLLOWUPS line (`owed-to-build`; status `resolved`, with
the commit, in the commit that closes it). CLOSE lines say where each is closed.

- ITEM 1 | S3 | mr-wait-range-bi-1
- ITEM 2 | S4, S5 | mr-wait-range-bi-2
- ITEM 3 | S6 | mr-wait-range-bi-3
- ITEM 4 | S6 | mr-wait-range-bi-4
- ITEM 5 | S2, S6 | mr-wait-range-bi-5
- ITEM 6 | S7, S8 | mr-wait-range-bi-6
- ITEM 7 | S0 | none (the plant is scratch; the build is not copied from it; no FOLLOWUPS line)
- ITEM 8 | S1 | mr-wait-range-bi-7
- CLOSE mr-wait-range-bi-1 | S3
- CLOSE mr-wait-range-bi-2 | S5
- CLOSE mr-wait-range-bi-3 | S6
- CLOSE mr-wait-range-bi-4 | S6
- CLOSE mr-wait-range-bi-5 | S6
- CLOSE mr-wait-range-bi-6 | S8
- CLOSE mr-wait-range-bi-7 | S1
- CLOSE mwr-p3-i1 | S6

The thirty-one deferred-minor `mwr-*` lines (owning phase "mr wait-range build") and what the build does with each:

- DISP mwr-r1-m1 | S7 | resolved by STOP-P2's spec text: the manual's <W> is "\<N\> blocks (\<A\> to \<B\> \<unit\>)" as Build impact 6 writes it
- DISP mwr-r1-m2 | S6 | resolved by STOP-P3's spec text: the `E88` list and the STAGE2 guard run over it (`STAGE2.iter().chain(E88.iter())`)
- DISP mwr-r1-m3 | S4 | no effect on code (a path mixes no block and time `older()`); the line stays with the spec
- DISP mwr-r1-m4 | S6 | the per-row context and the row 16 before row 8 order are built into `g_unstage_e88` (S6 item 5)
- DISP mwr-r1-n1 | S7 | the manual's L3869 is not edited; only L7620 takes the root-mode note, as Build impact 6 lists
- DISP mwr-r1-n2 | S4 | the warning's test stays `wait < lead` at 540 s (`current.rs`); only its printed text changes
- DISP mwr-r1-n3 | S6 | TSV rows are read as pairs; `m10a_hotcold_one_template_test` asserts both of its new strings
- DISP mwr-r1-arch-m1 | not this plan's | `scripts/api-first-epoch-spec-gate.sh` is stale at the base and not in CI; S1 does not run it
- DISP mwr-r1-arch-n1 | not this plan's | §6 *Far locks* wording is a spec edit
- DISP mwr-r2-m1 | S5 | the far-lock row asserts the moved `after()`'s H (312,560 in the first case), as the example line pins
- DISP mwr-r2-m2 | S2, S5 | resolved by STOP-P1's spec text: the far-lock row's fourth case, written at S2, GREEN at S5
- DISP mwr-r2-m3 | not this plan's | E89's list of §3.10 parts is a spec edit
- DISP mwr-r3-n1 | not this plan's | §3.10 step-8 lead-in is a spec edit
- DISP mwr-p1-m1 | S2 | S2 commits six rows (fold b608aaeec); the `--built` gate's TRACE check of the plan row is not this plan's
- DISP mwr-p1-m2 | S6 | S6's `git status` checks are read per directory (`git status --short -- crates/mr-codec/tests/vectors/`), not tree-wide
- DISP mwr-p1-m3 | S0 | S0 runs after PR #200 is merged, so the gate script is on origin/master
- DISP mwr-p1-m4 | S6 | `g_unstage_e88` copies the years formula into the test and builds the days family with `hot::days_text`
- DISP mwr-p1-m5 | S2 | the TRACE section takes the API table header, Kind O for the output row and A for the function rows
- DISP mwr-p1-m6 | S5 | a tie across one key's alternative paths keeps item 2's first-in-text-order rule at both reading sites
- DISP mwr-p1-m7 | S6 | the re-bless runs the three baseline-binary tests with `MR_*_BASELINE_BIN` set to the build's own `mr`
- DISP mwr-p1-m8 | S2 | F-89 and F-PINNED are built from the TSV and section 5 as section 8 defines them (89 names; 71 with a pinned string)
- DISP mwr-p1-n1 | not this plan's | naming the far-lock row's case by its fixture is a wording edit
- DISP mwr-p1-n2 | not this plan's | plan :22's "every section 17 row" wording is an edit
- DISP mwr-p2-m1 | not this plan's | a wording edit of plan :199 and the coverage map owner; the pinned strings are seen RED at S3 as that step says
- DISP mwr-p2-n1 | not this plan's | a wording edit with no build effect
- DISP mwr-p2-n2 | S0 | the build step that owns the text fixes it as part of that step
- DISP mwr-p3-m1 | S6 | the build step that owns the text fixes it as part of that step
- DISP mwr-p3-m2 | S1 | the build step that owns the text fixes it as part of that step
- DISP mwr-p3-m3 | S1 | the build step that owns the text fixes it as part of that step
- DISP mwr-p3-n1 | S6 | the build step that owns the text fixes it as part of that step
- DISP mwr-p3-n2 | not this plan's | a count wording edit, corrected in the r3 fold commit

## 8. Filters and the finished build's counts

Counts at `7ae6c83e7` ("now") and at the finished build. The workspace has 5,029 tests now (mr-cli 3,478, mr-codec 1,323,
mr-sitting 228) and 5,035 at the finish (the five new rows and the plan row). The gate runs each FILTER with `cargo nextest list`; a short or
zero count is a miss. The E88 pattern `e88_` matches no existing test.

FILTER: mr-codec | finished 5 | now 0 | test(/^e88_|::e88_/)
FILTER: mr-cli | finished 1 | now 0 | test(/^e88_|::e88_/)
FILTER: mr-codec | finished 1 | now 1 | test(/(^|::)api_first_epoch_none$/)
FILTER: mr-cli | finished 69 | now 69 | F-89
FILTER: mr-codec | finished 20 | now 20 | F-89
FILTER: mr-cli | finished 3479 | now 3478 | all()
FILTER: mr-codec | finished 1328 | now 1323 | all()
FILTER: mr-sitting | finished 228 | now 228 | all()

F-89 is `test(/^(<the 89 TSV names, each as file::name, alternated>)$/)`, generated by the gate from the TSV; F-PINNED is the
same with the 71 pinned-string tests (section 5, rule P). The 69 and 20 are the split by package.

## 9. The gate and its coverage map

`bash scripts/plan-mr-wait-range-gate.sh [--built] [--spec-gate]` (header of the script lists each check and what it does
not cover). Plan mode at S0 and in review; `--built` at S8 with `BUILD` and `BUILD_BASE` set. The build's full gate is the
repo's phase close (section 1), run once to files and grepped. `design/PLAN_mr_wait_range-coverage.tsv` maps every §17
sentence, table row and example line, every sentence naming E88 in §5 to §7, and every E89 sentence of API §3.10, to a row,
a step, a site, a test or "not this plan's"; the gate checks each quote against the spec and each owner against the plan.

## 10. STOPs and questions (undecided; the spec and rulings do not decide)

All four are ruled (`design/agent-reports/architect-mr-wait-range-plan-stops.md`, FYI for Brian, 2026-11-19); none is open.
- **STOP-P1** (`mwr-r2-m2`) RULED (a): §17 *Rows* gains the far-lock row's fourth case, measured in a plant: the first
  template with `older(65535)` at tip (1,250,000, 1,700,000,000) ends "(block 1,315,535, 65,535 blocks (409 to 501 days))".
  The review's `older(100000)` is refused by `Evaluator::new` (a block `older()` is at most 65,535). Built at S2, GREEN at S5.
- **STOP-P2** (`mwr-r1-m1`) RULED: Build impact 6 writes <W> as "\<N\> blocks (\<A\> to \<B\> \<unit\>)" and L2226-2229's
  parenthesis as "a range at 9 and 11 minutes a block, in days from 160 blocks, hours from 7 and minutes below"; S7 writes
  the manual as the spec now words it.
- **STOP-P3** (`mwr-r1-m2`) RULED: the guard runs over `E88` too (S6 item 2: the guard's loop is
  `for n in STAGE2.iter().chain(E88.iter())`); the four files hold no card string and no header bits (measured).
- **STOP-P4** RULED: `debug_assert!` plus the plan row `e88_blocks_wait_text_below_one_asserts` (S3); no clamp, no
  release check; the spec's item 1 says so.

## 11. The toolkit manual (lockstep)

Repo `/scratch/code/shibboleth/mnemonic-toolkit` (`bg002h/mnemonic-toolkit`); read its `CLAUDE.md` and `AGENTS.md` first. A new
branch from `origin/master` (at `e43333df` when this plan was written; the spec's line numbers are at that rev, the builder
finds the text by its words if master moved). File `docs/manual/src/40-cli-reference/45-mr.md`, the edits of §17 Build
impact 6 and no others: L2226-2229, L2492-2497, L2567, L3093, L3665, L5705-5709 with L5738, L5749, L5753, L6103-6104 with
L6118, and L7620. The flag tables and `cli-subcommands.list` do not change (`mr` gains no flag). Gate: the toolkit's own CI
for a docs change, including the `manual` workflow's flag-lint mutation test (`ci/doc-flag-lint.test.sh`), locally or as
green CI on the head; the mr side's `manual-mr` job lints the pinned commit against the built `mr`. Order: toolkit PR draft
(S7), the coordinator merges it, then S8's pin bump in the mr PR.
