# Fold J3 spec: J3-OPEN-R3 Q1, architect (Opus, high)

Question: when the older-epoch line ("a deposit at another epoch may open
sooner or later: run `mr member …`") follows an AT43 line, does its command
carry `--for-spend --compromised`? Head `0aab68c8`, branch `spec/fold-j3`.
Binary `target/debug/mr`, `mr 0.1.0-dev (0aab68c8)` (`cargo build --locked`,
exit 0); `mk 0.13.0`.

## 1. Pick: B

The older-epoch command carries `--compromised` exactly when the shape of the
line it follows is in the sweep order. An AT48 line's shape always is, and an
AT43 line's shape is when it uses a seat of its card's `T_c`. Every other
case prints plain `--for-spend`.

**The decisive reason: what the user does next.** The user runs the printed
command at the member that holds the deposit, then follows what `member`
prints on stderr. The measurements below show the following.

- **Under A, after an AT43 line of a compromised shape**, the command exits
  0. Its stderr holds "migrate on spend: … send the change and this member's
  other UTXOs to the current epoch at the same slot …". That destination is
  the current epoch of the same shape, so the change goes back into a key set
  that the thief's seed is part of. This is review r3 I-4's failure (a wrong
  destination), reached by the other trigger. The run's own "E and S" line
  forbids the same move: "never to a card this run names in its sweep
  order". A therefore prints two contradicting instructions for one shape,
  and only the wrong one sits in the output of the command the user runs.
- **Under B**, the same command prints "destination (§7a): never a member of
  a compromised card; …" and no "migrate on spend" line. That agrees with the
  "E and S" clause, with AT41 ("take no address from shapes <ids>") and with
  AT48's own command for that shape. AT48's command already carries
  `--compromised`, so the user sees the same flag for one shape on both
  lines. Under A the two lines differ.
- **C over-reaches.** C adds `--compromised` after an AT43 line of a shape
  that uses no seat of `T_c` but sits on a card with a compromised shape.
  Plain `--for-spend` there prints "migrate on spend" into the current epoch
  of that same shape, which holds no key the thief has. No thief can reach
  it, so this is not a wrong destination in the I-4 sense. §7a step (4) also
  says "the successor's carried shapes need no sweep".
  - C would also make one shape's advice depend on an unrelated plain item:
    - On a `--destroyed`-only run (row `fj3_od_at43_reads_e_s`), every
      option prints plain.
    - Under C, adding a theft of a seat that shape does not use would switch
      it to the hot-loss destination rule ("no key of the lost device …").
  - That contradicts AT41, which limits "take no address" to the compromised
    shapes. C closes no failure and adds an inconsistency.
- **No option prints a command that fails as printed.** `--compromised` is a
  bare flag. Per `member --help`, it "refuses unless --for-spend", and every
  form of the command has `--for-spend`. Measured: exit 0 with and without
  `--shape`, at E = 0 and at E = 1.
- **B composes with deferred minor r3 M-1** ("print once per shape", owned by
  the J3 plan). The flag is decided per shape of the line followed, so a
  per-shape older-epoch line needs no new rule.

## 2. Machine results

Tip `--height 1000000 --time 1900000000`. Each card was built with `mr
create` from N.sh's records for B, C and F (exit 0 each). Each plate came
from the `mk encode` command on its card's "kit mk1 plate for seat @i" line
(exit 0 each), given as one quoted value. No KIT_SEAT_CHECKS was given.

Fixtures:

- **OQ**, the fold's sketch: one shape,
  `wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))`, Δ 52,560. The
  card is `mr1q2qyyter2scsqyyjl27ejqyzpqqxpxqcyy2v6tnvqq70jcp0nzxce4v2d4zgpn0vqg4efvgc0l74fz48z8t`
  with digest a83bfadae221325f. `create` prints "slot 0: the @2 path opens at
  height 1,051,560 (≈ 2031-02-02)".
- **OM**, two shapes: shape 0 is OD's block, shape 1 is OQ's block, built
  with `--hot-cold-seed` (refused without it) and digest d4ff6b642bfa81c1.
  `create` prints "slot 0: the @1 path opens at height 1,051,560" under shape
  0 and "slot 0: the @2 path …" under shape 1. `member` prints "member @i =
  card @i" for shape 0.
- **OD**, rebuilt with the same records. Its string differs from the fold
  report's; the structure is TRACE's.

| case (which triage line the older-epoch line follows) | fixture, run | flags | exit | key lines |
|---|---|---|---|---|
| AT43, compromised shape (the I-4 failure under A) | OQ, `--epoch 0 --slot 0`, seeds F, plates @0 and @1 | `--for-spend` (A) | 0 | "path @2: your seeds sign it; open now"; **"migrate on spend: when you spend from an older epoch anyway, send the change and this member's other UTXOs to the current epoch at the same slot …"** (1 line); 0 "destination (§7a)" lines |
| same | same | `--for-spend --compromised` (B) | 0 | the same path line; "destination (§7a): never a member of a compromised card; …" plus (a) to (c); **0 lines starting "migrate on spend"** |
| same at E = 1 | OQ, `--epoch 1` | `--for-spend` / `--for-spend --compromised` | 0 / 0 | "path @2: your seeds sign it; opens 2031-02-02 (322 days)"; migrate line 1 / 0; destination line 0 / 1 |
| AT43, shape with no seat of `T_c` on a card with a compromised shape (B vs C) | OM `--shape 0`, E = 0, seeds C, plates @0 and @2 | `--for-spend` (B) | 0 | "path @1: your seeds sign it; open now"; "migrate on spend …" (1 line; it names shape 0's current epoch, where the stolen seed F has no seat); 0 destination lines |
| same | same | `--for-spend --compromised` (C) | 0 | the same path line; the destination rule ("… no key of the lost device can spend …"); 0 migrate lines |
| same at E = 1 | OM `--shape 0 --epoch 1` | both | 0 / 0 | "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; migrate 1 / 0 |
| AT43 on a `--destroyed`-only run, and AT48 | OD, E = 0, seeds C, plate @0 | `--for-spend` / `--for-spend --compromised` | 0 / 0 | "path @1: your seeds sign it; open now"; migrate 1 / 0; destination 0 / 1; "warning: key @1 alone spends now" in both |

On the OD run, the plain form is the existing `fj3_od_at43_reads_e_s` and the
`--compromised` form is `fj3_od_at48_reads_e_s`. Both agree with the fold
report's measurements.

- **Not runnable at this head:** `mr lost-or-stolen` is not built, so the
  triage lines in the rows below are derived from the spec, not measured.
  The derivation is in §4.
- **Quote check:** run on scratch copies of SPEC and TRACE that carry §3's
  text, with `python3 scripts/trace-quote-check.py --spec … --trace …`. It
  exits 0 with "4042 rows with a Quote column: 3421 quote spec text, 621
  cite none; 197 rows with a quote the spec does not hold (199 pieces: 0
  new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed". That is 2
  more rows quoting the spec than at the head, with 0 new misses. The two
  new fj3 names are not duplicated.

## 3. Replacement text

### SPEC §5f *Paths*, the marked spot (L23189-23191 at `0aab68c8`)

Replace these three lines:

```
  I-5; review r2 I-2, I-3), and `--for-spend --compromised` in place of
  `--for-spend` when the line it follows is an AT48 line (review r3 I-4)
  <!-- J3-OPEN-R3: Q1 -->; a valid member (e, s), e ≠ e_s, could
```

with:

```
  I-5; review r2 I-2, I-3), and `--for-spend --compromised` in place of
  `--for-spend` when that shape is in the sweep order: always after an
  AT48 line, and after an AT43 line whose shape uses a seat of its
  card's `T_c` (review r3 I-4; J3-OPEN-R3 Q1, option B); after an AT43
  line of a shape not in the sweep order, `--for-spend` alone, also on
  a card with another shape in the sweep order (that shape uses no seat
  of `T_c`, so `member`'s "migrate on spend" line, which names that
  shape's current epoch, sends nothing where the thief's keys reach); a
  valid member (e, s), e ≠ e_s, could
```

The marker goes. The printed command text is unchanged and contains no
"…". Only the condition for the flag changes.

### SPEC "J3-OPEN-R3 questions" paragraph (L24072-24097)

- "A (written), as review r3 gives it" becomes "A, as review r3 gives it".
- "B, `--for-spend --compromised` whenever" becomes "**B (decided
  2026-10-14 by <the architects' agreement, as recorded for R1>;
  written)**, `--for-spend --compromised` whenever".
- "(no row runs it yet: it needs a fixture … `--held @2`)" becomes
  "(rows `fj3_oq_at43_compromised_older_epoch` and
  `fj3_om_at43_not_compromised_older_epoch`)".

### SPEC Build impact (5) (L10211-10214)

Replace "AT48 (Q2; its command and the older-epoch line's after an AT48 line
with `--for-spend --compromised`, and the "E and S" line's destination
clause, review r3 I-4); rows `fj3_at47_*`, `fj3_at48_*`;" with:

"AT48 (Q2; its command, and the older-epoch line's when the shape of the line
it follows is in the sweep order (after an AT48 line, or an AT43 line of a
compromised shape; J3-OPEN-R3 Q1, option B), with `--for-spend
--compromised`, and the "E and S" line's destination clause, review r3 I-4);
rows `fj3_at47_*`, `fj3_at48_*`, `fj3_oq_at43_compromised_older_epoch`,
`fj3_om_at43_not_compromised_older_epoch`;"

FOLLOWUPS `mr-fold-j3-build` (5) needs the same sync. Its "the older-epoch
line's after an AT48 line" becomes "the older-epoch line's when the line it
follows has a shape in the sweep order (J3-OPEN-R3 Q1 option B)", and its
rows list adds the two names. `mr-fold-j3-r3-open-questions` changes from
`open` to decided.

### WORDING_REVIEW: new entry J3-W126 (the wording is unchanged; only J3-W123's trigger changes)

```
#### J3-W126 — a deposit at another epoch: `--compromised` by the shape (J3-OPEN-R3 Q1, option B)

- Prints: stdout (as J3-W117; J3-W123's form when the shape of the line it follows is in the sweep order: every AT48 line's, and an AT43 line's whose shape uses a seat of its card's `T_c`; J3-W117's form after an AT43 line of any other shape)
- SPEC: L23180-23197
- Source: changed: J3-W123's trigger (J3-OPEN-R3 Q1, option B); the text is J3-W123's and J3-W117's, unchanged
- Status: approved as is 2026-10-14 (auto)

> a deposit at another epoch may open sooner or later: run `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` on its member for its paths
```

### TRACE

**(i) Fixtures.** Insert after OD's definition (after TRACE L6712, "plate for
seat @0" line prints (Bob's kit holds it).):

```
- OQ and OM (J3-OPEN-R3 Q1, option B): OQ is `mr create --network
  testnet --shapes OQ.shapes --seat-map B,C,F --keys @0=B0r0 @1=C1r0
  @2=F2r0 --role alice=creator:B --role bob=heir:C --role
  carol=cosigner:F --no-other-cards-on-these-paths` with the tip,
  `OQ.shapes` one block: `template
  wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))`, `slots
  none`, `delta-blocks 52560` (e_0 = 1, as OD's); the fixture asserts
  that `create` prints "slot 0: the @2 path opens at height 1,051,560
  (≈ 2031-02-02)". OQ's kit plates for seats @0 and @1 are the plates
  the `mk encode` commands of its "kit mk1 plate for seat @0" and "kit
  mk1 plate for seat @1" lines print (carol's kit holds both). OM is
  the same command with `--shapes OM.shapes` and `--hot-cold-seed`
  added before `--no-other-cards-on-these-paths`, `OM.shapes` two
  blocks: OD's block (shape 0), then OQ's block (shape 1); the fixture
  asserts that `create` prints "slot 0: the @1 path opens at height
  1,051,560 (≈ 2031-02-02)" under "shape 0" and "slot 0: the @2 path
  opens at height 1,051,560 (≈ 2031-02-02)" under "shape 1". OM's kit
  plates for seats @0 and @2 are the plates the `mk encode` commands of
  its "kit mk1 plate for seat @0" and "kit mk1 plate for seat @2" lines
  print (bob's kit holds both).
```

**(ii) Edit `fj3_od_at43_reads_e_s`.** Replace its "(printed once; no
`--compromised`: it follows an AT43 line, review r3 I-4)" with "(printed
once; no `--compromised`: its shape is not in the sweep order, this run
naming no plain item; review r3 I-4; J3-OPEN-R3 Q1, option B)".

**(iii) Two new rows**, after `fj3_od_at43_reads_e_s`:

```
| §5f | L23190 | "when that shape is in the sweep order" | (J3-OPEN-R3 Q1, option B; review r3 I-4) OQ, `ms1@0 --destroyed ms1@1 --destroyed signer@1 --held @2`: exit 0; "you hold seats @2"; "Not an emergency today. Whoever holds the ms1 plate of B cannot spend any shape alone."; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by F (its F path)", "a deposit at another epoch may open sooner or later: run `mr member <OQ's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (its shape is in the sweep order), the line starting "E and S: " and ending "never to a card this run names in its sweep order", "then make a successor replacing seats @1"; "sweep order: shape 0"; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its F path opens to you at height 1,051,560; then sweep it with `mr member <OQ's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."; exactly one line starts "a deposit at another epoch"; no line holds "as well" or "No path of it opens"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed F's words>", KIT_PLATES OQ's kit plates for seats @0 and @1 (one quoted value each) and no KIT_SEAT_CHECKS: exit 0, "path @2: your seeds sign it; open now", and its stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend"; with E = 1: exit 0, "path @2: your seeds sign it; opens 2031-02-02 (322 days)", the same destination line and no line starting "migrate on spend" | O | FJ3 | fj3_oq_at43_compromised_older_epoch | |
| §5f | L23193 | "after an AT43 line of a shape not in the sweep order" | (J3-OPEN-R3 Q1, option B, not C) OM, `ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; "you hold seats @1"; "EMERGENCY. Whoever holds the ms1 plate of F can spend shape 1 now without anyone else: F alone meets its threshold. Sweep shape 1 first."; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OM's strings> --network testnet --shape 0 --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (no `--compromised`: shape 0 uses no seat of `T_c`, though shape 1 of the same card is in the sweep order), the line starting "E and S: ", "shape 1: frozen until height 1,051,560, then spendable by F (its F path)", "then make a successor replacing seats @0"; "sweep order: shape 1"; AT48 "you cannot sweep shape 1 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats."; exactly one line starts "a deposit at another epoch"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OM's kit plates for seats @0 and @2 (one quoted value each) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" and no line starting "destination (§7a)"; with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)" | O | FJ3 | fj3_om_at43_not_compromised_older_epoch | |
```

Each "(run what you print)" pin in these rows was measured (§2). The triage
lines are derived (§4) because `lost-or-stolen` is not built at this head.

## 4. Case table, and the derivation behind the rows

**Which line the older-epoch line can follow.** It prints once, after the
first AT43 or AT48 line that a valid member (e, s), e ≠ e_s, could change.
No other line triggers it.

| line it follows | shape in the sweep order? | printed under B | under A | under C |
|---|---|---|---|---|
| AT43, a `--destroyed`-only run, or plain items all `mk1@`/`card`/`journal` (`T_c` empty, no sweep order) | no | `--for-spend` | same | same |
| AT43, plain item given, the shape uses a seat of its card's `T_c` (the hot seat included when compromised), whether `T_c` has an opening on it or not (OQ: none) | yes | `--for-spend --compromised` | **`--for-spend`: "migrate on spend" into the compromised shape (I-4 failure)** | `--compromised` |
| AT43, plain item given, the shape uses no seat of `T_c`, another shape of the same card in the sweep order (OM shape 0) | no | `--for-spend` | `--for-spend` | `--compromised` |
| AT43, multi-card run, the shape's card has `T_c` empty while another card is compromised | no | `--for-spend` | `--for-spend` | `--for-spend` |
| AT48 (either form; AT48 prints only for compromised shapes) | yes, always | `--for-spend --compromised` | same | same |
| any other line (AT38, AT39, AT41 and so on) | n/a: never followed | n/a | n/a | n/a |

### Derivation of OQ's triage (`ms1@0 --destroyed ms1@1 --destroyed signer@1 --held @2`)

- `T_c` = {@0}. Shape 0 uses @0, so it is compromised.
- `T_c`'s opening on shape 0: none.
  - Neither minimal set ({@0,@1}, {@2}) is a subset of {@0}.
  - So the verdict is AT39's second form, and shape 0 is in the sweep order,
    last.
- Seat @1 is gone: its ms1 plate and signer are destroyed and @1 is not
  held. @0 keeps its plate. The surviving seats are {@0, @2}.
- e_0 = 1: epoch 0's 999,000 is reached and epoch 1's 1,051,560 is not.
  - At (1, 0), the surviving seats sign only pkh(@2), so the line is
    "frozen until height 1,051,560, then spendable by F".
  - At (0, 0) the line would read "still spendable now", so the older-epoch
    line prints after it, with `--compromised` under B.
- The "E and S" line comes next, because the older-epoch line is the first
  to print the command.
- AT48: U = {@2}, with an opening at height 1,051,560, which is not now. The
  second form prints with its command.
  - The "With" clause is empty: @0 is in `T_c` and @1 is gone.
  - So no "as well" and no "No path" text.
- The older-epoch line does not print again.

### Derivation of OM's triage (`ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1`)

- `T_c` = {@2}. Shape 1 is compromised and shape 0 is not.
- `T_c` signs pkh(@2), whose after(999000) is reached at (0, 0): AT38,
  "F alone".
- @0 is gone. The surviving seats are {@1, @2}.
- Shape 0 at (1, 0): pk(@0) is gone, so pkh(@1) gives "frozen until height
  1,051,560, then spendable by C". At (0, 0) it would read "now", so the
  older-epoch line prints after shape 0's line, plain under B.
- Shape 1 at (1, 0): multi needs @0, so pkh(@2) gives "frozen … spendable by
  F".
- AT48 for shape 1: U = {@1} signs no path.
  - The "With" clause is empty: @0 is gone and @2 is in `T_c`.
  - So the "No path of it opens …" text prints, with no command.

## Out of scope (held for r4)

- **`member --for-spend` on a renumbered shape gives wrong information.**
  - Measured on a scratch card: shapes `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`
    and `wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`,
    `--hot-cold-seed`. The second shape prints "member @1 = card @2" and
    "member @2 = card @1".
  - `member --shape 1 --for-spend --seeds <C>` exits 0 and prints "path @0,
    @1: your seeds give 1 of the 2 signatures it needs; the rest: @0" and
    "path @2: nothing you gave signs it: it needs @2". It does this under
    "seats in the card's numbering".
  - Card seat C is in the pkh path and not the multi, so the seed looks
    bound by card number where member numbering is used.
  - Pre-existing (not J3 text). It affects every AT48 and older-epoch
    command run on such a shape.
- **On a `--destroyed`-only run, the AT43 older-epoch command's "migrate on
  spend" sends change to the current epoch of a shape that uses a gone
  seat.** The successor replaces that shape. This is the same under A, B
  and C, and is an AT43 destination question.
- **(Already filed, not new)** `member --compromised`'s destination rule and
  its cheap-hot-wallet line use hot-loss words on a seed-theft run. This is
  r3 I-4's wording follow-up, and B adds no new instance class beyond
  AT48's.

## Commands run

There were 43 in all:

- 1 `cargo build --locked`
- 28 `mr`: 1 `--version`, 6 `create` (2 refused while finding a valid
  two-shape fixture), 20 `member` (4 of them exit 1 on a truncated 3-string
  plate, then rerun), 1 `member --help`
- 10 `mk encode`
- 4 `trace-quote-check.py`

Nothing in the worktree was edited except this report. Scratch fixtures and
outputs are in the session scratchpad.

author: Opus, high
