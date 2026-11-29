# REVIEW-mr1-r233 — journeys round 7 wrong keys (cd969aa0)

Reviewer: adversarial spec review (agent), 2026-10-06.
Scope: `git diff 9df167e7 cd969aa0 -- design/SPEC_refugium_mr1.md`
(+518/-132): the new §4 entry "Journeys round 7: wrong keys (R7-1 to
R7-5)" (L6410-L6601) and its body edits in §1a, §2, §3, §4, §5c, §7, §9.
Background read: `FIXLIST-r7.md` (R7-1 to R7-5, "Spec items"),
`reports-r7/J8.md`; code at master 9df167e7 (`render.rs` `seat_check`,
`seating.rs` `retie`/`untied_possible_seats`/`xpub_check`,
`plates.rs` L1256-1263, `mr-cli/src/seat.rs` L449,
`mr-cli/src/verify.rs` L526-660, `mr-cli/src/export.rs` L1020-1035).
Line numbers are in `design/SPEC_refugium_mr1.md` at cd969aa0.

Tally: 0 / 3 / 7 / 5

## Independent checks

**Test vectors: all reproduce.** Python `hashlib`, preimage
`b"mr1/sc-wallet" || bytes.fromhex("17df92c526428c7b") || i || n ||
(cc_j || key_j for j = 0..2)`:

| case | spec | computed |
|---|---|---|
| seat @0 | `sc:146d-9d55-9651-902f-bbf6` | same; SHA-256 `146d9d559651902fbbf6c31f7f546082…`; 218 bytes |
| seat @1 | `sc:a7ff-0c47-ac45-da99-b779` | same |
| seat @2 | `sc:ae6a-0285-b6d3-94f9-ab61` | same |
| set id `…8c7c`, @0 | `sc:dd92-3928-0232-15b7-d0ae` | same |
| @1/@2 swapped, @0 | `sc:4054-010f-a4ef-4b54-cf37` | same, but only when the whole (chain code, key) entries are swapped; swapping keys alone gives `sc:6491-623e-6924-a804-d149` (N-1) |
| key before chain code, @0 | `sc:c4c7-efac-bae9-da9c-6cb0` | same |
| old r37 one-key | `sc:d3f5-7d6c-628c-99c4-1d6c` | same; its old negatives `547d2aa28e47a7ba3276` and `61d908f6202a0ef3da28` also reproduce |

The BIP 32 master keys were not taken from the draft. I derived them
from the BIP 32 test-vector seeds: HMAC-SHA512("Bitcoin seed", seed),
then a pure-Python secp256k1 point multiply. For vectors 1, 2 and 3
the chain codes `873dff81…`, `60499f80…` and `01d28a3e…` and the
compressed keys `0339a360…`, `03cbcaa9…` and `03683af1…` all match the
spec byte for byte. A set id is 8 bytes (`identity.rs`
`SET_ID_BYTES`, "64 bits"), so "as its 8 bytes" is right.

**Style.** Every added line is 74 characters or shorter. The added
text has no gendered pronoun, and no added line starts with a list
marker. Backticks and double quotes are balanced in every changed
paragraph. The removed text is either superseded on purpose ("shows a
kit's holder nothing a plate there does not" and "so no kit carries a
hash of its own seed's key", both now false) or carried over: "(for a
record, the record to give)" became "<a plate minted | a record
exported>".

**Feasibility (author's doubt 4).** `create` refuses without a key
for every seat (L15830-L15843). `member` and `address` need every seat
supplied (L12072ff). `verify` with keys or seeds fails on a seat that
nothing fills (L17615-L17621). `export` emits no descriptor for a
seating with a missing seat (L11629). A hot seat is derived from its
parent or child, a card-only seat takes the card's entry, and a seed
serving several seats is counted once per seat, which the spec pins.
A timelocked-only seat is still a placeholder, so its key is held.
Co-signer and open-heir kits hold plates for every seat their seeds
do not fill (r19 M5), so the kit runs the checklist names hold every
key. The gaps are `verify` with no keys and no seeds (M-1),
`export`'s candidate seatings (I-3), and the sealed heir's route
(M-3).

## Important

**I-1. The refusal texts for a differing `--seat-check` still name the
seat's own key as the culprit, and at a keyed seat they say "the value
is wrong". Under R7-2 that is false.**
L12104-L12115 (§5c, unchanged by the fold), and `verify`'s no-key
branch, whose text is in `mr-cli/src/verify.rs` L644-648. The texts
read "seat @<i>: <what> has sc:<x>, not `--seat-check` value <p>: a
different key; check the value against the seat holder's (and the
plate against its label)" and, at a keyed seat, "(the card keys this
seat: the value is wrong)". Under the wallet-wide value, a mismatch at
seat @i is just as likely to come from a different key at another
seat. §7 `member` says so itself at L18444: "a different key, at that
seat or another".

Concrete harm: in J8 repro 2, under R7-1(d), the open heir's own run
with their kit's values refuses every other seat's correct plate with
"check the plate against its label". The forged key is at the heir's
own seat. A keyed-seat user is told to distrust a correct kit-note
value. In `export` and `--for-spend` the text then adds "or leave the
value out: this verb runs without it", which invites the user to drop
the very check that caught the problem.

Fix: rewrite the refusal as "seat @<i>: this run's keys give sc:<x>,
not `--seat-check` value <p>: a key differs at this seat or at
another; check every plate against its label and compare your seats'
values with their holders' <tail>". For the card-keyed tail, use
"(the card keys this seat: another seat's key, or the value, is
wrong)". Add both texts to Build impact (2), with tests: a correct
plate at @i beside a foreign plate at @j, given the correct values for
both, must not call @i's plate wrong. If the split construction below
is adopted, the refusal can name the seat exactly.

**I-2. The single wallet-wide value loses localization (author's doubt
2). This is a real usability regression, and it can be avoided at no
cost in length.**
Every seat's value covers every key. Any differing key therefore
changes all n values, and they all differ together, so comparing them
tells the user nothing about which seat is wrong. "Check every plate
against its label" (L18445, L6497) does not help with the threat R7-2
targets: another family's plate of the same template carries the same
label ("seat @1"). For the same reason, the n values carry one bit of
information between them. A matching value for any one seat proves
every key equal to the kit-note run's, which makes the per-seat values
redundant (N-4).

Fix: see the recommendation below. Split the 80 bits into a 40-bit
key part over this seat's key and a 40-bit wallet part over every
seat's key. The printed form, the flag syntax and the kit-note layout
stay the same, and a mismatch then reports "this seat's key" or
"another seat's key (or another wallet's value)".

**I-3. `--seat-check` against `export`'s candidate seatings is
undefined, and so is `export` with an undecided group.**
L18414-L18418 and the entry at L6481-L6485 say "each candidate seating
takes the seat checks of its own keys", and that a value on a run
holding no key for some seat is "ignored with a warning". Today
`export` applies the values once, to the rule's seating, before
enumeration (`export.rs` L1026-1031). Under R7-2 a given value matches
at most one candidate seating, since swapping keys changes the value
(the swap vector shows it). The spec does not say which of these holds
under `--try-seatings` with values given:

- the whole run refuses, because the wrong candidates differ, so a
  correct value would always refuse;
- the value filters candidates, a new and useful power that the spec
  would then need to state and test;
- the value is ignored, because the rule's seating "holds no key" at
  an undecided seat, even though every plate was given.

Fix: pin one behaviour. The best is "a candidate seating whose
computed value differs from a given value is dropped, and the run
names how many were dropped; a run where every candidate is dropped
refuses with I-1's text". State that a seat of an undecided group has
a key in the run (its plate is given) but no value until a seating
places it. Add tests for `--try-seatings` with the correct values, with
another wallet's values, and with no values.

## Minor

**M-1. "A `verify` that passes does too" is false, and L18432 now
over-promises.**
L18412-L18414 say a passing `verify` holds every seat's key "since it
fails on a seat with none". `verify` with no `--keys` and no `--seeds`
passes after checking the card alone (`verify.rs` L629-649). On a
partly keyed card it holds no unkeyed seat's key. L18431-L18432
("`mr verify` prints it for every seat the card's Pubkeys TLV keys")
and the "seat @i (keyed by the card): sc:…" line (`verify.rs` L531-537,
printed before any key is read) then cannot be computed. That branch
also loses its JF6 s50 r1 M-1 check of a value at a keyed seat, which
now only warns.

Fix: replace "a `verify` that passes does too…" with "a `verify` run
given keys or seeds that passes does too; a `verify` of the card alone
holds every key only on a fully keyed card". Qualify L18431-L18432
with "on a fully keyed card, or when the run holds every seat's key".
Add the card-alone run on a partly keyed card to Build impact (2).

**M-2. The new fingerprint-mismatch refusal (§4, L8869-L8885) sends the
holder only to their seed line, and its fallback reads as nonsense.**
(a) The text says "their `mr verify` with their seed prints it on the
seed's line". `verify` takes no passphrase in the build (L17668), and
one of the two causes the text names is exactly a passphrase left out.
Such a holder reads the value on the device record's line, which is
the route L11966-L11970 and L17579-L17581 give. Add ", or, for a seed
with a passphrase, on their device record's line".
(b) When the run lacks another seat's key, substituting "a seat check
this run cannot compute without seat @<j>'s key" for "sc:<x>" gives
"compare its seat check at seat @<i>, a seat check this run cannot
compute without seat @<j>'s key, with the seat holder's". Give that
case its own clause instead: "its seat check needs every seat's key:
rerun with seat @<j>'s plate or seed, then compare…".

**M-3. "With the kit's other keys in place of that seat's plate"
(L12095-L12098, L17686-L17688, and the entry at L6507-L6510) cannot be
done as written.**
A kit holds no plate for a seat its own seeds fill. A `--keys`-only
run "with the kit's other keys" therefore leaves those seats empty,
and `verify` fails "no seed and no plate given". The sealed heir's
seat-key line and the other kit's plates are also in different kits.
Fix: "give the record form of the xpub on the heir's seat-key line to
`mr verify MR1_CARD --seeds <the kit's seeds> --keys <the kit's other
plates> <that record>`". Optionally say who brings the line to the
kit.

**M-4. `AG.UFP.forge`, one of F1's 116 cells (J8 L141), has no
resolution, and R7-5 keeps its pass.**
The entry counts F1 as 116 cells (L6426), and `AG.UFP.forge` is one
of them ("fingerprints compared, xpub not"). R7-5 (L17774-L17785)
treats any seat compared by fingerprint as compared, so a forged md1
(right fingerprints, another wallet's xpubs) compared with a
fingerprinted keyless card still ends with a bare "verify: passed".
By R7-1's own reasoning, a fingerprint beside an xpub is a label.
Fix: either qualify the pass when every compared seat is compared by
fingerprint while one side carries an xpub there ("…by fingerprint
only: the md1's xpubs at seats @… are not checked"), or record the
cell as out of scope with a reason, and drop it from the "116".

**M-5. The §1a note (L6950-L6953) is printed for kits whose values give
no test.**
The condition is "a kit that holds a seed and whose notes carry such a
value, but no card note". The test needs every other seat's key. The
creator's kit holds no mk1 plate (§5c), so its values for seats it
holds no seed for give no test unless the kit has the other keys
(seat-key lines, `mk encode` lines). Fix: add "and the keys of every
seat it holds no seed for (plates, seat-key lines or `mk encode`
lines)" to the condition. Otherwise the note's "with its plates"
claims a test the kit cannot run.

**M-6. Migration covers one-key values but not the default card's
kits, which now carry no values at all.**
L18422-L18426 and L6511-L6513 cover kit notes that carry one-key
values. On a card with fingerprints (the `create` default), a
pre-fold kit's notes carry no values, because they were never printed
there. Under R7-1 its kit run ends "only filled", and `member` and
`address` refuse every plate seat until the notes are printed again.
Fix: add one sentence: "kits of a card with fingerprints printed
before this fold carry no `--seat-check` values; their `member` and
`address` runs refuse each plate-filled seat until the kit notes are
printed again from the re-mint note". Add a test of a pre-fold
fingerprinted kit.

**M-7. A *default* without a reason, and a stale description of the
value.**
(a) L15206-L15210 (§7 `--seat-check`): "(*default*, journeys r7 R7-2,
as agreed with the fix-list thread, not yet built)" gives no reason.
Add ": a value keyed by the set id alone was the same in every wallet
of the template". The test-vector default (L18467-L18469) gives
provenance, not a reason; add ": an independent computation pins the
byte order".
(b) L11948 "<x> the seat check of the key the run was given" should be
"<x> the seat's seat check over the keys the run was given".

## Nits

**N-1.** L18480-L18481 say "with seats @1 and @2's keys swapped".
The vector `sc:4054-…` swaps whole entries (chain code and key).
Swapping keys alone gives `sc:6491-623e-6924-a804-d149`. Write "seats
@1 and @2's entries (chain code and key) swapped".

**N-2.** The erratum to the round-6 entry (L6503-L6506) covers L4967
to L4968 and L5040 to L5041. L5038-L5039 ("a seat check is a hash of
the seat's key, public data") is also superseded by R7-2. Add it to
the erratum.

**N-3.** R7-3 (L11873-L11882) does not say which line a
fingerprint-disputed seat prints when a matching `--seat-check` ties
it: "tied by `--seat-check`", or the disputed line? Pin one.

**N-4.** One matching value proves every seat's key (I-2), yet the
rules still need one value per untied seat. That is harmless, but say
it, or adopt the split, so a reader does not take the per-seat values
for independent checks.

**N-5.** §9 Q48 (L21097-L21099), "ties a seat only to the wallet whose
keys it was printed for": add "unless the note itself is forged (§7
`member`)", to match the honest "What it does not protect against" at
L18450-L18454.

## Author's doubts, judged

1. **Passphrase test (accept).** The leak cannot be avoided for any
   construction that stops F4. In a two-seat wallet whose other seat
   is the kit's own seed, the only thing in the kit run that tells
   wallet f from wallet o of the same template is the kit seed's key,
   because the card is template-only. So the value must depend on that
   key, and a value the run checks is then a test of the passphrase.
   An "exclude the kit's own seats" construction:
   - leaves F4 open in exactly that case;
   - makes values kit-dependent, so a holder's own value no longer
     equals the kit-note value without a mask carried in the flag;
   - only shifts the leak.

   The leak is new only on `--no-fingerprints` cards. Default cards
   already carry the same test, through the 32-bit fingerprint, under
   §1a. The chain gives the same test from the first deposit, so the
   real exposure is the pre-funding window. The fold files it under
   §1a's exception and prints a note. That is the right disposition,
   with M-5's narrower condition.
2. **Localization (Important, I-2).** A two-part value, preferably
   split within the same 20 hex digits, is better. See below.
3. **Deliberate attacker (honest).** L18450-L18454 say plainly that
   whoever holds the other seats' keys can compute a value, and that
   only the holder comparison catches it. The R7-1 core rule (a
   fingerprint confirms a seed, never a plate's or record's xpub) is
   sound on its own. It turns silent "confirmed" passes into untied
   seats, whose last line of defence is the holder comparison (§5c
   closing checklist). R7-2 only makes the kit-note value
   wallet-specific, against accidental or copied mix-ups. The
   remedies drop the bare `--origin-fingerprint <card fp>` line, which
   closes J8 repro 1 independently of the value.
4. **Feasibility (holds, with the gaps above).** See "Independent
   checks": M-1 (`verify` of the card alone), I-3 (`export`
   candidates), M-3 (sealed heir's route).
5. **Vectors (verified).** All reproduce, including the old r37 value.
6. **Completeness.** No remaining passage says that a fingerprint ties
   a plate's key: checked at L7131, L11186-L11198, L11455-L11462,
   L11663, L17325-L17340 and L17669, which all speak of seeds or the
   card's own TLVs. The open items are the stale refusal texts (I-1),
   L18431 (M-1), `AG.UFP.forge` (M-4) and the erratum (N-2). Build
   impact's caller list matches the code: `render.rs` L575, L767,
   L781 and L902; `seating.rs` L1564; `kits.rs` L2461; `verify.rs`
   L535, L577 and L644; `member.rs` L316 and L471; `create.rs` L2661.
   Its tests lack I-1's texts, I-3's candidates, M-1's card-alone run
   and M-6's pre-fold kit.
7. **Style.** Clean apart from M-7.

## Recommendation on the seat-check construction

Keep the R7-2 binding and the R7-1 core rule. Replace the single hash
with a **split value of the same length and form**,
`sc:<20 hex>` in five groups of four:

- the first 10 hex digits (40 bits): `SHA-256("mr1/sc-key" || set id
  || i || cc_i || key_i)[0..5]`, over this seat's key alone;
- the last 10 hex digits (40 bits): `SHA-256("mr1/sc-wallet" || set id
  || i || n || cc_j || key_j for j = 0..n-1)[0..5]`, over every seat,
  exactly as the fold now has it.

What it buys:

- **Binding is kept.** F4 (another kit's plate given with that kit's
  value) fails on the wallet part.
- **Localization is restored.** If the key part differs, the key at
  this seat is wrong. If the key part matches and the wallet part
  differs, a key differs at another seat, or the value came from
  another wallet's kit. The run can say which (I-1's texts), and the
  R7-1(d) forged heir record is pinned to the heir's own seat.
- **Strength is kept.** Both halves depend on (cc_i, key_i), so
  grinding one substitute key to match a given value still costs
  2^80. A substitute at another seat must also match that seat's own
  value.
- **Accidental mix-ups stay negligible**, at 2^-40 per half.
- **The surface does not change.** The flag syntax, kit-note layout
  and printed form are unchanged, so only the construction paragraph,
  the vectors and the refusal texts move.

The passphrase test remains, in the wallet half. That is inherent to
binding (doubt 1), and §1a's note covers it. If the split is not
adopted, keep the fold's construction, but I-1's texts must at least
stop naming the seat's own key, and the spec should say that one
matching value proves the whole key set (N-4).
