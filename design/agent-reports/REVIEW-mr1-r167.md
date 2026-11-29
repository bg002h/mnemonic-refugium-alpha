# REVIEW-mr1-r167: re-check of the r166 fold (journeys round 5 spec items)

Read-only re-check of the uncommitted `git diff` of
`design/SPEC_refugium_mr1.md` against `REVIEW-mr1-r166.md`. Line numbers
are from the working-tree spec.

**C / I / M / N = 0 / 0 / 1 / 2**

## r166 findings: fold check

- **M-1** (tail not scoped to passphrased seeds): fixed in the label
  (L7803-7810: "for each such seat a seed with a passphrase fills") and
  in Build impact (6) (L4122-4123). Status (6) body was not mirrored (N-1
  below).
- **M-2** (return to its kit; extra plate may not exist): half fixed. The
  extra plate is now conditional ("if the creator kept one", L7809), but
  "returned to that kit afterwards" (L7812) and status (6) "to be returned
  to its kit afterwards" (L4057) remain. See M-1 below.
- **N-1** (sealed print order): fixed (L10838-10843 reads "retire it and
  put the (0, 0) md1 card ... into the bag ..., else put that copy there").
- **N-2** (`member` "a lost cold seat's"): fixed (L13877-13882 now "a card
  whose child was not on the lost device").
- **N-3** (dangling "and marked"): fixed (L12534-12540: the marking sits
  after "keep with this kit", before the card; parentheses balance).
- **N-4** (Build impact (3) else-branch): fixed (L4108-4112 "else that
  copy put into the bag as the re-mint input").
- **N-5** (orphans): the status "kit's" and §6 "(Keep"/"`upgrade`,"
  orphans are partly reflowed; two short lines remain (N-2 below).

## Minor

### M-1. The label still says the borrowed plate goes back to "that kit", wrong for the creator's extra plate (§5c L7809-7813; status (6) L4056-4058)

The label offers three sources: "the creator's extra plate of it if the
creator kept one, or the mk1 plate of it in a helper's, a co-signer's or
another kit that holds one, returned to that kit afterwards". An extra
plate is "not a kit plate" and lives beside another seed's ms1 plate
(§5c *Extra plates*, L8010-8016), so "that kit" is wrong for it and has no
antecedent when the plate came from the creator's extras. Status (6) says
"to be returned to its kit afterwards" with the same flaw. r166 M-2 asked
for "return it to where you took it from".

**Fix.** Label: "..., and return the plate to where you took it from
afterwards". Status (6): "to be returned to where it was taken from".

## Nits

### N-1. Status (6) body does not carry the passphrase scoping (L4054-4060)

Build impact (6) and the label say the tail speaks only to seats a
passphrased seed fills; status (6) still says "for each own seat the card
does not key the label names it and sends the heir to that seat's mk1
plate". Add "that a seed with a passphrase fills" (r166 M-1 asked for the
mirror in status (6)).

### N-2. Two short lines remain in the diff

- "declared" alone on L9414 (between "the child's own words," and "with
  `--child`").
- "the bag" alone on its line in status (3) (L4067-4068).

No added line exceeds 74 characters (checked on every `+` line of the
diff). No gendered pronouns in added lines.

## Checked and found sound

- Label quotes and brackets: the opening `"sealed:` closes at
  `passphrases])"`; the `[; ...]` tail sits inside the passphrase
  parenthetical and balances.
- The sealed per-heir print, the general `upgrade` line, the executor
  print and status (3) agree; Build impact (3) matches both branches.
- `member` limit note agrees with `create`'s third compromised form and
  with status (9) and Build impact (9).
- Re-mint note: marking, printed md1, bits-only alternative and "never an
  old md1" read in order; no contradiction with the §6 kit-keeps rule.
- "No wire change" holds; the status review list includes r166.
