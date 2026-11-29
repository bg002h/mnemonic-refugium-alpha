# REVIEW-mr1-r201: journeys round 6 spec items, r200 fold (71de42f5)

Counts: 0 / 1 / 7 / 4

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md` (status
entry "Journeys round 6 spec items", L4957-5168, and its body edits).
I checked the r200 fold (`git diff HEAD~1 HEAD`) word by word. Line
numbers are HEAD's.

## Per-r200-finding table

| r200 | Verdict | Note |
|---|---|---|
| I-1 values name no card | Fixed | §7 L13224-13236, kit notes L10098-10106, untied refusal L10224-10228, sweep L12546-12547, usage list L13489, status, build tests. Gaps: the shared-prefix case has no exit code and no test (M-3), and the repeat rule has a hole (M-4) |
| I-2 holder's source refused by Q31 | Partly fixed | Q31's refusal now prints the "filled by seed" lines (L10211-10217). But the checklist's command gives only the holder's seed, so on a keyless card the missing-seat refusal fires instead, and that refusal prints no such line: I-1 |
| M-1 closing line, no notes value | Fixed in text | L15553-15557. "a run with that seat's seed" names no verb, and `verify --seeds` prints no seat check for a seed's seat: part of I-1 |
| M-2 differing-value tails | Fixed | L10232-10243; the "or leave the value out" tail is on `export` and `--for-spend` only |
| M-3 matching value at a seed's seat | Fixed | L13240-13242 |
| M-4 sweep print and own seeds | Fixed for plain seats | L12546-12556, §1a L5504-5506. On a `--no-fingerprints` card the printed `mr address` is now refused by Q31 (M-1). The hot seat is not covered (M-2) |
| M-5 signer-screen line twice | Fixed in the checklist | L14982-14987. §7 `create`'s print list still names the line in the middle (M-5) |
| N-1 | Fixed | L5502 |
| N-2 | Fixed | L13266 |
| N-3 | Fixed | L13227-13229, L13254 |
| N-4 | Fixed | L10116-10117. The `--seeds …` placeholder is not a capitals word: N-1 |
| N-5 | Fixed | L9055-9056 |
| N-6 | Fixed | L5116-5128 |

## Lost-text check

I compared HEAD~1 and HEAD word by word (difflib over whitespace
tokens, with the `>` markers stripped). There are 69 delete or replace
opcodes, and each one is an r200 edit. These are the deletions of
substance:

- "run with their own seed and their kit notes' `--seat-check` values,
  which prints every seat's seat check, or from the refusal a run
  without those values prints" (r200 I-2, replaced).
- "<what> (a plate against its label, a seed with its passphrase)"
  (r200 M-2, replaced by the per-filler tails).
- The middle copy of the signer-screen line in §7's closing checklist.
  Its text moved, whole, to the last item (L14984-14985) (r200 M-5).
- "repeatable, one value per seat, `@<i>` in the stored numbering, the
  20 hex digits in five groups of four, as `mr` prints them, or with no
  `-`, either case". All of it is kept at L13225-13236, and "one value
  per seat" now reads "one value per seat per card".
- "as `mr` prints them" became "as your kit notes give them" in the
  parser text, and "seat @<i>" became "one seat" (r200 N-3).

**No text was lost.** Diffs from 3b709c15 to HEAD~1 were checked by
r198, r199 and r200.

Style:
- No added line in the fold is over 74 characters.
- No gendered pronoun.
- No blockquote line starts with a list marker or ">".
- Backticks and double quotes balance in every changed paragraph.
- No ragged line found.

## Funds-safety walk

- **Address hand-out.** `member` and `address`, without `--for-spend`,
  still refuse an untied seat that has no matching value. A value whose
  set id names no given card is ignored, so a mistyped set id leaves the
  seat untied and refused. `--accept-unconfirmed-seeds` still does not
  lift the refusal. The new Q31 print gives no flag-form value for a
  plate. I found no path that hands out an address at an untied seat
  without a matching value.
- **Swapped plate.** No new pass. A plate swapped after `create` still
  passes only:
  - with no value, through `verify` ("only filled", exit 0), `export`
    or `--for-spend`, none of which hands out an address;
  - when the user types in a value read from the refusal against its
    advice.
- **Offline passphrase test.**
  - Kit notes leave out the kit's own seats and the hot seat it holds
    the parent or the child of.
  - The sweep print leaves out the seats the run's own seeds fill. The
    hot seat is not addressed: M-2.
  - Q31's new "filled by seed" lines are printed only. Nothing printed
    tells a holder, who the checklist now tells to read that value, not
    to keep it beside their seed: M-6. `member --as policy` printed the
    same hash before this fold, so the residue is small.
- **Recovery across several cards.** Each value now names its card.
  `export --card` takes one value per seat per card. A value that names
  no given card is only a warning, and a differing value in `export`
  says "or leave the value out". Recovery works for every role with the
  kit notes' values. For a sealed heir, the new bag sheet's values are
  not in the set-id form: M-7.
- **Holder comparison (the one check against a plate that was wrong at
  `create`).** The command the checklist prints for a holder is refused
  before it prints the holder's value on the cards the step exists for:
  I-1. The failure is safe, since no address is handed out, but the
  only check that catches a bad plate from `create` cannot be run as
  printed.

## Important

**I-1. The checklist's source for a holder's own seat check is refused,
before it prints anything, on a keyless card. Neither the closing line
nor the Q31 text covers a seat declared `00000000`.**

Where:
- Checklist, L10114-10119: "a holder reads their own from the 'filled
  by seed' lines that `mr member MR1_CARD --network <net> --height
  HEIGHT --time TIME --epoch 0 --slot 0 --seeds …`, run with their own
  seed, prints as it refuses their unconfirmed seat".
- §5c, L10201-10204: `member` with `--seeds` "need[s] every seat
  supplied, by a seed of its letter … or by an mk1 plate".
- Missing-seat refusal, L7222-7231: its text has no seat-check line.
- Q31 print, L10211-10217: "On a card without fingerprints, the refusal
  of an unconfirmed seat (the flag not given) prints …".
- `verify`'s closing line, L15553-15557: "(if they give none, the value
  a run with that seat's seed prints)".

The problems:
- On a keyless `--no-fingerprints` card, which is the main case for
  this step, a run with only the holder's seed leaves every other seat
  missing. The refusal it gets is the missing-seat refusal, not Q31's,
  and the spec gives that refusal no "filled by seed" line. The holder
  gets no value.
- The same holds on an `upgrade` set whose (0, 0) deadlines are past
  (§6 L12492-12500), if a guardrail refusal comes first. The spec states
  no order among `member`'s refusals.
- On a card with fingerprints, a seat declared `00000000` is
  untied-possible, so the kit notes give a value for it (L10093). Its
  holder's seed is unconfirmed there, but the Q31 print is limited to
  "a card without fingerprints", and "a card that confirms their seat"
  does not apply. That holder has no source either.
- The closing line's "a run with that seat's seed" names no verb.
  `verify --seeds` prints "seed <n> → seat @<i>" with no seat check
  (L15456-15463). Once the seed is given, the seat is no longer untied,
  so the line no longer appears.

The comparison with the holder is the only check that catches a plate
that was wrong at `create`, because that plate's value is in every
kit's notes (r200 walk).

Fix:
- L10211-10213: "On a card without fingerprints, and at a seat a card
  declares `00000000`, every refusal of `member` or `address` (a
  missing seat, a guardrail, Q31's or the untied seat's) prints, for
  each such seat a given seed fills, 'seat @<j>: filled by seed <n>,
  sc:<x>', …".
- L10115-10117: give the command its kit's plates, so the run reaches
  the seat-check refusals: "`mr member MR1_CARD --network <net>
  --height HEIGHT --time TIME --epoch 0 --slot 0 --seeds
  "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES`", with HEIGHT and TIME
  glossed as in the bag label (L9001-9003).
- L15553-15554 and L15556-15557: "(if they give none, the value
  `mr member` run with that seat's seed prints, §5c)".
- Build (1), tests: the holder's command on a keyless
  `--no-fingerprints` card, with the kit's plates and without them,
  printing the holder's line; and a `00000000` seat on a fingerprinted
  card.

As an alternative to the first bullet, `verify --seeds` could print
", sc:<x>" on each "seed <n> → seat @<i>" line. `verify` does not
refuse a missing seat, and §6's "each co-signer … runs `mr verify
MR1_CARD --network <net> --seeds THEIR_OWN_SEED --keys
THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`" (L12748-12750) is a run
every holder already makes. The print would carry the same hash that
Q31's lines now carry.

## Minor

**M-1. On a `--no-fingerprints` card, the sweep's `mr address` is
refused by Q31.**

Where:
- §6 L12546-12556: "the lines add `--seeds SEEDS` … so those seats are
  filled by their seeds".
- L12536-12538: `--keys MK1_PLATES`.
- §5c L10062-10064: "The kit that hands out addresses (the creator's)
  never holds a plate for a seat whose seed it holds".

On such a card the seeds' seats are unconfirmed. The creator holds no
plate of them, and the print names only plates. So the printed `mr
address` is refused, in exactly the case where the heir path is open
now. The refusal is safe and names `--accept-unconfirmed-seeds`, but
that flag is the wrong advice for a sweep destination, where a wrong
passphrase loses the coins. The `--no-fingerprints` warning (L10071-10073)
already says to bring the device records to every `mr address`. The
print should say the same. This confirms the author's doubt.

Fix (after "the lines add `--seeds SEEDS` …"): "and, on a card without
fingerprints, `--keys` reads `--keys MK1_PLATES "SEAT_RECORD_1" …`,
glossed 'SEAT_RECORD_1 and so on the device record of each seat your
seeds fill, which confirms it (§5c)'". Add the case to build (1)'s
sweep-print test.

**M-2. The sweep print's exclusion does not name the hot seat.**

Where: L12548-12550, "each untied-possible seat whose key the run was
given and the run's own seeds do not fill".

The kit-notes rule counts a hot seat as held "when the kit holds its
parent or its child" (L10096-10097). Take a sweep run given seed L,
the hot child's parent, with the hot seat filled by the child's plate
(no bundle entry to derive it, or the child's own plate given). The
seeds then "do not fill" the hot seat, so the print gives the child
key's value. That value sits beside seed L, and the child is L's BIP-85
child at a known index, so it tests L's passphrase offline. This is
the §1a test that M-4 removed.

Fix: "…and the run's own seeds do not fill (a hot seat counting as
filled when the run was given its parent or its child, as in the kit
notes)". Add the case to build (1).

**M-3. A set-id prefix shared by two given cards has no exit code, no
text and no test.**

Where:
- §7 L13227-13229: "a prefix that two given cards share is refused".
- Exit-1 list L13512-13514.
- Build (1) L5122-5124.

Two analogues give different answers. For `--next`, the shared case is
"refused (exit 1), naming both" (L17043-17044). The new "a repeat named
by a prefix being found once the cards are read, as E48" suggests
exit 2. Build (1) tests neither the 8-hex prefix form nor this case.

Fix:
- L13229: "…is refused once the cards are read (exit 1), '`--seat-check`
  value <p>: its set id prefix is that of cards <id> and <id′>: give
  the full set id'".
- Add "a `--seat-check` prefix two given cards share" to the exit-1
  list at L13513.
- Build (1): add a value by 8-hex prefix, a shared prefix (exit 1) and
  a repeat by full id and prefix (exit 2).

**M-4. The repeat rule leaves out a value with the card's set id beside
one without it.**

Where: L13247-13248, "a second value for one seat of one card (the
same set id, or none, and the same seat)"; L13256-13258.

On a one-card run, `@1=sc:…` and `<id>:@1=sc:…` name the same card and
seat, but neither "the same set id" nor "none" covers the pair. If
their values differ, one is refused as a differing value, which names
no repeat. Also, a full id and its own 8-hex prefix can be matched as
text, so "found once the cards are read" is needed only for this pair.

Fix: "(naming the same card, by its full set id, its prefix or, on a
run of one card, none, and the same seat)". "A repeat found only once
the card is read (a value with no set id and one with it)".

**M-5. §7 `create`'s print list still names the signer-screen line in
the middle.**

Where:
- L14500-14502, in `create`'s "It also prints" list, before the
  per-seed read-back lines: "before the first deposit, register the
  policy on a signer and check the first `mr address` on its screen"
  (r19 I2, §5c).
- L14982-14987: the closing checklist, "last, once".

The two lines contradict each other if this list is printed. If the
list is only the closing checklist's source, nothing says so.

Fix (L14501): "…on its screen", printed once, as the closing
checklist's last line (§7 "The closing checklist")".

**M-6. Nothing printed tells a holder not to keep their own value with
their seed.**

Where:
- Checklist L10114-10119 (the step now sends each holder to their own
  seat check).
- L10216-10217: "a print never kept in a kit" (spec prose only, not
  printed).
- §1a L5504-5506.

A holder told to "compare" will tend to write the value down, and the
kit is the natural place. Beside the seed, an 80-bit hash of its key is
§1a's offline passphrase test, which the kit-notes rule was built to
avoid.

Fix: the checklist step ends "…; never write your own seat's value
beside your seed: with it, it lets a thief test passphrase guesses
offline". The Q31 print adds the same as one trailing line.

**M-7. The new bag sheet's values are not in the kit notes' set-id
form.**

Where: L9047-9049, "each seat's `--seat-check` value as `mr verify
--keys` prints it for the new plates".

`verify --keys` prints "plate 2 → seat @2, sc:…" (L15452), with no set
id and not in the flag's form. A sealed heir's kit can hold several
cards, and `export --card` needs the set id (§7 L13234-13236).

Fix: "each seat's value in the kit notes' form, `--seat-check
<id>:@<i>=sc:<x>`, <x> as `mr verify --keys` prints it for the new
plates".

## Nit

**N-1.** L10117, "`--seeds …`". "…" is not a capitals placeholder.
Write `--seeds "THEIR_OWN_SEED"` (§7 L13552-13556). HEIGHT and TIME
also need the bag label's gloss (L9002-9003). Both join I-1's fix.

**N-2.** L13252-13254: the parser text, "it takes the card's set id, a
colon, @<i>=sc: …", reads as if the set id were required. Write "it
takes the card's set id and a colon (optional on a run of one card),
then @<i>=sc: …".

**N-3.** Build (1) L5114-5115 and L5119-5120 list "the refusal's
'filled by seed <n>' lines" and "Q31's refusal printing 'filled by seed
<n>' lines". Write "the untied refusal's 'filled by seed <n>' lines"
for the first.

**N-4.** §7 `member` L15936-15946 gives Q31's refusal without its new
print. Add "(on a card without fingerprints, printing the given seeds'
seat checks, §5c)".

## One line per finding

- I-1: the checklist's `member` command (own seed only) hits the
  missing-seat refusal, which prints no seat check, on a keyless card.
  A `00000000` seat on a fingerprinted card has no source. The closing
  line's "a run with that seat's seed" names no verb.
- M-1: on a `--no-fingerprints` card, the sweep's `mr address` with
  `--seeds SEEDS` is refused by Q31. The print should name device
  records in `--keys`.
- M-2: the sweep print's "seeds do not fill" leaves out the hot seat
  whose parent the run holds, which gives §1a's test.
- M-3: a set-id prefix shared by two cards has no exit code or text.
  The prefix form and the shared case are untested.
- M-4: the repeat rule misses a value with no id beside one with the
  card's id on a one-card run.
- M-5: §7 `create`'s print list still names the signer-screen line
  mid-list (L14501).
- M-6: nothing printed tells a holder not to keep their own seat check
  beside their seed.
- M-7: the bag step's new sheet values are not in the set-id flag form.
- N-1: the checklist's `--seeds …` is not a capitals placeholder, and
  HEIGHT/TIME have no gloss.
- N-2: the parser text reads as if the set id were required.
- N-3: two build tests with near-identical names; name the untied
  refusal.
- N-4: §7 `member` does not mention Q31's new print.
