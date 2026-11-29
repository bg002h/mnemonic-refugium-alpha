Verdict: C0 I1 M1 N4

# Whole-diff review, JF7 round 7, r1, lens A (wrong-key and funds soundness)

Scope: `git diff origin/master...HEAD` (merge base a18bc665, head 4a84b306), with a focus on the R7-1 to R7-5 rules (spec §4 "Journeys round 7: wrong keys", §5c, §7; errata E57; FIXLIST-r7). Built with `CARGO_TARGET_DIR=/home/claude/target-revA`. Probes were scratch integration tests in a throwaway copy of the repo (since deleted) that used the repo's `m11_common`, `m13a_common` and `jf7_importants` fixtures. The repo is unchanged apart from this file. `jf7_importants`, `jf7_spec59`, `jf7_items`, `jf7_nits` and `jf7_s58` all pass at head (27 + 32 + 9 + 8 + 20).

## Critical

None.

## Important

### I-1. `verify --against` on a partly keyed card passes a forged md1 with the bare "verify: passed"

- **Severity:** Important. A wrong key is accepted with no signal, and the rule's own reasoning is violated. The code follows the spec's literal text, so the fix needs a spec change and a code change.
- **Where:**
  - `crates/mr-cli/src/verify.rs:340`, `Compared::qualification`: `if self.by_xpub > 0 || self.fp_only.is_empty() { return None; }`
  - `crates/mr-cli/src/verify.rs:269-275`: `fp_only` is collected but then ignored whenever any seat was compared by xpub.
  - Spec §7 `verify`, `design/SPEC_refugium_mr1.md` L18087-18096: "When **no seat was compared by xpub**, and a seat where one side carries an xpub was compared by fingerprint alone …".
- **Repro.** Sketch, run as a scratch test with the `jf7_importants` fixture helpers (`Fx`, `other`, `verify`, `mr`):
  ```rust
  let fx = Fx::new(MULTI).keyed(&[0]);          // mr card: xpub at @0, fingerprints at every seat
  let mut o = fx.clone();
  o.owners = (0..3u8).map(|i| if i == 0 { fx.owners[0].clone() }
                                else { other(i, "jf7-other-family") }).collect();
  let (mut d, _) = o.fully_keyed().descriptor(); // forged md1: right xpub at @0, another wallet's at @1, @2
  d.tlv.fingerprints = fx.descriptor().0.tlv.fingerprints.clone(); // stamped with the card's fingerprints
  let md1 = mr_codec::card::md1_card(&d).unwrap().strings.join(" ");
  mr(&verify(&fx, &["--against", &md1]));
  ```
  - **Observed:** exit 0, "(0, 0) matches the md1 card: … each seat's xpub where both carry one, else its fingerprint …", then the bare `verify: passed`.
    - The honest md1 gives exactly the same output.
    - The same forged md1 against the unkeyed card (`Fx::new(MULTI)`) gives the qualified "compared at seats @0, @1 and @2 by fingerprint only" line.
  - **Expected:** seats @1 and @2 carry an md1 xpub that only a fingerprint label "matched". By R7-1 ("a fingerprint beside an xpub is a label, so it ties no xpub", the spec's own reason for the fingerprint-only line), the pass must be qualified whether or not some other seat was compared by xpub.
- **Harm:** this is J8's `AG.UFP.forge` (one of F1's 116 cells), moved to a card with one keyed seat: partly keyed upgrades (UPK), or any card with a Pubkeys TLV entry for some seats. A user who runs `--against` to vet an md1 before importing or registering it gets the same pass for a forged md1 and the honest one. The forged md1's descriptor hands out another wallet's addresses.
- **Fix:**
  - **Spec:** drop "When no seat was compared by xpub" from the fingerprint-only rule. Print the line for the `fp_only` seats whenever there are any.
  - **Code:** `if self.fp_only.is_empty() { return None; }` after the template-only check.
  - **Test:** a row with `keyed(&[0])` and a forged md1 as above, ending "compared at seats @1 and @2 by fingerprint only …". The same row with the honest md1 should keep the qualification too, since the md1's xpubs at @1 and @2 are still unchecked.

## Minor

### M-1. The missing-seat refusal still offers a ready `mk encode` line that mints a plate from an unverified record, with the record's (possibly card-stamped) fingerprint

- **Severity:** Minor. This is pre-existing on master and not a regression. No funds risk remains, because a plate minted this way is untied and `member`/`address` still refuse it without a matching `--seat-check`. But it is the remedy shape that R7-1(c) removed elsewhere ("No remedy suggests stamping the card's fingerprint onto an unverified xpub").
- **Where:**
  - `crates/mr-codec/src/error.rs:3639-3641`: ", or mint it from the record: {mint}".
  - The mint value is built in `crates/mr-codec/src/seating.rs:4427` from `plates::keys_for_card`'s `mint_command(&k.xpub, k.fingerprint, …)` (`crates/mr-codec/src/plates.rs` `keys_for_card`; R7-12 only restricted it to seat paths).
- **Repro.** Mint the owner-heir preset with a hot seat:
  ```
  c13::Cr::preset("owner-heir").with(&["--delta-blocks","52560"]).roles(&["alice=creator:A","bob=heir:B"])
      .hot_seat(0).seeds_of(&[0,1]).with(&["--hot","@0","--hot-child","A:24","--first-hot-child","A"])
  ```
  Then run `mr address <card> --network testnet --height 1000000 --time 1900000000 --epoch 0 --slot 0 --index 0 --seeds <B> --keys "[10f7771b/270028'/1'/0']<attacker xpub>"`, where 10f7771b is the card's declared fingerprint for @0 and the xpub comes from an unrelated seed.
  - **Observed:** exit 1, "seat @0, letter C: no seed and no plate given (record 1 at its path confirms a seat a seed fills …) …, or mint it from the record: `mk encode --xpub <attacker xpub> --origin-fingerprint 10f7771b --origin-path "m/270028'/1'/0'" --policy-id-stub 0aeaa2ea`".
- **Expected:** no ready command that mints an unverified key with the card's fingerprint. At least, the comparison should come first, as the R7-1(c) texts now do: "compare its seat check with the seat holder's before minting". Better, mint only when the record's xpub is the card's (a keyed seat).
- **Fix:** gate `mint` on `card.keyed_xpub(seat) == Some(record xpub)`. Otherwise append the `plates::compare_text` route in place of the command.

## Nit

### N-1. A stale doc comment contradicts R7-1

`crates/mr-cli/src/seat.rs:154-155` (`card_fingerprints`) reads "since a record with the card's fingerprint is confirmed whatever xpub it holds". Since R7-1, such a record is untied ("filled", refused in `member`/`address`), never confirmed. The code is right; the reason the comment gives is not. Suggest: "since a fingerprint ties no xpub (R7-1), none is offered at an unkeyed seat".

### N-2. A duplicated attribute

`crates/mr-cli/src/export.rs:2314-2315` has `#[allow(clippy::too_many_arguments)]` twice on `fn seatings` (added in this diff).

### N-3. `verify`'s parentage form drops the `--against` qualification

`crates/mr-cli/src/verify.rs:514` keeps only `check_against(..)?.0`. On `verify --hot-record … --against <md1>`, the R7-5 template-only and fingerprint-only qualifications are therefore never printed. The run still prints "(0, 0) matches the md1 card: …" and then ends "verify: passed for hot child …'s parentage".

That pass line is scoped to parentage, so the effect is small. Either print the qualification as a warning there, or state in §7 that the parentage form does not qualify.

### N-4. `member`/`address` silently ignore a record that carries the seat's fingerprint and another xpub at a seat a seed fills; `verify` refuses it

Repro: `Fx::new(MULTI)`, `--seeds <owner0>,<owner1> --keys "[<card fp @1>/<path @1>]<stranger xpub>" <plate 2> --seat-check <honest @2 value>`. `member` and `address` exit 0 with nothing about the record. `verify` refuses it: "seed 2 and record 1 have the same master fingerprint 59ead534 but give different keys …".

The seed's key is used, so no wrong key reaches the output. This is R7-4's class at a seed-filled seat. It is distinct from the plate-filled half that recheck-mr-JF7-nits-r1 M1 settled as documented: this record is a different key, not a repeat. Low priority. Either refuse as `verify` does, or name it in the manual's `--keys` record row.

## Verified (no finding)

**Rule 1: a fingerprint confirms a seed, never a plate's or record's xpub.**
- `Seating::retie` (`seating.rs:1436-1462`) marks every `Filler::Key` seat untied unless:
  - the card keys it;
  - a funded witness confirms it;
  - a given seed agreed with it (not rebound).
- Every `seed_seats` entry is gated on `same_key` of the seed's derived xpub (`seating.rs` L2294, 2313, 2680-2695, 3027, 3099, 3137) or on the seed filling the seat itself. A fingerprint alone never adds one.
- `untied_possible_seats` (`seating.rs:717`) is now every unkeyed seat.
- `member`/`address` refuse any untied seat after the values are applied (`seat.rs:760`). `member`, `address`, `--as policy` and `--as md1` all go through `seat::run`, the single seating call in `member.rs:249` and `address.rs:226`.
- Probes:
  - **Fingerprinted multi:** a stamped plate gives `verify` "passed, but seat @1 is only filled", and `member` refuses it.
  - **Liana `tr(UNSPENDABLE(liana),…)` and `tr(@0,…)`:** a stamped plate at @1 is refused without values and refused by its key half with the honest values. The honest plates with values pass.
  - **Hot owner-heir card:** a forged hot plate or record at @0 is untied in `verify` and refused in `member`.
  - **Same-seed card:** refused with "same master fingerprint but … different keys".
  - **Wrong seed plus stamped plate:** refused.
  - **`export` and `member --for-spend`:** a stamped plate prints "filled by plate 2, sc:… (nothing on this card ties …)" and never "confirmed". A seed-agreeing seat keeps "confirmed by plate 1", which is correct.
- **Attacker-supplied values over the forged run** tie the seats (`t8 member forged values`, exit 0). This is the documented "whoever holds the other seats' keys can compute a value" limit (§9 Q48), not a finding.

**Rule 2: kit notes give a seat-check value for every unkeyed seat the kit holds no seed for.**
- `kits.rs` `seat_check_values` reads `card.untied_possible`, which is now every unkeyed seat, and filters the held seats (the hot seat by parent or child).
- Create probe, hot owner-heir: alice's kit gives @1, and bob's bag sheet gives @0.
- Every `KitCard` seat gets its xpub at `create.rs:2734`, so `seat_checks()` is never `None` on a `create` run.

**Rule 3: the seat-check value.**
- **Construction.** `render.rs:589-618`: key half = SHA-256("mr1/sc-key" ‖ set id ‖ i ‖ cc_i ‖ key_i)[..8], wallet half = SHA-256("mr1/sc-wallet" ‖ set id ‖ i ‖ n ‖ (cc_j ‖ key_j)…)[..8], in lower-case hex, 8 groups of 4, key half first.
- **Vectors.** Independently recomputed in Python (hashlib plus my own secp256k1 and BIP 32 master derivation; no repo code). They give the spec's three vectors exactly: `sc:fe28-2294-e1d5-c4f0-146d-9d55-9651-902f`, `sc:5d5a-945b-d8e7-459d-a7ff-0c47-ac45-da99`, `sc:47a4-fda6-7e26-fb8d-ae6a-0285-b6d3-94f9`.
- **Key-half compare.** `key_half` (`seatcheck.rs`, `get(3..22)`) is the first four groups of the normalized form.
- **20-hex former form.** Refused when it names a given card, before the shared-prefix refusal (`seatcheck.rs` `resolve`); otherwise warned and ignored.
- **`export`'s multi-candidate path.**
  - Drops differing candidates and refuses only when none is left.
  - Gives `LEAVE_OUT` only when every dropped candidate differed in a key half, and the forged-key ending otherwise.
  - A single candidate uses the per-half texts.
- **Probe, NF shared-path card with `--try-seatings` and the values:** "5 of 6 candidate seatings dropped", and the right seating emits.

**Rule 4: conflicting fingerprints.**
- A record at a seed-filled seat with the seed's key and another fingerprint is refused in `member` ("conflicting fingerprint"), through `finish`'s first loop.
- Keyed-seat records are checked in the new confirmer loop (`seating.rs:2575-2600`).
- The plate-filled-seat case is silent by documented design (recheck-mr-JF7-nits-r1 M1, folded in the manual and E57). It is not re-raised.

**Printed commands and secrets.**
- No `$(`, heredoc or `<placeholder>` in any added string literal in `crates/*/src`.
- No added code prints seed words or an xprv.
- Spend and rerun lines use `SEED_1`, `THEIR_OWN_SEED`, `MR1_CARD` and similar.

**Panics from user input.**
- `seatcheck::parse`: the slicing is on ASCII boundaries or guarded by `get`.
- `seat_check_over`'s index is always `< n`.
- `off_seat_note`'s slices are guarded by the equal-length check.
- `check_plate_strings` and `parse_record_in` (R7-9) have no `unwrap`.
- `off_path_bindings` now uses `checked_sub` and `get`.
- The new `parse_*` value parsers return errors.
