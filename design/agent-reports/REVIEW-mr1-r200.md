# REVIEW-mr1-r200: journeys round 6 spec items, r199 fold (ab4857b8)

Counts: 0 / 2 / 5 / 6

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md` (status
entry "Journeys round 6 spec items", L4957-5150, and its body edits).
The r199 fold (`git diff HEAD~1 HEAD`) was checked word by word.
Line numbers are HEAD's.

## Per-r199-finding table

| r199 | Verdict | Note |
|---|---|---|
| I-1 typed value echoed | Fixed | §5c L10198-10204 names it "`--seat-check` value <p>". The allowlist claim holds: §7 L13597-13599 says "The report's own lines … are `mr`'s output, not user text, and are printed as they are". At 3b709c15, `member --as policy` printed `sc:` for every seat (L15544-15556, r37 M-1) and so did `verify --keys` (L14892-14893, L15555-15556). The citation "(r32 M-5)" is slightly off: N-2 |
| I-2 r21 I1 vector | Fixed | L9831-9837 |
| I-3 refusal gives a ready flag | Fixed | L10189-10197, §7 `member` L15871-15874, status |
| M-1 checklist sources | Partly fixed | The new source, `member --as policy` with the holder's own seed, is refused by Q31 on the cards the step exists for: I-2 |
| M-2 closing line and reason | Fixed | L15486-15497. The new wording has no case for "no value in the notes": M-1 |
| M-3 sweep print | Fixed | L12506-12511, build (1), test listed. Scope: M-4 |
| M-4 bag step | Fixed | L9017-9034, status (13)(a) |
| M-5 three open cases | Fixed | L13184-13198. One case is still open: M-3 |
| M-6 `--for-spend` rejects the flag | Fixed (recommended option) | L13198-13201, L10021-10023, L15876-15878, export synopsis L16404 |
| M-7 build tests | Fixed | Two smaller gaps remain: N-6 |
| N-1 ragged status lines | Fixed | |
| N-2 `sc:<hex>` | Fixed | All three synopses and export's |
| N-3 parser form | Fixed | L13192-13195 |
| N-4 kit-note scope | Fixed | L10073-10075 |
| N-5 "already prints" | Not fixed | "already prints in its notes" still has no object: N-1 |

## Lost-text check

The two versions were compared word by word (difflib over whitespace
tokens, `>` markers stripped): 79 delete or replace opcodes, each one an
r199 edit. The deletions of substance are all deliberate:

- "the creator holds every seed, so the" (r199 M-4).
- "so a holder reads their own from the same run" (r199 M-1; the
  checklist now names the refusal as one source).
- "a seat past the card's last" moved out of the usage-error clause
  (r199 M-5).
- "malformed, out-of-range" became "malformed" in the E45 list (r199
  M-5; the out-of-range case moved to the exit-1 list, L13450).
- "seat, its … check" in §7 `member` (r199 I-3).

**No text was lost.** Diffs from 3b709c15 to HEAD~1 were checked by
r198 and r199.

Style: no added line in the fold is over 74 characters. No gendered
pronoun. Backticks and double quotes balance in every changed
paragraph. Ragged line: N-5.

## Funds-safety walk

- **Address hand-out.** `member` and `address` refuse an untied seat
  that has no matching value. `--accept-unconfirmed-seeds` does not lift
  this refusal (L10187-10189, L15871-15875). The refusal no longer gives
  the plate's value in flag form; it sends the user to the kit notes or
  to the holder. The sweep `mr address` now carries values computed from
  `upgrade`'s own keys. `export` and `member --for-spend` emit
  `"active": false`. I found no path that hands out an address at an
  untied seat without a matching value.
- **Swapped plate.** A plate swapped after `create` passes only:
  - with no value at all, through `verify` ("only filled", exit 0) or
    through `export` and `--for-spend`. None of these hands out an
    address.
  - when the user copies the refusal's `sc:<x>` into the flag against
    its advice. This is the accepted residue.

  A plate that was wrong at `create` puts its own value into every
  kit's notes. Only the checklist's comparison with the holder catches
  it, and I-2 breaks the holder's side of that comparison on exactly
  these cards.
- **Multi-card runs (I-1).** Values carry no card identity. On `export`
  with `--card`, giving the kit's notes either stops the run or is
  impossible. This is not a funds path, since `export` emits inactive
  descriptors, but it is a recovery-blocking contradiction of the notes.
- **Own-seed hash (offline passphrase test).**
  - Kit notes leave out every seat the kit holds a seed for, and the
    hot seat when the kit holds its parent or its child (L10073-10075).
    That holds.
  - `upgrade`'s sweep print gives values for "each untied-possible seat
    whose key the run was given", which includes the seats the
    creator's own seeds fill. The sweep's commands need them, but the
    print is printed for the creator's kit to act on, and nothing tells
    the creator not to store it there: M-4.

## Important

**I-1. A `--seat-check` value names no card. `export` scans several
cards with one set of flags, and kit notes for several cards cannot be
told apart.**

Where:
- §7 L13179-13182: `@<i>` "in the stored numbering", repeatable, "one
  value per seat".
- `export` L16403-16406: "`--card` adds another card of the bundle,
  scanned with the same keys or seeds".
- Kit notes L10075-10077: "seat @<i>'s seat check: `--seat-check
  @<i>=sc:<x>` (give it to every … `mr export` …)".

Seat numbers are per card. Take an heir's `export <card X> --card <card
Y>` where both cards are `--no-fingerprints` with an untied seat @1:

- Giving card X's value: it differs from card Y's seat @1, and "at any
  filled seat whose key has another … the run is refused" (L13185-13186).
- Giving both cards' values: "a second value for one seat" is a usage
  error (exit 2, L13195-13196).

Following the notes therefore stops recovery. Leaving the values out is
the only way through, and nothing says so. A kit that holds several
sets' cards also gets several "seat @1's seat check" lines with no card
named, so even single-card verbs depend on which line the user picks.
A wrong pick is refused, which is safe but confusing.

Fix:
- §7, after "one value per seat": "A value applies to the card it
  follows (the positional card's values come before any `--card`), so
  `export` takes one value per seat per card; a second value for one
  seat of one card is the usage error below".
- L10075: "card <set id>, seat @<i>'s seat check: …", with the set id
  as `mr` prints it.
- Build (1): add `export` with two `--no-fingerprints` cards and each
  card's values.

**I-2. The checklist's source for a holder's own seat check is refused
on a card without fingerprints.**

Where: L10089-10092, "a holder reads their own from `mr member MR1_CARD
--as policy …` run with their own seed and their kit notes'
`--seat-check` values, which prints every seat's seat check, or from
the refusal a run without those values prints".

On a `--no-fingerprints` card, the holder's own seed-filled seat is
unconfirmed: no fingerprint, no key, and no plate of their own seat in
their kit (§1a). `member` without `--for-spend` refuses it unless given
a record or `--accept-unconfirmed-seeds` (L10173-10180, L15866-15869,
Q31). With the notes' values given, the untied refusal does not fire,
and the Q31 refusal prints no seat check. The command printed for the
step is therefore refused on exactly the cards where the step is
printed. The second source, "the refusal a run without those values
prints", depends on the untied refusal being reported beside or before
Q31's, an order the spec never states.

Fix (L10089-10090): "a holder reads their own from `mr member MR1_CARD
--network <net> … --as policy --accept-unconfirmed-seeds` (or with their
device record in `--keys`) run with their own seed and their kit notes'
`--seat-check` values, which prints every seat's seat check, …".
Alternatively, state in §5c that Q31's refusal also prints "seat @<j>:
filled by seed <n>, sc:<x>" for each seed it names. Add a test to
build (1).

## Minor

**M-1. `verify`'s closing line points to a kit-notes value that the
creator's extra-plate read-back cannot have.**

Where: L15486-15490 ("give your kit notes' `--seat-check` value for
it"); L9281-9285 (the extra-plate read-back, "its last line naming the
seats of L as only filled").

In that run, seed L's seats are filled by extra plates. The creator's
kit holds seed L, so its notes give no value for those seats. Any
`verify --keys` with records of the kit's own seats has the same gap.

Fix: "…; compare its seat check with its holder's, and give your kit
notes' `--seat-check` value for it (if they give none, the value a run
with that seat's seed prints)". Use the same tail for the plural form.

**M-2. The differing-value text breaks for two of its four `<what>`
values, and on the recovery verbs it does not say how to proceed.**

Where: L10199-10204, "check the value against the seat holder's, and
<what> (a plate against its label, a seed with its passphrase)".

- With <what> = "the card's xpub", the text reads "and the card's xpub
  (a plate against its label, …)". A card's key is authoritative, so
  the value is what is wrong.
- With "record <k>", the parenthesis has no record case.
- In `export` and `member --for-spend`, which never refuse an untied
  seat that has no value, a mistyped value now blocks recovery with no
  way forward.

Fix:
- Give <what> its own tail: "(check the plate against its label)",
  "(check the record against its device)", "(check the seed's
  passphrase)", and for the card's xpub "(the card keys this seat:
  the value is wrong)".
- In `export` and `member --for-spend`, add "; or leave the value out:
  this verb runs without it".

**M-3. A matching value at a seat a seed fills but does not confirm is
not covered.**

Where: §7 L13183-13187, which covers an untied seat, a differing value,
a tied seat with the same value, and an unfilled seat.

On a `--no-fingerprints` card, a seed-filled seat is neither untied nor
tied. A holder's matching value proves the seed's key, but the status
says Q31 stays. Say so explicitly.

Fix: "…; at a seat a given seed fills with the same, it changes
nothing, and it does not confirm the seed (Q31's refusal and
`--accept-unconfirmed-seeds` stand)".

**M-4. The sweep print gives the creator's own seeds' values, which the
kit-notes rule leaves out.**

Where: §6 L12506-12509 ("each untied-possible seat whose key the run
was given"); §1a L5480-5482 ("A kit's `--seat-check` lines never give
this test"); status L5002-5005 ("no kit carries a hash of its own
seed's key").

The commands need these values, because their `--keys MK1_PLATES`
fills every unkeyed seat from plates. But the print is the creator's
§7a procedure. Kept with the creator's kit, it puts an 80-bit hash of
each held seed's key beside that seed: the offline passphrase test
that the kit-notes rule avoids.

Fix (L12511): "; these lines include the seats the run's own seeds
fill, so `upgrade` adds 'run the sweep now and do not keep these
lines with your kit: they carry a hash of your seeds' keys'". In §1a,
add "(nor does `upgrade`'s sweep print, kept apart, §6)".

**M-5. The closing checklist lists the signer-screen line twice, and
the seat-check step falls between the two copies.**

Where:
- §7 L14884-14885, "'before the first deposit, register the policy on a
  signer and check the first `mr address` on its screen'" (in the
  middle of the list);
- L14919-14922, "§5c's seat-check step …; and last, §6's signer-screen
  line".

These are the same line (§6 L14437-14438). A user who follows the list
in order checks an address on a signer, with the notes' values, before
comparing the values with the holders' values.

Fix: drop the middle copy, or move the seat-check step before it.
Either way, say once where the signer-screen line goes.

## Nit

**N-1.** L5479, "unless the kit's card note above already prints in its
notes": "prints" still has no object (r199 N-5). Write "unless the
kit's card note above is already in its notes".

**N-2.** L13203, "`verify --keys` (r32 M-5)": the seat check beside
each plate dates from r36 M-3 and r37 M-1 (L14920-14921 at 3b709c15,
"r32 M-5; the seat check is §7 `member`'s, r36 M-3, r37 M-1"). Write
"(r32 M-5, r37 M-1)".

**N-3.** Two problems in the parser form at L13192-13196:
- The repeat form "(not echoed): … a second value for seat @<i>"
  quotes the typed seat number under a "(not echoed)" heading.
- No bound is given for `@<i>`.

Write "…: a second value for one seat". Add "`@<i>` a number of at
most 32 bits, as a placeholder `@j` (§7's bounds); a longer one is
the parser's error".

**N-4.** L10089, "`mr member MR1_CARD --as policy …`": `member` needs
`--network` and the tip, which the parser requires. Name them as the
`verify` command beside it does: "`mr member MR1_CARD --network <net>
--height HEIGHT --time TIME --as policy …`". This joins I-2's fix.

**N-5.** Ragged line L9033, "    again). The bag": join it with L9034.

**N-6.** Build (1), L5101-5106, names a differing value only at a
seed-filled seat. Also list "record <k>" (in `verify`) and "the card's
xpub" (a keyed seat). For the kit notes, list "nor for a hot seat
whose parent or child it holds", not the parent alone.

## One line per finding

- I-1 `--seat-check` names no card: `export --card` cannot take the kit
  notes' values (refused, or exit 2), and notes for several cards
  cannot be told apart. Scope values per card and name the set id.
- I-2 the checklist's `member --as policy` source for a holder's own
  seat check is refused by Q31 on a `--no-fingerprints` card. Add
  `--accept-unconfirmed-seeds` or the record.
- M-1 `verify`'s closing line points to a notes value that does not
  exist for the creator's own seats (the extra-plate read-back).
- M-2 the differing-value text is garbled for "the card's xpub" and
  "record <k>", and gives `export`/`--for-spend` no way forward.
- M-3 a matching value at an unconfirmed seed-filled seat is not
  covered: say it does not confirm the seed.
- M-4 the sweep print carries hashes of the creator's own seeds' keys,
  and nothing keeps it out of the kit.
- M-5 the closing checklist lists the signer-screen line twice, and the
  seat-check step comes after the first copy.
- N-1 L5479 "already prints in its notes" still has no object.
- N-2 the `verify --keys` citation should add r37 M-1.
- N-3 the repeat error quotes @<i> under "(not echoed)", and `@<i>` has
  no bound.
- N-4 the checklist's `member` command lacks `--network` and the tip.
- N-5 ragged line L9033.
- N-6 build (1) is missing differing-value tests for a record and for
  the card's xpub, and the hot child case of the kit notes.
