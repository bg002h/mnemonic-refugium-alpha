# Review r267: spec fold "Journeys round 8 build: final review A", with r265 and r266 folded

Diff reviewed: `git diff 9e0f0f87 cfed1647` (branch `claude/spec-thread-4-vlz8ap`). The r266 fold itself is `d8f9c8fb..cfed1647`.
Build read at `d8d97828`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

## r266 items

**r266 I-1: fixed.**
- §7 `upgrade` *Keys* L20009 to L20033 gives `SeedKeyOtherPath` the two-branch text where the seed derives another seat @<k>'s key.
- §7 `create` L18400 to L18408 defers to it in `upgrade`.
- The swap with seed A only now converges. The route gives @0 FA (A disproves @0's FB) and @1 FP_1, taken from B's signer or record. The rerun matches A at @0, and nothing is left for `SeedKeyOtherPath`.
- The copy case (FP_0 copied into FP_1) also converges: @1 gets FP_1, and @0 keeps FA.
- The second branch covers the remaining reading: the same seed in both seats, with the md1's key for @i made at another path or with another passphrase.

**r266 I-2: fixed.**
- §7 L20140 to L20174: the public-record keyed hot-seat form now has both branches. With a right md1 and mistyped records, the user re-exports the records and the run issues with F. With a wrong md1, the route re-encodes G.

**Citations:** the §4 entry's lines are accurate: L10526 to L10531, L10532 to L10570, L14105 to L14109, L18400 to L18408, L20009 to L20033, L20089 to L20108, L20121 to L20126, L20140 to L20174. So are the new build pointers: `SeedKeyOtherPath` L5270 to L5294.

## Critical

None.

## Important

### I-1. At an unkeyed seat sharing an origin path with a keyed seat, a swapped fingerprint gets the kept "bind it `@<j>=`" text, which the keyed seat then refuses: a dead end in the swap case the fold now claims to cover

**Location.**
- §7 `upgrade` *Keys*, L20089 to L20108: the I-2 tail applies to a key whose <F> is "declared for no other seat at that path (the refusal then names that seat, errata E54 R4-11, as built)".
- The fold's §4 entry, item (2): "a key whose <F> another seat at the path declares keeps the 'bind it `@<j>=`' text, as built, since that names its seat".
- Build: d8d97828 `plates.rs` `check_satisfies_in` L1131 to L1142 ("…, which the card declares for seat @{other}: bind it `@{other}=`"), with no test of whether @other is keyed.

**Problem.** A partly keyed md1 (keyed seats are allowed with every seat in the TLV, since the mixed refusal concerns only the TLV) has the fingerprints of keyed seat @0 and unkeyed seat @1 swapped. Both seats are at one origin path, the usual multisig layout. The swap is the hand-typed FP_i slip of the mixed-md1 route that r265 and r266 addressed. So the md1 has:
- @0: A's key, declaring FB;
- @1: unkeyed, declaring FA.

The run goes:
1. `upgrade --keys @1=<B's record [FB/…]>` is refused at the binding check, before any seed is read: "… (the card declares fingerprint FA for it; record 1 carries fingerprint FB, which the card declares for seat @0: bind it `@0=`)".
2. Followed, `--keys @0=<B's record>` is refused by *Keys*' keyed-seat rule: "`@0`: the md1 card carries this seat's xpub, and <key> is another key: `upgrade` keeps the md1's keys".
3. The only binding that satisfies @1's slot is a key carrying FA, which is A's own record. That puts A's key at two seats, and it is refused by "every key is used once" or by the witness.

No text names the re-encode. Giving seeds changes nothing, because the binding check runs first. The advice fails when followed. This is the class of r265 I-1 and r266 I-1.

**Fix text.** In §7 `upgrade` *Keys*, after "declared for no other seat at that path (the refusal then names that seat, errata E54 R4-11, as built)", add:

", except where that seat @<j> is one the md1 keys with another xpub than this key. There 'bind it `@<j>=`' cannot be followed, and the refusal ends '(the md1 card declares fingerprint <C> for it, and this key carries <F>, which the md1 declares for seat @<j>, whose xpub the md1 carries and this key is not): if <F> is the master fingerprint seat @<i>'s signer shows, the md1's fingerprints were swapped or mistyped: re-encode it, giving <F> for seat @<i>, seat @<j> the master fingerprint its signer shows (FP_<j>), and every other seat its declared fingerprint: <the md route>; if it is not, the record was copied wrong: give it as the signer exports it', FP_<j> a placeholder as in *Keys*' 'has seat @<i>'s fingerprint' text (*default*, review r267 I-1: as built, 'bind it `@0=`' led to the keyed seat's 'another key' refusal, and nothing else satisfied the slot)."

Further changes:
- Item (2) of the §4 entry should read "… keeps the 'bind it' text, as built, where that seat is unkeyed or keyed with this key".
- Build impact (2): `check_satisfies_in` or its caller at `uprun.rs` L257 needs `md1.keyed_xpub(other)` for this test.
- Test: a partly keyed md1 with keyed @0 and unkeyed @1 at one path and their fingerprints swapped, B's true record bound at @1. It is refused with the route. The route is followed with FP_0 from A's signer, and the run issues.

r267: C/I = 0/1
