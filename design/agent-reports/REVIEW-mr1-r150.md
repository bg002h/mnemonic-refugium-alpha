# REVIEW-mr1-r150: the fold of the three build readings for the cheapest form

**0 / 2 / 5 / 4** (Critical / Important / Minor / Nit)

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md` (status entry
"Three build readings for the cheapest form", L3867-3885; §5a *Cheapest form
of an added lock*, L6439-6487; §5a *No bare `0` or `1`*, L6580-6622), read
with §5a *Units* (L6174-6200) and *Branches* (L6624-6668). Read-only.

## Verification run

Harness `/mnt/project-files/spec-harness/py/lower.py`, plus a scratch variant
`lower_checkedX` that makes the `and_n`/`and_v` choice on the **checked** X
and then puts the written X in its place (the other reading).

| Checked member | Written X (spec) | Checked X (other reading) | Size (est. bytes) |
|---|---|---|---|
| `and_v(v:@older(9),and_v(v:@older(5),pk(A)))` | `and_v(v:older(9),and_v(v:pk(A),older(5)))` | `and_v(v:and_v(v:pk(A),older(5)),older(9))` | 40 / 40 |
| same with `multi(2,A,B)` | kept | swapped | 76 / 76 |
| `and_n(andor(pk(A),tv:@older(7),pk(B)),tv:@older(9))` (§5a vector) | `and_v(v:older(9),andor(pk(A),n:older(7),pk(B)))` | same | 79 / 79 |
| `or_d(andor(andor(pk(A),tv:@older(5),pk(B)),tv:@older(9),pk(C)),pk(D))` (§5a vector) | `n:` in both | same | same |
| `and_v(v:@older(9),and_n(pk(A),tv:@older(5)))` | `and_v(v:older(9),and_v(v:pk(A),older(5)))` | same | same |

- Composite vector: confirmed exactly as the text writes it. The inner site
  is written `and_v(v:pk(@0),older(5))`, ending in `CHECKSEQUENCEVERIFY`;
  the outer site is kept. The other reading swaps it. Hand count: both are
  40 bytes (`9 CSV VERIFY <pk> CHECKSIGVERIFY 5 CSV` against
  `<pk> CHECKSIGVERIFY 5 CSV VERIFY 9 CSV`). **Same size: confirmed.**
- `lower()` really does lower leaves-up: its `go` lowers the children before
  it calls `lower_site`, so X is the written X. Confirmed.
- **Base type kept**: confirmed over all 8,411 corpus members (every site
  node's written base equals its checked base). The site kinds by hand:
  the `or_d` X site keeps an `andor` whose Y is B; the `and_n` site gives B
  in every form; the `and_v` swap needs B X; the `or_c` X site is unchanged.
- The readings differ on **0 of 8,411** corpus members. That fits "no
  member a row makes tells the readings apart".
- `lower_ordered(..., order="pre")` on the composite gives the *swapped*
  form; `post` gives the kept form (see M-2).

## Important

### I-1: "no member a row makes has a site inside another site's X" is false
**Location:** §5a L6467-6469 ("The build found that no member a row makes has
a site inside another site's X, so this fixes only such nested forms").
**Problem:** The spec's own row vectors in the same section break this
claim:
- `wsh(or_d(pk(@0),pk(@1)))` with add-wait v′ on `pk(@0)` and add-wait v on
  the root is checked as `and_n(andor(pk(@0),tv:older(v′),pk(@1)),tv:older(v))`.
  That puts an `or_d` X site inside the X of an `and_n` site.
- "an `or_d` X site inside the X of another `or_d`" is listed too.

What is true is narrower. No row-made member has a site *on the spine of an
`and_v` site's X*, meaning the chain of `and_v` Y children that decides X's
last opcode. And an `and_n` site's X needs d, so it can never be an `and_v`,
which means its last opcode is fixed by its own top node under either
reading. So the readings never differ on row-made members, but the stated
reason is wrong, and "fixes only such nested forms" misstates what the rule
covers.
**Fix:** Change the sentence to: "No member a row makes tells the two
readings apart: an `and_n` site's X needs d, so its last opcode is its top
node's own; and no row places a site on the `and_v` spine of an `and_v`
site's X (a split's alternative is never on another alternative's spine). So
this fixes only nested forms no row makes (the harness's composites)." The
status entry's wording ("no member a row makes tells the readings apart") is
already right.

### I-2: the "unit <n>" / "at the root, outside every unit" wording is undefined when a root unit exists, and "at the root" can be wrong
**Location:** §5a L6610-6614, and status entry (1) at L3869-3871.
**Problem:**
- §5a *Units* defines the root unit of a template with branches as present
  only when a lock lies outside every branch. It "holds exactly those
  locks". *Branches* says how each **lock** is assigned to a unit, but the
  spec never says how a **constant** is.
- Example: `wsh(and_v(v:older(144),or_d(pk(A),andor(or_i(pk(B),pk(D)),0,pk(C)))))`.
  The pair `(or_i(…),0)` holds a split, so it is not a branch. The `0` is
  therefore outside every branch, and a root unit exists (because of the
  `older(144)`).
  - Read one way, the constant is "in no unit" (the root unit holds only
    locks). Then the warning says "outside every unit" while `mr units`
    lists a root unit.
  - Read the other way (a constant belongs where a lock in its place would),
    it is "at unit <root n>".
- In either case "at the root" is wrong for a constant that sits three
  levels down inside an `or_d`'s Z.
- When there is no root lock, the same position falls in no unit. So the
  wording would change with an unrelated lock.
- The build must reproduce this "word for word", so the ambiguity matters.

(For the record: a branchless template's constant lies in unit 0, the
whole-script root, so "unit 0" is right there. A constant inside a branch,
or in a `thresh` inside a branch, is in that branch.)
**Fix:** State the assignment: "a constant belongs to the unit a lock in its
place would (its branch, or the root unit)". Then print "at unit <n>" when
that unit exists and "outside every branch" otherwise. Or keep "in no unit"
and change the text to "…at a place outside every branch: …". Either way,
drop "at the root" and update status entry (1) to match.

## Minor

### M-1: "only X's last opcode can differ … when a site inside X is an `and_v` site that swaps" is imprecise
**Location:** §5a L6460-6462.
**Problem:** X's last opcode also differs between the readings when an
`and_n` site on X's spine is written in one of its `and_v` forms.
Example: `and_v(v:@older(9),and_n(pk(A),tv:@older(5)))`. Checked, X ends in
`ENDIF`; written, it ends in `CHECKSEQUENCEVERIFY`. That change never alters
a choice: the `and_n` neither-needs forms never end in a `VERIFY`-able
opcode, and the needs-u form arises only where the outer slot needs u and so
never swaps. So the conclusion holds, but the stated condition is not the
only case.
**Fix:** Change it to: "…so only X's last opcode can differ between the two
readings, and it changes a choice only when a site on X's `and_v` spine is
an `and_v` site that swaps (the last opcode moves from a `VERIFY`-able one to
`CHECKSEQUENCEVERIFY`/`CHECKLOCKTIMEVERIFY`)."

### M-2: the r148 "order-free" record and the harness's order check now contradict the rule for composites
**Location:** §5a L6455-6457 (the change from "form" to "needs"), r148's
"Order-free" finding, and `run.py`'s `lower_ordered` check.
**Problem:**
- With X read on the written form, lowering one site can change another's
  form. The diff correctly narrows "form" to "needs".
- But r148 recorded "Order-free … The checked-form reading is a pure
  function of the checked tree", and `lower.py`'s `lower_ordered` docstring
  says any order "Must equal lower(root)".
- On the composite, pre-order gives the swapped form, so the claim holds
  only for row-made members.
- A build property test modelled on r148 ("any site order gives the same
  written form") would fail on the new composite test.
**Fix:**
- Add a clause such as "(order-free over row-made members, r148; a nested
  composite needs leaves-up order)".
- In build impact (2), say that any order-independence test is restricted to
  row-made members, or is replaced by a leaves-up (post-order) requirement.

### M-3: the composite vector is not a row vector, so the test's form needs saying
**Location:** §5a L6462-6466; status entry build impact (2) ("the composite
vector as a test").
**Problem:** "with both locks added" means two add-waits on one unit, the
root of `wsh(pk(@0))`. A row allows one operation per unit, so `create`
cannot make this member, and an implementer may try to express it as a row
and fail.
**Fix:** Say "template `wsh(pk(@0))` with two locks inserted at its root by
hand (no row makes it; a unit test of the lowering pass on that checked
tree)".

### M-4: the error's exit code, and the recovery note's prefix and stream, are unspecified
**Location:** §5a L6475-6481; status entry (3).
**Problem:**
- "`member` and `address` exit with that error" names no exit code. The
  spec's codes are 1, 2 and 5 elsewhere, and a Rust panic is 101.
- "printing the same line as a note" is ambiguous. Other notes in the spec
  carry a `note: ` prefix (e.g. L5165), and the line already starts "mr:".
  It is unclear whether the note is that exact line, with or without
  `note: `, and on which stream.
- Both are required "word for word" in `member`, `address` and recovery.
**Fix:** Name the exit code (e.g. "exit 1"). Say the recovery note is the
line verbatim (no `note: ` prefix) on the stream recovery uses for notes.

### M-5: per-site bullets still read "X" unqualified
**Location:** §5a `and_n` and `and_v` site bullets (L6505-6515).
**Problem:**
- Each bullet is headed "(checked form `and_n(X,tv:L)`)" or "(checked form
  `and_v(v:L,X)`)" and then tests "X's last opcode" or "X is B-typed".
- A reader who goes straight to the bullets will take X from the checked
  form they cite, which is the reading the fold rejects.
**Fix:** Add "(X as written, sites inside it already lowered, above)" to the
`and_n` and `and_v` bullets.

## Nit

- **N-1** (§5a L6457-6458; status L3872-3873): the text says "X's base type
  and last opcode, which the `and_n` and `and_v` sites read". The `and_n`
  site reads only the last opcode; only `and_v` reads the base type.
  Suggest: "X's last opcode (both sites) and base type (the `and_v` site)".
- **N-2** (§5a L6463): the line "(harness composite: a `wsh()` root
  `and_v(v:older(9),and_v(v:older(5),pk(@0)))`" runs well past the
  section's wrap width. Re-wrap it.
- **N-3** (§5a L6477; status L3877): "the member at epoch <e>, slot <s>".
  Elsewhere the spec names members "(e, s)", for example "member (0, 0)".
  Consider "member (<e>, <s>)" for consistency. Either is fine if fixed.
- **N-4** (status entry L3867-3885): the entry has no review citation yet. It
  should get "Review `REVIEW-mr1-r150.md`: 0 / 2 / 5 / 4, folded" when the
  fold lands. Also, the warning count is unsaid: one warning per bare
  constant, or one per template? With several bare constants the build has
  to pick, so say "one line per constant, in unit order" or "once per
  template, naming the first".
