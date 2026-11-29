# Review r265: spec fold "Journeys round 8 build: final review A"

Diff reviewed: `git diff 9e0f0f87 e4ba1b26` (branch `claude/spec-thread-4-vlz8ap`): `design/SPEC_refugium_mr1.md` and `design/FOLLOWUPS.md`.
Source review: `whole-diff-mr-JF8-final-A.md` (branch `claude/project-thread-o0042a`). Build read at `d8d97828`: `create.rs`, `create/uprun.rs`, `mr-codec/src/seating.rs`, `plates.rs`, `upgrade.rs`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

Checked and sound, not reported further:
- The I-1 repro (DEAD, seat @0's seed, no binding) and U3 (unkeyed @1, record rewritten `[deadbeef/…]`, seed) are now refused before any line is printed. Followed, the route with the same seeds (passphrase included) gives an md1 that issues, and the U3 ending removes the binding the new md1 would refuse.
- `00000000` seats are left uncompared and kept in the route (Q38).
- An md1 without the TLV gets `create`'s warning, and the card carries the seed's fingerprint (`card_fps` falls to `letters.fingerprints`).
- `--no-fingerprints` on a TLV md1 still keeps the md1's fingerprints (`card_fps` at d8d97828 L2432 to L2436), so the refusal there rejects no card that would have been right.
- A seed without its passphrase never matches, so it is no trigger.
- R8-1: the seat is decided by derivation, not by letter.
- I-2's tail, its branch conditions and its convergence with two mistyped seats.
- Every new line citation:
  - Spec: L10460 to L10494, L14029 to L14032, L19993 to L20012, L20025 to L20030.
  - Build: `create.rs` L2377, L2432 to L2436; `uprun.rs` L257; `plates.rs` L1112, L1146 to L1153; `seating.rs` L5245 to L5256, L5264; `upgrade.rs` L378; `m9_guard.rs` `every_error`.

## Critical

None.

## Important

### I-1. §5c's "Not compared: … a seed whose fingerprint is another seat's" reads as scoping the new `upgrade` refusal, which leaves the I-1 card issued when one seed fills two seats or two seats' fingerprints are swapped

**Location.** §5c *A seed that disproves a declared fingerprint*:
- L10456 to L10459: "Not compared: seeds alone on an unkeyed card with fingerprints (…), and a seed whose fingerprint is another seat's."
- The new sentence follows in the same paragraph, L10468 onward: "When the md1 declares it, `upgrade` refuses, …".
- §7 `upgrade` L20025 to L20030 restates the refusal with no exclusion, and so does the build impact ("refuse when a seat's `letters.fingerprints` … differs from `md1.fingerprint(i)`").

**Problem.**
- The paragraph's exclusion is stated for the rule as a whole ("Wherever a given seed … derives a seat's key … the two master fingerprints are compared"). The new `upgrade` refusal is an instance of that comparison, placed after the exclusion with nothing to lift it.
- A build that follows §5c as written skips any seat where the seed's fingerprint is one the md1 declares for another seat. That is the I-1 outcome again: exit 0, a card declaring <C>, and kit plate commands minting <C>.
- §7 and the build impact say the opposite. This is a normative contradiction inside the fold.

**Evidence.** Two inputs, each reachable through the mixed-md1 route's hand-typed FP_i:

(a) One seed in two seats.
- A keyed md1 has seats @0 and @1 at different origin paths, both from seed S (fingerprint F).
- The md1 declares F at @0 (right) and C at @1 (a typo).
- `upgrade --seeds S` runs. `create_letters` matches S at both seats (d8d97828 `seating.rs` L5233 to L5267, per seat, first seed that derives the key).
- Under §5c's exclusion, @1 is not compared, because F is @0's fingerprint.
- The card declares C at @1, and S's signer cannot sign for @1. This is the "same seed in several seats" case the fold's own §4 entry says one re-encode serves.

(b) Two seats' fingerprints swapped.
- The md1 declares FB at @0 and FA at @1, with seeds A and B both given.
- Each seed's fingerprint is "another seat's", so nothing is compared.
- The card is issued with both seats' fingerprints wrong.

The seed proves its fingerprint in both cases, since it derives the seat's key with its own passphrase. Refusing here rejects no legitimate input.

**Fix text.**
- In §5c, change "Not compared: seeds alone …, and a seed whose fingerprint is another seat's." to: "Not compared, outside `upgrade`: seeds alone …, and a seed whose fingerprint is another seat's (`upgrade` compares every seat whose key a given seed derives, below)."
- In the new sentence, after "at a seat the md1 keys or not", add: ", a seed whose fingerprint the md1 declares for another seat included (one seed in two seats, or two seats' fingerprints swapped)".
- Build impact (1), add a test: one seed deriving two seats' keys, the md1 declaring the right fingerprint at one and a wrong one at the other, refused at the wrong one. Add a second test: two seeds whose seats' fingerprints the md1 swaps, refused, the route giving each seat its seed's fingerprint, then issued.

### I-2. At the hot seat, a wrong md1 fingerprint is still refused with advice that cannot be followed, and the fold's new claim that "each refusal print[s] this route again" is false there

**Location.**
- §5c *Fingerprints on every card*, L14029 to L14032 (new): "a wrong fingerprint given there is refused at the seat's binding, at a seat the md1 keys or not, or by a given seed that derives the seat's key, … each refusal printing this route again".
- §5c *A seed that disproves a declared fingerprint*: its scope, "Wherever a given seed, or the hot seat's derived child, derives a seat's key", and its new `upgrade` sentence, "at a seat the md1 keys or not".
- §7 `upgrade` *The hot seat against the md1*, L20031 onward: "…, or, by the md1's declared fingerprint, '`@i`, the hot seat: the md1 card declares master fingerprint F, and hot child … has G: …' with the same advice".
- Build: d8d97828 `uprun.rs` `hot_seat_check` L519 to L554, called from `create.rs` before `create_letters`.

**Problem.**
- Take an md1 that keys the hot seat with the hot child's xpub, whose declared fingerprint F is wrong: for example FP_i mistyped for the hot seat while following the mixed-md1 route.
- The key check passes. The child is then proven to be the md1 wallet's child.
- The fingerprint check refuses with "`upgrade` keeps the md1's keys, so the hot child must be the one the md1's wallet holds (check `--hot-child`, the history inputs and seed <L>'s passphrase)". Every one of those inputs is already right, so the advice cannot succeed. This is a dead end with no route.
- §5c's paragraph, which covers the derived child, now also prescribes a refusal with the md route for "a seat the md1 keys or not". So two texts are prescribed for the same input.
- The new *Fingerprints on every card* parenthetical promises that the route is printed again. That misleads the build: `hot_seat_check` fires first and prints no route.
- This is the derived-child form of review A's I-1, which the fold closes for given seeds only.

**Evidence.**
- `hot_seat_check` compares `keyed_xpub` (passes), then `md1.fingerprint(i)` against `have`, the child's fingerprint, and returns the advice above. Nothing reaches `md_route`.
- The rerun with the same inputs gives the same refusal.

**Fix text.** In §7 *The hot seat against the md1*, after "with the same advice", add:

"At a hot seat the md1 keys whose xpub is the child's key, a declared fingerprint F other than `00000000` that differs from the child's G is refused with §5c's text (*A seed that disproves a declared fingerprint*): 'seat @<i>, the hot seat: hot child <len>/<i> of seed <L>, which derives its key, has master fingerprint G, but the md1 card declares F for it: the md1 was encoded with a wrong one, …: re-encode it, giving G for seat @<i> and every other seat its declared fingerprint: <the md route>'. From a public record, 'the record of hot child …, whose key is the md1's, carries G'. The key proves the child, so the 'check `--hot-child`' advice is kept only where the md1 does not key the hot seat. There it gains the branch '; if the hot child's signer shows G and this is the child the md1's wallet holds, the md1 was encoded with a wrong one: re-encode it, giving G for seat @<i> and every other seat its declared fingerprint: <the md route>' (*default*, review r265 I-2)."

Further changes:
- In §5c's L14029 to L14032 parenthetical, add "or at the hot seat by its child's fingerprint" to the list of refusals that print the route.
- Build impact (1) gains `uprun.rs` `hot_seat_check` (L519 to L554), taking `md_route`. Test: a keyed hot seat with a wrong declared fingerprint, refused with the route, then followed and issued with the same `--hot-child` inputs.

r265: C/I = 0/2
