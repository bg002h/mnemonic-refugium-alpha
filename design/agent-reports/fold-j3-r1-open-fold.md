# Fold J3 spec: J3-OPEN-R1 picks (Q1 to Q6), fold report

Fold author: Opus, high. Worktree `mr-fold-j3`, branch `spec/fold-j3`, base
`30e15015`. Inputs: `fold-j3-r1-open-architect-opus.md`,
`fold-j3-r1-open-architect-fable.md` (both pick Q1 A, Q2 A, Q3 D, Q4 A, Q5 B,
Q6 A), `fold-j3-r1-fold.md`, `fold-j3-spec-r1.md`.

**Result.** All six applied; **0 STOPs**, 0 `J3-OPEN-R1b` markers. 6 SPEC
and 1 TRACE `J3-OPEN-R1` markers removed. The architects differ in wording
and in how much each row pins, never in a verdict, refusal, printed command,
flag or exit code. Four points need a note: three of Fable's pins dropped
(they were wrong against the spec or undecided by it) and one Opus-only
decision kept (Q4). They are listed under each Q.

SHAs: (a) `7e33a219` SPEC+TRACE+WORDING_REVIEW, (b) `cdb6107c` FOLLOWUPS,
(c) this report (`git log -1 -- design/agent-reports/fold-j3-r1-open-fold.md`).

## Per question

### Q1: AT42's `hot` line (option A)

- **SPEC (L23316-23322): Fable's text.** It states the condition on the parent
  seed directly ("when <P>'s seed has a carrier left and is not compromised …,
  else …"), which mirrors AT44's condition. Opus's text says the same thing,
  phrased through <R>.
- **TRACE: one row, `fj3_at42_hot_successor_child`** (Fable's shape, which
  also covers Q6's I-2 case). It has three cases: the parent compromised
  (`hot signer@0 --held @1`), the parent gone (`hot --destroyed ms1@0
  --destroyed signer@0 --held @1`) and the plain same-child case (`hot --held
  @1`). This replaces Opus's two rows (`…_parent_no_carrier`,
  `…_parent_compromised`). The absence pin is Opus's, which is more specific:
  "again on a new device from B's same child".
- **Dropped from Fable:** "AT43 ends 'then make a successor replacing seats
  @0, @2'". It is wrong as written, because seat @0's "counted as gone" line
  follows the successor line. Its two-seat join ("@0, @2") is also not stated
  for AT43's <list>: TRACE's "joined as a list" form would give "@0 and @2".
  Opus pins neither, so this is not a substance split. The join is noted for
  r2 below.

### Q2: an addendum given alone, its gone seats (option A)

- **SPEC (L23179-23181): Fable's text.** It is Opus's text plus the
  `*Carriers*` cross-reference and the colon form.
- **TRACE: Opus's new row `fj3_addendum_alone_gone_seat`**, not Fable's
  extension of `fj3_addendum_needs_base`. That keeps a refusal row separate
  from an output row.
- **Added from Fable:** "shape 0: never spendable again: its funds are lost".
  AH's one shape is `wsh(multi(2,@0,@3))`, and SPEC L11161 numbers an
  addendum's shapes from 0. Not run: `create --addendum-to` is not built.

### Q3: e_s's reached rule (option D)

- **SPEC (L23129-23135): merged.** The text is Opus's, including the axis
  clause ("at most the tip's on its axis, `--height` … `--time` …, so a lock
  equal to the tip is reached"), with Fable's more precise account of
  `current` ("never answers below `--min-lead` and, with `--min-lead 0`, takes
  a lock equal to the tip as still ahead") and Fable's §7 citation. Both
  claims about `current` match the architects' measurements.
- **TRACE:** the boundary run at `--height 1051560` is a clause of row (i).

### Q4: fixture OD and its two rows (option A, completed)

- **Opus-only, kept:** Opus decided the older-epoch line's place: "right after
  that line (and so before AT48's 'E and S' line)". Opus also defined "could
  change" as "that line, computed with (e, s) in place of (e_s, s), would read
  otherwise or not print". Fable leaves both open, and its rows do not
  contradict them. Fable's row (ii) lists its lines without "in this order".
  I used "could change" in place of Opus's "changes", to match the sentence it
  defines.
- **Fixture OD: both texts merged.** It includes Opus's `create` assertion
  ("slot 0: the @1 path opens at height 1,051,560 (≈ 2031-02-02)") and Fable's
  kit-plate definition. Fable's `<idOD0>` is dropped because no row uses it.
- **Row (i) `fj3_od_at48_reads_e_s`:** Opus's full AT38 and AT48 pins, its
  order (AT48, then the older-epoch line, then "E and S"), its "as well" / "No
  path of it opens" absence and its boundary run, plus Fable's run of the
  printed command at E = 0. The quote is Fable's: "it is read instead at the
  members (e_s, s)".
- **Row (ii) `fj3_od_at43_reads_e_s`:** Opus's row, with its explicit order and
  seat @0's counted-as-gone line. The quote is "A deposit at an older epoch
  opens sooner".

### Q5: `fj3_destination_rule_lines` (option B)

The command is the same in both reports. The gloss merges both ("Alice's run:
her role lists B and D, which fill every seat, the hot seat @2 by B's child,
so no `--keys`"). Exit 0 is pinned and the Gate "J3-OPEN-R1 Q5" is cleared.

### Q6: rows for the new texts and re-runs (option A)

- **SPEC:** Q6's marker removed (no text change). Both reports agree.
- **I-1, `fj3_hot_counted_as_gone_line`:** Opus's name and pins plus three of
  Fable's that the spec supports: "you hold no seat of this card", "shape 1:
  still spendable now by B (its B path)" and "sweep shape 1 now by its B
  path". The quote is Fable's longer one.
- **Dropped from Fable:** "no line starts 'seat @' but one". AT50 prints "seat
  @0 (letter B): assumed safe, since you did not name it" and the same for @1
  on this run, so the pin is false against the spec. Fable's own gloss, "(E
  fills no seat)", shows it meant the counted-as-gone lines. That is Opus's
  pin, which is kept ("no 'counted as gone' line for seat @0 or @1"). This is
  a wording slip, not a split.
- **I-2:** covered by `fj3_at42_hot_successor_child` (Q1).
- **I-6, `fj3_destroyed_root_letters_rerun`:** Opus's new row with its AT50 pin
  and Fable's carrier gloss. It is a new row rather than Fable's extension of
  `fj3_destroyed_root_letters_clause`.

### Paragraph and markers

In the §5f "J3-OPEN-R1 questions" paragraph, each pick reads "**X (decided
2026-10-14 by Opus+Fable agreement
(fold-j3-r1-open-architect-{opus,fable}.md); written)**", and "(recommended)"
is dropped. Q3 gains option D. The lead now says that each pick is written at
its spot.

## STOP list

None.

## Held for r2

- **Out of scope, noted by both architects:** the older-epoch line prints `mr
  member … --for-spend` with a literal "…", so it is not runnable as printed.
  Also, e_s is undefined when every epoch of the slot has a reached lock (the
  tip is past the slot's end), and it is optimistic for a deposit at an epoch
  above e_s.
- **Noted here, ungraded:** the join of a several-seat <list> in AT41's and
  AT43's "replacing seats <list>" is not stated (AT37 says "joined as a
  list"). No J3 row yet pins a two-seat successor line.

## Run what you print (build `cargo build --locked -p mr-cli`, target on /scratch: `mr 0.1.0-dev (30e15015)`; `mk 0.13.0`)

Tip H = 1000000, T = 1900000000. Seeds and records come from
`mr-check-scratch/fx/N.sh` and `HS.sh`, and fixtures were built in the
scratchpad. `mr lost-or-stolen` is not built ("error: unrecognized
subcommand"), so the triage rows (Q1, Q2, Q4's triage lines, Q6) cannot run.
`create --addendum-to` is not built either, so AH cannot be made.

- **Fixture OD:** `mr create --network testnet --height 1000000 --time
  1900000000 --shapes OD.shapes --seat-map B,C --keys "@0=<B0r0>"
  "@1=<C1r0>" --role alice=creator:B --role bob=heir:C
  --no-other-cards-on-these-paths`, with `OD.shapes` as TRACE gives it.
  Result: exit 0; stderr "warning: slot 0 ends at epoch 9,493 (height
  499,951,080, ≈ after the year 9999)". It prints "slot 0: the @1 path opens
  at height 1,051,560 (≈ 2031-02-02)" and "earliest epoch the tool will hand
  out (≥ 30 days): 1". Its one string is
  `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty`.
  It prints "kit mk1 plate for seat @0: `mk encode …` (kit bob)", and that
  `mk encode` runs with exit 0 and gives a 2-string plate.
- **Row (i), the printed AT48 command:** `mr member <OD> --network testnet
  --epoch E --slot 0 --for-spend --height 1000000 --time 1900000000 --seeds
  "<seed C>" --keys "<OD plate @0, both strings>"`.
  - E = 1: exit 0; "path @0: nothing you gave signs it: it needs @0; open now",
    "path @1: your seeds sign it; opens 2031-02-02 (322 days)".
  - E = 0: exit 0; "path @1: your seeds sign it; open now".
- **Row (i)'s boundary (Q3), the same command at `--height 1051560`:**
  - E = 1: exit 0; "slot 0 at epoch 1: deadline height 1,051,560 (reached)",
    "path @1: your seeds sign it; open now".
  - E = 2: exit 0; "deadline height 1,104,120 (≈ 2031-02-09)", "path @1: your
    seeds sign it; opens 2031-02-09 (328 days)".
  - So e_0 = 2 there, and 1,104,120 is the row's opening.
- **HN:** TRACE's command (shapes `J1_TEMPLATE`, `J4_SHAPE_1`; device name on
  stdin). Exit 0, 2 strings.
- **Q5, `fj3_destination_rule_lines`:** `mr member <HN's 2 strings> --network
  testnet --epoch 0 --slot 0 --for-spend --compromised --seeds "<seed B>"
  "<seed D>" --height 1000000 --time 1900000000`. Exit 0; it prints "(a) a
  member of another card …", "(b) a member of the new set, once it is in
  every kit, where such a path is open" and "(c) when neither is ready before
  the thief can act, a plain cold single-sig wallet of yours outside every
  card, as a waypoint: …". These are today's (b) and (c) lines; §5f's are
  Build impact (10).

## Gate (final text, captured once)

```
4037 rows with a Quote column: 3416 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed
trace-quote-check exit=0
test_trace_quote_check: Ran 22 tests, OK, exit=0
fj3 rows: 105 (99 + 6 new), duplicate names: 0
J3-OPEN-R1 markers: SPEC 0, TRACE 0; J3-OPEN-R1b markers: 0
```

No allowlist entries were added. The new rows' quotes are all found.

## FOLLOWUPS and wordings

- `mr-fold-j3-r1-open-questions`: `resolved 7e33a219`, with a disposition
  line and the r2 hold.
- `mr-fold-j3-build`: lines (3), (4), (5) and (10) are updated (Q2, Q3, Q1, Q4
  with fixture OD, Q5 and the new rows). The numbering is kept, and the
  companion line cites the resolution.
- WORDING_REVIEW (auto-approved):
  - J3-W111: AT42 `hot`, when each of its two forms prints (Q1).
  - J3-W112: the older-epoch line's place (Q4).
