# W-14 stage 2 slim plan, fold r2 (Sonnet xhigh)

Fold commit `dadfbb15` on `plan/w14-stage2` (start head `7e788050`), responding to plan review r2
(`w14-stage2-plan-r2-s1.md` I-1, I-2, I-3; `-s2.md` no C/I). Brief
`coordinator/briefs/w14-stage2-plan-fold-r2.md`. No STOP: no product point, no fix contradicting the
frozen spec, no conflict without a mechanical rule. Every fact was re-measured on `origin/master` =
`a0866aa3` (batch 3's merge; its `crates/` and `Cargo.lock` are `1450a152`'s, the commit the reviewer
measured: `git diff 1450a152 a0866aa3 -- crates Cargo.lock` is empty).

## What changed (plan, FOLLOWUPS only; no row, table entry, coverage line or gate change)
- **I-1, step 0's merge.** The bullet is split: the `git merge-tree` list (7 files), then the merge
  command (now `-c merge.conflictStyle=diff3`), the resolution rule (delete each block's four marker
  lines; FOLLOWUPS's one merge-base line deleted in the base section and at the head of this branch's
  side), two checks and "a conflict of any other shape, or in any other file, is a stop".
- **I-3, step 0's renumber.** `git diff origin/master -- <file>` (the working tree), N = 62, counts
  26 / 1 / 4 and master's own 13 / 1 / 2 written in.
- **I-2.** §6 note after `tests-end` (batch 3's `b3_items::b3_rerun_tip_export_runs`, d and b, step
  1, with AX's measured values); RED 1's tests-that-change sentence; a new last bullet of step 0
  (re-measure with `stage2probe.py` d, b2, k, t2, c2, p, measured numbers, the grep that extracts
  failing names).
- **§3.** The r1 row now excludes S1 M-6 (closed by I-2; the r1 FOLLOWUPS item says so); a new row for
  `w14-stage2-plan-r2-deferred-minors`.
- **FOLLOWUPS.** New entry `w14-stage2-plan-r2-deferred-minors` (`deferred-minor`, owning phase
  "W-14 stage 2 build"): S1 M-1, M-2, N-1 and S2 M-1, M-2, N-1, N-2, N-3. A script asserted each of the
  8 titles occurs in its report (line wraps collapsed, since S2 N-1 wraps). Minors and Nits not fixed.

## Measured values that differ from the reviewer's text
1. **FOLLOWUPS's block has ONE merge-base line, not four.** The line is
   "- **Tier:** `v0.1-blocker` (if graded Important)"; master's side now opens with
   "- **Tier:** `v0.1-blocker` (if graded C or I)" (the `mr-verify-only-filled-unchecked-export` entry)
   and ends with `mr-batch-3-toolkit-pdf-fix-deferred-minors`'s closing lines (not
   `mr-batch-3-plan-r3-deferred-minors`'s). The Grade / Owning phase / Status lines the reviewer
   put in the block now sit outside it. So the reviewer's text and its check
   `grep -c 'ungraded (likely Important…)'` (0 on master and on a wrong merge alike here) were replaced.
2. **Default conflict style loses separators in more than FOLLOWUPS.** It moves one line both sides
   share out of five blocks (e.g. the `>` between the two spec preamble pointers), so "keep both
   blocks" would glue them. diff3 style (no zealous move) makes the rule uniform: delete the four
   marker lines. Stated in the merge command.
3. **Check.** The reviewer's numstat comparison (215/1 vs 213/1) is kept in spirit and strengthened:
   the sorted +/- line multiset of `git diff -U0 origin/master` must equal that of this branch's own
   change (`git diff -U0 <merge-base> origin/plan/w14-stage2`). Measured: empty for the right merge;
   a merge that keeps the stale line prints the extra lines (scratch trial). FOLLOWUPS loses
   exactly one master line, "-- **Owning phase:** W-14 stage 2 spec." (the reviewer's figure; it
   shows as `--` in a diff, so a `-[^-]` grep misses it).
4. Unchanged from the reviewer: 7 conflicted files (list), `trace-quote-allowlist.txt` merges clean
   (200 entries, sorted, 189 + 11), N = 62, E61 lines added 26 / 1 / 4, master's 13 / 1 / 2.
5. **Probes (I-2)** equal the reviewer's: failures beyond the control d 24, b2 95, k 42, t2 22, c2 24,
   p 4. Beyond §6's table only `b3_items::b3_rerun_tip_export_runs` (d and b2); the table tests no
   probe shows are the known `jf2_30_pre_genesis_height_one_undated` (b2), six t2 in-line needles and
   three p preset lists. The 94 + 1 = 95 b2 and 23 + 1 = 24 d counts reconcile to §6's tags.
6. **Added (not in the reviewer's text):** AX's values at `--delta-blocks 52560` on base code
   (a scratch test, not kept): set id `ebc472716a8bd4ff` (also the d probe's), digest
   `fc518cffeb2ddfee`; at AX's tip "epochs 0 … 5", deadlines from height 1,260,000 to height 1,522,800
   (today's dates 2031-08-08 and 2036-02-06, replaced by site 1's band form at GREEN 1); at the signet
   tip unchanged heights (1,260,000 both ends). Site 1 is right for the line: it is `mr export`'s
   "from height <H> (≈ <d>)" (spec table, #1).
7. The re-measure bullet sits after the gate bullet, not directly after the renumber: its control is
   the gate's step 2 log.

## Runs (scratch clone of `a0866aa3`, own target dirs under `/scratch/cache/w14s2-plan-fold-r2/`)
- **Step 0 as printed** on a fresh clone with the fold commit as `origin/plan/w14-stage2`: merge-tree
  lists 7 files; 7 conflicts; resolved by the printed rule (scripted literally), 0 unmerged; multiset
  check empty; FOLLOWUPS check one line; N = 62; renumber 26 / 1 / 4 (E61 left 13 / 1 / 2); trace
  quote check rc 0 (200 pieces, 0 new, 0 stale); runs check rc 0 (0 new, 0 stale); commit; spec diff
  against the plan branch is master's 499 / 27 plus 26 / 26 renumbered; md-codec rev `6cf6599a`.
  `crates/` tree equal to the probe tree's.
- **Gate on that merged tree, fresh target dir: RESULT OWED, rc 3, nothing failed.** PASS 2 (4361
  passed, 34 skipped); OWED 3 (265 rows: 185 PASS, 80 MISSING); OWED 10 (17 lines, 11 entries); SKIP
  16; PASS 1, 4-9, 11-15 (11: 393 entries; 12: 178/178 quotes, table 182 = 182; 14 at toolkit
  `ef99021a`; 15 regtest 31/31 on Core 31.1). Exactly what step 0 states.
- **Probes** d, b2, k, t2, c2, p, each in a detached worktree of that merge with its own target dir,
  against a control nextest of the same tree (4361 passed, 0 failed): item 5 above. (They ran on the
  scratch merge of `7e788050`, before the fold; the fold changes no `crates/` file.)
- **`scripts/plan-gate-w14-stage2.sh` on the plan branch** at the fold tree (run at its pre-amend
  commit `97cab49b`, tree `ff9cbaee`, same as `dadfbb15`'s), fresh target dir: RESULT OWED, rc 3,
  nothing failed. PASS 2 (4336 passed); OWED 3 (185 PASS, 80 MISSING); OWED 10 (17, 11); PASS 11, 12,
  13, 14 (toolkit `eddc20f7`), 15 (31/31), 16 (P3: only the jf4 test beyond the control); PASS 1, 4-9.
- `python3 -I scripts/trace-quote-check.py` rc 0 (200 pieces: 0 new, 200 allowlisted, 0 stale);
  `trace-runs-check.py` rc 0 (0 new, 0 stale), on the plan branch.
- **Recount by script** (before `7e788050` / after): gate rows 265 / 265 (unique 265), tests table
  182 / 182 (per step 106 / 16 / 42 / 30 / 7 / 9 / 0 / 1), coverage 393 / 393, `«…»` quotes 178 / 178,
  steps 11 / 11; the TSV and the gate script are byte-unchanged.

## For the coordinator (not folded)
- The toolkit's `origin/master` is now `ef99021a` (batch 3's manual PR #119); step 9's hit table
  ("Hits at `eddc20f7`, line numbers there") and step 0's "`eddc20f7` at this plan's head" were not
  re-measured (outside the three Importants; step 0 already says "or batch 3's manual merge").
- S2's ungraded design concern (no stated way to add a leg to a TRACE row's test, so gaps on TRACE
  rows can only be closed by plan rows or plan-binding legs) is not filed; S1's is met by I-2's
  standing re-measure bullet.
- The fold commit's gate figures were produced before the message amend (same tree); scratch clones,
  worktrees and target dirs were removed.
