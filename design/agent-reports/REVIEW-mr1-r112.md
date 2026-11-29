# REVIEW-mr1-r112 — heir card modes, passphrase storage rule

Counts: C / I / M / N = 0 / 2 / 5 / 3

Scope: `git diff d8dc3a17..b5fe0836 -- design/SPEC_refugium_mr1.md`
(r111 nit fold and the new passphrase storage rule), read against §1a
"Passphrases" and its "Exception: the card in a kit that holds seeds"
(3748-3776), §1a "What each kit restores" (3530-3565), §5c *Heir card
modes* (6744-6862), §5c extra plates and role rules (6864-7020), §7
kit notes and their placement rule (11048-11125), `verify --seat-lines`
(11852-11880), the closing checklist (9545-9580) and the status entry's
Build impact (3415-3470). The whole fold `git diff 7433a917..b5fe0836`
was re-read for new Critical/Important problems.

## r111 verdicts

| Item | Verdict | Reason |
|---|---|---|
| r111 N-1 cross-reference direction | resolved | Now "re-seals in a new bag with a new serial, as *Moves, re-mints and labels* above says" (6937-6939); that paragraph is above. |
| r111 N-2 bare-xpub clause | resolved | Reworded to "a seat whose seed `create` was not given, keyed by a bare xpub with no origin fingerprint" (6811-6813). This is correct and better than r111's suggested fix: a kit's role can list a typed letter whose seat `create` keyed from a bare xpub (see the typed-letter print at 6450-6464), so the case does occur. r111's premise that it "cannot occur" was wrong. |
| r111 N-3 ragged lines | resolved, new ragged line | 5482, 6938-6941 and 11122-11123 are reflowed. The same commit adds a new short line, "> --seat-lines`" (3459), and an 85-character line (3759). See N-1 and N-2. |

## New findings

### Critical
None.

### Important

**I-1. The bag rule contradicts §1a's Exception and the owner's
"Sealed in kit". It also gives an open and a sealed heir opposite rules
for the same card (3755, 3763-3776, 6821-6831).**
§1a's main rule now names "any card that carries its fingerprint (a
sealed heir's bag included)". The Exception that follows says "every
kit that holds a seed also holds the card ... v1 **accepts this**". It
also prints an advisory note in every kit that holds a seed: "use a
strong passphrase, never store it with the kit, or keep this kit's card
apart". A sealed heir's kit holds both a seed and the card, in the bag,
so the Exception covers it. §5c (6821-6827), however, says §1a's rule
applies to the bag "as to an mk1 plate", with no exception, and it
prints a second, mandatory note: "store its seat-check line and this bag
apart from its ms1 plate". The results:
- One sealed kit carries two contradictory notes.
- An open heir, and the creator, may keep the same card loose beside the
  seed. A sealed heir, whose card is *more* protected, must split their
  kit across two places.
- Splitting changes the owner's ruling, "Sealed in kit". The owner put
  the bag *in* the kit, and per 6767-6768 the heir "can still recover
  alone, by opening the bag". The owner's creator line "check the seal
  whenever you see that kit" (6775) then no longer finds the bag at the
  kit.

The rule is marked only *default*, and only for the note's wording. A
change to where an owner-ruled object is kept cannot be a *default*.

The seat-check line is a separate question. On a card with
fingerprints, the bag in the same kit already gives a 4-byte test. That
test is as good as the xpub for grinding: 2^-32 false positives,
removed later against the chain. So moving the line alone buys nothing,
and moving both breaks the Exception. The line adds a new test only
where the kit has no fingerprinted card:
- an executor-mode heir's kit, which holds no card;
- a `--no-fingerprints` card, where "the exception does not arise"
  (3775-3776) and the owner chose to have no offline test in kits.

Fix (recommended):
- Drop "(a sealed heir's bag included)" and "and this bag" from the
  rule.
- Say that a sealed bag falls under the Exception like a loose card. Its
  advisory note in a sealed kit reads "this kit's bag holds the card,
  which lets a thief test passphrase guesses offline: …".
- Require the seat-check line to be stored apart only where it is the
  kit's only test: an executor-mode heir's kit, and every sealed kit of
  a `--no-fingerprints` card. Elsewhere it falls under the Exception
  with the card.
- Mark the scope *default*, giving the reason above.

Alternative: put the split-bag variant to the owner as a decision card
("bag in the kit, accepted as for an open card" vs "bag apart from a
passphrase seed's ms1 plate"), and do not ship it as a *default*.

**I-2. The seat-check line cannot be stored apart as the spec prints it
(6821-6831; placement 11118-11121; Moves 6855-6857; `--seat-lines`
11855-11859).**
The seat-check lines are kit-note lines. The placement rule puts them
inside every sealed or executor-mode heir's kit notes, between the "read
by `mr`" lines and the parent-plate line. The kit notes are kept with
the kit: the re-mint text says "keep with this kit …", and `--seat-lines`
expects "the whole kit notes may be given". *Moves* leaves the new lines
"outside" the bag, which means in the kit. So the line the rule says to
store apart is printed in the middle of the notes stored with the ms1
plate. The note tells the heir to separate a line from the very sheet
it is printed on. Nothing says where the notes, or that part of them,
go, and the Build impact (item 2) prints only "the passphrase storage
line", not a separate sheet.

Fix:
- Where the rule applies (after I-1), print each seed's seat-check lines
  on a **seat-check slip** of their own ("seat-check slip, set <id>, seed
  <L>: store apart from seed <L>'s ms1 plate"). In the kit notes, at the
  placement rule's slot, put one line: "seat check: on the seat-check
  slip of seed <L>".
- Have `--seat-lines` accept the slip.
- Have *Moves* send the new slip to the same apart place.
- Add the slip to Build impact (2) and to the tests in (7).

### Minor

**M-1. A `--no-fingerprints` card's seat-check lines print the
fingerprint (6808-6813).** The line adds ", fingerprint <fp>" whenever
`create` knows it, so a kit of a card issued without fingerprints prints
the very value the owner chose to leave off. Fix: omit the fingerprint
on a `--no-fingerprints` card (*default*). Two given seeds of one letter
then pass when either agrees, as 11864-11865 already allows.

**M-2. The Exception still says every kit that holds a seed holds the
card (3764-3775).** "every kit that holds a seed also holds the card,
since recovery needs both". Its note "this kit's card lets a thief …" is
printed "in the notes of every kit that holds a seed". An executor-mode
heir's kit holds seeds and no card (3555-3558, 6782-6784), so the
sentence is false there and the note would be printed wrongly. Fix: "every kit
that holds a seed, other than an executor-mode heir's, also holds the
card (in a sealed heir's kit, inside its bag)", and print the note only
in those kits.

**M-3. The "by construction" claims no longer cover the kit (3770-3772,
7015-7017).** "The mk1 part of the rule stays and holds by construction
(a kit never carries an mk1 plate for a seat whose seed it holds)" and
"within one kit this holds by construction" are still literally true of
mk1 plates. A sealed or executor-mode kit now carries, in its seat-check
line, the exact xpub of a seat its own seed fills, which is what an mk1
plate of that seed would carry. The text does not contradict the new
rule, but it implies a safety the kit no longer has. Fix: after each
claim add "; a seat-check line, which carries such a seat's xpub, does
not, and §5c *Heir card modes* says where it is kept".

**M-4. A keyed card is a test even with `--no-fingerprints` (3755,
6822-6823, 3775-3776).** "(whose card carries the seed's fingerprint,
unless `--no-fingerprints`)" and "any card that carries its
fingerprint" leave out a card whose Pubkeys TLV keys the seat (§7
`upgrade`; partial keying per r32 I-1). Such a card carries the seat's
xpub, which is a full test with or without fingerprints. The same gap is
in "With `--no-fingerprints` the exception does not arise". Fix: "a card
that carries its fingerprint or, in its Pubkeys TLV, the xpub of a seat
it fills", in each place.

**M-5. The rule is not marked or tested as the author's own (3418-3421,
3453-3458, 3753-3760).** The §1a extension carries no *default* mark or
reason. The status entry says the rule was "folded" with r111, which
reads as if a review asked for it, when the author added it on their own
initiative. The tests in Build impact (7) have no case for the storage
line, its executor variant, or (after I-2) the slip. Fix: mark the §1a
clause *default* with its reason and say "added by the author in this
fold" in the status entry. Add to (7): "a sealed and an executor-mode
heir kit print the storage line (or slip) in their own forms".

### Nit

**N-1. Over-long line (3759).** "  its parent's passphrase** (stress-2
I6): BIP 85 derives it from the parent's BIP-32" is 85 characters. Fix:
reflow the paragraph.

**N-2. Ragged short line (3459).** "> --seat-lines`" stands alone after
"(4) `mr verify". Fix: reflow Build impact item (4).

**N-3. "printed for every seed" over-reaches (6827-6831).**
- The note's subject, "seed <L>", includes the hot child, whose words
  "have no passphrase of their own" (6820).
- It includes a seed that fills no seat and so has no seat-check line.
- "its seat-check line" is singular, but one seed can fill several seats
  (6987-6989).

Fix: "printed for each seed that has a seat-check line, the hot child's
words excepted", and "its seat-check lines".
