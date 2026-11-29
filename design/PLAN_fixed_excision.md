# PLAN: excise FIXED (W54, W70)

Build plan for spec §15 "FIXED excision and the creator-cannot-spend refusal
(W54, W70)" (spec PR 142, branch `spec/fixed-excision`, head 5dfbfcd9). Slim:
step order, RED rows, coverage map, tests that change, a gate. The spec decides
every text; where plan and spec disagree the plan is the defect. Nothing changes
in the wire, any card's bytes, Δ, the seedless creator, W-REGROW,
`FailureKind::CreatorCannotSpend`, `PlanCreator::NoHeldSeatOrRegrowPath` or
`CreatorVerdict::Never`.

Status: DRAFT. Sections are filled in commit by commit; sections 1 to 10 written.

Stacking (coordinator decision 2026-11-04, binding). Spec PR 142 cannot merge
green alone: `trace.yml` runs `test_w14s2_fixed_spec.py` and
`check-w14s2-fixed-spec.py`, which fail on the spec head, and Build impact 8
deletes them. So the plan PR's base is `spec/fixed-excision`, the build PR's
base is `plan/fixed-excision`, and spec, plan and build land together once all
three are green (see section 7, Landing).

## 1. Phases and step order (one implementer)

Inputs: spec §15 items 1-9 and its Build impact 1-14; FOLLOWUPS
`fixed-excision-build-impact` (14 lines, `owed-to-build`, each closed by its GREEN
commit) and the minors `fixed-excision-spec-r1-minors`, `-r2-minors`, `-r3-minors`;
errata E67. The coverage map is `design/PLAN_fixed_excision-coverage.tsv` (every
quote verbatim from SPEC, FOLLOWUPS or TRACE, checked by the gate). Gate:
`bash scripts/plan-fixed-excision-gate.sh plan|red|implementation`, helper
`scripts/plan-fixed-excision-check.py`. Run it once per phase to a file and grep.
Toolchain: `$HOME/.cargo/bin` first in PATH, `cargo nextest run --locked`, never
`--release`, target dir and worktree under /scratch, never /tmp. The TRACE rows
of this build are already in the spec head (the 42 changed rows, the deleted
W14S2FIX section and its `scripts/trace-runs-rows.txt` lines, the changes to
`design/w14s2-plan-coverage.tsv` and `w14s2-plan-legs.json`), so this build
writes no TRACE row and adds no allowlist entry.

P0. Before any edit: `bash scripts/plan-fixed-excision-gate.sh plan` is PASS on
the starting head (trace-quote, trace-runs, the plan inventory at 110 rows, the
coverage check). A FAIL means the inputs moved: stop and report.

P1, the RED commit (tests, snapshots and test data only; no production edit):
1. Reverse-apply the test side of the two FIXED merges, newest first:
   `git diff c51d1898^1 c51d1898 -- crates/mr-cli/tests crates/mr-codec/tests`
   then `git diff 5b9a17bb^1 5b9a17bb -- crates/mr-cli/tests crates/mr-codec/tests`
   (`git apply -R --reject`; the spec's pathspec `crates/*/tests` matches nothing,
   spec r1 M-2). Neither diff applies whole at `5ed5b66f` (later PRs touched the
   same lines, measured), so resolve each reject by hand to spec `8b41e843`'s
   text, with Build impact 9's keep list: keep `advice_runs/mod.rs` and
   `all.rs`'s `mod advice_runs;`; keep every `printed_current` and
   `printed_members` call; in `m11_member_migrate_on_spend_text` keep
   `let fx = Fx::new(OH);` and `member_es(&fx, ...)`; in
   `m11_member_print_migration_deadline` keep `let relative = Fx::new(OLDER);`,
   `let shifted = oh(&["keep shift:+1"]);` and the whole `for (fx, slot, lock) in`
   loop. The two m11_golden snapshots return to `d04e90c9`. Delete
   `OLD_ROLLOVER_ITEM`, `expected_rollover_line` and `expected_rollover_text`.
2. Delete the 15 FIXED-only tests (section 3, kind `delete`), `w14s2_fixed_advice.rs`
   and its `all.rs` L313-314 line, and the FIXED references of Build impact 8 in
   the remaining tests. Do not touch `design/w14s2-plan-existing-tests.json` yet.
3. Rewrite the 23 tests of section 4 to the new text of their TRACE rows (9 are
   `red`, 14 `fixture`, section 3). One more test, `w14s2_plan_comparison_basis`,
   is not among the 23: it uses `.fixed`, which stops compiling when the field
   goes, so P2 edits it (kind `fixture`; compile-forced edits, below).
   Compile-forced edits wait for P2. P1 builds on the old production, so a test
   line that names something only the old production has (a `fixed:` field in a
   `PlanRefuge` literal, a read or write of `.fixed`) cannot be dropped in P1:
   removing it fails the build of the whole test binary and turns every test in it
   red, not the 49. These sites are `api_parity.rs` L155 and L403;
   `crates/mr-codec/tests/api.rs` L767, L961, L964, L1085;
   `crates/mr-codec/tests/w14s2_plan.rs` L42, L536, L2730, L3071, L3074; and
   `crates/mr-codec/src/plan_analysis/tests.rs` L46 (a production file, so P2
   anyway). Dropping the `accepted` parameter of `typed_qms` compiles on the old
   production (the request keeps its field until P2), so it is a P1 edit. Section
   9 records the choice.
4. Re-fixture the 34 `refix` tests of section 4 and the 12 remedy sites to the
   fixtures of Build impact 10 (QGF, QGFH, QMSF, RG1, RG1A, RG3B, the fj1 letters,
   the typed_qms helper). These 34 pass on the old production (no refused command
   is left in them); five tests that Build impact 10 counts among its 39 are
   `red` instead (they run the removed flag or the old refusal; section 3).
   The 12 remedy sites of Build impact 10 are edited to the three new remedy
   texts of spec section 5c. The sites in `w14s2_cli.rs` sit in rows that are
   already `red`. The sites in `fj3_kits.rs` (L75), `m13a_create_kits.rs` (L85)
   and `m10a_kits.rs` (L232, L302, L740) assert the old text exactly, so six
   further tests are `red` once edited: `fj3_kit_at72`,
   `m13a_create_role_mandatory`, `m10a_kit_role_grammar`,
   `m10a_kit_creator_letters_mandatory`, `m10a_kit_no_creator_refused` and
   `m10a_corpus_committed` (the reader of the vectors). The comment at
   `fj3_kits.rs` L48 is edited with them. P1 also edits by hand the `refusal`
   strings of the two test-data files `m10a_refuse_no_creator.json` (L25) and
   `m10a_refuse_role_duplicate.json` (L26) to the new texts, so that
   `m10a_corpus_committed` compares the new committed text with the old
   generator and fails. P2 regenerates both with `mr vectors --out` and the
   generator then agrees. Section 9 records that these six are classified by
   reading, not measured, and that the gate's red step measures them.
5. Run `gate red` once to a file. Expected: the 49 `red` rows FAIL; the 8
   `control` rows, the 15 `fixture` rows and the 34 `refix` rows PASS (they
   pass on the old code), and the counts 15, 49, 8, 15, 34 compile (delete is 0
   compiled). A `red` row that passes is reported (a STOP), never edited to
   fail; a `control`, `fixture` or `refix` row that FAILS is reported likewise.
   Anything else failing outside the 49 `red` rows is a STOP. The gate's last
   line is `GATE red: PASS` (its plan-inventory step prints SKIP: the body hashes
   are recomputed in P2).

P2, the GREEN commit (production, scripts, CI, data, inventory):
6. Production in the order of Build impact 1-6 (section 5). Each Build impact
   item closes its FOLLOWUPS `owed-to-build` line in this commit.
7. Build impact 7-8 (plan analysis, deletions, the CI edits) and the `.github/`
   edit named in the build PR description.
8. Build impact 10-11 data: the two `runs.json` families are not touched (the
   wire is unchanged); recompute `body_sha256` of the changed rows of
   `design/w14s2-plan-existing-tests.json`, delete its 15 rows (110 becomes 95),
   edit `scripts/w14s2-plan/inventory.py` L226, L242, L286, L359 and
   `test_inventory.py` L74, L187, L188, L220.
9. Run `MINORS_PHASE=pre MR_BITCOIN_BIN=<core bin dir> gate implementation` once to a
   file (the minors are still unapplied at the P2 head, so the minors check reads
   `minors-pre`). Every check PASS, including `w14s2-plan-live` and the required
   regtest row. The plant step belongs to the `red` mode at the P1 head, not here
   (section 5). Quote the gate's `count`
   lines and its `redgreen:` line in the GREEN commit message; that commit sets
   FOLLOWUPS `fixed-excision-build-impact` 1-11, 13 and 14 closed (12 closes
   with P4).

P3, the docs commit: apply the minors of section 6, then run
`MR_BITCOIN_BIN=<core bin dir> gate implementation` (`MINORS_PHASE` unset, so
`minors-post`) once to a file; every check PASS (the docs edits can move quotes).

P4, the toolkit manual lockstep PR in mnemonic-toolkit (Build impact 12), then the
landing (section 7).

## 2. RED rows (each runs its printed command and names the wrong implementation it catches)

Printed command: each row runs as its TRACE row writes it, through the public
CLI (or `mr_codec` for the codec and plan rows). To run them: the filter that
`python3 -I scripts/plan-fixed-excision-check.py filter red` prints, with
`cargo nextest run --locked --workspace --all-targets --all-features -E
<filter>`; the matched count must equal 49 (a short count is a FAIL). The
second column is the start of the TRACE row's own expected output (the full
text is in TRACE and in spec section 15); the third names the wrong
implementation the row catches. Each `red` row is RED after P1 because the
old code still prints the FIXED text, still accepts the flag or still takes
`fixed`; all are GREEN after P2. The five rows with no TRACE row of their own
(the two `jf6_s50r1_i1_*` rows, `jf6_r6_11_receivable_slot_keeps_the_current_line`
and the two `m11_golden_*` snapshot rows) assert the `d04e90c9` text; the
test file each reverts to is in section 4. `w14s2_wloud_flag_unneeded` is the
one row of the 39 that the planted always-refuse code (section 9) does not fail
on the old fixtures; it is red here because the new test expects the flag to
exit 2 and the old code accepts it. The `#[ignore]`d row
`m14_regtest_migration_per_member` is a `fixture` row, run with
`--run-ignored all` under `MR_BITCOIN_BIN` (section 3).

| row | expected (TRACE row, start) | wrong implementation caught |
|---|---|---|
| `fi_final_checklist_migrate_on_spend_any_shape` | (sweep) a card whose shape 0 has no epoch axis and whose shape 1 has one prints the migrate-on-spend line in the closing checklist; with no axis in either shape, none | keeps the FIXED-or-ETERNAL rollover advice that 5ed5b66f prints (handout.rs, fold_j_pages.in, create.rs L4763-4793) instead of the `d04e90c9` word in the final checklist |
| `fi_help_prints_the_thirteen_procedures_word_for_word` | `mr --help` holds fold H's block, a blank line, then the thirteen sections, the thirteenth ending the help; the held constant `ROOT_PROCEDURES` is the same text section by section | leaves the FIXED sentence in a procedure page of `fold_j_pages.in` |
| `fj1_first_card_outputs_gain_only_j1_lines` | (guard) every M15 `GOLDEN` run and each fold I journey run (J1, J3, J4) on its card: stdout and stderr equal HEAD's but for the lines J1 adds (AT1 or AT2, AT11, AT13, AT53, AT54, the slot-table line), each listed by test name in the build's TRACE notes; W-14 stage 1 (base re-captured under walk 2b, ... | keeps the FIXED-or-ETERNAL rollover advice that 5ed5b66f prints (handout.rs, fold_j_pages.in, create.rs L4763-4793) instead of the `d04e90c9` word in a first card's J1 lines |
| `fj2_root_outputs_gain_only_j2_lines` | (guard; Build impact (17)) every golden output of a `--root` run at the J2 build's base differs from HEAD's only by AT26 lines, the reworded later-card line and AT31 (literals copied at the base); W-14 stage 1 (base re-captured under walk 2b, spec §11.1): the later-card line is §5e's (one value per ... | keeps the FIXED-or-ETERNAL rollover advice that 5ed5b66f prints (handout.rs, fold_j_pages.in, create.rs L4763-4793) instead of the `d04e90c9` word in a root run's J2 lines |
| `fj3_kit_at72` | N's command with `--role alice=cosigner:B` in place of `--role alice=creator:B`: exit 1, the last stderr line is the no-creator remedy of section 5c (L16136) word for word, "mr: no role is the creator: add `--role NAME=creator:LETTERS`, or, when `--root` or `--root-letters` lets the creator regrow a spending path of every refuge, `--role NAME=creator`"; no kit | still prints the old one-clause remedy (`--role NAME=creator` when the creator holds no seed of this card) when no role is the creator |
| `fj3_member_renumbered_shape_paths` | (review r4 I-2; run what you print) RV (I-1's fixture), `mr member <RV's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --compromised --height H --time T`, then: `--seeds "<seed B's words>" --keys <RV's @1 plate> <RV's @2 plate>`: exit 0, stderr holds " path @0, @2: your seeds ... | prints the FIXED advice beside the renumbered member's shape paths |
| `fj3_proc_list_and_help` | `mr procedure` prints 27 lines, the last seven "something-is-lost-or-stolen-first-steps: Something is lost or stolen: first steps", "a-seed-plate-or-signer-is-stolen: A seed plate or signer is stolen", "the-root-plate-is-stolen: The root plate is stolen", ... | leaves FIXED in the procedure list or `help` page text |
| `fj3_proc_page_heir_chain` | `mr procedure an-heir-finds-a-chain-in-the-kit` prints its paragraph exactly; (run what you print) for Bob's kit after S: `mr export <S's strings> --card <N's strings> --network testnet --seeds "<seed C's words>" --keys <B-plate> <F-plate> <H-plate> --height H --time T`: exit 0; stdout names S live ... | leaves the FIXED sentence in the heir-chain procedure page |
| `gs_create_height31_output_unchanged` | `create` over the 31-row 16-unit height table (Δ 65,536, capped) prints, on stdout and stderr, exactly what `mr` at `9df167e` printed (passes at RED by design) | prints the FIXED advice in the 31-row height table's output, so it is no longer what `mr` at `9df167e` printed |
| `jf3_3_owner_recipe_destination_current` | (E53 R3-3) the owner's and a co-signer's runs keep "the address `mr address` gave", no heir text | keeps the FIXED-or-ETERNAL rollover advice that 5ed5b66f prints (handout.rs, fold_j_pages.in, create.rs L4763-4793) instead of the `d04e90c9` word in the owner recipe's destination line |
| `jf3_3_plates_only_recipe_destination_both` | (E53 R3-3) a run given plates alone names both destinations | keeps the FIXED-or-ETERNAL rollover advice that 5ed5b66f prints (handout.rs, fold_j_pages.in, create.rs L4763-4793) instead of the `d04e90c9` word in the plates-only recipe's destination line |
| `jf3_3_spend_recipe_destination_texts` | (E53 R3-3) step (3)'s four DESTINATION texts by `SweepTo`; the rest of the step unchanged (library) | keeps the FIXED-or-ETERNAL rollover advice that 5ed5b66f prints (handout.rs, fold_j_pages.in, create.rs L4763-4793) instead of the `d04e90c9` word in the spend recipe's destination texts |
| `jf3_nit_epochless_card_prints_no_epoch_lines` | (E53 nit; review r2 M-3: the departure from spec L8895-8901, where `create` and `upgrade` print "earliest epoch the tool will hand out (≥ <lead>)" and "choose your receiving epoch with ..." unconditionally, owner choice 3) an epoch-less card prints no earliest-epoch, receiving-epoch or older-epoch ... | prints the migrate line with the FIXED clause on an epochless card |
| `jf4_22_deadline_refusal_names_mr_current` | (E54 R4-22) a deadline refusal (`address`, `member` without `--for-spend`) names "to hand out a member of this slot, take its epoch from `mr current … --lead L --slot S`" | keeps the sentence "FIXED or ETERNAL is not stored on this card ..." in the deadline refusal |
| `jf6_r6_11_receivable_slot_keeps_the_current_line` | no TRACE row of its own: the test asserts the `d04e90c9` text (section 4 names its file) | keeps "For ETERNAL receiving or rollover, take the epoch ..." where the old text is one line |
| `jf6_s50r1_i1_for_spend_bindings_are_filled_never_confirmed` | no TRACE row of its own: the test asserts the `d04e90c9` text (section 4 names its file) | prints FIXED confirmation advice for a for-spend binding |
| `jf6_s50r1_i1_seat_check_at_a_bound_seat_ties_or_refuses` | no TRACE row of its own: the test asserts the `d04e90c9` text (section 4 names its file) | prints the FIXED advice beside the seat-check tie or refusal |
| `m10a_corpus_committed` | every M10a vector file equals, byte for byte, what the corpus generator writes (spec "vector files" rule, L35344), with the two kit vectors' `refusal` strings carrying the new remedies | writes the old remedy into the two kit vectors `m10a_refuse_no_creator.json` and `m10a_refuse_role_duplicate.json` (the committed files carry the new text after P1) |
| `m10a_kit_creator_letters_mandatory` | the creator-holds-no-other-role refusal of section 5c L16096, new text | keeps the old remedy in the creator-holds-no-other-role refusal |
| `m10a_kit_no_creator_refused` | `refusal(&t3(&[bob=heir:A,B, carol=cosigner:H]))` is the new no-creator remedy of section 5c L16136, without the `mr: ` prefix | keeps the old remedy in the no-creator refusal |
| `m10a_kit_role_grammar` | `parse_role("alice=creator:")` errs "role alice=creator: a trailing `:` with no letters: write `alice=creator:LETTERS` for the seeds alice's kit holds, or, when `--root` or `--root-letters` lets alice regrow a spending path of every refuge, `alice=creator`" (section 5c L16980) | keeps the old remedy in the trailing-colon creator refusal |
| `m11_golden_member` | no TRACE row of its own: the test asserts the `d04e90c9` text (section 4 names its file) | leaves the FIXED advice in the `member` golden snapshot's text |
| `m11_golden_pinned_constants` | no TRACE row of its own: the test asserts the `d04e90c9` text (section 4 names its file) | leaves the FIXED advice in the pinned-constants golden snapshot's text |
| `m11_member_forspend_migrate_advice` | for-spend migrate advice | prints the FIXED migrate advice for a for-spend member |
| `m11_member_migrate_on_spend_text` | migrate-on-spend text (I1 same slot), `member --for-spend` stderr (the `create` checklist is `m13a_create_print_migrate_on_spend`) | prints the FIXED migrate-on-spend text |
| `m13a_create_role_mandatory` | the creator-holds-no-other-role refusal ends "... or, when `--root` or `--root-letters` lets alice regrow a spending path of every refuge, `alice=creator`" (section 5c L16096) | keeps the old remedy in the creator-holds-no-other-role refusal |
| `m13a_fold_r5_block_table_not_masked` | (review M13a r5-i-3; E47) a seed that shares words with the block table: stdout as at `8f00416`, the block table whole | prints the FIXED advice in the block-table output (golden run) |
| `m13a_fold_r5_golden_create_unchanged` | (review M13a r5; E47) ordinary runs (`create` with owner-heir, owner-heir-tr and 3of5-2heirs; `units` of a multisig): printed as at `8f00416` | prints the FIXED advice in `create`'s golden output |
| `m13a_fold_r5_role_beside_phrase_word` | (review M13a r5-m-3; E47) a role named after a list word (`vault`) beside a seed whose phrase holds it: the kit is `kit vault`, as at `8f00416` | prints the FIXED advice beside the role phrase |
| `m13a_fold_r5_word1_block_line_kept` | (review M13a r5-i-3; E47) `--word1 @0=abandon`: the letter's block line is printed whole, as at `8f00416` | prints the FIXED advice beside the word-1 block line |
| `pe_create_height_table_output_unchanged` | `create` over the 8-row 16-unit height table (Δ 65,536) prints, on stdout and stderr, exactly what `mr` at `f407627` printed (snapshots written by that build; passes at RED by design) | prints the rollover text of PRs 127 and 131 in the height table's output |
| `pr3435m_heir_shape_parent_and_child_words_counts_child` | (review PR 34/35 r1 M-1) a run given the hot child's parent seed counts the hot child whether or not the child's own words are also given, in either order: the owner's run, one destination, no heir line (never "cannot be told") | prints the FIXED advice in the heir-shape count output |
| `pr34_heir_shape_hot_child_alone_not_heir` | (spec PR 34, R4-14) the hot child's words alone: the counted test decides (not the heir), and set aside no seed is left: the owner's destination | prints the FIXED advice in the hot-child-alone output |
| `pr34_heir_shape_hot_child_words_set_aside` | (spec PR 34, R4-14) the hot child's own words and the heir's seed: only the set-aside test finds the shape: both destinations and the set-aside heir line, not `HEIR_SWEEP` | prints the FIXED advice in the words-set-aside output |
| `pr34_heir_shape_parent_counts_child` | (spec PR 34, R4-14) the parent seed given counts the child: the owner's destination, no heir line | prints the FIXED advice in the parent-counts-child output |
| `w14s2_create_flag_accept_creator_cannot_spend` | flag row: QSG's command plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly \"error: unexpected argument at position 24 (not echoed)\" (QSG's command, the flag after `--role dana=cosigner:A`; <p> counts `mr` as 0), no card | still accepts `--accept-creator-cannot-spend` on `create` (exit 0 or a different usage text) |
| `w14s2_help_lines` | `mr create --help` holds each of §11.2's help lines (`--role`, `--heir-card`, `--template-preset`, `--shapes`, `--delta-blocks`) once, exactly; `mr upgrade --help` holds the `--role` line with `upgrade`'s tail and the `--heir-card` line; neither help holds \"accept-creator-cannot-spend\" | still lists `--accept-creator-cannot-spend` or its help line in `create --help` or `upgrade --help` |
| `w14s2_role_creator_other_token` | X's command with `alice=cosigner:H` in place of `bob=cosigner:H`: exit 1, stderr's last line exactly "mr: role alice=cosigner: alice is the creator, and the creator holds no other role: give alice one `--role` value, `alice=creator:LETTERS` with every seed alice's kit holds, or, when `--root` or ... | keeps the old creator remedy text (no root names) |
| `w14s2_role_no_creator_text` | X's command with `alice=cosigner:A` in place of alice's role: exit 1, stderr's last line exactly "mr: no role is the creator: add `--role NAME=creator:LETTERS`, or, when `--root` or `--root-letters` lets the creator regrow a spending path of every refuge, `--role NAME=creator`" | keeps the old creator remedy text (no root names) |
| `w14s2_role_trailing_colons` | X's command plus `--role dave=executor:`: exit 1, "mr: `--role` value 4: a trailing `:` with no letters (an executor without letters lists none: write `dave=executor`); write `--role NAME=ROLE[:LETTERS]`"; X with `alice=creator:`: exit 1, "mr: role alice=creator: a trailing `:` with no letters: ... | keeps the old creator remedy text (no root names) |
| `w14s2_shapes_fixed` | QMS's file with a `fixed` line after block 1's name (or `fixed yes`): exit 1, "mr: `--shapes` line 7 (block 1): `fixed` is not a block key: template, preset, slots, epochs, delta-blocks, delta-seconds, anchor-height, anchor-time, own-wallet, name"; an unknown key: "… `colour` is not a block key: ... | still takes `fixed` as a block key (exit 0) or words the refusal differently |
| `w14s2_upgrade_flag_accept_creator_cannot_spend` | flag row: U1's `upgrade` plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly \"error: unexpected argument at position 22 (not echoed)\" (the flag after U1's roles), no card | still accepts the flag on `upgrade` (exit 0) |
| `w14s2_wloud_flag` | QMS plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly \"error: unexpected argument at position 24 (not echoed)\" (the flag after QMS's roles), no card; QMS: exit 1, W-LOUD's refusal and its why, no override line | still takes the flag as an override, or exits 1 instead of 2 |
| `w14s2_wloud_flag_two_refuges` | Plan row: QMS3: exit 1, stderr's last two lines "mr: refuge 1 \"Bob's\" has no seat of creator alice's, … or take it back (refuges 2 too)" and the why line; plus `--accept-creator-cannot-spend`: exit 2, the parser's line, no card | still takes the flag as an override, or exits 1 instead of 2 |
| `w14s2_wloud_flag_unneeded` | X plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly \"error: unexpected argument at position 26 (not echoed)\" (the flag after X's roles), no card; RG1 plus the flag: the same with position 21 | still accepts the flag when nothing needs it |
| `w14s2_wloud_refused` | QMS: exit 1, stderr's last two lines exactly "mr: refuge 1 \"Bob's\" has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back", "why: there is no legitimate use for a refuge ... | omits the `why:` line or still prints an `override:` line |
| `w14s2_wloud_upgrade` | U1's `upgrade`: exit 1, "mr: refuge 0 has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: …" with its why line, no override line; plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly \"error: unexpected ... | still lets the flag lift W-LOUD on `upgrade`, or omits the no-seat refusal |
| `w14s2_wloud_wregrow_mixed_order` | Plan row (MD-P1, architect w14s2-plan-md): RGM, RG3's command (roles `alice=creator:B`, `bob=cosigner:D`; `--root-letters B,D`) with its `--shapes` file's block replaced by three, each `slots none` and `delta-blocks 52560`: (0) `template wsh(and_v(v:pk(@2),after(1260000)))`, (1) RG3's block, (2) ... | still prints four stderr lines with an override, or takes the flag |
| `w14s2_wregrow_addendum` | RG3: exit 0; stderr holds once W-REGROW for refuge 0 with "spending path 1 (D)" and "`mr child --network testnet --letters D MR1_CARD`", and alice's kit notes hold its text. Run what you print, MR1_CARD RG3's strings (an addendum: no `--card`), FX1's words: exit 0, "seat @1 letter D: child of this ... | keeps a FIXED clause or an override mention in the W-REGROW addendum |

## 3. Controls, fixtures and deletions (measured kinds)

Provenance of the kinds (what was measured, what was read). The tsv kind of
every test row is `red`, `control`, `fixture`, `refix` or `delete`; the gate
runs the filter of each kind and compares its matched count (section 5, gate).

- Measured: the 35 text-reverted and reverted rows (the spec's "29" and "6").
  On a scratch worktree at the spec head (production code unmodified, the
  reverted tests applied by hand, `cargo nextest run --locked --no-fail-fast
  -E 'test(/(^|::)<row>$/)'`, cargo from `$HOME/.cargo/bin`) 27 FAIL and 8
  PASS. FAIL is kind `red`; PASS is kind `control`. The spec's labels are not
  the measurement (report finding 1): four of the "29" (the `jf15_*` rows)
  pass, and two of the "6 pass before and after" (`jf6_s50r1_i1_*`) fail.
- Measured, the plant: with the one-line plant of Build impact 10 applied
  (`kits.rs` L2439, `if loud && !card.accept_creator_cannot_spend {` becoming
  `if loud {`) and the old fixtures, 38 of the spec's 39 re-fixtured rows FAIL
  and 1 PASSES (`w14s2_wloud_flag_unneeded`). The 39 are the 34 `refix` rows
  plus 5 the plan moves to `red` (they assert the new refusal or the flag's
  removal, section 2). A failing row is one whose old fixture the refusal would
  hit; that is why the fixture edit is not optional. (Spec imprecision: Build
  impact 10 names L2439 and L2451, but only L2439 holds that text.)
- Read, not measured: the 15 `fixture` rows (14 of the spec's 23 rewritten
  rows plus `w14s2_plan_comparison_basis`) and the 34 `refix` rows are classified by reading each row's TRACE text
  and its test body against the old code, plus the plant above for the refix
  rows. The six remedy-site rows of kind `red` (section 2) are
  classified by reading: they assert the old remedy text. The gate's `red` step
  measures all of them at build (section 5, gate), so a wrong reading shows up
  there as a count or a `redgreen` line, not as a silent pass.

Controls: 8 rows, GREEN before and after P2 (a RED control is reported, never
fixed by editing the test). Four are the `jf15_member_forspend_*` rows the spec
calls text-reverted; four are the rows the spec calls "pass before and after"
and which measure PASS on the old code. They guard the reverted texts from
changing further:

    `jf15_member_forspend_cosigner_no_heir_line`,
   `jf15_member_forspend_heir_line_any_min_lead`,
   `jf15_member_forspend_heir_sweep_line`,
   `jf15_member_forspend_migrate_every_run`,
   `jf5_13_open_row_refusal_names_no_current_line`,
   `jf5_q3r1_m6_member_open_row_refusal_names_no_current_line`,
   `jf6_r6_11_ended_slot_refusal_names_no_current_line`,
   `m11_address_migrating_no_rows_no_commands`.

Fixture rows (15): rewritten rows whose TRACE text changes only a fixture or
an assertion that the old code already satisfies. They PASS on the old code
after P1 and PASS after P2; the build edits them in P1 (or in P2 where the
edit is compile-forced, section 1). One is `#[ignore]`d,
`m14_regtest_migration_per_member`; it needs Bitcoin Core and runs under
`MR_BITCOIN_BIN` with `--run-ignored all` (gate, implementation mode):

    `fi_shapes_file_template_or_preset_blocks`,
   `m11_member_print_migration_deadline`,
   `m14_regtest_migration_per_member`, `w14s2_carry_over_no_names`,
   `w14s2_late_unlock_remint`, `w14s2_plan_comparison_basis`,
   `w14s2_refuges_block_multi`, `w14s2_shapes_name_not_on_card`,
   `w14s2_shapes_name_refusals`, `w14s2_shapes_name_unicode_length`,
   `w14s2_typed_creator_verdict`, `w14s2_typed_failure_kind`,
   `w14s2_typed_kitview_refuges`, `w14s2_typed_matches_print`,
   `w14s2_typed_shapes_errors`.

Refix rows (34): rows whose fixture used a bare `creator` role (or the
`--accept-creator-cannot-spend` flag) and so changes to `creator:LETTERS` (or
the RG1, RG1A and RG3B fixtures) without any change of what the row asserts.
They PASS on the old code with the new fixtures and PASS after P2; under the
plant with the old fixtures they FAIL, which is why the fixture edit is not
optional. The five rows the spec lists with them that assert the new refusal or
the flag's removal are `red` (section 2):

    `fj1_add_eight_shapes_refused`, `fj1_add_makes_addendum`,
   `fj1_add_parent_is_addendum_then_runs`, `fj1_add_sibling_exemption`,
   `fj1_at11_unused_parent_seat_seed`,
   `fj1_chain_contiguity_gap_refused_then_runs`,
   `fj1_chain_contiguity_overlap_refused`,
   `fj1_chain_contiguity_warned_in_recovery_verbs`,
   `fj1_chain_room_is_the_chains`, `fj1_child_check_chain_checks_first`,
   `fj1_child_flag_card`, `fj1_decode_link_line_addendum`,
   `fj1_kit_addendum_check_line_names_parent`,
   `fj1_kit_at53_sheet_values_confirm_without_fingerprints`,
   `fj1_stub_at10_card_not_parent`, `fj1_succ_contiguity_by_kind`,
   `fj1_succ_overlap_with_new_seats_refused`,
   `fj1_x2_unused_parent_seats_need_no_key`, `fj3_at47_check3_form`,
   `fj3_chain_warnings`, `fj3_flag_card_one_value`,
   `fj3_refuse_steps_order`, `p13s_at53_after_move_runs`,
   `w14s2_at4_bare_creator_runs`, `w14s2_at4_creator_other_refuge_runs`,
   `w14s2_at52_executor`, `w14s2_at53_bare_creator_runs`,
   `w14s2_bare_creator_kit`, `w14s2_closing_checklist_new_roles`,
   `w14s2_closing_checklist_runs`,
   `w14s2_closing_first_line_bare_creator_runs`,
   `w14s2_heir_card_executor_target`, `w14s2_role_executor_kits`,
   `w14s2_stdout_tables`.

Deleted (15, P1 step 4; the gate's `count` for kind `delete` is 0 in `red`
and `implementation` modes; the tsv keeps the 15 rows for coverage):

    `fixed_advice_cli_parity`, `w14s2_fixed_address_refusal`,
   `w14s2_fixed_all_fixed`, `w14s2_fixed_card_current_unchanged`,
   `w14s2_fixed_compromised_runs`, `w14s2_fixed_epoch0_destination_runs`,
   `w14s2_fixed_epoch1_destination_runs`, `w14s2_fixed_epochless`,
   `w14s2_fixed_eternal`, `w14s2_fixed_later_metadata`, `w14s2_fixed_mixed`,
   `w14s2_fixed_owner_destination_runs`,
   `w14s2_fixed_seatless_creator_runs`, `w14s2_fixed_typed_parity`,
   `w14s2_fixed_unknown_destination_runs`.

Their TRACE rows are already gone from the spec head (the W14S2FIX section,
14 rows, and its `trace-runs-rows.txt` lines); the plan PR writes none.

Printed commands (each is run by the gate):

- `python3 -I scripts/plan-fixed-excision-check.py filter control`, fed to
  `cargo nextest run --locked --workspace --all-targets --all-features -E
  <filter>`: matched count 8, all PASS in `red` and `implementation`
  modes.
- The same with `fixture`: matched count 15 (the `#[ignore]`d row is
  listed, and runs only under `--run-ignored all` with `MR_BITCOIN_BIN`).
- The same with `refix`: matched count 34.
- The same with `delete`: matched count 0.

## 4. Tests that change

Rule: a test that is not named in sections 2, 3 or this section keeps its
assertions and its name; if it fails after P2 the fix is in production code or a
fixture, never an assertion. Every count below is checked by the gate (section 5,
gate): `wc -l` of each kind's list against 15 deleted, 49 red, 8 control, 15
fixture, 34 refix (121 distinct names), and the pre-edit/post-edit name lists
against `git grep`. Names are exact at `5ed5b66f`. The three text-reverted
groups (the spec's 29 and 6) are 27 `red` and 8 `control` by measurement
(section 3), so the groups below are by file, not by the spec's labels.

Revert target. Build impact 9 reverse-applies the diffs of PR 131 and PR 127.
Those two reverse diffs alone do not reach spec `8b41e843`'s word: later
commits (`2d4e91dc`, `081d0a2c`) left FIXED text in tests and snapshots that
the reverse of 127 and 131 does not touch, and the diffs do not apply whole at
`5ed5b66f`. For the four files of Build impact 3 the target is `d04e90c9`
exactly (measured: `handout.rs`, `fold_j_pages.in` and the two snapshots differ
from it only in the FIXED text, so `git diff --quiet d04e90c9 --` on them is a
fair check). For the rest, `d04e90c9` is not a consistent code state: it is a
docs commit on top of the RED-baseline commit `0bd7bff2`, so its tests are ahead
of its src (`fj3_member.rs` L74 at `d04e90c9` asserts "keep FIXED funds" against
a `handout.rs` that has no such text), and its src still holds the FIXED
shapes feature that Build impact 2, 4 and 6 remove. So the build reaches the
`d04e90c9` text by hand where the reverse leaves FIXED text, and the residue
rules of section 5 step 13 are the check: zero in `crates/*/src`; in tests and
snapshots zero except a listed allowance. Section 9 records the spec
imprecision ("are `d04e90c9`'s" and "word for word" hold for the four files, not
for the tests).

By file (`mr-cli` tests unless marked `mr-codec`):

- `w14s2_fixed_advice.rs`: deleted whole (13 tests, kind `delete`), with its
  `all.rs` L313-314 line. `api_parity.rs`: `fixed_advice_cli_parity` deleted;
  L155 and L403 are compile-forced (P2); L301 and the `fixed::` uses in
  L308-380 go with the deleted test. `mr-codec` `api.rs`:
  `w14s2_fixed_typed_parity` deleted.
- `w14s2_cli.rs`: the rewritten and refix rows named in sections 2 and 3 (9 red
  rewrites, 5 red moved from refix, 6 fixture, 11 refix); the remedy sites
  L1508, L1540, L2477, L2486; fixtures QGF (L2140), QGFH, QMSF (`qmsf_of`,
  L3155); helpers `qohb` (L1838), `qsgf` (L2197), `qsga` (L2209), `qsga_roles`
  (L2217) go with the QSGF/QSGA/QOHA runs.
- `fj1_add.rs`, `fj1_kits.rs`, `fj1_read.rs`, `fj1_succ.rs`, `fj3_at47.rs`,
  `fj3_los.rs`, `p13s_items.rs`: the 22 fj1/fj3/p13s `refix` rows. Fixtures drop
  the flag and give the creator a cosigner letter, ids unchanged: A2, A2P,
  `a2_args` and `p13s_items.rs` L1930 `alice=creator:B,G`; AX `alice=creator:B,F`;
  AY (`fj1_succ.rs` L981) and RV (`fj3_common/mod.rs` L350) `alice=creator:B,K`.
  Flag sites: `fj1_succ.rs` L936; `fj1_common/mod.rs` L477, L482, L497, L1678 and
  the a2 doc at L474; `C2` and its doc (L425-427) go.
- `red` rows outside `w14s2_cli.rs` (35 of the 49), by file: text-reverted
  (reverse-apply, then by hand to the `d04e90c9` text): `fi10_pointer` 1,
  `fi_final` 1, `fj1_guard` 1, `fj2_guard` 1, `fj3_member` 1, `fj3_pages` 2,
  `gs_items` 1, `jf3_items` 3 and `mr-codec` `jf3_items` 1, `jf4_items` 1,
  `jf6_items` 3 (one the `receivable_slot` row, two the `jf6_s50r1_i1_*` rows),
  `m11_member` 2, `m13a_fold_r5` 4, `pe_items` 1, `pr34_journeys_r4` 4;
  snapshot rows (`m11_golden.rs`, 2: their snapshots return to `d04e90c9`);
  remedy-site rows (6): `fj3_kits.rs` 1, `m13a_create_kits.rs` 1, `mr-codec`
  `m10a_kits.rs` 3, `mr-codec` `m10a_seeds.rs` 1 (the vector reader
  `m10a_corpus_committed`). The other 14 `red` rows are in `w14s2_cli.rs`.
- Controls (8): `jf_items` (4 `jf15_*`), `jf5_items` (2), `jf6_items` (1),
  `m11_address` (1). They sit in files the reverse touches; the reverse must
  leave their assertions as they are.
- FIXED references in the remaining tests (Build impact 8), edited out in P1:
  `advice_runs/mod.rs` L94 and L96; `fi_final.rs` L292; `fj1_guard.rs` L879,
  L886, L899, L915, L969; `jf3_items.rs` L2735; `jf6_items.rs` L2948, L2999;
  `jf_items.rs` L2206, L2212, L2217, L2243, L2282, L2289, L2308, L2663, L2669,
  L2690; `m11_member.rs` L1228. `advice_runs/mod.rs` keeps `printed_current` and
  `printed_members` and loses `OLD_ROLLOVER_ITEM`, `expected_rollover_line` and
  `expected_rollover_text`.
- Remedy sites (12, item 5): `fj3_kits.rs` L48 (a comment), L75;
  `w14s2_cli.rs` L1508, L1540, L2477, L2486; `m13a_create_kits.rs` L85;
  `mr-codec` `m10a_kits.rs` L232, L302, L740; vectors
  `m10a_refuse_no_creator.json` L25 and `m10a_refuse_role_duplicate.json` L26.
- `mr-codec` `api.rs`: `typed_qms` (L133) drops `accepted: bool`; the consent
  retries at L139 and L358 go (P1). The `fixed` field uses at L767, L961, L964,
  L1085 are compile-forced (P2); the five `w14s2_typed_*` rows are fixture rows.
  `w14s2_plan.rs` L42, L536, L2730, L3071, L3074 (P2) and
  `plan_analysis/tests.rs` L46 (P2) and `normalize.rs` L601, L626 (production,
  P2). `w14s2_plan_comparison_basis` is `fixture` and compile-forced (P2).
- Snapshots: `crates/mr-codec/src/fold_j_pages.in`,
  `cli_tests__m11_golden__member_oh_for_spend_slot1.snap` and
  `cli_tests__m11_golden__pinned_constants.snap` return to `d04e90c9`
  (`git diff --quiet d04e90c9 -- crates/mr-codec/src/handout.rs
  crates/mr-codec/src/fold_j_pages.in` plus the two snapshots exits 0). No other
  snapshot changes; the gift changes since `d04e90c9` stay.
- Vectors: only the two m10a files above. Hand-edited in P1, regenerated by
  `mr vectors --out` in P2 after the production change; the regenerated files
  must equal the hand edit.
- Data: `design/w14s2-plan-existing-tests.json` loses its 15 rows (110 becomes
  95) and recomputes `body_sha256` of the rows that changed; `inventory.py` and
  `test_inventory.py` read 95 (section 5, step "inventory").
- Wire untouched (item 9 of section 15): the gate's `wire-untouched` check fails
  on any changed path in a corpus, vector, snapshot or `advice_runs` directory
  other than: the three snapshot and `.in` files above, the two m10a vectors,
  and `advice_runs/mod.rs`; and on any change to `vendor/`, `Cargo.lock`, and
  `.github/` other than the named CI edits (`ci.yml` L169-191, `trace.yml`
  L32-40, L55-63, L96-105).

## 5. GREEN steps (production, deletions, CI, data)

Sites are the spec's own cites at `5ed5b66f`; line numbers move, search by name.
Each step closes the FOLLOWUPS `fixed-excision-build-impact` line of the same
number. Steps 1-9 are the P2 production commit's body in this order; the RED rows
of section 2 are what turn green.

1. Flag and help (Build impact 1): drop `--accept-creator-cannot-spend` and its
   field from `create.rs` (L50-51, L234-237, L380, L456), `upgrade.rs` (L173-176,
   L316) and `app/request.rs` (L20-21, L150-152, L267); print the Help lines of
   spec 11.2. A run given the flag exits 2 with the parser text of spec section 7
   (rows `w14s2_create_flag_accept_creator_cannot_spend`,
   `w14s2_upgrade_flag_accept_creator_cannot_spend`, `w14s2_help_lines`).
2. Edit `one_value_flag_before` in `crates/mr-cli/src/common.rs` (Build impact 14,
   L771-790): its `None` condition today tests only `args.get(n - 1)`; add the
   test that the unexpected argument `value` itself begins with `-`, so that no
   flag is named in that case. R8-18's rows do not change. The five flag rows of
   section 2 (`w14s2_wloud_flag` and its kin) assert the exact line `error:
   unexpected argument at position N (not echoed)` and are what fail without this
   edit; this is the one production edit that no spec item 1-9 names, and the
   spec's Build impact 14 is its authority.
3. Shapes (Build impact 2): `app/create/shapes.rs` drops the `fixed` key and field
   (L16-18, L68-69, L72, L77, L128, L166, L176-178, L221-229, L255); a `fixed`
   line in a shapes file is refused as an unknown block key, exit 1 (row
   `w14s2_shapes_fixed`). The word `fixed` stays only in the lowercase text of
   `BLOCK_KEYS` and in the row name.
4. Advice texts (Build impact 3): restore `crates/mr-codec/src/handout.rs` (L281, L863
   `MIGRATE_ON_SPEND`, L1113, L1119, L1212), `fold_j_pages.in` L397 and the two
   snapshots `member_oh_for_spend_slot1.snap` and `pinned_constants.snap`
   to `d04e90c9` (section 9 records that the spec names `8b41e843`'s word but the
   byte-exact target is `d04e90c9`); replace `app/create.rs` L4763-4793 with
   `d04e90c9:L4803-4807`. The check is `git diff --quiet d04e90c9 -- <the four
   paths>` (exit 0), run by the gate.
5. W-LOUD (Build impact 4): remove the consent path in `kits/refuges.rs` (L622-628,
   L705-710, L820, L866-868, L871-872), `kits.rs` (L957-969, L1139 where
   `REMINT_CONSENT_FLAGS` goes 19 to 18, L1157, L1290-1292, L1745-1747,
   L2433-2459), `app/create.rs` (L3665-3675, L3898-3914) and `chainrun.rs` L1057.
   W-LOUD refuses unconditionally, exit 1, with the main line and the why line of
   spec 5c and no "override:" line. W-REGROW (`app/create.rs` L3916-3929) stays.
6. Remedy texts (Build impact 5): `error.rs` L2856, `kits.rs` L335 and L2530 print
   the three remedy texts of spec 5c. An `upgrade` whose creator holds no seat of
   a refuge exits 1 with W-LOUD.
7. Typed API and stub (Build impact 6): drop the `fixed` fields in `api/typed.rs`
   (L83-84, L252, L265) and `api/plan.rs` (L170-171, L375-376); update the
   `ShapesLine` and `CreatorVerdict::Never` docs of `SPEC_mr_codec_api.md` as the
   spec prints; match `scripts/api-stub/lib_stub.rs` (L434-435, L520, L1470-1471,
   L1639, L1652) and `scripts/api-stub/plan.rs` (L110, L240).
   `bash scripts/api-stub-check.sh` exits 0.
8. Plan analysis (Build impact 7): drop `fixed` in `plan_analysis/normalize.rs`
   (L601, L626) and `plan_analysis/tests.rs` L46; in `design/w14s2-plan-schema.json`
   (L114, L236 `pub fixed`), `scripts/w14s2-plan/signature.sh` L58 and
   `test_inventory.py` L74. Edit the compile-forced test sites of section 1 step 3
   (the `refuge` helper at `tests/w14s2_plan.rs` L42 and its L536, L2730, L3071,
   L3074, L3257; `tests/api.rs` L139, L358 retries and L766-773;
   `api_parity.rs` L155). Then the `w14s2-plan-live` chain passes:
   `inventory.py --require-legs`, `test_inventory.py`, `test_evidence.py`,
   `check.py --self-test`, preserved tests 95, plan-analysis tests 22 and
   `signature.sh runtime`; the log of `inventory.py --require-legs` still prints
   `"schema": 44` (the gate's `schema-count` step). `gate-w14s2-plan.sh` is not run (E64).
9. Deletions (Build impact 8): delete `w14s2_fixed_advice.rs` and its `all.rs`
   L313-314 line, `fixed_advice_cli_parity`, `w14s2_fixed_typed_parity`, and the
   six scripts `check-w14s2-fixed-spec.py`, `gate-w14s2-fixed-spec.sh`,
   `gate-w14s2-fixed.sh`, `test_w14s2_fixed_inventory.py`,
   `test_w14s2_fixed_spec.py`, `w14s2-fixed-inventory.py`; delete the CI steps
   `.github/workflows/ci.yml` L169-191 (L192 stays) and `trace.yml` L32-40, L55-63,
   L96-105. This is the one `.github/` change of the build and its PR description
   names it. The void documents (`design/w14s2-fixed-coverage.tsv`,
   `w14s2-fixed-existing-tests.json`) stay. Checks: `git diff --quiet 5ed5b66f --
   scripts/trace-runs-allowlist.txt scripts/trace-quote-allowlist.txt` exits 0, and
   `git grep -n w14s2_fixed -- . ':!design' ':!scripts/plan-gift-excision-gate.sh'`
   finds nothing (the gift gate script is history and is not edited).
10. Test data and inventory (Build impact 10): regenerate
    `m10a_refuse_no_creator.json` and `m10a_refuse_role_duplicate.json` with
    `mr vectors --out`; delete the 15 rows of `design/w14s2-plan-existing-tests.json`
    (110 becomes 95), recompute `body_sha256` of the rows that changed; in
    `scripts/w14s2-plan/inventory.py` drop `w14s2_fixed_typed_parity` and
    `fixed_advice_cli_parity` from the required names (L242) and read 95 for 110 at
    L226, L286, L359; in `test_inventory.py` read 95 for 110 at L74, L187, L188,
    L220. `inventory.py` and `test_inventory.py` exit 0 and no test is named
    `*w14s2_fixed*`.
11. The plant step (Build impact 10, first bullet), run by the gate in `red` mode on
    the P1 head (new tests, old production): in a scratch copy replace
    `if loud && !card.accept_creator_cannot_spend {` with `if loud {` at
    `kits.rs` L2439 and run all rows of the four kinds red, control, fixture and refix (106 at the
    P1 head; the delete kind is gone). The `control`, `fixture` and `refix` rows
    must PASS and the `red` rows may pass or fail (the gate runs `redgreen log -
    control+fixture+refix`); any other failure is a STOP, because
    the tests would then still depend on the consent. The spec's second site
    (`kits.rs` L2451) holds no such text (section 9). The scratch copy is a
    separate worktree that the gate removes with `git worktree remove`; it is never
    committed.
12. Regtest (Build impact 11): `m14_regtest_migration_per_member` is `#[ignore]`d;
    run `scripts/regtest-spend/run.sh "$MR_BITCOIN_BIN"` (nextest `--run-ignored
    all`) with Core on the machine, and quote its count in the GREEN commit. The
    implementation gate fails without `MR_BITCOIN_BIN` (a skipped row is not a pass).
13. TRACE (Build impact 13): the TRACE rows are the RED rows; the GREEN commit
    quotes the matched count of each kind filter. Residue after the build:
    - uppercase `\bFIXED\b` is zero in `crates/*/src` (this includes
      `fold_j_pages.in`), and zero in the snapshots; in tests it is zero except
      these allowances, each a negative assertion or a comment the spec leaves
      as it is: `jf5_items.rs` 2 and `jf6_items.rs` 1 and `m11_address.rs` 1 (the
      controls' `!contains("FIXED or ETERNAL is not stored on this card:")`);
      `w14s2_cli.rs` 0 (its last comment citing the old heading is retitled,
      architect fixed-excision-build-stop Q1). A different count is a STOP: the
      implementer says which line the spec leaves and which it edits;
    - `accept[-_]creator[-_]cannot[-_]spend` is zero in `crates/*/src`. In test
      files a match is allowed only (a) inside the body of one of the six
      functions `w14s2_create_flag_accept_creator_cannot_spend`,
      `w14s2_upgrade_flag_accept_creator_cannot_spend`, `w14s2_wloud_flag`,
      `w14s2_wloud_flag_two_refuges`, `w14s2_wloud_flag_unneeded` and
      `w14s2_help_lines` (a function body runs from its column-0 `fn` line to the
      next column-0 `}`), (b) on a `//` or `///` comment line, or (c) on a
      top-level `const` or `static` declaration line (`const C2`,
      `const W_LOUD_OVERRIDE`, `const WLOUD_REFUGE_1`, `pub const C2` in
      `fj1_common/mod.rs`): a const left unused would trip clippy dead-code under
      `-D warnings`, and the behavioural `redgreen` run is the real guard;
    - the lowercase forms (`fixed_refuges`, `.fixed`, `fixed:`, `let mut fixed`,
      the `"fixed"` shapes key, a `` `fixed` `` doc) are zero in the nine src files
      that carry them at `5ed5b66f` (`api/typed.rs`, `api/plan.rs`,
      `app/create/shapes.rs`, `app/create/chainrun.rs`, `app/create.rs`,
      `app/request.rs`, `kits.rs`, `kits/refuges.rs` and `mr-cli/src/create.rs`).
      The scope is by file because `paths.rs`, `repair.rs` and `seating.rs` use
      `fixed` as an unrelated name;
    - `w14s2_fixed` is found nowhere outside `design` and the gift gate script.

### The gate

`scripts/plan-fixed-excision-gate.sh <plan|red|implementation>` adapts the gift
gate: the same `run` helper, a timestamped log directory, `set -euo pipefail`, a
final `Not covered:` line and `GATE <mode>: PASS|FAIL`. Helper:
`scripts/plan-fixed-excision-check.py` (subcommands `coverage`, `list`, `filter`,
`count`, `residue`, `plan-count`, `redgreen`, `wire`, `minors`), tested by
`scripts/test_plan_fixed_excision_check.py`.

- All modes: the plan has no code fence; the coverage check (every quote verbatim
  in SPEC, FOLLOWUPS or TRACE; every section 15 item 1-9 and Build impact 1-14
  covered; kind counts delete 15, red 49, control 8, fixture 15, refix 34); the
  checker self-test; `trace-quote-check.py`; `trace-runs-check.py`.
- `plan`: `plan-inventory-tests`, `plan-inventory` and `plan-count` (110 rows, the
  starting inventory, overridable by `PLAN_ROWS`).
- `red`: those two inventory steps print SKIP; a `count` step per kind runs the
  printed filter and compares its matched count (a row with `#[ignore]` runs with
  `--run-ignored all`); one nextest red run to `red.log`; `redgreen red.log red
  control+fixture+refix` (red FAIL, every other kind PASS); the plant step. The
  fixture row `m14_regtest_migration_per_member` is `#[ignore]`d: with `MR_BITCOIN_BIN`
  (a Core bin dir) set the run adds `--run-ignored all` and `MR_REQUIRE_BITCOIND=1`,
  and without it the row is named in `redgreen`'s skip list and listed in
  "Not covered".
- `implementation`: `plan-inventory-tests`, `plan-inventory`, `schema-count`
  (`inventory.py --require-legs` prints `"schema": 44`) and `plan-count` at 95; the
  `count` steps; the residue rules above
  (`residue-src`); `wire-untouched` against `BASE` (default the merge base with
  `origin/master`): no change to a corpus, vector, snapshot or `advice_runs` path
  except the three snapshot and `.in` files, the two m10a vectors and
  `advice_runs/mod.rs`, none to `vendor/` or `Cargo.lock`, and under `.github/`
  only `ci.yml` and `trace.yml`; the revert check `git diff --quiet d04e90c9 --` over
  the four paths of Build impact 3; the allowlists unchanged (`git diff --quiet
  5ed5b66f -- scripts/trace-runs-allowlist.txt scripts/trace-quote-allowlist.txt`);
  `fixed-grep` (the deleted gate-script name found nowhere outside `design` and the
  gift gate script); the minors check (`minors-post`, or `minors-pre` when
  `MINORS_PHASE=pre`, the P2 head); `fmt`, `fmt`,
  `clippy`, the nextest run to `test.log`, the `w14s2-plan-live` chain, the
  doctest, `doc`, `api-inventory-test`, `api-inventory`, the trace self-tests,
  `vendor-freshness`, `api-stub`, the `decide-*` steps (run-decision, shared-ci
  sha256, code-docs test and check, pr-merge), `redgreen test.log -
  red+control+fixture+refix regtest-row` (every row PASS now; the regtest row is
  skipped in `test.log` because the `regtest` step runs it), `regtest` (required:
  without `MR_BITCOIN_BIN` the step FAILS, a skipped row is not a pass; it runs
  `scripts/regtest-spend/run.sh "$MR_BITCOIN_BIN"` and greps a PASS line of the
  row), and under `TOOLKIT_REPO` the manual lint and the manual residue grep of
  section 7 (the grep excludes lines holding "unknown block key", the one allowed
  quote of `fixed`; "override:" is not grepped). Without `TOOLKIT_REPO` those two
  print SKIP. The toolkit's own `doc-flag-lint.test.sh` mutation self-test is that
  PR's CI, not this gate.
- Dropped from the gift gate: the gift-only checks (the per-preset rows and the
  gift residue words); nothing is dropped from full CI.

## 6. Deferred minors: which the build applies

Decision (author, no product point involved: every applied edit has an exact fix
text in its review report, and none changes what a holder sees). The build applies
ten edits in P3, the docs commit, from the three FOLLOWUPS entries
`fixed-excision-spec-r1-minors`, `-r2-minors` and `-r3-minors`. Each is a coverage
row of kind `minor` (section 8) checked by `python3 scripts/plan-fixed-excision-check.py
minors post`, which counts regex matches in the named file (multiline, a space in
the pattern matches any whitespace run, so a re-wrap does not matter). In gate mode
`plan` the same table runs as `minors pre` and requires every count to be at its
unapplied value, so each check is seen to fail on the unmodified head (RED) before
P3 turns it GREEN. In gate mode `implementation` it runs as `minors post`, except that
`MINORS_PHASE=pre` (the P2 head, before P3) runs `minors pre` there, because P2
applies none of them. The `red` mode does not run it (P1 edits no document).

Applied (id, file, edit, the count the check wants after P3):

| id | file | edit | post-P3 count |
|---|---|---|---|
| r1-M1 | `design/TRACE_mr_v0_1.md` | delete the blank line between the W14S2API and W14S2PLAN count rows (L7914) | a blank line before the W14S2PLAN row: 0 |
| r1-M2 | `design/SPEC_refugium_mr1.md` | Build impact 9: "over `crates/*/tests`" becomes "over `crates/mr-cli/tests crates/mr-codec/tests`" | new text 1, old text 0 |
| r1-M4 | `crates/mr-codec/src/api.rs` (L109 doc) and the spec's Build impact 6 | doc reads "including the creator-cannot-spend refusal" (a comment only; the old text "including an unacknowledged creator-cannot-spend refusal" wraps over L108-109); Build impact 6 gains the clause "`crates/mr-codec/src/api.rs@5ed5b66f:L109` (a doc comment) reads \"including the creator-cannot-spend refusal\";", placed after "`CreatorVerdict::Never` docs of `SPEC_mr_codec_api.md`;" and before "`scripts/api-stub/lib_stub.rs@5ed5b66f:L434-435`" | `api.rs` new 1, old 0; spec new 1 |
| r1-M5 | `design/WORDING_REVIEW.md` | append " **Retired (E67, FIXED excision).**" to L2243, 2244, 2251, 2260, 2261, 2292, 2308, 2309 | marker count 3 (already marked: L2266, 2271, 2311) then 11 |
| r1-M6 | `design/FOLLOWUPS.md` | at L6507 replace the "(ungraded; ...)" clause with "(graded Minor by spec PR 142 review r1: every printed command on a K >= 2 card carries `--shape k`, and a shapeless `mr current` labels each line `shape 0:`)"; drop L6509's ", except the ETERNAL rollover concern, ..." clause | old clause 0, new 1, dropped clause 0 |
| r1-N1 | `design/SPEC_refugium_mr1.md` | L16124: "`create`, `upgrade` and `request` take no `--accept-creator-cannot-spend`" becomes "`create` and `upgrade` take no `--accept-creator-cannot-spend` and the typed request has no `accept_creator_cannot_spend` field" | new 1, old 0 |
| r2-M1 | `design/TRACE_mr_v0_1.md` | `w14s2_wloud_flag_unneeded`: X cell gains "(the flag between X's last `--role` value and `--heir-card`)", RG1 cell gains "(`rg1_run`'s argv: the flag right after the roles, the network and tip flags after it)" | each 1 |
| r2-M2 | `design/SPEC_ERRATA_mr_v0_1.md` | E67: append "(items 1 to 9; item 10 is Build impact 14's)" to "Each item's number is §15's item of the same number" | 1 |
| r3-M1 | `design/SPEC_w14_stage2_plan_analysis.md` and `design/w14s2-plan-coverage.tsv` (row C074's quote) | the sentence becomes "NoHeldSeatOrRegrowPath has no returned view to compare: W-LOUD refuses the run (mr spec §15)." in both | old 0 and new 1 in each file |
| r3-N1 | `design/SPEC_mr_codec_api.md` (L553-554) | "...final-success gate; the W-LOUD refusal, which no consent overrides (mr spec §15), is the codec's and stays out of the GUI's consent." | 1 |

The r1-N1 edit is the L16124 sentence only. §15 item 4 (L36649) already reads "from
`create`, `upgrade` and the request" and has no "`request` take no" phrase to
change, so nothing is applied there (recorded in section 9). The r3-M1 and r3-N1
edits touch spec and coverage files other rows quote, so P3's full `implementation`
gate (which runs `trace-quote-check.py`, `trace-runs-check.py` and the
`w14s2-plan-live` chain with `inventory.py --require-legs`) is their proof that no
quote moved; the review reports record the same three commands at rc 0 on scratch
copies.

Recorded only, not applied (each fails closed or is wording of a spec the build
does not print; the entries keep their text):

- r1-N2, the parser's tip "a similar argument exists: '--accept-anchor'" for the
  retired flag: conformant with §7 and still exit 2; the build's
  flag rows (section 2, `w14s2_create_flag_accept_creator_cannot_spend` and its
  siblings) pin exit 2 and the stderr `unexpected argument` line only.
- r1-N3, `upgrade`'s remedies naming `--root` and `--root-letters`: settled wording.
- r1-N4, Build impact 3's line list omits the 127/131 hunks: its `git diff --quiet
  d04e90c9 --` postcondition (step 4 of section 5) covers them.
- r2-N1 (an overlong line in Build impact 8) and r2-N2 (Build impact 14 names no
  run command): formatting; the run command is printed in section 2 and the gate.
- r3-N2, Build impact 7's "matching" without what must match: the build keeps the
  schema count at 44 (step 8 of section 5: the `w14s2-plan-live` log holds
  `"schema": 44`, grepped by the gate's `schema-count` step).

The r3 report's ungraded design concern (W-LOUD's refusal names no remedy for a
creator left off every seat by mistake) is not a minor of this build and not a
STOP: §15 item 3 fixes the refusal's text as ruled, and a remedy line would be a
new holder-facing text. It is filed in the report's counts as a Note, and left to
a later spec PR.

After the ten edits P3 sets the three minors entries' Status to `closed (P3 docs
commit, applied as plan section 6 says)`, as the gift plan did for its minors.

## 7. Landing, toolkit manual lockstep and `toolkit-manual.rev`

P4 (Build impact 12) is a separate repository's PR and a pin move; the order below
is binding and is the reason the build PR is offered for merge last.

Toolkit manual PR (mnemonic-toolkit, its own git worktree off `origin/master`, never
the stale checkout; base `12e013bc` when this plan was written, re-read `origin/master`
when P4 starts and take the lines from the chapter as it is then):
1. Edit `docs/manual/src/40-cli-reference/45-mr.md` at the spec's Build impact 12 line
   list (`:L31`, `:L2250-2258`, `:L2286-2292`, `:L2304-2307`, `:L2338-2347`,
   `:L2536-2548`, `:L2617-2621`, `:L2637-2643`, `:L2737-2739`, `:L2871`, `:L2920`,
   `:L3093`, `:L3143`, `:L3604`, `:L3617-3621`, `:L3631-3634`, `:L3658-3680`,
   `:L3699`, `:L3710-3711`, `:L3727`, `:L3755-3758`, `:L3760-3779`, `:L4258-4276`,
   `:L4386-4387`, `:L4571` and `:L6722`), each rewritten to the text that the spec's
   §15 and the built `mr` print. Take each new text from the built binary's output (a
   real signet kit or `mr --help`) and compare it to §15, never from memory. A line
   changes when it quotes a text this build changes or describes FIXED, the `fixed`
   shapes line, the retired flag, W-LOUD's why or override, a bare-creator remedy or
   the migrate item; an ordinary English "fixed" (for example L495, L854, L2619) stays.
2. Find the lines the list misses by grepping the chapter at the start of P4: the
   chapter at `12e013bc` has 25 lines with `\bFIXED\b`, 7 with
   `accept-creator-cannot-spend` (L2920, L3143, L3658, L3665, L3672, L3677, L4571),
   20 with the lowercase word `fixed` (49 in any case), 19 with `ETERNAL`; these are
   the old chapter's counts. After the edit: `\bFIXED\b` 0 lines; `accept-creator-cannot-spend` 0 lines;
   the backticked shapes key `` `fixed` `` 0 lines; "is fixed:" 0 lines; "override:"
   0 lines of the W-LOUD refusal. If a spec text requires one of these to stay (the
   `unknown block key` refusal of `fixed` is one: it quotes the key), the implementer
   keeps exactly that quote and lists it in the PR description; any other leftover is
   a defect, not a decision.
3. Run what CI runs, from `docs/manual` and the toolkit root, to a file and grep it:
   `make audit` with the pinned `mnemonic`, `md`, `ms` and `mk` binaries as
   `manual.yml` installs them, then `bash ci/doc-flag-lint.test.sh` (the mutation
   test of the flag lint, which needs those binaries too). If a pinned binary is not
   installed on this machine, build it as `manual.yml` does into
   `/scratch/cache`, not `/tmp`; a step that cannot run is named in the PR
   description, and the toolkit PR's own CI is then its run.
4. Lint the new chapter against the built `mr` as the `manual-mr` job does: build
   `mr` at the P3 head (`cargo build --locked --bin mr`), copy the toolkit's
   `docs/manual/tests` to a scratch directory, cut `cli-subcommands.list` to its `mr`
   lines, and run `bash docs/manual/tests/lint.sh` with `MR_BIN` set to that binary
   and `MNEMONIC_BIN`, `MD_BIN`, `MS_BIN`, `MK_BIN` set to `true`. The log must not
   contain `MR_BIN unset`, and the lint exits 0. This is the check that the chapter
   matches the new `mr --help` before anything merges.

Why the pin moves last. `manual-mr` lints the chapter at the commit in
`ci/toolkit-manual.rev` against the `mr` built from this tree, and refuses a pin not
on toolkit master's first-parent history. At the build head the pinned (old) chapter
still has L2920's flag-table row for `--accept-creator-cannot-spend`, which the new
`mr --help` does not define, so `manual-mr` is RED on the build PR until the pin
moves, and it cannot move until the toolkit PR is on toolkit master. That red is
expected and is the only CI job allowed red during P2 and P3; every other job is
green at each head.

Landing, in this order (the merges are the coordinator's, by the merge-authority
rule; this plan fixes only the order):
1. The build PR holds P1 to P3, green except `manual-mr` as above; its whole-diff
   review (classes A and B: `mr-cli/src`, `kits.rs`, plan analysis) is on that head.
2. The toolkit manual PR passes its own CI and a class A (manual) review, then merges
   to toolkit master.
3. A fourth build commit sets `ci/toolkit-manual.rev` to that merge commit (a full
   40-hex sha on toolkit master's first-parent line; a later master commit is also
   allowed by the job) and sets FOLLOWUPS `fixed-excision-build-impact` item 12
   closed. It edits no `.github/` file and no Rust.
4. `manual-mr` and every other job are green on the final head. Only now is the build
   PR offered for merge: no commit is added after the offer.
5. Spec PR 142, this plan PR and the build PR land together: the plan PR's base is
   `spec/fixed-excision` and the build PR's base is `plan/fixed-excision`, so the
   merge order is the spec PR into master first (it cannot be green alone: section 1,
   Stacking), then the plan PR, then the build PR, each retargeted to master as the
   one below it merges. `mr --version` prints the built commit, and README "Install /
   update" has the reinstall line to run after the build PR merges.

Build impact 11 (run as printed): the `#[ignore]`d row `m14_regtest_migration_per_member`
runs with `scripts/regtest-spend/run.sh /usr/local/bin` (the script sets
`MR_BITCOIN_BIN` and `MR_REQUIRE_BITCOIND=1` and passes `--run-ignored all`); it must
pass and be counted in the GREEN commit's message. The gate's `red` and
`implementation` modes run the same row by name with `--run-ignored all` and the
count printed in section 2.

## 8. Coverage map

The machine-checked map is `design/PLAN_fixed_excision-coverage.tsv` (columns
`source quote section kind rows`; 173 rows: 155 SPEC, 14 FOLLOWUPS, 4 TRACE). The
gate's `coverage` check fails when a quote is no longer in its source, when a row
named in the map is not in the plan inventory or the kind rosters, or when a
spec sentence group has no row. This section is the same map by spec sentence.

| spec sentence | what the build does | rows or gate check |
|---|---|---|
| section 15 item 1 (help and checklist texts) | P2 step 1, 6 | `fi_final_checklist_migrate_on_spend_any_shape`, `fi_help_prints_the_thirteen_procedures_word_for_word`, `m11_member_migrate_on_spend_text`, `w14s2_help_lines`; `residue-src` |
| item 2 (no `fixed` shapes key) | step 3 | `w14s2_shapes_fixed`, `fi_shapes_file_template_or_preset_blocks`; `residue-src` |
| item 3 (W-LOUD refuses) | step 5 | `w14s2_wloud_refused`, `w14s2_wloud_upgrade`, `w14s2_wloud_wregrow_mixed_order`, `w14s2_wregrow_addendum`; `plant` |
| item 4 (the flag is gone) | step 1 | `w14s2_create_flag_accept_creator_cannot_spend`, `w14s2_upgrade_flag_accept_creator_cannot_spend`, `w14s2_wloud_flag`, `w14s2_wloud_flag_two_refuges`, `w14s2_wloud_flag_unneeded`; `residue-src` |
| item 5 (bare-creator remedy) | step 6 | `m10a_kit_no_creator_refused`, `w14s2_role_no_creator_text`, `m13a_create_role_mandatory`, `m10a_kit_creator_letters_mandatory`, `w14s2_wloud_upgrade` |
| item 6 (role grammar) | step 6 | `w14s2_role_creator_other_token`, `w14s2_role_trailing_colons`, `m10a_kit_role_grammar` |
| item 7 (typed API) | step 7 | `w14s2_typed_creator_verdict`, `w14s2_typed_failure_kind`, `w14s2_typed_kitview_refuges`, `w14s2_typed_matches_print`, `w14s2_typed_shapes_errors`; `api-stub`, `w14s2-plan-live` |
| item 8 (void text) | spec only, no build row | `trace-quote` |
| item 9 (wire untouched, revert) | P1 reverts tests and snapshots; step 4 reverts `handout.rs` | `wire-untouched`, `allowlists`, `revert-check` |
| Tests that change: Deleted (15) | P1 deletes the rows; step 9 deletes the gate scripts | `count-delete` (0 after P1), `fixed-grep` |
| Text reverted (29), Reverted with them (6) | P1 | kinds `red` and `control`; `count-red`, `count-control` |
| Rewritten (23), Re-fixtured (39) | P1 (data, helpers), P2 (compile-forced edits) | kinds `red`, `fixture`, `refix`; `count-fixture`, `count-refix` |
| Remedy text, 12 sites | P1 edits the expected remedy; step 6 prints it | the 12 rows named in the map |
| Fixtures and helpers; Snapshots and vectors | P1 | `m11_golden_member`, `m11_golden_pinned_constants`; `revert-check` |
| TRACE paragraph | P1 writes the rows, P2 closes the FOLLOWUPS line | `trace-quote`, `allowlists`, `count-red`, `count-refix` |
| Build impact 1 | step 1 | as item 4 |
| Build impact 2 | step 3 | as item 2 |
| Build impact 3 | step 4 | `revert-check` over four paths |
| Build impact 4 | step 5 | as item 3 |
| Build impact 5 | step 6 | as item 5 |
| Build impact 6 | step 7 | as item 7 |
| Build impact 7 | step 8 | `w14s2-plan-live` |
| Build impact 8 | step 9 | `fixed-grep`, `residue` |
| Build impact 9 | P1 and step 4 | `revert-check`, minor r1-M2 |
| Build impact 10 | steps 10 and 11 | `plant`, `count-*`, `plan-count` |
| Build impact 11 | step 12 | `regtest` |
| Build impact 12 | P4 (section 7) | `manual-lint`, `manual-residue` |
| Build impact 13 | step 13 | `trace-quote`, `allowlists` |
| Build impact 14 | step 2 (`one_value_flag_before`) | the five flag rows of section 2 (`w14s2_wloud_flag` and its kin); R8-18's rows unchanged |
| the ten FOLLOWUPS minors | P3 (section 6) | `minors-pre` (P0, P2), `minors-post` (P3) |

## 9. Observations

Findings of the plan author, none a STOP (every product point was already decided
in section 15). Each is also in the author report.

Spec and baseline facts:

- The 42 TRACE rows already on the spec head are the RED rows; the plan writes none.
  `w14s2_typed_kitview_refuges` keeps an unchanged TRACE row, and
  `w14s2_wregrow_addendum` is a red row, not a control.
- The spec's labels "29" and "6" (Text reverted, Reverted with them) are partly
  wrong against the measurement (Minor): of the 35 rows, 27 fail on old production
  and 8 pass; two of the "6 pass before and after" (`jf6_s50r1_i1_*`) fail and four
  of the "29" (`jf15_*`) pass.
  The plan follows the measured rosters: delete 15, red 49, control 8, fixture 15,
  refix 34 (121 distinct names; 110 plan-inventory rows now, 95 after the build).
- Five rows the spec lists as re-fixtured are red by measurement (the plan moves
  them from refix to red). `w14s2_plan_comparison_basis` is a fixture whose edit is
  compile-forced and therefore waits for P2.
- Two red rows the spec does not name, `m11_golden_member` and
  `m11_golden_pinned_constants`, go red only through the snapshots returning to
  `d04e90c9`; the plan lists them as red rows.
- The pathspec `crates/*/tests` of Build impact 9 does not match the repo layout
  (Minor r1-M2). The "six flag rows" of Build impact 14 are five.
- Section 15 item 4 already lacks "`request` take no", so only `SPEC` L16124 is
  edited for r1-N1.
- Build impact 14 is a real production edit that no item 1-9 names.

The revert target (Build impact 9):

- The reverse diffs of PR 131 and PR 127 do not apply cleanly at `5ed5b66f`.
  `d04e90c9` is a docs commit on the RED baseline `0bd7bff2`: its tests are ahead of
  its src and its src still holds FIXED, so "are `d04e90c9`'s" and "word for word"
  hold only for the four files of Build impact 3. Later commits `2d4e91dc` and
  `081d0a2c` leave FIXED text elsewhere. Recorded as a Minor; the gate's
  `revert-check` is limited to the four paths.
- The `handout.rs` of Build impact 3 is `crates/mr-codec/src/handout.rs`, not under
  `mr-cli` (a path Minor in the spec text; the plan uses the real path).

The plant (Build impact 10):

- Applied to the old fixtures, 38 of the 39 re-fixtured rows fail and
  `w14s2_wloud_flag_unneeded` passes. Build impact 10 names `kits.rs` L2439 and
  L2451, but only L2439 holds the text; the gate matches the one source line by
  text and demands exactly one match. The plant runs only in `red` mode, in a scratch worktree.

Compile-forced edits and the build's surface:

- `advice_runs/mod.rs` (L94, L96) names `w14s2_fixed_advice::MIGRATE`, `api.rs` L139
  and L358 and `fj1_common/mod.rs` L427 (`pub const C2`) name removed items: these
  are compile-forced edits and wait for P2. The six `w14s2-fixed` gate scripts are deleted by the build (step 9).
- The `manual-mr` pin ordering is as in section 7: the toolkit PR lands first, then
  the pin move.
- The remedy-site rows (12) were classified by reading, as were the refix, fixture
  and remedy rows the gate cannot yet run.

Decisions taken in the plan (each stays inside the spec):

- Residue rules (section 5 step 13): the uppercase allowances are three test
  files with counts 2, 1, 1; the retired flag is zero in `src`; lowercase forms
  are zero in nine `src` files; the deleted gate-script name is found nowhere
  outside `design` and the gift gate script. The checker builds that name from two
  halves so the gate, checker and self-test hold no copy of it.
- The manual residue (section 7) greps `45-mr.md` for the uppercase word and the
  retired flag, and for `` `fixed` `` and "is fixed:" except lines holding "unknown
  block key". "override:" is not grepped (section 10).
- r1-M4 (the `api.rs` L109 doc) is placed in P3 with the other minors, not P2.
- r1-M5's pre-count was measured as 3 (not 0) and the row says "3 ... then 11".
- Internal fixes made while authoring: the plant belongs to `red` mode only; the
  `MINORS_PHASE` variable (section 6) lets the P2 head run `minors pre`.
- The regtest row is required in `implementation` mode (FAIL when `MR_BITCOIN_BIN`
  is unset) and is skipped, and listed in section 10, in `red` mode.
- A concern about the W-LOUD remedy text is left to a later spec PR (a Note, not a
  plan decision).
- A self-test finding: a quote check must be per file, because a FOLLOWUPS quote
  names text that P3 removes from that same file.

Gate demonstration:

- `gate plan` passes on this head (`out/gate-plan-3.txt`). Run with `PLAN_ROWS=95`
  it goes RED on the unmodified spec head with the line
  `plan-count: 110 rows, expected 95` and `GATE plan: FAIL`. The `red` and
  `implementation` modes need the build and were syntax-checked (`bash -n`) and
  exercised through the checker's self-test only.

## 10. Not covered

The gate's closing "Not covered:" line, in full: assertion, advice and fixture
correctness; failure causes (a RED row failing for the reported reason is the
reviewer's check); mutants (no mutation run, by the brief); the word "override:" in
the manual; the manual PDF; the toolkit's full CI and its `ci/doc-flag-lint.test.sh`
mutation self-test (that PR's own CI); `gate-w14s2-plan.sh` (not run, E64); the m14
regtest row in `red` mode when `MR_BITCOIN_BIN` is unset; Windows and macOS CI; and
independent review.
