## 1. Scope, base and inputs

- **Items:** Build impact (1) to (<NITEMS>) of spec "Fold J, slice J3"
  (FOLLOWUPS `mr-fold-j3-build`, one `owed-to-build` line each), and
  that entry's further lines: **Freeze (r4)** (the three must-decides
  and the audit, decided by this plan, §3.1 D1 to D4), item **(13)**
  (adopted: D2) and **Un-ignore** (the two help tests, step P). §2 maps
  each to its step.
- **Plan must-decides, answered** (Brian 2026-10-16, "I agree with your
  recommendations"; the reports `design/agent-reports/plan-fold-j3-mustdecide-opus.md`,
  `…-mustdecide-fable.md`, `…-mustdecide-fable-check.md`): Q1
  `mr-fold-j3-r4-renumbered-shape-mapping` (r4 I-1's fix text, and one
  mapping helper every reader uses), Q2
  `mr-fold-j3-r4-member-renumbered-paths` (option A+: item (13) with the
  heir test; its heir pins on plain `--for-spend` runs), Q3
  `mr-fold-j3-r4-heir-page-destination` (option B); and, by Brian's
  ruling of 2026-10-16, `mr-fold-j3-cross-verb-local-seat-audit` (D4).
  Their spec, TRACE and FOLLOWUPS texts are this PR's first commit
  (§3.4); the build reads them as merged.
- **Base:** `origin/master` after this PR and its answers' plan fold
  merge (written against `1ae6382c`, which holds the merged J2 build;
  its full suite: `4012 tests run: 4012 passed, 35 skipped`, measured).
- **Branch:** `build/fold-j3`. **Worktree:**
  `/scratch/code/shibboleth/mr-fold-j3-build` (never under `/tmp`;
  `target/` stays in it).
- **Toolkit branch:** `build/mr-fold-j3-manual` in bg002h/mnemonic-toolkit,
  worktree `/scratch/code/shibboleth/mt-mr-fold-j3-manual`, from that
  repo's `origin/master` (step 12).
- **New files:** mr-codec `src/lost.rs`, `src/lost_text.rs` (step 1);
  mr-cli `src/lost_or_stolen.rs` and `src/lost_or_stolen/{triage,verdict,gone,succ,sweep}.rs`
  (step V); mr-cli `tests/fj3_common/mod.rs`, `tests/fj3_los.rs`,
  `tests/fj3_at47.rs`, `tests/fj3_pages.rs`, `tests/fj3_kits.rs`,
  `tests/fj3_lost.rs`, `tests/fj3_member.rs` (step 1), each test file
  listed in `tests/all.rs` by `#[path]` (CLAUDE.md;
  `every_test_file_is_listed`); <NEWFILES>
- **Wire change: no.** No dependency change (no `cargo vendor`). No
  `.github/` or CI change.
- **Flag changes:** the new verb `mr lost-or-stolen` and its flags
  (`--card`, `--destroyed`, `--held`, `--root-letters`, `--sibling`
  (J3-PLAN-OPEN Q7), `--height`, `--time`); `mr procedure`'s seven new pages; `mr --help`'s pages. The
  toolkit manual's `mr` chapter changes in lockstep (Build impact (11);
  step 12).
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch) precedes rustup and
  ignores `rust-toolchain.toml` (1.85.0). Every cargo command runs in a
  shell that first ran

  ```sh
  export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
  ```

  and `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask (`cargo +1.85.0` alone
  runs `/usr/bin`'s clippy 1.98 and gives false errors).
- **`MR_REQUIRE_TOOLS=1`** on every local gate run, so a missing
  `mk`/`ms`/`md` tool fails instead of skipping.
