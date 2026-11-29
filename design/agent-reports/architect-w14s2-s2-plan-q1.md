architect w14s2-s2-plan-q1: 3 answered; 1 prior ruling changed
**⚠ Important (the Q1 contradiction itself, resolved below by A2; no new Critical or Important)**

Inputs: worktree `/scratch/cache/w14s2-s2-plan` at 59559fc6 (read only). Spec §16 items 1-4
(`design/SPEC_refugium_mr1.md` L37096-L37290), *Tests that change* (L37818-L37826), Build impact 3
(L37840-L37842); FOLLOWUPS `w14s2-s2-build-impact` (3) (`design/FOLLOWUPS.md` L6822); plan L179-L200;
helper `scripts/plan-w14s2-s2-check.py` `cmd_base_tests` (L282-L290); test
`crates/mr-cli/tests/m13a_fold_r5.rs` L433-L444 with `unchanged()` L343-L391; snapshot
`crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt`. I built nothing and ran no tests (the brief
says compute, do not build). The values below come from the spec's rules applied to the snapshot.

## A1. Is the prediction right? The test fails, but for a reason the author did not give

The test fails. The author's mechanism is wrong on both counts. `m13a_fold_r5_golden_create_unchanged`
does compare stderr (`unchanged("3of5_create", …, None, true)`, L441). The snapshot's stderr today is one
line (L232-L233: "warning: slot 0 ends at epoch 9,488 …").

The facts from the snapshot: the template is `or_d(thresh(3,…),or_i(and_v(v:pkh(@5),older(65535)),and_v(v:pkh(@6),after(1260000))))`
(L3). The tip is 1,000,000 (L6) and the earliest epoch is 0 (L23), so E = 0. Spending paths 1, 2 and 3
are the thresh, @5 `older(65535)` and @6 `after(1260000)` (L145-L147). The roles are
`--role alice=creator:A,B,C,D,E,F,G` (L97), so nobody holds an `heir` role.

- **Time-lock note (item 2, *Time locks*): none.** The note needs an `after()` and at least one time
  lock. 65535 is below `1 << 22`, so `older(65535)` is a block lock. 1,260,000 is below 500,000,000, so
  `after(1260000)` is a height lock. The refuge has no time lock, so it prints no note.
- **Item 4's line: none.** Item 4's `create` boundary needs j to be "an heir path … The heir paths are
  item 3's in `create` and `upgrade`" (L37218-L37223). Item 3 counts a path as an heir path only when "one
  person holding an `heir` role can spend alone" (L37171-L37173). Alice is the creator, so the refuge has
  no heir path, no boundary and no line. The author's 1,194,465 is A_j − O_i, but it is never printed.
- **Item 3: none** (it has no heir path).
- **Item 2's warning: yes, one line.** Path j = 3 has A_3 = 1,260,000 and O_3 = 0. Path i = 2 has
  O_2 = 65,535 > 0, and A_2 is absent, so (2, 3) qualifies (L37112-L37114). For i = 1, O_1 = 0 is not
  greater than O_3, so (1, 3) does not qualify. h = max(1,260,000 − 65,535 + 1, 1,000,000) = 1,194,466
  (computed: `python3 -c "print(1260000-65535+1)"` gives 1194466). b = 65,535. The refuge has no name, so
  q is empty. Predicted added stderr line, derived from the rules and not run:
  "warning: refuge 0: spending path 3 opens before spending path 2 for a coin deposited at height 1,194,466 or later: give path 3 an older() of at least 65,535 blocks to keep the order for every coin".

So the contradiction the author found is real. Item 2 alone breaks this snapshot. The plan's Q1 paragraph
(L189-L200) gives the wrong reason; A2 replaces that paragraph (Minor 1).

## A2. Ruling: re-expect by added lines only, in one named commit, machine-checked where it can be

**Answer.** Build impact 3 drops "not re-expected". An existing test whose expected output gains only
§16's new lines is re-expected by adding exactly those lines. All of those changes go in one commit with
the subject `re-expect: S2 lines in existing outputs`, and that commit's message names each test. Any other
failure is a build defect and is fixed in the code. The plan's `base-tests` step becomes `re-expected`:
- it fails on any deleted or renamed existing test file;
- it fails on any change to an existing test file made outside a `re-expect:` commit;
- in `crates/mr-cli/tests/snapshots/`, it fails on any removed line, or any added line that matches none
  of the five patterns below;
- it lists every re-expected file by path.

**Why.** As written, item 3 cannot be met. "Passes with no other test changed" plus "is reported, not
re-expected" leaves a red suite, and a red suite blocks (Severity: "A red suite is itself blocking"). The
only other way out is a STOP the brief forbids. That makes the self-contradiction an unmet guarantee, so
Brian's text has a C-class defect and the replacement applies (standing brief, *How you decide*). The
replacement keeps the clause's purpose: no re-expectation goes unseen, and no other change hides behind
one. "Reported" becomes the commit message plus the gate's list, and "not re-expected" becomes "added
lines only".

Fewest steps: the whole surface fits in one commit and one gate step. Snapshot additions are
machine-checked line by line, so a reviewer reads one diff. Re-expected `.rs` assertions, if any, are in
the same commit and the gate flags them as not machine-checked. Listing tests by name in the plan is
rejected: nobody can list them before the build runs (A3), and a hand list would go stale.

**Spec delta.** Three rows are appended to `design/PLAN_w14s2_s2-edits.tsv`, all of kind `replace`, with
old and new as below. I checked that each old text occurs once: the counts of "does not re-expect it" and
"reported, not re-expected" were 1 each, and no existing T-row touches these texts. `edits pre` reads its
count from the tsv, so it needs no constant change.
- T17a SPEC old: `` `cargo nextest run --locked` passes with no other test changed; any test whose stderr gains a warning or note, or whose `create` or `upgrade` stdout gains item 4's line, is reported, not re-expected. ``
  new: `` `cargo nextest run --locked` passes. An existing test changes only where its expected output gains this section's lines (item 2's warning or note, item 3's warnings, item 4's line, item 5's warning) and nothing else: it is re-expected by adding those lines, in one commit that changes only such tests and names each one; a test that fails for any other reason is a build defect, fixed in the code and never re-expected. ``
- T17b SPEC old: `` None by this section's text. Item 5 leaves every `current` answer as today, but adds its warning to any `current` run whose answered member's value is at or below the tip, and `create`/`upgrade` print item 4's line for every refuge with a boundary: the build lists and reports each test whose stderr gains a warning or note or whose stdout gains item 4's line, and does not re-expect it (Build impact (3)). ``
  new: `` None but by added lines. Item 5 leaves every `current` answer as today, but adds its warning to any `current` run whose answered member's value is at or below the tip, `create`/`upgrade` print item 4's line for every refuge with a boundary, and item 2's warning or note and item 3's warnings reach any existing run whose refuge meets their conditions: an existing test whose expected output gains only these lines is re-expected by adding them, in one commit that names it (Build impact (3)). ``
- T17c FOLLOWUPS old: `` `cargo nextest run --locked` passes with no other test changed; each test whose stderr gains a warning or note, or whose `create` or `upgrade` stdout gains the boundary line is reported, not re-expected ``
  new: `` `cargo nextest run --locked` passes; an existing test whose expected output gains only §16's lines (item 2's warning or note, item 3's warnings, item 4's line, item 5's warning) is re-expected by adding them, in one `re-expect:` commit that names each such test, and any other failure is fixed in the code ``

**Plan edits** (`design/PLAN_w14s2_s2.md`):
1. Insert a new step 6a between steps 6 and 7. Text:
   "6a. **Re-expect (Build impact 3).** After G4, run
   `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast > "$LOG" 2>&1` once
   and grep that file; do not run the suite a second time for counts. Its failing tests, minus the 43
   rows, are the re-expect set (A3). For each test in the set, compare expected with actual output. If the
   only difference is added lines matching the `re-expected` patterns, add them. Rewrite a snapshot with
   its suite's own writer (for `m13a_fold_r5`, `MR_R5_BASELINE_BIN=target/debug/mr` on that test), then
   check that the diff only adds lines. Any other difference is a code defect: fix it in G1-G4. Commit
   every re-expectation in one commit. Subject: `re-expect: S2 lines in existing outputs`. Body: the set's
   failure lines copied verbatim from `$LOG`, and under each test the lines it gains. The same commit adds
   this sentence to the module doc of `m13a_fold_r5.rs` (L20-L24): 'Snapshots the W-14 stage 2 S2 build
   re-expected hold `8f00416`'s output plus only that build's added lines (its `re-expect:` commit).'
   If the set is empty, make no commit, and step 7's commit message says 're-expect set empty' and quotes
   `$LOG`'s summary line. Closes FOLLOWUPS item (3) once the gate's full run passes."
2. Step 7: replace "item (3) by the full suite (Q1 first)" with "item (3) by step 6a and the gate's full
   suite".
3. *Tests that change*, third bullet: replace it with "Existing tests change only in step 6a's
   `re-expect:` commit, and only by added §16 lines (Build impact 3). The gate's `re-expected` step
   checks this and lists each file. The set is found by the run, not predicted. By reading,
   `m13a_fold_r5_golden_create_unchanged`'s `3of5_create` snapshot gains item 2's warning (refuge 0,
   paths 3 before 2, height 1,194,466, b 65,535)."
4. Delete *Open questions* Q1 (L189-L200). In the Build impact map, item 3 becomes "step 6a, step 7".
5. Gate and helper: rename `base-tests` to `re-expected BASE` in `scripts/plan-w14s2-s2-check.py` and in
   both calls in `scripts/plan-w14s2-s2-gate.sh` (L99, L115). New rules:
   - FAIL on status D or R of an existing file under `crates/*/tests`.
   - FAIL if any change to an existing file, other than the two `all.rs`, comes from a commit in
     `git log BASE..HEAD -- <path>` whose subject does not start `re-expect: `.
   - For `crates/mr-cli/tests/snapshots/*`, FAIL on any `-` line in `git diff -U0 BASE`, or any `+` line
     that matches none of:
     - `^warning: refuge \d+( "[^"]*")?: spending path \d+ opens before spending path \d+ for a coin deposited at height [\d,]+ or later: give path \d+ an older\(\) of at least [\d,]+ blocks to keep the order for every coin$`
     - `^note: refuge \d+( "[^"]*")?: a spending path has a time lock, so mr checks the unlock order for every coin only between height after\(\) and block older\(\) locks$`
     - `^warning: refuge \d+( "[^"]*")?, spending path \d+: its after\(\) opens [\d,]+ (blocks|seconds) after the tip, under (65,535|39,321,000), so it can open before an older\(\) wait at mr's cap$`
     - `^\s*epoch move: from block [\d,]+ \(.*\), a coin deposited in epoch [\d,]+ opens spending path \d+ no earlier than spending path \d+'s after\(\) date(, so .*)?$`
     - `^warning: if path \S+ is an heir's: at slot \d+, epoch [\d,]+ passed its boundary at block [\d,]+: .*$`
   - Print `re-expected: <path>` for each changed file, with `(.rs: reviewed, not machine-checked)` on
     test sources, then the count.
   - The self-test gains four cases: a snapshot with an added line that matches, one with an added line
     that does not, one with a removed line, and a change outside a `re-expect:` commit.
   - Add to the gate's does-not-cover line: "that a re-expected `.rs` assertion change only adds §16's
     lines".
   - The patterns are §16's texts with their variables generalized. The plan author re-derives them
     against the spec in the fold, and the gate's build-gate run covers them.

A plan fold is needed: the plan author applies edits 1-5 and T17a-c, and the plan gate re-runs, since a
fold re-earns the gate. Spec authorship is not reopened, because the delta lands through the existing
P1 tsv.

## A3. The rule that finds every test of the class

There is no grep, because the class is defined by behaviour. 46 snapshot files are shared across four
suites (`ls crates/mr-cli/tests/snapshots | sed 's/__.*//' | sort | uniq -c`: cli_tests 24, gs 6,
m13a_fold_r5 14, pe 2). `3of5-2heirs` appears in 10 files under `crates/mr-cli`. Rust tests also pin text
by assertion, and whether any given one fails depends on its refuge and tip. A static list would be a
hand list. The rule:

1. **Find:** the failing tests of step 6a's single full run on the G4 head (existing tests as at BASE),
   minus the 43 named rows.
2. **Classify:** a test is in the class only if its expected-to-actual difference is pure added lines
   matching the five patterns.
3. **Hold:** the gate's `re-expected` step enforces this for snapshots. The gate's full run on HEAD
   proves the set was complete, since a member that was missed stays red.

Known member, by reading: `m13a_fold_r5_golden_create_unchanged` (A1). Probably also `3of5-2heirs-tr`
users, which have the same paths in taproot, but the run decides.

## Minors

1. The plan's Q1 paragraph gives the wrong mechanism (a time-lock note and item 4's line). Neither
   applies: the refuge has no time lock and no `heir` role. The cause is item 2's warning. A2 edit 4
   deletes the paragraph.
2. After re-expectation, `m13a_fold_r5.rs`'s module doc ("compare against outputs of the build at
   `8f00416`") would be stale. A2 edit 1 adds its sentence.

Prior ruling changed: Build impact 3 / *Tests that change* / FOLLOWUPS (3), "reported, not re-expected"
(Brian's closed spec). The reason is the C-class self-contradiction above.

0 Critical, 1 Important (Q1, resolved by A2), 2 Minor, 0 Nit
