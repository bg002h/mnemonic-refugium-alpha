# REVIEW mr1 r21: r20 fold + Q24/Q12/Q23/Q8/Q6/Q31/Q37 rulings

Reviewer: adversarial single-agent review (Claude), 2026-09-28.
Scope: `git diff baca41e 339a6d7 -- design/SPEC_refugium_mr1.md` read in
context of the full spec at 339a6d7, against `REVIEW-mr1-r20.md`.
Owner rulings are taken as fixed. Deferred rotation work
(`DRAFT_refugium_rotation.md`) is out of scope.

Severity rule: **Critical** loses funds or makes recovery impossible in a
common setup; **Important** can lose funds, open a path early, make
recovery fail, or make two implementations derive different card bytes
or addresses; otherwise Minor or Nit.

External facts verified so far:
- rust-miniscript ff4732e `src/primitives/absolute_locktime.rs`:
  `MAX_ABSOLUTE_LOCKTIME: u32 = 0x7FFF_FFFF`, `MIN = 1`, accepted range
  inclusive. Spec claim correct.
- md-codec `varint.rs`: LP4-ext, max 2^29 - 1 (`l_high <= 15`), cost
  8 + b bits for b > 14 payload bits. md-codec `tree.rs`: `Body::Timelock`
  written as 32 raw bits. Spec claims correct.

(Findings appended below as the review proceeds.)
- BIP 379 (`scripts/factcheck/sources/bip-0379.md` and upstream):
  `after(n)` needs 1 <= n < 2^31. Correct.
- BIP 85 (upstream mediawiki): `m/83696968'/39'/{language}'/{words}'/{index}'`,
  English = 0, 12/18/24 words. The child flag's path is correct.
- md-codec `identity.rs`: `WalletDescriptorTemplateId` excludes the
  Fingerprints TLV (test `wdt_id_invariant_to_fingerprint_addition`);
  `WalletPolicyId` includes it. The `upgrade` (0, 0) check change is
  correct.
- Bundle entry sizes recomputed: card 2+32 = 34; `held` acct 0
  2+1+2+4 = 9; lettered 2+1+4+1+2+4 = 14; child 14+1+4 = 19;
  4+34+34+14 = 86 (18 symbols), 4+34+14 = 52 (11), 4+34+34+19 = 91 (19),
  4+34+19 = 57 (12). All correct.
- Varint cost of `delta_seconds` at 9,830,400 s (24 bits): 4+4+14+10 = 32.
  Correct.

## 1. r20 findings: status

| r20 | Status | Residue |
|---|---|---|
| I1 (hot child not seated/scanned) | **Fixed** for the creator's kit: child flag, parent's letter, child seating from bundle entry, vector. | New child-seating precedence defect (I1 below). |
| I2 (creator's kit underdetermined) | **Fixed**: one kit rule for every role, mandatory creator letters, refusals, three vectors. | The rule keys on letters, which breaks on M6's shared letters (I2 below). |
| I3 (`--hot-letter` with a hot seat) | **Fixed** in §7. | §10 still offers "or its letter" (M1 below). |
| I4 (fingerprints default) | **Fixed**: TLV on every card, independent of kits. | Unspecified when a seat's fingerprint is unknown (I4 below). |
| I5 (heir kit cannot restore bundle accounts) | **Fixed** in §1a and create's notes. | The new kit note advises handing a cold seed to the heir (I3 below). |
| M1 (`verify` vs kits) | **Fixed**. | — |
| M2 (carried run) | **Fixed** (§5 line ~1247). | — |
| M3 (sibling fallback) | **Fixed**. | — |
| M4 (hand-out warning) | **Fixed**. | — |
| M5 (`--hot-on`) | **Fixed**. | — |
| M6 (`upgrade` shared letters) | **Not effective**: contradicts the §5c D admission rule and the kit rule (I2 below). | |
| M7 (`--accept-12-word` per seed) | **Fixed**. | Nit N3. |
| M8 (storage rule) | **Fixed** (accepted exception, printed). | — |
| N1-N4 | **Fixed**. | — |

## 2. Findings

### Critical

None.

### Important

#### I1. Child seating runs before plates, so at an heir's or co-signer's kit speculative BIP-85 children displace the kit's own mk1 plates

**Where.** §5c "Recovery from seeds", **Child seats** (r20 I1): "When a
seat-map letter matches no given seed, seating first tries the
conventional BIP-85 children … (3) without either, every child with the
seat's letter … `export` scans each candidate as a separate labelled
seating … `member`, `address` and `verify` refuse and name the candidates
unless a given plate or record for that seat picks one", then "A letter
that neither a seed nor a child supplies takes its keys from mk1 plates".

**Defect.** Every seat an heir's or co-signer's kit supplies by plate is,
by construction, a seat-map letter that matches no given seed, so the
child search runs on it before the plate. Three problems:
1. Step (3) fires whenever the card has no bundle child entry and no
   Fingerprints TLV ("without either"), which is every
   `--no-fingerprints` card without a `--hot-child`. "Without either" can
   also be read as "when (1) and (2) did not decide", which makes (3) fire
   on **default** cards too. Ports will split on this.
2. A seed has 32 conventional children, so P(at least one child with a
   given letter) = 1 − (15/16)^32 ≈ 87 %. A plate xpub matches none of
   them, so it does not "pick one", and the text gives no rule that the
   plate then supplies the seat. The last sentence says plates apply only
   when no child "supplies" the letter.
3. Step (1) is not checked against the TLV before it "decides". Recovery
   verbs treat a fingerprint mismatch only as a warning (§4).

**Scenario.** `--role alice=creator:A,B,C --role bob=heir:H`,
`--no-fingerprints`, template 2-of-3 A,B,C plus heir H. Bob's kit holds
ms1 H and mk1 A, B, C. Alice dies. Bob runs
`mr verify --seeds H --keys <A,B,C plates>` as §6 tells him. About 87 %
of H's children sets hold a letter-A child, and likewise for B and C, so
`verify` refuses and "names the candidates" at almost every heir kit.
`member --for-spend --seeds H --keys …` refuses the same way. `export`
multiplies about 2 candidates per plate seat (8 or more for three plate
seats, 27 if the plate is also a candidate). With letter seatings and
`--try-seatings` it passes K! = 24 and refuses, so the heir has to raise
K for a kit that is exactly as `create` printed it. If a port does not
count the plate among the candidates, the correct seating is never
scanned at all.

Variant for step (1), on default cards: Bob also holds his own unrelated
seed A′ with letter A (letters are distinct only by advice, §5c). On a
`--hot-child A:24` card, (1) derives child 24/0 of A′. With probability
1/16 its letter equals the hot seat's letter K, so it "decides" seat K. K
is in every member's script, so every address is wrong. `export` warns
and, per §5c, scans both the seed and the plate, but `member --for-spend`
does not.

**Fix.** State the precedence normatively: (a) a seat for which `--keys`
supplies a plate is filled by the plate, and children are never tried
for it. The only exception is confirming a child that (1) or (2) named
against that plate. (b) With a Fingerprints TLV, a child candidate fills
a seat only if its fingerprint equals the seat's, in (1) as in (2), and
(3) never runs. (c) (3) runs only when the card has no TLV **and** no
plate or record for that seat was given. Add a vector: an heir kit,
`--no-fingerprints`, where H has children with letters A and B, and
`verify`/`member --for-spend`/`export` all seat A and B from the plates.

#### I2. r20 M6's shared-letter `upgrade` is blocked by the §5c admission rule (D), and the letter-keyed kit rule cannot express it

**Where.** §5c *Admission* (D): "Two placeholders with the same letter
must have resolved origin paths … of which neither equals the other
followed only by unhardened steps". §5c "`upgrade` of a funded wallet
whose seeds share a letter" (r20 M6). §5c kit rule: "a kit holds the ms1
plates of the letters its `--role` lists … and one mk1 plate for every
other seat". §5c "Recovery from seeds": "A letter that neither a seed
nor a child supplies takes its keys from mk1 plates".

**Defects and scenarios.**
1. **Decode refuses the card M6 promises.** The typical funded wallet to
   upgrade is a BIP 48 multisig, where every cosigner is at
   `m/48'/0'/0'/2'` on their own seed. Two of the three seeds share
   letter C (about 18 %). The seat map then gives two placeholders letter
   C at *equal* origin paths, which the admission rule refuses (D) with no
   upgrade exception. `upgrade` has to refuse (M6's promise is empty in
   the common case), or, in a port that implements M6 without re-running
   the decode rules, it issues a card that every decoder refuses. That
   card is engraved and unrecoverable. The rule's rationale (same letter
   means same seed, so equal paths mean the same key) does not hold when
   fingerprints tell the seeds apart.
2. **Kits cannot be expressed.** Alice holds C1 and Bob holds C2, both
   letter C: `--role alice=creator:A,C --role bob=cosigner:C`. By the
   letter rule both kits "hold letter C", so neither takes an mk1 plate
   for the *other* C seat. Alice's kit then lacks C2's xpub. An address
   needs every xpub, so if Bob's kit is lost, Alice's kit cannot derive
   any member, although her two seeds may satisfy the quorum. `create`
   also prints "seed C is in two kits: each copy is a theft target",
   which is false.
3. **Seating is per letter, not per seat.** At Alice's kit the letter C
   *is* supplied by a seed (C1), so the "neither a seed nor a child" rule
   never lets a plate fill seat C2, even if one were present.

**Fix.** (a) Admission: exempt same-letter placeholders whose Fingerprints
TLV entries differ. They are then different seeds, and the origin-path
rule is the ordinary per-seat one (a warning for `upgrade`, as today).
(b) Kits: let `--role` name seats (`@i`) or `letter#fingerprint` when a
letter is shared, and apply "one mk1 plate for every seat whose seed the
kit does not hold" per seat. (c) Seating: fill per seat. A seat whose
fingerprint matches no given seed of its letter falls through to plates.
Add a vector: a BIP 48 2-of-3 with two seeds of letter C at one path,
upgraded, with both kits.

#### I3. The new "cannot restore" kit note tells the owner to give an heir a cold seed, which can hand the heir a spending quorum today

**Where.** §7 `create`, r20 I5 note: "the cheap hot wallet <entry> has no
heir path and is not restorable from this kit: keep in it only what you
accept losing, or give this kit seed <letter>'s ms1 plate (the same for
every lettered or `held` entry on seeds the kit lacks)". With the r20 I1
change, a `--hot-child` entry's letter is the **parent's**, a cold seat.
§5c forbids listing the child's own letter in a role.

**Scenario.** An inheritance tier with a hot seat:
`tr(NUMS,{pk(@0),pk(@1),and_v(v:pk(@2),after(T))})`. Seat 0 is the
owner's cold seed A, seat 1 the hot seat from `--hot-child A:24`, and
seat 2 heir H. Roles are `alice=creator:A` and `bob=heir:H`, and the entry
is `A/24/0:86:0`. Bob's kit note reads "give this kit seed A's ms1
plate". If the owner follows it, Bob's kit holds A, which **spends every
member alone, today**, years before T. The heir branch's lock is void.
In a 2-of-3 A, B, C with heir H, the same advice puts a cold key in the
heir's kit, so a thief of that kit needs only one more key. The same
advice is printed for a lettered `A:84:0` account on a cold seed. There
is no safe alternative: the child cannot be listed in a role, although
the child's words alone would be enough for the cheap wallet.

**Fix.** Never suggest a seed that fills a cold seat. For a child entry,
allow the heir's role to list the child *as a child* (`heir:H,A/24/0`,
giving an ms1 plate of the child only, which no cold seat uses), and
suggest that. For a lettered entry on a cold seed, print only "not
restorable from this kit: this account has no heir path". Run the
hot/cold and same-seed guardrails over each kit's seed set: refuse a
non-creator kit whose seeds satisfy any path that is open at the tip.

#### I4. The fingerprints default is undefined when a seat's master fingerprint is not known at `create`/`upgrade`, so ports write different card bytes

**Where.** §7 `create`: "The Fingerprints TLV is written on every card …
each seat's master fingerprint, from the records, plates or seeds". §5c:
"The decision depends on no kit and no role, so two ports given the same
inputs write the same bytes". §4 lets mk1 plates be minted without an
origin fingerprint ("privacy-preserving"). `upgrade` takes keyless md1
cards with a seating witness and plates.

**Scenario.** `upgrade` of a funded keyless md1 whose co-signer plates
were minted without fingerprints, with no seeds given. Or `create` with a
co-signer's key given as such a plate. No source gives that seat's
fingerprint. Port 1 refuses. Port 2 writes a sparse TLV for the other
seats (md-codec's TLV is per-index and sparse). Port 3 omits the TLV.
These are three valid cards with different P, set id, digest and policy
id. Port 2's card then fails step (2) of child seating and the
"every seed-supplied seat confirmed" rule for that seat. The r20 I3
problem reappears for every fingerprint-less key, not just the hot
seat.

**Fix.** Make it normative. Either `create`/`upgrade` refuse without a
fingerprint for every seat ("seat <i>: no master fingerprint known: give
its device record or seed, or `--no-fingerprints`"), or the TLV covers
exactly the seats with a known fingerprint and the spec says which verbs
treat a missing entry how. The first is simpler. Add a vector.

### Minor

- **M1. §10 was not updated for r20 I3/I1/I5.**
  - **Where.** §10 "The hot seed serves twice": "it takes the hot seed (or
    its letter, or BIP-85 child 0 …)", "named in the bundle list by X's
    letter", and nothing about the heir kit.
  - **Defect.** `--hot-letter` is now refused with `--hot` (§7). A child's
    entry carries the parent's letter (`A/24/0:86:0`). The cheap wallet is
    not restorable from an heir's kit (§1a).
  - **Scenario.** An owner reading the tiers guide runs `create --hot @3
    --hot-letter M` and gets the refusal. A port author who follows §10
    writes `K:86:0`, which is a different card byte and a wallet that no
    kit can scan.
  - **Fix.** Replace "or its letter" with "or, with no hot seat, only its
    letter for a later cheap wallet". Say "by X's letter, or for a child
    by the parent's letter, length and index". Add "no heir path: not in
    an heir's kit (§1a)".

- **M2. §3 makes "every `D_time(e)` at most 0x7FFF_FFFF" a decode rule, while §5 makes it per-member validity.**
  - **Where.** §3 time-field paragraph: "every time deadline value
    `D_time(e)` and every time `after()` of a member at most 0x7FFF_FFFF
    … is a decode rule (D, §4); `mr` refuses anything above it". §9 Q37:
    "`mr` still refuses any … time deadline". §5: members past the range
    are *invalid* and skipped, and a card is refused only when epoch 0 is
    invalid.
  - **Scenario.** For any positive Δ, `D_time(e)` eventually exceeds
    2³¹ − 1. A port that reads §3 literally refuses **every card with a
    time delta**, so an heir cannot decode an engraved time-based card.
    Another port follows §5. The two ports then disagree on the validity
    of the same card.
  - **Fix.** In §3 and Q37: "a time value above 0x7FFF_FFFF makes that
    member invalid (§5); `anchor_time` above it, or any member of epoch 0
    above it, is refused (D)".

- **M3. `verify` and `member`/`address` disagree on two given seeds with one letter.**
  - **Where.** §7 `verify` fails "on two seeds for one used letter that
    no fingerprint tells apart". §5c "`member`, `address` and `verify`
    refuse", with the exception only when "the TLV gives the seats of
    that letter **different** master fingerprints".
  - **Scenario.** A default (`create`) card with TLV. The heir gives seed
    A and an unrelated seed A′ with letter A. Only A matches the seat
    fingerprint, so `verify` passes (the fingerprint tells them apart).
    `member --seeds A,A′` refuses. Ports implementing either text differ.
  - **Fix.** With a TLV present, seat every lettered seat by fingerprint
    in every verb (a seed matching no seat is extra). Then the r19 M8
    candidate scan is needed only on cards without a TLV. That also
    makes the M6 exception a special case of this rule.

- **M4. Stale "policy id unchanged" beside the new `upgrade` rule.**
  - **Where.** §7 `upgrade`: "The policy id and stub are computed over
    the canonical form, so they are unchanged". A few lines earlier the
    text says that the policy id changes when `upgrade` adds fingerprints,
    which it now does by default.
  - **Scenario.** A port checks policy-id equality and refuses every
    default upgrade of a fingerprint-less md1. Owners are also not told
    that every existing mk1 plate must be re-minted with its origin
    fingerprint, since §4 says a card declaring fingerprints cannot be
    seated from fingerprint-less plates, and `verify --keys` fails on
    them.
  - **Fix.** "The template id and keyless stub are unchanged; the policy
    id changes exactly when fingerprints are added", and have `upgrade`
    print "re-mint every mk1 plate with its origin fingerprint" whenever
    it adds the TLV.

- **M5. The kind-2 grammar makes the child flag look conditional.**
  - **Where.** §3 bundle list: "a 4-bit seed letter (§5c): a letter the
    card's seat map uses, …, or the letter of a seed that fills no seat
    on this card, such as a Lightning seed, followed by a 1-bit child
    flag".
  - **Defect.** The sentence can be read as "the child flag follows only
    a no-seat letter", or as "it also follows `held`". Only the size
    figures (`held` 9, lettered 14) show that it follows every letter and
    never `held`. This is wire format.
  - **Fix.** Give the layout as a list: `kind(2) | held(1) | [if held=0:
    letter(4) child(1) [if child: len(1) index(4)]] | purpose(2) |
    account(varint)`.

- **M6. Stale "every entry covers its children" after the child flag.**
  - **Where.** §7 `create` `--bundle-account` paragraph ("every entry
    covers its seed's conventional BIP-85 children"). §9 Q25 still asks
    "whether a bundle-list kind should name a BIP-85 child's account",
    which the child flag now does, within the convention. §9 Q34 still
    says "by X's letter".
  - **Fix.** "every entry without the child flag covers …". Update Q25
    to "a child outside the convention still needs kind 3" and Q34 to
    add "for a child, the parent's letter, length and index".

- **M7. The role refusal "a letter a role lists that no seat uses and no bundle entry names" refuses seeds covered by `held`.**
  - **Where.** §5c kits by role.
  - **Scenario.** A Lightning seed L, covered by `--bundle-account
    held:84:0` because its letter is not to be tied to the card, is
    listed as `creator:A,B,L` so that its ms1 plate goes in the kit.
    `held` names no letter, so `create` refuses. Dropping L from the list
    means no kit lists the seed at all.
  - **Fix.** Count a `held` entry as naming every listed letter, or refuse
    only when the list has no `held` entry.

- **M8. The hot/cold guardrail does not say whether a hot child counts as its parent.**
  - **Where.** §5c same-seed guardrail: "A BIP-85 child counts as the
    same seed as its parent". The hot/cold guardrail refuses "a template
    in which one seed … sits both on a single-key path whose opening time
    is under the short-delay threshold … and inside any multi-key
    quorum".
  - **Scenario.** `--hot-child A:24` with A in the 2-of-3. A port that
    carries the child-equals-parent identity into the hot/cold guardrail
    refuses every `--hot-child` whose parent is a cold quorum seed, which
    is the normal use. Another port accepts it. That is correct, since the
    hot device holds only the child and its compromise does not reveal A.
  - **Fix.** State that for the hot/cold guardrail the child is its own
    seed (its letter and fingerprint), and that the same-seed guardrail's
    identity applies only to cold seats. Add the `--hot-child` vector's
    pass verdict.

### Nit

- **N1.** §3: "one bit less from 2²⁴ s up". The fixed field saves 1 bit at
  25 payload bits and more above that ("at least one bit less").
  A delta below 2²³ s, which only `--small-delta` allows, costs
  fewer bits as a varint (8 + b bits for b ≤ 23), so the fixed field costs
  more there. Harmless, but the sentence should say so.
- **N2.** §7 `upgrade` synopsis carries `--min-deposit`, but §9 Q24 and §6
  list it on `create`, `member` and `address` only. Add `upgrade` to Q24 or
  drop it from the synopsis.
- **N3.** `--accept-12-word <n>` is keyed by position in `--seeds`, but
  duplicates are merged "before any letter test". Say which position
  counts when the same 12-word seed is given twice (either one, say).
- **N4.** §5c: "an heir that lists every seat's letter is refused". With a
  `--hot-child` seat an heir that lists every cold letter holds every
  seed (the child through its parent) but is not literally refused. Say
  "every seed, counting a child seat as held through its parent".
- **N5.** §7 `upgrade`: "this card seats seats <list> by fingerprint"
  reads as a typo. Use "on this card, seats <list> are seated by
  fingerprint".
- **N6.** §7 `export --heir-file`: "not part of any kit by default" implies
  a non-default. No flag adds it to a kit, so say "never part of a kit".
- **N7.** §5c `--hot-on <set-id>`: say what form of set id is accepted (the
  full id, or the 32-bit prefix a bundle entry uses) and that the
  sibling collision rule still applies, since the same hot seed at the
  same seat and round on both cards is one key and is refused ("bump the
  round").
- **N8.** §1a `create` note for kits with seeds, and §5c `create` refusal
  "no kit holds seed <letter>": say explicitly that a `--hot-child`
  seat's letter is exempt, since it can never be listed.

## 3. Checks that passed

- Header parse: the 32-bit time fields are read at a fixed width where
  varints were, and every later field is still sized by earlier ones. The
  set-id and canonical rules need no change (a fixed field has no
  non-minimal form). The anchor lower bound is still a D rule.
- `D_k(e)` in 64-bit: e < 2²⁸ (index limit ⌊2²⁸/S⌋ − 1) and Δ < 2³², so
  e·Δ < 2⁶⁰. Correct.
- Q23 (11 … 31, decode refuses 0 … 10, `create`/`upgrade` refuse below
  11), Q12 (add-wait blocks only; §5a table says block-based `older`),
  Q6 (2016 blocks, converted at the open test's 11-minute side), Q8
  (optional `--heir-file`, privacy print, not in kits), Q24
  (`--min-deposit`, writes nothing), Q31 (default refusal) and Q37 (both
  kinds, heights default, 32-bit fields, 0x7FFF_FFFF bound) are
  consistently reflected in the body, the synopses and §9. No place
  contradicts an owner ruling, apart from the stale texts in M1 and M6
  and the decode-rule wording in M2.
- The r20 I1 vector (`--hot @3 --hot-child A:24 --seeds A,B,H`, seat map
  `A,B,H,K`, entry `A/24/0:86:0`; `export --seeds A,B,H` and `--seeds A,B`
  plus plate H) is consistent with the kit rule (Alice lists A, so K is
  held and no mk1 K) and with seating step (1).
- The kit-rule vectors (creator:A,B vs creator:A,B,H; helper with three
  plates; identical card bytes) are consistent with the TLV default.
- `--fingerprints`, `--hot-letter` with `--hot`, and the co-signer
  default are gone from every synopsis and rule, except the §10 residue
  (M1).

Critical: 0, Important: 4, Minor: 8, Nit: 8
