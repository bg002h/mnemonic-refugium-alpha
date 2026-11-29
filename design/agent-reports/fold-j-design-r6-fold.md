# Fold J design note: review r6 fold

Branch `spec/fold-j`, from `60b24e8f`. Commits: `83fb0c5c` (fold,
`design/DESIGN_fold_J.md` only), `75038351` (FOLLOWUPS). Both pushed.

Sources: `fold-j-r6-consensus-c-text.md` §5 with errata E1-E11
(`fold-j-r6-consensus-c-errata.md`) applied first to a scratch copy, and
`fold-j-design-r6.md` (M-4's fix text, the Minors and Nits). Owner rulings
of 2026-10-13: (1) consensus text and errata approved; (2) AT21 (2)'s seat
is `@<s>`; (3) r6 M-4 is folded now, in AT84.

**Stop questions: none.** Every erratum matched the consensus text once.
Every find of §5.2, §5.3 and M-4 matched the design note once. Three
quote and framing points are listed below. Each has only one reading that
gives well-formed text, so none is a stop, but each is a deviation from a
literal paste.

## Changed AT rows (8; each marked "Changed by fold r6 (2026-10-13): re-approve.")

| row | change | source column added |
|---|---|---|
| AT18 | edit (1): hot line ends with H-R's source line; edit (2): command by reference to §2.1 | "; §2.1 successor command (owner 2026-10-13)" |
| AT21 | span "a new key export … `mr create --supersedes`" through "in their place)" replaced (E8 applied) | same |
| AT43 | parenthetical extended (seatless parent, both carriers `--destroyed`) | same |
| AT47 | where column and text cell replaced whole (E3 applied) | same |
| AT80 | text cell replaced whole | same |
| AT81 | source clause by reference (E7 noted in the consensus; the printed text gains the comma after `--seeds`) | same |
| AT83 | hot flags and source line by reference | same |
| AT84 | r6 M-4: "add `--replace @<h>` for a new child (always, when the hot device was lost or stolen)" first, then "or drop `--hot-child`", then the `--room` remedy as before | "; review r6 M-4 (owner 2026-10-13)" |

AT row count: 86, contiguous AT1-AT86 (regex `^\| AT(\d+) \|`).

## Other edits (consensus §5.1, §5.3)

§2.1 new last Successor bullet "The successor command" (E4, E5, E6
applied). §5.3 (a) (E1), (b), (c) (`--card`), (d), (e), (f), (g), (h),
(i), (j). The Status paragraph gains the r6 sentence (counts
0C/2I/4M/3N, the composition rule, the owner's consensus process, (k)'s
"I-1 (a), I-1 (b) and I-2 not folded, superseded", M-4 folded, M-3 and
N-3 closed). All 12 dead texts in §5.4 are absent after the fold. The
over-long lines the replacements made were rewrapped: whitespace only,
asserted equal after normalisation.

## Transcription notes (decided mechanically, not stops)

1. **AT21.** The replacement begins `"a new key export …`, but the span it
   replaces sits inside the row's open quote. Its leading quote mark is
   that quote, so it is not repeated. With it, the cell would hold 11
   quote marks and one would be unbalanced. The quote marks of the
   replacement pair up exactly as the consensus wrote them.
2. **AT83.** The find ends at `` `--hot-parent-fp` `` and leaves the
   row's closing quote mark after it, while the replacement closes the
   quote itself ("Add `--replace @<h>` and " followed by …). That trailing
   quote mark was dropped, leaving the same shape as AT80 and AT81.
3. **AT47.** The cell opens with the consensus's lead-in, "Printed in this
   order, each part when its condition holds:", followed by the quoted
   text. The Opus round-B draft framed the same cell the same way.
4. **FOLLOWUPS slugs** for consensus §5.6 lines 1 and 2:
   `mr-fold-j-successor-role` (owed-to-spec, J1) and
   `mr-fold-j-successor-root-seat-map` (owed-to-spec, J2).
5. **§5.8** (relabelled example cards): the design note has no case
   table, so there is no edit target. The cards remain in the consensus
   text for the next review's case table.
6. r6 N-2's verbatim text in the FU entry names the two architect sides
   by model name, as the persisted r6 report does. FOLLOWUPS already
   names models this way at lines 769, 2377 and 2749. No model id was
   added.

## Minors absorbed and closed

- Closed by fold r6 (marked in `mr-fold-j-design-r5-deferred-minors`, not
  deleted): r5 M-1, M-5, N-4, N-5. r5 I-2's letter collision has no FU
  bullet (r5 I-2 was folded), so there was nothing to mark.
- r6: M-4 folded (AT84). M-3 and N-3 are closed by the rule and were not
  filed.
- Filed as `mr-fold-j-design-r6-deferred-minors` (deferred-minor, owning
  phase J1 spec), quoted verbatim: r6 M-1, M-2, N-1, N-2.

## Gate (also in `83fb0c5c`'s message)

- `cargo build --locked`: Finished; `mr 0.1.0-dev (60b24e8f-dirty)`.
- Flags in the added lines (26), checked against `mr create --help`.
  Present: `--first-hot-child --height --help --hot-child --hot-key
  --hot-parent-fp --hot-parent-passphrase --hot-record --keys
  --retire-child --role --room --root --seat-map --seeds --shapes
  --sibling --time --word1`. Absent as expected: `--addendum-to --card
  --replace --root-first-card --supersedes`. Also absent: `--destroyed`
  and `--root-letters`, flags of the J3 verb `mr lost-or-stolen`, which
  exits 2 today.
- Every consensus and errata find matched exactly once. The §5.1 block
  is present verbatim, compared after whitespace normalisation.
- No model ids or email added. The fold commit's `git diff --stat` lists
  `design/DESIGN_fold_J.md` only.
