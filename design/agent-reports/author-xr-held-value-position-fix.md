# Author report: FIX for a bad `--held` value named by position (mr-10)

Branch `fix/xr-held-value-position`, from `499b6fff1a7393a79e9d8c70019cbfb03163fe62` (mr PR 172's head),
worktree `/scratch/cache/wt-mr-fix-held-position`. Deliverables: `design/FIX_xr_held_value_position.md`,
`scripts/xr-held-value-position-fix-gate.sh`, this report. No production code is committed on the branch.

## Gate (cargo 1.85.0, `--locked`, nextest `-j 8`, never `--release`; the repo's own target/)

    bash scripts/xr-held-value-position-fix-gate.sh apply red green suite
    extracted 6 blocks, 19 RED rows (17 FAIL on the base, 2 PASS)
    apply: each of 6 blocks applies alone; trace-quote-check 0 new; trace-runs-check 0 new; cargo fmt clean
    red rows 1-19: ok (17 fail, each holding its stated text; 2 pass)
    green rows 1-19: ok (pass)
         Summary [ 522.621s] 4635 tests run: 4635 passed, 34 skipped
    GATE: PASS (apply red green suite)
    XR_GATE_BREAK=1 ... green  ->  green row 1 BAD, GATE: FAIL (green)   (self-test goes red)

The `apply` stage was re-run on the committed head after the last document edit: `GATE: PASS (apply)`.
Whole suite without `H-update` (the RED run for "tests that change"): `4635 tests run: 4629 passed, 6 failed`;
the six: `fj3_refuse_held_value`, `fj3_held_takes_item`, `fj3_refuse_step2_order`,
`fj3_refuse_steps_order`, `fj3_refuse_remedies_run`, `fj3_held_hot_seat`.

## Case table (all decided; one row each in `held_position.rs`)

| Case | Result |
|---|---|
| one bad value / a secret (ms1 string, seed word) | value 1; text nowhere in stdout or stderr |
| bad first / bad last (`@0 @1 zq7x`) | value 1 / value 3 |
| repeated flag (`--held @0 --held zq7x`; `@0 @1 --held @2 zq7x`) | value 2 / value 4 (count continues over flags) |
| two bad values | the first (value 2), neither printed |
| list with a bad element (`@0,zq7x`) | the value's position (1), not the element; clap's single appended list holds values, so no counting problem |
| empty value | value 1 (it reaches step 2 today and prints "`--held `:") |
| `@9` (well-formed, not on the card) | unchanged: exit 1 "`@9`: card <d> has no seat @9; its seats are @0, @1 and @2" (named by the seat at step 7) |
| `none` with seats | unchanged text; `none` with a bad value: the bad value first (value 2 / value 1) |
| card string or ITEM after `--held` | value 2; the "mr1…" special case removed |

## Echo sites found (grep)

`crates/mr-cli/src/lost_or_stolen.rs:217-221` (step 2: picks the value or "mr1…") and
`crates/mr-codec/src/lost_text.rs:36` (`held_value(&str)`, the only builder). No other site quotes a typed
`--held` value; `lost_or_stolen.rs:425` formats a parsed seat number; `HELD_NONE_ALONE` has no value; the
`api` path (`crates/mr-codec/src/api.rs`, `api/`) carries no `--held` text (it takes the parsed `Held`).
Spec: one clause (section 5f step 2). Manual: one place (`45-mr.md` L5491-5497 at toolkit f42e686d).

## STOPs and proposals

STOPs: none (no flag, type or command added; every point had a decidable answer under the ruling).
Proposals the coordinator may overrule (FIX section 9): P-1 the colon and the unchanged tail after
"(not echoed)"; P-2 k counts from 1 (as `sibling <k>:`); P-4 a bad element is named by its value's
position; P-5 an empty value is a bad value, with the spec clause "(an empty value is one)"; P-6 the
`mr1…` special case goes; P-7 `lost_text::held_value` changes `&str` to `usize` (public mr-codec fn; no other
caller in this repo; refugium-wallet source has none).
Question Q-1 (not in this FIX): `lost_text::not_an_item` (`lost_or_stolen.rs:236`) still quotes a plain
positional value or a `--destroyed` value that is no ITEM, so an ms1 string typed there reaches stderr the same
way. Not touched; the ruling is on `--held`.

## Not run

`built` stage (needs the build branch); clippy, rustdoc, doc tests, code-docs-check, mutation gate, the other
CI jobs; the toolkit manual PR and its CI (`doc-flag-lint` mutation test); the `ci/toolkit-manual.rev` bump
(the build sets it after the toolkit PR merges, FIX section 7). `trace-runs-check` prints "1 name a test not
found" with "0 new" misses; I did not check it on the bare base (the count did not change with my rows).
`origin/master` of mr read 14312c71 at the end (it is not fe4e09b8; I did not fetch).

0 Critical, 0 Important, 0 Minor
