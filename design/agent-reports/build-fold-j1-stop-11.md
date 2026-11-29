# Build fold J slice J1: stop 11 (step 12, the toolkit manual edits do not cover the STOP 5 "card <n>: " prefix or the STOP 6 Q1 no-key text)

Written by the implementer. Head before this file: `cb501361` (step 11 close,
pushed). Steps closed: W, C, A, S, H, V, X, K, P (GREEN P `f6b5e609`; the
STOP 10 ruling is `96f04b1d`) and 11. Nothing of step 12 was run: no toolkit
worktree, no edits applied, no PR opened.

Stop rule: the brief ("at the toolkit manual step (12), confirm the STOP 5
`card <n>: ` prefix and the STOP 6 Q1 no-key text are covered; if the plan's
manual edits do not cover them, stop and ask"); also
`build-fold-j1-stop-6.md`, "Toolkit manual note (STOP 5 prefix)".

## Step 11 results (for the record)

`target/gate/close-out.txt`: nextest exit 0, `3931 tests run: 3931 passed, 34
skipped`; doc, fmt, clippy, rustdoc, vendor-freshness, trace-quote-check
(`0 new`, `0 stale`), its tests, both identity scripts all exit 0; J1 rows by
name `194 tests run: 194 passed`, TRACE 194 FJ1 rows; regtest (Core v31.1.0)
`31 tests run: 31 passed`. B1-B43 applied (43 edits), TRACE hashes and the
re-pins paragraph written, committed as `cb501361`.

## What was measured

Plan step 12 edits T1 to T13 (`design/PLAN_build_fold-j1.md`, "The edits of
step 12"), read in full against `origin/master` `68a4de1e`'s
`docs/manual/src/40-cli-reference/45-mr.md`:

1. STOP 5 prefix, accepted ruling: with `--card` given, a card read refusal in
   `read_chain_cards` carries the prefix "card <n>: " (positional card = card
   1). No T edit names it: grep of step 12's text for `card 1`, `card 2`,
   `card <n>`, `named by` finds only T11's old-text cell. The new `--card`
   rows (T5 create, T7 member, T8 address, T9 current, T10 child, and decode
   and verify through T6) carry only the build's `--help` text, which does not
   mention the prefix (`mr <verb> --help` checked for decode, verify, member,
   address, current).
2. T11 replaces `export`'s `--card` row (master line 4599), whose prose today
   says "With `--card`, a card that cannot be read ... is named by its place
   (card 2: the mr1 checksum does not verify ...), the positional card being
   card 1. A value may hold a string typed in groups ...", with the build's
   help text alone. That removes the manual's one statement of the prefix and
   of the typed-in-groups rule for `export` (the `export` code at
   `export.rs:745`, `:760` still prints the prefix).
3. STOP 6 Q1 no-key text, accepted ruling: when a policy seat's check is empty
   (the run lacks a used seat's key), `member --as policy` prints
   `seat @{c}: xpub text {xpub}` with no seat-check clause, and for a
   card-only seat the note ends at "by design" with no "; compare its seat
   check ..." clause (`member.rs`, the `Form::Policy` arm). The manual's
   `member` text (master line 2338-2339) says `--as policy` prints "on stderr
   each seat's xpub text and seat check"; no T edit touches that paragraph
   (grep of step 12's text for `xpub text` and `seat check` finds only lines
   268 and 275, the later-card kit text about `--seat-check`).
   The card-seat renumbering itself needs no manual change: the paragraph's
   "policy key @k = seat @c" map is as before.

## Options (no choice made)

For the prefix (items 1 and 2):
- A. Add a plan edit that restores the prefix sentence on `export`'s row
  (T11's new text = the help text + the existing prefix and grouping
  sentences) and adds the same sentence to the `--card` rows of decode,
  verify, member, address and current (table cells of the manual only; the
  help text stays word for word).
- B. Leave T11 as written and put the prefix in a prose paragraph of the
  `mr` chapter (one place, e.g. near "Card input"), naming every verb that
  takes `--card`.
- C. Drop the prefix from the manual; the help text is the contract.

For the Q1 no-key text (item 3):
- D. Add a plan edit to the `member` paragraph (master line 2338): "printing
  on stderr each seat's xpub text and seat check (the seat check is left out
  of a seat's note when the run holds no key for some seat the policy uses,
  and for a card-only seat the note ends at \"by design\")".
- E. Leave the manual as is (the sentence is true when every used seat has a
  key; the omission fails closed).

The wording of any new manual text is not mine to choose.

## State

Branch `build/fold-j1` pushed at the report commit. Not done: step 12 (toolkit
manual PR) and step 13 (draft PRs: mr + toolkit); no PR is open.
