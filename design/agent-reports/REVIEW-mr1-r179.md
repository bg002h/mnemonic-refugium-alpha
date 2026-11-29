# REVIEW-mr1-r179: two build texts quoted, §7

C / I / M / N = 0 / 0 / 2 / 2

## Scope

`git diff HEAD~1 -- design/SPEC_refugium_mr1.md` (commit `2bf54a2`):
the §4 status entry "Two build texts quoted, §7" (L4445-4468), the
re-mint note's heir-card-modes item (L13351-13358) and the `export`
spend-line header (L15303-15315). Checked against the build
(`/home/claude/mr-build/crates`): `mr-codec/src/export.rs`
`spend_header_for`, `NO_SEED_ON_LINE`, `NO_SEED_NO_PLATE_ON_LINE`
(L399-433); `mr-codec/src/kits.rs` `remint_note` (L2340-2356) and
`RemintInputs::heirs` (L690-692); `mr-cli/src/export.rs` L1095 and
`stem_inputs` (L2006); `mr-codec/src/seating.rs` `Filler`.

Verified, no finding:

- Both header texts and the heir-card-modes text match the build
  byte for byte after unwrapping (backticks and the double-quoted
  `"THEIR_OWN_SEED"` included).
- The no-plate variant's condition is right: the CLI passes
  `plates = !bound.is_empty()`, `bound` holding only `Filler::Key`
  seats; with no seed on the line, every remaining seat is
  `PubkeysTlv`, i.e. "every seat being keyed by the card".
- The closings agree with `member --for-spend` (L14600-14612): a run
  given no seed counts its plates' seats as signers, and with no
  signer the recipe reads "nothing you gave signs it". "above" holds
  for both "Input and output" (L12277) and the recipe.
- The quoted placeholder and capitals follow "Input and output".
- The tail "an heir role not named is sealed" is the spec's own
  given-values clause; sealed as default agrees with §5c.
- Status entry follows the neighbouring style (bold title with §,
  date and source, numbered items, *default*, Build impact, Reviews,
  "No wire change."). No wire change is true: both texts are
  printed prose (stdout header, kit note), no card byte.
- All touched lines are at most 74 characters; no gendered pronouns;
  quotes, backticks and parentheses balance; placeholders in capitals.

## Findings

### M-1 (Minor): the no-`--heir-card` text prints only with an heir

L13352-13353 "as built, a run given no `--heir-card` prints that item
as ..." and the status entry L4459-4460 "for a run given no
`--heir-card`". The build pushes the item only when
`inputs.heirs` ("Whether the run has an heir role", kits.rs L690-692,
L2342); a run with no heir role prints no heir-card-modes item at
all. As written, the fold says every run without `--heir-card`
prints it. (The pre-existing item's own wording also lists it
unconditionally; L4044-4046 and the r5 R5-8(a) intent imply heirs.)
Fix: "as built, a run with an heir role and no `--heir-card` prints
that item as ..." (and likewise in the status entry); optionally
scope the item itself "with an heir role, the heir card modes ...".

### M-2 (Minor): "that header reads" quotes only its no-seed clause

L15306 "that header reads "this line gives no seed: ..."" and L15309
"it reads". The built header is "spend line of TAG: " + the clause +
"; " + optional child/length clauses + "the command is the next line"
(export.rs L400-423); the quoted strings are the clause, not the
header. Fix: "that header's no-seed clause reads" / "the clause
reads", or "the header says ...".

### N-1 (Nit): "It prints" loses its antecedent

L15315 "It prints its multiplied script count ..." now follows a
sentence whose subject is the header ("it reads ..."); "It" meant
`export`. Fix: "`export` prints its multiplied script count ...".

### N-2 (Nit): status item (1) reads as one header with both texts

L4448-4450 "the spend line's header for a line that gives no seed
now carries the build's two texts in full". Each header carries one.
Fix: "the no-seed clause of the spend line's header now quotes the
build's two texts in full, `NO_SEED_ON_LINE` ... and, for a line that
gives no plate either, `NO_SEED_NO_PLATE_ON_LINE` ...".
