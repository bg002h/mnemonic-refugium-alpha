# J2 build plan, Fable S1 fold

Fold author: Opus. Inputs: `plan-fold-j2-open-fable-s1.md` (`3daec68c`),
its measured-claims check `plan-fold-j2-open-fable-s1-check.md`
(`a2be0074`, both claims CONFIRMED). Owner rulings, 2026-10-16:
- Q2 stays B.
- Fable's Q2 Minor is filed as one `deferred-minor`.
- Fable's Q12 side-case Important is folded into Q2's erratum, and fold
  I's heir line changes with it.

## Outcome

The Important is folded. The Minor is filed. The gate passes. Nothing is
marked NEEDS BRIAN. No new Critical or Important was found.

Commits on `plan/fold-j2`, each pushed:
- `8c56a73d`, `4153b736`, `2801fe53` and their progress commits: WIP.
- `545ef9f6`: the fold, with the gate summary in its message.
- This report, in a commit of its own.

## What changed

**The printed line.** Both heir plate checks change: J2's later-card
line (`error::heir_plate_check_chain`) and fold I's first-card line
(`error::heir_plate_check`). Each now prints
`--seeds \"<NAME>_PLATES\"` in place of `--seeds \"<NAME>_PLATE\"`. After
the closing backtick the line reads:

> `, <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one
> pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1,
> <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted
> value each`

**The spec erratum (step Q, now 20 edits).**
- Q6 (§5e): its FIND now starts one line higher, so that it covers the
  `--seeds` line. The gloss list drops "<NAME>_PLATE … the heir's ms1
  plate" and gains the S1 reason.
- Q7 (§7): the same line text.
- Q8: Build impact (13) names `--seeds`.
- Q9: the re-pin clause.
- The branch's SPEC and TRACE were regenerated as `d7447993` plus the 20
  Q edits.

**TRACE.**
- Q10: the fold I row's quote is updated.
- Q11: the paragraph is updated.
- New Q20 adds row **`fj2_heir_check_two_seats`** (kind O, home C,
  file `fj2_seats.rs`, edit R115). Its fixture RJ3H is
  `root_fixtures::j3()` with `--role bob=heir:D,G` in place of Bob's
  and Carol's roles. The row asserts:
  - kit bob lists "ms1 plates: seed D, seed G" and "mk1 plates: seats
    @0, @1, @2, @4, @5";
  - the line appears exactly once, right after the words prefix;
  - run as printed, comma-separated plates exit 0 and one quoted value
    per plate exits 0, each with "seed 1 → seat @3" and "seed 2 → seat
    @6";
  - D's plate alone exits 1 and names seat @6.
- The row lands in step Q (spec/TRACE edits), so the count rises: FJ2
  goes from 73 to 74, the TRACE Total from 3327 to 3328, and the O
  column from 752 to 753.

**Code and rows.**
- C5 changes the format string and its docs.
- R112's `heir_line_q2` now also maps the base line's
  `--seeds "<UP>_PLATE"`. Both guards use it.
- R113 and R114 cover fold I's heir rows, filling `BOB_PLATES`.
- R403, R500, R502 and E2 to E5 cover the four `fj2_heir_check_*` rows'
  literals and fills.
- The comments in C14 and R602 are updated.

**Manual.** T17 and T18 carry the new line.

**FOLLOWUPS.**
- The build line (13) Q2 is updated in Q13 and in both of B36's blocks.
- `mr-fold-j2-plan-q2-heir-bag-plates` gains an S1 disposition (Q14).
- The branch FOLLOWUPS gets the same two lines. Its remaining diff
  against `d7447993`+Q is the direct entries, unchanged.

**Deferred Minor.** New entry `mr-fold-j2-plan-s1-deferred-minor`,
status `deferred-minor`. Spec §7's "numbered form" list (branch
L26237-26246) does not name the heir line.

**WORDING_REVIEW.** J2-W41 is amended and requoted from the spec. J2-W65
is amended with the new quote.

**Plan.**
- §2: item (13) Q2.
- §3.2: an S1 note under Q2, and Q12's side case with its measurements.
- §4.3 and step 2's rows-homed table.
- Step 0: two greps, expected `2` and `1`.
- Every count, taken from the replay.

## Measured exits (installed `mr 0.1.0-dev (d7447993)`, the new line's fills)

Each command was run through `mr verify` with `--keys` filled one quoted
value per mk1 plate.

| Card | `--seeds` fill | exit |
|---|---|---|
| `3of5-2heirs`, testnet, `dan=heir:I,C`, seat map A,H,P,I,C,I,C | I and C comma-separated | 0 |
| same | one quoted value each | 0 |
| same | I alone | 1, seat @4 letter C |
| j3 root mode, testnet, `bob=heir:D,G` | D and G comma-separated | 0 (seed 1 → @3, seed 2 → @6) |
| same | one quoted value each | 0 |
| same | D alone | 1, seat @6 letter G |
| same | space-joined in one quoted value | 1, 150 characters (fails closed) |
| j1, Bob on one seat | D; `PLATE_1` @0's plate; `PLATE_2` empty | 0 |
| same | D plus an ms1 plate that matches no seat | 0 (no seat bound to it) |

No fill yields a wrong card or a wrong seat binding: seeds bind only
when their key matches.

## Beyond-literal choices (none needs a ruling)

- I used Fable's first form, the plural placeholder
  `"<NAME>_PLATES"`. Fable offered "keep the singular placeholder and
  add the gloss" only as an alternative.
- Fable's gloss is joined to the existing `--keys` gloss with ", and",
  the way T20's line joins its glosses. This is recorded in J2-W65.
- The row's fixture and placement are mine: one first-card row, home C.
  There is no later-card row for an heir on two new seats. Q12's "Rows:
  none" stands for the rule, and the later-card line runs the same
  `mr verify` reading of `--seeds`.

## Gate: PASS

The gate ran on a fresh `d7447993` worktree, with the branch's design
files committed on top and toolchain 1.85.0. Every step's `sh` blocks
were extracted from the plan and run verbatim. Each run was captured
once, then grepped.

- **Step 0:**
  - Q: 20 edits applied.
  - Greps: `12`, then `1 1 0 4 1 1 1 1 2 1`; `mk 0.13.0`; fifteen `1`s.
  - E `--check` OK.
  - Base: 3938 run, 3938 passed, 34 skipped.
- **RED:**
  - D 9, R 38, E 12.
  - Capture: 519934 B, sha256 `24db0033…bfee`.
  - TRACE: Total 3254 → **3328**; FJ2 **74** `[0, 36, 0, 34, 3, 1, 0]`;
    75 `fn fj2_`.
  - Build, fmt, clippy and rustdoc exit 0. Quote check: 0 new, 0 stale.
  - nextest: `4012 tests run: 3928 passed, 84 failed, 35 skipped`. No
    J2 row passes. `unexpected: 1`.
- **GREEN:** every step printed `step-ok`, with doctest and trace-quote
  exit 0 and `unexpected: 1`.

  | Step | Tests run | Passed | Failed | Note |
  |---|---|---|---|---|
  | C | 4012 | 3937 | 75 | |
  | F | 4011 | 3955 | 56 | |
  | A | 4011 | 3972 | 39 | |
  | N | 4011 | 3985 | 26 | |
  | K | 4011 | 4003 | 8 | exact-name rows 18/18 |
  | P | 4011 | 4011 | 0 | page hashes as printed |

- **Step 8:**
  - B: 37 edits applied.
  - `cargo nextest run --locked`: `4011 tests run: 4011 passed, 35
    skipped`.
  - These all exit 0: doc, `cargo fmt --check`, clippy on 1.85.0 with
    `-D warnings`, rustdoc, vendor-freshness, the trace quote check
    (0 new / 0 stale), its tests, `plan-edits`' tests, and both
    identity scripts (`matches`).
  - Rows `9 74`, `74 tests run: 74 passed`.
  - Regtest (Core 31.1): 31/31.
  - TRACE FJ2 rows: `74`.
- **M:** all 3 edits apply (`--check`, stand-in values).
- **On the branch:** the §2 check prints `19 True`; trace-quote-check
  reports 0 new / 0 stale; `plan-edits`' tests are OK.
- **Step 9, at toolkit `fc420d11`:**
  - T: 18 edits applied, 365+/17-.
  - `flags-checked`.
  - These all exit 0: guard, mnemonic build, `make audit`, flag-lint
    (12 passed), pdf.
  - Only `45-mr.md` is modified.
- **Identity:** the replayed plan's 38 `sh` blocks and 248 edits are
  byte-identical to the committed plan's. Only count prose changed
  after the replay.
- **Replay artefact, not a plan defect:** step 8's re-pins paragraph
  came out empty. My runner gives each block its own shell, so `$RED`
  from block 1 was unset in block 2. Run by hand with the hashes, the
  same diff lists the re-pinned files.

All scratch worktrees are removed (probe, step C probe, Q
regeneration, replay, toolkit). The scratch scripts and logs remain in
`/scratch/code/shibboleth/mr-s1fold-tools/`.
