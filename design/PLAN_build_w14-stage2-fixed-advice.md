# W-14 stage 2 FIXED advice build plan

Completed: MR127 merged5b9a17bb after toolkit121/c0a99dfb, exact-head CI,
mergecheck and both independent0C/0I reviews. Exact-merge mr is installed.
All owned debts are closed; `agent-reports/w14-stage2-fixed-completion/receipt.json`
records integration. The acceptance and ordered instructions below are the
historical plan, retained without changing its product or validation contract.

Accepted by independent whole-artifact round2 of066cffe8 (0C/0I/0M/0N),
report preserved verbatim in f0241a86. This acceptance covers the plan, not
the still-owed runtime correction. Accepted specification checkpoint:
`914b2db3d4bed3687a5920743fc3d84533a0ce0f`; runtime baseline:
`8bd88d90920cfcdea3447b6b8b6866dd3525c0b0`. The whole-artifact specification
review of233103f9 returned0C/0I/0M/0N and is preserved in0cb30a62. This plan
implements `SPEC_w14_stage2_fixed_advice.md` and its paired main normative
amendments. TRACE rows, their Rule cells and their plan legs are binding.
The frozen main-spec history and frozen W-14 design remain unchanged.

PR125 stays held under focused §10 and architect389b1ab2. This plan's PR will
also stay held. After plan acceptance, branch the build from its accepted head;
one fully green build merge carries the reviewed spec, plan and implementation.
No runtime change is included in this plan. The inherited Critical stays open
until the correction, manual and required validation/review are accepted.

## Steps and checkpoints

1. **Plan acceptance.** Recheck master and the accepted spec ancestry. Validate
   this plan, its checked sentence-coverage file, exact inventory and executable
   gate. Run the gate's adversarial self-tests and its deliberate missing-test
   discovery failure. Obtain independent whole-artifact plan review; preserve
   every report verbatim before any separate response. No product code is
   written before0C/0I. Existing RED page/spec tests remain enabled.
2. **Admitted fixtures and RED.** On a build branch cut from the accepted plan,
   add the thirteen CLI rows in `crates/mr-cli/tests/w14s2_fixed_advice.rs`,
   register that module in `tests/all.rs`, and add the codec-owned row to
   `crates/mr-codec/tests/api.rs`. Add the required actual-CLI companion to
   the existing `crates/mr-cli/tests/api_parity.rs`. Use the seams below and
   independently expected literals/policies. Record compiled discovery of
   fourteen TRACE tests plus one companion, then run the baseline gate. Retain
   every failure's assertion and input; setup/compilation failures are not RED.
   The two preservation rows remain GREEN. Update the legacy assertions listed
   below in this RED checkpoint, preserving their other checks, and re-quote
   the seven owned legacy rows. Add real advice execution where owed. Drop
   satisfied run/quote exceptions using every checked legacy disposition below;
   only the five already-authorized new partial-advice exceptions may replace
   missing-test debt. Record the complete baseline, then commit/push.
3. **Runtime correction.** Change the existing closing-checklist advice block
   in `crates/mr-codec/src/app/create.rs`, ordinary text/recipe and the
   non-ended deadline helper in `crates/mr-codec/src/handout.rs`. Apply exactly
   the accepted per-shape ordering/eligibility, seven output texts, source e/s
   selection and ordinary recovery precedence. Preserve `SweepTo`'s public
   signature/variants and all current/admission/Core construction behavior.
   Regenerate `crates/mr-codec/src/fold_j_pages.in` with the existing
   `scripts/fold-i-clean-procedures.py --fold-j`, taking the main spec as input
   and that file as output. Inspect the thirteen parsed pages: only
   `An heir finds a chain in the kit` may change. No hand-edit of generated text.
   Wire compiled FIXED inventory validation into Linux/Windows CI beside the
   existing typed-API inventory, using the gate's exact filter. This makes
   deletion, ignored status or an unregistered module fail CI.
4. **Goldens, debts and GREEN.** Re-bless only the two named snapshots in a
   separate commit after checking every diff against the accepted text. All
   legacy/new assertions stay active. Complete the seven legacy quote repairs
   and every owned printed-execution repair; no new legacy exception. Review
   the generated legacy reconciliation against the complete test/TRACE diff,
   including helpers/imports/expected constants; extend the checked inventory
   for any additional affected owner before GREEN.
   Run exact selection, independent mutation discrimination and the complete
   MR implementation gate. Preserve public API/signature checks. Record exact
   counts, revisions, logs and remaining debts without declaring the inherited
   Critical closed before the manual and review gates.
5. **Whole-diff checks.** Keep the complete regression gate, including the
   three existing page/spec tests and all31 Core31.1 rows. The plan's explicit
   acceptance selection does not replace the suite. Inspect all changed
   legacy assertions/snapshots for weakened behavior. A baseline failure other
   than the known three page comparisons is investigated and owned before
   acceptance, never ignored or absorbed into a golden update.
6. **Toolkit manual.** Author the paired chapter update in the prepared
   `toolkit-w14s2-fixed-manual` worktree, branch
   `docs/w14-stage2-fixed-manual`, after rechecking origin/master. Its starting
   commit is a1813bfee2d6b6cde0003b67b75633e34be4c0cc. Run the complete relevant
   toolkit CI surface, including doc-gate self-tests, build/pinned tools, audit,
   flag-lint mutation self-tests, PDF and HTML. Also run MR's manual lint
   against the companion head using the existing TOOLKIT_LINT_REV override;
   that provisional check does not satisfy the final master-pin rule.
7. **Independent review and manual integration.** Review the entire MR change
   and toolkit companion with complementary policy/journey and test/gate
   lenses (at most two reviewers; author differs from reviewer). Preserve
   reports before responding, resolve C/I and revalidate/re-review any response.
   New Minors/Nits receive owners without an incidental cleanup fold. Once
   the toolkit companion has0C/0I and required final-head CI, merge it first,
   prove ancestry and pin its master merge in `ci/toolkit-manual.rev` on MR.
   Validate that pin's first-parent membership and final MR manual check.
8. **Single green landing.** Obtain required final-head MR CI and the merge
   check, plus accepted whole-diff review of the implementation. A purely
   mechanical pin/receipt update may reuse unchanged runtime evidence, with
   the final pin/manual check and CI recorded. Merge the build using its exact
   head SHA. Prove that both held spec and plan heads are ancestors of master;
   close held PRs if not already marked merged. Delete only proven-merged
   remote heads; preserve local branches/worktrees. Reinstall mr from the
   exact merge using Rust1.85.0, locked/debug; verify its stamped version.
   Close owned build debt and the inherited Critical with evidence, update
   the existing resume/handoff files, then start the public-plan API phase.

One implementation owner writes this correction. If master moves, merge it
into the build branch and revalidate changed inputs; never rebase accepted
spec/plan history. Every meaningful RED/GREEN/review/integration boundary is a
signed, pushed checkpoint with an accurate next action. No tags, releases,
real wallets, live devices or remote machine configuration are involved.

## Exact acceptance inventory and baseline

Each table entry names one compiled, non-ignored test. CLI rows are in module
`w14s2_fixed_advice`, codec typed parity in module `api`. Full required results
are the accepted focused §6 table and TRACE; this table states their baseline
classification and discriminating observation without replacing those rules.

<!-- gate-rows-begin -->
| Test | Count | Baseline | Decisive observation |
| --- | --- | --- | --- |
| `w14s2_fixed_all_fixed` | 1 | RED | Independent FIXED items replace the old generic rollover for one/two distinct shapes. |
| `w14s2_fixed_eternal` | 1 | RED | Complete ordinary text now limits advice to kit-confirmed ETERNAL. |
| `w14s2_fixed_mixed` | 1 | RED | Ordered FIXED item and eligible ordinary shape prefix, including epoch-less FIXED metadata. |
| `w14s2_fixed_epochless` | 1 | RED | Pure epoch-less controls pass; mixed epoch-less/axis-bearing FIXED case requires the missing per-shape item. |
| `w14s2_fixed_epoch0_destination_runs` | 1 | RED | Missing corrected source choice; independent e0/e1 receive/change locks and addresses. |
| `w14s2_fixed_epoch1_destination_runs` | 1 | RED | Missing source-e1 choice; reject e0 and later current-e2 substitutions independently. |
| `w14s2_fixed_seatless_creator_runs` | 1 | GREEN | Preserved genuine openings, known-heir external/no-change route and retired known-heir journey. |
| `w14s2_fixed_owner_destination_runs` | 1 | RED | Choice placement/e/s and qualified clause; ordinary retired route selects admitted live destination. |
| `w14s2_fixed_unknown_destination_runs` | 1 | RED | Heir-first qualified clause; retired unknown heir reader retains external route. |
| `w14s2_fixed_compromised_runs` | 1 | GREEN | Existing external rule, paths/locks, no ordinary advice and complete printed MR rerun. |
| `w14s2_fixed_address_refusal` | 1 | RED | Full conditional text in both consumers; actual printed current and separate same-source consent. |
| `w14s2_fixed_typed_parity` | 1 | RED | Independent items/order/prefix before API/typed/callback comparison; companion adds actual CLI. |
| `w14s2_fixed_card_current_unchanged` | 1 | RED | Identity/current controls pass; fixed/unmarked closing-checklist distinction is missing. |
| `w14s2_fixed_later_metadata` | 1 | RED | No inferred metadata, but ordinary advice must gain kit-choice qualification on later create/upgrade. |
<!-- gate-rows-end -->

Expected baseline: twelve genuine correction failures and two passing
preservation tests, fourteen total. The separately required
`api_parity::fixed_advice_cli_parity` is one additional RED test; it belongs to
the typed-parity row's CLI leg, not a fifteenth TRACE obligation. The gate
selects15 compiled tests, reports TRACE and companion counts separately, and
expects13 RED/2 GREEN at baseline and15 GREEN at implementation acceptance.
Do not induce RED in working controls. If observed classification differs,
check each assertion/setup against the accepted contract and record the cause;
do not change a correct control merely to force these predicted counts.

At baseline, run successful setup and preserved facts before the changed-text
assertion where possible. A failing row cannot establish later cases it never
reaches; GREEN plus mutations must exercise all cases. The baseline gate checks
names/status/counts, not the reason behind an assertion failure. The author
records those reasons and independent review checks them. This owns r1 S2 M1.

## Test seams and independent oracles

Use published signet Q material already exercised by the specification reviews,
with real shapes files in Cargo's test temporary directory. Assert successful
admission and parsed card/key/role setup before advice assertions. The gift
fixture uses absolute lock1260000 and delta52560; independently assert locks
1260000/1312560/1365120 at epochs0/1/2 on both receive and change descriptors.
For the birthday current-substitution leg choose a public tip where current
returns e2 while source e1 is spent; prove that query result in the test.
Every address request supplies an index. An explicit same-source
`--accept-deadline` belongs only to the intentional-consent leg, never a generic
helper retry. New fixtures use signet; old test fixtures remain as recorded.

Use actual CLI output to select the source e/s/shape or fill the directed
operation, then compare its policy/address with the independent expected
member. Merely executing a separately typed e0 command beside a text assertion
does not prove the advice journey. Extract complete backticked MR commands
where printed, retain their argv, fill L or the named seed/card/tip placeholders
deliberately, and assert exit/output. Preserve spaces inside chunked mk1 values
and comma-joined seed lists. Use the existing current-command executor and
recipe/chain helpers as patterns, not installed mr or canned replacement argv.
Keep existing Core recipe execution; no Core command construction changes.

For later cards, adapt admitted `fj1_common`/`fj3_common` chain helpers to signet.
Supply legitimate next-round origin records where a room successor requires
them; never treat refused round-zero records as a successful journey. The
retired owner case uses a live successor with a different shape number, real
complete chain and held-seat evidence, required kit-distribution digest/consent,
and independently derives the mapped live destination. Known-heir and unknown
heir-page cases retain the external/no-change alternative. Assert both the
new page selector and explicit ordinary retirement precedence; execute the
page's member operation, not just a string replacement. The upgrade case uses
a real seating witness and explicit delta; a derived witness is not funding.

The codec parity row reuses its large-stack `TypedIo`/`typed_parity` approach
for all-FIXED, all-unmarked, mixed and epoch-less inputs. Expected complete
advice strings are test-owned literals, never imported from the new helper.
Compare result/callback items, prefix/order, notes and `RefugeView::fixed`.
The companion in CLI `api_parity.rs` uses that module's existing large-stack
API runner and `env!("CARGO_BIN_EXE_mr")` subprocess seam for the same four
input families. Compare actual exit/stdout/stderr and independent advice
expectations for CLI, legacy API and typed API. No PATH lookup, installed-binary
fallback, environment opt-in or silently skipped CLI leg is permitted. No new
dependency is required; mr-cli already depends on mr-codec.

Fresh tests have no node/network startup side effects. Only the inherited
Core31.1 gate starts isolated regtest nodes. Mutation tests use an isolated
worktree/target under `/scratch`, never the production target. Restore each
source mutation before the next and retain exact diffs plus successful
compilation and the intended failed assertion.

## Existing tests, snapshots and generated boundary

`w14s2-fixed-existing-tests.json` is the checked exact tests-that-change/control
inventory. Every named function must exist. It records the25 direct test
references, additional snapshot/page/legacy owners and preserved deadline
controls, with actions and owning steps. It is not an exhaustive call graph:
the complete regression suite also catches indirect references. Preserve every
unrelated assertion and extend this inventory if a genuine dependency appears.
Shared constants can update dependent expectations without changing the
function body; record that accurately.

Run-debt ownership is determined by every legacy TRACE row or test this
correction changes, not only the seven re-quoted legacy rows. The checked JSON
records a concrete disposition and reason for all49 owners, including all10
additional allowlisted owners in review I-1. An unchanged test **and** row may
retain its inherited exception with that fact recorded. A row about no printed
command may be classified `not printed` only when that description is truthful,
preserving its negative assertions or prose coverage. Every changed
printed-command row otherwise executes its own advised operation with complete
admitted inputs and an asserted result, and drops its exception; an unrelated
command does not satisfy this obligation. No additional legacy partial-advice
exception is authorized.

| Additional legacy owner | Concrete build disposition |
| --- | --- |
| `fj3_member_renumbered_shape_paths` | Update the ordinary clause/TRACE Rule; execute the relevant printed source policy/descriptor operation with real RV keys and tip, asserting renumbered seats and the expected policy. Preserve every compromised/heir/ordinary path assertion. Remove exception. |
| `fj3_proc_list_and_help` | Keep function/TRACE/classification unchanged; generated page content changes. Its inherited exception may remain. |
| `jf3_3_spend_recipe_destination_texts` | Keep all four destination clauses and remaining step (3) prose checks. This library row selects that prose, not the separate complete Core argv lines; the corrected clauses remove the bare `mr address` reference. Classify this no-command prose row `not printed` and remove exception. |
| `jf3_nit_epochless_card_prints_no_epoch_lines` | Preserve epoch-less negative checks; execute the final positive axis-bearing create leg's actual receiving-current command with deliberate lead and expected epoch. Remove exception. |
| `jf4_22_deadline_refusal_names_mr_current` | Update TRACE Rule and both remedies; extract the actual current command from address and non-spending member, retain argv, fill L deliberately, execute each and assert its expected epoch. Remove exception. |
| `jf5_13_open_row_refusal_names_no_current_line` | Preserve open-row refusal/override and negative current-query checks; update the negative prefix. No query is offered: classify `not printed`, remove exception. |
| `jf5_q3r1_m6_member_open_row_refusal_names_no_current_line` | Same absence-only disposition for member, preserving both negative checks and refusal. |
| `jf6_r6_11_ended_slot_refusal_names_no_current_line` | Preserve both consumers' factual ended text and negative query checks. Naming `mr current` without an offered query is not an executable command: classify `not printed`, remove exception. |
| `m11_address_migrating_no_rows_no_commands` | Preserve the empty qualifying-row list, migration shorthand and refusal/absence checks. This fixture's deadline refusal is lifted by --open-slot, so no deadline-current query is offered. Classify not printed and remove the exception; no current execution is owed. |
| `m13a_create_print_coldcard_first_match` | Keep function/TRACE/classification unchanged; imported production migration text changes, but Coldcard/Jade/signer ordering assertions do not. Its inherited exception may remain. |

The architect-w14-fixed-empty-migration-query report corrects the prior positive-helper premise for m11_address_migrating_no_rows_no_commands; this row is an absence control, not a positive query leg.

The already-listed control `jf8_pr63_6_address_repeats_the_scan_refusal` is the
third unchanged exception. The original15 no-debt owners and16 regression dependencies below have no
inherited run debt and may acquire none; the seven quote owners still remove all quote/run debt.
The JSON pins baseline body/TRACE hashes, classifications and exceptions at
914b2db3 for all49. Static validation rejects a changed body, TRACE row or
classification under an `unchanged_keep` disposition, and any added exception
there. Implementation validation additionally enforces removal and the explicit
final classifications, and writes `legacy-reconciliation.json` for review.
These hashes do not cover helper/import behavior or generated/production
constants. Before GREEN the author and independent reviewer reconcile the
**complete** actual test/TRACE diff, including those dependencies, against the
declared dispositions; a changed helper cannot silently justify keeping a debt.
The generated table is evidence for that review, not proof of a complete call
graph. Checker tests reject every owned removal exception, changed unchanged
controls, wrong classifications and widened exceptions, with allowed controls.

### Full-regression dependencies recorded during step4

The first complete implementation run at9e8c2b50 discovered ten additional
expectation failures. Add those owners and six passing users of the same
historical-output helpers to the checked inventory:49 total. Their baseline
bodies, TRACE rows, classifications and absent exceptions are pinned to914b2db3.
All16 have `no_exception`; two remain classified `not printed`, the rest have
no existing class. No new quote or printed-command exception is introduced.

| Dependency | Required disposition |
| --- | --- |
| `fj1_first_card_outputs_gain_only_j1_lines` | Translate only the exact historical checklist, ordinary recipe and non-ended deadline texts, adding source choice from the original fixture member. Preserve all other output/line-count comparisons; for hash-only baselines reject obsolete live advice before reversing exactly the new item for the original hash. |
| `fj2_root_outputs_gain_only_j2_lines` | Translate the exact historical checklist expectation; preserve all root, kit and placement assertions. |
| `gs_create_height31_output_unchanged` and `pe_create_height_table_output_unchanged` | Translate that exact stdout expectation; leave historic fixture files, all other output and exits unchanged. |
| `m13a_fold_r5_golden_create_unchanged`, `m13a_fold_r5_block_table_not_masked`, `m13a_fold_r5_word1_block_line_kept`, `m13a_fold_r5_role_beside_phrase_word` | Translate only the exact historical checklist expectation, keeping all remaining byte, masking and refusal protections. |
| `jf6_s50r1_i1_for_spend_bindings_are_filled_never_confirmed` and `jf6_s50r1_i1_seat_check_at_a_bound_seat_ties_or_refuses` | Exclude only the independent full unknown-holder kit-choice clause from the broad `confirmed by` absence assertion. Preserve every seat-binding/tie and wrong-check refusal assertion; any other confirmation text remains forbidden. |
| `gs_decode_marked_card_output_unchanged`, `gs_verify_marked_card_output_unchanged`, `m13a_fold_r5_nums_template_unchanged`, `m13a_fold_r5_older12_template_unchanged`, `m13a_fold_r5_decaying_units_unchanged`, `m13a_fold_r5_stress_template_unchanged` | Shared-helper controls: preserve their complete expected output; no matching historical migration item changes in these fixtures. |

These are existing regression expectations of the accepted advice change,
not a new product ruling. The fourteen acceptance rows, CLI companion,
67 coverage paragraphs and two-snapshot boundary remain unchanged. Whole-diff
review must inspect these additional dependencies and the exact transforms;
a broad line filter or new golden capture cannot substitute for that check.

In step2 rewrite only old ordinary migration/owner/unknown/deadline expectation
text to the accepted wording; strengthen touched printed advice into actual
execution. `after_migrate` retains ordering semantics. Do not rewrite the
known-heir or compromised clause merely because it shares a constant table.
The inherited epoch-less/ended-helper controls stay meaningful. The three
known spec-reading failures must become GREEN after page regeneration.

Step4 alone updates these snapshots, preserving all other bytes:

- `crates/mr-cli/tests/snapshots/cli_tests__m11_golden__pinned_constants.snap`
- `crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_for_spend_slot1.snap`

The seven legacy quote owners are exactly focused §8(4)'s list. Re-quote the
accepted normative rule, keep its full expected behavior and execute any
touched printed advice/commands. Remove the corresponding quote exceptions
and old run exceptions; the final inventory gate rejects their presence as
well as every other owned run exception marked for removal.
For the seven new printed rows, only gift/birthday/recipient/owner/unknown may
retain a narrow `runs nothing printed` exception after real partial-advice
execution and independent review. Compromised and address-refusal must be
recognized complete-command executions. All seven `test not found` entries go.

## Mutation discrimination

Each unmutated selection passes first. Each mutant must compile and fail a
named new acceptance assertion; an old spec-page comparison alone is not a
kill for the new retirement cases. Preserve exact mutation diff, source head,
selected count, exit and assertion output. No compile failure counts as a kill.

| Mutant | Required discriminating rows |
| --- | --- |
| Restore unconditional axis-only create advice | all_fixed and mixed |
| Remove owner FIXED restriction/choice qualification | owner_destination_runs |
| Remove unknown FIXED restriction/choice qualification | unknown_destination_runs |
| Substitute source epoch0 in concrete epoch-1 choice | epoch1_destination_runs |
| Substitute current epoch in concrete source choice | epoch1_destination_runs or owner_destination_runs with current different from source |
| Restore unconditional non-ended deadline-current remedy | address_refusal, both consumers |
| Restore old ordinary retired-page selector | owner_destination_runs; unknown alternative remains preserved |
| Remove explicit ordinary retirement precedence | owner_destination_runs and unknown_destination_runs |

## Manual and validation gates

The toolkit companion updates stock Core owner/unknown recipe clauses and the
choice line, the migration explanation, FIXED metadata and per-shape checklist,
both deadline-helper consumers and the retired recovery page. Explain ordinary
payments/recovery, same-source change, intended birthday epoch and missing
later-card metadata. Keep current computation, card identity, heir alternatives,
compromise recovery and actual Core construction. The deferred main-spec
grammar Minor stays deferred; the manual must describe the accepted behavior.

`scripts/gate-w14s2-fixed.sh` takes `plan`, `baseline` or `implementation`.
Plan mode runs the static specification check, checked plan/coverage/existing
inventory, their self-tests, TRACE checks, docs guard and whitespace. Baseline
adds compiled discovery and the15 selected tests, expecting the classified
RED/control result; it explicitly does not accept the runtime. Implementation
requires all15 GREEN, no owned missing/legacy exceptions, the signature stub,
the existing ten typed-API inventory/rows, and full Linux runtime/CI commands
reused from `plan-gate-w14-stage2.sh` steps1,2,4,5,6,7,8,13,14,15. These include
nextest, doctests, fmt, clippy, rustdoc, vendor, CI guard/merge self-tests,
manual pin/lint and the separate Core31.1 run. TRACE checks already ran in
the wrapper and are not repeated merely for counts.

The new plan/inventory checks run in TRACE CI; the build adds mandatory compiled
selection to the Linux/Windows jobs. Remote Windows/macOS jobs remain required
under the existing run-decision policy. A skipped job is reported as skipped,
with its successful decision. The toolkit's own full relevant CI and PDF are
separate obligations; MR's flag lint does not prove manual prose or PDF layout.

The gate does not prove assertion quality, complete fixture semantics, actual
advice use, mutation discrimination or independent review. It cannot certify
that an expected baseline failure arose for the right reason. Those are
explicit author/reviewer obligations. Missing/ignored/unselected/duplicate
tests, missing coverage paragraphs, malformed debt records or a skipped CLI
companion fail the mechanical checks. Evidence records revision and logs;
never rerun a successful suite solely to recover counts.
