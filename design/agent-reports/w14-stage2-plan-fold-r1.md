plan fold r1: 4 distinct I folded, E1-E15 applied, 17 M/N deferred; 0 STOPs. Fold commit `93d5c3d9`.

# W-14 stage 2 slim plan, fold r1 (author record)

Author: Opus 5.5 (xhigh), brief `coordinator/briefs/w14-stage2-plan-fold-r1.md`. Worktree
`/scratch/code/shibboleth/mr-plan-w14-stage2`, branch `plan/w14-stage2`, base `e654d067` (the r1 persist commit).
Inputs: RULES.md, the repo CLAUDE.md, review r1 `w14-stage2-plan-r1-s1.md` (0C/2I/6M/2N) and `-s2.md`
(0C/3I/6M/3N), and the architect's binding `architect-2026-10-29-w14s2-plan-md.md` (MD-P1 (a), MD-P2 (a), E1-E15).
Scratch (all removed): `/scratch/cache/w14s2-plan-fold-r1/`, each tree with its own target dir.

## What the fold changed
- **E1-E15**, applied in order. A script asserted each of 34 anchors occurs exactly once (whitespace
  collapsed). A second script checked 22 E-text spans, taken from the architect's report, against the files:
  all were found. The new plan rows are `w14s2_role_multi_duplicate_cosigner_token` (step 2, P) and
  `w14s2_wloud_wregrow_mixed_order` (step 4, P, "printed", with RGM's two legs).
- **S1 I-1 = S2 I-1** (S1's fix text). §4 now has the gate exit 3 after GREENs 1-3 and exit 1 after GREENs 4-8,
  with step 14 the only FAIL. Steps 9 and 10 set `TOOLKIT_LINT_REV` and exit 0.
- **S1 I-2**: `w14s2_delta_default`'s RED is now stdout's second line, plus QGF refused for having no preset `gift`.
- **S2 I-2**: a new step 6 plan row, `w14s2_gift_later_no_plate_check_runs` (O, "printed", RED 6), using S2's text.
  It also gets a gate row, an entry in RED 6's list, coverage line 159 (now mapped to both rows) and D3.
- **S2 I-3**: step 10 now diffs the runs allowlist from step 0's merge commit.
- **M/N** (17: S1 M-1..M-6, N-1, N-2; S2 M-1..M-6, N-1..N-3): filed with titles quoted. They go in the new
  FOLLOWUPS entry `w14-stage2-plan-r1-deferred-minors` (`deferred-minor`, owning phase W-14 stage 2 build) and
  the §3 "not this build" row. Every quoted title was asserted to occur verbatim in its report.
- `scripts/plan-gate-w14-stage2.sh` is unchanged. The gate reads its row list from the plan, which gains 3 rows.

## Where the fold departs from a text's letter (no STOP; each is forced, not chosen)
1. **S1 I-1, measured.** S1's text says `toolkit-lint.log` "holds exactly two FAIL lines". Measured,
   `grep -c FAIL` gives 3, because the lint closes with "[lint] FAILED". The plan therefore says "two lines
   beginning "[lint] FAIL: " … (then its last line "[lint] FAILED")". The FAIL texts are unchanged.
2. **S2 I-2 on top of E1, E10 and E12.** S2's D3 anchor ("None is about a printed command") no longer exists
   after E1. Its "78 (69 TRACE, 9 plan)" predates E12. The two edits compose:
   - D3 and §9 (E1's and E10's texts) name both printed plan rows.
   - A script recount gives 80 rows (69 TRACE, 11 plan), with D3 "eleven, … five of them deferred minors' own
     fix rows". S2's row is an Important's fix, so it does not count among the five.
3. **E3.** Dropping "and" left the list without a comma, so a comma was restored after
   `w14s2_gift_spends_today_seat_map_tail`.

Not taken:
- S1 I-1's optional gate-side OWED-not-FAIL. It would contradict the §4 text the same fix writes.
- S2 I-1's "Each GREEN message names that FAIL". D6 already puts the gate's summary line, which names step 14's
  FAIL, in each GREEN message.
- S1 I-2's optional extra mutant.

## Recount (by script)
- 80 new rows (69 TRACE above *Typed results*, 11 plan). Per step: 6/13/7/12/20/8/11/3.
- Each step's RED list equals its §5 rows and its gate rows.
- The gate's row list has 265 rows: 80 new, 182 changes, 3 control.
- Coverage map: 393 entries (276 row, 21 covered by, 62 step, 34 not this plan's).

## Measured (pasted runs; `mr 0.1.0-dev (7867e406)`, crates/ = `dd7cf5c7`)
- **I-1, simulated GREEN 4.** A scratch tree adds only the bare `--accept-creator-cannot-spend` to `create` and
  `upgrade`, built in its own target.
  - `GATE_STEPS=14`: rc 1, "FAIL 14 toolkit manual lint: lint.sh exit 1: [lint] FAIL: flag
    --accept-creator-cannot-spend for `mr create` is not documented in its section of 45-mr.md".
  - `grep -c '\[lint\] FAIL:'` gives 2 (create, upgrade); `grep -c FAIL` gives 3; the last line is "[lint] FAILED".
  - The same tree with `TOOLKIT_REPO` set to a scratch toolkit clone and `TOOLKIT_LINT_REV` set to a stand-in
    commit (on `eddc20f7`) that documents the flag in both sections: "PASS 14 toolkit manual lint of the mr
    chapter at b046e3dd (TOOLKIT_LINT_REV)", rc 0.
- **I-2 (S1).**
  - QOH exits 0, and its stdout line 2 is today's privacy note ("…`after(1260000)` plus a multiple of 65,536
    (and heir 1's `older(65535)`)…").
  - QOH gives set id 12e077a8f40017f9; with `--delta-blocks 52560` it gives 991a8997f190336a (GREEN 1's value).
  - QGF's command exits 1 with "mr: `--template-preset`: the presets are owner-heir, …", because `template_text`
    (create.rs L1690) runs before `parse_role` (L1830).
- **I-2 (S2).**
  - QSGF-like (typed `gift-solo` template, `--delta-blocks 52560`): 5842e27a293e9313 / 941f11a60e10e61c.
  - QSGA-like (TRACE's measuring roles `alice=creator:A`, `erin=cosigner:H`, `zed=helper`):
    73254c2c98416e7d / 13a25e332d97cec6.
  - AT4's chain-card form is `--card <QSGF>`.
  - `mr verify <QSGA> --network regtest --set-id 73254c2c98416e7d --seeds "<A>,<H>" --card <QSGF>` exits 0, last
    line "verify: passed". With one pair of quotes each, the same. With a bare `--keys`, exit 2.
  - RED form: `heir_check_lines` (chainrun.rs L2413) reads `Role::Heir` only, and `heir_plate_check_chain`
    (error.rs L756) always prints `--keys "<N>_BAG_MK1_PLATE_1" "<N>_BAG_MK1_PLATE_2"` and its gloss.
- **I-3 (S2).** In a scratch clone, this branch was merged at step 0 into batch 3's head (7 one-block
  conflicts, rerere off), then one simulated RED dropped an owed line.
  - `git diff 577767ba HEAD -- scripts/trace-runs-allowlist.txt | grep '^+\['` prints 12 lines, 11 of them
    `b3_…` "runs nothing printed".
  - `git diff <merge> HEAD …` prints nothing.
- **Trace checks.**
  - `python3 -I scripts/trace-quote-check.py`: exit 0, "200 pieces: 0 new, 200 allowlisted; 0 stale allowlist
    entries; 0 unparsed".
  - `trace-runs-check.py`: exit 0, "631 misses: 0 new, 631 allowlisted; 0 stale allowlist entries; … 0 stale rows
    entries; … 0 not listed; 0 unparsed".

## The gate (once, fresh `CARGO_TARGET_DIR=/scratch/cache/w14s2-plan-fold-r1/gate-target`, the fold's tree)
```
PASS   2  Summary [  98.608s] 4336 tests run: 4336 passed, 34 skipped
OWED   3  265 rows: 185 PASS at their counts; 80 MISSING (exactly the 80 new rows)
OWED  10  17 owed "test not found: w14s2_" lines; 11 of spec PR 119's 11 quote-allowlist entries
PASS  11  coverage map: 393 entries: 276 row, 21 covered by, 62 step, 34 not this plan's
PASS  12  plan: 69 TRACE W14S2 rows, all in the gate's 265 rows; 178 «…» quotes, 178 found; tests table 182 = §11.2's 182 in 53 files
PASS  14  toolkit manual lint of the mr chapter at eddc20f7
PASS  15  regtest (Bitcoin Core v31.1.0): 31 tests run: 31 passed, 0 skipped
PASS  16  P3: 4336 tests run: 4335 passed, 1 failed; beyond the control: only the jf4 test (§11.2's list unchanged)
PASS 1, 4-9, 13
RESULT: OWED (2 steps owe build work; nothing failed); exit 3
```

## For the next review
Re-grade: the deferred minors whose text this fold touched. These are r1 S2 N-1 (step 10's count sentence, now
"80 … 11 plan") and S1 N-2 (D3, whose printed-row sentence changed). The re-grade checks whether either is
now C or I.
