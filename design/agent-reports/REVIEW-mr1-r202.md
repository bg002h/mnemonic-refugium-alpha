# REVIEW-mr1-r202: journeys round 6 spec items, r201 fold (1980989e)

Counts: 0 / 1 / 6 / 3

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md` (status
entry "Journeys round 6 spec items", L4957-5180, and its body edits).
I checked the r201 fold (`git diff HEAD~1 HEAD --word-diff`) word by
word. Line numbers are HEAD's.

## Per-r201-finding table

| r201 | Verdict | Note |
|---|---|---|
| I-1 holder's source refused | Fixed for the card form | The alternative was taken: `verify --seeds` seed lines end ", sc:<x>" on any card, a `00000000` seat included, printed before any failure (L15494-15503). The Q31 print is dropped (L10211-10217 removed), and the closing line names `mr verify` (L15587, L15591). The checklist now points every holder at "the `mr verify MR1_CARD …` run their kit names". Sealed and executor-mode heirs' kits name no such run: I-1 |
| M-1 sweep `mr address` refused by Q31 | Fixed | L12562-12566. The `00000000` seat is not covered: M-5 |
| M-2 sweep hot seat | Fixed | L12557-12559. §1a's summary not updated: M-2. Author's doubt (b) below |
| M-3 shared prefix | Fixed | Text and exit 1 L13245-13247, exit-1 list L13536, build L5127 |
| M-4 repeat rule | Fixed | L13263-13274 |
| M-5 signer-screen line mid-list | Fixed | L14525-14526 |
| M-6 keep-apart note | Fixed | Checklist L10130-10131, untied refusal L10250-10253, `verify` L15499-15501. The note's comparison clause is wrong for the holder: M-1. `member --as policy` lacks it: M-3 |
| M-7 bag sheet form | Fixed | L9060-9062. Its trigger differs from the kit notes': M-4 |
| N-1 `--seeds …` | Partly fixed | `"THEIR_OWN_SEED"` is now quoted, but a bare "…" still follows: N-1 |
| N-2 parser text | Fixed | L13268-13269 |
| N-3 build test names | Fixed | L5120 |
| N-4 §7 `member` and Q31's print | Moot | The Q31 print was dropped, so `member` correctly says nothing of it (L15967-15975) |

## Lost-text check

I read every deletion in HEAD~1 to HEAD. Each one is an r201 edit:

- The Q31 print paragraph ("On a card without fingerprints, the refusal
  of an unconfirmed seat (the flag not given) prints … every holder can
  make).", old L10211-10217). Dropped on purpose (r201 I-1's
  alternative). Its replacement, `verify`'s seed-line seat check, is at
  L15494-15503. Its status and build mentions were replaced too (L5016-
  5022, L5103-5104, L5124-5126). `grep Q31` finds no stale reference.
- The checklist's `mr member … --height HEIGHT --time TIME --epoch 0
  --slot 0 --seeds …` command and its "or … from `--as policy`" tail.
  Replaced by the `mr verify` run (L10126-10131).
- "(the same set id, or none, and the same seat)" and "a repeat named by
  a prefix being found once the cards are read" were replaced by the
  r201 M-4 text. The "found once read" idea is kept for the no-id case.
- "a run with that seat's seed prints)" became "`mr verify` with that
  seat's seed prints on its seed line)", twice.
- Build (1)'s "Q31's refusal prints the given seeds' seat checks" and
  "Q31's refusal printing 'filled by seed <n>' lines" were replaced.
  "the refusal's" became "the untied refusal's".

Everything else is reflow. **No text was lost.** Diffs from 3b709c15 to
HEAD~1 were checked by r198 to r201.

Style:
- No added line is over 74 characters.
- No gendered pronoun.
- Backticks and double quotes balance in every changed paragraph.
- No ragged line found.

## Author's doubts

**(a) `member --as policy` and the keep-apart note.** Yes, it should get
one, but the note should cover the whole output, not just the seat
check. `--as policy` prints the xpub text of every seat on stderr
(L16166-16169), and the policy itself on stdout. Beside the seed, an
xpub is a stronger offline passphrase test than the 80-bit hash. A
policy string is also the output people tend to save, since they
register it on signers and coordinators. See M-3.

**(b) A sweep run holding the hot parent.** The current text is right,
but the doubt's premise cannot arise as stated:
- §5c (d) (L9721-9723): "the only child ever tried is the one a
  bundle-list child entry names (§3; a card with a hot seat always has
  one)". The entry is on the card, so a card with a hot seat is never
  without it.
- Given the parent, the run derives the named child:
  - with no hot-seat plate, the child fills the seat by (d);
  - with the child's mk1 plate given, the plate fills the seat by (a)
    (L9696-9700), and the child is compared with it ("its child
    <len>/<idx> agrees with plate <k>", L15489-15492).
- Either way "a given seed deriv[es] its key". The untied-seat
  definition excludes that case (L4963-4964, L10040-10043), so the seat
  is not untied and needs no value.
- Only a child that disagrees with the plate leaves the plate filling
  alone. That happens with a wrong parent passphrase, or a wrong parent
  whose child has the right letter (1 in 16). The seat is then untied,
  and the printed `mr address` refuses it. That is the right outcome: a
  value there would carry the hot key's hash beside the parent seed, and
  the refusal gives no address.
- So holding the parent does fill the hot seat (through the card's
  entry), and the sweep print's "counting as filled" agrees with the
  filling rules.
- One residue: on a `--no-fingerprints` card the derived hot seat still
  needs confirming by a plate, record or witness (L10092-10094). The
  M-1 gloss, "the device record of each seat your seeds fill", covers it
  when the creator's kit holds the hot seat's record, which the
  `--no-fingerprints` warning asks for ("every seat"). No change is
  needed.

## Funds-safety walk

- **Address hand-out.** `member` and `address`, without `--for-spend`,
  still refuse an untied seat that has no matching value.
  `--accept-unconfirmed-seeds` does not lift that refusal. The new
  `verify` seed-line print is in `verify` only, and `verify` gives no
  address. I found no path that hands out an address at an untied seat
  without a matching value.
- **Swapped plate.** No new pass. A matching value still requires the
  seat's key to hash to it. Dropping the Q31 print removes a print, not
  a check.
- **Offline passphrase test.**
  - Nothing kept gains a seed's hash: kit notes, the bag sheet and the
    sweep lines still leave out held seats, the hot seat included.
  - `verify` now prints a seed's seat check on every card, with a
    printed keep-apart note. It is printed only, as `member --as policy`
    already prints xpubs and seat checks, which have no note: M-3.
  - §1a's exposure summary does not mention the new print: M-2.
- **Recovery end to end.** The fold changes no recovery command:
  - Creator: `create`'s checklist runs, then `member` and `address` with
    the kit notes' values.
  - Co-signer and open heir: `verify` with their seed, plates and
    record, which now also prints their seat check.
  - Sealed heir: the bag label's `verify --digest` and `export`. `export`
    never refuses an untied seat, and its values are on the bag sheet.
  - Executor-mode heir: the executor's kit's `export`.
  - Helper: no seed, plates only; kit notes give every value.
  Each role recovers with what its kit gives.
- **Holder comparison.** Co-signers and open heirs can now produce their
  value from the run their kit names, which is the r201 I-1 fix.
  Sealed and executor-mode heirs cannot as the checklist words it, but
  their `--seat-lines` check already does the comparison: I-1.

## Important

**I-1. For sealed and executor-mode heirs, the checklist's source for a
holder's seat check is a run their kits do not name. Following it would
show a sealed heir the card, against the owner's ruling.**

Where:
- Checklist L10128-10131: "a holder reads their own on their seed's
  line of the `mr verify MR1_CARD --network <net> --seeds
  "THEIR_OWN_SEED" …` run their kit names".
- Status L5018-5020: "the run every kit names".
- `verify` L15497-15499: "the run every kit already names (§6)".
- What §6 names (L12764-12773): co-signers and open heirs run
  `mr verify MR1_CARD … --seeds`. Sealed and executor-mode heirs run
  `mr verify --network <net> --seeds "THEIR_OWN_SEED" --seat-lines
  "THEIR_KIT_SEAT_LINES"`, which reads no card. Its seed line is "seed
  <n> → seat @<i> (agrees with its seat-key line)" (L15701-15703), with
  no seat check.
- Owner ruling 2026-10-04, "Seed-only check" over "Verify then seal"
  (L9159-9163): such an heir does not read the card, since it would show
  them every address.

On a `--no-fingerprints` card, the creator's kit holds a plate of each
heir's seat and its notes give that seat's value (L10107-10113). The
creator's checklist then asks for the heir's own seat check. The heir's
kit names no run that prints it. The run the checklist names needs the
card, which the heir does not read under the ruling, and which a sealed
heir's bag holds.

The comparison is not lost. A `--seat-lines` pass shows that the heir's
seed derives the xpub on the seat-key line. That line is the key
`create` was given, the same key the kit notes' value hashes. So the
pass already is the comparison, and a stronger one (the whole xpub, not
an 80-bit hash). The spec just never says so, and its three texts say
"every kit" or "their kit" names a card run.

Fix:
- L10128-10131: "…; a holder reads their own on their seed's line of
  the `mr verify` run with their own seed that their kit names (a
  sealed or executor-mode heir's `--seat-lines` run, which reads no
  card, prints no seat check: its pass compares their seed with the key
  `create` was given, which is this comparison); never keep …".
- L5018-5020 and L15497-15499: "the run every co-signer's and open
  heir's kit names (§6; a sealed or executor-mode heir's `--seat-lines`
  pass is the comparison itself)".
- Alternative: give `--seat-lines`' seed line the same ", sc:<x>" (the
  seat check of the line's xpub), with the keep-apart note. Then the
  checklist can stay as it is, "their kit names", with "MR1_CARD"
  dropped from the quoted command.
- Build (1): a test that the checklist text names the `--seat-lines`
  case (or that `--seat-lines` prints the seat check).

## Minor

**M-1. The keep-apart note tells the holder to compare with "the kit
notes' value", which the holder's own notes never carry.**

Where:
- `verify` L15499-15501 and untied refusal L10250-10252: "your seat's
  seat check is printed so you can compare it with the kit notes'
  value".
- Kit notes L10109 and L10121-10124 leave out every seat the kit's own
  seed fills.

The value for a holder's seat is in other kits' notes: the creator's,
or a helper's. A holder reading their own notes finds nothing, and may
think their kit is short. The note also prints on every card, including
fingerprinted and fully keyed ones, where no kit notes give any value.

Fix: "your seat's seat check is printed so it can be compared with the
value other kits' notes give for your seat, if any; never keep it beside
your seed: with the seed it tests the passphrase". Add this text to
build (1)'s keep-apart test.

**M-2. §1a's exposure summary is behind the fold.**

Where: L5516-5518, "nor do `upgrade`'s sweep lines, which leave out the
seats the run's own seeds fill (§6, review r200 M-4)".

The summary misses:
- the hot seat rule, r201 M-2 (L12557-12559);
- `verify`'s seed-line seat check, the untied refusal's "filled by seed"
  lines, and their printed note.

§1a is where the spec lists what can give the offline test.

Fix: "…which leave out the seats the run's own seeds fill and the hot
seat whose parent or child it holds (§6, review r200 M-4, r201 M-2).
`mr verify` with a seed, and the untied refusal of `member` and
`address`, print that seed's seat's seat check with a note never to
keep it beside the seed; it is printed, never kept in a kit (§7
`verify`, review r201 I-1, M-6)".

**M-3. `member --as policy` prints a seed's seat's xpub text and seat
check with no keep-apart note (author's doubt (a)).**

Where:
- L16166-16169: "for every seat the policy carries, `member --as policy`
  prints, on stderr, the exact xpub text … and the seat's seat check".
- The `verify` note, L15499-15501.

On a run given seeds, that output beside the seed is an offline test
(xpub text or hash). The new `verify` note makes its absence here an
inconsistency.

Fix (after "…the seat's seat check (r37 M-1 …)"): "and, on a run given
seeds, once after those lines, 'this output carries your seeds' keys:
never keep it beside your seed: with the seed it tests the passphrase'
(*default*, review r202 M-3: the `verify` note's rule; the policy's
xpubs are a stronger test than the seat check)". Add it to build (1):
`member --as policy` with a seed prints the note, and without seeds it
does not.

**M-4. The bag sheet's values have a different trigger and seat set
from the kit notes'.**

Where: L9059-9062, "on a card without fingerprints, each seat's value in
the kit notes' form, … for the new plates".

The kit notes give values (L10105-10110):
- on "a card with an untied seat possible", which includes a seat
  declaring `00000000` on a fingerprinted card, and excludes keyed seats
  of a partly keyed `upgrade` card;
- for "each untied-possible seat the kit holds no seed for, a hot seat
  counting as held…".

"On a card without fingerprints, each seat's" gives a value at a keyed
seat, needlessly. It gives none at a `00000000` seat of a fingerprinted
card, where `export` would need one only to avoid a warning. The sealed
heir's notes on the old sheet followed the kit notes' rule, so a
remade sheet should match it.

Fix: "a new re-mint sheet, with the values the kit notes give that kit
(§5c: each untied-possible seat it holds no seed for, as `--seat-check
<id>:@<i>=sc:<x>`), <x> as `mr verify --keys` prints it for the new
plates, compared with the seat holder's".

**M-5. The sweep print's record clause misses a seed seat declaring
`00000000` on a fingerprinted card.**

Where: L12562-12566, "on a card without fingerprints, `--keys` reads
`--keys MK1_PLATES "SEAT_RECORD_1" …`, glossed 'SEAT_RECORD_1 and so on:
the device record of each seat your seeds fill'".

`00000000` decides nothing (L5763). So a seat an `upgrade` card declares
`00000000` (carried from an md1's declared `00000000`, L5760) does not
confirm the seed that fills it. The printed `mr address` is then refused
by Q31 at that seat, as r201 M-1 found for keyless cards. Separately,
"each seat your seeds fill" includes keyed seats, which the Pubkeys TLV
already confirms.

Fix: "on a card without fingerprints, or with a seat your seeds fill
that declares `00000000`, … 'the device record of each unkeyed seat your
seeds fill that the card gives no fingerprint other than `00000000`,
which confirms it (§5c)'". Add a `00000000` case to build (1)'s
sweep-print test.

**M-6. "The seed lines are printed before any failure" does not say
what a seed refused at its seat prints.**

Where:
- `verify` L15494-15498: "each such line ends ', sc:<x>', the seat check
  of the seat the line names, … printed before any failure below".
- §5c L10144-10147: a seed and a plate or record that disagree are
  refused in `verify`.

The seed lines list "a seat it filled or agreed with". A seed that
disagrees with a plate, a record or the card's xpub has neither. It is
not said:
- whether it gets a line;
- if it does, whose seat check the line ends with: the filler's, or the
  seed's own derived key's;
- whether the lines print when §4's rule fails before seeds are seated.

The holder case works: a co-signer's kit holds no plate of their own
seat, so their seed fills it. But a creator re-running with an extra
plate of their own seat could read the wrong value.

Fix: "…printed before any failure below; a seed refused at a seat (it
disagrees with what fills it) gets no seed line, its refusal naming the
seat, and when §4's rule fails no seed is seated and no seed line is
printed". Add both cases to build (1).

## Nit

**N-1.** L10129-10130, "`--seeds "THEIR_OWN_SEED" …`". The trailing "…"
is not a capitals placeholder (r201 N-1). Either end the command at the
seed and let "the run their kit names" carry the rest, or write `--keys
THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"` as §6 L12765-12767 does.

**N-2.** L10249-10250, "then once `verify`'s line". Add "when it printed
any such line", since a run without seeds prints none. "Your seat's"
reads oddly when several seeds are given, as in the creator's
`--seeds EVERY_SEED_BUT_L` run (L14527). "Your seats' seat checks are
printed …" covers both.

**N-3.** Build (13)(a), L5168: "the bag step". Add "(the re-mint sheet's
`--seat-check <id>:@<i>=sc:<x>` values, r201 M-7)", so the new form has
a test.

## One line per finding

- I-1: the checklist, status and `verify` send every holder to "the `mr
  verify MR1_CARD --seeds` run their kit names". Sealed and
  executor-mode heirs' kits name the cardless `--seat-lines` run, which
  prints no seat check, and the card run breaks the owner's "Seed-only
  check" ruling. Say that the `--seat-lines` pass is the comparison, or
  print ", sc:" there too.
- M-1: the keep-apart note says to compare with "the kit notes' value",
  which a holder's own notes never give. It also prints on cards with no
  values at all.
- M-2: §1a's exposure summary misses the sweep's hot-seat rule and
  `verify`'s seed-line seat check with its note.
- M-3 (doubt a): `member --as policy` prints a seed's xpub text and seat
  check with no keep-apart note. Add one covering the whole output.
- M-4: the bag sheet's values trigger "on a card without fingerprints,
  each seat's", which is not the kit notes' untied-possible, held-seat
  rule.
- M-5: the sweep's device-record clause misses a seed seat declaring
  `00000000` on a fingerprinted card, so `mr address` gets Q31's refusal
  there. "Each seat" should be each unkeyed one.
- M-6: "seed lines printed before any failure" does not say what a seed
  refused at its seat prints, or what prints when §4's rule fails.
- N-1: the checklist's trailing "…" after `"THEIR_OWN_SEED"`.
- N-2: the untied refusal's note: "when it printed any such line", and
  the plural.
- N-3: build (13)(a) does not test the bag sheet's new value form.
- Doubt (b): the text is right. The card always carries the hot entry,
  so a held parent derives the hot key, which fills the seat or agrees
  with the child's plate, and the seat is not untied. A disagreeing
  child leaves it untied and refused, which is safe.
