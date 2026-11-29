# Whole-diff recheck: PR 51/52 Minors fold (commit 9212ca79)

Scope: r1 M-1..M-3, N-1..N-7 and r2 N-9, N-10. r2 M-4, M-5, N-8 and N-11 are out of scope (spec thread ruled `upgrade` takes create's open exception).

## What was verified

- Diff read in full (parentage.rs, pr48_build.rs, pr51_build.rs, TRACE).
- `cargo test --locked -p mr-cli --test pr51_build --test pr48_build`: 17 + 24 passed, 0 failed (nextest is not installed here).
- Mutation runs in a scratch copy of HEAD (deleted afterwards, own target dir):
  - parentage.rs reverted to 9212ca79~1: `pr51_sitting_passphrase_other_seed_position_refused_before_step_1` FAILS (16 others pass). The M-1 row is not vacuous.
  - `fills` forced false: `pr51_sitting_seated_seed_l_by_passphrase_not_asked_again` FAILS (only it). Guard row is real.
  - `fills` forced true: `pr51_sitting_no_seat_parent_once_more_refusals`, `..._passphrase_by_letter_passes`, `..._by_position_passes` fail (the pre-existing rows catch the other direction).
- TRACE counts table by script: every row's D..A columns sum to its Rows (all phases), Rows sum to 2,249, columns sum to Total 99/653/123/520/226/213/415. The fold's stated deltas (M11 355->359, M12 206->207) match.
- Test fn names: all 5 new rows exist exactly once as `fn` and exactly once in the TRACE table by exact name.
- Quotes: spec lines in TRACE are at spec 984a8297 (the build's merged spec; the working-tree spec has moved +203 lines, as for every older row). At 984a8297 all new/re-anchored quotes sit on their cited lines: L16434, L16484, L16449, L16483, L16546, L5439, L15705. Rows with a "§4 status" label now cite §4 lines.
- M-1 reorder: `--seeds`, `--keys` reads and `language_fold` now run before step (1). Letter-form and position-form refusals both precede the `--hot-key` checks and any prompt. The refusal prints only the seat position or letter, never the value; `PassphraseTwice` prints a position. The new rows assert absence of distinctive values (`pr51-leak-*`, `pr51-other`) and of PW.
- No printed text changed in `crates/*/src` (parentage.rs diff is reorder and comments only), so no toolkit manual mirror (45-mr.md) is needed. No flag changed.
- N dispositions: N-1 fixed (re-labelled, 364 WU re-anchored to L15705); N-2, N-3 fixed; N-4 not changed with a stated reason (spec has no text; listed under Spec gaps); N-5, N-6 recorded in the log; N-7, N-9 accepted as noted; N-10 bundling kept with a reason. M-2 attempted and reachable, pinned by a row. All consistent with the log.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

- N1. The reorder moves read errors of `--keys`/`--seeds` and `language_fold` refusals ahead of step (1)'s `--hot-key` syntax and path refusals (before, they came after). Spec §7 `verify` only fixes the position of the listed refusals; no row pins the order of those read errors against step (1). Harmless (no prompt, no secret), but unrecorded as a build reading.
- N2. TRACE row `pr51_sitting_two_passphrases_for_seed_l_refused` cites L16449 ("position or its letter, is taken in its place"), which does not state the refusal; the rule is build reading 11 (the log says so). A quote on a line that only supports it, not the rule itself.
- N3. `pr51_sitting_passphrase_with_hot_parent_passphrase_no_mismatch` asserts `asked(Q_AGAIN) == 0`, which holds trivially (the once-more ask is gated on `said_yes`); the refusal text assert is the real guard. Not mutation-tested for the two-passphrase row beyond its exact-text assert.
- N4. The M-1 row bundles three claims (order, no prompt, no echo) in one row; acceptable as one refusal rule, noted.

## Verdict

GREEN: 0 Critical / 0 Important / 0 Minor / 4 Nit. Every in-scope finding is fixed or recorded with a reason; the new guard rows fail under mutation; the counts table is consistent; no manual change needed. No background processes left running; scratch copy and extra target dir removed. Nothing committed.
