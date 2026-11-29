fold r1: closed 4/4; allowlist 163 -> 323

# Fold r1 of PR #110 (TRACE runs lint)

Folds `whole-diff-trace-runs-lint-r1.md` (2C/2I/2M/1N), fold commit `35cb6809` on `tools/trace-runs-lint`. Author: Opus, xhigh. Brief: `coordinator/briefs/trace-runs-lint-fold-r1.md`. No TRACE row and no test under `crates/` was changed. `CLAUDE.md` and `trace.yml` were not touched because no fix needed them. The review's scratch was read, not edited. My probe copies and logs are in `/scratch/cache/trace-runs-fold-scratch/`.

## Findings

**C1 (selection), closed.** HINT gains the review's words, not narrowed: command, stem, recipe, rerun and call. A verb named bare in backticks counts in the Rule. The fix text as written leaves two of C1's own listed rows unselected:
- L1472: its verb and "command stem" are in the Quote;
- L10738: "command" is in the Quote.

So the hint signal also reads the Quote cell, as C1 requires ("every row listed above stays selected"). Every row C1 lists is now selected. Of the borderline rows, L10830 is selected and L797, L1064 and L1344 are not. Rows go from 279 to 423: 144 new, of which 132 are pins, 11 run and 1 names a test not found. 25 of those 144 come only from the Quote cell, all pins, and some are over-selected ("never on the command line"); the review lets the owner narrow the list. Fixtures: `row_house_rule`, `row_house_quote`, `row_house_command` (probe d4).

**C2 (a printed value in a typed command), closed.** `Fn.raw` holds the unmasked body. A sink is a retype when its verb is typed, in any of these forms:
- a literal that is exactly a verb (not compared or matched against);
- a constant whose text is a verb;
- a `format!` or `concat!` whose text starts with `[mr ]<verb>`.

The verb can sit in any of these places:
- the sink's arguments;
- a variable they name (bound outside the arguments of other runs, searches and messages; a closure's own binding is not an argv);
- the closure the sink calls;
- a callee that runs one of its parameters under a typed verb (TYPING, at any depth).

The header now says "A printed value inside a typed command is not a run". Fixtures cover the typed verb in an argument, a variable, a closure, a helper, a helper two levels down, a generic helper, a constant and a `format!`. Four more fixtures must keep running: the output of a typed `create`, a helper's own typed `create`, a closure's name, and a verb in a message.

**I1 (text the test wrote), closed.** Each search (backtick, command word or constant pattern) has its receiver traced back to its root, through method calls, fields and indexes. It is not a SOURCE when that root is any of these:
- a literal;
- a `format!` or `concat!`;
- an UPPER_CASE constant;
- a variable bound to one of these.

Fixtures: a3's shape, a constant and a literal receiver. A second shape, the same flaw one level down, is closed too: a call that is given a whole backticked span the test wrote is neither a SOURCE nor a run. The span can come from a literal, a constant, or a variable bound to one, e.g. `follow("… `mr verify X` …")`. Fixtures cover a literal, a constant, a bound constant and a SOURCE helper.

**I2 (one entry hides a second row), closed.** When two printed-command rows share a Test cell, both are UNPARSED with the review's message. No rows share a cell today. Fixture: probe d1's shape with the entry already listed.

**Unsafe choices.**
- 1 and 3 (bare verbs): fixed by C1.
- 5: fixed by C2 and I1.
- 8: fixed by C2 (L7006 and L7052 now fail).
- 11: fixed by I2.
- 16: a call is a SOURCE, an EXEC or a run only when every candidate is one, and it retypes when any candidate does. Resolution goes to the same file, then to imported modules and their `pub use` re-exports, then to nothing. The old "else any" fallback had resolved library calls to unrelated test functions; for example `decode(…)` inside `jf8_pr64.rs::md_in_process` resolved to `m11_decode.rs::decode`. `ResolutionTests` covers ambiguous, unimported and re-exported calls (probe f2).
- 6: see STOP.

**Found while folding, fixed.** An `if let` / `while let` binding's value span ran through its whole block. That over-taints, which can pass a row wrongly. Fixture: `row_if_let_block`.

## Rows that now fail (27 of the 116 that ran; allowlisted)

- **Named by the review (7):** L3362 (I1); L5066, L5067, L5113 and L5163 (C2 step 2); L7006 and L7052 (step 3).
- **A helper or loop types the verb around printed arguments (10):** L5161 and L5179 (`follow_typed_line` asserts the printed verb, then types `"verify"`); L6911, L6945, L6955, L6958, L7008 and L7030 (`los()` types `lost-or-stolen`); L5302 and L5315 (`for verb in [..]`). The review's check 3 called L5161 and L6958 genuine, but C2's rule makes them retypes.
- **The test writes the expected line itself and runs its own copy (8):** L6614, L6655, L7001-L7005 and L7047. They assert that the output equals the copy first, yet choice 5 says "equal to the printed one or not".
- **Fail closed, a limit (2):** L5018 (its printed commands run through a closure parameter; it passed before only through a retyped `verify`) and L6256 (`at4_run` types `member` only in a branch this test does not take).

## TDD

RED, against the old script: `test_trace_runs_check.py` ran 36 tests with 8 failures. Each of the 19 must-fail fixture rows and the two must-fail resolution rows was judged "runs" or "not selected" by the old script. The four fixtures added after the first GREEN (generic helper, constant given, verb constant, bound constant) were each shown RED first. GREEN: 36 tests, OK.

## Gate (final head; each run once)

| command | exit | result |
|---|---|---|
| `python3 -I scripts/test_trace_runs_check.py` | 0 | Ran 36 tests, OK |
| `python3 -I scripts/test_trace_quote_check.py` | 0 | Ran 22 tests, OK |
| `python3 -I scripts/trace-quote-check.py` | 0 | 189 allowlisted; 0 new, 0 stale, 0 unparsed |
| `python3 -I scripts/trace-runs-check.py` | 0 | 423 rows (130 by quote, 156 by run note, 250 by hint): 100 run, 322 run nothing printed, 1 test not found; 323 misses, 0 new, 323 allowlisted; 0 stale; 0 unparsed |

The review's probes were re-applied to copies of this head. Each exits 1 and names its miss:

| probe | exit | named miss |
|---|---|---|
| a2 | 1 | `NEW … L11139 …canonical_strings: runs nothing printed` |
| a3 | 1 | the same |
| d4 | 1 | `UNPARSED` for L1472 and the new row (one Test cell) |
| d1' | 1 | `UNPARSED` for L11138 and the new row |
| f2 | 1 | `NEW … m11_verify_wrong_network_hint` |
| f2, with the review's dropped line | 1 | also `NEW L1281 m11_verify_vec_heir_kit_passes` |

The eight other probes still fail as before: a1, b1, b2, c1, c2 and d3 exit 1; e1 and e2 exit 2.

The allowlist went from 163 to 323 entries. 160 were added: 133 for newly selected rows (one of them `test not found: jf2_m3r1_m3_ordinal_ranked_over_printed_plates`) and 27 for newly failing rows. None was removed. The check takes about 6.7 s.

## Choices

1. **I1, L3362:** allowlisted rather than naming a limit, because naming the limit would hide the row.
2. **C2 step 3:** the check is applied to closures and callees (TYPING), not by listing L7006 and L7052. Listing them would still let any new caller of `rv()` pass. TYPING is per parameter: a typed sink counts only when it holds the callee's parameters, so a helper's own typed `create` does not stop it from running what it is given. The cost is the 10 rows above.
3. **C1:** the hint signal reads the Quote cell too (needed for L1472 and L10738). The word list is not narrowed: +25 rows.
4. **The typed-verb forms:** a literal that is exactly a verb, a constant or a template. A literal that only starts with a verb and a space is not one: that form matched search text such as `"root 1's plate: …"` and `.expect("current command")`, and stopped genuine runs.
5. **Ambiguity:** a call counts as a SOURCE, an EXEC or a run only when every candidate is one, and retypes when any candidate does. Both directions are the safe ones.
6. **Choice 3, clap renames:** this half is M1, a Minor. Not fixed, per the brief's Minors rule, though its "make every unsafe choice safe" rule also reaches it. The owner may overrule; the fix is a few lines in `check_verbs`.
7. **FOLLOWUPS:** M1, M2 and N1 are in `trace-runs-lint-r1-deferred-minors` (deferred-minor, end batch).

## STOP (not chosen; for the owner)

- **Choice 6's remainder.** Any printed command counts, not only the row's own. The review leaves this to the owner.
- **Two shapes can still pass a row wrongly, and are named in the header's "Known limits":**
  - a helper given test-written text that holds no whole backticked span, e.g. `follow("mr verify X")`;
  - a verb typed by concatenation, e.g. `"verify ".to_owned() + …`.

  Closing them needs per-argument analysis (which parameter a helper searches or runs). That is a design step that neither the review nor the ask settles.
- **Partial-command advice** ("rerun with `--flag`", now selected through "rerun"). Under C2 a test can run it only by typing the rest, so such rows can never pass and stay allowlisted. The review called them borderline; whether that is intended is the owner's call.
- **Not folded:** the review's ungraded design concern that "only shrinks" is not enforced by the tool.
