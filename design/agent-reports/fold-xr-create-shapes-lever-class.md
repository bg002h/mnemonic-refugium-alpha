# Fold of the architect lever-class texts into mr#178

Branch fix/xr-create-shapes, base ab1abc5d. Diffs applied: lever/rows.rs.diff, lever/code.diff, lever/texts.diff.

## Step 1 (RED, rows only)

```
     Summary [   0.220s] 7 tests run: 3 passed, 4 failed, 3451 skipped
FAIL [   0.096s] (3/7) mr-cli::cli_tests fj3_nofp_letter::fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_shared_letter_refusal_follows
FAIL [   0.130s] (5/7) mr-cli::cli_tests fj3_nofp_letter::fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_rule_refusal_follows
FAIL [   0.148s] (7/7) mr-cli::cli_tests pr45_build::pr45_upgrade_record_no_fp_known_lever_withheld_where_rule_refusal_follows
FAIL [   0.211s] (6/7) mr-cli::cli_tests fj3_nofp_letter::fj3_nofp_letter_upgrade_hot_no_fp_known_lever_withheld_where_rule_refusal_follows
```

Commit 691b7978: Rows: the --no-fingerprints clause is withheld where upgrade refuses the flag (RED)

## Step 2 (GREEN)

```
cargo fmt --all --check: no output (exit 0)
     Summary [   0.200s] 7 tests run: 7 passed, 3451 skipped
```

Commit 3e60314b: Fold architect lever class: the clause asks the flag run itself (GREEN)

## Step 3 (checks)

```
clippy -D warnings: exit 0, 0 warnings
trace-quote-check: 4598 rows with a Quote column: 3927 quote spec text, 671 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
trace-runs-check: 857 printed-command rows (listed "printed"): 227 run a printed command, 629 run nothing printed, 1 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 66 rows listed "not printed"; 0 stale rows entries; advisory check: 897 rows flagged (144 by their quote, 272 by a run note, 480 by a hint, 554 by their test), 0 not listed; 0 unparsed
xr-create-shapes-fix-gate text: text: PASS
suite:      Summary [ 177.965s] 4707 tests run: 4707 passed, 34 skipped
```

## Commits

- 691b7978 RED rows
- 3e60314b GREEN fold
- report commit: this file (see git log)

## STOPs

none

0 / 0 / 0 / 0
