# Spec batch 1: author's report

PR 81 (draft, `spec/batch-1`), spec commit `a906fc79`, base `69014623`.
Items: (1) the address shape summary (option 3), (2) the shape-0 sweep
notices, (3) the root-shaped manual lint (option 1), (4) the no-role row
of "When create refuses a root" (added mid-task), plus a FOLLOWUPS-only
closure of `mr-fold-i-root-mode` (added mid-task).

## Gate results (all machine-run, 2026-10-11)

- Trace quote check on this PR: `3649 rows … 0 new, 192 allowlisted; 0
  stale allowlist entries; 0 unparsed`. With the plan's 11 B1 rows applied:
  `3660 rows … 3040 quote spec text … 0 new`. No row stranded, so no
  allowlist entry.
- The whole plan applied end to end with `scripts/plan-edits.py` (from PR
  79) in a scratch worktree at `69014623` plus this PR: R 6 edits, the
  TRACE count script (Total 3028 → 3039), RED `11 tests run: 2 passed, 9
  failed`, G 5 edits, GREEN `11 passed`, B 3 and C 4 edits; `cargo nextest
  run --locked` `3721 passed, 32 skipped`; doc, fmt, clippy `-D warnings`,
  vendor freshness clean (toolchain 1.85.0, clippy 0.1.85).
- One gate catch fixed before commit: the first draft of edit G2 carried
  diff residue and failed to compile.
- Item (4): the help pin `fi_help_prints_the_thirteen_procedures_word_for_word`
  fails with the spec row alone and passes once `root_procedures.in` has it;
  `fi10_pointer` 22/22.
- Toolkit (extract of `4d703bb4`): T 14 edits; the self-test `OK: 16 cases`
  under gawk and `gawk --posix`; chapter scan exit 0 (headroom: words 8/22,
  coins 8/237, dice 5/92, ms1 19/75); markdownlint (after fixing an MD038
  in T2), cspell, lychee clean; `lint.sh` step 7 passes; its other 12 FAIL
  lines match the unmodified extract (a newer local `mk`, lychee). Each
  threshold mutated by one: the self-test caught every mutation.
- The BIP-39 list's SHA-256 `2f5eed53…dbda` matches bitcoin/bips
  `bip-0039/english.txt` (fetched) and the bip39 2.2.2 crate's list.
- Not covered: Core regtest; whatever the readings and create-speed builds
  move (the plan's step 0 re-checks every citation and block); the `gh`
  steps; the review brief.

## Choices made

- The summary describes member (e, s) from `Evaluator::member_count`, its
  top-level `or` and tap tree flattened as `row_paths_line` does. The
  wording is spelled out in full in spec §7 and in the plan's §2 table.
- It prints before the address line, so the address stays last. Its line
  holds the shape label, so `prefix_out_from` leaves it alone. It is
  compatible with the readings build's re-pinned
  `fi_shapes_address_weaker_shape_line`: the summary names no other
  shape's id.
- I kept the phrase "`address --shape k` prints no weaker-shape line" in
  §3, so the readings build's re-quote still matches.
- Item (2) has no spec text (the FOLLOWUPS entry owed none); the
  "shape <k>: " prefix is the plan's.
- Item (4)'s row went into `root_procedures.in` in this PR. Otherwise the
  help pin would fail on the next code PR, since CI skips design-only PRs.
- Found while grounding (filed, not fixed):
  `mr-address-compromised-shape-seats`. `address --compromised` indexes the
  card's letters with a shape's own `@j`. Measured through
  `row_paths_line` on J3, not end to end.
- Merge-order hazard: the readings plan's step 0 refuses a moved spec or
  `crates/`, and its edit B9 rewrites the `mr-fold-i-root-mode` Status line
  this PR closes. So this PR should merge after the readings build, and
  the rebase keeps the closed form.

## Decisions for Brian (proposed defaults)

1. Wording: `shape <k> (id <x>) spending paths at (<e>, <s>): <path>; …`,
   letters, `2 of B, C, E`, `after height N`, `… blocks after each deposit
   confirms`, ` now`.
2. Stream: stdout, just before the address line; never on a refusal.
3. When: every `address` run on a card with K ≥ 2 shapes, with or without
   `--shape`; never on a one-shape card.
4. Multi-path shapes: every path, in script order; an unspendable `tr()`
   key is omitted.
5. Role: seat letters, because the card records no roles (alternative:
   `@i`).
6. Values: the member's own (epoch-shifted, row applied); no date for
   heights; `open` locks omitted.
7. (2): `shape <k>: ` on every qualifying shape, shape 0 included, when
   K ≥ 2; the horizon line only for later shapes that have an epoch axis.
8. (3): thresholds 22 words / 237 flips / 92 rolls / 75-character ms1; the
   list committed and pinned.
9. (4): the label "The mask refusal, no-role (…)", steps "3, then 5, 6",
   in `mr --help` now.
10. Merge order: after the readings build.
11. `mr-address-compromised-shape-seats`: batch 2.

## Addendum (2026-10-11, after the owner's rulings)

- All eleven defaults ruled as proposed, except (11):
  `mr-address-compromised-shape-seats` moves into batch 1 as item (5). The
  spec entry, the plan (§3 *Rulings*) and the PR body record the rulings.
- Item (5): the letters were already decided by the spec (the seat map's
  letters, by card seat), so only the shape-without-hot-seat case got new
  text: the compromised text, marked *default*, and left as an open
  question for the owner. Its three RED rows fail on master's code at
  slot 1 (wrong letters; compromised where retired is due; retired where
  no hot seat exists) and pass at GREEN.
- Re-earned gate (commit `317870c4`): RED 14 run, 2 passed, 12 failed;
  GREEN 14/14; nextest 3724 passed, 32 skipped; clippy, fmt, doc and
  vendor clean; trace check 0 new (3663 rows with the 14 B1 rows).
