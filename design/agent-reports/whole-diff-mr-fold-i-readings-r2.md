# Whole-diff review r2: fold I readings build (spec PR 76), fold diff and toolkit manual

Scope, as briefed:

- **A.** The r1 fold, `git diff 358d0fea a797191c` (3 files), on
  `build/fold-i-readings-sonnet` (PR #83).
- **B.** Toolkit manual PR #105 (`build/mr-fold-i-readings-manual-sonnet`,
  head `5949972e`), diffed against its merge-base with origin/master,
  `93f59f7f`. This is its first review.

Not re-audited: the rest of the build (r1 found 0C/0I) and the gate results
the brief lists as machine-verified.

**Verdict: A 0 Critical / 0 Important. B 0 Critical / 0 Important.**

Fold accounting: every A finding below comes from the r1 fold commit
`a797191c` (authored by Sonnet 5.5 at high effort). Every B finding comes
from PR 105 (same author) or is pre-existing.

## A. The r1 fold

- **M2: test `create::rootrun::tests::seats_lines_skip_hot_seat`
  (`crates/mr-cli/src/create/rootrun.rs:852-878`). Correct, and it can
  fail.**
  - Letter encoding: `RootRun::lists` tests `mask & (1 << (15 - letter))`
    (`rootrun.rs:58`), and B = 1 (`header::letter_char`: `'A' + l`). So
    the mask `(1<<14)|(1<<13)|(1<<12)` lists B, C and D, as the comment
    says.
  - `map = [1, 3, 2]` gives @0 = B, @1 = D and @2 = C. The hot seat is
    `Some(2)`, which holds C. The K = 1 mapping `[0, 1, 2]` matches
    `create`'s `0..n0`.
  - With the filter, `made` is {0, 1}, so the line is "root 1 makes seats
    @0 and @1".
  - Without `Some(i) != hot_seat &&`, `made` is {0, 1, 2}, so the line is
    "root 1 makes seats @0, @1 and @2" and the assert fails. That matches
    the implementer's reported left/right.
  - The comment's spec quote matches spec L14096-14097 byte for byte.
- **N1: done.** FOLLOWUPS `mr-address-weaker-shape-warning-undefined`
  "Where" (`design/FOLLOWUPS.md:2223`) now says the test is not ignored.
  `crates/mr-cli/tests/fi4_shapes.rs:859-860` has `#[test]` with no
  `#[ignore]`, and the test asserts that no weaker-shape line is printed.
- **N2: done, and correct against the spec.** I counted the spec's lines:
  - "they print together, as one block, immediately" is L21780 and
    "before the first" is L21781.
  - "root 1's lines come first, each root's lines in" is L21779 and
    "shape order" is L21780.
  - "a shape in which root <n> makes no" is L21778 and "seat gets no line"
    is L21779.
  - The untouched rows L21775 and L21776 are also right.
- **N3: done.** The doc comment at `rootrun.rs:246-247` re-wraps cleanly.
- **M1: correctly left open.** It is spec PR 81's item (d), and its status
  line says so.

## B. Toolkit manual PR #105 (`docs/manual/src/40-cli-reference/45-mr.md`)

- **The diff is the plan's edits T1-T5 (§5.4) verbatim.** The commit
  message also matches step 4's template. Its GREEN hash `256569a8` is the
  build branch's `GREEN: build readings of fold I` commit.
- **T6's no-role form (`45-mr.md:5172-5174`).** It matches the code's
  `t6_no_role_seat` (`crates/mr-codec/src/error.rs:389-399`):
  - The text, with placeholders, plus `root_refusal_tail()`, matches byte
    for byte.
  - The only-letter note ("\<L\> is root \<n\>'s only letter." before the
    tail) matches the code and spec L14105-14107.
- **The seats lines (`45-mr.md:5223-5227`).**
  - The three forms match spec L21775-21776.
  - The placement note (stdout, one block right before the first "root
    \<n\> is on no signer" line) matches spec L21779-21782.
  - The ordering note and the "shape \<k\>: " prefix note match
    `seats_lines`.
  - The prose summary is at `45-mr.md:3489-3491`; see N3 below.
- **The hot-path note, root-plate form (`45-mr.md:5312-5314`).**
  - The text matches spec L22999-23003 and the `format!` at
    `crates/mr-codec/src/kits.rs:2850-2862`. `child <len>/<i>` is
    `ChildRef::child_text`.
  - The condition matches the code: the role lists the parent, the kit
    holds no `Ms1Plate::Seed` of it, and the parent is in `root_made`.
    Otherwise the code prints the "seed \<L\>'s plate" form.
- **T1 prose (`45-mr.md:3473-3474`).** It matches spec L14097-14099: a
  root child's letter must be in the creator's or an heir's role.
- **Items (4) and (11).** The manual has no weaker-shape text. The
  `upgrade --room` refusal at `45-mr.md:4086-4088` matches
  `create.rs:1748` byte for byte.
- **No root-shaped text.** The diff has no word run, H/T string or other
  root input form.
- **Advice lens.** I followed each new text literally:
  - The no-role refusal stops the run, so nothing is minted. Its tail
    says keep the paper, destroy nothing and wipe no one else's signer.
    That cannot give a wrong card or a wrong seat binding, and its
    pointer, "When create refuses a root", names a procedure that exists.
  - The procedure's table (`45-mr.md:860-868`) has no no-role row. That
    is r1's M1, which is spec-level and owned by spec PR 81 (d), so it is
    not counted here. The nearest row, "3, then 5, 6", gives a safe
    outcome: step 3 fixes a role typo; steps 5 and 6 wipe then replace
    the root.
  - When PR 81 lands, its manual lockstep must add the same row to this
    copy.
  - The seats lines are informational.
  - The root-plate note names a plate that the creator's kit holds.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

- **N1 (from a797191c):** `design/FOLLOWUPS.md:2674` puts "fold them" in
  quotation marks as the owner's 2026-10-12 words.
  - The owner's words, per coordinator status `8cdcdeb8`, were "Fold all
    on sonnet and re-review just the diff on opus".
  - The date also lacks "UTC", which the rest of the file uses.
  - Fix: quote the owner exactly, or drop the quotation marks.
- **N2 (from a797191c):** M2's "Was:" clause (`design/FOLLOWUPS.md:2675`)
  still ends "Fix later: a J4 `--root` row asserting …". The resolution
  supersedes it, since no `create` row can reach the filter.
- **N3 (from PR 105):** `45-mr.md:3491` says "on a card of several shapes
  one line per shape". It omits "in which it makes a seat" (spec
  L21773-21774). The reference entry at `:5223` has it.
- **N4 (from PR 105):** `45-mr.md:3491` is 104 characters long. The rest
  of the paragraph wraps at about 90.
- **N5 (pre-existing):** the hot-path note's seed form ("seed \<L\>'s plate
  alone spends the hot path …") has no word-for-word entry in the manual.
  It is reachable only through the new entry's parenthetical at
  `45-mr.md:5312`.

Split: A 0 / 0 / 0 / 2; B 0 / 0 / 0 / 3 (N3 and N4 from PR 105, N5
pre-existing).

0 / 0 / 0 / 5
