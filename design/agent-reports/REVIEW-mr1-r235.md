# REVIEW-mr1-r235 — re-review of the r234 fold (876caaa2)

Reviewer: adversarial spec review (agent), 2026-10-06.
Scope: `git diff ac218bf7 876caaa2 -- design/SPEC_refugium_mr1.md`
(+459/-359), the fold of r234 into "Journeys round 7: wrong keys (R7-1
to R7-5)" and the body. The diff was read as a whitespace- and
`>`-insensitive word diff, so reflow is separated from substance. Line
numbers are in `design/SPEC_refugium_mr1.md` at 876caaa2.

Tally: 0 / 1 / 5 / 5

## r234 findings: disposition

| r234 | Status | Where |
|---|---|---|
| I-1 2^80 claim | resolved by option (a): 64-bit halves, `sc:` + 32 hex, vectors redone, bound restated (I-1 below on one new sentence) | entry L6505-L6513, L18591-L18617, L18655-L18663 |
| M-1 (a) wallet-half text vouching | resolved: "so this seat's key is the one …" dropped, "if none does, do not deposit …" added in §5c, the entry and §7 | L12256-L12264, L6526-L6533, L18693-L18697 |
| M-1 (b) another seat's or card's value | resolved in the key-half text and both comparison rules | L12247-L12248, L6516, L18645-L18646, L18693 |
| M-2 `export` all dropped | resolved: candidate-free text; per-half texts for a single candidate; tests added (M-2 below on "leave the value out") | L15386-L15394, L6539-L6542, Build impact (2) |
| M-3 (a), (b), (c) | resolved | L15417-L15418, L12010-L12012, erratum L6475-L6481 |
| M-4 pre-fold values | resolved by a length-based former-form refusal and a re-print clause in the untied refusal (M-3, M-4 below) | L12264-L12272, L15406-L15411, L12236-L12240 |
| M-5 reason | resolved in the entry and §7 | L6513-L6515, L18641-L18643 |
| N-1 | resolved ("One seat's chain code changed") | L18740 |
| N-2 | resolved (`6b31b1a3d8a59a8d`) | L18749-L18750, L6555-L6556 |
| N-3 | resolved: stderr, printed only when d > 0 and a candidate is left | L15382-L15386, L6537-L6538 |
| N-4 | resolved: "the set of comparisons" in the entry, §5c and §7 (I-1 below on its last clause) | L6458-L6467, L12112-L12118, L18659-L18663 |

## Independent checks

**Vectors: all reproduce.** Master keys derived here from the BIP 32
seeds (HMAC-SHA512 key "Bitcoin seed", pure-Python secp256k1; seed 3
taken from the vendored rust-bitcoin test data, byte-equal to BIP 32's
`4b381541…c73235be`), not read from the spec: vector 1
`873dff81…d508 / 0339a360…85c2`, vector 2 `60499f80…9689 / 03cbcaa9…e4a7`,
vector 3 `01d28a3e…c36f / 03683af1…5669`, equal to L18723-L18729. Set id
`17df92c526428c7b`:

| case | spec | computed |
|---|---|---|
| @0 | `sc:fe28-2294-e1d5-c4f0-146d-9d55-9651-902f` | same |
| @1 | `sc:5d5a-945b-d8e7-459d-a7ff-0c47-ac45-da99` | same |
| @2 | `sc:47a4-fda6-7e26-fb8d-ae6a-0285-b6d3-94f9` | same |
| @0 key preimage / SHA-256 | 84 bytes, `fe282294e1d5c4f06bae6d2c…` | same |
| @0 wallet preimage / SHA-256 | 218 bytes, `146d9d559651902fbbf6c31f7f546082…` | same |
| set id `…8c7c`, @0 | `sc:b51c-70ac-37e6-613c-dd92-3928-0232-15b7` | same |
| @1/@2 entries swapped, @0 | `sc:fe28-2294-e1d5-c4f0-4054-010f-a4ef-4b54` | same |
| @1/@2 keys alone swapped, @0 | `sc:fe28-2294-e1d5-c4f0-6491-623e-6924-a804` | same |
| @1 cc := @0 cc: @0, @1, @2 | `…c4f0-fa14-ba00-8494-0a22`, `sc:2d0c-4ac1-26ad-f134-fbea-3010-e11b-b6d6`, `…fb8d-3d2c-1313-1b15-9919` | same |
| must-not: no set id, no i | `0e996e00d93f1df0` | same |
| must-not: set id, no i | `6b31b1a3d8a59a8d` | same |
| must-not: key before chain code | `3447ef57d47c1351` | same |
| must-not: wallet hash in all 32 | `sc:146d-9d55-9651-902f-bbf6-c31f-7f54-6082` | same |
| must-not: r233 40-bit @0 | `sc:fe28-2294-e114-6d9d-5596` | same |
| must-not: r37 one-key | `sc:d3f5-7d6c-628c-99c4-1d6c` | same |

The examples at L18603-L18605 (`fe282294e1d5c4f0`, `146d9d559651902f`)
and the entry's three values (L6549-L6551) match too.

**Stale old-length text.** Searched for `sc:<20`, "20 hex", "80-bit",
"2^80", "2^40", "40-bit", "five groups", "first 10", "first 5" and every
five-group `sc:` literal. What remains is history or intended: the r37
entries (L1119, L1132-L1133, L1161, L1166-L1172), the round-6 entry's
`sc:<20 hex>` (L4977, now covered by the erratum at L6480-L6481), and the
deliberate former-form and must-not mentions (L6558-L6560, L6582-L6583,
L12264-L12268, L15408, L18664-L18665, L18717, L18752-L18755). No current
rule keeps the old length.

**Security statements.** "2^64 per half under sequential grinding, 2^128
for a random match" is right. A substitute at seat i alone must hit
both halves of one value at once (2^128). r234 I-1's attacker, who also
picks seat k's key, first grinds K''s chain code until KH_i matches
(2^64), then seat k's chain code until WH_i(K', k') = WH_i(key_i, k')
(2^64, k' on both sides, so one trial per hash): 2^65 in all, no
meet-in-the-middle, since each half is one SHA-256 over all its inputs.
The bound needs the attacker to know the true key_i; without it the key
half alone catches the forgery at 2^-64. A second honest comparison
whose wallet half covers seat i (the heir's own kit run over WH_j)
forces one k' to meet 128 bits at once, so the "set of comparisons"
wording is right. The last clause of that wording is not (I-1).

**Reflow.** The word diff shows no substance change outside the r234
items, except one unrequested edit to the fingerprint-mismatch text
(M-1). No text is lost: the old vectors moved to "must not be produced"
(@0's 40-bit value kept), and every removed reason was replaced.

**Style.** All 460 added lines are 74 characters or shorter. None
starts with a list marker, and none adds a gendered pronoun. Backticks
and straight double quotes are balanced in every changed paragraph.
Every new *default* gives a reason. The entry's "Cited by" ranges land
on their passages (spot-checked all 47 endpoints), with one gap (N-3).

## Important

**I-1. "A seat the card keys is compared by no one" (author's doubt 3)
is false as written, and §7 adds the false "which no plate fills".**
L6466-L6467 (entry (d)), L12118 (§5c closing-checklist step), L18662-L18663
(§7 `member`).
(a) A keyed seat is checked more strongly than by a seat check. Its
holder's seed is compared with the card's xpub ("give different keys",
§5c (a0)/(e)), and a forged record given to `create` at a keyed seat puts
K' on the card, so the heir's `verify --seeds` refuses it directly.
(b) Keyed seats' seat checks are also compared. `member --as policy`
prints a card-only seat's check with "compare its seat check
sc:<32 hex>" (L18670-L18673), and §7a step (4) and L20294-L20300 have
participants compare every seat's check.
(c) Plates do fill keyed seats: "a plate confirming a keyed seat is
printed 'plate k → seat @i, sc:…'" (L2320), and §4 L8913-L8915 seats a
plate with the card's key at a keyed seat. So "which no plate fills" is
wrong.
What r234 I-1 meant is narrower: kit notes give no value for a keyed
seat, (b) at L6434-L6437. So a keyed honest seat j adds no second
wallet-half comparison of seat i, and the check of seat i may rest on
one comparison at 2^65.
Fix: replace the clause in all three places with: "a seat the card
keys gets no kit-note value, so it adds no seat-check comparison of the
other seats' keys (its own key is checked against the card's xpub by
its holder's seed or plate)". Drop "which no plate fills" at L18663.

## Minor

**M-1. The fingerprint-mismatch text was changed for a seed with a
passphrase, cited to r234 M-4. r234 did not raise this, and the new
text sends the holder to a run that prints no value.**
L8986-L8989 (§4) and entry (c) L6444-L6446 now read "the seat check
`mr verify --keys` prints for the holder's device record", in place of
"on their device record's line". r234 M-4 concerns pre-fold values, not
this text. Under R7-2, `verify` prints a seat check only when the run
holds every seat's key (L6534-L6536, L18680-L18682). A holder who runs
`mr verify MR1_CARD --keys RECORD` gets the "no seat check printed"
line. The §4 *default*'s reason (L9003-L9004) still says "reads the
value on the device record's line".
Fix: cite the change correctly, or mark it editorial. Write "the seat
check `mr verify --keys` prints for the holder's device record, given a
key for every seat", or point to the sealed heir's command form at
L12227. Align the reason at L9004.

**M-2. In the recovery verbs, the new refusals drop "or leave the value
out".**
In `export` and `member --for-spend`, §5c's key-half text adds "; or
leave the value out: this verb runs without it" (L12253-L12255). Two
new refusals in those verbs do not.
- The former-form refusal (L12264-L12272) refuses every verb.
- The candidate-free text (L15389-L15392) is `export`-only.
A recovery run is meant never to be blocked for want of a value
(review r199 M-6, L15445-L15447). Yet an heir holding pre-fold notes
gets a refusal whose only remedy is a re-print from the re-mint note,
which needs `create` or `upgrade` with the kit's keys. That may not be
at hand at recovery.
Fix: in `export` and `member --for-spend`, both texts add the key-half
text's clause. Add a Build impact (2) test for each.

**M-3. The former-form refusal (author's doubt 1) is acceptable, but
its precedence is unstated.**
Refusing any value of exactly 20 hex digits, without comparing it, is
sound. No 20-digit value is a valid current value. Every former value
had 20 digits. A refusal that names the re-print beats a usage error,
and since `mr` is unreleased the population is test kits. The one false
positive, a 32-digit value cut to its first five groups, gets a remedy
that also helps: re-reading the notes.
L15406-L15411 and L12264-L12272 do not say how this exit-1 refusal
ranks against the other dispositions of a value:
- the warnings "nothing fills it" and "names no card given here", which
  ignore a value and go on;
- "the card has no seat @<i>" (exit 1 after reading);
- the parser's repeat and missing-set-id usage errors (exit 2).
Fix: state it. For example: "checked after the card is read, before
seat and card matching: a former-form value is refused wherever it
points". Add one Build impact test for a former-form value at a seat
nothing fills.

**M-4. The untied refusal's re-print clause (author's doubt 2) asks a
condition the user cannot check.**
On a card with fingerprints, the clause added at L12236-L12240 makes
the text "if they give none, and they predate seat checks for this
card, re-print them …; else compare …". Kit notes carry no date or
version a user can test against "predate". After this fold, notes on
such a card give a value for every seat the card does not key ((b),
L6434-L6437). So "none for this seat" happens only in three cases:
- pre-fold notes;
- a sealed or executor heir's seat, which the parenthetical covers;
- notes of another card of the bundle.
The clause is not wrong, but the user is left to guess.
Fix: make the test observable: "if they give no `--seat-check` line
for any seat of set <id>, they predate seat checks: re-print them from
the kit's re-mint note (…); if they give none for this seat only,
compare …".

**M-5. The 2^64 bound is stated correctly but not priced, and its
adequacy rests on the set of comparisons.**
L6505-L6513, L18613-L18617 and L18656-L18659 give the bound and the
reason ("kit notes are printed … costs only reading time"), but not
whether 2^64 is enough. At about 2×10^10 SHA-256 per second per current
GPU, the attacker's 2^65 is roughly 60 GPU-years. That is weeks on a
rented cluster, within reach of a co-signer targeting a large wallet
whose xpubs were exchanged in advance. The design answer is already in
the text: a second honest comparison covering the seat (the heir's own
kit run) forces 128 bits at once. Say so where the bound is stated.
Fix: after "which is the bound" (L18659), add "(about 2^65 SHA-256 in
all, within reach of a funded attacker; a second honest comparison
whose wallet half covers this seat raises it to 2^128, which is why the
set of comparisons matters)". Mirror the gist in the entry at L6512.

## Nits

**N-1.** L18647-L18648: "the key half equal and the wallet half
different, the key half matches, and a key differs …" is circular after
M-1's deletion. Write "the key half equal and the wallet half
different: a key differs at another seat, or …".

**N-2.** L6492 "in the same printed form, only longer" and L18610-L18611
"keep their form, the value only longer": the printed form did change
(eight groups, not five). Write "in the same `sc:` form with grouped hex,
only longer".

**N-3.** The entry's "Cited by" for §7 `--seat-check` (L15368 to L15398,
L15443 to L15447) leaves out the former-form parse rule at L15404-L15411
and the "(§5c; in `export`, the seating is dropped …)" edit at
L15417-L15418. Add "L15404 to L15418". Also merge "L12072 to L12108,
L12108 to L12123" into one range.

**N-4.** Entry (d), L6462-L6464: "whose key half differs unless the
forger … ground both halves". The key half differs unless the key half
was ground; to pass the comparison, both must be. Write "whose value
differs unless the forger … ground both halves".

**N-5.** "When there was a single candidate, the rule's seating"
(L15387, and "when the rule gave a single seating" at L6540) leaves out
a `--try-seatings` run whose enumeration yields one candidate with no
rule seating. Say which text that gets. The per-half one is right, since
there is no other seating it could be blaming.
