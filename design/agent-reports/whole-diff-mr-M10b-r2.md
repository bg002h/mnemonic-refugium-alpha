# Whole-diff review r2: confirmation of the M10b fold

- **Worktree:** `/home/claude/wt/mr-m10b`, branch `m10b-floor`
- **Fold commits:** `e10bfd0` (the r1 report), `f27e01c` (RED), `2a79c4f` (GREEN), `0cc6128` (docs)
- **Diff reviewed:** `git diff e6d9490..0cc6128`
- **Spec:** `9c0dc44`
- **r1 report:** `design/agent-reports/whole-diff-mr-M10b.md` (AMBER: 0 Critical, 1 Important, 2 Minor, 2 Nit)
- **Reviewer:** the r1 reviewer, 2026-09-29

## Verdict

**GREEN: 0 Critical, 0 Important, 0 Minor, 1 Nit.**

- Every r1 finding is fixed.
- The "a decided mismatch prints nothing" reading matches §5c L5689-L5698, read together with the same guard's forward half and §7's letter rule.
- The new path puts no secret material into errors or prints.
- No test was weakened and no vector moved.
- Every gate passes.

## Gates

Each gate ran once with its output captured. nextest is absent, so the test gate is the CLAUDE.md fallback. All gates exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 801 passed, 0 failed, 2 ignored |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK |
| The 49 `m10b_` TRACE names (48 plus `m10b_hotcold_reverse_sibling_keys_refused`) | 49 of 49, each exactly once `ok` |

## r1 findings

| r1 finding | Status | Evidence |
|---|---|---|
| **I-1** The reverse guard ignored `--sibling-keys` | **Fixed** | See below. |
| **m-1** The `--hot-on` hint at a split floor | **Fixed** | `hot_on_hints` now also requires that no other history input at the history floor names a different child ("the one at the history floor"). `m10b_hoton_hint_print` gains r1 probe 6 (T 24/2, V 12/2: no hint). Two cards naming the same child at the floor, one device, still both get the hint, which is right: each is at the floor, and `--hot-on` of either passes. |
| **m-2** Incomplete vector list | **Fixed** | `mr-m13a-history-wiring` now states the rule (r42 M-4: `--first-hot-child <parent>` is implicit in every `--hot-child` vector with no other history input for that parent, except where its refusal precedes the history check), not a list. It also tells M13a to pass seeds by stored seat to `cross_card_guard`. |
| **n-1** The `fingerprints` field doc | **Fixed** | It now says TLV only, with `--sibling-keys` as xpubs. |
| **n-2** E44's kit-note placement wording | **Fixed** | E44 now says "after the parent-fingerprint line, before every line spec PR 7's placement rule orders". |

**I-1 evidence.** `cross_card_guard` gains `seeds: &[Option<&Seed>]` by stored seat. In the reverse half, each cold seat of this card is decided in this order:
1. **Fingerprint:** when both the seat's and the child's are known. The child's comes from the given card's hot seat in its Fingerprints TLV.
2. **Derivation:** otherwise, this card's seed for that seat is derived at the given card's hot-seat path and compared with the card's `--sibling-keys` xpub there, by public key and chain code, so the network does not matter.
3. **Undecided:** if neither route applies, the result is undecided.

A match refuses with `SeedIsSiblingHotChild`, with no override. A decided mismatch is silent. An undecided seat whose letter matches gets the letter-only print.

The new row `m10b_hotcold_reverse_sibling_keys_refused` is r1's probe 1. It failed at RED (the letter-only print) and passes at GREEN. It also covers:
- another seed of that letter, decided not the child, with no print;
- a plate seat (`None`), which keeps the letter-only print.

The forward half is unchanged, and it already had the xpub route.

## The "mismatch counts as decided" reading

§5c L5689-L5698 says:
- `create` refuses "a seed of this card whose master fingerprint matches that child (the child's fingerprint from that card's Fingerprints TLV or `--sibling-keys`, or, with the parent given, by derivation)";
- it prints only "when no fingerprint is available and only the letter matches".

`--sibling-keys` carry xpubs, not master fingerprints. So the only way to use them, as the fold's E44 bullet says, is the key comparison at that card's path. That is exactly how the spec's other `--sibling-keys` tests work:
- §7 L7913-L7918's letter rule decides "by master fingerprint (the sibling's Fingerprints TLV), or by xpub (`--sibling-keys`, derived from this card's seed at the sibling's path)", and prints only "when neither decides and only the letter matches";
- the forward half of this same guard prints only "when only the letter matches and no fingerprint decides" (L5685-L5688).

A derivation that shows the seat's seed is **not** the child has decided the question. The letter-only print exists to warn when the answer is unknown, so silence on a decided mismatch is the consistent reading.

The fingerprint-first order cannot let a mismatch hide a match. Both routes compare the same seed with the same child, so when both are available they agree.

## Secrets on the new path

None. The new path calls `Seed::xpub_at` (`seeds.rs:563`), which:
- builds the master `Xpriv` and the derived child `Xpriv`, and `erase`s both;
- returns only the `Xpub`.

Its error is `Error::Derivation(e.to_string())` from rust-bitcoin's bip32 error, which carries no key material.

The refusal `SeedIsSiblingHotChild` carries only a letter, the set id, the length and the index. The letter-only print carries the letter, set id, child path and device name.

`seeds` is borrowed and never stored, and `Seed`'s `Debug` stays redacted. The comparison touches only public keys and chain codes.

## Regressions and test integrity

- **Removed test lines:** only the `cross_card_guard` call sites gaining the new `&[]` argument (in `m10b_hoton.rs` and `corpus_m10b.rs`). No assertion was removed or loosened.
- **Vectors:** none changed (`git diff --name-status … -- tests/vectors` is empty). The corpus generator passes `&[]` for seeds, so the committed reverse vector keeps its TLV and letter-only cases, byte-identical (`m10b_corpus_committed` passes).
- **Test count:** 801 = 800 + the new row. Every M10a row and every other M10b row still passes.

## Findings

### Critical

None.

### Important

None.

### Minor

None.

### Nit

**n-1. A reverse-half seat whose fingerprint is unknown but whose seed is passed is never decided by fingerprint.**

In `history.rs` around line 932, the fingerprint route needs `seat.fingerprint`. When that is `None`, the given card has only a TLV fingerprint (no `--sibling-keys`), and `seeds[i]` is `Some`, the seat falls to the letter-only print. Yet `seeds[i].master_fingerprint()` would decide it.

In practice `create` fills every seeded seat's fingerprint, so this should not arise.

Fix: use `seat.fingerprint.or_else(|| seeds.get(i).copied().flatten().map(Seed::master_fingerprint))` as the seat's fingerprint.

## Housekeeping

- No worktree file was edited except this report.
- Builds used the workspace `opt-level = 2` profiles, never `--release`, and nothing was built under `/tmp`.
- `target/` and `/home/claude/scratch-m10b-r2/` are deleted after this report is written.
- This report is uncommitted.
