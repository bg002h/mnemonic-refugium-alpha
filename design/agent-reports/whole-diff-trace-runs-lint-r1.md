r1: 2C/2I/2M/1N

# Whole-diff adversarial review r1: mr PR #110 (TRACE runs-nothing lint)

Independent reviewer, read-only. Branch `tools/trace-runs-lint`, head `f1a868ef` (code `de5ce2cf`), base `origin/master` 6b210222. Scope: the whole diff (the checker, its tests, its allowlist, `trace.yml`, `CLAUDE.md`) and the build report's claims. The PR's author is Opus xhigh. Every finding is tagged [PR], because this PR adds the lint. Probes ran on copies under `/scratch/cache/review-trace-runs-scratch/`; the worktree is untouched (`git status` is clean apart from this report).

**Answer to the one question: yes.** The lint lets through printed-command rows whose tests run nothing printed, with no allowlist entry, in two ways:

- **C1:** rows written in TRACE's own phrasing are never selected. At least 12 verified rows escape this way.
- **C2:** a retyped command counts as a run when it carries a printed value. Six rows on master pass this way.

The CI wiring is correct.

## Mandatory checks

### 1. Mutation probes

Each probe changes a scratch copy, then runs `python3 -I scripts/trace-runs-check.py`.

| probe | mutation | exit | output |
|---|---|---|---|
| a1 | L11139's test runs a retyped `mr(&["current", &one, …])` instead of `printed_command(…)` | **1** | `NEW: TRACE L11139 m11_address_migrating_current_canonical_strings: runs nothing printed` |
| a2 | as a1, but the card text in the retyped argv is cut from the printed line (`line.split('`')…`) | **0** | `… 0 new, 163 allowlisted; 0 stale …`: false PASS (C2) |
| a3 | as a1, but the test writes the command itself, ``format!("`mr current …`")``, then splits it on the backtick | **0** | the same line: false PASS (I1) |
| b1 | TRACE L11139 names `…_canonical_stringz`, a test that does not exist | **1** | `NEW: TRACE L11139 …_stringz: test not found: …_stringz` |
| b2 | the Rust test renamed, TRACE unchanged | **1** | `NEW: TRACE L11139 …: test not found: m11_address_migrating_current_canonical_strings` |
| c1 | an entry added for the running row `m11_address_migrating_current_chunked` | **1** | `stale allowlist entry (…): ["m11_address_migrating_current_chunked", "runs nothing printed"]` |
| c2 | the allowlisted `m11_address_migrating_no_rows_no_commands` made to run the printed line | **1** | `stale allowlist entry (…): ["m11_address_migrating_no_rows_no_commands", …]` |
| d3 | a new row quoting ``run `mr verify MR1_CARD …` ``, naming the pin-only `m11_verify_wrong_network_hint` | **1** | `NEW: TRACE L11147 m11_verify_wrong_network_hint: runs nothing printed` |
| d4 | a new row in TRACE's phrasing ("`export` prints the ready command stem" for `member --for-spend`), naming the pin test `m12_export_seating_labels` | **0** | `279 … 0 new`: the row is never selected, a false PASS (C1) |
| d1' | as d3, but naming the already-allowlisted `m11_address_migrating_no_rows_no_commands` | **0** | `280 … 164 misses: 0 new, 164 allowlisted`: hidden by an existing entry (I2) |
| e1 | `Sweep(SweepArgs)` added to `enum Command` | **2** | `…main.rs: mr's verbs are [… 'sweep', …]; VERBS in this script is [...]` |
| e2 | `Repair(RepairArgs)` removed | **2** | the same form, without 'repair' |
| e3 | `#[command(name = "check")]` put on `Verify` | **0** | the guard misses a clap rename (M1) |
| f2 | d3, plus one use of `crate::fj1_common::words` in `m11_verify.rs`; the stale line this causes dropped, as the lint says to | **0** | `280 … 118 run … 0 new` (choice 16 with C2, check 4) |

The shapes the brief named fail as required: a1, b1/b2, c1/c2, d3 and e1/e2. Their variants a2, a3, d4, d1' and f2 pass when they should fail.

### 2. Selection completeness

**Random sample.** 15 rows the lint does not select, drawn with seed 110: L11143, L2794, L6939, L8470, L4740, L1480, L3354, L3913, L5923, L1654, L5125, L4314, L5724, L633 and L4323. None of them pins a whole printed command. L4323 (a lock-up tail naming `--reorder-slot`) and L3354 (an heir's sweep advice) are flag or advice text only.

**Targeted sample.** Rows whose Rule says a command, stem, recipe or rerun is printed turned up the C1 rows.

**Allowlist sample.** 10 entries, drawn with seed 1101. Nine of them really run nothing printed: they pin text or run commands the test typed. They are `jf6_s50_12…`, `jf8_pr64_10…`, `jf7_r71_fingerprintless_plate_texts`, `fj3_destination_rule_lines`, `fj2_at32_last_line`, `fj1_succ_no_path_convention_then_runs` (it retypes `room_cmd`), `fj1_proc_page_heir`, `m12_export_history_rescan_rule_print` and `fj1_set_e_hi_owner_guardrails`. The tenth, `r5_1_export_spend_line_keeps_seed_beside_plate`, does run its printed spend line (M2).

### 3. Run claims: 13 of the 116 opened

**Genuine (7):** the executed text comes from mr's output. L5023 `jf8_badv_m2…` (`printed_current_epoch`); L6306 `fj1_add_at5_runs` (`span_args(&l3, "mr member ")`); L2478 `m13b_fold_r2_sweep_keys_for_unkeyed_only` (`step(&o, n)`); L11139 `…_canonical_strings`; L6958 `fj3_carriers_held_signer` (the printed rerun flag); L7018 `fj3_destroyed_remedies_run`; L5161 `jf8_c_r1_i1…`, where `follow_typed_line` runs the printed `mr verify`, though the lint reaches its verdict only through the seat-check values.

**Retyped (6):** each is judged a run, but the test typed the command (C2). L5066 and L5067 (`run("export", &card, &a)`, `jf8_pr64.rs:438/446/478`); L5113 (`run("verify", …)`, `jf8_pr64.rs:506`); L5163 (`mr(&args("verify", …))`, `jf8_c_r1.rs:266`); L7006 (`vec!["member".to_owned()]`, `fj3_at47.rs:1710`); L7052 (`m_rv_spend`, `fj3_member.rs:23`).

**Mixed (1):** L3362 `jf4_export_note_grep_extracts_calls` runs its `grep` from the test's own `const SCRIPT_NOTE` (`jf_items.rs:716`, split at `:768`). Its `sh calls.sh` step does run call lines mr printed (I1).

### 4. The blind spots (choice 17) and name-only resolution (choice 16)

**The blind spots only drop taint, so they cannot pass a row wrongly.** The real case, `jf4_regtest_printed_scan_call_runs`, stays allowlisted. A third shape is not named in the header: a pattern whose backtick is not its first character, such as `l.find("must run `")` (`jf8_c_r1.rs:86`), or a line found by a prefix that is not a command, such as `spend_lines`, which takes the line after `"spend line of "` (`pr43_journeys_r5.rs:921`). This third shape only causes false FAILs (M2).

**Name-only resolution can pass a row wrongly when combined with C2** (probe f2). Once `m11_verify.rs` names `crate::fj1_common`, `fx.plate(0)` resolves both to `m11_common::plate`, which computes the plate, and to `fj1_common::plate`, a SOURCE. The computed plate then taints a typed `mr verify …`, and two pin rows become "runs": L11147 (new) and L1281 `m11_verify_vec_heir_kit_passes`, whose entry the lint then calls stale and says to drop.

The same mix occurs in real files: `fj1_add.rs`, `fj1_kits.rs`, `fj1_read.rs` and `fj1_succ.rs` import `fj1_common` and `m11_common` or `m13b_common`, with 5 to 45 `.plate(` calls each. No running row on master depends on a call whose candidates differ in status (226 callers checked). C2's fix closes f2.

### 5. CI wiring: correct

The steps "Runs-checker tests" and "Printed-command rows run what they print" belong to job `trace-quotes` ("TRACE quote check"). Each is a single-command `run:`, so a non-zero exit fails the job: the check exits 1 on a miss and 2 on read or verb errors, and `unittest.main()` exits 1 on a failure. The push and pull_request path filters cover every file the check reads: TRACE, the script, the `trace-quote-check.py` it imports, the allowlist, `crates/*/tests/**` and `crates/mr-cli/src/main.rs`. Builder claims, machine-checked: 27 tests OK; 279/116/163 rows; 130/156/29 by signal; 163 entries, all "runs nothing printed"; 179 of 4,214 tests reach a flow; no TRACE row or test changed.

## Critical

### C1 [PR] Definition 1 misses printed-command rows written in TRACE's own phrasing

**Location.** `scripts/trace-runs-check.py`: `COMMAND` and `HINT` (L122-136) and `select()` (L162-173). The header's claim at L10-11 that the check "over-selects a little rather than miss" is false.

**Failure scenario.** TRACE names verbs bare, in backticks (`` `member --for-spend` prints … ``), and says "command", "stem", "recipe", "rerun" or "call" rather than "hint", "advice" or "remedy". The quote signal needs `mr <verb>` in the Quote cell. The hint signal needs `mr <verb>` and a HINT word in the Rule cell. Rows in the house style meet neither, so they are never selected. Probe d4 (a new row in that phrasing, with a pin test) exits 0.

**Verified on master.** Each row below has a Rule that says a command is printed, a test the lint's own definition 2 judges pin-only, and no allowlist entry:

L1472 `m12_export_seating_labels` ("ready command stem for `member --for-spend`"); L3368 `jf9_export_stems_network_given_seeds` ("stem: mr member MR1_CA…"); L3599 `jf2_22_for_spend_policy_recipe_names_policy` (step (4) names `mr member … --for-spend --as policy`); L3687 `jf2_s5_forspend_recipe_runnable_commands` ("the recipe's steps are commands"); L3884 `jf3_mv_current_open_row_says_keep_funds_off_slot0` ("each qualifying row's `mr current` command"; the test only pins `row 2: `mr current …`); L5013 `jf8_pr64_9_keyed_upgrade_prints_each_seats_command_filled_in`; L5214 `jf8_d_r8_3_for_spend_recipe_steps_keep_the_seat_check_values` ("every `mr member` command of the recipe"); L5762 `fi_shapes_shape_flag_on_every_k2_line` ("exactly 2 runnable commands, `mr current` …"); L9752 `pr43_member_compromised_cheap_hot_line` ("the same scan command, this run's tip filled in"); L10738 `pr31_create_typed_letter_names_seat_key_check` (names `mr verify --network <net> --seeds …`); L11137 `m11_address_migrating_current_network_main` ("row 2: `mr current <card strings> --network main …`", while its siblings L11139 and L11146 are selected); L4137 and L4138 `jf5_6b_*` ("`create`'s / `member`'s cheap-wallet command fills …").

**Borderline, for the owner.** The partial-command hints "rerun with `--flag`" at L797, L1064, L1344 and L10830 are all pin-only and unselected.

**Fix text.** In `select()`, the hint signal also accepts a backticked verb in the raw Rule cell, and HINT gains the house words:

```python
BARE_VERB = re.compile(r"`(?:" + "|".join(VERBS) + r")\b")
HINT = re.compile(
    r"\b(?:hints?|advice|remed(?:y|ies)|next step|way out|lead|commands?|stems?|recipe|re-?run|calls?)\b"
    r"|printed command|prints? (?:the|a|its|one) (?:[\w-]+ )?command",
    re.I,
)
    rule_raw = cell(cells, "Rule", "Behaviour")
    rule = tqc.norm(rule_raw)
    if (COMMAND.search(rule) or BARE_VERB.search(rule_raw)) and HINT.search(FLAG.sub("", rule)):
        why.append("hint")
```

**Measured on master.** The fix selects 119 more rows: 12 run, 106 are pins and 1 names a test not found. The allowlist grows from 163 to 270 entries. It over-selects some fixture rows that describe their own input ("A's command …"), which the brief allows.

**Also add** a unit-test row in this phrasing, with a pin test, which must FAIL. The owner may narrow the word list, provided every row listed above stays selected.

### C2 [PR] A retyped command counts as a run when it carries a printed value

**Location.** `Crate._stmts`, `_taint` and `_flows` (L499-575), and the header's SOURCE text (L38-48). The header says "A command the test typed itself, equal to the printed one or not, is not a run"; the code does not keep that rule.

**Failure scenario.** The taint follows values, not commands. Text from any backticked span taints whatever it reaches: a seat-check value (`kit_values`, `seat_checks`), or a kit plate (`fj1_common::plate`, through `mk_line`'s backtick find, even though choice 8 excludes `plate_of`). The test passes once that taint reaches an EXEC call, even when the test typed the verb and every flag.

**Six rows pass this way on master, with no entry:**

L5066 and L5067 (an open heir's or executor heir's note "run as printed") type `run("verify", …)` and `run("export", &card, &a)`; only the `--seat-check` values come from the notes. L5113 (a co-signer's checklist line "run as printed") pins the line against the hand-written `cosigner_line(false)` and retypes `verify`. L5163 types `mr(&args("verify", …))`. L7006 types a `member` closure (`fj3_at47.rs:1710`) around `od.plate(0)`, and L7052 types `m_rv_spend` (`fj3_common/mod.rs:358`) around `rv.plate(1)`.

Probe a2 (a retype that carries the printed card text) and probe f2 both exit 0.

`fj3_common::rv()` (mod.rs:219) is FLOW only through this path. Any new test that calls `rv()` therefore passes, whatever it pins.

**Fix text.**

1. Keep the unmasked body on `Fn` as `raw`, sliced at the same `j:k+1` as `body` (`mask` keeps offsets).
2. In `_flows`, skip any sink whose span in `raw` holds a typed verb:

   ```python
   TYPED_VERB = re.compile(r'"(?:' + "|".join(map(re.escape, VERBS)) + r')"')
       for lo, hi, recv in sinks:
           if TYPED_VERB.search(f.raw, lo, hi):
               continue  # the verb was typed: a retyped command, whatever values it carries
   ```

   Measured on master: running rows fall from 116 to 112. Exactly L5066, L5067, L5113 and L5163 flip, and all four are retypes.
3. L7006 and L7052 type the verb one level down. Apply the same check to the body of the EXEC closure or callee that the sink calls, or list both rows in this PR's allowlist (this PR is the one that writes it).
4. Add a fixture `row_typed_verb_printed_value`, `mr(&["verify".to_owned(), printed(&out(&o), "mr verify")])`, which must FAIL.
5. State in the header and in the report that a printed value inside a typed command is not a run.

## Important

### I1 [PR] Text the test wrote itself counts as printed text

**Location.** `Crate._src` (L518-524), with SRC_TICK and SRC_WORD.

**Failure scenario.** A SOURCE is any backtick or command-word search, whatever it searches. In probe a3 the test writes ``format!("`mr current {one} …`")``, splits it on the backtick and runs it; the lint exits 0. The real precedent is `const SCRIPT_NOTE` at `jf_items.rs:716`, split by `note_commands` (`:768`): row L3362 runs its `grep` from that constant.

**Fix text.** In `_src`, a SRC_TICK or SRC_WORD match counts only when its receiver is not an UPPER_CASE constant, not a string literal, and not a variable that the same function binds to a literal, a `format!` or a `concat!`.

Measured, the UPPER_CASE part flips only L3362. That row's `sh calls.sh` step does run mr's call lines, through a file, so the implementer decides between listing L3362 in the allowlist and naming that part as a limit. Add probe a3's shape as a fixture that must FAIL.

### I2 [PR] An allowlist entry hides a new row that names the same test

**Location.** `check()` and `main()` (L646-658, L736-738). An entry's key is the Test cell plus the cause, and nothing checks that a key is unique.

**Failure scenario.** Probe d1' adds a new printed-command row that names the already-allowlisted `m11_address_migrating_no_rows_no_commands`. The lint exits 0 with "0 new, 164 allowlisted". So the new row is never forced into the open, although CLAUDE.md says such a PR "makes the test run the printed command".

Today no two selected rows share a Test cell. Among the non-retired Quote rows, only one Test cell is shared.

**Fix text.** In `trace_rows()`, after `rows` is built, mark as UNPARSED (not listable) every printed-command row whose Test cell another printed-command row also has, with the message "its Test cell is another printed-command row's too: give each row its own test". This adds no entries today. Add a unit test with two rows that share one allowlisted test, which must FAIL.

## Minor

**M1 [PR] The verb guard misses clap renames and aliases.**

Probe e3 (`name = "check"` on `Verify`) exits 0, and `check_verbs` returns without checking when main.rs is absent (L604-605). Unusual conditions: (1) no variant has `name =` or `alias` today; (2) a rename would also need TRACE rows in the new spelling before selection changes. Fix: raise `VerbsError` on any `name =` or `alias` in an `enum Command` attribute, and when main.rs is missing.

**M2 [PR] A third blind spot is not named, and the allowlist overstates the rows owed a run.**

`r5_1_export_spend_line_keeps_seed_beside_plate` (`pr43_journeys_r5.rs:965`) runs its printed spend line (`spend_lines` L921, `run_spend` L1010), yet it is listed as "runs nothing printed". It fails closed, so there is no false PASS. Fix: name the shape in the header's blind-spot sentence ("a pattern whose backtick or command word is not its first character, or a line found by a prefix that is not a command").

## Nit

**N1 [PR]** The report's choice 8 says "201 against 174". At the head, 179 tests reach a flow, which the report's own "The numbers" section also says.

## The 17 choices, graded only for false-PASS risk

| # | verdict | what it lets through |
|---|---|---|
| 1 | **unsafe** | C1: L1472, L3884, L9752 and the other rows listed there |
| 2 | safe | the 17 F/A/V rows with a command in the quote are synopses, algorithms and procedure-step vectors (L1512, L1519); none prints a command |
| 3 | **unsafe** | bare-verb rows (C1); clap renames (M1) |
| 4 | safe | every skipped row today has a Rule starting `**RETIRED` or a Test cell "(retired)". Shape: a live row with "**RETIRED" in any cell |
| 5 | **unsafe** | the definition is right, but the code does not hold it: C2, I1 |
| 6 | **unsafe** by design | a test that runs one printed command and pins the row's own. Instance: any test that calls `fj3_common::rv()` (6 tests reach it, each with its own flow). C2's fix removes this instance; the rest is the owner's call |
| 7 | safe | all four `*_in_process` functions are real models. Shape: any helper given that name |
| 8 | **unsafe** through taint | `plate_of` is excluded, but its result still taints: C2 (L7006, L7052) |
| 9 | safe | fails closed (not found) |
| 10 | safe | 0 entries; each key names its cause |
| 11 | **unsafe** | I2 |
| 12 | shape | a Test cell naming a pin test and an unrelated running test; 0 such mixed rows today. Owner's call |
| 13 | not enforced | see the design line below |
| 14 | safe | verified (check 5) |
| 15 | safe | verified (check 5) |
| 16 | **unsafe** with C2 | probe f2. Once C2 is fixed, only a name-colliding SOURCE helper that returns a command could cause it, and that is only constructible |
| 17 | safe | it under-accepts only; incomplete (M2) |

**Design concern (ungraded).** "Only shrinks" is a rule the tool does not check. `--write-allowlist` adds entries silently, and a changed row keeps its entry, as in the quote checker it copies. A CI step that compares the allowlist with the base branch's copy would enforce the rule.
