# Whole-diff review, mr FIX #155, slice 2 (tests-can-fail), Sonnet 5.5 medium

Head 2d5e4b2e. Method: scratch worktree (own CARGO_TARGET_DIR), one fault planted at a time, then `cargo nextest run --locked -j 8 --no-fail-fast` on the FIX §5 tests (`w14s2_wloud*`, `w14s2_wregrow_addendum`, `w14s2_typed_failure_kind`, `w14s2_typed_matches_print`, `w14s2_typed_callback_order`). Baseline: 11/11 pass. Gate stage b and c also run planted (stage c with `MR=` a planted build). Shared worktree untouched. cargo 1.85.0.

No Critical, no Important: every planted fault the rows name failed its tests, for the named reason.

## Plants (file, fault, failing tests)
| # | Plant | Caught by |
|---|---|---|
| t1 | W-LOUD words "never"->"seldom" (refuges.rs) | all 8 text-pinning tests (wloud_refused, _flag, _flag_two_refuges, _upgrade, _wregrow_mixed_order, wregrow_addendum, typed_failure_kind, typed_matches_print) |
| t2 | "refuge" -> "refuges" | same 8 |
| t3 | `{q}` (refuge name) dropped | wloud_refused, _flag, _flag_two_refuges, typed_failure_kind, typed_matches_print (upgrade has no names: correct) |
| t5 | kits.rs: W-REGROW texts first, then W-LOUD (order swap) | only `w14s2_wloud_wregrow_mixed_order` (the R5 row) |
| t8 | warnings reversed | `_flag_two_refuges` (R3) and `_wloud_wregrow_mixed_order` |
| t6 | W-LOUD text dropped from warnings | all 8 |
| t7 | W-REGROW dropped | typed_matches_print, mixed_order, wregrow_addendum |
| t9 | W-REGROW wording changed | `_wloud_wregrow_mixed_order` (the literal there) |
| t11 | kit notes lose W-LOUD (stdout) | wloud_refused, _flag, _flag_two_refuges, _upgrade, wregrow_addendum |
| t12c | W-LOUD placed before the alone-spend table in kit notes | caught (5 cli tests + typed_matches_print) |
| t13 | create exits 1 when W-LOUD present (refusal back) | all 8 |
| t14 | a `why:` line added to W-LOUD text | 7 of the 8 (all but `_wloud_flag`) |
| t10 | W-LOUD pushed twice | survives: equivalent, `common.rs` push dedups (L735); not a test gap |
| t4 | text hard-codes "alice" for `{c}` in "regrow from a plate in {c}'s kit" | SURVIVES: see M1 |

Gate stage b: planting OLD text back (api spec "the W-LOUD refusal returns no kits.", a `CreatorCannotSpend` comment in `scripts/api-stub/lib_stub.rs`, TRACE "refused by W-LOUD") each gives `GATE: FAIL` naming the old string (or the code grep). Stage c on head with `MR=` the head build: pass (0 FAIL). Stage c with t5 (order swap): `FAIL w14s2_wloud_wregrow_mixed_order RGM three adjacent lines, refuge order` (3 FAIL lines), GATE: FAIL. Stage c with t1: 15 FAIL lines, GATE: FAIL. So R5's ordering row fails on a swap, in both the test and the gate.

`w14s2_typed_callback_order`: its QMS block was deleted (FIX [P]); the QMS success path's events (kits/other/closing now emitted) are asserted nowhere by event name, but `typed_failure_kind` asserts `kits` non-empty and `typed_matches_print` runs QMS with code 0 and parity; t13 (refusal back) fails both. Acceptable.

## Minors / Nits
- M1 (`fix155-wd-1`): every W-LOUD fixture (QMS, QMS3, QSG, U1, RGM) names the creator `alice`, and `w_loud_text`/the codec literals hard-code `alice`, so a fault that prints a wrong name in the three `{c}` slots of the W-LOUD text (t4) passes all tests. Fix: one W-LOUD run in a test with `--role carol=creator…` (or any non-alice creator) asserting "creator carol's … in carol's kit". Not a wrong-card path today (the code reads `{c}` from the role).
- M2 (`fix155-wd-2`): `design/w14s2-plan-coverage.tsv` C077 still carries the old "Its CreatorCannotSpend refusal (W-LOUD) has no override … Other refusals retain" text that FIX §1.11 removed from `SPEC_w14_stage2_plan_analysis.md` L478; the gate's list does not cover the tsv. Only the hand-run `plan-fixed-excision-gate.sh` reads it (not CI), so nothing fails now; mark superseded or update.
- N1 (`fix155-wd-3`): `design/w14-tools/stage2probe.py:16` comment "the full W-LOUD rule, refused (exit 1)" and spec L35275 (build-impact c2 note, "so W-LOUD refuses it: the run gains `--accept-creator-cannot-spend`") are history that reads as live behaviour; gate stage b's OLD list does not reach them. Add "(history, before E69)" or leave.
- N2: t10 equivalent mutant (duplicate warning) is hidden by `common.rs` dedup, so no test pins "once" for the library `warnings` vec itself; fine since stderr is what users see.

0C/0I/2M/2N
