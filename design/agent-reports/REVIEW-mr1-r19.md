# REVIEW mr1 r19: seed letters, own path, hot wallet, r18 fold

Reviewer: adversarial single-agent review (Claude), 2026-09-28.
Scope: `git show HEAD~1 HEAD -- design/SPEC_refugium_mr1.md` on branch
`claude/project-thread-4lxmv5` (commits e335585 "Fold seed-letter
decisions" and 5878dc9 "Fold owner decisions: own path, hot wallet,
closed questions"), read in context. md-codec facts were checked against
`/home/claude/descriptor-mnemonic/crates/md-codec/src` at v0.48.3.

Severity rule used: **Important** only if the finding can lose funds, open
a path early, make recovery fail, or make two implementations derive
different card bytes or addresses. Everything else is Minor or Nit.

## Verified sound

These points were checked and hold. They are listed so the next round
does not redo them.

- **Letter definition.** For every BIP-39 length (12 to 24 words), word 1
  is the first 11 bits of entropy ‖ checksum. Entropy is at least 128
  bits, so those 11 bits are always entropy bits, and ⌊index / 128⌋ is
  exactly the top 4 bits of the entropy. `abandon` is index 0 and `zoo`
  is index 2047. The letter comes from the mnemonic and not from the
  PBKDF2 seed, so it survives a passphrase.
- **Chosen-material arithmetic.** 24 words give 256 − 128 = 128 chosen
  bits, which is 11 whole words (121 bits); 12 words would be 132 bits.
  21, 18 and 15 words give 96, 64 and 32 bits.
- **md-codec API for rebuilding P⁺.** `Header`, `PathDecl`,
  `PathDeclPaths`, `OriginPath` and `PathComponent` are re-exported from
  `lib.rs`. `bitstream` (`BitReader`, `BitWriter`, `re_emit_bits`) and
  `varint` (`read_varint`, `write_varint`) are `pub mod`. `Header::read`
  and `Header::write`, and `PathDecl::read(r, divergent)` and
  `PathDecl::write`, are public. `decode_payload` reads the header, then
  `PathDecl`, then the use-site path, the tree and the TLVs, and derives
  the key-index width from `n` only. Splicing a rebuilt path declaration
  between the header and the use-site path is therefore enough, and no
  later field depends on the path bits.
- **Size figures.** LP4-ext `varint(1)` is 5 bits, so one seat at round 1
  costs 5 + 5 + 5 = 15 bits and three seats cost 5 + 3 × 10 = 35. Three
  divergent convention paths on mainnet with Pr < 512 cost
  28 + 29 + 30 = 87 bits. Bundle entries are 34, 9 and 13 bits, and
  81 bits is 17 symbols. The seat map is 5 + 4m bits.
- **Header parse.** Version, then 12 flags (delta ×2, anchor ×2, horizon,
  successor, preset form, own-wallet, seat map, bundle list, path
  convention, rounds), then the fields in flag order. Every variable field
  is self-delimiting or sized by a field read earlier: rows by U and S,
  own-wallet by S, seat map by m, bundle list by its count and kinds,
  rounds by its count. The rounds-without-convention refusal can fire as
  soon as the rounds flag is read, because the convention flag comes
  first. "Seat not below n" is deferred to after the payload, as U and m
  are. The header parses in one pass.
- **Set id and digest inputs.** The rounds field stays in the set-id
  header, and the seat map, horizon, own-wallet field and bundle list are
  omitted, so the re-encoded header is deterministic. Both hashes use the
  carried, path-less P, so they do not depend on the network, as
  intended.
- **Seating by letter** is a deterministic function of (seat map, the
  given seeds' letters), with a refusal on a duplicate used letter. Two
  conforming ports cannot seat differently, except in the input-parsing
  cases in M3.
- **r18 I2 order** (engrave, then every kit with `verify --digest` and
  `--keys`, then the sweep, then keep the old card marked) is stated the
  same way in §4, §6, §7 `create` and §7a.
- **r18 M1** (a reserved flag on a v1 card is malformed; a later version
  bumps the version) is consistent with "refuses an unknown version".
- **`--try-seatings` with surplus plates.** Under the convention each
  origin group has k = 1, so the count is the product of the g values,
  and 2³ = 8 for two key sets on three seats is right. Setting aside keys
  whose path matches no slot, before seating, removes the old round's
  plates in a move.

## Findings

### Important

#### I1. For a seeds-only card without mk1 plates, the minting check never compares the seeds with the keys, and §6 and §5c disagree about it

**Where.**
- §5c, "Checking the letters at `create`": when `create` has no seeds,
  it prints "seat map unverified", and the "unrecoverable until" line
  adds `mr verify --seeds … --keys …`.
- §6, "Unengraved sets": for a seeds-only bundle the line is
  `--seeds <every seed>`, and it adds `--keys` only "when it keeps mk1
  plates per seat".
- §7 `verify`: "With `--seeds` alone, and no fingerprints on the card, it
  passes on the letters."

**Scenario.** The owner makes a `--single-owner` card for a template
where every path needs every seed, so `--no-mk1` is implied and no mk1
plate is minted. The card has no `--fingerprints`, which is the private
default.
1. The owner does not want to type seeds into the `create` machine, so
   they pass `--seat-map A,C,F` with the device-exported records
   (`--keys @j=[fp/path]xpub`). They mean `C,A,F`. `create` prints
   "seat map unverified".
2. The owner follows §6's line. `mr verify --set-id … --seeds <A,C,F>`
   seats the seeds by letter. Every letter has exactly one seed, so it
   passes and prints only "seeds not confirmed against any key".
3. Funds go to addresses derived from the records, which are correct.
4. The heir runs `export --seeds`. Seat 0 gets seed A and seat 1 gets
   seed C, which is the swapped assignment. The scan finds nothing.
   With the key check gone, "there is **no search**", and no seat
   permutation is tried. The funds are unrecoverable from what the kit
   holds.

A wrong passphrase at minting leads to the same failure, as long as
nothing compares keys.

**Fix.**
- Make §6 follow §5c: the minting check for any card with a seat map is
  `verify --seeds … --keys <records or plates>`, whether or not mk1
  plates are kept. `verify` already accepts records.
- `verify --seeds` without `--keys`, on a card with no fingerprints,
  should **fail** rather than pass on letters alone when it is used as
  the "unrecoverable until" check.
- Or, stricter: have `create --single-owner` refuse `--seat-map` without
  `--seeds` (offline), so that the seat map is always derived from seeds
  and checked against the keys at `create`.

#### I2. The first deposit on a seeds-only card with no fingerprints and no plates always needs `--accept-unconfirmed-seeds`, and a wrong passphrase then sends funds to keys nobody can reproduce

**Where.** §5c, "`member` and `address` with `--seeds`", and §7 `member`
and `address`. A seat is confirmed only by the Fingerprints TLV, an mk1
plate for that seat, or a funded witness. §2 refuses
`[fingerprint/path]xpub` records for `member` and `address`.

**Scenario.** Take the same kind of card as I1: `--no-mk1`, no
fingerprints. None of the three confirmations can exist before the first
deposit, since a funded witness needs a deposit first. So the documented
first `mr address --seeds …` must use `--accept-unconfirmed-seeds`, and
the flag becomes routine.
1. The owner mistypes seed C's passphrase once, in the `address` run.
2. `address` derives a valid address from different keys, and the owner
   deposits to it.
3. The heir, with the right passphrase, scans and finds nothing. Only
   the one-time typo can spend those funds.

Before the seed-letter fold, the key check refused this case. Now the
default seeds-only flow cannot catch it.

**Fix.** Use one of these:
- Accept records (the device-exported `[fp/path]xpub` that `create`
  used) as a per-seat confirmation for `member` and `address --seeds`.
  They come from the device, which holds the right passphrase.
- Have `create --single-owner --no-mk1` write the Fingerprints TLV by
  default, stating the privacy cost. A master fingerprint checks the
  passphrase.
- Require the first receive address of each seeds-only card to be
  confirmed on a signer's screen, after registering the policy, before
  `--accept-unconfirmed-seeds` is honoured, and have `create` print this
  step.

Folding Q30's seat/letter tags back in would also close this, but Q30 was
moved out of the spec, so one of the fixes above is needed in v1.

#### I3. `--hot-child <letter>` does not say whether the child is the 12-word or the 24-word child 0, so ports print different hot-wallet descriptors and addresses

**Where.** §7 `create`: "from `--hot-child <letter>`, BIP-85 child 0 of
the seed with that letter at §1a's convention". §1a's convention has two
children at index 0: `m/83696968'/39'/0'/12'/0'` and `…/24'/0'`. `create`
"derives the account and prints its descriptor, its first receive address
and its master fingerprint to check against the hot device".

**Scenario.** The Rust tool picks the 12-word child and a Go port picks
the 24-word child. On the same inputs they print different descriptors,
first addresses and fingerprints. An owner who set up the hot device
from one port's words and checks against the other's output sees a
mismatch, or worse, a user moving between ports trusts the wrong
printed address as the hot wallet's receive address. Recovery is not
affected, because the entry covers all 32 children. The printed output
is still divergent between conforming implementations.

**Fix.** Make the word count part of the flag,
`--hot-child <letter>:<12|24>`, or fix it to one length in §1a, for
example "index 0 is the 12-word child". Print the child path beside the
words. State that `--hot-child` needs the parent seed in `--seeds`,
since that is the only way to derive the child.

### Minor

- **M1. The carried, path-less payload is a valid md1 payload that means
  something else, and two sentences still say the embedded md1 appears
  verbatim.**
  - **What md-codec does with an empty path.** In md-codec, an empty
    shared path is the **elided canonical origin**
    (`validate_explicit_origin_required` returns Ok when
    `canonical_origin(tree)` is `Some`). For `wpkh(@0)`, `tr(@0)`
    key-path, `wsh(multi|sortedmulti)` and `sh(wsh(…))`, the carried
    bits decode cleanly as `m/84'/0'/0'`, `m/86'/0'/0'` or
    `m/48'/0'/0'/{2,1}'`. Other shapes fail with `MissingExplicitOrigin`.
  - **Scenario.** Lockless templates are admitted, so a convention card of
    `wsh(sortedmulti(2,@0,@1,@2))` is possible. A port or a user follows
    §3's "its symbols appear unchanged in the `mr1` symbol stream" and
    decodes the embedded run with stock md-codec. It gets BIP 48 paths
    with no error, derives seeds there and finds nothing. It also mints
    mk1 plates at the wrong path.
  - **Fix.**
    - In §3 Layout, say that under the path convention the embedded run
      is **not** an md1 card and must never be decoded as one.
    - In §4, reword "byte-identical to the embedded card" to "…to the
      (0, 0) md1 card of P⁺".
    - Add a decode vector: a convention card of a canonical-shape
      template whose carried bits, fed to `decode_payload`, give the BIP
      48 paths, while `mr` gives the Pr paths.
- **M2. The round bound is set by BIP 32, but md1 can only carry 29
  bits.**
  - **The mismatch.** §3 refuses `32·r + i ≥ 2³¹`, so r ≤ 67,108,863.
    md-codec's LP4-ext varint carries at most 2²⁹ − 1 (`write_varint`
    returns `VarintOverflow`, and `read_varint` reads at most 14 + 15
    bits).
  - **Scenario.** A card with seat 0 at round 20,000,000 passes every
    §3 decode rule. P⁺ then cannot be written, so it cannot be decoded.
    A port fails inside md-codec with an unrelated error, or while
    printing the (0, 0) card.
  - **Fix.** Refuse `32·r + i ≥ 2²⁹` instead, which gives
    r ≤ 16,777,215. Change the test vector to r = 16,777,216.
- **M3. Seed input has two ambiguities.**
  - **Passphrases.** `--passphrase <letter>=…` is keyed by letter. §5c
    lets two extra seeds share a letter, so the passphrase target is
    ambiguous, and two ports could derive different `held` or lettered
    bundle accounts.
  - **The same seed given twice.** One seed given as both its ms1 plate
    and its words is "two seeds with one letter", and is refused.
  - **Fix.** Key passphrases by input position, or by position and
    letter. Deduplicate identical (entropy, passphrase) pairs before the
    duplicate-letter test.
- **M4. The network gets too little mention now that it chooses every
  path.**
  - **§7's list is incomplete.** §7's `--network` paragraph still lists
    only the address format, the xpub/tpub form and the tip anchor. Add
    "and the coin type of every rebuilt path (§3)".
  - **Wrong network, with plates.** Every plate is set aside as "no seat
    of this card". `export` could name the cause: if every set-aside
    path equals a slot's path with the other coin type, print "these
    plates are for <network>; rerun with `--network …`".
  - **Wrong network, with a Pubkeys TLV.** A keyed card still derives
    the right addresses on the wrong network, but its descriptors carry
    wrong origin paths, so signers refuse to sign. `member --for-spend`
    should warn when the TLV xpubs' serialisation disagrees with
    `--network`.
  - **Upgrading an md1 at the other coin type.** The flag-clear refusal
    (`m/Pr'/c'/…` for c ∈ {0, 1}) does not look at the network. A funded
    md1 at `m/Pr'/1'/…` used on mainnet cannot be upgraded:
    - with the flag clear, the refusal fires;
    - with the flag set, the rebuilt paths use coin 0 and the witness
      fails.
    The risk is low while Pr is unregistered, but state it.
- **M5. §7 `member` contradicts itself on mixed seeds and plates.** "with
  plates for any letters no seed covers" comes right before "accepted
  only … with a seed for every letter". Say which applies without
  `--for-spend`: either plates may confirm and supply a letter, or not.
- **M6. The hot-wallet rules have gaps.**
  - **Which letter the guardrail compares.** The hot/cold guardrail
    refuses on "the same letter", but for `--hot-child` the bundle entry
    carries the **parent's** letter, which fills a seat. The text says
    child 0 passes, but not which letter the check compares. A port that
    compares the entry's letter refuses every `--hot-child`.
  - **The 8-seed cap.** Seat letters plus letters that fill no seat (the
    hot seed, a Lightning seed) can exceed 8. `export` then cannot take
    them in one run. `create` should count them and print the
    per-group advice, as it does for `held`.
- **M7. The 12-word refusal has the wrong rationale and pushes owners
  toward unverified seat maps.**
  - **The arithmetic.** Choosing word 1 fixes 11 bits, not 4, so a
    12-word seed keeps 117 random bits, not 124. The 24-word cap counts
    a chosen word as 11 bits.
  - **Seeds with random letters.** A 12-word seed whose letter came at
    random, including a BIP-85 12-word child, loses no randomness, yet
    `create --seeds` refuses it. The owner is left with `--seat-map`
    without seeds, which is the unverified path of I1.
  - **Fix.** Correct the figure, and apply the refusal only to seeds
    whose letter was chosen. Since `mr` cannot tell which those are,
    make it a warning with an override, not a hard refusal.
- **M8. `export` refuses on a letter collision it could resolve.** Among
  6 random pre-existing seeds, two share a letter with probability
  1 − (16·15·14·13·12·11)/16⁶ ≈ 66%. `export` then refuses and asks for
  separate runs. With at most 8 seeds, it could instead scan each
  candidate for the shared letter, labelled, as `--try-seatings` does,
  under the same bound. That is deterministic, and it removes a
  hand-driven step for the heir.

### Nit

- **N1.** Line 1843, "the key-check and stub checks", is a dangling
  reference to the removed key check.
- **N2.** The canonical rule says "P⁺ with its path declaration replaced
  by the empty one". In md-codec the divergent bit is part of `Header`,
  not `PathDecl`, so also say "and the md1 header's divergent bit
  cleared". The carried form is pinned elsewhere in §3, so this only
  guards against a misreading.
- **N3.** §9 Q31 still says "`upgrade` only warns when two seats share an
  origin path, where `create` refuses". `create` can no longer produce
  such a card, so reword it to "where `create` cannot".
- **N4.** §3 and §9 Q36 list the md-codec API as `Header`, `PathDecl`,
  `OriginPath`, `BitReader` and `BitWriter`. The rebuild also needs
  `PathComponent` and `PathDeclPaths`, and the rounds field needs
  `varint::{read_varint, write_varint}`. All are public at v0.48.3, so
  list them too, since `mr` depends on them staying public.
- **N5.** §5c says "A seed change no longer changes the card's bytes
  unless the new seed has another letter". Next to r18 I1's rule (a seed
  change needs new rounds), this reads as an endorsement. Reword it to
  "a seed change needs new rounds (§4); at the same rounds it would give
  the same card".

## Counts

Important: 3 (I1 to I3). Minor: 8 (M1 to M8). Nit: 5 (N1 to N5).
