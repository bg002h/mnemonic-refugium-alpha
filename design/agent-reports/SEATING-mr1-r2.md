# SEATING-mr1-r2 — scoped re-review of the seating fold

Target: commit 65e10fe (fold of SEATING-mr1-r1 into `design/SPEC_refugium_mr1.md`
§4 "Key seating must be unambiguous", §7 `--keys`, `upgrade`, `export`).
Questions: (1) does the fold close ST-1..ST-10; (2) did the fold add a defect.
Operator intent (canonical order, heir `--try-seatings`, role-distinct accounts)
is fixed and not re-litigated.

Counts (NEW findings): 0C / 4I / 2M / 0N

Measured against descriptor-mnemonic:
- md-codec `compute_wallet_policy_id` (identity.rs l.263-278, step 5): each
  per-`@N` record hashes `presence_byte = fp_present | xpub_present<<1`
  followed by the fingerprint bytes when present. Adding a Fingerprints TLV
  changes the WalletPolicyId. `compute_wallet_descriptor_template_id`
  excludes fingerprints.
- md-cli A2 (seat/satisfy.rs `satisfies`, l.111-120): `(Some(want), None) =>
  false` — a slot that declares a fingerprint is never satisfied by a
  fingerprint-free mk1 card; `(None, _) => true`.
- mk-codec: `origin_fingerprint` is optional on mk1 (header bit 2;
  `mk encode --privacy-preserving` omits it).
- §4 admission fixes every use site to `/<0;1>/*` and runs the sane check,
  so a placeholder cannot legally occur twice; seating is per placeholder,
  so "a key in several places" does not arise under admission.

## Verdicts on r1

| ID | Sev (r1) | Verdict | Note |
| --- | --- | --- | --- |
| ST-1 | C | **Closed for `create`; partly open for `upgrade`** | Explicit `@i=` bindings + refuse-if-rule-differs closes Scenario A. For Scenario B the fold relies on "bindings must reproduce the md1 wallet's own addresses", which a keyless md1 cannot supply — see ST2-1. |
| ST-2 | C | Closed | `@i` = stored (renumbered) numbering; `create` prints the stored template first. |
| ST-3 | I | Closed | 33-byte compressed pubkey of the account xpub, bytewise ascending — excludes x-only, derived children and md's chain-code-first payload. (No test vector yet; plan-level.) |
| ST-4 | I | Closed, wording Minor | `sortedmulti`/`sortedmulti_a` members form one group needing no order. How the group interacts with step (3) is ambiguous — ST2-5. |
| ST-5 | I | Closed | Labels are `@i=` binding lists accepted by `member`, `address`, `export`. |
| ST-6 | I | **Not closed; fold adds defects** | "`member --as md1` writes every key's fingerprint" cannot be done for fingerprint-free plates, and stock md then refuses those plates; it also changes the exported card's policy id — ST2-2, ST2-3. |
| ST-7 | I | **Partly closed** | Sequential order and duplicate refusal stated. Still missing: the rule's failure terminal and a fingerprint/origin check in steps (2)/(3); r1's "must be md's unique perfect matching" was not taken — ST2-4. |
| ST-8 | M | Not addressed | Spec still does not say the (0, 0) stub check cannot detect a wrong seating. Minor, carried. |
| ST-9 | M | Partly addressed | Labels defined (ST-5). K's meaning across several groups, above-K behaviour, output multiplication and per-seating notices are still unspecified. Minor, carried. |
| ST-10 | N | Not addressed | No sentence/example that a fingerprint-free, shared-origin `tr()` internal key must hold the group's lowest pubkey. Deterministic as written (ST-3 pins the comparand, not x-only). Nit, carried. |

## New findings

### ST2-1 — Important — `upgrade`'s "addresses" proof cannot fail for a keyless md1

The fold makes the upgrade guarantee rest on "the bindings must also
reproduce the md1 wallet's own addresses (the proof that member (0, 0) is the
funded wallet)". A keyless md1 (the common case, and exactly r1 Scenario B)
carries no keys and so no addresses: any binding reproduces "its addresses",
because the addresses exist only once the binding is chosen. Byte-identity at
(0, 0) is seating-independent (r1 ST-8). So if the owner types bindings in
canonical order while the funded wallet (built in Sparrow or on a device) used
another order, `upgrade` accepts, and the heir's default `export` scans a
seating that never held the md1 funds (recoverable only if they think to run
`--try-seatings`). This is a check the spec claims to perform that cannot
fail.

Fix: for a keyless md1, require an independent witness of the funded seating
— a keyed md1 (Pubkeys TLV), a concrete descriptor, or a known funded address
(`--funded-address <addr> [--index I]`) that member (0, 0) must derive — and
refuse without one. Say explicitly that byte-identity of a keyless card
proves nothing about seating. Print the final `@i → fingerprint / pubkey
prefix` table before issuing.

### ST2-2 — Important — `member --as md1` fingerprints: impossible or refused for fingerprint-free plates

An account xpub does not carry its master fingerprint; `mr` can only learn it
from the plate's optional `origin_fingerprint`. Plates minted
`--privacy-preserving` (the shape r1 ST-4 cited as md-seatable) carry none, so
"writes every key's fingerprint" is not implementable for them. If an
implementation writes the fingerprint anyway (from a record, or from a subset
of plates), stock md's A2 returns `false` for `(Some(want), None)`: the heir's
own fingerprint-free plates can no longer satisfy the exported card at all —
a hard refusal where r1 found only a suggestion to guess. Two implementations
will diverge (omit vs. partial vs. refuse).

Fix: state the behaviour per plate kind. Recommended: when every seated plate
carries a fingerprint, write them; otherwise write no Fingerprints TLV and
print the exact `md … --seat '@i=<chunk-set-id>'` directives for the seating
used (r1's second option), or emit a keyed card (Pubkeys TLV) — which md seats
against the xpubs without needing fingerprints.

### ST2-3 — Important — fingerprinting the export changes the (0, 0) policy id the rest of the spec relies on

md's WalletPolicyId hashes a per-record presence byte plus the fingerprint
(identity.rs step 5). When the embedded template carries no fingerprints (any
keyless or privacy-preserving card, including every upgraded keyless md1),
`member --as md1 --epoch 0 --slot 0` now yields a card whose policy id differs
from the "(0, 0) policy id" that §3 defines, that `create`/`decode` print for
minting, and that every mk1 stub binds to. Consequences:
- `mr verify --against <that exported card>` reports a mismatch on a correct
  card (and `upgrade`'s "same policy id" proof fails if the exported card is
  ever the one upgraded or compared).
- Plates minted by the md workflow `mk encode --from-md1 <exported card>`
  carry a stub `mr` refuses at (0, 0) in `member`/`address` (§2), so the owner
  must use `--accept-stub-mismatch` on correct plates.
- The r1 statement that member (0, 0) "is an ordinary md1 wallet" with the
  same id is no longer true for the exported form.

A keyed export (Pubkeys TLV) would break id equality the same way. Fix:
either keep `--as md1` byte-identical to the embedded payload at (0, 0) (no
added TLVs) and deliver seating through `--seat` directives, or define every
`mr` equality check (`--against`, `upgrade`, stub) as comparing the template
id / keyless id with Fingerprints and Pubkeys TLVs stripped, and say which id
plates must be minted from.

### ST2-4 — Important — the heir rule is not total: no failure terminal, and steps (1)–(3) ignore the other coordinate

The fold states the rule as three assignment steps but never when it fails,
which is the trigger for "`--try-seatings` is the heir's escape when the rule
fails". Undefined cases, each of which two implementations will resolve
differently:
- (1) matches by fingerprint only. Two slots declaring fingerprint F at
  different paths, with only one F plate brought, both "match exactly one
  key" — the same key. A plate with fingerprint F at the wrong path (a sibling
  set's account of the same seed) is seated into `[F/A]` (caught later only by
  the stub check, which is a warning in `export`).
- (2) matches by origin only: a slot declaring fingerprint G whose G plate is
  missing takes the lone remaining key at its origin even though its
  fingerprint differs; md's A2 would refuse.
- (3) "the keys still unseated go to the slots still unseated" within an
  origin says nothing when the counts differ (missing or extra plate), or when
  an unseated slot declares a fingerprint no remaining key has.

Fix: seat (1) on (fingerprint, origin) equal; restrict (2) and (3) to slots
whose declaration the key satisfies under md's A2 (a declared fingerprint
must match); after (3), **refuse** unless every slot is filled, every key
used once, and no key satisfies two slots in step (1); name that refusal as
the `--try-seatings` trigger. This is r1 ST-7's "unique perfect matching"
requirement, stated operationally.

### ST2-5 — Minor — the `sortedmulti` group's place in step (3) is ambiguous

"Slots whose permutation cannot change any script (all members of one
`sortedmulti` …) are one group and need no order" can be read as (a) the
group is excluded from step (3), or (b) step (3) still assigns keys by
ascending `@i` and only the `create`/`upgrade` comparison ignores permutation
within the group. For r1's example `wsh(or_d(sortedmulti(2,@0,@1,@2),and_v(v:pk(@3),after(H))))`
with all four at one origin, reading (a) leaves undecided which three keys go
to the group and which to `@3`; reading (b) is deterministic (the highest key
takes `@3`). State (b). Also define "cannot change any script" as "every
occurrence of each member placeholder is inside that one sorted group", so the
parenthetical is not taken as the test (moot under current admission, which
forbids reuse, but it keeps the rule correct if admission changes).

### ST2-6 — Minor — heirs using `member`/`address` must hand-derive the rule's bindings

`member` and `address` now require every key as `@i=<mk1>`; only `export`
seats unbound keys by the rule, and only `--try-seatings` prints binding
lists. An heir holding only plates who has found funds with the default
`export` (the ordinary path) must work out which plate is `@0` by hand, by
comparing fingerprints or 33-byte pubkeys, before `member --for-spend` or
`--as policy`. It does not block recovery (the rule is public and
`--try-seatings` prints lists) and a wrong guess yields a wrong-wallet
descriptor, not a spend of wrong funds — but that is exactly the guess the
rule exists to remove. Fix: have `export` (default mode) print the rule's
`@i=` binding list next to the set id, or let `member`/`address` accept unbound
keys when given `--seat-by-rule`, printing the resulting list. Owner-side
verbs can keep requiring explicit bindings.
