**⚠ r3: 0C/2I/1M/2N**

# Review r3 (final): spec PR 142, FIXED excision, W-LOUD without override

Head `e06bfe6f`, base `5ed5b66f`, branch `spec/fixed-excision`. Reviewer: Opus, whole
artifact (`git diff 5ed5b66f..e06bfe6f -- design/ scripts/` plus the spec text it touches).
Brief: `coordinator/briefs/review-spec-fixed-excision-r3.md`.

## Findings (appended as found)

### I-1 [pre-existing in §15 Build impact 8, authored by the PR's Opus xhigh author; r1/r2 did not measure it] Item 8's closing postcondition cannot be met, and the fix is an unlisted choice

**Where.** `design/SPEC_refugium_mr1.md` §15 Build impact 8, last sentence (`git grep -n w14s2_fixed` finds nothing outside `design/`); with `scripts/plan-gift-excision-gate.sh:67`, `:108`, `:109`, `:110`.

**Failure (run).** I emulated item 8's deletions (the seven files, every listed `file:line` reference, `.github/workflows/ci.yml` L169-191 and `trace.yml` L32-40, L55-63, L96-105, `w14s2_fixed_typed_parity`) plus item 10's `scripts/w14s2-plan/inventory.py:242` edit (`tools/postcond.py` in my scratch dir; `crates/`, `.github/` and `ci/` are byte-identical between 5ed5b66f and e06bfe6f). The printed check `git grep -n w14s2_fixed -- . ':!design'` still finds two lines:

    scripts/plan-gift-excision-gate.sh:108:  run fixed-inventory-test python3 -I -X utf8 scripts/test_w14s2_fixed_inventory.py
    scripts/plan-gift-excision-gate.sh:110:  run trace-selftests bash -c '... scripts/test_w14s2_fixed_spec.py ...'

The same script also calls the deleted scripts at L67 (every mode) and L109 (`w14s2-fixed-inventory.py`, hyphen form, which the printed grep does not match). No list in §15 names this script. The author's own report calls it "stale history (Minor)" (`spec-fixed-excision-author.md:149`) but §15's check is the thing that fails: a Sonnet build that follows §15 reaches a printed check that fails as printed and must choose between deleting lines 67 and 108-110 (which edits a gift-excision artifact that `scripts/plan-gift-excision-check.py:56` reads: its `check:<name>` coverage test greps this file's text), deleting the script, loosening the grep, or leaving a red postcondition. That is an "implementer must choose" gap plus a printed check that fails (Important by the rules, not Minor by the likelihood test: every build hits it, nothing is unusual).

Nothing runs the script: `git grep -n plan-gift-excision-gate -- .github ci Makefile` finds nothing; it is referenced only by `design/PLAN_gift_excision.md` and `scripts/plan-gift-excision-check.py`. So leaving it untouched is safe and keeps `plan-gift-excision-check.py coverage` intact; only the grep needs to say so.

**Fix text (run).** Two replacements, each anchor present exactly once at e06bfe6f.

1. `design/SPEC_refugium_mr1.md`, §15 Build impact 8, the last two lines. Replace

       scripts/trace-quote-allowlist.txt` exits 0, and `git grep -n
          w14s2_fixed` finds nothing outside `design/`.

   with

       scripts/trace-quote-allowlist.txt` exits 0, and `git grep -n
          w14s2_fixed -- . ':!design' ':!scripts/plan-gift-excision-gate.sh'`
          finds nothing. That gate script is history and is not edited: it still
          names the deleted scripts (lines 67 and 108 to 110), nothing in
          `.github/`, `ci/` or the build runs it, and
          `scripts/plan-gift-excision-check.py` reads its text.

2. `design/FOLLOWUPS.md`, `fixed-excision-build-impact` line (8) (L6752). Replace
   "`git grep w14s2_fixed` finds nothing outside `design/`: `owed-to-build`" with
   "`git grep -n w14s2_fixed -- . ':!design' ':!scripts/plan-gift-excision-gate.sh'` finds nothing: `owed-to-build`".

Run: with both applied in a scratch tree, `python3 -I scripts/trace-quote-check.py` still reports "0 new, 189 allowlisted; 0 stale" and `python3 -I scripts/trace-runs-check.py` "0 new". With item 8's and item 10's edits emulated (`tools/postcond.py`, which runs the printed `git grep` with its pathspecs), the unmodified grep leaves 2 hits (`plan-gift-excision-gate.sh:108`, `:110`); the amended grep leaves 0.

### I-2 [fold: e06bfe6f's printed `cargo check` postcondition meets a19cca1f's list gap (r1 M-3, filed as Minor before that postcondition existed)] Build impact 9's printed check cannot pass: a test file the lists never name still reads `fixed`

**Where.** §15 Build impact 9, the closing sentence added by the r2 fold ("After item 9 and items 6 to 8, `cargo check --locked -p mr-cli --tests` reports no error"); Build impact 6, 7 and 8's line lists; r1 M-3 (`fixed-excision-spec-r1-minors`).

**Failure (run).** In a scratch tree at e06bfe6f (`mr-fixed-excision-r3-scratch`, own `CARGO_TARGET_DIR=/scratch/cache/mr-fixed-excision-r3-target`, cargo 1.85.0) I removed the `fixed` fields as items 6 and 7 list them (`api/typed.rs`, `api/plan.rs`, `plan_analysis/normalize.rs` and `tests.rs`, `kits/refuges.rs`, the `w14s2_plan.rs` sites), then item 8's deletions (`w14s2_fixed_advice.rs`, its `all.rs` lines, `fixed_advice_cli_parity`, `w14s2_fixed_typed_parity`). `cargo check --locked -p mr-cli --tests` gives 23 errors: the 22 `w14s2_fixed_advice` references item 8 lists line by line (advice_runs 94, 96; fi_final 292; fj1_guard 879, 886, 899, 915, 969; jf3_items 2735; jf6_items 2948, 2999; jf_items 2206, 2212, 2217, 2243, 2282, 2289, 2308, 2663, 2669, 2690; m11_member 1228) and one more that no list names:

    crates/mr-cli/tests/api_parity.rs:155:13: error[E0560]: struct `PlanRefuge` has no field named `fixed`

(`fixed: PlanInput::Declared(false),` in `plan_analysis_cli_parity`). The mr-codec side has the same gap: `cargo check --locked -p mr-codec --tests` gives `crates/mr-codec/tests/api.rs:767:24: error[E0609]: no field fixed on type &RefugeView` (`typed_semantic_strings`, the assertion at L766-L773 that compares `refuge.fixed` with the "is fixed: its coins stay where they are" line), plus L961 and L964, which sit in `w14s2_typed_kitview_refuges`, a test the Rewritten list already names. So a Sonnet build that follows §15 reaches a printed check that fails as printed and has to find and edit two unlisted lines. r1 graded this M-3 (Minor, "the compiler catches them") when no §15 sentence promised a clean compile; since e06bfe6f the sentence exists, and by the likelihood test a failing printed check stays Important (no unusual condition: every literal build meets it). No choice is involved in the edit, which is why the fix is one list entry.

**Fix text (run).** In §15 Build impact 7, replace

       `crates/mr-codec/tests/api.rs@5ed5b66f:L139` and `:L358` drop theirs;

with

       `crates/mr-codec/tests/api.rs@5ed5b66f:L139` and `:L358` drop theirs,
       `:L766-L773` (`typed_semantic_strings`) drops its `refuge.fixed`
       assertion, and `crates/mr-cli/tests/api_parity.rs@5ed5b66f:L155`
       (`plan_analysis_cli_parity`) drops its `fixed:` line;

and delete r1 M-3 from `fixed-excision-spec-r1-minors` in `design/FOLLOWUPS.md` (it is folded).

Run: with the L155 line deleted, `cargo check --locked -p mr-cli --tests` leaves exactly the 22 listed `w14s2_fixed_advice` errors (checked: none other); with L766-L773 deleted, `cargo check --locked -p mr-codec --tests` leaves exactly L961 and L964 in `w14s2_typed_kitview_refuges` (a listed rewrite). The anchor sentence occurs once in the spec.

Also run with the I-2 text applied to the spec in a scratch copy (reverted): `python3 -I scripts/trace-quote-check.py` "0 new, 189 allowlisted; 0 stale", `python3 -I scripts/trace-runs-check.py` "0 new", `inventory.py --require-legs` rc 0. The FOLLOWUPS edit is a deletion of the r1 M-3 bullet (`design/FOLLOWUPS.md` L6768); nothing checks that file's text.

## Minors and Nits (one line each)

- **M-1** `design/SPEC_w14_stage2_plan_analysis.md:457` (and its quote in `design/w14s2-plan-coverage.tsv` row C074): "NoHeldSeatOrRegrowPath maps to actual CreatorVerdict::Never only after successful admission." is vacuous since PR 142: W-LOUD refuses before admission completes, so no admitted run ever reaches that mapping, and a build following it would write an unreachable arm. Fails closed (no view holds `Never`), no printed command fails, so Minor. Fix (run: replaced in both files, `inventory.py --require-legs` rc 0, `trace-quote-check.py` 0 new; reverted): replace the sentence with "NoHeldSeatOrRegrowPath has no returned view to compare: W-LOUD refuses the run (mr spec §15)." in the spec and in C074's quote field.
- **N-1** `design/SPEC_mr_codec_api.md:553-554`: "The GUI owns consent/generations, binding snapshots and the final-success gate, and the W-LOUD refusal, which no consent overrides" reads as the GUI owning the refusal; the refusal is `mr`'s (and `mr-codec`'s). Fix: "...final-success gate; the W-LOUD refusal, which no consent overrides (mr spec §15), is the codec's and stays out of the GUI's consent." Run: applied in a scratch copy and reverted; `trace-quote-check.py` 0 new, `trace-runs-check.py` 0 new, `inventory.py --require-legs` rc 0 (no other file quotes that sentence).
- **N-2** §15 Build impact 7 (item 7 as filed) says `signature.sh:L58` and `test_inventory.py:L74` "matching" without saying what must match; the schema count stays 44 (checked: `inventory.py --require-legs` prints `"schema": 44`), so no edit follows. Fix: say "unchanged".

## Design concern (not graded; the architect's to rule if at all)

The W-LOUD refusal (§5c, L16111-16130) offers one way out only in the "why" ("have the heir sweep the funds to a cheaper wallet"); it does not tell a holder who left the creator off every seat by mistake to name the creator on a seat or use `--root`, which the role refusals do (`creator:LETTERS`). A holder reading it literally cannot be led to a wrong card, seat binding or unrunnable command, and rulings W54/W70 settle the no-override point, so this is recorded only.

## Fold accounting (r2 fold and r1 folds)

- Commits since r2's head (15c5b386): `e06bfe6f` only (r2 fold of I-1, with the r2 Minors filed), authored by the coordinator (Opus; effort not recorded in the commit). It yields I-2 (its new printed `cargo check` sentence meets the r1 M-3 gap) and no other C/I/M/N: 0/1/0/0.
- `0b40287a` (E67 item 10, coordinator Opus): 0/0/0/0 in this round (its r2 M-2 is filed).
- r1 fold commits `fd5d1110`, `96bb51fe`, `76cbea6d`, `8d7cd50e`, `592369f4` (Sonnet xhigh): 0/0/0/0 in this round.
- Original Opus xhigh drafts (`3fffb02c` to `c65fea26`): I-1 (item 8's postcondition, a sentence r1 and r2 did not measure), M-1 (stale L457, untouched by the PR), N-1, N-2. Totals: 0C / 2I / 1M / 2N, of which 1I came from the latest fold.

## Checks passed (no finding)

| area | how checked |
|---|---|
| FIXED gone from mr1 spec, codec API spec, plan-analysis spec, E67, TRACE, FOLLOWUPS, WORDING_REVIEW | grep of every `fixed`/`FIXED`/`accept-creator-cannot-spend` hit at e06bfe6f against the void markers (L35000 for 11.2, L36312 for 14) and the keep list in §15 item 9 |
| W-LOUD has no override | §5c L16111-16130: exit 1, "why:" line, "no `override:` line", flag removed (clap exit 2) |
| Restored rows and texts | verbatim against 8b41e843 (spec) and d04e90c9 (code) |
| Remedy wording at 3 src sites and 12 test/vector sites | location list complete (`error.rs:2856`, `kits.rs:335`, `kits.rs:2530`) |
| Counts and names in §15's lists (decisions 1-9, Build impact 1-14, 15 deleted tests, 95 inventory) | resolved against the tree and `inventory.py` |
| `w14s2_typed_shapes_errors` (TRACE L7813) vs `fixed` becoming an unknown-key refusal | consistent (no `ShapesLine` kind recorded) |
| Checkers | `trace-quote-check.py` 0 new / 189 allowlisted / 0 stale; `trace-runs-check.py` 0 new; `test_trace_quote_check.py` OK; `inventory.py --require-legs` rc 0 (110 preserved, 22 tests, schema 44) |
| Snapshot and vector text | `git grep -i fixed` over `crates/mr-cli/tests/snapshots` finds only `m11_golden__member_oh_for_spend_slot1.snap` and `__pinned_constants.snap`; §15 (Snapshots and vectors, L36807-36811) returns both to `d04e90c9`, where `git grep -c -i fixed d04e90c9 -- crates/mr-cli/tests/snapshots` finds none; no vector under `crates/*/tests/vectors` holds a FIXED hit |

0 C / 2 I / 1 M / 2 N
