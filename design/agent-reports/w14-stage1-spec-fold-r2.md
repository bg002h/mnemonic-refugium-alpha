fold r2: closed 1/1; 5 M/N deferred

# W-14 stage 1 spec, fold r2 (mr PR #112)

Author: Opus, xhigh. Brief: `refugium-coordinator/coordinator/briefs/w14-stage1-spec-fold-r2.md`.
Input: review r2 (`design/agent-reports/w14-stage1-spec-r2.md`, at `e92c35bb`; 0C/1I/1M/4N).
Fold commit `8b42ef27` on `98869d3f`. The spec is unchanged: no spec line names these runs for these pins.

## What changed (line numbers at `8b42ef27`)
- TRACE L7203 `w14s1_create_horizon_range`: the reviewer's fix. 32/63/64/10 now run on
  `m13a_common::Cr::new(m13a_common::OH)` with `--delta-blocks 52560` (a first card with an epoch
  axis), plus the same set id as with `--horizon 31`. N's command keeps one leg, `--horizon 32`, which
  gives the no-epoch-axis refusal. The upgrade leg is now named.
- TRACE L7242 `w14s1_gone_seat_why_root_letters`: the reviewer's fix. The row now pins the
  `fj3_destroyed_root_letters_clause` run (no `--root-letters`). Run what you print: that run with
  `--root-letters B,D` exits 0, and no line holds "counted as gone".
- TRACE L7243 `w14s1_at47_line10_root_letters`: the reviewer's fix. The row now pins the
  `fj3_at47_text_carry_over` run and RN with `@0 --held @0` (neither given `--root-letters`). Run what
  you print: RN's AT47 command with `--root-letters B,D` added after `--no-other-addenda`, filled as
  part1b fills its own, exits 0 and stdout holds AT28.
- TRACE L7143-7145 (block *Files*): row (a) also uses `m13a_common` and `m13b_common` (D1).
- FOLLOWUPS L5325-5336: `w14-stage1-spec-r2-deferred-minors` (M1, N1-N4 titles verbatim;
  `deferred-minor`; owning phase W-14 stage 1 build).

## Decisions (architect, applied)
- D1: the fix uses `m13a_common`/`m13b_common`, which the block's *Files* paragraph did not list. One
  clause there names them (with their `use crate::…;` lines), so Sonnet does not have to choose how to
  reach them. Both modules are already declared once in `tests/all.rs`.
- D2: row (a)'s upgrade leg spells out `m13b_upgrade_guard`'s private `oh()`
  (`m13b_common::Up::new(m13b_common::OH)` with `axis` `--delta-blocks 52560`), because a W14S1 test
  cannot call that function. N's leg now reads "stderr", as the other legs do.
- D3: in row (c), "RN's command" becomes "that RN run's command" (the AT47 command of RN with
  `@0 --held @0`), so it cannot be read as RN's `create` command.
- Note for the next review: r1's deferred **M4** named rows (b) and (c) as pinned in text only. Both
  rows now carry a run-what-you-print leg. M4's other two rows were not touched.

## Run what you print (current build `98869d3f`, `CARGO_TARGET_DIR=/scratch/cache/w14s1-fold2-target`)
I added temporary probe tests (`zz_probe_fold2_*`), ran them once with the pinning tests, and then
reverted them; none is committed. Output: `/scratch/cache/w14s1-fold2-probes.txt`, 11/11 PASS.
- (a) With oh(), `--horizon 11/12/20/31` exits 0 with "horizon: <y> years: the heir's default scan
  covers epochs 0 … <e>" (at 31: epochs 0 … 31). It decodes to horizon `Some(y)`. The set id is
  `ebc472716a8bd4ff` for each value of y and with no `--horizon`, so the epoch axis is present and
  values up to 31 are accepted.
  - `--horizon 10` exits 1 with today's text.
  - 32, 63 and 64 exit 1 with "… holds 11 … 31 years (§3)", the range text this stage changes.
  - N with `--horizon 20` or `31` exits 1 with "mr: `--horizon`: this card has no epoch axis, so no
    e_hi to move (§3)". N with `--horizon 32` gives today's range text instead, because the range
    check runs before the axis check (`create.rs` L2268-2280).
  - Upgrade (m13b oh()) with 12 or 31 exits 0. With 32 or 64 it exits 1 with the range text.
  - Only the stage 1 build can show four things: 32 and 63 accepted with the same set id; the
    "11 … 63" text at 64; N at 32 reaching the axis refusal; upgrade's 64 with the new text.
  - Corroboration only (not the stage 1 build): I replayed the same oh() arguments on the reviewer's
    probe-b binary (`/scratch/cache/w14s1-r2-probeb-target/debug/mr`). 32 exits 0 with "epochs 0 …
    32", and 63 exits 0 with "epochs 0 … 66". `mr decode` reads horizon 32 and 63, set id
    `ebc472716a8bd4ff` (the same as 31). 64 exits 1 with "mr: `--horizon 64`: the horizon field holds
    11 … 63 years (§3)".
- (b) `fj3_destroyed_root_letters_clause` (`fj3_los.rs` L2107) runs RN with `--destroyed ms1@1
  --destroyed signer@1 --held none` and pins the gone-seat line. Its <why> ends with today's clause,
  the text this stage rewords. `fj3_destroyed_root_letters_rerun` (L2313) runs the same command with
  `--root-letters B,D` added. `g_in_order` asserts exit 0, and the test lacks "counted as gone" and
  has no AT47. Both PASS.
- (c) `fj3_at47_text_carry_over` (N, `ms1@2 --held @0`) PASS: its block ends with `S_HINT_LIT`
  (line 10). Probe: RN with `@0 --held @0` exits 0. Line 10 is present, with no root line. Its
  command, with `--root-letters B,D` added after `--no-other-addenda` and filled as
  `fj3_at47_part1b_without_root` fills its own, exits 0. Stdout holds that test's AT28 line (letter D,
  `--card <RN>`). The command's words equal part1b's command as a multiset.

## Allowlist delta
None. No entry was added or dropped, and no W14S1 row has an entry (`grep -c w14s1_` gives 0). The
three rows keep their quotes.

## Gate (at `8b42ef27`, each run once)
- `python3 -I scripts/trace-quote-check.py`: rc 0, "4215 rows with a Quote column: 3594 quote spec
  text, 621 cite none; 211 rows with a quote the spec does not hold (214 pieces: 0 new, 214
  allowlisted); 0 stale allowlist entries; 0 unparsed".
- `python3 -I scripts/test_trace_quote_check.py`: rc 0, "Ran 22 tests … OK".
- `scripts/trace-runs-check.py`: not on this branch.
