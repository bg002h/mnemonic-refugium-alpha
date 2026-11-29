# REVIEW-mr1-r166: re-review of the journeys round 5 fold (r165 fold check)

Read-only re-check of the uncommitted `git diff` of
`design/SPEC_refugium_mr1.md` (status entry "Journeys round 5 spec
items", L3975) after the fold of `REVIEW-mr1-r165.md` (0 / 0 / 4 / 4).
Line numbers are from the working-tree spec.

**C / I / M / N: 0 / 0 / 2 / 5**

## r165 findings: fold check

- **M-1** (label plate sources, keyed seats): fixed in part. The label
  (L7786-7816) now names the creator's extra plate, a helper's, a
  co-signer's or another kit, prints the tail only for seats the card
  does not key, and says to return the plate. The scope of the tail is
  wrong (M-1 below) and "its kit" is wrong for an extra plate (M-2).
  The optional `export --seat-lines` FOLLOWUP was not taken: fine.
- **M-2** (sealed heir's copy neither placed nor retired): fixed in the
  print (L10838-10843), the prose (L10824-10828) and status (3). The
  print's order reads loosely (N-1).
- **M-3** (status (6) "no spend lines"): fixed (L4047-4049).
- **M-4** (Build impact (1), (9)): fixed (L4099-4101, L4127-4132).
- **N-1** (bits-only head): fixed (L10806-10813), matches status (3).
- **N-2** (`member` line on another child): recorded as a limit
  (L13877-13882); wording issue in N-2 below.
- **N-3** (return the plate): taken, see M-2 below.
- **N-4** (re-mint note): taken; wording issue in N-3 below.

## Minor

### M-1. The label's plate tail is not scoped to passphrased seeds, so it can send an heir after plates they do not need (§5c L7803-7816)

The tail sits inside the passphrase parenthetical, but its print
condition (L7810-7812) is "some seat the heir's seeds fill is one the
card does not key", with no test of a passphrase. `mr` cannot know
whether a seed has one (create takes no passphrase). So the tail is
printed for every heir with an unkeyed own seat, and says "give each
such seat's mk1 plate in `--keys` ... without it `export` cannot find
this set's funds until `mr` takes passphrases". For an heir whose seed
has no passphrase that is false: the seed fills the seat. Read years
later, it makes such an heir hunt for a plate and think the funds are
out of reach.

**Fix.** Scope the tail: "if the seed of seat @<i> has a passphrase,
this bag holds no mk1 plate of it, so give that seat's mk1 plate in
`--keys` ...; without it ...". Mirror this in status (6) and Build
impact (6).

### M-2. "Return it to its kit afterwards" is wrong for the creator's extra plate, and "the creator's extra plate" may not exist (§5c L7803-7816; status (6) L4056-4059)

- An extra plate is "not a kit plate" and is stored with the ms1 plate
  of another seed's seat (L7990-8003), so "its kit" is not where it
  lives. The text should read "return it to where you got it".
- Extra plates exist only when the creator's role lists every seed
  (L7990-7994). The label names them unconditionally, and the
  rationale (L7811-7814) says they are the source "in a family set with
  no helper or co-signer", which holds only for that case. In a set
  where the creator does not list every seed, there is none, and the label
  does not say so.

**Fix.** "the creator's extra plate of that seat, where the creator
lists every seed", and "return it to where you took it from".

## Nits

### N-1. The sealed per-heir print puts the printed card in the bag first and the "else" after (L10838-10843)

"put the printed md1 into the bag ..., and retire that copy when it
lacks ..., else put that copy into the bag ... instead": the first
clause is unconditional and the "else ... instead" undoes it. Consider
"put into the bag beside the re-mint sheet, as its re-mint input: the
(0, 0) md1 card printed above where the heir's copy lacks the
fingerprints it declares (retire that copy), else that copy".

### N-2. `member`'s limit note (L13877-13882) says "(a lost cold seat's)" for a child that was not on the lost device

A lost cold seat's device does not hold the child; the phrase reads as
if the child were lost. Say "a card whose child entry names a parent
other than the lost device's".

### N-3. The re-mint note's "and marked" now dangles after "never an old md1 ..." (L12534-12540)

"keep ... the (0, 0) md1 card printed with it (...), never an old md1
that lacks the fingerprints ..., and marked '(0, 0) md1 of set ...'":
the marking now reads as attached to the "never" clause. Move the
marking up next to "card printed with it", or write "that card, marked
...".

### N-4. Build impact (3) omits the sealed form's else-branch (L4108-4112)

Status (3) body says the sealed line puts the heir's copy into the bag
when it does not lack the fingerprints. Build impact (3) lists only
"the old copy retired when it lacks the printed one's fingerprints"
for the sealed line, then the executor's else. Add "else put into the
bag as its md1".

### N-5. Short or orphan lines

- Status: "> kit's" (L4014), a single-word line between "and on each"
  and "re-mint lines".
- §6: "(Keep" and "`upgrade`," (L10880-10882) on their own lines, and
  "bag, since" (L10844).
- No added line exceeds 73 characters (checked on every `+` line of
  the diff).

## Checked and found sound

- Bracket and quote balance of the label (L7786-7816) and of the §6
  prints.
- The general `upgrade` line, the executor print and status (3) agree
  on the fingerprints/bits-only split; §7 `member` quote matches status
  (9) and Build impact (9); status (6) matches the executor texts;
  "No wire change" holds.
