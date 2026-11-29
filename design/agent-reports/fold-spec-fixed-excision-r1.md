# Fold of spec PR 142 review r1 (branch `spec/fixed-excision`)

Folds the three Important findings of
`design/agent-reports/review-spec-fixed-excision-r1.md` (base head 9295a1e4).
Every fix applied is the report's text at its anchor; two points could not be
applied as the brief wrote them and are STOPs below (nothing improvised).

## Commits

| finding | commit | anchor |
|---|---|---|
| I-1 (option a) | `fd5d1110` | `design/w14s2-plan-coverage.tsv` rows C025, C057, C058, C068, C070, C077, C079, C097 (quote = the PR's paragraph text, 4th field only, targets unchanged); `design/w14s2-plan-legs.json` `w14s2_plan_comparison_basis` `base_rule` (FIXED dropped). 2 files, 9+/9-. |
| I-2 | `96bb51fe` | `design/SPEC_refugium_mr1.md` §15 Build impact 8 (the parenthesis), 9 (the "keeping ..." clause after "items 6, 7 and 8 name") and 9's postcondition (`trace-runs-check.py` reports 0 new). 1 file, 11+/5-. |
| I-3 | `76cbea6d` | `design/SPEC_refugium_mr1.md` new Build impact item 14 (`crates/mr-cli/src/common.rs@5ed5b66f:L779`); `design/FOLLOWUPS.md` `(14)` `owed-to-build` line in `fixed-excision-build-impact`; `design/TRACE_mr_v0_1.md` rows `w14s2_create_flag_accept_creator_cannot_spend` (position 24), `w14s2_upgrade_flag_accept_creator_cannot_spend` (22), `w14s2_wloud_flag` (24), `w14s2_wloud_flag_unneeded` (X 26, RG1 21), `w14s2_wloud_upgrade` (22). 3 files, 12+/5-. |
| Minors and Nits | `8d7cd50e` | `design/FOLLOWUPS.md` entry `fixed-excision-spec-r1-minors`, `deferred-minor`, owner the FIXED-excision build: M-1..M-6 and N-1..N-4, one line each citing the r1 report; nothing fixed. 1 file, 17+. |

## Gate (each commit; outputs are pasted in the commit messages)

All five scripts exit 0 at `fd5d1110`, `96bb51fe`, `76cbea6d` and `8d7cd50e`:

- `python3 scripts/trace-quote-check.py`: 4381 rows with a Quote column; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed. The allowlist is untouched.
- `python3 scripts/test_trace_quote_check.py`: Ran 22 tests, OK.
- `python3 -I scripts/trace-runs-check.py`: 616 misses: 0 new, 616 allowlisted; 0 stale allowlist entries.
- `python3 -I scripts/w14s2-plan/inventory.py --require-legs`: exit 0, `{"paragraphs": 104, "plan_legs": 7, "preserved_tests": 110, "schema": 44, "tests": 22}` (matches the r1 report's measured expectation).
- `python3 -I scripts/w14s2-plan/test_inventory.py`: Ran 20 tests, OK.

## Mechanical notes (no choice involved)

- I-2 item 8: the report's replacement parenthesis already carries "with their callers' uses", so the old sentence's outer "with their callers' uses" after the parenthesis is dropped (otherwise it would say it twice).
- I-3 placement: the report says "append to Build impact 1"; the brief says "a numbered §15 item with a FOLLOWUPS line". I followed the brief: item 14, after item 13, with the report's text verbatim.
- I-3 TRACE: the report gives the full wording for `:7751` (QSG, position 24) and says "by reference" for `:7752`, `:7759`-`:7761`. Those four rows take the same "stderr's first line exactly "error: unexpected argument at position <p> (not echoed)"" form with their measured positions from the report (U1 22; QMS 24; X 26 and RG1 21; U1 22), and name the flag's place ("the flag after QMS's roles", etc.), which the report states for each fixture.

## STOP-1: I-1 "correct §15 item 7 so it no longer promises a build edit for those files"

Does not apply as written. §15 item 7 (L36876-36895) makes no promise about `w14s2-plan-coverage.tsv` or `w14s2-plan-legs.json` (grep of §15 for `tsv`, `legs.json` and `coverage` finds only the unrelated `w14s2-fixed-coverage.tsv` at item 8). Its sentence "after item 10's inventory edit the live checks of `scripts/gate-w14s2-plan.sh` pass ..." stays true now that the two files follow the PR. The r1 report's own fix for option (a) says only "make that edit in PR 142 itself", with no item 7 edit (the item 7 text belongs to option (b)). Question for the controller: is no item 7 change the intended outcome, or should item 7 gain a sentence (for example "the coverage tsv and legs json already follow this PR's paragraphs; the build edits neither")? Proposed wording if wanted: that sentence, appended to item 7.

## STOP-2: I-3 "and an E67 sub-item"

Not written. `design/SPEC_ERRATA_mr_v0_1.md` E67 (L15315 on) lists items 1-9, which mirror §15's nine change items; it has no sub-item form, no item 14 slot, and neither the brief nor the r1 report gives a location, a label or any wording. Question for the controller: should E67 gain (a) a tenth item "10.", (b) a sub-item "4a." under the parser-line item, or (c) nothing, since item 14 is a Build impact item rather than a change item? Proposed wording if (a): "10. `mr-cli`'s `one_value_flag_before` hint (`common.rs`) is not printed for an unknown flag after a one-value flag's value; the retired flag at the end of a command gets §7's bare "unexpected argument at position <p> (not echoed)" line (Build impact 14)." This choice is the controller's; the other E-entries' conventions give no precedent either way.

Counts: applied 1 of 3 I (I-2 whole; I-1 and I-3 applied except the one clause each that STOP-1 and STOP-2 hold); minors filed 10 (6 M and 4 N, one entry); STOPs 2
