r5: 0C/4I/5M/2N

# Fold J slice J1 spec, review r5 (Opus, effort high)

Branch `spec/fold-j1`, head `ff433b1d`, read-only apart from this file. Scope: the whole
J1 text, weighted to fold `9abdc8e8` (X-2 (c) set plus ratify I-1/I-2) and what it reaches.

**Verdict.** Not GREEN. Owner ruling (c) is implemented faithfully in the two §5d
bullets, the four §7/§5c pointers, AT11, AT12 and E-2, and every case-table cell
for the unused-parent-seat rule is decided. The problems are in three printed kit
texts and one row:
- the co-signer page still carries the old AT53 wording (I-1);
- the new addendum check line names the parent card alone (I-2);
- the ratify's leftover AT53 failure was neither decided nor filed, and O-3 now
  prints AT53 in more kits that reach it (I-3);
- one kit row pins AT53 in a sealed heir's kit (I-4).

Fold accounting: I-1, I-2 and I-3 come from `9abdc8e8` (author Opus, effort high).
I-4 is pre-existing, but the fold's O-3 cited that row as correct. Of the Minors,
M-1, M-2, M-4 and M-5 are from the fold and M-3 is pre-existing. N-1 is from the
fold. N-2 is pre-existing.

---

## Critical

None.

## Important

### I-1 [fold] [design]: the "For a co-signer" page's AT53 copy was not given the O-4 gloss, and following it fails exactly where O-4 says AT53 fails

- **Where.** SPEC §5d *Kit notes and pages*, **For a co-signer** body, L21293-21306:
  "and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments your kit's notes give, each
  with its flag". The fold changed only the kit-notes AT53 (L21230-21232, "… this kit's
  notes give and those the kit sheet that came with the new card gives …"). Build impact
  (14) generates the pages from §5d's text (`FOLD_J_PAGES`,
  `scripts/fold-i-clean-procedures.py`). TRACE `fj1_proc_page_cosigner` pins the page
  "exactly as §5d gives them". So the build will ship the old gloss in
  `mr procedure for-a-co-signer` and `mr --help`.
- **Failure.** This is the ratify's O-4 path, reached through the page instead of the
  kit notes. Carol (cosigner:F) holds an NP kit (no Fingerprints TLV). A later card
  arrives that uses @2: a carry-over successor of NP, or AXP (AX's command with
  `--addendum-to NP`). She follows the page:
  `mr verify <AXP> --card <NP> --network testnet --seeds "<F words>" --keys <B@0, C@1 plates of NP> <her NP values>`.
  F fills AXP's @2 by letter. AXP's shape uses @2, so the seed must be confirmed. Her
  NP values are checked at NP only, and E-2 says they confirm nothing on AXP. The run
  exits 1 with "seat @2 is not confirmed: …" (`verify.rs:820`). The command fails as
  the page prints it, at a correct kit. Under the likelihood test a printed command
  that fails stays I.
- **Why [design].** This is spec text (a printed page), not row text. The decision is
  already made: owner-approved wording 4. The fix is a one-clause transcription.
- **Fix (SPEC, For a co-signer body).** Replace
  "and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments your kit's
  notes give, each with its flag: it must say the new card belongs to
  your set"
  with
  "and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments your kit's
  notes give and those the kit sheet that came with the new card gives,
  each with its flag: it must say the new card belongs to your set".
  Add "and the For a co-signer page's copy" to FOLLOWUPS `mr-fold-j1-build`'s X2R O-4
  line. The toolkit manual's `mr` chapter changes in lockstep.
  `fj1_proc_page_cosigner` follows automatically.

### I-2 [fold] [design]: the addendum check line names only PARENT_CARD and "plates of this card and of its parent", so it fails for an addendum that uses another addendum's new seat

- **Where.** SPEC §5d *Kit notes and pages*, L21253-21266 (E-3), and Build impact (35):
  "names the parent too, and reads "your check: `mr verify MR1_CARD --card PARENT_CARD …`
  … THEIR_KIT_MK1_PLATES this kit's mk1 plates of this card and of its parent".
- **The case.** J1 lets an addendum use a seat that a sibling addendum added: TRACE
  fixture **A2** is `--addendum-to N --card A`, `wsh(multi(2,@1,@3))`, using A's new
  seat @3, with n_new 0. The no-TLV analogue is A2P (`--addendum-to NP --card AP`).
  - A2P has n_new 0, and "a sheet lists only the plates of the new card's new seats".
    So no @3 plate comes with A2P. Carol's @3 plate is G's plate **of AP**, minted with
    AP's stubs.
  - Carol (cosigner:F) gets the check line: her seed fills A2P's @2, an unused parent
    seat, and the card has no TLV.
  - Her A2P notes give values for @1 and @3, so no record is printed.
- **Failure, read literally.** "plates of this card and of its parent" leaves out AP's
  G@3 plate:
  `mr verify <A2P> --card <NP> --network testnet --seeds "<F words>" --keys <B@0, C@1 of NP> <her values>`
  exits 1 with "seat @3, letter G: no seed and no plate given". @3 is in A2P's shape.
- **Failure, read loosely.** Suppose Carol adds AP's plate anyway. If the A2P-type
  addendum's template differs from AP's (any template other than a 2-of-2), the plate
  carries only AP's stub. With NP given but AP not, the plate meets §2's stub-check
  refusal: "With the parent card given, a plate that fails the stub check meets §2's
  stub check, not AT10". Its remedy does not name `--card AP`.
- AT4 and AT5 do not have this defect: `<chain cards>` is "each card the `create` run
  was given (its `--addendum-to` … card and each `--card`)". AT53 does not either: "every
  card in this kit as `--card`". Only the new check line narrowed to the parent.
- **Grade.** A printed command fails as printed, so it stays I. The conditions are no
  TLV plus an addendum that uses a sibling addendum's seat. TRACE's own A2 fixture
  shows the spec intends that.
- **Fix (SPEC L21253-21262; (35); TRACE `fj1_kit_addendum_check_line_names_parent`).**
  Replace
  "and reads "your check: `mr verify MR1_CARD --card PARENT_CARD --network
  <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES
  "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this
  card's strings, PARENT_CARD the parent card's strings (one quoted
  value; a chunked card's strings together), THEIR_OWN_SEED your seed's
  words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of
  this card and of its parent (one quoted value each),"
  with
  "and reads "your check: `mr verify MR1_CARD --card CHAIN_CARD --network
  <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES
  "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, with every other card of
  this set in this kit as `--card` (one `--card CHAIN_CARD` each),
  MR1_CARD being this card's strings, CHAIN_CARD another card's strings
  (one quoted value each; a chunked card's strings together),
  THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES
  this kit's mk1 plates (one quoted value each),".
  Make the same substitution in (35) and in the row's pinned line.
  Add a row run: A2P as above, Carol's line filled with `--card <NP> --card <AP>` and
  her three plates (exit 0). The same run without `--card <AP>` and without G's plate
  exits 1, with stderr "seat @3, letter G: no seed and no plate given".
  "Without the parent, a parent seat's plate meets AT10" stays.

### I-3 [fold] [design]: AT53 still fails as printed on a no-TLV later card whose kit sheet gives the kit no `--seat-check` value; the ratify's leftover case is neither decided nor filed, and O-3 widened it to creators' kits

- **Where.** SPEC L21220-21250 (AT53, its gloss and the O-3/O-4 sentence). The ratify
  (`fold-j1-x2-consensus-ratify.md`, O-4, "Residual corner, listed, not fixed here")
  left the owner two options: deferred-minor, or extend AT53 with the record. The fold
  did neither:
  - `grep -n "1-of-1\|Residual corner" design/FOLLOWUPS.md design/agent-reports/fold-j1-x2-fold.md`
    finds nothing;
  - the X2R O-4 FOLLOWUPS line does not mention it;
  - `mr-fold-j1-spec-r4-deferred-minors` does not list it.
- **The path.** A card with no Fingerprints TLV, and a kit whose seeds fill every seat
  of the new later card's check.
  - Kit notes print a value only "for each untied-possible seat the kit holds no seed
    for" (§5c, L16786ff). So neither the old kit's notes nor the new card's sheet give
    this kit a value.
  - Example: the creator's kit of a single-seat card, `wsh(pk(@0))` made with
    `--no-fingerprints`, or a role that lists every letter.
  - O-3 now prints AT53 in "the creator's" kit too. The old rule printed it only where
    the check line printed, which is never in a creator's kit, so this fold reaches the
    creator's kit.
- **Failure.** The successor S1 arrives. The creator runs AT53 as printed:
  `mr verify <S1> --card <N1> --network <net> --seeds "<B words>"`.
  - `--keys` is left out ("leaving `--keys` out when there is none").
  - There are no values.
  - B fills S1's @0 by letter. S1's shape uses @0. Nothing confirms it.
  - The run exits 1 with "seat @0 is not confirmed: give its device record, exported at
    m/270028'/1'/0', or mk1 plate with `--keys`, or your kit notes' `--seat-check`
    values" (`verify.rs:800-828`).
  - It fails closed, and the record remedy works. But a printed command fails, so this
    stays I. An unfiled failure is also an undecided point the build meets on its first
    golden kit output for such a card.
- **Fix (SPEC AT53 gloss, and the co-signer page in lockstep with I-1).** After
  "THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card
  (one quoted value each)," insert "and, where the kit sheet that came with the new
  card gives this kit no `--seat-check` value, your signer's `[fingerprint/path]xpub`
  record at the path of each of your seats that a shape of the new card uses (one quoted
  value each),".
  A record confirms; it never supplies a key, and on a card with the TLV it is
  harmless.
  Then add one Build impact clause to (13) or a new item, a FOLLOWUPS `owed-to-build`
  line, and a RED row. Fixture: a single-seat `--no-fingerprints` card with room and
  its carry-over successor. The creator's AT53 run as printed exits 0 with the record
  and exits 1 with "seat @0 is not confirmed" without it.
  If the owner rules otherwise, file it explicitly as an owner-accepted gap. It must not
  stay unfiled.

### I-4 [pre-existing] [row-text]: `fj1_kit_room_line_at53_at54` pins AT53 in every N kit, but Bob's is a sealed heir's kit, which carries AT1 and AT54 only

- **Where.** TRACE `fj1_kit_room_line_at53_at54`: "N's kits: each kit's notes hold AT1
  (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order".
  - N's command is `--role bob=heir:C` with no `--heir-card`, and `sealed` is the
    default (SPEC L15429-15431: "`sealed` the default … `sealed` when not given").
  - SPEC L21247-21249: "a sealed or executor-mode heir's kit … carries AT1 or AT2 and
    AT54 only". O-3's sentence repeats that only "each open heir's" kit carries AT53.
  - The ratify's O-3 grading cited this row as agreeing with the print rule; it does not.
- **Failure.** The row expects AT53 in Bob's kit. The spec forbids it. The build either
  fails RED on a correct implementation or prints AT53 in a sealed kit, against the
  spec. The implementer must choose.
- **Fix (TRACE only; `owed-to-build` under the thrash breaker).** Replace the row's
  "N's kits: each kit's notes hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and
  AT54, in that order" with "N's kits: Alice's and Carol's notes each hold AT1 (16
  slots, <idN>), AT53 with <net> testnet, and AT54, in that order; Bob's (heir:C,
  sealed by default) hold AT1 and AT54, in that order, and no AT53".

---

## Mandatory checks

### 1. Create-input table

Required inputs come from `cargo run -q --locked -p mr-cli -- <verb> --help` at head.
J1-new flags are spec-defined and unbuilt.

| printed command (fold-touched) | verb's required inputs at head | present | J1-new | unknown |
|---|---|---|---|---|
| AT53 (kit notes) `mr verify NEW_CARD --card MR1_CARD --network <net> --seeds THEIR_SEEDS --keys … THEIR_KIT_SEAT_CHECKS` | none (`[mr1]...`) | yes | `--card` | 0 |
| For a co-signer page, the same | same | yes | `--card` | 0 |
| Addendum check line `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds "…" --keys … "THEIR_DEVICE_RECORD" …` | none | yes (I-2: wrong card set) | `--card` | 0 |
| AT4 (reach changed by (c)) `mr address … --shape --epoch --slot --index --seeds --keys … --kits-updated --height --time --card` | `--epoch --slot --index --height --time <mr1>` | yes | `--card`, `--kits-updated` | 0 |
| AT5 `mr member … --shape --epoch 0 --slot 0 --for-spend --as policy --height --time --seeds --keys … --card` | `--epoch --slot --height --time <mr1>` | yes | `--card` | 0 |
| unused-seat line's advice "check this seat's seed or plate with a card that uses it" → `mr verify <that card> --network … --seeds/--keys` | none | yes, runnable today on a first card | — | 0 |
| `--seat-check <idX>:@i=sc:<32 hex>` (every value form in the fold) | `[SET_ID:]@I=sc:HEX` | form matches | — | — |
| TRACE `mr verify N --network testnet --seeds "<B′ words>"` (AT11 row's check) | none | yes, runnable today | — | 0 |

### 2. Case tables

**Unused parent seat U (the two §5d bullets, L20008-20110).** Every cell is decided.

| input at U | TLV, a card given declares fp | TLV, no such card / no TLV | quote |
|---|---|---|---|
| nothing | not required; unused-seat line | same | "skip it"; "whether or not an input fills it" |
| right seed | fills; "confirmed by the Fingerprints TLV" | fills by letter, unconfirmed, not failed; unused-seat line | "seated, confirmed and refused exactly as…"; "not failed or refused for that" |
| wrong seed (B′/F′) | refused "no given seed has its fingerprint" | fills, unconfirmed, accepted; the parent's value, if given, refuses it at the parent | "every refusal of a given input applies unchanged" |
| two seeds of the letter | (b) as today | §5c (c) refusal | "two given seeds of its letter: as (c) says" |
| plate alone | not untied; unused-seat line | same | "is not an untied seat" |
| plate/record + agreeing seed | "confirmed by seed n (plate/record k agrees)" | same | per-seat sub-bullet |
| plate/record + disagreeing seed | §5c (a) refusal | same | "a seed that does not derive the key…" |
| plate failing stub check | stub check / AT10 kept | same | "a plate's stub check and AT10" |
| `--seat-check` naming U (this card's set id or none) | ignored, warning, before comparison | same | last sub-bullet |
| parent's value at the same seat | checked at the parent | same | "*`--seat-check` in a chain run*" |
| verb with no per-seat report (`address`) / `verify` with no inputs | — | — | M-5 (no-input `verify`) |

**AT53 print rule and gloss (O-3/O-4).**

| kit | AT53? | values | outcome |
|---|---|---|---|
| creator, co-signer, open heir | yes | own kit's + new sheet's | decided; I-3 when no value exists (no TLV) |
| helper | yes, no `--seeds` | same | decided |
| sealed / executor heir | AT1/AT2 + AT54 only | — | decided (row conflict: I-4) |
| co-signer page copy | printed by `mr procedure` | **old gloss** | I-1 |

**E-2 (`--seat-check` confirms only on the card it names) and E-3 (`--card PARENT_CARD`).**

| case | decided output |
|---|---|
| one-card run | unchanged |
| chain run, value names a non-positional card | checked there; confirms nothing on the positional card (E-2: "on the card the value names") |
| value names U | ignored (E-2 parenthetical; bullet) |
| check line, addendum using only parent seats and its own new seats | runs (`fj1_kit_addendum_check_line_names_parent`) |
| check line, addendum using a sibling addendum's new seat | **fails as printed** (I-2) |
| check line record: notes give a value | no record ("where today's rule prints them", §5c L16768: "only where the kit's notes give no `--seat-check` value") |
| check line record: notes give none | record printed (today's rule) |

### 3. Advice lens

- **Unused-seat line "check this seat's seed or plate with a card that uses it".**
  Carol at A or AP checks with N or NP. Alice's C@1 plate at A checks with N. A seat
  nothing fills needs nothing. No wrong card or binding.
- **The U `--seat-check` warning.** The value is never compared, so it cannot cause a
  wrong tie.
- **AT53, new gloss.** Followed literally:
  - it runs in the O-4 case;
  - it fails in I-3's case;
  - the page copy fails in O-4's case (I-1).
- **Check line.** Followed literally, it fails in I-2's case.
- **AT4, AT5 and AT53 with the parent given (X-2 row).** Exit 0 as pinned. Wrong seeds
  are still refused where a card given can tell.
- **verify's refusal remedy "or your kit notes' `--seat-check` values".** In the O-4
  and I-3 cases the old kit's values cannot confirm the new card's seat, so that part
  of the remedy misleads. "device record … with `--keys`" works.

### 4. Run what you print

- **Rows that run a fold-printed command with a fixture and an expected exit:**
  - `fj1_x2_unused_parent_seats_need_no_key` (AT4 at AP/A/AX, `member`, AT53 X-3);
  - `fj1_at11_unused_parent_seat_seed`;
  - `fj1_kit_addendum_check_line_names_parent` (the line filled, F′, record, U value,
    no parent, no plates);
  - the three AT12 rows;
  - the reworded stub and seat-check rows.
- **Text only, or not run as now printed:**
  - AT53 with the new card's sheet values: no row gives them. `fj1_kit_at53_runs` and
    the X-2 row's AT53 runs pass the old kit's values only (M-1).
  - The co-signer page: `fj1_proc_page_cosigner` pins text only (I-1).
- **Mislabel.** The X-2 row's "AT53 at Bob's NP kit" runs a command Bob's sealed kit
  does not print (M-3).

### 5. Deferred minors in touched text, re-graded

- `mr-fold-j1-spec-r2-deferred-minors` M-10 ("your seed still spends" printed for a
  plate). The fold rewrote AT12's replaced-line rule, and the line text keeps "your
  seed … keep it". It names no wrong card or seat. **Still Minor.**
- r4 M-9 (AT53 "every card in this kit", another set's bundle card); r3 M-3 (helper
  AT53 row inputs); r1 M-13 second half (AT10 in `export` and `member --for-spend`;
  the X-2 bullet lists AT10 as kept "in every verb" but does not decide the export
  policy). **Each still Minor.**
- X2R M-1 to M-5 and X2C M-1 to M-3: unchanged. **Still Minor.**
- None is now C or I.

### 6. External protocol facts

The fold adds no external fact. The J1 text's Bitcoin Core `importdescriptors` `active`
quote ("Set this descriptor to be the active descriptor for the corresponding output
type/externality", default false) matches Core's RPC help. `getnewaddress` and
`getrawchangeaddress` draw only from active descriptors. Correct.

### Known gaps the author flagged

- **(a)** No numbered Build impact item for O-4's gloss. O-3 is covered by (13):
  "AT53 … in every kit's notes". The FOLLOWUPS X2R O-4 line tracks the build work and
  the manual. **Minor** (M-1).
- **(b)** The surfaced line cites a nonexistent `fold-j1-r4-i1-fold.md`; `fold-j1-x2-fold.md`
  covers (33) as step 1. **Nit** (N-1).

---

## Minors

- M-1 [fold] (gap a) O-4's AT53 gloss has no numbered Build impact item, and no row runs
  AT53 with the new card's sheet values. Tracked only by FOLLOWUPS X2R O-4
  `owed-to-build`.
- M-2 [fold] SPEC L20103 "`create --addendum-to` and the kit texts are unchanged". The
  same fold changes AT53's print rule and gloss and the addendum check line. Read it as
  "(c) changes no kit text", or say so.
- M-3 [pre-existing] [row-text] TRACE `fj1_x2_unused_parent_seats_need_no_key` labels
  "AT53 at Bob's NP kit (heir:C …)", but Bob's sealed kit prints no AT53. The run still
  tests (c) correctly. Say "Bob's run at his NP kit".
- M-4 [fold] the no-TLV O-4 sentence says "only a value of the new card confirms the
  holder's seed at a seat the new card uses". A record or plate given at that seat also
  confirms it. Imprecise, not wrong in effect.
- M-5 [fold] "the per-seat report … gives it, whether or not an input fills it" does not
  say whether a `verify` with neither `--seeds` nor `--keys` prints U lines. Today that
  run prints no per-seat report (`verify.rs` else-branch). The natural reading is
  "none", but it is unstated. Conditions: no inputs, an addendum.

## Nits

- N-1 [fold] FOLLOWUPS `mr-fold-j1-build` Surfaced: "(33) by the review r4 I-1 fold,
  `design/agent-reports/fold-j1-r4-i1-fold.md`". That file does not exist. Cite
  `fold-j1-x2-fold.md` (step 1).
- N-2 [pre-existing] The co-signer page's AT53 copy also says "keep the older card too"
  where the kit notes' AT53 says "keep this card too". This is deliberate but
  unremarked. Note it beside I-1's fix so the pages script is not "corrected" to match.

---

Ungraded design line (outside the question): neither *Its unused parent seats* nor
Build impact (31) says whether, on an addendum of a parent the Pubkeys TLV keys, an
unused parent seat takes the parent's Pubkeys entry as its key by (31). If it does, the
text does not say which per-seat line it prints: "confirmed by the Pubkeys TLV" or the
unused-seat line.

C / I / M / N: 0 / 4 / 5 / 2
