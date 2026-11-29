architect mr-wait-range-r1: 3 answered; 1 prior ruling changed (point 2's "time axis by P1 (a)" for row 5, superseded by point 3)
Claude Opus 5.5 (claude-opus-5-5), architect, 2026-11-19. Brief: coordinator briefs/architect-mr-wait-range-r1.md.
Inputs: mr spec/mr-wait-range 1ed52647c (/scratch/cache/wt-mr-wait-range, read only); review r1 (this directory);
coordinator agent-reports/architect-mr-wait-range-points.md@02e0ce6f4, architect-screens-plan-r1-fixes.md@f9ec9e1c6.
Every ruling is FYI for Brian (overnight grant 11-18). Nothing here is Brian's alone.

Fixtexts: /scratch/cache/arch-mwr-r1/fixtexts.txt (34 fixes, 6 files). Plant diff: /scratch/cache/arch-mwr-r1-plant.diff.
Fold-check on a clone of 1ed52647c with the texts applied (/scratch/cache/arch-mwr-r1-wt, commit 751b2bf00), run as
`MWR_PLANT=/scratch/cache/arch-mwr-r1-plant fold-check.sh <clone> 1ed52647c fixtexts.txt` (the plant = au2-mwr + the diff):
`fold-check: PASS (34 fixes, 6 files changed, 3 commands)`, exit 0 (output /scratch/cache/arch-mwr-r1/fold-check-out).

## Q1 (review I-2): point 3 decides row 5; the far-lock note prints Form P with <W> wherever a block-based lock sets the opening
**Ruling.** Point 3. On the time axis (a moved height `after(H)` beside a time `older()`, or a moved time `after()`
beside a block `older(v)`), when a block-based lock sets the opening at 540 s (a tie included, as I-1), the note is
"<keys> path is estimated to open between <e> and <l> (block <H>, <W>)", N = H − the tip's height (H = the tip's height
+ v for an `older(v)`); a time lock that sets it keeps "<keys> path opens <date> (<y> years)"; a reached height keeps.
**Why (correct results first).** Point 2's only reason for keeping the time axis was "time axis by P1 (a)" (points
report :64-65); point 3 (:82-83) narrowed P1 (a) to "a wait set by a time lock", so on point 2's own reason a height that
sets the opening is not kept. On truth: today (and in the author's plant) such a path prints "@1 path opens 2029-03-21
(5.3 years)" (run, red logs), one date of block 1,312,560 at 9 minutes a block. §6 *Dates are estimates*
(SPEC_refugium_mr1.md:26189-26200) says a height's date is "never as one date: where a spending path opens at H,
'estimated to open between <early> and <late> (block <H>)'" and that the old one date "errs early". The review's
alternative, "opens <date> (<W>)", keeps that early single date beside a 9-to-11-minute range; Form P tells the holder
the block that opens it and both ranges. Only `member` and `address` print the note (member.rs:288, address.rs:191);
create's late-unlock test has its own code (guard.rs:1964), so no refusal moves. Toolkit manual: no line shows this
note's text (grep of 45-mr.md@e43333df for "path opens", "years)"), so no manual change.
**Row 5's cell** (fixtexts "§17 item 3 row 5"): Site "…the far-lock note: Form P on the height axis; on the time axis
(…) one date"; Today both forms; Since E88 "wherever a block-based lock sets the opening at 540 s (item 2; point 3; §6
*Dates are estimates*: a height's date is a band), above the tip: "<keys> path is estimated to open between <e> and <l>
(block <H>, <W>)", N = H − the tip's height, H on the time axis that `after(H)`'s, or the tip's height + v for a block
`older(v)`; a time lock that sets the opening keeps "<keys> path opens <date> (<y> years)", and a height the tip has
reached keeps "(<y> years)"".
**Item 2's "Not waits": no change** (the review's addition belongs to the reading I reject). Item 2 instead names the
far-lock note beside the hot-path warning as taking "the binding lock of the path's opening at 540 s", and the tie
sentence ends "and the far-lock note takes it the same way"; item 4 keeps only "the far-lock note's time axis where a
time lock sets the opening (row 5)". New RED row `e88_far_lock_time_axis_height_sets` (three cases, one kept). Prior
ruling changed: points report point 2's "time axis by P1 (a)" (FYI Brian). Fold: spec + plant (handout.rs) + row.

## Q2: E89 in API §3.10, the three E88 collisions, no TSV row, the errata entry
**Ruling.** As the screens ruling (f9ec9e1c6 :23-30): body `Result<Option<u64>, Failure>` without `.ok_or`, wrapper
`Ok(e) => finish(report, Ok(0), e)`; `Ok((0, None))`, code 0, report of steps 1-6, no `mr:` line. Fixtexts edit §3.10's
Status, doc comment, *What it runs* (signature, step 8, wrapper, "The value is None ..."), the *None* paragraph, *The
outcome*, the Refusals table (row 8 deleted), the test-list cell and TRACE row of `api_first_epoch_none`, and the
signature stub (`scripts/api-stub/lib_stub.rs`:209, the doc, :1380), which §3.10 says "is the text" where they differ
(the review's placement omits it). E88 collisions: §17 *Status* (one changed result of `api::first_receivable_epoch`),
*Tests that change* ("Beside errata E89's one, `api_first_epoch::api_first_epoch_none` ..., not in the TSV, exactly the
89"), Build impact (3) ("no other test changes but `api_first_epoch_none` (item 8)") and a new Build impact (8) with
FOLLOWUPS `mr-wait-range-bi-7` (item 7 keeps its number: item 3 cites "Build impact (7)"). Errata: E88's line gains the
tie and row 5; E89 follows it (E89 unused: `git grep '\bE89\b'` over design/ at HEAD and the 27 remote refs as fetched:
only the review report). **No TSV row** (tie, smaller): the TSV is E88's item-3 substitution pairs and its gate counts
89; E89's change is no substitution and gets its own RED-then-GREEN commit; the fold's gate line runs `api_first_epoch`
by name instead. Why E89 at all: the call's *Why* (§3.10 :606-613) says a caller must not match English text, yet "no
epoch" and "refused" share `None` today (base: `Err(Failure { code: 1, message: "no epoch of this set ..." })`, red log).
Fold: spec, errata, FOLLOWUPS, stub + plant (address.rs, api.rs, the test).

## Q3: plant and gate runs
I-1 checked and kept: the review's §17 sentence is folded verbatim; its §6 *Paths* amendment and E88 line are written.
One correction (why: wrong as written): its RED row compared `hot::reading_wait_text`, a plant-only helper no spec item
names, so a build need not have it; `e88_tie_reading_block_lock` goes through `handout::single_key_lines` (exists at
base) and `opens_soon`. The review's tie-break code is planted unchanged in effect (paths.rs `pick`/`block` closures).
Plant: the tie-break, row 5's Form P, E89 and the three tests, one diff, 6 files: `git apply --numstat` and `git
apply` clean on a fresh copy of au2-mwr, result byte-equal to my plant (`diff -r`: empty).
Runs (all rust 1.85.0, --locked; logs /scratch/cache/arch-mwr-r1/):
- Gate default (plant): "py checks: 0 failed", "PASS files: regenerated set", "PASS runs: only the three captured-base
  tests fail", "PASS runs: 91 of 94 passed by exact name", "gate: PASS" (94 = 92 + my 2 example rows).
- `--red /scratch/cache/arch-mwr-r1-base` (git archive 1ed52647c + the section's two behaviour rows): the 5 PASS red lines,
  "gate --red: PASS". `--self-test`: "self-test: PASS (5 of 5 caught)".
- `api_first_epoch` in the plant: "16 tests run: 16 passed". API §3.10's own gate fails 14 `quote` checks at 1ed52647c
  already (Minor M1 below); apife-same.sh: "head's FAIL lines = base's, 14, all quote". Stub: "api stub: cargo check,
  clippy -D warnings and doc -D warnings (1.85.0) passed".
- RED (red-rows.sh, fold-check red-1/red-2): the three rows fail on the author's plant and on base, 3 of 3 each, for the
  stated reasons (findings log). GREEN: full workspace nextest in my plant "5034 tests run: 5031 passed, 3 failed" = the
  three captured-base tests only; clippy --workspace --all-targets -D warnings exit 0.

## Findings
- M1 (Minor, pre-existing, not E88's): `scripts/api-first-epoch-spec-gate.sh` cannot pass at 1ed52647c: 14 `quote`
  lines fail (line numbers pinned at fe4e09b8; e.g. error.rs:4335, common.rs:507) — "GATE: FAIL (161 of 175 checks
  pass)" on the base spec. The gate is not in CI. File: re-pin §3.10's quotes or mark the gate historical.
- N1 (Nit, pre-existing): §6 *Far locks* (SPEC_refugium_mr1.md:25957-25959) still says `member` and `address` print
  "<keys> path opens <date> (N years)" for every moved path; Form P (W-14 stage 2) and now row 5 differ. Point it at §17.
- Gate header: the fold updates "What it does NOT cover" (tie now one path at two sites; the new rows' RED is outside
  --red; E89 outside the TSV), so the header claims no more than it runs.

## Findings log (appended as found)
## Findings log (appended as found)
- §6 *Dates are estimates* (SPEC_refugium_mr1.md:26189-26200 at 1ed52647c): "A date of a block height is printed as a
  band ... never as one date: where a spending path opens at H, 'estimated to open between <early> and <late> (block
  <H>)'". handout.rs:459-478 (base) prints a time-axis far-lock path whose opening a height sets as one date at 540 s
  ("opens <date> (<y> years)"): the pre-W-14 form §6 says errs early. Bears on Q1.
- §3.10's stub (scripts/api-stub/lib_stub.rs:209) is "the text" where it differs from the section: E89 must change
  its body signature too (`Result<u64, Failure>` -> `Result<Option<u64>, Failure>`) and its wrapper (:1379-1382).
- review I-1's RED row names `hot::reading_wait_text`, a plant-only helper no spec item names; a build need not have it.
- RED (run, /scratch/cache/arch-mwr-r1/red-rows.sh): on the author's plant as it is (copy plant-orig) and on base
  1ed52647c (git archive), the three rows fail: tie row `left: ["key @0 alone spends now", "key @1 alone spends after
  12 days"]` (plant) / `left: "after 12 days"` (base, opens_soon); far-lock row prints "@1 path opens 2029-03-21 (5.3
  years)" (a single date at 540 s of block 1,312,560, the form §6 retired); api_first_epoch_none panics at :951 on
  `Err(Failure { code: 1, message: "no epoch of this set is receivable ..." })`. "3 tests run: 0 passed, 3 failed".
- GREEN in my plant (/scratch/cache/arch-mwr-r1-plant): all three pass (plant-new.log).
- Plant diff /scratch/cache/arch-mwr-r1-plant.diff (sha256 37d83f1d...ca24): 6 files (api.rs, app/address.rs,
  handout.rs, paths.rs, tests/api_first_epoch.rs, tests/m9_guard.rs); `git apply --numstat` and `git apply` clean on a
  fresh tar copy of au2-mwr, result byte-equal to my plant (diff -r: no output).
- fixtexts: 34 fixes in 6 files apply to a clone of 1ed52647c (scratch /scratch/cache/arch-mwr-r1-wt, commit 751b2bf00).
- `cargo fmt --check` fails on the author's plant already (36 sites); my plant adds paths.rs:630 and m9_guard's new
  rows. The plant is scratch and no gate checks fmt; the build formats its own code. Not a finding.
- Full workspace nextest in my plant (--locked, rust 1.85.0): "5034 tests run: 5031 passed (22 slow), 3 failed, 34
  skipped"; the 3 = fj1_guard, fj2_guard, fj3_kits captured-base tests (g_unstage_e88 not planted), as the gate
  expects. So the tie-break, the row-5 change and E89 move no other test (log /scratch/cache/arch-mwr-r1/full.log).

## Scratch state
Copies only: plant /scratch/cache/arch-mwr-r1-plant (target /scratch/cache/tgt-arch-mwr-r1), pristine author plant
/scratch/cache/arch-mwr-r1/plant-orig, base /scratch/cache/arch-mwr-r1-base (target tgt-arch-mwr-r1-base), spec clone
/scratch/cache/arch-mwr-r1-wt (branch fold-r1; api-stub-check made and removed its own worktree there), scripts
red-rows.sh, apife-same.sh, apply-fixtexts.py in /scratch/cache/arch-mwr-r1. au2-mwr, review copies and the shared
worktree were not edited (this report aside).

## Essential files
- /scratch/cache/arch-mwr-r1/fixtexts.txt (all); /scratch/cache/arch-mwr-r1-plant.diff (all)
- mr design/SPEC_refugium_mr1.md:26189-26200, :26596-26603, :38074-38092, :38109, :38240-38305 @1ed52647c
- mr design/SPEC_mr_codec_api.md:591-604, :625-633, :671-718, :748-773, :1194, :1233 @1ed52647c
- mr crates/mr-codec/src/handout.rs:448-480, paths.rs:598-650, app/address.rs:300-321, api.rs:292-312 @1ed52647c
- /scratch/cache/arch-mwr-r1/red-rows.sh, apife-same.sh

Counts: Critical 0, Important 0, Minor 1 (M1), Nit 1 (N1); questions answered 3; prior rulings changed 1 (all FYI for
Brian). Model: Claude Opus 5.5 (claude-opus-5-5).
