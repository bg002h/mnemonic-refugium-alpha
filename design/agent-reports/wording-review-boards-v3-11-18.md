# Wording review boards V3, 2026-11-18

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).

- Appended to design/WORDING_REVIEW.md, at the end of the file (not Part A): the file is append-only and an insertion after BD-W95 would move existing lines. Order at the end: BD-WI3-RULED (after BD-WI5), then a new V3 block.
- 20 new rows, BD-W96 to BD-W115, compared with V2 by stripping svg/style/script, tags and html-unescaping, then a line diff (81 differing lines; board notes dropped; "Move them into the main wallet" is BD-W21, not repeated).
- BD-W96 is frame 5's new warning (V3 open question 4).
- Rows tagged "(post-v1: custom variants)": frame 6 (Variant 3: BD-W99 to BD-W107) and frame 9 (Variant 4: BD-W108 to BD-W115). BD-W97, BD-W98 are on frame 5 (v1) and also drawn on frames 6 and 9.
- BD-WI3-RULED appended; BD-WI3 untouched.
- Checks: trace-quote-check.py 0 new, 0 stale; trace-runs-check.py 0 new, 0 stale.
- Judgement calls (none needed a product decision): the on-screen location labels for the Variant 3 and 4 header and tab-strip rows are inferred from the stripped text order, not from the drawing; the two-part opening lines (date drawn between) are joined into one row.
- The block heading's own count differs from the earlier "(95 wordings ...)" heading, which is left as written.

0 Critical, 0 Important, 0 Minor
