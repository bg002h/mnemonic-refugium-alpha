# Build report: FIX xr capacity lever (mr-11)

Branch `fix/xr-capacity-lever`, base d83ec24c (origin/master did not move), PR #179 (draft).

## Result lines
- Gate before code (text, red, green): all three PASS; R1 `1 test run: 0 passed, 1 failed, 3459 skipped` on base, G1 passed; after the code both `1 passed`.
- RED (45058f27): R1 `Summary [   1.079s] 1 test run: 0 passed, 1 failed, 3459 skipped` with `unexpected "--no-fingerprints`"` at m13b_upgrade_kits.rs:601:5; G1 `1 test run: 1 passed, 3459 skipped`.
- GREEN (87155a94): R1 and G1 each `1 test run: 1 passed, 3459 skipped`; trace-quote-check and trace-runs-check unchanged (0 new).
- Full nextest `-j 8` on the final code: `4709 tests run: 4709 passed, 34 skipped`; the gate `suite` stage: same counts, PASS.
- Exit 0: doc tests, fmt, clippy -D warnings, cargo doc, vendor freshness and its test, run-decision test, shared-ci sha check, code-docs check and test, pr-merge-check test, trace checks and their tests, W14S2 API inventory (10 rows). Logs in /scratch/cache/build-xr-capacity-lever/.

## Commits
45058f27 RED; 87155a94 GREEN; dcf95c31 design fold (P-3 resolved with 87155a94; M-1 P9 cell; M-2 section 11 sentence; N-1..N-4 filed as `xr-capacity-lever-r1-n1..n4`, deferred-minor, not fixed).

## Jobs not run
regtest (Bitcoin Core), Windows and macOS tests, mutation gate (by brief). `manual-mr` run locally: its mr checks pass, the lint ends FAILED at cspell ("Files checked: 0, Issues found: 0", local tool quirk, CI has no cspell); no manual change was due.

## STOPs
None. Note: the N entry headings (titles) are my wording from the report's N lines; the brief gave the form but not the titles.

C / I / M / N: 0 / 0 / 0 / 0
