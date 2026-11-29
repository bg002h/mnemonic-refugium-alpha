r3 s2: 0C/0I/0M/3N

# W-14 stage 2 slim plan, review r3 (LAST), slice S2: run what you print, whole plan

Reviewer: Sonnet 5.5 (xhigh), independent. Plan `design/PLAN_build_w14-stage2.md` at `1e6af3fa` (branch
`plan/w14-stage2`). Brief: `coordinator/briefs/w14-stage2-plan-r3.md`. Nothing tracked was edited and nothing was
committed; this file is the only new file in `/scratch/code/shibboleth/mr-plan-w14-stage2`. Everything ran in a
scratch clone of mr `origin/master` (`a0866aa3`) with the plan branch fetched, own target dirs under
`/scratch/cache/w14s2-plan-r3-s2/` (removed after). One question only: does every printed command and expected
output of the whole plan, outside fold r2's diff, run as printed and print what the plan says, at its step.
Result: yes, with 3 Nits. No Critical, no Important.

## The mandatory re-measure at toolkit `ef99021a` (toolkit #119)

A builder following the plan literally gets no wrong and no unrunnable result.

- **mr master already pins `ef99021a`.** `git show origin/master:ci/toolkit-manual.rev` = `ef99021a26f7...`; the plan
  branch's file is unchanged since the merge base (`git diff dd7cf5c7 origin/plan/w14-stage2 -- ci/toolkit-manual.rev`
  is empty), so step 0's merge takes master's pin. Step 0's «toolkit `origin/master` (`eddc20f7...` at this plan's
  head, or batch 3's manual merge) recorded for step 9» therefore resolves, by its own second alternative, to
  `ef99021a` ("Merge pull request #119 from bg002h/build/batch-3-manual"). Step 9's branch point (`origin/master`,
  "step 0's sha") is that same commit.
- **Step 9's table, re-grepped at both commits** (`45-mr.md`, ten greps of the table's old texts, `grep -nF`):
  - At `eddc20f7`, all ten rows match the plan's printed line numbers exactly (L2831, L4274; L2832, L3032-L3033, L3769,
    L4068, L4070, L4275, L4306 and L3034; L2708, L2784; L3519; L3243; L4051; L6699, L7121; L2799; L2558, L2659, L3473,
    L4638, L4766-L4767, L4999).
  - At `ef99021a` the hit sets are identical (same counts, same lines' text); only the numbers moved. `diff` of the
    two files changes old lines 40, 1691, 4132, 4385, 6600, 6604, 6607 and none is a hit line. Shifts: +10 for hits
    at or after old L2558 up to old L4070 (so 2831 -> 2841, 2832 -> 2842, 3032-3033 -> 3042-3043, 3034 -> 3044,
    3769 -> 3779, 4068 -> 4078, 4070 -> 4080), +12 for old L4274 to old L4306 (4274 -> 4286, 4275 -> 4287, 4306 -> 4318),
    +22 from old L4638 (4638 -> 4660, 4766-4767 -> 4788-4789, 4999 -> 5021, 6699 -> 6721, 7121 -> 7143). The L2558 to
    L2799 hits shift +10 too (2558 -> 2568, 2659 -> 2669, 2708 -> 2718, 2784 -> 2794, 2799 -> 2809, 3243 -> 3253,
    3473 -> 3483, 3519 -> 3529, 4051 -> 4061).
  - So the table's header «Hits at `eddc20f7`, line numbers there; the builder re-greps at step 0's sha» is accurate
    as written, and the re-grep it asks for finds the same ten hit sets. No new hit for an old text, so §11 stop 7
    ("a hit for an old text §11.2 does not decide") does not fire from #119.
- **The toolkit commands step 9 prints exist at `ef99021a`:** `docs/manual/Makefile` has `audit: lint verify-examples
  anchor-check`; `ci/doc-flag-lint.test.sh` exists; `manual.yml` runs `make audit` and the mutation test as step 9
  describes (the CI-pinned `mk`/`md`/`ms` installs are why step 9 also allows "green CI on the toolkit PR head").
- **Gate step 14 at `ef99021a`:** PASS at the merged tree (pin, first-parent check, `lint.sh` unmodified, mr lines
  only). `GATE_STEPS=14 TOOLKIT_LINT_REV=ef99021a... bash scripts/plan-gate-w14-stage2.sh` PASS, exit 0 (the path
  steps 9 and 10 use).

## Step 0 run as printed, outside fold r2's diff (S1 owns the merge's resolution rule and the renumber's counts)

Fresh clone, `git worktree add -b build/w14-stage2 <dir> origin/master` (no stale `/scratch/code/shibboleth/mr-w14s2-build`,
`mt-w14s2-manual`, build branch or target dir exists), `git merge-tree --write-tree`: conflicts in exactly the 7 files
the plan lists. `git -c rerere.enabled=false -c merge.conflictStyle=diff3 merge --no-ff origin/plan/w14-stage2`: one block
each, `design/FOLLOWUPS.md` alone holds one merge-base line. I applied the printed rule, both printed checks held, then
the renumber (N = 62): 26, 1 and 4 added lines, master's 13, 1 and 2 untouched; `trace-quote-check.py` rc 0, commit as printed.
- **"The spec has not moved"** bullet: `git diff origin/plan/w14-stage2 HEAD -- design/SPEC_refugium_mr1.md` is master's
  batch 3 hunks plus the 26 renumbered lines (after `sed 's/E62/E61/'` the diff is the 499 inserted and 27 deleted lines
  of `git diff dd7cf5c7 origin/master`); md-codec in `Cargo.lock` is rev `6cf6599ab71eb37adef836641095fb3c8756784f`.
- **"Run the gate once"** bullet, run once in the merged tree (own target; 11 min 46 s), every printed expectation held:
  - exit 3 (`RESULT: OWED (2 steps owe build work; nothing failed)`);
  - step 2 PASS: 4361 tests run, 4361 passed, 34 skipped;
  - step 3 OWED: 265 rows, 185 PASS at their counts, 80 MISSING (every new row; every test that changes and the
    3 controls PASS);
  - step 10 OWED: 17 owed `"test not found: w14s2_` lines, 11 of the 11 quote entries;
  - step 16 SKIP (crates/ has moved from `dd7cf5c7`);
  - steps 1, 4-9, 11-15 PASS (11: 393 entries; 12: 69 TRACE rows, 178/178 quotes, tests table 182 = 182 in 53 files,
    still true after the E61 to E62 renumber; 14: lint at `ef99021a`; 15: Core 31.1, 31 tests).
- Not run here (S1): the stage2probe re-measure bullet and its numbers.

## Other printed commands and expected outputs, run

- **§1 toolchain:** `cargo clippy --version` prints `clippy 0.1.85 (4d91de4e48 2025-02-17)` (gate step 1 PASS). The nix
  Core path in §1 and §10 exists (`bitcoind` v31.1.0, gate step 15 PASS).
- **§4 gate-exit story, gate step 14 text.** The two printed lines are what `lint.sh` prints. Simulated GREEN 4 by a
  wrapper `mr` whose `create --help` and `upgrade --help` also list `--accept-creator-cannot-spend`, lint at
  `ef99021a` exactly as gate step 14 runs it: baseline `[lint] OK`; with the wrapper rc 1 and exactly two
  `[lint] FAIL: ` lines, "flag --accept-creator-cannot-spend for `mr create` is not documented in its section of
  45-mr.md" and the same for `mr upgrade`, last line `[lint] FAILED`. The log name `toolkit-lint.log` is gate step
  14's. The exit-3 / exit-1 / nothing-OWED sequence follows from steps 3 and 10 (verified above) and the 11 names in
  gate step 10's `QUOTE_OWED`, which equal D8's 4 + 4 + 1 + 1 + 1 re-quotes.
- **§6 counts.** Counted from the tests table: 182 tests in 53 files; per step 1: 106, 2: 16, 3: 42, 4: 30, 5: 7,
  6: 9, 8: 1; tags k 42, c2 24, p 7, b-or-d 106. Every "changes" row of the gate list has the steps its tests-table row
  has (0 mismatches); 265 gate rows = 80 new + 182 changes + 3 control. D3's "eleven" plan rows are 5 + 1 + 1 + 2 + 2.
- **Step 10's two commands.** `grep -c '"test not found: w14s2_' scripts/trace-runs-allowlist.txt` prints 17 at the
  merge (0 after RED 8 by r2 S2's check); `grep '^+\['` is a valid BRE for the allowlist's `["row", ...]` lines (it
  matches `+["x", "y"]`, not `+# c`). `scripts/trace-runs-rows.txt` lines are `["<row>", "printed"]` /
  `["<row>", "not printed"]`, as D3 prints them.
- **D5 `mr vectors --out`:** `--out <OUT>` is required; in-place regeneration of a copy of
  `crates/mr-codec/tests/vectors` at the merged base exits 0 and `diff -r` shows the tree identical (the two identity
  files, not `mr vectors`'s, are left alone).
- **§5, measured on the base binary** (`mr 0.1.0-dev`, crates = batch 3's), roles substituted where the new tokens do not
  exist yet (set ids and digests do not depend on roles):
  - QOH (`--delta-blocks 52560`): 991a8997f190336a / 14a7d95cd151ff3e. QOH without `--delta-blocks`: line 6
    "Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset", set id 12e077a8f40017f9, line 2 the
    privacy note "plus a multiple of 65,536 (and heir 1's `older(65535)`)", the re-mint item "an heir role not named
    is sealed": all the RED texts of steps 1, 5, 6, 8.
  - QOH slot lines "slot 0: the @0 path opens at height 973,352 (≈ 2026-10-26)" and "(≈ 2031-09-21)"; `mr current`
    `--lead 30d` line "deadline height 1,260,000 (≈ 2031-09-21); lead achieved 1,791 days".
  - `w14s2_executor_no_heir_checks`: QOH with `bob=cosigner:A,H` exit 0, set id 991a8997f190336a, "kit bob (co-signer):";
    control `bob=heir:A,H` exit 1, last stderr line "mr: heir bob's kit would hold every seat: the heir never holds
    every seed". Both as printed.
  - `w14s2_executor_hot_child_note`: QOH + `--hot-child A:24 --first-hot-child A`, name on stdin (without it: exit 1
    "`create` asks for the name of the device ... on stdin, and none was given"), helper `dave`: dave's cheap-hot-wallet
    line is byte-equal to the plan's quoted text.
  - `w14s2_refuges_block_time_lock`: QT 2122fba3374957bd / 7fe89ca120773666; 1,900,000,000 is 2030-03-17.
  - QSG 5842e27a293e9313 / 941f11a60e10e61c; QGF 93948954d41b850e / 41b5a225627f2f92 (typed template, `--delta-blocks
    52560`); QSGA 73254c2c98416e7d / 13a25e332d97cec6 with the TRACE-measured roles AND with the plan row's
    `dana=A,H` (one role holding both seats): exit 0 both.
  - `w14s2_gift_later_no_plate_check_runs`, filled as the plan says: `mr verify <QSGA> --network regtest --set-id
    73254c2c98416e7d --seeds "<A words>,<H words>" --card <QSGF>`, and `--seeds "<A>" "<H>"`: exit 0, last line
    "verify: passed".
  - `w14s2_role_multi_duplicate_cosigner_token` RED: X + `--role bob=cosigner:H` and X + `--role bob=co-signer:H` both
    exit 1, last line "mr: two `--role` values for bob: one per participant". X = 228fcfb56eafb25c /
    6b22cefade83128f.
  - `w14s2_role_multi_bag_lines`: X with `bob=heir:H` (and, separately, with `carol=heir:I`) prints "sealed: the mr1
    card of set 228fcfb56eafb25c (digest 6b22cefade83128f) and 2 mk1 plates, for heir bob: ..." (and "for heir
    carol"), so the plan's TS labels' set id, digest and "2 mk1 plates" are right; the "(heir)" / "(gift)" suffixes and
    "gift recipient" are the spec's.
  - `w14s2_wloud_wregrow_mixed_order` (RGM), built at base with `bob=cosigner:D` for `gift:D` and the plan's exact
    three-block file, the extra `--word1 @2=...`, keys, `gina=cosigner:G`: exit 0. Block order is shape order
    (shape 0 = `v:pk(@2),after(1260000)`, 1 = RG3's, 2 = `after(1312560)`), so refuges 0 and 2 are the two
    creator-free-and-regrow-free ones and refuge 1 the regrowable one, as the plan's lines say; reversing the blocks
    reverses the numbering, so the file order the plan gives is the one the expected lines need. `mr child --network
    testnet --letters D MR1_CARD` with FX1 on stdin on the RGM card: exit 0, "seat @1 letter D: child of this root at
    index 274131: matches" (same line on RG3's card). The plan's W-REGROW, W-LOUD, why, override and flag lines were
    compared with the spec's templates (§5c, L16136-L16172): same words, with `<q>` empty for an unnamed refuge.
  - `w14s2_delta_band`: X's or_d template with `--delta-blocks 16384` prints "1 epoch ≈ 102.4 days" (the RED); the QOH
    `--delta-seconds 31536000 --epochs --anchor-time 1956389360` command runs and prints "1 epoch ≈ 409.6 days
    (heights), ≈ 365.0 days (times)" at base ("347 ... 383" after GREEN 1). §6's band arithmetic checked by a
    `python3 -I` script: 1,000,000 -> (2027-04-20, 2027-05-08); 1,260,000 -> (2031-12-30, 2032-07-16); 2,812,952 ->
    (2060-01-17, 2063-07-18); 1,312,560 -> (2032-12-11, 2033-08-03); 16,384 blocks -> 108.09 ... 119.47 days;
    52,560 -> 346.75 ... 383.25.
  - `w14s2_preset_delta_line_shapes_block`: `preset owner-heir` / `slots none` / `delta-blocks 26280`: set id
    a618a346a564a519, "delta: 26,280 blocks", line 6 "Δ = 65,536 blocks ..." at base (the bug RED 8 pins).
  - `w14s2_extra_plate_check_one_seed_runs`: QSG's stdout at base holds `--seeds ""` in the "for seed A" line and
    `--seeds "EVERY_SEED_BUT_A"` in the checklist item (the plan's RED).
  - `w14s2_closing_first_line_bare_creator_runs`: `mr verify <QGF> --network regtest --set-id 93948954d41b850e --keys
    <K0 record> <K1 record>` exit 0, "verify: passed, but seats @0, @1 are only filled".
  - Codec plan rows: `m10a_kitnote_heir_spends_today` (first case `alice=creator:A,H` / `bob=heir:H`, rows keep open /
    keep off / keep open, "slots 1, 3") and `m10a_kit_heir_spends_today_refused`'s `upgrade` leg (`KIT_OWNER_HEIR`,
    "A,H", `tip_height = 1_300_000`, "heir bob: the heir's kit spends the funds at (0, 0) today: sweep them, §6") exist
    as the plan describes; `jf6_s50_4_heir_spends_today_names_the_seat_map`'s first run is `c13::Cr::new(c13::OH)`,
    `--delta-blocks 52560`, `alice=creator:A`, `bob=heir:B`, letters B, A, with the heir tail the plan swaps.
  - `w14s2_shapes_name_unicode_length`: "line 1 (block 0)" matches TRACE's QMS layout (name is the file's line 1; `fixed`
    of block 1 is line 7), and the refusal's wording is the spec's (L27801) with the 41-character form.
  - D7's four `Unengraved` sites exist under the plan's names.

## Nits (none fails a run; a builder who re-greps or reads the next line is not misled)

- **N-1 [plan] step 9's table numbers.** Every line number is `eddc20f7`'s and ten to twenty-two lines low at `ef99021a`
  (map above). Fix (anchor `| Old text (grep) | Hits at \`eddc20f7\` | New |`): leave as is (the header says "there" and
  asks for the re-grep), or replace the column by "Hits (re-grep at step 0's sha)".
- **N-2 [plan] step 0's `eddc20f7` parenthesis.** «(`eddc20f789714011b667c0cba9b7673f455650f7` at this plan's head, or
  batch 3's manual merge)» is now stale; `ef99021a26f733594ca6b711b9d3b82a494f39b1` is both the toolkit master and mr
  master's pin. Fix: after "or batch 3's manual merge" add "; `ef99021a26f7...` at `a0866aa3`".
- **N-3 [plan] D5 `mr vectors --out` has no operand.** `--out <OUT>` is required (clap); the directory is named in the same
  bullet and `corpus_drift_gate` uses the same form with a directory. Measured: regenerating in place at base is
  idempotent. Fix: write "`mr vectors --out crates/mr-codec/tests/vectors`".

## Not done in S2 (by the brief)

Design, coverage and wording; the stage2probe bullet and fold r2's paragraphs (S1); the mutants; the REDs' failing
assertions (they need the build). The values only a built GREEN prints (all new texts) were checked against the spec's
templates and TRACE, and every number or text the base binary can print was measured above.
