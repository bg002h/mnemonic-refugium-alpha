**⚠ r1: 0C/4I/8M/2N**

# Review r1: mr wait-range slim plan (design/PLAN_mr_wait_range.md at b7c72551a)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Independent adversarial review, round 1, whole artifact.
Worktree /scratch/cache/review-mwr-plan-r1/wt (detached b7c72551a); plant copy /scratch/cache/review-mwr-plan-r1/plant
(own target tgt-plant); base copy /scratch/cache/review-mwr-plan-r1/base (b7c72551a code, own target tgt-base).

## Findings (appended as found)

### I-1 [pre-existing] S6 re-blesses 18 regenerated files with no check that they changed only by item 3's substitutions (PLAN_mr_wait_range.md:98-106)

S6 items 2 to 4 regenerate the six corpus vectors (`mr vectors --out`), accept the five insta snapshots
(`INSTA_UPDATE=always`) and re-bless the seven golden files (`MR_*_BASELINE_BIN` set to the build's own `mr`). The
only checks on them are "exactly the N files change" and that the tests then pass. The tests compare the build with
itself, so they can no longer fail. These 18 files are the only pins of several of §17 item 2's *Not waits, and
unchanged* texts. Measured on the base (b7c72551a): the template `older()` warning "under the short-delay threshold
(2,016 blocks)" is pinned only by `gs__create_height31_err.txt`, `m13a_fold_r5__decaying_create.txt`,
`m13a_fold_r5__3of5_create.txt` and `pe__create_height8_err.txt` (grep of `crates/*/tests`). Failure scenario: the
builder applies <W> to that warning at S4 (a grep for "blocks"; it is exactly the over-application item 2 forbids).
`m13a_fold_r5__3of5_create.txt` is one of the seven files that change, so the wrong line is blessed into it, and every
gate passes: "exactly seven files change", F-89 green, `--built` green. The spec's guarantee ("a pinned string changes
only by the item 3 substitutions, and a test that fails for any other reason is a build defect") goes unmet for these
files, and the plan's own "a test that fails for another reason is a build defect fixed in the code" (section 5)
cannot fire for them.

Fix (insert after PLAN_mr_wait_range.md:106, the end of S6 item 4). The command was run from the base copy and prints
18 DIFF lines there, so it can fail. Every path exists in the base, and it prints nothing when run in the plant
against itself:
```
@@ file design/PLAN_mr_wait_range.md
@@ anchor
set to the build's own `mr`; exactly the seven files change;
@@ old
@@ new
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
@@ end
```

### I-2 [pre-existing] S2's TRACE instruction ("Quote cell a sentence of that bullet", "none listed in trace-runs-rows.txt") fails CI's `trace` workflow for the CLI row, and the plan's gate set omits `trace-runs-check.py` (PLAN_mr_wait_range.md:63-66, :35-38)

S2 tells the builder to give each row "Quote cell a sentence of that bullet" and to list none in
`scripts/trace-runs-rows.txt`. Every sentence of the `e88_current_short_block_wait_at_once` bullet but the RED one names
`` `mr current` ``. The Rule cell, "the §17 *Rows* bullet's expected output", invites `mr current --lead 1y` as its
context. Measured: a TRACE copy (base files plus the plant's two test files, `/scratch/cache/review-mwr-plan-r1/tr`)
with the section "Block waits (E88)" appended and the row's Quote cell set to the bullet's first sentence makes
`python3 scripts/trace-runs-check.py` exit 1: "UNLISTED: TRACE L14983 e88_current_short_block_wait_at_once [quote]:
looks printed and the rows list does not hold it". With a Rule cell naming `` `mr current --lead 1y` `` it fails
`[hint]` the same way. CI's `trace` workflow runs that check. The plan's gate set (section 1, and S6 item 6's "full
gate") lists only `trace-quote-check.py`, so the builder learns of the failure on the PR. The way out is then a
judgement call: list the row "not printed", which the spec's "none is listed" forbids, or re-quote it. A row whose
Quote and Rule cells hold only the printed texts passes both checks (measured: rc 0 for each, 0 new).

Fix (two fixes):
```
@@ file design/PLAN_mr_wait_range.md
@@ anchor
`scripts/trace-quote-check.py` resolves it), none listed in `scripts/trace-runs-rows.txt`. Run each row's printed command and
@@ old
`scripts/trace-quote-check.py` resolves it), none listed in `scripts/trace-runs-rows.txt`. Run each row's printed command and
@@ new
`scripts/trace-quote-check.py` resolves it), none listed in `scripts/trace-runs-rows.txt`. No Quote or Rule cell names an
`mr` verb or a command (`mr current`, `--lead`): the CLI row's Quote cell is "path @1 opens 6 blocks (54 to 66 minutes)
after each deposit, before your lead of 1y: use a to-deadline row (§10) or refresh each UTXO at once" and its Rule cell
the three printed texts alone, prefixed "on `older(6)`:" and "on `older(7)`:". Both `python3 scripts/trace-quote-check.py`
and `python3 scripts/trace-runs-check.py` exit 0 (0 new, no UNLISTED). Run each row's printed command and
@@ end
@@ file design/PLAN_mr_wait_range.md
@@ anchor
warnings`, the rustdoc job, `bash ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, and the toolkit's
@@ old
warnings`, the rustdoc job, `bash ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, and the toolkit's
@@ new
warnings`, the rustdoc job, `bash ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, `python3
scripts/trace-runs-check.py` (CI's `trace` workflow runs both), and the toolkit's
@@ end
```

### I-3 [pre-existing] S2's pinned-string RED cannot run as printed, and its `git diff`/`git checkout` also captures and then deletes the new rows' tests (PLAN_mr_wait_range.md:63-72)

S2 adds the six rows' tests first and does not commit them. It then applies the TSV strings, runs F-PINNED ("71 of 71
fail"), saves `git diff -- <those files>` and runs `git checkout` on the files. Two concrete failures:

1. The codec test target is one binary (`crates/mr-codec/Cargo.toml` `[[test]] name = "codec_tests" path =
   "tests/all.rs"`). Once the table row and the plan row exist, it does not compile, because
   `hot::blocks_wait_text` does not exist until S3. Measured: the base copy with the plant's `e88_*` tests and the plan row
   appended to `m9_guard.rs` gives, for `cargo nextest run --locked -E
   'test(/^(m9_guard::m9_guard_lockup|m11_current::m11_current_print_older_paths)$/)'`, rc 101, "error[E0432]: unresolved
   import `mr_codec::hot::blocks_wait_text`", and no test runs, the CLI test included. The 16 codec pinned tests
   (b1_summary 3, fi_final_kits 1, m10a_hot 7, m10a_kits 2, m9_guard 2, w14s2_plan 1) cannot be seen to fail, so "71 of
   71 fail" is unobservable. A literal builder sees a build error or has to improvise a split.
2. `m9_guard.rs` holds both four new rows and two pinned tests, and `m11_current.rs` holds the CLI row and three pinned
   tests. With the rows uncommitted, `git diff -- <those files>` writes the row tests into `s6-pinned.patch` and `git
   checkout` deletes them before "Commit the five rows". S2's RED commit then lacks five of its six tests, and S6 item
   1's `git apply` of the patch fails, because the row tests are by then committed and the patch re-adds them.

Fix: commit the rows first, and move the pinned RED to S3, where the codec binary compiles and no site has changed
yet. The fix runs as printed: the S3 state is the base plus `blocks_wait_text` (see the case table), and there the
codec tests compile and run.
```
@@ file design/PLAN_mr_wait_range.md
@@ anchor
`blocks_wait_text` does not exist). Then, without committing, apply the TSV's new strings to the 71 pinned-string tests
@@ old
`blocks_wait_text` does not exist). Then, without committing, apply the TSV's new strings to the 71 pinned-string tests
(section 5, rule P), run the pinned filter (section 8, F-PINNED), see them fail on the unchanged code (71 of 71 fail; a test
that passes here pins nothing new and is reported, not fixed), save the edit as a patch under the scratchpad
(`git diff -- <those files> > <scratchpad>/s6-pinned.patch`) and `git checkout` the files. Commit the five rows and the TRACE
section (a RED commit; the codec test binary does not compile until S3).
@@ new
`blocks_wait_text` does not exist). Commit the six rows and the TRACE section (a RED commit; the codec test binary does not
compile until S3, so the pinned-string RED is seen at S3).
@@ end
@@ file design/PLAN_mr_wait_range.md
@@ anchor
codec rows now compile and are seen to FAIL on today's text (section 3, RED column). GREEN commit; `bi-1` closed here.
@@ old
@@ new
Then, with the tree clean at that commit and without committing, apply the TSV's new strings to the 71 pinned-string tests
(section 5, rule P), run F-PINNED once per package (`cargo nextest run --locked -p mr-cli -E '<F-PINNED>'`, 55 tests, and
`-p mr-codec`, 16), see them fail on the unchanged sites (71 of 71 fail; a test that passes here pins nothing new and is
reported, not fixed), save the edit as a patch (`git diff > <scratchpad>/s6-pinned.patch`: the clean tree holds only
those edits) and `git checkout -- crates/`.
@@ end
```

## Mandatory check 2: case table for step order (RED before the GREEN step, GREEN after; measured)

Base copy = b7c72551a's code (`/scratch/cache/review-mwr-plan-r1/base`). The S3 state = base plus `hot::blocks_wait_text`
with the plan's `debug_assert!` (the plant's body). GREEN = the plant copy, where the plant has the row. Each command is
the plan's printed form, `cargo nextest run --locked -p <pkg> -E 'test(/(^|::)<row>$/)'`.

| row | step | RED seen (where, why) | GREEN (code that makes it pass) |
|---|---|---|---|
| `api_first_epoch_none` | S1 | base, first assertion re-expected to code 0: rc 100, `left: 1 right: 0` at api_first_epoch.rs:952. The base wrapper `Ok(e) => finish(report, Ok(0), Some(e))` and the `.ok_or(NoReceivableEpoch)?` in app/address.rs:320 refuse | plant api.rs (`Ok(e) => finish(report, Ok(0), e)`); not re-run (the plant's test is already re-expected) |
| `e88_current_short_block_wait_at_once` | S2 | base with the plant's test appended: rc 100, `missing "path @1 opens 6 blocks (54 to 66 minutes) …"`; output "path @1 opens less than 1 hour after each deposit confirms" (current.rs relative-lock line, `days_text`) | S4: plant current.rs; the plant's e88 rows pass |
| `e88_blocks_wait_text_table` | S2→S3 | S2: E0432 "unresolved import `mr_codec::hot::blocks_wait_text`" (one `codec_tests` binary) | S3 state: rc 0 |
| `e88_blocks_wait_text_below_one_asserts` | S3 | S3 state without the `debug_assert!`: rc 100, "note: test did not panic as expected" (0 → "0 blocks (0 to 0 minutes)") | S3 state with it: rc 0 |
| `e88_opens_soon_time_path_block_lock` | S3→S5 | S3 state: rc 100, `left: "after 12 days"` (hot.rs `opens_soon`, today's `days_text` of the wait in seconds) | plant `opens_soon` binding lock: PASS |
| `e88_tie_reading_block_lock` | S3→S5 | S3 state: rc 100, `left: "after 12 days"`, at the first (`opens_soon`) assertion. The `single_key_lines` half is RED too (base `Reading::lock` takes the first in text order, the time `after()`) | plant paths.rs `pick` (first block-based): PASS |
| `e88_far_lock_time_axis_height_sets` | S3→S5 | S3 state: rc 100, `@1 path opens 2029-03-21 (5.3 years)` (handout.rs `path_opens_lines`, guard.rs `wait_text` years) | plant: PASS. The STOP-P1 case (`older(65535)`, tip (1,250,000, 1,700,000,000)), written as a scratch test in the plant copy, prints "@1 path is estimated to open between 2025-01-20 and 2025-03-06 (block 1,315,535, 65,535 blocks (409 to 501 days))": PASS |
| `w14s1_hdr_cards_unchanged_at_31_or_less` | S6.2 | base test with the plant's four regenerated `m10a_hotcold_vec_*`: rc 100, hash `71e4af58…` ≠ BASE | plant test with `E88`, 409 files, BASE `b74eb821…`, and the guard loop changed to `STAGE2.iter().chain(E88.iter())`: rc 0; clippy `-p mr-codec --tests -D warnings` clean. BASE recomputed independently (python over the 409 files) at the base and at the plant: both `b74eb821…` |
| `fj1/fj2/fj3` captured-base rows | S6.5 | plant (no `g_unstage_e88`): all three FAIL ("differs from the base by more than J1's lines"; fj3 the hash) | not measurable: no `g_unstage_e88` exists anywhere (see M-4) |

S6 mechanisms measured: `mr vectors --out <dir>` (hidden developer verb; `--out` required, `--network` default main)
from the plant binary differs from the base corpus in exactly the six files, and leaves the two `fold_*_identity.json`
files, which it does not write, alone. `INSTA_UPDATE=always cargo nextest run --locked -E
'test(/^(m11_golden|m12_golden)::/)'` with two base `.snap` files restored rewrote them byte-identical to the plant's
(13 passed, no `.snap.new`). `MR_PE_BASELINE_BIN` and `MR_R5_BASELINE_BIN` set to the plant's `mr` with `-E
'test(/^(pe_items|m13a_fold_r5)::/)'` rewrote the two restored goldens byte-identical, and no other snapshot changed.

### I-4 [fold e2382caf6 + pre-existing] The spec gate cannot run as the plan prints it. `--spec-gate` always MISSes, and S0's spec gate against the plant the plan names fails since the fold (PLAN_mr_wait_range.md:40-41, :50-52, :21-22; scripts/plan-mr-wait-range-gate.sh:69-71)

`scripts/spec-gate-mr-wait-range.sh` requires a PLANT argument (line 66, `plant=${1:?usage: …}`). The plan's gate calls
it with none (`(cd "$D" && bash scripts/spec-gate-mr-wait-range.sh)`). Run on b7c72551a, `bash
scripts/plan-mr-wait-range-gate.sh --spec-gate` prints "MISS: spec gate failed" and "line 66: 1: usage:
spec-gate-mr-wait-range.sh [--self-test | --red BASE] PLANT" [pre-existing]. S0 says "run the spec gate and paste its
last line" but prints no command. The only plant the plan names is `/scratch/cache/au2-mwr`, "read only … passes every
§17 row". Run against a copy of it (`/scratch/cache/review-mwr-plan-r1/plant2`, `PLANT_TARGET` of its own), the spec
gate exits non-zero: "FAIL example m9_guard::e88_far_lock_time_axis_height_sets: (block 1,315,535, 65,535 blocks (409 to
501 days))", "py checks: 1 failed". The fold added that `example:` line (STOP-P1), and au2-mwr lacks the case (plan
:27 says so) [fold e2382caf6]. The architect ran the gate against `/scratch/cache/arch-mwr-plan/plant`, a `cp -a` with
the case and the plan row added (architect report :6, :97). A literal builder therefore sees S0 fail, or improvises a
plant path. Running the gate against au2-mwr itself also writes `au2-mwr/target`, because the gate defaults
`PLANT_TARGET` to `$plant/target`, and that breaks "never edited".

Fix:
```
@@ file design/PLAN_mr_wait_range.md
@@ anchor
- Spec gate (`scripts/spec-gate-mr-wait-range.sh`) is run once at S0 and its last line pasted; this plan's gate runs it only
@@ old
- Spec gate (`scripts/spec-gate-mr-wait-range.sh`) is run once at S0 and its last line pasted; this plan's gate runs it only
  with `--spec-gate`.
@@ new
- Spec gate: run once at S0 as `PLANT_TARGET=/scratch/cache/<build>-specgate-target bash
  scripts/spec-gate-mr-wait-range.sh /scratch/cache/arch-mwr-plan/plant` (the architect's plant: au2-mwr plus the far-lock
  row's STOP-P1 case and the plan row; au2-mwr itself fails the fold's `example:` line for that case) and paste its last
  line; this plan's gate runs the same with `--spec-gate` (`SPEC_PLANT`, default that path).
@@ end
@@ file scripts/plan-mr-wait-range-gate.sh
@@ anchor
  (cd "$D" && bash scripts/spec-gate-mr-wait-range.sh) > "$CARGO_TARGET_DIR.spec-gate.log" 2>&1 \
@@ old
  (cd "$D" && bash scripts/spec-gate-mr-wait-range.sh) > "$CARGO_TARGET_DIR.spec-gate.log" 2>&1 \
@@ new
  (cd "$D" && PLANT_TARGET="${PLANT_TARGET:-$CARGO_TARGET_DIR.plant}" bash scripts/spec-gate-mr-wait-range.sh \
    "${SPEC_PLANT:-/scratch/cache/arch-mwr-plan/plant}") > "$CARGO_TARGET_DIR.spec-gate.log" 2>&1 \
@@ end
```
The full run of `--spec-gate` on b7c72551a ends "plan-mr-wait-range-gate: 156 map quotes, 11 rows, 16 sites, 89 tests, 0 miss(es)" and then exits 1, from the spec gate alone. Fixed invocation run: `PLANT_TARGET=/scratch/cache/review-mwr-plan-r1/tgt-archplant bash scripts/spec-gate-mr-wait-range.sh /scratch/cache/arch-mwr-plan/plant` from the worktree ends "PASS runs: 91 of 94 passed by exact name" (the 3 are the fj rows the gate expects to fail), "gate: PASS", rc 0. The same gate against the au2-mwr copy ends "gate: FAIL", rc 1. The gate header's usage line for `--spec-gate` should say
`SPEC_PLANT`. Also replace ":22 passes every §17 row" with "passes every §17 row but the far-lock row's STOP-P1 case and
the plan row (both added in `/scratch/cache/arch-mwr-plan/plant`)" (N-2).

## Mandatory check 1: create-input table (every printed command)

| command (plan location) | run on | result |
|---|---|---|
| `cargo nextest list/run --locked --workspace` (S0, "5,029") | base | 5,029 listed (mr-cli 3,478, mr-codec 1,323, mr-sitting 228) = §8 "now" |
| 8 FILTER lines (§8) | plant | 4 / 1 / 1 / 69 / 20 / 3,479 / 1,327 / 228. These equal "finished", less the plan row the plant lacks (codec 4+1 = 5, 1,327+1 = 1,328) |
| row commands `-p <pkg> -E 'test(/(^|::)<row>$/)'` (§3) | base, S3 state, plant | each matches 1 test and fails or passes as the case table says |
| F-PINNED (S2) | base + rows | does not build (I-3) |
| `bash scripts/plan-mr-wait-range-gate.sh --spec-gate` (§1, §9) | wt | MISS, usage error (I-4) |
| spec gate at S0 (no command printed) | copy of au2-mwr | 1 FAIL, the fold's example line (I-4) |
| `cargo build --locked -p mr-cli`; `mr vectors --out …` (S6.2) | plant | builds; `mr vectors --help` shows `--out <OUT>` required, `--network` default main; six files differ |
| `INSTA_UPDATE=always cargo nextest run --locked -E 'test(/^(m11_golden|m12_golden)::/)'` (S6.3) | plant | 13 passed; restored base snaps rewritten byte-identical to the plant's |
| `MR_*_BASELINE_BIN` re-bless (S6.4; the plan gives no command, M-7) | plant | the `pe_items`, `m13a_fold_r5` runs rewrite byte-identical |
| `python3 scripts/trace-quote-check.py` (S2, S6.6) | TRACE copy | 0 new with the measured rows |
| `python3 scripts/trace-runs-check.py` (CI `trace`; missing from the plan) | TRACE copy | rc 1 UNLISTED with a literal S2 quote (I-2) |
| `mr current --lead 1y` (CLI row, through the test's runner) | base | today's "opens less than 1 hour" |
| toolkit manual gates (§11): `ci/doc-flag-lint.test.sh`, `manual` workflow | toolkit `origin/master` = `e43333df` | both exist; all 12 cited line ranges at e43333df hold the texts Build impact 6 names; master has not moved |
| `bash scripts/plan-mr-wait-range-gate.sh --built` (S8) | read, not run (needs a build) | header and code read: its TRACE check covers the five spec rows only (M-1) |

## Mandatory check 7: external protocol facts

Raw texts saved under `/scratch/cache/review-mwr-plan-r1/bips/` (bip-0065, bip-0068 and bip-0112 mediawiki) and grepped.
BIP-68 L36: "Bit (1 << 22) determines if the relative lock-time is time-based or block based … units of 512 seconds".
BIP-68 L40: "a mask of 0x0000ffff MUST be applied". So `older(4194305)` = 0x400001 is time, 1 × 512 s, and
`older(4259839)` = 0x40FFFF is time, 65,535 × 512 s = 33,553,920 s. A block `older()` carries at most 65,535 (16 bits),
which matches STOP-P1's "a block `older()` is at most 65,535". BIP-65: `nLockTime < LOCKTIME_THRESHOLD` (500,000,000) is
a height, so `after(1260000)` is a height and `after(1700000000)`/`after(1801088640)` are times. The plan's fixtures use
each kind consistently.

## Mandatory check 5: deferred minors the fold changed

- `mwr-r1-m1` resolved: Build impact 6 now reads "\<N\> blocks (\<A\> to \<B\> \<unit\>)" plus the unit rule (spec diff
  verified). The resolution is real, and the manual work is tracked by bi-6. Agree.
- `mwr-r1-m2` resolved: §17 now says the guard checks `E88`. Measured: the four regenerated files hold no `mr1` and no
  `"header_bits"`, and the chained guard compiles, passes and is clippy-clean. Agree.
- `mwr-r2-m2` resolved: the case is in §17 *Rows* and has an `example:` line, and it passes in a plant copy. Agree, but
  the plant the plan names lacks it (I-4).

## Mandatory check 6: Lesson 193

The plan's build steps amend no spec text. S1, S2 and S6.6 write TRACE cells, and S6.6 runs `trace-quote-check.py`.
S2 should run it as well; the I-2 fix adds that. The fold e2382caf6 amended §17 and E88 prose, and the brief's
machine check says 0 new. No finding beyond I-2.

## Minors and Nits

- M-1 [fold e2382caf6] S2 still says "Commit the five rows" (plan :71) after the fold made them six. `--built` checks
  TRACE for the five `spec_rows` only (gate :288), so the plan row's TRACE row can be missing and the gate passes.
  Fix: "six rows"; check `prow` as well.
- M-2 [pre-existing] S6 item 2's "`git status` shows exactly the six files of §17 and no other" (plan :98-99) is false at
  that point: item 1's patch has already modified the 24 pinned test files. Item 3's "exactly the five" and item 4's
  "exactly the seven" read the same way. Fix: `git status --short -- crates/mr-codec/tests/vectors/` lists exactly the six.
  For snapshots, count `crates/mr-cli/tests/snapshots/*.snap`.
- M-3 [pre-existing] The base rule (plan :32) requires origin/master to hold the spec merge only. The plan, map and gate
  (`git ls-tree origin/master scripts/`: no `plan-mr-wait-range-gate.sh`) exist only on PR #200, so S0's gate run needs
  #200 merged. The rule should say so. It fails closed.
- M-4 [pre-existing] `g_unstage_e88` (S6.5) must rebuild Today forms that include "(block 1,260,000, 16.0 years)" (6 in
  the fj bases). Their formula is `guard::years_text`/`wait_text` (pub(crate), unreachable from `mr-cli` tests). The days
  family is `hot::days_text(N × 540)` (pub). The plan names neither. Name both, and say that the years formula is copied
  into the test.
- M-5 [pre-existing] S2 does not say where the TRACE section goes or which header and Kind it uses. The measured working
  form is the API table header "| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |", Kind O
  for output rows and A for the function rows.
- M-6 [pre-existing] A tie across a key's alternative paths is not pinned. On
  `wsh(or_d(pk(@0),and_v(v:pk(@1),or_i(after(1801088640),older(2016)))))` (delta_time 87,000,000, tip (1,250,000,
  1,800,000,000)), `member_paths` gives key @1 two paths. The plant's `opens_soon` prints "after 12 days" and "after
  2,016 blocks (12 to 16 days)", and `single_key_lines` prints the block form. `hot_open_slot_warnings` keeps the first
  path on a tie (`d < *b`, hot.rs:883), so the hot-path warning prints the time form and `member` the block form, against
  item 2's "it is a block wait". Conditions: the hot key alone has alternative time and block locks, and the tie is exact
  to the second at the tip. A Minor, since the printed time is true at 540 s.
- M-7 [pre-existing] S6.4 prints no re-bless command. Measured form: `MR_R5_BASELINE_BIN=$CARGO_TARGET_DIR/debug/mr
  MR_GS_BASELINE_BIN=… MR_PE_BASELINE_BIN=… cargo nextest run --locked -p mr-cli -E
  'test(/^(m13a_fold_r5|gs_items|pe_items)::/)'`.
- N-1 [fold e2382caf6] "the far-lock row's fourth case" (plan :27, :172, :274, :307) is the third case in §17 *Rows*' own
  order (the time-lock case is listed fourth). Name it by its fixture (`older(65535)`).
- N-2 [pre-existing] Plan :22 says the plant "passes every §17 row", but :27 says it lacks a case and the plan row.
- M-8 [pre-existing] F-89 and F-PINNED (S2, S3-S5's "every test outside the 89", S5, S6) are used as filters, but no
  tool prints them. The gate builds F-89 internally, and F-PINNED exists nowhere. The rule is deterministic, measured:
  the TSV's 89 tests, 71 of them with a non-empty old or new string. Fix: give the gate a `--print-filters` mode, or put
  the one-liner in §8.

## Mandatory check 3: advice lens

The plan adds no holder-visible text. The `debug_assert!` message is for developers. S7 writes the manual lines as
Build impact 6 gives them, and all 12 cited ranges exist at toolkit `e43333df`, which is still toolkit master. In
code-fenced lines (L5749, L5753, L6118) the chapter writes placeholders unescaped (`<n>`), so "as the chapter writes
placeholders" yields `<N> blocks (<A> to <B> <unit>)` there without backslashes. This is resolvable and not a finding.
Read literally, the spec's advice texts give the right action for the row fixtures: N 1 to 6 gives "at once", 7 gives
"within 7 blocks (1 to 2 hours)". See the design concern.

Design concern (ungraded): "refresh each UTXO within <W>" and "spend or refresh each UTXO before then" give a range
whose upper bound is the slow-block case. A holder who follows "within 7 blocks (1 to 2 hours)" by its later bound can
miss a 63-minute opening at 9 minutes a block. The block count is the exact deadline, and the range's lower bound is
the safe one. The format is Brian's ruling (I1), so this is flagged only for the screens/wording owner.

## Provenance

Round 1 reviews the whole artifact. Of these findings, these trace to fold e2382caf6 (Claude Haiku 5.5,
claude-haiku-5-5, transcribing the texts of the architect, Claude Opus 5.5, claude-opus-5-5): I-4's au2-mwr half (the
fold added the `example:` line that the named plant lacks), M-1 and N-1, so 0 C / 1 I / 1 M / 1 N. The rest are
pre-existing, from plan author Claude Sonnet 5.5 (claude-sonnet-5-5, medium; cd9ecf0ff/303366982).

Scratch evidence, all under `/scratch/cache/review-mwr-plan-r1/`:
- `s3-*.txt`, `red-s2-cli.txt`, `s1-red.txt`, `w14-*.txt`, `fpinned-s2.txt`: the RED/GREEN runs;
- `trc*.txt`: the trace-runs-check runs;
- `specgate-{au2,arch}.txt`: the spec gate against the au2-mwr copy and the architect's plant;
- `gate-specgate.txt`: the plan gate run with `--spec-gate`;
- `rv-*.txt`, `rvp.txt`, `rv3-plant.txt`: the M-6 and STOP-P1 case runs.

The worktree and the plan branch were not edited. Scratch copies only: `base/`, `plant/` and `plant2/`.

C / I / M / N: 0 / 4 / 8 / 2. Reviewer: Claude Opus 5.5 (claude-opus-5-5).
