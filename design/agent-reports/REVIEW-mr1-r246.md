# REVIEW-mr1-r246: re-review of the r245 fold

Scope: `git diff 6dc0adac 14900017 -- design/SPEC_refugium_mr1.md` on
branch `claude/spec-thread-4-vlz8ap`. This covers the fold of review
r245 into the "Journeys round 8" entry and §1a to §7. External facts
are as verified in r245: md-cli 0.20.3 at `1bc2331`, and the
crates.io reads of mk-cli 0.12.1, md-codec 0.34.0 and mk-codec 0.4.2
and 0.5.0. Build lines were checked at `5a05b450`.

Tally (C / I / M / N): 0 / 0 / 4 / 3

## r245 findings: disposition

| r245 | Status | Where |
|---|---|---|
| I-1 `md descriptor` on keyed cards | resolved; see M-1 below | §4 L9871-9888 |
| M-1 bag step PATH | resolved, filled-in command | §5c L11722-11727, L11775-11780 |
| M-2 migrating lines | resolved in §6 and §7 `address`; see M-3 below | L14905-14907, L20057-20058 |
| M-3 `--seat-check` in remedies | resolved | L13052-13058, L18969-18978, L5002-5005 |
| M-4 sibling `verify` lines, placeholders | resolved; see M-4 below | L11320-11325, L15918-15922, L15942-15945, L18261-18264, L16852-16856 |
| M-5 seeded lead, exposure | resolved; see M-2 below | L9772-9791 |
| M-6 mk1 111 text | resolved, one text | L8694-8700 |
| M-7 §1a label sentence | resolved | L7569-7575, L12032-12034, L12053-12056 |
| M-8 `--against` exception | resolved | L19074-19075 |
| N-1 citations | resolved; see N-1 below | entry |
| N-2 "do not add it" | resolved | L19464-19466 |
| N-3 circular clause | resolved | L16464-16465 |
| N-4 reasons in place | resolved | L11834-11835, L19818-19819 |
| N-5 nested quotes | resolved | L9740 |
| N-6 record condition | resolved | L15902-15906 |

**Citation script.** The script was re-run on all three round-7 and
round-8 entries.
- Both round-7 entries map exactly from 6dc0adac to 14900017. Their
  only non-identity endpoints are L11727 and L9792. Both fall on edited
  lines and land on the same text.
- Every new and renumbered range in the round-8 entry was read at both
  ends. One overrun remains (N-1).
- The range the author kept two lines wider on purpose is L11765 to
  L11780, the bag reasons. It is **acceptable**. L11765-11766 hold
  r241 I-1's `--privacy-preserving` rule, which R8-13's filled command
  now applies, so the reasons for that command begin there.

**House style.**
- No changed line is over 74 characters.
- No changed line has a gendered pronoun or a list-marker start.
- Parentheses and quotes balance in every changed item. The two
  unbalanced items, L9387-9435 and L11385-11624, predate the r245
  fold.

## Minor

**M-1. The keyed-card `md descriptor` note collides with "no command
and no note". It also withholds a command that works on a fully keyed
card.**

Where: §4 L9871 to L9888.

Two rules disagree:
- "On a card that keys a seat, no command is printed, and a note on
  stderr says …".
- "A member no plate seated prints no command and no note" (L9887 to
  L9888).

On a fully keyed card no plate is seated, so both apply. On a partly
keyed card whose other seats a seed fills, both apply too.

Separately, on a fully keyed card, `md descriptor <md1 strings>
--network N`, given no `--from-mk1`, renders the member's descriptor
(md-cli `cmd/descriptor.rs`, the `build_descriptor` branch). No
plates are needed. The note sends the user to `mr` alone.

Fix:
- Order the rules: the keyed note applies only where a plate was
  given.
- On a fully keyed card, print `md descriptor <md1 strings> --network
  <N>` with no `--from-mk1`, or say why not.

**M-2. The accepted-exposure statement names a check that misses the
case it covers.**

Where: §4 L9786 to L9791, and the entry's (1).

The case is a seeds-only run with no seat map. A kit's re-mint note
always gives `--seat-map` (L9766), so this run is a fresh `create` or
a re-mint whose map was dropped. The statement offers one check: "a
re-mint's digest comparison with the kit notes catches it there". That
covers only the second. A fresh `create` has no recorded digest, and
`verify` at each kit passes, since every letter comes from its seed.

Fix: "in a fresh `create` nothing refuses it: the role table `create`
prints shows each holder's paths; in a re-mint, the digest comparison
with the kit notes catches it".

**M-3. Past E_0, `address`'s migrating text still says slot 0 spends.**

Where: §7 `address` L20057 to L20063.

The new gloss, "past E_0, at slot 0's reference paths", decides which
paths are named. The printed text still reads "at slot 0 that path
spends: keep these funds off slot 0 by moving them …". Past E_0, slot
0 has no member and takes no deposit (§5 L10039-10042), so both
clauses are false there.

Fix: past E_0, print the line without "at slot 0 that path spends:
keep these funds off slot 0 by". For example: "if you are migrating:
this row locked or switched off the path of <keys>, which slot 0
leaves open; move these funds to a row that …". Alternatively, drop
the migrating lines past E_0.

**M-4. The "seat map unverified" line's no-fingerprints form
contradicts R8-5 and N-6.**

Where: §5c L11320 to L11330.

On a card without fingerprints, "the placeholder is
`THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`, since … only the device
record confirms that seat". Three problems:
- Under R8-5, the kit notes' values confirm that seat too, so "only
  the device record" is false.
- The text leaves unstated whether THEIR_KIT_SEAT_CHECKS stays in that
  form.
- §6's checklist line now drops the record where the kit notes give a
  value (L15902-15906). This line keeps the record unconditionally.

Fix: "on a card without fingerprints, `THEIR_KIT_MK1_PLATES
"THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, the record where the
holder's kit notes give no value, as §6's closing checklist", and drop
"only".

## Nits

**N-1. One range still overruns.**

The executor's lines are cited "L11833 to L11839". The values' reason
ends at L11835 ("for the reasons at the bag label, above;"). L11836 to
L11839 are the no-`--seeds` case and the next sentence. Cite L11833
to L11835.

**N-2. `SeatsUnconfirmed` is quoted as built, but its wording differs,
and two *default*s lack a reason.**

- L13053 to L13055 call the text "the build's `SeatsUnconfirmed`",
  but the singular form reads "its plate or device record". The build
  reads "its plate or device records" (`error.rs` L1500 at 5a05b450).
  Either match the build or say "not yet built".
- "the values, *default*, review r245 M-3" (L18972 to L18973) and
  "the values, *default*, journeys r8 R8-5, review r245 M-3"
  (L13056 to L13057) give no reason. Add "a matching value confirms a
  seed (§7 `--seat-check`)".

**N-3. The fold adds an empty line at the end of the file (L22760).**
