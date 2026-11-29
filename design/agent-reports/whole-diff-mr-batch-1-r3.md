# Whole-diff review r3: Refugium batch 1 build (PR 86 at e9ccb574, toolkit PR 106 at 4eda581a)

Independent adversarial review, read-only. Scope: `git diff origin/master...e9ccb574`
(mnemonic-refugium, master at 7413ac72) and `git diff 1b788d7b 4eda581a`
(mnemonic-toolkit; the local `master` ref in that worktree is stale, so the merge base
used is `origin/master`'s, 1b788d7b, giving the PR's three commits). Weight on the
§9 fold (b9e8ffc7, 219fde28, 0b9c272f, abd2c0b9, 4e80ea04; toolkit 4eda581a) and the
master merge 8db5479b.

**Result: 0 Critical, 0 Important.** The fold implements spec §7 `address` *Lists and
groups* and the row-paths line's "Its words" as written. Every new test can fail.
The manual paragraph matches plan §9.5 V1 exactly, and the build prints what it says.

## What I ran (on a `git archive e9ccb574` export, so the worktrees were not touched)

- Built `mr` and the test binaries (`--locked --offline`). The B1 rows by filter
  `test(/b1_/)`: 20 run, 20 passed. `python3 scripts/trace-quote-check.py`: 3676 rows,
  0 new, 189 allowlisted, 0 stale (same as the close commit).
- **Mutants** (one at a time on `handout.rs`; ran `b1_` + `handout` + `address`
  filters, 126 tests). Every one was killed:
  - M1: `and_words` (keys and locks) joins its locks with " " instead of " and ". Killed by `b1_summary_paths_forms`.
  - M2: `and_words` (locks only) joins with " ". Killed by `b1_summary_lists_braced`.
  - M3: `grouped` puts parentheses on an `or` within an `or`. Killed by `b1_summary_lists_braced` (row 13).
  - M4: `count_part` never adds parentheses. Killed by `b1_address_compromised_row_paths_braces`.
  - M5: `grouped` puts parentheses on an `and` within an `and`. Killed by `b1_summary_lists_braced` and the row-paths row.
  - M6: `count_words`'s `and` keeps script order, with no lock partition. Killed by 5 tests, including `m11_golden_address` and both `b1_address_compromised_later_shape_*`.
  - M7: `summary_words`'s list members are treated as `Within::And`. Killed by `b1_summary_lists_braced`.
  - M8: `summary_words`'s `or` members are treated as `Within::And`. Killed by `b1_summary_lists_braced` and `b1_address_shape_summary_braces`.
  - M9: `count_words`'s list members are treated as `Within::Or`. Killed by `b1_address_compromised_row_paths_braces`.
  - These are on top of the implementer's measured mutants in plan §9.7, which I did not redo.
  - The test helpers compare whole lines: `summary_is` checks that there is exactly one summary line and that the address line follows it, and `retired(..)` compares the whole stderr. A partial match cannot pass.
- **Advice lens: probes on real cards** (a temporary test in the export, not kept):
  - `wsh(and_v(v:pk(@2),or_d(pk(@3),and_v(v:multi(1,@0,@1),older(144)))))` prints "E and (D or (1 of {B, C} 144 blocks after each deposit confirms))". The script's reading.
  - `wsh(and_v(v:pk(@1),or_d(pk(@0),older(52560))))` prints "C and (B or 52,560 blocks after each deposit confirms)".
  - `wsh(and_v(or_c(pk(@0),v:older(52560)),pk(@1)))` prints "(B or 52,560 blocks after each deposit confirms) and C".
  - The row-paths line of `wsh(or_d(pk(@2),and_v(v:pk(@0),and_v(v:pk(@1),older(52560)))))` at `off keep` reads "path 1: B and D 328 days after each deposit confirms".
  - The same line at `off keep open` with `or_d(pk(@1),older(52560))` reads "B and (D or less than 1 hour after each deposit confirms)". It is unsimplified, as the spec rules, and true.
  - No probe printed a wrong seat letter. None printed a list whose members could be read as joined by "and"/"or", or a reading weaker than the script.
- **Manual lockstep:** the toolkit paragraph at `45-mr.md:2418-2433` is byte-identical to plan §9.5 edit V1 (16 lines; matched with `grep -Fxf`). Every concrete string in it is pinned by a passing test on the real binary:
  - "3 of {B, C, E, D, F} now; H 65,535 blocks …; G after height 1,260,000" by `b1_address_shape_summary_presets`.
  - "1 of {B, C} and E now" and "D and (2 of {B, C} or E) now" by `b1_address_shape_summary_braces`.
  - "1 of {B, D} now" by `b1_address_shape_summary_open_thresh`.
  - "2 of {A, (B and C), D}" by codec row 10.
  - The create notice "warning: shape <k>: …" by `b1_create_tr_notice_*`.
  - The manual shows no row-paths line, and no other place in the chapter quotes a summary or row-paths list.
- **Master merge 8db5479b:** no conflict touched code. It brought design files only (FOLLOWUPS, plan, spec, six reports), with no change under `crates/` or `vendor/`. Spec §7 `address` now holds no unbraced list except in quoted "before"/"not" contrasts (`grep -nE '[0-9] of \(?[A-H],'`). TRACE quotes are clean. Nothing changed silently.
- **b9e8ffc7** is comment-only: 7/7 changed lines are `///`/`//` doc lines in `handout.rs`. **4e80ea04** is FOLLOWUPS only. Between 0b9c272f and e9ccb574 nothing under `crates/`, `Cargo.*` or `vendor/` changed, so the gate run at the GREEN commit covers the head.

## Critical

None.

## Important

None.

## Minor

None.

## Nits

- **N-1 (from §9 fold, plan text):** `design/SPEC_ERRATA_mr_v0_1.md:14663` says "the rewritten outputs of six earlier B1 rows". Seven earlier test functions changed: plan §9.1 L3490, the RED commit message and spec §4 L9565 all say seven. The text came from the plan's own U edit (plan L5046). Fix: "seven earlier B1 rows".
- **N-2 (pre-existing in batch 1; spec-conformant):** `and_words` (`handout.rs:1607`) moves only an `and` form's *direct* locks to its end. A lock in an `and` nested in an `and` stays mid-line: "B 144 blocks after each deposit confirms and C" (summary, `and_v(v:and_v(v:pk(@0),older(144)),pk(@1))`), and on the row-paths line "B 328 days after each deposit confirms and D". The line has one meaning, since a timelock binds the whole spend, so it is cosmetic. Possible spec wording: "an `and` within an `and` is one `and` form" (flatten before joining).
- **N-3 (from §9 fold, toolkit 4eda581a):** `45-mr.md:2427`: "parentheses also mark where the two mix: ``1 of {B, C} and E now`` …". The first example after the colon has no parentheses (it shows braces), so it does not illustrate the clause that introduces it. The text is V1 verbatim. Possible fix: "for example:" or reorder the two examples.

## Housekeeping

I built in an export at `/scratch/code/shibboleth/.r3-review-scratch` (with an empty
`/scratch/code/shibboleth/.r3-review-scratch-mut`). Neither is in a repo, and the
harness blocks `rm -rf` for me, so the controller may delete both. The real worktrees
are untouched except for this uncommitted report.

0 / 0 / 0 / 3
