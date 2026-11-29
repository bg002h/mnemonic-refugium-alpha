# REVIEW-mr1-r186: the parent's fingerprint, r185 fold (Q43)

C / I / M / N = 0 / 0 / 0 / 1

## Scope

The round's diff, `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` at
9f644f5 (branch `claude/project-thread-4ymwbf`), the fold of
`REVIEW-mr1-r185.md` (0 / 0 / 1 / 3). Sites read in context: the
status entry (~L4495-4585, items (2), (4), Build impact (3), tests,
review list); §5c checks (e), (f) (~L10547-10575), *The parent's
fingerprint* (~L10640-10712); §7 `create` closing checklist
(~L13876-13900); §7 `verify` parentage form step (1) (~L14625-14690);
§9 Q43 (~L17440-17470); the seat-map refusals (~L7903-7916, label
(P)). Checks run: `git diff HEAD~1 | grep '^+' | awk 'length>75'`
prints nothing (every added line <= 74 chars); no gendered pronouns
in the added lines; quotes, backticks and parentheses balanced in
every printed text the round touched (the two new step (1) texts, the
`--against` tails, the (f) test text); no stale "upgrade card with a
hot seat" wording left (grep).

## Status of r185 findings

- **M-1 fixed.** Step (1) now also refuses a field that differs from
  seed L, whatever the seats: with a non-hot seat of letter L
  carrying seed L's fingerprint, "`--hot-parent-fp <fp>` was mistyped
  here: seed <L> as given has master fingerprint <fp'>, which seat
  @<j> carries: rerun this check with `--hot-parent-fp <fp'>` or
  without it"; with no such seat, the field-rerun text, now "mistyped
  here or at the mint". §5c (L10697-10705), status item (4)
  (L4521-4533), Build impact (3) (L4549-4553) and §7 (L14633-14664)
  agree: seat fingerprint check with or without the field; field
  check when given; key check of the seats whose fingerprint is
  unknown, with or without it; `upgrade` tails keyed on `--against`.
  The order is consistent: a seat mismatch is caught first (re-mint
  text), then the field, then the key check.
- **N-1 fixed.** §5c L10644-10648 and status item (2) place `create`'s
  other seat-map refusals among non-hot seats (P, defined at L7913)
  before (e), so tests need one text.
- **N-2 fixed.** Status tests: seed L's own keys under `--hot` refused
  by (f)'s field text with no seat of letter L, and by (f)'s
  "... is seat @<j>'s (seed <L>) ..." text with seed L seated; the
  text matches (f)'s at L10565.
- **N-3 fixed.** §7 L14677-14683: the card does not say `upgrade`
  minted it, so the key-source variant and the "choose a parent"
  tails both follow `--against`, which the printed sitting command
  carries for an `upgrade` with `--hot` (checklist, L13884-13886).
  The status entry (item (4)) says the same.

## Findings

**N-1 (Nit).** §7 L14633-14664 and §5c L10644-10648: the lines of
the two reworded paragraphs break short (for example
"`upgrade`'s refusal of a" and "field is given, for each seat ...",
and "`mr`" alone at the end of a line), the leftover of in-place
edits. Cosmetic only; reflow at the next touch. Nothing else new:
no contradiction among §5c, §7 and the status entry, and "No wire
change" still holds.
