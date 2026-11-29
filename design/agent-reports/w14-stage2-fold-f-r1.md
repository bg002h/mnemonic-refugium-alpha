fold F r1: 3 I applied; 1 STOPs

Fold F r1 of the W-14 stage 2 build (Sonnet xhigh), branch `build/w14-stage2`, started at head `46523d27` (checked). Texts are the reviewer's, from `w14-stage2-fold-f-review.md` (coordinator branch, 1e49b239). Every anchor was asserted to occur exactly once (spec anchor after whitespace collapse) before it was replaced. Commits: fix `9f3b8918`, FOLLOWUPS `907550a6`, this record is the third.

## Items
- I-1 done: first cells of `design/PLAN_build_w14-stage2-coverage.tsv` L269 and L274, old -> new as given; the rest of each line unchanged.
- I-2 done: TRACE row `w14s2_late_unlock_rows` Rule replaced as given; spec §6 *Late unlocks are refused*: the insertion follows `(slots in order, a slot's paths in its print order)`. Wrapping: first checked that greedy 74-column wrapping with a 2-space hang reproduces the unmodified bullet exactly, then re-wrapped the bullet's tail (from "opening line as `create` prints it", L25973, to its end) the same way. The reflow puts `"override:` and `--accept-late-unlock"` on two lines; whitespace-collapsed, the text is the original plus the insertion.
- I-3 done: row `w14s2_late_unlock_upgrade` Rule gained the given text at the end of the cell. That Rule has no full stop at all (it ended "...: exit 0"), so "before its final full stop" had one possible position, the end; the text's leading "; " continues the list. Noted, not counted as a choice.
- FOLLOWUPS done: `w14-stage2-fold-f-review-deferred-minors` appended after `w14-stage2-plan-r3-deferred-minors` (the last entry of the file); M-1..M-6 and N-1, each with its first sentence quoted, no origin tags (the report gives none for M-6 and N-1), Status `deferred-minor`, Tier `v0.1-nice-to-have` as its neighbours.

## Gate (run once each, logs under the scratchpad `foldf/` and `/scratch/cache/w14-stage2-build-target/plan-gate-w14-stage2/`)
- `python3 -I scripts/trace-quote-check.py`: exit 0 (4362 rows with a Quote; 196 pieces: 0 new, 196 allowlisted; 0 stale; 0 unparsed). No allowlist entry added.
- `python3 -I scripts/trace-runs-check.py`: exit 0 (646 misses: 0 new, 646 allowlisted; 0 stale; 0 unparsed). Both ran on the tree equal to `9f3b8918`; step 9 of the plan gate re-ran them at `907550a6` with the same counts.
- `bash scripts/plan-gate-w14-stage2.sh` at `907550a6`: exit 1, RESULT FAIL (1 failed, 2 owed). 1 PASS; **2 FAIL**; 3 OWED (265 rows, 191 PASS, 74 MISSING); 4 PASS; 5 PASS; 6 PASS; 7 PASS; 8 PASS; 9 PASS; 10 OWED (18 owed runs lines, 7 of spec PR 119's 11 quote entries); **11 PASS; 12 PASS**; 13 PASS; 14 PASS; 15 PASS; 16 SKIP (crates/ has moved from dd7cf5c7).
- Full nextest: not run by me, as the brief says, but the script's own step 2 runs it and I did not alter the script.

## STOP (1)
Plan gate step 2 FAILs: 4367 run, 4366 passed, 1 failed, `mr-codec::codec_tests w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` (left `18c4b3c3...7ec1`, right `1cf99298...aadb`). The brief says any FAIL is a STOP and its expected list does not name step 2. It is the stop-1 failure (`build-w14-stage2-stop-1.md`, same two hashes, same 4367/4366/1) that fold F's own record (`w14-stage2-fold-f.md`) already shows ("the builder fixes it next"). No code or vector file changed in this fold (`git diff --stat 46523d27..907550a6` is design files only), so it cannot be this fold's doing. Nothing was done about it. Steps 11 and 12 PASS, which was the point of I-1.
