# REVIEW-mr1-r87: re-check of the r86 fold

**Counts: 0 Critical / 0 Important / 0 Minor / 1 Nit**

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md` and
`design/DRAFT_refugium_rotation.md` against REVIEW-mr1-r86 (0/0/1/4).

## r86 dispositions

- **M-1 fixed.** The draft's split note now reads: "a keyed card's stub
  check also accepts the template id (SPEC §2 "mk1 binding", §9 Q40), so a
  plate carrying it is neither set aside nor flagged there; the keyed-card
  cases of §5d (the rule keyed to the stub itself, the `--from-md1` case and
  the keyed P1 -> P2 case) are not yet re-read against that." The three
  named cases exist in §5d: the stub rule keyed to the stub itself (L503),
  the `mk encode --from-md1` case (L538) and the keyed P1 -> P2 test vector
  (L609-612). Grammar is sound and the note is its own paragraph.
- **N-1 fixed.** "(the words of child <len>/<i> of seed <letter>; they have
  no passphrase of their own)" removes the ambiguous "which".
- **N-2 fixed.** Status (c) and Build impact (3) now name the lock-up window
  test beside open, reorder and far-lock, matching §5; §6 now says `upgrade`
  neither runs "at epoch 0 on a row of slot 1 and up unless it is the first
  receivable epoch".
- **N-3 fixed.** The "including an epoch 0 `upgrade` tested before journeys
  r3" clause is gone from the §3 consent-bit text; no remaining occurrence
  of it. The §3 own-wallet text ("for `upgrade` not epoch 0 unless it is the
  first receivable one, journeys r3, §5") reads correctly.
- **N-4 fixed.** The `upgrade`-precedent parenthetical is dropped and the
  text says "`--slot` set to that row, with only the lead left open, as
  `--lead L`". The status (e) line agrees ("only the lead left as L").

## Nit

**N-1.** Status block lines are now ragged after the edits (Build impact
(2), (3), (4) run past the wrap width, and the (c) line is one word over).
Cosmetic only; rewrap if the file's 70-column convention is enforced.

No new grammar, accuracy or consistency errors found in the fixed text.
