# Whole-diff review r1, S2 (Sonnet): FIXED excision build, mr head afac5572 / toolkit 6a87fd21

Lens: tests can fail, run what you print. First round: no earlier fix commit, so 0 findings come from a prior fix.

## What I ran (head afac5572, own worktree and target, since removed)
- `cargo build --locked -p mr-cli` with cargo 1.85.0 (matches the pin); `cargo nextest run --locked --workspace`: 4470 run, 4470 passed, 34 skipped (the `#[ignore]` bitcoind rows). I tried the two changed `m14_regtest` rows (`m14_regtest_migration_per_member`, `m14_regtest_migrate_step5_archive`): they FAIL with "Core 250000 ... below this test's minimum 260000" (this machine has Core 25 only). Not run, so not verified.
- Toolkit `docs/manual/tests/lint.sh` on 6a87fd21 with `MR_BIN` = my build: markdownlint, cspell, lychee, glossary, index and root-shaped pass, and no mr line fails. It exits 1 only on 10 `mk-cli` "unreleased ... after 0.13.0" marker lines, because the installed `mk` is 0.14.0 (not this diff).
- Chapter vs binary: the W-LOUD why text, both bare-creator remedies, the `NoCreator` text, the `mr current` hand-out remedy and the new `DESTINATION` texts in 45-mr.md are byte-equal to the source strings (joined-whitespace grep).
- Revert fidelity: `MIGRATE_ON_SPEND` and `fold_j_pages.in` are md5-identical to 8b41e843 and d04e90c9 (Q4 confirmed).
- Plants in a throwaway worktree (since removed): (a) re-adding "\noverride: --accept-creator-cannot-spend" to `creator_refusal` fails 6 tests (`w14s2_wloud_upgrade`, `_flag`, `_refused`, `_flag_two_refuges`, `_wloud_wregrow_mixed_order`, `w14s2_wregrow_addendum`); (b) `if loud {` to `if loud && false {` in `build_kits` fails 6 (`w14s2_wloud_upgrade`, `_flag_two_refuges`, `_wloud_wregrow_mixed_order`, `w14s2_wregrow_addendum`, `_wloud_refused`, `_wloud_flag`). So the W-LOUD refusal and the no-override rows can fail.
- 16 changed tests read against their TRACE Rule cells: `w14s2_wloud_refused`, `_wloud_flag`, `_wloud_flag_two_refuges`, `_wloud_flag_unneeded`, `_wloud_upgrade`, `_upgrade_flag_accept_creator_cannot_spend`, `_create_flag_accept_creator_cannot_spend`, `_wloud_wregrow_mixed_order`, `_wregrow_addendum`, `_shapes_fixed`, `_refuges_block_multi`, `_carry_over_no_names`, `_help_lines`, `_role_executor_kits`, `_at4_bare_creator_runs`, `_closing_first_line_bare_creator_runs`, plus `fi_final_checklist_migrate_on_spend_any_shape`. Each asserts the exact exit code, first line or position the Rule cell names; flag positions (+1 via `run`, +2 via `run_create`) match the cells. Snapshots and vectors (0a22ef48/d864c2b9) change only: the removed destination-choice line, the reverted step (3) DESTINATION and `MIGRATE_ON_SPEND` text, and the two reworded role refusals. Nothing outside §15.

## Mutation survivors: graded Minor (agree with the implementer, with evidence)
`common.rs:780` `one_value_flag_before`. I built the `||` to `&&` mutant (col 32) and ran the real binary beside the unmutated one:
- `mr create "wsh(pk(@0))" --role - B` : unmutated "error: unexpected argument at position 5 (not echoed)"; mutant adds ": `--role` takes one value: repeat the flag for each (...)".
- `mr create "wsh(pk(@0))" --role -- B` : same split.
- `--role a=x B` and `--role a=x --accept-creator-cannot-spend` are identical in both (hint present, resp. absent).
The `n - 1` to `n / 1` mutant (col 46) differs on the same shape: `args.get(n)` is the value itself, which has no dash, so it proceeds to the hint (by reading, not run). So both survivors are real, not equivalent, but only change an error-text hint on a dash-leading token; no card or funds rule. The excision's added `|| value.starts_with('-')` is not a survivor and is pinned by `w14s2_create_flag_accept_creator_cannot_spend`. Fix wording: add to `w14s2_cli.rs` one test running `["create", "wsh(pk(@0))", "--role", "--", "B"]` and asserting the whole stderr first line equals "error: unexpected argument at position 5 (not echoed)" and no `takes one value`; I ran that command on the unmutated build (no hint) and on the mutant (hint), so it kills both.

## Findings

**Critical: none. Important: none.** No hidden C-class gap found in the framing: the removed flag, `fixed`, W-LOUD and the old-input refusals behave as §15 says on the real binary (`create ... --accept-creator-cannot-spend`: exit 2, first line "error: unexpected argument at position 3 (not echoed)"; `--shapes` with a `fixed` line: exit 1, "`--shapes` line 2 (block 0): `fixed` is not a block key: template, preset, ..., own-wallet, name").

Minors:
- M1 `common.rs:780`: the two survivors above (test fix given there).
- M2 advice: the removed flag's parser error carries clap's tip "a similar argument exists: '--accept-anchor'" and a usage line `Usage: mr create --accept-anchor <template>`, run as printed on the real binary for `mr create "wsh(pk(@0))" --accept-creator-cannot-spend` and for `upgrade`. A holder with an old command can read that as the remedy and add the unrelated anchor consent. Spec §7 L27495 sanctions tips ("any unknown flag does"), so this is by design; file as follow-up: suppress the suggestion for names in `REMOVED_FLAGS` or add `--accept-creator-cannot-spend` to a no-suggest list.
- M3 toolkit `45-mr.md:2299`: "The migrate-on-spend advice is printed on every run." is false against `member.rs:716-723` (not on `--compromised`, not on an epoch-less card; the old text said "printed for a non-compromised member with an epoch axis"). It restores the pre-FIXED sentence (a49f9fae) but is not what the binary does. Fix: "The migrate-on-spend advice is printed for a non-compromised member with an epoch axis."
- M4 `crates/mr-cli/tests/m14_regtest.rs:726`: `m14_regtest_migration_per_member` lost its advice assertion (`let (m00, _) = ...`) instead of getting the reverted text. The row cannot run here (Core 25 < 26), so the loss is unseen. Fix: `has(&advice, "migrate on spend: when you spend from an older epoch anyway");` and keep `advice` bound.
- M5 TRACE `design/TRACE_mr_v0_1.md` row `w14s2_wloud_flag_unneeded`: carries two parentheticals in a row, "(the flag after X's roles) (the flag between X's last `--role` value and `--heir-card`)"; keep the second only.
- M6 advice, from code (`kits.rs` `parse_role`, `Error::NoCreator`), not run (I had no valid md1 card to drive `upgrade`): the shared remedy "or, when `--root` or `--root-letters` lets alice regrow a spending path of every refuge, `alice=creator`" also reaches `upgrade` runs, and `mr upgrade --help` has no `--root` (checked). The text is conditional and spec-exact, so a literal follower is not misled into a wrong card, but the condition can never hold there. File as follow-up if the spec wants an upgrade-specific tail.

Nits:
- N1 toolkit 45-mr.md (refuge-name paragraph): "and empty otherwise; The spending paths" has a stray capital after a semicolon (left by deleting the "is fixed" clause).
- N2 `fi_final.rs:292`: `want` is only the prefix "migrate on spend: when you spend from an older epoch anyway"; the full text is pinned by `pinned_constants.snap`, so no gap.

Not run: `make audit`, non-mr doc-flag-lint, the Core rows (Core 25 here), `scripts/prove-fixed-excision.sh` (S1's).

0 C / 0 I / 6 M / 2 N
