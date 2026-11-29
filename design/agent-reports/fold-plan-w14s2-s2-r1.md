# Fold report: S2 plan review r1 (mr#150), fold commit ce0a2096

Implementer: Sonnet, medium. Worktree `/scratch/cache/w14s2-s2-plan`, branch `plan/w14s2-s2`.

## Fix by fix

- C-1: plan rows table, `w14s2s2_plan_order_within_refuge`: Runs and Expected cells replaced with the review's VLS text (three exact lines).
- I-1: `w14s2s2_plan_current_no_remedy_form` Expected cell replaced (the `Answer.warnings` entry, no "warning: ").
- I-2: step 6a: absolute-path `MR_R5_BASELINE_BIN` nextest command. The review's either/or for the insta `.snap` and `gs__`/`pe__` files: took the "say" branch (re-expected by hand-adding the lines), since no writer fits (the `gs__` writer needs the 9df167e binary).
- I-3: steps 0 and 1: `export CARGO_TARGET_DIR`, `cargo build --locked --bin mr && MR=... bash scripts/w14s2-s2-spec-gate.sh`, same with `--self-test`.
- I-4: step 2 names `w14s2s2_order.rs` (mr-cli) and `w14s2s2_boundary.rs` (mr-codec).
- I-5: `scripts/plan-w14s2-s2-check.py`: (a) `json_problems`/`line_problems` check `crates/*/tests/**.json` at BASE and HEAD (same key tree; difflib `equal`/`insert` only; inserted lines match `ADDED_PATTERNS`); any other changed non-snapshot non-`.rs` file fails "not a re-expectable file"; (b) summary "N files (M machine-checked, K `.rs` reviewed by hand; ...)"; (c) plants in `test_plan_w14s2_s2_check.py` (6 new tests); (d) JSON baselines and their capture tests (`FJ1_CAPTURE`, `FJ2_CAPTURE`, `FJ3_CAPTURE`, `--run-ignored only`) named in step 6a. Plants (fj1 `runs.json` stderr rewritten, `assert_eq!` neutered, `re-expect:` commit) in scratch clone `/scratch/cache/w14s2s2-fold-plant`: before, rc 0 and "2 existing test files re-expected by added lines only"; after, refused ("removed or changed line"), the `.rs` file listed as reviewed by hand and not counted machine-checked.
- I-6: option (a). Plan step 2 lists `w14s2s2_plan_ending_b_no_boundary` `printed` with its "runs nothing printed" line (14 each; counts in the plan, gate header and "Tests that change" updated); edits row T18 (FOLLOWUPS add, item (4)); `cmd_allowlist` now `allowlist_problems`: printed additions == PRINTED + `PLAN_PRINTED`, extra additions only `not printed` of `names("all")`, allowlist additions == the printed set; self-test cases for both. Step 1 now says "T1 to T18".
- I-7: gate `toolkit_bins`/`toolkit_audit`/`toolkit_mutation` as given, plus step 8 and Manual lockstep texts, and the gate header Env line. One deviation: the fix's `${MNEMONIC_BIN:?set MNEMONIC_BIN to the toolkit's debug mnemonic}` fails `bash -n` (the apostrophe, "unexpected EOF"); I reworded the message to "the debug mnemonic of the toolkit checkout". Toolkit commands were not run here (no `TOOLKIT_REPO`; the review ran them).
- Minors/Nits: 11 filed as one `deferred-minor` FOLLOWUP `w14s2-s2-plan-r1-minors` (owner: the S2 build); none fixed.

## Gate (CARGO_TARGET_DIR=/scratch/cache/w14s2s2-plan-fold-target)

- `plan-w14s2-s2-gate.sh plan`: all steps PASS, "GATE plan: PASS".
- `test_plan_w14s2_s2_check.py`: Ran 23 tests, OK.
- `MR=... w14s2-s2-spec-gate.sh`: 36 rows, 38 fixtures, 0 not as expected (mode today); `--self-test`: 3 of 3 plants caught.

## For the controller (not decided here)

- Spec Build impact 4 (L37860) reads "No other row is listed, except as 'not printed'"; I-6 (a) lists the plan's row as `printed`. The brief picks (a) and T18 edits FOLLOWUPS only; the spec sentence is untouched and now reads against the plan on that row.

C/I folded: 1C/7I. Minors filed: 11. Head SHA: ce0a2096 (fold commit; this report is committed after it).
