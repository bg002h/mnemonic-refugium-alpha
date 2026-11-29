**⚠ r1: 0C/3I/6M/4N**

# Review r1: spec PR 142 "excise FIXED; W-LOUD refuses with no override"

Reviewer: round 1, Opus. Worktree /scratch/code/shibboleth/mr-fixed-excision-r1,
branch review/fixed-excision-r1, head 4ccaadaa, base 5ed5b66f.
Fold commits: 3fffb02c..c65fea26 (author report spec-fixed-excision-author.md).

## Findings (appended as found)

### I-1 [fold, 709ea027 + a19cca1f] §15 item 7 promises plan-inventory checks that cannot pass: `w14s2-plan-coverage.tsv` and `w14s2-plan-legs.json` are not in Build impact

- **Where:** `design/SPEC_refugium_mr1.md:36876-36895` (§15 Build impact 7), `:36930-36946` (item 10). The text that drifted is in `design/SPEC_w14_stage2_plan_analysis.md` (diff hunks @@-131, -360, -379, -437, -445, -470, -492, -522).
- **What fails:** `scripts/w14s2-plan/inventory.py` `coverage()` requires every paragraph of the plan-analysis spec to equal its row in `design/w14s2-plan-coverage.tsv`. `legs()` requires the spec's `w14s2_plan_comparison_basis` Rule to equal `base_rule` in `design/w14s2-plan-legs.json`. PR 142 rewrites 8 of those paragraphs and that Rule, but edits neither file. Measured:
  - At base 5ed5b66f, `python3 -I scripts/w14s2-plan/inventory.py --require-legs` exits 0 (`"paragraphs": 104, … "preserved_tests": 110`), and `test_inventory.py` passes 20 tests.
  - At head 4ccaadaa (no code change), `inventory.py` and `inventory.py --require-legs` both exit 1 with "FAIL: coverage missing/stale/duplicated/reordered". `test_inventory.py` gives "FAILED (errors=3)": `test_legs_control_and_red_transition`, `test_static_control` and `test_transition_with_both_live_states`.
  - The drifted coverage rows are C025, C057, C058, C068, C070, C077, C079 and C097. Once those are fixed, `legs()` still fails with "base Rule differs from spec: w14s2_plan_comparison_basis".
- **Why it blocks:** Item 7 says "after item 10's inventory edit the live checks of `scripts/gate-w14s2-plan.sh` pass … `inventory.py --require-legs`, `test_inventory.py` …". But item 10's edit only touches `w14s2-plan-existing-tests.json`, `inventory.py:L242` and the 110 → 95 counts. A Sonnet build that follows §15 alone gets a red plan gate. It must then decide for itself whether to rewrite the coverage quotes, re-assign their targets, or change the legs matrix. That is an undecided build point in an artifact whose gate has to come out green, so it is Important.
- **Fix (run in a scratch worktree at 4ccaadaa).** Copy each of the 8 rows' new paragraph text verbatim from `paragraphs()` into `quote`, leaving targets unchanged. Set `base_rule` to the spec row's new text. Result: `design/w14s2-plan-coverage.tsv | 16 ++++++++--------`, `design/w14s2-plan-legs.json | 2 +-`. Then `inventory.py --require-legs` exits 0 (`"paragraphs": 104, "plan_legs": 7, "preserved_tests": 110, "schema": 44, "tests": 22`) and `test_inventory.py` passes. Either:
  - (a) make that edit in PR 142 itself, as was done for TRACE (preferred: the files mirror spec text this PR changes), or
  - (b) add to §15 Build impact 7: "`design/w14s2-plan-coverage.tsv` rows C025, C057, C058, C068, C070, C077, C079 and C097 take this PR's paragraph text verbatim as `scripts/w14s2-plan/inventory.py`'s `paragraphs()` reads it, targets unchanged, and `design/w14s2-plan-legs.json`'s `w14s2_plan_comparison_basis` `base_rule` takes the spec row's Rule; `python3 -I scripts/w14s2-plan/inventory.py --require-legs` then exits 0 before item 10's edit (110) and after it (95)". Also add one FOLLOWUPS `owed-to-build` line.

### I-2 [fold, a19cca1f] Build impact 8 and 9 delete the runs that *Tests that change* and item 9 say are kept; followed literally, `trace-runs-check` goes red

- **Where:** `design/SPEC_refugium_mr1.md:36915-36918` (item 8: "`crates/mr-cli/tests/advice_runs/mod.rs`'s PR 127 and 131 additions (`OLD_ROLLOVER_ITEM`, `expected_rollover_line`, `expected_rollover_text`, `printed_current`, `printed_members`) with their callers' uses"), `:36925-36929` (item 9: "reverse-apply `git diff c51d1898^1 c51d1898` and then `git diff 5b9a17bb^1 5b9a17bb` over `crates/*/tests` … the 29 pass, each still running every command PRs 127 and 131 added to it"), and `:36693-36696` (*Tests that change*: "keep every run they gained").
- **What fails:** `printed_current` and `printed_members` are the helpers that run the printed commands. The module doc reads "Execute legacy tests' own printed advice". PR 127 (5b9a17bb) added every call to them in the historical tests:
  - `git diff 5b9a17bb^1 5b9a17bb -- crates/*/tests` adds 17 `printed_members`/`printed_current` call lines.
  - So both item 8 ("with their callers' uses") and item 9's reverse diff remove exactly the runs that item 9's postcondition and the *Tests that change* bullet say stay.
  - Measured in a scratch worktree at 4ccaadaa: deleting those call statements makes `python3 -I scripts/trace-runs-check.py` exit 1 with "626 misses: 10 new". The 10 are `m11_member_print_migration_deadline`, `m11_member_migrate_on_spend_text`, the four `jf15_member_forspend_*` rows, `jf3_nit_epochless_card_prints_no_epoch_lines`, `jf4_22_deadline_refusal_names_mr_current`, `jf6_r6_11_receivable_slot_keeps_the_current_line` and `fj3_member_renumbered_shape_paths`. This is the architect's M4.
  - Item 8 also requires `git diff --quiet 5ed5b66f -- scripts/trace-runs-allowlist.txt …`, so the misses cannot be allowlisted. The builder has to choose between the deletion list and the postcondition.
- **Fix (checked).**
  - The bodies of the two run helpers (`advice_runs/mod.rs@5ed5b66f:L1-87`) name nothing in `w14s2_fixed_advice`. Only `expected_rollover_line` (L94, L96) does. So keeping them leaves no dangling reference.
  - With the calls kept, as at head, the runs check reports "0 new".
  - Item 8, replace the parenthesis with: "(`OLD_ROLLOVER_ITEM`, `expected_rollover_line` and `expected_rollover_text`, with their callers' uses; `printed_current` and `printed_members` and every call to them stay)".
  - Item 9, after "leaving out the deleted files and the parts items 6, 7 and 8 name" add: ", and keeping `crates/mr-cli/tests/advice_runs/mod.rs` (item 8 edits it in place), `all.rs`'s `mod advice_runs;` line and every line the reverse diff would remove that calls `advice_runs::printed_current` or `advice_runs::printed_members` or binds or reads their result". (5b9a17bb *adds* `advice_runs/mod.rs` and `mod advice_runs;`, so its reverse deletes both; checked: reverse-applying c51d1898 then 5b9a17bb per file at 4ccaadaa, every file applies except `w14s2_fixed_advice.rs`, `api_parity.rs` and `mr-codec/tests/api.rs`, whose hunks are the deleted tests, so item 9 is otherwise runnable as printed.)
  - Add to item 9's postcondition: "`python3 -I scripts/trace-runs-check.py` reports 0 new".


### I-3 [pre-existing parser hint, reached by 3fffb02c + ed861a6e] The retired flag, in the place holders put it, prints "`--role` takes one value: repeat the flag for each"; the five new flag rows expect the bare parser line

Where: spec `design/SPEC_refugium_mr1.md:16123-16127` (W-LOUD: "refused by
the argument parser as any unknown flag is, exit 2, "unexpected argument
at position <p> (not echoed)""), §15 item 4 (L36648-36654) and Build
impact 1 (L36827-36836, "exits 2 with §7 *The argument parser's errors*'
text"); TRACE `design/TRACE_mr_v0_1.md:7751` (stderr "error: unexpected
argument at position <p> (not echoed)"), `:7752`, `:7759`, `:7760`,
`:7761`. Code: `crates/mr-cli/src/common.rs@5ed5b66f:L775-790`
(`one_value_flag_before`, R8-18's hint).

Failure (run, scratch build = §15 items 1-4 applied, own target dir):
every row's fixture puts the flag after a `--role` value (QSG, QMS, X and
RG1 append `extra` after the roles; U1's `upgrade` "plus" the flag after
its roles), and `one_value_flag_before` checks only the two arguments
before the unexpected one, not whether the unexpected one is itself a
flag. So each prints:

    error: unexpected argument at position 24 (not echoed): `--role` takes one value: repeat the flag for each (`--role VALUE_1 --role VALUE_2`)
      tip: a similar argument exists: '--accept-anchor'

(QSG + flag: position 24; QMS: 24; X: 26; RG1: 21; U1 roles + flag: 22;
the flag right after `create`: "position 2 (not echoed)" alone). The
unmodified head binary (4ccaadaa) prints the same clause for
`--role dana=cosigner:A --bogus`, so the misfire predates PR 142; PR 142
makes the retired flag the unknown flag holders will type most, at the
end of the command where the old "override: --accept-creator-cannot-spend"
line put it. The holder is told the `--role` usage is wrong when it is
right (exit 2, no card: fails closed, but on the common path, so the
likelihood test's condition 3 fails). For the build, the rows are
ambiguous: an exact-line test (as `w14s2_wloud_flag` reads, "the
parser's ... line") goes RED on §15 alone and needs an unlisted
common.rs change or a moved fixture; a substring test (`holds`) passes
and pins the misleading clause. Either way the implementer must choose.

Fix wording (Build impact 1, append; run in scratch, see below):
"`crates/mr-cli/src/common.rs@5ed5b66f:L779`: `one_value_flag_before`
names no flag when the unexpected argument itself begins with `-` (an
unknown flag, not an extra value), so an unknown flag after a one-value
flag's value prints §7's "unexpected argument at position <p> (not
echoed)" with no "takes one value" clause; R8-18's rows are unchanged."
And in TRACE `:7751` (and by reference `:7752`, `:7759`-`:7761`): "stderr's
first line exactly \"error: unexpected argument at position 24 (not
echoed)\" (QSG's command, the flag after `--role dana=cosigner:A`; <p>
counts `mr` as 0)". Verified: with `if args.get(n)?.starts_with('-') ||`
added to the L779 test, QSG, QMS, X, RG1 and U1 (roles, then the flag)
print exactly "error: unexpected argument at position <p> (not echoed)",
<p> 24, 24, 26, 21 and 22, and
`jf8_d_r8_18_bundle_account_given_several_values_names_the_flag`,
`jf8_d_r8_18_seat_check_given_several_values_names_the_flag` and the
other `one_value` rows pass (the one failure, `fj3_flag_card_one_value`,
is a §15 *Tests that change* row whose fixture passes the removed flag).

## Minors (one line each)

- **M-1 [fold, ed861a6e]** `design/TRACE_mr_v0_1.md:7914`: the W14S2FIX count row became a blank line inside the counts table, splitting it in two (W14S2PLAN and Total render as a second table); delete the blank line. No script parses the table; the totals check out (3736; P 1462, W 151, O 988, A 512).
- **M-2 [fold, a19cca1f]** §15 Build impact 9 (`SPEC_refugium_mr1.md:36925-36929`) says "over `crates/*/tests`": typed as a quoted git pathspec, `git diff --stat c51d1898^1 c51d1898 -- 'crates/*/tests'` prints nothing (measured), so the reverse diff silently reverts nothing; write "over `crates/mr-cli/tests crates/mr-codec/tests`" (measured: 10 files, as the unquoted glob). Fails closed (the 29 tests stay red).
- **M-3 [fold, a19cca1f]** Two `fixed` field reads are in no Build impact list: `crates/mr-cli/tests/api_parity.rs:155` (`fixed: PlanInput::Declared(false),` in `plan_analysis_cli_parity`) and `crates/mr-codec/tests/api.rs:767` (`refuge.fixed` in `typed_semantic_strings`); add both to item 6's or item 10's list. The compiler catches them (fails closed).
- **M-4 [fold, 709ea027]** `crates/mr-codec/src/api.rs:109` doc "including an unacknowledged creator-cannot-spend refusal" is not in Build impact 6; add it with the text "including the creator-cannot-spend refusal".
- **M-5 [fold, be8622df] (author gap 1)** `design/WORDING_REVIEW.md:2243,2244,2251,2260,2261,2292,2308,2309`: W14S2-W4, W5, W12, W21, W22, W53, GX-W1 and GX-W2 are superseded by FX-W1 to FX-W6 or "print no more", but are not marked; the E63 precedent marks a replaced line (W14S2-W20 and W51, `:2259`, `:2290`, "**Retired (E63, gift excision).**"). Append " **Retired (E67, FIXED excision).**" to each of the 8 lines. No script reads WORDING_REVIEW, so nothing builds from the stale lines.
- **M-6 [pre-existing; owner PR 142] (author gap 2)** `design/FOLLOWUPS.md:6507,6509`, the ETERNAL rollover concern. PR 142 is its owner: §15 item 3 rewrites the ETERNAL rollover advice (the spec diff removes "ETERNAL may use the current epoch" and restores 8b41e843's migrate-on-spend text), and the entry is "to be graded before" that PR; PR 142 leaves it ungraded. Graded here Minor, not a hidden Important: every printed `mr current`, `mr address` and `member` line on a K >= 2 card carries `--shape k` (`handout.rs` `current_command`; `member.rs` `printed_shape`; measured on a two-shape card: "choose your receiving epoch with `mr current MR1_CARD --shape 1 …`", "check its first `mr address --shape 1`"); the restored texts print no shapeless command; a hand-typed shapeless `mr current` labels every line "shape 0:" (measured). Misdirection needs a hand-composed shapeless command and ignoring those labels on a K >= 2 card, and the funds stay in the same set. Fix: at L6507 replace "(ungraded; **may be a latent Important**, to be graded before the next spec PR that touches ETERNAL rollover or `mr current` advice)" with "(graded Minor by spec PR 142 review r1: every printed command on a K >= 2 card carries `--shape k`, and a shapeless `mr current` labels each line `shape 0:`)", and drop L6509's ", except the ETERNAL rollover concern, …" clause.

## Nits (one line each)

- **N-1 [fold, 3fffb02c]** `SPEC_refugium_mr1.md:16124` and §15 item 4: "`create`, `upgrade` and `request` take no `--accept-creator-cannot-spend`": `request` is the typed API's request, which has a field, not a flag; say "and the typed request has no `accept_creator_cannot_spend` field".
- **N-2 [pre-existing]** The parser's tip for the retired flag is "a similar argument exists: '--accept-anchor'" (clap's own, conformant with §7's "a tip naming only a subcommand, flag or possible value"); followed on QSG it gives W-LOUD's refusal, exit 1 (measured), so it fails closed.
- **N-3 [fold, 2cda857d; settled wording]** On `upgrade`, the three remedies' second half names `--root` and `--root-letters`, which `upgrade` does not take (`mr upgrade --root-letters B`: "unexpected argument '--root-letters' found"); the condition can never hold there, so the literal reading still leads to `creator:LETTERS`. Note only.
- **N-4 [fold, a19cca1f]** Build impact 3's line list for `handout.rs` omits the 127/131 hunks at 5ed5b66f L1090-1093 (`SweepTo::Current`'s doc), L1239 and L1249 (the `{}{}` / `dest, join` format); its `git diff --quiet d04e90c9 -- …` postcondition covers them, and only PRs 127 and 131 touched the four files since d04e90c9 (checked), so it is achievable.

## Author gaps, graded

1. WORDING_REVIEW extra retirements: yes, all eight retire (M-5).
2. FOLLOWUPS L6507/6509: PR 142 is the owner; graded Minor, not a hidden Important (M-6).
3. L6256 M-1 ("every refusal names its override flag"): no new exception. W-LOUD is a §5c rule; §6 (L25211-26675) holds no W-LOUD refusal (its one mention, L26289, is a kit-text cross-reference), and PR 142 removed the old "§6's form" reference. Not C or I; it stays `deferred-minor`.
- OQ1 is the coordinator's (not graded here).

## Checks that passed

- 2cda857d's 8(c) fix: the corrected remedy wording is at all three spec sites.
- Scratch build of Build impact 1-5 (own target dir): QMS without `fixed` exits 1 with W-LOUD's main line and FX-W1's why and no override line; QMS with its `fixed` line exits 1 with FX-W5's text ("line 7 (block 1)"); X and U1 print FX-W2, FX-W3 and FX-W4 exactly; RG1 (`--root -`, bare creator) exits 0 with W-REGROW; RG1A (`--root-letters B`, bare creator) exits 0 with W-REGROW and set id dabd5dd85ea03513, as TRACE's fixture says; RG1A without `--root-letters` exits 1 with W-LOUD; U1's `upgrade` with a bare creator exits 1 with W-LOUD.
- The 9 restored TRACE rows equal both 8b41e843 and pre-PR-127 master (5b9a17bb^1); no PR after 127 and 131 changed them.
- Build impact 9's reverse diffs apply file by file at 4ccaadaa, except `w14s2_fixed_advice.rs`, `api_parity.rs` and `mr-codec/tests/api.rs`, whose hunks are the deleted tests.
- `scripts/trace-runs-rows.txt`'s 14 removed lines are exactly the 14 deleted rows.
- The `fixed-excision-build-impact` entry has one `owed-to-build` line for each of the 13 Build impact items.
- Build impact items 1-7 cite every production `accept.creator` and `fixed` site that `git grep` finds at base, including `app/request.rs:152`, `refuges.rs:708` and `kits.rs:2455`.
- Every FIXED and flag hit in the toolkit manual's `45-mr.md@12e013bc` (equal to origin/master) lies in item 12's ranges.
- `REMINT_CONSENT_FLAGS` goes from 19 to 18 entries; item 9's commit order is right (c51d1898 is PR 131, reversed first).
- `mr create --help` at head prints "fixed" only in the `--shapes` line, and `mr upgrade --help` prints none, so item 1's postcondition is achievable.

## Fold accounting

This is round 1, so there is no previous fix commit; every finding above is tagged with the PR 142 commit it comes from. Authors, from `coordinator/reports/agent-tally.md` L268 and L290 (the author report names no model):
- 3fffb02c..ad2ed7d7 (I-1 part, I-3 part, M-4, N-1): Opus, effort high.
- 2cda857d..4ccaadaa (I-1 part, I-2, I-3 part, M-1, M-2, M-3, M-5, N-4): Opus, effort xhigh (resumed).

0 C / 3 I / 6 M / 4 N
