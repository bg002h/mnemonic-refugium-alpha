# Spec PR 88 (batch 1 r1 I-1): independent review, round 1

- **Reviewer:** Opus, high effort. Adversarial and independent of the author.
- **Target:** bg002h/mnemonic-refugium PR #88, branch `spec/batch-1-i1-summary`
  at `b349c058` (diff `origin/master...HEAD`: spec §7 `address` and the §4
  status entry, plan `design/PLAN_build_batch-1.md` §8, FOLLOWUPS
  `mr-batch-1-i1` and `mr-count-words-literal-one`).
- **Code read against:** `build/batch-1` at `c749b94d`
  (`/scratch/code/shibboleth/mr-batch-1-build`): `handout.rs`
  `shape_summary_paths`, `summary_path`, `summary_words`, `summary_has_*`
  and `count_words`; `paths.rs` `count_node` and `Count`; `eval.rs`'s
  add-wait forms; `tree.rs` `is_wrapper`; and the `b1_items.rs` helpers.
- **Run by me:** the trace quote check on this branch (`0 new … 0 stale`);
  `mr units` on both example templates, which confirm "`keep open`" is
  (unit 0 `pk(@1)` keep, unit 1 `older(52560)` open) and the thresh
  template has one root unit; the K1 anchor in the toolkit worktree; PR 106
  is `build/mr-batch-1-manual`, draft and open.
- **Not re-run:** the author's suite or gate results, as the brief says.
- **Round:** this is round 1, so no finding comes from a previous fix commit.
  Every finding below is tagged as from PR 88 (author Opus high) or as
  pre-existing.

## Verdict on the one question

**Semantics: yes.** Over the counting tree, `summary_simplify` is exact
boolean algebra with `1` absorbed:

- an `and` is met when all its parts are met;
- an `or` is met when any part is met;
- a `thresh` is met when k parts are met.

Each part maps onto the tree as follows:

- `and_v` and `and_b` are `And`.
- `or_b`, `or_c`, `or_d`, `or_i` and the tap tree are `Or`.
- `andor(X,Y,Z)` is `Or[And[X,Y],Z]`.
- `a: s: c: d: v: j: n:` pass through.
- md1 stores `l:`, `u:` and `t:` as `or_i(0,X)`, `or_i(X,0)` and
  `and_v(X,1)`, so they reach the pass as `Or` or `And` with a constant.

The pass never turns a non-`0` into a `0`. It drops a part only when that
part is `Const(true)`. `k − m` is exact, and miniscript's `d` requirement
on `thresh` subs and on the left side of `or_b/c/d` and `andor` keeps every
elided dissatisfaction available. Every rendering arm that can print an
empty word (an `Or` with an empty part, or a `Thresh` that filters an empty
part) is now unreachable below a path's root. So the rendered tree never
names a part the script does not need.

**Constructions I tried, none of which overstates:**

- nested `and`/`or`/`thresh`/`andor`;
- `sln:`, `d:v:` and `j:` around an opened lock;
- `thresh(2,<open>,0)`, which becomes `0` and the path is dropped. That is
  correct, because the path is unsatisfiable.
- `thresh(2,A,0,<open>)` reads "1 of (A, nobody) now". That is an M-1
  rendering and is not stronger.
- an `off` branch (`0`) beside an opened lock inside an `or`, which is met;
- an add-wait unit (see M-2);
- a member whose every path drops, which reads "nobody". That is true.

**On dropping a `0` path under the "every path" ruling:** a path that can
never be satisfied is not a spending path, and this is the same treatment
as the existing unspendable-key filter, which the spec now states. It is
never stronger. See N-5 for the inconsistency with `and(A, 0)`.

**On "a thresh left with one lock":** `thresh(2,<open>,after H)` needs
exactly `after H`, so "anyone after height H" is exact.

**Sonnet-proof: yes, with Minors.**

- Code, tests, TRACE, FOLLOWUPS, errata and manual text are all exact edit
  blocks.
- Steps are ordered, and every count is stated.
- The stop-and-ask points cover the merge, the base count, the RED text and
  the toolkit drift.
- No "implementer must choose" gap was found.

## Critical

None.

## Important

None.

## Minor

- **M-1 (from PR 88, author Opus high): no row pins the rule "an `and` whose
  parts all need nothing needs nothing".**
  - **Where:** plan §8.5 edit F3, `PLAN_build_batch-1.md:3219` (the arm
    `0 => Count::Const(true)`), and edit E1 rows 1-13
    (`PLAN_build_batch-1.md:2910-2994`).
  - **Failure:** none of the 13 codec rows or the two CLI rows contains an
    `And` whose parts all simplify to `Const(true)`. Mutate that arm to
    `0 => Count::And(rest)` and every new row still passes. That mutant
    reprints the I-1 defect itself: `and[key(0), or[key(1), and[<open>,
    <open h>]]]` would read "A and (B) now". The code as written is correct,
    so this is a coverage gap only.
  - **Fix:** add row 14 to E1:
    `(and(vec![key(0), or(vec![key(1), and(vec![open(), open_h()])])]), "A now")`
    with RED line `row 14: got "A and (B) now", want "A now"`. Update
    §8.2's table, §8.4's RED list, and the E3 TRACE description to "14 hand-built
    trees".

- **M-2 (from PR 88, author Opus high): the fold silently changes every
  add-wait path reading, and no row pins it.**
  - **Where:** add-wait inserts `and_v(v:L,1)`
    (`eval.rs:1373-1379`, and `andor(X,tv:L,Z)` for an `or_d`'s X), which
    counts as `And[X, And[L, 1]]`.
  - **Before the fold:** `summary_words` (`handout.rs:1470-1484`) treats the
    inner `And` as a non-lock part, so the path reads "A and 144 blocks
    after each deposit confirms".
  - **After the fold:** the inner `And` becomes `L`, so the path reads
    "A 144 blocks after each deposit confirms". That is the spec's own lock
    style (compare "H 65,535 blocks after each deposit confirms").
  - **Severity:** neither reading is stronger, and the new one follows the
    new spec. But this is a visible change in a common row operation. No B1
    row pins it either way, and the advice and plan describe the pass as
    touching only open parts. The plan's "every existing pinned line
    byte-identical" (§8.6) holds only because nothing pins this case.
  - **Fix:** add a CLI or codec row that pins an add-wait path, for example
    the codec tree `and[key(0), and[lock(Blocks,144), Const(true)]]` reading
    "A 144 blocks after each deposit confirms". Add one sentence to §8.1:
    "an add-wait's `tv:` lock now reads as a lock of its path (before: '…
    and <lock>')".

- **M-3 (pre-existing in batch 1's words rule; this change reaches it in
  more cases): a keys-only `thresh` or `multi` inside an `or` or an `and` is
  written without parentheses, so a natural reading can overstate.**
  - **Where:** spec `SPEC_refugium_mr1.md:25509-25514`;
    `handout.rs:1461-1463`.
  - **Failure:** take `and_v(v:pk(E),or_d(thresh(3,pk(A),s:pk(B),s:pk(C),sln:older(N)),pk(D)))`
    with the lock opened. It now reads "E and (2 of A, B, C or D) now".
    Read as "2 of A, B, C, D", it demands two signers where E and D
    suffice, which is the I-1 harm through grammar.
  - **Not new:** a script's own `or_d(multi(2,…),pk(D))` already reads this
    way. The fold also improves the case: before, it read "(3 of (A, B, C)
    or D)", which was wrong outright.
  - **Fix:** file a FOLLOWUPS line (owner's format ruling) along these
    lines: "a `<k> of <L>, …` form that is a part of an `and`, an `or` or a
    `thresh` is parenthesized: `E and ((2 of A, B, C) or D) now`".

## Nits

- **N-1 (PR 88):** the RED list at `PLAN_build_batch-1.md:2704-2707` shows
  `left:` and `right:` with no indent, but Rust's `assert_eq!` prints
  `  left:` and ` right:`. A literal compare can cause a false stop. Say
  "leading spaces ignored".
- **N-2 (PR 88):** step I4's message (`:2863-2868`) does not say to
  substitute `<GREEN>` or to add the session trailers (I1 and L do say so),
  and `$GREEN` does not survive past I3's shell.
- **N-3 (PR 88):** K1 (`:3366`), "where it needs 2 of B, D and the opened
  lock", also parses as "(2 of B, D) and the lock". Write "any 2 of B, D and
  the opened lock". It also mixes `` `open` `` with the chapter's
  double-backtick style.
- **N-4 (pre-existing; the author's point 6):** a nested `And` with locks at
  two levels reads "B 144 blocks after each deposit confirms after height
  1,260,000", with no "and" between the locks. A script's own nested
  `and_v` already reaches this.
- **N-5 (PR 88; M-1 family):** `and(<open>, 0)` is dropped as a path, while
  `and(A, 0)` stays as "A and nobody now". Both are unsatisfiable. This
  resolves when M-1 is scheduled.
- **N-6 (PR 88):** the plan header at `:26-27` reads "§8 … run after §4"
  right before "The implementer runs §4 top to bottom". Say that §8 runs on
  its own, on the existing `build/batch-1` worktree.
- **N-7 (PR 88):** a script's own one-sub `thresh(1,X)` also collapses to X
  ("A now", not "1 of A now"). The spec's "left with one part" covers this
  only by a natural reading. No row pins it.

0 / 0 / 3 / 7
