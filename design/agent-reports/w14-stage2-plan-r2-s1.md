r2 s1: 0C/3I/2M/1N

# W-14 stage 2 slim plan, review r2, slice S1

Reviewer: Opus (xhigh), brief `coordinator/briefs/w14-stage2-plan-r2.md` (`9788143a`), slice S1 (plan §1-§3, steps 0-5, their §5 rows and §6 entries, §10 the gate). Plan worktree `/scratch/code/shibboleth/mr-plan-w14-stage2` at `75dbe3ec`, read-only. Scratch `/scratch/cache/w14s2-plan-r2-s1/`: its own clone and target dirs, removed after. No C anywhere.

## What I ran (machine checks)

- **Step 0 as printed, against batch 3's final head.** A scratch clone with `origin/master` set to `origin/build/batch-3` `1450a152` ("mr-batch-3 build final report"; it contains `dd7cf5c7`).
  - `git merge-tree --write-tree`: 7 conflicted files (FOLLOWUPS, ERRATA, spec, TRACE, WORDING_REVIEW, runs allowlist, runs rows). The quote allowlist merges clean. Each conflict is one block.
  - `git merge-file --diff3` on each file: six conflicts hold 0 merge-base lines (pure appends). `design/FOLLOWUPS.md` holds 4 (I-1).
  - Renumber, on a committed and correctly resolved merge: N = 62. Lines that `git diff origin/master <merge>` adds and that hold "E61": 26 / 1 / 4. Master's own E61 counts: 13 / 1 / 2, unchanged. No tracked file outside agent-reports and vendor names the stage's E61 (TRACE, WORDING_REVIEW and API spec: 0). After the renumber, `trace-quote-check.py` exits 0 (200 pieces, 0 new) and `trace-runs-check.py` exits 0. md-codec rev is `6cf6599a…`, as the plan says.
- **The gate, once, on that step-0 tree** (fresh `CARGO_TARGET_DIR`): exit 3. PASS 1, 2 (4361/4361), 4-9, 11-15 (regtest 31/31 on Core 31.1). OWED 3 (265 rows: 185 PASS, 80 MISSING). OWED 10 (17 owed lines, 11 quote entries). SKIP 16. This is exactly the result step 0 states.
- **D8's 11 re-quotes and D3's 11 plan rows, on the merged and renumbered spec.**
  - I applied §4's 11 Quote cells and dropped the 11 allowlist entries: `trace-quote-check.py` goes from 200 to 189 pieces, 0 new.
  - I inserted the 11 plan rows after `w14s2_root_letters_none_reason_first` with §5's Quote cells: 0 new quote misses. `trace-runs-check.py`: 0 new, 0 not listed (Rule cells stubbed).
- **§11.2's list re-measured on the merged tree.** `design/w14-tools/stage2probe.py` probes d, b2, k, t2, c2 and p, each on its own worktree of the step-0 tree. The control is the gate's step-2 run, which had 0 failures. Results are in I-2.
- **A W-REGROW reach probe ("cR", mine).** I took stage2probe's c3 code and inverted its test: it refuses a shape the creator holds no seat of when a slot-0 path of its first receivable epoch has every key in S(creator). Purpose: find existing tests whose runs reach W-REGROW. GREEN 4 changes their stderr and the creator's kit notes, and no probe of §11.2's list marks that.
  - Result: 0 failures, 4361/4361. No existing test's `create` run reaches a W-REGROW refuge, so GREEN 4's W-REGROW line and its kit-notes copy change no recorded output outside §6.
- **Values.** I recomputed every band and Δ band in §5 steps 1-5 from §6's formula (python), and all match §5:
  - Bands: 2027-04-20/05-08, 2031-12-30/2032-07-16, 2032-12-11/2033-08-03, 2060-01-17/2063-07-18, fj1 tip 2034-11-27/2035-05-26, signet 2043-06-05/2045-10-27.
  - 9-minute dates: 2027-04-10, 2031-09-21, 2034-08-28.
  - Δ: 346.75 → 347 and 383.25 → 383; 108.09 → 108 and 119.47 → 119; 16,384 blocks at 540 s is 102.4 days.
  - Measured: the min-delta refusal prints both "…; suggested: 65,536 blocks (or 39,321,600 s)" and the separate line "the suggested delta is …", so §4 P's sentence and coverage line 8 hold.
- **Counts.**
  - §6 per step: 106/16/42/30/7/9/0/1. Each test's Steps column equals its gate-row Steps.
  - New rows per step: 6/13/7/12/20/8/11/3.
  - The 17 owed lines, by step: 1 at step 2, 4 at step 4, 8 at step 5, 2 at step 6, 2 at step 8. So step 10 is OWED through GREEN 7 and PASS from GREEN 8, as §4 says.
- **Coverage.** I sampled coverage lines 2-60, 104-150, 191-210, 238-260, 283-284 and 320-345 (over 100 lines) against the spec and the row each names. A script over every sentence `git diff dd7cf5c7 f15d02c1` adds outside §11.2 found no unmapped normative sentence in my slice (19 hits, all provenance or moved text). The cited helpers (`s1_*`, `md_encode_in_process`, `fxkey`, `fx_stdin`, `rn`, `ra`) exist on the merge.

## Gate simulation, step boundary by step boundary

| Boundary | Plan says | Gate gives |
|---|---|---|
| Step 0 | exit 3; 3 OWED (80 MISSING), 10 OWED (17, 11), 16 SKIP | Measured: the same, once FOLLOWUPS is resolved right (I-1) and the renumber reads the merge (I-3) |
| RED n | The step's rows and §6 tests fail (exit implied 1) | Exit 1 (steps 2 and 3; from RED 5, also step 14). §6 tests whose new value lives only in a golden file pass at RED n (M-1) |
| GREEN 1 | Exit 3 | **Exit 1**: step 2 FAILs `b3_items::b3_rerun_tip_export_runs` (I-2) |
| GREEN 2, 3 | Exit 3 | Exit 3, once I-2 is fixed |
| GREEN 4-7 | Exit 1, step 14 the only FAIL (two "[lint] FAIL: " lines); 3 and 10 OWED | As stated. The lint checks flags only, and only `--accept-creator-cannot-spend` is new (fold r1's measurement). cR shows no existing W-REGROW run. |
| GREEN 8 | Exit 1, step 14 the only FAIL; nothing OWED | As stated (RED 8 drops the last two owed lines) |
| Step 9, step 10 | `TOOLKIT_LINT_REV` set, exit 0 | As stated |

## Important

### I-1 [plan] Step 0's FOLLOWUPS conflict is not "both sides appended at one place": the printed resolution corrupts batch 3's entries, or the builder stops

**Where.** Step 0, second bullet: "each in one block where both sides appended at one place … each conflict resolved by keeping master's block and then this branch's, each byte-unchanged … a conflict of any other shape … is a stop".

**Failure (measured; happens on every run).**
- Batch 3 rewrote the last lines of `mr-batch-3-extra-plate-value-later-card` (commit `52aea211`, already in `8b05791f`). So the FOLLOWUPS conflict holds 4 merge-base lines (`git merge-file --diff3`); the other six conflicts hold 0.
- This machine uses git's default conflict style (no `merge.conflictStyle` set). In that style, this branch's side of the block opens with those four base lines:
  - "- **Grade:** ungraded (likely Important, per the architect)."
  - "- **Owning phase:** mr-batch-3."
  - "- **Status:** `open`"
  - "- **Tier:** `v0.1-blocker` (if graded Important)"
- Git also moves two lines below the block as common to both sides: "- **Status:** `deferred-minor`" and "- **Tier:** `v0.1-nice-to-have`". They close master's last entry and also this branch's last entry.
- Resolved as printed, batch 3's `mr-batch-3-plan-r3-deferred-minors` entry ends with "- **Owning phase:** mr-batch-3 build." followed by the four stale lines. It loses `deferred-minor` and now reads Status `open`, "ungraded (likely Important…)" and Tier `v0.1-blocker`.
  - On my scratch merge, `grep -c 'ungraded (likely Important, per the architect)'` gives 1; origin/master gives 0.
  - No gate step reads it. `git diff origin/master` shows the stale lines as additions only (numstat 215/1, against 213/1 for the right merge).
- If the builder instead reads the block as "a conflict of another shape", the plan stops before RED 1.
- The plan's text was already wrong against `8b05791f`, whose conflict holds the base's Tier line.

**Fix text** (step 0, second bullet). Replace everything from "it conflicts in 8 files" to "is a stop." with:

"Measured against batch 3's final head (`1450a152`), it conflicts in 7 files, each in one block. Against `8b05791f` it also conflicted in `scripts/trace-quote-allowlist.txt`. The 7 files: `design/FOLLOWUPS.md`, `SPEC_ERRATA_mr_v0_1.md` (both "## E61" sections), `SPEC_refugium_mr1.md` (the two preamble pointers), `TRACE_mr_v0_1.md` (the two spec sections), `WORDING_REVIEW.md`, `scripts/trace-runs-allowlist.txt` and `trace-runs-rows.txt`.

Run `git -c rerere.enabled=false merge --no-ff origin/plan/w14-stage2` (never rebase). Resolve each conflict by keeping master's block and then this branch's, each byte-unchanged, with one exception.

The exception is `design/FOLLOWUPS.md`. There, this branch's block opens with four merge-base lines that closed `mr-batch-3-extra-plate-value-later-card` before batch 3 rewrote them: "- **Grade:** ungraded (likely Important, per the architect).", "- **Owning phase:** mr-batch-3.", "- **Status:** `open`" and "- **Tier:** `v0.1-blocker` (if graded Important)". Put in their place the two lines git moved below the conflict: "- **Status:** `deferred-minor`" and "- **Tier:** `v0.1-nice-to-have`". These close master's `mr-batch-3-plan-r3-deferred-minors`; the copy below the conflict closes this branch's last entry.

Check: `grep -c 'ungraded (likely Important, per the architect)' design/FOLLOWUPS.md` prints 0, as on origin/master. `git diff origin/master -- design/FOLLOWUPS.md` removes exactly one line, "- **Owning phase:** W-14 stage 2 spec." (this branch's own rewrite in `w14-stage1-build-r1-deferred-minors`).

A conflict of any other shape, or in any other file, is a stop."

### I-2 [plan] (r1 S1 M-6, deferred, now I) Batch 3's `b3_rerun_tip_export_runs` changes under tags d and b, is in neither §11.2's list nor §6, and fails at GREEN 1 on every run

**Where.**
- §6: gate step 12 pins it to §11.2's list, which was measured at `dd7cf5c7`.
- Step 0: it has no re-measure.
- §11: "A test outside §6's step list fails after a GREEN" is a stop.

**Failure (measured).** stage2probe.py on the step-0 tree, against a control with 0 failures:
- **d**: 24 failures. That is §6's 23 d-tagged tests plus `b3_items::b3_rerun_tip_export_runs`.
  - The failing assertion is at b3_items.rs L1500: left "ebc472716a8bd4ff", right "5a2f7f0faf61e19f".
  - Its fixture AX (b3_items.rs L1491-1503) is `Cr::preset("owner-heir")` with no `--delta-blocks`. It pins set id `5a2f7f0faf61e19f` and digest `167a17b395d5471c`.
- **b2**: 95 failures. That is the same test plus the 94 of §6's 95 b-tagged tests that a probe can see; the 95th is `jf2_30_pre_genesis_height_one_undated`, the known absence-only entry.
  - The test pins "(≈ date)" texts.
  - Its TRACE Rule cell (L7575 on the merge) pins "epochs 0 … 4 …; deadlines from height 1,260,000 (≈ 2031-08-08) to height 1,522,144 (≈ 2036-02-02)".
- **k**: 42, equal to §6's 42.
- **t2**: 22, equal to §6's t2 entries but the spec's six in-line needles.
- **c2**: 24, equal to §6's 24.
- **p**: 4, equal to §6's p entries but the three grep-found preset lists.
- So this is the only batch-3 test stage 2 changes.

Why it stops the builder:
- Batch 3 wrote this test in RED/GREEN 6c, after r1's measurement at `a63afa10`.
- At GREEN 1 the default Δ and the bands change its set id, digest, epoch range and dates. The plan gives it no new value, so §11 stops the builder, on every run.
- Batch 3's TRACE row `b3_rerun_tip_export_runs` keeps the stale values.
- Gate step 12 compares only the plan's table with §11.2's list. It cannot see this test, and it forbids adding the test to §6.

**Fix text.**
- In §6, after the table and outside the `tests-begin`/`tests-end` markers (so gate step 12 does not compare it), add:

  "**Batch 3's tests that stage 2 changes** (measured on step 0's merge of `1450a152` by stage2probe.py d, b2, k, t2, c2 and p, against the gate's step-2 run; not in §11.2's list, which was measured at `dd7cf5c7`, before batch 3): `b3_items::b3_rerun_tip_export_runs` (d, b), step 1. Fixture AX's set id, digest and export line take the values `mr` prints for AX's command with `--delta-blocks 52560`. Each deadline's date takes site 1's band form, computed as D5 says. In RED 1, batch 3's TRACE row of the same name takes the same values in its Rule cell."
- In RED 1, replace the tests-that-change sentence with: "Tests that change: §6's 106 at step 1 (every test tagged b or d) and `b3_rerun_tip_export_runs` (§6, batch 3's), with notes 1 and 5."
- In step 0, after the renumber, add: "Run stage2probe.py's d, b2, k, t2, c2 and p on the merge, each in its own worktree and target dir, against the gate's step-2 log as the control. A test failing beyond the control that is in neither §6's table nor its batch-3 list is a stop before RED 1."

### I-3 [plan] Step 0's renumber reads `git diff origin/master HEAD` while the merge is still uncommitted: as printed, every count is 0

**Where.** Step 0, third bullet: "every line that `git diff origin/master HEAD -- <file>` adds … 26, 1 and 4 lines … any other count is a stop". It is followed by one commit, "`w14-stage2: merge master; renumber …`".

**Failure.**
- The merge bullet resolves the conflicts but does not commit. The renumber bullet comes next, and one commit closes both.
- During an unconcluded merge, HEAD is the branch's start, `origin/master`. So `git diff origin/master HEAD` is empty: the counts are 0/0/0, the step's stop fires, and nothing is renumbered.
- A builder who commits the merge first escapes it, but that departs from the printed single commit. r1 and fold r1 measured the counts on a committed merge.

**Fix text** (third bullet): replace "`git diff origin/master HEAD -- <file>`" with "`git diff origin/master -- <file>` (the working tree: the merge resolved, not yet committed)". The single commit then carries both the merge and the renumber.

## Minor

- **M-1 [plan] §4 says a step's tests that change fail at its RED, but the golden-guarded ones pass there.**
  - §4 says: "every other test passes except the step's tests that change (§6), which fail".
  - D5 puts a golden-only change (fold J bases, insta snapshots, the committed corpus, fj3 hashes) into golden <n>, which is committed after the RED gate run.
  - So `m11_golden_*`, `m12_golden_*`, the three corpus tests, `fj1_first_card_outputs_gain_only_j1_lines` and the other guards pass at RED n. They fail only from golden n to GREEN n.
  - D5's "so a guard is red until its GREEN" implies this. It fails closed.
  - Fix (§4, after "which fail"): "but a test whose new value is only in a golden file of D5, which passes at the RED and fails from golden <n> until GREEN <n>".
- **M-2 [plan] Step 4 does not name which "shared helpers … gain `--accept-creator-cannot-spend`", and the widest reading adds RED-4 failures the plan does not list.**
  - By grep, the c2 runs come from `fj1_common::a2`, `ax` and `a2p`, and from per-test argument lists (`extra_addendum_args`, `a_args`, `ah_args`, `sa_args`, `create`).
  - `a2_args` also builds `fj1_add_no_other_addenda_with_addendum_refused`, which is not in §6. `a_args` builds 23 other tests and `s_` builds 58.
  - With the flag in `a2_args`, that test fails at RED 4 by clap's unknown-argument refusal and passes at GREEN 4. It fails closed, and it needs the wide choice.
  - Fix: "the flag goes where only §6's c2 tests reach it (`fj1_common::a2`, `ax`, `a2p` and the c2 tests' own argument lists; not `a_args`, `a2_args` or `s_`); a test reached by a wider choice fails at RED 4 by clap's refusal and passes at GREEN 4".

## Nit

- **N-1 [spec] (class R)** §5c *One person, several roles* and *Role grammar and refusal order*. Giving `alice=creator:A` twice is both "a duplicate creator" (first in the order) and "one name and token given twice". Read literally, the order prints "two creators, alice and alice: one role is the creator". No row reaches it, and it fails closed.

## r1 Importants: closed?

- **S1 I-1 = S2 I-1 (gate exits): closed.** §4 now gives exit 3 after GREENs 1-3 and exit 1 after GREENs 4-8, with step 14 the only FAIL; steps 9 and 10 set `TOOLKIT_LINT_REV`. This matches the simulation, except at GREEN 1 because of I-2.
- **S1 I-2 (`w14s2_delta_default`'s RED): closed.** Its RED is now stdout's second line plus QGF's refusal; the other legs pass since GREEN 1.
- **S2 I-2 and S2 I-3:** these are S2's slice. Their S1-side text (D3, §9) reads right, and both "printed" plan rows' Quote cells pass trace-quote-check on the merge.
- **Fold r1's new text in my slice** applies the architect's E1-E8, E10 and E11 faithfully: D3, §3's MD-P1 and MD-P2 cells, the RED 2 and RED 4 lists, GREEN 4's MD-P1 text, the two new plan rows, and the gate-rows lines. RGM's legs and the duplicate row's token match the architect's measured texts. I found no new defect from the fold.
- **Re-graded deferred minors** in touched text (r1 S1 N-2, D3's Gate and Line cells): still Minor.
- **Pre-answered minors (§3):** every open `deferred-minor` entry stage 2 carries is in §3. r1 S1 M-3's omissions are filed and stay Minor. None has opened since.

Design concern (ungraded): §6 is pinned to a list the spec measured before the branch this build merges in. Any later batch that lands first can strand the build the same way, so step 0's re-measure is worth keeping as a standing step.
