# Whole-diff recheck: spec PR 54 build, review r1 fold (86a73398; toolkit 48c14d9)

## What was verified
- `git show 86a73398` and toolkit `git show 48c14d9` read in full.
- `cargo test --locked -p mr-cli --test pr54_build`: 3 passed (nextest is not installed here).
- Scratch mutation 1 (M-1): deleted `&& !consents.accept_deadline` from the only-`open` branch of `crates/mr-codec/src/handout.rs`. `pr54_address_open_lock_deadline_open_test_passed_after_only` failed at the new assertion (pr54_build.rs:185); the nested row still passed. Restored.
- Scratch mutation 2 (N-3): changed `already past` to `already gone` in `guard.rs`. Both the after-only and the nested rows failed, so the pinned line guards. Restored.
- N-1: "why: in an open member" is `Guard::Open`'s why text (`guard.rs` L229) and appears in the `m11_golden__address_open_refused.snap` stderr in the open-test-refused case. The `lacks` can therefore fail, unlike the old `guardrail: open`, which no output printed. The refusal here goes to stderr, where `lacks` looks (same stream as the snapshot).
- Manual (toolkit 48c14d9): the added sentence matches the real text. The coin-type string is `this card's origin paths carry coin type 0' (mainnet), but --network is signet: …`, and the test asserts `warning: card <c> [<d8>]: ` once per card, with the one-card run untagged. The `[5bdd396d]` digest is an illustrative value that already occurs elsewhere in the chapter (L3031, L3056). The sentence says "once per card", as the test does.
- TRACE: the row text and the "Review r1 fold" note match the code and tests (the M-1 guard check is reproduced above; N-3 covers both rows through the shared helper). The counts table was parsed by script: 21 phase rows, each Rows = D+P+W+O+F+V+A; column sums 2295/99/696/125/521/226/213/415 equal the Total row. No row added, renamed or retired.
- `git status` clean before and after (mutations restored); only this report is new.

## Critical
None.

## Important
None.

## Minor
None.

## Nit
- N-1's `lacks` was not mutation-run (it would need the open test to refuse while NOTE_PASSED prints, which is not producible). Its failing capability rests on the snapshot evidence above, which is sufficient.

## Verdict
GREEN, 0 Critical / 0 Important / 0 Minor / 1 Nit. M-1, N-1, N-2 and N-3 are each truly fixed. M-1 and N-3 mutations fail as intended; the TRACE note, manual wording and Total 2,295 are accurate.
