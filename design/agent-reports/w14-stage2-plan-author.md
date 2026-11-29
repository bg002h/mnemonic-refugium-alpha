stage 2 plan: 1682 lines, 11 steps, 77 rows, 2 must-decides

# W-14 stage 2 slim mr build plan: author report

Author: Opus 5.5 (xhigh), brief `coordinator/briefs/w14-stage2-plan-author.md`. Branch `plan/w14-stage2`
from `spec/w14-stage2` at `38410399` (frozen, rule (L)), worktree `/scratch/code/shibboleth/mr-plan-w14-stage2`,
target `/scratch/cache/w14-stage2-plan-target`. Draft PR #121 ("plan: W-14 stage 2 mr build (slim)", base
`spec/w14-stage2`). No review requested, nothing merged.

## Commits
- `f15d02c1` rule (L) bookkeeping: MD-1 (w14s2-r3), MD-3 and MD-4 (w14s2-freeze, "The plan PR's edits") and the
  scoped review's M-1, M-2 and N-1 with the minors count. A scratch applier took the 12 `~~~` blocks verbatim and
  checked each anchor once before writing (12/12 found once; each new text once after). MD-2 was already in (fold r3).
  TRACE Line cells were not re-filled (no report asks; the cells are not checked).
- `6dfc8381` the plan `design/PLAN_build_w14-stage2.md` and `design/PLAN_build_w14-stage2-coverage.tsv`.
- `ce280f52` FOLLOWUPS: `w14s2-runs-owed`'s Classes line (all 17 rows R); new `w14-stage2-plan-must-decides`.
- `fd607919` the gate `scripts/plan-gate-w14-stage2.sh`.
- `7867e406` gate fix (step 16's FAIL-line regex missed nextest's padded counter "( 994/4336)") and one plan
  wording (PR3's helper path).

Bookkeeping gate (in `f15d02c1`'s message): `trace-quote-check.py` exit 0 (4,329 rows, 3,706 quote the spec;
200 pieces, 0 new, 200 allowlisted, 0 stale; base 4,328/3,705); `trace-runs-check.py` exit 0 (813 printed rows,
18 tests not found, 631 misses, 0 new, 0 stale; 847 flagged, 0 not listed).

## The plan
- 1,682 lines: prose about 1,240, the gate-rows table 262 lines, the tests table 182. No code blocks.
- Steps (11): 0 merge master after batch 3 and renumber E61; 1 items 7+8 (Δ, band); 2 items 1+2 (tokens, several
  roles); 3 item 6 (refuges block, tables); 4 item 4 (creator-free refuge, flag); 5 item 9 (gift presets,
  privacy); 6 item 3 (`--heir-card` for a gift, no-mk1-plate forms); 7 item 5 (`name`, `fixed`); 8 item 15 (r3
  fixes); 9 toolkit chapter; 10 bookkeeping. Item 6 before 4 so the kit-notes W-REGROW/W-LOUD lines go "right
  after that refuge's alone-spend table" when written; items 4 and 9 before 3 because the gift fixtures need them.
- Rows (77): TRACE's 69 W14S2 rows above *Typed results* (per step 6/8/6/11/20/6/9/3) and 8 plan rows, each with
  fixture, decisive «…» lines, RED state and mutant: `w14s2_gift_kit_notes_heir_forms_codec` and
  `w14s2_executor_hot_child_note` (r3 S1 M-1, M-2 fix rows), `w14s2_gift_spends_today_seat_map_tail`,
  `w14s2_executor_no_heir_checks`, `w14s2_refuges_block_time_lock`, `w14s2_role_multi_bag_lines`,
  `w14s2_wloud_flag_two_refuges`, `w14s2_shapes_name_unicode_length`. None is about a printed command.
- Tests that change: §11.2's 182 in 53 files, a table with each test's steps by tag (d, b step 1; k 3; c2 4;
  p 5; r3 8; t2 by its text: steps 2, 4, 6). Per step: 106, 16, 42, 30, 7, 9, 0, 1. Seven notes give the spec's
  explicit values. Goldens (fold J bases, snapshots, fj3 hashes, corpus) in their own commit between RED and GREEN.
- Coverage map: 393 entries (276 row, 21 covered by, 62 step, 34 not this plan's) over §11.2 and every hunk of
  `git diff dd7cf5c7..f15d02c1 -- design/SPEC_refugium_mr1.md`.
- Re-quotes: the 11 quote-allowlist entries spec PR 119 added, each with its new quote (verified under
  `trace-quote-check.py`'s normalisation) in the RED that owns its text.
- Runs allowlist: all 17 `w14s2-runs-owed` rows are (R); no row takes "runs nothing printed" (CLAUDE.md as
  amended in `433ad0f9`); the three text rows' tests run their `_runs` command too.
- Pre-answered: every open deferred minor of r1/r2/r3, the scoped review, stage 1 build r1, design r1's stage-2
  items and stage 1 plan r2/r3 (§3 table).
- Landing: batch 3 first; build cut from master after it with this branch merged (`git merge-tree` first, never
  rebase). Measured against `origin/build/batch-3` (`8b05791f`): 8 conflicted files, each one block where both
  sides appended (trial merge in a scratch worktree, removed). The renumber is a sed over the lines
  `git diff origin/master HEAD` adds holding "E61": 26 / 1 / 4 (spec / errata / FOLLOWUPS).

## Gate at `7867e406` (`bash scripts/plan-gate-w14-stage2.sh`, exit 3)
```
PASS  1  clippy 0.1.85 (4d91de4e48 2025-02-17); cargo-nextest 0.9.140 (a9fef2964 2026-07-05)
PASS  2  Summary [ 129.979s] 4336 tests run: 4336 passed, 34 skipped
OWED  3  262 rows: 185 PASS at their counts; 77 MISSING: w14s2_height_band_codec … (every new row)
PASS  4  doc tests: 3 passed, 0 failed
PASS  5  cargo fmt --check
PASS  6  cargo clippy -D warnings
PASS  7  cargo doc -D warnings
PASS  8  vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.
PASS  9  4329 rows with a Quote column …; 813 printed-command rows …
OWED 10  17 owed "test not found: w14s2_" lines …; 11 of spec PR 119's 11 entries …
PASS 11  coverage map: 393 entries: 276 row, 21 covered by, 62 step, 34 not this plan's
PASS 12  plan: 69 TRACE W14S2 rows, all in the gate's 262 rows; 175 «…» quotes, 175 found;
         tests table 182 = §11.2's 182 in 53 files
PASS 13  decide job: 5 checks
PASS 14  toolkit manual lint of the mr chapter at eddc20f7
PASS 15  regtest (Bitcoin Core daemon version v31.1.0 bitcoind): 31 tests run: 31 passed, 0 skipped
PASS 16  P3: 4336 tests run: 4335 passed, 1 failed, 34 skipped; beyond the control: only the jf4 test
RESULT: OWED (2 steps owe build work; nothing failed)
```
The 185 at their counts are the 182 tests that change and 3 controls (`every_test_file_is_listed` twice). Step 16
is MD-3 (c)'s P3 re-run as a command: §11.2's list is unchanged. The first run (`fd607919`) had the same results
but step 16 FAIL from the regex bug above; P3's measurement was the same in both runs.

## RED demonstration (at `7867e406`, broken copies in the scratchpad, `GATE_STEPS=11,12`, exit 1)
```
[gate] FAIL 11: coverage map: … BAD line 19: quote not in the spec: "It takes every one of the heir's checks."
[gate] FAIL 12: plan: 69 TRACE W14S2 rows, 261 gate rows, 175 quotes, tests 182/182
  BAD TRACE row w14s2_band_create is not in the plan's gate-rows table
  BAD tests table: api_export_owner_heir (b) lacks step(s) ['1']
RESULT: FAIL (2 failed, 0 owed)
```

## Resolution checks
- 182 test names plus 3 controls: `cargo nextest list` with the exact-name filter matched each once
  (`every_test_file_is_listed` twice). 69 TRACE rows: gate step 12. 175 «…» and 393 coverage quotes: steps 11, 12.
- 25 cited paths: all exist but the two new test files, this report and `PLAN_build_batch-3.md` (on
  `plan/batch-3`, as cited). Code names (`Role`, `parse_role`, `role_why`, `order_of_move`, `heir_card_modes`,
  `CreateRequest`, `KEYS`, `ShapeSpec`, `paths::Quorum`, `member_paths`, `SUGGESTED_DELTA_*`, `PRESET_PRIVACY`,
  `tip::height_date`, `height_when`, `DATE_SECONDS_PER_BLOCK`, `delta_duration`, `TEMPLATE_PRESETS`, `seat_seed`,
  `guard::Unengraved` and its five literals, `sweep_00`, `lock_words`, `run_lines`, `opens_text`,
  `set_end_warning`, `remint_note`, `chain_text::at4`/`at53`, the test helpers) grepped: each found.
- Measured RED states: QOH today set id 12e077a8f40017f9 (Δ 65,536) and 991a8997f190336a with `--delta-blocks
  52560` (TRACE's value); `/usr/bin/bitcoind` and `/usr/local/bin/bitcoind` both Bitcoin Satellite v0.2.4.
- Spec line cites re-checked (eight plan-row lines corrected before commit).

## Must-decide (architect, before the build; FOLLOWUPS `w14-stage2-plan-must-decides`)
- MD-P1 (r1 S1 M-1): a mixed W-REGROW/W-LOUD card's stderr order. Recommend (a): W-REGROW warnings first in
  refuge order, the refusal's three lines last; with the flag, one line per refuge in refuge order.
- MD-P2 (r1 S1 N-3): the duplicate refusal's <role> for a co-signer, `cosigner` or `co-signer`. Recommend (a):
  the token `cosigner`.

## What the gate does not cover
Whether each row's test asserts its TRACE Rule cell and the plan's text (review); the mutants (by hand at each
GREEN); a RED's rows failing for the plan's reason; a golden commit's values being the spec's (plan D5, by hand);
CI's Windows and macOS jobs; the toolkit's own CI; printed text in the toolkit chapter; the API stub
(typed-results PR); FOLLOWUPS statuses (plan step 10); step 16 once crates/ moves (it SKIPs). Coverage entries
"step <n>: …" (62) are obligations no test checks.

## Notes for the coordinator
- The brief's "Core at `/usr/bin`" is not Core on this machine (Satellite v0.2.4, as `/usr/local/bin`); the gate
  defaults to the nix Core 31.1 (papercuts 2026-10-07) and checks `bitcoind -version` says Bitcoin Core.
- Plan decisions that are process, not product: PRESET_PRIVACY moved to step 5 (its text names the gift presets),
  so Build impact (7) closes at GREEN 5; (10) closes at GREEN 6; the item-11 re-quote is in RED 1.
- Scratch: two trial worktrees (`/scratch/cache/w14s2-plan-merge-trial`, `…-p3-trial`), the P3 worktree and target
  under the log dir and the RED-demo log dir, all removed. Kept: the target dir and gate logs under
  `/scratch/cache/w14-stage2-plan-target`, and the two run logs `/scratch/cache/w14-stage2-plan-gate-run{1,2}.log`.
