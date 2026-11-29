**⚠ 5 STOPs: no spec written; holder-visible scope and edge cases undecided (STOP-1 to STOP-5).**

# Author: mr wait-range spec delta (E88)

Claude Opus 5.5 (claude-opus-5-5), implementer/author, 2026-11-18. Brief: coordinator
briefs/author-mr-wait-range-spec.md. Worktree /scratch/cache/wt-mr-wait-range, branch spec/mr-wait-range from
origin/master aef3e0a17 (no crates/ or SPEC_refugium_mr1.md change since the architect's dd56868f4: `git diff --stat`
empty). Inputs: coordinator agent-reports/architect-screens-plan-rulings.md §Q1 and §Q1 addendum (3fc252bd0).

## Log
- Next free errata number: E88 (SPEC_ERRATA_mr_v0_1.md ends at E87; no open PR or remote branch holds an E88).
- Read the architect's §Q1 and addendum. Its decided site list is "each `days_text` caller" plus `member --for-spend`
  above a year. Inventory of mr-codec at aef3e0a17 (grep of `days_text(`, `wait_text(`, `years_text(`,
  `count_noun(.., "block")`, "blocks after each deposit", "lead achieved") finds block waits outside that list (STOP-1,
  STOP-2 below). Measuring their test impact with an env-switched plant before reporting.
- Scratch plant (never committed): detached worktree /scratch/cache/plant-mr-wait-range at aef3e0a17, target
  /scratch/cache/tgt-plant-mr-wait-range. It adds `hot::blocks_wait_text` and routes the architect's decided sites
  (my reading of them, P1 (a): time-axis texts unchanged; alone-spends by the reading's lock axis) unconditionally;
  `MR_PLANT=x` also routes the STOP-1 sites, `MR_PLANT=y` the STOP-2 years site, so one build measures each option.
- Decided-sites plant, full workspace nextest (/scratch/cache/plant-logs/decided.log): 5029 run, 4971 passed, 58
  failed. Against the architect's 55: all 55 also fail here, plus 3: `fi2_scan::fi_root_no_fixture_list_or_feature_in_src`
  (plant artifact: the scan forbids `env::var` in src, my `MR_PLANT` switch; not a product change),
  `jf2_items::jf2_37_one_block_is_singular` (decode's "confirmation + 1 block (≈" becomes "+ 1 block (9 to 11
  minutes)"; the architect's plant nested the new form inside the old "(≈ …)" so the substring survived) and
  `jf_items::jf15_member_forspend_paths_by_given` (asserts " years)" in `member --for-spend`; the ruling's "above a year
  too" changes it; the architect's plant left the years branch). So the decided test list is 57, not 55.
- `m10a_hot::m10a_hotcold_vec_time_older2016_tie_refused` fails in my plant too: its path is
  `and_v(v:pk(@0),and_v(v:after(1700000000),older(2016)))`, a time-axis path (absolute time) whose wait is set by a
  block `older(2016)`. The architect says it "is a time-axis vector and stays under P1 (a)"; P1 (a)'s own reason ("no
  block count exists") does not hold for it (the wait is 2,016 blocks). See STOP-3.
- `MR_PLANT=x` run (x.log): 5029 run, 4948 passed, 81 failed = the 58 plus 23 (list under STOP-1). `MR_PLANT=y` run
  (y.log): 5029 run, 4969 passed, 60 failed = the 58 plus 2 (under STOP-2). Lists: /scratch/cache/plant-logs/{d,x,y}.txt.

## STOPs (no spec written; each is holder-visible and not decided by the architect's §Q1 or the brief)

**STOP-1. Block waits outside the "after N days" family.** The architect's decided sites are the `days_text` callers
plus `member --for-spend`. These sites print a relative block wait as a bare count, no day range, and are not in that
list: `guard::relative_wait` (guard.rs:1977; `create`/`upgrade` per-slot path lines "… for a deposit at the tip: each
UTXO's confirmation + 52,560 blocks", and kits.rs:4783), handout.rs:1777 (`address` shape summary "… 52,560 blocks after
each deposit confirms"), export.rs:955 ("each UTXO's confirmation + 52,560 blocks"), kits.rs:5206 `opens_text` (the
cold owner path's kit line "52,560 blocks after each deposit"), lost_text.rs:290 and :562 (§5f "<n> blocks after each
deposit"), and the §5f ages lost_text.rs:325 ("every deposit to <shape> older than <n> blocks") and :867 ("<n> blocks",
"once it is <age> old"). Options: (a) only the family changes, these keep "N blocks"; (b) every relative block wait
gains the range, "52,560 blocks (328 to 402 days) after each deposit"; (c) (b) plus the §5f ages. Measured, (b) without
the ages adds 23 tests to the 57: b1_items b1_address_shape_summary_{braces,card_seats,member_values,open_or,open_thresh,
presets}; fi_final fi_final_first_receivable_line_per_shape; fj3_los fj3_destroyed_at43, _at43_path_words,
_at43_several_cards, _at43_time_forms, fj3_destroyed_lines_order, fj3_destroyed_root_signer_gone,
fj3_verdict_opening_forms; fx_export_epoch_axis fx_export_mixed_card_default_scan_reaches_later_shape_epochs; jf_items
jfm_create_relative_opening_said; m12_golden m12_golden_export_try_seatings; codec b1_summary b1_summary_lists_braced,
_paths_edges, _paths_forms; fi_final_kits fi_final_kit_no_cold_owner_key_any_shape; m10a_kits
m10a_hot_cold_path_locked_text; m9_guard m9_guard_lockup. Recommendation: (c), Brian's "every wait mr prints shows blocks
AND a day range" reads on all of them, and one rule ("every block count that measures time after a deposit") is the
Sonnet-proof one.

**STOP-2. Waits printed in years or days by other functions.** handout.rs:462 `path_opens_lines` (the far-lock note,
"<keys> path is estimated to open between <e> and <l> (block <H>, 1.2 years)", a wait from the tip, the same kind as
`--for-spend`'s, which the ruling changes); current.rs:492 "lead achieved N days" (deadline height minus tip at 540 s);
guard.rs:2322 the far-lock refusal "opens N years later than at slot 0" (a difference of two openings, not a wait).
Options: (a) all keep; (b) `path_opens_lines` becomes "(block <H>, 52,560 blocks (328 to 402 days))", the other two
keep (lead-domain and a difference). Measured, (b) adds 2 tests: fj3_member fj3_address_renumbered_member_lines,
m11_member m11_member_print_path_opens. Recommendation: (b).

**STOP-3. Which axis decides the block form for the "alone spends" family and `hot::opens_soon`.** The report names
"count the height axis in blocks" but does not say whose axis. A path with an absolute time lock and a block `older()`
(`and_v(v:pk(@0),and_v(v:after(1700000000),older(2016)))`, test `m10a_hotcold_vec_time_older2016_tie_refused`) is a
time-axis path whose wait is set by 2,016 blocks. Options: (a) the lock that sets the wait (`Reading::lock` kind
Blocks or Height -> `blocks_wait_text(w / 540)`, else days): prints "after 2,016 blocks (12 to 16 days)", the test
changes; (b) the path's axis (`axis_of`): prints "after 12 days", the test stays (the architect's statement). The
architect's P1 reason, "no block count exists", is false for (b)'s case. Recommendation: (a). `opens_soon` (hot.rs:686)
decides by `axis_of` today, so (a) also needs the lock that sets its wait there.

**STOP-4. Thousands separators in the day bounds.** A and B reach 1,000 days at 160,000 blocks, reachable by
`--for-spend` and `address` waits to a far `after()`. Options: "1,250 to 1,528 days" or "1250 to 1528 days".
Recommendation: commas (r43 M-2's fixed separators; `fmt_duration` already prints "≈ 1,234.5 days").

**STOP-5. `current`'s short case on the height axis.** Today a wait under one hour at 540 s (block `older()` of 1 to
6) prints "opens less than 1 hour …" and, under the lead, advises "refresh each UTXO at once". The new opening text is
"opens 6 blocks (54 to 66 minutes) …"; the advice is open: (a) keep "at once"; (b) "within 6 blocks (54 to 66
minutes)". Recommendation: (a), the advice is not a wait print and "at once" is the safer reading under an hour.

## Notes (not STOPs)
- Decided test list is 57 (architect's 55 plus jf2_37_one_block_is_singular and jf15_member_forspend_paths_by_given;
  the plant ran STOP-3 (a), so the 57 includes m10a_hotcold_vec_time_older2016_tie_refused; under (b) it is 56). Add
  the STOP-1/STOP-2 tests the chosen options measure.
- Code choice I would make (not a product point): `pub fn blocks_wait_text(blocks: u32) -> String` (rw passes u32; every
  mr caller's count is a u32 height difference or an `older()` value), callers never pass 0.
- No spec, gate script or E88 entry written (all wait on STOP-1 to STOP-5). The scratch plant worktree
  /scratch/cache/plant-mr-wait-range is detached and uncommitted; delete with `git worktree remove --force` when done.

Counts: Critical 0, Important 0, Minor 0, Nit 0; STOPs 5. Model: Claude Opus 5.5 (claude-opus-5-5).
