**⚠ r1: 1C/7I/10M/1N**
# Review r1: plan mr#150 W14S2 S2 (head 9ffa7cbd)

Reviewer: Opus, medium. Read-only in /scratch/cache/w14s2-s2-plan.

## Findings (appended as found)

### C-1 [pre-existing, author fold ea62afb1/59559fc6] `w14s2s2_plan_order_within_refuge` demands a note the spec forbids on VS9

`design/PLAN_w14s2_s2.md` L155 (rows table, first plan row): `mr create VS9 TIP INPUTS`, expected stderr in order item 2's warning, then "the line holding 'a spending path has a time lock, so mr checks the unlock order'", then item 3's warning.

VS9 is `...older(26280)...older(56940)...after(373000)`: 26,280 and 56,940 are below `1 << 22` (block `older()`), 373,000 is below 500,000,000 (height `after()`). Spec §16 item 2 *Time locks* (L37138-37143) prints the note only "for each refuge that has an `after()` (of either unit) and at least one time lock (a time `after()` or a time `older()`)". VS9 has none, so a correct build prints no note on VS9 (the spec's own row on VS9, `w14s2s2_order_inverted_at_tip_warns`, has no note). Ran today's `mr` (`/scratch/cache/w14s2s2-plan-r1-target/debug/mr`, plan head) on VS9: stderr is the four seed-read lines and the slot-end warning, nothing else, as expected before the build.

Failure: the row stays red on a correct build, so G1 (step 3, which requires it GREEN) cannot finish. A literal implementer makes it pass by printing the note on VS9, e.g. "note when the refuge has an item 2 or item 3 warning or a time lock". That wrong build passes every spec row (V, VNA, VA, VT have no item 2/3 warning and no time lock; VLT and VTA have the note) and the whole gate, so the gate certifies a wrong note. Graded Critical: following the plan literally yields a wrong printed text that the gate passes.

Fix: change the row's fixture to a refuge that has all three lines. Checked with today's `mr` that `create` admits it with E = 0 (exit 0, "earliest epoch the tool will hand out (≥ 30 days): 0", spending path 4 at block 373,000). Replace the Runs cell with: "`mr create VLS TIP INPUTS`, where VLS = `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(4224304)),or_i(and_v(v:pkh(@2),older(56940)),and_v(v:pkh(@3),after(373000))))))` (VS9 with the emergency key's time `older()` of VLT; the test writes it out in full)". Replace the Expected cell with: "stderr has, in this order, `warning: refuge 0: spending path 4 opens before spending path 3 for a coin deposited at height 323,000 or later: give path 4 an older() of at least 56,940 blocks to keep the order for every coin`, then `note: refuge 0: a spending path has a time lock, so mr checks the unlock order for every coin only between height after() and block older() locks`, then `warning: refuge 0, spending path 4: its after() opens 50,000 blocks after the tip, under 65,535, so it can open before an older() wait at mr's cap`". Derivation (spec rules): (3,4) qualifies (A_4 = 373,000, O_4 = 0 < O_3 = 56,940, A_3 absent); (2,4) does not (the time `older()` is not read, so O_2 = 0); h = max(373,000 − 56,940 + 1, 323,000) = 323,000; b = 56,940; item 3 n = 50,000 < 65,535 and O_4 = 0. Drop "(the spec's VS9 and TIP)".

### I-1 [pre-existing, author] `w14s2s2_plan_current_no_remedy_form` expects a "warning: " prefix the mr-codec renderer cannot carry

`design/PLAN_w14s2_s2.md` L159 (plan row) and L56-L60 (P2: the inline unit test lives in mr-codec `current.rs` and tests "the `current` warning renderer"). Expected: "exactly: `warning: if path @3 is an heir's: ...after() date`".

In mr-codec, `Answer.warnings` entries carry no "warning: " (e.g. `current.rs` L543-L544 pushes "if this is an heir's path: ..."); mr-cli adds it (`crates/mr-cli/src/current.rs` L244-L245, `r.warn(shape.in_card_seats(&w))`). Spec §16 typed row (L37749-L37750) and API §3.9 require item 5's text "without the "warning: " that `mr` prints before it" in `warnings`. So a mr-codec renderer whose output goes into `Answer.warnings` cannot return the row's exact text. The implementer must choose: put "warning: " in the renderer and strip it again (two code paths, and the typed row then guards the strip), or change the row. That is an undecided point.

Fix: in the row's Expected cell, replace "exactly: `warning: if path @3 is an heir's: ...`" with "exactly: `if path @3 is an heir's: at slot 0, epoch 0 passed its boundary at block 371,180: a coin deposited now opens path @2 no earlier than path @3's after() date` (the `Answer.warnings` entry, without the "warning: " `mr` prints), and nothing after "after() date"".

### I-2 [fold 2df20045, text from the architect ruling, author of the fold: see plan fold report] step 6a's snapshot-writer command fails as printed

`design/PLAN_w14s2_s2.md` step 6a (L104): "for `m13a_fold_r5`, `MR_R5_BASELINE_BIN=target/debug/mr` on that test". `unchanged()` (`crates/mr-cli/tests/m13a_fold_r5.rs` L352-L368) spawns that value as a path. nextest runs the test with cwd = the crate dir, so the path resolves to `crates/mr-cli/target/debug/mr`. It is also wrong whenever `CARGO_TARGET_DIR` is set, which the gate always does. Ran on the plan head: `MR_R5_BASELINE_BIN=target/debug/mr cargo nextest run --locked -p mr-cli -E 'test(/(^|::)m13a_fold_r5_golden_create_unchanged$/)'` gives FAIL, `run mr: Os { code: 2, kind: NotFound }` (m13a_fold_r5.rs:359). The text comes from the architect's ruling A2 edit 1, applied verbatim. The ruling binds the rule, not the broken path.

Fix: replace "`MR_R5_BASELINE_BIN=target/debug/mr` on that test" with "`MR_R5_BASELINE_BIN="$CARGO_TARGET_DIR/debug/mr" cargo nextest run --locked -p mr-cli -E 'test(/(^|::)m13a_fold_r5_golden_create_unchanged$/)'` (an absolute path; the test runs from `crates/mr-cli`), and for any other failing `m13a_fold_r5_*_unchanged` test the same command with its name". Ran exactly this on the plan head with `CARGO_TARGET_DIR=/scratch/cache/w14s2s2-plan-r1-target`: PASS, snapshots rewritten byte-identical (`git status` clean). Also name the writer for the insta `.snap` files under `snapshots/` (24 `cli_tests__*`) and the `gs__`/`pe__` `.txt` files, or say "a failing test with no writer is re-expected by hand-adding the lines"; as written, "its suite's own writer" leaves the implementer to find or choose one (see M-3).

### I-3 [pre-existing, author] P0 and P1's spec-gate commands fail as printed

`design/PLAN_w14s2_s2.md` step 0 (L31-L32), "`bash scripts/w14s2-s2-spec-gate.sh` (default mode ...)", and step 1 (L40-L42): "the spec gate in default mode still 17 RED / 19 GREEN, and the spec gate's `--self-test`". The script reads `MR` or `$root/target/debug/mr` (`scripts/w14s2-s2-spec-gate.sh` L57-L58). The plan gate builds into `CARGO_TARGET_DIR`, which defaults to `/scratch/cache/w14s2-s2-plan/target` (`plan-w14s2-s2-gate.sh` L33), not `<worktree>/target`. So after step 0's first command there is still no `mr` at `$root/target/debug/mr`. Ran the bare command in a clone of the plan head: `gate: no mr binary at /scratch/cache/w14s2s2-plan-r1-p1/target/debug/mr (cargo build --locked -p mr-cli)`, exit 2.

Fix: in step 0 replace "`bash scripts/w14s2-s2-spec-gate.sh`" with "`export CARGO_TARGET_DIR=<a dir under /scratch for this worktree>`, then `cargo build --locked --bin mr && MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s2-s2-spec-gate.sh`". In step 1 write the two runs the same way: "`MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s2-s2-spec-gate.sh` and the same with `--self-test`". Results of running these on the plan head with P1 applied are under "Runs" below.

### I-4 [pre-existing, author] the plan names test files the spec names differently

Spec §16 *RED rows* (L37415-L37416): "each a TRACE row of the build, `mr-cli` file `w14s2s2_order.rs` unless the row says otherwise". *Typed row* (L37741): "`mr-codec` file `w14s2s2_boundary.rs`". Plan step 2 (L47, L54) names `crates/mr-cli/tests/w14s2_s2_unlock.rs` and `crates/mr-codec/tests/w14s2_s2_boundary.rs`. The repo's CLAUDE.md says "Where the plan and the spec disagree, the plan is the defect", so a rule-following implementer meets two binding names and must choose or STOP. No gate step checks the file. A TRACE row built on the plan's name points away from the file the spec names.

Fix: in step 2 use `crates/mr-cli/tests/w14s2s2_order.rs` and `crates/mr-codec/tests/w14s2s2_boundary.rs` (or add an edits-tsv row changing the spec's two names, but the spec's names cost nothing).

### I-5 [fold 2df20045] `re-expected BASE` passes a JSON baseline rewritten wholesale, and its summary says "by added lines only"

`scripts/plan-w14s2-s2-check.py` `re_expected_problems` (L250-L273), `cmd_re_expected` (L276-L287). Only `crates/mr-cli/tests/snapshots/` gets its content checked. Every other existing test file passes on its commit subject alone. Only `.rs` files are marked "(.rs: reviewed, not machine-checked)". The final line always reads "N existing test files re-expected by added lines only". The tree also holds expected-output baselines outside `snapshots/`: `crates/mr-cli/tests/fj1_base/{runs,cards}.json`, `fj2_base/runs.json` and `fj3_base/kits.json`. They hold whole `create` stdout and stderr as JSON strings (fj1 `runs.json` stderr has "warning: ..." lines), and they have their own writers (`FJ1_CAPTURE`, `FJ2_CAPTURE`, `FJ3_CAPTURE`), so they are likely re-expect candidates. The plan's gate text and the ruling's "Not covered" name only `.rs`.

Ran in a scratch clone of the plan head. One commit with the subject `re-expect: S2 lines in existing outputs` replaced the first run's stderr in `fj1_base/runs.json` with "totally different" and turned the `assert_eq!(` calls in `m13a_fold_r5.rs` into `assert!(true || 0 == `. `python3 -I scripts/plan-w14s2-s2-check.py re-expected <parent>` then prints "re-expected: crates/mr-cli/tests/fj1_base/runs.json" (no not-checked mark), "re-expected BASE: 2 existing test files re-expected by added lines only", and exits 0. The step's claim is false. That is a defect in what the gate says it did, and it lets a non-§16 change through. The ruling requires that no other change hides behind a re-expectation.

Fix:
(a) In `re_expected_problems`, for `path.endswith(".json")` under `crates/*/tests`, load the file at BASE (`git show BASE:path`) and at HEAD. Require the same key tree. For each string value that differs, split both on "\n" and require that the new list is the old list with lines inserted, each inserted line matching `ADDED_PATTERNS` (`difflib.SequenceMatcher` opcodes may only be `equal` and `insert`). Report "removed or changed line" or "added line matches none of the five patterns" otherwise. Any other changed non-snapshot, non-`.rs`, non-JSON file fails ("not a re-expectable file").
(b) Change the summary to "re-expected BASE: N files (M machine-checked, K `.rs` reviewed by hand)".
(c) Add both plants above to `test_plan_w14s2_s2_check.py`.
(d) Name the JSON baselines in the plan's step 6a writer list (I-2).

### I-6 [pre-existing, author] the `allowlist` step forbids the "not printed" lines the plan and the spec tell the build to add, and a printed plan row has no place

Plan step 2 (L73-L74): "A plan row is listed `not printed` only if the advisory check flags it." Spec Build impact 4 (L37861-L37862): "No other row is listed, except as "not printed" when the advisory check flags it". `cmd_allowlist` (`plan-w14s2-s2-check.py` L297-L305) fails unless the `trace-runs-rows.txt` additions are exactly the 13 PRINTED names, all of class "printed". So every "not printed" line that the plan and spec allow, and that `trace-runs-check.py` requires for a flagged row (G3: "a row the advisory check flags that the list does not hold" fails), makes `allowlist` fail. The implementer is stuck between two gate steps: `trace-runs` and `allowlist`.

The flag is likely. The advisory check flags a row whose TRACE quote names `mr` plus a verb. `w14s2s2_plan_ending_b_no_boundary` pins the printed advice ", so for a coin deposited from then on pass `--epoch 1` to `mr address`", and the natural quote is spec *Ending* (b), which holds "`mr address`". By the repo rule (CLAUDE.md *Process gates*: "A PR that writes a row about a command `mr` prints lists it "printed"", and a plan's own such row gets its "runs nothing printed" line under a FOLLOWUP item) that row is a printed-command row. The plan neither lists it as one nor names a FOLLOWUP item for it.

Fix:
(a) Plan step 2: add "`w14s2s2_plan_ending_b_no_boundary` is a printed-command row (partial-command advice): list it `printed` in `trace-runs-rows.txt` and add its "runs nothing printed" line in the same commented block, as an item of FOLLOWUP `w14s2-s2-build-impact` (4) that this plan adds by an edits-tsv row (T18, FOLLOWUPS add)". Or, if the owner prefers, quote no command in its TRACE row. That choice is a STOP for the controller, not the implementer.
(b) `cmd_allowlist`: require the "printed" additions to equal PRINTED (plus the plan's printed row, if (a) adds one). Accept extra additions only of class "not printed" whose name is one of `names("all")`. Require the allowlist additions to equal the printed set.
(c) Self-test cases for an accepted "not printed" line and a refused stray "printed" line.

### I-7 [pre-existing, author; gate L74-L75, plan step 8 and *Manual lockstep*] the toolkit `make audit` and doc-flag-lint commands fail as printed

`scripts/plan-w14s2-s2-gate.sh` L74, `toolkit_audit() { ( cd "$TOOLKIT_REPO" && make audit ); }`; L75, `toolkit_mutation() { ( cd "$TOOLKIT_REPO" && bash ci/doc-flag-lint.test.sh ); }`. Plan step 8 (L119) and *Manual lockstep* say "Run `make audit` and `ci/doc-flag-lint.test.sh` there". `TOOLKIT_REPO` is the toolkit root (the gate's own `manual_lint` reads `$TOOLKIT_REPO/docs/manual`).
- The toolkit has no root Makefile. `audit` is in `docs/manual/Makefile` (L280). Ran `make -n audit` at the toolkit root: "make: *** No rule to make target 'audit'.  Stop." The toolkit CI runs it as `working-directory: docs/manual`, `make audit MNEMONIC_BIN=... MD_BIN=md MS_BIN=ms MK_BIN=mk FIXTURES_DIR=...` (`.github/workflows/manual.yml` L186-L197).
- `ci/doc-flag-lint.test.sh` L18 is `: "${MNEMONIC_BIN:?}" "${MD_BIN:?}" "${MS_BIN:?}" "${MK_BIN:?}"`. Ran bare in a toolkit clone: "MNEMONIC_BIN: parameter null or not set", exit 1.

So with `TOOLKIT_REPO` set, `implementation` mode always fails two steps, and Build impact 5's checks cannot be passed as printed. Without it, the steps are skipped and the gate prints PASS.

Fix (gate):
`toolkit_bins() { printf 'MNEMONIC_BIN=%s MD_BIN=%s MS_BIN=%s MK_BIN=%s' "${MNEMONIC_BIN:?set MNEMONIC_BIN to the toolkit's debug mnemonic}" "$(command -v md)" "$(command -v ms)" "$(command -v mk)"; }`
`toolkit_audit() { ( cd "$TOOLKIT_REPO/docs/manual" && env $(toolkit_bins) make audit $(toolkit_bins) FIXTURES_DIR="$TOOLKIT_REPO/crates/mnemonic-toolkit/tests/fixtures/wallet_import" ); }`
`toolkit_mutation() { ( cd "$TOOLKIT_REPO" && env $(toolkit_bins) bash ci/doc-flag-lint.test.sh ); }`
Plan step 8 then reads: "in `docs/manual`, `make audit` with `MNEMONIC_BIN` (a `cargo build --bin mnemonic` of that checkout), `MD_BIN=md MS_BIN=ms MK_BIN=mk` (the versions the toolkit's `manual.yml` pins) and `FIXTURES_DIR` as that workflow passes them; at the toolkit root, `ci/doc-flag-lint.test.sh` with the same four `*_BIN`".

Ran: `make audit` from `docs/manual` with those variables, in a scratch toolkit clone (`/scratch/cache/w14s2s2-plan-r1-tk`). The target resolves and the audit runs through its lint stages. It failed here on `44-mk-cli.md` markers because the installed `mk` is 0.14.0 and the clone's chapter pins 0.13.0, which is an environment mismatch and not this plan's text. That is why the fix says "the versions `manual.yml` pins". The doc-flag-lint result with the env set is under "Runs".


## Minors and Nits (one line each)

- M-1 [fold 2df20045] check.py L297 ADDED_PATTERNS item 5 `path \S+ is an heir's` rejects a multi-key `keys_text` ("@0, @2", paths.rs L138); fails closed. Fix: `path [^:]+? is an heir's` (ran: matches both "@1" and "@0, @2").
- M-2 [pre-existing] the typed-legs plan row says "running `mr create`" in an mr-codec test; say `api::create_typed` with a CreateRequest of the same arguments (as `w14s2_plan.rs` L3137 does).
- M-3 [pre-existing] step 6a names no writer for the insta `.snap` files (`gs__`/`pe__`) nor for `fj1_base`/`fj2_base`/`fj3_base` JSON (FJ1/FJ2/FJ3_CAPTURE, MR_GS_BASELINE_BIN).
- M-4 [pre-existing] gate `implementation` mode omits CI's `w14s2-api-inventory` steps (`test_w14s2_api_inventory.py`, `w14s2-api-inventory.py`) yet claims "all of CI".
- M-5 [pre-existing] gate L33 default `CARGO_TARGET_DIR=/scratch/cache/w14s2-s2-plan/target` is hardcoded to the plan worktree; default to `$root/target`.
- M-6 [fold 2df20045] `re-expected` diffs BASE against the working tree, so uncommitted edits pass the subject check, and it allows several `re-expect:` commits where the ruling says one.
- M-7 [fold 2df20045] inline expected text in `src/` `#[cfg(test)]` modules is neither covered by `re-expected` nor listed in Not covered.
- M-8 [pre-existing] step 6a "closes item (3) once the gate's full run passes" is circular with `followups closed` (needs two gate runs); say close it in the GREEN commit, then run the gate.
- M-9 [pre-existing] T8a deleting CARD_ONE can leave a blank line inside the fixture fence, which crashes spec_rows; say "delete the line and no blank line".
- M-10 [pre-existing] the warning_place row's "card-level lines" should name "this set may have addenda: …" verbatim.
- N-1 [pre-existing] step 9 cites `coordinator/scripts/mutation-gate.sh` relatively; give `/scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/mutation-gate.sh`.

## Runs

- Built mr at 9ffa7cbd in a scratch clone (own target). Fixture runs: VS9 stderr = 4 seed lines + slot-end warning, no time-lock note (C-1); VNEW/VEB/VNA/pk(@0) cards create exit 0; `current CARD_V AT_B --lead 200d` prints the addenda line then "warning: if this is an heir's path: …"; `create V` prints the refuge block in 3 kits.
- C-1 fixture VLS: three expected lines checked against BIP-379 timelock mixing and BIP-65 (nLockTime >= H).
- P1 applied in a scratch clone (25 edits): edits post 25; rows 36/17/19, 37 fixtures; coverage 66 resolve; followups open 9/9; trace-quote/trace-runs OK; spec gate 0 not as expected; `--self-test` 3 of 3.
- Bare spec gate: "gate: no mr binary at …/target/debug/mr", rc 2. Fixed form `cargo build --locked --bin mr && MR="${CARGO_TARGET_DIR:-$PWD/target}/debug/mr" bash scripts/w14s2-s2-spec-gate.sh`: 0 not as expected; self-test 3/3.
- `MR_R5_BASELINE_BIN=target/debug/mr`: NotFound. With `"$CARGO_TARGET_DIR/debug/mr"`: passes, snapshots byte-identical.
- I-5 plant (fj1_base/runs.json rewritten, assert_eq! neutered, `re-expect:` commit): helper "2 existing test files re-expected by added lines only", rc 0.
- Toolkit: `make audit` at root: no rule. doc-flag-lint bare: "MNEMONIC_BIN: parameter null or not set", rc 1; with the four `*_BIN` set: runs, 10 passed 5 failed, all on mk 0.13.0 markers vs installed mk 0.14.0 (environmental, clone at 47baf6f2).

## Fold accounting

Round 1. From fold 2df20045 (architect-ruling fold): I-2, I-5, M-1, M-6, M-7; the rest pre-existing.

1 / 7 / 10 / 1
