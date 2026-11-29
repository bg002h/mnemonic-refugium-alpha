# REVIEW-mr1-r250: re-review of the r249 fold

Scope: `git diff 1bc1daef e5665ef1 -- design/SPEC_refugium_mr1.md` on
branch `claude/spec-thread-4-vlz8ap`, head `e5665ef1`. The review checks
each r249 finding and reviews everything the fold changed with fresh
eyes. That covers §4 R8-1 (L9790 to L9872), §7 `create`'s order of the
run (L18191 to L18203), the two re-mint notes (L17962 to L17998), the
round-8 entry and Build impact. The build was read at
`claude/project-thread-o0042a` `3d30e1e3`.

Tally (C / I / M / N): 0 / 0 / 2 / 1

## r249 findings: disposition

- I-1 is resolved. No numbered input decides a line, and the reason is
  stated once (L9833 to L9836): bindings, map and `--word1` share one
  author and one belief. A tie is shown in both numberings with the
  other reading kept conditional.
- M-1 is resolved. Every line names the re-mint first. The overclaim
  "must not be reachable" is gone, and path (a) is listed as accepted
  exposure.
- M-2 is resolved. "Not refused whichever named reading" and "fails only
  the reading that disagrees" are gone. The exposure paragraph replaces
  them.
- M-3 is resolved. The map refusal names both causes, including "(a map
  from your kit notes is in the stored order already)".
- N-1 is resolved. The order reads: rounds and keys; the seeds; the
  letters' inputs; then the off-path refusal; then the map and `--word1`
  checks. `seating.rs` `create_letters` exists (L4877 at `3d30e1e3`) and
  derives at the seat's path.

## The questions asked

**Does any text still say a tie decides?** No. A grep of "decide",
"keeps one remedy" and "one reading every" over §4 to §9 finds no
R8-1-related text left. §5c's letter rule (L11320 ff.) gives letters,
not holders.

**Does the digest step catch (b) and (d) in a re-mint?** Yes, with M-1's
caveat:

- **Every re-mint has a digest to check against.** Every kit's notes
  carry a digest line (§3 L9099 to L9110). The re-mint lines travel with
  it: on a sheet in a sealed heir's bag, and in the executor's kit for
  an executor-mode heir.
- **`mr verify` takes that form.** `mr verify MR1_CARD --network <net>
  --digest DIGEST` matches §7 `verify`'s synopsis (L18948), and
  `--digest D` fails on a mismatch (L9099).
- **A swap changes the digest.** The digest covers all card content, the
  seat map included (L9090). A holder swap moves two different letters
  between seats, so the re-minted card's digest differs. A swap between
  two seats of one seed changes no letter, but it gives the same card
  anyway, so nothing needs catching.

**Is the exposure honest and complete?** It is honest: it says `mr`
cannot tell, it names the checks, and it no longer claims a flag cannot
reach the swap. It is not complete: M-2 names two more paths.

## Minor

**M-1. The re-mint notes leave DIGEST as a placeholder that `create`
could fill in. A user can pass the new card's own printed digest, which
always matches.**

Where: §7 kit notes, L17964 to L17966 and L17979 to L17981 ("check the
re-minted card with `mr verify MR1_CARD --network <net> --digest
DIGEST`, DIGEST this kit's digest line, before you use it").

This step is now the only check of paths (b) and (d). A re-mint prints
its own digest line just before the user runs the check, and a user who
copies that value passes every time. `create` knows the kit's digest
when it prints the note. The executor-mode heir's line already fills it
in (L9105 to L9110, "DIGEST filled in with <d>"). On a moved kit there
are also two digest lines, the current one and one marked 'old set
<set id>', and "this kit's digest line" does not say which.

Fix: fill in DIGEST with the card's digest, as the executor form does,
and say why ("this kit's digest, never the one the re-mint prints").

**M-2. The exposure lists four paths for the all-plates lead, but at
least two more end in a passing card.**

Where: §4 L9862 to L9872 ("four paths end in a card that passes every
automatic check"), and the entry's (1).

- **(e) Records and mixed sets.** The same ambiguity holds when the
  off-path keys are records, or are plates and records mixed. The
  record lead (E56 R6-2, L9757 to L9790) names both readings, and a
  wrong pick mints with exit 0. The new rule ("a plate whose key a given
  seed derives …") covers plates only. It does not say whether a record
  a given seed derives gets the seed naming, the both-numberings tie or
  the two-cause refusals, so the record and mixed cases fall outside
  the "one rule" and outside the exposure list.
- **(f) A `--role` typo.** Lines now name the holder by `--role`. A
  `--role` with two valid letters swapped (heidi=heir:J, victor=heir:A)
  makes the line say "if heidi (seed A) is typed @3" for victor's seed,
  so a creator who follows the line by name picks the wrong reading.
  The role table is built from the same roles, so it agrees.

Fix: state that the one rule (seed naming, ties in both numberings, the
two-cause refusals) covers every off-path key a given seed derives,
records included, under whichever lead is printed. Add (e) and (f) to
the exposure with the same checks. For (f), keep the seed letter beside
the name (already printed as "(seed A)"), and say that the name comes
from `--role` and is not checked.

## Nits

**N-1. The `--word1` refusal is given only as "alike", and §5c still
states its old form.** In §4 L9858, "the `--word1` form alike" carries
over the map's clauses "where the map puts letter <L>" and "(a map from
your kit notes is in the stored order already)", which do not fit
`--word1`. In §5c, L11334 to L11336 ("refused, naming both letters")
does not point to §4's two-cause form. §5c's
`--word1`-against-`--seat-map` refusal (L11328 to L11329) is a
refusal between two ties and gets no numbering hint either.

Fix: write the `--word1` form out ("…: either `--word1 @<j>` counts the
seats in the other order, or the plate bound here belongs at typed
@<x>: bind it there"). Have §5c's two refusals end "(on a template
typed out of order, both numberings and both causes, §4)".

## Other checks (no finding)

- Citations: every L#### of both round-7 entries and the round-8 entry
  was resolved by script. Each start and end falls on the text named.
  This includes R8-1's L9790 to L9872, the order of the run L18197 to
  L18202, and the re-mint notes L17962 to L17998.
- Style: every added line is 74 characters or fewer. No added line
  starts with a list marker or contains a gendered pronoun. Parentheses
  and quotes balance in the round-8 entry. The new *default*s carry
  their reasons. The review line is in house form.
- Build impact (1) lists tests for each of the four paths and for the
  digest step, consistent with §4.
