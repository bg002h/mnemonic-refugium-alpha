# Spec PR 89 review r1: batch 1 summary groups are never ambiguous (r2 K-2)

Independent adversarial review, round 1. Branch `spec/batch-1-k2-summary`,
head `bb58dc35`; diff `origin/master...origin/spec/batch-1-k2-summary`
(spec §4 status entry and §7 `address` "Groups" and "Its words", plan
`design/PLAN_build_batch-1.md` §9, FOLLOWUPS `mr-batch-1-k2`). This is
round 1, so no finding comes from a previous round's fix commit.

**Verdict: 0 Critical, 0 Important.** After the §9 build, the shape summary
has exactly one reading for every form `mr` accepts, and that reading is the
script's condition. The row-paths line has one reading too, except in the
literal-`1` class, which is out of scope (r2 M-1, FOLLOWUPS
`mr-count-words-literal-one`). §9 is Sonnet-proof. Its tests fail on every
non-equivalent mutation of the new grouping code except one, which shows
an unambiguous text (M-1 below).

## How this was measured

I made a scratch worktree `/scratch/code/shibboleth/mr-k2-r1-review` (not
under /tmp), detached at `origin/build/batch-1` `fada29c5`, and merged
`origin/spec/batch-1-k2-summary` into it. I applied §9's edits P and Q
with `scripts/plan-edits.py` (6 and 5 edits applied, `cargo fmt --check`
clean). The B1 rows passed 20/20. Two probe tests, not kept, printed
`shape_summary_paths` and `count_words` on hand-built trees. `count_words`
was reached through a scratch-only `pub` wrapper. Toolchain 1.85.0, nextest.

**Rule completeness.** I probed 19 summary forms and 11 row-paths forms
beyond §9.2's rows:

- k-of lists inside or-in-or;
- andor inside a thresh, which gives "2 of (((A and B) or C), D, E) now";
- a general thresh inside a thresh;
- locks-only `and` and locks-only thresh as whole paths;
- open locks that collapse an `and` to a multi within an `and`, an `and`
  within an `or`, and a thresh to a keys-only thresh within an `or`, all
  correctly grouped after `summary_simplify` (for example "D and ((1 of A,
  B) or C) now");
- a hash in an `and` in an `or`;
- an `or` and a lock together within an `and`;
- literal `0` in an `or`.

Every summary line had one reading equal to the script. In the summary, a
"<k> of" list is bare only as a whole path, and a whole path cannot carry
a lock, since a lock would make it an `and`. Every `and` in `or`/`thresh`
position is wrapped. An `and` in an `and` is unwrapped, and that reads the
same under any grouping. One more fact settles the lock join: `and_v`,
`and_b` and `andor` give binary `And`s, so a single `And` level never holds
two non-lock parts and a lock.

**Mutations.** I ran 10 mutants of `group_part`, `summary_part` and
`count_part` call sites and the Q5 join against the 20 B1 rows:

| Mutant | Result |
|---|---|
| `group_part` `And` => true | killed (codec row 11) |
| `group_part` `And` => false | killed (3 rows) |
| `Multi` not grouped | killed (3 rows) |
| `Thresh` not grouped | killed (codec row) |
| summary `words` closure `in_and` true | killed (2 rows) |
| summary `and` part `in_and` false | killed (codec row 11) |
| `count_words` `or`/`thresh` join `in_and` true | killed (row-paths row) |
| Q5 `(_, true)` rest join `" "` | killed (row-paths row) |
| Q5 `(false, false)` rest join `" "` | survives, but equivalent: unreachable from a template, because `And` is binary |
| **Q5 `count_part(…, tip, true)` → `false`** | **survives (M-1)** |

**Advice lens.** I read every changed user-facing text literally: the
three spec summary examples, the six row-paths "After" lines, the spec's
"(2 of B, C, H) after <date>" example, and manual edit V1. None gives a
wrong reading of who can spend. V1's "or E alone" is a wording nit (N-3).
The manual shows no row-paths line (grep of the toolkit `docs/manual/src`
at `0e458541`: no "leaves these paths" or "card is retired"), so lockstep
needs no more than V1. Toolkit PR 106 is `build/mr-batch-1-manual`,
`origin` at `0e458541`, which matches J4's `TKPR=106` and §9.6.

**External facts.** Miniscript `and_v`/`and_b` are binary and
`andor(X,Y,Z)` is `or(and(X,Y),Z)`, as `paths.rs::count_node` builds them.
The equivalent-mutant argument above relies on this.

## Critical

None.

## Important

None.

## Minor

- **M-1** The row-paths line's "except within an `and`" is unpinned. In
  plan §9.5 Q5 (`count_part(x, letters, tip, true)`), mutating to `false`
  passes all 20 B1 rows. Measured on a library probe, `and[B, and[D, E]]`
  then prints "B and (D and E)" instead of "B and D and E". The text is
  unambiguous but off-spec, and codec row 11 guards only `summary_part`.
  Fix: add a seventh `b1_address_compromised_row_paths_groups` case,
  `wsh(or_d(pk(@2),and_v(v:pk(@0),and_v(v:pk(@1),pk(@3)))))`, `off keep`,
  B,D,hot,E, expecting `path 1: B and D and E`. The library probe gives
  that text; I did not run it through the CLI.
- **M-2** Spec §7 "Its words" (SPEC L25613-25617) says the row-paths line's
  forms are "written as the shape summary's". The summary writes a
  keys-only `thresh` as "2 of B, D, E", while this line writes "2 of (B, D,
  E)" (probe: `count_words` gives "2 of (A, B, C)" and "(2 of (A, B, C))
  and D"). The parenthetical "<k> of (<part>, …)" and the plan's code
  settle the build, but read literally the lead clause gives the other
  text. Fix: "a `thresh`, of keys alone or not, "<k> of (<part>, <part>,
  …)" (unlike the summary's keys-only form)".
- **M-3** This one predates the PR and is noted only because the brief
  lists "locks inside or". An alternative that is a lock alone has no
  subject: "D and (A or 4,320 blocks after each deposit confirms)". I judge
  it a single reading, D plus A or the wait, as I-1 already pinned in
  "B and (D or 52,560 blocks …)". The "Groups" rule neither covers nor
  needs to cover it. No change asked in this PR.

## Nits

- **N-1** `handout.rs`'s `row_paths_line` doc comment (build/batch-1
  about L1306) still says "path 2: 2 of B, C, H after <date>", while the
  spec now says "(2 of B, C, H)". No §9 edit updates it.
- **N-2** In SPEC L25586-25587, "The row-paths line … follows the same
  rule. For example, the `3of5-2heirs` preset …" makes the preset summary
  example read as a row-paths example. Move the row-paths sentence after
  the preset example.
- **N-3** Manual V1's "or E alone" uses the row-paths line's "<L> alone"
  (one key spends by itself) for "E without B and C". Plain "or E" reads
  one way.
- **N-4** §9.4 J3's close message and J4's toolkit message do not say
  whether the session trailers go on, unlike J1 and J4's FOLLOWUPS
  message.
- **N-5** New with this PR, literal-`1` only: an `and` holding a `1`
  inside an `or` now prints doubled parentheses in the row-paths line,
  "D and (((1 of A, B)) or C)" and "D and ((A) or C)" (probe). The text is
  unambiguous. It belongs with `mr-count-words-literal-one`, which the
  probe also confirms still hides `1`s ("D and (2 of (A, B))" for
  thresh(2, A, B, 1); "D and (C)" for or(and(1,1), C)).
- **N-6** The TRACE row for `b1_address_compromised_row_paths_groups` (P3)
  quotes "its locks in this line's own words", not the clause it tests,
  "with the same parentheses (*Groups*)".
- **N-7** An `and` within an `and` puts the inner locks mid-line, as in "A
  144 blocks after each deposit confirms and B after height 1,260,000".
  The meaning is the same, since every part is needed, but *A path in
  words*' "then its locks" describes only one level.

0 / 0 / 3 / 7
