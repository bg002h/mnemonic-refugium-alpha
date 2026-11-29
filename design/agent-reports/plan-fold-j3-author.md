# Fold J slice J3 build plan: author's report

**Artifact:** `design/PLAN_build_fold-j3.md` (24,075 lines), branch
`plan/fold-j3`, base master `1ae6382c` (branch head at start `cea58b14`).
Authored by the lead and nine section authors (Opus, high effort): wave 1
M, L, V on the lead's skeleton; wave 2 O, G, S, H, K, P and the toolkit
step T on the assembled M + L + V; assembled and machine-checked by the
lead. Parts, briefs and scripts: `design/plan-fold-j3-parts/` (the plan
is generated from them by `assemble.py`; the plan-owned edits by
`planowned.py`).

**⚠ Two deferred minors re-grade to Important** (both built for the
frozen text, both J3-PLAN-OPEN questions):
- **Q7** (spec aside A2, `mr-fold-j3-spec-asides`): AT47's fresh letter
  can be one a `--sibling` set uses (the verb takes no `--sibling`);
  `create` then refuses the printed command with AT15 (measured, fails
  closed), so a printed command fails as printed. Recommended A for this
  build (as written), B (one sentence after AT47's line 5) for the
  wording review.
- **Q9** (r3 I-4 note with r4 M-3): the destination rule's (b), printed
  for a seed theft too, says "`mr lost-or-stolen` with `hot` prints its
  command"; followed literally on a hot card it makes a successor that
  keeps the stolen seat (a silent wrong card). Recommended **B**, a
  one-clause spec erratum ("`mr lost-or-stolen`, given every item that
  is lost or stolen, prints its command"); built **A** (the frozen
  text), B's swap is five literals listed in step K.

## What the plan covers

- Build impact (1) to (14) of spec "Fold J, slice J3" and every further
  line of `mr-fold-j3-build` (Freeze (r4), item (13), Un-ignore), each
  mapped to its step and closing GREEN commit (§2; its check prints `14
  True`). (13) is the adopted must-decide Q2; (14) is the audit's.
- One RED commit (step 1: the lead's 14 D blocks, the sections' 85 R and
  19 E blocks, the kit guard's base capture, the FJ3 count row), nine
  GREEN steps M, L, V, O, G, S, H, K, P (each complete edit blocks and a
  run block, generated from one template, whose checker prints
  `step-ok`), step 11 bookkeeping (15 B edits) and the full phase-close
  gate, step 12 the toolkit (19 T edits), step 13 the draft PRs, the
  FOLLOWUPS (11) closure (Z1) and the status "ready for review". It
  scripts no review, offer or merge.
- **182 FJ3 rows** (TRACE's 110, Q1's `fj3_compute_renumbered_shape`,
  Q2's `fj3_member_renumbered_shape_paths`, and 70 the plan adds for the
  J2 lessons (a), (b), (c): every input, order and disagreeing leg; by
  section V 13, M 13, O 13, G 11, S 8, K 6, H 4, P 2), counted by step
  1.4's script from TRACE's Kind column: D 0, P 46, W 3, O 121, F 8, V 1,
  A 3; TRACE Total 3,329 → 3,511. Plus 13 existing tests J3 rewrites
  (§4.3's 195 rows). Every row names the one-line mutation it kills
  (§4.3's Kills column).
- **Haiku-proof:** every file change is an edit block (256); the
  generated files (`fold_j_pages.in`, 13 kit vectors) are written by
  committed generators whose output's sha256 the step pins; every step
  decision is "Decided: X"; every count the implementer checks is
  printed by a command; no change in prose.

## Item → step map (summary)

(1) V, closes G; (2) V, closes H; (3) L, closes H; (4) V, O, G, closes
H; (5) S, H, closes H; (6) (7) (8) P; (9) (10) K; (11) T (toolkit PR);
(12) M, K, P, closes P; (13) (14) M; Un-ignore P.

## Decisions (§3.1)

- **D1 Q1** decided: r4 I-1's text verbatim, and one mapping helper
  (`mr_codec::paths::CardSeatMap` via `CardShape::card_seat_map()`, the
  lead's D blocks) every reader uses. **D2 Q2** decided A+: Build impact
  (13) with the heir test; its heir pins on plain `--for-spend` (the
  Fable architect's sentence). **D3 Q3** decided B (the Fable
  architect's text); the review tag was kept out of the printed page
  (found by section P). **D4** the audit: 24 wrong readers fixed and
  pinned, two unreached (Q5), Build impact (14); record
  `design/agent-reports/plan-fold-j3-audit.md`.
- D5 granularity; D6 seed A relabelled (measured: `own_seed('A',0,"")`'s
  child 24/0 is E, HS's parent; relabelled, <XA> = M); D7 `<i>`'s
  grammar; D8 codec rows in mr-cli's `fj3_lost.rs`; D9 step order; D10
  test files; D11 the triage frame (one file per later step); D12 the
  count row; D13 every expectation measured; D14 the J2 build's deferred
  minors (toolkit items in T, the rest stay with J2's pass); D15 texts
  in `lost_text` and `chain_text`; D16 the 70 added rows; D17 the steps'
  own decisions (V-D1 … P-D12).

## J3-PLAN-OPEN questions (9; the build waits for all)

| Q | Question | Recommendation (built) |
|---|---|---|
| Q1 | an addendum given with `--card`: its hot seat (L-Q1) | A, its live base card's (A) |
| Q2 | `mk1@<i>` past the card's seats (V-Q1) | A, not refused (A) |
| Q3 | `member`'s `script:` line on a k ≥ 1 row that drops a key (M-Q1) | A, unchanged (A) |
| Q4 | `create`'s "stored numbering" template on an addendum (M-Q2) | A, unchanged (A) |
| Q5 | two audited readers no fixture reaches (M-Q3) | A, defer as deferred-minor (A) |
| Q6 | AT50 for a seatless hot parent with no carrier left (G-Q1) | A, no line (A) |
| Q7 ⚠ | AT47's letter can be a sibling set's (S-Q1, aside A2) | A now, B for the wording review (A) |
| Q8 | AT48 <letters> with several 2+-seat alternatives (H-Q1) | A, §5f's words (A) |
| Q9 ⚠ | the destination rule's (b) on a seed theft (K-Q1) | **B**, a one-clause erratum (built A) |

## Re-graded deferred minors

Now Important: spec aside A2 (Q7); r3 I-4 note with r4 M-3 (Q9). Every
other deferred minor owned by the J3 plan is decided within the spec
with a row, left Minor with its reason, or a question; each step's
"Deferred minors" and this PR's FOLLOWUPS edits record each
disposition. The ungraded design concerns (r1, r2, r3) are the owner's.

## What the gate does NOT cover (plan §7)

- Whether each row checks its rule beyond the sections' mutations (known
  survivors: O's M-O37/M-O41, S's M8 (H-R), M's `checks.lines`, K's
  guard on AT52's heir list; L-Q1, H-Q1 and Q5's readers have no
  fixture).
- The steps' prose (the blocks are what ran).
- The open questions' other options (Q9 is built for A though B is
  recommended).
- CI's macOS job; a base later than `1ae6382c`; the toolkit after
  `16ba5bbf`; step 13 (the PRs).

## Machine checks (commands and numbers)

- **Replay from the plan file** (`replay-plan.py`: every step's `sh`
  blocks, verbatim, in order; only step 0's worktree creation, `git
  push`, the toolkit branch name and path redirected) on
  `/scratch/code/shibboleth/mr-j3-replay` = `cea58b14` + the plan-owned
  edits + the plan (toolchain 1.85.0, clippy 0.1.85, `MR_REQUIRE_TOOLS=1`):
  step 0 as expected (base `4012 tests run: 4012 passed, 35 skipped`;
  `ANSWERED` count 0, no answer yet); step 1 D 14, R 85, E 19, capture
  `kits.json` 8,716 B sha256 `02002d3a…0a56`, count row 3,329 → 3,511,
  FJ3 182, build/fmt/clippy/rustdoc 0, quote check `0 new … 0 stale`,
  183 `fn fj3_`, `4194 tests run: 3999 passed, 195 failed, 36 skipped`,
  no J3 row passing at RED; GREEN, each `step-ok` with build, fmt,
  clippy, rustdoc and doc tests 0: M (42 edits) 4014 passed, L (2) 4015,
  V (11) 4053, O (2) 4083, G (3) 4113, S (3) 4142, H (3) 4158, K (20 +
  13 vectors; regtest 31/31) 4175, P (17; pages `b39cc9e3…`,
  `05dd9865…`) `4196 tests run: 4196 passed, 34 skipped`; step 11's 15 B
  edits and its gate (nextest 4196/4196, doc, fmt, clippy, rustdoc,
  vendor-freshness OK, quote check and its tests, `plan-edits` tests,
  both identity scripts, the J3 rows `182 tests run: 182 passed`,
  regtest Core v31.1.0 `31 tests run: 31 passed`); step 12's 19 T edits
  at the toolkit's `16ba5bbf`, flag loop clean, `pages: 26 checked, 0
  differ`, guard test, `make audit`, flag-lint `12 passed, 0 failed`,
  PDF all 0. The committed plan's 256 edit blocks equal the replayed
  plan's; its `sh` blocks differ only in one paragraph label of step 11's
  re-pins script.
- An earlier full replay from the section files (`trial.sh`,
  `/scratch/code/shibboleth/mr-j3-trial2`) gave the same counts at every
  step. A first trial (without K) found four integration row-text
  defects (S's block reader, G's and O's "no line starts `seat @N`"
  pins, L's M-10 TRACE leg), each fixed by its section and re-measured.
- Plan-owned edits: quote check `0 new, 194 allowlisted, 0 stale` (step
  1's E blocks then make it 187 / 189). `cargo clippy` always as
  `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH
  cargo clippy --locked --all-targets -- -D warnings`.

## Housekeeping

- Commits: WIP checkpoints (owner's "expect an interruption" rule), then
  `2fc27766` (plan-owned edits), `f3b9806c` (the plan), this report.
- Scratch worktrees left registered (removal needs Brian's word):
  `mr-j3-lead`, `mr-j3-w2`, `mr-j3-w3`, `mr-j3-dchk`, `mr-j3-trial`,
  `mr-j3-trial2`, `mr-j3-replay`, and the sections' `mr-j3-sec-*` in the
  refugium clone; `mt-j3-sec-T` and `mt-j3-replay` in the toolkit clone.
- The lead could not read its own reasoning-effort label; the
  coordinator should check it (RULES: never below medium).
