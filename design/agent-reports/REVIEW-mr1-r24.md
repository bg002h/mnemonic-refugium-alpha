# REVIEW mr1 r24: r23 fold + Q22 closure

Reviewer: adversarial single-agent review (Claude), 2026-09-28.
Scope: `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` (84473eb, "Fold r23
findings and close Q22") read in context of the full spec, against
`REVIEW-mr1-r23.md`. Owner rulings in §9 (incl. Q22: slot 0 is the creator's
wallet and the far-lock/lock-up reference) are fixed.
`DRAFT_refugium_rotation.md` is out of scope.

(Findings were appended as the review proceeded.)

External facts verified (Bitcoin Core source fetched 2026-09-28, tag
v29.0 and master):
- `importdescriptors` (v29.0 `src/wallet/rpc/backup.cpp`,
  `ProcessDescriptorImport`): explicit `range` is inclusive (`range_end =
  range.second + 1`); without it "Range not given, using default keypool
  range" and `[0, m_keypool_size)`; `next_index = range_start`;
  "Ranged descriptors should not have a label"; on a wallet with private
  keys enabled and no keys given, "Cannot import descriptor without
  private keys to a wallet with private keys enabled". The rescan is
  `RescanFromTime(lowest_timestamp, …)` (timestamp clamped to ≥ 1); if
  it stops early the per-entry error is "Rescan failed for descriptor
  with timestamp … This error could be caused by pruning or data
  corruption …" when `havePruned()`. There is no up-front pruned refusal
  for `importdescriptors` (unlike legacy `importaddress`, "Rescan is
  disabled when blocks are pruned"). The RPC help notes that the rescan
  is "significantly faster if block filters are available
  (`-blockfilterindex=1`)". All the spec's quoted Core behaviour is
  correct.
- Lookahead (v29.0 `scriptpubkeyman.cpp`): `DescriptorScriptPubKeyMan::
  MarkUnusedAddresses` advances `next_index` past a used index and calls
  `TopUp()`; `TopUpWithDB` sets `range_end = max(next_index + keypool,
  range_end)` with **no check of `active`**. `CWallet::
  AddToWalletIfInvolvingMe` calls it for every SPKM in `m_cached_spks`
  for the output script, inactive ones included. So the spec's "Core
  extends every imported ranged descriptor, active or not, to `-keypool`
  past each used index" is **correct**, and `-keypool` does matter for
  inactive descriptors (`m_keypool_size` is the wallet's).
- **But the rescan is one forward pass** (`CWallet::
  ScanForWalletTransactions`): blocks are visited once, in height order;
  a TopUp extends the range only for **later** blocks (the fast
  block-filter variant calls `UpdateIfNeeded()` per block, so it too only
  looks forward). An output at index I is found only if, when its block
  is scanned, some index ≥ I − 1000 has already been seen. See M3.
- `scantxoutset` (`src/rpc/util.cpp` / `blockchain.cpp`): default range
  `{0, 1000}` inclusive (1001 indexes), numeric `range: N` = `[0, N]`,
  array `[a, b]` accepted with `a > 0`, `end < begin + 1000000`,
  `end ≤ 2³¹ − 1`. The probe ranges `[k·1000 + 900, k·1000 + 999]` are
  valid. Result carries `success`, `unspents`, `total_amount`; an
  aborted scan returns `success: false`; a concurrent start errors
  ("Scan already in progress"). The spec's quick-mode text is correct.
- `createwallet "<name>" true true` = `disable_private_keys`, `blank`;
  `descriptors` defaults to true only from Core v23 (legacy wallets are
  gone in v30). See N-items.

## 1. r23 findings: status

| r23 | Status | Residue |
|---|---|---|
| I1 (stranger child displaces a seat) | **Fixed** for the stated scenario: (d) without a TLV fills only when no other given seed has the letter, else candidate seatings; `--child` pins. | Stranger-seed vector's seating count is wrong (M2 below); composition with the older "two candidate children" rule unspecified (M7). |
| I2 (quick-scan extension has no actor) | **Fixed**: probe calls, explicit `range` everywhere, heir-file rule. Mechanically sound against Core. | — |
| M1 (`--history` via Core) | **Fixed**: one import, explicit `[0, 999]`, watch-only wallet, unpruned node, keypool. | Single forward pass misses out-of-order confirmations (M3); `--exhaustive` via Core is not "several" rescans (M4). |
| M2 (`--next` target) | **Fixed**: `<k>[:<target>]`, digest prefix, entries, heir-file edit rule. | Grammar nits (N3). |
| M3 (children "covered") | **Fixed** in §1a, §3, §7, Q25. | Pre-existing BIP-85 wallets at 0 … 15 lose coverage, and the fold edited a closed ruling's text (M5). |
| M4 (child ≥ 16 letter) | **Fixed** (first free index, given in `--seeds`). | Circular "no lettered entry uses it"; 12-word refusal (N4). |
| M5 (shared parent letter) | **Partly fixed**: keyed on *given* seeds only. | M1 below. |
| M6 (spend-today other rows) | **Fixed** (note, not refusal); the "necessarily open" argument checks out against §6. | Kit note computed at one tip for unmarked rows (N5). |
| M7 (`--child` checks) | **Partly fixed**. | The fingerprint check passes for the heir's own seed; a letter no seat uses is not refused (M6 below). |
| M8 (seatless parent in no kit) | **Fixed** (refused, no override; vector). | "the creator's role lists it" still reads as fact while a co-signer-only listing passes (N6). |
| N1–N6 | **Fixed**. | — |

## 2. Findings

### Critical

None.

### Important

None.

### Minor

#### M1. The shared-parent-letter refusal counts only *given* seeds, so `upgrade` can issue a hot child whose parent letter is shared on the card, and the kit rule then drops the hot seat's mk1 plate from the other seed's kit

**Where.** §5c "Cold seed" (r23 M5): "`upgrade`, which admits two seeds
of one letter, refuses `--hot-child <L>` when **two given seeds** have
letter L … so every parent rule below, keyed on the letter, is keyed on
one seed"; §7 `create` "`upgrade` refuses a parent letter that two
given seeds share". Compare the kit rule (§5c "Kits by role"): "The hot
seat … counts as held by **every kit that lists its parent's letter**:
… that kit takes none [no mk1 plate for the hot seat]", and the r21 I2
vector, where C2 belongs to co-signer Bob and is listed as `C#<C2>`
without being given to `upgrade` (Bob's seat is supplied by his record
or plate).

**Defect.** On a shared-letter `upgrade` card the second seed of letter
L is usually **not** in `--seeds` (it is a co-signer's; its seat comes
from a record, and the TLV carries its fingerprint). So the refusal does
not fire, while the card still has two seeds of letter L, and the bundle
entry `L/<len>/<i>:86:0` still cannot say which is the parent. The
refusal's own message ("choose a parent whose letter no other seed has")
states the intended scope, the card, but the condition tests the inputs.
The M5 claim "every parent rule below … is keyed on one seed" is then
false, and the kit rule above it is not "below" and is keyed on the
letter.

**Scenario.** The r21 I2 BIP 48 2-of-3 (A, C1, C2; C1 and C2 share C),
upgraded with `--seeds A,C1 --keys @2=<C2 record> --hot-child C:24
--role alice=creator:A,C#<C1> --role bob=cosigner:C#<C2>` (cheap wallet
only; a sortedmulti template has no single-key leaf for `--hot`). One
given seed has letter C, so nothing refuses, and the entry reads
`C/24/i:86:0`. `export` from Bob's kit derives child 24/i of C2 for that
entry and prints its BIP 86 account as "the set's cheap hot wallet"; if
Bob himself uses BIP-85 child 24/i of C2 for a phone wallet, that is
Bob's wallet shown as the set's, and the real one is invisible to him
(as it should be) but mislabelled. Were Bob an heir, the "parent an heir
lists" refusal fires or not depending on whether a port compares letters
or seeds. On a template that does have a single-key leaf for the hot
seat (`upgrade --hot`), the kit rule "counts as held by every kit that
lists its parent's letter" read literally gives Bob's kit **no mk1 plate
for the hot seat**, so Bob's kit derives no member at all (an address
needs every xpub, §1a): (d) derives C2's child, which fails the TLV
fingerprint, and the hot seat is reported missing.

**Fix.** Key the refusal on the **card**: `upgrade` refuses `--hot-child
<L>` whenever two seats of the card have letter L with different
fingerprints (TLV, records or plates), or any role lists `L#…`, whether
or not both seeds are given. State the kit rule as "every kit that lists
the parent **seed**" (by `letter#fingerprint` where the letter is
shared). Add a vector: the r21 I2 card with `--hot-child C:24` and only
C1 given, refused.

**Grade.** Minor, not Important: `create` never admits a shared letter, so
only `upgrade` reaches this, and `upgrade --hot` needs the funded
wallet's existing key at the hot seat to be the derived child, which is
rare; with `--hot-child` alone (cheap wallet only) the harm is the
mislabelled wallet in the other seed's checklist and a letter-keyed heir
refusal that fires or not by port. With `--hot` it becomes a kit that
derives nothing.

#### M2. The stranger-seed vector's seating counts are wrong: A′ also disagrees with the A plate, which r22 M2 makes a second candidate factor

**Where.** §5c "Stranger-seed vector (r23 I1)": `export --card <other>
--seeds H,<child>,A′ --keys <A plate>` "scans as two labelled seatings
under K!"; with `--child 2=A/24/i` "`export` emits one seating";
"`member`, `address` and `verify` … succeed when run without A′".
Compare §5c "Nothing on the card checks a seed" (r22 M2): "A seed and a
plate that disagree on one seat … by precedence (a) the plate fills the
seat; `export` also scans the seed's seating as a labelled candidate
seating, counted under the same K! bound", and §7 `export`'s product,
which multiplies "the seed's seating beside the plate's on each seat
where a seed and a plate disagree".

**Defect.** A′ has letter A, seat A's letter, and is not the A plate's
key, so seat A has a seed/plate disagreement: two seatings (plate, A′)
on seat A, times two (H, A′'s child) on seat H. The vector's expected
count is **4**, not 2; with `--child`, **2**, not 1. The r23 scenario
itself listed "plate/seed disagreement on seat A" among the warnings.
Separately, on this `--no-fingerprints` card, `address` and `member`
(without `--for-spend`) refuse every unconfirmed seed-supplied seat
unless given `--accept-unconfirmed-seeds` or records (§5c), so "succeed"
holds only for `verify` and `member --for-spend` unless the vector adds
records or that flag.

**Scenario.** Two ports implement §5c and §7 faithfully and emit 4 and 2
seatings; the vector as written fails both, or a port that suppresses
the r22 M2 candidate to match the vector drops the rule that finds a
seed/plate mix-up.

**Fix.** State the counts as 4 and 2, name the expected warnings (seat A
seed/plate disagreement; with `--child`, "seed 3 has letter A but its
child 24/i is not seed 2 …"), and add `--accept-unconfirmed-seeds` or the
device records to the `member`/`address` part. Also add the main card
argument: `export <mr1> --card <other> …` (the synopsis needs it).

#### M3. The Core rescan is one forward pass: its lookahead is not "1000 past each used index" in index order, and a single rescan misses outputs that confirmed out of order

**Where.** §7 `export` `--history`, Core rescan: "It needs **no
`--next`**: during the rescan Core extends every imported ranged
descriptor … to `-keypool` indexes past each used index it sees, a gap
of 1000"; §7 `address` warning: "on a Core rescan, no 1000 indexes
before it are unused"; §3 frozen list ("Core's own lookahead … is
Core's").

**Defect.** Verified in v29.0 `CWallet::ScanForWalletTransactions`: the
rescan visits each block once in height order; `MarkUnusedAddresses` →
`TopUp` extends `range_end` only for blocks **after** the one being
scanned (the block-filter variant's `UpdateIfNeeded()` also only looks
forward). An output at index I is found only if, when **its** block is
scanned, an index ≥ I − 1000 has already been seen on chain. The final
history can have no gap of 1000 while the output is still missed, even
if unspent. The `address` warning therefore prints a guarantee Core does
not give.

**Scenario.** The cheap hot wallet (or member (0, 0) of an upgraded set)
hands out indexes 0 … 1,600 over months; a payer holding the address at
index 1,500 pays in block X, before any of 400 … 1,499 has confirmed
(invoices paid late, pre-shared addresses, a withdrawal whitelist).
Later payments fill 400 … 1,499. The rescan reaches block X while
`range_end` is still ≤ 1,400 and skips it; later hits extend the range
past 1,500, but block X is behind. `listunspent` omits the 1,500 output.
The heir was told `--history` needs no `--next`.

**Fix.** After the import, tell the user to compare each descriptor's
`range` in `listdescriptors` with [0, 999] and, while any grew, run
`rescanblockchain <start height>` again (each pass re-sees earlier
blocks with the wider ranges), stopping when no range grows. Reword the
`address` warning to "…on a Core rescan, while some index within 1000
before it had confirmed earlier: hand out indexes in order and expect
payments in order". Suggest `-blockfilterindex=1`, which Core's own help
says makes the rescan much faster, so repeated passes are cheap.

#### M4. `--history --exhaustive` through Core is not "several" rescans: it is about 1,200 multi-hour rescans into one ever-growing wallet

**Where.** §7 `--history` Core output: "it fits one call for the
default scan …, while `--exhaustive` needs several, each a full
rescan". §7 `--exhaustive`: 1,215,360 descriptors for the example set.

**Defect.** At `"range": [0, 999]`, 1,215,360 descriptors are 1.2 billion
scripts. Core's descriptor wallet holds every imported script in
`m_map_script_pub_keys`/`m_cached_spks` and writes a derived-key cache
entry per index and key to its database, so one wallet cannot hold them;
batching at the §7 1,000,000-script size gives ~1,216 imports, each a
full-chain rescan of hours, and every later import rescans with every
descriptor already in the wallet. "Several" misstates it by three orders
of magnitude.

**Scenario.** An heir who found nothing in the default scan follows the
"names the exhaustive range" advice with `--history` and starts the
first of ~1,200 imports into one watch-only wallet; weeks later the
wallet is tens of GB and the rescans are slower each time.

**Fix.** Print the count of imports and an estimate of total time for
`--history` Core output, as `export` does for scan objects; advise a
fresh watch-only wallet per batch; or restrict the Core rescan output to
the default range and a small `--epochs a..b`, and point `--exhaustive`
users to the quick scan (which is a UTXO pass, not a rescan).

#### M5. Dropping child coverage strands pre-existing BIP-85 wallets at indexes 0 … 15, and the fold rewrote the text of closed §9 Q25 without an owner ruling

**Where.** §1a: "**No wallet but the hot child lives at a reserved
index**"; §3: an entry without the child flag "covers its seed only …
never that seed's BIP-85 children … so no other wallet may live there";
`create`'s print beside every kind-2 entry. §9 Q25 (closed, owner
2026-09-28) now reads "a kind-2 entry without it covers its seed only,
no longer its conventional children (r23 M3, which retires r9 I6 and r10
M1's coverage)"; before this fold the same closed item read "covers its
seed's conventional children (r9 I6, r10 M1, §3)".

**Defect.** The reservation is advice for *new* children, but many
owners already have a BIP-85 wallet at index 0 of 12 or 24 words (it is
the usual first choice on signers' "derive seed" menus). Before
this fold such a wallet was restored through `held` or the seed's
letter entry; now it is covered by nothing, and the only thing `create`
prints is the coverage line. The sentence "no wallet but the hot child
lives at a reserved index" is a hope, not a check. The r23 reviewer
offered two alternatives (restrict "Restored", or stop deriving); the
fold chose one and edited the wording of a closed owner ruling to match.
That is a change of an owner decision's content, recorded as if it were
the owner's.

**Scenario.** An owner has had a Coldcard BIP-85 child 24/0 of seed A as
a spending wallet since 2024 and makes a card with no hot seat,
`--bundle-account held:84:0`, as the old spec told them. The heir's
`export` no longer derives child 24/0 of A; the spending wallet's funds
are found by no kit, although nothing was lost on any plate.

**Fix.** Say in §1a and in `create`'s coverage line: "a BIP-85 wallet you
already use at any index, 0 … 15 included, is not covered: back it up as
its own seed by its own letter (own ms1 plate and entry), exactly as a
child from 16 on", and have `create --hot-child` print which of 0 … 15 it
is about to take (already done) before the words. Mark the Q25 wording
change as a fold edit pending owner confirmation, or put it to the owner
in the pending-rulings list.

#### M6. `export --child` still accepts the heir's own seed on a fingerprinted card, and does not refuse a seed whose letter no seat has

**Where.** §7 `export`, "`--child` is checked" (r23 M7): "When the card
has a TLV and seed n's letter is a seat's, seed n's master fingerprint
must equal that seat's ('seed n is not the hot child of set <id>')";
otherwise "unconfirmed … on your word".

**Defect.** The check compares seed n with the seat of **seed n's own
letter**, not with the hot seat, which the card does not mark. The
heir's own seed H has letter H and H's fingerprint, so `--child 1=A/24/i`
with seed 1 = H **passes** the check that was written for exactly this
mistake (r23 M7's scenario). Precedence (d) then takes H as "the child":
it fills seat H (the right key, by accident), the real child plate fills
the hot seat by (b), every member is right, and the cheap hot wallet
line derives **H's** BIP 86 account 0 as "the set's cheap hot wallet",
and derives nothing from the real child. Conversely, when seed n's
letter is no seat's letter on a TLV card, seed n **cannot** be the hot
child (the hot child always fills a seat), yet nothing refuses it.

**Scenario.** Bob's `hot` kit (H, child plate K) on a TLV card; he types
`--child 1=A/24/0` (seed 1 is H). The check passes; `export` prints H's
own BIP 86 wallet, empty or Bob's own, as the set's cheap hot wallet,
labelled "on your word"; the real cheap wallet at the child plate is not
derived (no `held` entry) and reads as nonexistent. Bob reports it empty.

**Fix.** Minimum: on a TLV card refuse a seed n whose fingerprint equals
no seat's ("seed n fills no seat: it is not the hot child"), and never
call a TLV match a confirmation of the child (it confirms only that seed
n fills *some* seat). Robust: carry the **child's own letter** (4 bits) in the child entry
(19 → 23 bits; §3 sizes 91 → 95 bits, still 19 symbols; 57 → 61, 13
symbols). Then `--child` needs no n (the child is the given seed of that
letter, checked by TLV fingerprint), a stranger parent's child is caught
by letter with probability 15/16 before any seating (most of r23 I1's
candidate machinery becomes a rare fallback), and the hot seat is known
from the card.

#### M7. How the new "(d) candidate" rule composes with the older "two candidate children" rule, and what (d) does to a seat nothing else fills, is unspecified

**Where.** §5c precedence (d) (r23 I1): without a TLV, "(d) fills a seat
only when no other given seed has that seat's letter … the derived
child and each such seed are candidate seatings"; and, a paragraph
later, "on a card without a TLV, two given seeds with the parent's letter
give two candidate children, which `export` scans as labelled seatings".
§7 `export`'s product lists both factors separately.

**Defect.** With parent-letter seeds A and A′ given (the creator's kit
plus one stranger, or a co-signer with two cards), children c and c′
usually have **different** letters, so they target different seats. The
text does not say whether "two candidate children" means two alternative
seatings (one uses c, one uses c′) or whether each child independently
goes through the fill rule in the same seating (c fills K alone, c′
competes with H). The two readings give different seating sets and
different counts against K!. Also: a stranger child whose letter is a
seat's letter that no plate and no given seed fills is seated **alone**
(no competitor), with only an "unconfirmed" label; `member --for-spend`,
which does not refuse unconfirmed seats, then emits a wrong script where
it would otherwise report the seat missing.

**Scenario.** TLV-less card, seeds A (real parent, child letter K) and
A′ (stranger, child letter H), heir seed H given. Port 1: seatings
{c@K, H@H}, {c′ vs H on H, K missing} → 3 labelled seatings. Port 2:
one seating with K = c and H ∈ {H, c′} → 2. Both claim conformance.

**Fix.** Say that each derived child goes through the fill rule
independently in one seating (Port 2), which subsumes "two candidate
children"; give the product formula (per seat, 1 + number of competitors)
and a vector with two parent-letter seeds. Let (d) fill a seat alone only
when the seat has no competitor **and** the child came from the only
given seed of the parent's letter; otherwise leave the seat to the mk1
rule or report it missing.

### Nit

- **N1. Heir-file edit rule and probe overlap.** §7 `--heir-file`: "change
  every `range` to [k·1000, k·1000 + 999] and [k·1000 + 900, k·1000 + 999]".
  A text replace of `[0, 999]` then `[900, 999]` is order-sensitive (the
  second pattern's `999]` also ends the first), and the heir has no tool.
  Say "in the main calls replace `[0, 999]` by …; in the probe calls
  replace `[900, 999]` by …", or print the window-1 and window-2 files
  ready. Separately, main objects could cover `[k·1000, k·1000 + 899]`
  only, since the probe call already returns the top 100's unspents; the
  overlap costs 10 % per window for nothing (the probe's `unspents` are
  funds found, too).
- **N2. `createwallet` form.** `bitcoin-cli createwallet "<name>" true true`
  makes a descriptor wallet only on Core v23 and later (`descriptors`
  defaults to false before that, and `importdescriptors` then fails), and
  the templates' `tr()` miniscript leaves need v26+. Print the named form
  `bitcoin-cli -named createwallet wallet_name=<name>
  disable_private_keys=true blank=true descriptors=true` and the minimum
  Core version beside it.
- **N3. `--next` grammar.** `<k>[:<target>]` with target
  `[<digest prefix>:]<e>/<s>` or an entry `A/24/0:86:0`, `C:84:0`,
  `held:84:0`: `C:84:0` begins like a digest prefix `C` (hex) followed by
  `:`, and is resolved only by failing to parse `84:0` as `<e>/<s>`. Give
  a grammar (entry forms tried first, digest prefix lowercase hex of at
  least 8 digits, an ambiguous prefix refused) so ports agree.
- **N4. r23 M4 wording.** §1a: the Lightning child's letter must be one
  that "no lettered bundle entry uses", but its own entry uses it; say
  "no other". A 12-word child given to `create --seeds` (Phoenix and
  most Lightning wallets are 12 words) is refused without
  `--accept-12-word <n>`; say that the flag is correct for it (its word 1
  is random). A child from 16 on given in `--seeds` is not detected as a
  child (only 0 … 15 are derived), so it qualifies as a "cold seed" and
  could be named as a `--hot-child` parent; refuse a seed that the
  bundle list names as a Lightning or other child seed as a parent, or
  say it is harmless.
- **N5. Spend-today note for unmarked rows.** §5c heir role, "Other rows":
  for an unmarked row the test runs only at the first receivable epoch
  at `create`'s tip, so the kit note "this kit spends deposits at slots
  <s…> today" can omit a row that opens the heir's path only at a later
  epoch (a set-wait against a moving slot-0 deadline, the r10 M4 case);
  the hand-out open refusal still names it. Say "as of this tip" in the
  note, or run the whole-range test (§6) for the note as for marked
  rows. The scope is marked "decided in this fold": list it for owner
  confirmation like the other fold-level defaults.
- **N6. Seatless parent wording.** §5c "Cold seed": the parent may "fill
  no seat, in which case the creator's role lists it"; the new refusal
  fires only when **no** role lists it, and a co-signer-only listing
  passes with a warning. Either refuse a seatless parent the creator does
  not list, or reword to "a role, normally the creator's, lists it".
- **N7. Status block numbering.** The r23 fold note runs "(1) **I1** …
  **I2** … (3) **M1** … (4) **Q22 closed**": there is no (2). Also the
  preceding r22 note still says "(3) **Q22 stays open**"; it is history,
  but a reader skimming the block sees both. Append "(closed by the next
  fold)" to the older line.

## 3. Checks that passed

- **Probe calls (r23 I2).** Mechanically sound: each probe object's range
  is inside Core's bounds, the decision needs only `success` and whether
  `unspents` is empty, which every `scantxoutset` result carries; a
  failed or aborted call is `success: false` or an RPC error, and the
  spec says never to read it as empty. Extending **every** descriptor is
  a superset of the per-member rule. The example's 147,200-script probe
  is right (1,472 × 100). Explicit `range` everywhere removes the 0 … 1000
  default trap.
- **Core `--history` facts.** Every quoted Core behaviour matches v29.0
  source: inclusive `range`, no label on ranged descriptors, the
  private-keys-enabled refusal, the pruning message, inactive
  descriptors topped up by `MarkUnusedAddresses`/`TopUp` with no `active`
  check, and `-keypool` (the wallet's `m_keypool_size`) governing
  inactive descriptors too. `[0, 999]` with keypool 1000 imports exactly
  the same range Core's own default would. Residual: M3, M4, N2.
- **Candidate seatings (r23 I1).** For the stated scenario (one stranger
  parent, child letter H or K) the fill rule does what it says: nothing
  displaces the right seed silently, `export` holds the right seating
  among its candidates, and `member`/`address`/`verify` refuse. §7
  `verify` and `export`'s product both name the new factor. Residual:
  M2, M7, and M6's letter-in-entry option.
- **`--child` pinning.** The synopsis form `<n>=<letter>/<12|24>/<i>`
  matches §5c and the vectors; the new checks (needs `--seeds`, position
  counting as `--passphrase`, must match an entry, not the parent's
  letter, merge-and-confirm when the parent derives it, warn when a
  parent-letter seed derives something else) are consistent with §5c
  (d). Residual: M6.
- **Non-child entries no longer cover children (r23 M3).** Consistent in
  §1a (both lists), §3 (rule, `create` print, frozen list), §7 `create`
  and `export`, §9 Q25; the checklist example now names only the child
  entry's path. Residual: M5.
- **Child at index ≥ 16 (r23 M4)** and the §5c refusal of two seeds with
  one letter now counting it and the derived hot child. Residual: N4.
- **Shared parent letter (r23 M5)** for the case it covers (two given
  seeds). Residual: M1.
- **Spend-today scope (r23 M6).** The argument that a row s ≥ 1 on which
  the heir's path spends today is necessarily §6-open (slot 0 having
  passed with the member side at 9 minutes, and the open test converting
  slot 0's side at 11) checks out, so every hand-out there already meets
  `--open-slot` or a consent bit that named the heir's key. Residual: N5.
- **Parent in no kit (r23 M8).** Refused with no override in §1a, §5c and
  §7 `create`; vector on the owner-heir example. Residual: N6.
- **Q22.** Closed consistently in the status block, §6 and §9; own-wallet
  mark bits start at row 1, so slot 0 can never be marked, which agrees
  with "slot 0 is the creator's own wallet". No other text contradicts
  it.
- **CLI synopses.** `export` shows `--next <k>[:<target>] …` and `--child`;
  `create` and `upgrade` carry `--hot-child`, `--role`, `--seeds`,
  `--accept-12-word`; `verify`'s prose matches the new precedence. No
  removed flag (`--range`, `--hot-seed`, `--hot-letter`) reappears.
- **§3 sizes.** No field changed. Bundle entries recomputed: `held` 9,
  lettered 14, child 19 bits; 91 bits = 19 symbols, 57 = 12, 86 = 18,
  52 = 11. All correct.
- **§5c vectors.** The owner-heir vector (child 24/0 of A has letter A,
  i = 1, seat map `K,H`, entry `A/24/1:86:0`; refused with
  `alice=creator:H`) is consistent and now exercises the parent's-letter
  clause. The r21 I3 vector's new single-sig BIP-85 root warning is right
  (A alone satisfies `pk(@0)`). Residual: M2 for the stranger vector.
- **§9 status.** Q22 closed with the owner's words; Q25 updated (M5 on
  how); Q27 records the probe call and the Core rescan; no closed item
  contradicts the body.

Critical: 0, Important: 0, Minor: 7, Nit: 7
