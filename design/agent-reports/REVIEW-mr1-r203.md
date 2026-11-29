# REVIEW-mr1-r203: journeys round 6 spec items, r202 fold (70e19656)

Counts: 0 / 0 / 4 / 4

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md`
(status entry "Journeys round 6 spec items", L4957-5193, and its body
edits). I checked the r202 fold (`git diff HEAD~1 HEAD --word-diff`)
word by word. Line numbers are HEAD's.

## Per-r202-finding table

| r202 | Verdict | Note |
|---|---|---|
| I-1 sealed/executor heir's source | Fixed | Checklist L10146-10151, `verify` L15523-15529, status L5016-5026: the `--seat-lines` pass is named as the comparison, the ruling kept, `--seat-lines` prints no sc. The pass covers the seed-to-key half only: M-1. The fallback texts still name a seed line: M-2 |
| M-1 "kit notes' value" | Fixed | L15530-15532 and L10271-10273: "printed for comparison where a kit asks for them" |
| M-2 §1a summary | Fixed | L5528-5537 |
| M-3 `member --as policy` note | Fixed for `--as policy` | L16215-16219. Other forms carry the same xpubs: M-4 |
| M-4 bag sheet values | Fixed | L9077-9079: the kit notes' rule. Build test cite: N-4 |
| M-5 sweep `00000000` seat | Fixed | L12583-12587, status L5014-5015, build L5143. Wording: N-3 |
| M-6 refused seed / §4 failure | Fixed | L15520-15523, status L5021-5022, build L5135-5136 |
| N-1 trailing "…" | Fixed | The quoted command is gone (L10146-10147) |
| N-2 "when it printed any such line", plural | Fixed | L10270-10274 |
| N-3 build (13)(a) | Fixed | L5180-5181, citing r201 M-7: N-4 |

## Lost-text check

Every deletion in HEAD~1..HEAD is an r202 edit:

- Status: "a holder" became "a co-signer or open heir"; "the run every
  kit names" became "the run their kit names"; "the value" became "the
  values"; the "(review … r201 I-1, M-6; *default*: …)" tail was split
  so r202 I-1, M-1, M-6 and the `member --as policy` sentence sit before
  the unchanged *default* reason.
- Build (1): "note), a value by" gained the r202 tests; "card)" became
  "card and at a seed's seat declaring `00000000`)"; (13)(a) gained its
  parenthesis; the reviews list and counts gained r202.
- Bag sheet: "with, on a card without fingerprints, each seat's value in
  the kit notes' form, `--seat-check <id>:@<i>=sc:<x>`," replaced by the
  r202 M-4 rule (on purpose).
- Checklist: "`mr verify MR1_CARD --network <net> --seeds
  "THEIR_OWN_SEED" …`" replaced by "`mr verify` run with their own seed
  that" (r202 N-1, on purpose).
- Untied refusal: "then once" and "your seat's seat check is printed so
  you can compare it with the kit notes' value; never keep it … it
  tests" replaced (r202 M-1, N-2).
- `verify`: "below, so a holder", "every kit already names (§6),
  followed once by" and the old note replaced; the "printed only, never
  kept in a kit" reason is kept.

Everything else is reflow. **No text was lost.** Review counts in the
status (L5188-5193) match r197-r202's headers.

Style: no added line over 74 characters (whole fold); no gendered
pronoun; backticks and double quotes balance in every changed
paragraph; no ragged line.

## Funds-safety walk

- **Address hand-out.** Unchanged by r202: `member` and `address`
  without `--for-spend` refuse an untied seat without a matching
  `--seat-check`; `--accept-unconfirmed-seeds` does not lift it;
  `verify` and the new notes give no address. No path found.
- **Swapped plate at a sealed or executor-mode heir's seat.** The
  seat-key line is printed by `create` (or `upgrade`) from the key the
  run was given for that seat (L9186-9198): derived from the heir's seed
  at a sitting, or the plate/xpub given. The kit notes' value for that
  seat (creator's kit; executor's kit; the bag sheet) is the seat check
  of the same key (L10129-10131). So:
  - a foreign key given to `create` puts the foreign xpub on the
    seat-key line, and the heir's `--seat-lines` pass fails "derives
    another xpub" (L15730-15732): detected, if the pass is run and its
    result reaches the creator before the first deposit;
  - a plate swapped after `create` (in the creator's kit, the bag or
    the executor's kit) is not seen by the heir's pass; it is caught by
    the kit notes' value, which `member`/`address` require
    (L10076-10078, L10248-10256) and `verify`/`export` refuse when it differs.
  The chain closes, but only with both halves. The text calls the pass
  "this comparison" / "the comparison itself" without naming the other
  half or asking the creator to hear the result: M-1.
- **Offline passphrase test.** Nothing kept gains a seed's hash. New
  prints are notes, printed only. `member`'s descriptor forms carry the
  same xpubs with no note: M-4. A passphrase holder's seat check comes
  from a record line, which triggers no note: M-3.
- **Recovery end to end.** r202 changes no recovery command. Creator:
  checklist runs, `member`/`address` with kit notes' values. Co-signer,
  open heir: `verify` with seed, plates, record. Sealed heir: bag
  label's `verify --digest`, `export` (bag sheet values, now on the kit
  notes' rule). Executor-mode heir: the executor's kit's `export`.
  Helper: plates and kit notes. Each recovers with what its kit gives.
  The fallback when kit notes give no value has no source at a sealed
  or executor-mode heir's seat: M-2.

## Minor

**M-1. "Its pass is this comparison" covers only the seed-to-key half;
the plate-to-key half and the creator hearing the result are unsaid.**

Where: checklist L10148-10151 ("its pass is this comparison, since the
seat-key line holds the key this run was given"); `verify` L15526-15529
("its pass is the comparison itself"); status L5023-5025.

The checklist asks the creator to "compare the seat check of every seat
a plate fills with that seat's holder's". For a sealed or executor-mode
heir's seat there is no holder value; the pass ties the heir's seed to
the run's key, and the plate is tied to that key only by the kit notes'
value given to `verify --keys` (and to `member`/`address`). A creator
reading "its pass is this comparison" may treat that seat as done, and
nothing asks the creator to learn that the heir's pass succeeded before
the first deposit, though a foreign key given to `create` is caught
only there.

Fix (checklist): "…a sealed or executor-mode heir's cardless
`--seat-lines` run prints none: its pass ties their seed to the key
this run was given, which their seat-key line holds and your kit notes'
`--seat-check` value hashes, so give that value to your `mr verify
--keys` run and hear that the heir's run passed before the first
deposit; never keep…". Same sense in `verify` L15526-15529 ("its pass
and the kit notes' value given with the plate are the comparison
together") and the status. Build (1): the checklist test pins the new
clause.

**M-2. The no-value fallbacks name a source a sealed or executor-mode
heir's seat does not have.**

Where:
- `verify` closing line L15618-15623: "(if they give none, the value
  `mr verify` with that seat's seed prints on its seed line)".
- Untied refusal L10252-10254: "if they give none, compare this plate's
  seat check, sc:<x>, with the seat holder's, and give the holder's".
- Status L5038-5040.

After r202 I-1, such an heir prints no seat check anywhere. If the kit
notes are lost or predate the value (an old card), the creator or an
executor following these texts asks the heir for a value the heir has
no run to print, or for a card run the owner's ruling forbids.

Fix: add to both texts "(for a sealed or executor-mode heir's seat,
the seat check of the xpub on their seat-key line, which the heir may
hand over, since it shows nothing a plate does not: give that line's
record form to `mr verify MR1_CARD --keys`, §7 `--keys`, and read the
seat check it prints)", or, simpler, "(a sealed or executor-mode heir's
seat: re-mint the kit notes from the re-mint sheet)". Pick one and add
it to build (1).

**M-3. A holder whose seed has a passphrase has no seed line, so the
checklist's source for their value and the keep-apart note both miss
them.**

Where: checklist L10146-10147 ("on their seed's line of the `mr verify`
run with their own seed that their kit names"); `verify` L15523-15525;
§6 L12822-12828, which tells such a holder to leave the seed out and run
`mr verify MR1_CARD --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`;
the note's trigger L15530 ("When it printed a seat check on a seed
line").

While `mr verify` takes no passphrase, the run their kit names has no
seed line. Their seat is filled by their record, so its seat check is
on the report's "filled by record <k>, sc:<x>" line, which the text
never names as their value, and which prints no keep-apart note.

Fix: checklist "…on their seed's line of the `mr verify` run their kit
names (a seed with a passphrase, left out of that run, on their device
record's line)"; `verify`: "the note is also printed after a record's
filled line when the run was given no seed" or, simpler, "when it
printed a seat check of a seat a given seed or record fills". Add a
record-only case to build (1).

**M-4. The `member` note covers `--as policy` only; the descriptor
forms carry the same xpubs and no stream is named.**

Where: L16215-16219; §1a L5534-5537; build L5137-5138.

`member` with seeds also prints a descriptor (the default and
`--as descriptor`, which §7a's sweep imports into Core, L12596) and
`--for-spend`'s output, each with the seed's seat's xpub. Those are the
outputs most often saved (a wallet file, a coordinator), yet get no
note. The note's stream is unsaid; on stdout it would break a piped
policy or descriptor.

Fix: "On a run given seeds, `member`, in every `--as` form, prints once
on stderr, after its output, 'this output carries your seeds' keys:
never keep it beside your seeds, since with them it tests the
passphrase'"; §1a "and `member`'s output"; build (1): `--as
descriptor` with a seed prints the note on stderr, stdout unchanged.

## Nit

**N-1.** Checklist L10148-10151: the sealed/executor clause is printed
on every run. §6's heir lines are printed "when the run has a sealed or
executor-mode heir" (L12791-12793); gate this clause the same way.

**N-2.** `verify` L15528 and status L5025: "the key `create` was given".
An `upgrade` card's seat-key lines come from `upgrade` (`--heir-card`,
L3466). Write "`create` or `upgrade`", as the checklist's "this run"
already allows.

**N-3.** Sweep print L12583-12587: "a seat your seeds fill" is in spec
prose, not the printed gloss; write "the run's seeds". On a card without
fingerprints whose run seeds fill only keyed seats, "SEAT_RECORD_1 …"
is still printed with nothing to give; trigger on "an unkeyed seat the
run's seeds fill that the card gives no fingerprint other than
`00000000`" alone, which covers both cases.

**N-4.** `member` note L16216-16217, "your seeds' keys: never keep it
beside your seed: with the seed it tests": plural/singular mismatch and
a double colon (r202 N-2 made `verify`'s plural); see M-4's text. Build
(13)(a) L5180-5181 cites r201 M-7 only; the sheet's rule is now r202
M-4's, so add it and test that the sheet's seat set equals the heir
kit's notes' (no value at the heir's own or held hot seat; one at a
`00000000` seat of a fingerprinted card).

## One line per finding

- M-1: "its pass is this comparison" covers only seed-to-key; the
  plate-to-key half (kit notes' value in `verify --keys`) and hearing
  the heir's pass before the first deposit are unsaid.
- M-2: the no-value fallbacks (`verify` closing line, untied refusal)
  still send to a seed line or holder value a sealed/executor heir
  cannot produce.
- M-3: a passphrase-seed holder's value is on their record's line, not
  a seed line; the checklist and the note's trigger miss it.
- M-4: the keep-apart note is on `--as policy` only; descriptor forms
  carry the same xpubs; stream unnamed.
- N-1: checklist's sealed/executor clause not gated on such an heir.
- N-2: "`create` was given" should read "`create` or `upgrade`".
- N-3: sweep trigger says "your seeds" in prose and fires on
  keyed-only seed seats.
- N-4: `member` note's singular/plural and double colon; build
  (13)(a) cite and test for r202 M-4.
