# Fold J3: J3-OPEN consensus, fold (Opus, high)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, base `672beded`. Input: `fold-j3-consensus-text.md` (Opus writer), ratified by `fold-j3-consensus-ratify-fable.md` (RATIFY 9 / ERRATUM 0); adopted, owner decision 2026-10-14. SPEC and TRACE were unchanged from `a2acd0c4` (the writer's base) to `672beded` (`git diff --stat` lists only the two newer reports), so every range in the text applied at its stated lines.

**Commits.** (a) `15f806e5` SPEC + TRACE + WORDING_REVIEW; (b) `7ba76f6f` FOLLOWUPS; (c) this report.

## Applied, per item

Each SPEC range was asserted whole (first line, last line and every line between) against the file by script before it was replaced; edits were applied bottom-up so no range moved. Each TRACE old row was asserted present exactly once before it was replaced; each insertion anchor row was found by its unique row name.

| item | SPEC | TRACE |
|---|---|---|
| 1 (Q1) | L22893-22901 (`--held` bullet: one-list sentence, `@<h>` speaks for the hot seat only); L22970-22971 (AT33 gloss) | `fj3_refuse_at33` modified; `fj3_held_hot_seat_not_parent` new (B9) |
| 2 (Q2, C′) | L23248-23251 (When); L23384-23415 (AT48, both forms, gloss) | `fj3_at48_text`, `fj3_at48_shortfall` modified; `fj3_at48_r_empty`, `fj3_at48_not_gone`, `fj3_at48_member_no_plates` new |
| 3 (Q3, D) | L23060-23066 (wait); L23067-23069 (sweep order tie); L23098-23124 (AT38, AT39; Old deposits bullet deleted) | fixture bullet NA/NS added (B9); `fj3_verdict_at38_one_letter`, `fj3_verdict_at38_two_items`, `fj3_verdict_relative_clause` modified; `fj3_verdict_relative_before_absolute`, `fj3_verdict_sweep_order_now_first` new |
| 4 (Q4, D) | L23032-23042 (*Carriers*); L23144 (counted-as-gone line, B1); L23225-23238 (AT50 forms, B4) | `fj3_destroyed_at43`, `fj3_destroyed_never`, `fj3_destroyed_root`, `fj3_destroyed_signer_only` modified; `fj3_destroyed_root_signer_gone`, `fj3_destroyed_rerun_adding_held`, `fj3_destroyed_held_is_carrier`, `fj3_carriers_held_signer`, `fj3_at50_source_root_plate` new (B5, B9) |
| 5 (Q5, B) | L22837 (synopsis); L22847-22849 (`--held` reads one or more values); L22942-22963 (step 2, `--held` checks first, B7) | `fj3_refuse_held_value` modified; `fj3_held_values`, `fj3_held_takes_item`, `fj3_held_none_alone` new |
| 6 (MERGE) | carried by items 1, 5 and 8's texts | `fj3_held_repeated_merges` new |
| 7 (Q6, B) | L22887-22889; insert before L22983 (the step-7 addendum refusal, B2, B3) | fixture list gains AH; `fj3_refuse_at79` modified; `fj3_addendum_needs_base` new |
| 8 | L10139-10150 (status options); L10156-10158 (build note, B8); L10161-10163; L10169-10173; L23728-23749 (J3-OPEN block); L28600-28612 (§7 entry) | none |

Totals: 21 SPEC edits (20 ranges, 1 insert); TRACE 12 rows modified, 2 fixture edits, 16 rows new.

Two anchors matched by a form the text did not spell out, neither needing a choice: the insert anchor at L22983 is the line's start (the text quotes "   - a seat ITEM or a `--held` seat naming no card seat of it:"; the line continues with the refusal), and the TRACE fixture edit "D heir, one shape `J1_TEMPLATE`)." is a substring of a line indented two spaces (a unique match; replaced as a substring, as the writer's "TRACE substitution" implies). The AH fixture edit is likewise a unique substring.

**After items 1-8, per the brief:**
- Removed all 12 `<!-- J3-OPEN: Qn -->` markers (6 inline in §5f: Q1, Q2, Q3, Q4, Q5, Q6; 6 in the J3-OPEN block). `grep -c '<!-- J3-OPEN' SPEC` = 0. 17 SPEC lines still hold "J3-OPEN" (`grep -c`): the two "J3-OPEN questions" headings and citations such as "J3-OPEN Q5, option B"; none is a marker.
- Status entry (L10139-10141): the lead now reads "(each decided 2026-10-14 by Opus+Fable consensus (fold-j3-consensus-text.md), as the option in bold; §5f is written as that option)"; the six "(recommended)" labels read "(decided)".
- J3-OPEN block (L23844-23846): the lead reads "(each decided 2026-10-14 by Opus+Fable consensus (fold-j3-consensus-text.md); each spot above is written as the decided option; …)"; the six "(written)" labels read "(decided, written)".
- TRACE: "J3-OPEN Qn" Gate text dropped from 30 rows. Kept on 1 row: `fj3_at48_member_runs` (item 9, held; the brief says to leave it unchanged).

## Item 9: held for r1

`fj3_at48_member_runs` (BEYOND B6: its KIT_PLATES are records, which `member --for-spend` refuses, exit 1) is unchanged, its Gate "J3-OPEN Q2" included. Held for review r1 by the owner's rule.

## STOP list

0 STOPs; no `<!-- J3-STOP -->` marker. No anchor failed, no two items collided, no quote stranded.

Not changed, noted for r1 (outside items 1-8 and the brief's edits; none blocks the fold):
- §5f's lead (SPEC L22776-22777) still says the status entry lists "the decisions this section takes and its open questions".
- TRACE's J3 header still says "Rows that depend on an open question carry 'J3-OPEN Qn' in their Gate column". This stays true as a rule; only the held row still carries one.
- FOLLOWUPS `mr-fold-j3-build`'s Companion line still says the build starts once "Q1 to Q3 are ruled". The brief limits that entry's edits to its owed-to-build lines.

## FOLLOWUPS (commit b)

- `mr-fold-j3-build`: owed-to-build lines (1), (2), (3), (4) and (5) updated, each citing `15f806e5`. (1) variadic `--held` (`num_args(1..)`, appended, never `required`) and positionals never clap-`required`. (2) the `--held` value and `none` refusals first in step 2, and the addendum refusal first in step 7, with rows `fj3_held_*` and `fj3_addendum_*`. (3) carriers (Q4 D, Q1) and the wait and tie (Q3 D). (4) AT38's <spend>, the counted-as-gone line and AT50's forms, with rows `fj3_carriers_*`. (5) AT48 C′ and its `--keys` gloss. Still one line per build-impact item. Lines (6) to (12) are unchanged.
- `mr-fold-j3-open-questions`: Disposition added; status `resolved 15f806e5`.
- `deferred-minor`, one entry per residual, each quoting the report verbatim (checked by script): `mr-fold-j3-held-merge-other-holder` (L1122), `mr-fold-j3-at41-empty-list` (L1123; ungraded, owning phase J3 spec review r1 to grade it), `mr-fold-j3-at46-as-counted` and `mr-fold-j3-root-made-hot-only-parent` (L1124 holds FP's two residuals, split one per residual; FP L190-195).

## WORDING_REVIEW (in commit a)

J3-W83 to J3-W101 were appended under Part A "J3", all approved as is 2026-10-14 (auto). Each was checked verbatim by script against the folded SPEC, and its line range was measured there. The header and the status line now say J3-W1 to J3-W101.
- Changed: W83 (J3-W8), W86 (J3-W9's hot seat), W87 (J3-W20), W88 (J3-W21), W96 (J3-W54), W97 (J3-W56), W99 (J3-W62's <source>).
- New: W84 (`none` refusal), W85 (addendum refusal), W89 (<spend>), W90 to W94 (counted as gone, its <why> and <rerun>), W95 (AT48 first form), W98 (AT50 root-made form).
- Removed: W100 (J3-W24, the Q3 clause), W101 (J3-W61).

## Gate (on `15f806e5`)

```
$ python3 scripts/trace-quote-check.py
4028 rows with a Quote column: 3407 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 scripts/test_trace_quote_check.py
Ran 22 tests ... OK
```

4028 equals the writer's measurement (item 9 changes no quote). The count was the same before and after marker removal and gate drops, so neither stranded a quote. No allowlist entry was added. `fj3_` row names: 96, all unique.

author: Opus, high
