# REVIEW-mr1-r133 — the r132 fold: the purpose number frozen per version

## Scope

- **The fix.** I read commit e8514b51
  (`git diff 00b31a87..e8514b51 -- design/SPEC_refugium_mr1.md`) against
  every r132 item (I-1, M-1 to M-3, N-1 to N-6).
- **The design change.** The purpose number is now frozen per version:
  every release of version 0 writes 270028, and a decoder refuses any
  other value (*default*). The flag-clear refusal is back to 270028 only.
  `upgrade` writes the flag only for an md1 that is the convention
  written out at 270028. I grepped the whole spec for "270028", "purpose
  number", "any value", "release policy", "any purpose", "own purpose",
  "X'", "84'", "Pr", "Q35", "499", "provisional", "unregistered",
  "mainnet card", "not given", "fully keyed" and "kit notes", and checked
  the new *default* refusal against §7 `--network`, `member`, `address`,
  `member --for-spend`, the TLV paragraph, the kit notes and the status
  entry's Build impact.
- **Whole fold.** I swept `git diff 0d52029c..e8514b51` for anything
  Critical or Important.
- **Line lengths.** I checked every line the whole fold added.
- **Owner quotes.** I compared them byte for byte (the curly apostrophe
  in "it’s" included) between the status entry, §3, §7 and Q35.
- **Line numbers** are those of the spec at e8514b51. The status block
  before the new entry is history and is not counted.

## r132 verdicts

| Item | Verdict | Notes |
|------|---------|-------|
| I-1 | resolved | The *default* refusal is in §7 `--network` (L10337-10350), the retirement text is reworded, and Build impact (3) carries the refusal and its vector. The new rule raises M-2, M-3 and N-3 below. |
| M-1 | resolved | The *default* marker is in §7 (L10334-10336) and in the status entry (L3610-3611). Q35 now says "needed" and quotes the owner (L14643-14645). |
| M-2 | resolved | Option (a) was taken, and goes further: the decoder refuses any value other than 270028 (L4688-4694). The kits' re-mint note now holds in every release. See M-1 below. |
| M-3 | resolved | Moot: the X range is reverted to 270028 (L4752-4755). Core's `m/0'/0'/0'` and elided BIP 44/49/84/86 origins can no longer match. `m/Pr'/1'/…` became `m/270028'/1'/…`. The 84 vector now keeps its path (L4775-4776). |
| N-1 | partly | The six listed lines are reflowed. The fix's own L3600 is 102 characters, and several reflows leave one-word lines (N-1 below). |
| N-2 | resolved | §5b and §3 are fixed. §5b dropped "at most" (N-4 below). |
| N-3 | resolved | All five places are fixed. The sibling-scope wording is ambiguous (N-4 below). |
| N-4 | resolved | The attribution is restructured (L4677-4683), and "frozen per version" moved to the body (L4694-4696). |
| N-5 | resolved | The flag-clear clause is added, the parenthesis moved and `NetworkNotGiven` named (L3619-3633). |
| N-6 | resolved | The warning retirement is scoped to "every release of the card's version" (L10332-10333). Q35's unscoped sentence is removed. |

## Consistency checks (all hold)

- **Every place agrees on the freeze.** These all say that version 0
  writes 270028 and refuses any other value:
  - the status entry (L3605-3607, L3625-3627);
  - §3 Purpose number (L4688-4696);
  - Cards without the convention (L4752-4766);
  - Versioning (L4843-4845: "its value 270028");
  - `create`'s key prompt (L10793);
  - the sibling scope (L11036-11037);
  - `upgrade` (L11817-11819);
  - Q29, Q35 and Mandatory follow-ups (L14607, L14642, L14757).

  No "any value", "release policy", "any purpose", "md1's own purpose"
  or "X'" leftover remains. "499" appears only as history (L4702-4703,
  L4759, the status entry).
- **Uniqueness holds.**
  - A flag-set card has exactly one Pr (270028) and one c per network.
  - A flag-clear card at `m/270028'/c'/(32·r_i + i)'` is refused.
  - A flag-clear card at any other purpose (84, 499) cannot be written
    with the flag, so it is not a second encoding.
  - The rounds bound (32·r + i ≤ 2²⁹ − 1) matches the largest component
    a flag-clear md1 varint can carry, so no flag-clear card escapes the
    refusal through a round the rounds field cannot hold.
- **Set id and canonical rules.**
  - The purpose number is still in the set id header and the digest
    (L5151-5153).
  - Minimality still applies (L4545).
  - A truncated card is still refused naming the field (L4297, L4705).
- **Owner quotes.**
  - "we are unlikely … derivation paths" is identical in the status
    entry, §3 and Q35.
  - "270028 works for me, it’s bg002h, my bitcoin talk username in
    code." is byte-identical in the status entry and §3.
  - The 2026-10-04 23:58 quote (L10325-10329) is unchanged.
- **The kit notes name the network** (L11408-11409: "network: <net>;
  every `mr` command for this card takes `--network <net>`"), so the new
  refusal's "the network its kit notes name" points at something real.
- **Commands `mr` prints are not refused.** Every command `mr` prints
  names `--network` (L10351-10353), including `upgrade`'s sweep lines
  (L9757-9759) and `address`'s `mr current` lines.
- **Other verbs need no guard.** On a wrong-network TLV card,
  `member --for-spend` and `export` can only fail to find or sign coins.
  They cannot hand out an address that loses them, so leaving them out
  of the refusal is coherent with the TLV paragraph (L10373-10376).

## Critical

None.

## Important

None.

## Minor

### M-1. Under the freeze, the owner-ruled field carries no information in version 0, and the spec does not say so

- **Where:**
  - L4688-4699: "Every release of version 0 writes **270028** … and a
    decoder refuses any other value (D, *default*) … The card names its
    number where it is engraved, so the card and its seeds are enough to
    rebuild every key, and no registration is needed."
  - The status entry (L3605-3607).
- **Why:**
  - Within version 0 the field can hold one value only. A decoder must
    already know 270028 to accept it, and a later version is told apart
    by the version field anyway. So the field's 27 bits (about 6
    symbols on every card) record nothing the version does not.
  - "the card and its seeds are enough to rebuild every key" was true
    before the field existed: the version frozen 499 or 270028 in the
    same way. Its real gain is narrower: a later version can change the
    number without a layout change, and the spec text names the number
    next to the field.
  - The owner tapped "On the card" when choosing between the number on
    the card and the whole scheme on the card. The reading that the
    card, not the release, decides Pr was r132's option (a) premise. The
    fold has replaced it, by *default*, with a checked constant.
  - The refusal itself is needed: once the flag-clear refusal is limited
    to 270028, admitting 84 under the flag would bring back two
    encodings. So the choice is between admitting any value with the
    generalized refusal (r132's world, with its M-3 cost) and a constant
    field. The spec should present that as a choice the owner can
    revisit.
- **Fix:**
  - After "no registration is needed" (L4698), add: "In version 0 the
    field holds one value, so it adds nothing a decoder does not already
    know; it is kept so that a later version may write another number
    without changing the layout (*default*: admitting any value would
    need the flag-clear refusal at every purpose, r132 M-3)."
  - Add one clause to the status entry's *default* noting the trade-off,
    so the owner sees it beside his ruling.

### M-2. The new refusal contradicts "neither refused nor read as 'not given'"

- **Where:**
  - L10317-10319: "a card read with no `--network` is a mainnet read,
    neither refused nor read as 'not given' (E51 item 10 and its review
    r2-M-1)".
  - The new refusal (L10338-10350): "refused when `--network` was not
    given".
  - Build impact (3) (L3630-3631): "so a run with no `--network` is a
    mainnet run".
- **Why:**
  - The new rule depends on the build telling "not given" apart from a
    given `--network main`. The sentence two lines earlier says such a
    read is never "read as 'not given'".
  - A builder who keeps E51 item 10 (a plain `Network` with default
    `main`) cannot implement the refusal.
- **Fix:**
  - At L10317-10319, write: "a card read with no `--network` is a
    mainnet read, refused only by the TLV hand-out rule below (E51 item
    10 and its review r2-M-1, narrowed by review r132 I-1)".
  - In Build impact (3), add: "the build keeps whether `--network` was
    given, for this refusal alone".

### M-3. "Whatever the card" brings explicit-path cards back under a refusal the spec had exempted, and its text is false for them

- **Where:**
  - L10340: "refused when `--network` was not given, whatever the card".
  - The text: "neither the card nor its xpubs record a network".
  - The retired rule's carve-out, removed by 00b31a87: "A card with
    explicit paths … gets neither the warning nor the refusal: its paths
    are on the card (r126 N-2, r127 N-3, r130 N-2)".
  - The coin-type warning for explicit paths (L10377-10389).
- **Why:**
  - On a flag-clear card (an upgraded BIP 48 md1, say, like the r24 M1
    vector at `m/48'/1'/0'/2'`), the origin paths are on the card. A
    TLV-filled seat's descriptor carries those paths whatever
    `--network` is. A mainnet address from a test-network keyed card
    then has correct origins, and any signer given the descriptor
    signs. That is not the I-1 hazard, which comes only from paths that
    are *rebuilt* with the network's coin type.
  - Such a card already gets the coin-type warning when its paths carry
    the other network's coin type.
  - The refusal's text, "neither the card nor its xpubs record a
    network", is false for a card whose paths carry 0' or 1'.
  - So a mainnet user of a fully keyed BIP 48 card is refused on every
    `address` for no gain, and is told something untrue.
- **Fix:**
  - Scope the rule to the convention. Replace "whatever the card" with
    "on a card with the path-convention flag, whatever its keys".
  - Add: "A card with explicit paths is not refused: its TLV seats'
    origins are on the card, and the coin-type warning below covers it
    (r126 N-2, r130 N-2)".
  - Make the same change in the status entry (L3613-3614) and Build
    impact (3).
  - Add a vector: the r24 M1 testnet card, `address` with no
    `--network`, which warns and hands out without refusing.

## Nits

### N-1. Line length and ragged reflows in the fix's ranges

- **Where:**
  - L3600 is 102 characters ("> on, new C / I / M / N: r132 0/1/3/6, all
    folded; owner rulings: …").
  - Reflows leave a word or two on a line of their own: L4129-4130
    ("checked"), L4545-4546 ("rows' arguments,"), L4733-4735,
    L6384-6386, L11036-11038, L11817-11819, L14607-14608 and L3615-3616
    ("place**").
- **Fix:** reflow each paragraph to 78 columns.

### N-2. The status entry overstates how a pre-fold card decodes

- **Where:** L3619-3621: "a path-convention card minted before this
  fold may decode without error to other keys, so none is read again".
- **Why:** a pre-fold card has no purpose field. The decoder now reads
  the bits after the bundle list as a varint that must equal a minimal
  270028. So such a card is refused, at the purpose number or as
  truncated, except by a chance of about 2⁻²⁷. The conclusion ("none is
  read again") stands, but the reason given has changed.
- **Fix:** "a path-convention card minted before this fold is refused
  at the purpose number (it decodes only by chance, then to other keys),
  so none is read again".

### N-3. The vectors and error texts for the new refusals are thin

- **Where:**
  - The TLV hand-out refusal's vector appears only in the status entry
    (L3632-3633). §7 `--network` and §7 `address` list none.
  - The purpose-number refusal (L4703-4704) gives no error text, unlike
    the hand-out refusal.
  - "a non-minimal purpose varint, refused" (L4704) does not say its
    value. If the value is not 270028, the vector tests the value check
    instead of minimality, depending on which check runs first.
- **Fix:**
  - At the end of the new paragraph (L10350), add: "Vectors: a fully
    keyed signet card, `address` with no `--network`, refused; the same
    with `--network signet`, handed out; the same card with seeds for
    every seat and no `--network`, handed out at mainnet's coin type."
  - Give the value refusal a text, such as "purpose number <v>: this
    version's cards carry 270028".
  - Write "a non-minimal varint of 270028, refused".
  - Name the new error in Build impact (3), such as
    `TlvHandoutNetworkNotGiven`, as (3) names the ones it removes.

### N-4. Wording in three touched sentences

- **Where and fix:**
  - **§5b** (L6384): "87 and 90 had Pr been below 512" drops r132's "at
    most" (Pr 128 … 255 gives 84). Write "at most 87 and 90 had Pr been
    below 512".
  - **§3** (L4690-4691): "a card at another number would be a second
    encoding of other keys" is self-contradictory, since a second
    encoding is of the same content. Write "a card at another number
    would be a card no release of the version issues, and admitting it
    would need the flag-clear refusal at every purpose (r132 M-3)".
  - **Sibling scope** (L11036-11038): "every card with a seat of the
    same number at the same round, which every card on the convention
    shares, its purpose number being frozen per version" reads as if
    every card shares the seat and round. Write "every card with a seat
    of the same number at the same round (all such cards share the
    purpose number, frozen per version, §3)".

### N-5. The fully keyed passages do not mention the new `--network` need

- **Where:**
  - §7 `create`'s sweep note (L9764-9765): "a fully keyed card needs
    neither keys nor seeds, §7 `member`".
  - §7 `member` (L12317-12320) and `address` (L12613-12614), on the
    key-or-seed group being optional on a fully keyed card.
  - The TLV paragraph (L10373-10376), which says `mr` detects a wrong
    network "only through a given seed or plate".
- **Why:** these are where a reader learns what a fully keyed card
  needs. A reader who stops at them will expect `mr address <card> …`
  with no `--network` to run.
- **Fix:**
  - In `member` and `address`, after "needs neither `--keys` nor
    `--seeds`", add "but a hand-out from it needs `--network` given
    (§7 `--network`)".
  - In the TLV paragraph, after "the one they funded", add "; a
    hand-out that fills a seat from the TLV needs `--network` given
    (above)".

## Whole-fold sweep (0d52029c..e8514b51)

- No Critical or Important finding.
- No other leftover of the provisional regime remains: there is no
  "provisional Pr", no "unregistered" outside the device-export fact,
  no `MainnetUntilPr` outside the retirement and status text, and no
  "no mainnet card" outside history.
- The r24 M1 vector and the Mandatory follow-ups are consistent with
  mainnet minting.
- §4's "every seat has a distinct origin path" still holds by
  construction at 270028.
- The mk1 plate size claim still holds: every hardened explicit
  component is 5 bytes.
- The 27, 129, 132 and "about 43 per seat" figures check.

Counts (new findings): C / I / M / N = 0 / 0 / 3 / 5
