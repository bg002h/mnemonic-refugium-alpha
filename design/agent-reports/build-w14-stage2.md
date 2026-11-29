# W-14 stage 2 mr build: final report

Implementer: Sonnet 5.5 at xhigh effort, in four turns (the first builder to stop 1, resume 1 to step 4, resume 2 to stop 2, resume 3 from GREEN 6 to the end). Branch `build/w14-stage2` in worktree `/scratch/code/shibboleth/mr-w14s2-build`; toolkit branch `build/mr-w14-stage2-manual` in `/scratch/code/shibboleth/mt-w14s2-manual`. Head before this report's commit: `b163ce71`; this report is the branch's last commit.

## 1. Outcome

- The build is complete: plan steps 0 to 10, with the owner-ruling step 1b (late unlocks). Two stops, both answered by the architect (section 6).
- Draft PRs: mnemonic-refugium **#123** (`build/w14-stage2`, base `master`) and mnemonic-toolkit **#120** (`build/mr-w14-stage2-manual`, base `master`, head `4948653c`). Nothing is marked ready or merged.
- Suite at the head: `cargo nextest run --locked --workspace --all-targets --all-features` 4449 tests run, 4449 passed, 34 skipped; doc tests 3 passed.
- The plan gate (`bash scripts/plan-gate-w14-stage2.sh` with `TOOLKIT_LINT_REV=4948653c6a7b5e8787071596d7a91691d08a7ff9`, run as three pieces) exits 0: PASS 1 to 15, SKIP 16 (section 3).
- Toolkit PR #120: `gh pr checks` shows 25 `pass` and 6 `skipping`, none failing, `manual` included (pre-5).
- mr PR #123's CI at the time of writing: `toolkit manual lint of the mr chapter` is red by design (the pin in `ci/toolkit-manual.rev` is the old chapter until the toolkit PR lands, plan section 12); cargo clippy, fmt, doc, cargo test (linux), TRACE quote check, run decision and vendor pass; cargo test (windows) and the regtest job were still running.

## 2. Commits per step

From the step 0 merge `d2c23a56` (pre-1) on; the plan, spec and review history before it is the merged base.

| Commit | Subject |
|---|---|
| `3c7e4695` | w14-stage2 RED 1: items 7 and 8, the default Δ and the date band |
| `d8ac5732` | w14-stage2 golden 1: the date band and the default Δ |
| `71b20944` | w14-stage2 GREEN 1: items 7 and 8, the default Δ and the date band |
| `89accf50` | agent-reports: W-14 stage 2 build, stop 1 (stage 1 corpus-bytes test vs the corpus re-derive) |
| `0d7004f9` | w14-stage2: late unlocks, owner ruling 2026-10-29 (errata E62 item 12; architect w14s2-stop1 Q4) |
| `399824e0` | FOLLOWUPS: mr-verify-only-filled-unchecked-export graded Critical (architect w14s2-owed Q1) |
| `46523d27` | agent-reports: W-14 stage 2 fold F record |
| `9f3b8918` | w14-stage2 fold F r1: scoped review I-1..I-3 (reviewer texts) |
| `907550a6` | FOLLOWUPS: W-14 stage 2 fold F review Minors and Nit deferred |
| `a183d8b4` | agent-reports: W-14 stage 2 fold F r1 record |
| `c435d082` | w14-stage2 stop-1: the stage 1 corpus pin leaves the files a stage 2 golden re-derives (architect w14s2-stop1 Q1, builder item 1) |
| `3d41318d` | w14-stage2 RED 1b: late unlocks, the 8 TRACE rows and the 6 tests that change (owner ruling 2026-10-29; errata E62 item 12; architect w14s2-stop1 Q4, builder item 2) |
| `fb8e036d` | w14-stage2 GREEN 1b: late unlocks, `--accept-late-unlock` and the two refusals (owner ruling 2026-10-29; errata E62 item 12; architect w14s2-stop1 Q4, builder item 3) |
| `b96934fc` | w14-stage2 RED 2: items 1 and 2, the tokens `executor` and `gift`, one person in several roles (13 rows, 13 tests that change) |
| `52a49a9d` | w14-stage2 golden 2: the corpus's two role refusal vectors (items 1 and 2) |
| `52afdfe4` | w14-stage2 GREEN 2: items 1 and 2, the tokens `executor` and `gift`, one person in several roles (closes Build impact (1) and (2); stop-1 recipe) |
| `a3ad8e74` | w14-stage2 RED 3: item 6, the refuges block and tables (7 rows, 15 inline tests that change) |
| `b0accddf` | w14-stage2 golden 3: the refuges block and tables (tag k) |
| `1dbde73e` | w14-stage2 GREEN 3: item 6, the refuges block and tables (stop-1 recipe; Build impact (6) stays owed to GREEN 7) |
| `ed36d534` | w14-stage2 RED 4: item 4, a refuge the creator holds no seat of (12 rows, 26 tests that change) |
| `0bf2107e` | w14-stage2 golden 4: the corpus's two creator refusal vectors (item 4) |
| `292d72b2` | w14-stage2 GREEN 4: item 4, a refuge the creator holds no seat of (closes Build impact (4); (10)'s flag; stop-1 recipe) |
| `b70a9d5b` | w14-stage2 RED 5: item 9, the gift presets, G16 and the privacy note (20 rows, 7 tests that change, 1 re-quote) |
| `53b3b2e7` | w14-stage2 golden 5: the privacy note of preset runs (item 9) |
| `fed98436` | w14-stage2 GREEN 5: item 9, the gift presets, G16 and the privacy note (closes Build impact (9) and (7)) |
| `275a7d60` | w14-stage2 RED 6: item 3, --heir-card for a gift role and a kit with no mk1 plate (8 rows, 9 tests that change) |
| `e538cb2c` | w14-stage2 golden 6: the re-mint item's heir card modes (item 3) |
| `8ee5cf65` | w14-stage2 GREEN 6 (partial, STOP 2 open): item 3, --heir-card for a gift role, a kit with no mk1 plate |
| `c2fdb78f` | agent-reports: W-14 stage 2 build, stop 2 (a gift bag label without mk1 plates: TRACE 'no --keys' vs the spec's passphrase tail) |
| `a8765a21` | w14-stage2 GREEN 6: item 3, --heir-card for a gift role, a kit with no mk1 plate (closes Build impact (3) and (10); stop-2) |
| `766bcbfd` | w14-stage2 RED 7: item 5, `name` and `fixed` (11 rows, no test changes) |
| `036fb56e` | w14-stage2 GREEN 7: item 5, `name` and `fixed` (closes Build impact (5) and (6); stop-2 item 6) |
| `2918f05c` | w14-stage2 RED 8: item 15, review r3's two fixes (3 rows, 1 test that changes) |
| `7fdcbf25` | w14-stage2 GREEN 8: item 15, review r3's two fixes (closes Build impact (15)) |
| `b163ce71` | w14-stage2: bookkeeping and the phase-close gate |

Toolkit branch: `4948653c` manual(mr): W-14 stage 2 in lockstep (one commit, one file, `docs/manual/src/40-cli-reference/45-mr.md`).

## 3. Gate summaries

Each GREEN commit's message carries its own gate paragraph (quoted below as written); the plan's exit 3 after GREENs 1 to 3 became exit 1 from GREEN 1b on (the late-unlock flag's two toolkit lint lines, stop-1 item 6), exit 1 after GREENs 4 to 8 with step 14 the only FAIL, and exit 0 at the phase close with `TOOLKIT_LINT_REV`.

**GREEN 1** (`71b20944`):

```text
Suite at this head: 4367 run, 4366 passed, 1 failed:
w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less (stage 1's pin that 435
corpus files are byte-identical to the base 96fcc847; the corpus re-derive of
golden 1 changes 5 of them; it is in neither §6's table nor the batch-3 list:
plan §11 says STOP, see design/agent-reports/build-w14-stage2-stop-1.md).
Every other test passes, the six rows and the 76 + golden-fed tests of step 1.
```

**GREEN 1b** (`fb8e036d`):

```text
Gate (bash scripts/plan-gate-w14-stage2.sh): exit 1; the only FAIL is step 14
and toolkit-lint.log holds exactly two "[lint] FAIL: " lines, "flag
--accept-late-unlock for `mr create` is not documented in its section of
45-mr.md" and the same for `mr upgrade` (then "[lint] FAILED"). 3 OWED (74
rows MISSING; 191 PASS at their counts), 10 OWED (17 owed lines, 7 quote
entries); steps 1, 2 (4375 passed), 4 to 9, 11 to 13 and 15 (31 Core rows)
PASS, 16 SKIP.
```

**GREEN 2** (`52afdfe4`):

```text
Suite (cargo nextest run --locked --workspace): 4388 run, 4388 passed, 34 skipped.
Gate (bash scripts/plan-gate-w14-stage2.sh): exit 1, the only FAIL step 14, whose
toolkit-lint.log holds exactly the two "[lint] FAIL: " lines for
`--accept-late-unlock` (create, upgrade) and "[lint] FAILED". Steps 1, 2 (4388
passed), 4 to 9, 11 to 13 and 15 (31 Core rows) PASS; 3 OWED (204 PASS at their
counts, 61 MISSING); 10 OWED (16 owed lines, 3 quote entries); 16 SKIP.
FOLLOWUPS `w14-stage2-build-impact` (1) and (2): `closed (GREEN 2)`.
```

**GREEN 3** (`1dbde73e`):

```text
Suite: 4395 run, 4395 passed, 34 skipped. Gate (bash scripts/plan-gate-w14-stage2.sh):
exit 1, the only FAIL step 14, whose toolkit-lint.log holds exactly the two "[lint]
FAIL: " lines for `--accept-late-unlock` (create, upgrade) and "[lint] FAILED".
Steps 1, 2 (4395 passed), 4 to 9, 11 to 13 and 15 (31 Core rows) PASS; 3 OWED (211
PASS at their counts, 54 MISSING); 10 OWED (16 owed lines, 3 quote entries);
16 SKIP. (A first gate run failed step 7 on three unescaped `<m>`-style tags in
refuges.rs's doc comments; escaped, re-run: PASS.)
```

**GREEN 4** (`292d72b2`):

```text
Suite: cargo nextest run --locked --workspace: 4407 run, 4407 passed, 34 skipped;
doc tests 3 passed. Gate (bash scripts/plan-gate-w14-stage2.sh, at 0bf2107e plus
this tree): exit 1, RESULT FAIL (1 failed, 2 owed): FAIL 14 only, the toolkit
lint's four lines (--accept-late-unlock and --accept-creator-cannot-spend, each
for `mr create` and `mr upgrade`; step 9 owes them); OWED 3 (42 later rows) and
OWED 10 (12 owed runs lines, 3 quote entries); PASS 1, 2, 4-9, 11-13, 15
(regtest 31/31); SKIP 16.
```

**GREEN 5** (`fed98436`):

```text
Suite: cargo nextest run --locked --workspace: 4427 run, 4427 passed, 34 skipped;
doc tests 3 passed. Gate (bash scripts/plan-gate-w14-stage2.sh, at 53b3b2e7 plus
this tree, run in two parts): exit 1, RESULT FAIL (1 failed, 2 owed): FAIL 14
only, the toolkit lint's four lines (--accept-creator-cannot-spend and
--accept-late-unlock, each for `mr create` and `mr upgrade`; step 9 owes them);
OWED 3 (243 PASS at their counts, 22 MISSING = steps 6 to 8's rows) and OWED 10
(4 owed runs lines, 2 quote entries); PASS 1, 2, 4 to 9, 11 to 13 and 15
(regtest 31/31); SKIP 16. (Step 7 first failed on unescaped `<k>`, `<q>` and
`<recipient>` in gift_warnings' doc comment, escaped, re-run: PASS; clippy
failed on RED 5's single-element loop, fixed here.)
Builder choices: `mr units --template-preset` keeps its help list (s11.2 *Help
lines* names create's, and the corpus_m3 preset vectors stay six: a corpus
change at step 5 is a stop); G16 is part of the W-LOUD refusal's stderr, first.
```

**GREEN 6** (`a8765a21`):

```text
Suite (cargo nextest run --locked --workspace --all-targets --all-features, gate
step 2): 4435 tests run, 4435 passed, 34 skipped. Gate (bash
scripts/plan-gate-w14-stage2.sh, run as three pieces of steps 1-3, 4-9, 10-16):
PASS 1, 2 (4435/4435), 4, 5, 6, 7, 8, 9, 11, 12 (78 TRACE W14S2 rows), 13, 15
(31 regtest tests passed); OWED 3 (251 of 265 rows PASS at their counts, 14
MISSING: the rows of steps 7 and 8); OWED 10 (2 owed w14s2_ allowlist lines,
1 of spec PR 119's 11 quote-allowlist entries); FAIL 14 only, the toolkit
manual lint's four lines (`--accept-creator-cannot-spend` and
`--accept-late-unlock`, each for `mr create` and `mr upgrade`, not yet in
45-mr.md; stop-1 item 6); SKIP 16. As the stop-2 answer states.
```

**GREEN 7** (`036fb56e`):

```text
Suite (cargo nextest run --locked --workspace --all-targets --all-features, gate
step 2): 4446 tests run, 4446 passed, 34 skipped. Gate (bash
scripts/plan-gate-w14-stage2.sh, run as three pieces of steps 1-3, 4-9, 10-16):
PASS 1, 2 (4446/4446), 4, 5, 6, 7, 8, 9, 11, 12 (80 TRACE W14S2 rows), 13, 15 (31
regtest tests passed); OWED 3 (262 of 265 rows PASS at their counts, 3 MISSING:
the rows of step 8); OWED 10 (2 owed w14s2_ allowlist lines, 0 of spec PR 119's 11
quote-allowlist entries left); FAIL 14 only, the toolkit manual lint's four lines
(`--accept-creator-cannot-spend` and `--accept-late-unlock`, each for `mr create`
and `mr upgrade`; stop-1 item 6); SKIP 16. Gate exit 1.
```

**GREEN 8** (`7fdcbf25`):

```text
Suite (cargo nextest run --locked --workspace --all-targets --all-features, gate step
2): 4449 tests run, 4449 passed, 34 skipped. Gate (bash scripts/plan-gate-w14-stage2.sh,
run as three pieces of steps 1-3, 4-9, 10-16): PASS 1, 2 (4449/4449), 3 (265 rows: 265
PASS at their counts), 4, 5, 6, 7, 8, 9, 10 (no w14s2_ owed line left), 11, 12 (80 TRACE
W14S2 rows), 13, 15 (31 regtest tests passed); FAIL 14 only, the toolkit manual lint's
four lines (`--accept-creator-cannot-spend` and `--accept-late-unlock`, each for `mr
create` and `mr upgrade`; stop-1 item 6); SKIP 16. Nothing OWED. Gate exit 1. (A first
gate run failed step 6: clippy's nonminimal_bool on `!spec0.is_some_and(..)`; fixed with
`spec0.is_none_or(..)` before this commit.)
```

**Phase close** (`b163ce71`, three pieces, each exit 0): PASS 1 (clippy 0.1.85, nextest 0.9.140); PASS 2 (4449 tests run: 4449 passed, 34 skipped); PASS 3 (265 rows: 265 PASS at their counts); PASS 4 (doc tests 3 passed); PASS 5 fmt; PASS 6 clippy; PASS 7 rustdoc; PASS 8 vendor-freshness; PASS 9 (trace job: 0 new misses); PASS 10 (no w14s2_ owed line left); PASS 11 (393 coverage entries); PASS 12 (80 TRACE W14S2 rows in the gate's 265; tests table 182 = spec 11.2's 182 in 53 files); PASS 13 (decide job, 5 checks); PASS 14 (toolkit lint at `4948653c`); PASS 15 (regtest, Core v31.1.0: 31 run, 31 passed); SKIP 16 (crates/ moved).

Outside gate step 3's list (stop-1 item 8): the 8 late-unlock rows by exact name, `8 tests run: 8 passed` (8 of 8 against TRACE section "W-14, stage 2: late unlocks (owner ruling)"); the stop-1 test `w14s1_hdr_cards_unchanged_at_31_or_less` passes, final count 414, BASE `c8789d3e5c5f209b8ef3009e1c15c108208c2248ca1beed078f17c8c6a14bedc`. The script tests (`test_trace_quote_check.py`, `test_trace_runs_check.py`, `test_plan_edits.py`) are OK.

Toolkit (step 9, local with the GREEN mr `mr 0.1.0-dev (7fdcbf25)`, the tag-built md, ms, mk): flags-checked (no `<` line); `pages: 26 checked, 0 differ`; guard-test exit 0 (158 passed, 0 failed); mnemonic build exit 0; `make audit` exit 0 (markdownlint 0 errors, cspell 0 issues, `[lint] OK`, anchor-check 9 danglers match baseline); flag-lint-test exit 0 (15 passed, 0 failed); pdf exit 0; html exit 0.

## 4. The W14S2 rows by exact name, each count 1

One nextest run of the 88 build rows (the 80 rows of TRACE section "W-14, stage 2" but its *Typed results* sub-block, which the typed-results PR owns, plus the 8 late-unlock rows): `88 tests run: 88 passed, 4395 skipped`; every name matched exactly one test. By step:

- **Step 1** (6): `w14s2_height_band_codec`, `w14s2_delta_band`, `w14s2_band_create`, `w14s2_band_readers`, `w14s2_band_other_sites`, `w14s2_root_letters_none_reason_first`
- **Step 1b** (8): `w14s2_late_unlock_accepted`, `w14s2_late_unlock_after_2140_refused`, `w14s2_late_unlock_help`, `w14s2_late_unlock_order`, `w14s2_late_unlock_refused`, `w14s2_late_unlock_remint`, `w14s2_late_unlock_rows`, `w14s2_late_unlock_upgrade`
- **Step 2** (13): `w14s2_role_unknown_text`, `w14s2_role_no_role_refusal`, `w14s2_role_gift_spends_today`, `w14s2_gift_hot_child_note`, `w14s2_role_gift_hot_refused`, `w14s2_role_gift_hot_parent`, `w14s2_role_multi_duplicate`, `w14s2_move_step2_executor_runs`, `w14s2_gift_kit_notes_heir_forms_codec`, `w14s2_executor_hot_child_note`, `w14s2_gift_spends_today_seat_map_tail`, `w14s2_executor_no_heir_checks`, `w14s2_role_multi_duplicate_cosigner_token`
- **Step 3** (7): `w14s2_refuges_block_text`, `w14s2_refuges_block_who_forms`, `w14s2_iat_table`, `w14s2_alone_spend_table`, `w14s2_alone_spend_needs_line`, `w14s2_role_multi_kits`, `w14s2_refuges_block_time_lock`
- **Step 4** (12): `w14s2_role_trailing_colons`, `w14s2_role_no_creator_text`, `w14s2_role_parse_codec`, `w14s2_wregrow_two_roots`, `w14s2_wregrow_addendum`, `w14s2_wloud_order`, `w14s2_at4_creator_other_refuge_runs`, `w14s2_wloud_upgrade`, `w14s2_upgrade_flag_accept_creator_cannot_spend`, `w14s2_stdout_tables`, `w14s2_wloud_wregrow_mixed_order`, `w14s2_wregrow_two_roots_runs`
- **Step 5** (20): `w14s2_preset_menu`, `w14s2_delta_default`, `w14s2_gift_preset_lag`, `w14s2_role_executor_kits`, `w14s2_at52_executor`, `w14s2_role_gift_no_every_seat`, `w14s2_gift_later_plate_check_runs`, `w14s2_role_creator_other_token`, `w14s2_closing_checklist_new_roles`, `w14s2_t6_new_tokens`, `w14s2_create_flag_accept_creator_cannot_spend`, `w14s2_wregrow_one_root`, `w14s2_wloud_flag_unneeded`, `w14s2_bare_creator_kit`, `w14s2_at4_bare_creator_runs`, `w14s2_at53_bare_creator_runs`, `w14s2_closing_first_line_bare_creator_runs`, `w14s2_g17_revocable`, `w14s2_closing_checklist_runs`, `w14s2_wregrow_one_root_runs`
- **Step 6** (8): `w14s2_heir_card_gift_modes`, `w14s2_role_gift_kit`, `w14s2_gift_root_plate_check_runs`, `w14s2_heir_card_executor_target`, `w14s2_gift_every_seat_recovery_runs`, `w14s2_gift_upgrade_md1_copy`, `w14s2_role_multi_bag_lines`, `w14s2_gift_later_no_plate_check_runs`
- **Step 7** (11): `w14s2_shapes_fixed`, `w14s2_shapes_name_refusals`, `w14s2_shapes_name_not_on_card`, `w14s2_wloud_refused`, `w14s2_wloud_flag`, `w14s2_refuges_block_multi`, `w14s2_carry_over_no_names`, `w14s2_gift_presets`, `w14s2_help_lines`, `w14s2_wloud_flag_two_refuges`, `w14s2_shapes_name_unicode_length`
- **Step 8** (3): `w14s2_extra_plate_check_one_seed_runs`, `w14s2_extra_plate_check_addendum_keeps_seeds_runs`, `w14s2_preset_delta_line_shapes_block`

Total 88.

## 5. Mutants and their failing lines

Every mutant is applied alone in a sandbox copy with its own target dir (`/scratch/cache/w14s2-b-mut-target`), run by its row's exact name, and shows FAIL. Each GREEN commit's message holds the list; they are quoted here as written.

**GREEN 1** (`71b20944`):

```text
Mutants (each applied alone in a sandbox of this tree with its own target dir,
the row run by exact name, then reverted):
- w14s2_height_band_codec, early edge at 540 s: FAIL `left == right` failed:
  height 1000000
- w14s2_delta_band, Δ days truncated (346.75 -> 346): FAIL no line "1 epoch ≈
  347 … 383 days (heights), ≈ 365.0 days (times)"
- w14s2_band_create, a reached height (the @0 line) printed as a band: FAIL no
  line "slot 0: the @0 path opens at height 973,352 (≈ 2026-10-26)"
- w14s2_band_readers, current.rs' answer left on the one date: FAIL slot 0 at
  epoch 0: deadline height 1,260,000 (≈ 2031-09-21); lead achieved 1,791 days
- w14s2_band_other_sites, handout lock_words left unchanged: FAIL missing "this
  row leaves these paths: ... B after block 1,260,000 (estimated between
  2034-11-27 and 2035-05-26); ..."
- w14s2_root_letters_none_reason_first, <n> read before `none`: FAIL
  `left == right` failed: --root-letters "0:none"
```

**GREEN 1b** (`fb8e036d`):

```text
Mutants (applied in a sandbox copy with its own target dir, each run by exact
name, each FAIL):
 1 tier 1 at 2047-01-01 (2_429_913_600): FAIL w14s2_late_unlock_refused
 2 the late edge (x 630 s) measured: FAIL w14s2_late_unlock_refused (QL(2035417)
   exit 1, left: Some(1) right: Some(0))
 3 the hard tier overridable: FAIL w14s2_late_unlock_after_2140_refused
 4 the hard tier run last: FAIL w14s2_late_unlock_order ("stderr does not end
   with [ ... the three after-2140 lines")
 5 the hard tier skipped for upgrade: FAIL w14s2_late_unlock_upgrade ("stderr
   does not end with [ ...")
 6 the flag left out of REMINT_CONSENT_FLAGS: FAIL w14s2_late_unlock_remint
   (no "the consent flags (" in the item)
```

**GREEN 2** (`52afdfe4`):

```text
Mutants (sandbox copy, own target dir, each run by exact name, each FAIL):
 1 role_why's list not updated: FAIL w14s2_role_unknown_text (left: "... (creator, heir, cosigner or helper) ...")
 2 the bare forms left out of the no-role list: FAIL w14s2_role_no_role_refusal
 3 the gift under the every-seat refusal: FAIL w14s2_role_gift_spends_today (left: "mr: heir bob's kit would hold every seat ...")
 4 the gift's note keeps the "list the hot child" clause: FAIL w14s2_gift_hot_child_note
 5 the gift `hot` check after `hot`'s --hot-child test: FAIL w14s2_role_gift_hot_refused (left: "... `hot` names no hot child: this run has no `--hot-child` ...")
 6 the heir's reason for a gift hot parent: FAIL w14s2_role_gift_hot_parent
 7 the duplicate keyed on the name alone: FAIL w14s2_role_multi_duplicate (left: "... for bob as gift: ...")
 8 an executor with letters not in the closing checklist's opening: FAIL w14s2_move_step2_executor_runs
 9 the epoch-0 warning keeps the heir's words: FAIL w14s2_gift_kit_notes_heir_forms_codec
10 an executor without letters read as a co-signer in the hot wallet note: FAIL w14s2_executor_hot_child_note
11 the seat-map tail keeps "heir bob's": FAIL w14s2_gift_spends_today_seat_map_tail
12 an executor with letters given the heir's checks: FAIL w14s2_executor_no_heir_checks (exit 1 where 0)
13 <role> as `Role::text`: FAIL w14s2_role_multi_duplicate_cosigner_token (left: "... as co-signer: ...")
```

**GREEN 3** (`1dbde73e`):

```text
Mutants (sandbox copy, own target dir, each run by exact name, each FAIL):
 1 the block after AT73 (the notes' last line): FAIL w14s2_refuges_block_text
 2 <m> over every seat of the path ("3 of @0 ..."): FAIL w14s2_refuges_block_who_forms
 3 one @i row per card seat, not the shape's: FAIL w14s2_iat_table
 4 "with <names>" the last such set in --role order ("with carol"): FAIL
   w14s2_alone_spend_table (left: "    alice | with carol, any time", ...)
 5 <reason> from every seat of S(p), not a minimal Q: FAIL w14s2_alone_spend_needs_line
   (names "root 1's plate, which regrows seeds B and C")
 6 one alone-spend row per (name, role): FAIL w14s2_role_multi_kits (left: 2, right: 1)
 7 a time lock not named: FAIL w14s2_refuges_block_time_lock
```

**GREEN 4** (`292d72b2`):

```text
Mutants (sandbox copy, own target; each run by its row's exact name; all FAIL):
 m1 `creator:` taken as the bare form: w14s2_role_trailing_colons, left "mr: no
    kit holds seed A: ..." right "mr: role alice=creator: a trailing `:` ..."
 m2 remedy written `--role NAME=creator:`: w14s2_role_no_creator_text, the line differs
 m3 bare creator parsed as Helper: w14s2_role_parse_codec, left ("alice", Helper)
 m4 one command `--letters F,H` with root 1's plate: w14s2_wregrow_two_roots
    (W-REGROW once: 0 vs 1) and _runs ("no `mr child` command 1 in: ... --letters F,H ...")
 m5 S(creator) without `--root-letters` seats: w14s2_wregrow_addendum, exit 1 vs 0
 m6 creator check before the role refusals: w14s2_wloud_order, last line
    "override: --accept-creator-cannot-spend" vs G12's text
 m7 AT4 without `--seeds "KIT_SEEDS"`: w14s2_at4_creator_other_refuge_runs, exit 1
    "mr: seat @0, letter A: no seed and no plate given" vs 0
 m8 the check in `create` only: w14s2_wloud_upgrade, exit 0 vs 1
 m9 the flag on `create` only: w14s2_upgrade_flag_accept_creator_cannot_spend, exit 2 vs 0
 m10 the stdout tables after the stored `--keys` line: w14s2_stdout_tables (positions 25 46 50 28)
 m11 texts grouped by kind (refuges 0, 2, 1): w14s2_wloud_wregrow_mixed_order, order differs
 m12 W-REGROW withheld from a refused run: w14s2_wloud_wregrow_mixed_order, stderr has 3 lines
```

**GREEN 5** (`fed98436`):

```text
Mutants (sandbox copy, own target dir, each run by its row's exact name, each
FAIL):
 m1 gift presets ordered gift, gift-solo, gift-tr, gift-solo-tr: FAIL
    w14s2_preset_menu (left "... 3of5-2heirs-tr, gift, gift-solo, gift-tr, gift-solo-tr: ...")
 m2 the suggestion line left at "(or 39,321,600 s)" (policy.rs; in this build
    SUGGESTED_DELTA_SECONDS feeds the min-delta refusal, not this line): FAIL
    w14s2_delta_default (no "the suggested delta is 52,560 blocks (or 31,536,000 s)")
 m3 the executor lock moved by --delta-blocks (block 1,286,280): FAIL
    w14s2_gift_preset_lag (no path 2 line at block 1,312,560)
 m4 an executor with letters given a helper's kit (no ms1 plate for its
    letters; the role kind alone does not decide the plate lines): FAIL
    w14s2_role_executor_kits (no "  ms1 plates: seed H")
 m5 AT52 keyed on Role::Cosigner alone: FAIL w14s2_at52_executor (AT52 count)
 m6 the gift under the every-seat refusal: FAIL w14s2_role_gift_no_every_seat
    (exit 1 "mr: heir dana's kit would hold every seat ...", 0 asserted)
 m7 the later-card heir plate check reads heir roles only: FAIL
    w14s2_gift_later_plate_check_runs (left [], right [the erin line])
 m8 no creator-and-another-token refusal: FAIL w14s2_role_creator_other_token
    (exit 0 for alice=cosigner:H, 1 asserted)
 m9 the closing checklist's opening kept as X's: FAIL w14s2_closing_checklist_new_roles
 m9b erin's line printed seedless: FAIL w14s2_closing_checklist_runs (exit 1
    "seat @1, letter H: no seed and no plate given", 0 asserted)
 m10 an executor's seat given T6's no-role form: FAIL w14s2_t6_new_tokens (no
    "a root makes no executor's seed" line; the no-role text instead)
 m11 the flag declared repeatable (overrides_with itself): FAIL
    w14s2_create_flag_accept_creator_cannot_spend (exit 0, 2 asserted)
 m12 the W-REGROW kit-notes copy in every kit: FAIL w14s2_wregrow_one_root
    (dana's notes hold it)
 m12b the command without --network: FAIL w14s2_wregrow_one_root_runs (exit 1, 0 asserted)
 m13 the unneeded flag refused: FAIL w14s2_wloud_flag_unneeded (exit 1, 0 asserted)
 m14 a bare creator given every seed's ms1 plate: FAIL w14s2_bare_creator_kit
 m15 AT4's seedless clause left out: FAIL w14s2_at4_bare_creator_runs (no clause)
 m16 AT53's helper form keyed on Role::Helper: FAIL w14s2_at53_bare_creator_runs
    (the line keeps --seeds "THEIR_SEEDS")
 m17 the first line keeps --seeds "SEEDS_YOU_HOLD": FAIL
    w14s2_closing_first_line_bare_creator_runs (left the seeds form)
 m18 G17 on any refuge with a lockless creator path: FAIL w14s2_g17_revocable
 m19 (mine, G16's recipient the first role listing the seat, the creator
    included): PASSES w14s2_wregrow_one_root, because RG1's bare creator lists
    no letter; the recipient rule is pinned by step 7's w14s2_gift_presets (its
    alice=creator:A leg, plan mutant "the first role listing the seat").
 m20 (mine, G16 after the refuge texts): FAIL w14s2_wregrow_one_root
```

**GREEN 6 (partial commit)** (`8ee5cf65`):

```text
Mutants (sandbox copy, own target dir, each run by its row's exact name, each
FAIL; scripts in /scratch/cache/w14s2-logs/g6):
 m1 a gift kit keeps its bag whatever the mode: FAIL w14s2_heir_card_gift_modes
 m2 the bag label keeps "for heir dana": FAIL w14s2_role_gift_kit
 m3 the plate check keeps `--keys` and its placeholders: FAIL
    w14s2_gift_root_plate_check_runs (no no-mk1-plate form item)
 m4 any executor taken as the target: FAIL w14s2_heir_card_executor_target
    (erin: exit 0, 1 asserted)
 m5 the label's `mr export` keeps `--keys THEIR_KIT_MK1_PLATES`: FAIL
    w14s2_gift_every_seat_recovery_runs (the export command differs)
 m6 the md1-copy lines in the heir's words: FAIL w14s2_gift_upgrade_md1_copy
 m7 the bag labels written with the bare name ("for heir bob:"): FAIL
    w14s2_role_multi_bag_lines
 m8 the no-plate form in rootrun only, chainrun unchanged: FAIL
    w14s2_gift_later_no_plate_check_runs (the line keeps `--keys ... DANA_BAG_MK1_PLATE`)
```

**GREEN 6 (closing commit)** (`a8765a21`):

```text
Mutants (sandbox copy with its own target dir, each run by the row's exact name,
each FAIL; scripts in /scratch/cache/w14s2-logs/g6 and g6b):
 m1 a gift kit keeps its bag whatever the mode: FAIL w14s2_heir_card_gift_modes
 m2 the bag label keeps "for heir dana": FAIL w14s2_role_gift_kit
 m3 the plate check keeps `--keys` and its placeholders: FAIL
    w14s2_gift_root_plate_check_runs (no no-mk1-plate form item)
 m4 any executor taken as the target: FAIL w14s2_heir_card_executor_target
    (erin: exit 0, 1 asserted)
 m5 = mA3 (the plan's mutant) the label's `mr export` keeps
    `--keys THEIR_KIT_MK1_PLATES`: FAIL w14s2_gift_every_seat_recovery_runs at
    holds(&label, export): no "`mr export MR1_CARD ... TIME`" in: (re-run on
    this head: fj1_common/mod.rs:930)
 m6 the md1-copy lines in the heir's words: FAIL w14s2_gift_upgrade_md1_copy
 m7 the bag labels written with the bare name ("for heir bob:"): FAIL
    w14s2_role_multi_bag_lines
 m8 the no-plate form in rootrun only, chainrun unchanged: FAIL
    w14s2_gift_later_no_plate_check_runs (the line keeps `--keys ... DANA_BAG_MK1_PLATE`)
 mA1 (option B's code) bag_label calls passphrase_clause(if no_plate { &[] } else
    { unkeyed }, "bag"): FAIL w14s2_gift_every_seat_recovery_runs at the label's
    ends_with(passphrase_tail("bag")) assert (w14s2_cli.rs:3393)
 mA2 the open line calls passphrase_clause(if keys.is_empty() { &[] } else
    { &unkeyed }, "kit"): FAIL w14s2_gift_every_seat_recovery_runs at the open
    line's ends_with(passphrase_tail("kit")) assert (w14s2_cli.rs:3443)
```

**GREEN 7** (`036fb56e`):

```text
Mutants (sandbox copy with its own target dir, each run by its row's exact name;
scripts /scratch/cache/w14s2-logs/g7), all FAIL:
 m1 `fixed` parsed as `epochs` (a value ignored): FAIL w14s2_shapes_fixed
    (left "override: --accept-creator-cannot-spend", right "mr: `--shapes` line 7
    (block 1): `fixed` takes no value: write the line `fixed` alone")
 m2 the bound off by one (40 refused): FAIL w14s2_shapes_name_refusals (exit
    left 1, right 0, the 40 × "x" run)
 m3 the name hashed into the shape (it moves the shape's delta): FAIL
    w14s2_shapes_name_not_on_card (the card strings differ)
 m4 <q> not reaching W-LOUD's refusal: FAIL w14s2_wloud_refused (left "mr:
    refuge 1 has no seat ...", right "mr: refuge 1 \"Bob's gift\" has no seat ...")
 m5 the flag left out of the re-mint consent list (create.rs's explicit insert
    removed): FAIL w14s2_wloud_flag (the re-mint item lacks the flag). My first
    m5 changed only REMINT_CONSENT_FLAGS (the array's entry); it PASSED, and is not
    the plan's mutant: create.rs's consent loop has `_ => false` for the flag, and
    the explicit insert (step 4's) is what puts it in the item, so the entry alone
    changes nothing a test can read. The insert removed is the plan's "left out of
    the re-mint consent list".
 m6 the block keeps a "shape <k>: " tag on its lines: FAIL
    w14s2_refuges_block_multi
 m7 <q> printed as ` ""` for a refuge without a name: FAIL
    w14s2_carry_over_no_names (the block reads `refuge 0 ""`)
 m8 = m19 (stop-2 item 6; <recipient> the first role listing the seat, the creator
    included; `.find(|x| held_by(card, &[x]).contains(&seat))`): FAIL
    w14s2_gift_presets at the `alice=creator:A` leg's whole-line count (left 0,
    right 1, "warning: refuge 0 is a single-key gift with no executor path: if
    dana's seed is lost before the date, nobody can spend it")
 m9 `upgrade --help` without the flag's line: FAIL w14s2_help_lines (left 0 times,
    right 1)
 m10 one warning for the run (the lowest refuge's): FAIL
    w14s2_wloud_flag_two_refuges (refuge 2's warning: left 0, right 1)
 m11 the length counted in bytes: FAIL w14s2_shapes_name_unicode_length (exit
    left 1, right 0, the 40 × "é" run)
```

**GREEN 8** (`7fdcbf25`):

```text
Mutants (sandbox copy with its own target dir, each run by its row's exact name;
scripts /scratch/cache/w14s2-logs/g8), all FAIL:
 m1 today's form kept in the checklist item (guard.rs): FAIL
    w14s2_extra_plate_check_one_seed_runs (left "  - run `mr verify MR1_CARD --network
    regtest --seeds \"EVERY_SEED_BUT_A\" --keys ...", right the same without --seeds)
 m2 today's form kept in the creator's "for seed <L>" line (kits.rs): FAIL
    w14s2_extra_plate_check_one_seed_runs (left "... --seeds \"\" --keys ...")
 m3 P3's reading (a one-seed card is one whose extra plates are of one seed; create.rs
    and kits.rs): FAIL w14s2_extra_plate_check_addendum_keeps_seeds_runs (the "for seed H"
    line loses `--seeds \"SEED_A\"`)
 m4 the Δ line's condition unchanged: FAIL w14s2_preset_delta_line_shapes_block (the
    "Δ = 52,560 blocks ..." line beside "delta: 26,280 blocks")
 m5 only_seed() always true past the first seat: FAIL
    w14s2_extra_plate_check_addendum_keeps_seeds_runs
```

m19 (G16's recipient the first role listing the seat): it survived `w14s2_wregrow_one_root` at step 5 (RG1's bare creator lists no letter), as GREEN 5 records; stop-2 Q2 pinned it to step 7's `w14s2_gift_presets`, whose `alice=creator:A` leg counts the exact whole line once. At GREEN 7 it FAILs there (left 0, right 1).

One mutant slip, my own: at step 7 my first m5 changed only the `REMINT_CONSENT_FLAGS` array entry and PASSED; that is not the plan's mutant (create.rs's consent loop has `_ => false` for the flag, and step 4's explicit insert is what puts it in the re-mint item, so the entry alone changes nothing a test can read). The plan's "flag left out of the re-mint consent list" is the insert removed; it FAILs `w14s2_wloud_flag`. GREEN 7's message says so.

## 6. Stops and their answers

- **Stop 1** (report `design/agent-reports/build-w14-stage2-stop-1.md`, `89accf50`): the stage 1 corpus-bytes test pinned files a stage 2 golden re-derives. Answer (architect w14s2-stop1, coordinator `agent-reports/architect-2026-10-29-w14s2-build-stop-1.md`): Q1 the `STAGE2` list and the `corpus_base.py` recipe (applied at `c435d082`, then in GREENs 2 to 4); Q4 the owner's late-unlock ruling, built as fold F (`0d7004f9`, `9f3b8918`) and step 1b (`3d41318d`, `fb8e036d`); items 5 to 8 at steps 4, 9 and the phase close. The final test count is 414 and BASE `c8789d3e5c5f209b8ef3009e1c15c108208c2248ca1beed078f17c8c6a14bedc`.
- **Stop 2** (`design/agent-reports/build-w14-stage2-stop-2.md`, `c2fdb78f`): a gift bag label that holds no mk1 plate: TRACE L7740 said the label holds no `--keys`; the spec's passphrase tail prints one. Answer (architect w14s2-stop2): option A, the tail prints and TRACE's phrase was the defect; the row's assertions, TRACE's Rule cell (three edits) and the comment were rewritten, mutants mA1 to mA3 added, and Q2: m19 is killed at step 7 by `w14s2_gift_presets`. Applied in `a8765a21` and `036fb56e`.

## 7. The plan's pre-n items used

- **pre-1**: the step 0 merge commit `d2c23a56` carries the renumber (E61 to E62).
- **pre-2**: toolkit master was `ef99021a`; step 9 re-grepped the chapter for each old text and used the new line numbers.
- **pre-3**: `mr vectors --out crates/mr-codec/tests/vectors` at the goldens that re-derive the corpus (golden 1, 2, 3, 4).
- **pre-4**: the toolkit's local route used the tag-built CLIs (`/scratch/cache/ci-tools/bin/{md,ms,mk}`) and a `mnemonic` built from the toolkit worktree with its own target dir.
- **pre-5**: `gh pr checks 120 -R bg002h/mnemonic-toolkit` shows 25 `pass` and 6 `skipping`, `manual` included (waited out in the foreground).

## 8. CHOICES

The first builder's five (quoted from its hand-back at stop 1, as resume brief 1 lists them):

- height_when itself returns the band;
- "estimated to open after the year 9999" for form P when both edges pass 9999 (the architect confirmed it follows from the spec, stop-1 Q2(a));
- the reorder refusal line keeps one date (confirmed, stop-1 Q2(b));
- Card::create in m15_offline gives preset runs --delta-blocks 65536 (identity vectors/GOLDEN pin it);
- the golden values were checked with a "d-oracle" tree plus python band recomputation, not hand-typed.

Resume 1's and resume 2's, quoted from their commit messages:

```text
fb8e036d (GREEN 1b): Builder choice: the hard tier fails with `Failure::fail(text)` from `guards`,
not a new `Error` variant (a variant needs a fixture in
`m9_guard_separators_error_display`, a test outside the list).

52afdfe4 (GREEN 2): Builder choices: gift wording of the `upgrade` md1-copy lines, the cardless
`--seat-lines` checklist line and the closing checklist's two lines is built
here (they read a gift role as an heir, plan GREEN 2); the bag labels and the
bag-serial line keep "heir" and take only the kit label until GREEN 6; a gift
`hot` refusal reuses `Error::RoleDuplicate` (a refusal of the role set that
carries its whole text), so no new `Error` variant needs a fixture in
`m9_guard_separators_error_display`.

1dbde73e (GREEN 3): Builder choices: a Quorum::Over path (past the signing-set cap with no k-of form)
is taken to need every key of the path to sign for the alone-spend test and its
`<m>`; the @i table's `<role>` is the role's token ("cosigner"), as TRACE prints
it; the kit-note block is recomputed per kit (the same lines in each).

ed36d534 (RED 4): - Fixture deviation (CHOICES): TRACE's QOHA (an addendum whose one block uses
  seat @1 only) leaves seat @0 an unused parent seat, which needs no key (spec
  s5d), so the row's second leg ("seat @0, letter A: no seed and no plate
  given") exits 0 there. The at4 row runs on QOHB: QOH's addendum with two
  blocks, shape 0 using @0 and @1 and shape 1 (v:pk(@1)) the creator-free
  refuge. Every output the row pins is TRACE's.

fed98436 (GREEN 5): Builder choices: `mr units --template-preset` keeps its help list (s11.2 *Help
lines* names create's, and the corpus_m3 preset vectors stay six: a corpus
change at step 5 is a stop); G16 is part of the W-LOUD refusal's stderr, first.
fed98436 (GREEN 5), the adapted mutants m2 and m4 and the surviving m19, as quoted in section 5.
```

Mine (resume 3):

- GREEN 6 (`a8765a21`): the test helpers `passphrase_tail(holder)` and `distinct_wsh_descriptors(stdout)`; the descriptors are read textually (after `"desc": "` to the next `"`, keeping the `wsh(` ones, sorted and deduplicated), as stop-2 item 1 (c) describes; the remedy test builds its arguments with `fj1_common::fill` then appends `--keys` and `--seat-check`.
- GREEN 7 (`036fb56e`): a `--shapes` line keeps its trailing whitespace (only the leading is dropped), so a `name` keeps it; the key/value split is the first whitespace character of any kind, as the other keys' (so `name<TAB>Family` names "Family"); block k of the file names and marks shape k (the way `gift_solo` is read), an addendum's `ch.shapes` the same; the duplicate-name check looks at earlier blocks of the same file only; the rows place a second `fixed` right after the first (line 8), a second `name` right after the first (line 2) and an unknown key in place of block 1's `fixed` (line 7); `w14s2_wloud_refused` asserts no "card:" or "  mr1" line for "no card on stdout".
- GREEN 8 (`7fdcbf25`): `KitCard::only_seed()` is the one reading both sites call (`kits.rs` line and `Unengraved::one_seed_card`, the architect's probe name); the preset's Δ line looks at shape 0's block only (plan section 3: S2 M-1, "as built"); the rows' bodies take the printed lines from the output (`line_with_prefix`) and the commands that type a verb run inside helpers (`qsg_typed`, `qsg_addendum`), because `trace-runs-check.py` counts a typed verb that reaches a variable as a retyped command (papercuts 2026-10-29); it flagged the changed jf4 test as UNLISTED, so RED 8 lists `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` "not printed" (a synthetic `Unengraved`; the commands it names are run by the one-seed row).
- Step 9 (toolkit `4948653c`): the chapter's new text is one subsection "Roles, refuges and gifts (W-14 stage 2)" in `mr create` plus a Conventions row "Dates", rather than edits scattered through the older prose; the old texts at the plan's hit table were each edited in place (help rows, the unknown-role quote, the re-mint note's two forms and consent order, the move's step (2), T6's no-role form, the date examples). Printed texts were checked against the built `mr`, not only the spec. An example's invented numbers (the far-slot and `mr current` examples) were recomputed with the band formula (570 s and 630 s per block) for the chapter's own tips. The AT21 "no seed here" text keeps "the creator's and the heirs' seeds" (stage 3 owns it; the build prints it).
- Step 10 (`b163ce71`): the Counts per phase row W14S2 counts 88 rows (the plan's 80 plus the 8 rows of the owner ruling's section); FOLLOWUPS `closed (GREEN n, sha)`; the "re-pinned test files" paragraph batch 3 added is not written (the plan's step 10 does not name it).

## 9. For the whole-diff reviewer

- Gate step 14 and the toolkit lint read flags only; the chapter's printed texts are the reviewer's (plan section 13). The new subsection's quotes were taken from the spec and checked against runs of the GREEN `mr`; the invented-number examples are marked in section 8.
- `scripts/trace-runs-rows.txt` gained one line, `["jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each", "not printed"]` (RED 8, with the reason in its message); `scripts/trace-runs-allowlist.txt` gained none.
- `/scratch/code/papercuts.md` has two new rows from this run.
