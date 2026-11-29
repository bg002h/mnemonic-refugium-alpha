r1 s1: 0C/2I/6M/2N

# W-14 stage 2 slim plan, review r1, slice S1

Reviewer: Opus (xhigh), brief `coordinator/briefs/w14-stage2-plan-r1.md`, slice S1 (plan §1-§3, steps 0-5,
their §5 rows and §6 entries, §10 the gate). Worktree `/scratch/code/shibboleth/mr-plan-w14-stage2` at
`577767ba`, read-only. Scratch `/scratch/cache/w14s2-plan-r1-s1/` (removed). No C anywhere found.

## What I ran (machine checks, not re-derived by hand)

- **Step 0 as printed**, in a scratch clone: `git merge-tree --write-tree` of `origin/plan/w14-stage2` against
  `8b05791f` (8 conflicted files, as the plan says) and against batch 3's current head `a63afa10` (7: the
  quote allowlist no longer conflicts). Real `git merge --no-ff`: each conflict one block; resolved
  master's block then this branch's. Renumber: lines that `git diff a63afa10 HEAD` adds holding "E61":
  26 / 1 / 4 (spec / errata / FOLLOWUPS), master's own E61 counts 13 / 1 / 2 unchanged after a scripted
  replace with E62. Then `trace-quote-check.py` and `trace-runs-check.py` exit 0, and gate steps 9-12
  PASS, 10 OWED (17 + 11). Step 0 runs as printed.
- **D8's 11 re-quotes**: applied all 11 new Quote cells to TRACE and dropped the 11 allowlist entries:
  `trace-quote-check.py` exit 0, 200 → 189 pieces, 0 new. The re-quotes hold (including
  `m13a_create_flag_role`'s, which the plan writes in "…", so gate step 12 never checks it).
- **§11.2's list on the merged base**: stage2probe.py's probes apply cleanly on the trial merge
  (`a63afa10` + plan). Full suite once per probe, own target each: control 3 failures (batch 3's own
  RED rows `b3_rerun_tip_create_runs`, `b3_rerun_tip_create_text`, and
  `jf6_m_ab_n1_create_names_both_remedies_when_the_network_is_in_doubt`). Beyond the control: d 23, b2 94,
  k 42, t2 22, c2 24, p 4. Each set equals its tag's entries in plan §6 exactly, except as the spec says
  (t2's six MD-2 needles; b2 lacks only `jf2_30_pre_genesis_height_one_undated`, see M-1). No batch-3
  test is affected at `a63afa10`.
- **Toolkit lint against a build with the new flag**: `lint.sh` of the pinned chapter (`eddc20f7`), run as
  gate step 14 runs it, with an `MR_BIN` wrapper whose `create --help` and `upgrade --help` add
  `--accept-creator-cannot-spend`: exit 1, "[lint] FAIL: flag --accept-creator-cannot-spend for `mr create`
  is not documented in its section of 45-mr.md", the same for `mr upgrade` (unwrapped binary: exit 0).
- **Plan-row and RED values, measured with `mr 0.1.0-dev (7867e406)` (code `dd7cf5c7`'s)**:
  QOH `--delta-blocks 52560` set id 991a8997f190336a; QOH at today's default 12e077a8f40017f9; QOH with
  `bob=cosigner:A,H` (today's reading of an executor with letters) exit 0, set id 991a8997f190336a, and
  with `bob=heir:A,H` the every-seat refusal (`w14s2_executor_no_heir_checks` holds); QOH plus `--hot-child
  A:24 --first-hot-child A` plus `dave=helper`: dave's note is exactly `w14s2_executor_hot_child_note`'s
  text; QT set id 2122fba3374957bd, time lock 1,900,000,000 = 2030-03-17 at E 0
  (`w14s2_refuges_block_time_lock` holds); every band in §5's steps 1-5 recomputed by §6's formula
  (2027-04-20/05-08, 2031-12-30/2032-07-16, 2032-12-11/2033-08-03, 2060-01-17/2063-07-18, fj1 tip
  2034-11-27/2035-05-26, signet 2043-06-05/2045-10-27), and Δ bands 347…383, 108…119.
- **Counts**: §6 per step 106/16/42/30/7/9/0/1, each test's Steps column equal to its gate-row Steps.
- Sampled coverage lines 7-271 and 283-393 of my slice (well over 40) against the spec text and the row
  each names. The cited helpers (`s1_*`, `md_encode_in_process`, `sweep_00`, `Tip`) exist on both the plan
  and batch 3 heads. `433ad0f9` is on `build/batch-3`. The bookkeeping commit `f15d02c1` carries each
  "new" block of the freeze report and the r3 MD-1 edit once (scripted check; S2 owns the detail).

## Important

### I-1 [plan] Gate step 14 FAILs from GREEN 4 on, against what §4 and step 10 say the gate exits

**Where.** §4's preamble: "The gate exits 3 … after GREENs 1 to 7, and 0 after GREEN 8, after step 9's run
and after step 10". Step 10: "The gate exits 0 (§10)". §10 step 14.

**Failure.** GREEN 4 adds `--accept-creator-cannot-spend` to `mr create` and `mr upgrade`. Gate step 14 lints
the chapter pinned in `ci/toolkit-manual.rev` (`eddc20f7`, or batch 3's manual merge), which documents no
such flag. The lint's forward check fails every help flag missing from its verb's section (measured
above). So after GREENs 4 to 7 the gate exits 1, not 3. After GREEN 8 and at step 10 it also exits 1,
not 0: step 10 does not set `TOOLKIT_LINT_REV`, and the pin moves only at the landing (§12). The builder
compares the exit with §4 and stops at GREEN 4 (§11: "A measured output differs from … this plan"). That
stop repeats at every later GREEN and at the phase-close commit. This is a builder stop the plan can
prevent. (CI's `manual-mr` job is red on the build PR by design, §11.2 *Landing*. The gate's step is
the same check, and the plan never says it is red.)

**Fix text** (§4 preamble, replace from "The gate exits 3" to "once crates/ moves)."):
"The gate exits 3 ("only owed items outstanding") after GREENs 1 to 3. From GREEN 4, which adds
`--accept-creator-cannot-spend` to `mr create` and `mr upgrade`, step 14 FAILs against the pinned chapter
by design until step 9 (as CI's `manual-mr` job is red on the build PR until the landing, §11.2
*Landing*). After GREENs 4 to 8 the gate exits 1 with step 14 its only FAIL. That step's log
`toolkit-lint.log` then holds exactly two FAIL lines, "flag --accept-creator-cannot-spend for `mr create`
is not documented in its section of 45-mr.md" and the same for `mr upgrade`; any other FAIL is a stop.
Every other step reads as before: 3 OWED and 10 OWED after GREENs 4 to 7, nothing OWED after GREEN 8.
Step 9's run and step 10's run set `TOOLKIT_LINT_REV=<toolkit branch head>` and exit 0. Gate steps 3 and
10 are the only OWED steps; step 16 is SKIP once crates/ moves."
Step 10: "The gate, run with `TOOLKIT_LINT_REV=<toolkit branch head>` (step 9), exits 0 (§10)."
Optional, gate side: when `TOOLKIT_LINT_REV` is unset, record step 14 as OWED, not FAIL, if every lint FAIL
line is that "not documented" text for a flag the plan lists as new (here only
`--accept-creator-cannot-spend`). The §4 exits then hold as written, 3 after GREENs 1 to 8.

### I-2 [plan] `w14s2_delta_default`'s RED state is stale at RED 5

**Where.** §5, step 5, `w14s2_delta_default`: "RED: set id 12e077a8f40017f9 (measured: QOH's command today,
Δ 65,536)".

**Failure.** The row is a step-5 row. By RED 5, GREEN 1 has already made 52,560 the preset default. QOH
then makes 991a8997f190336a: the set id, "delta: 52,560 blocks", the Δ band line, the absent
suggestion line, the `--delta-blocks 65536` suggestion leg and the re-mint item's `--delta-blocks 52560`
all PASS at RED 5. The row fails only on stdout's second line, which is still today's privacy note
(PRESET_PRIVACY is GREEN 5's), and on QGF's leg (no preset `gift` until GREEN 5). The builder pastes a
failing line that is not the plan's. §11 says: "one of §5's rows fails at its RED for another reason
than the one given" is a stop. The 12e077a8f40017f9 value is the pre-step-1 state, measured above.

**Fix text** (replace that RED sentence): "RED (Δ, its band, the suggestion line and the re-mint item
are GREEN 1's, so those legs pass): stdout's second line is today's privacy note «plus a multiple of
65,536 (and heir 1's `older(65535)`)» and QGF's command is refused (no preset `gift`)." Optionally add a
step-5 mutant to this row: PRESET_PRIVACY without its gift clause (", a gift preset's executor lock
`after(1312560)` plus the same" left out), which the row's exact second line catches.

## Minor

- **M-1 [plan] A test that changes but cannot fail at its RED.** §4 says every step's tests that change
  "fail" at the RED. `jf2_30_pre_genesis_height_one_undated` (b, step 1) changes only by gaining an
  absence assertion of the band form, so it passes at RED 1 and at GREEN 1. Fold r1 found it by grep
  because no probe can make it fail, and b2 on the merged tree confirms it. A builder may read the pass
  as a §11 stop. Fix (§4, after "which fail"): "but `jf2_30_pre_genesis_height_one_undated`, whose only
  change adds an absence assertion: it passes at RED 1 and GREEN 1". Likelihood: fails closed (a stop),
  no wrong output.
- **M-2 [plan] The gate does not know the current step.** Step 3 reports a row MISSING at or after its
  own step as OWED, like a later step's row. Only the final exit 0 (GREEN 8 and step 10) and the hand-run
  mutant's empty match catch a misnamed or unwritten row. Fix: a `GATE_STEP=<n>` env. Rows whose Step
  column is ≤ n FAIL when MISSING, and rows > n stay OWED. The table already carries Step. (D3's plan
  rows are not checked into TRACE either; step 12 could also check that every "new" gate row is in TRACE's
  section once n ≥ its step.)
- **M-3 [plan] §3 does not pre-answer every *Deferred items* entry**, though coverage line 346 says it does
  ("this plan's §3 pre-answers each"). Missing:
  - `w14-stage2-pre1013-rows-1-2-4` (FOLLOWUPS status `open`; §11.2 decides rows 1, 2 and 4 by
    `w14s2_closing_checklist_new_roles`, `w14s2_move_step2_executor_runs` and
    `w14s2_at4_bare_creator_runs`). No step closes its FOLLOWUPS line.
  - `w14-stage1-spec-r1-deferred-minors` N1 and N2, and `w14-stage1-spec-r4-deferred-minors` S3 M1, N1,
    N3 and N4 (item 11: nothing to build).
  - `w14-s2-helper-gui-label` (the GUI spec).
  - `api-stub-check-cli-stub-duplicates` (done in spec PR 119).
  Also, r2 S3 N-3 (`corpus_m3::PRESETS` stays six) is filed under "(typed-results PR)", but its owner is
  this build. "Not this build" is still the right disposition: the corpus must not change at step 5.
  Fix: add the four as §3 rows, and add to step 10's FOLLOWUPS bullet: "`w14-stage2-pre1013-rows-1-2-4`
  closed with its three rows' GREEN shas".
- **M-4 [plan/spec] Step obligations in steps 2-5 that print a command no row runs.**
  - Coverage line 99: a bare creator's seat-check step on a later card. It is reached by QSGA:
    `mr verify MR1_CARD --network regtest --keys "KEY_1" "KEY_2" <chain cards>`.
  - Lines 27 and 28: AT53's seed form, and the per-holder passphrase clause, at an open or sealed gift kit.
  Text-only obligations with no test: sites 4, 11 and 14 of the band table (a wrong build leaving them
  in the 9-minute form passes the gate), and lines 31, 115, 124, 128, 130, 133, 137, 180 and 251.
  Graded Minor by the likelihood test:
  - The later-card form differs from the pinned first-card form (`w14s2_closing_first_line_bare_creator_runs`)
    only by the `{chain_cards}` tail. That tail is code the step does not touch (`app/create.rs` L4725).
  - A gift kit read as a helper by AT53 falls back to the seedless form, which fails closed ("verify:
    passed, but … only filled").
  - Each needs a wrong build plus an open gift with a newer card, or a passphrase seed.
  Cheapest fix: one plan row at step 5. Take QSGA's seat-check step for the bare creator, filled
  (MR1_CARD QSGA's strings, K0 and K1, `<chain cards>` QSGF's strings). It exits 0 and its last line
  begins "verify: passed, but".
- **M-5 [plan] Golden 1 and golden 3 do not name `fj3_base/kits.json`'s hashes.**
  `fj3_kit_outputs_gain_only_j3_lines` (b, k, t2) changes at steps 1, 3 and 6, and reads those hashes.
  D5's first bullet defines "the fold J bases" as fj1/fj2 only, and only golden 6 lists the fj3 hashes.
  Read literally, GREEN 1 and GREEN 3 leave that test red (a stop). Fix: golden 1 and golden 3 each add
  "and `fj3_base/kits.json`'s hashes (D5's put-back check)".
- **M-6 [plan] Step 0 does not re-measure §11.2's list on the merged base.** §11.2's list was measured at
  `dd7cf5c7`. Batch 3's final tests are not in it, and gate step 12 pins §6 to that list, so a batch-3
  test that a stage-2 tag changes becomes a mid-build stop. Measured at `a63afa10` (batch 3 at RED 6a):
  none. Batch 3 still has steps to land, and the probes apply cleanly on the merged tree. Fix (step 0,
  after the renumber): "run P1's probes (`design/w14-tools/stage2probe.py` d, b2, k, t2, c2, p, each on
  its own clone of HEAD with its own target, beside an unpatched control). Any failure beyond the control
  that is not that tag's §6 entry is a stop before RED 1."

## Nit

- **N-1 [plan] rerere.** This machine has `rerere.enabled` and `rerere.autoupdate` set globally, and the
  shared `.git/rr-cache` holds 38 entries (preimages from the author's 04:29 trial). Step 0's merge can
  replay a recorded resolution and stage it, which hides a conflict the plan counts. Fix: `git -c
  rerere.enabled=false merge --no-ff origin/plan/w14-stage2`.
- **N-2 [plan] D3's TRACE fields.** D3 says the plan rows take "Kind and Gate as §5 gives them", but §5
  gives no Gate value (empty, as TRACE's other stage-2 rows have?). Their Line cells are the spec line "at
  `f15d02c1`" in §5. After step 0's merge, batch 3's spec hunks shift every cited line. Say which commit's
  line numbers the Line cell carries.

## Settled points reviewed as written

- MD-P1 and MD-P2 (§11): the text reads clearly. MD-P2's "Y plus a second `--role bob=cosigner:G`"
  reaches the duplicate refusal.
- §3 otherwise covers every open r1, r2, r3, scoped-review, stage 1 build r1, design r1 and stage 1 plan
  r2/r3 item. I found none that leaves a product point to the builder in steps 0-5.
