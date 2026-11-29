S3 decision: C (PROVISIONAL)

# PR #110 fold r2 STOP on ruling 3: the architect's decision

Author: Opus, xhigh. Read-only on `tools/trace-runs-lint` at `4b22615c`. Every count below was measured on scratch copies under `/scratch/cache/trace-runs-s3-scratch/`, each run once. Owed to Brian for ratification.

## Decision

**C:**
- Do not build ruling 3's tightening. Record it as FOLLOWUP `trace-runs-lint-partial-advice-exact`.
- Keep ruling 3's four fixtures, with the verdicts the lint gives today. Fixtures 2 and 3 become known-limit pins, the way ruling 2's are.
- Close the gap that lets a partial-advice follow pass wrongly today: a verb typed in a function that **returns** the command (RETTYPED).
- Allowlist 323 -> 324 (+1: L5299). No TRACE edit and no test under `crates/` changes.

## Why

1. **The tightening cannot fix any C-class pass.** Every run it rejects runs a printed command, with extra or different words added. On the head, measured (`probes/subcase_probe.py`, `tools/rule3_probe.py`):
   - printed + named flag: runs; + another flag: runs; + named flag + `--json`: runs;
   - fully typed + named flag: runs nothing printed;
   - sub-cases on a printed base: one alternative appended, a flag with no value, a word replaced in place, `--network mainnet`: all run;
   - a typed `--destroyed root`: runs nothing printed (`"root"` is a verb).

   This is the same kind of precision gap as ruling 1's verb match, which Brian deferred. Checking flags while any printed command still counts would be inconsistent.
2. **It removes nothing, and it costs a lot.**
   - All 8 partial-advice tests type their base command: L4134 pins only; L5302 uses the `run` closure; L5427 uses `slip("member", …)`; L6945, L6955, L6958 and L7008 use `los_args` + `los`; L10830 uses `args("verify", …)`. I read each one.
   - B would still need: a row scope (the text test takes 39 rows, 18 of which run today, and misses L4134, L5302 and L10830; a TRACE marker means a TRACE edit in a tools PR); a model of argv words (the script tracks taint, not word order); and four sub-case rulings.
3. **The C-class gap is elsewhere, and it is where partial advice is followed.** The honest way to follow "rerun with `--flag`" is the holder's own typed command plus the printed words. The header says that "a printed value inside a typed command is not a run". On the head, though, the lint passes it when the typed command comes from a function that returns it rather than running it (`probes/typed_base_probe.py`):
   - typed in a local `vec!`: runs nothing printed;
   - from `base_args()` or from a method `c.args()`: **runs**.

   Real instance: **L5299** `jf8_rp_b3_the_sheets_records_with_the_xpub_filled_in_remint_the_card` runs `mr(&remint)`. There `remint = c.args()` (`m13a_common::Cr::args` types `"create"`) with the printed `--keys` records spliced in. This is review r1's C2 shape (Critical), and fold r1's C2 fix missed it. Unclosed, it also gives every partial-advice row a way off the allowlist that ruling 3's fixture 4 says must fail.

## The rule (RETTYPED)

A function that runs nothing (not EXEC) and whose tail or `return` holds any of these is RETTYPED:
- a typed verb;
- a variable holding one;
- a call of a RETTYPED function.

It is a fixpoint, so any depth counts. A call of a RETTYPED function, in any place where a typed verb retypes (the sink's arguments, the variables they name, TYPING), types the verb too. It is "any candidate", as for retyping.

**Scope:** every printed-command row. There is no marker and no text test. The change only adds retypes, so it can never pass a row that the head fails.

**The EXEC exclusion is required.** With it dropped, 20 rows are new misses (L5299 plus 19 genuine runs, e.g. L7024 `fj3_proc_page_root_stolen`). The cause is that `p_page_exactly` runs `mr procedure`, and what a run returns is printed text. The excluded shape, a builder that also runs something, is named and pinned as a known limit.

## Sub-cases (decided: today's verdict stands; the fold does not change them)

| sub-case | outcome on a printed base | where it is recorded |
|---|---|---|
| alternatives (L4134, L5302) | appending any one, all or none counts | FOLLOWUP item 1 |
| flag without its value (L4134, L7008) | counts | FOLLOWUP item 1 |
| "in place of" (L6958) | a word replaced by a typed word counts | header limit + FOLLOWUP item 1 |
| a flag named as wrong (L10830) | `--network mainnet` appended counts | FOLLOWUP item 1 |
| on a typed base (every real test) | runs nothing printed; the row stays allowlisted | header, fail-closed list |

## Fold instructions (no judgement)

1. On `4b22615c`: `git apply /scratch/cache/trace-runs-s3-scratch/s3-fold.patch`. The patch is 319 lines, sha256 `19c886a649aba6230496f7ac0b9b70decbeeaa0081185a8309d7fb4eeff33fcb`, and `git apply --check` passes on `4b22615c`. It is the exact text of every edit below, and it includes the rewritten allowlist.
2. `scripts/trace-runs-check.py`:
   - `Crate.__init__`: after `_own_memo`, compute `self.rettyped = self._fix(self._returns_typed)`, then clear `_typed_memo`.
   - New `_returns_typed(g, s)`: it returns False for EXEC; otherwise it sets `self.rettyped = s`, clears `_typed_memo`, and tests `_typed_at` on each `_tails` span.
   - `_typed_at` also returns True for a call site in `[lo, hi)`, outside the skip spans, with any candidate in `self.rettyped`.
3. Header:
   - Definition 2 gains the RETTYPED sentence.
   - "Known limits", fail closed: add "a typed word that spells a verb retypes even as a flag's value (`--destroyed root`)", and "partial-command advice … followed on a command the test typed … stays allowlisted".
   - "Known limits", can pass wrongly: add "a printed command with typed words appended or put in place of its own counts, whatever the words … (FOLLOWUP `trace-runs-lint-partial-advice-exact`)", and "a verb typed in a function that also runs a command".
   - The sentence about pins becomes "Each of the last four is pinned by a fixture the lint passes (FOLLOWUPs `trace-runs-lint-partial-advice-exact` and `trace-runs-lint-known-limit-shapes`)".
4. `scripts/test_trace_runs_check.py`: add `PARTIAL_ADVICE_RS` (10 fixtures) and `class PartialAdviceTests` (7 tests), with their own TRACE built from `PARTIAL_ADVICE_QUOTE = '"`verify` says: rerun with `--network signet`"'`. Expected results:

| test | fixture(s) | expect |
|---|---|---|
| `test_a_printed_command_with_the_advised_flag_runs` | `row_rerun_named_flag` | runs (ruling's fixture 1) |
| `test_known_limit_a_printed_command_with_another_flag_runs` | `row_rerun_other_flag` | runs: a PIN (fixture 2) |
| `test_known_limit_a_printed_command_with_the_flag_and_more_runs` | `row_rerun_named_flag_and_more` | runs: a PIN (fixture 3) |
| `test_a_typed_command_runs_nothing_printed` | `row_rerun_typed_with_named_flag`, `row_rerun_typed_base_printed_flag` | PIN miss (fixture 4) |
| `test_a_command_a_function_returns_with_its_verb_typed_is_typed` | `row_rerun_returned_base_printed_flag`, `…_returned_base_two_levels_down`, `…_method_base_printed_flag` | PIN miss (RETTYPED) |
| `test_a_returned_command_that_is_not_the_argv_does_not_stop_a_run` | `row_runs_beside_a_returned_base` | runs |
| `test_known_limit_a_verb_typed_by_a_function_that_also_runs` | `row_limit_base_from_a_running_fn` | runs: a PIN |

5. `python3 -I scripts/trace-runs-check.py --write-allowlist`. The allowlist goes from 323 to 324 entries. Its whole diff is exactly this one line:
   `+["jf8_rp_b3_the_sheets_records_with_the_xpub_filled_in_remint_the_card", "runs nothing printed"]`
   Running rows go from 100 to 99. L5554 and L5555 lose the `fh_5a` flow but still run through `follow_route`'s printed `md` route.
6. `design/FOLLOWUPS.md`: append the entry below after `trace-runs-lint-known-limit-shapes`.

## RED first, and the pins can fail (measured)

- The new test file on the **head** script: 45 tests, 1 FAIL (`test_a_command_a_function_returns_with_its_verb_typed_is_typed`). That is the RED step.
- Mutation m1 (a typed `"--flag"` literal retypes): both partial-advice pins go red.
- Mutation m2 (the EXEC exclusion dropped): `test_known_limit_a_verb_typed_by_a_function_that_also_runs` goes red.

## Gate on the trial fold (`/scratch/cache/trace-runs-s3-scratch/fold`, each run once)

| command | exit | result |
|---|---|---|
| `test_trace_runs_check.py` | 0 | Ran 45 tests, OK |
| `test_trace_quote_check.py` | 0 | Ran 22 tests, OK |
| `trace-quote-check.py` | 0 | 189 pieces: 0 new, 189 allowlisted; 0 stale; 0 unparsed |
| `trace-runs-check.py` | 0 | 423 rows: 99 run, 323 run nothing printed, 1 not found; 324 misses: 0 new, 324 allowlisted; 0 stale; 0 unparsed |

Review r1's probes, run with the fold's script and allowlist, each exit 1 with the same named miss as in fold r2:
- a2 and a3: L11139;
- d4: UNPARSED L1472 and L11147;
- d1': UNPARSED L11138 and L11147;
- f2: L11147.

## FOLLOWUP entry (exact; it is in the patch)

```
### `trace-runs-lint-partial-advice-exact` — partial-command advice: the TRACE runs lint does not check the advised words (PR #110)

- **Surfaced:** 2026-10-27, `design/agent-reports/trace-runs-lint-fold-r2.md` STOP on ruling 3; decided (PROVISIONAL, owed to Brian) in `design/agent-reports/trace-runs-lint-s3-architect.md`: ruling 3's tightening is not built in PR #110, since it removes no allowlist entry and rejects only runs of a printed command; its four fixtures are kept, two of them pinning this limit.
- **Items:** (1) a later check that a run of partial-command advice ("rerun with `--flag`") adds to a printed command exactly the advised words, nothing else typed: today `row_rerun_other_flag` and `row_rerun_named_flag_and_more` pass (`test_known_limit_a_printed_command_with_another_flag_runs`, `test_known_limit_a_printed_command_with_the_flag_and_more_runs`, `PartialAdviceTests` in `scripts/test_trace_runs_check.py`); it must first decide which rows it governs (TRACE marks none; the text test "a backticked `--` span, no command, no bare verb" takes 39 rows and misses L4134, L5302 and L10830) and the four open sub-cases: alternatives (L4134, L5302), a flag named without its value (L4134, L7008), "in place of" (L6958), a flag named as wrong (L10830); (2) a verb typed in a function that also runs a command is not seen (RETTYPED takes only functions that run nothing; with EXEC functions taken too, 19 genuine runs are judged retyped): `row_limit_base_from_a_running_fn`, `test_known_limit_a_verb_typed_by_a_function_that_also_runs`. Closing a limit turns its test red; the closing PR flips it to assert the row fails.
- **Owning phase:** none.
- **Status:** open.
```

## For Brian (ratify)

- The +1 entry (L5299) departs from fold r2's rule that an added entry is a STOP. It is the price of not passing a C2-shape row. L5299 then joins its partial-advice siblings (L5302, L6955, L6958) on the allowlist.
- Ruling 3's goal, a way off the allowlist, is already met for a run that starts from a printed command. No real test runs that shape: each one types the holder's own command, which stays a fail-closed limit by the header's own rule.
