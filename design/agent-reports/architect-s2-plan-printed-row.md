architect s2-plan-printed-row: 1 answered; 0 prior rulings changed

Question: `briefs/architect-s2-plan-printed-row.md` (coordinator). Repo head
read: 3259acc2 (fold ce0a2096 + its report). Sources read: review r1 I-6,
fold r1 report, spec Build impact 4 (L37835-L37862), spec *Ending* (L37252-L37268),
repo CLAUDE.md *Process gates* (L28-L67), plan step 1-2 (L37-L80), plan row
table L189, edits tsv, `plan-w14s2-s2-check.py` L54, L74, L147-L177, L408-L431.

## Q1. Answer: (a). Keep the row `printed`; add spec edit T19 amending Build impact 4

Why. The repo rule decides whether a row is listed, and its test is what the
row is about, not whether the advisory check flags it: CLAUDE.md L51-L53, "a PR
that writes a TRACE row about a command `mr` prints lists it there, and a row
its advisory check flags that the list does not hold fails". The rule also
names this exact case at L64-L67: "A build plan's own new row of that kind,
listed and marked so as an item of that FOLLOWUP (of one the plan files, where
the spec owes none), gets its "runs nothing printed" line in the commit that
writes the row." `w14s2s2_plan_ending_b_no_boundary` pins printed advice:
plan L189 expects exactly ", so for a coin deposited from then on pass
\`--epoch 1\` to \`mr address\`". That is the same (P) partial-command advice
as the thirteen rows Build impact 4 lists. Spec L37266-L37268 says form (b) is
"unrowed", so no spec row covers it, and the plan adding it is the "plan's own
row" case. Option (b) would change only the quote, so the advisory check stops
flagging the row. The row would still be about a printed command and would go
unlisted, which goes against L51-L53. The gate would also pass by avoiding the
check, not by meeting it: a false PASS of the kind Brian's first priority rules
out. So the fold's (a) stands. The one defect left is the one the fold report
raised at L25: spec Build impact 4 still says "No other row is listed". A
spec/build mismatch in the very text the build reads is cheap to fix. The plan
already carries seventeen SPEC rows applied in P1, so a SPEC row is the usual
way to do it. This was not a tie.

What changes (fold needed: yes, one small fold of the plan; no gate code changes).

1. `design/PLAN_w14s2_s2-edits.tsv`: append one row (tab-separated; fields id, file,
   kind, old, new):

   T19 | SPEC | replace |
   old: FOLLOWUP `w14s2-s2-build-impact` item (4). No other row is listed, except as "not printed" when the advisory check flags it; no other allowlist entry is added
   new: FOLLOWUP `w14s2-s2-build-impact` item (4). The S2 build plan's own partial-command row (P) `w14s2s2_plan_ending_b_no_boundary` (ending (b) of item 4, which no row above covers) is listed and given its line the same way, as an item of that FOLLOWUP. No other row is listed, except as "not printed" when the advisory check flags it; no other allowlist entry is added

   Exact tsv line as tested (scratch copy, not the tracked file):
   `/tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/00430d3f-64cd-4226-a6f6-913e7bc764cf/scratchpad/edits.tsv`, last line.
   Ran: `scratchpad/t.py`. It loads `plan-w14s2-s2-check.py`, points `EDITS` at the
   scratch tsv, and runs `edit_state` pre on the real spec and FOLLOWUPS, then
   `apply_edits` and `edit_state` post. Output: "pre ok 27", "post ok"
   (old occurs once in the spec, new occurs once after applying). Neither T18 nor
   any other row conflicts. `grep -c 'No other row is listed'` in TRACE and
   scripts/: no quote depends on the replaced sentence.

2. `design/PLAN_w14s2_s2.md` L38: "(T1 to T18;" -> "(T1 to T19;".
   Plan step 2 (L68-L73): append to the sentence ending "that makes 14 lines in
   each file." the words " T19 records the same row in spec Build impact 4."
   (optional; the tsv row is what gates).

3. T18 (FOLLOWUPS item (4)), `PLAN_PRINTED`, `allowlist_problems` and its
   self-tests stay as folded in ce0a2096.

Gate counts that change:
- `plan-w14s2-s2-check.py edits pre` / `edits post`: "26 edits as expected" ->
  "27 edits as expected" (ran pre on the head: "edits pre: 26 edits as expected").
- Unchanged: `trace-runs-rows.txt` additions 14 `printed`; allowlist "runs nothing
  printed" lines 14; redall/greenall 23/20 (`test_plan_w14s2_s2_check.py` L50);
  spec rows 36 (17/19); spec gate fixtures 37 after P1.
- For comparison, (b) would have meant: 13/13 lines, T18 removed (25 edits),
  `PLAN_PRINTED` emptied, the self-test for the plan's printed row removed.
  Those are more reverts, and they land on a wrong rule reading.

Note (not a ruling): the row's test is an inline renderer unit test and runs no
`mr address`. That is exactly what its "runs nothing printed" line records as a
known miss. The same command shape (`--epoch <e'>` to `mr address`) is run by
the three `*_advice_address_runs` rows, so no printed command goes unexercised.

## Other finding

- Minor [pre-existing, plan L38 vs L228-L241]: step 1 says the ids' meanings are
  "under "Minors decision"", but that section lists only T1-T16. T17a-c, T18
  (and T19 if folded) have no entry there. Fix: add to that section "T17a-c
  (<the fold's meaning>), T18 (FOLLOWUPS item (4) lists the plan's printed row),
  T19 (spec Build impact 4 lists the same row)". The fold author should take
  T17's meaning from fold 2df20045/ce0a2096; I did not decide it.

Counts: 0 Critical, 0 Important, 1 Minor, 0 Nit; 1 question answered; 0 prior rulings changed.
