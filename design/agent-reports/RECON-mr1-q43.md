# RECON: mr1 §9 Q43, minting from the hot child's public record

Read-only recon for the Q43 fold. Sources, as read on 2026-10-05:

- spec `design/SPEC_refugium_mr1.md`, master 08e77e9 (16,677 lines);
- UI spec `refugium-wallet/design/SPEC_ui_refugium_wallet.md`
  (3,450 lines), plan `IMPLEMENTATION_PLAN_mr_gui_v1.md` (4,136
  lines), `FOLLOWUPS.md` entry `mr-gui-m0e-hot-child-public-record`;
- build worktree `/home/claude/mr-build` at f213845 (branch
  `claude/project-thread-o0042a`), crates `mr-codec`, `mr-cli`.

"L" means a line of the mr1 spec unless another file is named.
*Inferred* marks anything not read directly from a source.

---

## 0. Q43 as it stands (L16453-16469)

> "Every cold seat already mints without a seed (`--keys`, with
> letters from `--seat-map` or `--word1`), but `--hot-child`, and
> `--hot-on` with it, derive the hot child from its parent seed (§5c,
> §7 `create`). The online app holds no cold seed, so `create` should
> take the child's public record (parent letter, length and index,
> the child's letter, its key at the hot seat's path and its BIP 86
> account) in place of the parent, with the closing sitting confirming
> that the child is that parent's. It should cover `--hot-on` too
> [...] Open questions it raises: the sibling history check, which
> reads sibling cards' child entries, is then confirmed only in the
> closing sitting; a child read from a signer's BIP-85 menu may be
> tried at several indexes; and whether later cards name a shared hot
> child in their bundle list, since only the first card carries it.
> **Open**: designed in a later fold; until then the app's plan §9
> item 6 applies."

---

## 1. Every spec rule touching the hot child

### 1.1 §1a BIP-85 convention (L4649-4711)

- Children only at `m/83696968'/39'/0'/{12,24}'/{i}'` (English),
  i = 0 … 15: "the hot seed at the first index whose child's letter
  is free on the card (§5c, owner, closing §9 Q25), usually 0"
  (L4650-4653).
- "**Indexes 0 … 15 of a cold seed's BIP-39 children, of either
  length, are reserved for `mr`'s hot seat** (r22 I1): `create` may
  pick any of them, so none may already serve another wallet"
  (L4653-4655). Other uses take 16 or higher (L4656-4657).
- "A child carries **no BIP-39 passphrase of its own** (it depends on
  its parent's, above)" (L4679-4681). The child's words, fingerprint
  and letter all depend on the parent's passphrase (L4606-4611:
  "a wrong one gives another child").
- "the heir's scan tries **only the child a bundle entry with the
  child flag names** (§3), from its parent or from the child's own
  plate given with `--child` (§7)" (L4685-4688).
- "given the owner's seeds, `create` derives each seed's 32 children
  and refuses a child on any seat but the hot seat (r21). Without the
  seeds it prints that children cannot be detected" (L4703-4706).
- For the parent, `create` "refuses a parent that an heir lists or
  that no role lists (r23 M8), and warns for a parent that alone
  satisfies a cold single-key path" (L4708-4711).

### 1.2 §3 the card: what it stores about the hot child

The bundle list (L5108-5230). Kind-2 layout (L5114):

`kind(2) | held(1) | [if held = 0: letter(4) | child(1) | [if child =
1: len(1) | index(4) | child_letter(4)]] | purpose(2) |
account(varint)`

- Child flag set: "the 1-bit length (0 = 12 words, 1 = 24) and the
  4-bit index i (0 … 15) name the conventional BIP-85 child [...] the
  hot seed's cheap wallet is `A/24/i:86:0`: the **parent's** letter
  A, the child's length and index" and "the 4-bit **child letter**
  (r24 M6) is that child's own letter (word 1 of its mnemonic), which
  `create` reads when it derives the child [...] it names the hot
  seat: when the card has one, it is the seat of that letter"
  (L5121-5133).
- "**An entry with the child flag covers its account number at all
  four purposes**" (L5136-5141).
- "**A kind-2 entry without the child flag covers its seed only**
  [...] **never that seed's BIP-85 children** (r23 M3)"
  (L5142-5144).
- Decode rules (D): a child letter equal to its own parent's letter
  is refused, as is one that is "the letter of two seats of the seat
  map"; "a second kind-2 entry with the child flag (at most one entry
  carries it)"; a child letter on a seat failing the hot-seat test
  (L5182-5193).
- "**The list is fixed for the set's life** (r18 M4, §4): an older
  card can never name a newer card, or a hot wallet made later"
  (L5219-5221). Child entry size: 23 bits (L5223).
- Seat map: "The hot seat carries **the hot child's own letter**
  (word 1 of the child's mnemonic), which no other seat has, and
  which the hot entry carries as its child letter" (L7590-7593).
- Fingerprints TLV (0x01): written on every card unless
  `--no-fingerprints`, "one master fingerprint per seat" (L8995-9000).
  For the hot seat that is the **child's** master fingerprint: "a
  parent that **fills no seat** is confirmed by nothing on the card
  (the TLV holds the child's fingerprint)" (L9988-9989). A
  cheap-wallet-only child fills no seat, so **no fingerprint of it is
  on the card**: only its 4-bit letter is (*inferred* from L8995-9000
  plus §3: the TLV is per seat).
- Pubkeys TLV (0x02): closed set Fingerprints, Pubkeys,
  OriginPathOverrides (L5278-5281). `create` mints keyless cards
  (*inferred*: the Pubkeys TLV comes from an md1 that `upgrade`
  embeds; I found no `create` rule writing it).
- The retired list is **not** on the card: "**The retired list is an
  input, not a card field**" (L9826-9830).

So the card carries, per hot child: parent letter, length, index and
child letter (child entry); the hot seat's letter (seat map); the
child's master fingerprint at the hot seat (TLV, when there is a hot
seat and fingerprints are on); the hot seat's key is on the hot
seat's mk1 plate, not the card (§5c kits).

### 1.3 §5c hot seat (L9156-10120)

- "**BIP-85 children** [...] the hot seat's child is a **separate
  seed** [...] for the hot seat only; a child **never fills a cold
  seat**" (L9140-9145); detection only with `--seeds`; otherwise the
  print "BIP-85 children cannot be detected: never put a BIP-85 child
  of a set's seed on a cold seat" (L9150-9151).
- The hot seed X "is **always a BIP-85 child of a cold seed** (owner,
  r21, closing §9 Q25), so it needs no ms1 plate of its own"
  (L9158-9160).
- Hot seat key: "That key is the hot child's key at the hot seat's
  convention path, which `create` derives (*default*, E47): `--keys
  @j=` for the hot seat is optional, and a key given there must be
  that derived key, else `create` refuses [...]" (L9168-9175).
- Hot-seat test (L9176-9200), frozen, seed-free (tree only).
- **Separate cheap wallet** (L9233-9245): "A plain BIP 86 key-path
  wallet, account 0 (`tr(<key>)` at `m/86'/coin'/0'`), on the same
  seed X [...] The bundle list names it by the parent's letter with
  the child's length and index (`A/24/i:86:0`) [...] It has **no heir
  path**".
- **Hot/cold guardrail** (L9246-9405): refuses a hot letter on any
  other seat of this card; across given cards, "refuses, with no
  override, a hot seed that is the seed of a seat of any card given
  with `--sibling` or `--bundle-card`, by master fingerprint [...] or
  by its identified key [...] at that seat compared with the hot
  child derived at that seat's path" (L9254-9261), letter-only print
  otherwise (L9270-9276); md1 cards (L9309-9326); the reverse order,
  "a cold seed of this card that is the hot child a given card's
  child entry names" (L9327-9351). "In every test of this guardrail
  the hot child is **its own seed** [...] never its parent"
  (L9401-9405).
- **One hot device on several sets** (L9406-9497): `--hot-on
  <set-id>` "must also be given as `--sibling` or `--bundle-card`";
  "With it, `create` does not search for a child index: it takes the
  child that card's hot entry names" (L9419-9422); refused when the
  child's letter is not free here (L9423-9430), when the child "is
  **not the child at the floor**" (L9429-9452), when the card is
  compromised (L9452-9454); r22 M6: refused when the `--hot-child`
  letter or length differs from the entry's, and "a derived child
  whose xpub at the other card's hot seat is not that card's key,
  compared by xpub from `--sibling-keys` or by master fingerprint
  from that card's Fingerprints TLV ('seed <L> is not the parent of
  set <id>'s hot child [...]'), and, when neither is available,
  'cannot confirm the hot child of set <id>: pass its
  `--sibling-keys`'" (L9470-9478).
- **Hot seed from a BIP-85 child** (L9497-9532): "`--hot-child
  <letter>:<12|24>` derives the hot seed from the cold seed with that
  letter, which must be given in `--seeds` (the only way to derive
  the child) [...] `create` takes the **first index i in 0 … 15 whose
  child's letter (word 1) is free on the card**, meaning it is not
  the parent's own letter (always [...]), and no other seat and no
  lettered bundle entry uses it". Taken letters: "the cold seats'
  letters as the run's inputs give them before the letter check (a
  given seed deriving the seat's key, `--word1`, `--seat-map`) and
  the lettered bundle entries' letters; the child then joins the
  run's seeds, so the letter check proper (above) confirms the hot
  seat's letter (*default*, E47)" (L9510-9516). Other cards' seat
  letters never make a letter not free; a warning instead
  (L9521-9530).
- **One floor per parent, across both lengths** (L9535-9564): "child
  12/i and child 24/i use up the same index i [...] The **floor** of
  parent L is the highest of: (i) the index that the **child entry**
  of each card given with `--sibling` or `--bundle-card` names for
  parent L, **at either length**, parent confirmed as below [...] and
  (ii) every index that `--retire-child <L>/<len>/<i>` [...] names
  [...] The **history floor** of L is the same highest index taken
  over **history inputs** only [...]; an unconfirmed card the owner
  does not claim raises the floor, which bounds the search, but never
  the history floor". `--retire-child` syntax: "a capital letter A …
  P and i one of 0 … 15 with no leading zero" (L9561-9563).
- **`--compromised <set-id>`** (L9565-9596): card must be given;
  needs `--hot-child`; counts as history input; retires its child;
  "**Disproof wins over `--compromised`**" (L9584-9592).
- **The history input is mandatory** (L9597-9723): "Every `create`
  or `upgrade` with `--hot-child <L>`, `--hot-on` included, refuses
  unless it has at least one **history input** for parent L": the
  newest hot card of L ("parent confirmed or the card the owner's
  own"), `--retire-child`, or `--first-hot-child <L>` ("a **one-time
  attestation** that seed L, with this passphrase, has never issued a
  hot child", refused beside any other history input). Missing
  history refusal text at L9690-9695; the disproved-card variant at
  L9696-9708.
- **`--retire-child` is the fallback** (L9724-9734).
- **The latest card carries the whole history** (L9735-9759): holds
  only "if every `create` and `upgrade` that issued a child of seed L
  was given, as its history input, the newest earlier card [...]"
  (L9741-9748).
- **Parent confirmation for (i)** (L9760-9800): "a child entry names
  its parent by letter only, and a co-signer's card may name a
  different seed of the same letter. `create` confirms that the given
  parent is that entry's parent, for a card with a hot seat, by the
  xpub at that seat [...] or by that seat's master fingerprint [...],
  each compared with the child it derives at that index. For any
  card, the child's own letter, which the entry carries (§3), can
  only disprove it." Unconfirmed: the own-card question "is set <id>
  your own card, with child <len>/<i> of this seed <L>? Answer yes
  only if this card's hot child was derived from the seed <L> you
  gave here, with this passphrase [...]" (L9773-9777).
- Floor skip print and the `--hot-on` hint (L9785-9808).
- **One device, one child** (L9809-9825): prints "load child
  <len>/<i> of seed <L> on a device that holds no other `mr` hot
  child [...]"; asks the device's name; device line in kit notes.
- Kit notes: "newest hot child of seed <L> known to this create"
  (L9831-9837); a `--hot-on` create writes "set <id> shares child
  <len>/<i> with set <id′>; it is not a history record [...]"
  (L9837-9842).
- **When the 16 indexes run out** (L9847-9862): never 16 or higher,
  "the child entry's index has 4 bits (§3)".
- Reservation print before the words (L9958-9971).
- **The child depends on the parent's passphrase** (L9976-10000): a
  no-seat parent's passphrase is asked twice; kit note "seed <L>,
  with its passphrase, has master fingerprint <fp>".
- **Questions on stdin** (L10002-10030): second passphrase, own-card
  questions, device name, in that order.
- **Cold seed** (L10031-10073): parent "is not itself a BIP-85 child
  `create` detects (§1a)"; may fill a cold seat or no seat; "The
  parent's letter must name **one** seed **on the card**"; heir-listed
  parent refused; co-signer-listed parent warned.
- Seating: "**When no seed of the parent's letter is given** [...] (d)
  fills nothing, and the hot seat is an ordinary lettered seat: (b)
  or (c) fills it from a given seed of its letter, such as the child's
  own ms1 plate in a kit that lists `hot`" (L8794-8800); a child found
  by (d) "is confirmed by the Fingerprints TLV" (L8810).
- Kits: a kit listing the parent holds the hot seat through it; a
  role may list `hot`, whose kit holds "the child's own ms1 plate,
  labelled 'hot child <len>/<i> of seed <parent>: also restorable
  from seed <parent> with its passphrase at that index [...]'"
  (L7745-7760).

### 1.4 §7 `create` / `upgrade` flags

Synopsis (L12099-12102):
`[--hot-child <letter>:<12|24> [--hot @j [--hot-on <set-id> …]]
[--retire-child <letter>/<12|24>/<i> …] [--first-hot-child <letter>]
[--compromised <set-id> …]] [--hot-cold-seed] [--heir-holds-hot-path]`

- **Hot seed** paragraph (L12596-12689): "`--hot-child
  <letter>:<12|24>` derives it from the seed with that letter, which
  must be given in `--seeds`"; "With `--hot-on` it takes the child
  that card's hot entry names, checked as §5c says (r22 M6)"; "It
  derives the child with the parent's passphrase and confirms a
  no-seat parent's passphrase by asking twice"; it "adds the bundle
  entry for the **cheap hot wallet** [...] `A/24/i:86:0`, and
  carrying the child's own letter"; "it prints that wallet's
  descriptor, the first receive address of account 0 at each of BIP
  86, 84, 49 and 44 (r26 M5) and X's master fingerprint, to check
  against the hot device, and puts that check in its closing
  checklist as a **required step**" (L12636-12655).
- "`--hot-child` alone makes only the cheap hot wallet; with `--hot
  @j` X also fills the template's **hot seat**" (L12657-12659).
- "`--hot` without `--hot-child`, and `--hot-on` without `--hot`, are
  the argument parser's usage errors (exit 2)" (L12666-12668). So
  `--hot-on` is impossible on a cheap-wallet-only card today.
- `--heir-holds-hot-path` (L12696-12700): "admits an heir role
  listing `hot` whose slot-0 spend-today test, with the hot seat
  counted as held, fires where the same test without `hot` passes
  [...] it overrides nothing else". Seed-free (template and roles
  only; *inferred* from §5c kits L7865-7890).
- Cold seats mint seed-free: "A seed never supplies a cold seat's
  key: `--keys` is mandatory with `--seeds` too [...] (only the hot
  seat's key is derived, from the hot child)" (L12120-12124). Letters
  from `--seat-map`, `--seeds` or `--word1` (L12364-12370); each seat
  whose letter no seed confirms prints "seat <i>: letter <L> typed,
  not checked against a seed [...] must run `mr verify` [...] before
  the first deposit" (L7701-7705); `--no-fingerprints` refuses such a
  seat unless `--accept-typed-letter @j` (L7718-7724). This is the
  seed-free model Q43 extends to the hot seat.
- `--bundle-account <seed>:<purpose>:<n>` takes a letter or `held`
  (L12573-12575); it has **no child form**: only `--hot-child` writes
  a child entry (L12576-12577). So no flag today lets a later card
  name an existing child.
- Lost device: §7a "Hot device lost or stolen" (L15424 on); the
  compromised lines quote `mr export ... --child 1=<L>/<len>/<i>`
  with "HOT_CHILD_WORDS the lost child's own words, re-derived from
  seed <L> by BIP 85 on a clean signer" (L9636-9646).

### 1.5 Which inputs need the parent seed today

- parent given, one seed of L (`hot_child_parent`). parent?: yes; public
  input that could replace it: none; sitting.
- parent not itself a child of another given seed. parent?: yes; public
  input that could replace it: none; sitting.
- parent letter names one seed on the card. parent?: no; public input
  that could replace it: seat fps, roles.
- parent role rules (heir refused, co-signer warned). parent?: no;
  public input that could replace it: roles.
- no-seat parent's passphrase typed twice. parent?: yes; public input
  that could replace it: sitting only.
- parent fp kit note (no-seat parent, passphrase). parent?: yes; public
  input that could replace it: parent fp from its signer (*inferred*).
- parent confirmation of each card's entry. parent?: yes; public input
  that could replace it: record vs the card's hot seat, for the same
  child only.
- floor (non-disproved cards + retire). parent?: yes, to disprove;
  public input that could replace it: all cards naming L (conservative).
- history floor. parent?: yes, to confirm; public input that could
  replace it: owner's own answer, `--compromised`.
- `--first-hot-child` contradiction. parent?: yes, to confirm; public
  input that could replace it: owner's answers.
- the search (letters of indexes above the floor). parent?: yes; public
  input that could replace it: none; record index stated.
- `--hot-on`: child = named card's. parent?: yes; public input that
  could replace it: record fp / key vs named card.
- hot seat key. parent?: yes (child); public input that could replace
  it: record key at the hot seat's path.
- hot seat fp in Fingerprints TLV. parent?: yes (child); public input
  that could replace it: record fp.
- seat-map hot letter, letter checks. parent?: yes (child); public input
  that could replace it: record letter (word 1).
- hot/cold forward, by fp. parent?: yes (child); public input that could
  replace it: record fp.
- hot/cold forward, by xpub at another card's path. parent?: yes; public
  input that could replace it: none online; sitting.
- reverse order (this card's seeds). parent?: records or seeds; public
  input that could replace it: unchanged.
- BIP-85 children on cold seats. parent?: `--seeds`; public input that
  could replace it: prints "cannot be detected".
- cheap wallet descriptor, 4 addresses, fp. parent?: yes (child); public
  input that could replace it: record accounts.
- child's words printed. parent?: yes; public input that could replace
  it: none (from the signer).
- `upgrade` hot seat vs md1 key/fp. parent?: yes (child); public input
  that could replace it: record key / fp.
- device name, kit notes, history lines. parent?: no; public input that
  could replace it: unchanged.

---

## 2. What the UI spec and plan say

### 2.1 UI §4.1, library table (UI L310, L314)

`hot_child`: "Sittings only. The closing sitting's parentage check
(§4.6.5); on the fallback, deriving the child (normally the signer's
BIP-85 menu, §4.6.4). Also the preconditions of mr's `--hot-on` form
[...]. The BIP-85 hot child under mr's history rules, with the checks
that need the parent: the sibling card's child entry is this seed's,
`--first-hot-child` disproof, the no-seat parent's passphrase typed
twice, the parent is not a detected child. Returns the words and the
public record (index, letter, fingerprint, BIP 86 account xpub, hot
seat key, four first addresses)".

`create` from public records: "Online. Mint from key records and the
hot child's public record, with no seed in the call. Everything but
the hot child already mints seed-free today, as prints;
`--hot-child` and `--hot-on` need an mr1 change (§14 item 7)".

### 2.2 UI §4.6.1 (L1393-1407)

> "**Its one seed is the shared hot child** (Brian, 2026-10-04: 22:32
> one hot seed; 22:34 'Child from sitting'; 22:57 'One shared
> child'): the BIP-85 child mr1 makes for the cheap spending wallet.
> mr shares a child between cards only through `--hot-on`, which
> needs a hot seat on both cards, so for cheap-wallet-only setups
> (the default) **only the first setup carries `--hot-child`**; later
> setups mint without one and the first card's bundle entry names the
> wallet (*default*; §14 item 7 asks the mr1 thread whether later
> cards should name it too) [A5-C1]. **A hot seat shares the child
> only when the card that carries it has a hot seat** [...] otherwise
> mr's search would mint a second child, which mr puts on a device of
> its own, and this app holds only one. Refugium refuses that case
> and says why [A6-I2]."

### 2.3 UI §4.6.4 the hot seed (L1866-1900)

- Parent picked "under mr's rules and texts: refused if an heir lists
  it or no role lists it; warned if it alone satisfies a cold
  single-key path or a co-signer lists it".
- "**Making it.** On the parent's signer, by its own BIP-85 menu
  [...] with the parent's passphrase active, 24 words".
- "**The hot-seed field** [...] names the index to use, as mr's
  search would take it: 'use index <i>', the first index in 0 to 15
  above mr's **floor**, which the app computes from every card in the
  bundle (confirmed or not) and every child the kit notes list as
  retired (`--retire-child`). For a first child, the setup is minted
  with mr's `--first-hot-child` attestation and its prints. When the
  typed child's letter is not free, the field says so and names the
  next index; it refuses any other index, and every index from 16
  on, with mr's text."
- "**Parentage is checked before the setup goes live** [B6-I4]. The
  online app carries the child's public record (index, letter,
  fingerprint, first BIP 86 address) in the plan. The closing sitting
  derives the child from the parent at the card's child entry with
  `hot_child`, which takes the parent's passphrase typed in the
  sitting whatever `verify` can take, and compares the two [...] A
  mismatch fails a run, so step 8 stays closed: 'The words in
  Refugium are not child <len>/<i> of seed <P>: type the child again
  (step 3), mint again, and engrave again the plates Refugium
  lists.'" The match also gives the check sheet its spending line.

### 2.4 UI §4.6.5 closing sitting (L1901-1945)

Runs include "the re-checks of child detection and of the hot seat;
and the hot child's parentage (§4.6.4)"; "a hot child's parent with
a passphrase is given as the hot child's own words, as mr says". The
check sheet holds "the spending line on the setup that carries the
hot child".

### 2.5 UI lost computer (L2086-2137)

"every hot child whose words were ever on it, or on any backup synced
with it, is the thief's (X)"; step (3): "given every compromised card
as `--compromised` and `--sibling`, `--retire-child` for every child
that was ever on this computer, and the newest card with a child of
X's parent. No `--hot-on` for a card whose child was on the lost
device [...] a cheap-wallet-only one carries no child (§4.6.1)".

### 2.6 UI §12 and §14 item 7

§12 (L2538-2541): "A later cheap-wallet-only setup makes no hot child
(§4.6.1); a later setup may have a hot seat only when an earlier card
with a hot seat carries the child".

§14 item 7 (L2620-2629): "Minting from public records. Every other
seat already mints seed-free [...] `--hot-child`, and `--hot-on` with
it (mr1 L8006-8008), need the parent seed today. The online app needs
`create` to take the child's public record instead, with the closing
sitting confirming parentage. A child read from a signer's BIP-85
menu means the user may try several indexes, and sibling cards' child
entries are confirmed only in the closing sitting [A3-M8, A4-I2].
Also: `--hot-on` needs `--hot` on this card (mr1 L10994-10996) and a
hot seat on the named card (mr1 L8061-8067) [A6-N1], so a shared
cheap-wallet-only child is carried by the first card only; should
later cards name it in their bundle list? [A5-C1]"

**Stale line references.** At master 08e77e9 the UI's mr1 lines no
longer point at these rules (L8006 is kit text, L10994 a guardrail
print, L8061 a label gloss). Current lines: parent needed L12596-12600
and L9497-9500; `--hot-on` needs `--hot` L12666-12668; a hot seat on
the named card L9406-9412 and L9486-9490.

### 2.7 Plan

- M0d (plan L1031-1061): "The online build keeps exactly one seed
  call, `hot_public_record(words, index, hot_seat_path, network) ->
  HotRecord` (one seed, no passphrase, no seed set, no ms1: the hot
  child's letter, fingerprint, BIP 86 account xpub, hot seat key and
  first addresses at the stated index; a child's words do not encode
  its index, so the index is an input, and A9 checks it against
  `hot_floor`). Beside it, a seed-free `hot_floor(cards, retired,
  parent_letter)` gives the index the hot-seed field names [...] it
  cannot disprove a card, so it can sit above mr's floor), refusing
  16 or more with mr's text." Done-when: "`hot_public_record` equals
  the gated path's record on the M15 hot child [...] `hot_floor`
  tests on the M15 bundle with a retired child."
- M0e (plan L1063-1067): "Waits on the mr1 spec change [...] Depends:
  spec PR, M0b, M0d. Done when: a mint from the public record is
  byte-identical to the parent-seed mint on the M15 vectors, and
  M0d's closing-sitting parentage check refuses a wrong child."
- A9 (plan L1951-1953): "the index from M0d's `hot_floor`, any other
  stated index refused before `hot_public_record` is called; the hot
  seed read only through `hot_public_record`".
- Cut line (plan L153-154) and risk 8 (plan L2953-2954): "The mr1
  hot-child spec change slips (M0e), and with it the default
  journey's spending wallet. §9 item 6 sets the fallback."
- §9 item 6 (plan L3036-3037): "If the mr1 hot-child spec change
  slips: v1 ships with the hot child minted in a sitting from the
  parent seed (as mr does today), or v1 waits (*default*: wait)."
- FOLLOWUPS (refugium-wallet L32-41): "an mr1 spec change so that
  `create` (`--hot-child`, `--hot-on`) can mint from the hot child's
  public record without the parent seed, with the closing sitting
  confirming parentage [...] Status: open".

---

## 3. What the build does today

No `hot_public_record`, `HotRecord` or `hot_floor` exists in
`/home/claude/mr-build/crates` (grep: none found).

### 3.1 Library (`crates/mr-codec/src`)

- `bip85.rs`: `HOT_RESERVED = 16` (L39), `bip39_path` (L43),
  `bip39_entropy(master: &Xpriv, …)` (L82), `first_free_from_16`
  (L101). `seeds.rs`: `Seed::bip85_child(length, index)` (L825),
  `child_of()` (L841), `xpub_at` (L759), `master_fingerprint` (L753),
  `word1_letter(j, word)` (L1593, seed-free).
- `hot.rs`: `hot_seat_test` (L82, seed-free);
  `check_bundle_child_hot_seats` (L147); `hot_flag_check` (L185);
  `HotHistory` (L211: `other_card_letters`, `cards`, `md1_cards`,
  `retire`, `first_hot_child`, `compromised`, `hot_on`);
  `hot_child_search` (L251) and `hot_child_choice` (L275), both need
  the parent `Seed`; `hot_entry(parent_letter, child: &Seed)` (L292)
  reads length and index from `child.child_of()`, so a record path
  needs a variant taking (length, index, child letter);
  `with_hot_letter` (L316, seed-free); `conventional_children` (L344);
  `hot_child_parent(set, letter, length)` (L357, needs seeds);
  `hot_parent_letter_check` (L391, seed-free); `child_on_cold_seat`
  (L579, prints "cannot be detected" without seeds).
- `history.rs`: `ChildRef` (L37, with `parse` for `--retire-child`);
  `ChildEntry` (L93); `HistoryCard` (L115: seat letters,
  fingerprints, identified xpubs, candidates, paths, child entry,
  hot-seat rule, `owner_own`, device; `from_card` L224);
  `confirm(parent: &Seed, card)` (L351) derives the child, then
  letter, then hot-seat xpub, then fingerprint; `floors(parent:
  &Seed, history)` (L477); `search_above(parent: &Seed, …)` (L535);
  `check_history_flags` (L570, seed-free); `HotRequest { parent:
  &Seed, length, taken, hot_seat }` (L625); `HotChildPlan { child,
  seed: Seed, … }` (L648); `plan_hot_child` (L749); `hot_on_plan`
  (L842, calls `confirm` and `parent.bip85_child`);
  `cross_card_guard_given(seats, seeds, given, hot_seat, hot:
  Option<(&Seed, &ChildRef)>, history)` (L1243), whose forward order
  uses `seat_holds` (L984: fingerprint, else `x.xpub_at(path)`),
  `filled_forward` (L1007) and `md1_forward` (L1140), all taking the
  child as a `Seed`; `creator_notes` (L1442).
- `kits.rs`: `KitHot` (L496: seat, parent, length, index,
  child_letter, `parent_fingerprint`, `parent_passphrase`);
  `Ms1Plate::HotChild` (L853) names the child's plate.
- `export.rs`: `account(seed, purpose, n, network)` (L869) gives the
  cheap wallet's descriptors and first addresses.

### 3.2 CLI (`crates/mr-cli/src`)

- `create/hotrun.rs` (749 lines): `parse_hot_child` (L31); `history`
  (L70) builds `HotHistory` from the flags and given cards;
  `ColdLetters::letters` (L236) gives the taken letters;
  `plan(inp, hist, t)` (L310) does, in order: `hot_child_parent`,
  `hot_parent_letter_check`, `check_hot_parent_roles`, the hot-seat
  test, the no-seat parent's second passphrase (L360-L366), the
  own-card question per unconfirmed card (L369-L405, text "derived
  from the seed <L> you gave here"), the taken letters, then
  `plan_hot_child`, then the device name (L475-L497). `HotRun`
  (L270) methods: `kit_hot`, `reservation`, `beside_words`, `words`,
  `cheap_wallet` (L659: four purposes' first addresses and the
  child's fingerprint), `sibling_letter_warnings` (L700: fp route,
  else `x.xpub_at(paths[j])`).
- `create.rs`: L1819-1846 run the plan; L1849-1853 push the hot entry
  and add the child to the seed set ("the child then joins the run's
  seeds"); L1856-1895 derive the hot seat's key `h.child().xpub_at
  (&path, network)` at the convention path (or the md1's path in
  `upgrade`), compare a given `--keys` for it, and set the seat's
  fingerprint to the child's; L2157-2200 run `same_seed_guard`,
  `child_on_cold_seat` and `cross_card_guard_given`; L2375-2378 set
  `kc.hot` and the history notes; L2394-2400 build the words and the
  cheap wallet report.
- `create/uprun.rs`: `hot_seat_check` (L437) compares the child's key
  and fingerprint with the md1's keyed xpub and declared fingerprint.

### 3.3 What a public-record struct needs (*inferred* from 3.1-3.2)

Every place the child `Seed` is read, and what replaces it:

1. parent letter, length, index (`ChildRef`): entry and history;
2. child letter: seat map, letter checks, entry, search's
   "free letter" test;
3. child master fingerprint: hot seat's TLV entry, `seat_holds`'s fp
   route, `hot_on` confirmation, reverse-order fp route,
   `sibling_letter_warnings`, cheap-wallet print, `upgrade`'s md1 fp;
4. the key at **this card's** hot seat path (an `[fp/path]xpub`
   record, path checked against the convention or md1 path);
5. account xpubs for the cheap wallet: BIP 86 (descriptor and first
   address) and, for the required step's four addresses, BIP 84, 49
   and 44 (or the three addresses as given; see §4(a));
6. `parent_passphrase: bool` and optional parent fingerprint, for
   `KitHot` and the kit-note texts (L7756-7759, L9993-9996);
7. optionally the key at a `--hot-on` card's hot seat path, for a
   named card without fingerprints (§4(b)).

Not replaceable online: `confirm`'s derivation, `search_above`'s
letters of untried indexes, `seat_holds`'s and `filled_forward`'s
xpub routes, `md1_forward`'s xpub route, `hot_child_parent`'s
is-a-child test, `child_on_cold_seat`, the second passphrase.

---

## 4. Design questions the fold must answer

Each with the binding constraints and a candidate *default*. All
candidates below are this report's proposals (*inferred*), not
spec text.

### (a) Input format and its online checks

Binding: the record lists "parent letter, length and index, the
child's letter, its key at the hot seat's path and its BIP 86
account" (L16448-16450); keys only at the path convention, "a record
whose xpub is not at the path it names is refused first, in every
verb" (L12112-12114); letters from word 1 already have a seed-free
form (`--word1`, L7618-7634); indexes 0 … 15 only (L9853-9858);
child letter is never the parent's (L5182-5185); a 12-word child
needs no `--accept-12-word` because "`create` derived it, so its word
1 is random" (L7530-7531); the required cheap-wallet step names four
addresses (L12640-12652); the plan's `hot_public_record(words, index,
hot_seat_path, network)` makes the record from the words.

Candidate default:
- Keep `--hot-child <L>:<12|24>` and add one value flag, e.g.
  `--hot-record <L>/<len>/<i> WORD1 <hot-seat record> <86 record>
  [<84 record> <49 record> <44 record>]`, mutually exclusive with a
  seed of letter L in `--seeds` (one source of the child per run).
  `<L>/<len>` must equal `--hot-child`'s; `<i>` takes
  `--retire-child`'s syntax (0 … 15, no leading zero).
- The letter from word 1 (as `--word1`, English list, nearest-word
  refusal), not a bare letter, so the 11 bits are on the online
  computer anyway (the words are there) and the typo class matches
  `--word1`'s.
- Checks online: letter ≠ L; letter free on this card (seats, lettered
  entries) with the search's refusal text naming the next index;
  every record's fingerprint equal and not `00000000`; the hot-seat
  record at this card's hot seat path (convention path, or the md1's
  in `upgrade`), the account records at `m/<p>'/coin'/0'` for
  `--network`; index above the floor (see (c)). Without `--hot` the
  hot-seat record is refused (nothing to put it on).
- Four account records, not one, so `create` still derives the four
  first addresses it must print (L12636-12639); the alternative
  (only BIP 86, the closing sitting supplying the other three) weakens
  a required step and is not recommended.
- What it cannot check: that the records are one seed's (letter vs
  keys), that it is L's child, that `i` is the first free index.
  `create` prints, like the typed-letter line (L7701-7705), "hot
  child <len>/<i> of seed <L> taken from its public record, not
  checked against seed <L>: run the closing sitting's parentage check
  before the first deposit", and puts it in the closing checklist as
  a required step.

### (b) `--hot-on` with a public record

Binding: `--hot-on` takes "the child that card's hot entry names"
(L9419-9422); r22 M6 confirms by deriving the child at the named
card's hot seat (L9470-9478); the named card must hold the child at
the **history floor** (L9429-9452); `--hot-on` needs `--hot`
(L12666-12668); the named card needs a hot seat (L9486-9490).

Candidate default:
- The record must name the same `L/len/i` and child letter as the
  named card's hot entry (else the existing mismatch refusal).
- Online, "the record is that card's child" is decided by the named
  card's Fingerprints TLV at its hot seat equal to the record's
  fingerprint, or, without fingerprints, by an extra record at that
  card's hot seat path (or its Pubkeys TLV / `--sibling-keys` key
  compared with that record); with neither, today's "cannot confirm
  the hot child of set <id>" refusal. This replaces only the half of
  r22 M6 that compares the child with the card; "the card's child is
  seed L's" moves to the closing sitting, as it does for the first
  card.
- The history-floor rule stays, computed as in (c), so a `--hot-on`
  card is admitted online only when it is a history input there
  (owner's own, or confirmed against the record by the step above:
  *inferred* that a record match may count as confirmation for the
  card naming the same child, since L9760-9766 confirms by the same
  comparison with a derived child).

### (c) Floor, history and sibling checks without the parent

Binding: one floor per parent across lengths (L9535-9551); history
input mandatory (L9597-9603); unconfirmed cards raise the floor only
and need the own-card answer to count (L9773-9795); `--first-hot-child`
refused beside any history input (L9659-9664); disproof wins
(L9584-9592); the sibling check reads sibling cards' child entries
(Q43, L16454-16456).

What is decidable online (*inferred* from the build, §3):
- every card's child entry (letter, length, index, child letter):
  decoded, seed-free;
- `--retire-child`, `--compromised` membership, `--first-hot-child`
  syntax and its letter rule, the `--hot-on` id resolution;
- the floor's upper bound: treat every card naming L as not disproved
  (no card can be disproved without the parent), so the online floor
  is ≥ the true floor: safe, it can only skip more indexes (the UI's
  `hot_floor` already says so, plan L1043-1045);
- the history floor: only owner's-own answers and `--compromised`
  cards (plus `--retire-child`) count; the question text must drop
  "the seed <L> you gave here" (the build's L385 text) for a
  record run;
- the hot/cold guardrail's fingerprint routes, forward and reverse;
  the letter-only prints.

Only in the closing sitting:
- parent confirmation and disproof of every card naming L;
- the xpub and candidate-key routes of the forward guardrail and of
  `md1_forward` (the child's key at another card's seat path);
- the parent is not a detected child of another seed; BIP-85
  children on cold seats; the no-seat parent's passphrase twice.

Candidate default for what the closing sitting recomputes and
refuses (a new `verify` form with the parent, e.g. `mr verify
MR1_CARD --hot-history …` taking the same history inputs and the
owner's answers as the mint, *inferred* naming):
1. derive child `L/len/i` from the parent with its passphrase; refuse
   unless its letter equals the entry's child letter and the hot
   seat's letter, its fingerprint equals the TLV's hot-seat entry,
   its key at the hot seat path equals the card's (via the mk1 plate
   or record), and its four accounts equal the record's (the check
   sheet's spending line; needed for a cheap-wallet-only card, whose
   card carries only the 4-bit letter);
2. rerun `plan_hot_child` with the parent over the same inputs;
   refuse when the parent-run refuses (missing history after
   disproofs, `--first-hot-child` contradicted by a now-confirmed
   card, `--hot-on` not at the history floor) or when `i` is at or
   below the parent-run's floor; when the parent-run's search takes a
   lower index than `i` (a disproved card had raised the online
   floor), pass with a print, since passed-over indexes are used up
   anyway (L9755-9759);
3. run the derivation routes of the hot/cold guardrail and
   `child_on_cold_seat`, refusing as `create` would.

### (d) "Tried at several indexes"

Meaning (from UI §4.6.4 and plan M0d): the signer's BIP-85 menu takes
an index typed by the user; the words do not encode it
(plan L1040-1041); the app names "use index <i>" and, when the typed
child's letter is not free, "names the next index". So a mint may see
the words of several children, i, i+1, …, typed into the online
computer, and only the last is recorded; and a mistyped index on the
signer gives a child the record mislabels.

Binding: the floor bounds every later search (L9545-9555); "an index
passed over only because its letter was taken [...] is used up too"
(L9755-9757); on loss, every child "ever on" the device must be
retired (UI L2089-2090; §7a step (3) as quoted at L9741-9752).

Candidate default:
- The record's `i` is the highest index tried; lower tried ones are
  at or below the new card's index, so the new card's floor covers
  them for later searches. A child tried at an index **above** the
  recorded one (a slip) is not covered: `create` cannot see it, so
  the app must record every tried index on the device line (the kit
  note "device <name>: child …"), and §7a's `--retire-child` list
  then retires it. Candidate: the record flag is repeatable for
  tried-and-rejected children (index and word-1 letter only), which
  `create` checks (each letter not free, each index below `i`) and
  prints onto the device line; or the app writes them, and the spec
  says so.
- A mislabelled index (child of index j recorded as i) is caught
  only by the closing sitting's derivation (4(c) step 1); before it,
  step 8 of the app stays closed (UI L1890-1896).
- "First free index" is not checkable online; `create` checks only
  that `i` is above the floor and its letter free, and the sitting
  rechecks (4(c) step 2). The M0e byte-identity target holds only
  where the online and parent floors agree (*inferred*).

### (e) Do later cards name a shared hot child?

Binding: at most one child entry per card (L5187-5189); an entry
without the child flag covers no child (L5142-5144), so a lettered
`A:86:0` cannot name it; the list is fixed for the set's life
(L5219-5221); `--bundle-account` has no child form (L12573-12577);
`--hot-on` needs `--hot` and a hot seat on the named card
(L12666-12668, L9486-9490); a given card "whose child entry names
**the same child** [...] is at the floor too, and refuses nothing
here (r28 N-5)" (L9463-9466); the "newest hot child" kit line is
written only by a search, a shared child writes "it is not a history
record" (L9831-9842); export derives each named child at all four
purposes (L5136-5141).

Options:
- **A (UI default today):** later cheap-wallet-only cards carry no
  child entry and name the first card by a kind-0 entry. No format
  or flag change. Costs: a later card's kit alone does not show the
  wallet; a move of the first setup (new set replacing it) either
  re-mints a new child (`--hot-child` searches) or drops the wallet
  from the new card, and the old card must then be kept while the
  wallet is in use (§7a "Moving to a new set" step (4): "keep until
  `mr export` on it finds nothing", L15440-15443, *inferred* to
  apply).
- **B:** let later cards carry the same child entry through a sharing
  form without a hot seat (relax "`--hot-on` without `--hot`" for a
  record run, or a new flag), checked as in (b) but by letter only
  when neither card has a hot seat (no fingerprint of a
  cheap-wallet-only child is on any card), the parentage left to the
  sitting. Each card then names the wallet, counts as history at the
  same index, and the compromised lines' cheap-wallet-only form
  (L9620-9625) applies per card.

Candidate default: **B**, because the one-child app needs a move of
the first setup to keep the child, which A cannot do without a new
child, and because a card that names the wallet is what §7a's
compromise lines and `export` read. The cost is one new sharing rule
and 23 bits per later card (L5223). If the fold prefers A, the spec
should at least say that a later card must name the first card by a
kind-0 entry, and that the first card is kept while the wallet is in
use.

### (f) Funds risks and where each is caught

- record is not seed L's child (other seed, wrong or missing passphrase
  on the signer, wrong index). effect: hot seat key and TLV fp are the
  record's; seating (d) from the parent derives another child and leaves
  the hot seat empty (L8810-8820); the cheap wallet is unrestorable from
  the parent, which has no other heir path (L9243-9245); caught: closing
  sitting only (4(c) step 1); app keeps step 8 closed (UI L1890-1896).
- records internally inconsistent (letter, fp, keys of different seeds).
  effect: seat map letter or TLV wrong; heir seating by letter fails;
  caught: sitting (derivation); online only the equal-fp check.
- cheap-wallet-only child mislabelled. effect: card holds only the 4-bit
  letter: 1 in 16 passes a letter check; caught: sitting must compare
  the accounts with the record or check sheet, not the card alone.
- reuse of a retired or stolen child. effect: the thief's key on a new
  set; caught: online: index above the floor of all cards naming L,
  `--retire-child` and `--compromised` (no parent needed, conservative);
  sitting reruns with the parent.
- child tried above the recorded index. effect: exposed child left below
  no floor; caught: only if recorded on the device line (4(d)).
- child letter clash on this card or the parent's letter. effect: seat
  map refusal; caught: online, seed-free (`with_hot_letter`,
  L5182-5185).
- child letter on another card's seat with another seed. effect: heir
  holds two seeds of one letter; caught: online warning when a fp or key
  decides (L9524-9530); letter-only print otherwise.
- child fills a cold seat of a given card (by xpub only). effect: hot
  device loss compromises that set; caught: fp route online; xpub route
  only in the sitting.
- parent is itself a BIP-85 child, or heir-listed. effect: root in a hot
  or heir kit; caught: role rules online; is-a-child only in the
  sitting.
- owner answers "own card" wrongly online. effect: history floor too
  high or low; caught: sitting reruns confirmation with the parent and
  refuses on a changed outcome (4(c) step 2).
- `--hot-on` to a card whose child is not this record. effect: two
  devices think they share a child; caught: online by fp or key (4(b)).
- upgrade: record key differs from the md1's hot seat key. effect: wrong
  wallet; caught: online, `hot_seat_check` on record key and fp.

---

## 5. Notes for the fold

- The record replaces only the child; every parent-only check moves
  to the closing sitting, so the sitting's check becomes a
  spec-defined verb or mode with fixed texts (*inferred*: today it is
  the app's `hot_child` call, UI L310, not an `mr` verb).
- The online own-card question and its prints need record-run texts.
- The UI's stale mr1 line references (2.6) should be refreshed when
  §14 item 7 is answered.
