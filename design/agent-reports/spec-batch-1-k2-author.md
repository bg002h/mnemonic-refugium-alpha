# Spec PR 89 author report: batch 1 summary groups are never ambiguous (r2 K-2)

Branch `spec/batch-1-k2-summary` off `origin/master` `50e6d9c1`. Spec,
FOLLOWUPS and plan `design/PLAN_build_batch-1.md` §9. Nothing on
`build/batch-1` or the toolkit branch was modified; every run below used
scratch worktrees (removed after).

## The rule chosen

Spec §7 `address` *Shape summary*, "Groups": **within an `and` form, an
`or` form or a `thresh`, a part that is a "<k> of" (`multi`, its kin or
`thresh`) is written in parentheses, and so is a part that is an `and`
form, except within an `and` form.** An `or` has its own parentheses
already; a key, a hash, a `0` or a lock has none; a "<k> of" or `and`
that is the whole path has none.

Why this rule:

- It is the filed fix (parenthesize a "<k> of" within an `and`, `or` or
  `thresh`), extended by one clause to the second kind of ambiguity I
  found: an `and` inside an `or` or a `thresh`. The `andor` form produces
  `Or[And[..], ..]`, so "(A and B or D)" is common, not exotic.
- An `and` within an `and` needs nothing: every part and every lock of
  both is needed, so any grouping reads the same.
- The rule goes by kind, not by the rendered text. A general `thresh` that
  already ends in ")" is wrapped too (row 6). That keeps it one sentence
  in the spec and one `match` in the code (`handout::summary_part`).
- The whole path is not a part, so every line pinned so far (batch 1 rows,
  §8 rows, the spec's own examples and the presets) is byte-identical.
  Measured: the 17 earlier B1 rows pass unchanged after GREEN.

## Ambiguous forms found (codec rows, measured before; after asserted and passing)

| Form | Before | After |
|---|---|---|
| multi in `and` (K-2 probe 1) | `1 of A, B and C now` | `(1 of A, B) and C now` |
| multi in `or` (K-2 probe 2) | `D and (2 of A, B or C) now` | `D and ((2 of A, B) or C) now` |
| multi in `thresh` | `2 of (1 of A, B, C, D) now` | `2 of ((1 of A, B), C, D) now` |
| multi in `and` with a lock | `1 of A, B after height 1,260,000` | `(1 of A, B) after height 1,260,000` |
| keys-only thresh in `thresh` | `2 of (1 of A, B, C) now` | `2 of ((1 of A, B), C) now` |
| general thresh in `and` | `1 of (A, after height 1,260,000) and B` | `(1 of (A, after height 1,260,000)) and B` |
| `and` in `or` (andor) | `C and (A and B or D) now` | `C and ((A and B) or D) now` |
| `and` with a lock in `or` | `C and (A 4,320 blocks after each deposit confirms or B)` | `C and ((A 4,320 blocks after each deposit confirms) or B)` |
| `and` of locks in `or` | `A and (after height 1,260,000 and 144 blocks after each deposit confirms or B)` | `A and ((after height 1,260,000 and 144 blocks after each deposit confirms) or B)` |
| `and` in `thresh` | `2 of (A, B and C, D) now` | `2 of (A, (B and C), D) now` |
| guard: `and` in `and` | `A and B and C now` | same |
| guard: whole-path multi | `2 of A, B, C now` | same |

CLI (plain four-shape card, seat map B, C, E, D, no rows, at (0, 0)):
`wsh(and_v(v:multi(1,@0,@1),pk(@2)))` `1 of B, C and E now` to
`(1 of B, C) and E now`; `wsh(and_v(v:pk(@3),or_d(multi(2,@0,@1),pk(@2))))`
`D and (2 of B, C or E) now` to `D and ((2 of B, C) or E) now`;
`wsh(and_v(v:pk(@3),andor(pk(@0),older(4320),pk(@1))))`
`D and (B 4,320 blocks after each deposit confirms or C)` to
`D and ((B 4,320 blocks after each deposit confirms) or C)`.

K-4 (manual prose "2 of B, D and the opened lock") becomes "two of the
three: B, D and the opened lock" (edit V1). I also reworded my own first
draft of V1: "either two of B, C or E alone" had the same ambiguity and now
reads "also one of these: B and C together, or E alone".

## Gate outputs (scratch merge of this branch into `build/batch-1` `fada29c5`, toolchain 1.85.0)

- Step J0: markers `1 1 1 0`; base `3735 tests run: 3735 passed, 31 skipped`; all five `--check` runs apply (P 6, Q 3, U 3, W 1, V 1); the FOLLOWUPS merge has no conflict.
- RED: `exit 100`, `2 tests run: 0 passed, 2 failed`; the twelve lines match §9.4's list under `diff`.
- GREEN: `19 tests run: 19 passed` (B1 rows by exact name).
- Close: nextest `3737 tests run: 3737 passed, 31 skipped`; doc ok; fmt and clippy `-D warnings` clean; vendor-freshness OK; regtest `31 tests run: 31 passed, 0 skipped`; TRACE 19 B1 rows.
- Quote check: this branch alone `3656 rows … 0 new … 0 stale` (strands nothing, so no allowlist entry); merged after P, U and W `3675 rows … 3054 quote spec text … 0 new … 0 stale`; `test_trace_quote_check.py` OK; `test_plan_edits.py` OK.
- Toolkit (scratch worktree at `0e458541`): V1 applies; `root-shaped.sh` exit 0; markdownlint `0 error(s)`; cspell 0 issues; lychee `--offline` exit 0. I did not run the full `tests/lint.sh` with the `md`, `mk` and `ms` binaries: V1 changes prose only and no flag, and the plan does not use them.

## Questions for the owner (not decided here)

1. **The row-paths line has the same class.** `count_words` drives the
   "this row leaves these paths" line of `address --compromised` (§7
   `address`, the retired text). By reading the code (not measured), it
   writes a `multi` bare, joins an `and` with a plain space and writes a
   `thresh` as "k of (…)". So a `multi` within an `and` there would read
   like "1 of B, C E". Should "Groups" also cover that line? Its text is
   spec-quoted and it is review r2 M-1's function (FOLLOWUPS
   `mr-count-words-literal-one`), so I left it out of scope, as the brief
   says.
2. **The rule wraps by kind (§9.3 (4)).** A general `thresh` within an
   `and` gets a second pair of parentheses:
   "(1 of (A, after height 1,260,000)) and B". The alternative is to wrap
   only a bare "<k> of", which is shorter but makes the rule depend on the
   form. I chose the uniform rule. Say if you prefer the other.

## Owner rulings and follow-up (2026-10-12)

The owner answered both questions: (1) "yes", the row-paths line follows
the same rule; (2) "keep it", the rule goes by kind. Both rulings are in
the §4 status entry. Commit `352cdef0` carries the change.

**The row-paths line, measured on `build/batch-1` `fada29c5`.** I built
six cards with `hot_card(J1_TEMPLATE, …)` and ran `address --shape 1
--slot 1 --compromised`. That ran `count_words` against the real binary.
Besides the missing parentheses, it joins an `and` with a bare space.
That is a second defect in the same class, and the parentheses alone do
not fix it ("(1 of B, D) E", "B D"). So the line now writes its `and` as
the summary does. I made that call to meet ruling (1), and the spec says
so. The owner can overrule it.

| Shape 1 (row `off …`) | Before | After (asserted, GREEN passes) |
|---|---|---|
| `and_v(v:multi(1,@0,@1),pk(@3))` | `1 of B, D E` | `(1 of B, D) and E` |
| `and_v(v:multi(2,@0,@1),older(52560))` | `2 of B, D 328 days after each deposit confirms` | `(2 of B, D) 328 days after each deposit confirms` |
| `and_v(v:pk(@0),or_d(multi(1,@1,@3),older(52560)))` | `B (1 of D, E or 328 days …)` | `B and ((1 of D, E) or 328 days …)` |
| `thresh(2,multi(1,@0,@1),s:pk(@3),sln:older(52560))` | `2 of (1 of B, D, E, (nobody or 328 days …))` | `2 of ((1 of B, D), E, (nobody or 328 days …))` |
| `and_v(v:pk(@3),andor(pk(@0),older(52560),pk(@1)))` | `E (B 328 days … or D)` | `E and ((B 328 days …) or D)` |
| `and_v(v:pk(@0),pk(@1))` | `B D` | `B and D` |

The rule does not fix review r2 M-1's literal `1`. Measured after GREEN,
it still prints `path 1: 2 of (B, D, (nobody))`, because `(nobody)` is
an `or`, which already has its parentheses. So
`mr-count-words-literal-one` stays open and unchanged. The pinned
row-paths lines (key plus lock) are byte-identical.

**Gate** (scratch merge into `fada29c5`):
- Every `--check` applies: P 6, Q 5, U 3, W 1, V 1.
- RED: 3 tests fail, with the 14 listed lines. GREEN: 20/20.
- nextest: 3738 passed, 31 skipped. Regtest: 31/31.
- doc, fmt, clippy and vendor checks are clean.
- Quote check: 0 new, 0 stale. Toolkit lints are clean.

The manual does not show the row-paths line, so V1 is unchanged.

**Undecided:** nothing new.

## Owner ruling: set braces (2026-10-12)

The owner chose **set braces** ("I accept: B: switch to set braces").
This replaces the parentheses rule and the "keep it" ruling. The owner
also asked me to carry two coverage rows: spec PR 88 review r1 M-1 (r2
K-1) and this PR's review r1 M-1. I had begun folding the second into
the old rule; I discarded that unfinished fold. Commit `68cc1c4d` holds
the spec and plan rewrite and its gate; commit `9381756f` holds the
FOLLOWUPS marks.

**The rule.** Every "<k> of" list prints as "<k> of {…}", whole paths
included, with members joined by ", " only. Parentheses appear only
where an `and` and an `or` mix: an `or` inside an `and`, or an `and`
inside an `or`. That includes an `and` that carries locks. An `and`
inside an `and`, an `or` inside an `or`, a list member and a whole path
get none of their own. The row-paths line follows the same rule, and
its `and` is joined by " and ".

**Details I settled from the ruling's principles** (none felt open; say
if any reads otherwise):
- An `or` no longer carries its own parentheses. A whole-path `or` reads
  "A or B now" (was "(A or B) now"). An `or` member reads
  "2 of {A, B, C or D}".
- An `and` member keeps its "and": "2 of {A, B and C, D}". Inside braces
  only ", " separates members.
- A lock-suffixed `and` counts as an `and`. So inside an `or` it is
  wrapped: "((B 4,320 blocks …) or C)".

**Measured on `fada29c5` (RED), asserted and passing (GREEN):**
- 7 existing tests change: 6 that print a list, plus row 11's
  "(A or B) now".
- 6 B1 TRACE rows are rewritten. One of them,
  `b1_address_shape_summary_open_thresh`, has a quote this PR strands;
  the fold's edit P23 rewrites it.
- 3 new tests, now named `b1_summary_lists_braced`,
  `b1_address_shape_summary_braces` and
  `b1_address_compromised_row_paths_braces`. They have 15, 3 and 7
  lines, and the 7th row-paths line is `B and D and E`.
- Row 14 is added to `b1_summary_open_part_simplified`.
- Sample row-paths output: "1 of {B, D} and E", "B and D",
  "B and (1 of {D, E} or 328 days …)".
- Review r2 M-1's literal `1` now prints "2 of {B, D, nobody}". It is
  still wrong, and it stays open.

**Mutants:** the row-paths `and` part with `in_and` false prints
"B and (D and E)", and the test fails. `summary_simplify`'s
`0 => Count::And(rest)` gives "row 14: got "A and (B) now"", and the test
fails. The real code passes both.

**Gate** (scratch merge into `fada29c5`):
- Every `--check` applies: P 27, Q 4, U 3, W 1, V 1.
- J0's single expected quote miss is the one listed.
- RED: 10/10 fail, with 34 lines matching. GREEN: 20/20.
- nextest: 3738 passed, 31 skipped. Regtest: 31/31.
- doc, fmt, clippy and vendor checks are clean.
- Quote check: 0 new, 0 stale. Toolkit lints are clean.

**Merge fix:** 6756379a placed `mr-spec-batch-1-k2-r1-deferred-minors`
where `build/batch-1` adds its own entry, which made the fold's J0 merge
conflict. I moved it, text unchanged, to sit after `mr-batch-1-k2`.

**FOLLOWUPS:**
- Resolved: PR 88 r1 M-1 and PR 89 r1 M-1.
- PR 89 r1 items made moot by the rewrite: M-2, N-1, N-2, N-3, N-4 and
  N-6.
- Still open: M-3, N-5 and N-7.

**Undecided:** nothing beyond the three details above.

## Owner answers on the set-braces details (2026-10-12)

Commit `f4c09f6c` covers these, with its gate in the message:

1. A whole-path `or` reads "A or B now", with no parentheses. Agreed as
   written.
2. **Changed:** a list member that is an `and` or an `or` goes in
   parentheses: "2 of {A, (B and C), D}". The reason: a bare "and"
   inside braces still reads like a list joiner. A nested list is
   already braced, so it gets no parentheses: "2 of {A, 1 of {B, C}}".
   This applies to both lines. In the code, one
   `Within { And, Or, List }` context and `grouped` replace
   `mixed_part`. An `and` that carries locks is an `and`, so as a member
   it is wrapped too: "2 of {A, B, (C 144 blocks …)}".
3. An `and` that carries locks counts as an `and`, so inside an `or` it
   is wrapped. Agreed.

Measured outputs:
- open_thresh at (0, 0) now reads
  "2 of {B, D, (nobody or 52,560 …)}".
- The row-paths fourth line reads
  "2 of {1 of {B, D}, E, (nobody or 328 days …)}".
- Codec rows 10, 14 and 15 change. New rows: 16 (a nested list) and 17
  (an `and` carrying locks).
- Review r2 M-1 now prints "2 of {B, D, (nobody)}" and stays open.

Mutant: `grouped` without its `Within::List` arms makes rows 10, 14, 15
and 17, open_thresh, and the row-paths row fail. The two earlier mutants
are still caught.

Gate:
- Every `--check` applies: P 27, Q 4, U 3, W 1, V 1.
- RED: 10/10 fail, with 36 lines matching. GREEN: 20/20.
- nextest: 3738 passed, 31 skipped. Regtest: 31/31.
- doc, fmt, clippy and vendor checks are clean.
- Quote check: 0 new, 0 stale. Toolkit lints are clean.
