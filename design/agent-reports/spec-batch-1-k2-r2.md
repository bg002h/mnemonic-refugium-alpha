# Spec PR 89 review r2: batch 1 summary groups are never ambiguous (r2 K-2), set braces

Independent adversarial review, round 2. Branch `spec/batch-1-k2-summary`,
head `98e80aaa`; whole diff `origin/master...origin/spec/batch-1-k2-summary`.
Since round 1 (`spec-batch-1-k2-r1.md`, 0 / 0 / 3 / 7) the owner replaced
the parentheses rule with set braces, so the rewrite was reviewed in full.
The rewrite commits are `68cc1c4d`, `9381756f` and `f4c09f6c` (Opus author).

**Verdict: 0 Critical, 0 Important.** After the plan §9 build, every
summary line and every `--compromised` row-paths line I could construct has
one reading under the set-braces rule, and that reading is the script's.
The exceptions are wording that sits outside the grouping rule (N-1) and
the literal-`1` class, which is out of scope (FOLLOWUPS
`mr-count-words-literal-one`). §9 is Sonnet-proof. It has exact edit blocks
and exact expected output, and step J0 reproduces exactly. One test gap
matters more than the rest (M-1): on the row-paths line, nothing pins the
parentheses around an `and` member of a list, and the mutant that drops
them survives the whole suite.

**Fold accounting.** Three Minors and five Nits came from the rewrite
commits: M-1, M-2 and M-3, and N-2 to N-6. N-1 and N-7 were present at
round 1. N-1 predates this PR, and N-7's text was in the r1 head.

## How this was measured

- **Scratch worktree.** I worked in `/scratch/code/shibboleth/mr-k2-r2-review`,
  which is not under /tmp and was removed afterwards. It was detached at
  `origin/build/batch-1` `fada29c5`, with `origin/spec/batch-1-k2-summary`
  merged in, as step J0 does. Toolchain 1.85.0, nextest. I never touched
  the real worktrees.
- **Step J0, re-run.** The markers print `1 1 1 0`. The `--check` runs
  print P 27, Q 4, U 3 and W 1, with the messages §9.4 quotes. The quote
  check gives `trace exit 1` with exactly the one NEW line and the
  count line §9.4 prints (3673 / 3052, 1 new, 189 allowlisted).
- **After edits P and Q.** The quote check gives `3676 rows … 3055 quote
  spec text … 0 new, 189 allowlisted; 0 stale`. The B1 rows
  (`$ROWS_B1`) pass, `20 tests run: 20 passed`.
- **On the PR branch alone.** The quote check gives `3656 / 3035, 0 new,
  0 stale`, exit 0.
- **TRACE line references.** Every line reference in P18 to P24
  (L25575-25576, L25583, L25530-25531, L25573, L25552-25553, L25563-25564,
  L25590, L25597-25598 and L25639-25640) matches the merged spec, by
  `grep -n`.
- **Probes (scratch-only, not kept).** A `#[cfg(test)]` module inside
  `handout.rs` printed `shape_summary_paths` and `count_words` on 23
  hand-built trees. Three `b1_items.rs` probes printed real cards.

## Rule completeness: forms probed beyond §9.2

All of these read one way, the script's. Outputs are summary / row-paths:

| Form | Output |
|---|---|
| an `or` in braces in an `and` | `2 of {A, (B or C), D} and E now` |
| an `and` holding an `or`, as a member | `2 of {A, (B and (C or D)), E} now` |
| a nested thresh holding a lock | `2 of {1 of {A, after height 1,260,000}, B}` |
| `andor` whose X is a multi | `D and ((1 of {A, B} 144 blocks after each deposit confirms) or C)` |
| `and_n` in an `and` (`or[and, 0]`) | `A and ((B 144 blocks …) or nobody)` |
| a hash, and an `and` with a hash, as members | `2 of {A, a hash preimage, (B and a hash preimage)} now` |
| `0` as a member | `2 of {A, B, nobody} now` |
| `and`s with locks as list members | `1 of {(A after height 1,260,000), (B 144 blocks …)}` |
| an `or` in an `and` with a lock, in an `or` | `D and (((A or B) 144 blocks …) or C)` |
| whole path: an `or` with compound parts (after open) | `(A and B) or 1 of {C, D} now` |
| open lock collapses an `and` in an `or` | `D and (A or B) now` |
| open lock collapses a thresh to an `or` in an `or` | `D and (A or B or C) now` |
| open lock collapses a thresh to an `and` with a lock, as a member | `2 of {A, (B after height 1,260,000)}` |
| open lock leaves `thresh(1, [and, C])` | `1 of {(A and B), C} now` |
| real card, row-paths, an `and` as a thresh member: `wsh(or_d(pk(@2),thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))))`, `off keep`, B,D,hot,E,F | `path 1: 2 of {B, (D and E), F}` |

Lock words never contain ", " (dates are `YYYY-MM-DD`; `days_text` gives
"<n> days" or "<n> hours"), so commas inside braces only separate members.

`paths.rs::count_node` builds `And` and `Or` binary from
`and_v`/`and_b`/`or_*`, and builds `andor`/`and_n` as `Or[And[X, Y], Z]`, so
the grammar has no other shapes.

I also probed a whole-path `or` with a lock-only alternative, which would
read "A or 144 blocks …" with no "anyone". `mr` refuses that member on a
real card: "not sane miniscript: All spend paths must require a signature".
So it cannot be reached, and I report nothing for it.

## Mutants (on the GREEN code, against the 20 B1 rows; restored after each)

| Mutant | Result |
|---|---|
| M1: `count_words` `Thresh` members as `Within::And` (not `List`) | **survives the B1 rows and the whole suite** (3,739 passed; only my probe failed): `path 1: 2 of {B, D and E, F}` (M-1) |
| M2: `count_words` `Or` parts as `Within::List` (not `Or`) | survives; an `or` within an `or` on the row-paths line would gain parentheses, which still reads one way (M-1) |
| M3: `count_part` without `&& !w.is_empty()` | survives; it can only matter in the literal-`1` class, which the owner left unpinned |
| M4: `summary_part` without `&& !w.is_empty()` | survives; equivalent, because after `summary_simplify` no compound part has empty words |

The author's three mutants (§9.7) were taken as measured.

## Process gates

- **TRACE quote rules (CLAUDE.md "Process gates"): followed.** The spec PR
  strands one quote, `b1_address_shape_summary_open_thresh`'s. That row
  exists only on `build/batch-1`, so the spec PR adds no allowlist entry.
  An entry on master would be stale there, and the check would fail. The
  §4 status entry names the stranded row. The build's edit P23 fixes the
  quote and adds no entry. Step J0 expects the transient miss, which I
  measured. After P the check is `0 new, 0 stale`.
- **Toolkit manual lockstep: complete.** At PR 106's head `0e458541`
  (`gh pr view`, OPEN), `git grep` of `docs/manual/src` finds the
  summary only in the one paragraph that edit V1 replaces. There is no
  "leaves these paths" text and no other "k of A, B" text. V1 is prose
  only, so the flag-coverage lint does not apply.
- **Build impact:** the spec has two numbered items, and FOLLOWUPS
  `mr-batch-1-k2` has one `owed-to-build` line for each. Edits U1 and W1
  close them.

## Critical

None.

## Important

None.

## Minor

- **M-1** (from the rewrite, `f4c09f6c`) The row-paths line's
  compound-member rule is pinned only for an `or` member. Nothing pins an
  `and` member, which is the exact form the owner's answer (b) rejected.
  - **Failure.** In plan §9.5 Q1 (`count_words`,
    `Count::Thresh { k, subs } => list_words(*k, &parts(…, Within::List))`),
    I mutated `Within::List` to `Within::And`. All 20 B1 rows pass, and so
    does the whole suite (3,739 passed). On the real card
    `wsh(or_d(pk(@2),thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))))`,
    `off keep`, seat map `B,D,hot,E,F`, the mutant prints
    `path 1: 2 of {B, D and E, F}`. That reads as four members, so B and D
    alone would seem to spend. The real code prints
    `path 1: 2 of {B, (D and E), F}` (both measured).
  - **Why it survives.** §9.3 (3)'s pin, the row-paths row's fourth line,
    holds only an `or` member, `(nobody or …)`. The `grouped` mutant the
    author ran is caught only because `grouped` is shared with the
    summary.
  - **Also unpinned (M2).** On the row-paths line, nothing pins an `or`
    within an `or` either. Its mutant reads one way, so it matters less.
  - **Fix.** Add an eighth case to edit P17's
    `b1_address_compromised_row_paths_braces`:
    `("wsh(or_d(pk(@2),thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))))", "off keep\n", "B,D,hot,E,F", "path 1: 2 of {B, (D and E), F}")`.
    Make the array `[…; 8]`, add the line to §9.2's table (Before, to be
    measured at RED) and to the RED `left:`/`right:` lists, and update
    P24's description ("eight two-shape cards …").
- **M-2** (from the rewrite, `68cc1c4d`; the same class as r1 M-2) Spec
  §7 `address` "Its words" (SPEC L25636-25641) now reads "any other path
  is written by the shape summary's rules (*A path in words* and *Lists
  and groups*: …)".
  - **What the literal reading pulls in.** *A path in words* also says a
    lock that `open` set is left out, a path with no key begins "anyone",
    and a path with no lock ends " now". The row-paths code (unchanged by
    §9) does none of these.
  - **Measured.** The card is
    `wsh(or_d(pk(@2),and_v(v:pk(@0),or_d(pk(@1),older(52560)))))`, row
    `off keep open`, seat map `B,D,hot`. It prints `path 1: B and (D or
    less than 1 hour after each deposit confirms)`. The literal spec gives
    `path 1: B and (D) now`, roughly. The spec's own examples have no
    " now", so a careful reader recovers the intent, but nothing in the
    text settles the opened lock.
  - **History.** r1's text named only the `and` forms, `or` forms and
    `thresh`es. FOLLOWUPS marks r1 M-2 "moot", which is right for its
    keys-only `thresh` instance, but the class came back.
  - **Fix wording.** "any other path is written by the shape summary's
    *Lists and groups* and its words for keys, `and` forms and `or` forms
    (…), but without its " now", its "anyone" or its leaving out of a lock
    that `open` set (this line is not simplified), its locks in this
    line's own words".
- **M-3** (from the rewrite, `68cc1c4d`) In plan §9.4 step J1, Expected
  says the quote check shows "3 more rows quoting spec text than master
  alone (`3676 rows … 3055 quote spec text`)". Master alone is 3656 /
  3035 (§9.7, measured), and 3676 / 3055 is 3 more than step J0's merged
  3673 / 3052. A Sonnet that checks the arithmetic finds the two
  disagreeing, and stops and asks. Fix: "3 more rows quoting spec text
  than at step J0 (`3676 rows … 3055 quote spec text`)".

## Nits

- **N-1** (present before round 1) Two locks run together when an `and`
  with a lock sits inside an `and` that has its own lock, with no " and "
  between them. Measured on a plain card:
  `wsh(and_v(and_v(v:pk(@0),v:older(4320)),older(52560)))` gives "B 4,320
  blocks after each deposit confirms 52,560 blocks after each deposit
  confirms". It is spec-conformant at each level, and a sibling of r1
  N-7.
- **N-2** (from the rewrite, `68cc1c4d`) Edit U3 (SPEC_ERRATA) says "the
  rewritten outputs of six earlier B1 rows". The spec entry, FOLLOWUPS,
  §9.1 and the RED message say seven, which is right for test functions.
  U2's "six" is right, because it counts TRACE rows.
- **N-3** (from the rewrite, `f4c09f6c`) Two of P24's quotes are cut
  before ", and around a list's member…": "Parentheses stand where an
  `and` form and an `or` form mix" and "parentheses only where the two
  mix". Read alone, each states the narrower rule that the rows'
  compound-member cases contradict.
- **N-4** (from the rewrite, `f4c09f6c`) Manual V1 reads "parentheses
  also mark where the two mix: ``1 of {B, C} and E now`` needs E and one
  of B, C, …". The first example after the colon has neither parentheses
  nor a mix.
- **N-5** (from the rewrite, `9381756f`) FOLLOWUPS marks spec PR 88 r1
  M-1 and this PR's r1 M-1 "resolved" by commit `68cc1c4d`. That commit
  only adds the rows to plan §9; they exist once the K-2 fold's RED
  commit lands. Status wording: "pinned by plan §9; built by its RED /
  GREEN".
- **N-6** (from the rewrite, `f4c09f6c`) SPEC L25640 is 124 columns, left
  unwrapped in a 72-column paragraph. L9561 is 99 columns.
- **N-7** (present at round 1) The changed L25640 gives the row-paths
  lock words as "after <date>" and "<n> days after each deposit confirms".
  The line also prints "<n> hours" and "less than 1 hour" (`days_text`),
  as measured in M-2's example.

0 / 0 / 3 / 7
