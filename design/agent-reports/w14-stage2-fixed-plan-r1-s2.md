r1s2: 0C/1I/0M/0N

Independent whole-artifact plan review, round 1, slice 2, 2026-10-31. **One Important blocks plan acceptance: the implementation debt check does not cover all the legacy printed-command tests this plan schedules for changes.** No runtime implementation is required to resolve this finding. The inherited runtime Critical remains open separately; the counts above describe findings against this plan.

Reviewed candidate `fd0b7e43c3939487cba7f14527fb24884763c670`, branch `plan/w14-stage2-fixed-advice`, Git root `/scratch/code/shibboleth/mr-w14s2-fixed-plan`. The artifact commit is `760f0f9dace4a188507ec12c680a4261d4b62b0d`; the candidate adds author/evidence records. The accepted specification checkpoint is `914b2db3d4bed3687a5920743fc3d84533a0ce0f`, and the runtime baseline is `8bd88d90920cfcdea3447b6b8b6866dd3525c0b0`. The worktree was clean on entry and immediately before writing this report. I did not author the reviewed artifact.

Read the assigned slice brief first, applicable ancestor/workspace guidance, target CLAUDE.md, coordinator RULES and review-brief-template, current handoff, architecture entry/workflow/source-map guidance and delivery receipts. No target AGENTS.md or additional report-directory instructions were present. Read the complete plan, accepted focused specification and main-spec amendment, fourteen TRACE rules, owned FOLLOWUPS, specification r2 report, author/gate receipts, coverage TSV, existing-test JSON, checker and all 26 self-tests, wrapper, changed TRACE workflow and inherited runtime/manual/Core gate dependencies. Reviewed the complete candidate diff against the accepted specification. The policy decisions bind; this report concentrates on discovery, gate behavior, debt, baseline implementation and acceptance evidence rather than duplicating the other slice's holder walkthrough.

**I-1 [plan-created]: the debt gate mistakes the seven quote owners for the complete touched-test run-debt scope**

Locations: `scripts/w14s2-fixed-inventory.py:29` and `:183`, especially `:194`; `design/w14s2-fixed-existing-tests.json:41`; `design/PLAN_build_w14-stage2-fixed-advice.md:33`, `:202` and `:256`. The concrete missed test is `crates/mr-cli/tests/jf4_items.rs:1869`, `jf4_22_deadline_refusal_names_mr_current`.

The plan schedules that test for `rewrite_expected` in step 2. Its two assertions must change: they currently expect the old unconditional deadline remedy from address and non-spending member. It is explicitly classified `printed` in `scripts/trace-runs-rows.txt` and holds a `runs nothing printed` exception in `scripts/trace-runs-allowlist.txt`. Its body currently checks text without executing either printed current command.

CLAUDE.md's runs-lint rule applies to a PR that writes or changes a printed row **or its test**, not only to the seven rows whose spec quotes were stranded. The plan itself requires strengthening touched printed advice into execution and advertises implementation acceptance with no owned missing/legacy exceptions. However, `debts()` rejects only names in `LEGACY` (the seven quote owners) or unsupported names/reasons under `w14s2_fixed_`. The changed deadline test belongs to neither set. The inventory records only `rewrite_expected`, with no checked execution/debt disposition for it.

Reachable consequence: the builder can update both deadline text assertions, leave this test text-only and retain its existing run exception. The ordinary TRACE check continues to accept the allowlisted miss, and the new implementation debt check also accepts it. Once the separately selected new tests and other gates pass, this omission produces no mechanical failure. Independent review could still catch it, but the plan's claimed mechanical owned-debt acceptance has a real hole. This is a known named debt, not the acknowledged limitation that a static checker cannot determine an assertion's semantic quality.

Fresh reproduction, entirely in memory: import the candidate inventory module and call `debts('', json.dumps(['jf4_22_deadline_refusal_names_mr_current', 'runs nothing printed']))`. It returns normally. Separately, I read both actual allowlists, removed the seven `LEGACY` names and the seven new missing-test records in memory, and passed the remaining records to `debts()`. It again returned normally. These ten additional inventory owners, none marked `preserve_control`, still had run exceptions:

- `fj3_member_renumbered_shape_paths`
- `fj3_proc_list_and_help`
- `jf3_3_spend_recipe_destination_texts`
- `jf3_nit_epochless_card_prints_no_epoch_lines`
- `jf4_22_deadline_refusal_names_mr_current`
- `jf5_13_open_row_refusal_names_no_current_line`
- `jf5_q3r1_m6_member_open_row_refusal_names_no_current_line`
- `jf6_r6_11_ended_slot_refusal_names_no_current_line`
- `m11_address_migrating_no_rows_no_commands`
- `m13a_create_print_coldcard_first_match`

This list is an ownership reconciliation requirement, not a claim that all ten need a newly launched process. Some are absence checks, some may remain byte-identical while generated output or imported constants change, and some exercise library text. Those differences need explicit dispositions. The positive deadline-remedy test is the decisive example: its expected text necessarily changes and its printed query is executable. It cannot be disposed of as an unchanged control or a row about no printed command. Its legacy TRACE Rule at `design/TRACE_mr_v0_1.md:4052` also still spells the replaced unconditional remedy; update that Rule consistently when updating the test.

**Exact fix text** — add after the plan's existing-test inventory description, and reflect it in the checked JSON/debt implementation:

> Run-debt ownership is determined by every legacy TRACE row or test this correction changes, not only the seven re-quoted legacy rows. The existing-test inventory records a run-debt disposition for each of the ten additional allowlisted owners listed in review I-1. A test or row that remains unchanged may retain its inherited exception with that fact recorded. An absence-only row may be classified `not printed` only when its subject actually contains no printed command, preserving its negative assertions and recording the reason. Every changed printed-command row otherwise executes its own advised operation with complete admitted inputs and an asserted result, and drops its run exception; an unrelated command does not satisfy this obligation. In particular, `jf4_22_deadline_refusal_names_mr_current` updates its TRACE Rule and both expected remedies, extracts the actual current command from each consumer, fills L deliberately, executes it and asserts the expected epoch. It removes its `runs nothing printed` entry. No additional legacy partial-advice exception is authorized.
>
> Implementation debt validation rejects remaining run exceptions for all owners marked for execution/removal, including the changed deadline-remedy test, while retaining the seven legacy quote-owner checks and the existing five-new-row partial-advice restriction. Checker self-tests reject an otherwise acceptable ledger that retains each owned run exception, and verify any explicitly permitted unchanged-control disposition. The build reconciles the declared dispositions against its actual test/TRACE diff before GREEN.

The plan fold should make these inventory dispositions concrete and have the checker consume them; merely adding prose or rejecting only the example name would leave the ownership problem. Resolve the plan/checker/self-test change now, leaving the Rust execution repairs to the already-authorized build phase. Existing unrelated exceptions remain outside this correction. Re-run the affected plan gate and independently re-review the fold. The inherited exceptions predate this plan; the new incomplete ownership/enforcement is why this finding is tagged [plan-created]. No model identity or effort is inferred for the author.

**Discovery, baseline and coverage findings**

The fourteen TRACE names have correct owners: thirteen in `mr-cli::cli_tests` under `w14s2_fixed_advice`, one in `mr-codec::codec_tests` under `api`. `api_parity::fixed_advice_cli_parity` is a separate required CLI test, not a fifteenth TRACE row. `compiled()` checks leaf-name uniqueness across suites, exact suite/module, `ignored is False` and `filter-match.status == matches`. The wrapper supplies the same anchored filter to list and run. A source declaration, unregistered module or an empty selection cannot substitute for discovery. The required existing `api_parity.rs` subprocess seam uses `env!("CARGO_BIN_EXE_mr")`; its API side has the required large stack. The plan explicitly prohibits installed-binary fallback, opt-in or a skipped CLI leg.

The baseline checker requires nextest exit 100, one Summary of 15 run/2 pass/13 fail, and the exact multiset of suite/name/status records before that summary. It distinguishes the recipient and compromised controls from the twelve correction TRACE failures and the companion failure. A summary alone, swapped identities, ignored control, duplicated status or missing companion cannot satisfy it. Failures caused by setup assertions remain possible and correctly belong to explicit author evidence and independent review; the checker does not claim otherwise.

R1 specification S2 M1 has an adequate **plan-level RED/control design**: twelve TRACE correction failures, two preservation controls and one separate companion failure, with admitted setup and cause retention, no manufactured failure in a working control, and all cases exercised at GREEN plus mutation acceptance. Actual evidence remains build-owned. The successful compilation followed by missing-name rejection is only a negative discovery probe. It is not any of the predicted thirteen correction failures and does not close the runtime Critical. I-1 independently prevents the overall plan gate from closing in this round.

Reviewed all 67 coverage paragraphs against their assigned test/step owners. The mapping includes complete advice, both deadline consumers, source identity/current preservation, later metadata, retirement alternatives, typed/CLI capture and integration obligations. C018 expressly assigns the CLI companion. The acceptance-table rows retain their own named owners. Mechanical coverage checks enforce completeness/order and legal owner names; the plan, focused table and TRACE together supply the semantic requirements. The broader per-section owner lists do not replace case-level assertions. I found no additional missing acceptance owner.

The existing JSON contains the 25 direct references plus snapshot/page/legacy owners and preserved deadline controls, totaling 33 unique named functions. I independently checked all 33 against the retained compiled discovery, including module placement. Only the designated `m14_regtest_migration_per_member` owner is ignored in the ordinary run; it lives in the separate regtest binary and remains mandatory in the Core gate. Direct old-literal/constant searches agree with the named source inventory and two snapshots. The inventory correctly distinguishes dependent constant expectations from function edits, but needs the run-debt dispositions in I-1.

**Baseline implementation and executable seams**

The crates/manifests/lock/vendor diff from the accepted checkpoint is empty. The supplied fresh executable reports `mr 0.1.0-dev (914b2db3-dirty)`. I used it only for version/help checks. I did not rebuild or run the full runtime suite. Source inspection confirms the old axis-only create push, old owner/unknown destination clauses, old non-ended deadline helper and old generated retired page. The intended correction is therefore still absent.

The checklist block has current shape metadata and individual evaluators available. `spend_recipe` already receives source e/s and evaluator information; the new concrete choice line need not change `SweepTo::destination(self) -> &'static str`. The existing non-ended helper constructs the retained `current_command`; both address and member call the shared helper. These are feasible implementation seams, not claims that the corrected behavior has run.

| Directed operation | Required input/gate assessment |
| --- | --- |
| Shapes create and later create | Explicit signet/tip, real shapes file, compatible records/roles, history and applicable consents; later origins and chain must be admitted. The plan forbids treating refused round-zero successor setup as RED. |
| Upgrade | md1 positional input, appropriate slots/preset and delta, keys/roles/history and seating witness where required. The plan distinguishes a derivation witness from funding evidence. |
| Spending member | Actual card, source epoch/slot, shape, height/time and held-seat evidence; `--for-spend` does not remove parser-required tip inputs. Preserve chunked plate and seed-list argument boundaries. |
| Receive/change address | Explicit index as well as epoch/slot/tip/card and key evidence; `--change` for the second chain. Deliberate same-source deadline consent is separate; chain/kit-distribution consent remains required for a live successor. |
| Printed current remedy | Retain the extracted command and its argv; replace the printed L with a real lead. Assert the actual result separately from FIXED same-source consent. |
| Compromised recovery rerun | Extract the complete printed MR command, preserve source/compromise flags and fill all seed/card/tip placeholders. The preserved no-change/external rule is independently asserted. |
| Retired-page operation | Execute the page/member command with real chain and held-seat inputs; source/live shape mapping and required consents must precede destination assertions. Old page-string equality alone is insufficient. |
| Generated page | The generator accepts `--fold-j SPEC FILE`. A fresh memory-only preview produced thirteen identical titles with exactly one changed body, `An heir finds a chain in the kit`. No generated source was written. |
| Core recipe | Existing isolated Core 31.1 execution remains required. No fresh acceptance test starts a node, and no construction change is authorized by this plan. |

The help/source checks support these input requirements; fresh corrected holder journeys were neither possible nor claimed. Nothing in the fourteen-row plan requires obtaining a PASS by executing a different command. I-1 concerns legacy debt enforcement, and its fix must preserve the distinction between a genuine absent command and an unexecuted present command.

**Eight proposed mutation discriminators**

| Mutant | Required observation reviewed |
| --- | --- |
| Restore unconditional axis-only create advice | `all_fixed` and `mixed`: independent complete items, exclusion and ordering. |
| Remove owner limitation/qualification | `owner_destination_runs`: exact owner clause plus the advised destination operation. |
| Remove unknown limitation/qualification | `unknown_destination_runs`: heir-first clause plus admitted ordinary destination operations. |
| Substitute epoch zero | `birthday_destination_runs`: source e1, independent receive/change lock 1312560 versus e0 1260000. |
| Substitute current epoch | Birthday or owner source differs from a separately confirmed current result; e2 policy is independently distinct. |
| Restore unconditional deadline remedy | `address_refusal`: complete conditional text and actual retained current query from **both** consumers, separate same-source consent and distinct refusal. |
| Restore old retired-page selector | New owner journey must fail its independent selector/live-destination assertion; an old page-comparison failure alone cannot count. |
| Remove ordinary retirement precedence | Owner and unknown journeys independently retain live-card versus external destinations and reject return to retired source. |

The plan requires an unmutated GREEN control, successful mutant compilation, exact selected count and the intended failed new assertion. It also requires restoring each mutation and using a separate worktree/target. Those requirements preserve the TRACE obligations beyond text equality. No mutant is built or claimed killed at this plan review.

**Step boundaries, CI and debt disposition**

| Boundary | Required and currently justified state |
| --- | --- |
| 1, plan | Static gate evidence is valid. This independent review adds I-1, so plan acceptance is held. Current compiled baseline/implementation modes must fail because all fifteen required names are absent. |
| 2, admitted fixtures/RED | Static checks remain valid after legitimate quote/run-ledger repairs. Discovery must find 14+1; classified baseline is 13 genuine failures/2 controls. New and changed legacy runtime tests remain RED where behavior is not implemented. I-1 supplies the missing legacy debt accounting. |
| 3, runtime | Correct implementation/page and build-owned Linux/Windows compiled-inventory wiring; exact acceptance can become GREEN. Existing snapshots remain unblessed until step 4, so this boundary is not full implementation acceptance. |
| 4–5, GREEN/regression | All fifteen selected tests, independent mutant evidence, signature stub, ten typed API tests, full suite/doctests/fmt/clippy/rustdoc/vendor/CI self-tests, mandatory Core gate and corrected owned debts. Three known page tests stay enabled and become GREEN. |
| 6, toolkit | Full relevant toolkit CI, audit, flag-lint mutation tests, PDF/HTML and provisional MR chapter lint. `TOOLKIT_LINT_REV` is a provisional override and cannot certify the final master pin. |
| 7, review/manual integration | Independent MR/toolkit whole-diff acceptance; toolkit merges first, MR pins its master first-parent commit, and final pin/manual checks run. |
| 8, landing | Final-head required MR CI and accepted review/merge check; exact-head build merge, preserved spec/plan ancestry, then closure of build/manual debt and inherited Critical. Local branches/worktrees remain. |

The wrapper's reused steps 1,2,4,5,6,7,8,13,14,15 retain the full Linux surface, including the separate ignored Core rows. The wrapper deliberately leaves toolkit full CI/PDF/prose, remote platforms, mutation semantics and review outside its PASS. The final-head plan requirements retain those obligations. TRACE CI currently runs static specification/inventory checks and shell syntax, not compiled FIXED acceptance; adding compiled checks on Linux **and Windows** is explicitly step-3 work. The existing typed-inventory CI step is Linux-only, so that condition must not be copied to the promised FIXED Windows leg.

Parent-supplied final CI receipt, read at `/scratch/code/shibboleth/w14-stage2-fixed-evidence/ci-plan-fd0b7e43-final.json`: Linux 4458/4461 passed, Windows 4439/4442 passed, with 34 skipped on each and exactly the same three page/spec failures. All other recorded required jobs succeeded; macOS was skipped with a successful run decision. These are remote receipt observations, not suites rerun by this reviewer. PR125/126 remain held under focused §10; no red-master merge or ignored assertion is warranted.

Read the parent's toolkit prerequisite receipt at `coordinator/evidence/w14-fixed-advice-spec/toolkit-prerequisites.json`. It records the unchanged a1813bfe toolkit build and pinned tools, and expressly excludes manual audit/mutation/PDF/HTML acceptance. The plan's later paired manual and final master-pin obligations remain intact. Current MR manual-lint success against the old pin does not validate correction prose.

Reviewed the scoped follow-up dispositions: inherited `w14-fixed-refuge-migration-advice`; all five `w14-stage2-fixed-advice-build` impacts and seven individual printed-row debts; both `w14-stage2-fixed-spec-r1-minors` items; the separate public-plan/GUI prerequisites; validation-resume debt; relevant TRACE run-recognition/partial-advice limitations and manual-lint limitations. S1 grammar upkeep remains deferred. S2 RED/control planning is substantively addressed as described above, with execution still owed. The known static-recognition limitations do not excuse I-1's omitted known owner. The historical generic slot fallback beyond E0 remains an inherited deferred item under the accepted refusal/new-set contract; this review establishes no new escalation. No new Minor/Nit is filed by this report.

**Fresh verification and limits**

- All 26 inventory checker self-tests passed under `python3 -B -I`.
- Thirteen additional rejection probes passed: missing companion, unknown ignored status, missing filter status, missing companion result, duplicate result, swapped control/correction status, ignored control, wrong baseline exit, duplicate summary, unsupported compromised debt, partial advice placed in quote debt, current owned debts, and the actual saved unchanged compiled inventory. The last correctly reports `expected 1 compiled test, got 0`.
- The two debt-acceptance probes described in I-1 returned normally, demonstrating the finding without editing a ledger or test.
- All seven artifact hashes in the author receipt matched the candidate files.
- All 33 existing inventory owners were found in the saved compiled discovery with the expected consolidated/separate binary arrangement. An initial reviewer probe assumed a module prefix for the separate Core binary; correcting that probe to the documented separate-binary layout resolved it. It was not a product failure.
- Candidate CLI version and seven subcommand help invocations succeeded. No wallet input or node was used.
- Memory-only generation confirmed the thirteen-page/one-changed-body boundary. Shell syntax and candidate whitespace checks passed.

Ungraded handoff notes: retain actual failing assertions and input receipts at RED, and distinguish which later cases were unreachable after an early failure. At GREEN, require complete independent expectations and all eight real mutant discriminators; status counts alone cannot prove them. Confirm Windows compiled selection, the complete toolkit gate, final first-parent pin and exact-head review/CI when those stages exist. These are existing accepted obligations, not additional hidden policy findings.

Only this report was written, uncommitted. No implementation, source/ledger mutation, commit, push, real-wallet access, node startup or full runtime-suite rerun occurred. No task-owned job remains running. Persist this report verbatim before a separate fold.
