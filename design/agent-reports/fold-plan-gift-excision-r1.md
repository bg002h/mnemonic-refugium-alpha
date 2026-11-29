⚠ One gate step fails for a reason the plan does not state (STOP): `decide-code-docs` in `implementation` mode. All 13 Important fixes and Q1/Q2 applied; the other gate failures are the stated ones.

# Fold r1 of plan PR 139 (gift excision), authored by Sonnet, medium

Worktree `mr-gift-excision-plan`, branch `plan/gift-excision`, base 7c8ad1bf. Nothing is merged; the PR stays draft.

## STOP: decide-code-docs

`bash ci/code-docs-check.sh` (gate step `decide-code-docs`, implementation mode) fails: "design/FOLLOWUPS.md is named at scripts/plan-gift-excision-check.py:18" (the SRC dict). The line is in the author's commit 47582edd, inside the base 7c8ad1bf, not in any fold commit (`git show 7c8ad1bf:scripts/plan-gift-excision-check.py` has it at L18). The plan does not list it as an expected failure.
The check's two resolutions are a choice I did not make: a `- ` rule in `ci/docs-only-paths.txt` (makes FOLLOWUPS.md count as code), or rewording the line (only valid if the line does not read the file, and this one reads it). Needs a ruling. Because this gate runs only in implementation mode it does not affect the plan-mode gate.

## Per-fix commits (fold r1, in commit order)

| id | sha |
|---|---|
| Q1, Q2 (architect gift-excision-3: heading, `w14s2-plan-live`, E64) | de4119bc |
| I-1 redgreen regex for nextest counter | 1b6235d1 |
| I-2 inventory runs leave the red arm | 59400496 |
| I-3 P3 reruns gate implementation | d0698112 |
| I-4 w23 TRACE rows and trace-runs class | 604eeb8f |
| I-5 delete the 18 tests in P1 | f10c33d8 |
| I-6 manual-lint as CI runs it, manual-residue | 64ffb1f7 |
| I-8 runs.json hand-edit, never recapture | 6c6c493a |
| I-9 r2-M1 names the Renamed paragraph | 6e77aa52 |
| I-10 dead-branches check | 6b402f29 |
| I-11 erratum E65 for renamed rows | 801ebad9 |
| I-12 quote counts in GREEN commit | 2768b72d |
| I-13 five missing CI steps in implementation gate | e3e8a6a1 |
| I-7 fixture kind for rows that pass on old code | c78a365d |
| Minors M-1..M-6, Nit N-1 as FOLLOWUPS `deferred-minor` (slugs `gift-excision-plan-r1-m1..m6`, `-n1`) | 487ad92d |

Notes:
- I-7 was committed after I-13 (out of numeric order) because it needed the measurements and touched the tsv, gate and check script that I-8..I-13 also edited.
- I-11: the spec's errata end at E64, so the reviewer's text is E65 (E64 is the architect's `w14s2-plan-live` erratum). The 3 renamed rows are GREEN controls citing E65.
- I-7 tsv naming: the old "Fixtures and helpers 70" line had to leave kind `fixture` (now `data`) so `fixture` means a measured-passing rewritten row. Final kinds: control 5, data 4, delete 18, fixture 19, new 3, red 13 (sum 62; the gate's plan-count of 127 is a separate count of TRACE rows).
- `w14s2_typed_matches_print` now has 19 cases (21 less 2 gift cases); its TS-open check is narrowed to the Heir kit.
- `w14s2_bare_creator_kit`: the printed line is "  mk1 plates: seats @0, @1" (existing multi-seat format; "@0 and @1" measured and failed).
- `m13a_create_flag_role` asserts nothing of its own beyond the usage quote `w14s2_help_lines` asserts, so it passes unedited; the build must update `m13a_create_kits.rs` L60 and L73 and `m13b_upgrade_kits.rs` L334.
- New RG1 fixture: Custom two-seat template `wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))`, seat map B,D, roles alice=creator, bob=cosigner:D, dana=heir:B.
- A bare `git stash` was run once by mistake mid-fold and restored with `git stash apply`; no content was lost.

## I-7 measurement (all against unmodified production)

Method: scratch worktree detached at e3e8a6a1, rewritten rows edited into the test files, nothing committed, worktree removed afterwards. Command, from the crate dir: `cargo nextest run --locked --no-fail-fast -E 'test(/(^|::)<row>$/)'`. Four rows ran in the mr-codec `codec_tests` binary (`w14s2_role_parse_codec`, `w14s2_typed_matches_print`, `w14s2_plan_catalogue`, `w14s2_plan_timing`); the rest in mr-cli.

| row | result on old code | tsv kind |
|---|---|---|
| w14s2_wloud_flag | PASS | fixture |
| w14s2_wloud_flag_two_refuges | PASS | fixture |
| w14s2_shapes_name_refusals | PASS | fixture |
| w14s2_shapes_name_not_on_card | PASS | fixture |
| w14s2_refuges_block_multi | PASS | fixture |
| w14s2_carry_over_no_names | PASS | fixture |
| w14s2_upgrade_flag_accept_creator_cannot_spend | PASS | fixture |
| w14s2_plan_catalogue | PASS | fixture |
| w14s2_plan_timing | PASS | fixture |
| w14s2_typed_matches_print | PASS | fixture |
| w14s2_wloud_order | PASS | fixture |
| w14s2_role_multi_kits | PASS | fixture |
| w14s2_role_executor_kits | PASS | fixture |
| w14s2_at52_executor | PASS | fixture |
| w14s2_heir_card_executor_target | PASS | fixture |
| w14s2_role_trailing_colons | PASS | fixture |
| w14s2_wregrow_one_root | PASS | fixture |
| w14s2_bare_creator_kit | PASS | fixture |
| m13a_create_flag_role | PASS | fixture |
| w14s2_role_unknown_text | FAIL | red |
| w14s2_role_no_role_refusal | FAIL | red |
| w14s2_help_lines | FAIL | red |
| w14s2_role_parse_codec | FAIL | red |
| w14s2_preset_menu | FAIL | red |
| w14s2_delta_default | FAIL | red |
| w14s2_wloud_refused | FAIL | red |
| w14s2_wloud_wregrow_mixed_order | FAIL | red |
| w14s2_role_multi_bag_lines | FAIL | red |
| w14s2_closing_checklist_new_roles | FAIL | red |
| pr43_remint_heir_card_modes | FAIL | red |
| fi_create_root_t6_no_role_form | FAIL | red |
| w14s2_t6_new_tokens | FAIL | red |

19 pass (kind fixture), 13 fail (kind red): 32 rows. The plan's new section 3a records the same table.
Caveat: `w14s2_wloud_refused`, `w14s2_wloud_wregrow_mixed_order` and `w14s2_delta_default` fail in this measurement but pass when the red gate runs the unmodified plan head, because the gate does not contain the rewritten test files (stated by the plan).

## Gate outputs (final head 487ad92d)

Captured in `/scratch/cache/gl/` (plan.out, red.out, impl.out, extra.out).

- `bash scripts/plan-gift-excision-gate.sh plan`: every step PASS, final line "GATE plan: PASS" (plan-count 127).
- `python3 scripts/trace-quote-check.py`: 4395 rows with a Quote column; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale; 0 unparsed.
- `python3 scripts/trace-runs-check.py`: 837 printed-command rows; 616 misses: 0 new, 616 allowlisted; 0 stale.
- New gate commands, plan mode, each exit 0: `plan-gift-excision-check.py plan-count 127`; `test_plan_gift_excision_check.py` (redgreen reads the three counter forms; kind fixture holds 19 rows, disjoint from red); `w14s2-plan/inventory.py --require-legs` (preserved_tests 127 on the plan head, 110 after the build); `test_inventory.py` (20 OK); `test_evidence.py` (11 OK); `check.py --self-test` (`{"build_items": 4, "catalogue": 6, "deliberate_static_failures": 7, "rows": 17}`); `test_trace_quote_check.py` (22 OK); `test_trace_runs_check.py` (65 OK); `check-w14s2-fixed-spec.py` (PASS).
- red mode: "GATE red: FAIL" as the plan states for an unmodified plan head. Failing steps: count-delete (the 18 rows to delete still exist), count-new (the 3 w23 rows are not compiled), red-green (wloud_refused, wloud_wregrow_mixed_order and delta_default pass on old code). count-control, count-red and count-fixture PASS.
- implementation mode: "GATE implementation: FAIL". Failing steps as the plan states: plan-count (127 vs 110), residue-src, dead-branches, count-delete, count-new, test, w14s2-plan-live (110 preserved tests not all passing), red-green. PASS: plan-no-code-blocks, coverage, check-selftest, trace-quote, trace-runs, fixed-inventory, plan-inventory(-tests), wire-untouched, count-control, count-red, count-fixture, fmt, clippy, doctest, doc, api-inventory(-test), fixed-inventory-test/compiled, trace-selftests, vendor-freshness, decide-run-decision, decide-shared-ci, decide-code-docs-test, decide-pr-merge. SKIP (no toolkit checkout or Core binary): regtest, manual-lint, manual-residue, manual-heading.
- Unexpected, besides the STOP above: `api-stub` failed in that run with a cargo "could not parse/generate dep info" error under `target/api-stub-pinned`. Re-run alone as `bash scripts/api-stub-check.sh`, it exits 0 ("cargo check, clippy -D warnings and doc -D warnings (1.85.0) passed"). Treated as a transient clash with the concurrently running gate; not a plan defect.

Counts: 15 fold commits (Q1/Q2, I-1..I-13, minors) + this report; 13 Important fixed, 6 Minors and 1 Nit filed; 1 STOP (decide-code-docs); 0 Critical.
