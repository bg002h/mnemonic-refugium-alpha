# REVIEW-mr1-r237 — re-check of the r236 fold (c14e70e3)

Reviewed commit: c14e70e3 ("spec: fold review r236").
Base: 20ad28e7. Model: Sonnet (adversarial spec re-check).
Scope: `git diff 20ad28e7 c14e70e3 -- design/SPEC_refugium_mr1.md`
(+179/-144), read against `design/agent-reports/REVIEW-mr1-r236.md`
(0 / 0 / 5 / 5). Line numbers are in the spec at c14e70e3.

Tally: 0 / 1 / 2 / 5

## r236 findings: disposition

| r236 | Status | Where |
|---|---|---|
| M-1 candidate-free clause | folded as r236 option (a); the condition is too weak (I-1) | L15451-L15460, L6555-L6560, L6704-L6706 |
| M-2 "no line" branch | reason and own-seed clause added; text still says "predate" and the test cannot exist (M-1) | L12254-L12260, L12277-L12283, L6713-L6715 |
| M-3 priced bound | both places now "2^66 ... a hundred GPU-years", "of another seat's value" | L6513-L6522, L18730-L18737 |
| M-4 former form, card not given | warn and go on, in §5c and §7; leaves one unmirrored place (M-2) | L12318-L12326, L15476-L15481 |
| M-5 export key-half clause; candidate-free text | both folded; entry and Build impact now pair the candidate-free text with `export` alone | L12294-L12297, L15445-L15447, L6555-L6560 |
| N-1 short lines | the named ones fixed; three new ones (N-1 below) | see N-1 |
| N-2 | resolved | L6603-L6604 |
| N-3 | resolved, with a small start-point point (N-2 below) | L6636-L6646 |
| N-4 | resolved: two parentheticals separated | L6465-L6474, L18743 |
| N-5 | both bullets resolved (precedence at L12327-L12331, test at L6708-L6710) | |

## Important

**I-1. The M-1 condition ("every candidate differs in its wallet half
alone") withholds the clause almost never in the forgery case, so the
bypass it was meant to deny is offered there.**
L15451-L15460 (§7 `--seat-check`), L6557-L6560 (entry), L6703-L6706
and L6713 (Build impact).
Author's doubt (a). The text prints "or leave the value out" unless
*every* dropped candidate has all its key halves matching. In
`export --try-seatings` the candidates are the seatings of an undecided
plate group, so two candidates differ by swapping plates at some seat.
If the user gave a value for any swapped seat, the swapped candidate
differs in its key half at that seat (a key half reads only that seat's
key), whatever else is true. Now take the forgery of r234 M-1: the
candidate that is the true seating differs in its wallet half alone,
but the swapped candidates differ in a key half, so "every" fails, the
clause is printed, and the user is told to leave out the very value
that shows the forgery. The same evidence with one candidate gets the
wallet-half text, which withholds it. So the condition is satisfied only
when all candidates agree on every given seat's key, a narrow case.
Second gap: the withheld variant has no "do not deposit until each
holder's full value matches" sentence, which is what §5c's wallet-half
text (L12302-L12303) puts where it refuses the bypass.
False-positive risk, stated honestly: the clause is guidance, not a gate.
The user can always rerun without the value, so no condition here blocks
anything; the point is only what the verb recommends.
Fix: withhold the clause when *some* dropped candidate has every
differing value differing in its wallet half alone (that candidate's
given keys all match, so the evidence is a key elsewhere). In §7 write
"followed by '; or leave the value out: this verb runs without it'
unless some candidate differs in a wallet half alone, in which case it
ends '; if no value differs in its key half, do not deposit until each
holder's full value matches'". Mirror in the entry (L6559: "when some
dropped candidate differs in a key half" becomes "when no dropped
candidate differs in a wallet half alone") and in the Build impact
test, which should add the case of a swap candidate beside a
wallet-half-alone candidate.

## Minor

**M-1. The re-print clause still asserts "they predate seat checks"
for a kit that does not, and the new test cannot be written.**
L12254-L12260 (text), L12277-L12283 (reason), L6713-L6715 (test).
The refusal text is static: every branch is printed and the user picks,
since the reason (L12277-L12278) says "a user can see whether the notes
give any line for the card". The new clause "if seat @<i> is your own
seed's, give the seed with `--seeds`" sits before the re-print clause,
so a reader who follows in order avoids the loop, but the next clause
is still unconditional: "if they give no ... line for any seat of set
<id>, they predate seat checks". For the post-fold kit r236 M-2 named,
that is false, and the reason (L12280-L12283) says so. Also the test
"not given the re-print branch" implies the verb chooses a branch, which
it cannot, because it never sees the notes.
Fix: write "if they give no ... line for any seat of set <id> and no seat
of the card is your own seed's, they predate seat checks: ..." and make
the test "the refusal carries the own-seed clause before the re-print
clause, and the re-print clause is conditioned on no seat being the
reader's own seed's".

**M-2. The former-form exception is not mirrored where §5c and §7
`member` still say "every verb".**
L12306-L12309 (head: "is never compared and is refused in every verb
that takes it"), L18746-L18747 ("every verb refuses with §5c's
former-form text"), L18836 ("are refused with §5c's former-form text"),
L6599-L6601, L6701-L6702.
After the M-4 fold a former-form value naming no given card is ignored
with a warning, but these places state the refusal unconditionally. The
qualification arrives only 12 lines after the head at L12318.
Fix: add "naming a given card" after "refused" at L12309, L18747, L18836,
and "(a value naming no card given is warned of and ignored, §5c)" at
L6601 and L6702.

## Nits

**N-1. Short lines mid-paragraph, new in this fold.** L15462 (34
characters, "value matches at most one seating,"; the sentence before it
now ends at L15461 on "a"), L12282 (46), L12298 (42), L6555 (56), L6605
(58), L6564 (40, "keys, set id `17df92c526428c7b`, gives"). A greedy
74-character reflow does not resync within 9 to 12 lines at L12282,
L12298 or L15462, so leave them or reflow to the paragraph's next
resync; none changes meaning. The r236 named lines (6497, 6521, 9023,
12140, 12266, 15423, 15429, 18652, 18687, 18702, 18709) are gone or
repaired.

**N-2. The §5c cite range starts two lines into the refusal.** Entry
L6640 "L12253 to L12337" starts at "(`--accept-unconfirmed-seeds` stays
...)", and the refusal's first words are at L12251-L12252 ("An **untied
seat** (above), with or without `--seeds`, is refused"). The end L12337
is also mid-sentence (the refusal continues past it). Write "L12251 to
L12345" if the whole refusal is meant.

**N-3. The priced bound counts evaluations, not compressions.** Author's
doubt (b). Checked: the key-half preimage is 10 + 8 + 1 + 32 + 33 = 84
bytes (two blocks), the wallet-half preimage at n = 3 is 13 + 8 + 1 + 1
+ 3 x 65 = 218 bytes (four blocks, two to four to recompute after a
midstate depending on the seat). Key stage: 2^64 trials; wallet stage:
2^64 trials of two hashes each (both sides depend on the other seat's
key), so 3 x 2^64 = 2^65.6 evaluations, "about 2^66" is right as a
count of evaluations, and 2^66 / 2e10 per second = 117 GPU-years, so
"on the order of a hundred" follows from it. Counted in compressions
(2 for the key stage, plus 2 hashes of 2 to 4 blocks) it is 6 to 10 x
2^64, about 2^66.6 to 2^67.3, or 175 to 290 GPU-years at the same
rate. The parenthesis "over preimages of several blocks" reads as if it
were included, but it is not in the 2^66. The order of magnitude holds,
so this is cosmetic. Fix: "about 2^66 SHA-256 evaluations (two hashes
per wallet-half trial; about 2^67 compressions, since the preimages span
two to four blocks), on the order of a hundred to three hundred
GPU-years". The rate (2e10 per second, a single-block figure) is not
stated in the spec; leaving it implicit as "today's rates" is fine.

**N-4. Entry item (1)(b) still says "for every seat the card does not
key".** L6436. The kit notes cover only the seats the kit holds no seed
for (§1a L7083, §5c L12098-L12113). The text predates this fold and the
new M-2 reason in §5c states the narrower scope, so the entry now says
two things. Fix: add "the kit holds no seed for" after "key" at L6436.

**N-5. Two orderings are left open.** (a) A set-id prefix shared by two
given cards is refused once the cards are read (exit 1, L15471-L15474);
a former-form value with such a prefix could take either that refusal or
the former-form one, and §5c (L12318-L12331) and §7 do not rank them.
(b) The warning "`--seat-check` value <p> is a seat check in a former
form and names no card given here" (L12321-L12323) is in `verify`'s
output; §7's output allowlist note at the end of the `--seat-check`
entry (L15519-L15523) says the flag adds no allowlist entry, which holds
only because the text quotes nothing but the position. Say so in the
default's reason, or say that an ambiguous prefix is refused first.

## Independent checks

- **Lost text.** Compared the removed and added words of every hunk.
  Substance is kept: the "(*default*, as agreed ...)" parenthetical
  moved before the keyed-seat clause with its r234 N-4 cite (the r235 I-1
  cite went to the keyed-seat clause), the old "one remedy, whatever the
  value names" reason is replaced, not lost, by the new M-4 reason, and
  the "(review r235 M-5)" cite stays beside "r236 M-3". One removal to
  note: "before the value's seat and card are matched" became "before the
  value's seat is matched", which is intended by M-4.
- **Cites.** All 44 "Cited by" endpoints are the old ones shifted by the
  fold's line growth (+13 before §4, +26 in §7 `--keys`, +33 from §7
  `--seat-check` on, +35 from `member` on), and each lands on the passage
  it did before (checked each endpoint's line at c14e70e3). New review
  cites (r236 M-1, M-2, M-3, M-4, M-5, N-4, N-5) sit beside the text
  they concern. The `L4967 to L4968`, `L4977`, `L4983 to L4987` and
  `L5038 to L5041` cites are above the first changed line, so unchanged.
- **Style.** No added line exceeds 74 characters (counted in characters).
  No added line starts with a list marker or adds a gendered pronoun.
  There is no miniscript in the diff. Backticks and double quotes
  balance in every changed paragraph; each new *default* gives a reason
  (L12280-L12283, L12324-L12326, L12330-L12331, L15455-L15460,
  L15480-L15482). The rewraps resync locally (the longest, L6513-L6530,
  17 lines).
- **Searches.** Grepped for `leave the value out`, `former form`,
  `former-form`, `predate`, `try-seatings`, `2^65`, `GPU` and `r236`:
  no remaining "2^65" or "60 GPU"; the clause texts agree among §5c,
  §7 and the entry except as in I-1, M-1 and M-2.
