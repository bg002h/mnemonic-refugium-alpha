# Fold: mr wait-range plan r3 (Claude Sonnet 5.5, claude-sonnet-5-5)

Commits: 1 = 78e1a717d575154bb5a69042eb0d79c6a90baf62 (2 I-1 fix texts); 2 = 60e0674cfc3eea6d93f540f9d48859cbbffc02c4 (filings).

fold-check tail (commit 1): `fold-check: PASS (2 fixes, 1 files changed, 2 commands)`

New ids (all `deferred-minor`, owning phase mr wait-range build; counts matched: r2 1 M + 2 N new, r3 3 M + 2 N):
- mwr-p2-m1 | DISP: not this plan's
- mwr-p2-n1 | DISP: not this plan's
- mwr-p2-n2 | DISP: S0
- mwr-p3-m1 | DISP: S6
- mwr-p3-m2 | DISP: S1
- mwr-p3-m3 | DISP: S1
- mwr-p3-n1 | DISP: S6
- mwr-p3-n2 | DISP: not this plan's
Full DISP lines are in design/PLAN_mr_wait_range.md after `mwr-p1-n2`.
Owed-to-build `mwr-p3-i1` (FOLLOWUPS after `mr-wait-range-bi-7`).

Gate change (needed): the `bis` set-equality (:183-184) accepted only `mr-wait-range-bi-1..7` and the ITEM lines must be exactly 1..8, so
`mwr-p3-i1` could not be wired by ITEM. Smallest change: `bis` also takes `mwr-p3-i1`, the expected list gains it, and the plan has
`- CLOSE mwr-p3-i1 | S6` (the existing CLOSE-per-bi check then covers it). No DISP line for it (it is a bullet, not a `### mwr-*` heading,
so a DISP would break the `mw == disp` equality). Count 23 to 31 in the gate; plan text "The thirty-one deferred-minor" (r3 N-2).

Gate tail: `plan-mr-wait-range-gate: 156 map quotes, 11 rows, 16 sites, 89 tests, 0 miss(es)`

Judgement calls to check: DISP choices were mine within the two allowed forms; mwr-p2-n2 and the S6 `cmp` loop (mwr-p3-m1, S6 assumed as the owner of plan :116-122) are the least certain. No STOPs.

0 C / 0 I / 0 M / 0 N
