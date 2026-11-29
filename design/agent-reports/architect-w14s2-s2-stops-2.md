**⚠ architect w14s2-s2-stops-2: 8 answered; 2 prior rulings changed (S6: its `create` line claims a false epoch at long leads, so it gains "or later"; S6/S7's `current` half: the heir paths come from a new `--heir-seats` flag)**

# Architect rulings on the W14S2 S2 spec STOPs S10-S17 (round 2)

Inputs: fold report `w14s2-s2-spec-fold1.md` and §16 at `spec/w14s2-s2` 2ff2c8ce; round-1
`architect-w14s2-s2-stops.md`; staging U9-U19 (`W14S2_STAGING.md@7c44cb7:L184-227`). `mr` =
`target/debug/mr` at afac5572, run through §16's fixtures with the fold's expander (`run.py`).

## What I checked (run, not read)

- `mr decode CARD_V` shows letters, fingerprints and paths for each seat, and no role.
  `crates/mr-codec/src/current.rs` `older_lines` says "The card records no roles, so every such
  path is marked 'if this is an heir's path'". That is mr's existing way of hedging when it has
  no roles.
- **No card-alone heir set is correct.** VCR (the creator's emergency key on `after(375560)`,
  path 2) at TIP. If every height-`after()` path counted, path 2's pair with Bob (path 3) would
  give B(0) = 375,560 − 56,940 = 318,620, which is at or below the tip, so `current` would answer
  epoch 1. In epoch 1, a deposit before 371,180 opens Bob (d + 56,940 ≤ 428,119) before the
  creator's emergency key (428,121). Epoch 0 opens the emergency key first (375,561 against
  379,940 or later). §6's reorder test names "the heir alone before the owner's recovery key" as
  an inversion mr guards. So the role-free set gives a wrong answer, and I reject it.
- **`mr current` is printed by verbs that have no roles.** `handout.rs:L1831-1851`
  `current_command` (the deadline pointer of `address`, `member` and `export`). Those commands
  must keep running as printed, so `current` cannot refuse when the new flag is absent.
  `create` and `upgrade` print "choose your receiving epoch with `mr current MR1_CARD --network
  signet --height HEIGHT --time TIME --lead LEAD`" (createV L29, upgradeVL L28). Both verbs have
  `--role`.
- **The S6 claim is false at a long lead.** At BEFORE_B (371,179) `current CARD_V` answers
  epoch 0 at `--lead 30d`, epoch 1 at `1y` and **epoch 2 at `2y`**. B(2) = 533,240 − 56,940 =
  476,300 > 371,180, so at 371,180 with `2y` it still answers 2. S6's text, "so `mr current`
  answers epoch 1 from then on", is false for that lead. That is a C-class defect in a printed
  claim.
- Heirs' seats: `kits/refuges.rs:L110-120` `seats_of` gives the seats held through the role
  letters. Regrowth (`spending.rs:L87-98` `closed_seats`) is added only for the creator. So an
  heir's seat set is fixed by `--role` and the card's seat letters, and `create` can print it.
- `current`'s value refusals come from clap, rc 2 ("error: invalid value for '--lead <L>' at
  position 11 (not echoed): …"). Its semantic refusals are rc 1 ("mr: slot 9 does not exist: …").
  `--horizon` is 11 … 63 (10 is the default).
- Arithmetic (python): 375,560 − 56,940 = 318,620; 428,120 − 56,940 = 371,180; 480,680 − 56,940 =
  423,740; 316,060 + 52,560 = 368,620; 375,560 − 26,280 = 349,280.

## S17 (Important): `current` takes the heirs' seats as a flag; without it, a warning

**Choice.** `current` gets a new flag, and `create` and `upgrade` print it in their `mr current`
line. Without the flag, `current` answers by the lead rule and warns when the rule would have
mattered. No card change.
- **Flag:** `--heir-seats <@i,…|none>`, repeatable, one value per heir. Help: "One heir's seats,
  `@i` joined by commas (repeat the flag for each heir), or `none`, as the `mr current` line in
  your kit notes gives them: they mark the heir paths whose after() date moves the answer to a
  later epoch".
- **Heir paths in `current`:** a spending path of the member that some one value's seat set
  satisfies alone. This is the same predicate as `create`'s alone table (`path.satisfied_by`).
  So items 4 and 5 and `Boundary` compute the same set S2 defines.
- **Printed by `create` and `upgrade`:** inside the backticks of the "choose your receiving
  epoch" line, after `--lead LEAD`, add ` --heir-seats <seats>` once for each person holding an
  `heir` role who holds a seat of the card. Order: persons in `--role` order, each person's seats
  ascending. Print nothing when no heir holds a seat. On V: "… `--lead LEAD --heir-seats @2
  --heir-seats @3`, HEIGHT and TIME …". `address`, `member` and `export` keep their `mr current`
  pointer as it is today.
- **Refusals:**
  - Malformed value (clap, rc 2): "error: invalid value for '--heir-seats <@i,…|none>' at
    position <n> (not echoed): one heir's seats as `@i` joined by commas (as `@2,@4`), or `none`".
  - rc 1: "mr: --heir-seats @<i>: the card has no seat @<i> (its seats are @0 … @<n−1>)".
  - rc 1: "mr: --heir-seats none: give it alone, with no other --heir-seats value".
- **Without the flag:** the answer is unchanged from today, and `Answer.boundary` is `None`.
  When the answered member has a pair with j any height-`after()` path (item 4's other
  conditions, pair by S12) and the value is ≤ the tip, one `Answer.warnings` entry is printed on
  stderr, exit status unchanged:
  "warning: if spending path <j> is an heir's: at slot <s>, epoch <e> passed its boundary at block <B>: a coin deposited now opens spending path <i> no earlier than spending path <j>'s after() date; give `--heir-seats` as the `mr current` line in your kit notes gives it, and `mr current` answers past the boundary".
  `none`, or values that name no heir path, print no warning.
- **Typed API:** `current::Query` gains `heir_seats: Option<…>` holding seat sets (`None` = flag
  absent, `Some(empty)` = `none`; the exact type is the fold's call). `deadline_current_line`
  passes `None`.
- **Why.** Correct results come first. The VCR run shows that a card-alone set picks an epoch in
  which an heir opens before the owner's recovery key. A refusal on a missing flag would break
  the `mr current` commands that `address`, `member` and `export` print. Holders take no extra
  step, because the command they are told to run carries the values. The warning keeps the
  no-flag answer from looking like a pass. A tie on syntax: seats rather than `--role`, because
  `create` resolves them and `current` needs no role grammar (hot, executor, helper).
- **W97.** With the printed flag, `current` answers an epoch only while the tip is below its
  boundary. For every heir pair, a deposit at that tip opens i strictly before j's after(), so
  the default never hands out an epoch whose order flips. On VL the flip starts at 371,181 and
  the move comes at 371,180. On V the order never flips, since O_Carol ≥ O_Bob. Without the
  flag, the warning names the case.
- **W100.** `address --epoch` stays the silent override (S7).
- **Vectors:**
  - `current CARD_V AT_B --lead 30d --heir-seats @2 --heir-seats @3` → epoch 1 with S7's line.
  - The same command at BEFORE_B → epoch 0.
  - Without the flag at AT_B → epoch 0 and the warning (block 371,180, paths 3/4).
  - VCR with the flag at TIP → epoch 0 and no line (path 2 is the creator's).
  - VCR without the flag → the warning for paths 3/2, block 318,620.
- **Fold:**
  - Add the `--heir-seats` words to the two `current` rows, and add rows for each vector above
    (VCR needs a CARD_VCR fixture).
  - Add one row for the printed choose line and one for each refusal.
  - §16 Status: one new flag. API §3.9: `Query`.
  - Build impact: `cli-subcommands.list` and the manual's `mr current` section gain the flag.
    Every `create`/`upgrade` output with heirs gains the words (*Tests that change*: listed and
    reported).

## S10-S16

- **S10. Order at the reorder test's point:** by refuge k; within a refuge, item 2's warnings (j
  ascending), then the S3 note, then item 3's warnings (j ascending). Reason: the note qualifies
  item 2's check, so it follows it. Item 3 is `create`-only, so `upgrade` prints the first two.
- **S11. `upgrade` prints item 4's line too**, in the same place, same text, same condition (at
  upgrade's E). Reason: B uses no tip, so S1's reason for "create only" (the tip is not Finish)
  does not apply. The block is the same. A kit made by `upgrade` would otherwise lack the
  reminder. Row: `upgrade MD1_VL TIP INPUTS --funded-address ADDR_VL --index 0` stdout-has
  V's line (VL has B(0) = 371,180, pair 3/4, the same dates).
- **S12. Ties:** among the pairs that give the least A_j(e) − O_i, take the smallest j, then
  the smallest i. Within one j that is S5's i (equal O_i, smallest i). It applies to both lines,
  the S17 warning and `Boundary`. Row: `create VEB TIP INPUTS` stdout-has the V line with
  "spending path 2" for "spending path 3".
- **S13. Item 5's line is the second `Answer.lines` entry**, right after the deadline line. That
  line is entry 0 and always exists when a boundary does, because a height `after()` exists.
  The cap line, the branch-only note, the `older()` lines and then the migration line follow.
  Reason: it gives the reason for the answer and keeps today's first line. A tie, so I took the
  smaller change.
- **S14. The boundary only moves an answer; it never makes or removes a refusal.** Let e' be the
  smallest epoch ≥ the lead rule's answer with tip < B_s(e').
  - When e' is within the top (e_hi, or the slot's last epoch under `--beyond-horizon`, with
    `BEYOND_HORIZON` as today), S7 holds.
  - When no epoch up to the slot's last valid one qualifies, the answer is the lead rule's (its
    branch and lines unchanged) e, and the line (S13's place) is:
    "epoch <e> passed its boundary at block <B>: a coin deposited now opens spending path <i> no earlier than spending path <j>'s after() date, and no later epoch of slot <s> is before its boundary, so this answers epoch <e>".
  - When e' > e_hi without `--beyond-horizon`, the answer is the lead rule's e, and the line is:
    "epoch <e> passed its boundary at block <B>: a coin deposited now opens spending path <i> no earlier than spending path <j>'s after() date, but epoch <e'> is beyond the heir's default scan, so this answers epoch <e> (`--beyond-horizon` answers epoch <e'>)".
  - Lead refusals stand as they are today: they are about the lead, so they stay true.
  - `Boundary` is the answered epoch's.
  - Not rowable on §16's fixtures. The fold may leave the lines unrowed, saying so.
- **S15. Reached boundary:** when B(E) ≤ the run's tip, print the same line with "(estimated
  between <d1> and <d2>)" replaced by "(≈ <date>, reached by this run's tip)". <date> is `mr`'s
  one date for a reached height (`tip::height_date`, as `current`'s deadline line prints it). The
  fold pastes the value from a run. "earliest epoch the tool will hand out" stays: it is the
  hand-out floor that the override uses, and the line says `current` answers later. Rows:
  VS9 (316,060, pair 3/4), VC60 and VC65 (318,620).
- **S6 text fix (C-class, above).** "so `mr current` answers epoch <e+1> from then on" becomes
  "so `mr current` answers epoch <e+1> or later from then on". Two exceptions, checked at the
  run's tip (e_hi only grows with the tip):
  - When e+1 is past slot 0's last valid epoch, the ending is ", and slot 0 has no later epoch".
  - When e+1 is beyond e_hi, the ending is ", and epoch <e+1> is beyond the heir's default scan
    (`mr current --beyond-horizon` answers it)".
  V's row text gains "or later". A guard row: `current CARD_V BEFORE_B --lead 2y --heir-seats @2
  --heir-seats @3` → "slot 0: epoch 2", lacks-part "passed its boundary".
- **S16. n ≤ 0: no item-3 warning.** Reason: it needs a shape with no receivable epoch
  (`eval.rs:L968` sets E to the least e with A + eΔ ≥ tip + lead), so nothing is handed out at
  the tip. No fixture can reach it, so a text would go untested. The fold states the silence.

## Readings

1. S6's line for e = E in every kit's refuge block: **accepted** (S6 placed it per refuge
   after its path lines; `create` prints the block once per kit, createV L123/L183).
2. S7's <e> = answer − 1: **accepted**. When the boundary raised the answer by more than one
   epoch, only answer − 1 keeps "so this answers epoch <e+1>" true.
3. No person is both creator and heir: **accepted**. `--heir-seats` lists heir persons only.
4. Thousands separators for n and B: **accepted** (mr's form, as item 2's h and b).

## Prior rulings changed

1. **S6:** the line gains "or later", plus the two endings above (C-class: false at `--lead 2y`,
   measured). Its j set is unchanged.
2. **S6/S7, `current` half:** the heir set reaches `current` through `--heir-seats`, printed by
   `create`/`upgrade`. Without the flag `current` answers as today and prints the warning, so
   the S7 default holds for the command the kit notes print.

## Needs walk

- rw: how a wallet that rw loads from a card without its roles (if rw has such a flow) learns
  the heirs' seats for `Query.heir_seats`. This is a holder-facing rw choice that the walk never
  touched. Wizard wallets pass the seats rw already holds.

## Fold needed

Yes (Sonnet spec author): §16 items 2-5 and Status, the rows named above, API §3.9 (`Query`,
`Boundary` unchanged), Build impact (3)/(5) (the flag, the manual, the choose line in every
`create`/`upgrade` test with heirs), E68 (S17, S6 fix), STOP list removed. The rule
"Any `mr` flag … change updates the toolkit manual in lockstep" applies.

Counts: ruled 8 / needs walk 1 / readings accepted 4 of 4; prior rulings changed 2; Important 1 (S17, answered).
