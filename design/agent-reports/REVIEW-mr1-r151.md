# REVIEW-mr1-r151: re-review of the r150 fold (three build readings for the cheapest form)

**0 / 1 / 4 / 4** (Critical / Important / Minor / Nit)

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md`. That covers
the status entry "Three build readings for the cheapest form" (L3867-3890),
§5a *Cheapest form of an added lock* (L6443-6501, plus the per-site bullets
L6520-6530), and §5a *No bare `0` or `1`* (L6594-6639). I read them against
§5a *Units* (L6179-6203), the operations table (L6215), *Branches*
(L6641ff), the decoder refusal list (L5565-5575) and §7 *Input and output*
(E45, L11064ff). Read-only.

## Verification run

I used the harness `/mnt/project-files/spec-harness/py/lower.py` (`parse`,
`lower`, `lower_ordered`, `pr`), with inserted locks written `@older(v)`.

- **Composite vector.** `and_v(v:@older(9),and_v(v:@older(5),pk(A)))`
  lowers to `and_v(v:older(9),and_v(v:pk(A),older(5)))`. The record is
  inner `swap`, outer `keep`, as the text says. `lower_ordered` with
  `order="pre"` gives the swapped
  `and_v(v:and_v(v:pk(A),older(5)),older(9))`, and `post` gives the
  spec's form. The `multi(2,A,B)` variant behaves the same way.
  **Confirmed.**
- **An `and_n` site's X needs d, so it is never an `and_v`, and its last
  opcode is fixed by its top node.**
  - I lowered ten d-needing X shapes with needs (d, u):
    - `pk`, `multi`
    - an inner `and_n` site, and an `and_n` site inside another `and_n`
      site
    - an `or_d` X site
    - an `and_n` site in the Y of an `andor`, written `and_v(v:L,X)`, deep
      inside
    - `or_d`, `andor`, `n:`, `thresh` with sites inside
  - For every shape, the written X's last opcode and base type equal the
    checked X's.
  - `and_v` is not d (BIP 379), so the checked X is never an `and_v`.
  - The written top node is never an `and_v` either. An `and_n` site that
    needs d keeps an `and_n` form, and an `or_d` X site keeps `andor`.
  - **Confirmed.**
- **The last opcode on an `and_v` spine changes in both ways the text
  lists:**
  - an `and_v` site that swaps: CHECKSIG → CSV, CHECKMULTISIG → CSV;
  - an `and_n` site written `and_v(v:X,L)`: ENDIF → CSV, for
    `and_v(v:@older(9),and_n(pk(A),tv:@older(5)))`.

  Only the swap changes the outer choice. The `and_n` case keeps `keep`
  under both readings. This matches the text: "a choice differs only when
  that happens in the X of an `and_v` site" is a necessary condition.
  **Confirmed.**
- **r150 findings:**
  - I-1, I-2, M-1, M-2, M-3 and M-5 are folded.
  - M-4 is partly folded: the exit code is named only as "refusal exit
    code" (see M-1 below).
  - N-2 is folded: the composite line is re-wrapped.
  - N-3 is kept as "epoch <e>, slot <s>". r150 said either form is fine.
  - N-4 is folded: the review is cited, and the text says "once for each
    such constant".
  - N-1 is **not folded** (see N-1 below).

## Important

### I-1: the "add-wait v on the root" vector, which r150 I-1 relied on, cannot be made by any row. The fold's stated reason does not say why.
**Location:** §5a vectors, L6553-6557 ("template `wsh(or_d(pk(@0),pk(@1)))`
with add-wait v′ on `pk(@0)` and add-wait v on the root, checked
`and_n(andor(pk(@0),tv:older(v′),pk(@1)),tv:older(v))`…"). Also the fold's
sentence at L6481-6483: "No row puts a site on the `and_v` spine of an
`and_v` site's X (a row adds one lock per unit)".

**Problem:**
- `wsh(or_d(pk(@0),pk(@1)))` has branches.
- §5a *Units* (L6197-6199) says "the root unit of a template with branches
  takes neither" add-wait nor add-deadline.
- The operations table (L6215) allows add-wait "only on a branch, or a root
  unit that is the whole script".
- The decoder refuses "add-wait or add-deadline on a root unit that is not
  the whole script" (D, L5570-5571).
- This template has no lock outside every branch, so it has no root unit at
  all.
- So the vector is not a member any row makes, yet the text lists it among
  the row vectors with no label, unlike the composite.
- r150 I-1 used this vector, and the `or_d`-in-`or_d` one, as
  counterexamples to "no member a row makes has a site inside another
  site's X". The second does not hold either: the outer `or_d` is not a
  site, because its X holds a split, so its X is not a branch.

**What is actually true (and stronger):**
- Every site's X is the node of the unit that holds its lock. That node is
  a branch, which holds no split the walk reaches, or the whole-script root
  of a branchless template, which is the only unit.
- A row adds at most one lock per unit.
- So in a row-made member no site's X holds another site at all.
- The parenthetical "(a row adds one lock per unit)" is only half of that
  argument. With the root vector taken as row-made, a root add-wait and a
  branch add-wait would be two locks in two units, which shows the clause
  alone does not decide it.

The fold's conclusion is right. The vector is a pre-existing defect, but
r150 I-1 built on it. It also ships as a test vector, and a build that
tries to reach it through a row hits a D refusal.

**Fix:**
1. Relabel the vector the way the composite is labelled. For example:
   "(a unit test of the lowering pass: no row makes it, since the root unit
   of a template with branches takes no add-wait, §5a *Units*; needs read
   on the checked form, r147 I-1)". Or drop it from the row vectors.
2. Change the parenthetical at L6482 to: "(a site's X is the node of its
   own unit, a branch with no split inside or the whole script of a
   branchless template, and a row adds one lock per unit, so no
   row-made site's X holds another site)".
3. Note in the status entry that r150 I-1's counterexamples are not
   row-made. The original wording "no member a row makes has a site inside
   another site's X" was true.

## Minor

### M-1: "their refusal exit code" names no code, and the code goes to something the text calls "never a refusal"
**Location:** §5a L6490-6491; status (3) L3881-3882.

**Problem:**
- The spec has no "refusal exit code" term. §7 E45 says "1 on any other
  refusal". `repair` keeps 0, 5 and 2.
- The same sentence says the failure is "never a refusal".
- r150 M-4 asked for the code to be named.

**Fix:** Write "exit 1 (the code a refusal takes, §7 *Input and
output*, though it is not a refusal)" in both places.

### M-2: the bare-constant warning's prefix and stream are unstated, though the build must match it word for word
**Location:** §5a L6624-6629; status (1) and build impact (1).

**Problem:**
- Other warnings in the spec are quoted with their `warning: ` prefix and
  stream, e.g. L5190, L9372 ("warned about on stderr … "warning: …"") and
  L10944.
- This one is quoted bare: "template has a bare 0 or 1 at unit <n>: …".
- The build cannot tell whether to print `warning: template has…` on
  stderr, or the bare line.

**Fix:** Quote both texts with their prefix, e.g. "warning: template has a
bare 0 or 1 at unit <n>: Coldcard's parser refuses it", and say "on
stderr".

### M-3: the order of several warnings is unstated
**Location:** §5a L6626 ("once for each such constant"); status (1)
("one per constant").

**Problem:** r150 N-4 asked for the order as well as the count. With
constants in several units the lines differ, so word-for-word output
depends on their order.

**Fix:** Add "in pre-order of the template, as *Branches* orders units" or
"in unit order, then pre-order within a unit".

### M-4: the template with no miniscript is not covered explicitly
**Location:** §5a L6624-6631.

**Problem:**
- The text covers three cases:
  - a constant in a branch;
  - a branchless miniscript template, where it is unit 0, the whole
    script;
  - a constant outside every branch of a template with branches, with or
    without a root unit.
- It is silent on a template that carries no miniscript (`wpkh`, `pkh`,
  `sh(wpkh)`, key-path-only `tr()`). That case is vacuous, since such a
  template has no constant.
- "the root unit of a template with no branch" literally includes the
  script-less root unit. A reader may ask whether the sentence is meant to
  reach that unit. It is harmless but unclosed.

**Fix:** Add "(a template with no miniscript has no constant, so it never
warns)". Or say "the whole-script root unit of a template with no branch".
The status entry already says "whole-script", so align §5a with it.

## Nit

- **N-1** (§5a L6455-6456; status L3872-3873; r150 N-1, not folded): "X's
  base type and last opcode, which the `and_n` and `and_v` sites read". The
  `and_n` site reads only the last opcode. Suggest "X's last opcode (both
  sites) and base type (the `and_v` site)".
- **N-2** (§5a L6483): stray closing parenthesis after "every implementation
  writes". Removing "(harness composite: …" in the fold left its closer
  behind. Drop the `)` or turn the unit-test sentence back into a
  parenthetical.
- **N-3** (§5a L6467-6468): "the last child of an `and_v` that is, and so on"
  is hard to parse as the definition of the new term "`and_v` spine".
  Suggest: "X itself and, while the node is an `and_v`, its last child,
  recursively".
- **N-4** (§5a L6476, "a `wsh()` root
  `and_v(v:older(9),and_v(v:older(5),pk(@0)))` with both locks added"): this
  can read as two more locks added to that tree. Suggest "template
  `wsh(pk(@0))` with `older(5)` then `older(9)` inserted at its root by hand,
  checked `and_v(v:older(9),and_v(v:older(5),pk(@0)))`".
