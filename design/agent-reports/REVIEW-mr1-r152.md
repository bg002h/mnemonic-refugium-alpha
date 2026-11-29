# REVIEW-mr1-r152: re-review of the r151 fold (three build readings for the cheapest form)

**C / I / M / N: 0 / 2 / 1 / 1**

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md`. That covers
the status entry "Three build readings for the cheapest form" (L3867-3893),
§5a *Cheapest form of an added lock* (L6443-6537), the §5a vectors
paragraph (L6548-6571), and §5a *No bare `0` or `1`* (L6592-6648). I read
them against §5a *Units* (L6182-6203), the operations table (L6215ff),
*Branches* (L6650ff, including "It does not enter `thresh`"), §7's
one-writer/panic line (L11307-11311) and the output allowlist. Read-only.

## Verification run

I used `/mnt/project-files/spec-harness/py/lower.py` (`parse`, `lower`,
`pr`), with inserted locks written `@older(v)`. I lowered each §5a vector's
checked form and checked whether a row can make it under the unit rules.

| Vector | Harness written form | Row-made? | Label now |
|---|---|---|---|
| M15, `or_d(pk(@0),…)` add-wait 3 on `pk(@0)` | `andor(pk(@0),older(3),…)` | yes (branch) | none, correct |
| `and_n` at root, `wsh(multi(2,…))` | `and_v(v:multi(…),older(v))` | yes (whole-script root unit) | none, correct |
| `and_n` in a `thresh` child | `thresh(2,and_n(pk(A),n:older(5)),…)` | **no**: the walk does not enter `thresh`, so no unit lies inside a `thresh` child | **none, wrong** (I-2) |
| `and_n` under `or_b` | `or_b(and_n(pk(A),older(5)),s:pk(B))` | yes (`or_b` alternative) | none, correct |
| `or_d` X site in the X of another `or_d` | `or_d(andor(pk(A),n:older(5),pk(B)),pk(C))` | **yes**: `wsh(or_d(or_d(pk(@0),pk(@1)),pk(@2)))`, add-wait on `pk(@0)`, one lock in one branch | **"no row makes", wrong** (I-1) |
| E36 pair + off `pk(@2)` | `or_d(and_n(pk(A),and_v(v:older(5),pk(B))),pk(D))` | yes (pair branch, Z branch) | none, correct |
| `or_d(pk(@0),pk(@1))` + add-wait on the root | `and_v(v:older(5),andor(pk(A),n:older(7),pk(B)))` | no (the root unit of a template with branches takes no add-wait) | "no row makes", correct |
| `andor(pk(@0),or_d(pk(@1),pk(@2)),pk(@3))` in `or_d` | `…andor(pk(A),and_v(v:older(5),pk(B)),pk(C))…` | yes (`pk(@1)` and `pk(@2)` are branches) | none, correct |
| `and_v` swap on the Z | `or_d(pk(A),and_v(v:and_v(v:pk(B),pk(C)),older(5)))` | yes (the Z branch) | none, correct |
| root `and_n` after removal | `and_v(v:pk(A),older(5))` | yes | none, correct |

Every written form the spec states matches the harness.

## r151 findings

- **I-1:** fix 1 is done. The root vector is labelled. Fix 2 is done.
  The new wording at L6487-6490 has the right shape: a site's X is its
  unit's node, and a row adds at most one lock per unit. It is slightly
  imprecise (see M-1). Fix 3 is done, but the status entry gets r151
  wrong, and the fold also mislabels a second vector (see I-1 below).
- **M-1:** folded as "exit 1 (a failure, still not a refusal)". That is
  acceptable.
- **M-2:** folded. Both texts carry `warning: ` and go "on stderr".
- **M-3:** folded as "in the template's pre-order".
- **M-4:** folded. The text has "whole-script root unit" plus the
  no-miniscript parenthetical.
- **N-1:** folded in §5a, but not in the status entry (see N-1 below).
- **N-2:** folded. The stray `)` is gone.
- **N-3:** folded ("X, and while the node is an `and_v`, its last child,
  repeatedly").
- **N-4:** folded ("the checked input …, both `older()` being inserted
  locks").

## Important

### I-1: the `or_d`-in-`or_d` vector is labelled "a lowering-pass unit test no row makes", but a row makes it. The status entry also misreports r151.
**Location:** §5a vectors, L6553-6554 ("`andor(X,n:older(v),Z)`, a
lowering-pass unit test no row makes, r151 I-1"). Status entry,
L3884-3886 ("r151 found r150 I-1's two counterexamples are not row-made,
so those §5a vectors are now labelled lowering-pass unit tests").

**Problem:**
- r151 I-1 said only the root vector is not row-made. Of the `or_d`-in-`or_d`
  vector it said that it "does not hold either" *as a counterexample*:
  the outer `or_d` is not a site, so no site lies inside another site's X.
  r151 did not say a row cannot make it.
- A row can make it. Take template `wsh(or_d(or_d(pk(@0),pk(@1)),pk(@2)))`:
  - Its branches are `pk(@0)`, `pk(@1)` and `pk(@2)`.
  - Add-wait on `pk(@0)` takes the X-of-`or_d` rewrite, giving
    `andor(pk(@0),tv:older(v),pk(@1))`. That is one lock in one unit.
  - The slot is the X of the outer `or_d`, so it needs d and u.
  - The harness writes it `or_d(andor(pk(A),n:older(5),pk(B)),pk(C))`.
- *Branches* lists add-wait positions of the same nesting class as row
  vectors: "an `or_i` child inside the X of an `or_d`" and "the Z of an
  `or_d` inside the X of another `or_d`".
- A build that follows the label would test this ordinary row position
  only as a unit test of the lowering pass. It would lose the row-level
  vector, the one that goes from template and row to member.

**Fix:**
1. Drop the label. Optionally name the row instead: "(e.g. template
   `wsh(or_d(or_d(pk(@0),pk(@1)),pk(@2)))` with add-wait on `pk(@0)`; a
   row makes it, but it puts no site inside another site's X, since the
   outer `or_d` is not a site, r151 I-1)".
2. In the status entry, change the parenthetical to: "(r151 found one of
   r150 I-1's two counterexamples, the root add-wait, is not row-made,
   and the other puts no site in another site's X, so the first is now
   labelled a lowering-pass unit test)". After I-2 below, also name the
   `thresh`-child vector there.

### I-2: the "`thresh` child" vector is not row-made, but it is still unlabelled
**Location:** §5a vectors, L6551-6552 ("one in a `thresh` child
(`and_n(X,n:older(v))`)").

**Problem:**
- *Branches* says the walk "does not enter `thresh` …: a `thresh` and
  everything inside it is opaque, and its locks belong to whatever unit
  contains the `thresh`".
- Add-wait inserts at the unit's node, "descending through `n:` and `v:`
  only". So no row can put a site in a `thresh` child.
- Whatever unit holds the `thresh` gets the lock above the `thresh`, as in
  *Branches*' vector `or_i(thresh(…),pk(C))`, where the whole `thresh`
  takes the `and_v` form.
- The written form is right. The harness gives
  `thresh(2,and_n(pk(A),n:older(5)),…)`. But the fold now labels the
  vectors no row makes, so an unlabelled vector reads as row-made.
- This is the same defect r151 I-1 raised for the root vector, and it has
  the same consequence: a build that tries to reach it through a row
  cannot.
- It is a pre-existing defect, but the fold's labelling scheme makes it
  newly misleading.

**Fix:** Label it the same way: "(a lowering-pass unit test no row makes,
as the walk does not enter a `thresh`, so no unit lies inside one)".
Mention it in the status entry's parenthetical.

## Minor

### M-1: "every site's X is its own unit's node (a branch with no split inside it, …)" is loose in two ways
**Location:** §5a L6487-6489.

**Problem:**
- *Branches* defines a branch as an alternative "whose subtree contains no
  split the walk would reach". A branch can hold a split inside a
  `thresh`, e.g. `thresh(2,or_d(…),…)`. So "a branch with no split inside
  it" contradicts that definition.
- The site's X is not always the unit's node:
  - For an `andor` pair unit, the `and_v` form is `and_v(v:L,Y)`, so its X
    is the pair's Y.
  - The rewrite descends "through `n:` and `v:`", so X can lie below the
    unit node's wrappers.
- The conclusion still holds: X lies within its own unit, which holds no
  other unit and no other inserted lock. But the stated premise is not
  literally true.

**Fix:** Write "every site's X lies within its own unit (a branch, which
holds no split the walk reaches, or a branchless template's whole
script), and a row adds at most one lock to a unit". Alternatively, add
"(the pair's Y for an `andor` pair; below any `n:` or `v:`)".

## Nit

- **N-1** (status entry L3872-3873, r151 N-1 folded only in §5a): "X's last
  opcode and base type, which the `and_n` and `and_v` sites read". The
  `and_n` site reads only the last opcode. Mirror the §5a wording: "X's
  last opcode (both sites) and base type (the `and_v` site)".

## Checked and fine

- **Status entry.** Items (1)-(3) match §5a's texts word for word. That
  covers the warning prefix and stream, the pre-order, the unit and
  outside-every-branch cases, the assertion text, stderr and exit 1, and
  recovery's note.
- **Assertion line.** "mr: internal error (a bug): …; please report it"
  follows the §7 panic line's style (L11310-11311). The epoch and slot
  numbers are values `mr` computes, so the output allowlist does not
  apply.
- **Leaves-up and the composite.** The leaves-up statement, the composite
  unit test, and "Lowering keeps every node's base type, so only X's last
  opcode can differ" are all consistent with r151's harness results. The
  composite still lowers to `and_v(v:older(9),and_v(v:pk(A),older(5)))`.
- **Formatting.** Markdown, wrapping and the status entry's `>` prefixes
  are intact. No stray parentheses remain.
