# TRACE runs lint: build report

Brief: `refugium-coordinator/coordinator/briefs/trace-runs-lint.md` (owner
ruling 2026-10-27, from the architecture review). Branch
`tools/trace-runs-lint` from `origin/master` 6b210222, worktree
`/scratch/code/shibboleth/mr-trace-runs-lint`. Draft PR #110.

## What was built

- `scripts/trace-runs-check.py`: stdlib only. Same shape as
  `trace-quote-check.py`: `--write-allowlist`, `--report-only`,
  `--list-known`, and `--list`, which prints every printed-command row with
  its verdict and the function that runs. It reuses the quote checker's
  cell reading (`split_cells`, `CELL_BAR`, `norm`), so both scripts read a
  TRACE row the same way.
- `scripts/test_trace_runs_check.py`: stdlib `unittest`, 27 tests on a
  fixture repo (a TRACE file and one test crate).
- `scripts/trace-runs-allowlist.txt`: 163 entries, written from master.
- `.github/workflows/trace.yml`: the "TRACE quote check" job gains two
  steps, the checker's tests and the check. The trigger paths gain the
  checker's three files, `crates/*/tests/**` and
  `crates/mr-cli/src/main.rs`.
- `CLAUDE.md` "Process gates": one sentence naming the check and its
  allowlist rule.
- No TRACE row and no test was changed.

TDD: the RED commit `d044cab3` adds the tests alone. They fail with
exit 1 because the checker does not exist yet. The GREEN commit is
`de5ce2cf`. Three tests were written during GREEN, when the real-repo
data showed analysis gaps: prefix constants, inline format arguments and
the verb guard. The prefix-constant test failed first (`row_const_runs`,
7 != 8 runs), and then the fix landed.

## Definition 1: printed-command row

A row counts when all of these hold:
- it is a data row of a TRACE table whose third column is "Quote", read
  as `trace-quote-check.py` reads it;
- it is not retired: there is no `**RETIRED` in the row and no
  "(retired)" in its Test cell.

It is then a printed-command row when at least one of these signals
holds:

- **quote**: the Quote cell, normalised as the quote checker does, names
  a command, and the row's Kind (or Class) is not F, A or V. A command
  is one of:
  - `mr` followed by one of mr's 15 verbs;
  - `mk`, `md` or `ms` followed by a word;
  - `bitcoin-cli`.
- **run note**: some cell of the row says "run what you print",
  "run-what-you-print", "as printed", "followed literally" or "advice
  followed" (any case).
- **hint**: the Rule (or Behaviour) cell names a command. With its
  `--flags` removed, it also names one of: a hint, advice, a remedy, a
  next step, a way out, a lead, "printed command", or "prints the …
  command".

## Definition 2: the test runs a printed command

The check is static. It runs over every `.rs` file under `crates/*/tests`,
with comments and literal contents blanked. Three things inside literals
are kept: backticks, a command word that starts a literal, and the names
of inline format arguments.

- **Finding the test.** The row's tests are the snake_case names in its
  Test cell that sit outside brackets. A name is found when a `#[test]`
  function of exactly that name exists.
- **SOURCE.** A SOURCE expression takes a command out of printed text.
  It is one of:
  - a search or split whose pattern starts with a backtick;
  - a search or prefix test whose pattern starts with a command word, or
    is a constant whose text starts that way;
  - a call of a SOURCE function, which is a function whose tail or
    `return` expression is tainted.
- **Taint.** A variable is tainted when `let`, `for … in`, an assignment
  or a `push`/`extend` gives it a SOURCE expression or another tainted
  variable.
- **EXEC.** An EXEC function starts a process (`Command::new`), is an
  `*_in_process` tool model, or calls an EXEC function.
- **FLOW.** A FLOW function passes a SOURCE expression or a tainted
  variable to one of these, as an argument or as the receiver:
  - an EXEC call;
  - `Command::new` together with its builder chain;
  - a `let` closure that calls an EXEC function.
- **The verdict.** The test runs a printed command when it, or any
  test-crate function it reaches through calls, is a FLOW function.

The script's header holds the full text, including how calls are
resolved and the known blind spots.

## The numbers (master 6b210222)

| | rows | of which run |
|---|---|---|
| printed-command rows | 279 | 116 |
| selected by quote | 130 | 27 |
| selected by run note | 156 | 105 |
| selected by hint | 29 | 7 |

A row can be selected by more than one signal.

- **Allowlisted:** 163 entries. All 163 have the cause "runs nothing
  printed".
- **Not found:** 0 rows name a test that is not found. There are 75
  Quote-table rows with a test name that does not resolve, and none of
  them is selected: they are retired rows, unit tests under `src/`, and
  P0 and M15 rows whose tests live outside these test crates.
- **Unparsed:** 0.

For comparison, the architecture review's name-based heuristic counted
111 RUN tests across the whole suite. This check counts 179 of the
4,214 `#[test]` functions with a flow in reach, 160 of them in their own
body.

## Calibration

The 156 run-note rows were the calibration set, because each of them
claims that its test runs what it prints. Each analysis gap was fixed
when a test that really ran a printed command was judged pin-only:

- the scoping of method calls;
- closure parameters;
- `md descriptor` lines that are printed without backticks;
- the `CALL_FEED` constant;
- inline `{rest}` format arguments.

Spot-checks of the 51 run-note rows still judged pin-only found three
kinds of test:

- tests that **retype** the command, such as
  `fj1_gate_verify_digest_runs` (it builds `verify --digest` itself) and
  `jf8_e_pr67_4_the_rerun_followed_hands_out`;
- **advice with no command**, such as
  `jf8_rp_d20_the_wrong_seed_refusal_followed_with_the_right_seed_passes`;
- **pure pins**.

Spot-checks of the "runs" verdicts reached only through a helper found
named runners: `run_printed*`, `follow_route`, `fh_5a`/`fh_5b` and
`follow_alice_and_bob`.

## Choices for the owner

1. Three selection signals (quote, run note, hint). Why: the brief
   names the first and the third, and the run note catches rows that
   claim a run, which is where a pin gives false assurance.
2. Kind F, A and V are left out of the quote signal only. Why: those rows
   quote a synopsis, an algorithm or a vector, not output. They still
   count if a run note or a hint selects them.
3. A command is `mr` plus one of the 15 verbs, `mk`/`md`/`ms` plus a
   word, or `bitcoin-cli`. The script fails with exit 2 if the verb list
   differs from `enum Command` in main.rs. Why: the list must not go
   stale silently.
4. Retired rows are skipped. Why: TRACE's legend says a retired row is
   not counted and has no test.
5. "Runs" means that the executed text comes from what the binary
   printed. A command the test typed itself does not count, even when it
   is equal. Why: the point of the rule is to catch drift between the
   printed text and the run, and a retyped command cannot catch it.
6. Any printed command that the test, or a helper it reaches, runs
   counts, not only the row's own. Why: a static check cannot tell which
   printed command a row means, so this errs toward passing.
7. `*_in_process` models count as execution. Why: JF8 set the standard
   "real tool where present, in-process always".
8. Fixture helpers that are not named as executors do not count. One
   example is `fj1_common::plate_of`, which mints a plate from the
   printed kit line. Why: in the draft analysis, counting it added 27
   tests (201 against 174), mostly tests that retype their command.
9. Tests are looked up only among `#[test]` functions under
   `crates/*/tests`, as the brief says. Unit tests under `src/` would be
   "not found". Why: the brief scopes it so. Today no selected row needs
   it.
10. "Test not found" can be allowlisted, with its own cause, unlike an
    unparsed row. Why: this PR may not change TRACE rows, so a miss of
    that kind has to be listable.
11. The allowlist is keyed by the Test cell text plus the cause, as the
    quote checker keys by the Test cell. Why: if a miss changes cause,
    one entry goes stale and a new one appears, so the change is visible.
12. A multi-name Test cell runs if any of its tests runs, and each name
    that is not found is its own miss. Why: one running test covers the
    row's command.
13. The allowlist only shrinks. A PR that writes or changes a
    printed-command row, or its test, makes the test run and drops the
    entry. Why: this follows the quote checker's "never adds one" for
    TRACE-changing PRs.
14. The check runs as steps in the existing "TRACE quote check" job,
    not in a new job. Why: the coordinator's merge checklist names that
    check.
15. The trigger paths include `crates/*/tests/**` and
    `crates/mr-cli/src/main.rs`. Why: a change to a test can turn a run
    into a pin, and the check must see it.
16. Calls are resolved by name and scope, with no types. Why: stdlib
    Python cannot type-check Rust. Name collisions can over-accept a
    little, and the blind spots in the next item under-accept.
17. Known blind spots: a line found by a pattern held in a local
    variable, and printed text written to a child's stdin inside the
    test's own body. Why: either would need real data flow. Rows missed
    this way stay in the allowlist. One example is
    `jf4_regtest_printed_scan_call_runs`.

## Gate (head de5ce2cf)

| command | exit |
|---|---|
| `python3 scripts/test_trace_quote_check.py` | 0 (22 tests OK) |
| `python3 scripts/test_trace_runs_check.py` | 0 (27 tests OK) |
| `python3 scripts/trace-quote-check.py` | 0 (189 allowlisted, 0 new, 0 stale, 0 unparsed) |
| `python3 scripts/trace-runs-check.py` | 0 (279 rows, 116 run, 163 allowlisted, 0 new, 0 stale, 0 unparsed) |

Locally the check takes about 6 s.

## CI

Head `de5ce2cf`, PR #110. Both runs are green.

- **CI workflow:** run 40609753105, conclusion success.
  - clippy, doc, fmt and the vendor check pass.
  - `cargo test` passes on linux (4m2s) and windows (8m34s); macos is
    skipped by the run decision.
  - regtest (Bitcoin Core 31.1) passes.
- **TRACE quotes workflow:** run 40609753063, conclusion success. All
  four steps of the "TRACE quote check" job ran.
  - The runs checker's tests: 27 OK.
  - The new check printed the same line as the local run: "279
    printed-command rows … 116 run a printed command, 163 run nothing
    printed … 0 new, 163 allowlisted; 0 stale allowlist entries; 0
    unparsed".

The report commits re-trigger both workflows. A `pull_request` path
filter looks at the PR's whole diff, not at the last commit.
- `5353f717` (de5ce2cf's code tree plus this report): CI 40610790880
  success, TRACE 40610790975 success.
- `d9577da5`: the runs were superseded by the next push.
- This correction's own commit is checked in the hand-off, not here.

## Owed

- The mandatory independent whole-diff adversarial review (RULES.md)
  must run before PR #110 leaves draft.
