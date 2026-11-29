# REVIEW mr1 r18: the rotation split (commit 0a38c23)

Scope: `design/SPEC_refugium_mr1.md` only, as of 0a38c23 ("Split card
rotation out of mr1 v1 into a draft note"), on branch
`claude/project-thread-4lxmv5`. `design/DRAFT_refugium_rotation.md` was
read only to see what left the spec. Checked against
`REVIEW-mr1-r9-bundle.md`, `REVIEW-mr1-r10.md`, `REVIEW-mr1-r11.md` and
`REVIEW-mr1-r12.md`.

Severity bar: a finding is Important only if it can lose funds, open a
path early, make recovery fail, or make two implementations derive
different card bytes or addresses.

**Counts: 0 Critical, 2 Important, 5 Minor, 3 Nit.**

## Part 1: does the main spec stand alone?

Mostly yes. A grep for `§5d`, successor, predecessor, floor, accepted
stub, `--supersedes`, `--kits-updated`, lineage, "old key check",
retire, "highest chain" and r13–r17 finds only:

- pointers to `design/DRAFT_refugium_rotation.md` (§2, §3, §4, §5,
  §5d stub, §7 `create`, §9 Q19, Q21, Q23, Q28);
- the two reserved flags (§3, §4, §5b, §9 Q1);
- "Retire the md1" in §6 `upgrade`, which is md1 retirement, not card
  rotation.

No verb, flag or decode rule still refers to moved material. The
`create`, `verify`, `decode`, `member`, `address`, `current` and `export`
synopses and text lost every rotation flag consistently. The chain
formula is `c = 2·(S·e + s)` everywhere (§3 Versioning, §5, §5 "No epoch
axis" `c = 2s`). The §7 coverage argument was rewritten for one card per
set.

Two v1 rules did silently depend on rotation text. Both are findings
below:

- the retirement rule's step 1 was the only rule that ordered "every kit
  holds the new card" before deposits into it (I2);
- "old key check" marking and the per-kit `verify` steps were the only
  way to tell two key sets on one card apart. v1 still lets that
  situation arise (I1).

## Part 2: findings

### Important

#### I1. Replacing every seed at the same origin paths gives a byte-identical card, and v1 neither prevents it nor recovers from it

**Where.** §4 "One `mr1` card per key set" says the owner "moves to **new
accounts**". But the enforcement it points to, §7 `create`'s sibling
check, compares **keys** ("Two cards collide when any key matches,
compared by xpub … or by (fingerprint, origin path)"), and the attestation
flag is `--no-other-cards-on-these-keys`. §7 `create` also still prints
"whether a seed change alone would change the card's bytes (yes with a
seat map or a Fingerprints or Pubkeys TLV)". That line is a leftover from
rotation in place, and it tells the owner that a seed change at the same
paths is a supported case.

**Why the bytes are identical.** Take a keyless card with no Fingerprints
TLV and no seat map. P holds the template and its origin paths but no
key. The set id and the card digest are computed over the header and P
only. The mk1 stub is md's template id, which excludes both keys and
origin paths (§2). So new seeds at the old paths give:

- the same P, set id and card digest;
- plates with the same stub and the same origin paths as the old ones.

**Scenario.** Take `wsh(sortedmulti(2,@0,@1,@2))` at `m/48'/0'/{0,1,2}'/2'`,
keyless, with no fingerprints and no seat map.

1. Seed A's ms1 plate is stolen. The owner makes three new seeds A′, B′
   and C′ at the same paths, so no key is shared with the old set.
2. `create --no-other-cards-on-these-keys` is a true statement, so
   `create` has no sibling to compare against. Even when the owner passes
   the old card with `--sibling-keys`, no xpub matches and the card is
   issued.
3. §4 then says to keep "the old card and its plates in every kit until
   `mr export` on it finds nothing". v1 no longer says to mark the old
   plates (the "old key check" marking left with the draft).

Two failures follow:

- **Recovery fails.** The heir's kit holds one card (or two identical
  engravings) and six plates. All six carry the same stub, and each
  origin path is satisfied by two of them.
  - `export --keys <all six>` fails the §4 rule ("every key is used
    once": extra plate).
  - `--try-seatings` counts "each group's size factorial" of the
    undecided slots, which is undefined when a group has more keys than
    slots. So the tool gives no documented way to split the plates into
    the two key sets.
  - `export` treats "two cards with the same digest" as "one engraving,
    scanned once" (§7), so it cannot scan the card once per key set
    either.
  - Seeds do not help: with no seat map and no fingerprints, seeds-only
    recovery is refused (§5c).
- **Two sets are confused on hand-out.** The owner runs
  `mr address --keys <plates>` and picks up the old A plate. Every check
  passes:
  - the stub, because it equals the template id;
  - `verify --keys`;
  - `verify --digest` against the kit's record, which is the same digest.

  The owner hands out an address on the compromised key set, and the
  thief who holds A can then spend the deposit with the next key they
  obtain. This is r9 I3's "looks identical" case again, and r10 M5's
  dedup case again, now keyed on the digest instead of the set id.

**Fix.**

1. In §4, define "new accounts" as **new origin paths**: a new hardened
   account for every placeholder.
2. Reword the sibling question to cover every `mr1`/md1 card **on these
   origin paths**, whatever its keys.
3. Have `create` **refuse (P, no override)** a card whose set id equals a
   `--sibling`'s set id: "a new key set at the old paths gives the same
   card; use new account numbers (§4)".
4. Replace the "whether a seed change alone would change the card's
   bytes" line with: "a seed change needs new account numbers: new seeds
   at these paths give a card byte-identical to this one when it has no
   seat map and no fingerprints".
5. As a backstop, define what `export --try-seatings` does when an origin
   group has more keys than slots: enumerate the choice of subset times
   the permutations, under the same K! bound. Add a test vector with two
   key sets at one set of paths.

#### I2. Nothing puts the new set's card in every kit before the old set is swept into it

**Where.** §4: "The owner moves to new accounts, … and sweeps the old set
into the new one (§7a), keeping the old card and its plates in every kit
until `mr export` on it finds nothing." §6 "Unengraved sets" only says to
record the digest in every kit, with no timing. Before the split, step 1
of the retirement rule required every kit to hold the new engraving,
verified with `verify --digest`, "before the next deposit … The sweep of
§7a takes its destination from `mr address`, so it waits for step 1
too". That was the fold of r9 M5 ("require replacing the card in every
kit before the first successor deposit, as `upgrade` does"). v1 kept the
`upgrade` form of the rule (§6: "replace them with the `mr1` card
**before** the first deposit") but dropped it for the one change path v1
now allows.

**Scenario.**

1. The owner keeps two kits, at home and at a lawyer's. They move set A
   to a new set B on new accounts in order to raise the horizon, which v1
   requires.
2. They engrave B, put it and its plates in the home kit, and sweep A
   into B the same day.
3. They die before visiting the lawyer, and the home kit is lost.
4. The lawyer's kit holds A's card and plates. `export` finds nothing,
   and its cause list says "look for a newer card", but that kit has no
   newer card.

Every coin is lost to that heir. Before the sweep, the lawyer's kit was a
complete backup; the sweep made it worthless, and no rule ordered the two
steps.

**Fix.** Add the ordering to §4 and have `create` print it whenever it is
given a `--sibling` (or add a print-only `--replaces <card>` flag).
Also add the cross-set sweep as numbered steps in §7a:

1. Engrave the new card and mint its plates.
2. Put the new card and its plates in **every** kit, and run
   `mr verify --digest <new>` and `mr verify --keys` at each kit.
3. Only then sweep the old set, taking the destination from
   `mr address` on the new card.
4. Keep the old card and plates, marked, until `export` on the old card
   finds nothing.

§7a's deadline-driven migration inside the old set may proceed
meanwhile, as r16 I2 allowed.

### Minor

- **M1. Reserved-flag rule versus version numbering.**
  - **The conflict.** §3 Versioning freezes "the two reserved presence
    flags, which must be 0", so defining them "requires a new version".
    A new version writes a new format version field, which a v1 decoder
    refuses first ("refuses an unknown `mr` version"). So:
    - v1's refusal "needs a later version of `mr`" can only ever fire on
      a card that says it is v1, which is a malformed card, not a newer
      one;
    - §3's promise that "the header's field order stays the same when
      that version defines them" does not bind anything.
  - **The other reading.** The draft's "this design can land later
    without re-engraving any v1 card" suggests that the later version
    sets the flag without changing the version field. That contradicts
    "never parses a newer card as an older one" and the frozen list.
  - **Why only Minor.** Both readings refuse such a card, so no two
    implementations derive different members.
  - **Scenario.** A later port keeps the version at v1 and sets the
    successor flag. Another port bumps the version. Their v1 cards are
    identical, but their "v2" cards cannot be told apart by the version
    field, and a v2 decoder has to guess which reading applies.
  - **Fix.** State one reading in §3. Suggested: "a later version that
    defines either flag writes a new version value; a v1-version card
    with either flag set is malformed (D). The positions are kept so a
    later decoder can share v1's parser."
- **M2. The dropped `--bundle-card` same-set-id warning is subsumed, but
  `create`'s behaviour is unstated.**
  - **What still happens.** A `--bundle-card` whose set id equals the new
    card's would write a kind-0 entry equal to the card's own set-id
    prefix, which §3 refuses at decode. So `create` must refuse it, which
    is stronger than r12 M4's optional warning. But §7 never says so, and
    ports may differ in their message or order of checks.
  - **What it misses.** A `--bundle-card` card is by definition the
    owner's own card, yet the sibling collision test never runs on it.
    An owner who attests `--no-other-cards-on-these-keys` while bundling
    a card on the same keys gets no refusal. The false-attestation path
    to r10 I1 that r12 M4 described is the one that was left.
  - **Scenario.** A new card with a longer horizon on the same keys names
    the old card in its bundle list. Only the decode rule stops it, with
    an unhelpful message. Without `--bundle-card`, nothing stops it.
  - **Fix.** In §7 `create`:
    - refuse a `--bundle-card` whose set id equals the new card's,
      naming §4 ("same template, paths and table: if it is on the same
      keys this is a collision");
    - run the sibling collision test on every `--bundle-card` card, and
      require `--sibling-keys` when it cannot decide.
- **M3. Every v1 move leaves two plate sets in the kit, and the §4 rule
  fails on extra plates.**
  - **Why.** With the same keyless template on new accounts, the old and
    new plates carry the same stub, so §2's stub set-aside does not
    separate them. The old plates' paths satisfy no slot of the new card,
    so rule (3) ends with "every key is used once" failing.
  - **Scenario.** `export --card old --card new --keys <all plates>`
    fails on both cards until the heir removes plates by hand, one at a
    time, guided by the "extra plate" message.
  - **Why only Minor.** Recovery is possible: the message names the
    plate.
  - **Fix.** Before seating, set aside any key whose origin path
    satisfies no slot, as the stub set-aside does, and print it. Add a
    vector with two cards and their two plate sets given together.
- **M4. The bundle list can only point backward, and changing it costs
  a migration.**
  - **Why.** Under one card per set, the bundle list is fixed for the
    set's life (§4 lists it among the fields whose change makes a new
    set). An older card can never name a newer card or a newly created
    hot wallet.
  - **Scenario.** §10 recommends naming the hot wallet by
    `--bundle-account held:84:0`. An owner who adds a hot wallet a year
    later must move the whole cold set to new accounts to list it, or
    leave it unlisted.
  - **Fix.**
    - Have `create` say "this list can never change for this set; list
      now every card and account you expect to hold, and name older
      cards from each newer card".
    - Have `export`'s checklist add "cards made after this one cannot
      appear in this list".
    - Record the migration cost in §9 Q27 for the owner.
- **M5. §4's rationale does not hold for `--no-mk1` bundles.**
  - **Why.** §4 argues that new accounts mean "new mk1 plates, which is
    the moment the new `mr1` gets engraved too". A seeds-only bundle made
    with `--no-mk1` gets new accounts from the same seeds with no new
    plate at all. That is exactly the "skip engraving its card"
    temptation §4 exists to prevent.
  - **Scenario.** The owner derives a new set on account 5 of the same
    seeds, never engraves its card, and the heir's seeds-only `export` on
    the old card finds nothing.
  - **Fix.** For a `--single-owner --no-mk1` card, have `create` print
    "no new plate marks this change: engrave this card and put it in
    every kit before the first deposit (I2)". State the exception in §4.

### Nit

- **N1.** §4's list of fields whose change makes a new set ("keys,
  template, slot table, deltas or anchors, horizon, own-wallet marks,
  seat map, bundle list") does not name the Fingerprints and Pubkeys
  TLVs or the key check. Say "any card byte, or any key".
- **N2.** §3 places the future fields "after the horizon field and
  before U, or after the floor flag", without saying whether a floor
  value precedes the successor fields. v1 never parses either, so this
  belongs to the draft, but §3 should either say "in an order the later
  version defines" or fix it.
- **N3.** §7 `create`'s "whether a seed change alone would change the
  card's bytes" line should be replaced (see I1, fix 4).

## Part 3: does "one card per key set" reopen r9–r12 findings?

| Finding | Status under v1 |
|---|---|
| r9 I1, I2; r10 I2, I3; r11 I2, I3; r12 I1, M3, M5, M6 (stubs, b, floor, retirement) | Moot: the mechanisms left with the draft. |
| r9 I3 (old key set found only through the old card) | Closed by §4 "keep the old card and its plates" when card bytes differ. **Reopened** when they do not (I1). |
| r9 M3 (horizon and marks in the set id) | Still consistent: they stay outside the set id, and a change costs a migration, which was r9 M3's option (a). |
| r9 M5 (a stale kit never learns of the successor) | The `export` cause line survives. The "every kit before the first deposit" half, which lived in the retirement rule, is **reopened** (I2). |
| r10 I1 (shorter-horizon engraving) | Closed for honest use: a horizon change needs new accounts, hence a new P and a new set id. Still open under a false sibling attestation, as r12 M4 left it (M2). |
| r10 M5 (cards sharing a set id) | Still stated in §7. Its digest dedup ("two cards with the same digest are one engraving") is wrong in the I1 case, where one digest covers two key sets. |
| r10 M6, r11 M1–M3, r12 M4, M6 | Moot or subsumed (M2 for r12 M4). |
| r11 I1, r12 M1 (digest preimage, bit packing) | Unaffected; still stated in §3. |

## Part 4: header parse with the reserved flags

The header still parses in one pass:

1. version;
2. the ten presence flags, where the successor flag is refused as soon as
   it is read;
3. the deltas and anchors;
4. the horizon (5 bits), then the floor flag, refused as soon as it is
   read;
5. U, then S;
6. the preset or rows (widths from U);
7. the own-wallet field (width from S and the mark bits);
8. m, the seat map and the key check;
9. the bundle list, whose label bound comes from the seat map already
   read.

The checks that need later data run after the payload, as §3 already
says: U and m against the payload, the delta and anchor presence rules,
and the kind-0 entry against the card's own set id. No field's width
depends on a later field.

Both reserved bits enter the card digest's H. The successor bit enters
the set-id preimage as 0. The floor bit leaves the set id with the
horizon field. §5b's "4 flag bits" and §9 Q1 agree with §3. The only
issue is the versioning semantics (M1).
