# Adversarial confirmation review r3: spec PR 24 build, review r2 fold (`1567ba5..74fc884`)

**Verdict: GREEN, 0C / 0I / 0M / 3N.** I-r2-1 is fixed: both new far-lock rows fail when the call is mutated back, their assertions are not vacuous, and the false claim is withdrawn everywhere. N-r2-1, N-r2-2 and N-r2-3 are folded accurately. The TRACE recount matches. In a fresh look at the whole PR 24 crates diff I found nothing either earlier round missed beyond the nits below.

## Critical
None.

## Important
None.

## Minor
None.

## Nit

**N-r3-1. The manual's "(a usage error prints none)" is wrong for `member`'s own usage error.** This is in the toolkit manual at `docs/manual/src/40-cli-reference/45-mr.md` around L347; the text came in `85fc42a` and is kept in `aaa3651`.
- `member.rs:80` pushes the Coldcard trailer before `member.rs:89-93` returns `Failure::usage("member needs the keys: …")`.
- That error exits 2 (`exit_codes::USAGE`; pinned in `m13b_fold_r2.rs:461-464`).
- `main.rs:340-352` always calls `report.write()`, so that run does print the Coldcard line.
- Only clap's usage errors, which never reach the verb, print none.
- Suggested fix: "(a usage error clap catches prints none)", or move the trailer push after the keys check.

The TRACE r1 paragraph (L4151) quotes the same text.

**N-r3-2. The manual's ordering claim has no test.** The new manual text says the line comes "before the final `mr: …` refusal line" on a refused run. The code guarantees it (`report.write()` runs before the `mr: {}` line, `main.rs:341,352`). But `m11_member_print_coldcard_line` (`m11_member.rs:1619-1622`) only checks that the line appears once on stderr, not where. Noted only.

**N-r3-3. One word in a doc comment is backwards.** The `m9_guard_upgrade_epoch0_far_lock_cross_kind` doc comment (`crates/mr-codec/tests/m9_guard.rs`, the "epoch 1" bullet) says slot 0's D_h(1) "opens at the latest (ρ = 540)". At 540 s per block a height lock opens at its **earliest** time. That earliest opening is what makes the delay largest over ρ, which is what errata E28 takes. The figures are right: 156,680 · 540 = 84,607,200 and 1,920,903,200 − 1,784,607,200 = 136,296,000. Only the word "latest" is wrong.

## The r2 findings, one by one
- **I-r2-1: fixed.**
  - **Mutation.** I changed `guard.rs:1531` `window_first_epochs(ev, s, ctx)` to `first_epochs(ev, ctx)`.
    - `m9_guard_upgrade_epoch0_far_lock_cross_kind` fails at `m9_guard.rs:556` (Upgrade: `Refuse` ≠ `Pass`; lines include "the @1 path opens 6.0 years later than at slot 0 (≈ 2029-11-14), epoch 0").
    - `m13b_upgrade_epoch0_far_lock_cross_kind` fails at `m13b_upgrade_guard.rs:792` (exit 1 ≠ 0).
    - Log: `/home/claude/refugium-build/r3-mut-far.txt`. Reverted.
  - **Assertions are meaningful.**
    - The library row pins `far_delays` at epoch 0 (upgrade_zero) as (Time, 189,345,600, far) and at epoch 1 as (Time, 136,296,000, not far). It also checks that `first_receivable_epoch` is 1, that `window_first_epochs` gives `[1]`, and that both verbs Pass with no "epoch 0" line.
    - The CLI row checks the exit, "earliest epoch … 1" and the epoch-1 opening line, and checks the absence of "years later than at slot 0", "override: --far-slot" and ", epoch 0".
    - I re-derived all the figures by hand. They are correct: D_t(4) = 1,889,345,600, the threshold is 157,788,000, D_t(5) = 1,920,903,200.
  - **Claim withdrawn.** I grepped `crates/`, TRACE, FOLLOWUPS and the plan for the false claim. It survives only inside withdrawal wording: the m9 doc comment now points to the new row; the TRACE M-1 row (L4112) and the r1 paragraph (L4142) say the claim is withdrawn. Nothing else in `src` asserts it.
- **N-r2-1: present and accurate.**
  - Spec L8155-8157 reads "For `upgrade`'s / epoch 0, where the funds already sit at the given tip, the given tip is / used." (spec unchanged since `27a32d0`).
  - The FOLLOWUPS sentence matches the code: `window_tests_at_zero` admits epoch 0 for `upgrade` only on slot 0 with first > 0. On slot ≥ 1, epoch 0 is tested only when first == 0, where `upgrade_zero` is false, so t* is used.
  - "Retire or make explicit" also covers the other reading, that the sentence still governs `upgrade` when first == 0.
- **N-r2-2: fixed.**
  - `m11_address_migrating_current_chunked` asserts `fx.strings().len() > 1`. It checks the full command line, then runs the printed command through `mr current` (exit 0, "slot 2: epoch ").
  - Mutation: `canonical_card_strings` with `.take(1)`. The new row fails at `m11_address.rs:1004`; the other five `migrating_current` rows stay green. Log: `r3-mut-chunk.txt`. Reverted.
- **N-r2-3: accurate.** `main.rs:341` calls `report.write()`, which writes the trailer, then `main.rs:352` prints `mr: {message}`. So on a refused run the Coldcard line does come before the final refusal line (see N-r3-1 for the separate usage-error parenthetical).

## TRACE
- **New-row anchors.** All quote-correct: L8139 "receivable epoch (for `upgrade` too, never at epoch 0 unless it is the" and L10366 "one, each with its own `mr current` command: this card's strings,".
- **Recount.** I counted 8-column rows with a test-name cell, `\|` escaped, RETIRED excluded:
  - M9 111 (P 29), M11 242 (O 82), M13b 181 (P 61). All match the table.
  - The deltas (+1/+1/+1; P +2, O +1) give a Total of 1,665 → 1,668, which matches.
  - No duplicate row names.
  - My parse gives M10a 256 against the table's 257, and also counts JF2/JF3 rows that the table does not list. The fold touched none of these rows, so I treat it as a parse difference that was already there, outside the fold.

## Fresh look at the whole PR 24 crates diff (merge base `65f45c0`)
- **Remote moved.** `origin/claude/project-thread-o0042a` is now `f6df925` (four JF3 commits). They overlap PR 24 in `address.rs`, `create.rs`, `member.rs`, `seating.rs`, `m9_guard.rs`, FOLLOWUPS and TRACE. `git merge-tree` merges cleanly. After the merge, rerun the gate and recount TRACE, since both sides add rows.
- **Stub forms.** Every stub-check site goes through `card_stubs`: `create.rs:2010`, `seating.rs:1334` (set-aside) and `seating.rs:1371` (`check_stubs_on`). `card_stub` remains only for printing (`create.rs:2168`, `decode.rs:64`) and the corpus fixture. No verb compares a plate stub against the single printed form.
- **Printed command.** `current_command` and `migrating_lines` match spec L10363-10370; the "take that row's epoch from `mr current …`" text is verbatim. `canonical_card_strings` matches the decoder's own separator stripping.
- **Window epochs.** `window_tests_at_zero` is correct (s == 0 keeps epoch 0). All window-test sites use `row_epochs` or `window_first_epochs`.

Nothing new beyond the nits.

## What I checked
- **Read:**
  - r2's report.
  - `git diff 1567ba5 HEAD` in full.
  - Toolkit `git show aaa3651` and the manual's context.
  - `member.rs`, `main.rs` (run/report ordering), `common.rs` (`card_strings`, `canonical_card_strings`), `codex32::strip_separators`.
  - `guard.rs` (`window_tests_at_zero`, `first_epochs`, `window_first_epochs`, `far_lock_verdict`, `far_delays` doc).
  - Spec L7998, L8130-8160, L10360-10375.
  - `git diff 65f45c0 HEAD -- crates/*/src` in full, plus the new test assertions in `m11_member`, `m11_verify` and `m12_export_keyed`.
- **Mutations** (each reverted): `guard.rs:1531` (both rows caught) and `canonical_card_strings` `.take(1)` (chunked row caught).
- **Green after revert:** the 3 epoch-0 m9 rows, the m13b cross-kind row and the 6 `migrating_current` rows all pass (`r3-green.txt`).
- **Gate evidence:** `pr24-full5.txt` sums to 2051 passed, 0 failed, 31 ignored. All three new rows are `ok`.
- **Run setup:**
  - `CARGO_TARGET_DIR=/home/claude/refugium-build/target`, `CARGO_INCREMENTAL=0`, no `--release`, nothing under /tmp.
  - cargo-nextest is not installed in this environment, so the targeted runs used `cargo test --locked -p … --test …`.
- **Final state:** `git status` is clean at `74fc884` in `/home/claude/wt/pr24`; mnemonic-toolkit is clean.
- **Logs:** `/home/claude/refugium-build/r3-mut-far.txt`, `r3-mut-chunk.txt`, `r3-green.txt`.
