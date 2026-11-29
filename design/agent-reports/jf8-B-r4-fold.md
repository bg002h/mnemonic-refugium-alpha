# JF8 Part B r4 fold (implementer's report)

Input: `agent-reports/whole-diff-mr-JF8-B-r4.md` (C=0 I=0 M=3 N=3), persisted at 425db60b.

## Shas
- Refugium (branch jf8b): code ad829355 (on 425db60b); docs and this report in the commits after it (see `git log`).
- Toolkit (branch jf8b): e7ac64e9 (on 73566ead), manual 45-mr.md.

## Gate
- `mr-gate` after the code change, run once: fmt, nextest, doctest, clippy, rustdoc, vendor all exit 0; nextest 3188 passed, 31 skipped (1 doctest passed).
- `mr vectors --out` diffed against crates/mr-codec/tests/vectors: no differences.
- Manual `make lint` (with the MR_BIN of this worktree): exit 0.
- RED: the re-pinned row `jf8_badv_m3_mixed_note_names_the_seat_and_its_plate_remints` failed on the old text before the code change.
- Bare-angle-bracket script over the lines this branch added to errata, TRACE and FOLLOWUPS (paragraph-aware, code spans skipped): no hits after the fix. TRACE rows unchanged in number, so counts need no re-sum.

## Findings to changes
- M-1: `kits.rs` `remint_upgrade_keys` clause (and its doc comment) and manual re-mint paragraph reworded to the reviewer's text; row re-pinned and asserts the old words absent; E58 M-3 quote and ST-B6, TRACE row updated; ST-B8 (spec PR 65 default and §7 L13040-13052 "never sparse" vs the built sparse TLV) in E58 and FOLLOWUPS.
- M-2: no behaviour change; ST-B9 (540 s vs 600 s measure; or wording "no epoch `mr current` offers") in E58 and FOLLOWUPS.
- M-3: ST-B10 beside ST-B4 (print in the next smaller unit when N rounds to 0); manual now says the years, days and hours forms can be given back, not the "none" and "less than" forms.
- N-1: bare angle-bracket tokens escaped in FOLLOWUPS, E58 (advice fold section and ST items) and TRACE rows.
- N-2: the two manual sentences repaired (L2354 stray period; the re-mint clause moved after "and no rounds (...)").
- N-3: RED claim in E58 and TRACE corrected to five harness-line failures, one evidence row, six on their own texts, one control, with the scratch-revert binding noted.
- New E58 subsection "Part B: re-check r4 fold".
