# Plan: W14S2 S2 unlock order and epoch rules (spec §16)

Slim plan for one implementer (Sonnet, medium) in a git worktree off
`master` once PR 148 (the spec) has landed. Spec: `design/SPEC_refugium_mr1.md`
§16 (items 1-5, Build impact 1-9, 36 rows, 17 RED and 19 GREEN, plus the typed
row `w14s2s2_current_answer_boundary`), errata E68, API spec §3.9
(`current::Boundary`, `Answer.boundary`). The spec is closed; this plan decides
nothing a holder sees. Anything it does not decide is a STOP (Open questions).

This plan holds no code. Machine-readable parts are data files beside it:
`design/PLAN_w14s2_s2-edits.tsv` (the spec delta: exact old and new texts),
`design/PLAN_w14s2_s2-coverage.tsv` (spec sentence to row), and the rows tables
below (the gate reads the `w14s2s2_plan_` rows from them).

## Scope, landing and stacking

- One build PR on `build/w14s2-s2` in mnemonic-refugium, plus one PR in
  mnemonic-toolkit for the manual (step 8), then the pin bump in the build PR
  (`ci/toolkit-manual.rev`, as the repo CLAUDE.md says).
- This plan's own PR is a draft stacked on `spec/w14s2-s2` because PR 148 is
  still open when the plan is written; once 148 lands it is rebased on master.
- `mr` gains no flag (W103: no `--heir-seats`), so no GUI manual lockstep and
  no `flag_coverage.rs` change.
- Worktree not under `/tmp`; `$HOME/.cargo/bin` first in PATH; cargo 1.85.0;
  always `--locked`; `cargo nextest run`, never `--release`; capture each run
  once to a file and grep it.

## Steps, in order

0. **P0 preflight.** Read the repo `CLAUDE.md` and `AGENTS.md`. Run
   `bash scripts/plan-w14s2-s2-gate.sh plan` (green) and
   `export CARGO_TARGET_DIR=<a dir under /scratch for this worktree>`, then
   `cargo build --locked --bin mr && MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s2-s2-spec-gate.sh`
   (default mode: 17 RED fail, 19 GREEN pass on the unbuilt tree). Run `git fetch origin`, then record BASE as
   `git merge-base HEAD origin/master` and export it for the gate (`red` and
   `implementation` compare test files against it).
1. **P1 spec delta (one commit, text only).** Apply every row of
   `design/PLAN_w14s2_s2-edits.tsv` (T1 to T19; ids and meaning under "Minors
   decision"). Each old text occurs once and may span line breaks; each new
   text is inserted as given. Then `python3 scripts/plan-w14s2-s2-check.py
   edits post`, `MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s2-s2-spec-gate.sh`
   (default mode) still 17 RED / 19 GREEN, and the same with `--self-test`. The spec gate then reports 37 fixtures (T8a drops
   `CARD_ONE`); that is expected.
2. **P2 RED commit.** Add the tests and nothing that makes a RED row pass:
   - `crates/mr-cli/tests/w14s2s2_order.rs`: one test per CLI row (all 36 spec rows
     and the two CLI plan rows, `w14s2s2_plan_order_within_refuge` and
     `w14s2s2_plan_current_warning_place`), each named exactly by its row, each running the row's command as
     the spec prints it and asserting the row's checks verbatim. Add its
     `#[path]` line to `crates/mr-cli/tests/all.rs`
     (`every_test_file_is_listed` fails otherwise).
   - `crates/mr-codec/tests/w14s2s2_boundary.rs`: the typed row and
     `w14s2s2_plan_boundary_typed_legs`; add its line to
     `crates/mr-codec/tests/all.rs`.
   - Inline unit tests in the mr-codec source file that renders each text (the
     create line's ending in `kits.rs`, the `current` warning in `current.rs`):
     `w14s2s2_plan_ending_c_no_later_epoch`,
     `w14s2s2_plan_current_no_remedy_form`. `w14s2s2_plan_ending_b_no_boundary`
     goes in `crates/mr-codec/tests/w14s2s2_boundary.rs` against the ending
     renderer made `pub` in `kits.rs`: it is a printed row, and
     `scripts/trace-runs-check.py` reads only `crates/*/tests/`.
   - Compile stubs only, in production code: `current::Boundary` and
     `Answer.boundary: Option<Boundary>` always `None` (both `Answer`
     construction sites, `current.rs` L318 and L350), and one pure renderer per
     text above returning an empty string. Names are the implementer's.
   - TRACE: a new section "W-14 stage 2 S2: unlock order" with one row per
     test (36 spec rows, the typed row, the six plan rows), quotes as the
     repo's trace-quote check requires. `scripts/trace-runs-rows.txt`: the 13
     rows of Build impact 4 listed `printed`; `scripts/trace-runs-allowlist.txt`:
     their 13 "runs nothing printed" lines in a commented block naming FOLLOWUP
     `w14s2-s2-build-impact` item (4). `w14s2s2_plan_ending_b_no_boundary` is a
     printed-command row (partial-command advice): list it `printed` in
     `trace-runs-rows.txt` and add its "runs nothing printed" line in the same
     commented block, as an item of FOLLOWUP `w14s2-s2-build-impact` (4) that this
     plan adds by an edits-tsv row (T18, FOLLOWUPS add); that makes 14 lines in
     each file. T19 records the same row in spec Build impact 4. The three `*_advice_address_runs`
     tests put the printed epoch into their own `mr address` command and run
     it. A plan row is listed `not printed` only if the advisory check flags it.
   - Gate: `bash scripts/plan-w14s2-s2-gate.sh red`. Expected: every RED row
     (17 spec + typed + plan RED) FAILS once, every GREEN row (19 spec + plan
     GREEN) PASSES once, filters match the counts below, trace checks green.
3. **G1 order warning and note (Build impact 1).** Item 2 in `create` and
   `upgrade`, beside `reorder_verdict` (`guard.rs` L1656) with S9's clamp, S5's
   selection, S10's order, and the time-lock note. GREEN: the five
   `w14s2s2_order_*` RED rows plus `w14s2s2_plan_order_within_refuge`. Commit
   closes FOLLOWUPS item (1).
4. **G2 heir `after()` warnings (Build impact 6).** Item 3, `create` only.
   GREEN: `w14s2s2_heir_after_short_warns`, `w14s2s2_heir_after_time_warns`.
   Closes item (6).
5. **G3 boundary line and typed boundary (Build impact 7).** Item 4: the line
   in `create` and `upgrade` (S12 tie, S15 reached form, endings (a), (b), (c)
   from S21), `current::Boundary` and `Answer.boundary`. GREEN: the seven
   `w14s2s2_boundary_*` RED rows, the typed row, `w14s2s2_plan_boundary_typed_legs`,
   `w14s2s2_plan_ending_b_no_boundary` (and `_c` stays GREEN). Closes item (7).
6. **G4 `current` warning (Build impact 8) and the rulings (9).** Item 5 with
   keys-named paths, the remedy clause and its absence, S22's place. GREEN:
   `w14s2s2_current_no_seats_warns`, `w14s2s2_current_creator_after_no_seats_warns`,
   `w14s2s2_current_skips_passed_epochs`, `w14s2s2_plan_current_no_remedy_form`,
   `w14s2s2_plan_current_warning_place`. Closes items (8) and (9).
6a. **Re-expect (Build impact 3).** After G4, run
   `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast > "$LOG" 2>&1` once
   and grep that file; do not run the suite a second time for counts. Its failing tests, minus the 43
   rows, are the re-expect set. For each test in the set, compare expected with actual output. If the
   only difference is added lines matching the `re-expected` patterns, add them. Rewrite a snapshot with
   its suite's own writer (for `m13a_fold_r5`, `MR_R5_BASELINE_BIN="$CARGO_TARGET_DIR/debug/mr" cargo nextest run --locked -p mr-cli -E 'test(/(^|::)m13a_fold_r5_golden_create_unchanged$/)'`,
   an absolute path, as the test runs from `crates/mr-cli`; for any other failing `m13a_fold_r5_*_unchanged`
   test the same command with its name). The JSON baselines `fj1_base/{runs,cards}.json`, `fj2_base/runs.json`
   and `fj3_base/kits.json` are their folds' bases, each captured once at its fold's step (the capture
   tests' docs; `fj3_capture_kit_base` panics on any output with J3 lines), so they do not change:
   a guard over them that fails only by section 16's lines is re-expected by taking those lines out before it compares (`fj1_guard.rs` `s2_line`, `fj3_kits.rs`
   `g_unstage_s2`), and a snapshot re-expected here can fail such a guard, so read the gate's full run, not
   only `$LOG`. A kit vector `mr vectors --out` rewrites gains item 4's line as a new `notes` element; the
   gate's `re-expected` step checks that a JSON baseline keeps its key tree and only gains lines (a list of
   strings: elements) matching the patterns. A failing test with no writer (the insta `.snap` files under `snapshots/`
   and the `gs__` and `pe__` `.txt` files) is re-expected by hand-adding the lines. Then
   check that the diff only adds lines. Any other difference is a code defect: fix it in G1-G4. Commit
   every re-expectation in one commit. Subject: `re-expect: S2 lines in existing outputs`. Body: the set's
   failure lines copied verbatim from `$LOG`, and under each test the lines it gains. The same commit adds
   this sentence to the module doc of `m13a_fold_r5.rs` (L20-L24): 'Snapshots the W-14 stage 2 S2 build
   re-expected hold `8f00416`'s output plus only that build's added lines (its `re-expect:` commit).'
   If the set is empty, make no commit, and step 7's commit message says 're-expect set empty' and quotes
   `$LOG`'s summary line. Closes FOLLOWUPS item (3) once the gate's full run passes.
7. **Close the FOLLOWUPS items 2, 3, 4.** Item (2) (19 guards) is closed by the
   P2 commit's own GREEN result and re-run at G4; item (3) by step 6a and the gate's full
   suite; item (4) by the P2 TRACE and allowlist commit. Each item's line
   changes from `owed-to-build` to `closed` in the commit that earns it, and
   `python3 scripts/plan-w14s2-s2-check.py followups closed` passes at the end.
8. **Toolkit manual PR (Build impact 5).** In mnemonic-toolkit at
   `origin/master` when the build starts: `docs/manual/src/40-cli-reference/45-mr.md`
   gains the texts listed under "Manual lockstep". Run, in `docs/manual`, `make audit` with `MNEMONIC_BIN` (a `cargo build --bin mnemonic` of that
   checkout), `MD_BIN=md MS_BIN=ms MK_BIN=mk` (the versions the toolkit's `manual.yml` pins) and
   `FIXTURES_DIR` as that workflow passes them; at the toolkit root, `ci/doc-flag-lint.test.sh` with the
   same four `*_BIN`. Then bump `ci/toolkit-manual.rev` in the
   build PR to the toolkit PR's merge commit; the `manual-mr` job passes.
9. **Final gate.** Mutation gate `coordinator/scripts/mutation-gate.sh <worktree> <base>`
   before review, then `bash scripts/plan-w14s2-s2-gate.sh implementation`
   (all of CI, below), then the whole-diff review.

## Rows

Spec rows are the 36 in §16 and are run by exact name. Their expected output is
the spec's own text in the row block (the gate checks those blocks, and
`rows-in-tests` checks that each expected line is in the tests verbatim).
Wrong builds the 17 RED rows catch:

- `w14s2s2_order_late_deposit_warns`: prints h = A_j - O_i (one low), omits the
  thousands separator, or names spending path 2 (a wrong i).
- `w14s2s2_order_upgrade_warns`: warns in `create` only.
- `w14s2s2_order_inverted_at_tip_warns`: prints the deposit height instead of
  max(A_j - O_i + 1, tip), or lacks item 3's line beside it.
- `w14s2s2_order_tie_names_smallest_i`: names the largest i on a tie.
- `w14s2s2_order_time_lock_note`: prints no note, or the note without the
  warning, or the note for a refuge with no `after()`.
- `w14s2s2_heir_after_short_warns`: an off-by-one at the 65,535 bound, or the
  item 2 text in place of item 3's.
- `w14s2s2_heir_after_time_warns`: uses blocks, not seconds, or bound 65,535.
- `w14s2s2_boundary_create_line`: prints `--epoch 0` (the answered epoch) or
  e+1 computed without S21's skip, or a date from the estimate of the wrong height.
- `w14s2s2_boundary_upgrade_line`: no line in `upgrade`, or a different place.
- `w14s2s2_boundary_tie_smallest_i`: names the largest i on a tie.
- `w14s2s2_boundary_reached_inverted`, `_reached_short`, `_reached_capped`:
  print "estimated between" for a reached height, or the wrong date base
  (540 s per block from the tip), or lose the pointer after a reached form.
- `w14s2s2_boundary_create_line_skips_passed_epochs`: VX prints `--epoch 1`,
  i.e. a build that prints e+1 although B(1) is at or below the tip.
- `w14s2s2_current_no_seats_warns`: no warning, the remedy epoch e+1 without
  the S21 rule, paths named by the kit notes' numbers (`path 3`, not `path @3`),
  or the warning on stdout.
- `w14s2s2_current_creator_after_no_seats_warns`: restricts j to heir seats.
- `w14s2s2_current_skips_passed_epochs`: VX prints `--epoch 1`, a build that
  prints e+1.

The 19 GREEN rows (the `w14s2s2_order_*_silent`, `_tie_not_before`,
`_older_cap_refused`, `_no_after_no_note`, the six `w14s2s2_heir_after_*_silent`
and `_creator_silent`, the five `w14s2s2_current_*_unchanged`,
`w14s2s2_address_epoch_override_silent`, and the three `*_advice_address_runs`)
guard the opposite wrong builds: a warning on V or on a tie, a note without
`after()`, a warning for a two-person or creator path, a `current` answer, line
or exit status that moves with the boundary, an `address` warning for an epoch
past its boundary, and an advised epoch `address` refuses. They pass before and
after the build.

The typed row `w14s2s2_current_answer_boundary` (RED, mr-codec): on V's card at
height 371,179 and at 371,180, `--lead 30d`, `Answer.boundary` is
`Some(Boundary { height: 371180, path_i: 3, path_j: 4 })`. It catches a build
that sets the field only once the tip has reached the boundary.

Plan rows (cover spec sentences the spec rows leave unrowed; the gate reads
these lines):

| Row | Kind | Runs | Expected | Wrong build it catches |
|---|---|---|---|---|
| `w14s2s2_plan_order_within_refuge` | RED | `mr create VLS TIP INPUTS`, where VLS = `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(4224304)),or_i(and_v(v:pkh(@2),older(56940)),and_v(v:pkh(@3),after(373000))))))` (VS9 with the emergency key's time `older()` of VLT; the test writes it out in full) | stderr has, in this order, `warning: refuge 0: spending path 4 opens before spending path 3 for a coin deposited at height 323,000 or later: give path 4 an older() of at least 56,940 blocks to keep the order for every coin`, then `note: refuge 0: a spending path has a time lock, so mr checks the unlock order for every coin only between height after() and block older() locks`, then `warning: refuge 0, spending path 4: its after() opens 50,000 blocks after the tip, under 65,535, so it can open before an older() wait at mr's cap` | item 3 before the note, or the note before item 2 |
| `w14s2s2_plan_boundary_typed_legs` | RED | mr-codec test; each card is obtained by running `mr create` with the stated arguments, then `current::answer` at TIP, lead 30 days | VEB (`create VEB TIP INPUTS`): `Some(Boundary { height: 371180, path_i: 2, path_j: 4 })`; VNA (`create VNA TIP INPUTS_0`): `None`; the card of `create 'wsh(pk(@0))' TIP --preset none --seeds MS1_A --keys @0=REC_A0 --no-other-cards-on-these-paths --role alice=creator:A` (no epoch axis): `None`; `Boundary` is `Copy` (the test copies one and reads both) | tie by the largest i, `Some` with height 0 where there is none, a panic on a set with no epoch axis |
| `w14s2s2_plan_ending_b_no_boundary` | RED | mr-codec test (`tests/w14s2s2_boundary.rs`) of the create line's `pub` ending renderer for e' = 1 with no boundary | exactly: `, so for a coin deposited from then on pass \`--epoch 1\` to \`mr address\`` (with the backticks) | prints the "before block" and "follow `mr current`" clauses for an e' with none, or the clause with a made-up block |
| `w14s2s2_plan_ending_c_no_later_epoch` | GREEN | the same renderer with no e' | the empty string (the line ends at "after() date") | a dangling comma or ", so for a coin deposited from then on" with no epoch |
| `w14s2s2_plan_current_no_remedy_form` | RED | inline unit test of the `current` warning renderer for slot 0, epoch 0, B 371,180, keys @3 (j) and @2 (i), no e' | exactly: `if path @3 is an heir's: at slot 0, epoch 0 passed its boundary at block 371,180: a coin deposited now opens path @2 no earlier than path @3's after() date` (the `Answer.warnings` entry, without the "warning: " `mr` prints), and nothing after "after() date" | a trailing semicolon, or a remedy naming an epoch that does not exist |
| `w14s2s2_plan_current_warning_place` | RED | `mr current CARD_V AT_B --lead 200d` (the spec's CARD_V and AT_B) | stderr: the card-level lines first, then the line holding "passed its boundary", then the line holding "if this is an heir's path: at slot 0, path @1 opens 164 days" | the boundary warning after the `older()` warnings, or before the card's warnings |

The `BEYOND_HORIZON`-first leg of S22 has no fixture (it needs an answered
epoch beyond the heir's scan whose boundary the tip has reached); the build
tests it as a unit test of the warnings assembler if one exists, and the gate
does not cover it (listed below).

Counts the gate checks: spec rows 36 (17 RED, 19 GREEN), typed 1, plan rows 6
(5 RED, 1 GREEN), so RED set = 23 and GREEN set = 20, all 43 tests present.

## Tests that change

- Added: the three files and inline tests above, two `#[path]` lines in the
  two `all.rs` files, the TRACE section, 14 lines in each of
  `trace-runs-rows.txt` and `trace-runs-allowlist.txt`.
- Changed in P1: `design/SPEC_refugium_mr1.md` and `design/FOLLOWUPS.md` by the
  edits tsv only.
- Existing tests change only in step 6a's `re-expect:` commit, and only by
  added §16 lines (Build impact 3). The gate's `re-expected` step checks this
  and lists each file. The set is found by the run, not predicted. By reading,
  `m13a_fold_r5_golden_create_unchanged`'s `3of5_create` snapshot gains item 2's
  warning (refuge 0, paths 3 before 2, height 1,194,466, b 65,535).

## Open questions (STOP)

- None.

## Build impact to step map

1. Order warning and note: P2 rows, step 3. 2. Nineteen guards GREEN: P2 and
step 6. 3. Full suite, existing outputs re-expected by added lines: step 6a, step 7. 4. TRACE and
allowlists: P2. 5. Toolkit manual: step 8. 6. U9 warnings: step 4. 7. Boundary
line and typed field: step 5. 8. `current` warning: step 6. 9. Rulings S21,
S22: steps 5 and 6 and the plan rows. Each is `owed-to-build` in FOLLOWUPS item
`w14s2-s2-build-impact` and is closed by the step's GREEN commit.

## Minors decision (`w14s2-s2-spec-minors`)

Applied in P1 (each is a named text edit in the edits tsv, none changes what a
holder sees): T1 (6.5 months to 8 months), T2 (BIP-379 wording), T3a and T3b
(the "or later" withdrawal notes), T4 (the consensus tie sentence), T5 (the
heading adds W103), T6 (BIP-65 cite), T7a-c (member (e, s)), T8a and T8b (drop
the unused `CARD_ONE` fixture and its prose), T9 (Not-rowed list additions),
T10a and T10b (the advice is "an `mr address` command it types itself"), T11
("in the form"), T12 (upgrade "except <e'>"), T13 (`Path::keys_text`,
`paths.rs` L138), T14a and T14b (the no-remedy form in the manual list), T15
(helper `current_command_main`), T16 (a FOLLOWUPS note of what was applied and
what stays deferred). Everything else in the FOLLOWUPS item stays
`deferred-minor`, including the `<keys>` ambiguity between two paths with one
key set (the remedy epoch is right either way).

## Manual lockstep (toolkit `45-mr.md`)

- *Roles, refuges and timelocks (W-14 stage 2)*: item 2's warning and note,
  item 3's two warnings (create only), item 4's line with its reached form and
  its three endings.
- `mr upgrade`: item 2's warning and note, item 4's line.
- `mr current`: item 5's warning with and without its remedy clause, paths
  named by keys (the answer does not move), the boundary rule, the override by
  `address --epoch`.
- No flag changes: `mr current --help`, `cli-subcommands.list` and the
  flag-coverage check stay as they are. Run, in `docs/manual`, `make audit` with `MNEMONIC_BIN` (a `cargo build --bin mnemonic` of the toolkit
  checkout), `MD_BIN=md MS_BIN=ms MK_BIN=mk` (the versions the toolkit's `manual.yml` pins) and
  `FIXTURES_DIR` as that workflow passes them; at the toolkit root, `ci/doc-flag-lint.test.sh` (the
  mutation test) with the same four `*_BIN`.

## Gate

`scripts/plan-w14s2-s2-gate.sh plan|red|implementation` (committed, reuses
`scripts/w14s2-s2-spec-gate.sh`, `scripts/trace-quote-check.py`,
`scripts/trace-runs-check.py`):

- `plan`: no code fence in this file, the helper's self-test, coverage (every
  quoted spec sentence resolves, every spec row and plan row is covered), the
  spec delta unapplied (`edits pre`), the spec gate's default mode and
  self-test, row counts, trace checks.
- `red`: the `plan` checks minus `edits pre` (P1 is applied), plus compiled
  counts per set, every RED row fails once, every GREEN row passes once, and
  `allowlist`.
- `implementation`: `edits post`, spec gate `--built` (all 36 PASS), the counts,
  `rows-in-tests`, `re-expected BASE`, `allowlist`, `followups closed`, then CI:
  fmt, clippy `-D warnings`, `cargo nextest run --locked --workspace
  --all-targets --all-features --no-fail-fast`, doctests, `cargo doc`, the
  trace self-tests, `vendor-freshness`, the `decide` job's steps, and with
  `TOOLKIT_REPO` the manual lint (`manual-mr`) and `make audit`.

Shown RED once on unmodified master: `implementation` mode on the plan branch's
base fails its spec gate `--built` (17 rows fail), counts match 0 tests, and
`edits post` fails; the output is in the author's report.

Does not cover: that a test's assertions are right or that a failing RED row
fails for the reason it names; the `BEYOND_HORIZON`-first leg of S22; the
build's code and mutants (the mutation gate is separate); the toolkit's own
full CI and its `ci/doc-flag-lint.test.sh` unless `TOOLKIT_REPO` is set;
Windows and macOS CI; the regtest job (no Core here); the manual PDF;
independent review.
