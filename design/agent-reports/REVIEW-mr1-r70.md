# REVIEW-mr1-r70 — re-check of the r69 fold (E48, uncommitted)

Scope: the current `git diff` of `design/SPEC_refugium_mr1.md` against
`8db2fe2`, compared hunk by hunk with the diff r69 reviewed; the "r69
fold" section of `design/agent-reports/FOLD-e48.md`; build `ac195bd`.
Line numbers are the working tree's.

**Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit.**

## Checked and found right

- **I-1 (the vectors sentence), §7 L8248-8251.** It now reads "The
  build runs every `create` and `upgrade` vector off mainnet (plan D7).
  A vector's network changes its paths' coin type, its addresses and
  extended-key versions, its tip anchor, and a mainnet tip-check
  refusal into a warning (below); its seating, verdicts and refusals
  otherwise stay the same (E48)." Each clause matches the spec:
  - **What the network selects.** The following sentences list the
    address format, the xpub/tpub serialisation, the tip anchor and the
    coin type.
  - **"Off mainnet the height/time check only warns"**: same paragraph.
  - **The mainnet tip check is a refusal.** It refuses "a tip whose
    height is below the anchor's", and the anchor-age refusal names
    `--accept-tip`, so "a mainnet tip-check refusal into a warning" is
    exact.

  Status item (p) mirrors the sentence word for word, tagged r69 I-1.
- **m-1 (`export`'s exit code), §7 `export` L9876-9878.** It now reads
  "(exit 1: unlike `member` and `address`, not in E45's closed list;
  *default*, E48)", which matches `export.rs:207-211`
  (`Failure::fail`). E45's closed list is unchanged, so the two verbs'
  codes are now stated, not implied. Status (m) and Build impact (4)
  ("keeps that refusal, exit 1, for a card with an unkeyed seat") say
  the same.
- **Removed lines.** There are 36, the same set checked at r68 and r69.
  The r69 fold changed only lines this fold added (plus the re-wrap of
  two status lines), so nothing is dropped. The added lines over 84
  columns are the synopsis lines only (`upgrade`, `member`), in the
  synopsis style.
- **Final scan of the whole diff.** No new inconsistency between:
  - the status entry (a)–(t) and Build impact (1)–(7);
  - §2's scoped requirement;
  - §4's witness and rule rerun;
  - §5c's vectors (r21 I2, r24 M1, r39 I-1);
  - §6's sweep trigger, tie rule and prints;
  - §7's vectors paragraph, E45's closed list, and `member`, `address`,
    `export` and `upgrade`;
  - §7a step (3).

  No reading contradicts an owner ruling.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

None.
