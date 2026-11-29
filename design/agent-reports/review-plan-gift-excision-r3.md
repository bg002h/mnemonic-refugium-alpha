**⚠ 1 Important (I-1), 2 Minor.**

# Review r3 (final) of PLAN_gift_excision (PR 139), head 7c4d4e5e

Reviewer: Sonnet 5.5, medium. Whole artifact; printed commands run as printed.

## Ran, as printed (results)
- `gate plan` -> `GATE plan: PASS` (all 9 checks).
- `gate red` on the unmodified head -> FAIL, only for the plan's stated reasons: `count-delete` 18 (tests not yet deleted), `count-new` 0 of 3 (`w23_*` not compiled), `red-green`: the 13 `red` rows and 3 new rows "PASS/not run, expected FAIL" because no test was rewritten. `count-control 5`, `count-red 13`, `count-fixture 19` PASS; the 37 matched rows all PASS on old code.
- `gate implementation` on the unmodified head -> FAIL only at: plan-count (127), residue-src (527 hits), dead-branches, count-delete 18, count-new 0, red-green (`w23_*` not run), `w14s2-plan-live` (its last step, `signature.sh runtime`, exits 101 as section 9 says). fmt, clippy, test (4500), doctest, doc, api-stub, vendor, ci/* PASS. Section 9's step values (`test_evidence` OK, `check.py --self-test` 4/6/7/17) match.
- Cites resolved: inventory.py L226/L286/L359 and test_inventory.py L74/L187/L188/L220 are the six `127`s (no other `127` in scripts/); w14s2_cli.rs L706/L722, fixed_advice.rs L18/L70/L788/L1168, m13a_create_core.rs L108-118, api.rs L1017, create.rs L4820, m13a_create_kits.rs L60/L73, m13b_upgrade_kits.rs L334. Toolkit 368ec33a: heading at 45-mr.md L3598, run-in L3750; `manual-heading` command run on an edited copy -> rc 0; no anchor links to the old heading. Step 8's two runs.json replacements: fj1 33 gift = 26 + 7, fj2 20 = 20, so no other gift text is left in them; the 3of5 snapshot holds the second phrase. 17 of the 18 deleted tests have plan-json rows (127 -> 110); `w14s2_plan_gift_never` has none.

## I-1 [pre-existing; not from the r2 fold] P1 step 1 turns 7 unlisted tests red on old code; the plan says the opposite
P1 step 1 says the three renamed tests take bodies with "no birthday clause in the FIXED const at `w14s2_fixed_advice.rs:18`", and section 5 lists `api.rs` L1017 as changing. Both consts are shared by tests that appear in no section 3 or 4 list. Production (`create.rs` L4820) still prints the clause until P2. Run in a scratch worktree at 7c4d4e5e with exactly P1's edits (L70 and L1168 -> `bob=heir:H`, L788 -> `bob=cosigner:A`, clause cut from L18 and from api.rs L1017) and `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`: 4493 passed, 7 FAILED:
`w14s2_fixed_advice::{w14s2_fixed_all_fixed, w14s2_fixed_mixed, w14s2_fixed_epochless, w14s2_fixed_card_current_unchanged, w14s2_fixed_later_metadata}`, `api::w14s2_fixed_typed_parity`, `api_parity::fixed_advice_cli_parity`.
(The 3 renamed controls pass, as E65 says.) Failure for the implementer: after P1 step 5 the full suite shows 7 failures that the plan neither lists nor excuses; section 5's rule ("a test not in sections 3 or 4 keeps its body and its name; if it fails after P2 the fix is in production code or a fixture, never an assertion") contradicts the edit of `w14s2_fixed_typed_parity`'s body (its literal at api.rs L1017), and with that body edit `python3 -I scripts/w14s2-plan/inventory.py` reports `FAIL: preserved test body changed: w14s2_fixed_typed_parity` until P2 step 8 recomputes its hash (run). The gate cannot catch any of this: `red` runs only its filters. A Sonnet implementer must decide whether these 7 are a STOP, whether to revert the const edit, or whether to defer it to P2.

Exact fix text (add after the `red` sentence of P1 step 5): "Also expected to fail at this point, outside the gate's filters and not a STOP, because they assert the FIXED item text that production (`create.rs` L4820) stops printing the birthday clause for only in P2: `w14s2_fixed_all_fixed`, `w14s2_fixed_mixed`, `w14s2_fixed_epochless`, `w14s2_fixed_card_current_unchanged`, `w14s2_fixed_later_metadata`, `w14s2_fixed_typed_parity` (mr-codec `api.rs`) and `api_parity::fixed_advice_cli_parity`. They pass again at P2; any other failure outside the 13 `red` and 3 new rows is a STOP." And in section 5 replace "a test that is not in sections 3 or 4 keeps its body and its name" with "a test that is not in sections 3 or 4 keeps its assertions and its name (the FIXED const and `w14s2_fixed_typed_parity`'s literal lose only the birthday clause; P2 step 8 recomputes that body's `body_sha256`)".

## Minor
- M-1 [pre-existing] P2 step 10 says "Quote the gate's `count red`, `count new` and `count control` lines (`matched 13`, `matched 19`, `matched 3`, `matched 5`)": the numbers are in the order red, fixture, new, control, and `count fixture` is not named; a reader pairs `count new` with 19. Fix: "the `count red`, `count fixture`, `count new` and `count control` lines (`matched 13`, `matched 19`, `matched 3`, `matched 5`)". Fails closed (the gate prints its own lines).
- M-2 [pre-existing] Section 3 `w23_role_value_refused` says "X's command (fixture `x_run`)" without its `extra` argument; `x_run(rs, extra)` takes one. Either (`&[]` or `X_HEIR_CARD`) refuses at role parsing first, so no wrong output; say "extra `&[]`".

## Deferred-minor re-grade
r1/r2 deferred Minors in touched text (E65 text, FOLLOWUPS `-r2-*`): none is C or I. r2-M-2 (pipe rendered as `/` in the `w14s2_role_no_role_refusal` cell) stays Minor: the cell says the full text is in TRACE.

## Fold accounting
From the r2 fold commits (196fd5a7 E65 text, 7c4d4e5e FOLLOWUPS; controller, Opus): 0C/0I/0M/0N. All 1I/2M above are pre-existing in the plan body (r1-fold and earlier); the E65 counts (13 red, 3 new, 19 fixture, 5 control) match the gate.

## Design concern (ungraded)
A fixed-item shared const edited in a tests-only commit forces the red/green split above; moving the const edit to P2 would also fix I-1, but that is the architect's call.

0 C / 1 I / 2 M / 0 N
