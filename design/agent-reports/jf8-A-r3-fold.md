# JF8 Part A re-check r3 fold

Implementer's report for the fold of `agent-reports/whole-diff-mr-JF8-A-r3.md`
(C=0 I=0 M=2 N=3). Errata: E58 "Part A: re-check r3 fold". TRACE: "JF8 Part A
review r3 fold".

## Shas (local, not pushed)

Refugium, worktree `mnemonic-refugium-jf7i`, branch `jf8`, from `1c59fc0f`:

| sha | what |
|---|---|
| `d286fb60` | RED: row `jf8_a_r3_generic_off_path_refusal_on_a_template_out_of_order_carries_the_check` |
| `3f4bd7f5` | GREEN: M-2 and N-1 (its message names the wrong re-pinned row; see N-1) |
| `4312f21b` | docs: E58, TRACE, FOLLOWUPS |
| this report's commit | the report |

Toolkit, worktree `tk-worktrees/jf7i`, branch `claude/project-thread-o0042a`,
from `956e38c5`:
- `125d1f68`: manual `45-mr.md`. `make lint` (MR_BIN = this branch's `mr`, built
  at `3f4bd7f5`): exit 0.

## Gate and Core

- **`mr-gate`** (captured once, on `3f4bd7f5`): exit 0. fmt, nextest, doctest,
  clippy, rustdoc and vendor all exit 0. nextest: **3188 run, 3188 passed, 31
  skipped** (was 3187).
- **Core rows**: exit 0, **31 run, 31 passed**.
- **Vectors**: `mr vectors --out DIR` + `diff -r` against
  `crates/mr-codec/tests/vectors`: identical. No snapshot moved.
- **TRACE** re-summed by script: JF8 **38**, Total **2510** (P 906); every row's
  columns sum to its Rows. The 38 phase-JF8 TRACE names equal the 38 phase-JF8
  test fns (9 other `jf8_*` fns belong to the older JF phase).
- **Bare `<x>`**: a script over the lines this branch added (merge-base
  `85dcdf8b`) to the errata, FOLLOWUPS and TRACE, with code spans blanked per
  paragraph: 0 outside code spans (6 before the fold).

## RED evidence

`d286fb60` against `1c59fc0f`'s code: 1 of 1 failed at its own assertion
(`jf8_items.rs:1612`, the generic refusal must end with the check). The
assertions before it passed: the `--word1` tie refusal's cause 2 ("belongs at
typed @0: bind it there") is reached, and the keys of typed @0 and @1
exchanged reach the generic refusal ("it is the path of typed @2: bind it
`@2=` only if that key's holder belongs at typed @2"), which ended there
with no check.

## Advice followed (standing advice lens)

The new text's check was followed literally in the GREEN row. The run that
exchanges two holders' keys on their paths (each plate minted by the other's
owner at the stored seat's path, no `--word1`) mints a card, `mr verify CARD
--network testnet --digest <honest digest>` exits 1 on it and 0 on the honest
card. The first RED draft minted that card from the kit bind with no `--word1`;
at GREEN the plate lead refuses that input, so the row mints the swap from the
re-minted plates instead.

## Findings to changes

- **M-1.** The r2 fold report is a verbatim record and is not edited. E58 item
  8 and the "Part A: re-check r3 fold" subsection say that
  `jf8_a_r2_kit_plates_with_typed_order_map_carry_the_digest_check`'s path
  changed with PR 64 item (1)'s two-reading rule: the map's check refuses that
  run and the row drops `--seat-map` to mint the swap. The TRACE row says so too.
- **M-2.** `create.rs`: the generic off-path refusal ends with
  `mr_codec::seating::check_tail()` (the one text the tie refusals use) when
  the template is typed out of order and a line names the rebind. A wrong-path
  record and every in-order template keep their text (`m13a_fold_typed_wrong_path`
  caught the first, broader condition at the gate and the condition was
  narrowed). The manual's generic-refusal paragraph says it. Spec-thread item,
  recorded with (a).
- **N-1.** `platelead::text::readings` prints the deferred bind as "(bind it
  `@4=` only once typed @4's own key is moved)". Re-pinned:
  `jf8_a_r2_one_plate_lead_reads_in_the_singular`. The `45-mr.md` quote follows.
  E58 item 6 and FOLLOWUPS (b) record "seat" to "typed" and the parentheses.
- **N-2.** `<map>`, `<seat>`, `<j′>` and `<d>` are code-spanned in E58 and
  FOLLOWUPS; script check above.
- **N-3.** E58 and FOLLOWUPS (d), (e) record the two fallback texts and the
  literal kit-line pattern as spec-thread items.
