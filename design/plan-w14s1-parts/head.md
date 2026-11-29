# Build addendum: W-14 stage 1 (derivation and record grammar)

**What this is.** The plan for building spec §11.1, "Stage 1: derivation
and record grammar" (`design/SPEC_refugium_mr1.md`, its **Build impact**
(1) to (11) and the sections it names: §1a, §3 *Horizon*, §5c *Root mode*
and its procedures, §5e, §5f, §7 `create`, `mr child` and `mr
lost-or-stolen`; errata E59), with every point the spec leaves to the
plan decided here (§3.1). `design/IMPLEMENTATION_PLAN_mr_v0_1.md` is
frozen at M15; by Brian's ruling of 2026-10-11 every later build gets its
own addendum, authored and reviewed on Opus, which the implementer
(Sonnet, xhigh effort) follows with **no judgement of its own**. The spec
is normative: where this plan and the spec disagree, this plan is wrong,
and the implementer stops and asks.

**Status.** Ready for review. Written against the spec PR's frozen head
`96fcc847` (branch `spec/w14-stage1`, mr PR #112: reviewed, frozen, and
not on master by design); every line, row and path cited here is read
there. This plan's PR targets master, lands with the stage 1 build PR and
is never merged alone; its CI is red on the 12 spec-reading tests (§1) by
design. The build starts only after this plan has passed its review at 0
Critical / 0 Important and every `W14S1-PLAN-OPEN` question (§3.2) is
answered.

**How to read it.** §1 scope, base and inputs; §2 the items and where
each is built; §3 the decisions this plan made, the questions it leaves
open, the deferred minors and the plan-owned edits; §4 the tests (every
row, its file, the step where it first passes, the one-line mutation it
kills); §5 the steps, each with its commands, expected output and edit
blocks; §6 "Stop and ask"; §7 what the gate does not cover; §8 step 1's
edit blocks (each GREEN step's blocks sit in its step). **Every file
change is an edit block**, applied by `scripts/plan-edits.py` (its
grammar is in its docstring) with the step's letter; a new file is
created by a `touch` line of its step's run block first, a removed file
by a `git rm` line. Three outputs are written by commands, never by hand,
each pinned by its SHA-256: the four re-captured fold J bases (step 1.3,
the spec's own recipe), `fold_j_pages.in` (step 5, the existing
generator) and `fj1_guard.rs`'s two value tables (step 1.3,
`design/w14-tools/stage1rebase.py`). There is no change in prose.

**Reading this plan as its implementer.** Do exactly what each step
says, in order, and nothing else. Every command is given whole; every
expected output is given. When an output differs, or a step is silent
on what to do, **stop and ask** (§6); never choose.

## 1. Scope, base and inputs

- **Items:** spec §11.1 **Build impact** (1) to (11), each a line of
  FOLLOWUPS `w14-stage1-build-impact` (status `owed-to-build`); with them
  FOLLOWUPS `w14s1-runs-owed` (32 owed run lines), `api-stub-check-extern-crate-dup`
  (owed before item (6) closes), and the plan's must-decide
  `w14s1-runs-changed-allowlisted-rows` (decided: §3.1 D11). §2 maps each
  to its step and the GREEN commit that closes it.
- **Base:** `spec/w14-stage1` at `96fcc847` plus this plan's PR (branch
  `plan/w14-stage1`: its plan-owned edits, §3.4, then this plan). The
  build branch `build/w14-stage1` starts from this plan's head after its
  review; the build PR targets master and is never rebased (only the
  coordinator moves its base). Landing (the toolkit manual PR first, then
  the build PR's one merge carrying #112 and this plan) is the
  coordinator's: no step here merges, offers or rebases anything.
- **The base's suite** (measured at `96fcc847`, `cargo nextest run
  --locked --no-fail-fast`): `4229 tests run: 4217 passed, 12 failed, 34
  skipped`. The 12 read the spec's new text while the code still prints
  the old (CI run 40652634372, linux and windows), by design:
  `fh_items::fh_1_help_prints_the_procedure_word_for_word`,
  `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`,
  `fj2_pages::fj2_proc_list_and_help`, `fj2_pages::fj2_proc_page_adding_a_person`,
  `fj2_pages::fj2_proc_page_replacing_a_seat`,
  `fj3_pages::fj3_proc_first_steps_live_card`, `fj3_pages::fj3_proc_list_and_help`,
  `fj3_pages::fj3_proc_page_first_steps`, `fj3_pages::fj3_proc_page_journal_first`,
  `fj3_pages::fj3_proc_page_kept_as_lost`, `fj3_pages::fj3_proc_page_root_stolen`,
  `fj3_pages::fj3_proc_rpi_restoring_when`. Step 1 records them in its one
  captured RED run; steps 4 and 5 (Build impact (5) and (6)) make them
  pass, each run by exact name with the count `12` quoted at step 7.
- **Branch:** `build/w14-stage1`. **Worktree:**
  `/scratch/code/shibboleth/mr-w14s1-build` (never under `/tmp`).
- **Toolkit branch:** `build/mr-w14-stage1-manual` in
  bg002h/mnemonic-toolkit, worktree
  `/scratch/code/shibboleth/mt-w14s1-manual`, from that repo's
  `origin/master` (step 8).
- **New files:** `crates/mr-codec/tests/w14s1_codec.rs`,
  `crates/mr-cli/tests/w14s1_cli.rs`, `crates/mr-cli/tests/w14s1_common/mod.rs`
  (step 1), each test file listed in its crate's `tests/all.rs` by
  `#[path]` (CLAUDE.md; `every_test_file_is_listed`); the header corpus
  files `m4_hdr_vec_horizon_52_high_bit.json`, `m4_hdr_vec_horizon_42_high_bit.json`
  and `m4_hdr_vec_horizon_63.json`, and the steps' checker
  `design/w14-tools/stage1steps.py` (step 1). **Removed files:**
  `crates/mr-codec/tests/vectors/m4_hdr_vec_floor_flag_refused.json` (step
  1). **Re-captured files:** `crates/mr-cli/tests/fj1_base/runs.json`,
  `fj1_base/cards.json`, `fj2_base/runs.json`, `fj3_base/kits.json` (step
  1.3).
- **Wire change: yes**, the horizon's high bit (Build impact (3)), within
  version 0; a card of horizon 31 or less is byte-identical (row
  `w14s1_hdr_cards_unchanged_at_31_or_less`). **Derivation change: yes**,
  walk 2b (Build impact (1)): a root-mode card made before it from a root
  of two or more letters is re-made (spec §5c; no card was made for real,
  RF L97). No dependency change (no `cargo vendor`). No `.github/` or CI
  file change. `ci/toolkit-manual.rev` is bumped by the coordinator after
  the toolkit PR merges (step 9).
- **Flag and text changes:** `create --root-letters` and `mr
  lost-or-stolen --root-letters` repeatable, value name `[N:]L,…`; new
  `--grown <none>` on both; `--horizon` 11 … 63 on `create` and
  `upgrade`; the stage-1 texts of §11.1 items 3 to 6. The toolkit manual's
  `mr` chapter changes in lockstep (Build impact (10); step 8).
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
