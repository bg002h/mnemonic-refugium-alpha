# W-14 stage 1 build plan: test-section author brief (common part)

You write the tests of one section of the W-14 stage 1 build, for a build
plan that a Sonnet implementer will execute with no judgement. The code is
already built by the plan's lead. Your tests become the plan's RED step.

## Where things are

- Repo: `/scratch/code/shibboleth/mnemonic-refugium` (read its `CLAUDE.md`).
  Local branch `steps/w14s1` holds the finished stage 1 code, commit by
  commit, on the base `96fcc847` (spec PR 112, `spec/w14-stage1`):
  `c53b7eac` D (skeleton: `bip85::grown` as a stub, the per-root types),
  then W (walk 2b), H (horizon high bit), C (printed checks name
  `--letters`, RPI), P (per-root `--root-letters`, `--grown none`, texts,
  pages), L (the later-card line per root, G31), then `af5fc21b` R0 (the
  shared fixtures `crates/mr-cli/tests/w14s1_common/mod.rs`: R3, R3A, R3S,
  `with_root_letters`, `without_root_letters`; and the header of
  `crates/mr-cli/tests/w14s1_cli.rs`).
- Normative: `design/SPEC_refugium_mr1.md` §11.1 (stage 1) and the sections
  it names; TRACE `design/TRACE_mr_v0_1.md` section "W-14, stage 1:
  derivation and record grammar (spec)" (its preamble, **Fixtures** and
  rows) and *Rows stage 1 changes*; FOLLOWUPS `w14s1-runs-owed`,
  `w14s1-runs-changed-allowlisted-rows`, `w14-stage1-spec-r{1..4}-deferred-minors`.
- Existing fixtures: `crates/mr-cli/tests/fj2_common/mod.rs` (RN `rn()`,
  RA `ra_args`, RS `rs_args`, RNR `rnr_args`, `fx_stdin`, `run_create`,
  `create_in`, ...), `fj1_common` (N, A, `key`, `word1`, `s`, `roles`),
  `fj3_common`, `root_fixtures` (FX1..FX8, journeys j1, j3b, j4).

## Setup (do exactly this)

```sh
git -C /scratch/code/shibboleth/mnemonic-refugium worktree add -b sec/w14s1-<X> /scratch/code/shibboleth/mr-w14s1-sec-<X> af5fc21b
cd /scratch/code/shibboleth/mr-w14s1-sec-<X>
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-<X>-target MR_REQUIRE_TOOLS=1
```

<X> is your section letter (lower case in paths). Run tests with
`cargo nextest run --locked -p <crate> -E 'test(/(^|::)<row>$/)'`; capture
any long run once to a file under `/scratch/cache/w14s1-sec-<X>-gate/` and
grep it. Never `--release`, never `git stash`, never write under `/tmp`.
The machine has 24 cores; nextest is parallel already.

## Rules for every test you write

1. A new row's test is named exactly as its TRACE row. New CLI rows go in
   `crates/mr-cli/tests/w14s1_cli.rs`, appended as your section's block,
   opened by the line `// ---- section <X> ----`. Every non-test item you
   add there (helper fn, const, type) is named with the prefix `<x>_`
   (your letter, lower case): six sections append to this one file.
2. Do not edit `w14s1_common`, `fj1_common`, `fj2_common`, `fj3_common`,
   `root_fixtures` or any `crates/*/src` file (src only to try a mutation,
   reverted at once with `git checkout -- <file>`). A fixture you need
   that the commons lack goes in your block, prefixed.
3. Expected texts come from the SPEC (the row's Quote and Rule, the
   paragraph it names), with `\"` read as `"` and the spec's line breaks
   joined by one space; never copied from the program's output. Values the
   spec does not print (card strings, set ids, an index the spec does not
   give) are computed by the fixtures or measured on the final code, with
   a comment saying how. If the program's text differs from the spec's,
   that is a code defect: report it as a STOP and leave that row's test
   pinning the spec's text (it will fail; say so).
4. A test does what its TRACE Rule says. "<fixture>'s command with
   `--root-letters` X" means X replaces the fixture's own `--root-letters`
   values (`w14s1_common::with_root_letters`); "with `--grown` X" adds X.
   Where a Rule cannot be followed as written, implement your reading and
   give, in your report, the exact replacement text of the row's cell.
5. Run what you print: a row about a command `mr` prints (or tells the
   holder to run) takes the command out of the printed text (never
   retypes it), fills its CAPITALS or placeholders as the row says, runs
   it, and checks its exit code and output. Then run
   `python3 scripts/trace-runs-check.py`: each of your "printed" rows must
   be judged a run. In `scripts/trace-runs-allowlist.txt`, delete the
   owed line `["<row>", "test not found: <row>"]` of each of your rows;
   for a row that FOLLOWUPS `w14s1-runs-owed` marks (P) and the lint
   still cannot judge, put `["<row>", "runs nothing printed"]` in its
   place, and nothing else. For an existing row your section rewrites that
   holds `["<row>", "runs nothing printed"]` (FOLLOWUPS
   `w14s1-runs-changed-allowlisted-rows`): make its test run the printed
   command and drop the line where the row is about a whole printed
   command; otherwise keep the line and give the reason in your report.
   The check must end with 0 new and 0 stale for your rows.
6. Every row you write or rewrite names one ONE-LINE mutation of
   `crates/*/src` that makes it fail, measured: apply it, run that row
   alone, see FAIL, revert. Report it as `path:line: <old> -> <new>`. A row
   for which you find none: say so (it does not check its rule).
7. Lessons that bind (fold J builds): every input a rule names gets its
   own leg or row; every stated order between two rules or refusals gets
   a row; every agreement check gets its disagreeing leg. If a rule in
   your scope has an input, order or disagreeing leg no row covers, add a
   row (named `w14s1_<...>`), write its TRACE row text in your report, and
   its test. Keep these few and real.
8. Stranded quotes (TRACE *Rows stage 1 changes*, the 24 rows in
   `scripts/trace-quote-allowlist.txt`): for each in your list, rewrite
   the row's Quote cell (and its Rule cell if it no longer says what the
   test checks) to the current spec, and drop its allowlist entry, so
   `python3 scripts/trace-quote-check.py` reports 0 new and 0 stale for
   them. Edit only your rows' cells in TRACE.

## Deliverables (in your worktree, three commits on your branch)

1. `sec <X>: tests` — every test file change.
2. `sec <X>: TRACE and lint lists` — your TRACE cell edits and the
   allowlist lines (runs and quote) of your rows.
3. `sec <X>: report` — `design/plan-w14s1-parts/<X>-report.md`: (a) a
   table `| row | file | new/rewritten/deleted | mutation killed | runs
   lint |` with one line per row; (b) STOPs (code defects, with the
   spec text and the program's); (c) TRACE row-text changes you made, each
   with why; (d) added rows with their full TRACE row; (e) for each
   FOLLOWUPS deferred minor that names one of your rows or texts, a
   proposed disposition (built here with row X / stays Minor because ...);
   (f) for each of your allowlisted "runs nothing printed" rows: dropped
   or kept (reason); (g) the commands you ran and their result lines
   (the section's rows: `N tests run: N passed`; trace-runs-check and
   trace-quote-check summary lines; clippy and fmt).

Before the report: `cargo fmt --check`; `cargo clippy --locked
--all-targets -- -D warnings` with the toolchain above; every test you
touched passes on your branch; `git status` clean after the commits.

Write the report file as your final action. Then return ONLY: your
branch, the three commit hashes, counts (rows new / rewritten / deleted /
added), the number of STOPs, the report path. At most 8 lines.
