## 4. Tests: how each row is written, and where

### 4.1 One row, one test

- Every row of TRACE's section "mr-batch-2: twelve printed-command and
  wrong-data fixes (spec)" is one test named as the row: CLI rows in
  `crates/mr-cli/tests/p13s_items.rs` (one block per section of the
  plan's authors, S1 to S5, each block's helpers prefixed `s1_` to `s5_`;
  no top-level `use`), the codec row `p13s_row_path_words` in
  `crates/mr-codec/tests/b2_row_paths.rs` (TRACE **File**). The fixtures
  are functions of the block that uses them, built on `fj1_common`,
  `m13a_common`, `m13b_common` and `root_fixtures`, as TRACE's
  **Fixtures** paragraph gives them; the private helpers TRACE names
  (`b1_items.rs`' `hot_card` and `compromised`, `jf8_runprint.rs`'
  `kit_plates` and `kit_values`) are made `pub(crate)` in their files and
  used, not copied.
- Every expected text is the spec's (the row's Quote and Rule, its
  paragraph's `\"` read as `"`, its line breaks joined by one space),
  written out as a literal, never computed by a library function the
  build changes; values the spec does not print (card strings, set ids,
  seat-check values, words) are computed by the fixtures or measured on
  the author's build, each with a comment saying how.
- "Run what you print": every row about a command `mr` prints takes the
  command out of the printed text, fills it as the row says, runs it, and
  checks its exit code and output; `scripts/trace-runs-check.py` judges
  each such row a run, but the (P) rows §4.4 names.
- Every existing test the build changes is rewritten at step 1 to pin the
  new text (§12 *Tests that change*, with the plan-owned r3 I-2 and I-3
  additions), so it fails at RED and passes at its home step; none is
  deleted (Build impact (14)). The 3 spec-reading tests of §1 are not
  edited: they read the spec, and pass once steps N and U put §5d's page
  and §5c's step 3 in place.
- Every row names, in §4.3's Kills column, one one-line mutation of
  `crates/*/src` that makes it fail, measured by the plan's authors on the
  author's build (applied, the row run alone, FAIL seen, reverted).

### 4.2 Where a row first passes

A row's **home** is the GREEN step after which it passes and keeps
passing (measured: the author's build was run whole after each of steps
O, F, N, U and C with every test in place; §4.3's Home column is that
measurement, not a reading). Step 1's RED run fails every row of §4.3
and no other test, but the rows step 1.6 names; each GREEN step's checker
(`design/b2-tools/b2steps.py`) fails the step if a row homed at or before
it fails, or if any test outside the table fails.
