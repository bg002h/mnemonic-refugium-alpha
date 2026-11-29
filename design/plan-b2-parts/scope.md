## 1. Scope, base and inputs

- **Items:** spec §12 **Build impact** (1) to (14), each a line of
  FOLLOWUPS `mr-batch-2-build-impact` (status `owed-to-build`); with them
  FOLLOWUPS `mr-batch-2-runs-owed` (29 owed run lines) and the twelve
  items of `mr-pre1013-sweep-importants` (each closed by the GREEN of its
  Build impact item). §2 maps each to its step and the GREEN commit that
  closes it.
- **Base:** `spec/batch-2` at `c2a004aa` plus this plan's PR (branch
  `plan/batch-2`: its plan-owned edits, §3.4, then this plan). The build
  branch `build/batch-2` starts from this plan's head after its review;
  the build PR targets master and is never rebased (only the coordinator
  moves its base). Landing (the toolkit manual PR first, then the build
  PR's one merge carrying #115 and this plan) is the coordinator's: no
  step here merges, offers or rebases anything.
- **The base's suite** (measured at `c2a004aa`, and again by the replay
  at this plan's head, `cargo nextest run --locked --no-fail-fast`):
  `{{BASESUMMARY}}`. The 3 read the spec's new text while the code still
  prints the old, by design: `fh_items::fh_1_help_prints_the_procedure_word_for_word`
  and `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`
  (item 6, §5c step 3 read from the spec), `fj1_proc::fj1_proc_page_cosigner`
  (item 5, the page read from the spec). The plan-owned edits (§3.4)
  change no text a test reads: no further test is red by design. Step 1
  records the 3 in its one captured RED run; steps 4 and 5 (Build impact
  (5) and (6)) make them pass, each run by exact name with the count `3`
  quoted at step 7.
- **Branch:** `build/batch-2`. **Worktree:**
  `/scratch/code/shibboleth/mr-b2-build` (never under `/tmp`).
- **Toolkit branch:** `build/mr-batch-2-manual` in bg002h/mnemonic-toolkit,
  worktree `/scratch/code/shibboleth/mt-b2-manual`, from that repo's
  `origin/master` (step 8).
- **New files:** `crates/mr-cli/tests/p13s_items.rs` (every B2 row but
  one), `crates/mr-codec/tests/b2_row_paths.rs` (`p13s_row_path_words`),
  each listed in its crate's `tests/all.rs` by `#[path]` (CLAUDE.md;
  `every_test_file_is_listed`), and the steps' checker
  `design/b2-tools/b2steps.py` (step 1). **Test data edited** (step 1):
  the 12 snapshot files and `crates/mr-cli/tests/fj2_base/runs.json` that
  hold AT53 (each AT53 text's two clauses replaced whole), and the
  recorded SHA-256 hashes of `crates/mr-cli/tests/fj3_base/kits.json`
  (§3.1 D4). **Generated** (step 4): `crates/mr-codec/src/fold_j_pages.in`.
- **Wire change: no.** No card, set id, digest or derivation changes (the
  spec's §12 *Status*). No dependency change (no `cargo vendor`). **No
  flag change** (batch 2 adds or changes no flag, measured: `mr <verb>
  --help` at the base and at the build's head differ in no flag line).
  **Printed text changes:** the texts of §12 items 1 to 12. The toolkit
  manual's `mr` chapter changes in lockstep (Build impact (13); step 8).
  One CI file change, in this plan's commits: `ci/code-docs-exempt.txt`
  exempts `design/plan-b2-parts/` (§3.4); no `.github/` change.
  `ci/toolkit-manual.rev` is bumped by the coordinator after the toolkit
  PR merges (landing).
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch) precedes rustup and
  ignores `rust-toolchain.toml` (1.85.0). Every cargo command runs in a
  shell that first ran

  ```sh
  export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
  ```

  and `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask.
- **`MR_REQUIRE_TOOLS=1`** and **`MR_REQUIRE_SHELLS=fish,zsh`** on every
  local gate run, so a missing `mk`/`ms`/`md` tool or shell fails instead
  of skipping (CI's test job sets the second).
