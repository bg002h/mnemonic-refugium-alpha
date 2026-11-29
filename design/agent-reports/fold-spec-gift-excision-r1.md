⚠ I-2's anchor as the brief gives it did not match (`heir roles only.` followed by `7. Public API:`: count 0). Nothing was written at that point. The same sentence was placed at the real end of §14 item 6, the line before `7. Public API:`, with its text unchanged. Controller to confirm that placement.

# Fold r1 of the gift-excision spec review (PR 138): transcription

Author: Haiku, high. Branch `spec/gift-excision`, base fb3fbfcc, review head 9766ca48, fold head 514405c1 (pushed).

## Commits

| Commit | Fold | Result |
|---|---|---|
| c96d6d16 | Architect Q1 fixes 1-8 and Q2 (rename tests; prose) | Applied. Fixes 1-3 by `option-a.diff` (`git apply --check` first); fixes 4-8 by a count-checked script (each anchor count 1). Q2: no edit to the author report. |
| 793fd993 | I-1 (TRACE RG2 `erin=heir:H`, T6) | Applied |
| 40bed929 | I-2 (§14 item 6 sentence; FOLLOWUPS item (6)) | Applied; SPEC placement relocated (see ⚠) |
| 26c3d266 | I-3 (§14 item 3 parenthesis) | Applied |
| 514405c1 | M-1..M-4, N-1..N-4 | Eight `deferred-minor` blocks, slugs `gift-excision-r1-m1` .. `gift-excision-r1-n4`, owning phase `gift-excision build`. Each quotes its finding verbatim. Nothing folded. |

Judgement calls, for the controller:
- The `gift-excision-runs-owed` Surfaced line was replaced wholesale with the architect text; the label is kept.
- Fix 5 changed only the line wrap.
- The I-2 sentence in FOLLOWUPS item (6) follows the status period after one space.
- Fix 8's `; body to bob=heir:H` sits inside the parentheses of items (1) and (3), per ruling.
- I-3's wrap counts its line prefix, so no line runs past 76 columns.

## Gate on 514405c1

Full log is outside the repo. Each step ran in CI's form.

- `test_w14s2_fixed_inventory.py`: Ran 38 tests, OK, rc=0
- `--filter` and `cargo nextest list --locked ... -E "$filter"`: rc=0
- `w14s2-fixed-inventory.py --nextest-json`: "PASS: 14 TRACE obligations + 1 CLI companion; 67 coverage paragraphs; 49 existing tests" and "PASS: 15 compiled, correctly placed, non-ignored, selected tests", rc=0
- `test_w14s2_fixed_spec.py`: Ran 8 tests, OK; `check-w14s2-fixed-spec.py`: "PASS: seven exact texts, frozen history, 14 W14S2FIX spec/TRACE rows", rc=0
- `test_trace_quote_check.py`: Ran 22 tests, OK; `trace-quote-check.py`: "189 pieces: 0 new, 189 allowlisted; 0 stale allowlist entries; 0 unparsed", rc=0
- `test_trace_runs_check.py`: Ran 65 tests, OK; `trace-runs-check.py`: "616 misses: 0 new, 616 allowlisted; 0 stale allowlist entries", rc=0
- `w14s2-fixed-inventory.py` (trace.yml step): same PASS lines as above, rc=0
- `bash -n scripts/gate-w14s2-fixed.sh`: rc=0
- `scripts/w14s2-plan/test_inventory.py`: Ran 20 tests, OK. Its assertion pins `preserved_tests: 127`.
- `cargo nextest run --locked -E 'test(/w14s2_fixed_advice::/)'`: "13 tests run: 13 passed, 4521 skipped". The three renamed rows pass: `w14s2_fixed_epoch0_destination_runs`, `w14s2_fixed_epoch1_destination_runs`, `w14s2_fixed_seatless_creator_runs`.
- `cargo fmt --check`: rc=0

Not run: the full workspace nextest suite and the mutation gate. This fold changes spec, FOLLOWUPS and test names only, with no production Rust.

Counts: 15 gate steps, 0 failed; 8 architect fixes applied; 3 Important (I-1..I-3) applied; 8 Minor and Nit recorded as `deferred-minor`; 0 Critical.
