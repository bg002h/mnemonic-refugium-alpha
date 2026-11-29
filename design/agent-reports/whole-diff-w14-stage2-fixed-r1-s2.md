r1: 0C/0I/0M/1N

Independent whole-diff review, slice 2: tests, CI, evidence, executable advice and manual validation. Reviewed base `8bd88d90920cfcdea3447b6b8b6866dd3525c0b0` through exact MR head `41ee012f8236e850b2d38a6687d87fb1e7836eca`, branch `build/w14-stage2-fixed-advice`. Companion reviewed from toolkit base `a1813bfee2d6b6cde0003b67b75633e34be4c0cc` through `23a110a254642a74d366582f5c40b8efef0ba044`, branch `docs/w14-stage2-fixed-manual`.

The complete dispatch brief, applicable workspace/repository/coordinator guidance, normative specification, accepted focused specification/plan, TRACE obligations, existing-owner inventory and accepted empty-query correction informed this review. The parent remains the sole implementer. No product, test, CI, evidence or followup file was edited; no commit, push, release, wallet/device operation or new Core run was performed. Only this report and the reviewer-owned toolkit companion are written. New probes used public synthetic signet inputs, the verified candidate and in-memory shapes files. No reviewed target or shared Cargo cache was mutated.

**Disposition and finding.** This slice has no Critical or Important finding. The build resolves the reviewed behavior of inherited Critical `w14-fixed-refuge-migration-advice`: FIXED create advice no longer directs routine rollover; ordinary card-only recipes require kit choice and preserve the actual source epoch/policy; deadline queries are qualified; retirement takes precedence for the ordinary owner route while heir and compromise routes retain their distinct destinations. The inherited issue remains open pending accepted integration, including the toolkit-master pin. The unrelated verify-only-filled Critical remains in nextMRbatch. Counts above concern findings in this submission, not a declaration that the inherited issue register is empty.

N1 — the final legacy audit overstates remaining new run exceptions. `design/agent-reports/w14-stage2-fixed-build-validation/legacy-audit.md:16` says, “The five new partial-advice exceptions remain bounded to gift/birthday/recipient/owner/unknown destination derivation”. At the reviewed head, `scripts/trace-runs-allowlist.txt` contains no entry for any `w14s2_fixed_*` test. The first five rows were authorized to use partial-advice exceptions if needed; none is actually retained. Their real operation and emitted recipe reruns are present. This is a Nit in evidence accuracy, with no false runtime GREEN or missing execution. Origin: final-candidate evidence for helperClippycaa90bf8, first committed in `ad960189` during portability/evidence packaging; it is not a runtime or Clippy-helper defect. Followup owner: parent, evidence/documentation maintenance. Suggested replacement for the two sentences at lines 16–18: “The five new partial-advice rows were permitted bounded execution exceptions, but the final allowlist retains none. All seven new printed-command rows execute their applicable emitted commands and require no execution exception.” Preserve the original evidence; record the clarification in followup rather than starting another implementation round for this Nit.

**New acceptance cases: all 15 accounted for.** Names below have prefix `w14s2_fixed_` except the actual-CLI companion. The exact compiled selection contains 14 TRACE obligations plus that one companion. Each final row passed in the retained exact-selection and complete-suite evidence. Baseline failures were examined at their first actual assertion; a failure does not prove later cases in the same body ran at baseline.

| Test suffix/name | Baseline | Cases and independent assertion reviewed |
| --- | --- | --- |
| `all_fixed` | RED | One and two distinct axis-bearing FIXED shapes; exact complete items, order, no ordinary item, preserved kit notes. |
| `eternal` | RED | One/several unmarked axis-bearing shapes, including an epoch-less neighbor; one unprefixed complete conditional item. |
| `mixed` | RED | Shared seats, FIXED 0 plus eligible 1 and then 1/2; exact singular/plural ascending prefixes; epoch-less FIXED metadata still qualifies the eligible prefix. |
| `epochless` | RED | Marked/unmarked all-epoch-less negative controls; mixed own-axis eligibility; no member choice/migration line for the epoch-less member. The mixed FIXED case supplies the genuine baseline failure. |
| `gift_destination_runs` | RED | Published revocable gift, source e0, current e1; both chains retain lock 1260000 versus 1312560 and distinct addresses; parsed emitted choice drives the destination. |
| `birthday_destination_runs` | RED | Source e1 versus e0 and current e2; locks 1312560 versus 1260000/1365120, branch selection, both addresses and exact source choice. |
| `recipient_gift_runs` | GREEN | Recipient-only timed gift at e0/e1, revocable-gift heir, and retired-source known heir; real openings, inherited external/no-change destination, no new choice; emitted MR reruns. |
| `owner_destination_runs` | RED | Owner seed plus other-seat plate; source e1/current e2; complete owner clause, before-step-1 source choice, both ordinary options with actual issued checks. Retired old shape 1 maps to live shape 0 on admitted successor paths. |
| `unknown_destination_runs` | RED | Public plates only; heir-first complete clause and source choice; both admitted ordinary options. Retired unknown reader keeps the external heir alternative, independent selector/precedence checks and emitted recipe reruns. |
| `compromised_runs` | GREEN | Complete inherited external destination rule, no ordinary advice/choice, owner/heir paths and lock fields; emitted descriptor/policy commands preserve compromise flags. |
| `address_refusal` | RED | Both address and non-spending member refuse without consent; execute their retained current query; separately admit the same source member with explicit deadline consent; distinct slot refusal persists. Full conditional line checked for both consumers. |
| `typed_parity` | RED | Six codec cases including all-FIXED, unmarked, mixed and epoch-less combinations; independent full item literals before old/typed comparison; callback sequence, prefixes/order, kit notes and `RefugeView::fixed`. |
| `card_current_unchanged` | RED | Identical card strings/set ID/digest and identical current status/stdout/stderr when only FIXED metadata differs; advice distinction is the genuine failing baseline assertion. |
| `later_metadata` | RED | Legitimate room successor with next-round origins and reversed shapes; marked/unmarked successor identity; real unkeyed md1 upgrade with explicit delta and receive-zero witness; no inference of missing metadata. |
| `fixed_advice_cli_parity` | RED | Actual `CARGO_BIN_EXE_mr` subprocess, old API and typed API for all-FIXED/unmarked/mixed/epoch-less cases; independent complete checklist expectations precede parity comparisons. No opt-in binary or installed-PATH fallback. |

The exact baseline is 13 genuine correction failures and two successful preservation controls. Seven named W14S2FIX rows failed complete checklist expectations, four failed the missing concrete choice, refusal failed the full conditional sentence after successful query/consent operations, and the CLI companion failed its independent checklist expectation. The typed worker panic and its joining panic are one failing test, not two. Recipient and compromised controls were successful and were not made artificially RED.

**Oracle quality and fresh advice execution.** I read the entire new CLI module, both parity additions and their runners. Complete advice strings are independent test literals, not imported production constants. `source_choice` checks exactly one complete expected line and its position before parsing e/s. `policy_addresses` independently pins locks, origin strings, both chain suffixes and descriptor internal flags, then derives index-zero addresses through miniscript and compares the CLI address operation. These are stronger than text parity, but the committed helper does not hardcode every xpub byte or full descriptor AST: some expected address material comes from the emitted source descriptor. I did not treat that as an independent general cryptography proof.

Fresh read-only candidate probes supplied the additional independent check for this correction. The executable was `/scratch/cache/w14-stage2-fixed-target/debug/mr`, version `mr 0.1.0-dev (caa90bf8)`, SHA256 `83b325f2f8f30ca3f411322a0834b169986ba70f468adc9266391f548711d4a1`. The hash was checked before and after probes. Git comparison from caa90bf8 to the exact review head is empty for `crates`, `Cargo.toml`, `Cargo.lock` and `.cargo`; the later workflow/evidence changes do not change this binary's runtime inputs.

Ten fresh create combinations passed: one/two all-FIXED, one/two unmarked, mixed two/three shapes, all-epoch-less marked/unmarked, epoch-less FIXED plus eligible unmarked axis, and epoch-less FIXED plus FIXED axis. Exact item lists and fixed/unmarked card-string equality were checked. For e0/e1/e2 I checked the complete `wsh(or_d(pk(...),and_v(v:pkh(...),after(...))))` policy form, normalized public origins, independently supplied Q xpub chain-code/public-key payloads, and receive/change branch `34*e + chain`. The 34 stride follows this fixture's one occupied slot plus sixteen reserved slots. Metadata bytes normalized during extended-key rendering were not mistaken for a changed public key.

All six index-zero addresses matched the independently preserved pre-correction public fixture values in `design/agent-reports/w14-stage2-fixed-spec-r1-s2.md`, as well as the expected policy/lock:

| Epoch | Lock | Receive | Change |
| --- | --- | --- | --- |
| 0 | 1260000 | `tb1qu6m7mz9rxfwxyhu9t72hj0ega4lv504y9cg9lp6ynp9f96p5wunqsjch8k` | `tb1qflshleryduukc8dgr7p7ap4qzyzgj0cslquuqjkfs38e0ajar7ysfc6l6y` |
| 1 | 1312560 | `tb1qvs48wvxqx7tyqryap59p3prfk2e0nvzkc6ua9epvlt7fjacwlwwquq4hcu` | `tb1q9vews7e3s8f5p3zje40s5tda8ms8upr0e08cjnthardjtyj0jw6s5r4nqm` |
| 2 | 1365120 | `tb1q2f44mmfc85f3upunrc9hlsmncatnv0rjenggexu46px8rek68pnqg3easq` | `tb1qunkdmaggz7wyklfg0guqhp0rzscq0pn3wn9d4dusxevxnwsl64zsa4qllw` |

Six actual emitted member commands, two per source epoch, ran successfully after shell-word parsing and explicit public seed filling. The descriptor JSON matched the source output and the policy output retained its lock. Both emitted deadline-current queries ran successfully with L filled as 30d and returned e2 in the e1-deadline probe. Each original request refused first; separate intentional same-member consent admitted it; an invalid slot-1 request remained refused. These were direct candidate probes, not a rerun of the whole suite or a new funded transaction test.

**Create inputs and changed advice/command surfaces.** This table distinguishes a complete emitted command from prose that directs construction of a receiving operation. No new CLI flag or Core command construction is introduced.

| Surface | Real inputs / clap obligations | Execution and result |
| --- | --- | --- |
| Create closing advice | Actual shapes file; public Q_A/Q_H and Q_K0/Q_K1; signet; height 973352/time 1793000000; `--no-other-cards-on-these-paths`; both numbered `--accept-12-word`; creator/gift roles. Axis templates use slots none, delta-blocks 52560; epoch-less controls use a relative lock with no axis. | Admitted cards and decoded shape counts precede advice assertions. Fresh ten-case probe passed. The checklist paragraph is prose, not a newly printed executable create command. |
| Recipient-only create | One public seat, timed single-recipient template, explicit `--accept-creator-cannot-spend`, numbered short-phrase consent and creator/gift roles. | Successful keeper fixture at baseline and GREEN; opening locks and external destination checked, not inferred from the FIXED label. |
| Successor and upgrade advice | Successor uses `--supersedes`, complete parent, legitimate origins 32/33, `--no-other-addenda`, room 16 and reversed shapes. Upgrade supplies actual md1, `--preset none`, delta, keys/seeds/roles, no-other-cards declaration, `--funded-address` seating witness and `--index 0`. | Successful admission and links checked; no old metadata inference. The synthetic witness is not a claim of funding. |
| Ordinary source choice and DESTINATION | Concrete emitted e/s drives `address`; card, network, shape, tip, index and held material supplied. Both receive and `--change`; issued seat checks for plate-only seats. | FIXED follows the source member, ETERNAL uses the separately executed current result. Explicit consent is passed only on the intentional leg. No generic retry or silent epoch/slot/shape change. |
| Emitted recipe `mr member ... --for-spend --as descriptor ... > import.json` and `... --as policy ...` | Extract complete backticked command, preserve argv/quoted seed lists/chunked values, fill numbered public seed placeholders. Capture stdout in place of precisely `> import.json`. | Both commands execute in new acceptance and touched legacy owners. Descriptor JSON retains source policy/keys; source locks and policy registration output checked. Compromise flag parity checked. Six fresh emitted commands also passed. |
| Deadline `mr current ... --lead L ...` | Extract complete query; retain actual card/network/tip/shape/slot and any min-lead/accept-tip. Fill only deliberate lead (legacy templates also fill explicit HEIGHT/TIME/MR1_CARD placeholders). | Address and non-spending member consumers both execute it, then check the complete conditional advice. Fresh both-consumer queries passed. Separate same-member `--accept-deadline` is explicit, not inserted into the emitted query or hidden by the executor. |
| Retired-page `mr member CARD --card OTHER_CARD ...` | Actual page extraction; parent/live strings, held seat input, source shape 1/e0/s0, H=1280000/T=1970800000, signet. Owner/heir fill the printed seed and missing-seat plate. | Literal owner/heir page operations succeed. For the required plate-only unknown variant the helper explicitly omits the optional `--seeds YOUR_SEED` pair; that variant is not a byte-for-byte placeholder-only replay of the seed-bearing page example. Its resulting emitted descriptor/policy commands are then replayed unchanged. This is transparent holder-input adaptation, not a hidden consent or fallback, and the unknown external selector is asserted independently. |
| Ordinary retired live destination | Read actual replacement map live0 <- old1, independently check live origins 32/33 and lock1280000; complete chain; both addresses/index0; explicit deadline consent and actual live `--kits-updated` digest. | Missing distribution consent first refuses; explicitly supplied digest admits the mapped live destination. No return to the retired source. Known/unknown heir alternatives remain external and no-change. |
| Existing Core recipe commands | Wallet/UTXO/destination/fee placeholders remain the existing recipe contract; path lock fields and no-change semantics retained. | No Core argv construction changed. Existing funded migration and all 31 isolated Core31.1 tests passed in retained evidence. This review did not claim signet broadcast or rerun Core. |

The distinct open-row and ended-slot branches do not offer the retained receiving query. The accepted `m11_address_migrating_no_rows_no_commands` correction asserts the actual shorthand/open-slot refusal and absence of a complete query; it must not be converted into a fictitious positive query execution.

**All 49 existing owners reconciled.** I independently reconstructed all baseline body/TRACE/classification/exception observations from Git `914b2db3d4bed3687a5920743fc3d84533a0ce0f` and matched the inventory's recorded hashes. Current observations and implementation reconciliation match the final receipt. A separate whole-diff named-body scan against runtime base8bd88d90 reproduced exactly 25 changed legacy bodies and 15 new tests in `legacy-diff-map.json`; no changed legacy body was omitted. The table lists every owner. E = execute/remove (10), N = not-printed/remove (5), K = unchanged/keep (3), Z = no exception (31). E is the inventory disposition, not a claim that all ten originally had the same kind of allowlist entry.

| Existing owner | Disposition | Audit result |
| --- | --- | --- |
| `fi_final_checklist_migrate_on_spend_any_shape` | Z | Full new conditional literal; original shape/checklist controls retained. |
| `fj3_member_renumbered_shape_paths` | E | Actual member reruns; original member1/card2 and member2/card1 mapping; independent lock999000 and heir/compromise checks. |
| `fj3_proc_page_heir_chain` | Z | Exact generated page update plus original page assertions. |
| `jf3_3_owner_recipe_destination_current` | Z | Complete qualified owner clause; other recipe controls retained. |
| `jf3_3_plates_only_recipe_destination_both` | Z | Body unchanged; shared full unknown constant updated, both alternatives preserved. |
| `jf3_nit_epochless_card_prints_no_epoch_lines` | E | Negative epoch-less controls retained; actual positive printed current executed. |
| `jf4_22_deadline_refusal_names_mr_current` | E | Both consumers; actual query, lead2000d, result e2; complete conditional text. |
| `jf5_13_open_row_refusal_names_no_current_line` | N | Open-row refusal and absence of complete query; no invented command. |
| `jf5_q3r1_m6_member_open_row_refusal_names_no_current_line` | N | Member open-row branch retained, no complete query. |
| `jf6_r6_11_ended_slot_refusal_names_no_current_line` | N | Ended-slot branch/refusal retained, no complete query. |
| `jf6_r6_11_receivable_slot_keeps_the_current_line` | Z | Reclassified printed; actual retained query executed. |
| `jf15_member_forspend_migrate_every_run` | E | Qualified paragraph and actual descriptor/policy reruns. |
| `jf15_member_forspend_heir_sweep_line` | E | Actual reruns; heir external line/order retained. |
| `jf15_member_forspend_cosigner_no_heir_line` | E | Actual reruns; co-signer classification/no-heir control retained. |
| `m11_address_migrating_no_rows_no_commands` | N | Accepted empty-query correction; no rows/commands and open-slot remedy. |
| `m11_golden_pinned_constants` | Z | Only exact MIGRATE snapshot value changes. |
| `m11_member_forspend_migrate_advice` | Z | Full conditional paragraph; surrounding controls retained. |
| `m11_member_migrate_on_spend_text` | E | Emitted reruns and independent absolute/relative source lock expectations. |
| `m13a_create_print_coldcard_first_match` | K | Body/TRACE/class/exception unchanged. Imported MIGRATE value changes; signer/Jade/Coldcard placement checks remain. |
| `m13a_create_print_migrate_on_spend` | Z | Unchanged body reads updated imported constant; original placement assertions retained. |
| `pr34_heir_shape_hot_child_words_set_aside` | Z | Body unchanged; shared expectation updated; hot-child classification remains. |
| `pr34_heir_shape_parent_counts_child` | Z | Body unchanged; parent/child classification remains. |
| `pr3435m_heir_shape_parent_and_child_words_counts_child` | Z | Body unchanged; combined parent/child classification remains. |
| `pr34_heir_shape_hot_child_alone_not_heir` | Z | Body unchanged; negative heir classification remains. |
| `jf3_3_spend_recipe_destination_texts` (codec) | N | Variant destination prose only; not a complete printed command; heir/compromise variants retained. |
| `m11_golden_member` | Z | Only choice, owner destination and MIGRATE substitutions in the named member snapshot. |
| `fi_help_prints_the_thirteen_procedures_word_for_word` | Z | Body unchanged; all thirteen normative/generated page comparisons stay active. |
| `fj3_proc_list_and_help` | K | Body/TRACE/class/exception unchanged; intentionally spec-reading page comparison remains. |
| `m14_regtest_migration_per_member` | E | Original funded Core migration flow retained; qualified ETERNAL assertion added. |
| `m11_member_print_migration_deadline` | E | Actual emitted reruns, source lock checks and repaired TRACE. |
| `jf15_member_forspend_heir_line_any_min_lead` | E | Actual emitted reruns; min-lead-independent heir guidance remains. |
| `jf8_badv_m2_address_and_member_spell_days_and_take_them_back` | Z | Unchanged days/round-trip/query behavior; no new debt. |
| `jf8_pr63_6_address_repeats_the_scan_refusal` | K | Body/TRACE/class/exception unchanged; ended helper branch unchanged. |
| `fj1_first_card_outputs_gain_only_j1_lines` | Z | Full vectors plus original hashes/counts after narrow expected-text translation; see helper audit. |
| `fj2_root_outputs_gain_only_j2_lines` | Z | Expected-line mapping only; complete old root/kit ordering and stderr/status assertions retained. |
| `gs_create_height31_output_unchanged` | Z | Historical expected stdout translation only; stderr and golden fixtures unchanged. |
| `jf6_s50r1_i1_for_spend_bindings_are_filled_never_confirmed` | Z | Remove only complete independent unknown destination clause before broad false-confirmation assertion; seat checks retained. |
| `jf6_s50r1_i1_seat_check_at_a_bound_seat_ties_or_refuses` | Z | Same narrow exclusion; tied/filled/wrong-check refusal controls retained. |
| `m13a_fold_r5_golden_create_unchanged` | Z | Historical expected text only; entire output still compared. |
| `m13a_fold_r5_block_table_not_masked` | Z | Existing block/table protections retained through exact-line translation. |
| `m13a_fold_r5_word1_block_line_kept` | Z | Existing word1/block protection retained. |
| `m13a_fold_r5_role_beside_phrase_word` | Z | Existing role/phrase protection retained. |
| `pe_create_height_table_output_unchanged` | Z | Expected stdout lines translated; other table/output assertions intact. |
| `gs_decode_marked_card_output_unchanged` | Z | Unchanged body/fixture; exact old migration line absent, so new helper is a no-op. |
| `gs_verify_marked_card_output_unchanged` | Z | Same no-op control for verify. |
| `m13a_fold_r5_nums_template_unchanged` | Z | Both create/units snapshots lack exact old advice; helper is a no-op. |
| `m13a_fold_r5_older12_template_unchanged` | Z | Both create/units snapshots lack exact old advice; helper is a no-op. |
| `m13a_fold_r5_decaying_units_unchanged` | Z | Both create/units snapshots lack exact old advice; helper is a no-op. |
| `m13a_fold_r5_stress_template_unchanged` | Z | Stress snapshot lacks exact old advice; helper is a no-op. |

The final three K exceptions remain inherited and exactly unchanged within the accepted rules. There is no new legacy exception. I inspected complete quote/run/classification diffs as well as bodies: the seven stranded quote obligations are repaired; the new printed-command rows have no remaining exception. Static run recognition alone would not establish this result.

**Complete helper/import/constant/snapshot review.** `advice_runs::printed_current` extracts the offered query, handles only documented public placeholders and checks success. `printed_members` requires both emitted recipe commands, preserves quoted values, removes only the explicit stdout redirection, and compares the descriptor JSON. Existing candidate runners use Cargo's binary path. The inherited golden-generation environment modes in old gs/m13a helpers are unchanged and are not the acceptance path; no new opt-in skip or installed-binary fallback was introduced.

`OLD_ROLLOVER_ITEM` is a complete historical line. `expected_rollover_line` recognizes only that exact line or its exact unprefixed form; other lines are untouched. `expected_rollover_text` preserves LF/CRLF/no-final-newline behavior. The caa90bf8 Clippy response uses `push_str` folding with the same transformation, rather than weakening comparisons.

The full `fj1_guard` change was examined, including `was`, stderr recipe translation, hash-only handling and imported literals. The deadline translation preserves the historical concrete query; choice insertion uses the original named fixture's expected e/s and only the ordinary axis recipe; complete owner/unknown clauses are replaced exactly. The hash branch rejects the old live item, reverses only the accepted exact new item, and retains the original line count and hash. Existing J1 filtering remains; the change is not blanket live-output normalization. `fj2_guard` maps expected lines only, retaining root/kit ordering, AT26/AT31/J3 checks and full stderr/status comparison.

The gs, m13a-fold-r5 and pe archived expected outputs are translated without rewriting the historical fixtures. I separately checked the six added helper-control owners' snapshot inputs: none contains an exact line eligible for translation. The two jf6 tests exclude only the full test-owned UNKNOWN clause containing the legitimate words “confirmed by”; all other false-confirmation text remains prohibited, and the original seat-value/tied/wrong-check assertions still run. `jf_items::after_migrate` now locates the full qualified marker and retains adjacent heir assertions. Shared pr34 and jf3 constants retain complete heir/compromise distinctions. Exactly two `.snap` files change, with only the accepted pinned MIGRATE value and member choice/owner/MIGRATE substitutions. No unrelated golden was re-blessed.

**Nine compiled mutants and their actual kills.** I read each patch and raw log, including the extra member-only probe. Each contains a successful test compilation before the selected new tests fail with nextest exit100. The new assertions below, not merely old page comparisons, cause the failures. Line references are to `crates/mr-cli/tests/w14s2_fixed_advice.rs` at the reviewed source.

| Mutant | Selected new failure(s) | Observed assertion |
| --- | --- | --- |
| Unconditional create advice | all_fixed, mixed | Line205 full independent advice-item vector mismatch (2 failures). |
| Old owner destination | owner_destination_runs | Line832 exact qualified OWNER clause missing (1). |
| Old unknown destination | unknown_destination_runs | Line855 exact qualified UNKNOWN clause missing (1). |
| Source epoch forced to zero | birthday_destination_runs | Line230 complete source choice, e0 versus expected e1 (1). |
| Source epoch replaced by computed current | birthday_destination_runs, owner_destination_runs | Line230 e2 versus expected e1; mutant actually calls current calculation (2). |
| Unconditional shared deadline helper | address_refusal | Line951 full conditional line fails at address consumer (1). |
| Old retired-page ordinary selector | owner_destination_runs | Line694 independent new selector assertion (1). |
| Missing retired-page precedence | owner_destination_runs, unknown_destination_runs | Line697 independent precedence assertion (2). |
| Member-only unconditional deadline output | address_refusal | Line951 fails at member consumer while address remains corrected (1). |

That is nine compiled mutations and twelve selected failing test executions. The unmutated 15-test control passes. Restoration evidence and clean reviewed source support that no mutant remains. The initial mutation-driver count parser counted repeated summaries twice; its failure record and original logs were retained. The corrected accounting reuses those genuine logs rather than claiming a second run or manufactured counts.

**Failure-cause audit across the delivery.** I inspected retained partial, baseline, runtime, regression, signature, mutation and portability failures, not only final receipts.

| Evidence phase | Actual cause and disposition |
| --- | --- |
| Early partial compilation | Calling `.unwrap()` on a descriptor produced E0599. This was authoring failure, excluded from RED. |
| Partial destination fixtures | Incorrect chain expectations overlooked reserved room; early nine-row run had seven genuine failures and two setup/oracle failures. Subsequent path-count failures were repaired to the admitted 34-per-epoch stride before final baseline. No setup error counted as RED. |
| Final baseline | Exact13RED/2GREEN described above; successful setups and preserved facts checked before the intended failures where reachable. |
| Initial runtime15 | 13 passed; owner/unknown receiving legs correctly refused absent issued seat checks for plate-only seats. Fixture response extracts actual kit-issued checks; guards remain active and both repaired rows pass. |
| First full4476 | 4466 passed, ten failed: eight old checklist/golden comparisons and the two jf6 broad “confirmed by” prohibitions. Full helper response preserves unrelated fields; only accepted prose changes are translated. |
| Focused regression16 | Fifteen passed, fj1 still failed on the later recipe/deadline/source-choice expectations. The exact fixture-specific translation completes that repair; final full suite passes. |
| Earlier spec/runtime mismatch | The three known page/spec readers remained enabled. Updating the single generated heir-chain page, not suppressing those comparisons, produces final GREEN. |
| Signature-stub gate | Clippy rejected `format_collect` in the expectation helper. caa90bf8 preserves its behavior with `push_str` fold; final signature/type/check/Clippy/doc gate passes. |
| Mutant driver | Duplicate summary parsing described above; not a failed compilation or failure to kill a mutant. |
| Windows caa90bf8 | Runtime4457 passed/34 skipped. Python installation exited1 before inventory/doctests; the logs do not establish a deeper installer root cause. ad960189's portable interpreter fixes that setup and the complete Windows job passes. |
| Toolkit first audit | Two MD038 spaces inside inline code spans; moved outside the spans without changing advice semantics; later audit passes. |

No remaining failure was dismissed as an unrelated test, converted into an ignore, or absorbed into broad output filtering.

**CI, hashes and gate limits.** Whole workflow changes are in scope. The Linux/Windows jobs discover compiled tests and use the exact gate filter. Missing registration, ignored tests, wrong binary/module and selection drift are rejected. The 38 inventory selftests include exact49 ownership and required regression-owner coverage. The gate validates 67 paragraph coverage records, baseline statuses and explicit implementation debt dispositions. Its syntax/body/hash checks do not prove a helper call graph, expected-policy independence, command usability or mutation causes; those are the manual audits above. CI's ordinary inventory mode is not itself the full `--debts` implementation gate.

The Windows correction downloads checksum-pinned official Python3.13.17 embedded tooling into RUNNER_TEMP and adds that job-local interpreter to PATH; Linux keeps its existing python3. Explicit `-I -X utf8` avoids inherited Python state and encoding surprises. The exact test discovery/selection is retained. The added TRACE workflow paths and checks are bounded to this specification/plan/gate surface. Actionlint and static plan validation pass. I found no unrelated workflow refactor or reduced runtime selection.

The final validation receipt's 48 input hashes match the submitted source except the one intentional later `.github/workflows/ci.yml` portability change; the other 47 match. I checked the 38 validation artifact hashes, 36 mutation artifact hashes, nine baseline hashes, nine regression-response hashes, eight portability receipt checks and three acceptance artifact hashes. Compressed logs were decompressed and read, with recorded uncompressed hashes checked. This includes Core, doctest, failed Windows and corrected Windows logs; compression is not missing evidence. The signature-stub worktree/target recorded by the gate is separate from production source.

Accepted final local evidence: 4476 runtime tests passed, 34 skipped; three doctests; 31 Core31.1 tests; exact15 acceptance tests; 38 inventory and 13 typed-inventory selftests; eight spec, 22 quote and 65 run-check selftests; typed inventory, signature, fmt, Clippy, rustdoc, vendor, CI-decision guards and provisional companion-manual lint passed. Corrected Windows raw log shows 4457 runtime passes/34 skips, 38 inventory selftests, exact15 compiled selection and three doctests. I did not repeat either whole suite merely to obtain the same counts.

During this review I freshly ran the 38 inventory selftests, inventory with `--debts` against saved compiled discovery, specification alignment, TRACE quote and TRACE run checks, and checked the MR whole-diff whitespace. Results: exact14+1 selection, 49 owners and 67 coverage records; seven exact texts and frozen history; 4392 quoted rows with no new/stale/unparsed debt; 841 printed rows with 225 recognized executions, 615 “runs nothing printed” and one “test not found”, all 616 inherited exceptions accounted for, plus 63 not-printed rows. These global inherited exceptions are not new W14S2FIX debt.

The initially supplied ad960189 remote result is 10SUCCESS/1SKIPPED. The later exact-review-head snapshot `/scratch/code/shibboleth/w14-stage2-fixed-evidence/ci-41ee012f-latest.json` explicitly identifies `41ee012f8236e850b2d38a6687d87fb1e7836eca` and confirms 10SUCCESS/1SKIPPED as well: Linux, Windows, Core31.1, TRACE, fmt, Clippy, doc, vendor and companion manual succeeded; macOS was skipped with a successful run decision. Thus review-head CI is complete, not pending. A subsequent toolkit-master pin creates another final integration head that still owes its applicable validation.

**Manual and deferred items.** The focused toolkit report is `/scratch/code/shibboleth/toolkit-w14s2-fixed-manual/design/agent-reports/whole-diff-w14-stage2-fixed-manual-r1-s2.md`. It covers the complete eight-file toolkit diff, all seven exact advice paragraphs, audit/158 guard tests/15 flag mutations, artifact hashes, PDF/HTML and remote25SUCCESS/6SKIPPED. The existing manual example-replay omission for mr and inherited inline-code PDF spacing remain explicitly bounded; these gates are not a claim that every manual command was executed or every PDF page redesigned.

The main-spec grammar Minor remains deferred wording maintenance under `w14-stage2-fixed-spec-r1-minors`; detailed normative policy controls, and the companion correctly explains ordinary payments/recovery and checklist metadata. The RED/control Minor was resolved at plan acceptance; actual13RED/2GREEN execution is now separately evidenced and audited. Existing inherited helper/gate efficiency and manual-replay limitations are not newly promoted to blockers by this advice-only correction. N1 above is the sole new followup. No ungraded blocking issue is left outside the counts.

The reviewed product heads were rechecked unchanged and both worktrees clean immediately before writing the two reviewer-owned reports. Acceptance from this slice is 0C/0I; it does not merge the branches, change the manual pin or close the inherited Critical on its own.
