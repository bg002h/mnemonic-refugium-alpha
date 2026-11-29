# J3 build plan: lead author's progress (resume file)

Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-author.md`.
Plan: `design/PLAN_build_fold-j3.md` (not yet assembled). Branch
`plan/fold-j3`, base master `1ae6382c`, branch head at start `cea58b14`.

## Where things are

- Parts (plan sections, briefs, scripts, section outputs):
  `/scratch/code/shibboleth/mr-j3-parts/` (copied into
  `design/plan-fold-j3-parts/` at each checkpoint, without the bulky
  scratch dirs `L-src/` and `M-audit-fixtures/`).
- Lead skeleton worktree `/scratch/code/shibboleth/mr-j3-lead` (scratch,
  never pushed): `2abac883` skeleton, `cbc14e08` lost_text doc fix.
  Patches of both in `mr-j3-parts/skeleton-patches/` (cbc14e08's fix is
  one line in `lost_text.rs`: `<X>` written as a code span).
- Wave-2 base worktree `/scratch/code/shibboleth/mr-j3-w2` (scratch):
  `cbc14e08` → `618217d6` plan-owned edits (`planowned.py`, parts q f m
  l v, on `cea58b14`'s design files) → `dcb49596` RED wave 1 (M, L, V's
  R and E blocks) → `bd6868f4` GREEN M → (GREEN L) → `c54b294f` GREEN V.
- Scripts: `mr-j3-parts/planowned.py` (plan-owned spec/TRACE/FOLLOWUPS
  edits; loads each `X-planowned.md`'s python `part_x`), `gate.sh <w>
  <step|RED> <label>` (build/fmt/clippy/rustdoc/doctest/nextest/quote
  check + checker), `sec-check.py <step> <log> [<sec>]` (reads
  `rows.md`), `assemble.py <out>` (drafted; needs lead-s3, lead-step01,
  lead-stepB, lead-stepZ, lead-s7, lead-s8, lead-d, kills.md).

## Measured

- Base `cea58b14`: `4012 tests run: 4012 passed, 35 skipped`; quote check
  `0 new, 194 allowlisted, 0 stale`.
- Wave-1 replay in `mr-j3-w2` (build, fmt, clippy, rustdoc, doctest exit 0
  and quote check 0 new / 0 stale at every step): RED `4068 run: 4011
  passed, 57 failed` (56 new rows + the rewritten J1 guard; no fj3 row
  passes); GREEN M `4026 passed, 42 failed` step-ok; GREEN L `4027
  passed, 41 failed` step-ok; GREEN V `4064 passed, 4 failed` step-ok
  (the four later-homed V rows).

## Status

- [x] Read brief, J2 author report, J2 parts, J3 FOLLOWUPS, must-decide
  reports, r4 fix texts, §5f in full.
- [x] Lead skeleton (`CardSeatMap` + `card_seat_map()`, `lost.rs` input
  types and `Item::parse`, `lost_text`, `fj3_common` with RV/NA/NS/OD/OM/AY
  and seed A relabelled (<XA> = M; decision D6), six row files,
  plan-owned Q1-Q3). RV measured = r4's (digest `bf51a0595d812e0a`).
- [x] Row table `mr-j3-parts/rows.md` (139 rows now: TRACE 110 + Q1 + Q2
  + V 13 + M 13 + the rewritten `fj1_first_card_outputs_gain_only_j1_lines`).
- [x] Wave 1 (M, L, V) authored, each step-ok in its own worktree, and
  replayed together by the lead (above). Questions so far: L-Q1 (an
  addendum given with `--card`: its hot seat; built A), V-Q1 (`mk1@<i>`
  past the card's seats; built A), M-Q1..M-Q3 (built A each).
- [~] **Wave 2 IN FLIGHT** (launched from base `c54b294f`; worktrees
  `/scratch/code/shibboleth/mr-j3-sec-<X>`; each writes
  `mr-j3-parts/<X>-progress.md` after every block and `<X>-summary.md`
  last): O (agent `a8e22abcedc4f05fd`) **DONE** (step-ok; 13 new rows added; no questions), G (`aff917aec68da2539`) **DONE** (step-ok with O; G-Q1; 11 new rows added), S
  (`a5ebfc4b00e1470b9`) **DONE** (⚠ S-Q1, aside A2 re-graded Important; 8 new rows added), H (`ad911de3b8fd66108`) **DONE** (step-ok integrated with O/G/S drafts; H-Q1; 4 new rows added to rows.md), K
  (`ac8b5c3e3aa469091`) **DONE** (⚠ K-Q1 re-graded Important; 6 new rows + 7 re-pins added), P (`a08a9d5c962e6cb61`; landed, rework DONE: P-Q1 → B, pages b39cc9e3…, RED aecece9c GREEN 43f2248d), T (`af3e38be180b1f45e`;
  toolkit scratch worktree `/scratch/code/shibboleth/mt-j3-sec-T`) **DONE** (rework 1 done: Q3 tag gone, T14)
  (T-summary.md: 19 edits, audit/flag-lint/guard/pdf 0; no questions).
- [~] Lead parts drafted: lead-head, lead-s1, lead-s2, lead-s4, lead-s6, lead-step01, lead-stepB, lead-stepZ, lead-d (14 D blocks, verified to reproduce the skeleton exactly). Still owed: lead-s3, lead-s7, lead-s8, kills.md.
- [x] Trial replay from section files (no K yet), `mr-j3-parts/trial.sh`,
  worktree `/scratch/code/shibboleth/mr-j3-trial`, log `mr-j3-parts/trial1.log`:
  RED `4184 run: 4006 passed, 178 failed` (no fj3 row passes; the 6
  rewritten tests fail); M L V O G step-ok; after S 4 row-text defects
  from integration (S's `s_after_next` reads to stdout's end; G's and O's
  "no line starts `seat @N`" meet AT47's lines). L's M-10 TRACE leg fixed
  by the lead in L-planowned.md; S (fixed: R600's `s_after_next` stops at AT47's end), G (fixed: 6 pins narrowed to AT43/AT50 forms), O (fixed) RESUMED to fix their rows; every section in
  (in flight). P's pages hashes reproduced (b39cc9e3…, 05dd9865…).
- [x] Full trial replay 2 (all sections, from section files), worktree
  `/scratch/code/shibboleth/mr-j3-trial2`, log `mr-j3-parts/trial2.log`:
  capture kits.json 8716 B sha 02002d3a…; RED `4194 run: 3999 passed,
  195 failed, 36 skipped` (182 rows + 13 rewritten; no J3 row passes);
  every GREEN step-ok (M 4014, L 4015, V 4053, O 4083, G 4113, S 4142,
  H 4158, K 4175 passed); P `4196 tests run: 4196 passed, 34 skipped`;
  quote check from RED on `187 rows … (189 pieces: 0 new, 189
  allowlisted); 0 stale`. Regtest and close-gate checks running.
- [x] Regtest 31/31, vendor-freshness OK, script tests OK, identities match (trial2 final).
- [x] Run blocks generated (`run-X.md`), placeholders filled (`fill.py`, `fill-replay.txt`), plan assembled:
  `mr-j3-parts/PLAN_build_fold-j3.draft.md` (24,000 lines, 256 edit blocks, 195 table rows).
- [~] REAL replay from the plan file: worktree `/scratch/code/shibboleth/mr-j3-replay`
  (cea58b14 + planowned + plan, `13b74c70`), `replay-plan.py`; steps 0-1 done as expected
  (RED `4194 run: 3999 passed, 195 failed`), steps 2-12 running (`mr-j3-parts/replay-2-12.log`).
- [ ] (old note) `python3 mr-j3-parts/runblocks.py mr-j3-parts/trial2.log
  /scratch/code/shibboleth/mr-j3-trial2 '<quote line>'`, fill the lead
  placeholders, `assemble.py`, then the real replay from the assembled
  plan file.
- [ ] Assembly: rows.md updated with each section's added rows; kills.md
  from each "Rows homed here"; lead-d.md (D blocks = the skeleton diff);
  lead-s3 (decisions, J3-PLAN-OPEN list, deferred minors), lead-step01,
  lead-stepB, lead-stepZ, lead-s7, lead-s8; `assemble.py`.
- [ ] Replay of the assembled plan from a scratch worktree of
  `cea58b14` + plan-owned commit, every step `step-ok`, final gate.
- [ ] Commit 1 (plan-owned spec/TRACE/FOLLOWUPS: `python3
  mr-j3-parts/planowned.py` on this branch), commit 2 (the plan),
  commit 3 (`design/agent-reports/plan-fold-j3-author.md`), push.

## Next command

Wait for the wave-2 summaries (`ls /scratch/code/shibboleth/mr-j3-parts/*-summary.md`;
O G S H K P T). As each lands: fold its rows into `rows.md`, apply its
RED+GREEN on a copy of `mr-j3-w2` in plan order, checkpoint-push.

## DONE (final)

- Replay from the plan file: every step as expected (see the author report).
- Commit 1 `2fc27766` (plan-owned edits), commit 2 `f3b9806c` (the plan,
  24,075 lines, and `plan-fold-j3-audit.md`), commit 3 the author report
  `design/agent-reports/plan-fold-j3-author.md`; pushed. Nothing in flight.
