# Review: spec PR 23 build (mnemonic-refugium `pr23-build`, `25147fe..0a7da34`) and toolkit manual `2b7d054`

**Verdict: GREEN — 0C / 0I / 1M / 3N.** Both build impacts match the merged spec byte for byte; the tests bite on every mutation I tried; the TRACE counts re-parse correctly; the manual edit is accurate. Nothing blocks.

## Critical
None.

## Important
None.

## Minor
**M1. The tap-leaf half of the new test pins less than its TRACE row claims** (`crates/mr-cli/tests/m13a_create_close.rs:153-167`; TRACE row `design/TRACE_mr_v0_1.md:4001`; spec L9569). The row says a tap-leaf set prints the line "still once, before migrate on spend". The LIANA branch asserts only `c[at + 1] == MIGRATE_ON_SPEND` and that `c[at - 1]` does not start with "a Jade holds"; it does not assert the once-only count there (only the `oh()` half does), nor that the preceding line is the signer check (the spec's order with no Jade line). The four no-Jade r5 snapshots do pin both fully (signer check → Coldcard → migrate on spend), so this is not an open gap in practice. Fix: in the tap-leaf branch assert `c[at - 1] == SIGNER_CHECK` and a count of 1, or reword the TRACE row to cite the snapshots as the once-only cover.

## Nit
**N1. Intermediate commits are red on the r5 snapshots.** GREEN code `9723549` and the TRACE docs `5673c45` both fail the 10 `m13a_fold_r5` snapshot tests; only `0a7da34` refreshes them. The TRACE build log (`design/TRACE_mr_v0_1.md:3980-3997`) names only the RED commit `28ea2cf`, not the GREEN or snapshot commit. Fold the snapshots into GREEN on a squash, or name both commits in the log.

**N2. Re-anchored row keeps the old quote first** (`design/TRACE_mr_v0_1.md:3960`): its rule text still quotes the earlier pinned line "… on which @0, @1 fills no seat; …" ahead of the new "changed by spec PR 23" note. Reads correctly as history; a grep for "fills no seat;" will hit it.

**N3. Branch in the build log vs this worktree.** The log header says `claude/project-thread-o0042a`; the worktree branch is `pr23-build` and no local or remote ref named in the log contains HEAD. Presumably the push name; just confirm on push.

## What I checked (all correct)
- **Coldcard string:** extracted the spec's quoted line at L9569-9574 (merged spec identical to `76a42f6`), collapsed whitespace; equals `COLDCARD_FIRST_MATCH` (`crates/mr-cli/src/create.rs:2540`) and the test's `COLDCARD` exactly (Python string compare), including `'spk mismatch'` single quotes, `Settings > Multisig/Miniscript > <wallet> > Sign PSBT`, parentheses, final "one member per PSBT".
- **`nb.line` passthrough:** the seat renumbering (`create.rs:379`) rewrites only `@`/`seat ` tokens; the line has neither.
- **Order:** consent lines → signer check → Jade (only when `jade`) → Coldcard (always) → `MIGRATE_ON_SPEND` → hot device check → last; matches the spec's order.
- **Unconditional is right:** the spec gives the Coldcard line no condition; the Jade line's condition comes from its "(above)" text (L9013-9021), which the Coldcard line lacks.
- **No other build-visible text owed by the `80ec935` fold:** the status entry (L2960-3007), §7a rehearsal prose (L11282-11289) and §9 Q4 (L11393-11406) are user procedure/open questions, not `mr` prints; the `--for-spend` recipe, signer notes, the Coldcard key-cap line (L8960, `policy.rs:456`), `member`/`export`/kit notes and `upgrade` are untouched by the fold (the Jade line is `create`-only too, so `upgrade` staying silent is consistent).
- **Address wording:** `crates/mr-codec/src/handout.rs:948-952` collapses to the spec's L10281-10286 line exactly; one key renders "none of @0 fills a seat", several "none of @0, @1 fills a seat", both pinned whole (`m11_address.rs:234`, `:266`). `migrating_lines` has one caller (`address.rs:161`); the m14_regtest parse uses only the "if you are migrating:" prefix and "rows that qualify:", so it is unaffected. No other place in `crates/` or the toolkit `docs/` prints or quotes the old "<keys> fills no seat;" wording (other hits are unrelated "fills no seat" messages and TRACE history).
- **Snapshot diffs:** all 10 are exactly one inserted line; 6 preceded by the Jade line, 4 by the signer check; all followed by migrate on spend. These 10 are the only snapshot files containing "closing checklist:", and all now carry the line.
- **Tests:** the three named suites pass (38 + 9 + 21); full `cargo test --locked --workspace --no-fail-fast` 2011 passed, 0 failed, 31 ignored (`cargo nextest` is not installed here).
- **Mutations (each reverted, `git status` clean):** gating the Coldcard line on `jade` → caught (tap-leaf half fails); moving it before the Jade line → caught; pushing it twice → caught (count); one character changed ("Miniscript"→"miniscript") → caught; old address wording restored → caught by both m11 rows.
- **TRACE counts:** parsed 8-column rows (escaped `\|` kept in cells, RETIRED rows skipped), `25147fe` vs HEAD: only M13a changes, 313 → 314, O 105 → 106; summing the table's phases (P0..M15 + JF 32) gives Total 1646, O 327, matching. Anchors: L9569 holds "the Jade 16-registration line (above); the Coldcard line"; L10281 holds "if you are migrating: this row locked or switched off the path of". Test-row name matches the function.
- **Manual (`2b7d054`, `45-mr.md:817-824`):** the `create` summary's Coldcard paraphrase is accurate to the build line and spec, no overclaim; the `address` section (L459-470) paraphrases the open refusal without quoting it, so no change is owed there.
- **Secrets:** the new output is a fixed string with no interpolation; nothing new can leak.
