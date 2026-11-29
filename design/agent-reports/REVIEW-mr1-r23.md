# REVIEW mr1 r23: r22 fold + Q27 scan modes, Q22 default

Reviewer: adversarial single-agent review (Claude), 2026-09-28.
Scope: `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` (a2380f7) read in
context of the full spec, against `REVIEW-mr1-r22.md`. Owner rulings (Q27
scan modes, one Δ per card min 16,384, Q22 default only, §9 closed
rulings) are taken as fixed. `DRAFT_refugium_rotation.md` is out of scope.

(Findings appended as the review proceeds.)

External facts verified (Bitcoin Core source, fetched 2026-09-28 from
`bitcoin/bitcoin` master and tag v29.0):
- `scantxoutset` scan objects (`src/rpc/util.cpp`,
  `EvalDescriptorStringOrObject`): the default range is `{0, 1000}` and the
  loop is `for (i = range.first; i <= range.second; ++i)`, so an object
  with no `range` scans **1001** indexes, 0 … 1000 (RPC help: "a range
  needs to be specified … if different from 1000"). A numeric `range: N`
  means `[0, N]`, inclusive.
- Range bounds (`src/script/descriptor.cpp`, `CheckDescriptorRangeBounds`):
  begin ≥ 0; `(end >> 31) == 0` (end ≤ 2³¹ − 1); `end < begin + 1000000`
  (so at most 1,000,000 indexes per object); begin ≤ end. The spec's
  "Core's per-descriptor range limit" of 1,000,000 is correct, and every
  quick window `[k·1000, k·1000 + 999]` is inside the bounds.
- `scantxoutset` result: each unspent carries `desc`, "a specialized
  descriptor for the matched output script", built by `InferDescriptor`
  with the scan's signing provider, so its keys carry origins ending in
  the derivation index. No field gives the index directly, and the result
  does not say which scan object matched.
- `importdescriptors` (v29.0 `src/wallet/rpc/backup.cpp`): a ranged
  descriptor with no `range` imports `[0, keypool)` with the warning
  "Range not given, using default keypool range" (`DEFAULT_KEYPOOL_SIZE`
  = 1000, `scriptpubkeyman.h`); `range` is inclusive; a ranged descriptor
  may not carry a label; a descriptor with no private keys is refused on
  a wallet with private keys enabled ("Cannot import descriptor without
  private keys to a wallet with private keys enabled"), so a watch-only
  (`disable_private_keys`) wallet is needed; a timestamp-0 rescan over
  pruned blocks fails with "Rescan failed for descriptor with timestamp
  0 … could be caused by pruning".
- Core's wallet applies its **own gap**: `DescriptorScriptPubKeyMan::
  MarkUnusedAddresses` advances `next_index` past any used index and
  calls `TopUp`, which extends `range_end` to `next_index + keypool_size`
  with no check that the descriptor is active (`TopUpWithDB`). So during
  an import rescan an inactive ranged descriptor is extended by 1000
  (`-keypool`) past every used index it sees.
- Arithmetic: 16,384 × 600 s = 9,830,400 s; 65,536 blocks × 9 min =
  409.6 days ("≈ 410"); seat-letter flag 5 + 4m gross and 4 + 4m net
  (16 and 20 bits for m = 3, 4). All correct.

## 1. r22 findings: status

| r22 | Status | Residue |
|---|---|---|
| I1 (child index 1 = Lightning) | **Fixed by owner ruling**: 0 … 15 reserved, other uses ≥ 16, printed before the words, vector. | §1a still says every lettered/`held` entry "covers" the 32 reserved children and lists them as restorable (M3); a Lightning child at ≥ 16 has a random letter (M4). |
| I2 (heir holds hot path via parent) | **Fixed**: spend-today counts the parent, `create` refuses a parent an heir lists, refusal vector. | Parent chosen by letter on a shared-letter `upgrade` (M5); spend-today tests slot 0 only (M6). |
| I3 (`hot` kit and `export`) | **Fixed**: order (a), (d), (b)/(c); (d) only when the parent is given; `export --child`; vector. | (d) now runs before (c) and can displace a real seed (I1 below); `--child` is not checked against the card (M7). |
| M1 | **Fixed** (binary tap tree). | — |
| M2 | **Fixed** (§5c and §7 `verify`). | — |
| M3 | **Fixed** (order, parent's letter never free). | The vector for it does not exercise the new clause (N2). |
| M4 | **Fixed** (fingerprint first; vector states no `--same-seed`). | — |
| M5 | **Fixed** (per seed). | A parent that fills no seat and that no role lists is caught by nothing (M8). |
| M6 | **Fixed** (four refusals). | — |
| M7 | **Fixed** (open test, first receivable epoch, no override, `upgrade` epoch-0 warning). | Slot 0 only (M6). |
| M8 | **Fixed** (cold seed defined, parent may fill no seat, owner-heir example). | The example command omits mandatory arguments (N3). |
| M9 | **Fixed** (preset writes `delta_blocks` = 65,536 unless given, printed; §7 statements aligned). | `--delta-seconds` with a preset (N4). |
| N1–N6 | **Fixed**. | — |

`--range` survives only in the status block and the "removed" note
(§7 `export`). No synopsis or rule uses it. "range 1000" in §4 and §7's
scan-cost examples now means the quick scan's first window, which is
consistent.

## 2. Findings

### Critical

None.

### Important

#### I1. The new order puts (d) before (c), and on a card without a TLV (d) can put a stranger's child into a cold seat or the hot seat, displacing the right seed

**Where.** §5c precedence (d): the child "derived from each given seed
with the entry's (parent's) letter … fills the seat whose letter equals
the child's own letter when (a) did not fill it, and, with a TLV, only
when its master fingerprint equals that seat's". The new order: "(a),
then (d), then (b) or (c) … (b) and (c) never fill a seat that (d)
filled. When the parent is given … a given seed of the child's letter
that is not that child is an extra seed". §7 `verify` repeats the order.
§5c "Recovery from seeds" allows extra seeds, and §5c says letters need
only be distinct across the seeds **the heir holds**.

**Defect.** Without a TLV, "the parent is given" can only mean "a seed
with the parent's letter is given". Nothing checks that this seed is the
parent. The card does not mark its hot seat (§5c), so (d) fills
whichever seat has the derived child's letter. That seat can be a cold
seat or the heir's own seat, even though the heading says "hot seat
only" and the text says "no child ever fills a cold seat". Before this
fold the order was unstated. Now (d) is normative and runs first, so it
wins, and (c) is then forbidden to correct it. The heir may lawfully
hold a seed with the parent's letter. A `hot` kit, the r22 I3 fix,
never holds the parent, so the heir's other seeds (their own wallets,
seeds for other cards given in the same `--card` run) may carry that
letter without breaking the "distinct across every seed the heir holds"
advice.

**Scenario.** A `--no-fingerprints` card from the r21 I3 vector:
`tr(NUMS,{pk(@0),{pk(@1),and_v(v:pk(@2),after(1260000))}})`, `--hot @1
--hot-child A:24`, seat map A, K, H. Bob's kit is `heir:H,hot`. Bob also
runs his own single-sig wallet on seed A′, whose letter is A (1/16 for a
pre-existing seed). The bundle has a second card that uses A′, so he
runs `export --card <other> --seeds H,<child>,A′ --keys <A plate>`.
- (a) fills seat A from the plate.
- (d) runs, since "a seed of the parent's letter" (A′) is given, and
  derives child 24/i of A′. Its letter is random. With probability 1/16
  it is H, and (d) fills **Bob's own seat H** with that stranger child.
  (c) may no longer fill it with the real H, which becomes an extra seed
  under a warning that calls H "the hot seat's" letter.
- With probability 1/16 it is K. The stranger child fills the hot seat,
  and the real child plate becomes an extra seed.

Either way one seat holds a wrong key. Since an address needs every xpub
(§1a), **every member of the card is underivable**, and `export` reports
a clean empty scan. Its "found nothing" causes do not name this one.
The warnings `export` prints (plate/seed disagreement on seat A, and "has
letter H, the hot seat's") point to A′ being in the wrong kit, not to a
child in Bob's own seat. The grade is Important, not Critical, because
the result can be recovered by rerunning without A′. But it breaks the
fold's own claim that "a `hot` kit seats the hot seat on a card with or
without a TLV, and every member stays derivable from it".
`member --for-spend` gives a wrong script for the heir path. The same
happens to the creator's kit when a wrong passphrase on the parent turns
the derived child's letter into a cold seat's letter.

**Fix.** Let (d) fill a seat only when its letter is the letter of no
given seed other than the derived child, on a card without a TLV. When
it is, make the two fillings candidate seatings: `export` scans both
under K!, and `member`, `address` and `verify` refuse and name both.
Also let (d) fill only a seat that no cold-seat rule could fill. A
declared `--child` (M7) could also pin the hot seat. Add the scenario
above as a vector.

#### I2. The quick scan's extension rule has no actor and no stated means, since Core's result does not say at which index a hit lies

**Where.** §7 `export`, quick mode: "If any unspent output is found in
the top 100 of a descriptor's range (900 … 999 …), the next 1000
indexes of that member are scanned, and so on while the rule holds:
`export --next <e>/<s>/<k>` emits … and every run prints the rule beside
each scan object with the ready `--next` command". Also §7 "Recovery,
Index windows" and §3's frozen list, which freezes the rule.

**Defect.** `mr` is offline. It emits scan objects and never sees the
result. The heir pastes them into Core, whose `scantxoutset` result
lists unspents with `txid`, `vout`, `scriptPubKey`, `desc`, `amount`,
`height` and so on. No field gives the derivation index. The result does
not even say which scan object matched: each unspent carries only an
inferred descriptor (`InferDescriptor(script, provider)`). The index can
be read only from the key-origin paths inside `desc`, such as
`[fp/Pr'/0'/3'/<c>/905]`, and only when inference succeeds. The spec
says neither who decides that a hit lies in 900 … 999 nor how. So in
practice the heir either runs `--next` for every member, which the spec
does not ask for and which costs a pass per window, or for none. The
rule is the only thing that makes the default mode reach index 1000 and
up, and it silently does nothing.

Also, a scan object with no `range` scans 0 … **1000** in Core (default
`{0, 1000}`, inclusive loop), not 0 … 999. The spec says "over indexes
0 … 999", so the objects must carry `"range": [0, 999]` explicitly.
Otherwise the frozen window and the top-100 band (900 … 999 against
901 … 1000) differ between ports.

**Scenario.** The hot seat's slot-0 member at the first receivable
epoch is the owner's daily path, as §5c intends. Over two years it hands
out 1,400 receive addresses. The owner spends most early outputs, and
about 0.4 BTC sits on 12 UTXOs at indexes 930 … 1,380. The heir runs the
default `export` and pastes 1,472 scan objects. Core returns a flat list
of unspents whose `desc` strings the heir cannot read. The heir sees a
few hits, takes them for the whole, and never runs `--next 0/0/1`. The
funds at 1,000 … 1,380 stay unfound, although the rule was written to
find them.

**Fix.** Give the rule a mechanical form that needs no reading of
`desc`:
- (a) Emit each window's top 100 as its **own scan call**, a "probe"
  object `range [k·1000+900, k·1000+999]`, with the lower 900 in the
  main call. Any hit in the probe call's result then means "run the
  printed `--next`".
- Or (b) let `mr export --results <scantxoutset JSON>` read Core's
  output, parse the index from each `desc` origin, and print the `--next`
  commands itself.

In either case, write `"range": [a, b]` explicitly in every object, and
say in §7 that Core's default is 0 … 1000.

### Minor

- **M1. `--history` with Core is described as a gap-20 loop, but Core applies its own gap of 1000. The JSON's `range` and the wallet and node prerequisites are unstated.**
  - **Where.** §7 `export`, `--history`: "for a backend with an address
    index … or a rescan (Core `importdescriptors` JSON with `"active":
    false` and `"timestamp": 0` …): the gap rule, checking the first 20
    … `--next <e>/<s>/<k>` with `--history` emits indexes k·20 … k·20 +
    19".
  - **Defect.** For Core each `--next` window is a new import with
    timestamp 0, so each step of the loop costs a full-chain rescan, which
    takes hours. It is also unnecessary. Core imports a ranged descriptor
    with no `range` as `[0, keypool)`, which is 0 … 999 by default, with
    a warning. During the rescan, `MarkUnusedAddresses` → `TopUp` extends
    every imported ranged descriptor, active or not, to `next_index +
    -keypool` (1000) past each used index. The spec does not say which
    `range` the JSON carries. It also omits that the import needs a
    watch-only descriptor wallet (`createwallet … disable_private_keys=
    true`; otherwise "Cannot import descriptor without private keys to a
    wallet with private keys enabled"). And it omits that a pruned node
    fails a timestamp-0 rescan ("Rescan failed … could be caused by
    pruning"). This fold makes `--history` the advised path for member
    (0, 0) of an upgraded set and for the cheap hot wallet, so these gaps
    now matter.
  - **Scenario.** A heir on a pruned node follows the printed advice to
    run `--history` for member (0, 0). The import fails, and the output
    does not tell them why. Or a heir on a full node runs the k·20 loop
    by hand and pays a multi-hour rescan per window of 20.
  - **Fix.** Split `--history` into two outputs:
    - An **address-index** output (Electrum/Esplora), which uses the
      k·20 `--next` loop.
    - A **Core rescan** output: one `importdescriptors` call with an
      explicit `"range": [0, 999]`, which relies on Core's keypool gap of
      1000 (`-keypool`) and needs no `--next`.
    Print the prerequisites with the Core output: a watch-only descriptor
    wallet and an unpruned node, or `rescanblockchain` from the set's
    first block when blocks are held.

- **M2. `--next` names only a member (e, s): it cannot name the card, the seating or a bundle account, and the `--heir-file` fallback cannot extend at all.**
  - **Where.** §7 `export` synopsis `[--next <e>/<s>/<k>]`, together with
    `--card …`, `--try-seatings`, colliding-letter seatings, the
    seed/plate candidate seating (r22 M2), and "the account is scanned in
    the same scan mode as the card's members". `--heir-file` is "a
    pre-exported fallback that needs no `mr` tool".
  - **Scenario.**
    - With `--card` given, (e, s) exists on both cards, so it is not clear
      which card's window is meant.
    - With 6 labelled seatings, a port may emit the next window for all
      six, or refuse.
    - The cheap hot wallet `A/24/i:86:0`, or a `held` account, with a hit
      at 950 has no (e, s), so its next window cannot be asked for.
    - A heir working from the heir file only, with no `mr`, is told to
      run `mr export --next`.
  - **Fix.** Define the `--next` target as `[<card digest prefix>:]<e>/<s>/<k>`
    or `<entry>/<k>`. Say that `--next` emits the window for every
    seating the same inputs produce, counted under K!. In the heir file,
    print the rule as "edit `range` to `[k·1000, k·1000+999]` and rerun",
    which needs no tool, since the descriptors are ranged.

- **M3. §1a and §3 still have lettered and `held` entries "cover" the 32 conventional children and list them as restorable, which now contradicts the reservation of 0 … 15 for the hot seat.**
  - **Where.** §1a: "An heir with a seed tries exactly these 32
    children: every bundle-list account entry without the child flag, a
    letter's or `held`, covers them"; "Restored: … BIP-85 children at the
    convention's indexes". §3's frozen list: "including the BIP-85
    children each kind-2 entry covers". §7 `export`: "for that seed's 32
    conventional BIP-85 children". Compare the new §1a: "Indexes 0 … 15 …
    are reserved for `mr`'s hot seat … none may already serve another
    wallet".
  - **Scenario.** An owner reads "Restored: BIP-85 children at the
    convention's indexes" and "`held` covers them". They put a BIP 84
    savings wallet on child 24/2 of seed A and rely on `held:84:0`.
    Next year `create --hot-child A:24` on a new card finds 24/0 and 24/1
    taken and picks i = 2. The words printed "for the device" are the
    savings wallet's, which is exactly the r22 I1 harm that the
    reservation was meant to remove. The reservation warning is printed
    only at that `create`, after the owner followed the other sentence.
  - **Fix.** Say that the conventional children are scanned only to find
    hot children, and that no other wallet may live there. Drop "BIP-85
    children at the convention's indexes" from "Restored", or restrict it
    to the hot children the entries name. Or stop deriving the 32
    children for entries without the child flag, which also removes a
    32× derivation cost. Update the frozen-list wording to match.

- **M4. A child at index 16 or higher has a random letter, but §1a tells the owner to name it in the bundle list "by its own letter", and nothing makes that letter free.**
  - **Where.** §1a: "A Lightning node, or any other use of a BIP-85
    BIP-39 child, takes index 16 or higher … back it up as its own seed
    (its own ms1 plate, named in the bundle list by its own letter as a
    seed that fills no seat)". §9 Q34: a lettered entry "whose letter no
    seat uses names a seed that fills no seat".
  - **Scenario.** The Lightning child at 24/16 of seed A has letter B,
    which is also a cold seat's letter on the card. The entry `B:84:0`
    then names cold seed B's account, not the Lightning seed's. When the
    heir gives both B and the Lightning plate, two seeds share the used
    letter B. `member`, `address` and `verify` refuse, and `export`
    doubles its seatings. The owner followed the new advice exactly.
  - **Fix.** Advise, and check in `create` when the parent is given, the
    **first index ≥ 16 whose letter is free** by the same rule as the
    hot seat. Or name such a child by its parent, the way the hot child's
    entry is named (child flag with an index ≥ 16), and extend the child
    flag's index range.

- **M5. `--hot-child <letter>` cannot pick one of two seeds that share a letter, which `upgrade` admits, and the heir-parent refusal is then per letter.**
  - **Where.** §7 `upgrade` synopsis `[--hot-child … [--hot …]]` and
    §5c: `upgrade` admits two seeds of one letter, told apart as
    `letter#fingerprint` in roles (r21 I2, r22 M5). `--hot-child
    <letter>:<12|24>` "derives the hot seed from the cold seed with that
    letter". The refusal of "a `--hot-child <L>` whose parent an heir
    role lists" is keyed on L. The bundle entry `C/24/i:86:0` names the
    parent by letter.
  - **Scenario.** Take the r21 I2 BIP 48 vector (C1 and C2 share C) and
    add `--hot @3 --hot-child C:24`. Which seed is the parent is not
    specified. If Bob (cosigner, `C#<C2>`) were an heir, the refusal
    would fire or not depending on whether the port compares letters or
    seeds. `export` from Alice's kit derives child 24/i of both C1 and C2
    for the entry and prints two "cheap wallets".
  - **Fix.** Accept `--hot-child C#<fingerprint>:<len>` and refuse a bare
    shared letter, as `--role` does. Or refuse a shared letter as a
    parent outright. Key the heir refusal on the parent seed.

- **M6. The heir's spend-today test checks slot 0 only, so an heir path that a consented `open` row opens today passes silently.**
  - **Where.** §5c heir role: "satisfy a spending path **of slot 0**
    that is open for a deposit at the tip at the first receivable epoch".
    §6 admits rows that open paths with `--open-slot`.
  - **Scenario.** A row s = 2 opens the heir leaf's `after()` for a
    "gift" slot, and the owner passes `--open-slot` for it. Heir Bob's
    kit, `heir:H`, then spends every deposit at slot 2 today. `create`
    neither refuses nor adds a kit note. The `hot` token's note names
    slots, but the heir's own seed gets no such note. The principle "the
    heir never holds a path that spends today" is then true only at slot
    0.
  - **Fix.** Run the test at every slot's first receivable epoch. At
    slot 0 keep the refusal. At a row whose opening the owner consented
    to (`--open-slot`, or the own-wallet open-consent bit), print a kit
    note, "this kit spends deposits at slot s today", in the same form as
    the `hot` note.

- **M7. `export --child` is not checked against the card, and its edge cases are unspecified.**
  - **Where.** §7 `export`: "the account of every given seed that
    `--child <n>=<letter>/<len>/<i>` declares to be that child … the
    declaration is the heir's".
  - **Defect.** The following are unspecified:
    - What happens when the declared `<letter>/<len>/<i>` matches no
      child entry on any given card.
    - Whether `n` counts before or after merging (§5c merges identical
      seeds; `--accept-12-word` settles this for its own flag).
    - That `--child` requires `--seeds`.
    - What happens when the declared seed's master fingerprint differs
      from the hot seat's TLV fingerprint, although the TLV identifies
      the hot child exactly.
    - What happens when a parent is given and the declared seed is not
      its child.
  - **Scenario.** The heir types `--child 1=A/24/0` while the entry is
    `A/24/1`, or points `n` at their own seed H. One port refuses. Another
    prints H's BIP 86 account 0 as "the cheap hot wallet", and the heir
    sweeps the wrong wallet or reports the hot wallet empty.
  - **Fix.** Refuse a declaration that matches no entry, and one given
    without `--seeds`. Count `n` as `--passphrase` does. When the card has
    a TLV and the declared entry's child fills a seat there, require the
    declared seed's fingerprint to equal that seat's ("seed n is not the
    hot child of set <id>"). When the parent is given, require the
    declared seed to equal the derived child.

- **M8. A parent that fills no seat and that no role lists is caught by no rule, so its ms1 plate goes into no kit.**
  - **Where.** §5c "Cold seed": the parent may "fill no seat, **in which
    case the creator's role lists it**". This is worded as a fact, not as
    a check. The kit rule has "`create` refuses a seat whose seed no role
    lists … the hot seat is exempt, since it is held through its parent",
    and it refuses a listed letter that no seat or entry uses, which is
    the other direction.
  - **Scenario.** `create --template-preset owner-heir --hot @0
    --hot-child A:24 --seeds A,H --role alice=creator:H --role
    bob=heir:H`, where the owner forgot A in Alice's list. No seat is
    A's. The hot seat is exempt. No listed letter is unused. Nothing
    refuses. Seed A's ms1 plate is in no kit, and both kits get an mk1
    plate for the hot seat. The cheap hot wallet, and any spend by the
    hot path once the phone is lost, is unrecoverable from every kit. In
    this preset that is the owner's only path.
  - **Fix.** Refuse, with no override, a `--hot-child` parent that no
    role lists ("no kit holds seed A, the hot child's parent"). More
    generally, refuse any `--seeds` seed that no role lists.

### Nit

- **N1.** §4, §7a and §9 Q27 say "one Δ for every slot" and "the card
  keeps one Δ". A card may carry both `delta_blocks` and `delta_seconds`
  (§3, §4, and "the minimum applies to every delta the header carries").
  Say "one Δ per lock kind, shared by every slot".
- **N2.** The r22 M3 vector ("child 24/0 has letter A, the parent's own,
  which is not free") uses seeds A, B, H with A filling seat `@0`. There
  A is already excluded as "another seat's" letter, so the vector passes
  under the old rule too and does not exercise the new clause. Put the
  case on the owner-heir hot example, where A fills no seat.
- **N3.** The owner-heir hot example "The command is `create
  --template-preset owner-heir --hot @0 …`" omits arguments §7 makes
  mandatory: `--height`/`--time`, `--slots` or a slot-table `--preset`
  ("still given explicitly"), and the sibling question. A port that turns
  it into a vector gets a refusal. Write "(with the usual tip, slot table
  and sibling arguments)" or spell them out.
- **N4.** The preset writes `delta_blocks` = 65,536 "unless
  `--delta-blocks` is given". With `--delta-seconds` alone (and `--epochs`
  with an anchor), the card then carries both deltas silently apart from
  the print. Say whether a given `--delta-seconds` suppresses the preset's
  block Δ.
- **N5.** The r21 I3 vector puts parent A on `pk(@0)`, an unlocked
  single-key path. The new §1a and §5c rule warns for exactly this
  ("seed A is a single-sig cold key and a BIP-85 root"). The vector
  should list that warning among its expected output, since a port that
  omits it still passes the vector as written.
- **N6.** `--hot-child` without `--hot` (§10: "makes only the cheap
  wallet") is refused with no override when an heir lists the parent.
  The stated reason, "that heir would hold the hot path through the
  parent", does not apply when there is no hot path. Either keep the
  refusal and give the §1a reason (a BIP-85 root on an heir-alone key),
  or limit it to cards with `--hot`.

## 3. Checks that passed

- **Seating order.** §5c (a), (d), (b)/(c) and §7 `verify` ("a plate
  fills its seat; then the hot seat from its bundle entry's child when
  the parent is given; then by fingerprint … else by letter") agree.
  `member`/`address` "(for the hot seat, the child the bundle entry
  names)" is compatible, since a `hot` kit fills it "by a seed of its
  letter". `export --child` is consistent across §1a, §3, §5c (the
  `<n>=<parent>/<len>/<i>` form and the `--child 2=A/24/i` vector) and
  the §7 synopsis. The residue is I1 and M7.
- **Spend-today and the parent refusal.** The r22 I2 refusal vector
  parses as a binary tap tree. `thresh(2,pk,s:pk,s:pk)` types in a
  leaf. Heir Bob lists H, the parent, and is refused by the `create`
  parent rule, and by the spend-today test if that were reached. The
  `hot` token set aside is safe, because the §7 `--hot` test keeps the
  hot seat out of every other fragment, so `hot` plus the heir's seed
  cannot complete a quorum. Residue: M5, M6.
- **Index reservation.** It is consistent in §1a, §5c, §7 `create` and
  §9 Q25 ("either length", 16 or higher for any other use, printed before
  the words). With `--hot-on` the index comes from the other card, and
  the four r22 M6 refusals (letter, length, key by xpub or TLV
  fingerprint, conflicting cards) are well defined. Residue: M3, M4.
- **Same-seed guardrail.** Fingerprint first, and letters only when a
  fingerprint is unknown. It runs in `upgrade`. `create` never admits a
  shared letter, so fingerprint-first changes only `upgrade` outcomes.
  The r21 I2 vector is consistent with it.
- **Per-seed kit rules.** `letter#fingerprint` is used in the no-kit
  refusal, the every-seat count and "two lists name the same seed".
  Residue: M8 for the seatless parent.
- **Scan modes.** The quick windows are inside Core's bounds (≤ 1,000,000
  indexes per object, end ≤ 2³¹ − 1). The `--history` window rule covers
  at least a standard gap-20 scan: the window after the last used index
  u always reaches u + 20 or more. The `address` warning at I ≥ 1000
  matches the quick window, and the frozen list names both modes'
  windows. The batching claim "at most 1,000,000 scripts (also Core's
  per-descriptor range limit)" is correct. Residue: I2, M1, M2.
- **Preset Δ.** It is consistent in §4 (suggested 65,536), §7 presets
  ("writes its template and its default `delta_blocks`"), the "required
  iff" sentence, the "no silent default" note and §9 Q3. The printed
  duration of 409.6 days is right.
- **§3 sizes.** Unchanged, since no field was added. The seat-letter
  gross and net figures are right. **§5c vectors:** the identity-map
  vector, the r21 I2 vector (no `--same-seed`), the r21 I3 vector (binary
  tree, `hot` kit contents: ms1 H, child plate, mk1 A) and the hot-seat
  vectors are internally consistent, apart from N2 and N5.
- **§9.** Q22 is open and marked as a current default in §6 and §9. Q27
  is closed consistently with §4, §7 and §7a (migrate-on-spend printed by
  `create` and by `member --for-spend`, no stride, two modes, tiers via
  Q3). Q25 carries the reservation. No closed question contradicts the
  body.
- **Removed options.** `--range`, `--hot-seed`, `--hot-letter` and the
  old "top 10 %" warning appear in no synopsis or rule.
- **Migrate-on-spend text** agrees with §7a's per-member duty ("no change
  output", "change explicitly to the current epoch") and correctly says
  that a `wsh` spend reveals the heir key and the deadline.

Critical: 0, Important: 2, Minor: 8, Nit: 6
