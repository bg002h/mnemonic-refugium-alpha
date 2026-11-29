# REVIEW-mr1-r132 — the purpose number on the card

## Scope

- **The fold.** I read commit 00b31a87
  (`git diff 0d52029c..00b31a87 -- design/SPEC_refugium_mr1.md`). It puts
  the path convention's BIP 43 purpose number Pr on the card, has
  `create` write 270028, and retires the mainnet gate, the no-`--network`
  refusal, R4-21's warning and the keyed-card refusal. It also closes
  §9 Q35.
- **Encoding.** I checked the bit counts against md-codec's
  `varint.rs` and `origin_path.rs` (checkout 6cf6599). I checked the mk1
  claim against mk-codec's `bytecode/path.rs`.
- **Leftovers.** I grepped the whole spec for "Pr", "499", "provisional",
  "unregistered", "Q35", "mainnet", "not given", "--network",
  "MainnetUntilPr", "warning", "written out" and "rounds field". The
  status block before the new entry is history and is not counted.
- **Status entry.** I compared the new status entry (L3598-3632) with the
  body.
- **Line numbers** are those of the spec at 00b31a87.

## Encoding checks (all hold)

- **270028 costs 27 bits.** 270028 lies between 2¹⁸ and 2¹⁹, so it needs
  19 payload bits. `write_varint` takes the extension form with
  L_high = 5: 4 + 4 + 14 + 5 = 27 (L4680-4681).
- **499 costs 13 bits.** It needs 9 payload bits: 4 + 9 = 13. Each P⁺
  purpose component is a hardened bit plus the varint, so 14 bits at 499
  and 28 at 270028. "14 bits longer per seat" (L4691-4692) is right.
- **The 129 figure.** At Pr 256 … 511 on coin 0, the three seats cost
  4 + 14 + 5 + (5, 6, 7) = 28, 29, 30, so 87 bits. Adding 3 × 14 gives
  129 (L4718).
- **The range 0 … 2²⁹ − 1.** This is `write_varint`'s single-extension
  limit, and `read_varint` reads the same range. The rounds limit
  (32·16,777,215 + 31 = 2²⁹ − 1) is unchanged and still consistent.
- **The mk1 plate does not grow.** mk-codec's `encode_path` writes each
  explicit component as LEB128 of the raw u32 with bit 31 set. Every
  hardened value is therefore at least 2³¹ and takes 5 bytes (L4689-4691
  holds). Table paths such as `m/84'/0'/0'` take 1 byte, which does not
  contradict the claim.
- **Uniqueness holds.**
  - The field is present iff the flag is set, and it is minimal by the
    canonical-bytes rule (L4536).
  - The set id and the digest include it (L5137-5141).
  - The flag-clear refusal now covers every X the field can carry. The
    flag-set form has one X and one coin type, so a flag-clear card at
    the same paths is always refused.
  - No other pair of encodings of the same content survives.
  - The truncation rule ("refused naming the field it ends in",
    L4293-4296) covers the purpose number, and L4697-4698 has a vector
    for it.

## Critical

None.

## Important

### I-1. Retiring the keyed-card refusal leaves a fully keyed test card's mainnet hand-out unguarded, and the replacement sentence is wrong

- **Where:**
  - The retirement text (L10321-10324): "a test-network card keyed by its
    Pubkeys TLV and read on mainnet is the wrong-network case below,
    which `mr` detects only through a given seed or plate".
  - The TLV paragraph (L10347-10353).
  - "a fully keyed card needs neither keys nor seeds, §7 `member`"
    (L9750-9751).
- **Why:**
  - Before this fold, two rules stopped a signet card being read as
    mainnet:
    - the no-`--network` refusal;
    - the refusal of a mainnet hand-out from a TLV-keyed path-convention
      card.
  - The fold retires both, and a run with no `--network` is now a mainnet
    run (L10303-10305).
  - Take a TLV-keyed signet card, such as one kept from the §7a rehearsal
    or a signet twin of a vector. If `address` or `member` runs on it
    without `--network`, it hands out a mainnet address. The address's
    scripts use the TLV keys, which were derived at coin type 1'. The
    origins `mr` rebuilds say 0'.
  - So, by the spec's own TLV paragraph, signers given the descriptor
    refuse to sign (L10347-10349). Coins sent there can be recovered only
    by someone who rewrites the origins by hand.
  - On a fully keyed card the hand-out takes no seed and no plate. On a
    partly keyed card, the TLV-only seats are checked against nothing. So
    the claim "detects only through a given seed or plate" is not just
    limited: in this case nothing detects the mix-up at all.
  - The reason given for the retirement ("assumed that no card was
    mainnet's") is right: the refusal can no longer be keyed on the card.
    But a guard that does not depend on the card is still possible.
- **Fix:** add a *default* rule to §7 `--network`. On a hand-out
  (`address`, or `member` without `--for-spend`) that fills a seat from
  the Pubkeys TLV, `mr` refuses the run when `--network` was not given,
  whatever the card, exit 1, before any seat is filled. The text: "this
  card keys seats @i, … by xpub, and neither the card nor its xpubs
  record a network: rerun with the network its kit notes name
  (`--network main`, `--network signet`, `--network testnet` or
  `--network regtest`)".
  - Given explicitly, `--network main` hands out as today. The rule
    refuses only on the default, and the owner's warn-not-refuse ruling
    was about the purpose number, not the network.
  - Then reword L10321-10324: "… is the wrong-network case below: `mr`
    cannot tell it from the card, so a hand-out that fills a seat from
    the TLV needs `--network` given".
  - Add the matching Build impact item and a vector: a fully keyed signet
    card, `address` with no `--network`, refused.

## Minor

### M-1. The retirement of an owner-ruled warning is presented as a consequence, not marked as the fold's own inference

- **Where:**
  - L10309-10321. R4-21's warning was an **owner ruling** (2026-10-04
    23:58), quoted verbatim, which is correct.
  - The status entry (L3605-3611) lists the retirement under "owner
    rulings", with no marker.
  - Q35 (L14613-14615) says "no BIP number is sought".
- **Why:**
  - None of the 2026-10-05 rulings quoted at L4667-4673 says to drop the
    warning.
  - The body's argument ("The warning's questions now have one answer for
    every card … nothing is left to warn about") is sound. But it is the
    fold's reasoning applied to an owner ruling. The spec otherwise keeps
    owner rulings and *default*s apart.
  - Likewise, the owner said "we are unlikely to get a formal BIP
    approved", not that none will be sought.
- **Fix:**
  - At L10321, after "nothing is left to warn about", add "(*default*:
    the fold's reading of the owner's 2026-10-05 ruling, which answers
    the warning's two questions; the owner did not rule on the warning
    itself)".
  - Add the same marker to the status entry's retirement clause.
  - In Q35, write "no BIP number is needed (the owner: 'we are unlikely
    to get a formal BIP approved …')" instead of "no BIP number is
    sought".

### M-2. The number `create` writes is now release policy, but the re-mint note still promises that the same inputs give the same card

- **Where:**
  - L4682-4688: "a later release of the same version may write another
    number … the number a release writes is release policy".
  - The kits' re-mint note (L11387-11389): "`mr create` is
    deterministic: the same inputs give the same card, set id S: the
    card does not record its inputs, so keep with this kit …". The list
    that follows names no purpose number and no release.
- **Why:**
  - Suppose a later release writes another number. Its `create`, given
    the kit's inputs, makes a card at other paths. It also refuses every
    `--keys` plate or record, since `create` refuses a key not at its
    seat's path (L5624-5627). So the re-mint the note describes fails.
  - The kit's origin-path lines do carry 270028 (L11446-11448), but
    nothing tells the user that the number is an input or which release
    writes it.
- **Fix:** choose one.
  - (a) Freeze the number `create` writes per version ("every release of
    version 0 writes 270028"; the decoder still admits any value). This
    is the smaller change and matches the owner's "270028 works for me".
  - (b) Keep it release policy, and add to both re-mint variants "the
    purpose number <Pr>, which this release of `mr` writes: re-mint with
    a release that writes it". Add the same to Build impact (2).

### M-3. The network-blind refusal now catches wallets whose second step is not a coin type, and the text says only coin-type mismatches meet it

- **Where:**
  - L4749-4755: "a funded md1 at `m/Pr'/1'/…` used on mainnet cannot be
    upgraded … Only a wallet that used the other network's coin type
    meets this".
  - L10354-10357: "a path's second step need not be a coin type (Core's
    `m/0'/0'/k'`)".
- **Why:**
  - With X free, a single-key md1 at `m/0'/0'/0'` (Core's legacy layout,
    second step not a coin type) used on signet is now caught both ways:
    - With the flag clear, it is refused (X = 0, c = 0, seat 0, round 0).
    - With the flag set, signet rebuilds `m/0'/1'/0'` and the witness
      fails.
  - Before the fold, only X = Pr was caught, so this wallet was upgraded
    with the coin-type warning. The same holds for any n = 1 wallet at
    `m/X'/c'/(32·r)'` with c the other network's value.
  - The single-key BIP 44, 49, 84 and 86 md1s that md-codec writes with
    an **elided** canonical origin also resolve to this form (L4228-4233).
    They now always become flag-set cards. The spec does not say whether
    "resolved" includes elision, and it has no vector for it.
  - `m/Pr'/1'/…` is a leftover: the rule is no longer specific to Pr.
- **Fix:**
  - Replace L4750 "`m/Pr'/1'/…`" with "`m/X'/1'/…`".
  - Replace L4753-4754 with: "Only a wallet whose second step is the
    other network's value meets this: one that used the other network's
    coin type, or one whose second step is not a coin type, such as
    Core's `m/0'/0'/0'` used on a test network".
  - At L4741 add "(resolved: after md-codec's elided canonical origin and
    any OriginPathOverrides TLV)".
  - Add two vectors:
    - `upgrade` of a `wpkh(@0)` md1 with an elided origin, which gives
      the flag and purpose 84;
    - `upgrade` on signet of an md1 at `m/0'/0'/0'`, refused naming both
      causes.

## Nits

### N-1. Lines over 78 characters in touched ranges

- **Where:** L4121 (79), L4536 (91), L4722 (114), L4749 (110), L4832
  (112) and L10324 (81).
- **Fix:** reflow each paragraph.

### N-2. §5b's cost text still frames the saving at "Pr below 512"

- **Where:** L6369-6371: "about 29 bits per seat (at most 87 bits, 18
  symbols, for three seats with Pr below 512 …)".
- **Why:**
  - Pr is now 270028. §3 gained "129 at Pr 270028", but §5b did not.
  - Both texts' "at most 87" assumes coin 0. On a test network each seat
    costs 1 bit more, giving 90 bits, or 132 at 270028.
- **Fix:**
  - In §5b, write "about 43 bits per seat at Pr 270028 (129 for three
    seats on mainnet, 132 on a test network; 87 and 90 below Pr 512)".
  - In §3 (L4716-4718), add "on mainnet (one more bit per seat on a test
    network)".

### N-3. Leftovers that describe the convention without its purpose number

- **Where:**
  - L4740: "keeps its explicit paths in P, and has no rounds field".
  - L11791-11793: `upgrade` writes "the path convention's flag and rounds
    instead".
  - Q29 (L14578-14580): "The card carries a path-convention flag and the
    nonzero rounds, not the paths".
  - Q1's layout history (L14125-14126): "fold adds the path-convention and
    rounds flags and the rounds field, last".
  - §7 `create`'s sibling scope (L11011-11012): "every card with a seat of
    the same number at the same round".
- **Why:** each passage predates the purpose number. The sibling scope
  now over-includes cards at another purpose. That is safe, but no longer
  accurate.
- **Fix:**
  - L4740: "has no purpose number and no rounds field".
  - L11792: "flag, purpose number and rounds".
  - Q29: "a path-convention flag, its purpose number (closed Q35) and the
    nonzero rounds".
  - Q1: append "; the purpose number, before the rounds field, owner
    2026-10-05".
  - Sibling scope: "at the same purpose number, seat number and round".

### N-4. The owner-ruling attribution mixes a gloss into the quoted sequence

- **Where:** L4667-4673. The sentence reads: "then 'Should we put …
  string?', answered by tapping 'On the card' for the number alone, so
  the formula and coin types stay frozen per version".
- **Why:**
  - The text does not say who asked the question, or that the tapped
    option was a decision card.
  - "so the formula and coin types stay frozen per version" is the fold's
    consequence, set inside the attribution, where it reads as part of
    the ruling.
- **Fix:** write "… then asked 'Should we put … string?' and tapped
  'On the card' (the number alone) on the decision card that followed;
  the number: '270028 …'". Then move "the formula and coin types stay
  frozen per version" to the body's Versioning sentence.

### N-5. Status-entry details

- **Where:** L3613-3627.
- **Why:**
  - "a card minted before this fold may decode without error to other
    keys" covers only path-convention cards. A flag-clear card's bytes
    are unchanged. It decodes to the same keys, or is now refused when
    its paths are the convention at another purpose.
  - Build (3)'s "(spec PR 34's build impact (6))" covers both the
    warning and the refusal, but its placement reads as the refusal's
    alone.
  - Build (3) does not name the build's `NetworkNotGiven` error (L3176)
    as it names `MainnetUntilPr`.
- **Fix:**
  - "a path-convention card minted before this fold may decode without
    error to other keys, and a flag-clear card whose paths are the
    convention at another purpose is now refused".
  - Move the parenthesis after "the keyed-card refusal" so that it covers
    both, and write "(`NetworkNotGiven`)" after "the no-`--network`
    refusal of reading verbs".

### N-6. "Every release reads a card at the number the card carries" is unscoped

- **Where:** Q35 (L14629-14631) and the warning retirement (L10319-10320,
  "any release reads the card").
- **Why:** the guarantee holds for releases of the card's version
  (L4684-4686). A decoder of another version refuses the card outright.
- **Fix:** "Every release of the card's version …" in both places.

## Status-entry consistency pass

- **Field.** Its position, presence and minimality match §3
  (L4285-4289, L4674-4679, L4536).
- **Retirements.** They match §7 `--network` (L10303-10324). Retirement
  markers: see M-1.
- **Build impact.**
  - (1)-(7) match the body.
  - (2)'s "0 … 2²⁹ − 1" matches L4742.
  - (5) matches the vectors at L4693-4698 and L4762-4764.
  - (6) matches the M15 re-mint.
  - The I-1 rule, if adopted, needs a new item.
- **Q35 and Mandatory follow-ups.** They agree with each other and with
  the status entry (L14612-14631, L14728-14729).
- **Owner quotes.** The 2026-10-04 23:58 quote at L10310-10315 is
  word-for-word the text the fold removed. The 2026-10-05 quotes agree
  between the status entry and §3.

Counts (new findings): C / I / M / N = 0 / 1 / 3 / 6
