# REVIEW-mr1-r153: re-review of the r152 fold (three build readings for the cheapest form)

**C / I / M / N: 0 / 0 / 1 / 1**

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md`. That covers
the status entry "Three build readings for the cheapest form" (L3867-3895),
§5a *Cheapest form of an added lock* (L6448-6532), the §5a vectors
paragraph (L6551-6575), and §5a *No bare `0` or `1`* (L6605-6652). I read
them against §5a *Units* and the operations table (L6182-6260), *Adding a
wait* (L6310-6355), *Removing a branch*, *Branches* (L6654ff) and §7's
one-writer/panic line (L11311-11315). Read-only.

## Verification run

I used `/mnt/project-files/spec-harness/py/lower.py` (`parse`, `lower`,
`pr`), with inserted locks written `@older(v)`. For each vector I built
the checked form from the template and row by *Adding a wait* and
*Removing a branch*, lowered it, and checked whether a row can make it.
A row can make a vector only if the lock sits in a unit that takes
add-wait: a branch, or the whole-script root unit of a template with no
branch.

| Vector | Harness written form | Row-made? | Label now |
|---|---|---|---|
| M15, add-wait 3 on `pk(@0)` | `andor(pk(A),older(3),and_v(v:pkh(B),after(9)))` | yes (branch `pk(@0)`) | none, correct |
| `and_n` at the root, `wsh(multi(2,…))` | `and_v(v:multi(2,A,B,C),older(5))` | yes (whole-script root unit; `multi` is B, u, e) | none, correct |
| `and_n` in a `thresh` child | `thresh(2,and_n(pk(A),n:older(5)),…)` | no (the walk does not enter `thresh`) | "lowering-pass unit test no row makes", **correct** (r152 I-2 fixed) |
| `and_n` under `or_b` | `or_b(and_n(pk(A),older(5)),s:pk(B))` | yes (`or_b`'s first child is a branch, B/u/e, so it takes the `and_n` form; the slot needs d, not u) | none, correct |
| `or_d` X site in the X of another `or_d` | `or_d(andor(pk(A),n:older(5),pk(B)),pk(C))` | yes (`wsh(or_d(or_d(pk(@0),pk(@1)),pk(@2)))`, add-wait on `pk(@0)`) | none, **correct** (r152 I-1 fixed) |
| E36 pair + off `pk(@2)` | `or_d(and_n(pk(A),and_v(v:older(5),pk(B))),pk(D))` | yes | none, correct |
| `or_d(pk(@0),pk(@1))` + add-wait on the root | `and_v(v:older(5),andor(pk(A),n:older(7),pk(B)))` | no (the root unit of a template with branches takes no add-wait) | "unit test no row makes", correct |
| `andor(pk(@0),or_d(pk(@1),pk(@2)),pk(@3))` in `or_d`, add-wait `pk(@1)`, off `pk(@2)` | `or_d(andor(pk(A),and_v(v:older(5),pk(B)),pk(D)),pk(E))` | yes (the add-wait'd `andor` survives the Z's removal as `and_n`, Y slot needs u, not d) | none, correct |
| `and_v` swap on the Z | `or_d(pk(A),and_v(v:and_v(v:pk(B),pk(C)),older(5)))` | yes (Z is B, not d, so it takes the `and_v` form) | none, correct |
| root `and_n` after removal | `and_v(v:pk(A),older(5))` | yes | none, correct |
| composite `and_v(v:older(9),and_v(v:older(5),pk(@0)))` | `and_v(v:older(9),and_v(v:pk(A),older(5)))` | no (two locks in one unit) | unit test, correct |

Every written form the spec states matches the harness. Every label now
matches the row-made column.

## r152 findings

- **I-1:** fixed. The `or_d`-in-`or_d` vector is no longer labelled. The
  status entry's parenthetical now reads "r150 I-1's counterexamples do
  not hold: the root add-wait vector is not row-made and the
  `or_d`-in-`or_d` vector's outer `or_d` is not a site". That matches
  r151 I-1 and r150 I-1 (L47-50, which named exactly those two vectors).
- **I-2:** fixed. The `thresh`-child vector carries "a lowering-pass unit
  test no row makes, as no unit lies inside a `thresh`, r152 I-2". The
  status entry names it beside the root add-wait vector.
- **M-1:** fixed, in the suggested wording: "every site's X lies within
  its own unit (a branch, which holds no split the walk reaches, or a
  branchless template's whole script; r152 M-1)". I re-derived the
  argument. Each kind of site has an X inside its own unit:
  - an `or_d` X site's X is the unit;
  - an `and_n` site's X is the unit;
  - an `and_v` site's X is the unit below any `n:` or `v:`, or the
    pair's Y.

  A row has one operation per unit, so it adds at most one lock to a
  unit, and removals only replace a split by its survivor. So no site
  lands inside another's X, and the argument holds.
- **N-1:** fixed. The status entry now reads "X's last opcode, which the
  `and_n` and `and_v` sites read, and its base type, which the `and_v`
  site reads".
- **Review counts in the status entry:** r150 0/2/5/4, r151 0/1/4/4 and
  r152 0/2/1/1 all match the report headers.

## Minor

### M-1: the status entry's Build impact does not tell the build to move the two relabelled vectors to the lowering-pass unit tests
**Location:** status entry, L3889-3894 ("**Build impact** … (2) leaves-up
lowering with X read on its written form, the composite as a unit test,
and any order-free lowering test kept to members a row makes").

**Problem:**
- The fold now labels two §5a vectors as lowering-pass unit tests that no
  row makes: the root add-wait vector and the `thresh`-child vector. The
  parenthetical just above Build impact says so.
- The Build impact list is what branch `claude/project-thread-o0042a`
  mirrors. Its item (2) names only "the composite" as a unit test.
- A build that has these two vectors in its row-to-member vector suite,
  or that plans to put them there, gets no instruction to move them. Such
  a test cannot be reached from a template and a row. It would have to be
  hand-fed a checked tree, so it silently becomes a unit test anyway, or
  it gets dropped.

**Fix:** In item (2), write "the composite, the root add-wait vector and
the `thresh`-child vector as lowering-pass unit tests, and any order-free
lowering test kept to members a row makes".

## Nit

- **N-1** (status entry, L3880-3884 and L3893-3894): item (3) says
  recovery prints the assertion text "on stderr as a note", and Build
  impact (3) says "the assertion text word for word in `member`,
  `address` and recovery". But §5a (L6503-6504) has recovery print it
  "without the "mr: " prefix and after "note: "", so recovery's line is
  not word for word. §5a governs, so nothing breaks. Fix: add "(prefixed
  "note: " in place of "mr: ")" after "as a note" in item (3).

## Checked and fine

- **Leaves-up paragraph.** "lowering one site never changes another's
  needs" (was "form") is now accurate: a site's form can change another
  site's X's last opcode, but never its needs.
- **Two readings differ only on the last opcode.** "Lowering keeps every
  node's base type" holds for each site:
  - `andor` keeps the Y's base type B under `tv:`/plain/`n:`;
  - `and_n` written as `and_v(v:X,L)` or `and_v(v:L,X)` stays B;
  - the `and_v` swap needs X to be B.

  "An `and_n` site's X needs d and so is never an `and_v`" holds: `and_v`
  is never d, and every d-typed top node's last opcode is its own.
- **Unit-test composite.** The harness gives the stated written form, and
  both candidate forms are the same size.
- **Corpus counts.** The 8,411 members (r150 L31-35, "0 of 8,411"),
  4,881 (r147) and 4,891 (r148) match their reports.
- **Assertion line and warnings.** "mr: internal error (a bug): …; please
  report it" follows §7's panic-line style. Both warning texts carry
  `warning: ` and go to stderr, in the template's pre-order. The status
  entry's item (1) matches §5a.
- **Formatting.** Backticks are balanced in every changed block. Every
  status-entry line keeps its `>` prefix. The re-wrapped `and_n` and
  `and_v` bullets read correctly. No stray parentheses.
