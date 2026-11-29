# Fold report: FIX_xr_held_value_position, review r1 (mr-10)

Branch `fix/xr-held-value-position`, base d8391f60. Fold commit: see head below. Only the FIX document and its gate changed.

## Items
1. M-1/M-4: applied. `H-followups` gains `xr-held-not-an-item-echo` (review text verbatim); section 8 "Nothing is added" and section 9 "the coordinator decides" replaced; Q-1 text unchanged.
2. M-2: applied (`no "zq7x"`).
3. M-3: applied. New block `H-wording` (after the "W-14 stage 2 S6" section, which in the file is followed by Part B; the section sits between them). Listed in the FIX build order and in the gate (`want` list and `ORDER`), placed after `H-trace`, before `H-followups`.
4. N-2: applied. Rows now cite L24056 (neither `none` nor list), L24057 (empty value), L24061 (position of first such value), L24063 (never printed), L24064 (`--held none` names no seat), from `grep` on the tree with `H-spec` applied. The quote-check passes.
5. `xr-held-position-r1-nits`: applied (N-1, N-3, N-4, N-5, N-6; one line each).
6. Counts: blocks 6 -> 7 ("extracted 7 blocks" from the gate); the FIX states no FOLLOWUPS-entry or files-touched count.

## Judgement points (not STOPs, flag for the coordinator)
- Entry `xr-held-position-r1-nits`: the brief gave no Tier line; I wrote `mr`. N-4 and N-5 say "FIX L90"/"FIX L633" in the review; I wrote "The FIX says so" / "The FIX's ..." (line numbers go stale).
- `H-wording` position in apply order (after `H-trace`) and prose placement (end of section 6) were not given.

## Gate (`apply red green`, XR_GATE_LOG=/scratch/cache/fold-xr-held-position-r1/g)
`GATE: PASS (apply red green)`; 7 blocks apply alone and in order; trace-quote-check 0 new; trace-runs-check 0 new; fmt clean; red rows 1-19 as before (17 FAIL, 2 PASS); green rows 1-19 pass. Self-test `XR_GATE_BREAK=1 ... green`: `GATE: FAIL (green)`, row 1 BAD, as stated. Not run: `suite` (no code or test block changed; noted beside the old suite line); the gate ran on a WIP commit with identical block contents, squashed to the one fold commit (the pasted results were added after).
