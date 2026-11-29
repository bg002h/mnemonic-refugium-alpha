# mr-batch-2 build plan: test-section author brief (common part)

You write the tests of one section of the mr-batch-2 build, for a build
plan that a Sonnet implementer will execute with no judgement. The code is
already built by the plan's lead. Your tests become the plan's RED step
(one commit, every row), then pass at the GREEN steps.

## Where things are

- Repo: `/scratch/code/shibboleth/mnemonic-refugium` (read its `CLAUDE.md`
  and `/scratch/code/shibboleth/refugium-coordinator/coordinator/RULES.md`).
  The LOCAL branch `lead/b2` (never pushed) holds the finished batch-2 code
  commit by commit on `61e111e9` (branch `plan/batch-2`: the frozen spec
  `c2a004aa` plus the plan's plan-owned edits, r3's I-1 to I-3):
  - `53b68195` D, the skeleton: new signatures, today's behaviour (the
    base's suite on it is the base's: 4301 pass, 3 fail). **D's src is
    the RED step's src.**
  - `4ff4bd72` GREEN O (items 1, 2, 3, 12), `4ab84520` F (item 4),
    `9fb1a746` N (items 5, 11; `fold_j_pages.in` regenerated), `87e4913e`
    U (items 6, 7, 9), `e005fd1a` C (items 8, 10): **C's src is the full
    GREEN.**
  - `b37ba612` tests base: the headers of `crates/mr-cli/tests/p13s_items.rs`
    and `crates/mr-codec/tests/b2_row_paths.rs` and their `all.rs` lines.
- Normative: `design/SPEC_refugium_mr1.md` §12 (from the line "## 12.
  mr-batch-2", items 1-12, *Tests that change*, Build impact (1)-(14)) and
  the sections each item names; TRACE `design/TRACE_mr_v0_1.md` section
  "mr-batch-2: twelve printed-command and wrong-data fixes (spec)" (its
  preamble, **File**, **Fixtures** and its `| B2 |` rows); FOLLOWUPS
  `mr-batch-2-runs-owed` (each row's class, (R) or (P)), the review reports
  `design/agent-reports/batch-2-spec-r{1,2,3}.md` (measured reproductions).
- Existing fixtures (read, never edit, except as your section brief says):
  `crates/mr-cli/tests/fj1_common/mod.rs` (testnet N, A, S, HS, HSP,
  `seed`, `rec`, `record_at`, `own_seed` via `root_fixtures`, `plate_of`,
  `create_output`, `words`, `ms1`, ...), `m13a_common`, `m13b_common`,
  `root_fixtures`, `fh_items.rs` (`md_encode_in_process`), `jf8_runprint.rs`,
  `b1_items.rs`. Grep before you write a helper: reuse what exists.

## Setup (do exactly this; N is your section number)

```sh
git -C /scratch/code/shibboleth/mnemonic-refugium worktree add -b sec/b2-sN /scratch/code/shibboleth/mr-b2-sec-N b37ba612
cd /scratch/code/shibboleth/mr-b2-sec-N
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export CARGO_TARGET_DIR=/scratch/cache/batch2-sec-N-target MR_REQUIRE_TOOLS=1
mkdir -p /scratch/cache/batch2-sec-N-gate
```

Run tests with `cargo nextest run --locked -p <mr-cli|mr-codec> -E
'test(/(^|::)<row>$/)'` (or a `|`-joined list); capture any long run once
to a file under `/scratch/cache/batch2-sec-N-gate/` and grep it. Never
`--release`, never `git stash`, never write under `/tmp`. The shell is zsh:
write `${var}`, split lists explicitly. Run Python as `python3 -I`.

## Rules for every test you write

1. A row's test is named exactly as its TRACE row (`fn p13s_…()`). CLI rows
   go in `crates/mr-cli/tests/p13s_items.rs`, appended after the header as
   your section's block, opened by the line `// ---- section SN begin ----`
   and closed by `// ---- section SN end ----`. Five sections append to this
   one file: write NO top-level `use` line (use full paths, or `use` inside
   a function), and name every non-test item you add (fn, const, type) with
   the prefix `sN_`.
2. Do not edit any `crates/*/src` file (only to try a mutation, reverted at
   once with `git checkout -- <file>`), nor a common fixture module, except
   as your section brief says.
3. Expected texts come from the SPEC (the row's Quote and Rule and the
   paragraph its rule lives in), with `\"` read as `"` and the spec's line
   breaks joined by one space, written out as literals: never computed by a
   library function the build changes (a test that takes its expected text
   from `chain_text::at53` passes at RED). Values the spec does not print
   (card strings, set ids, values, words) are computed by the fixtures or
   measured, each with a comment saying how. If the program's text differs
   from the spec's: report it as a STOP and leave the test pinning the
   spec's text.
4. A test does what its TRACE Rule says, every leg, every RED. Where the
   Rule cannot be followed as written, or a measured value differs from
   TRACE's, implement the measured behaviour and give, in your report, the
   exact replacement text of the row's cell (measured value wins). Where
   the spec itself is silent or contradicts itself on what a holder sees or
   must do, do not choose: implement the reading closest to the spec and
   report it as a candidate `B2-PLAN-OPEN` (the question, your recommended
   answer, its consequence in plain words, the rows it touches).
5. Run what you print: a row about a command `mr` prints (or tells the
   holder to run) takes the command out of the printed text (never retypes
   it), fills its CAPITALS or placeholders as the row says, runs it with
   the real `mr` binary (the existing helpers spawn it) or an existing
   `*_in_process` model of `mk`/`md`, and checks its exit code and output.
   Read the header of `scripts/trace-runs-check.py` (definition 2): your
   test must take the command out of printed text by a SOURCE expression
   and run it without retyping its verb. Then run
   `python3 -I scripts/trace-runs-check.py`; in
   `scripts/trace-runs-allowlist.txt`, delete the owed line
   `["<row>", "test not found: <row>"]` of each of your rows; for a row
   FOLLOWUPS `mr-batch-2-runs-owed` marks (P) that the check still cannot
   judge, put `["<row>", "runs nothing printed"]` in its place, and nothing
   else. For an (R) row the check must judge it a run. The check must end
   with 0 new and 0 stale for your rows (other sections' owed lines stay).
6. RED and GREEN, measured: every row and every changed test must FAIL on
   D's src and PASS on C's. On your branch, with your tests in place:
   `git checkout 53b68195 -- crates/mr-codec/src crates/mr-cli/src`, run
   your rows and changed tests (each must fail; note its first failing
   assertion), then `git checkout HEAD -- crates/mr-codec/src
   crates/mr-cli/src` and check `git status --short crates/*/src` prints
   nothing; run them again (each must pass). A changed test that passes at
   D by design (its expected value comes from the code, e.g. a call whose
   signature changed): say so.
7. Every row you write or change names one ONE-LINE mutation of
   `crates/*/src` (on C's src) that makes it fail, measured: apply it, run
   that row alone, see FAIL, revert. Prefer a mutation in the row's own
   rule. Report it as `SN.Mk: path:line: <old> -> <new>` and the rows it
   kills. A row for which you find none: say so.
8. Lessons that bind (fold J and W-14 builds): every input a rule names
   gets its own leg or row; every stated order between two rules or
   refusals gets a row; every agreement check gets its disagreeing leg.
   If a rule in your scope has an input, order or disagreeing leg that no
   row covers, add a test named `p13s_<...>`, write its full TRACE row in
   your report (Spec §, Line, Quote, Rule, Kind, Phase `B2`, the name,
   Gate) and add that row to TRACE's B2 table, with its runs-list entry if
   it is about a printed command. Keep these few and real.
9. Toolkit facts: `mk`, `md`, `ms` are at `/scratch/cache/ci-tools/bin/`
   (`MR_REQUIRE_TOOLS=1` makes a missing tool fail, not skip).

## Deliverables (in your worktree, three commits on your branch)

1. `sN: tests` — every test file change (`crates/*/tests/**`), nothing else.
2. `sN: TRACE and lint lists` — your TRACE cell edits and rows, and the
   allowlist lines (runs and quote) of your rows.
3. `sN: report` — `design/plan-b2-parts/SN-report.md` (in your worktree):
   (a) a table `| row | file | new/changed | (R)/(P) | RED at D (first
   failing assertion) | mutation | runs lint verdict |`, one line per row
   and changed test; (b) STOPs (program text differs from the spec, with
   both texts); (c) TRACE cell changes you made, each with why; (d) added
   rows, full TRACE text; (e) candidate `B2-PLAN-OPEN`s; (f) for each
   FOLLOWUPS deferred minor that names one of your rows or texts, a
   proposed disposition (built with row X / stays Minor because ...);
   (g) the commands you ran and their result lines (your rows: `N tests
   run: N passed` at C and the failures at D; `trace-runs-check.py` and
   `trace-quote-check.py` summary lines; clippy and fmt exit codes).

Before the report: `cargo fmt --check`; `cargo clippy --locked
--all-targets -- -D warnings` with the toolchain above; every test you
touched passes on your branch at C's src; `git status` clean after the
commits. Then return at most 6 lines: your branch and its three commit
hashes, the number of rows written and changed, STOPs and candidate
B2-PLAN-OPENs (count), and the report path.
