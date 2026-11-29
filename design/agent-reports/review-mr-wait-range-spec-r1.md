**⚠ r1: 0C/2I/4M/3N**
Claude Opus 5.5 (claude-opus-5-5)

# Review r1: mr wait-range spec (E88), PR mr#198 head 512f605ae

Reviewer: Claude Opus 5.5 (claude-opus-5-5), medium, 2026-11-19. Brief: coordinator briefs/review-mr-wait-range-spec-r1.md.
Artifact authored in 518fb4dc5 (Claude Opus 5.5, medium). Worktree /scratch/cache/review-mwr-r1 (detached 512f605ae).

## Findings (appended as found)

### I-1 (Important) [518fb4dc5 author, Opus 5.5 medium]: the tie rule contradicts §6's normative lock tie order, and the plant does not implement it
Where: SPEC_refugium_mr1.md §17 item 2 (head :38073-38083, "The lock that sets it is, for the 'alone spends' family, the
counting reading's lock (`paths::Reading::lock`, §6 *Paths*) ... where a block-based lock and a time lock set it together
(equal waits), it is a block wait"), the §6 *Block waits* bullet (:26760-26762, "a tie with a time lock counting as
block-based"), against §6 *Paths* (:26597-26602): "each value carries the lock that sets it: ... an `and` form the lock of
its largest sub, an alternative or a `thresh` the lock of the sub whose value it takes, and on a tie the sub first in the
member's script text order (... r45 M-6)". Code: paths.rs:620-624, 643-646 (`Reading`, first in text order).
Failure: item 2 tells the builder to take `Reading::lock` AND to resolve a tie to the block lock; `Reading::lock` resolves
a tie by text order, so on `and_v(v:pk(@1),and_v(v:after(T),older(2016)))` with T - tip time = 2,016 x 540 s, the
reading's lock is the `after()` (first in text order) and the literal build prints "after 12 days" at the reading sites
(member/address "key @1 alone spends", the hot/cold refusal), while `opens_soon` on the same path prints "after 2,016
blocks (12 to 16 days)". Row 13 (the cold owner kit line, kits.rs:5179 `count.reading` at 600 s) is exactly "the softer
no-cold-owner-key text's binding lock" r45 M-6 governs, so there the two normative texts give two different printed
lines (r45: "at <date>"; E88: "<W> after each deposit"). The gate header admits the plant's reading-based sites do not
break the tie. A Sonnet builder must choose: change `Reading`'s tie order (which moves r45 M-6 for every user of the
lock), add a second tie search at each site, or ignore the tie. Likelihood is low (exact equality of waits), but it is
an undecided cell in the case table and contradictory normative text.
Fix (spec text, §17 item 2, after "it is a block wait"): "For the reading sites (rows 8 and 13) this is a tie-break of
the lock only, not of the wait: among the subs that give an `and` form its largest value, or an alternative or a
`thresh` the value it takes, the first block-based one in script text order carries the lock, and the first in text
order only when none is block-based; §6 *Paths*' text-order rule (r45 M-6) is amended so (errata E88). `opens_soon`
takes the first block-based lock whose opening at 540 s equals the path's." Add the same sentence's amendment to §6
*Paths* and E88's list, and a RED row `e88_tie_reading_block_lock` (codec, m9_guard.rs): on the path above at tip
(1,250,000, 1,800,000,000), delta_time 87,000,000, `reading_wait_text` of the Fast reading of {@1} and `opens_soon`
both give "after 2,016 blocks (12 to 16 days)". (Run in my plant copy: see the RED evidence below.)

### I-2 (Important) [518fb4dc5 author, Opus 5.5 medium]: row 5's time-axis branch is undecided when a height lock sets the opening
Where: §17 item 3 row 5 (head :38109, "the other branch (time axis, or a height the tip has reached) keeps '(<y>
years)'") against item 2 (:38076-38078, "A wait is a block wait when the lock that sets it is block-based: ... a height
`after(H)` above the tip (N = H − the tip's height)") and item 3's preamble ("'Since E88' applies to a block wait only
(item 2)"). Code: handout.rs:459-477 (`axis_of(&p.locks)` over all the path's locks, relative ones included).
Failure: a Build-my-own path with a moved height `after(H)` above the tip and a time `older()` (absolute height plus
relative time is not timelock mixing, card.rs:1985) is on the time axis, so row 5 keeps "opens <date> (<y> years)",
while item 2 calls the same wait a block wait whenever the height lock is the one that sets the opening at 540 s
(t0 + (H − h0) × 540 ≥ tip time + 512 v). The architect's point 2 says "time axis by P1 (a)", but point 3 redefines P1
(a) as "a wait set by a time lock", so the rulings themselves do not settle this cell; a Sonnet build picks either.
Fix (one sentence, row 5's "Since E88" cell, the reading of point 2 as written): replace "the other branch (time axis,
or a height the tip has reached) keeps '(<y> years)'" with "the other branch (time axis, whichever lock sets the
opening, a height above the tip included; or a height the tip has reached) keeps '(<y> years)' (point 2)", and add to
item 2's "Not waits" list: "the far-lock note's time-axis branch (row 5)". If the coordinator reads point 3 as
overriding point 2 instead, the cell must say "on the time axis a height lock that sets the opening prints (<W>), N = H
− the tip's height": either way one sentence, but it is the architect's call (STOP to the coordinator, not mine).

I-1 RED evidence (run): test `m9_guard::rv_e88_tie_reading_vs_opens_soon`, added to my copy of the author's plant
(/scratch/cache/review-mwr-r1-plant, from /scratch/cache/au2-mwr), path
`wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1801088640),older(2016)))))`, tip (1,250,000, 1,800,000,000), delta_time
87,000,000: `opens_soon` = "after 2,016 blocks (12 to 16 days)"; the Fast `Reading` of {@1} = "after 12 days", lock
`PathLock { kind: Time, value: 1801088640, .. }` (FAILED, /scratch/cache/review-mwr-r1-tie.log). One path, two forms at
two sites; the second contradicts item 2. GREEN check of the fix text: the tie-break planted in paths.rs `Reading`
(and/thresh: first block-based among the tied, else first; or: a tied block-based sub replaces a non-block best), full
workspace nextest in the plant copy: see the line under "Runs" below.

## Minors and Nits
- M-1 [518fb4dc5]: Build impact (6) writes <W> in the manual as "\<N\> blocks (\<A\> to \<B\> days)"; for N < 160 the unit
  is hours or minutes (item 1), so §5f's "older than <W>" and the root line's placeholder misstate small waits; write
  "\<A\> to \<B\> \<unit\>" or "(days, hours or minutes)". Likewise L2226-2229's new "a day range under a year too" is
  untrue under 160 blocks ("block count and a range").
- M-2 [518fb4dc5]: §17 *Tests that change*, corpus base hash: the new `E88` exclusion list is not given STAGE2's guard (no
  card string, no header bits; w14s1_codec.rs:812-830 checks STAGE2 only), so §3 *Horizon*'s "every card ... stays
  byte-pinned" now rests on the four refusal vectors holding none, unchecked. Checked now: none of the four holds an
  `mr1` card string. Fix: "the guard below runs over `E88` too".
- M-3 [518fb4dc5]: §17 row 1 says "N the path's largest block `older()`" while item 2 says the lock that sets the wait;
  equal under timelock-mixing refusal (card.rs:1492), but say "(a path mixes no block and time `older()`, card.rs
  TimelockMixing)" so the builder does not wonder.
- N-1: manual L3869 ("``after <delay>, root 1 alone spends shape 0's <path>``") gets no note; only L7620 does.
- N-2: §17 row 2 "when N × 540 s is under one hour (N from 1 to 6)": the warning's existence is still decided by
  `wait < lead` at 540 s (current.rs:557); say "the warning's test is unchanged" to close the cell.
- N-3: the gate's TSV check is presence-only; rows 79/80 (`m10a_hotcold_one_template_test`) map one old string "after 12
  days" to two new ones; fine as pairs, but the TSV header should say rows are pairs, not a substitution map (author M1).

## OWED item placement (screens-plan I-1, `first_receivable_epoch` -> `Ok(None)`)
Belongs in SPEC_mr_codec_api.md §3.10 (:591-712: "What it runs" step 8 :694 and the outcome text), with its own errata
entry (E89), not inside E88 (printed waits). It collides with E88 text in three places the fold must edit: §17 *Status*
("printed text plus one new public `mr-codec` function"; add "and one changed result of `api::first_receivable_epoch`"),
§17 *Tests that change* / Build impact (3) ("Exactly the 89 tests ... no other test changes": `api_first_epoch::
api_first_epoch_none` changes, api_first_epoch.rs:938-975), and FOLLOWUPS (a bi-7 line).
- M-4 [518fb4dc5]: §17 *Tests that change*, `g_unstage_e88`: "item 3's 'Since E88' form back to its 'Today' form, N read
  from <W>" needs the row from the context, and two rows share a prefix with different Today forms: row 8 "after 52,560
  blocks (328 to 402 days)" -> "after 328 days", row 16 "after 52,560 blocks (328 to 402 days), root 1 ..." -> "after
  52560 blocks, root 1 ...". Seen in the plant's fj2_guard failure (left vector, /scratch/cache/review-mwr-r1-tiefix-full.log:614),
  which also holds rows 10 and 12; fj1_guard holds rows 8 and 12 with N = 3 ("after 3 blocks (27 to 33 minutes)" ->
  "after less than 1 hour"). Fix: add "each match is unstaged by its row's whole context as the table's Today column
  writes it (row 16 before row 8)". Not run: `g_unstage_e88` is not planted (gate header), so I did not build it.

## Runs (all mine, rust 1.85.0 = the pin, --locked)
- Gate default on my plant copy, PLANT_TARGET=/scratch/cache/target-review-mwr-r1: rc=0, 283 PASS, 0 FAIL; "92 tests run:
  89 passed, 3 failed" (the three captured-base tests). Log /scratch/cache/review-mwr-r1-gate.log.
- `--self-test`: 5 of 5 caught. `--red` on my base copy (BASE_TARGET=/scratch/cache/target-review-mwr-r1-base): rc=0, both
  behaviour rows fail with "after 12 days" / "less than 1 hour", table row E0432. Log /scratch/cache/review-mwr-r1-red.log.
- Corpus: the plant's `mr vectors --out <copy of base vectors>`: rc=0, exactly the six files §17 names differ from the
  base, and the result equals the plant's committed vectors.
- Hash: `python3 -I design/w14-tools/corpus_base.py <EXCEPT> <STAGE2> <E88>` at 96fcc847 prints "409
  b74eb821923c1e78b8ef6f6604ffb97410890e9421f77472aa7296e1acc1e2ae": the spec's BASE is right.
- I-1 fix, planted (paths.rs `Reading` tie-break to a block-based lock) in my plant copy: full workspace nextest 5033 run,
  5030 passed, 3 failed = the three captured-base tests only; `rv_e88_tie_reading_vs_opens_soon` passes. No existing test
  pins r45 M-6's text-order tie at a time/block tie, so the amendment moves no other output.
- trace-quote-check: 0 new, 193 allowlisted, 0 stale; trace-runs-check: 0 new.
- Toolkit manual 45-mr.md@e43333df: every cited line read; the "Today" texts are there as Build impact (6) says; no other
  manual line prints a changed wait (grep of "alone spends", "confirmation +", "days after", "blocks after", "older
  than", "years)"); L3869 aside (N-1).
- Every form in the spec recomputed by hand against item 1 (1,000; 4,032; 4,320; 4,800; 5,000; 104,120; 260,000;
  312,560; 160,000): all match. A < B holds (B >= N x 660 / unit > N x 540 / unit >= A). Callers' N >= 1: relative locks
  clamp to [1, 65,535] (eval.rs:1309); height sites guard `at <= t` / `w > 0` / `d > 0`.

## Author's choices (judged)
- L3665's "4,800 blocks (30 to 37 days)": sound (4,800 is exactly 30 days at 540 s). Manual sentence wording: see M-1.
- Row names, TRACE section name, FOLLOWUPS slugs: fine. `E88` exclusion list and new BASE: right (hash verified; M-2).
- `g_unstage_e88`: right mechanism, under-specified (M-4). Author I1 (w14s1 hash test added, 89): confirmed. Author M1
  (copy TSV strings, do not derive): agreed; the TSV is pairs. Author M2 (catalog row in coordinator): agreed, owed.
- The left-out σ-paragraph pointer: acceptable; row 8 covers it.

## Not covered by me
TRACE Rule cells (build writes them); `g_unstage_e88` built and run (M-4); CI.

Design concern (ungraded): the tie rule could live at the sites from the path's locks, as `opens_soon` does, instead of
in `Reading`, which other §6 tests share.

Scratch: /scratch/cache/review-mwr-r1-plant, /scratch/cache/review-mwr-r1-base (copies; plant copy holds my tie test and
tie-break), targets /scratch/cache/target-review-mwr-r1{,-base}, logs /scratch/cache/review-mwr-r1-*.log.

Previous round: none (r1). All 9 findings are on the artifact of 518fb4dc5 (Claude Opus 5.5, medium).

C / I / M / N: 0 / 2 / 4 / 3
