## 4. Tests: how each row is written, and where

### 4.1 One row, one test

- Every row of TRACE's section "W-14, stage 1: derivation and record
  grammar (spec)" is one test named as the row: codec rows in
  `crates/mr-codec/tests/w14s1_codec.rs`, CLI rows in
  `crates/mr-cli/tests/w14s1_cli.rs` (one block per section of the
  plan's authors, each block's helpers prefixed with its letter), the
  fixtures R3, R3A and R3S in `crates/mr-cli/tests/w14s1_common/mod.rs`
  beside `fj2_common`'s RN, RA, RS, RNR and `fj1_common`'s N, A (TRACE
  **Fixtures**).
- Every expected text is the spec's (the row's Quote and Rule, its
  paragraph's `\"` read as `"`, its line breaks joined by one space);
  values the spec does not print (card strings, set ids, an index the
  spec does not give) are computed by the fixtures or measured on the
  lead's build, each with a comment saying how.
- "Run what you print": every row about a command `mr` prints takes the
  command out of the printed text, fills it as the row says, runs it, and
  checks its exit code and output; `scripts/trace-runs-check.py` judges
  each such row a run, but the (P) rows §4.4 names.
- Every existing test the build changes is rewritten at step 1 to pin the
  new value or text (walk 2b's children, the 6-bit horizon, the stage-1
  texts), so it fails at RED and passes at its home step; the two retired
  rows' tests are deleted (§3.1 D13). The 12 spec-reading tests of §1 are
  not edited: they read the spec, and pass once steps C and P put §5c's
  and §5e/§5f's texts into RPI and `fold_j_pages.in`.
- Every row names, in §4.3's Kills column, one one-line mutation of
  `crates/*/src` that makes it fail, measured by the plan's authors on the
  lead's build (applied, the row run alone, FAIL seen, reverted).

### 4.2 Where a row first passes

A row's **home** is the GREEN step after which it passes and keeps
passing (measured: the lead's build was run whole after each of steps W,
H, C, P and L; §4.3's Home column is that measurement, not a reading).
Step 1's RED run fails every row of §4.3 and no other test but those §5
step 1.6 names; each GREEN step's checker
(`design/w14-tools/stage1steps.py`) fails the step if a row homed at or
before it fails, or if any test outside the table fails.
