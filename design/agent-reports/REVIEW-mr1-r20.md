# REVIEW mr1 r20: kits by role, seat map always, hot seat, r19 fold

Reviewer: adversarial single-agent review (Claude), 2026-09-28.
Scope: `git show HEAD` (0ee3802 "Fold r19 findings and owner rulings:
kits by role, hot seat") on branch `claude/project-thread-4lxmv5`, read in
context of `design/SPEC_refugium_mr1.md` and against
`REVIEW-mr1-r19.md`.

Severity rule used: **Important** only if the finding can lose funds, open
a path early, make recovery fail, or make two implementations derive
different card bytes or addresses. Everything else is Minor or Nit.


## 1. r19 findings: status

| r19 | Status | Where it landed / residue |
|---|---|---|
| I1 (minting check never compares seeds with keys) | **Fixed for the creator**, with residue | §5c "Checking the letters", §6 "Unengraved sets", §7 `verify`: always `--seeds … --keys`, `--seeds` alone fails unless fingerprints confirm every seed seat. A per-seat Fingerprints TLV also catches a swapped map. Residue: `verify`'s own pass/fail rules now contradict kits by role (M1 below). |
| I2 (routine `--accept-unconfirmed-seeds`, wrong passphrase at `address`) | **Partly fixed** | Records confirm seats; signer-screen check added. The fingerprints default is keyed on "no plate in *any* kit", which does not cover the creator's own hand-out, so the r19 scenario recurs whenever any other kit holds plates (I4 below). |
| I3 (`--hot-child` length) | **Fixed** | `--hot-child <letter>:<12|24>`, path printed, parent required in `--seeds`. The same edit moved the bundle entry to the child's letter, which breaks recovery (I1 below). |
| M1 (carried run is not an md1 card) | **Fixed**, one residue | §3 Layout and §4 `member --as md1` reworded, vector added. §5 line 1148 still calls it "its embedded md1 card" and suggests engraving it (M2 below). |
| M2 (round bound 2²⁹) | **Fixed** | §3 rule and vector (16,777,216). No stale 67,108,863 remains. |
| M3 (passphrase target, duplicate seed) | **Fixed** | §5c: positional `--passphrase <n>=`, letter form only when unique, merge before letter tests. Nit N3 for `--hot-seed`. |
| M4 (network) | **Fixed** | §7 network paragraph, set-aside hint, Pubkeys warning, §3 upgrade note. |
| M5 (`member` mixed seeds and plates) | **Fixed** | §5c and §7 `member`: plates supply, records only confirm. |
| M6 (guardrail letter, seed count) | **Fixed** | child's own letter compared; seed count paragraph. |
| M7 (117 bits, overridable refusal) | **Fixed** | `--accept-12-word`. Scope issue in M7 below. |
| M8 (`export` collisions) | **Fixed** | candidate seatings, bound 324 checked (3·3·3·3·2·2), multiplied into the K! bound. |
| N1–N5 | **Fixed** | line 1992, §3 canonical rule, Q31, §3/Q36 API list, §5c "a seed change needs new rounds". |

## 2. Header parse with eleven flags

Checked and **sound**. Flag order: delta ×2, anchor ×2, horizon,
successor, preset form, own-wallet, bundle list, path convention, rounds
(11). Fields follow in flag order; the seat map moved from "when flagged"
to "always", immediately after the own-wallet field, as m (5 bits) then
4m bits. Every variable field is still sized by something read earlier
(rows by U and S, own-wallet by S, seat map by m, bundle list by its
count and kinds, rounds by its count). The rounds-without-convention
refusal still fires on reading the rounds flag, since the convention
flag precedes it. m ≠ n and "seat not below n" stay deferred to after the
payload. The set-id rule dropped "seat-map flag cleared" and still omits
m and the seat map, so the re-encoded header remains deterministic. No
rule anywhere still reads or clears a seat-map flag (Q1's note is
updated). The header parses in one pass.

## 3. Findings

### Important

#### I1. A `--hot-child` hot seat and cheap wallet cannot be recovered from seeds: nothing seats or scans a child by its own letter

**Where.** §5c "Hot seed from a BIP-85 child" (the child's own letter is
"the hot seat's letter on the seat map and in the bundle entry"); §7
`create --hot` ("X's letter (for a child, the child's own letter) fills
the hot seat … bundle entry `X:86:0`"; "one ms1 plate for the hot seed
(none for a child, whose parent's plate restores it), and the hot seat's
mk1 plate in every kit that does not hold X"); §5c "Recovery from seeds"
("each seat `@i` takes the seed of its letter"); §7 `export` ("for a
letter, every given seed with that letter" and its children).

**Scenario.** Cold seeds A, B (creator) and H (heir). The owner runs
`create --hot @3 --hot-child A:24 --seeds A,B,H …`. The 24-word child of
A has word 1 in block K, so the seat map is `A,B,H,K` and the bundle
entry is `K:86:0`. The creator's kit holds ms1 plates A, B, H and, per
the text, no plate for the child and no mk1 plate (the creator "holds"
X through its parent, and the creator's kit has "no mk1 plate").
1. The creator (or whoever inherits the creator's kit) runs
   `mr export --seeds A,B,H`. No given seed has letter K, so seat 3 has
   neither a seed nor a plate. An address needs every xpub, so **no
   member of the card can be derived**, although A and B alone satisfy
   the owner's path.
2. The `K:86:0` entry is derived from "every given seed with letter K":
   none. Entry K covers K's children, not A's. The cheap hot wallet at
   `m/86'/0'/0'` of A's child is **never scanned**; `export` prints
   "none when no seed has it". The printed text "(or its BIP-85 child's
   words, index i)" shows the intent, but the rule no longer reaches it.
   Before this fold the entry carried the parent's letter precisely so
   that it covered the child (r19 M6 asked only which letter the
   *guardrail* compares, not to move the entry).

**Fix.** Pick one and state it normatively:
- Keep the child's letter for the guardrail and the seat map, but write
  the bundle entry with the **parent's** letter (`A:86:0`, which covers
  A's children at index 0), and make seating try, for a seat-map letter
  with no given seed, each given seed's 32 conventional children whose
  letter matches (deterministic: at most 16 × 32 candidates, same
  collision handling as M8). Or
- require an ms1 plate for the child in the creator's kit (drop "none
  for a child") and an mk1 plate for the hot seat in every kit that does
  not hold the **child's** plate, the creator's included.
Add a vector: `--hot-child` card, `export --seeds <parent,…>` finds both
the hot-seat member and the `m/86'` account.

#### I2. The creator's kit is underdetermined: "every seed" versus the co-signer default, so a creator's kit can miss an xpub, and ports disagree on whether the Fingerprints TLV is written

**Where.** §1a ("Only the creator's kit holds every seed"); §5c kit list
("**creator**: every seed (ms1 plates) and the card; no mk1 plate") and
the *(default)* paragraph right after it ("When a co-signer holds a seat,
the creator does not hold that seat's seed, so the creator's kit also
takes an mk1 plate for each co-signer seat"); the principle sentence
"every kit **other than the creator's** carries an mk1 plate for each seat
whose seed it lacks"; `--role <name>=<role>[:<letters>]`; the
fingerprints default ("when some seat has no mk1 plate in any kit").

**Scenario A (recovery fails).** `--role alice=creator:A,B
--role bob=heir:H`, where Bob generated H on his own device and gave
Alice only his record (the normal case for an heir with a signer).
Every rule as written gives Alice's kit "every seed … no mk1 plate": the
co-signer default does not cover an heir, and the principle sentence
explicitly exempts the creator. Alice's kit then holds no key for H.
Bob's house burns: nobody holds H's xpub, so no address of the set can be
derived, and Alice's own 2-of-2 path (or her A+B path) cannot be found or
spent, although her keys suffice.

**Scenario B (two ports, two card bytes).** Same roles. Port 1 reads
"creator: every seed" literally: H has a plate in no kit (Alice holds H,
Bob holds H), so the fingerprints default fires and the Fingerprints TLV
is written. Port 2 applies the general principle "a kit carries plates
for seats whose seed it lacks" to the creator too (Alice lacks H): H has
a plate in Alice's kit, A and B in Bob's, every seat is plated, so no TLV.
Different P, set id, digest and (0, 0) policy id from identical inputs.

**Judgment on the folder's co-signer default.** It is **correct and
necessary** (an address needs every xpub, and the creator cannot hold a
co-signer's seed), and it keeps "never store an mk1 plate with its own
seed" by construction. But it should not be a *default* (the alternative
is an unusable kit), and it is too narrow: it must cover **every** seat
whose seed the creator's kit does not physically hold, whatever that
participant's role (heir-generated seeds, the `--hot-child` seat of I1, a
`--hot-letter` seat of I3).

**Fix.** Replace the kit list and the default with one normative rule
applied to every kit, the creator's included: *a kit holds the ms1 plates
of the letters its `--role` lists, and one mk1 plate for every other
seat*. Make the creator's letters explicit (`creator:<letters>`,
mandatory, or "every letter no other role lists"), and state whether an
heir's or co-signer's letter may also appear in the creator's list (a
seed the creator made and gave away). Then the fingerprints default,
which depends on the plate set, is a function of the `--role` inputs
only; add a vector with creator + heir-held seed, with and without the
creator also listing H.

#### I3. `--hot-letter` is incompatible with a hot *seat*: the seat's key, fingerprint and plate do not exist at `create`

**Where.** §7 `create --hot`: "or, for a seed made later, from
`--hot-letter <letter>` … `create` prints 'hot seed not checked: check its
first address with `mr export`'". This wording was written for the old
separate hot wallet, which lived outside the template. Now X fills a
template seat.

**Scenario.** The owner runs `create --hot @3 --hot-letter M` intending
to buy a phone wallet later.
1. `create` has no key for seat 3. It cannot derive the (0, 0) member,
   print any address, mint seat 3's mk1 plate, or compute X's master
   fingerprint for the Fingerprints TLV that the fingerprints default
   requires "for every seat". One port refuses; another writes the TLV
   for the other seats only, or omits it: different card bytes.
2. If it issues the card anyway, the phone later generates a random seed
   whose word 1 is in block G, not M (the device picks word 1; only
   Specter DIY can fix it, §5c). Seating by letter then never fills seat
   3 from seeds, and the creator's kit (which "holds X", so no mk1 plate)
   derives nothing. Funds deposited via plates minted from the phone's
   record are unrecoverable from the creator's kit.

**Fix.** Refuse `--hot-letter` together with `--hot @j` (X must exist at
`create`, like every other seat's key), or drop `--hot-letter` entirely
now that the hot seed always fills a seat. If kept, `create` must take
the hot seat's key as `--keys @j=` like any seat and check its letter
against the seed later with `verify --seeds … --keys`.

#### I4. The fingerprints default does not cover the creator's own hand-out, so r19 I2 recurs in the common case

**Where.** §5c "Fingerprints by default where nothing else confirms":
"when some seat has no mk1 plate **in any kit** … `create` writes the
Fingerprints TLV". §5c "`member` and `address` with `--seeds`": every
seed-supplied seat must be confirmed by a fingerprint, a plate given, a
record given, or a funded witness.

**Scenario.** `--role alice=creator:A,B --role carol=cosigner:C`. Carol's
kit has plates for A and B; by the co-signer default Alice's kit has a
plate for C. Every seat has a plate in some kit, so **no Fingerprints
TLV** is written, silently (the `--no-fingerprints` message is printed
only when the owner opts out). Alice, at her kit, runs
`mr address --seeds A,B --keys <C plate>`: seats A and B are
seed-supplied and have no plate in her kit, no fingerprint and no
witness before the first deposit. Unless she kept the device record
files (nothing tells her to in this case), she must pass
`--accept-unconfirmed-seeds`, which becomes routine exactly as r19 I2
described. The signer-screen step covers the first address only. On a
later deposit she mistypes A's passphrase: `address` derives a valid
address from wrong keys, and those funds are unspendable. The same holds
for any set with a helper kit (every seat plated).

**Fix.** Key the default on the kit that hands out addresses: the
creator's kit never holds a plate for a seat whose seed it holds, so the
condition is always true, and the TLV should be written **by default on
every card**, with `--no-fingerprints` printing "nothing on the card
confirms seats <list>: keep the device records with the creator's kit".
Alternatively, require the device records as part of the creator's kit
and make `create` say so for every seat the creator's kit holds by seed.
Either way, the confirmation available at hand-out must not depend on
plates stored in someone else's kit.

#### I5. The cheap hot wallet and every lettered or `held` bundle account are not restorable from an heir's kit, although §1a lists them as restored

**Where.** §1a "Restored: … the cards and accounts the card's bundle
list names (§3), including the set's cheap hot wallet"; §5c kits by role
("Only the creator holds every seed; the heir never does"); §7 `create
--hot` ("one ms1 plate for the hot seed … and the hot seat's mk1 plate in
every kit that does not hold X").

**Scenario.** Creator Alice (A, B, hot seed X), heir Bob (H). The heir's
kit holds H's seed, the card and mk1 plates for A, B and X's Refugium
seat. The bundle list has `X:86:0` (the cheap hot wallet) and perhaps
`L:84:0` (a Lightning seed). Alice dies. Bob runs `mr export --seeds H
--keys <plates>`: the kind-2 entries X and L have no given seed with
their letter, so `export` prints "none"; no xpub at `m/86'/0'/0'` of X is
anywhere in his kit, so he cannot even see that balance, let alone spend
it. The cheap wallet is a plain key path with no heir branch, so its
funds are lost with Alice's kit, contrary to §1a. Under the retired
single-owner model the heir held every seed, so this is a regression of
this fold, not an old limit.

**Fix.** State it and let the owner choose:
- §1a: "restored from the kit that holds the entry's seed; an heir's kit
  restores only accounts on the heir's own seed";
- `create --hot` prints "the cheap hot wallet has no heir path and is not
  in the heir's kit: keep in it only what you accept losing, or give the
  heir X's ms1 plate" (the same for every lettered or `held` entry whose
  seed no heir kit holds), and optionally offers an mk1-style account
  xpub plate so the heir can at least see the balance.

### Minor

- **M1. `verify`'s seed rules contradict kits by role, so the mandated
  per-kit check cannot pass, and the creator's check can pass with a seed
  seat unconfirmed.**
  - **Where.** §7 `verify`: "fails when a seat-map letter has no seed";
    "with `--seeds` and `--keys`, it also fails when a seed does not
    derive the plate's xpub for a seat it fills". §6: "each heir and
    co-signer runs it at their kit with their own seed", with
    `--keys <records or plates for every seat>`.
  - **Scenario.** Bob runs `verify --seeds H --keys <plates A, B>` at
    his kit. Letters A and B have no seed, so `verify` fails, although
    the kit is exactly as `create` printed it. Alice's minting check with
    a co-signer fails the same way (she has no seed C). Owners learn to
    ignore the failing gate. Conversely, nothing makes `--seeds --keys`
    fail when a seed-supplied seat has no key to compare with (Bob's own
    seat H: his kit can never hold H's plate), so it passes unconfirmed.
  - **Fix.** With `--keys`, a letter may be supplied by a plate instead
    of a seed (as M5 did for `member`); fail only on a letter with
    neither. Fail when any seed-supplied seat is confirmed by neither a
    key nor a fingerprint, and print which. Tell heirs and co-signers to
    bring their device record, or rely on the TLV (I4).

- **M2. §5 still calls the carried run "its embedded md1 card" and
  suggests engraving it (r19 M1 residue).**
  - **Where.** §5, epoch-less card with S = 1, line 1148: "member (0,
    0), which is its embedded md1 card: `create` … suggests engraving the
    md1 card instead".
  - **Scenario.** `create` always sets the path convention, so the
    carried run is the path-less P. A port prints that run as the md1
    card to engrave; for `wsh(sortedmulti(…))` it decodes as BIP 48 paths
    and mints wrong plates, as r19 M1 showed. Engraving an md1 instead
    also drops the seat map, which kits by role now rely on.
  - **Fix.** "…which is the (0, 0) md1 card of P⁺ (§3); `create` prints
    that card, not the carried run, and says an md1 alone loses the seat
    map".

- **M3. The sibling fallback's parenthetical is backwards.**
  - **Where.** §7 `create` sibling question: "(seed letter, origin path)
    when both carry seat maps (every `mr1` card does, §5c, so this
    fallback is for an md1 sibling)".
  - An md1 card never carries a seat map, so the fallback applies to
    every `mr1` sibling and to no md1 sibling. A port that follows the
    text skips it for `mr1` siblings and refuses "cannot tell" on every
    keyless sibling. Fix: "so for an `mr1` sibling this fallback always
    applies; an md1 sibling needs fingerprints or `--sibling-keys`".

- **M4. Nothing warns at hand-out that the hot path is open.**
  - **Where.** §5c hot seat: "The card does not mark which seat is hot,
    so only `create` (and `upgrade`) can give this warning; it goes into
    the kit notes." §6's per-call stderr print covers consented rows
    only.
  - **Scenario.** A template with an unlocked `pk(@X)` leaf. Years
    later the owner runs `mr address --slot 0` to receive a large cold
    deposit. No warning is shown, and a thief of the phone can spend it.
    The same holds for every relict whose hot-path `after()` has passed.
  - **Fix.** The hot seat need not be marked: `member` and `address` can
    print, for every **single-key** path that opens within the
    short-delay threshold of the tip, "key @i alone spends
    <now|after N days>". This is computable from the card alone.

- **M5. The cross-card hot guardrail refuses one hot device used as the
  hot seat of two sets, and its override also disables the real check.**
  - **Where.** §5c hot/cold guardrail: refuses, unless `--hot-cold-seed`,
    "a hot seed that fills a seat of any card given with `--sibling` or
    `--bundle-card`".
  - **Scenario.** Spending set and vault set, each with the same phone
    as hot seat X. Creating the second refuses, since the first card
    has letter X on a seat. The owner passes `--hot-cold-seed`, which also
    silences the case where X fills a **cold** seat of another sibling.
  - **Fix.** Let `--hot` name the sibling cards on which X is also the
    hot seat (for example `--hot-on <set-id>`), and keep the refusal for
    every other seat. Since the card does not mark hot seats, `create`
    prints the list for the kit notes.

- **M6. With the seat map mandatory and `--no-seat-map` gone, `upgrade`
  cannot take a funded wallet whose existing seeds share a letter.**
  - **Where.** §5c "two different seeds with the same letter" refusal,
    which `upgrade` inherits "exactly as in `create`".
  - **Scenario.** A 2-of-3 on three existing device seeds shares a letter
    about 18 % of the time (6 seeds: about 66 %). "Make a new seed" means
    new keys, so it is not an upgrade: `upgrade` has no path at all. The
    same hits a new set with a co-signer whose existing seed collides
    with one of the creator's letters.
  - **Fix.** State this as a v1 limit of `upgrade`, or admit a collided
    letter on `upgrade` only with the Fingerprints TLV written (which
    tells the two seeds apart) and seating that tries both (as M8's
    `export` already does for heirs).

- **M7. `--accept-12-word` is one flag for every seed, so the child
  exemption also lets chosen 12-word cold seeds through.**
  - **Scenario.** `--hot-child A:12` needs `--accept-12-word`. In the
    same run a 12-word cold seed with a chosen word 1 is accepted with no
    further prompt.
  - **Fix.** `create` derived the child itself, so it knows its word 1
    is random: exempt the `--hot-child` seed automatically, and keep
    `--accept-12-word` for seeds in `--seeds`, or make it
    `--accept-12-word <n|letter>`.

- **M8. The creator's kit breaks §1a's storage rule by construction.**
  - **Where.** §1a: keep a passphrase-protected seed's ms1 plate apart
    "from any card that carries its fingerprint". §5c: the creator's kit
    holds every ms1 plate and the card, and the fingerprints default
    (strengthened by I4's fix) puts every fingerprint on that card.
  - **Scenario.** A thief of the creator's kit gets an offline,
    per-guess 4-byte test of every seed's passphrase.
  - **Fix.** Either say that the creator's kit accepts this, since the
    card and seeds already allow an address test against the chain, or
    advise keeping the card copy in the creator's kit apart from the ms1
    plates. Print the chosen advice in the creator's kit notes.

### Nit

- **N1.** §5 note, line 1065: "together with an optional **seat map**".
  The seat map is no longer optional.
- **N2.** §7 `--try-seatings` test vector, line 2723: "a keyless card with
  no fingerprints or seat map". An `mr1` card now always has a seat map;
  say "given plates only (no seeds)".
- **N3.** §7 `create --hot-seed`: "with a passphrase as `--seeds` takes
  one". Passphrases are now keyed by position in `--seeds`, and the hot
  seed is not in `--seeds`. Name its own flag (for example
  `--hot-passphrase`) or say that its position is after the last
  `--seeds` entry.
- **N4.** §5c kit list: "creator: … no mk1 plate", which the next
  paragraph contradicts. It falls away under I2's fix.

## 4. Dangling references to removed flags

`--single-owner`, `--no-seat-map` and `--no-mk1` now appear only in the
fold-history block quotes (lines 32, 40–42, 113–114), which describe
earlier folds, and in the sentences that announce their removal (§5c
lines 1621 and 1697, §9 Q26). No synopsis, rule or vector still uses
them. "Single-owner" at line 3192 is plain prose about an inheritance
tier, not the flag. `--hot-wallet` survives only in the history note at
line 96. The only references to the removed optional seat map are N1 and
N2, plus the backwards parenthetical in M3.

## Counts

Important: 5 (I1 to I5). Minor: 8 (M1 to M8). Nit: 4 (N1 to N4).
