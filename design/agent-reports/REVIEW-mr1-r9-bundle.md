# REVIEW mr1 r9 — owner bundle fold (commit 719dbc9)

Status: complete. **0 Critical, 6 Important, 6 Minor, 2 Nit.**

Scope: `git show 719dbc9` on `design/SPEC_refugium_mr1.md`, read in context
(§1a, §2, §3, §4, §5, §5c, §5d, §6, §7, §7a, §9, §10). md-codec facts
checked against `/home/claude/descriptor-mnemonic/crates/md-codec/src/`
(`identity.rs`, `varint.rs`).

## Verified (no finding)

- **md-codec identity claim (§2, §7 upgrade).** `compute_wallet_descriptor_template_id`
  hashes only use-site-path-decl bits, tree bits and the UseSitePathOverrides
  TLV; header, origin-path-decl and Fingerprints TLV are excluded
  (`identity.rs` l.52-116). Tests `wdt_id_invariant_to_fingerprint_addition`
  (l.404) and `wdt_id_invariant_to_origin_path_change` (l.375) exist and
  assert equality. md-cli's disposition compares mk1 stubs against the
  top 4 bytes of the template id ("shape") and the WalletPolicyId ("wallet")
  (`md-cli/src/seat/disposition.rs`). The corrected §7 text is right, and
  so is "its P and its WalletPolicyId do change" (the policy id is
  presence-significant on fingerprints, l.118-125).
- **Figures.** 58,440 blocks/yr at 9 min x 31 = 1,811,640; 10 yr = 584,400;
  2 x 65,536 blocks at 9 min = 819 days = 2.24 yr (the §6 correction is
  right). Varint (LP4-ext, `varint.rs`): b = 40 is 4+6 = 10 bits;
  b = 2^21 - 1 is 4+4+14+7 = 29 bits; the max b (29 bits) is 37 bits, so
  101 is the right upper bound. Bundle entries: card 2+32 = 34, account 0
  2+4+2+4 = 12; 4+34+34+12 = 84 bits = 17 symbols, 50 bits = 10 symbols.
  Chains at Delta 16,384, S 32 from 1,000,000: 30,457 epochs x 64 =
  1.949 M, 0.36 % of 2^29. Minimum deposit 10 x 112.75 x 100 = 112,750.
  B5 weights: wpkh 272 WU = 68.0; tr key 230 WU = 57.5; wsh multi 2-of-3
  164 + 254 = 418 WU = 104.5; tr multi_a 2-of-3 164 + 271 = 435 WU = 108.75;
  inheritance heir leaf about 304 WU = 76. P2A output 13 vB, input 41 vB.
- **`Plan::witness_size` at ff4732e.** `Wsh::plan_satisfaction` returns
  `self.ms.build_template(provider)` with no witness-script placeholder
  (`src/descriptor/segwitv0.rs` l.164-169), unlike `get_satisfaction`,
  which pushes `inner_script()`. The §7 claim holds.
- **Header parse.** Ten flags (4 old lock flags, horizon, successor,
  preset form, own-wallet, seat map, bundle list), then fields in flag
  order. Every width is fixed or self-delimiting (varint; bundle entries
  carry their kind before their width) and known when read: own-wallet
  bits need S, read before them; bundle-list labels need the seat map, read
  before it. Rules that need later data (b + 2S - 1 bound, label ranges,
  U/m against the payload) are checks after parsing, not width inputs, so
  one pass works. Presence is unambiguous: a present horizon of 0-10, an
  all-clear own-wallet field and a b of 0 are refused, so each value has
  one encoding. Set id and key check inputs are unambiguous as written; the
  bundle list is outside the set id, so mutual naming has no cycle, and the
  predecessor id points one way only.
- **Successor chain disjointness** holds as specified for epoch cards:
  highest chain b + 2(S*E + S - 1) + 1 is an upper bound under per-slot E_s,
  b even so the next even value is highest + 1, and each card's b is above
  all earlier cards (see M1 for the consequence). Except for I2.
- **Per-member validity and the horizon field vs the heir's default scan.**
  e_k is monotone in the tip up to its cap E_k, e_hi is capped at the max
  E_s, validity depends only on the card, and owner and heir read the same
  horizon field, so the section 7 coverage claim holds. I found no fundable
  member outside the default scan without an override.
- **Frozen list.** Covers header order, widths, flags, the horizon, the
  successor fields, the per-member validity rule, the bundle-list kinds and
  the own-wallet bit meaning. The "highest chain" formula is not listed,
  but it follows from frozen items (b, S, last valid epoch).

## Important

### I1. A successor with a new template loses every mk1 plate to the stub set-aside
§2: "When the heir holds extra plates, a plate whose stub does not match
is set aside before seating." A template-change successor (§5d: "a template
change also changes the stubs; the old plates stay valid through §2's
downgrade") embeds a new template card, so its (0, 0) stub is a new template
id. Every plate still carries the predecessor's stub. §2's downgrade applies
only to the *refusal* in emit verbs, and names `create --supersedes` as its
only successor case. It does not apply to the set-aside.
**Scenario.** The kit holds the successor card, its three plates, and the
plates of a second card, or the old key's plate from an earlier rotation in
place. The heir runs `export --keys <all plates>`. Every plate of the
successor fails the stub test and is set aside, so the seating fails with
"missing plate", and `--try-seatings` has nothing to seat. After the owner
dies, `member`/`address` on the successor also refuse the stub mismatch on
every call: the downgrade covers only `create --supersedes`, and a new set
has no funded witness yet. The effect: the successor cannot be recovered
from plates that the spec says stay valid.
**Fix.** Pick one:
(a) take Q21's option and have the successor carry the stub it accepts
(the predecessor's template id, 32 bits), used by the set-aside, the
refusal and `verify`;
(b) on a template change, require re-minting the mk1 plates (state the
cost in §5d);
(c) skip the stub set-aside for a card with successor fields, and seat by
origin/fingerprint/`--try-seatings` only.
Also state `verify --keys`'s verdict on such plates.

### I2. §5 "No epoch axis" still says chains c = 2s, ignoring b
§5 l.705: "Its members are (0, s) for 0 <= s < S, on chains `c = 2s`".
§5d allows epoch-less successors ("E ... 0 for an epoch-less card"), and
§3 freezes `c = b + 2(S*e + s)`.
**Scenario.** An epoch-less lockless 2-of-3 card A (S = 4, chains 0-7) is
superseded by an epoch-less successor B with b = 8. One implementation
follows the general formula (B at `<8;9>`...). Another follows the
epoch-less paragraph (B at `<0;1>`...). They derive different addresses
from the same card. The second one hands out B's addresses on A's chains,
which an heir's conforming scan of B never finds. That is divergence plus
chain collision.
**Fix.** "on chains `c = b + 2s`". Add a test vector: an epoch-less card
with b > 0.

### I3. Rotation in place on a key-checked card: the old key set is found only if the old card is kept, and the spec suggests it is not
§5d: in place, "the engraved card stays in every kit. Only a key check
changes, and then the card is re-engraved", and "For a rotation in place
the old key's plate plays the predecessor's part: it stays in every
kit ... until the old key set is swept". §5c's seeds search exports only
the assignments whose key check matches; only plate seatings are "ranked,
never removed".
**Scenario.** A seeds-only bundle (the new default) with seeds A, B, C.
The owner swaps A for A' in place, re-engraves the card (new key check),
keeps the old A ms1 plate as instructed, and discards the old card, which
has the same set id and looks identical. The owner dies before the sweep.
The heir runs `export --seeds A,A',B,C`. The search matches only
{A',B,C}. Old funds under {A,B,C} are neither exported nor reported. The
bundle list names the set by a 32-bit set-id prefix, which the two cards
share, so the checklist also shows nothing missing.
**Fix.** In §5d, say that whenever the key check (or any card byte)
changes, the old engraving is the predecessor and stays in every kit, marked
"old key check", until `export` on it finds nothing. Make `create
--supersedes` print this. Optionally, when k seeds > n labels, have the
seeds search also report "N other full assignments exist; if an older card
of this set exists, scan with it".

### I4. Seeds-only as the default turns every k-of-n into n-of-n for recovery
§5c: with `--single-owner`, the card carries the seat map and key check and
"the heir then needs the card and the ms1 plates and no mk1 plate". §1a
defines the bundle's mk1 plates as present only "where seeds-only recovery
is not used". An address needs every xpub, so a label with neither a seed
nor a plate cannot be derived (§5c: "a label with no seed takes its keys
from mk1 plates").
**Scenario.** A single owner has a 2-of-3 (+ heir) with seeds in three
locations and follows the default, so no mk1 plates exist. One location
burns, or one seed's passphrase is forgotten. The remaining two seeds
could sign, but no member can be derived, scanned or spent without the third
xpub. Every wallet on the card is lost. That is exactly the one-loss case a
2-of-3 exists to survive. The printed price ("the heir needs every seed and
its passphrase") states it, but as the default, in words that do not say
"losing one seed plate loses everything". §1a's "spendable by the seeds
present" overstates.
**Fix.** Pick one:
(a) keep seeds-only as default but still mint one mk1 per seat, stored with
a *different* seed's ms1 (xpub redundancy at no secret cost), and have
`create` print where each goes;
(b) make seeds-only opt-in when any path's threshold tolerates a missing
key, with the price worded as "losing any one seed plate or passphrase
loses every wallet on this card, although the quorum needs only k".
Correct §1a either way.

### I5. An own-wallet mark waives the only refusal against a short or opened path, including an `open` on the wrong unit
§6: for a marked row, hand-out skips the open test (no `--open-slot`), and
the deadline guardrail excludes locks that `open` set because
"`--open-slot` already consents to them". That consent is never asked
for a marked row. `create` has no open test at all: the "short locks"
refusal is hand-out only. So a marked row's short or opened paths meet
no refusal anywhere, only a printed list. The mark is given to say "this
row is a wallet", not "these paths may open early".
**Scenario.** The owner writes B1's example rows `open u0, off u1` and
`open u0`, marked as wallets, but on a template where the heir's
`after()` is u0 and the decay lock is u1, or they transpose the unit
numbers. `create` echoes "open: unit 0 = pk(@H) after(...)" among many
lines and issues the card. Every later `address` hands out members whose
heir key spends immediately, with no flag. Likewise `set-wait:1008` typed
for `100800` on the heir unit of a marked row gives a one-week heir path
and no refusal.
**Fix.** At `create`/`upgrade`, run the open test for marked rows against
slot 0 and refuse unless `--open-slot` is given (a one-time, create-side
consent that names each path and its keys). At hand-out, keep the
exemption, but print each opened or short path's keys on stderr on every
call. Also reword l.1528 so the open-lock exclusion rests on the create
consent for marked rows.

### I6. A hot wallet on a BIP-85 child is not reached by the bundle list the spec recommends
§10: the hot wallet "may be a BIP-85 child at index 0 (§1a)", named by
`--bundle-account held:84:0`. §3 defines seed value 8 as "every seed the
heir holds", with no mention of children. §1a says "an heir with a seed
tries exactly these 32 children", but no verb does: `export` prints the
checklist ("BIP 84 account 0 of every seed you hold"), and §7 defines no
child derivation for the heir.
**Scenario.** The owner derives the hot wallet as child 0 of cold seed A
and keeps no separate ms1 plate for it (the point of BIP-85). The heir
follows the checklist, scans m/84'/0'/0' of seed A and finds nothing. The
hot balance is never found.
**Fix.** Pick one:
(a) define "held" as every held seed *and* its 32 conventional BIP-85
children, and have `export` print their account descriptors;
(b) use kind 3 (now reserved) for "BIP-85 child i of label L, purpose,
account";
(c) require an ms1 plate for any child that holds funds, and have
`create` say so.

## Minor

- **M1. The successor rule creates an owner dead end.** §5d: `create`
  "refuses (P) a lineage card it is not given". The retirement steps tell
  the owner to remove a swept predecessor from every kit. The next
  rotation then needs a card the owner was told to discard. Only the
  immediate predecessor is needed: its b already lies above every earlier
  card's highest chain. **Fix:** require only `--supersedes <live card>`,
  and use earlier cards only when given, as extra checks.
- **M2. The reorder consent is bundled into the mark.** A marked row's
  inversions against slot 0 (for example heir before owner) are admitted
  by `--own-wallet` alone, with only a printed verdict. The hand-out
  re-test is self-referential, so an inversion already present at the
  given tip is never reported. **Fix:** at `create`, list each marked
  row's inversions by keys and require `--reorder-slot <s>` when an
  inverted pair puts a path with an heir-only key set first. Or have
  `--own-wallet` print "this also accepts these inversions: ...".
- **M3. Own-wallet bits (and the horizon) are in the set id.** Flipping a
  guardrail-only bit forces a disjoint-chain successor and a full sweep,
  although no script changes. **Fix:** either keep them in (for `--set-id`
  verification) and say in §5d that a mark or horizon change costs a
  migration, or move them beside the seat map (outside the id, checksum
  only).
- **M4. For relative locks, the migration deadline is per UTXO, not per
  member.** §7a says "`decode` and `member` print it per member". For an
  `older()` path, the opening depends on each deposit's confirmation, and
  `decode` sees no deposits. **Fix:** print the relative wait and say
  "deadline = each UTXO's confirmation + wait".
- **M5. A kit holding only a stale predecessor never learns of the
  successor.** The predecessor cannot name its successor, which is made
  later, and the successor's chains lie above anything a scan of the
  predecessor derives. This is inherent. **Fix:** have `export` on any
  card print "an empty result can mean this set was superseded: look for
  a newer card on the same keys", and have the retirement steps require
  replacing the card in *every* kit before the first successor deposit
  (as `upgrade` does).
- **M6. `verify --keys` on a template-change successor is unspecified**
  (stub mismatch: fail or warn?). This interacts with I1, and two
  implementations could differ on whether minting "passes". **Fix:** state
  the verdict (warn, when the stubs match the predecessor given with
  `--predecessor`).

## Nit

- **N1.** §5b size note: "successor fields 74-101 bits". b = 2 is a 6-bit
  varint, so the range is 70-101.
- **N2.** §3 bundle list: kind-2 entries on a card with no seat map can
  only use seed value 8. Say so beside `--bundle-account`, since
  `<label>:` is then refused.
