# Review r266: spec fold "Journeys round 8 build: final review A", with r265 folded

Diff reviewed: `git diff 9e0f0f87 d8f9c8fb` (branch `claude/spec-thread-4-vlz8ap`). The r265 fold itself is `e4ba1b26..d8f9c8fb`.
Build read at `d8d97828`: `create.rs`, `create/uprun.rs`, `mr-codec/src/seating.rs`, `plates.rs`, `upgrade.rs`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

## r265 items

- **r265 I-1: fixed.** §5c L10488 to L10493 now reads "Not compared, outside `upgrade`: …", and the refusal sentence names "a seed whose fingerprint the md1 declares for another seat included". This holds when the seed derives every seat involved: one seed in two seats, or a swap with both seeds given. The case of a swap, or of one fingerprint copied from another seat, with only one seed given is not reached by this refusal; see I-1 below.
- **r265 I-2: fixed for the derived child.**
  - Keyed hot seat: §7 L20083 to L20106 gives §5c's text with the md route. G is the BIP-85 child seed's master fingerprint, which the key proves. Once re-encoded, the same `--hot-child` inputs pass `hot_seat_check`'s two tests.
  - Unkeyed hot seat: the form gains the branch. A wrong child that takes it is still caught by the witness and the (0, 0) proof, so it gives no wrong card.
  - The L14067 to L14071 claim now holds.
  - The public-record form is not sound as written; see I-2 below.
- **Heir-held hot path:** nothing new. The kit's hot-seat plates are minted after the refusal, with the declared fingerprint (G once re-encoded), and the heir's seating rule compares that value.
- **Citations:**
  - The §4 entry's spec lines are accurate: L10488 to L10493, L10494 to L10532, L14067 to L14071, L20032 to L20051, L20064 to L20069, L20083 to L20106.
  - So are the build lines: `hot_seat_check` L519 to L554, and the rest as checked in r265.
- **Every other lens of r265 rechecked:** no new finding.

## Critical

None.

## Important

### I-1. With one seed given, a fingerprint swapped or copied from another seat never reaches the new refusal: §7 *Keys*' "has seat @<i>'s fingerprint" refusal fires first, with advice that cannot be followed

**Location.**
- §7 `upgrade` *Keys*, L19971 onward: "seed <n> (letter <L>, fp <fp>) has seat @<i>'s fingerprint, but its key at <path> is not the md1's key for that seat: the md1 was made from a key at another path, or with another passphrase than the seed was given; `upgrade` keeps the md1's keys, so check the seed and its passphrase, and that this md1 is the wallet the seed belongs to".
- §7 `create` L18362 to L18369 runs this "before the letter checks", which is before the new refusal ("once the letters are known").
- Build: d8d97828 `seating.rs` L5270 to L5294 (`SeedKeyOtherPath`, inside `create_letters`, ahead of the caller's new check).
- The fold's §4 entry, item (3), claims "two seats' fingerprints swapped" are covered.

**Problem.**
- Take a keyed md1 where seat @1 (seed B's key) declares FA, which is seed A's fingerprint, by a swap or by FP_0 copied into FP_1 while following the mixed-md1 route. Run `upgrade` with only seed A, and no binding at @1 (a keyed seat needs none).
- A derives @0's key, so `by_seed[0]` is set. @1 is filled by no seed, and A's fingerprint equals @1's declared one.
- `SeedKeyOtherPath` refuses with the advice above. The seed, its passphrase and the wallet are all right, so the advice cannot succeed, and the rerun is refused alike.
- The md route is never printed, and neither is the new refusal (in a swap, A also disproves @0's FB, but that check comes later).
- An unkeyed @1 escapes this, because its binding is checked first (I-2's tail). A keyed @1 bound to B's true record gets PR 69 (4)'s refusal and route. So the dead end is the keyed seat with no binding, the case the fold's swap claim names.

**Evidence.**
- At d8d97828, `create_letters` (`seating.rs`) sets `by_seed` per seat in its first loop. The second loop runs only over seats with no `by_seed`, and returns `Error::SeedKeyOtherPath` when `seeds.iter().find(|s| s.master_fingerprint() == fp)` matches, with `md1_key: true` for a keyed seat.
- The build impact puts the new refusal "after `create_letters`".

**Fix text.**
- In §7 `upgrade` *Keys*, after that refusal's text, add:

  "(where seed <n> derives no seat's key). Where it derives another seat @<k>'s key, the md1's fingerprint for seat @<i> may be the wrong one, so the refusal reads instead: 'seed <n> (letter <L>, fp <fp>) has seat @<i>'s fingerprint, but it derives seat @<k>'s key, not seat @<i>'s: if seat @<i>'s signer shows another master fingerprint, the md1 was encoded with a wrong one for seat @<i>: re-encode it, giving seat @<i> the master fingerprint its signer shows (FP_<i>) and every other seat its declared fingerprint: <the md route>; if it shows <fp>, the md1's key for seat @<i> was made at another path or with another passphrase: check that this md1 is the wallet the seed belongs to'. The route is §5c's, with FP_<i> left as a placeholder, and with <fp> for seat @<k> as well where seed <n> also disproves seat @<k>'s declared fingerprint (*default*, review r266 I-1: in a swap, or a fingerprint copied from another seat, with one seed given, the old text's every input was right and the rerun was refused alike)."

- In §7 `create` L18362 to L18369's ordering, carve out `upgrade`: "(in `upgrade`, where the seed derives another seat's key, the text of §7 `upgrade` *Keys*)".
- Build impact (1) gains `seating.rs` `SeedKeyOtherPath` (L5270 to L5294).
- Tests:
  - A keyed md1 with @0's and @1's fingerprints swapped, only seed A given, refused with the route. The route is followed with FP_1 from B's record, then the run issues.
  - The same with FP_0 copied into FP_1.
- Item (3) of the §4 entry should say "two seats' fingerprints swapped, both seeds given; with one, §7 *Keys*".

### I-2. The public-record hot child form asserts that the md1 is wrong on evidence that is only a record, so following it can re-encode a wrong fingerprint into the md1

**Location.** §7 `upgrade` *The hot seat against the md1*, L20094 to L20096: "from a public record, 'the record of hot child <len>/<i> of seed <L>, whose key is the md1's, carries G' in place of 'hot child … has master fingerprint G'". The rest of the text keeps "the md1 was encoded with a wrong one: … re-encode it, giving G".

**Problem.**
- From a record (§9 Q43), G is text in the `--hot-key` records, not a fingerprint `mr` derived. A matching key proves the child's key, not the fingerprint written beside it.
- So when the md1's F is right and the records carry a wrong G, the printed remedy is wrong. Check (e) passes such records, since it requires only one fingerprint across them: for example, records typed by hand from one mistyped value, rather than made by the app's `hot_public_record`.
- Followed, the remedy re-encodes G into the md1. The rerun passes both of `hot_seat_check`'s tests (the key, and record G against declared G). The card is issued declaring G at the hot seat, where the hot child's signer shows F. That is a wrong card from printed advice.
- The rule the fold applies elsewhere to a record's fingerprint is the two-branch text: PR 69 (4) at a keyed seat, and I-2 of review A at an unkeyed seat ("if <F> is the master fingerprint seat @i's signer shows …; if it is not, the record was copied wrong"). The fold's own rationale, "the key proves the child, so G is what its signer shows", holds for the derived child only.

**Evidence.**
- d8d97828 `create.rs` L2302 to L2310 passes `h.child_fp()` and `h.record.is_some()` to `hot_seat_check`. From a record, `child_fp` is the records' fingerprint.
- §7 `create` *Minting from the hot child's public record*, check (e), L15719 to L15722, checks only that the records agree with each other.

**Fix text.** Replace the record form with:

"from a public record, 'seat @<i>, the hot seat: the records of hot child <len>/<i> of seed <L>, whose key is the md1's, carry master fingerprint G, but the md1 card declares F for it: if G is the master fingerprint the hot child's signer shows, the md1 was encoded with a wrong one, …: re-encode it, giving G for seat @<i> and every other seat its declared fingerprint: <the md route>; if it is not, the records were copied wrong: export them again from the child on its signer' (*default*, review r266 I-2: a record's fingerprint is not proven by its key, as at a bound seat, PR 69 (4))."

Also add a build-impact test: records carrying a wrong G against an md1 declaring the right F, refused with the two-branch text, then followed with re-exported records and issued with F.

r266: C/I = 0/2
