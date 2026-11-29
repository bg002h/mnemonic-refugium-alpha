# Fold J1, the X-2 must-decide: consensus text (merge of the two (c) architects)

Branch `spec/fold-j1`, head `8aef25b1`. Read-only except this file. Nothing is committed.

Inputs:
- `fold-j1-x2-architect-opus.md` (Opus);
- `fold-j1-x2-architect-fable.md` (Fable);
- `fold-j1-at11-consensus-closeout.md` (close-out);
- their scratch dirs.

Gate: `/scratch/code/shibboleth/scratch-x2-consensus/`, a git worktree off `8aef25b1`. Its
`gate/` dir holds:
- `apply_x2_consensus.py` and `at11_bullet.txt`;
- `design.orig/` (head) and `design.r4i1/` (head plus the r4 I-1 consensus diffs);
- `design.final/` and `replay/`;
- the diffs `x2cons-vs-{r4i1,head}-<file>.diff`.

SPEC line numbers below are `design.final`'s.

## Ruling

The owner chose option (c) (2026-10-13, typed). On an addendum, a parent seat that no shape
uses ("U") is never required or checked, in any verb. This reverses r3 I-2. It is not
re-argued here.

The set keeps every refusal of a given input at U:
- the chain fingerprint;
- §5c (a) agreement;
- §5c (c);
- the parent's `--seat-check` values, checked at the parent;
- the stub check and AT10.

It drops every requirement, confirmation and tie at U.

## Merge decisions

The architects agree on:
- the pick and the reach;
- the kept texts: r4 I-1, AT11 §1b and §1c, E-2, and E-3's `--card PARENT_CARD`;
- the removals: E-3's record clause and X-1.

They differ on the points below; one pick each.

| # | point | Opus | Fable | pick | why |
|---|---|---|---|---|---|
| D1 | shape of the rule | AT11 bullet amended, plus a new bullet with one sub-bullet per check | one rewritten bullet | **Opus** | It names each check, warning and refusal by its printed text, so the implementer chooses nothing. |
| D2 | per-seat line at U | "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" | "seat @<i>: in no shape of this card: not checked" | **Opus** | Fable's line is false where the borrowed fingerprint or a record did check the seed. Opus's names the next step (advice lens). |
| D3 | a confirmed seed at U | keeps "confirmed by …" | always "not checked" | **Opus**, forms decided (new) | It is true. The forms are today's: "confirmed by the Fingerprints TLV" and "confirmed by seed <n> (record <k> agrees)". |
| D4 | U that nothing fills | line printed | no line | **Opus** | Today's report prints one line per seat ("missing", `seating.rs:1492-1560`). The new line replaces it. |
| D5 | a `--seat-check` value naming U | ignored, with a new warning | undecided when one is given | **Opus**, plus "before any comparison" | It decides the case. |
| D6 | seat check on input lines at U | seed line only | silent | **new: seed, plate and record lines** | U has no seat check. "The run holds every seat's key" now counts only the shapes' seats. |
| D7 | F′ fixture and a wrong-seed run on AP | — | yes | **Fable** | It is the only pin of a wrong seed refused at U on the no-TLV path. Mechanism checked at head (probe 2). |
| D8 | pointers in §5c and §7 | none (its M-2) | four | **Fable**, citing the new bullet | Without them, §5c and §7 read alone contradict the bullet. Gated: 0 new quote misses. |
| D9 | rows citing r3 I-2 | kept | five reworded | **Fable for 3, reworded**; the 2 gate rows go to O-2 | Fable's "not checked" is wrong in the stub rows: the stub check applies at U. |
| D10 | Build impact | (34) and (35) amended, (36) added | (34) rewritten | **Opus**, plus Fable's code sites in (36) | `Enumerated::missing` is in mr-codec `seating.rs:535-546`, not `export.rs`. |
| D11 | E-3's last sentence | "where today's rule prints them and nowhere else" | "checked there by the parent's values" | **Opus** | It is a decided printing rule. Fable's holds only where the kit gives parent values. |
| D12 | AT11 bullet, else branch | — | "or the addendum has no Fingerprints TLV" | **Fable, added** | It states the AP case outright. (34) gains the same words. |
| D13 | new row's name | `fj1_x2_unused_parent_seats_need_no_key` | `fj1_add_unused_parent_seat_not_required` | **Opus** | It matches the bullet's title. Fable's runs are merged in. |
| D14 | new row's content | AP and AX AT4, B′, member, X-3 (Carol) | A AT4 with no "ties", G plate alone, member line | **both**, plus Bob's AT53 at NP (new) | X-3 reaches the heir: C at U @1. |
| D15 | check-line row | "last line 'verify: passed'", record run, value-warning run | still-live line, F′, no "letter C" | **both** | "Last line" becomes "the line beginning `verify: `": the spec does not order AT12's lines against the closing line. |
| D16 | AT11 row | U runs exit 0, B′ alone, record run | per-seat and closing pins, B′+record refused, control | **both**, plus "confirmed by the Fingerprints TLV" (new) | It pins D3. |
| D17 | X-3 | raised | — | **included** | — |
| D18 | `--shape 0` in AT4 runs | yes | no | **Opus** | AT4 prints `--shape <k>`. |

Opus's check-line row had lost its trailing ` | |`. Fixed.

## O-2

**Confirmed at head. (c) does not fix it.**
- `fj1_gate_wrong_value_refused` pins exit 0 for `mr address N --network testnet --epoch 0
  --slot 0 --index 0 --keys B-plate C-plate F-plate --kits-updated <dN>` + tip.
- I built N as TRACE's fixture, with plates from N's own `mk encode` lines. At head the run
  needs no `--kits-updated` (J1-new; a first card is not gated).
- It exits **1**: "mr: seat @0: filled by plate 1, but nothing on this card ties this key to
  this wallet: …", and the same for @1 and @2.
- With N's three kit-note values it exits **0** and prints one receive address.

N is a first card, so (c) does not reach it.

**A sibling defect, decided here too.**
- `fj1_gate_missing_refused` and the first run of `fj1_gate_wrong_value_refused` give plates
  alone on A.
- @0 and @3 (used seats) are untied there, so their "exactly AT2 then AT3" pins assume the
  gate refuses before seating. The spec does not order the two.
- The same fix (values) makes them order-independent.

**Disposition.** A row-text defect, must-fix at the J1 build (thrash breaker). The rows are
not folded. The FOLLOWUPS **O-2** line (item 2h, `owed-to-build`) gives the exact
replacement runs.

## Revised fold order

What (c) does to the close-out's "Final order":
- (1) **kept** unchanged.
- (2):
  - §1a **changed**: its else branch drops "`verify` fails it … `member` and `address` treat
    it as any unconfirmed seed-filled seat" and "filled for the 'no seed and no plate given'
    check, which covers every card seat … (review r3 I-2)", and gains the no-TLV clause;
  - §1b and §1c kept;
  - §1d and §1e changed;
  - §1f rewritten;
  - §3 is fold report only; §4 is not applied.
- (3):
  - E-1 kept, inside the bullet;
  - E-2 kept;
  - E-3 **changed**: its record clause "and also where any of the holder's own seats is one
    no shape of the addendum uses, which no `--seat-check` value confirms" is removed, and
    the last sentence is rewritten;
  - (35) and FOLLOWUPS (35) changed;
  - the row rewritten.
- (4) X-1 **removed**: the clause it fixed is gone.
- (5) X-2 **merged into step 2**.

**New order** (one fold):
1. **r4 I-1 consensus**, as written: `scratch-r4i1-consensus/<file>.md.diff` on head. It is
   byte-equal to `gate/design.r4i1/`. The r4 I-1 ratify M-1 erratum goes in the fold report
   only.
2. **This Final text set**, on step 1's result (`gate/apply_x2_consensus.py`, or the diffs):
   - 2a. §5d: the bullet *Its unused parent seats* (AT11 §1a with E-1, amended), then the
     bullet *Its unused parent seats need no key*. Both go after *Its seat checks*.
   - 2b. The AT11 pointer (§1b, verbatim).
   - 2c. The AT12 fill clause (§1c, verbatim).
   - 2d. §7 `--seat-check` (E-2, verbatim).
   - 2e. *Kit notes and pages*: the addendum check line (E-3 as amended).
   - 2f. Four pointers: §5c `member`/`address`; §7 `verify` ×2; §7 `member`/`address`.
   - 2g. Build impact (34), (35), (36).
   - 2h. FOLLOWUPS: the surfaced line (the controller fills in the fold report's name), then
     (34), (35), (36) and **O-2** after (33).
   - 2i. TRACE: fixture F′; the parentheticals of `fj1_stub_plate_passes_across_chain`,
     `fj1_stub_at10_then_runs` and `fj1_add_seat_check_wallet_half`.
   - 2j. TRACE rows: `fj1_at11_unused_parent_seat_seed` and
     `fj1_x2_unused_parent_seats_need_no_key` after `fj1_verify_at11_addendum_parent_seats`;
     `fj1_kit_addendum_check_line_names_parent` after `fj1_kit_at53_runs`.
3. **Fold report only:**
   - the AT11 §3 erratum;
   - the r4 I-1 ratify M-1 erratum;
   - X-1 is moot;
   - the owner's ruling reversing r3 I-2.

## Final text set (verbatim, apply-ready)

From the repo root, on step 1's result: `python3 <gate>/apply_x2_consensus.py design`, with
`at11_bullet.txt` beside the script. Or patch with `gate/x2cons-vs-r4i1-<file>.diff`.

The SPEC and FOLLOWUPS diffs follow in full. For TRACE, the lines below are the new lines,
verbatim, placed at the anchors in 2i and 2j.

### SPEC_refugium_mr1.md

```diff
--- design.r4i1/SPEC_refugium_mr1.md
+++ design.final/SPEC_refugium_mr1.md
@@ -9829,7 +9829,51 @@
 > I-1; mr-cli `verify`); rows
 > `fj1_at12_replaced_names_a_card_that_uses_the_seat`,
 > `fj1_at12_replaced_one_line_per_retired_card`,
-> `fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and
+> `fj1_at12_replaced_none_when_no_card_uses_the_seat`;
+> (34) an addendum's unused parent seats: on an addendum with the
+> Fingerprints TLV, such a seat takes the master fingerprint declared
+> for it by the first card given whose same seat has the same letter
+> and is used by a shape of that card, and is seated, confirmed and
+> refused as a seat declaring it; with no such card, or on an addendum
+> without the TLV, the seed of its letter fills it by letter,
+> unconfirmed; AT11's and AT12's pointers to the rule (review r4 I-1,
+> the AT11 must-decide; mr-codec `seating.rs`, mr-cli `verify`,
+> `member`, `address`, `export`); row `fj1_at11_unused_parent_seat_seed`;
+> (35) an addendum's kit check line (§5c) names the parent: "your check:
+> `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds
+> "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"
+> THEIR_KIT_SEAT_CHECKS`", with PARENT_CARD's gloss, THEIR_KIT_MK1_PLATES
+> glossed as this kit's mk1 plates of this card and of its parent, and
+> "THEIR_DEVICE_RECORD" printed only where today's rule prints it; and a
+> `--seat-check` value confirming only a seat of the card it names whose
+> key its wallet half hashes, never an addendum's unused parent seat (§7
+> `--seat-check`; review r4 I-1, Fable architect N-2; mr-codec
+> `kits.rs`, `seating.rs` `confirm_seeds_by_values`); row
+> `fj1_kit_addendum_check_line_names_parent`;
+> (36) an addendum's unused parent seats need no key (the X-2
+> must-decide: owner ruling 2026-10-13, option (c), reversing review r3
+> I-2's ruling): wherever `mr` seats an addendum, a parent seat no shape
+> of it uses is skipped by the "no seed and no plate given" check, by
+> `member`'s and `address`'s need for every seat supplied, by the
+> missing-seat warnings of `export` and `member --for-spend`, by the
+> unconfirmed-seed failure, refusal and warnings, and by the untied-seat
+> refusal, ending and lines; the per-seat report of `verify`, `member`
+> and `export` gives it, filled or not, "seat @<i>: in no shape of this
+> card, which needs no key there; check this seat's seed or plate with a
+> card that uses it" unless something confirms the seed there, which
+> keeps today's "seat @<i>: confirmed by …"; a seed, plate or record line
+> naming it carries no ", sc:<x>", and "the run holds every seat's key"
+> counts only the seats the addendum's shapes use; a `--seat-check`
+> value naming it is ignored with "`--seat-check` value <p> names seat
+> @<i>, which no shape of this card uses, so it checks nothing"; every
+> refusal of a given input is kept, a parent card's `--seat-check` value
+> included (mr-codec `seating.rs` `missing` on `Seating` and
+> `Enumerated`, `retie`, `confirmation_report`, `apply_seat_checks`,
+> `SeatsUnconfirmed`; mr-cli `seat.rs` `unconfirmed_seed_seats` and
+> `untied_refusal`, `verify.rs` `closing_line`, and `verify`, `member`,
+> `address`, `export`); rows `fj1_x2_unused_parent_seats_need_no_key`,
+> `fj1_at11_unused_parent_seat_seed`,
+> `fj1_kit_addendum_check_line_names_parent`. (19), (20) and
 > (30) are as re-cut by the review r2 consensus on I-1, I-2 and M-5
 > (`design/agent-reports/fold-j1-r2-consensus-text.md`). The
 > build starts only once this spec is GREEN. The
@@ -16884,7 +16928,9 @@
   - **`member` and `address` with `--seeds`** (without `--for-spend`)
     need every seat supplied, by a seed of its letter (for the hot seat,
     the child the bundle entry names, above) or by an mk1 plate for that seat (r19 M5: an heir's or co-signer's kit supplies the seats
-    it lacks by plates), and every seed-supplied seat confirmed as above.
+    it lacks by plates), and every seed-supplied seat confirmed as above
+    (on an addendum, a parent seat no shape of it uses is neither
+    required nor confirmed, §5d *Its unused parent seats need no key*).
     A record given with `--keys` confirms a seat and never supplies one.
     An unconfirmed seat is refused, "seat @<i> is unconfirmed: nothing on
     this card checks its seed; give its plate or device records, or your
@@ -19959,6 +20005,104 @@
   which takes keys only for the seats its shapes use (*Keys on a chain
   run*, below), computes every value its kit sheets print, and a later
   run given keys for those seats alone checks them (§7 `member`).
+- **Its unused parent seats** (review r4 I-1, the AT11 must-decide). A
+  parent seat that no shape of the addendum uses repeats the parent's
+  letter and round on the addendum but has no Fingerprints entry there,
+  since each shape writes the entries of the seats it uses (§3 canonical
+  rule 11). On an addendum with the Fingerprints TLV, in every verb,
+  such a seat @<i> takes the master fingerprint declared for seat @<i>
+  by the first card given, in the order given (the positional card
+  first, then each `--card` in order), whose seat @<i> has the same
+  letter and is used by a shape of that card that carries a
+  Fingerprints entry for it (the parent, a successor that kept the
+  seat, or another addendum that uses it). On a chain `mr` made, every
+  such card declares the same fingerprint, since a letter names one
+  seed within a chain (*Fresh letters*, AT15) and chain check 6 makes
+  the live chain's entries equal; "first" only fixes the choice on a
+  chain that breaks this. The seat is then seated, confirmed and
+  refused exactly as a seat declaring that fingerprint is: the given
+  seed of its letter with that fingerprint fills it and is confirmed by
+  it (§7 `verify`), and §5c (a), (b) and (e), `00000000` and their
+  refusals apply unchanged, <card fp> in the tail of "seat @<i>, letter
+  <L>: no given seed has its fingerprint" being that fingerprint. When
+  no card given has such a seat (the addendum alone, or with cards none
+  of which gives seat @<i> that letter in a shape that uses it), or the
+  addendum has no Fingerprints TLV, the
+  seat has no fingerprint: the given seed of its letter fills it as §5c
+  (c) fills a lettered seat on a card without the Fingerprints TLV (two
+  given seeds of its letter: as (c) says), and a seat a seed so fills
+  is unconfirmed unless a plate or device record for it is given (a
+  `--seat-check` value cannot confirm it: it is not a seat of the
+  addendum's check, above, and a value confirms only a seat whose key
+  its wallet half hashes, §7 `--seat-check`); nothing requires it to be
+  confirmed (*Its unused parent seats need no key*, below). A plate or
+  record fills such a seat by its origin path, as on any card. AT11
+  reports a seat a seed fills by this rule "sits in no shape of this
+  card".
+- **Its unused parent seats need no key** (the X-2 must-decide: owner
+  ruling 2026-10-13, option (c), reversing review r3 I-2's ruling). The
+  key at a parent seat that no shape of the addendum uses reaches no
+  address, policy or seat check of the addendum (*Its seat checks*,
+  above), and no `--seat-check` value can tie a plate or confirm a seed
+  there. So wherever `mr` seats an addendum (the positional card of any
+  verb, and each card `export` reads), with or without the Fingerprints
+  TLV, such a seat is in every verb neither required nor confirmed nor
+  tied:
+  - `verify`'s "no seed and no plate given" check, and the need of
+    `member` and `address` (without `--for-spend`) for every seat
+    supplied, skip it, and `export` and `member --for-spend` report no
+    missing seat there;
+  - a seed that fills it and that nothing confirms is not failed or
+    refused for that: `verify`'s "seat @<i> is not confirmed: …" and the
+    "seat @<i> is unconfirmed: …" refusal of `member` and `address` (§5c)
+    leave it out, as do the "seeds not confirmed against any key" and
+    "nothing on this card checks these seeds" warnings, and
+    `--accept-unconfirmed-seeds` is not needed for it;
+  - a plate or record that fills it is not an untied seat (§5c): `member`
+    and `address` do not refuse it, `verify` does not end "passed, but
+    seat @<i> is only filled" for it, and `export` and `member
+    --for-spend` print no untied or fingerprint-disputed line for it;
+  - the per-seat report (`verify`, `member` and `export` print one)
+    gives it, whether or not an input fills it, the line "seat @<i>: in
+    no shape of this card, which needs no key there; check this seat's
+    seed or plate with a card that uses it", in place of any other line
+    for that seat but "seat @<i>: confirmed by …", which it keeps, in
+    today's form, where something confirms the seed there (the
+    fingerprint the seat takes, above: "seat @<i>: confirmed by the
+    Fingerprints TLV"; a plate or record the seed agrees with: "seat
+    @<i>: confirmed by seed <n> (record <k> agrees)", or "(plate <k>
+    agrees)"); a seed, plate or record line naming it ("seed <n> → seat
+    @<i>", "plate <k> → seat @<i>", "record <k> → seat @<i>", §7
+    `verify`) ends with no ", sc:<x>", since it has no seat check; and,
+    for the other seats' lines, "the run holds every seat's key" (§7
+    `verify`) counts only the seats the addendum's shapes use (*Its seat
+    checks*, above);
+  - a `--seat-check` value naming it checks nothing and is ignored,
+    before any comparison, with the warning "`--seat-check` value <p>
+    names seat @<i>, which no shape of this card uses, so it checks
+    nothing", <p> as in the warning for a value naming no card given (§7
+    `--seat-check`).
+  A given seed, plate or record still fills it as the bullet above says,
+  and every refusal of a given input applies unchanged: a seed of its
+  letter without the fingerprint the seat takes ("seat @<i>, letter <L>:
+  no given seed has its fingerprint"), a seed that does not derive the
+  key of a plate or record that fills it (§5c (a)), two given seeds of
+  its letter at a seat with no fingerprint (§5c (c)), a parent card's
+  `--seat-check` value that a wrong seed there makes differ (the
+  parent's wallet half hashes that seat's key, and the value is checked
+  at the parent, *`--seat-check` in a chain run*, below), and a plate's
+  stub check and AT10. So a run needs nothing at such a seat, a kit that
+  gives what it holds runs as before, and every command printed for an
+  addendum's kit (AT4, AT5, AT53 and the check line, each with the
+  parent given) needs keys only at the seats the addendum's shapes use;
+  `create --addendum-to` and the kit texts are unchanged. Every seat a
+  shape of the addendum uses, and every seat of a card that is not an
+  addendum, is checked as before. (Review r3 I-2 had kept every card
+  seat checked; with no value able to tie a plate or confirm a seed at
+  such a seat, `member` and `address` then refused every kit's plate
+  there as untied, and, on an addendum without the Fingerprints TLV, a
+  holder's own seed there as unconfirmed: the AT11 close-out's X-2 and
+  O-1.)
 - Shape 0 of an addendum carries an explicit mapping (fields (j) and
   (k) of §3's shape block), because it need not use seats 0 … n₀ − 1.
 - It never takes a root (R-Q9): see *What J1's `create` refuses until
@@ -20648,8 +20792,9 @@
   "verify:" line, in ascending seat order: "seat @<i> (letter <L>):
   sits in shape <k>" when one shape of the card uses it, "seat @<i>
   (letter <L>): sits in shapes <list>" when several do, and, on an
-  addendum whose shapes do not use that parent seat, "seat @<i> (letter
-  <L>): sits in no shape of this card". A run with neither `--seeds`
+  addendum whose shapes do not use that parent seat (a seed fills it as
+  *Its unused parent seats* says, above), "seat @<i> (letter <L>): sits
+  in no shape of this card". A run with neither `--seeds`
   nor `--keys` prints none.
 - **AT12**, a chain run: one link line per link among the cards given,
   in the order given of the newer card of each link, right after AT1 or
@@ -20662,7 +20807,9 @@
   successor's `pred_set_id` names "card <pred digest>" as <d old>. Then,
   per seat a given seed, plate or record fills on any card given (a
   seed fills seat @<i> of a card when that seat has its letter, and, on
-  a card with the Fingerprints TLV, its master fingerprint; a plate or
+  a card with the Fingerprints TLV, its master fingerprint (at an
+  addendum's parent seat that no shape of it uses, as *Its unused parent
+  seats* says, above); a plate or
   record when its origin path is that seat's at that card's round and
   the chain-wide stub check passes it), after AT11's lines, in ascending
   seat order; within a seat, the "still live" lines first, in the order
@@ -21095,6 +21242,23 @@
   left out; a sealed or executor-mode heir's
   kit, whose new card the creator puts in its bag by §4's order and §5c
   *Moves, re-mints and labels*, carries AT1 or AT2 and AT54 only.
+  On an addendum, today's check line (§5c) names the parent too, and
+  reads "your check: `mr verify MR1_CARD --card PARENT_CARD --network
+  <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES
+  "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this
+  card's strings, PARENT_CARD the parent card's strings (one quoted
+  value; a chunked card's strings together), THEIR_OWN_SEED your seed's
+  words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of
+  this card and of its parent (one quoted value each), THEIR_DEVICE_RECORD
+  your signer's record and THEIR_KIT_SEAT_CHECKS the `--seat-check`
+  arguments this kit's notes give, each with its flag"; ` "THEIR_DEVICE_RECORD"`
+  and `, THEIR_DEVICE_RECORD your signer's record` are printed where
+  today's rule prints them and nowhere else: a holder's own seat that no
+  shape of the addendum uses needs no confirmation (*Its unused parent
+  seats need no key*). Without the parent, a parent seat's plate meets
+  AT10, and without its plates a parent seat a shape of the addendum
+  uses is "no seed and no plate given" (review r4 I-1, Fable architect
+  N-2; the X-2 must-decide).
 - Each co-signer's kit notes of an addendum or a successor carry AT5's
   lines for the seats its seeds fill (above).
 - **`mr procedure`** (O30 = B). `mr procedure` prints the list of
@@ -22992,7 +23156,11 @@
 it changes nothing; at a seat a given seed fills with the same, it
 confirms that seed, as below; a value that matches in both halves,
 whatever seat it names, confirms each seat a given seed or that seed's hot
-child fills that nothing else confirms: its wallet half hashes that seat's
+child fills on the card the value names, that nothing else confirms and
+whose key its wallet half hashes (every seat of that card, except, on an
+addendum, a parent seat no shape of it uses, which is not a seat of the
+check, *Its seat checks*, §5d, so no value confirms it; review r4 I-1,
+the AT11 must-decide): its wallet half hashes that seat's
 key, which a wrong seed or passphrase changes, and no one who printed the
 value chose that key (*default*, journeys r8 R8-5, J4 M2, reversing review
 r200 M-3, which recorded Q31's status before journeys r7 R7-2 made every
@@ -26286,7 +26454,9 @@
   and **checks
   what the given kit holds** (r20 M1): a seat may be supplied by a seed
   or by an mk1 plate in `--keys`, or keyed by the card, and `verify`
-  fails only on a seat with none of these ("seat @<i>, letter <L>: no
+  fails only on a seat with none of these (on an addendum, only on a
+  seat its shapes use, §5d *Its unused parent seats need no key*; "seat @<i>,
+  letter <L>: no
   seed and no plate given: give seat @<i>'s seed with `--seeds` or its
   mk1 plate with `--keys`", naming too a record that only confirms the
   seat; E51 fix-list, E52 R2-55; a seat the card keys is never reported so,
@@ -26323,7 +26493,8 @@
   must fill a seat or agree with what fills it" says (owner ruling, E50
   reading 2); a seed of a letter no seat uses (other than the hot
   entry's parent letter) is named, never refused (r90 M-2).
-  **Every seed-supplied seat must be confirmed**, by the card's
+  **Every seed-supplied seat must be confirmed** (on an addendum, every
+  seat its shapes use, §5d *Its unused parent seats need no key*), by the card's
   fingerprint, by the card's Pubkeys TLV for a seat it keys (r33 I-1),
   by a plate for that seat or by a device record for it, or by a
   `--seat-check` value that matches in both halves (§7 `--seat-check`;
@@ -26953,7 +27124,8 @@
   named or warned of, never refused (r89b I-2, r90 M-2);
   `address` seats as `member` does.
   Without `--for-spend` every other seat must be
-  supplied by a seed or a plate, and every seed-supplied seat confirmed
+  supplied by a seed or a plate (on an addendum, every seat its shapes
+  use, §5d *Its unused parent seats need no key*), and every seed-supplied seat confirmed
   by a fingerprint, the card's Pubkeys TLV, a plate, a device record in
   `--keys`, a `--seat-check` value that matches in both halves (§7
   `--seat-check`, journeys r8 R8-5) or a funded witness, or the owner
```

### FOLLOWUPS.md (`mr-fold-j1-build`)

Surfaced line: after "(33) by the review r4 I-1 fold,
`design/agent-reports/fold-j1-r4-i1-fold.md`" add:

> ; (34) to (36) by the AT11 and X-2 must-decide fold, `design/agent-reports/fold-j1-x2-fold.md`

The controller fills in the real name. After the (33) line, add these four lines, verbatim:

```
  - **(34)** (review r4 I-1, the AT11 must-decide) an addendum's unused parent seats: on an addendum with the Fingerprints TLV, such a seat takes the master fingerprint declared for it by the first card given whose same seat has the same letter and is used by a shape of that card, and is seated, confirmed and refused as a seat declaring it; with no such card, or on an addendum without the TLV, the seed of its letter fills it by letter, unconfirmed; AT11's and AT12's pointers to the rule (mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`, `export`); row `fj1_at11_unused_parent_seat_seed`: `owed-to-build`.
  - **(35)** (review r4 I-1, Fable architect N-2) an addendum's kit check line (§5c) names the parent: "your check: `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`", with PARENT_CARD's gloss, THEIR_KIT_MK1_PLATES glossed as this kit's mk1 plates of this card and of its parent, and "THEIR_DEVICE_RECORD" printed only where today's rule prints it; and a `--seat-check` value confirming only a seat of the card it names whose key its wallet half hashes, never an addendum's unused parent seat (§7 `--seat-check`; mr-codec `kits.rs`, `seating.rs` `confirm_seeds_by_values`); row `fj1_kit_addendum_check_line_names_parent`: `owed-to-build`.
  - **(36)** (the X-2 must-decide: owner ruling 2026-10-13, option (c), reversing review r3 I-2's ruling) an addendum's unused parent seats need no key: wherever `mr` seats an addendum, a parent seat no shape of it uses is skipped by the "no seed and no plate given" check, by `member`'s and `address`'s need for every seat supplied, by the missing-seat warnings of `export` and `member --for-spend`, by the unconfirmed-seed failure, refusal and warnings, and by the untied-seat refusal, ending and lines; the per-seat report of `verify`, `member` and `export` gives it, filled or not, "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" unless something confirms the seed there, which keeps today's "seat @<i>: confirmed by …"; a seed, plate or record line naming it carries no ", sc:<x>", and "the run holds every seat's key" counts only the seats the addendum's shapes use; a `--seat-check` value naming it is ignored with "`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing"; every refusal of a given input is kept, a parent card's `--seat-check` value included (mr-codec `seating.rs` `missing` on `Seating` and `Enumerated`, `retie`, `confirmation_report`, `apply_seat_checks`, `SeatsUnconfirmed`; mr-cli `seat.rs` `unconfirmed_seed_seats` and `untied_refusal`, `verify.rs` `closing_line`, and `verify`, `member`, `address`, `export`); rows `fj1_x2_unused_parent_seats_need_no_key`, `fj1_at11_unused_parent_seat_seed`, `fj1_kit_addendum_check_line_names_parent`: `owed-to-build`.
  - **O-2** (row-text defect; the X-2 consensus, `design/agent-reports/fold-j1-x2-consensus-text.md`; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) rows `fj1_gate_missing_refused` and `fj1_gate_wrong_value_refused` give `mr address` (and `mr member`) plates alone, with no seed and no `--seat-check` value, on keyless cards, so each plate at a seat a shape uses is untied and §7 `address` refuses it (exit 1, "nothing on this card ties this key to this wallet"). Measured at head 8aef25b1 on N built as TRACE's fixture: `mr address N --network testnet --epoch 0 --slot 0 --index 0 --keys B-plate C-plate F-plate` + tip exits 1 with that refusal at @0, @1 and @2, and exits 0 with N's three kit-note values added. So `fj1_gate_wrong_value_refused`'s last run (exit 0) is false, and both rows' AT3 pins hold only if the gate refuses before seating, which the spec does not order. The build rewrites them: in `fj1_gate_missing_refused` and in the first run of `fj1_gate_wrong_value_refused`, `--keys B-plate C-plate F-plate G-plate` becomes `--keys B-plate C-plate F-plate G-plate --seat-check <idA>:@0=sc:<a0> --seat-check <idA>:@3=sc:<a3>`, <a0> and <a3> A's @0 and @3 values as A's kit sheets print them; in both N runs of `fj1_gate_wrong_value_refused`, `--keys B-plate C-plate F-plate` becomes `--keys B-plate C-plate F-plate --seat-check <idN>:@0=sc:<n0> --seat-check <idN>:@1=sc:<n1> --seat-check <idN>:@2=sc:<n2>`, <n0>, <n1> and <n2> N's values as N's kit notes print them; every pinned exit and line is kept; and the parentheticals "(a key for every card seat of A, review r3 I-2)" in `fj1_gate_missing_refused` and "(a first card given a wrong value; review r3 I-2)" in `fj1_gate_wrong_value_refused` become "(N's @1 and @2 plates fill seats no shape of A uses, which nothing requires there, *Its unused parent seats need no key*)" and "(a first card given a wrong value)": `owed-to-build`.
```

### TRACE_mr_v0_1.md

**2i, fixture F′.** In the preamble, "its passphrase." (after B′) becomes:

```
  its passphrase. **F′** is `root_fixtures::own_seed('F', 5, "")`, a
  seed of letter F that is not F, standing for F given without its
  passphrase (the X-2 must-decide).
```

**2i, parentheticals.** Each is one exact replacement:
- In `fj1_stub_plate_passes_across_chain` (followed by ": exit 0, no stub refusal") and in
  `fj1_stub_at10_then_runs` (followed by ": exit 1, stderr holds exactly one line
  beginning"), "(a key for every card seat of A, review r3 I-2)" becomes "(N's @1 and @2
  plates fill seats no shape of A uses: nothing requires them there, and the stub check still
  applies, *Its unused parent seats need no key*)".
- In `fj1_add_seat_check_wallet_half`, "(a key for every card seat of A, review r3 I-2)
  prints for that seat" becomes "(N's @1 and @2 plates fill seats no shape of A uses, which
  nothing requires there, *Its unused parent seats need no key*) prints for that seat".
- `fj1_gate_missing_refused` and `fj1_gate_wrong_value_refused` are left as they are (O-2).

**2j, rows.** Verbatim. The first two go after `fj1_verify_at11_addendum_parent_seats`; the
third after `fj1_kit_at53_runs`.

```
| §5d | L20022 | "seated, confirmed and refused exactly as a seat declaring that fingerprint is" | (review r4 I-1, the AT11 must-decide; the X-2 must-decide) Carol at her N kit when A reaches her (`fj1_add_order_commands_run`'s second run: THEIR_SEEDS her seed F; her kit holds no plate for seat @2, review r3 I-4; G-plate came with A): `mr verify A --network testnet --card N --seeds "<F words>" --keys B-plate C-plate G-plate`: exit 0; of the stdout lines containing "): sits in", exactly these, in this order: "seat @0 (letter B): sits in shape 0", "seat @1 (letter C): sits in no shape of this card", "seat @2 (letter F): sits in no shape of this card", "seat @3 (letter G): sits in shape 0" (seed F fills A's @2 with the fingerprint N declares for its seat @2, which N's shape 0 uses); stdout holds "seat @2: confirmed by the Fingerprints TLV" (the fingerprint the seat takes confirms it, in today's form) and "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" (C-plate fills @1 and is not untied, *Its unused parent seats need no key*); the stdout line beginning "verify: " contains neither "@1" nor "@2" (no untied seat there; @0 and @3 are only filled, since the run gives no value); the same run with `--seeds "<F words>"` left out: exit 0, stderr holds no "no seed and no plate given", no stdout line contains "seat @2 (letter F)", and stdout holds "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" (nothing fills A's @2, and nothing requires it; the X-2 must-decide, reversing review r3 I-2). Alice at AX, whose shape does not use seat @0 (letter B), with B given without its passphrase: `mr verify AX --network testnet --card N --seeds "<B′ words>" --keys C-plate F-plate`: exit 1, stderr holds a line beginning "mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp <B′'s fp>, not the card's <B's fp>: a wrong seed or a wrong passphrase?" (AX's @0 takes N's @0 fingerprint: a wrong seed is refused where a card given can tell); with "<B words>" in place of "<B′ words>": exit 0, and stdout holds "seat @0 (letter B): sits in no shape of this card" and "seat @0: confirmed by the Fingerprints TLV". With no card given that uses @0: `mr verify AX --network testnet --seeds "<B words>" "<C words>" "<F words>"`: exit 0, stdout holds "seat @0 (letter B): sits in no shape of this card" and "seat @0: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it", and stderr holds no "not confirmed" (seed B fills AX's @0 by letter, unconfirmed, and nothing requires it; AX's own fingerprints confirm C and F); the same with "<B′ words>" in place of "<B words>": exit 0 and the same two lines (with no card given that uses @0, nothing tells B′ from B there, and that seat's key reaches no address of AX; the check is `mr verify N --network testnet --seeds "<B′ words>"`, runnable today: exit 1, stderr holds "seat @0, letter B: no given seed has its fingerprint"); the B run with `--keys "<B0r0>"` added: exit 0, stdout holds "seat @0 (letter B): sits in no shape of this card" and a line beginning "seat @0: confirmed by", and no line "seat @0: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" (the record fills @0 by its path and seed B agrees, §5c (a)); the B′ run with `--keys "<B0r0>"` added: exit 1, stderr holds "seed 1 and record 1 give different keys: a wrong record, a wrong seed or a wrong passphrase" (§5c (a), a refusal of a given input, kept at such a seat) | O | FJ1 | fj1_at11_unused_parent_seat_seed | |
| §5d | L20049 | "such a seat is in every verb neither required nor confirmed nor tied" | (the X-2 must-decide, reversing review r3 I-2; run what you print) AT4 at AP's kits as each fills it, H and T the fixture tip. Carol's (cosigner:F; seed F fills only @2, which no shape of AP uses; B's @0 and C's @1 plates of NP, from her NP kit, G's @3 plate of AP; the values her AP and NP notes give, each with its flag): `mr address <AP's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her values> --kits-updated <dAP> --height H --time T --card <NP's strings>`: exit 0, one receive address, and stderr holds no "is unconfirmed" and no line contains "nothing on this card ties"; Alice's (creator:B; C's @1 and F's @2 plates of NP, G's @3 plate of AP; her values) `mr address <AP's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<B words>" --keys <C's @1 and F's @2 plates of NP> <G's @3 plate of AP> <her values> --kits-updated <dAP> --height H --time T --card <NP's strings>`: exit 0, the address Carol's run prints (@0 and @3 alone enter it; her AP @3 value confirms seed B at @0, which its wallet half hashes); Carol's run with C's @1 plate and her NP values left out: exit 0, the same address; with `--seeds "<F words>"` left out too: exit 0, the same address; Carol's run with G's @3 plate left out instead: exit 1, stderr holds "seat @3, letter G: no seed and no plate given" (AP's shape uses @3); Carol's first run with `mr member` in place of `mr address` and `--index 0` left out: exit 0, stdout holds "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" and "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it", and no line contains "nothing on this card ties". A (with the Fingerprints TLV): Alice's AT4 as `fj1_add_at4_runs` runs it (C's @1 and F's @2 plates of N at seats no shape of A uses, her A and N values): exit 0 (pinned there), and no line contains "nothing on this card ties"; the same with `--keys <G's @3 plate>` alone: exit 0, the same address (nothing is required at @1 and @2). AX (with the Fingerprints TLV; @0, letter B, in no shape of AX): Carol's AT4 at her AX kit, `mr address <AX's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<F words>" --keys <B's @0 and C's @1 plates of N> <her AX and N values> --kits-updated <dAX> --height H --time T --card <N's strings>`: exit 0, one receive address; the same with B's @0 plate and her N values left out: exit 0, the same address; Alice's AT4 at her AX kit with "<B′ words>" in place of her seed, `mr address <AX's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<B′ words>" --keys <C's @1 and F's @2 plates of N> <her AX values> --kits-updated <dAX> --height H --time T --card <N's strings>`: exit 1, stderr holds "seat @0, letter B: no given seed has its fingerprint" (a given input is still refused: AX's @0 takes N's fingerprint, *Its unused parent seats*); with "<B words>": exit 0, the address Carol's AX run prints. AT53 at Carol's NP kit when AP reaches her (X-3): `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her NP values>`: exit 0, stderr holds no "is not confirmed", the stdout line beginning "verify: " contains neither "@1" nor "@2", and stdout holds "seat @2 (letter F): still live on card <dNP>, in shape 0"; AT53 at Bob's NP kit (heir:C; @1 in no shape of AP): `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<C words>" --keys <B's @0 and F's @2 plates of NP> <G's @3 plate of AP> <his NP values>`: exit 0, stderr holds no "is not confirmed", and stdout holds "seat @1 (letter C): still live on card <dNP>, in shapes 0 and 1" | O | FJ1 | fj1_x2_unused_parent_seats_need_no_key | |
| §5d | L21245 | "On an addendum, today's check line (§5c) names the parent too" | (run what you print; review r4 I-1, Fable architect N-2; the X-2 must-decide) AP's kit sheets: Carol's (cosigner:F; seat @2 is in no shape of AP; her AP notes give values for @0 and @3, the seats AP's check counts and her kit holds no seed for, so today's rule prints no record) and Dan's (cosigner:G; @3 is in AP's shape; his AP notes give a value for @0) notes each hold exactly one line beginning "your check: `mr verify", and it is exactly "your check: `mr verify MR1_CARD --card PARENT_CARD --network testnet --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this card's strings, PARENT_CARD the parent card's strings (one quoted value; a chunked card's strings together), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of this card and of its parent (one quoted value each) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag" (Carol's own seat, in no shape of AP, adds no record). Carol's line run at her kit, filled in (THEIR_KIT_MK1_PLATES B's @0 and C's @1 plates of NP, from her NP kit, and G's @3 plate of AP, from this sheet; THEIR_KIT_SEAT_CHECKS the values her AP and NP notes give, each naming its card's set id): `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her values>`: exit 0; the stdout line beginning "verify: " is exactly "verify: passed"; stdout holds "seat @2 (letter F): sits in no shape of this card", "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it", "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" and "seat @2 (letter F): still live on card <dNP>, in shape 0" (NP's plates pass the stub check with NP given; F fills AP's @2 by letter, and nothing on AP confirms it: her AP values confirm no seat whose key their wallet half does not hash, §7 `--seat-check`; her AP values tie @0 and @3; C's plate fills @1 and is not untied; F fills NP's @2 by letter, which NP's shape 0 uses, AT12; her NP values match at NP with B's, C's and F's keys); the same with "<F′ words>" in place of "<F words>": exit 1, stderr holds "a wrong seed or passphrase there" (her NP value for @0 is checked at NP as a one-card run of NP checks it, *`--seat-check` in a chain run*: its key half matches B's plate and its wallet half, over NP's @0, @1 and @2 keys, differs with F′ at @2, §7 `--seat-check`; nothing on AP checks @2); the first run with her record at m/270028'/1'/2', "<F2r0>", added to `--keys`: exit 0, and stdout holds a line beginning "seat @2: confirmed by" (the record fills @2 by its path and seed F agrees, §5c (a)); the first run with `--seat-check <idAP>:@2=sc:<her AP @0 value's 32 hex digits>` added: exit 0, and stderr holds "`--seat-check` value <p> names seat @2, which no shape of this card uses, so it checks nothing", <p> that value's position; today's line, the first run with `--card <NP's strings>` left out: exit 1, stderr holds "seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10); the same without `--card <NP's strings>` and without NP's two plates: exit 1, stderr holds "seat @0, letter B: no seed and no plate given" (@0 is in AP's shape) and no stderr line contains "letter C" (@1 is in no shape of AP: not required) | O | FJ1 | fj1_kit_addendum_check_line_names_parent | |
```

## Walk table

The cards:
- **A**: TLV, parent N, shape `multi(2,@0,@3)`, U = @1 (C) and @2 (F).
- **AP**: A on NP, with no TLV.
- **AX**: TLV, parent N, shape `multi(2,@1,@2)`, U = @0 (B); roles as N, so no Dan.

Kits are as `create` makes them:
- seeds per role;
- every other seat's mk1 plate (Dan's parent plates from his new-kit part);
- on an addendum, a value per seat its check counts that the kit holds no seed for; on the
  parent, its own values.

Notation:
- U-line(i) is "seat @<i>: in no shape of this card, which needs no key there; check this
  seat's seed or plate with a card that uses it".
- FPconf(i) is "seat @<i>: confirmed by the Fingerprints TLV".
- "filled @x" is the closing "verify: passed, but seat(s) @x … only filled …", exit 0.

Which commands each kit prints:
- AT5 is printed per seat a shape uses.
- The check line is printed only without the TLV, for a co-signer or open heir (`kits.rs:2600-2640`).
- AT53 at an N kit is run as rows `fj1_kit_at53_runs` and `fj1_add_order_commands_run` run it (see O-3).
- Alice (creator) has no check line and so no AT53.

| # | card | who | command, filled | (c): exit, lines | close-out |
|---|---|---|---|---|---|
| 1 | A | Alice | AT4 `mr address <A> --network testnet --shape 0 --epoch E --slot S --index I --seeds "<B words>" --keys <C@1 N> <F@2 N> <G@3 A> <A @3, N @1 @2 values> --kits-updated <dA> --height H --time T --card <N>` | **0**, one address; no "nothing on this card ties" | 1, untied @1, @2 |
| 2 | A | Alice | AT5 @0 `mr member <A> … --shape 0 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B words>" --keys <C@1> <F@2> <G@3> <values> --card <N>` | **0**, policy (unchanged) | 0 |
| 3 | A | Alice | AT53, check line | none | none |
| 4 | A | Carol | AT4, `--seeds "<F words>" --keys <B@0 N> <C@1 N> <G@3 A> <A @0 @3, N @0 @1>` | **0**, #1's address | 1, untied @1 |
| 5 | A | Carol | AT5 | none (@2 unused) | none |
| 6 | A | Carol | AT53 (N kit) `mr verify <A> --card <N> --network testnet --seeds "<F words>" --keys <B@0> <C@1> <G@3> <N values>` | **0**. AT12 link "card <dA> is an addendum of card <dN>: it belongs to your set". AT11: @0 shape 0, @1 and @2 "no shape of this card", @3 shape 0. FPconf(2), U-line(1). AT12 "seat @2 (letter F): still live on card <dN>, in shape 0". filled @0, @3. | 0, also names @1 (no value can tie it) |
| 7 | A | Bob | AT4, `--seeds "<C words>" --keys <B@0 N> <F@2 N> <G@3 A> <A @0 @3, N @0 @2>` | **0**, the same address | 1, untied @2 |
| 8 | A | Bob | AT5 | none | none |
| 9 | A | Bob | AT53 (N kit), C and `<B@0> <F@2> <G@3>` | **0**. FPconf(1), U-line(2). AT12 "seat @1 (letter C): still live on card <dN>, in shapes 0 and 1". filled @0, @3. | 0, also @2 |
| 10 | A | Dan | AT4, `--seeds "<G words>" --keys <B@0> <C@1> <F@2 of N> <A @0 value>` | **0**, the same address | 1, untied @1, @2 |
| 11 | A | Dan | AT5 @3 | **0**, unchanged | 0 |
| 12 | A | Dan | AT53 | none (no older kit) | none |
| 13 | AP | Alice | AT4 `… --seeds "<B words>" --keys <C@1 NP> <F@2 NP> <G@3 AP> <AP @3, NP @1 @2> --kits-updated <dAP> … --card <NP>` | **0**, #16's address; B is confirmed by the AP @3 value (E-2) | 1, untied @1, @2 |
| 14 | AP | Alice | AT5 @0 | **0**, unchanged | 0 |
| 15 | AP | Alice | AT53, check line | none | none |
| 16 | AP | Carol | AT4 `… --seeds "<F words>" --keys <B@0 NP> <C@1 NP> <G@3 AP> <AP @0 @3, NP @0 @1> …` | **0**, no "is unconfirmed" (**X-2 closed**) | 1, "seat @2 is unconfirmed" and untied @1 |
| 17 | AP | Carol | AT5 | none | none |
| 18 | AP | Carol | AT53 (NP kit) `mr verify <AP> --card <NP> --network testnet --seeds "<F words>" --keys <B@0> <C@1 NP> <G@3 AP> <NP values>` | **0**, no "is not confirmed" (**X-3 closed**). U-line(1), U-line(2). AT12 "seat @2 (letter F): still live on card <dNP>, in shape 0". filled @0, @3 (the AP sheet's values run it bare). | 1, "seat @2 is not confirmed" |
| 19 | AP | Carol | check line (no record) `mr verify <AP> --card <NP> --network testnet --seeds "<F words>" --keys <B@0> <C@1 NP> <G@3 AP> <AP and NP values>` | **0**, "verify: passed"; U-line(1), U-line(2); still-live @2 on <dNP>. With F′: **1**, "a wrong seed or passphrase there". | 0 only with E-3's record, then "passed, but @1" (that advice cannot be followed) |
| 20 | AP | Bob | AT4 `… --seeds "<C words>" --keys <B@0 NP> <F@2 NP> <G@3 AP> <AP @0 @3, NP @0 @2> …` | **0**, the same address | 1, "seat @1 is unconfirmed" and untied @2 |
| 21 | AP | Bob | AT5 | none | none |
| 22 | AP | Bob | AT53 (NP kit), C and `<B@0> <F@2 NP> <G@3 AP> <NP values>` | **0**, no "is not confirmed". U-line(1), U-line(2). AT12 "seat @1 (letter C): still live on card <dNP>, in shapes 0 and 1". filled @0, @3. | 1, "seat @1 is not confirmed" |
| 23 | AP | Bob | check line, C and `<B@0> <F@2 NP> <G@3 AP> <AP and NP values>` | **0**, "verify: passed". C′ is refused by his NP values. | 0 with the record, "passed, but @2" |
| 24 | AP | Dan | AT4 `… --seeds "<G words>" --keys <B@0> <C@1> <F@2 of NP> <AP @0 value> …` | **0**, the same address; G is confirmed by the AP @0 value | 1, untied @1, @2 |
| 25 | AP | Dan | AT5 @3 | **0**, unchanged | 0 |
| 26 | AP | Dan | check line, G and `<B@0> <C@1> <F@2 of NP> <AP @0 value>` | **0**, "verify: passed"; U-line(1), U-line(2); AT12 "seat @3 (letter G): still live on card <dAP>, in shape 0" | 0, "passed, but @1, @2" |
| 27 | AP | Dan | AT53 | none | none |
| 28 | AX | Alice | AT4 `… --seeds "<B words>" --keys <C@1 N> <F@2 N> <AX @1 @2, N @1 @2> --kits-updated <dAX> … --card <N>` | **0**. B is at @0 by N's fingerprint; B′ is refused. | 0 |
| 29 | AX | Alice | AT5, AT53 | none | none |
| 30 | AX | Carol | AT4 `… --seeds "<F words>" --keys <B@0 N> <C@1 N> <AX @1, N @0 @1> …` | **0**, #28's address | 1, untied @0 |
| 31 | AX | Carol | AT5 @2 | **0**, unchanged | 0 |
| 32 | AX | Carol | AT53 (N kit), F and `<B@0> <C@1> <N values>` | **0**. AT11: @0 "no shape of this card", @1 shape 0, @2 shape 0. U-line(0), FPconf(2). filled @1. | 0, also @0 |
| 33 | AX | Bob | AT4 `… --seeds "<C words>" --keys <B@0 N> <F@2 N> <AX @2, N @0 @2> …` | **0**, the same address | 1, untied @0 |
| 34 | AX | Bob | AT5 @1 | **0**, unchanged | 0 |
| 35 | AX | Bob | AT53 (N kit), C and `<B@0> <F@2>` | **0**. U-line(0), FPconf(1). filled @2. | 0, also @0 |
| 36 | A, AX | all | check line | none (TLV) | none |

Under (c), every printed command passes at a correct kit, and nothing new is printed in a
kit. The wrong-seed controls still refuse:
- rows 19 and 23 (F′, C′);
- B′ in the rows.

## Gate output

```
$ git worktree add --detach /scratch/code/shibboleth/scratch-x2-consensus 8aef25b1
$ cmp design/<f> ../scratch-x2-opus/design.orig/<f>            # SPEC, TRACE, FOLLOWUPS: equal (head)
$ patch gate/design.r4i1/<f> < ../scratch-r4i1-consensus/<f>.md.diff   # on copies of head
$ cmp gate/design.r4i1/<f> ../scratch-x2-opus/design.r4i1/<f>  # all three equal
$ cp gate/design.r4i1/*.md design/ && python3 scripts/trace-quote-check.py
3859 rows with a Quote column: 3238 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 gate/apply_x2_consensus.py design                    # every replacement asserted once
row lines 20022 20049 21245
applied: SPEC 2 bullets, AT11 pointer, AT12 clause, E-2, E-3, 4 pointers, (34)-(36); FOLLOWUPS surfaced, (34)-(36), O-2; TRACE F′, 3 parentheticals, 3 rows
$ python3 scripts/trace-quote-check.py
3862 rows with a Quote column: 3241 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ git diff --quiet -- scripts/                                  # allowlist and checker unchanged
$ cmp scripts/trace-quote-allowlist.txt ../mr-fold-j1/scripts/trace-quote-allowlist.txt   # identical: no allowlist line changes
$ grep -c J1-OPEN design/{SPEC_refugium_mr1,TRACE_mr_v0_1,FOLLOWUPS}.md   # 0 / 0 / 6 (head: 0 / 0 / 6)
$ python3 gate/apply_x2_consensus.py gate/replay                # on a fresh copy of design.r4i1: all three byte-equal to design.final
$ wc -l gate/x2cons-*.diff                                      # vs r4i1: SPEC 262, TRACE 48, FOLLOWUPS 22; vs head: 305, 58, 23
$ cargo build --locked                                          # Finished `dev` profile; exit 0
# mutation test of the quote gate: the new row's quoted words changed in SPEC ->
NEW: TRACE L6241 fj1_x2_unused_parent_seats_need_no_key: not in the spec: "such a seat is in every verb neither required nor confirmed nor tied"   (1 new); restored -> 0 new
# head probes (scratch test crates/mr-cli/tests/x2_o2_probe.rs, scratch worktree only):
$ cargo nextest run --locked -p mr-cli -E 'test(/x2_o2_probe$/)'       # PASS; output gate: ../o2-probe.txt
$ cargo nextest run --locked -p mr-cli -E 'test(/x2_fprime_probe$/)'   # PASS; output: ../fprime-probe.txt
```

**Probe 1, O-2.** See O-2. The plates-alone run exits 1, untied at @0, @1 and @2. With N's
three values it exits 0 and prints one address.

**Probe 2, F′ on NP (one card).** The run gives Carol's NP values @0 and @1, plus B-plate and
C-plate.
- With F: exit 0, "seat @2: confirmed by `--seat-check` value 1", "verify: passed".
- With F′: exit 1, "mr: seat @0: this run's keys give sc:…, not `--seat-check` value 1: the
  key half matches, but … no value given here names seat @2 (seed 1): a wrong seed or
  passphrase there, …".

**Probe 3, the control.** `mr verify N --network testnet --seeds "<B′ words>"`: exit 1, "mr:
seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp 05dbaffb,
not the card's 8d8cd58a: a wrong seed or a wrong passphrase? …".

**Code and texts grepped at head.**
- mr-codec `seating.rs`: `missing` (on `Seating` L1348 and on `Enumerated` L546), `retie`,
  `confirmation_report`, `apply_seat_checks`, `SeatsUnconfirmed`, `confirm_seeds_by_values`.
- mr-cli `seat.rs`: `unconfirmed_seed_seats`, `untied_refusal`.
- mr-cli `verify.rs`: `closing_line`.
- "seeds not confirmed against any key": `verify.rs:800`.
- "nothing on this card checks these seeds": `seating.rs:4944`.
- "seed {n} and record {k} give different keys: a wrong record, a wrong seed or a wrong
  passphrase": `error.rs:5056`.
- The "confirmed by" forms: `seating.rs:1495-1560`.
- The per-seat report is printed by `verify.rs:794`, `member.rs:289` and `export.rs:2437`.

### Create-input table (each printed command against `mr <verb> --help` at head; parsed mechanically from the added text)

| verb | commands | required inputs at head | present | flags absent from head (J1-new, spec only) | unknown flags |
|---|---|---|---|---|---|
| `verify` | 14 | none (card positional) | yes | `--card` (11 of 14) | 0 |
| `address` | 4 in rows, 1 in O-2 | `--epoch --slot --index --height --time <mr1>` | yes (O-2: "+ tip") | `--card`, `--kits-updated` | 0 |
| `member` | 1 (unchanged command, "+ tip"), plus 2 as "`mr member` in place of `mr address`, `--index 0` left out" | `--epoch --slot --height --time <mr1>`; no `--index` exists | yes | `--card`, `--kits-updated` | 0 |
| `--seat-check <idAP>:@2=sc:<32 hex>` | 1 | `[SET_ID:]@I=sc:HEX` | form matches | — | — |
| AT4, AT5, AT53, check line (spec) | E-3 only changed | as above | yes | `--card`, `--kits-updated` | 0 |

## Derivation table

Sources: O = Opus, F = Fable, C = the close-out chain, N = new. "once" means the apply script
asserts its match count is exactly 1.

| item | source | gate check |
|---|---|---|
| 2a-i bullet *Its unused parent seats* | C (§1a + E-1); tail O; no-TLV clause F | once; row quote found (L20022) |
| 2a-ii bullet *… need no key* | O; parent-value refusal and `create`/kits sentence F; report scope, forms, sc, "every seat's key", "before any comparison" N | once; row quote found (L20049); identifiers and texts grepped; probes 2 and 3 |
| 2b AT11 pointer | C §1b | once |
| 2c AT12 fill clause | C §1c | once |
| 2d E-2 | C (ratify) | once; probe 2 |
| 2e E-3 | C + O tail | once; quote found (L21245); `kits.rs:2632-2638` record rule |
| 2f four pointers | F, citation N | once; quote check 0 new / 0 stale |
| 2g (34) | C §1d + O + F clause | once |
| 2g (35) | C + O | once |
| 2g (36) | O + F sites + N | once; identifiers grepped |
| 2h FOLLOWUPS surfaced, (34) to (36) | C/O, one fold N | once |
| 2h FOLLOWUPS O-2 | N | probe 1 |
| 2i F′ fixture | F | once; `own_seed('F', 5, "")` used in probe 2 |
| 2i three parentheticals | F, reworded N | once; assert: only the two `fj1_gate_*` rows still cite r3 I-2 |
| 2j row `fj1_at11_unused_parent_seat_seed` | O + F + N | quote check; create-input table; probe 3; `error.rs:5056` |
| 2j row `fj1_x2_unused_parent_seats_need_no_key` | O + F + N | quote check; create-input table |
| 2j row `fj1_kit_addendum_check_line_names_parent` | O + F | quote check; create-input table; probe 2 |

## Not covered

- **Row commands on A, AP or AX, and every use of `--card` or `--kits-updated`, are not run.**
  These are J1-new: there is no `create --addendum-to` at head, and `header.rs:1100-1101`
  refuses the addendum flag. The J1 build's RED step runs them. The probes ran only the
  one-card mechanisms (N, NP) these rows derive from.
- **The walk table** is derived from the texts. It was not executed.
- **The quote check** shows a quote is present. It does not show a pin follows from the text.
  The L-columns are computed by the script, and the checker does not check them.
- **The create-input check** covers flag names and required inputs. It does not cover
  semantics. J1-new flags are checked only against the spec text.
- **Prose consistency** of the two bullets against §5c and §7, beyond the four pointers (M-2).
- **The toolkit manual's `mr` chapter.** The new printed lines need a lockstep update there.
  That is the build's job.

## Wordings for owner approval

1. Per-seat line in `verify`, `member` and `export` for an addendum's unused parent seat,
   filled or not: **"seat @<i>: in no shape of this card, which needs no key there; check this
   seat's seed or plate with a card that uses it"**. Rejected (Fable): "seat @<i>: in no shape
   of this card: not checked".
2. **"`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks
   nothing"**.
3. Seed, plate and record lines naming such a seat end with no ", sc:<x>".

## Residual M/N (for deferred-minors)

- **M-1** (Opus M-1). The build-only R7-16 own-seat note (`kits.rs:2620-2625`) still prints
  in Carol's and Bob's AP kits for their unused own seat. Following it still works, but it is
  unneeded.
- **M-2** (close-out M-1, Opus M-2). The four pointers cover "required" and "confirmed". These
  still carry no back-pointer to the new bullet:
  - §7 `verify`'s untied ending;
  - §5c's untied refusal;
  - §5c's list of confirmers.

  The bullet names each text, and (36) names the code sites.
- **M-3.** The per-seat line's advice also prints when the parent and its values were given
  and did check the seed (rows 19 and 23). There it is redundant, not wrong.
- **N-1.** The no-TLV insertion leaves one short line in the AT11 bullet. Reflow if wanted.

**Observations, routed, not graded (outside X-2):**
- **O-3.** The AT53 print rule and the rows disagree.
  - §5d prints AT53 only "in the kits whose notes print today's check line".
  - §5c prints that line only without fingerprints. At head, N's `create` output has 0 "your
    check:" lines (measured).
  - Yet `fj1_kit_room_line_at53_at54` and `fj1_kit_at53_runs` put AT53 in N's kits.
  - The walk follows the rows.
- **O-4** (Opus O-2). AT53 at a no-TLV kit for a no-TLV successor that keeps the holder's
  (used) seat fails the way X-3 did. (c) does not reach it, and no fixture builds it.
