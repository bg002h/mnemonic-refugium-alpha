# directfix mr#160 Windows CRLF in w14s3_cli

Cause confirmed: `rows()` in crates/mr-cli/tests/w14s3_cli.rs searched the included spec for "\n## 9. " and "```text\n"; with CRLF none match, so 10 gate rows panic "no section-9 row".

Choice: normalise in the test (`SPEC.replace("\r\n", "\n")` at the top of `rows()`), not a `.gitattributes` eol=lf entry. Why: it matches how tests/all.rs, fi10_pointer, m12_fold_e45 already tolerate CRLF in design docs, and it holds under any checkout (autocrlf, zip download), whereas .gitattributes only governs git checkouts and would need a new per-path entry.

Other parsers: every other reader of a doc/source added or changed on this branch uses `.lines()` (CRLF-safe: fi10_pointer spec_block, w14s3_root typed.rs) or reads eol=lf vectors. No other fix needed.

RED (spec converted to CRLF in place, nextest -p mr-cli --test cli_tests w14s3, log /scratch/cache/mr160-crlf-red.log): 28 run, 18 passed, 10 failed, "no section-9 row <name>".
GREEN (same CRLF spec, fix applied): 28 passed. LF spec: 28 passed. The CRLF spec edit was reverted (git checkout), not committed.
No new test added (a new test name would need a TRACE row, an undecided point); the RED/GREEN is the CRLF scratch run.

Full local CI, all exit 0, logs in /scratch/cache/mr160-ci/: fmt, clippy -D warnings, nextest --workspace --locked (4548 passed, 34 skipped), cargo doc -D warnings, ci/code-docs-check.sh, trace-quote-check.py, trace-runs-check.py.
Pushed build/w14s3 head 89b0dbe0169372314088009d410b59883dd2965d. Not undrafted; .github untouched.

Counts: Critical 0, Important 0, Minor 0.
