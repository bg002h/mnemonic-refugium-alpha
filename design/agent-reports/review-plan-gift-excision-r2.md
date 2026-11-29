**⚠ r2: 0C/1I/3M/0N (Important open: E65's text is false)**

# Review r2 of plan PR 139 (gift excision), fold commits 7c8ad1bf..90515209

Reviewer: Sonnet 5.5, medium. Worktree `mr-gift-excision-plan-r2` at 90515209. Scope: the fold (Sonnet medium, 15 commits plus fold report) and 90515209 (Opus, exempts the check script).

## Verdicts on r1's findings

I-1 (redgreen regex): resolved. `test_plan_gift_excision_check.py` OK; `gate red` and `gate implementation` ran redgreen to a verdict with no misparse (4499 tests seen).
I-2, I-3, I-5: resolved (P1 deletes the 18; red mode skips plan-inventory; P3 reruns `gate implementation`).
I-4: resolved. Three TRACE rows quote spec L36611, L36607, L36596 (checked by grep: the lines match); `w23_help_text_clean` is "not printed" in `trace-runs-rows.txt`; `trace-quote` and `trace-runs` PASS in my runs.
I-6: resolved. I ran `manual-lint` as printed against a toolkit worktree at the pin c2b09861 (old manual): exit 0 (it checks flags only, as ci.yml says, so it cannot see Build impact 11); `manual-residue` as printed exits 1 on the old manual (matches "gift"/"birthday"); `manual-heading` as printed exits 1 (heading is "Roles, refuges and gifts"). So Build impact 11 is checked by residue and heading, not by lint. Architect Q1 text (heading, run-in "**The default Δ and the date band.**") matches the architect report.
I-7: resolved in form; see spot-checks. Counts: `count-red 13`, `count-fixture 19`, `count-control 5` PASS in red and implementation runs.
I-8: resolved. The two replacement strings exist in the files (fj1: 26 and 7, fj2: 20 and 0); after both substitutions no "gift" remains in either `runs.json`; the E63 target text ", and heir 1's lock `older(65535)`" matches the erratum.
I-9: resolved (the cited sentence is in the spec's Renamed paragraph).
I-10: resolved. `dead-branches` as printed runs, exit 1 on the old tree, listing `every_seat` (kits.rs 1619, 2233), `no_plate` (4252, 4263), `bag_plates` (error.rs 756, 767) and chainrun/rootrun callers.
I-12: resolved in substance; see M-1.
I-13: resolved. `fmt`, `clippy`, `doctest`, `doc`, `api-stub`, `vendor-freshness` and the five `decide-*` steps all run and PASS in my implementation run. (An `api-stub` flake the fold reported did not recur.)
I-11: NOT resolved correctly: see I-1 below.
Q1/Q2 (architect-3): applied as ruled; `w14s2-plan-live` runs (all of its inventory outputs printed; the step fails only through 127-vs-110, as the plan states).
90515209: `bash ci/code-docs-check.sh` ok (458 files), `ci/code-docs-check.test.sh` 41 passed; no `.github` file names the script (grep empty). The exemption matches `w14s2-plan/check.py`'s form.

## Commands run (as printed, final head)

- `gate plan`: exit 0, "GATE plan: PASS".
- `gate red` (own target dir): "GATE red: FAIL"; failing steps count-delete (18), count-new (0 of 3 compiled), red-green (wloud_wregrow_mixed_order, role_parse_codec, delta_default PASS; three w23 rows not run). All are the plan's stated reasons for an unmodified head. count-control 5, count-red 13, count-fixture 19 PASS.
- `gate implementation`: "GATE implementation: FAIL"; failing steps plan-count (127), residue-src (527 hits), dead-branches, count-delete, count-new, w14s2-plan-live (only the 127 vs 110 count), red-green (three w23 rows); everything else PASS or SKIP (regtest, manual-*), identical to the fold report's list. The `test` step PASSES (old tests on old code).
- `test_plan_gift_excision_check.py` OK.

## I-7 spot-checks against unmodified production (scratch edits, reverted)

| row | edit | result | tsv kind |
|---|---|---|---|
| `w14s2_plan_catalogue` | four gift cases removed | PASS | fixture, agrees |
| `w14s2_wloud_order` | `dana=heir:A`, expected "mr: heir dana's kit would hold every seat: the heir never holds every seed" | PASS | fixture, agrees |
| `w14s2_role_unknown_text` | expected list without "gift" | FAIL | red, agrees |
| `w14s2_role_trailing_colons` | its gift loop is the only gift content; the remaining assertions already pass at base | PASS (by inspection, not run) | fixture, agrees |

## Findings

### I-1 [plan §9, E65] E65's text writes a false statement into the errata: "Every row this PR rewrote is the build's RED row"

`design/PLAN_gift_excision.md` §9, the E65 bullet (its last two sentences). The plan's own §3a measures 19 of the 32 rewritten rows as passing on the old code (kind `fixture`), so they cannot be RED. E65 as printed says all rewritten rows are RED and only the 3 renamed rows are GREEN, which is the same untruth as Build impact 12 that E65 is meant to correct. The build PR carries E65 verbatim into `SPEC_ERRATA_mr_v0_1.md` (as E64 is), so the erratum would be false on arrival and would contradict the gate (`count-fixture 19`, `redgreen ... control+fixture` expects PASS). It also leaves the plan's "(I-7)" cross-reference as the only place the 19 are recorded.
Failing case: the build copies E65 as written; a later reader reconciles Build impact 12 with E65 and the GREEN commit message (which quotes `matched 19` for rows expected to pass on old code) and finds E65 saying none of those exist.
Fix, replace E65's last two sentences with: "Of the 32 rows this PR rewrote, 13 fail on the old code and are the build's RED rows, with the 3 new rows `w23_*`; the other 19 keep every assertion but a gift text and pass on the old code, as do the 3 renamed rows, so those 22 are GREEN controls whose count is quoted in the GREEN commit." (13 + 3 new = 16 RED; 19 + 3 renamed = 22; matches `count red 13`, `count new 3`, `count fixture 19`, `count control 5` of which 3 are the renamed rows.) Also change the next plan sentence to "The plan runs the 19 `fixture` rows and the 3 renamed rows as GREEN controls citing E65."
Source: fold commit 801ebad9 (Sonnet medium); the I-7 commit c78a365d, later in order, did not revisit E65.

### Minors

- M-1 [plan P2 step 10] "Quote the gate's `count red`, `count new` and `count control` lines (`matched 13`, `matched 19`, `matched 3`, `matched 5`)": the gate prints only `PASS count-red` etc.; the `matched` lines are in `$GATE_LOG_DIR/count-<kind>.log` (and the `redgreen:` line in `red-green.log`), and `count fixture` is not in the named list though 19 is. Say "from the logs named in the gate's output" and name all four kinds. (Fold.)
- M-2 [plan §3 table, not from the fold] the `w14s2_role_no_role_refusal` expected cell shows "creator/heir/cosigner/executor:SEEDS"; the TRACE row and spec (L35261) read `creator|heir|cosigner|executor:SEEDS` (the cell avoids the table pipe). A builder copying the plan gets a wrong text; section 2 says TRACE is the test, so it is a trap, not a defect. Not from the fold.
- M-3 [plan P1 step 1, not from the fold] removing the birthday clause from the test `FIXED` const (and `api.rs` L1017's copy) turns every `fixed_item` test (w14s2_fixed_mixed, w14s2_fixed_epochless, L403, L458, L1178 sites, `api_parity` L320/L337, `w14s2_fixed_typed_parity`) RED on old code, in no kind and unchecked by `gate red`. Overlaps filed deferred-minor `gift-excision-plan-r1-m4`; add the list to the owner's note there.

## Fold accounting

C/I/M/N from the fold commits (Sonnet medium, 15 commits): 0/1/1/0 (I-1, M-1). From 90515209 (Opus): 0/0/0/0. Not from the fold (base commits): M-2, M-3.

0 C / 1 I / 3 M / 0 N
