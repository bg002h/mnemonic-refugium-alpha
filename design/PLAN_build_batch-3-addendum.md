# Build addendum: mr-batch-3 plan, review r3 I-1

**Why.** Review r3 LAST (`design/agent-reports/batch-3-plan-r3.md`, persisted `32fd43c6`; 0C/1I/1M/0N) found one expected output that fails as printed:
- The control (ii) of step 6c's `b3_rerun_tip_export_coin_warning_text` says "no "--height"".
- COIN0's `export` stdout holds "--height" in every run, so a whole-output `m11_common::lacks(&o, "--height")` fails at GREEN 6c.
- §9 then stops the builder.

The answer is the last round's, given before the build: the reviewer's fix text, applied to the plan in place.

**Measured at `32fd43c6`.** A scratch worktree with its own fresh target ran a probe test, then was removed. Runs: `mr export <COIN0> --network signet --seeds <the three m11 seeds>`, with `--height 323000 --time 1793000000`, with `--epochs 0..0`, and with neither.
- Each run: exit 0, "--height" once in stdout and 0 times in stderr. stderr holds the bare coin-type warning, whole.
- stdout's one hit is the heir file's line, `mr member <COIN0> --network signet --for-spend --epoch EPOCH --slot SLOT --height HEIGHT --time TIME --seeds "GIVEN_SEED_1,GIVEN_SEED_2,GIVEN_SEED_3"` (`export.rs:2426`). Batch 3 does not change that line.
- pr54's two-card run (`--epochs 0..0`): stdout holds "--height" 2 times (one heir line per card) and stderr 0 times. This is the step 6b leg that r3's fix text also scopes.

**Text changed** (`design/PLAN_build_batch-3.md`):
- **§5 Step 6c, `b3_rerun_tip_export_coin_warning_text` (ii):** "no "--height"" now reads "no "--height" on stderr only", with r3's reason: the heir file's line, once per run, today and after.
- **§5 Step 6b, `b3_rerun_tip_coin_warning_text`:** pr54's `export` leg follows r3's words. TRACE's "lacking "--height"" is the warning line's, not stdout's, so it is asserted on stderr only. The TRACE row itself is unchanged.
- **§3:** gains `mr-batch-3-plan-r3-deferred-minors` (r3 M-1, filed in FOLLOWUPS) as "not this build".

**Other absence assertions, checked.** I grepped the plan for "lacking", "lacks", "without" and "no "…"", across line wraps.
- The only others on an `export` run are `b3_rerun_tip_export_mixed_text` (ii) and the scoped "stderr without …" of 6c (i)'s rerun.
- `export_mixed_text` exits 1 ("nothing to export"), so it prints no heir line. r3 measured 0 hits in both streams and named it, so it is unchanged.
- `b3_rerun_tip_bare_verbs_text` (`lost-or-stolen`, `decode`): r3 measured 0 in both streams and named it, so it is unchanged.
- The `verify` rows' "lacking "--height"" (6b XM, step 5 HP) are unchanged: `verify` prints no heir file line, and `app/verify*` holds no "--height" text.

No row, script, allowlist or TRACE change.
