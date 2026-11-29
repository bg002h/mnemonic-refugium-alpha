# mr-batch-2 build plan: author's report

**Artifact:** `design/PLAN_build_batch-2.md` (7,397 lines), branch
`plan/batch-2`, base `c2a004aa` (spec PR #115, frozen). Commits: `0f9ba643`
(plan-owned edits), `41a24a22` (the plan, its parts dir, the exempt line),
this report. Plan PR #116 (draft). Authored by the lead (Opus) with five
test-section authors and one toolkit author (Opus, medium effort, the
owner's effort tiers): S1 items 1-3, S2 item 4, S3 items 5 and 11, S4
items 6, 7, 9, 10, S5 items 8 and 12, T the toolkit manual. Parts, briefs,
section reports, generators and the replay script:
`design/plan-b2-parts/`.

**Coordinator change (Brian, 2026-10-28):** the author's series is the
build. Build branch `build/batch-2`, head `3cbcef9c`, build PR #117
(draft); toolkit branch `mr-batch-2-manual` (`2f776879` on `c6563779`),
bg002h/mnemonic-toolkit PR #118 (draft). No replay 2 (skipped as told).

## Method

The lead built batch 2 for real first (local branches): the skeleton D,
then GREEN O, F, N, U, C, each text checked mechanically against the spec
(AT4, AT53, the coin texts, the procedure lines). The suite was measured
after each step: every new failure was on §12's lists or r3's I-2/I-3,
nothing else. The sections wrote their tests against that code, each row
failing on D's src and passing on C's, each with measured one-line
mutations. The lead merged the five test commits (no conflicts; the
allowlists by line arithmetic), added the count row, re-ran the whole suite
at RED and after every GREEN step (homes), wrote the bookkeeping, and
generated every edit block from the series (`gen_edits.py`; each block set
rebuilds its commit or the tool stops).

## Coverage

- Build impact (1) to (14), each mapped to its step and closing GREEN
  (plan §2, its check prints `14 True`); FOLLOWUPS `mr-batch-2-runs-owed`
  (29 items) and `mr-pre1013-sweep-importants` (12 items), each closed by
  the bookkeeping commit's hashes.
- **65 tests in plan §4.3**: the 32 B2 rows (no row added: uncovered
  inputs became legs of existing rows, D13), the 30 existing tests §12
  *Tests that change* names with the r3 additions, and the 3 spec-reading
  tests. 63 fail at RED; the two r3 I-2 tests pass there by design (D16).
  Homes: O 16, F 6, N 22, U 10, C 11. Every row names its killing
  mutations (§4.5: S1.M1-M8, S2.M1-M6, S3.M1-M7, S4.M1-M7, S5.M1-M9).
- Tests read and kept unedited, with reasons (D14): `jf5_q3r1_n6_…`, the
  two `m13b` tests, `fj1_kit_at53_runs` (re-quoted only).

## Item -> step map (plan §2; the whole-diff review's map)

(1) O. (2) O. (3) D (signature), O. (4) D (`fp_seats`), F. (5) R (test
data), N. (6) U. (7) U. (8) D (signatures, `coin_lead`), C. (9) U. (10)
D (`row_path_words`), C. (11) N. (12) O. (13) T, the toolkit PR. (14) E,
every GREEN; closes at C. Per-row mutants: plan §4.3 (Kills column) and
§4.5; per-section detail in `design/plan-b2-parts/S1-report.md` to
`S5-report.md`.

## The r3 plan-owned edits, re-measured (plan §3.4)

- **I-1** (AT4's `--seeds` clause): the printed AT4 equals §5d with the
  edit (mechanical check; `p13s_at4_text`). The PPC RED measured exactly as
  stated: `--seeds ""` exits 1, "mr: seed 1 is empty: a stray comma? remove
  it, or give the seed's words" (S2). Stands.
- **I-2** (§12 item 4): at GREEN F the only new failures are
  `fj1_add_at4_runs` and `fj1_add_hot_parent_seat_unused`; with the two
  `lacks` edits all 35 `fj1_add` tests pass. Stands.
- **I-3** (§12 items 5 and 9, Build impact (5), (9)): at GREEN N
  `fj3_kit_outputs_gain_only_j3_lines` and `fj1_kit_helper_at53_runs`
  fail, as r3 says. (a) decided as the brief asks: `kits.json`'s recorded
  hashes are test data; 28 of 43 updated, each checked by putting its AT53
  lines back to the old text, which reproduces the recorded hash (28 of 28,
  S3); no guard code changes, so Build impact (5)'s "no guard … code
  changes" holds (the spec text says so). (c): the pointer formatted from
  `SEAT_KEY_POINTER` passes; written as a literal it fails
  `fi10_pointer.rs:487` (left 3, right 2). Stands.
- The same commit adds FOLLOWUPS `mr-batch-2-spec-r3-deferred-minors`
  (M-1, M-2, M-3; r3's I's closed by that commit) and the dispositions.

## Decisions (plan §3.1)

D1 the steps O, F, N, U, C; D2 the skeleton (measured: base suite on it
alone = the base's); D3 every test at RED, the 29 owed runs lines dropped
at RED (the check reads test text), FOLLOWUPS items closed at each row's
home; D4 `kits.json`'s hashes as test data; D5 the AT53 test data by blocks,
counted by a command (`12`, `13`, `0`); D6 `fold_j_pages.in` regenerated,
SHA-256 pinned; D7 every new identifier, no API stub change; D8 item 9's
arms; D9 where item 2's clause goes; D10 two lines become four (r1 M-1);
D11 the B2 count row; D12 the toolkit; D13 seven TRACE Rule cells fixed,
measured value wins, no row added; D14 helpers and tests read and kept;
D15 `closed_heirs_holding`'s open-holder guard kept, no CLI input reaches
it; D16 the two r3 I-2 tests homed at F.

## B2-PLAN-OPEN questions

None. No section met a point where the frozen spec, with the plan-owned
edits, is silent or contradicts itself on what a holder sees or must do.

## Deferred minors (plan §3.3)

Built: r1 M-1, M-2, M-3, N-2 (X's vacuous leg dropped), N-3 (two FOLLOWUPS
lines closed by GREEN O and N); r2 N-1. Re-parked to mr-batch-3: r1 N-1,
r2 M-2, r2 N-2, r3 M-1, M-2, M-3. Unchanged: r1 M-4 (r4 M-9's entry). None
is ownerless. **Re-graded** (text this branch touches): r1 M-2 stays Minor;
`mr-fold-j1-spec-r2-deferred-minors` N-2 stays Minor (refused, exit 1);
`mr-fold-j1-spec-r4-deferred-minors` r4 M-3 stays Minor, but its text is
stale (now a warning, exit 0, the same address). **None is now Critical or
Important.**

## What the gate does NOT cover (plan §7)

Rows' strength beyond the measured mutations (known limits: the guard of
D15 has no killing mutation; the two r3 I-2 tests and `fj1_kit_at53_runs`
pass at RED by design; the (P) rows' runs are judged by their tests, not
the runs lint); `kits.json`'s "only AT53 changed" check ran on the
author's build only; the D and C blocks' two corrected doc lines were not
replayed (the build branch's gate ran them); the steps' prose; variables
in step 9 (not run); CI's macOS and Windows jobs; another base, toolkit or
pinned CLI set; the landing; the cli half of `api-stub-check.sh`
(pre-existing, the same 46/15 at the base); printed text the toolkit's
lint does not compare (checked by T's own scripts).

## Gate and replay

- **Build gate on the plan** (lead): every block set applies in order and
  rebuilds the corrected series' GREEN tree exactly (empty diff); build,
  fmt, clippy (1.85.0), rustdoc at the build head; both TRACE checks 0 new
  / 0 stale (`189 pieces … 0 new`, `614 misses: 0 new`); `ci/code-docs-check.sh`
  ok; `scripts/test_plan_edits.py` OK; the §2 check `14 True`.
- **Replay 1** (`design/plan-b2-parts/replay_plan.py`, each block in a
  fresh bash under `set -u`): `replay: 26 blocks run, 0 failed`. Base
  `4304 tests run: 4301 passed, 3 failed, 34 skipped` (the 3); RED `4336
  tests run: 4273 passed, 63 failed, 34 skipped`, `table rows: 65 failing:
  63`, the two named; O, F, N, U, C each `step-ok` (later rows 47, 43, 21,
  11, 0); GREEN `4336 passed`; step 7's gate green but rustdoc; step 8's
  toolkit checks green but the pages check. Both found defects are fixed in
  the plan since: (1) `rustdoc exit 101` (`row_path_words`' doc linked two
  private functions; the D and C blocks now write them unlinked); (2) the
  pages check counted the seat-key page (prose before its copy) as
  differing; it now compares that page's first text block: `pages: 27
  checked, 0 differ` (measured on the replayed chapter).
- **Replay worktree kept**: `/scratch/cache/batch2-plan/wt1` (base
  `07852c54`, the draft plan; replay head `f4ee1c94`), target
  `/scratch/cache/batch2-plan-target`, toolkit
  `/scratch/cache/batch2-plan/tk1` (head `7ff6fbf6`, same tree as
  `2f776879`); log `/scratch/cache/batch2-plan/replay1.log`.

## The build branch (coordinator change)

- `build/batch-2` = `0f9ba643` + RED `4fed9fe5` + GREEN O `0ea5238f`, F
  `fb5f5fe7`, N `98099eaa`, U `10a32fac`, C `484ad878` + close `3cbcef9c`
  (bookkeeping with this branch's own hashes, the re-pins paragraph, Z with
  toolkit PR 118). It is not literally `lead2/b2`: `lead2/b2` fails CI's
  rustdoc job (replay 1's finding), so the branch is the corrected series
  (`lead3/b2`, the same tree but the two doc lines) in the plan's commit
  shape, each message with the attribution lines. It does not hold the plan
  commit `41a24a22` (plan PR #116); the landing merge must carry it.
- **Its gate** (plan step 7.2 on `3cbcef9c`'s tree): every exit 0 (nextest,
  doc, fmt, clippy, rustdoc, vendor, the decide job's five checks, the
  TRACE checks and their tests, plan-edits tests, identity scripts, rows,
  three, regtest); `4336 tests run: 4336 passed, 34 skipped`; B2 rows `32
  passed`; the 3 `3 passed`; regtest Core v31.1 `31 passed`; doc tests `3
  passed`; api-stub the base's 46 E0034 / 15 E0592; the runs-owed closing
  check `0` and the 13 (P) lines.
- **Tree compare**, `git diff --stat f4ee1c94 3cbcef9c` (replay 1's final
  tree against the build head): the plan file, `design/plan-b2-parts/` and
  the exempt line (58 files) and these three, nothing else:
  ```
  crates/mr-codec/src/handout.rs |   4 +-
  design/FOLLOWUPS.md            | 120 ++++++++++++++++++++---------------------
  design/TRACE_mr_v0_1.md        |   2 +-
  ```
  `handout.rs`: the two rustdoc fixes (doc comments only). FOLLOWUPS and
  TRACE: with replay 1's six hashes mapped to the build's, the only
  remaining line is FOLLOWUPS (13), step 9's Z edit (the replay does not
  run step 9) naming branch `mr-batch-2-manual` and PR 118; TRACE is
  identical. No "matching" commit was added: matching would restore the
  replay's foreign hashes and the rustdoc failure.
- **Toolkit**: replay 1 made the manual change as a commit (`7ff6fbf6`,
  detached in `tk1`, message "(author's replay)"); its tree equals T's
  commit `2f776879`, which was pushed instead (proper message) as
  `mr-batch-2-manual` on `c6563779`, draft PR bg002h/mnemonic-toolkit#118.
  `ci/toolkit-manual.rev` is not bumped.

## Housekeeping

Local branches left (never pushed; removal needs Brian's word): `lead/b2`,
`lead2/b2`, `lead3/b2`, `sec/b2-s1` to `sec/b2-s5` (refugium);
`author/mr-batch-2-manual` (toolkit). Worktrees: `mr-b2-lead`,
`mr-b2-lead2`, `mr-b2-lead3`, `mr-b2-measure`, `mr-b2-sec-1` to `-5`,
`mr-b2-sec-t`, `mr-b2-sec-t-old`, `mr-b2-build` (on `build/batch-2`),
`mt-b2-sec-t`, `/scratch/cache/batch2-c1` (detached at `0f9ba643`), and
the kept replay worktrees. One slip, cleaned: a broken heredoc briefly ran
step 8's commands in the wrong directory; they failed harmlessly and left
a stray `design/plan-b2-parts/target/`, removed. The author could not read
its own reasoning-effort label; the coordinator should check it (RULES:
never below medium).
