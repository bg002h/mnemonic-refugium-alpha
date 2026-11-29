# Fold J, slice J2: J2-OPEN fold (owner rulings 2026-10-14)

Worktree `mr-fold-j2`, branch `spec/fold-j2`, base `10cb00f3`. Fold
author, high effort. No stop.

## Owner rulings applied (Brian, 2026-10-14)

- Q3 = A: AT28 on addenda kept (frozen O24), so consensus block N1
  (AT27 also covers an addendum) is applied (`j2c-apply.py` run without
  `--no-n1`).
- Q9 = A: AT29 prints beside AT76's line for the seat.
- AT26b print-back added, exactly as the ratify gives it.
- Everything else as the consensus text and the ratify's ACCEPTs: Q1
  (AT87c, its remedy split, AT21's empty-<seats> bullet), Q2, Q4 A, Q5
  plain A, Q6 B′, Q7, Q8, and §5e item 8 (a whole command in one
  backtick pair; no J1 text changes).

## What was applied

1. `j2c-apply.py` (with N1), then `j2c-ratify-item5.py`. Both are
   unchanged copies from `scratch-j2-consensus`
   (md5 `c47874886ee3778eacb51fe67450d320` and
   `2f0a6e5bdb4f32b6e4b9f282e7672c0a`). `j2c-apply.py` is byte-equal
   to the Appendix of `fold-j2-open-consensus-text.md`.
2. On top of that, the owner-ruling edits (script `j2c-owner.py`, in
   the session scratchpad, not committed). They exist only in the fold
   commit's diff against the scratch result:
   - Status block: "**J2-OPEN questions** (all ruled, owner,
     2026-10-14; …)". The "pending the owner (its spot stays marked)"
     clauses on Q3 and Q9 are dropped. "Also decided" now names N1
     (AT27 on an addendum) and AT26b.
   - Build impact (1) gains "AT26b printed back". (18) gains AT26b in
     its AT list.
   - §5e intro: "the J2-OPEN questions" becomes "the questions the
     owner ruled". The sentence on marked spots is replaced by "Every
     question J2 left open is ruled (owner, 2026-10-14; the status
     block gives each ruling)."
   - `<!-- J2-OPEN: Q3 -->` and `<!-- J2-OPEN: Q9 -->` are deleted.
   - The J2 steps' step 6 bullet gains ", then AT26b".
   - TRACE: the intro's Gate sentence becomes "The owner ruled every J2
     open question (2026-10-14), so no row's Gate names one." The Gates
     of `fj2_t21_at28_addendum`, `fj2_t21_at28_addendum_runs` and
     `fj2_t21_at29_text` are cleared.

## Byte-equality evidence

- `git diff --quiet 4ac458ec 10cb00f3 -- design/SPEC_refugium_mr1.md
  design/TRACE_mr_v0_1.md scripts/` is true. The base differs only by
  agent reports.
- Scratch copy: the scratch worktree's applied SPEC and TRACE (the
  writer's state) were copied to the scratchpad, and
  `j2c-ratify-item5.py` was run there.
- In `mr-fold-j2`: `j2c-apply.py`, then `j2c-ratify-item5.py`.
- `cmp` of both files gives no difference: **BYTE-EQUAL**. SPEC md5 is
  `310aa0e77026bb9765cef18a69c8a302`; TRACE md5 is
  `2e9e2692db5f7a357c42d63cf8d56a19`.
- The `fj2_root_letters_printed_back` row is byte-equal to ratify
  line 161 (with the `> ` stripped).
- The final files differ from that result only by step 2 above: 11
  spec hunks and 3 TRACE hunks.

## J2-OPEN counts (after the fold)

- SPEC: 1, TRACE: 0. Markers (`<!-- J2-OPEN`): 0.
- The one remaining SPEC hit is the status block's label "**J2-OPEN
  questions** (all ruled, owner, 2026-10-14; …)". It is the record of
  the rulings, not a marker. It is kept so that a grep ties the status
  block to the FOLLOWUPS entry `mr-fold-j2-open-questions`.

## FOLLOWUPS (commit `70e4712a`)

- `mr-fold-j2-open-questions`: a Disposition with each ruling and its
  date, status `resolved 3d90cf06`.
- `mr-fold-j2-spec-carried`: a "ruled" line for Q1-Q4.
  `mr-fold-j-successor-root-seat-map`: O31 is closed by Q1.
  `mr-fold-j3-spec-carried`: Q7 ruled A.
- `mr-fold-j2-build`:
  - (1) gains AT87c and `fj2_root_letters_*`.
  - (4) gains item 8 and `fj2_cmd_*`.
  - (11) reads "a successor or an addendum".
  - (18) gains AT26b, AT87c and the one-pair commands.
  - New `owed-to-build` lines: **(1) AT26b** (row
    `fj2_root_letters_printed_back`, with its negative clause) and
    **(11) N1** (row `fj2_child_at27_addendum`).
- `mr-fold-j-composed-command-backticks`: `resolved 3d90cf06` by J2
  §5e item 8. The tier is noted as understated (Important).
- New entry `mr-fold-j2-open-deferred-minors` (`deferred-minor`):
  - F1-F5 as the writer drafted them. F1 is the Q4 deferred-minor and
    F2 the Q5 one.
  - **One change, to F2:** after the drafted quote, I added the
    citation `design/DESIGN_fold_J.md` L471-472 with that bullet's text,
    as the ratify's §2 confirms. I added it because the owner asked that
    the note's amendment be filed. The note itself was not edited.
  - The ratify's two nits are filed as deferred-minor: AT87c's "the
    line" when a two-root set's kit has two such lines (J3 spec), and the
    N1 row's Status "O" (J2 plan).

## Gate output (on the fold, before committing)

```
$ python3 scripts/trace-quote-check.py | tail -1
3916 rows with a Quote column: 3295 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
$ python3 scripts/test_trace_quote_check.py | tail -1
OK
$ git diff --stat scripts/
(empty; allowlist md5 026614d25368d88baef080bb45a684f5, as the writer and ratify report)
$ cargo build --locked
Finished `dev` profile [optimized + debuginfo] target(s) in 2.28s
```

I scanned the lines the fold adds for model ids, emails and key
material, and found none. After the FOLLOWUPS commit the
trace-quote-check line is unchanged.

## Commits

- `3d90cf06`: the fold (SPEC and TRACE), with the gate output in its
  message.
- `70e4712a`: FOLLOWUPS.
- This report: the next commit.
