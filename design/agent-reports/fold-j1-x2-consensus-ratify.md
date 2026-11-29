x2-ratify: 0C/2I/5M/1N

# Fold J1, the X-2 must-decide: ratify of the consensus text set (Fable, effort high)

Branch `spec/fold-j1`, head `3d358732`. Read-only except this file. Nothing is committed.
Input: `fold-j1-x2-consensus-text.md` (the writer), its gate dir
`/scratch/code/shibboleth/scratch-x2-consensus/gate/`, both architect reports, the AT11
close-out and ratify. Owner ruling (c) is settled and not re-argued.

**Headline.** The X-2 text set is **ACCEPT, no errata**: the fold author can apply it
verbatim, in the stated order, and no decision D1-D18 leaves the implementer a choice
that changes a result. The replay on a fresh worktree off `3d358732` (step 1 r4 I-1 diffs,
then `apply_x2_consensus.py`) is byte-equal to the writer's `design.final/` for all three
files. **The two Importants are the writer's ungraded observations O-3 and O-4, both
outside the X-2 set** (AT53's print rule, and AT53 failing as printed on a no-TLV later
card that uses the holder's seat). Fix texts for both are given below, applied and gated
on `/scratch/code/shibboleth/scratch-x2-ratify` (0 new quote misses, build green); the
owner decides whether they ride this fold.

## Verdict per item

### 1. D1-D18

| # | verdict | checked |
|---|---|---|
| D1 Opus shape (amended AT11 bullet + new bullet with one sub-bullet per check) | ACCEPT | Each check, warning and refusal is named by its printed text; the sites named in (36) exist at head: `seating.rs:546` (`Enumerated::missing`), `:1348` (`Seating::missing`), `:1492` (`confirmation_report`), `:1590` (`retie`), `:1662` (`apply_seat_checks`), `:1711` (`confirm_seeds_by_values`); `seat.rs:911` (`untied_refusal`), `:1054` (`unconfirmed_seed_seats`); `verify.rs:919` (`closing_line`). |
| D2 per-seat line names the next step | ACCEPT | Advice lens below. Fable's "not checked" would be false where a borrowed fingerprint or a record did check the seed. |
| D3 "confirmed by …" kept at U, forms fixed | ACCEPT | The forms are `confirmation_report`'s at head: "seat @<i>: confirmed by the Fingerprints TLV" (`seating.rs:1495`), "confirmed by seed <n> (record <k> agrees)" (`:1563-1571`, `format!("seed {} ({what} agrees)")`). |
| D4 U that nothing fills gets the line | ACCEPT | Today's report prints "seat @<i>: missing" for every unfilled seat (`seating.rs:1510`); the bullet says the new line replaces "any other line for that seat". Decided. |
| D5 a value naming U: ignored, warned, before any comparison | ACCEPT (one Minor, M-4) | The warning's form matches today's "`--seat-check` value <p> names no card given here, so it checks nothing" (`seatcheck.rs:225`). What it does not say: at a U seat **nothing fills**, whether today's "seat @<i>: nothing fills it, so `--seat-check` value <p> checks nothing" (`verify.rs:864`, `seating.rs:1679`) is also printed. No result depends on it; see M-4. |
| D6 seed, plate and record lines at U carry no ", sc:<x>"; "every seat's key" counts the shapes' seats | ACCEPT | Consistent with §7's "no seat check printed" line (L27373-27377), which fires only when the run holds no key for a seat of the check. |
| D7 F′ fixture and a wrong-seed run on AP | ACCEPT | `root_fixtures::own_seed(letter, seat, passphrase)` (`root_fixtures/mod.rs:399`); F′ = `own_seed('F', 5, "")` follows B′ = `own_seed('B', 5, "")` exactly; F itself is `own_seed('F', 2, "")`. Probe 2 pinned the mechanism at NP. |
| D8 four pointers | ACCEPT | Each is a parenthetical; quote check 0 new / 0 stale with them in. |
| D9 three rows reworded, two gate rows to O-2 | ACCEPT | The stub rows keep "the stub check still applies", which is right (AT10 is a refusal of a given input, kept). The apply script asserts only the two `fj1_gate_*` rows still cite r3 I-2. |
| D10 (34), (35) amended, (36) added with Fable's sites | ACCEPT | Sites verified above. |
| D11 E-3's last sentence | ACCEPT | Matches `kits.rs:2626-2638`: `record = !kit_gives_values(card, r)`; the record is printed only where the kit's notes give no value. Carol's and Dan's AP notes give values, so neither line prints a record, as the kit row pins. |
| D12 no-TLV else branch | ACCEPT | Needed: AP's seats take no fingerprint from NP (NP has none); the clause says so outright. |
| D13 row name | ACCEPT | |
| D14 row content (AP, AX, A, member, X-3 Carol, Bob's AT53) | ACCEPT | Spot-checked below. |
| D15 "the line beginning `verify: `" | ACCEPT | AT11's lines print "before the closing 'verify:' line" (L20790-20792) and AT12's "after AT11's lines", so the closing line is in fact last; the robust pin is right either way. |
| D16 AT11 row with "confirmed by the Fingerprints TLV" | ACCEPT | Pins D3. |
| D17 X-3 included | ACCEPT | |
| D18 `--shape 0` in AT4 runs | ACCEPT | AT4 prints `--shape <k>` (L20915). |

### 2. The revised fold order

ACCEPT. X-1 is moot (its singular "the holder's own seat" clause is gone with E-3's record
clause). After the removals (AT11 §1a's "`verify` fails it … `member` and `address` treat
it as any unconfirmed seed-filled seat" and "filled for the 'no seed and no plate given'
check, which covers every card seat … (review r3 I-2)"; E-3's record clause; (34), (35)
and the two rows changed), **no text in `design.final/` requires or checks an unused
parent seat.** Every remaining reach, grepped:

| line | text | reach |
|---|---|---|
| L16762-16764 §5c | the check line prints for a co-signer or open heir "whose seed fills a seat" | A seed fills U by the AT11 bullet, so Carol's AP line prints; the kit row pins it. Prints, does not require. |
| L19995 | the seat map "cover[s] every card seat" | Structural; no check. |
| L20686 chain check 6 | each card seat's Fingerprints entries equal across the chain | Structural; U has no entry on the addendum. |
| L20747 | carry-over successor's `--replace` naming every seat | Successors, not addenda. |
| L21400-21407 | `create`'s chain-key lines for a new-kit part list "a parent seat no shape of an addendum uses" among "the other keys", advising to copy or mint its plate | Advice for a plate nothing requires. Redundant, not a requirement (M-5). |
| L21554 fold I | `create`'s sibling check and `history` run over "every card seat, the union of the shapes' seats" | The union of the shapes' seats excludes U on an addendum. |
| L23157-23163 §7 `--seat-check` (E-2) | a value confirms no seat its wallet half does not hash | Consistent with the bullet. |
| L26457-26459, L26496-26497, L27127-27128 §7 | the four pointers | Consistent. |
| L27362-27365 | "a seat no shape of the card uses is not a seat of the check" | Consistent. |
| TRACE `fj1_gate_missing_refused`, `fj1_gate_wrong_value_refused` | "(a key for every card seat of A, review r3 I-2)" | Left for the build by O-2; its replacement text drops the clause. |

### 3. Advice lens: see the table below. No new or changed line gives a wrong card, a wrong seat binding or an unrunnable command.

### 4. Walk table and create-input: spot-checked below. Every printed command parses at head's verbs apart from the J1-new flags `--card` (verify, address, member) and `--kits-updated` (address, member), which the spec defines and the build adds.

### 5. O-3 and O-4: both **Important**; grades and fix texts below. The writer's M-1, M-2, M-3 and N-1 stay Minor/Nit.

### 6. O-2's FOLLOWUPS line: **works as written.** With `--seat-check <idA>:@0=sc:<a0> --seat-check <idA>:@3=sc:<a3>` the two used seats of A are tied (§7 `--seat-check`, "at an untied seat whose key has that seat check it ties the seat for the run"), @1 and @2 are U and neither required nor untied under (c), so seating passes whichever order the build runs the gate and the seating in, and the gate's AT3 is the only refusal: "stderr is exactly two lines" holds. The N runs with `<idN>:@0/@1/@2` values are probe 1's exit-0 run plus the gate; a value with its set id is accepted on a one-card run (L23141-23143). Any kit of N prints the same value for a seat (a value covers every seat's key, journeys r7 R7-2), so "as N's kit notes print them" names one value per seat, whichever kit it is read from. Both parentheticals' replacements are exact strings.

## Errata (exact text)

None to the X-2 text set. The O-3 and O-4 fix texts below are outside the set; they are
written as exact replacements and gated, for the owner to take or file.

## O-3 and O-4 grades (likelihood test, coordinator RULES.md, Brian 2026-10-13)

### O-3: AT53's print rule contradicts Build impact (13) and the rows. **Important.**

- The texts. L21218-21221: "Every kit's notes of a card with room above 0 (made by `create`
  or `upgrade`), and of every addendum and successor, carry, after AT1 or AT2: **AT53** …".
  Build impact (13) (L9721-9723): "AT1 or AT2, AT53 and AT54 in every kit's notes of a card
  with room above 0 and of every later card". Row `fj1_kit_room_line_at53_at54`: "N's kits:
  each kit's notes hold AT1 …, AT53 …, and AT54". Against them, L21238-21240: "AT53 is
  printed in the kits whose notes print today's check line ("your check: `mr verify …`",
  §5c; `kits.rs`), and in a helper's kit". §5c prints that line only on a card without the
  Fingerprints TLV (L16755-16762; at head N's `create` prints 0 "your check:" lines, the
  writer measured). Read literally, N's kits carry no AT53 and the creator's kit never does.
- Likelihood test: (1) no tool fails; (2) no printed command fails; (3) **no unusual
  condition**: every kit of every card with the Fingerprints TLV (the default) reaches it.
  (3) fails, so it is not a Minor. The implementer meets it on the first `fj1_kit_*` row
  and must stop and ask.
- Kind: spec text, not row text and not a design decision: (13), the first sentence and the
  row already decide "every kit's"; the second sentence is the defect. One sentence; fits
  this fold. If the owner instead rules that the creator's kit carries no AT53, the row and
  (13) change, not this text.
- Fix (SPEC, *Kit notes and pages*, first bullet). Replace

```
  the card's creator or check the journal". AT53 is printed in the
  kits whose notes print today's check line ("your check: `mr verify
  …`", §5c; `kits.rs`), and in a helper's kit, which holds no seed, with
  `--seeds THEIR_SEEDS` and its "THEIR_SEEDS your seeds, …," clause
  left out; a sealed or executor-mode heir's
```

with (the O-4 clause included; drop its "its THEIR_KIT_SEAT_CHECKS … O-4);" sentence if
O-4 is not taken)

```
  the card's creator or check the journal". AT53 is printed in every
  kit's notes of such a card, with or without the Fingerprints TLV (the
  creator's, each co-signer's and each open heir's; Build impact (13);
  `kits.rs`), and in a helper's kit, which holds no seed, with
  `--seeds THEIR_SEEDS` and its "THEIR_SEEDS your seeds, …," clause
  left out; its THEIR_KIT_SEAT_CHECKS takes the values the new card's
  kit sheet gives beside this kit's, since this kit's values are
  checked at this kit's card alone (*`--seat-check` in a chain run*,
  above) and, on a card without the Fingerprints TLV, only a value of
  the new card confirms the holder's seed at a seat the new card uses
  (§7 `--seat-check`; the X-2 ratify, O-4); a sealed or executor-mode heir's
```

- Walk consequence: rows 3, 15 and 29 (Alice "AT53: none") become printed and runnable:
  at her N kit when A reaches her, `mr verify A --card N --network testnet --seeds "<B
  words>" --keys <C's @1 and F's @2 plates of N> <G's @3 plate of A> <her N values>`:
  exit 0 under (c) (U-lines at @1 and @2; @0 confirmed by the fingerprint A's @0 declares;
  @3 only filled). No row pins it; the build's golden kit outputs do.

### O-4: AT53 fails as printed on a no-TLV later card that uses the holder's seat. **Important.**

- The path. Carol's NP kit (no Fingerprints TLV; cosigner:F at @2). A carry-over successor
  SP of NP keeps @2 (L19900+1620: a later card of a no-TLV card writes no TLV), or an
  addendum of NP whose shape uses @2 (AX's shape on NP). Her AT53 as printed: `mr verify
  <SP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's
  @0 and C's @1 plates of NP> <her NP values>`. On SP, F fills @2 by letter (AT12's fill
  rule, no TLV); SP's shape uses @2, so "every seed-supplied seat must be confirmed" (§7
  `verify`, L26496) applies; her NP values are checked at NP alone (*`--seat-check` in a
  chain run*, L20845-20851) and confirm nothing on SP (E-2: "on the card the value
  names"); no plate or record for her own seat is in her kit (§1a) and AT53 prints none.
  No rule in *Seating in a chain run* (L20600-20870) carries a confirmation across cards
  (grepped: no "confirm" there). So `verify` exits 1, "seat @2 is not confirmed: give its
  device record, exported at m/270028'/1'/2', or mk1 plate with `--keys`, or your kit
  notes' `--seat-check` values" (`verify.rs:800-820`). X-3's failure, at a used seat; (c)
  reaches only unused seats.
- Likelihood test: (1) fails closed, naming a remedy; (2) **a printed command fails as
  printed at a correct kit**: the test's own rule, "a printed command that fails stays C or
  I however rare". (3) is moot but listed: one unusual condition (the card was made with
  `--no-fingerprints`); a later card that keeps a co-signer's seat is the typical case.
  Important. (The AT11 ratify graded N-2, the same class on the check line, Important.)
- Kind: a printed kit text (AT53) changes: a design point, spec text with a Build impact
  item and the toolkit manual in lockstep; not row text. It earns a fold, or a must-decide
  for the owner; it is one clause.
- Why the fix works. The kit sheet that comes with the new card gives the holder a value
  per seat the new card's check counts that the kit holds no seed for (§5d AT4's
  KIT_SEAT_CHECKS; the kit row's "her AP notes give values for @0 and @3"); any such value
  that matches confirms every seat a given seed fills on that card whose key its wallet
  half hashes (E-2), her @2 included. AT53 already tells her to bring "those that came
  with the new card" for plates; it does not for values. Under (c) the clause changes
  nothing at an unused seat (no value confirms it, none is needed).
- Fix (SPEC, AT53's text, L21231-21233). Replace

```
  is none, and THEIR_KIT_SEAT_CHECKS the
  `--seat-check` arguments this kit's notes
  give, each with its flag: it must say the new card belongs to your
```

with

```
  is none, and THEIR_KIT_SEAT_CHECKS the
  `--seat-check` arguments this kit's notes give and those the kit
  sheet that came with the new card gives, each with its flag: it must
  say the new card belongs to your
```

  plus the sentence in O-3's replacement above. Build impact: add to (13) or a new item
  "AT53's THEIR_KIT_SEAT_CHECKS takes the new card's kit-sheet values too (the X-2
  ratify, O-4; mr-codec `kits.rs`)", one FOLLOWUPS line `owed-to-build`, and the toolkit
  manual's `mr` chapter in lockstep. Row: `fj1_kit_at53_runs` needs no change (its runs
  pass with or without S's values); a RED row for the failing case needs a no-TLV later
  card that uses the holder's seat, which no fixture builds (the writer's O-4 note): e.g.
  AXP, AX's command with `--addendum-to NP`, Carol's AT53 at her NP kit with and without
  AXP's sheet values (exit 1 "seat @2 is not confirmed" without; exit 0 with).
- Residual corner, listed, not fixed here: a later card whose check counts only the
  holder's seat (a 1-of-1 shape) prints her no value, so AT53 still fails there; the new
  sheet's own check line, which prints the record where the notes give no value, is the
  working command. Two unusual conditions (no TLV; a 1-of-1 later card): the owner may
  take it as deferred-minor or extend AT53 with `"THEIR_DEVICE_RECORD"` where the new
  sheet's notes give no value.

## Advice-lens table

Each new or changed printed line, followed literally in every case it reaches.

| text | case | what the holder does | outcome | class |
|---|---|---|---|---|
| U-line "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" | Carol at AP, her own seat @2 (rows 18, 19) | runs her NP check line from her NP kit | NP's values confirm F at @2 (probe 2); F′ refused there | documentation only; redundant where the run already gave NP and its values (M-3) |
| same | a plate at U (Alice's C@1 of N at A, row 1; Carol's C@1 of NP at AP) | `mr verify N --keys <plates> <N values>` | the value ties it at N | documentation only |
| same | Dan at AP (@1, @2; his kit holds NP's plates and NP's strings on AT4's `--card`) | `mr verify NP --keys B@0 C@1 F@2` | exit 0, "passed, but … only filled" (he holds no NP value) | documentation only; never wrong |
| same, when nothing fills U | Carol's A run without F (AT11 row, second run) | nothing to check | the line says no key is needed | no divergence |
| "seat @<i>: confirmed by …" kept at U | Carol at A (TLV, N given): "seat @2: confirmed by the Fingerprints TLV" | none | true: the borrowed fingerprint did check F; B′/F′ class refused | right |
| "`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing" | a holder re-uses an AP value at @2 (kit row's run) | drops it or not | ignored; nothing else changes; no wrong tie (the value is never compared) | warning |
| no ", sc:<x>" on a U seat's seed, plate or record line | the holder reads seat checks from `verify` | compares only used seats' values with the kit notes | the kit notes print no value for U either (*Its seat checks*) | consistent |
| E-3 check line "your check: `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`" | Carol (unused own seat), Dan (used own seat) at AP | fills it from the AP sheet and the NP kit | exit 0, "verify: passed" (kit row; walk rows 19, 26); F′ refused by the NP values (probe 2) | right |
| same, record clause "where today's rule prints them" | a co-signer whose AP notes give no value | gives the record | only possible when the check counts no seat she lacks a seed for, i.e. a shape of her seat alone; then the record confirms it | right |
| same, without `--card PARENT_CARD` | a holder drops the parent | AT10 names it: "give the parent card with `--card`" | runnable remedy | refusal |
| AT4, AT5, AT53 "needs keys only at the seats the addendum's shapes use" | every kit of A, AP, AX (walk rows 1-35) | runs as printed | exit 0 in every row; wrong seeds (B′, F′, C′) refused | right |
| O-2's replacement runs | the build | runs them | exit 1 AT3 / exit 0 as pinned (probe 1 + the tie rule) | right |
| O-4 fix: AT53 takes the new sheet's values | Carol's NP kit, SP or AXP arrives | adds `--seat-check <idSP>:@<j>=…` from the new sheet | E-2 confirms F at @2; exit 0 | right (1-of-1 corner listed above) |

## Create-input table (each printed command against `cargo run -p mr-cli -- <verb> --help` at head)

| verb | required at head (help's usage line) | rows' commands | present | J1-new flags (spec-defined, unbuilt) | unknown flags |
|---|---|---|---|---|---|
| `verify` | none (`[mr1]...`) | 14 (AT11 row 9, kit row 5 counting variants, AT53 ×2) | yes | `--card` | 0 |
| `address` | `--epoch --slot --index --height --time <mr1>...` | 4 in rows, 2 in O-2, AT4 ×8 in the walk | yes (`--height H --time T`, "+ tip") | `--card`, `--kits-updated` | 0 |
| `member` | `--epoch --slot --height --time <mr1>...`; no `--index` | 1 (Carol's AP run, `--index 0` left out), O-2's "the same from `member`", AT5 ×6 in the walk | yes | `--card`, `--kits-updated` | 0 |
| `export` | `<mr1>...` | none printed; `--card` exists at head | — | — | 0 |
| `--seat-check` | `[SET_ID:]@I=sc:HEX` | `<idAP>:@2=sc:<32 hex>`, `<idA>:@0=…`, `<idN>:@0/@1/@2=…` | form matches | — | — |
| `--shape <k>` | optional on `address`, `member` | `--shape 0` in every AT4/AT5 run | yes | — | — |

Every `--keys` value in the rows is a plate or a record; `"<B0r0>"` and `"<F2r0>"` follow
TRACE's `L<i>r<r>` record notation (preamble L6090-6092, used at L6286, L6288).

## Walk table spot-checks (derived against the texts; not executed, addenda are unbuilt)

| row | check | result |
|---|---|---|
| 6 | Carol's AT53 at N for A: "filled @0, @3" | Right: her N values name <idN> and tie nothing on A; A's plates at @0, @3 are untied on A (a fingerprint never ties a plate, L26522-26526); closing names @0, @3 only; the closing text contains no "@1"/"@2" substring, so the AT11 row's pin holds. |
| 13 | Alice at AP: B confirmed by her AP @3 value | Right by E-2: the @3 value's wallet half hashes @0 and @3; B fills @0. |
| 18 | Carol's AT53 at NP for AP: exit 0, U-line(1), U-line(2), still-live @2 on <dNP> | Right under (c); AT12's still-live line needs NP's shape 0 to use @2 (it does). |
| 19 | check line: exactly "verify: passed" | Right: @0, @3 tied by AP values; @1, @2 U; F′ fails at NP (probe 2's text "a wrong seed or passphrase there"). |
| 23 | "C′ is refused by his NP values" | C′ is no fixture (only B′ and F′ are); walk-only, no row pins it. Correct by the same mechanism as F′. |
| 28 | Alice at AX: B at @0 by N's fingerprint; B′ refused | Right: AX has the TLV and N is given; "no given seed has its fingerprint" (probe 3's text). |
| 32, 35 | AT53 at N for AX: U-line(0), FPconf(2)/FPconf(1), "filled @1"/"filled @2" | Right: the holder's own seat is confirmed by AX's own fingerprint; the other used seat's plate is untied on AX without AX's values. |
| 3, 15, 29 | Alice "AT53: none" | **Wrong under O-3's fix** (every kit prints AT53); runnable, exit 0 under (c). Harmless either way. |

## Gate output

```
$ git worktree add --detach /scratch/code/shibboleth/scratch-x2-ratify 3d358732
$ patch -s design/<f>.md < ../scratch-r4i1-consensus/<f>.md.diff      # SPEC, TRACE, FOLLOWUPS: patched
$ python3 gate/apply_x2_consensus.py design                            # the writer's script, copied with at11_bullet.txt
row lines 20022 20049 21245
applied: SPEC 2 bullets, AT11 pointer, AT12 clause, E-2, E-3, 4 pointers, (34)-(36); FOLLOWUPS surfaced, (34)-(36), O-2; TRACE F′, 3 parentheticals, 3 rows
$ cmp design/<f>.md ../scratch-x2-consensus/gate/design.final/<f>.md   # SPEC, TRACE, FOLLOWUPS: byte-equal
$ python3 gate/apply_x2_ratify.py design                               # O-3 and O-4 fix texts, each asserted once
applied: SPEC AT53 gloss (O-4), AT53 print rule (O-3)
$ python3 scripts/trace-quote-check.py
3862 rows with a Quote column: 3241 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ git diff --quiet -- scripts/                                         # allowlist and checker unchanged
$ CARGO_TARGET_DIR=../scratch-x2-consensus/target cargo build --locked
   Compiling mr-codec v0.1.0-dev (/scratch/code/shibboleth/scratch-x2-ratify/crates/mr-codec)
    Finished `dev` profile [optimized + debuginfo] target(s) in 32.93s
$ diff -u ../scratch-x2-consensus/gate/design.final/SPEC_refugium_mr1.md design/SPEC_refugium_mr1.md | grep -c '^[-+][^-+]'
19                                                                     # the two errata only; TRACE and FOLLOWUPS equal
$ cargo run -q --locked -p mr-cli -- {verify,address,member,export} --help   # usage lines in the create-input table
```

Not covered, as the writer says: row commands on A, AP, AX and every `--card` or
`--kits-updated` use are unbuilt at head; the walk is derived; the quote check shows a
quote is present, not that a pin follows.

## Deferred minors (for `deferred-minor`)

- **M-1** (writer's). The build-only R7-16 own-seat note (`kits.rs:2620-2625`) still prints
  for an unused own seat. Unneeded, works.
- **M-2** (writer's). §7 `verify`'s untied ending, §5c's untied refusal and §5c's list of
  confirmers carry no back-pointer to *Its unused parent seats need no key*. The bullet
  names each text.
- **M-3** (writer's). The U-line's advice is redundant where the parent and its values
  were given (rows 19, 23).
- **M-4** (new, D5). At a U seat nothing fills, the text does not say whether today's
  "seat @<i>: nothing fills it, so `--seat-check` value <p> checks nothing" is printed
  beside the new warning. Conditions: a value naming a seat no kit prints a value for; a
  seat nothing fills. Fails nothing. Suggested text, in the bullet's last sub-bullet after
  "(§7 `--seat-check`)": ", and no other warning for that value".
- **M-5** (new). `create`'s chain-key lines for a new-kit part (L21400-21407) list "a
  parent seat no shape of an addendum uses" among "the other keys", advising a plate
  nothing requires. Kit text; the bullet says kit texts are unchanged. Redundant, not
  wrong.
- **N-1** (writer's). One short line in the AT11 bullet after the no-TLV insertion.

Re-graded in touched text: none of the open deferred minors is now C or I.

## Wordings for owner approval (final)

1. Per-seat line in `verify`, `member` and `export` for an addendum's unused parent seat,
   filled or not: **"seat @<i>: in no shape of this card, which needs no key there; check
   this seat's seed or plate with a card that uses it"**.
2. **"`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it
   checks nothing"**.
3. Seed, plate and record lines naming such a seat end with no ", sc:<x>".

Outside the set, if O-4 is taken: 4. AT53's gloss "THEIR_KIT_SEAT_CHECKS the `--seat-check`
arguments this kit's notes give and those the kit sheet that came with the new card gives,
each with its flag".

**Ungraded design line (outside the question):** the bullets never say whether an
addendum's parent **hot** seat (found only through the bundle entry, §5c) can be an unused
parent seat, and whether AT4's `"HOT_RECORD"` clause then prints; no fixture has an
addendum of a card with a hot seat.
