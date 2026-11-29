r4: 0C/0I/2M/1N

# Whole-diff adversarial review r4 (final) of mr PR #110, the TRACE runs lint

Reviewer: Opus 5.5. Brief: coordinator `briefs/review-trace-runs-lint-r4.md`. Head `b31c7053` (merges `origin/master`
dcdb7d3d; the merge changes no lint input: `git diff 67c10f17 b31c7053` touches no TRACE, test, `main.rs` or `scripts/`
file). Read-only; nothing tracked edited. Scratch: `/scratch/cache/review-trace-runs-r4-scratch/` (`logs/`, `tools/`,
`probes/`, `mut/`). Each lint run is one run, captured to `logs/`.

**Answer to the one question: yes.** The lint does what G1-G3 say. No listed "printed" row is judged to run when its test
runs none (38 run claims read, below). Every list and allowlist failure mode the claim names fails with the stated exit code.
CI runs both checks and fails red on a non-zero exit, and its path filters cover every input. The two Minors: three real
rows the list does not hold (an advisory miss, graded Minor by the end-state amendment), and list-mode paths the new unit
tests leave unpinned.

Head, run once (`logs/head-list.txt`): exit 0, "730 printed-command rows (listed "printed"): 128 run a printed command, 601
run nothing printed, 1 name a test not found; 602 misses: 0 new, 602 allowlisted; 0 stale allowlist entries; 20 rows listed
"not printed"; 0 stale rows entries; advisory check: 750 rows flagged (…), 0 not listed; 0 unparsed". This matches the
controller's figures.

## Mandatory checks

### 1. Mutation probes (copies of `base/` = `git archive HEAD` of the lint's inputs; `tools/probe.sh`)

| probe | mutation | exit | output |
|---|---|---|---|
| a1 | `m11_address_migrating_current_min_lead` runs `args("current", …)` in place of `printed_command(&l, "60")` | 1 | `NEW: TRACE L11140 m11_address_migrating_current_min_lead: runs nothing printed` |
| a2 | `printed_current_epoch` runs `mr(&["current", "--lead", lead])` in place of the printed words | 1 | `NEW: TRACE L5023 jf8_badv_m2_address_and_member_spell_days_and_take_them_back: runs nothing printed` |
| b | `["no_such_row_r4", "printed"]` and `["no_such_row_r4b", "not printed"]` appended | 1 | two `stale rows entry (no live TRACE row has this Test cell: …): [...]` lines |
| c1 | L11140 (listed "printed") duplicated | 1 | `UNPARSED: TRACE L11140` and `L11141 m11_address_migrating_current_min_lead: its Test cell is another listed row's too: give each row its own test` |
| c2 | L6248 (listed "not printed") duplicated | 1 | the same for L6248/L6249; "19 rows listed "not printed"" |
| d1-d6 | an unterminated pair; the same cell twice in one class (d2) and in both classes (d5); class "maybe"; `["x_y"]`; the list moved away | 2 each | `rows.txt:765: not a JSON [Test cell, …] pair: Expecting ',' delimiter …`; `… "m11_address_migrating_current_min_lead" is listed twice` (d2, d5); `the class is "printed" or "not printed", not "maybe"`; `not a JSON … pair`; `rows.txt: no such file: it lists the printed-command rows (definition 1)` |
| e | a copy of L11140 whose cell is `m11_address_migrating_current_network_main (r4 probe)` | 1 | `UNLISTED: TRACE L11141 m11_address_migrating_current_network_main (r4 probe) [hint, test]: looks printed and the rows list does not hold it: add ["…", "printed"] to scripts/trace-runs-rows.txt (then its test must run the printed command), or ["…", "not printed"] if the row is about no command mr prints` |
| f | L11137's test (allowlisted PIN) made to run `printed_command(&row_line(&o, 2), "60")` | 1 | `stale allowlist entry (the test now runs a printed command, or the row is gone or not listed "printed"): ["m11_address_migrating_current_network_main", "runs nothing printed"]` |
| g1 | L4048 (allowlisted PIN) moved to "not printed" | 1 | the same stale-allowlist line for `jf4_18_create_compromised_names_the_cheap_hot_wallet`; 21 "not printed" |
| g2 | g1, with that allowlist line dropped | 0 | nothing |
| g3 | L11140 (runs) moved to "not printed" | 0 | nothing |

**On (g):** the move is caught only through the row's allowlist entry. Once that entry is dropped (g2), or for a row whose
test runs (g3), nothing catches it. This is decision §2's design: the list decides, and a wrong "not printed" line is graded
C/I in review, as an allowlist entry is. Definition 1 says so in the header. **Not a finding.**

### 2. The 20 "not printed" rows: all 20 are right

I listed every PINNED hit each test reaches (`tools/why.py`, `logs/`), then read each test body for positive pins.
- **The 18 absence rows.** Every hit is a `lacks(…)` call or an `assert!(!t.contains(r))` loop over words that must not
  appear: "md encode", "md inspect", "mk encode", "mr verify", "mr root --letters", "re-mint it with `mk encode
  --origin-fingerprint …`", and `(`mk encode --policy-id-stub`.
  - What they pin positively is refusal text, the stub line, or a pointer `see "…" in `mr --help`` (`MIXED_HEAD`,
    `POINTER`). None is an `mr <verb>` command to run.
  - jf12's `` `mr repair` corrects up to 4 substitutions `` names the tool already being run.
- **L6248 and L6251 (fj1).** Each runs `Cmd::new("verify")` with inputs it types. `z_plate` (`fj1_read.rs:679`) types `mk
  encode` to mint a foreign plate that no kit prints. Neither test pins a printed command.

### 3. Selection (rows the list does not hold)

- **A random sample (seed 110).** I drew 24 of the 138 unlisted live rows whose Rule or Quote names a command: L319, L1306,
  L2350, L4123, L6231, L6233, L6244, L6246, L6249, L6253, L6260, L6265, L6594, L6615, L6620, L6621, L6630, L7025, L7054,
  L7062, L8478, L8853, L9901, L10104.
  - None pins a printed command. Their `mr <verb>` is the invocation the test types; L319's is the stub line.
  - L7054's test runs.
- **A targeted sweep.** Of the 3,376 unlisted live rows, 130 have a test that reaches a literal holding a command, within
  two calls (`tools/loose.py`). I read every one.
  - Almost all are mentions: "as in `mr repair`", `Usage: mr …`, the stub line, "`mr units` labels", kit-note prose.
  - **Three real rows, in M-1.**

### 4. Run claims: 38 of the 128 rows, read at the helper and at each call site

Every one executes text that the run's own output holds:
- `jf8_runprint.rs:388` `run_printed`, for L5298, L5303 and L5305-L5309: `spans(…)` of a kit or checklist line of `o`.
- `fi8_checklist.rs:183`, for L5943-L5946, L5948 and L5949: the `checklist(&o)` line.
- `kit_plate` (`jf8_e_pr67.rs:53`, `jf8_e_pr69.rs:202`), for L5435, L5439, L5440, L5447, L5449 and L5465: it uses
  `line_starting(o, "kit mk1 plate for seat @i: ")`.
- `follow_route`/`filled_route` (`fh_items.rs:795`/`:395`), for L5554-L5558: the refusal text `t`.
- `h_run`, for L6989, L6995 and L7048.
  - L7048 runs a copy it built with `format!`. `h_at` first asserts that the copy equals an output line byte for byte.
  - That shape is r2 M-2, already filed as a deferred minor.
- `at53_run`, for L6372 and L6375: `m.notes(kit)` of the create run.
- L5019 and L5342: `commands(&upgrade_clause(&o))`, the second through `mk_in_process`.
- L11140 and L11141: `row_line(&o, 2)`.
- L7117: `s_command(&o)`.
- L5023: `printed_current_epoch`.
- L7033: `backticked_command(procedure_page(…))` (see the design line at the end).

### 5. CI wiring: pass

- **The checks run, and a miss turns the job red.** `trace.yml`'s one job, "TRACE quote check", runs both test files and
  both checks. Each step is a single `python3` command, so a non-zero exit fails the job.
- **The path filters cover every input.** `push` and `pull_request` carry identical lists. Between them they cover every
  file the runs check reads:
  - TRACE, `scripts/trace-runs-rows.txt` and `scripts/trace-runs-allowlist.txt`;
  - the script and its tests;
  - `scripts/trace-quote-check.py`, which the script imports;
  - `crates/*/tests/**` (the script globs `crates/*/tests/**/*.rs`);
  - `crates/mr-cli/src/main.rs` (`check_verbs`).
- **No outside includes.** No test file `#[path]`-includes a file outside `tests/`.

### 6. Advice lens: no false PASS

| message | followed literally | result |
|---|---|---|
| UNLISTED, "printed" branch | the new row's test runs nothing (e2b) | exit 1, `NEW: … runs nothing printed` |
| UNLISTED, "printed" branch | the new row names no defined test (e4b) | exit 1, `NEW: … test not found: …` |
| UNLISTED, "not printed" branch | e3b | exit 0. This is the author's judgement, graded as decision §2 says |
| stale rows entry, "re-key" | renamed running row (i1 → i2) | exit 0; the row is judged and runs |
| stale rows entry, "re-key" | renamed PIN row, with its stale allowlist line dropped (i3 → i4) | exit 1, `NEW: … runs nothing printed`. "Drop" cannot re-key a debt; fails closed |
| stale allowlist entry, "drop its line" | f → f2 | exit 0; the test now truly runs |
| malformed list | d1-d6 | each message names the file and line, or the missing file |

A listed "printed" row with no test (probe h1, Test cell "—"): exit 1, `UNPARSED: TRACE L11141 —: its Test cell names no
test`. Every path to a pass that skips a row goes through an explicit "not printed" line.

## The decision's 5 answers: each sound, and the build matches

1. **A list keyed on the Test cell. Sound.** It reuses the allowlist's key, and a rename turns the old key stale. The build
   matches (probes b, c1, c2, d1-d6).
   - **The L3911 mark.** L3911 is unlisted and unflagged. Its only test is L3944's, which is listed and allowlisted, so the
     debt is recorded once.
2. **The advisory check fails on an unlisted flagged row. Sound.** The build matches (e, e3b).
   - At the head the flagged set equals the listed set: 750 = 750, and the difference is 0 both ways (machine-checked).
   - The 20 "not printed" rows are right (check 2).
   - The 4 `fh_7_pr67/69/70/71_*` rows (L5568-L5571) are listed "printed" and hold 4 allowlist entries, as decided.
3. **The seed. Sound.** The list equals the advisory's flagged set at the head; the allowlist holds 602 entries.
4. **The claim. Matches.** Header L14-32 equals decision §4 after whitespace normalisation (compared by script: True).
5. **Keep fold r5's test signal. Sound.** The build keeps it (464 rows flagged by their test). Its UNLISTED path in list
   mode is unpinned (M-2).

## r3's C-1 and I-1: both closed

- **C-1.** Every row in r3's table (L4048, L4303, L4320, L4469, L5255, L6968, L9744, L9903, L10736) is listed "printed",
  PIN and allowlisted, so it is judged. So are its "also" rows (L3377, L6629, L6936, L6937, L6942, L6953, L6959, L6964)
  and L1053.
- **I-1.** The closure-shadow skip is in `Crate._calls` (L854, L858-859). Mutant m14 removes it, and
  `ShadowTests.test_a_closure_call_is_never_taken_for_a_function_of_its_name` turns red. The head's verdicts do not change
  under m14, as r3 predicted. L5465 runs via `kit_plate`.

## Findings

### M-1 [PR, fold r5's test signal; inherited by the end-state seed] Three real rows pin a printed command and are unlisted

**Location.** `PINNED` (`scripts/trace-runs-check.py` L310-313), and the advisory check's Known limits (L196-209).

**The shape.** A literal whose backticked command has no argument before the literal ends. The test uses it as a line
prefix, or as a split pattern, to find a printed command line in mid-text:
- `"  (2) \`mr address "` (`jf6_items.rs:2197`);
- `": \`mk encode "` (`m13b_fold_review.rs:190`);
- `"…take its epoch from \`mr current "` (`jf6_items.rs:3820`).

PINNED reads a ticked command only when an argument follows it, and an unticked one only at the start of the text or of a
line. The Known limits do not name this shape. Measured: crates/*/tests hold 37 such literals (`tools/shape.py`).

**Real rows.** Each is unlisted and unflagged, its test runs nothing, and it has no entry:
- **L2444 `m13b_fold_paths_agree_everywhere`.** The Rule says "every `mk encode --origin-path` give the card's path".
  `mk_paths` reads each printed `mk encode` line's `--origin-path` and never runs one.
- **L4305 `jf6_s50_1_upgrade_sweep_print_carries_the_values`.** The test asserts that `upgrade`'s printed `(2) mr address
  …` and `(3) mr member …` lines carry the `--seat-check` values. It runs neither.
- **L4454 `jf6_r6_11_receivable_slot_keeps_the_current_line`.** The test asserts that the refusal keeps "take its epoch from
  `mr current …". It runs nothing. Its sibling L4052, which holds the same pointer, is listed "printed" and allowlisted.

**Also unlisted, and in scope only once the partial-advice FOLLOWUP is decided.** Six rows give partial-command advice:
- L322, L2104, L8870, L11126 and L11128: "pass `--accept-stub-mismatch` to `mr member` (`mr address`, `mr upgrade`) to use
  it";
- L5768: "run `mr member` with `--for-spend` and `--shape 1`".

Which partial-advice rows the lint governs is the question `trace-runs-lint-partial-advice-exact` (1) leaves open.

**Grade: Minor, by the end-state amendment.** The amendment grades an unlisted row, and an advisory miss, as Minor. The
RULES likelihood test does not apply: these rows exist on the head, so no unusual condition is needed. The fail-closed
condition does not hold either, because these rows pass unjudged. Under B3's original first bullet this would be I.

**Fix (filed, not built here).**
- **FOLLOWUP.** Add item (6) to `trace-runs-lint-known-limit-shapes`. Its text:
  - the shape: an advisory-check miss, a ticked command with no argument before the literal ends, used as a prefix or split
    pattern that finds a printed line mid-text (`"  (2) \`mr address "`, `": \`mk encode "`);
  - the rows: real unlisted rows L2444, L4305 and L4454;
  - the remedy: list them "printed" (their tests then run the printed lines), or add `r"|\`" + _CMD + r"\s*$"` to
    `PINNED`;
  - the measured effect of that extension at `b31c7053` (probe j1): it flags exactly 7 rows, L2442, L2443, L2444, L4305,
    L4454, L5446 and L5448; L5446 and L5448 run, and L2442 and L2443 are about kit notes.
- **Known-limits sentence.** Add it after "or unticked before a lowercase word": ", or ticked with no argument before the
  literal ends, a prefix or split pattern that finds a printed line mid-text (`"  (2) \`mr address "`, `": \`mk encode
  "`)".
- **Fixture.** `row_limit_pin_ticked_prefix_mid_text`: its test finds `"  (2) \`mr verify "` with `starts_with` and runs
  nothing. The fixture's test asserts that the row is not flagged today.

### M-2 [endstate] ListTests leaves two list-mode paths of G3 unpinned

**Location.** `scripts/test_trace_runs_check.py` `ListTests` (L945-1064) and
`test_a_printed_command_row_with_no_test_name_is_unparsed` (L1082).

Three injected mutants of the new code survive. Each was one run of the test file in `mut/<name>/`, giving "Ran 65 tests …
OK":
- **m7: the test signal no longer counts toward UNLISTED** (`if [w for w in why if w != "test"]`).
  - The one UNLISTED fixture, `row_pins`, is flagged by quote, hint and test together, so the mutant passes.
  - Decision §5 calls the test signal the "only guard against a forgotten listing", and 209 of the seed's rows were
    selected by it alone.
- **m6: NO_TEST is skipped when a list is given** (`elif not r.names and listed is None`).
  - The NO_TEST test calls `check(t, root)` without a list. Under the mutant, a listed "printed" row that names no test
    passes.
  - The real script is right: probe h1 exits 1.
- **m2: stale rows are computed against flagged cells only.** This mutant fails closed.

**Likelihood conditions.**
1. Every verdict on the head is right (probes h1, e, b).
2. No printed command fails.
3. The defect needs a later edit that splits a shared condition by list mode, missed in review.

**Not C/I.** No existing test is inert: deleting each line these mutants qualify turns a test red. The mutants add a
condition rather than remove code.

**Fix (filed).** Add three things to `ListTests`:
- (a) a fixture row flagged only by its test, unlisted, asserting `UNLISTED: TRACE L<n> <cell> [test]`;
- (b) `go()` on a listed `["—", "printed"]` row, asserting `its Test cell names no test` and exit 1;
- (c) in `test_a_listed_row_is_judged_whatever_the_advisory_check_says`, an assertion of "0 stale rows entries".

### N-1 [endstate] The summary's new figures are unpinned

- **Two figures can drift without a test failing.** m10 drops the "rows listed "not printed"" count and m13 stops recording
  flagged rows; both leave 65 tests OK.
- **Two more mutants survive.**
  - m5 accepts a same-class duplicate line, which is harmless because the reader keeps one entry per cell.
  - m8 has UNLISTED's advice name the test instead of the Test cell; the fixture cells equal their test names.
- **The head's figures are right.** I checked them independently: 20 "not printed" lines, and 750 flagged = 750 listed.

## Re-grade of deferred minors in touched text

The end-state fold changed no `deferred-minor` item's text: it restated `known-limit-shapes` (4)/(5) and closed
`marker-column`. I re-read r2 M-2's L7048: the copy is still asserted byte-equal first, so it stays Minor.

## Fold accounting

The previous round is the end-state decision `f0a58f2d` and fold `5bfe41d2`, authored by Opus 5.5 at xhigh.
- **From that fold: 1M/1N.** M-2 and N-1 come from its `ListTests` and summary line.
- **From earlier work: 1M.** M-1's shape comes from fold r5's test signal (`13d3b312`, Opus 5.5 xhigh). The end-state seed
  inherited it by taking the flagged set as the list.
- **From the merge: 0.** `b31c7053` contributes nothing.

## Design concern (ungraded)

Run verdicts are static, so a printed command that a test runs only when an optional tool is present still counts as run.
L7033 `fj3_proc_ms_encode_runs` runs `ms encode --phrase -` only when `tool_bin` finds an ms binary, and neither `.github/`
nor `ci/` sets `MR_REQUIRE_TOOLS`. On a runner without that binary, the row is "run" but executes nothing.
