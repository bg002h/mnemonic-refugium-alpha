# Whole-diff review: spec PR 43 build, review r1 fold, r2

Reviewer: independent adversarial whole-diff reviewer (Claude Opus 5.5), 2026-10-05.

Scope:
- The fold of r1 (`whole-diff-mr-pr43-r1.md`): RED `7b22b1d13`, GREEN
  `fa4210175` (`git diff f6330ac68 HEAD`).
- Toolkit manual commit `9288dfe` (`docs/manual/src/40-cli-reference/45-mr.md`).
- A re-check of r1's verdict over the whole `git diff 64900b511 HEAD`.

The spec has not changed since `64900b511` (`git diff 64900b511 HEAD --
design/SPEC_refugium_mr1.md` is empty).

## Verdict

**GREEN: 0 Critical / 0 Important / 1 Minor / 2 Nit.**

- I-1 is fixed. The fix cannot add a seed that does not derive the seat's
  own key.
- The new seedless, plateless header is true in every case it prints.
- M-3 matches the spec clause word for word.
- No new Critical or Important finding appears anywhere in `64900b511..HEAD`.
- r1's deferred M-1, M-2 and Nits still stand as r1 described them.
- One new Minor (M-4) predates the fold. R5-1's GREEN introduced it and r1
  missed it.

## What was checked, and how

Empirically, in a scratch copy under `/home/claude/refugium-build/` (since
deleted), I ran 18 probe shapes. Each shape ran `export`, then ran the
printed spend line (the capitals filled in) through `mr member --for-spend`,
then read the recipe's per-path lines.

### I-1: which seeds `stem_inputs` keeps

`crates/mr-cli/src/export.rs:1988-2022`

**What it adds.** A seed is added only from a `SeedSeat` with `agrees_with`
set at a seat filled by `Filler::Key` or `Filler::PubkeysTlv`. Every such
`SeedSeat` is recorded in `seating.rs` only after `same_key(xpub(seed, i),
fill.xpub)` (`every_seed_lines` L1613-1690; the (a0) `matching` check
L1905-1908). So a seed is kept only when it derives exactly the key at that
seat.

**Funds-safety questions:**
- *A seed that is another seat's.* It does not agree and is not added.
  Probe: `OH.keyed([1])` with a stranger of letter B gives the plates
  header, no `--seeds`, and the warning "derives no seat's key".
- *A passphrase.* Agreement cannot hinge on a passphrase that was not
  given: `export` takes no passphrase (`export.rs:1159-1175`). A
  passphrased owner's bare words (`#pw` spec) derive no key and are not
  added (probe).
- *Hot child versus parent.* The only child-flavoured `SeedSeat` is "a hot
  child's parent beside the hot seat", which `same_key` checks against the
  child it derives.
  - `hot_fx().fully_keyed()` with the parent given: the line carries the
    parent. `member` run as printed says "path @3: your seeds sign it",
    which is true, since the parent derives the BIP-85 child. That is the
    same as `member --for-spend` with the same inputs.
  - The child's own words give "path @3: your seeds sign it" (letter K
    note).
  - No mix-up appears in either case.
- *Alternative seatings.* `seed_seats` comes from the base seating, but a
  TLV seat's xpub is the same in every `Enumerated` choice. A TLV seat is
  never a candidate seat, so the fold's new arm is choice-invariant.

**Recipe order (R4-15 / R3-3), with keyed and plate-filled seats mixed:**

| Shape | Line carries | `member` as printed |
|---|---|---|
| `OH.keyed([1])`, heir seed + plate @0 (the fold's row) | `--seeds "GIVEN_SEED_1" --keys "@0=…"` | "path @1: your seeds sign it", heir rule |
| `OH.fully_keyed()`, heir seed only | `--seeds "GIVEN_SEED_1"`, no keys | @0 "nothing you gave signs it", @1 "your seeds sign it"; DESTINATION is the heir's own wallet, "not to the current epoch" |
| `OH.keyed([0])`, owner seed + plate @1 | `--seeds "GIVEN_SEED_1" --keys "@1=…"` | @0 "your seeds sign it", @1 nothing; owner DESTINATION (`mr address`) |
| `MULTI.keyed([1,2])`, seeds of @1, @2 + plate @0 | `--seeds "GIVEN_SEED_1,GIVEN_SEED_2" --keys "@0=…"` | "path 2 of @0, @1, @2: your seeds sign it" |
| `MULTI` letters A,B,A, @0 keyed, seed A + plates @1, @2 (one seed agreeing with a keyed and a plate seat) | seed once, both plates | "your seeds sign it" (A signs two seats) |
| `MULTI` letters A,B,A, @0 and @2 keyed, seed A + plate @1 (one heir seed filling two keyed seats) | seed once, plate @1 | "your seeds sign it" |

In every row the line is what `member --for-spend` takes with the same
inputs. The heir's path leads, with the heir's sweep rule, whenever her
seed is on the line.

Sealed, executor and open heirs differ only in what their kit holds:
- the sealed heir: her own seed and kit plates, with a keyed or plated
  seat;
- the executor heir: her seed and every plate;
- the open heir: her seed and the card.

All three reduce to the rows above, together with r1's plate row
`r5_1_export_spend_line_keeps_seed_beside_plate`.

### The new header (`spend_header_for`, `mr-codec/src/export.rs:393-428`)

**When it prints.** `NO_SEED_NO_PLATE_ON_LINE` prints only when the notes
are empty and `bound` is empty. In that case:
- no seat on the line is seed-, child- or plate-filled;
- `export` prints a spend line only for a seating with no missing seat
  (`export.rs:1065`);
- so every seat is `PubkeysTlv`-filled.

The manual's "every seat keyed by the card" is therefore exact. With
nothing given on a partly keyed card, `export` refuses ("export needs the
keys"). A `[fp/path]xpub` record is refused by `export`.

**Is it true?** I ran the printed line through `member --for-spend` with
nothing filled in, in every reachable case:

| Card | Recipe says |
|---|---|
| `OH.fully_keyed()` | @0 and @1: "nothing you gave signs it" |
| `OH.fully_keyed()` + a stranger seed | the same; the stranger is warned of and is off the line |
| `LIANA.fully_keyed()` | both paths: "nothing you gave signs it" |
| `OLDER.fully_keyed()` | both paths: "nothing you gave signs it" |
| `hot_fx().fully_keyed()` | "path 2 of @0, @1, @2: nothing you gave signs it: it needs any 2 of …" and "path @3: nothing you gave signs it" |

The header's claim holds in every case.

**Does the spec quote a header?** No. The spec has no "gives no seed",
"counts every plate" or no-seed spend-header text. The only "nothing you
gave signs it" hits (L13686-13688) are `member`'s recipe phrases, which
the new header quotes correctly. Both no-seed clauses are build defaults
and are marked *default* in their doc comments and in TRACE.

### M-3

`sibling.rs:1134` reads "(an `upgrade` card with its (0, 0) md1, the
re-mint input, retired with it; a replaced seed's ms1 plate included, since
the old set's funds need it; a new seed that reuses its letter then puts
two seeds of one letter in those kits, which `create` warns of)".

Spec L6256-6263 has the same words. The section references (§5c, §7) and
the *default*/review notes are stripped, the convention the build already
uses for step (2). Conforms.

### Tests bite

`logs/pr43-fold1-red.txt` shows all 3 rows failing at RED, each on the
asserted behaviour:
- the old plates header, at `:1075`;
- no `--seeds` on the line, at `:1054`;
- the old step (4), at `:1108`.

The plates-header branch is still pinned by
`r5_1_export_spend_line_no_seed_says_add_seeds`. Gate log: 2,508 passed,
0 failed. The 3 new rows ran.

### TRACE

- The 3 rows are real `#[test]` names (`pr43_journeys_r5.rs:1042, 1067,
  1093`), each in TRACE once.
- Quote L14354 "ready command stem for `member --for-spend` (`mr member
  MR1_CARD" is one hit at L14354.
- Quote L6258 "its (0, 0) md1, the re-mint input, retired with it, §5c
  *Moves," is one hit at L6258.
- M12 162 = 0+28+8+51+17+21+37. M13a 377 = 0+122+29+151+55+5+15 (the last
  column is not summed, as before).
- Total 1,911 = 99+459+92+455+202+205+399.
- Deltas: M12 +2 O, M13a +1 O, Total +3.

### Manual `9288dfe`

The three changed passages match the printed text:
- the step (4) quote, up to "…";
- the new header clause after "…, ";
- the agreeing-seed sentence, which now names "a plate or the card's own
  key".

### Secrets

- The new tests assert on placeholders only. `run_spend` never prints the
  seed it substitutes.
- No snapshot, vector or Debug output changed. The gate regenerated
  nothing.

### Re-confirming r1 over `64900b511..HEAD`

- The fold touches only `export.rs` (cli and codec), `sibling.rs`, two test
  files and TRACE.
- No other printed text, seating logic or vector moved.
- r1's item-by-item conformance stands.
- r1's deferred findings are unchanged:
  - M-1: the header still advises a passphrased heir to add a seed `mr`
    cannot take;
  - M-2: the library hot-child warning, when `heir_modes` is `None`;
  - N-1 to N-3.

## Critical

None.

## Important

None.

## Minor

### M-4. A seed given twice puts an unexplained `GIVEN_SEED_n` on the spend line

- **Where:** `crates/mr-cli/src/export.rs:2003-2011` (the agreeing-seed
  loop), against `given_seed_notes` (`export.rs:2044`).
- **Spec:** §7 "ready command stem" (L14354). Manual: "The header says what
  each GIVEN_SEED stands for". JF4-importants-r1 M4 says a heir file is
  read long after the run.
- **Mechanism:**
  - `every_seed_lines` gives a seed's later position p a `SeedSeat` that
    "agrees with seed {first}" at every seat the first position reached
    (`seating.rs:1660-1688`).
  - When that seat is plate- or card-filled, `stem_inputs` keeps both
    `first` and p.
  - `given_seed_notes` finds a seed by `position()`, its first position
    only, so p gets no note.
- **Reproduced:**
  - `OH` with both plates and `--seeds <seed 1>,<seed 1>`: the line has
    `--seeds "GIVEN_SEED_1,GIVEN_SEED_2"` and the header says only
    "GIVEN_SEED_1 is seed 1 (letter B, fp 59ead534)".
  - `OH.keyed([1])` with the seed twice gives the same result.
- **Origin:** R5-1's GREEN `e4ec85d2a` introduced it for the `Filler::Key`
  arm, and the fold widens it to keyed seats. Before PR 43, a seat filled
  by `Filler::Seed(first)` never took the later position.
- **Failure scenario:** the heir who gave her seed twice by mistake reads a
  line naming a second seed that no note explains. She may drop it and get
  `--seeds "X,"`, or wonder which seed it is. Run as printed with the same
  seed twice, `member` passes and its recipe is right. No funds are at
  risk.
- **Fix:** in `stem_inputs`, keep only a seed's first position. For
  example, skip x when x.seed is a later position of a seed already kept:
  pass the `SeedSet`, or skip a `SeedSeat` whose `agrees_with` is the
  "seed {first}" form. Otherwise, note "GIVEN_SEED_2 is seed 2, the same
  seed as seed 1". Add a TRACE row.

## Nit

- **N-4.** The doc comment on `pr43r1_move_step_4_keeps_upgrade_md1`
  (`pr43_journeys_r5.rs:1089`) cites "L6254-6257". The clause is at
  L6256-6258. The TRACE log says L6257-6259 and the TRACE row says L6258,
  which is correct. Align the comment.
- **N-5.** The TRACE log (`TRACE_mr_v0_1.md`, "Spec PR 43 review r1 fold
  log") says the fold keeps a seed agreeing "with a seat filled from any
  non-seed source". The code matches `Key | PubkeysTlv` only, which are
  today's only non-seed fillers, so the wording is accurate. If a filler is
  ever added, the comment and the match would drift apart. No change is
  needed now.
