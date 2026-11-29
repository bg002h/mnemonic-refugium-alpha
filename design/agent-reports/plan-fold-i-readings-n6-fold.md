# Fold of r1 N-6: build plan for spec PR 76 (fold I readings), the step 1 filter

- **Finding folded:** `design/agent-reports/plan-fold-i-readings-r1.md` N-6. It was deferred as a Nit in the r1 fold (`plan-fold-i-readings-r1-fold.md`, FOLLOWUPS `mr-plan-fir-r1-n6`).
- **Reclassified blocking** by the coordinator under the "run what you print" rule. As written, steps 2 and 3 ran `cargo nextest run --locked -E '<the step 1 filter>' …`, and that command exits 94. The r5 fold record's gate had already measured this.
- **Fold commit:** `4e08f767` on `plan/fold-i-readings` (draft PR #79). `git diff 79354126..4e08f767` is the fold alone. Normal push.
- **Author:** Opus, the plan's author. The dispatch set high effort; that is not measured here.

## What changed

- **The four runs.** Step 2's runs (L483 arm S, L493 arm O) and step 3's rows runs (L588 arm S, L609 arm O) now carry step 1's filter, written out verbatim:
  `test(/(^|::)(fi_shapes_address_weaker_shape_line|…|fi_root_hot_parent_root_plate_note)$/)`
  This is the same string as step 1's own two runs. The plan now holds it 6 times and holds the placeholder 0 times. Nothing else on those lines changed.
- **Written out, not a variable.** A Bash call keeps no state from an earlier call (r1 I-2). A `FILTER=` defined in one block would therefore be empty in the next, while a literal string cannot be.
- **FOLLOWUPS.** `mr-plan-fir-r1-n6` is now `resolved` by the fold commit.

## Placeholder sweep

Every ```` ```sh ```` block of the plan was grepped for `<…>`. Apart from the four runs above, the only hits are step 3's `grep -n -e '<RED>' -e '<GREEN>' -e '<ARM>' …` (L547, L560). These are deliberate literal searches for unsubstituted tokens, not placeholders, so they were left as they are.

The `<…>` lines in the ```` ```text ```` commit-message templates are not commands either. The implementer fills them in from the logs, as the plan says.

## Gate

The four changed lines were extracted from the plan by line number and run as written. They ran in the r5 stand-in arms (`target/standins/r5/mr-fold-i-readings-{sonnet,opus}`, with RED, GREEN and close applied). The arms' base `1fb78e14` has the same `crates/`, `scripts/`, `vendor/`, `Cargo.lock` and TRACE trees as `79354126`.

| Run | Result |
|---|---|
| L483 (S), step 2 | exit 0; `Starting 9 tests across 5 binaries (3739 tests skipped)`; `9 tests run: 9 passed, 3739 skipped` |
| L493 (O), step 2 | exit 0; the same |
| L588 (S), step 3 rows | `rows exit 0`; the same |
| L609 (O), step 3 rows | `rows exit 0`; the same |
| `cargo nextest list --locked -E '<filter>'` on this branch | exit 0 (the filter parses; the RED rows are not on this branch yet) |
| `python3 scripts/trace-quote-check.py` | exit 0, `192 pieces: 0 new, 192 allowlisted); 0 stale allowlist entries; 0 unparsed` |
| `python3 scripts/test_trace_quote_check.py` | exit 0, `OK` |
| `python3 scripts/test_plan_edits.py` | exit 0, `Ran 3 tests`, `OK` |
| `plan-edits.py --check` | R 15, G 6, B 11 (with `--subst`) all apply, each exit 0 |

The logs are under `target/n6/` in the plan worktree.
