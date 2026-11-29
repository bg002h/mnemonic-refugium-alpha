# SEATING-mr1-r1 — scoped review of the key-seating ruling

Target: commit f116d77 (`design/SPEC_refugium_mr1.md` §4 "Key seating must be
unambiguous", §7 `upgrade`, §7 `export --try-seatings`).
Question: can a user or heir lose funds, or can two implementations seat keys
differently, under this rule? The ruling's intent is fixed; this reviews the text.

Counts: 2C / 5I / 2M / 1N

Measured against md-cli/md-codec (descriptor-mnemonic):
- md-codec renumbers placeholders silently on encode. `md encode
  'wsh(or_d(pk(@1/<0;1>/*),and_v(v:pk(@0/<0;1>/*),older(144))))' --path
  m/48h/0h/0h/2h` decodes back as `or_d(pk(@0…),and_v(v:pk(@1…)…))` — the
  typed `@1` is the card's `@0`. (canonicalize.rs; encode.rs `encode_payload`.)
- md's seating (md-cli/src/seat/matching.rs, A3) never orders by pubkey: it
  enumerates perfect matchings, seats iff all compose to the same wallet
  (comparison_form sorts only inside `sortedmulti`/`sortedmulti_a`), and
  tie-breaks by chunk-set-id vector; otherwise it refuses and suggests
  `--fingerprint` or `--seat '@i=<id>'`.
- md's comparison sort (compose.rs `sort_sorted_group_instances`) sorts by the
  65-byte `Pubkeys` payload, chain code FIRST, not by the point.
- `compute_wallet_policy_id` includes xpubs only when the card carries them; the
  mr (0, 0) id is the keyless template's id (§2: "the stub binds the (0, 0)
  policy id, not the xpub"), so it is identical under every seating.

Checked and sound: a KEYED md1 (Pubkeys TLV) upgraded when its shared-origin
keys happen to be ascending is seated by mr exactly as funded, and md renders
the same keyed card identically — consistent. Fingerprint and distinct-origin
steps agree with md's A2 relation. Member derivation never moves a key between
positions, so a seating correct at (0, 0) is correct at every (e, s).

---

## ST-1 — Critical — `--keys` carries no slot binding, so the check is vacuous and roles fall to pubkey order

Scenario A (create). `mr create 'wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))'
--keys <owner mk1> <heir mk1>`, both at `m/48'/0'/0'/2'`, no fingerprints. mk1
plates are an unordered set (md treats them so; nothing in the `--keys` syntax
says which card is `@i`). "Check that the given keys already satisfy (3)" has
nothing to check: the only available seating IS (3). If the heir's key is the
lower pubkey, it lands in `pk(@0)` — the heir can spend immediately and the
owner's key sits behind the timelock. No refusal fires.

Scenario B (upgrade, live funds). `mr upgrade <keyless md1> --keys <plates>`
where the funded wallet (built in Sparrow/a device, in some key order) has
fingerprint-free slots at one origin. The funded order is on no card. The old
text refused ("cannot be seated to exactly one assignment"); the new text
refuses only keys that "cannot be seated by §4's seating rule", and (3) seats
every such set. So upgrade now accepts, proves only template byte-identity at
(0, 0) (seating-independent — see ST-8), and issues an mr1 whose canonical
seating differs from the funded wallet with probability 1 − 1/n!. The heir's
default `export` scans scripts that never held the funds.

Fix: (3) is checked against a STATED assignment, never derived from it.
`create` and `upgrade` require every slot in a (3) group to be bound to a key
explicitly (`--key @i=<mk1|record>`, a keyed md1, or a concrete descriptor), and
refuse an unbound set for such slots. `upgrade` of a keyless md1 whose seating
depends on (3) refuses unless the funded assignment is supplied in one of those
forms (restoring the old refusal otherwise). Both verbs print the final
`@i → fingerprint/pubkey` table with each slot's role before issuing.

## ST-2 — Critical — "`@i`" is not pinned to the card's numbering; md-codec renumbers silently

Scenario: user writes `wsh(or_d(pk(@1),and_v(v:pk(@0),older(N))))` (owner =
`@1`, heir = `@0`), keys bound `@0=heir`, `@1=owner`, heir < owner. `create`
checks the typed numbering: `@0` < `@1`, pass. The card stores the renumbered
template (measured above): owner position is now `@0`. The heir's `mr` seats
canonically on the decoded card: lowest key (the heir's) → `@0` → owner
position. Same outcome as ST-1A — heir spends now — and the owner's own tools
seat the same way, so no one notices until funds move. An implementation that
checks after encode instead would refuse the same input: two implementations
disagree on admission.

Fix: define `@i` as the index in the card's own placeholder numbering (BIP 388
first-occurrence order, as decoded). `create`/`upgrade` apply the check to the
encoded card, and the refusal/confirmation table (ST-1) is printed in that
numbering, with the template shown as re-rendered from the card. Same for the
"account `@i`" recommendation.

## ST-3 — Important — the sort key is not pinned; natural readings diverge

"Ascending order of their compressed public keys" admits at least four
implementations that give different orders:
1. the 33-byte SEC1 point of the xpub on the plate (at the origin path);
2. the x-only key (natural in `tr()`, and what `sortedmulti_a` users expect) —
   differs from (1) whenever prefixes 02/03 differ;
3. a derived child (e.g. `/0/0`, or the member's branch — which would make the
   order vary per member);
4. md's own 65-byte `Pubkeys` payload (chain code ‖ point), which md's
   comparison sort already uses — an implementer reusing that helper sorts by
   chain code.

Fix: state "the 33-byte compressed SEC1 encoding of the public key of the xpub
at the slot's origin path (the key on the mk1 plate, depth of the origin), as
unsigned bytes, lexicographic; x-only and derived keys are never used", with a
test vector whose keys order differently under (1) vs (2) and (1) vs (4).

## ST-4 — Important — over-strict where seating does not change the wallet (`sortedmulti`)

Scenario: `wsh(or_d(sortedmulti(2,@0,@1,@2),and_v(v:pk(@3),after(H))))`, all
four at `m/48'/0'/0'/2'` fingerprint-free (the privacy-preserving shape md's
V-BOUND-SEAT pins as seatable). Any permutation of the three keys inside the
`sortedmulti` is the same wallet, yet the text demands they be ascending:
`create` refuses 5 of 6 correct orders, and `upgrade` refuses a live md1 that
md itself seats — its only remedy being a new md1 or a new account, i.e. a
needless migration of live funds.

Fix: at create/upgrade, compare the stated assignment against the canonical
seating by composing both (md's `comparison_form`); accept when equal, refuse
only when they compose to different wallets. The card and all later verbs then
use the canonical seating (note that its keyed policy id / BIP 388 registration
may differ from the user's stated order; print it).

## ST-5 — Important — after `--try-seatings` finds the funds, no verb can use that seating

`export --try-seatings` labels the seating with history, but `member`
(including `--for-spend` and `--as policy` for signer registration) and
`address` always seat canonically. The heir who found funds under seating #7
cannot produce the BIP 388 policy a hardware signer needs, nor verify an
address, with the documented tools; only the raw exported descriptor is left.

Fix: define a stable seating label (e.g. per slot `@i=<fingerprint or pubkey
prefix>`), accept it as `--seating <label>` on `member`, `address` and
`verify`, and have `export` print the exact follow-up command per labelled
seating.

## ST-6 — Important — stock md refuses the cards mr accepts via (3)

md's A3 refuses any fingerprint-free shared-origin set whose matchings compose
to different wallets — exactly the sets (3) exists to seat. So `mr member --as
md1` (a keyless "ordinary md1 card"), the Q-F heir-kit fallback, and §2's
"member (0, 0) is an ordinary md1 wallet" all hand the heir a card md refuses,
with a message inviting a `--seat` guess. No wrong seating results, but the
no-`mr`-tool recovery path is broken and the suggested remedy is a guess.

Fix: for (3)-dependent slots, `member --as md1` emits a keyed card (Pubkeys
TLV) or a card with a declared fingerprint per slot (taken from the seated
plates), so md seats it by A2 alone; otherwise print the exact `md --seat
'@i=<chunk-set-id>'` directives for the canonical seating. State this in §2/§7.

## ST-7 — Important — the pool for step (3) and duplicate keys are undefined

With `@0 [F/A]`, `@1 [A]`, `@2 [A]` and plates X (fp F), Y, Z all at A: "the
keys go to the slots in ascending order" can mean the keys left after (1)
(X→@0, then Y/Z by order) or all keys at origin A (if X is lowest it is sent to
`@1`, then conflicts with `@0`). md's A2 lets a fingerprinted card satisfy a
fingerprint-free slot, so the second reading is reachable. Separately, two
equal keys in one group (or two plates of one key) are not addressed: "ascending"
is undefined for ties, and md dedupes identical cards into a count mismatch.

Fix: state the algorithm: seat (1) first, then (2), then sort only the
remaining plates whose origin equals the group's origin and assign to the
group's slots in ascending `@i`; require the result to be md's unique perfect
matching of the remainder. Require strictly ascending keys and refuse equal
keys by name (BIP 388 pairwise-distinct).

## ST-8 — Minor — the (0, 0) stub check cannot detect a wrong seating; say so

The mr (0, 0) id is the keyless template's (§2), so every seating passes or
fails the stub check identically: the binding proves set membership, never
seating, and under `--try-seatings` it discriminates nothing. Plates minted
`--from-md1 <keyed card>` carry a seating-dependent id instead (md
disposition.rs documents three legitimate values), which would mismatch mr's
keyless id at `upgrade`. Fix: state that seating is verified only by ST-1's
stated assignment (owner) and by history (heir); consider accepting a keyed
(0, 0) stub as a seating witness and labelling the matching seating in
`--try-seatings` output.

## ST-9 — Minor — `--try-seatings` bound and output are under-specified

"Up to K shared slots (default 4, i.e. 24 seatings)" does not say whether K
counts one group or all groups (two groups of 3 are 36 seatings, 6 slots), what
happens above K (refusal? with what message?), how labels are formed, or that
output multiplies the scan (24 × the §7 example's 1,408 descriptors = 33,792;
`--exhaustive` needs the batching rule per seating). The top-10 % range warning
and the "found nothing is not proof of absence" notice should be per seating.
Fix: bound the product of factorials across groups; refuse above it naming the
count; define labels (ST-5); apply batching and per-seating notices.

## ST-10 — Nit — taproot internal key

For `tr(@i,…)` the internal key is always the card's first placeholder, so when
it shares an origin fingerprint-free with leaf keys, (3) requires the
unconditional key-path spender to hold the LOWEST key of the group. Sound and
deterministic (given ST-3's comparand pinned against x-only), but worth an
explicit sentence and example beside the role-distinct-account recommendation,
since this is the highest-stakes role to leave to pubkey order.
