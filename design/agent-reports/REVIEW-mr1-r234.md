# REVIEW-mr1-r234 — re-review of the r233 fold (70a666bc)

Reviewer: adversarial spec review (agent), 2026-10-06.
Scope: `git diff 861ef817 70a666bc -- design/SPEC_refugium_mr1.md`
(the fold of r233 into "Journeys round 7: wrong keys"), read against the
whole round-7 diff `9df167e7..70a666bc` and `FIXLIST-r7.md`. Line numbers
are in `design/SPEC_refugium_mr1.md` at 70a666bc.

Tally: 0 / 1 / 5 / 4

## r233 findings: disposition

| r233 | Status | Where |
|---|---|---|
| I-1 refusal texts | resolved: split texts, key-half first, no "leave the value out" on the wallet-half text | L12188-L12214, entry L6500-L6511 |
| I-2 localization | resolved by the split construction (with I-1 and M-1 below on what it claims) | L18516ff, entry L6480-L6499 |
| I-3 `export` candidates | resolved: drop and count, refuse when none is left (M-2 below on the refusal text, M-3 on stale passages) | L15316-L15327, L15368-L15372, L18555-L18559 |
| M-1 card-alone `verify` | resolved | L18560-L18564 area, L18595-L18599 |
| M-2 fingerprint-mismatch text | resolved (a) and (b) | L8939-L8960 |
| M-3 sealed heir's command | resolved: `--seeds KIT_SEEDS --keys KIT_PLATES "HEIR_RECORD"` | L12175-L12182, L17800-L17806 |
| M-4 `AG.UFP.forge` | resolved: fingerprint-only last line, test listed | L17905-L17917, Build impact (5) |
| M-5 §1a note condition | resolved | L7010-L7027 |
| M-6 pre-fold fingerprinted kits | resolved in text (see M-4 below on the refusal's pointer) | L6549-L6554, L18575-L18584 |
| M-7 (a), (b) | resolved | L15309-L15310, L12027 |
| N-1 swap vectors | resolved: both entry swap and key-only swap given | L18642-L18646 |
| N-2 erratum | resolved for L5038-L5041; the same entry's `export` text at L4983-L4987 is not covered (M-3) | L6467-L6470 |
| N-3 disputed + tied line | resolved | L11957-L11961 |
| N-4 one value proves all | resolved | L6495-L6499, L18568-L18572 |
| N-5 Q48 | resolved | L21269-L21271 |

## Independent checks

**Vectors: all reproduce.** Master keys derived from the BIP 32 seeds
(HMAC-SHA512 key "Bitcoin seed", pure-Python secp256k1 multiply), not
read from the spec: vector 1 `873dff81…/0339a360…`, vector 2
`60499f80…/03cbcaa9…`, vector 3 `01d28a3e…/03683af1…`, all byte-equal to
L18626-L18636. With set id `17df92c526428c7b`:

| case | spec | computed |
|---|---|---|
| @0 | `sc:fe28-2294-e114-6d9d-5596` | same; key preimage 84 bytes, SHA-256 `fe282294e1d5c4f06bae6d2c…`; wallet preimage 218 bytes, SHA-256 `146d9d559651902fbbf6c31f7f546082…` |
| @1 | `sc:5d5a-945b-d8a7-ff0c-47ac` | same |
| @2 | `sc:47a4-fda6-7eae-6a02-85b6` | same |
| set id `…8c7c`, @0 | `sc:b51c-70ac-37dd-9239-2802` | same |
| @1/@2 entries swapped, @0 | `sc:fe28-2294-e140-5401-0fa4` | same |
| @1/@2 keys alone swapped, @0 | `sc:fe28-2294-e164-9162-3e69` | same |
| @1's chain code := @0's: @0, @1, @2 | `…e1fa-14ba-0084`, `sc:2d0c-4ac1-26fb-ea30-10e1`, `…7e3d-2c13-131b` | same |
| must-not: key half without set id and i | `0e996e00d9` | same |
| must-not: key half key-first | `3447ef57d4` | same |
| must-not: wallet hash in all 20 | `sc:146d-9d55-9651-902f-bbf6` | same |
| must-not: r37 one-key | `sc:d3f5-7d6c-628c-99c4-1d6c` | same |

**Binding (R7-2) holds.** A foreign plate of the same template at @i,
given with its own kit's value: same set id and same key, so the key half
*matches*; the wallet half covers this run's other seats and differs, so
the run refuses with the wallet-half text. The card's own kit value with
that plate refuses on the key half. R7-1's core rule (a fingerprint
confirms a seed, never a plate's or record's xpub) is untouched by the
fold. Note also that under the wallet half, the R7-1(d) forged record is
caught in the honest heir's own kit run too, wherever that kit holds kit
note values for plate seats: those values were printed over the forged
key, and the heir's run computes them over the true one.

**`export` filtering.** With values copied from another wallet, the
wallet half differs in every candidate (each candidate places this run's
plates), so all are dropped and the run refuses. With correct values,
any one matching value pins every seat's key, so exactly the seatings
with the true key list survive: one, unless two seatings give the same
key per seat, which are the same wallet. A wrong seating can survive
while the true one is dropped only if the values were made over that
wrong seating (a kit note printed from mis-seated plates or another card
of the same template with the seats in another order), which is the
"wallet the values were made for" the default names. The count line is
enough, given that the surviving descriptors are the output (N-3 on its
details).

**Style.** All 300-odd added lines are 74 characters or shorter, none
starts with a list marker, and no gendered pronoun was added. Backticks
and straight double quotes are balanced in every changed paragraph. Each
"Cited by § and line" range lands on the passage it names. No removed
text is lost: the first-form vectors moved to "must not be produced",
and the M-7 reason and the r37 value are kept.

**Pre-fold kits (author's question 5).** `mr` has no release
(`FOLLOWUPS.md` L944: private, no release), so pre-fold kits are test
kits only. The precedent for pre-release artifacts is R5-3: a named
refusal that says a pre-release build made it and to re-mint it. See
M-4.

## Important

**I-1. "Grinding ... costs 2^80" (L18572-L18574) is false against the
R7-1(d) attacker, who chooses another seat's key. The split lets that
attacker grind the halves one after the other, at about 2^41 for one
comparison.**
The key half depends only on (set id, i, cc_i, key_i). The wallet half
also depends on every other seat's entry. An attacker who supplies a
forged record K' for seat i and also chooses the key at their own seat k
(a co-signer at `create`, J8 repro 2 and CHX) can grind the halves in
two steps. First, grind K''s chain code until KH_i(K') equals the true
key half: 2^40 SHA-256. An arbitrary chain code is fine, because the
attacker holds K''s private key and derives with any chain code. Then
grind key_k's chain code until WH_i(K', key_k) equals WH_i(key_i,
key_k): another 2^40. The single hash of this fold's first form cost
2^80 against the same attacker, and so did the r37 one-key value. The
claim's reason, "since both halves cover this seat's key", holds only
for a substitution at seat i alone.

The bound comes back only when a second honest wallet-half comparison
also constrains key_k: for example, the heir's kit comparing a plate
seat j with honest holder J, since WH_j then has to match as well and
key_k must meet 80 bits at once. That second comparison does not
always exist. Take a partly keyed card where honest J's seat is
card-keyed (no plate, so no comparison of j), the heir's seat i is
unkeyed, and A's seat k is the attacker's. Then J's kit comparison of
seat i with the heir is the only honest check. R7-1(d) relies on
exactly that check ("what now catches it is the closing checklist's
seat-check comparison … for that seat", L6455-L6460), and it falls at
about 2^41 SHA-256: minutes on a GPU. The "accidental match … one in
2^40" half of the sentence is right.

Fix: choose one of these.
- (a) Make the halves not separately grindable for the forging case by
  widening the value: for example, `sc:` 32 hex, with a 64-bit key half
  and a 64-bit wallet half. The printed form and the vectors then
  change.
- (b) Move the bits to the key half, which carries the forging defence,
  for example 16 hex of key half and 4 of wallet half. That keeps 20
  digits, but F4 (copied value + foreign plate, which matches the key
  half by construction) is then caught only at 2^-16 per accident.
- (c) Keep 40/40 and state the true bound at L18572-L18574 and in the
  entry (L6480-L6499): "a substitution at this seat alone costs 2^80;
  whoever also chooses another seat's key can match one given value at
  about 2^41, so the closing checklist's comparison at every plate seat,
  by every kit, is what holds the bound; and on a card that keys some
  seats, a seat no plate fills is compared by no one". Under (c), also
  add to "What it does not protect against" (L18607ff) and to R7-1(d)'s
  account.

(a) is the clean answer if the length is acceptable. Do not leave the
2^80 sentence as written.

## Minor

**M-1. The wallet-half texts vouch for this seat's key on a 40-bit half
that a deliberate substitution matches at 2^40. "A key half cannot
differ alone" also ignores a value for another seat or card.**
(a) L12203-L12208, L6505-L6509, L18564-L18566 and L18602-L18605 say
"the key half matches, so this seat's key is the one the value was made
from … look for the seat whose key half differs". A forger who grinds
only the key half (2^40, see I-1) at seat i gets this text. The text
sends the user to other seats, where no key half differs, and then to
"a value made for another wallet". The run still refuses, so this is
misdirection, not a bypass. Fix: replace "so this seat's key is the one
the value was made from" with "so this seat's key is most likely the one
the value was made from (a 40-bit check)". After "look for the seat
whose key half differs", add "; if none does, do not deposit until each
holder's full value matches". Make the same change in §7 `member`'s
comparison rules. Also qualify the entry's (d) "whose key half differs"
(L6460) with "unless the forger ground it".
(b) The key half covers the set id and i. A holder's value typed under
the wrong `@<j>`, or one for another card given without a set id on a
one-card run, differs in the key half while the key is correct. The
key-half text then says "this seat's key is not the one the value was
made from … (and the plate against its label)" about a correct plate.
Add "or the value is another seat's or another card's" to the key-half
text (L12193-L12195) and to the comparison rule (L18561-L18563).

**M-2. `export` refusing "with §5c's texts for the first candidate"
(L15321-L15322) can blame the wrong thing.**
The first candidate is an arbitrary seating. Its key-half refusal can
call a correct plate wrong just because that candidate put it at the
wrong seat. Fix: when every candidate is dropped, refuse with one
candidate-free text, for example "`--seat-check`: all <N> candidate
seatings dropped: no seating of the given plates gives these values;
they were made for another wallet, or a plate is not this wallet's;
compare each seat's value with its holder's". Keep §5c's per-half texts
only for a run with a single candidate (the rule's seating). Add that
case to Build impact (2)'s `--try-seatings` "another wallet's values"
test.

**M-3. Three passages still say a differing value refuses `export`.**
(a) The generic rule in §7 `--seat-check`, L15340-L15343 ("at any filled
seat whose key has another …, the run is refused (§5c)"), contradicts
the dropping added a few lines earlier. Add "(in `export`, the seating
is dropped, above)".
(b) §5c L11966-L11968: "`export` and `member --for-spend` print the line
without refusing, save a differing `--seat-check`". Write "save a
differing `--seat-check` (refused in `member --for-spend`; in `export`,
§7 `--seat-check`)".
(c) The round-6 entry at L4983-L4987, "a different one, at any filled
seat, is refused in each verb … and in `export` and `member --for-spend`
adding 'or leave the value out'", is superseded for `export`. Extend
the erratum (L6467-L6470) to cover L4983 to L4987.

**M-4. A pre-fold one-key value gets the key-half text, which calls a
correct plate wrong. Neither pre-fold refusal points at the re-mint
note.**
L18575-L18577 and L6549-L6554 have the build refuse an old value "with
§5c's key-half text": "its key half differs, so this seat's key is not
the one … (and the plate against its label)". For a correct plate, that
is false. The build can detect the old form exactly: compute
SHA-256("mr1/sc" ‖ cc_i ‖ key_i) for the seat and compare all 80 bits.
It can then say, as R5-3 does for pre-release cards: "`--seat-check`
value <p> is a seat check in the form printed before <version>: re-print
your kit notes from the kit's re-mint note (`create` or `upgrade`, same
card)". For a fingerprinted card's pre-fold kit, the untied refusal
(L12171ff) could add "if your kit notes give no values, they predate
them: re-print them from the re-mint note", or this could be left as is.
Severity is Minor because `mr` is unreleased and the kits are test kits.
Add the old-form text to Build impact (2), beside "a pre-fold one-key
value refused".

**M-5. The "Comparing two values" *default* (L18559) gives no reason.**
"(*default*, review r233 I-1, I-2):" is followed directly by the rules.
Add a reason, for example ": the key half reads only this seat's key and
the wallet half every seat's, so which halves differ says where the keys
differ".

## Nits

**N-1.** L18646, "One seat's key changed: seat @1's chain code replaced
by seat @0's": the key is unchanged and the chain code changed. Write
"One seat's entry changed: seat @1's chain code …".

**N-2.** The must-not list could also pin a key half that has the set id
but no seat index (`6b31b1a3d8` at @0, computed here), since dropping i
is the likelier port slip once the set id is present.

**N-3.** `export`'s count line (L15319-L15320): say that it goes to
stderr, and whether it is printed when no seating is dropped (d = 0)
and when there is a single candidate.

**N-4.** The entry calls the one-comparison catch of R7-1(d) "the
closing checklist's seat-check comparison" (L6455). Under the wallet
half, the forged record is also caught by the honest heir's own kit run
wherever that kit's notes give values for plate seats. Saying so would
support the I-1 (c) wording: what holds is the set of comparisons, not
a single one.
