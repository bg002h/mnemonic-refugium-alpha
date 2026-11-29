# REVIEW-mr1-r236 — re-review of the r235 fold (afdd4b35)

Reviewer: adversarial spec review (agent), 2026-10-06.
Scope: `git diff cc1708d3 afdd4b35 -- design/SPEC_refugium_mr1.md`
(+139/-94), the fold of r235 into "Journeys round 7: wrong keys (R7-1
to R7-5)" and the body (§4, §5c, §7 `member`, `--seat-check`). The
whole R7 fold (`git diff 9df167e7 afdd4b35`) was read for consistency.
Line numbers are in `design/SPEC_refugium_mr1.md` at afdd4b35.

Tally: 0 / 0 / 5 / 5

## r235 findings: disposition

| r235 | Status | Where |
|---|---|---|
| I-1 keyed seat "compared by no one" | resolved, r235's text verbatim in all three places; "which no plate fills" dropped | L6467-L6470, L12137-L12140, L18705-L18708 |
| M-1 fingerprint-mismatch text | resolved: "given a key for every seat", citation corrected, §4 reason aligned | L6444-L6448, L9006-L9008, L9019-L9022 |
| M-2 "or leave the value out" | resolved for the former-form refusal and the candidate-free text; leaves one gap and one inconsistency (M-1, M-5 below) | L12295-L12297, L15426-L15427, L6555-L6556 |
| M-3 precedence | resolved: stated in §5c and §7, one test added (M-4 below on the absent-card case) | L12300-L12305, L15447-L15449, L6699-L6700 |
| M-4 observable test | resolved, now on every card; its reason overstates what notes carry (M-2 below) | L12243-L12246, L12261-L12265 |
| M-5 price the bound | resolved; the figure undercounts (M-3 below) | L6516-L6520, L18698-L18701 |
| N-1 circular sentence | resolved | L18687 |
| N-2 "printed form" | resolved | L6496, L18650-L18651 |
| N-3 cites | resolved (`--seat-check` L15443 to L15456; §5c ranges merged); one new gap (N-3 below) | L6636-L6639 |
| N-4 "whose value differs" | resolved | L6463 |
| N-5 single `--try-seatings` candidate | resolved in §7 and the entry; no test (N-5 below) | L15420-L15422, L6553-L6554 |

## Author's doubts

- **Short lines.** The four named lines (6497, 6521, 9023, 12140) are
  real, and there are eight more in this fold: 6703, 12266, 15423,
  15429, 18652, 18687, 18702, 18709 (N-1). A greedy reflow at 74
  characters re-syncs with the old line breaks within 40 lines only at
  12140 (22 lines), 15423 (18), 18702 (9) and 6703 (23). Exact small
  fixes are in N-1.
- **M-4 on every card: correct.** On a `--no-fingerprints` card, notes
  printed after round 6 give 20-digit lines, which then get the
  former-form refusal. Notes printed before round 6 give none, and
  "predate seat checks" is true of them. The one misfire is M-2 below,
  and it concerns which seats a kit's notes cover, not which cards.
- **M-3 stricter for an absent card: acceptable for a given card's
  seats, questionable for a card not given** (M-4 below).
- **60 GPU-years: the arithmetic is right for the stated inputs, but
  the inputs undercount.** 2^65 = 3.69e19, divided by 2e10/s gives
  1.84e9 s, which is 58.5 years. But a wallet-half trial needs two
  hashes, not one, and the preimages span several blocks (M-3 below).

## Minor

**M-1. The candidate-free text now offers "leave the value out", which
the wallet-half text deliberately withholds for the same evidence.**
L15420-L15430 (§7 `--seat-check`), L6555-L6556 (entry).
§5c's wallet-half text "adds no 'leave the value out'" (L12286-L12289,
entry L6542-L6543). Its reason, r234 M-1: a matching key half is only
64 bits, which a forger who also picks another seat's key can grind, so
the user should compare values, not bypass. In `export` with several
candidates, a forged key at another seat makes every candidate differ
in its wallet half alone, so every candidate is dropped. The run then
prints the candidate-free text, which now says "or leave the value out".
With one candidate, the same forgery gets the wallet-half text, which
does not. The new reason "a recovery run is never blocked for want of a
value" is about a missing value, and the wallet-half text shows that the
spec does not apply it to a differing one.
Fix (choose one):
- (a) Add "or leave the value out" only when some dropped candidate
  differs in a key half: "…; or leave the value out: this verb runs
  without it" printed unless every candidate differs in its wallet half
  alone.
- (b) Keep it always, and say in the *default* why `export` with
  several candidates differs from the single-candidate wallet-half text.
Mirror the choice in entry L6555 and Build impact (2) L6697-L6699.

**M-2. The untied refusal's "no line for any seat" branch assumes notes
cover every seat the card does not key. They cover only the seats the
kit holds no seed for.**
L12243-L12246 (branch), L12261-L12265 (reason "since journeys r7 the
notes give a value for every seat the card does not key").
§1a L7070: "A kit's `--seat-check` lines cover only seats the kit holds
no seed for (§5c)". §5c L12085 says the same. Take a post-fold kit whose
seeds fill every seat the card does not key, for example a holder whose
only unkeyed seat is their own. Its notes give no line for set <id>.
If that holder runs `member` with their own exported plate in place of
the seed, the seat is untied. The refusal then says "they predate seat
checks: re-print them", and a re-print gives the same notes with no
line, so the remedy loops.
Fix: in the reason, write "for every seat the card does not key and the
kit holds no seed for". In the text, before the re-print branch, add
"if seat @<i> is your own seed's, give the seed with `--seeds`, which
ties it;". Add a Build impact (2) test: a kit whose seeds fill every
unkeyed seat, run with its own plate, does not get the re-print branch.

**M-3. The priced bound undercounts the work, and "whose wallet half
covers the seat" is vacuous.**
L6516-L6520 (entry), L18698-L18701 (§7 `member`).
(a) Cost. In the wallet-half grind, both sides depend on the attacker's
seat key k'. The notes carry WH_i(K', k'), and the honest run computes
WH_i(key_i, k'). So each trial costs two SHA-256 evaluations at 2^-64
success, and the wallet stage alone is 2^65. The key stage adds 2^64,
for about 3·2^64 ≈ 2^65.6 hashes. The preimages are also multi-block
(84 bytes is two compressions; 218 bytes for n = 3 is four). A
midstate covers only the blocks before seat k's entry. Quoted GPU rates
(about 2e10/s) count single-block hashes. The realistic cost is about
2^66 to 2^67 compressions, roughly 100 to 300 GPU-years at that rate.
The conclusion, "within reach of a funded attacker", stands. The
"about 2^65" and "roughly 60 GPU-years" figures do not, and r235 M-5's
"2^65", which I wrote, carried the same error.
(b) Wording. Every wallet half covers every seat (§7 L18636-L18639), so
"a second honest comparison whose wallet half covers the seat" sets no
condition. What raises the cost to 2^128 is a second comparison of
**another** seat's value, between notes printed over the forged key and
a run over the true one. Comparing the same seat's value twice adds
nothing.
Fix: in both places, write "about 2^66 SHA-256 in all (two hashes per
wallet-half trial), on the order of a hundred GPU-years at today's
rates and within reach of a funded attacker; a second honest
comparison, of another seat's value, between notes printed over the
forged key and a run over the true one, raises it to 2^128". Or drop the
GPU-year figure, which will date, and keep the hash count.

**M-4. A former-form value naming a card not given is now refused, and
this goes against a reason the spec still states.**
L12300-L12305 (§5c), L15447-L15449 (§7), Build impact L6699-L6700.
§7 L15462-L15466 ignores a value at a seat nothing fills, or naming no
given card, because "a refusal would block a `verify` of part of a kit,
or an `export` of some of its cards" (review r199 M-5, r200 I-1). The
new rule refuses a former-form value in exactly those places. The
*default*'s reason, "one remedy, whatever the value names", does not
weigh that. For a seat of a given card, the refusal is acceptable: that
card's notes are stale, and the re-print fixes them. For a card not
given, `verify`, `member` and `address` (which offer no "leave the
value out") stop a run over the given cards, because of another card's
stale line.
Fix: keep the refusal for a former-form value naming a given card (any
seat, past-last included). For one naming no given card, warn and go
on: "`--seat-check` value <p> is a seat check in a former form and
names no card given here: re-print that card's kit notes …". If the
author keeps the strict rule, add the r200 I-1 trade-off to the
*default*'s reason. Either way, Build impact (2) tests a seat past the
card's last and a set id naming no given card, not only "a seat nothing
fills" (L6699).

**M-5. In `export`, it is unspecified whether the single-candidate
key-half text adds "leave the value out". The entry and the tests also
name a candidate-free text in `member --for-spend`, where none exists.**
(a) §5c L12278-L12280 adds the clause "in `member --for-spend`" and
sends `export` to "§7 `--seat-check`". §7 (L15420-L15422) uses "§5c's
per-half texts when there was a single candidate", but does not say
whether `export`'s key-half text carries the clause. The round-6
erratum (L6480-L6484) reads round 6's "adding 'or leave the value out'"
for `export` as dropping seatings, which says nothing about this case
either. Since M-2 of r235 adds the clause to `export`'s other two
texts, the key-half text is the odd one out.
(b) The candidate-free text is `export`-only. `member --for-spend` needs
`@i=` bindings for undecided slots (§4 L8921-L8922), so it has one
seating. Yet entry L6555 ("in `export` and `member --for-spend` that
text and the former-form refusal add …") and Build impact L6697-L6699
("the former-form refusal and the candidate-free text each adding … in
`export` and `member --for-spend`") pair the candidate-free text with
`member --for-spend`. The latter asks for a test that cannot exist.
Fix: in §7 L15420, write "with §5c's per-half texts, the key-half one
adding '; or leave the value out: this verb runs without it' as in
`member --for-spend`, when there was a single candidate". In L6555 and
L6697-L6699, write "the former-form refusal in `export` and
`member --for-spend`, and the candidate-free text in `export`".

## Nits

**N-1. Mid-paragraph short lines.** Besides the four named, these lines
are short: 6703 (41 characters), 12266 (39), 15423 (35), 15429 (44),
18652 (18), 18687 (48), 18702 (16) and 18709 (52). Exact local fixes:
- 9022-9024 move the short line to the sentence end before the
  `**Missing and misplaced keys**` run-in, as the line was before the
  fold:
  `    a key for every seat, §7 \`verify\`, review r235 M-1); where several`
  `    seats share the path, it names the fingerprint each declares and`
  `    offers no remedy.`
  The first line is 70 characters, so the inner line breaks before
  "seats", not after "share the".
- 18701-18710 reflow to nine lines, which fixes both 18702 and 18709:
  "…set of comparisons matters, review r235 M-5). The set of
  comparisons," / "not any single one, is what catches a forged key:
  the closing checklist" / … / "r235 I-1). Kit notes printed before
  this change carry a value of 20 hex". The greedy wrap at 74
  characters re-syncs at 18710 with every line 74 characters or fewer.
- 6497, 6521, 12140, 12266, 15429, 18652 and 18687 have no reflow
  that re-syncs within 40 lines. Either reflow each to its paragraph's
  next resync (12140: 22 lines; 15423: 18 lines, which also fixes 15429;
  6703: 23 lines), or leave them, since they are cosmetic. For 6497, a
  shorter wording that fits on the old line is possible:
  "> the seat, as `sc:` with grouped hex, only longer): `sc:` and 32 hex"
  (69). That keeps 6498 unchanged and removes 6497.

**N-2.** Entry L6599-L6600 still says "the untied refusal on such a
card [one with fingerprints] naming the re-print (review r233 M-6, r234
M-4)". Since r235 M-4, the branch applies on every card and is chosen
by whether the notes give a line for the set id. Write "the untied
refusal naming the re-print when the notes give no line for the card
(review r233 M-6, r234 M-4, r235 M-4)".

**N-3.** The entry's §5c cites (L6636-L6637) "L12248 to L12256, L12266
to L12311" start mid-refusal. They leave out the refusal's head and the
new re-print branch (L12240-L12247) and its *default* reason
(L12257-L12265). Write "L12240 to L12311".

**N-4.** After I-1's insertion, two parentheticals sit side by side:
"…seed or plate) (*default*, as agreed: no verb can tell a forged record
…" (L6470) and "…seed or plate) (review r234 N-4, r235 I-1)"
(L18707-L18708). In the entry, the *default* and its reason, which is
about forged records, now read as the reason for the keyed-seat clause.
Fix: close the keyed-seat clause with a semicolon, or move it after the
*default* parenthetical. In §7, merge the two into "(its own key …
plate; review r234 N-4, r235 I-1)".

**N-5.** Ordering and tests:
- "the parser's usage errors (exit 2) come first" (L12303-L12304)
  conflicts with the one repeat §7 finds only once the card is read
  (L15475-L15478). That repeat is a value with no set id beside one with
  the card's set id. Say whether it ranks before the former-form
  refusal.
- Build impact (2) has no test for r235 N-5: a `--try-seatings` run
  whose enumeration yields one candidate, every value differing, gets
  §5c's per-half texts, not the candidate-free text.

## Independent checks

- **Lost text.** A word diff that ignores whitespace and `>` shows
  every removal replaced in substance: the r234 M-4 card-with-fingerprints
  clause became the observable branch, "the rule gave" became "there was
  a single candidate", the old cite ranges were renumbered, and the
  device-record citation became "editorial at r234's fold". Nothing is
  dropped.
- **Cites.** All 44 range endpoints in the entry's "Cited by" (L6633 to
  L6641) land on their passages at afdd4b35, apart from N-3.
- **Style.** Every added line is at most 74 characters, counted in
  characters. No added line starts with a list marker or adds a
  gendered pronoun. Backticks, double quotes and parentheses balance in
  each changed paragraph. Each new *default* gives a reason (L12262,
  L12297, L12304, L15428, L15448).
- **I-1 claim.** "its own key is checked against the card's xpub by
  its holder's seed or plate" holds. A seed is checked by §5c (a0)'s
  "give different keys", and a plate at a keyed seat is compared with
  the card's key (§4 L8930-L8934). A sealed heir's keyed seat is covered
  by the `--seat-lines` pass, which the entry still cites.
