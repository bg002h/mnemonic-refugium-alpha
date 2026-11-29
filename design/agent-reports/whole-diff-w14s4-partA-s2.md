**⚠ 1 Important: the P/A/Q range ends of `mask_of_letters` and `mask_letters` are untested.**

# Whole-diff review s2 (tests-can-fail), mr#163 W-14 s4 Part A, head 93c2b649 (Sonnet, medium)

Scratch: /scratch/cache/whole-diff-w14s4-partA/s2/ (own CARGO_TARGET_DIR). Target worktree untouched apart from this report.
No fix commit is in scope for this round (this is the first whole-diff round; the diff is the builder's, Sonnet 5.5).

## Run and results

- A1 RED as printed (`cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'` at 27d531bd): `error[E0432]: unresolved imports ...` (7 items), "could not compile `mr-codec` (test "codec_tests")". Matches the plan.
- A2 GREEN same command at 93c2b649: `1 test run: 1 passed, 1224 skipped`.
- `plan-w14s4-gate.sh partA` as printed (MR = fresh build reporting `mr 0.1.0-alpha.1 (93c2b649)`, MR_REPO = my clone at 93c2b649, MR_BUILD_REV=93c2b649): 6 PASS, `RESULT PASS (partA)`. Matches the plan.
- Four older gates' `run doc` lines: with `/// A planted <n> tag.` appended to crates/mr-codec/src/app/root.rs, the plan's `eval "$(grep -m1 '^ *run doc ' ...)"` exits 101 (`error: unclosed HTML tag n`) for all four; clean tree exits 0 (checked on plan-w14s3-gate). Also ran each script's own `run()` function with its `run doc` line: each prints `FAIL doc`. All four fail as required.
- trace-quote-check.py and trace-runs-check.py pass (0 new misses).

## Mutants on app/root.rs against the row (18 planted)

Killed: NONE_WARNING byte, TOSS_RULE byte, ENGRAVE byte, `|`->`^` (the e2a95757 kill holds), shift 15->14 in mask_of_letters and in mask_letters, lower bound 1->2, `if mask == 0` inverted, none-form text, letters-form "PLAN" case, letters-form "P"->"O", passphrase ignored in screen_fingerprint_line, fingerprint line text/spacing.
Equivalent (ignore): `bytes().last()` for `.next()` (letters are single chars, "none" is filtered either way); `{fp:x}` for `{fp}`; `+ 0`.
SURVIVED, also surviving the whole mr-cli + mr-codec suite (4549 passed, 34 skipped, each):
- N1 `(1..=15).contains(l)` -> `(1..15)`: letter P no longer reaches the mask.
- N2 `(1..=15u8)` -> `(1..15u8)` in mask_letters: letter P no longer named in the letters line.
- N3 `(1..=15)` -> `(0..=15)`: letter A (not a seat letter) sets bit 15 (0x8000).
The spec gate (w14s4-spec-gate.sh) also passes against a build with N1+N2, so no second net exists.

## FGP, TRACE row, API inventory

- FGP: removing it from `FIXTURE_INPUTS`/`TEST_FIXTURE_TAILS` fails `fi2_scan::fi_root_scan_every_letter_a_phrase_is_listed` (1 failed of 3). Changing one tail character fails that and `fi_root_scan_flags_an_unlisted_or_misplaced_tail`. Holds.
- TRACE row `w14s4_app_root_texts_public`: renaming the test fn changes no output of trace-quote-check.py or trace-runs-check.py (the row is kind O, not a printed-command row, so nothing binds it to the test). Same for every non-printed row; see M1.
- The API inventory line in SPEC_mr_codec_api.md: reverting it to the base text leaves `w14s2-api-inventory.py --nextest-json` at `PASS: 10 W14S2API rows`; see M2.

## Findings

### I1 (Important): the B..P range ends are not asserted; three range mutants survive

crates/mr-codec/tests/w14s4_root_texts.rs:30-42 (and crates/mr-codec/src/app/root.rs `mask_of_letters`, `mask_letters`). The row names the mask helpers, yet no input uses letter P (lowest bit), A or Q (outside the range). A fault there prints a wrong "this plate names letters ..." line on a plate card (P dropped from the named letters), or sets a 16th bit. mr-cli's clap value parser hides it from `mr`, but mr-gui will call these helpers directly (the point of the move). Survival shown by N1-N3 above.

Fix (insert after the `["B", "B"]` assertion and after the `0x7000` assertion):

```
    // The ends of the B..P range: P is the lowest bit; A and Q name no seat.
    assert_eq!(mask_of_letters(&strs(&["P"])), 0x0001);
    assert_eq!(mask_of_letters(&strs(&["A", "Q"])), 0);
    ...
    assert_eq!(mask_letters(0x0001), "P");
    assert_eq!(mask_letters(0x7fff), "B, C, D, E, F, G, H, I, J, K, L, M, N, O and P");
```
Run as printed (`cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'`), observed:
- with the fix, unmutated: `1 test run: 1 passed, 1224 skipped`
- N1 `(1..15).contains(l))`: `1 test run: 0 passed, 1 failed, 1224 skipped`
- N2 `(1..15u8)`: `0 passed, 1 failed`
- N3 `(0..=15).contains(l))`: `0 passed, 1 failed`
(Diff saved at /scratch/cache/whole-diff-w14s4-partA/s2/fix.diff.)

### M1 (Minor): nothing ties the TRACE row to the test
Renaming or deleting `w14s4_app_root_texts_public` leaves both TRACE checkers silent (shown above). Same property as the other kind-O rows; the plan gate's A1 list check (`listed ... = 1`) is the only net, and it runs only in plan-w14s4-gate.sh.

### M2 (Minor): the API inventory line is not machine-checked
Reverting the SPEC_mr_codec_api.md `app/root.rs` line to the base text passes `w14s2-api-inventory.py`; the line can drift from the code unseen.

### M3 (Minor): partA's "moved items" grep omits the two new fns and is name-only
plan-w14s4-gate.sh partA greps `const (NONE_WARNING|TOSS_RULE|ENGRAVE)` and `fn (mask_of_letters|mask_letters)` only; a copy of `plate_letters_line` or `screen_fingerprint_line` redefined in mr-cli would pass. Unreachable today (they are new, not moved). Fails closed to nothing printed; owner: plan, not this PR.

### N1 (Nit)
Test comment on T14 uses `screen_fingerprint_line(&e, "")` vs the "ab" leg; fine, but the two fingerprints (3c69d3d5 / a7b59809) are not named for which passphrase in a comment. No action.

C / I / M / N
0 / 1 / 3 / 1
