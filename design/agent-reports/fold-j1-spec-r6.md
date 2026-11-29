r6: 0C/1I/3M/2N

# Fold J slice J1 spec, review r6 (Opus, effort high)

Branch `spec/fold-j1`, head `4d8b6bd8`. Read-only apart from this file. The scope is
narrow, as the owner directed: fold `2ba0040c` and the text it reaches. That means AT53
and its gloss, the "For a co-signer" page, the addendum check line, Build impact (35)
and (37), and the rows the fold changed or added.

**Verdict: not GREEN, 1 Important.**
- **I-1, I-2 and I-3 of r5 are fixed.**
  - I-1: the page text matches owner wording 4 in the page's voice.
  - I-2: the A2P runs are right under *The stub check across a chain*.
  - I-3: its condition is exact, and the N1P/S1P row can fail both ways.
- **The new record clause introduces one Important.** It names "your signer's" record
  for every seat, the hot seat included. In a hot-seat kit that the clause reaches,
  following it literally makes the run fail. The TRACE's own HN/HN1 fixtures are such a
  kit.

**Fold accounting.**
- I-1 comes from `2ba0040c` (author Opus, effort high).
- M-1 and M-3 come from the fold's text.
- M-2 is about the fold report's reasoning and touches no spec text.
- N-1 and N-2 come from the fold.
- Nothing pre-existing is reported.

---

## Critical

None.

## Important

### I-1 [fold] [design]: AT53's new record clause sends the hot seat's holder to "your signer", which in a hot kit makes the run fail as printed

- **Where.**
  - SPEC §5d *Kit notes and pages*, AT53 gloss L21242-21245: "and, where the kit sheet
    that came with the new card gives this kit no `--seat-check` value, your signer's
    `[fingerprint/path]xpub` record at the path of each of your seats that a shape of
    the new card uses (one quoted value each)".
  - The same clause on the "For a co-signer" page, L21324-21328.
  - Build impact (37), and FOLLOWUPS `mr-fold-j1-build` (37).
- **Who it reaches.** Kit values are printed "for each untied-possible seat the kit holds
  no seed for, a hot seat counting as held when the kit holds its parent or its child"
  (SPEC L16802-16803; `kits.rs` L3245-3246).
  - So a kit that lists the hot parent and every other seat's seed gets no value from the
    new card's sheet.
  - The clause then applies, on any card, with or without the TLV. Its condition does not
    look at the TLV.
  - TRACE fixture **HN** is exactly this: `--seat-map B,D,hot --hot-child B:24 --role
    alice=creator:B,D`, with room 16, so AT53 prints.
  - Its successor **HN1** replaces the hot seat with child X1 at m/270028'/1'/34'
    (`<X1rec>`; HN1's AT4 prints "HOT_RECORD … the hot device exports at
    m/270028'/1'/34'").
- **What the spec says elsewhere.** The hot seat's key is the hot child's, not the
  parent signer's.
  - AT4 names it separately: "HOT_RECORD the `[fingerprint/path]xpub` record the hot
    device exports at <hot path>" (L20934).
  - The no-fingerprints text says the hot seat is "confirmed only by a plate, record or
    witness" (L16767).
  - AT53's new clause makes no such distinction.
- **Failure, read literally.** Alice's HN kit, when HN1 arrives:
  1. The sheet gives her kit no value, so the clause applies.
  2. Her "signer" holds seed B. It exports "at the path of each of your seats that a shape
     of the new card uses", which includes the hot seat @2 at m/270028'/1'/34'.
  3. That export is B's own key at that path, not X1's.
  4. She runs `mr verify <HN1> --card <HN> --network testnet --seeds "<B words>" "<D words>" --keys "<B0r0>" "<D1r0>" "<B's record at m/270028'/1'/34'>"`.
     - The record fills @2 by its path.
     - B, through HN1's bundle entry, derives X1 at @2, which disagrees with it.
     - The run is refused under §5c (a), exit 1, and the cause blames the seed.
- **Before the fold, the same run worked.** HN carries the TLV, so the seeds were
  confirmed and AT53 needed no `--keys`. On a no-TLV analogue (HN with
  `--no-fingerprints`), the hot seat is a `Filler::Child`. `unconfirmed_seed_seats`
  (`seat.rs` L1054-1064) then requires a record for it, and only the hot device's record
  works.
- **Grade.** A printed command, filled as its gloss says, fails. It is not a rare path:
  it is the TRACE's own hot fixture's creator kit, which is the standard owner-plus-hot-
  wallet layout. Under the owner's rule it stays I.
- **Owner direction, for context.** The I-3 direction was "everything in your kit". The
  creator's kit holds the device record of every seat ("keep the device record of every
  seat with the creator's kit", L16756-16757), the hot seat's included. The fold
  narrowed this to "your signer's".
- **Fix (SPEC AT53 gloss, the page copy with "your kit", (37), FOLLOWUPS (37)).** Replace
  "your signer's `[fingerprint/path]xpub` record at the path of each of your seats that
  a shape of the new card uses (one quoted value each),"
  with
  "the `[fingerprint/path]xpub` record of each of your seats that a shape of the new
  card uses, at that seat's path on the new card (the "seat @<i> (letter <L>): origin
  path" line of that kit sheet): your signer's for a seat your seed fills, and the hot
  device's for the hot seat (one quoted value each),".
  - **TRACE.** Add to `fj1_kit_at53_record_where_sheet_gives_no_value`: "Alice's HN kit
    (creator:B,D; HN1's sheet gives it no `--seat-check` value): her AT53 run when HN1
    reaches her, `mr verify <HN1's strings> --card <HN's strings> --network testnet
    --seeds "<B words>" "<D words>" --keys "<B0r0>" "<D1r0>" "<X1rec>"`: exit 0; the same
    with B's record at m/270028'/1'/34' in place of "<X1rec>": exit 1".
  - Because r6 is the last spec round, the owner may instead file this as an
    `owed-to-build` must-fix with this exact text.

---

## Grading the three points the author flagged

- **(a) Is the condition exact? Yes.**
  - The coordinator's condition, "no value for a seat the kit holds a seed for", is always
    true. §5c prints values only "for each untied-possible seat the kit holds no seed
    for" ("a kit's own seats are left out", L16818ff).
  - r5's condition, "the new card's sheet gives the kit no value", is exact:
    - By §7 `--seat-check` (L23189-23196), one value that matches in both halves confirms
      each seat a given seed, or its hot child, fills on the card the value names, where
      the value's wallet half hashes that seat's key.
    - The wallet half hashes every seat of the card's check (L27394-27398). On an
      addendum, the unused parent seats are left out, and they need no confirmation
      (ruling (c)).
    - So any one sheet value confirms all the holder's seed seats on the new card.
    - A value can fail to match only in a run that lacks a key for some seat. That run
      already fails with "no seed and no plate given".
  - I found no case the condition misclassifies. I-1 is about the record's source, not
    the condition.
- **(b) The author's premise is wrong; the fixtures are still sound.**
  - §5d *Which replacement `create` read* (L20281-20284): "`--replace @<i>` with the
    seat's old letter is a **privacy replacement** (the same seed, a new round)".
  - So r5's example, a carry-over successor that keeps B at @0, is reachable:
    `--replace @0 --word1 @0=B1 --keys @0=B0r1`. Q6 refuses only a carry-over successor
    with no `--replace`.
  - The fold's text handles that case anyway (the record at round 1's path).
  - N1P and S1P, a seed replacement, are a valid instance, so no spec text is wrong.
    See M-2.
- **(c) A path that is never printed filled: not an I.**
  - The holder can find it. The new card's kit sheet is "today's kit sheets by role" (§5d
    *Kit sheets of a later card*, L21375-21376), and every kit's notes print
    "seat @<i> (letter <L>): origin path <path>" (`kits.rs` L2827-2833).
  - Executed at head: N1P's kit for Alice prints "seat @0 (letter B): origin path
    m/270028'/1'/0'".
  - On a no-TLV card, `verify`'s refusal also names the path ("exported at …",
    `verify.rs` L815).
  - An implementer prints fixed text, so there is no choice left to them. A pointer would
    help a reader (M-1); I-1's fix wording includes one.

---

## Mandatory checks (fold reach only)

### 1. Create-input table

Required inputs come from `target/debug/mr <verb> --help` at head. `verify` takes only
optional `[mr1]...`. Its `--keys` takes "mk1 plates … or `[fingerprint/path]xpub`
records", and `--seat-check` is repeatable.

| printed command (new or changed) | required at head | flags present | J1-defined | fails as printed? |
|---|---|---|---|---|
| AT53, kit notes and page: `mr verify NEW_CARD --card MR1_CARD --network <net> --seeds THEIR_SEEDS --keys THEIR_KIT_MK1_PLATES(+records) THEIR_KIT_SEAT_CHECKS` | none | `--network --seeds --keys --seat-check` | `--card` | the hot seat's record, I-1 |
| Addendum check line `mr verify MR1_CARD --card CHAIN_CARD … --seeds "…" --keys … "THEIR_DEVICE_RECORD" …` | none | same | `--card` (repeated) | no |
| TRACE N1P `mr create --network testnet --shapes N1.shapes --seat-map B --keys @0=B0r0 --role alice=creator:B --no-fingerprints --accept-typed-letter @0` (+ the fixture tip and `--no-other-cards-on-these-paths`, per the fixture preamble) | tip, sibling question | all in `create --help` | — | **executed: exit 0**; Alice's kit: "0 kit mk1 plates", 0 lines containing "seat check: \`--seat-check", origin-path line printed (run with a repo literal record in place of `B0r0` and my own tip) |
| TRACE S1P `--supersedes N1P --no-other-addenda --replace @0 --word1 @0=H1 --keys @0=H0r1 --role alice=creator:H` | — | `--network --keys --role --word1` | `--supersedes --no-other-addenda --replace` | no (no-TLV inherited, L21552-21553) |
| TRACE A2P (A2 with `--addendum-to NP --card AP`) | — | as A2 | `--addendum-to --card` | no |
| The rows' `verify` runs | none | yes | `--card` | no |

### 2. Case tables

**AT53's record clause** (the kit notes and the page; "rec?" means whether the clause
adds a record):

| kit | does the new sheet give a value? | rec? | outcome | quote |
|---|---|---|---|---|
| Alice (creator:B), N or NP, S/A/AP arrives | yes (@1, @2) | no | as before, exit 0 | "where the kit sheet … gives this kit no `--seat-check` value" |
| Carol (cosigner:F), NP, AP or AXP arrives | yes | no | exit 0 (X-2 row; X2R O-4) | wording 4 |
| Bob (heir:C, sealed) | — | — | no AT53 | "carries AT1 or AT2 and AT54 only" |
| Dan (cosigner:G), AP, A2P arrives (uses a sibling addendum's seat) | yes (@1) | no | exit 0 | wording 4 |
| Single-seat no-TLV creator, N1P, S1P arrives (seed replacement) | no | H's record at /32' | exit 0; without it exit 1 "seat @0 is not confirmed" (new row) | the clause |
| Same, privacy replacement (B at round 1) | no | B's record at /32' | exit 0 (derived) | the clause (M-2) |
| TLV creator holding every seat's seed | no | records (unneeded) | exit 0, the records agree | — |
| Hot kit (HN Alice: B, D, hot parent), HN1 arrives | no | "your signer's" at @2 | **exit 1 when read literally** | I-1 |
| Helper | yes, unless every seat is keyed | the clause prints, naming "your seats" (none) | exit 0 | N-1 |
| Page copy | as the kit notes | as the kit notes | as the kit notes | the page body |

**Addendum check line** (TLV cards print none: §5c "On such a card"):

| holder at the addendum | `--card` | plates | outcome |
|---|---|---|---|
| Carol at AP (@2 unused) | NP | B@0, C@1 of NP; G@3 of AP | exit 0 (row) |
| Dan at AP (@3 used) | NP | his NP-chain plates | exit 0 (derived; @0 value confirms G) |
| Carol at A2P (uses AP's @3, n_new 0) | NP, AP | + G@3 of AP | exit 0 (row; G's AP plate passes the chain stub check, L20724-20727); without AP and G's plate: exit 1 "seat @3, letter G: no seed and no plate given" (row) |
| Alice (creator), Bob (sealed) | — | — | no check line (§5c "each co-signer and open heir") |
| Holder whose notes give no value | as above | + "THEIR_DEVICE_RECORD" | today's rule |
| Reads "this set" as this card's set id | none | — | AT10 refusal, whose remedy names `--card` (M-3) |

### 3. Advice lens

- **AT53 and page, values clause (I-1 of r5).** Followed literally, it runs in the O-4
  case.
- **AT53 and page, record clause.** Followed literally:
  - it runs for the single-seat creator and for the privacy-replacement case;
  - it is harmless on TLV cards;
  - it **fails at a kit that holds the hot seat** (I-1);
  - it never seats a wrong card, and it never silently gives a wrong binding (the hot
    case refuses).
- **Check line.** Followed literally, it runs at AP and A2P. The extra `--card`s and
  plates (retired cards, siblings) pass the chain stub check. A plate with no seat is set
  aside, not refused (L20738-20740).

### 4. Run what you print

- `fj1_kit_addendum_check_line_names_parent`, A2P runs: fixture, exact command, exit 0 /
  exit 1 with stderr. They can fail (drop `--card AP`). OK.
- `fj1_kit_at53_record_where_sheet_gives_no_value`: N1P/S1P fixtures, exit 0 plus
  "seat @0: confirmed by" (`seating.rs` L1554 form), exit 1 "seat @0 is not confirmed".
  The kit-notes containment check and the "no line contains 'seat check: `--seat-check'"
  assertion match the real print form; checked against N1P's output at head. It can fail
  both ways. OK.
- The page copy is pinned only as text by `fj1_proc_page_cosigner`. No row runs AT53 at a
  hot kit (I-1's fix adds one).

### 5. Deferred minors in touched text, re-graded

- **r5 M-1** (no Build impact number, no sheet-values row): (37) now numbers the page and
  the record clause. Still Minor.
- **r5 M-4** ("only a value of the new card confirms"): the fold's new rationale clause
  now names the record. Still Minor.
- **r5 N-2** (the page's "keep the older card too"): still Nit.
- **r4 M-9** (AT53 "every card in this kit"; another set's bundle card): the check line
  now says "of this set", but AT53 is unchanged there. Still Minor.
- **r3 M-3** (the helper's AT53 row inputs): still Minor. See N-1.
- None is now C or I.

### 6. External protocol facts

The fold adds none.

---

## Minors

- **M-1 [fold]** The record clause's "at the path of each of your seats" gives no pointer
  to the new sheet's "seat @<i> (letter <L>): origin path" line. The passphrase
  rehearsal note does give that pointer. Followable, so not I. I-1's fix wording closes
  it.
- **M-2 [fold report, no text]** The fold report's claim that r5's example "cannot
  occur" (Q6) is wrong. A privacy replacement (`--replace @0 --word1 @0=B1`, L20281-20284)
  keeps B at @0. The spec text covers that case, but no row pins it. Conditions: a
  no-TLV card, every seat held, and a privacy replacement.
- **M-3 [fold]** The check line's "every other card of this set" relies on "set" meaning
  the chain, while the same kit notes say "set <set id>" for each card's own id. The
  order of an addition has the same phrase. Read the other way, the run fails closed
  with AT10, whose remedy names `--card`. Conditions: a no-TLV addendum and that
  misreading.

## Nits

- **N-1 [fold]** The helper's AT53 keeps the record clause ("your seats"), although a
  helper has none. The spec drops the THEIR_SEEDS clause for a helper but not this one.
- **N-2 [fold]** The placeholder THEIR_KIT_MK1_PLATES now also carries records, which its
  name does not suggest.

---

Ungraded design line (outside the question): the record clause also asks for records at
TLV kits that hold every seat, where the fingerprints already confirm. Limiting it to
"on a card without the Fingerprints TLV" would avoid needless exports. It would not
remove I-1 on a no-TLV hot kit.

C / I / M / N: 0 / 1 / 3 / 2
