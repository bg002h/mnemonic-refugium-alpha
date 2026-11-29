# Fold of whole-diff s2 into the `api::first_receivable_epoch` build (test-only)

Worktree /scratch/cache/wt-mr-build-first-epoch, branch `build/api-first-receivable-epoch`, base 0b422a32.
All three findings are folded. (An earlier version of this report stopped on I-2; the coordinator then
settled both points: the test asserts the failure equals `address`'s, and the fixture is the builder's.)

## Folded
- I-1: `api_first_epoch_card_warning` (F217 card, step 4), from the reviewer's diff.
- I-3: `api_first_epoch_chain_value_follows_first_card` (D then A, A then D, at 1,255,681 / 2,349,677,400), from the reviewer's diff.
- I-2: `api_first_epoch_chain_warning_refused`, written here. Dropped the reviewer's draft of that name (it used unrelated sets).
- TRACE: three APIFE rows (the I-2 row quotes step 2's outcome sentence "the code and text `address` gives for the same card, chain, shape and tip"); APIFE 13 -> 16; Total 3,736-base 3,749 -> 3,752 (A 525 -> 528). No `trace-runs-rows.txt` line needed (runs checker passes).
- Spec section 3.10: test list 13 -> 16 rows, TRACE-block text (16, n + 16, 3,752 and 528), RED rows ("sixteen tests", "16 tests run"). The spec gate has no count check; it passes (175/175, self-test 5/5).
- FOLLOWUPS: `rw-receive-first-epoch` owed text notes sixteen; nine new `deferred-minor` entries:
  `first-receivable-epoch-past-slot-end` (s1 M-1), `first-epoch-s1-m2-doc-comment`, `first-epoch-s1-n1-min-lead-doc`,
  `first-epoch-s1-n2-empty-card-text`, `first-epoch-s1-n3-days-only`, `first-epoch-s1-n4-followups-closure-commit`,
  `first-epoch-s2-m1-accept-tip-untested`, `first-epoch-s2-m2-none-warnings-exact`, `first-epoch-s2-n1-red-command-jobs`.

## I-2 fixture
S2 is a second successor of A, built with the section's `make_S` recipe changed in one seed:
`mr create --network signet --supersedes A_CARD --no-other-addenda --replace @1 --word1 @1=gas --role alice=creator:B --role bob=heir:G --height 330000 --time 1794268800 --no-other-cards-on-these-paths --keys <S_KEYS' @0> <@1 of the gas seed at m/270028'/1'/33'> --seeds "bacon x24,gas x24"`.
Seeds: bacon and gas (existing signet fixture seeds, 24 words each), A's shape (two seats, `or_d(pk(@0),and_v(v:pkh(@1),after(..)))`), seat @1 replaced by gas instead of flag. Set id d6db4b065f4eefa8, card digest 8cd2d65c637947e5. The gas @1 key was derived by a throwaway script (not committed; it reproduces S_KEYS' flag key 8c7e2500/.../33' tpub exactly). Roles, tip time and height do not change the card (tried), so only the replaced seed makes a distinct sibling.
The chain S with `--card` A, S2 produces AT7: "mr: two successors of card 2b69ebdc6a83abfc: 01adf5b910d2351e and 8cd2d65c637947e5; a set has one live chain: ..." and `Chain::read` succeeds (the plant below turns the refusal into a value, which a read error could not). Given S2 without A it is a read error ("card 01adf5b910d2351e names card 2b69ebdc6a83abfc, which was not given"); the test gives A.
The test asserts: `result` is `Err`, code 1, value `None`, the AT7 line in stderr, `io` stderr empty, and `api::address` on the same cards has the same failure code, message and stderr. S2 is not in the spec gate's fixtures (the gate runs `mr`; S2 is test-only), and the test list row says how it is made.

## Can-fail (scratch worktree for I-1 and I-3, the branch worktree with the edit reverted for I-2; logs in /scratch/cache/build-first-epoch-logs/fold-s2/)
Command: `cargo nextest run --locked -p mr-codec --test codec_tests -j 8 --no-fail-fast -E 'test(/(^|::)api_first_epoch_/)'`
- I-1, step 4 loop emptied (`.take(0)`): `FAIL ... api_first_epoch_card_warning`; `15 tests run: 14 passed, 1 failed` (before I-2's test existed).
- I-3, `set_evaluator(&cards, cards.len() - 1, ...)`: `FAIL ... api_first_epoch_chain_value_follows_first_card`; `15 tests run: 14 passed, 1 failed`.
- I-2, `ChainUse::Refuse` -> `ChainUse::Warn` in `first_receivable_epoch` only: `FAIL ... api_first_epoch_chain_warning_refused`; `16 tests run: 15 passed, 1 failed` (plant-i2.txt; reverted with `git checkout`).
- GREEN at head: `16 tests run: 16 passed, 1228 skipped`.

## Gate (final head; files under /scratch/cache/build-first-epoch-logs/fold-s2/)
- nextest workspace `--all-features -j 8` on the final code head: 4574 tests run: 4574 passed, 34 skipped (4571 before, +3).
- `cargo fmt --check` clean; clippy `-D warnings` clean (after one `expect_err` fix to the new test).
- test_trace_quote_check, trace-quote-check (0 new), test_trace_runs_check, trace-runs-check (0 new, 0 stale): pass (run on the docs commit; the later commit changes only test code).
- spec gate `GATE: PASS (175 of 175 checks pass)`; `--self-test` `SELF-TEST: PASS (5 of 5 plants caught)`.
- `bash scripts/api-stub-check.sh`: passed (cargo check, clippy and doc, 1.85.0).
- A first stub run during the concurrent clippy failure exited 101; rerun alone it passed.

0 C / 0 I / 0 M / 0 N
