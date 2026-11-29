# Fold J1, the AT11 must-decide: closeout of the ratifier's errata (consensus writer)

Branch `spec/fold-j1`, head `0d85f9b1`, read-only but for this file. Nothing is
committed.

Inputs: `fold-j1-at11-consensus-text.md`, `fold-j1-at11-consensus-ratify.md`, the
ratifier's scratch `/scratch/code/shibboleth/scratch-at11-ratify/`, SPEC, TRACE and
FOLLOWUPS as the ratifier's scratch holds them, `crates/mr-codec/src/seating.rs`,
`crates/mr-codec/src/kits.rs`, `crates/mr-cli/src/{verify,seat,export}.rs`.

My gate is `/scratch/code/shibboleth/scratch-at11-closeout/`, a copy of the ratifier's
scratch plus `apply_at11_closeout.py`. SPEC line numbers below are that scratch's.

## Verdicts

| text | verdict | reason |
|---|---|---|
| E-1 (the bullet's parenthetical) | **ACCEPT** | Its reason now matches §7 as E-2 amends it, and matches the build's per-card seating. |
| E-2 (§7 `--seat-check`) | **ACCEPT** | Its reach is confined to an addendum's unused parent seats (table below). Both added qualifiers restate rules that already exist: "on the card the value names" is the chain rule, and "whose key its wallet half hashes" is the wallet-half definition. No existing row's pinned output changes. |
| E-3 (*Kit notes and pages*) | **OBJECT (X-1)** | "where the holder's own seat is one no shape of the addendum uses" is singular. A holder can own several seats (`kits.rs` `covered(r)` returns a set, e.g. `cosigner:F,G`), so "any" against "all" is left to the implementer. Under "all", a holder of an unused seat and a used seat gets no record, and the printed check fails at a correct kit with "seat @2 is not confirmed". That is the class N-2 was graded Important for. The replacement is below. |
| Build impact (35) | **OBJECT (X-1, mirror)** | It carries the same singular phrase. The replacement is below. |
| FOLLOWUPS (35) line | **OBJECT (X-1, mirror)** | It carries the same phrase. The replacement is below. The surfaced-line change ("(34) and (35) by the AT11 must-decide fold") is **ACCEPT**; the controller fills in the name. |
| Row `fj1_kit_addendum_check_line_names_parent` | **ACCEPT** | Every pin has a producing line. The "exported at" prefix is `verify.rs:807-826`'s format. The record-left-out run fails under today's `confirm_seeds_by_values` (exit 0) and passes only under E-2. Carol and Dan own one seat each, so X-1 changes none of the row's text. |

## X-1: exact replacements (applied and gated)

SPEC, E-3's text (L21171-21172). Replace

```
  today's rule prints them, and also where the holder's own seat is one
  no shape of the addendum uses, which no `--seat-check` value confirms
```

with

```
  today's rule prints them, and also where any of the holder's own seats
  is one no shape of the addendum uses, which no `--seat-check` value confirms
```

SPEC, Build impact (35) (L9849-9850). Replace

```
> "THEIR_DEVICE_RECORD" printed also where the holder's own seat is one
> no shape of the addendum uses; and a `--seat-check` value confirming
```

with

```
> "THEIR_DEVICE_RECORD" printed also where any of the holder's own seats
> is one no shape of the addendum uses; and a `--seat-check` value confirming
```

FOLLOWUPS, line (35). Replace "printed also where the holder's own seat is one no
shape of the addendum uses" with "printed also where any of the holder's own seats is
one no shape of the addendum uses".

The line counts are unchanged, so no TRACE line number moves. No TRACE quote contains
the changed words.

## E-2: its reach

**Mechanism.** Before E-2, §7 said a matching value "confirms each seat a given seed or
that seed's hot child fills that nothing else confirms". E-2 adds two qualifiers:
"on the card the value names" and "whose key its wallet half hashes".

- **"On the card the value names."** This is today's build and today's chain rule.
  - `Seating` is one card's seats. `confirm_seeds_by_values` (`seating.rs:1711-1720`)
    walks only `self.seats`.
  - A multi-card `export` applies each card's values to that card's seating alone
    (`export.rs:1050-1055`, `seat_checks.get(ci)`).
  - In a chain run a value is checked "as a one-card run of that card checks it"
    (§5d *`--seat-check` in a chain run*, L20760-20766).
  - Seating and confirmation run on the positional card only (*Seating in a chain
    run*, L20752-20759). So a value naming a `--card` card can change no chain row's
    outcome.
- **"Whose key its wallet half hashes."** The wallet half hashes "every seat of the
  card, keyed or not, the hot seat included". On an addendum it hashes "each seat its
  shapes use … and no other" (L27271-27274, and *Its seat checks* L19978-19984).
  - So on every non-addendum card it excludes nothing, including the hot seat that
    `jf8_pr64_4_a_value_confirms_a_hot_child_filler_too` relies on.
  - On an addendum it excludes exactly the parent seats no shape uses. Addenda are
    J1-new: `header.rs:1101` refuses the flag at head.

**Where it changes an outcome.** Only where a seed or hot child fills an addendum's
unused parent seat, nothing else confirms it, and a matching value is given.

- On an addendum **with** the Fingerprints TLV, either a source card is given (the
  fingerprint confirms the seat, and E-2 changes nothing), or the bullet's else branch
  applies (it already says no value confirms the seat, E-1). E-2 adds nothing there.
- On an addendum **without** the TLV (in the fixtures, AP only), E-2 is the rule's
  only source. It applies in `verify`, and in `member` and `address` without
  `--for-spend`, which refuse an unconfirmed seed-filled seat (SPEC L16907-16920,
  L27036-27042).

**Confined to addendum unused parent seats: yes. E-2 needs no narrower text.**

### Existing TRACE rows with values or seed confirmation, any prefix

| row | cards / seeds at issue | changed by E-2? |
|---|---|---|
| `jf8_pr64_4_values_confirm_the_seed_and_hand_out` | one-card, non-addendum | no (every seat hashed) |
| `jf8_pr64_4_a_value_confirms_every_seed_seat_it_covers` (quote "confirms each seat a given seed", kept) | one-card, non-addendum | no |
| `jf8_pr64_4_a_value_confirms_a_hot_child_filler_too` | one-card, hot seat hashed | no |
| `jf8_pr64_4_no_value_still_refused`, `_a_plate_seat_still_needs_its_own_value`, `_a_wrong_plate_is_still_refused_at_the_key_half`, `_a_value_matching_only_its_key_half_confirms_nothing`, `_verify_names_the_values_in_its_remedies` | one-card, non-addendum | no |
| `jf6_1_create_nofp_warning_names_plates`, `jf6_r1_i1_…`, `jf6_r2_i1_…`, `jf7_i_1_right_plates_with_kit_values_are_tied`, `jf7_r7_16_no_fingerprint_cosigner_kit_names_the_device_record`, `jf8_d_r8_8_…`, `jf8_pr64_11_checklist_line_prints_the_record_where_nothing_else_confirms` | pre-J1, no addenda | no |
| `fj1_add_at4_runs` | A (TLV), B at used @0; HN1/HNE/HN1E not addenda | no |
| `fj1_add_at4_chunked_card_runs` | AH (TLV, addendum of HN), D at unused @1 | no: HN is given, so the fingerprint confirms D (the bullet) |
| `fj1_add_at5_runs`, `fj1_add_at5_text` | A (TLV), seeds at used @0, @3 | no |
| `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route` | HN1, HN1E, HNE: not addenda | no |
| `fj1_add_at5_seat_checks_no_fingerprints` | AP, B or B′ at **used** @0; the NP guard is one-card | no |
| `fj1_add_seat_check_wallet_half` | no seeds | no |
| `fj1_add_kit_sheets_new_seats_only`, `fj1_succ_kit_sheets_changed_seats_only` | kit text | no |
| `fj1_kit_at53_runs` | S (TLV): F fills only N's @2, not positional; A case: F confirmed by N's fingerprint | no |
| `fj1_verify_seat_check_in_chain_run` | S (TLV), B at used @0 | no |
| `fj1_at11_unused_parent_seat_seed` | run 3 gives no value | no |
| `fj1_kit_addendum_check_line_names_parent` (new) | AP, F at unused @2 | **yes, by design**: the record-left-out run |

**No existing row's pinned output changes.**

### Reach outside rows

**X-2 (Important, a must-decide, not in these texts).** AT4 at a no-TLV addendum's kit,
for a holder whose seed fills only a parent seat no shape uses.

- **The case.** Carol at her AP kit fills AT4 (SPEC L20827-20842) as printed. KIT_SEEDS
  is "this kit's seeds", so `--seeds "<F words>"`. There is no record placeholder: AT4
  prints only `"HOT_RECORD"`.
- **The outcome.**
  - F fills AP's @2 by letter (no TLV, §5c (c)).
  - Her AP values (@0, @3) no longer confirm it (E-2).
  - `address` without `--for-spend` then refuses: "seat @2 is unconfirmed: nothing on
    this card checks its seed; give its plate or device records, or your kit notes'
    `--seat-check` values, or pass `--accept-unconfirmed-seeds`".
  - Leaving F out instead leaves @2 unsupplied, which `address` also refuses.
- **Before E-2.** Under the old §7 text and today's build, her values confirmed F, so
  the run passed.
- **The remedy text.** It offers device records and `--accept-unconfirmed-seeds`, which
  work, and values, which fail again with the same text. No wrong result passes. A
  printed command fails at a correct kit: N-2's class, so Important.
- **Rows.** None pins it: `fj1_add_at4_runs` runs Alice at A, which has the TLV.
- **Scope.** It stays within the confined area: an unused parent seat, `address`.
- **Options** (a design choice, so not mine to pick):
  - (a) AT4 on an addendum without the TLV gains a record placeholder for such a holder,
    as E-3 does for the check line;
  - (b) `member` and `address` need no confirmation of a seed at a seat no shape of the
    positional card uses, since its key reaches no address and no policy. This amends
    the agreed bullet's "`member` and `address` treat it as any unconfirmed seed-filled
    seat (§7)", so it is the owner's call.
- **Caveat.** This finding assumes the reading `fj1_add_at4_runs` pins: plates at an
  addendum's unused parent seats do not block `address`. See O-1.

**M-1 (Minor, deferred-minor).** Three other statements of the rule stay unqualified:
§5c's confirmers (L16618-16622), the comparison text (L27309-27311) and the historical
errata line L7100. They cite §7 `--seat-check`, which now carries the qualifiers. An
implementer builds from (35), which names `confirm_seeds_by_values`. They need no edit
in this fold.

**O-1 (observation, not reviewed: outside these texts).** No J1 text says whether a plate
at an addendum's unused parent seat is tied in `address`.

- No value can tie it: it is not a seat of the check.
- §7 refuses an untied seat without `--for-spend` (L27042-27046).
- Yet `fj1_add_at4_runs` pins exit 0 for Alice at A with C's @1 and F's @2 plates of N.
- My search of the J1 section for a tie rule found none. Routed to the controller.

## FINAL text set, in order of application

1. **`fold-j1-r4-i1-consensus-text.md`**: its SPEC, TRACE and FOLLOWUPS texts as
   written. They equal `scratch-r4i1-consensus/{SPEC_refugium_mr1,TRACE_mr_v0_1,FOLLOWUPS}.md.diff`
   on head. The r4 I-1 ratify's M-1 erratum changes no file, and its §3 options are
   superseded.
2. **`fold-j1-at11-consensus-text.md` §1a-§1f**: the *Its unused parent seats* bullet,
   the AT11 pointer, AT12's fill clause, Build impact (34), FOLLOWUPS (surfaced line and
   (34)), and row `fj1_at11_unused_parent_seat_seed` after
   `fj1_verify_at11_addendum_parent_seats`.
   - **Not applied:** its §4 fix text, which E-3 replaces.
   - **§3's erratum** goes in the fold report only.
3. **`fold-j1-at11-consensus-ratify.md`**:
   - E-1 (the bullet) and E-2 (§7 `--seat-check`);
   - E-3, in *Kit notes and pages*, first bullet, after "carries AT1 or AT2 and AT54
     only.";
   - Build impact (35), replacing (34)'s closing "row
     `fj1_at11_unused_parent_seat_seed`. (19), (20) and";
   - FOLLOWUPS: the surfaced line becomes "(34) and (35) by the AT11 must-decide fold,
     `<name>`", and the (35) line goes after (34);
   - row `fj1_kit_addendum_check_line_names_parent`, after `fj1_kit_at53_runs`.
4. **This closeout, X-1**: the three replacements above, in E-3, (35) and FOLLOWUPS (35).

**Mechanically:**
- Head plus the step-1 diffs, then `apply_at11.py`, then `apply_at11_ratify.py`, then
  `apply_at11_closeout.py`.
- The result is `/scratch/code/shibboleth/scratch-at11-closeout/design/`.
- Diffs against head are `total-closeout-<file>.diff` (SPEC 179 lines, TRACE 28,
  FOLLOWUPS 21); against the ratifier's result, `closeout-<file>.diff` (SPEC 24,
  TRACE 0, FOLLOWUPS 11).

**Not in the set:**
- X-2, which the controller or owner must decide; if decided, it gets its own text,
  row and gate;
- the ratify's optional M-1 row `fj1_seat_check_confirms_only_hashed_seats`, which I
  leave as deferred-minor, since the new row's record-left-out run pins E-2;
- M-1 above.

## Gate

```
$ cd /scratch/code/shibboleth/scratch-at11-closeout     # copy of scratch-at11-ratify
$ cmp design/<f> ../scratch-at11-ratify/design/<f>      # all three: same
$ cmp scripts/trace-quote-{check.py,allowlist.txt} <head>/scripts/...   # identical
$ cmp design.orig/<f> <head>/design/<f>                 # all three: equal to head
$ python3 scripts/trace-quote-check.py                  # ratifier's result
3861 rows with a Quote column: 3240 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 apply_at11_closeout.py
applied: SPEC E-3, SPEC (35), FOLLOWUPS (35); SPEC line count unchanged
$ python3 scripts/trace-quote-check.py                  # after closeout
3861 rows with a Quote column: 3240 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ cmp scripts/trace-quote-allowlist.txt <head>/scripts/trace-quote-allowlist.txt
identical (no allowlist entries)
$ grep -c J1-OPEN design/{SPEC_refugium_mr1,TRACE_mr_v0_1,FOLLOWUPS}.md
0 / 0 / 6 (head's 6)
# replay of the whole chain on a fresh copy of design.r4i1 (replay/):
$ python3 ../apply_at11.py && python3 ../apply_at11_ratify.py && python3 ../apply_at11_closeout.py
row line 19987
row line 21160
applied: SPEC E-3, SPEC (35), FOLLOWUPS (35); SPEC line count unchanged
replay SPEC/TRACE/FOLLOWUPS: identical to design/
trace-quote-check on replay: same counts, 0 new, 0 stale, exit 0
design.r4i1/<f> = scratch-r4i1-consensus/design/<f>    # all three
```

**Not covered by the gate:** every row command. `--card`, addenda and the new
`kits.rs` line are unbuilt, so the J1 build's RED step runs them.

**Counts:**
- 0 Critical.
- 2 Important:
  - X-1, a text defect, fixed in exact text and gated;
  - X-2, a must-decide outside these texts, reached through E-2's confined change.
- 1 Minor (M-1), and 1 observation (O-1), routed unreviewed.
- E-2 changes no existing row's pinned output.
