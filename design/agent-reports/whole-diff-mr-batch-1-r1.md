# Whole-diff review r1: Refugium batch 1

Reviewer: Opus, high effort, independent; adversarial whole-diff review,
round 1. Build author: Sonnet 5.5 at high effort.

- bg002h/mnemonic-refugium PR #86, `origin/master...origin/build/batch-1`
  (head 3d85641c), worktree `/scratch/code/shibboleth/mr-batch-1-build`.
- bg002h/mnemonic-toolkit PR #106, `origin/master...HEAD` (head 8692e898),
  worktree `/scratch/code/shibboleth/mt-mr-batch-1-manual`.

This is round 1, so no finding comes from an earlier round's fix commit.
Every finding below is tagged "from batch 1 build" (new code in this diff)
or "pre-existing".

**The one question, answered:** no. One Important: the shape summary
(item (1)) prints a wrong spending condition when a lock that `open` set
sits inside an `or` or a `thresh` within a path. That case is reachable
from a plain `create` row. Items (2) to (5) are correct as built, and
every new test I mutated fails when its code is reverted.

## What I ran (evidence)

- Probes, each a temporary test appended to `crates/mr-cli/tests/b1_items.rs`
  and run alone, then the file restored with `git checkout`. The tree is
  clean apart from this report.
  - A two-shape card. Shape 1 is
    `wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))` with row `keep open`.
    `address --shape 1 --epoch 0 --slot 1 … --open-slot` printed
    `shape 1 (id 57119ff5) spending paths at (0, 1): B and (C) now`. The
    same run's stderr also said `warning: key @0 alone spends after less
    than 1 hour`.
  - Shape 1 is `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` with row
    `open`. At (0, 0) it printed
    `2 of (B, C, (nobody or 52,560 blocks after each deposit confirms))`.
    At (0, 1) it printed `2 of (B, C, (nobody)) now`, while stderr said
    `key @0 alone spends after less than 1 hour` and `key @1 alone spends
    after less than 1 hour`.
  - `off` rows: `B and C now` and `B and E 52,560 blocks after each deposit
    confirms`. Correct (`off` collapses the branch).
  - Shape 0 with no epoch axis plus a later shape with an axis, and
    `--horizon 12`: shape 0 prints `horizon: 12 years: the heir's default
    scan covers epochs 0 … 0 (2 descriptors, about 61 s)`. See M-3.
- Mutations, each reverted with `git checkout`:
  - Item (5) letters: passing `&card.seat_letters` to `row_paths_line`
    makes `…_later_shape_letters` and `…_later_shape_hot_seat` FAIL.
  - Item (5) hot seat: restoring master's card-index `hot_seat` makes
    `…_later_shape_hot_seat` and `…_shape_without_hot_seat` FAIL.
  - Item (1) gate: printing the summary `if true` makes
    `b1_address_shape_summary_one_shape_none` FAIL.
  - `main.rs` writes stdout on a refusal (`report.write()` runs before
    `mr: <message>`), so `…_not_on_refusal` can fail if the summary is
    emitted before the `--compromised` refusal.
- Lint: `root-shaped-test.sh` gives OK, 17 cases; the chapter scan exits 0.
  Two bypass probes, both of which the script's "NOT covered" note
  documents, exit 0 (see M-4).
- External facts:
  - BIP-93: the 256-bit vector `ms10leetsllhdmn9…` is 74 characters.
  - `ms encode --hex` of 32 bytes (ms_codec `Tag::ENTR`) is 75 characters.
  - `read_root_form` accepts only the `Entr` 32-byte payload. So the M
    threshold (`ms1` plus 72 or more characters) is right for a root;
    a 74-character BIP-93 string is not a root form `mr` reads.
  - `seeds::match_word` accepts a word, its stripped form, or exactly a
    4-letter prefix. That matches rule W.
  - `draws_entropy` accepts coins as upper-case `HT10` only and dice as
    `1`-`6`, ignoring Unicode whitespace. That matches C and D, apart from
    non-ASCII whitespace (M-4).

## Important

### I-1 (from batch 1 build, as the plan specifies). The summary hides a `1` or an `open` lock inside an `or` or a `thresh`, and so prints a wrong spending condition

**Where:** `crates/mr-codec/src/handout.rs:1468`. An `open` lock renders as
the empty string there. `:1486` (the `Or` arm) and `:1464` (the `Thresh`
arm) then drop empty parts through `words()`. This follows plan §2's table
(`design/PLAN_build_batch-1.md:121`, `:123`: "empty subs left out") and
spec §7 `address` (`SPEC_refugium_mr1.md:25457-25464`: "an `or` form
inside a path is '(<part> or <part>)'", "a `1` is nothing", "a lock that
`open` set is left out").

**Failure.** Dropping the part is right at the top of a path ("A and
<open lock>" reads "A now"). Inside an `or` or a `thresh`, though, a part
that needs nothing *satisfies* its alternative or counts toward its
threshold. Dropping it states a stronger condition than the script has:

- `wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))` with row `keep open`,
  `address --shape 1 --slot 1 --open-slot` prints
  `spending paths at (0, 1): B and (C) now`. In fact B alone spends after
  one block, and the same run warns `key @0 alone spends after less than
  1 hour`.
- `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` (the standard
  decaying-multisig idiom) with row `open` prints
  `2 of (B, C, (nobody)) now`. In fact B or C alone spends after one
  block.

Under the advice lens, the summary names a seat (C) as needed where it is
not. A user who reads "B and (C) now" to decide who must be present, or
how exposed a row is, gets the wrong answer. That is wrong output, and it
understates who can spend. It is reachable from a plain `create --shapes`
with an `open` row on any shape of a K ≥ 2 card. No new row covers it:
`b1_summary_paths_edges` tests `open` only directly under a top-level
`and`.

**Fix wording.** The spec needs a ruling; the build cannot choose.

Spec §7 `address` *A path in words*, after "a lock that `open` set is left
out", add:

> "A part that needs nothing (a `1`, a lock that `open` set, an `and` of
> only such parts, an `or` with one such part, or a `thresh` with k or
> more such parts) is met at once: an `or` form with such a part is left
> out like a `1`; in a `thresh` each such part counts as met, and the
> `thresh` reads '<k − m> of (…)' over its other parts, m the number of
> such parts, and is left out when k ≤ m."

Then the code:

- Add `fn summary_needs_nothing(c) -> bool` with exactly that recursion.
- In `summary_words`, the `Or` arm returns `String::new()` when any sub
  needs nothing.
- The `Thresh` arm subtracts m from k and returns `String::new()` when
  `k <= m`.
- `summary_has_lock` keeps its meaning.

New rows in `b1_summary_paths_edges`:

- `And[Key0, Or[Key1, Lock Open]]` gives `"A now"`.
- `Thresh{2, [Key0, Key1, Or[Const(false), Lock Open]]}` gives
  `"1 of (A, B) now"` (with M-1's fix), or `"1 of (A, B, nobody) now"`
  without it.
- `Thresh{2, [Key0, Const(true), Const(true)]}` gives `"anyone now"`.
- One CLI row: the `keep open` card above at slot 1.

## Minor

- **M-1** (from batch 1 build): `sln:older(N)` inside a `thresh` reads
  `(nobody or 52,560 blocks after each deposit confirms)` at slot 0
  (`handout.rs:1466`, `:1486`). This is true but misleading: a `0`
  alternative inside an `or` is never taken. Fix: leave `Const(false)`
  out of an `or` form's parts, and print "nobody" only when every part
  is `0`. This needs a spec text change, as I-1 does.
- **M-2** (from batch 1 build): the new refusal text `shape <k> has no hot
  path: …` (item (5)) and the per-shape letters of the retired text are
  not mirrored in the toolkit `mr` chapter. Its `address` section says
  only "`--compromised` refuses at every row." (`45-mr.md:2409`), which
  is still true. It never quoted the compromised or retired texts, which
  is why this is not rated higher. Fix: after that sentence, add "On a
  card of two or more shapes, a shape the hot seat is not in refuses with
  ``shape <k> has no hot path: this card's hot key spends no member of it,
  …``, and the retired text's row-paths line names each key by the seat
  map's letter of its card seat."
- **M-3** (pre-existing behaviour; the manual wording is from batch 1
  build): `45-mr.md:3444` says the horizon line "is in the block of every
  shape that has an epoch axis". But shape 0's line prints even when
  shape 0 has no axis and a later shape has one: measured, `horizon: 12
  years: … epochs 0 … 0 (2 descriptors, about 61 s)`. Fix the manual:
  "is in shape 0's block and in the block of every later shape that has
  an epoch axis".
- **M-4** (from batch 1 build; the plan documents the blind spot in
  `root-shaped.sh`'s "NOT covered"): rule M is per line
  (`root-shaped.sh:81`).
  - `mr child` and `create --root -` read a grouped ms1 split across
    lines (`ms1_unbroken` strips all whitespace). The chapter wraps prose,
    and even code spans, near 95 columns, and the engraving-card form
    `ms10e ntrsq …` runs to 90 characters, so a wrapped root plate is
    plausible. Probe: a wrapped 75-character grouped `ms10entrsq…`
    exits 0.
  - Likewise, coins split by `|` exit 0, and NBSP or form-feed inside a
    flip or roll run ends the run while `mr` ignores it.
  - Fix: carry M's run across line ends as C and D do (keep the unbroken
    tail of a line that ends inside an `ms1…` run). Add a self-test case
    `ms1-wrapped`.
- **M-5** (from batch 1 build): `b1_address_shape_summary_not_on_refusal`
  pins only the `--compromised` refusal. A summary moved between the
  compromised branch and `handout::checks` (the guardrail refusals) would
  still pass. Fix: add one guardrail-refused run (for example an `open`
  row without `--open-slot`) to the same row.

## Nits

- **N-1:** TRACE `design/TRACE_mr_v0_1.md:6120`. The "**Batch 1 build**"
  count paragraph has no blank line before it, so it joins the "Spec PR 76
  build" paragraph.
- **N-2:** TRACE `:6028`. The section heading says "(items (1), (2))" but
  the section holds item (5)'s three rows.
- **N-3:** Plan §3 decision 4 still says the existing `--compromised`
  branch is "left for batch 2", against ruling (11). It is plan text only;
  the build did the right thing.
- **N-4:** The manual summary paragraph (`45-mr.md:2418-2425`) omits the
  `anyone`, `nobody`, `a hash preimage`, `(… or …)` and `<k> of (…)`
  forms the line can print.

0 / 1 / 5 / 4
