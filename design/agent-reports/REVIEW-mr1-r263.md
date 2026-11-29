# REVIEW-mr1-r263: spec fold "Journeys round 8 build: Parts C and D" (after r262)

- Diff: `git diff c7be00c5 0093d4e4` (design/SPEC_refugium_mr1.md,
  design/FOLLOWUPS.md), branch `claude/spec-thread-4-vlz8ap`, head
  `0093d4e4`. Line numbers are at `0093d4e4`.
- Build checked: `claude/project-thread-o0042a` at `8dfd13b4`, read with
  `git show`. md-cli 0.20.3: descriptor-mnemonic `9ec3610`.
- Scope, under the owner's ruling (2026-10-06 21:25 UTC): Critical and
  Important only. Minors and Nits are not listed.
- Lenses: run what you print, the keyed-seat fingerprint refusal, the
  parentage passphrase warning, consistency with the rulings, and
  citations.
- Method: read only. Nothing was run. The findings come from the spec,
  the build source and the md-cli source.

## r262 Importants: are they fixed?

- **I-1: fixed in §5c and §6, with a regression in §6.** §5c (L12201 to
  L12213, L12229 to L12247) prints the `00000000` record whatever the
  kit's values, and prints `--keys` for every kit at such a seat. §6
  (L16956 to L16965) does the same. The build supports the remedy:
  - `seating.rs` `declared_fp_check` (L3414 to L3427) passes a seed
    against a declared `00000000`;
  - the seed is then marked used (L3246 to L3261), so it is not
    refused as an extra seed.

  The §6 version adds a new failure, reported as I-3 below. The move
  part of r262 I-1 is deferred with ST-C9. The deferral text in
  `mr-jf8-cd-deferred-minors` describes it accurately.
- **I-2: fixed.** TEMPLATE is now double-quoted, and the origin is
  written after `@i` without `m/` and without the bracket. md-cli
  `parse/template.rs` (L155 to L273) accepts `@0/48'/0'/0'/2'/<0;1>/*`.
  The route's XPUB source is a separate problem, reported as I-1 below.
- **I-3: fixed.** The carve-out (L19824 to L19829) checks a key with no
  fingerprint, or with `00000000`, by its xpub alone. Build impact (4)
  no longer goes through `satisfies`.
- **I-4: fixed.** The route is printed in full, with each FP_i filled
  in. The fix leaves a gap at a keyed `00000000` seat, reported as I-2
  below.
- **I-5: deferred** under "Defer both", with ST-C9. The deferral text
  names the dead end accurately, and this review does not raise it
  again.

## Important

### I-1: The md route takes XPUB_i from `md descriptor MD1_STRINGS`, which prints mainnet xpubs that `md encode --network <md-net>` refuses on any test network

Location: §5c *Fingerprints on every card*, L13836 to L13839 ("XPUB_i
the xpub the md1 carries for seat @i (`md descriptor MD1_STRINGS`
prints them; …)"). The same route is printed in full by §7 `upgrade`'s
keyed-seat refusal (L19806 to L19811) and named by status entry items
(4) and (5), build impact (4) and (5), and FOLLOWUPS
`mr-jf8-cd-spec-items` (4) and (5).

Problem: the route runs `md encode "TEMPLATE" --key @0=XPUB_0 …
--network <md-net>`, with <md-net> being the run's network. XPUB_i
comes from `md descriptor MD1_STRINGS`, which is printed with no
`--network`. Followed on a testnet, signet or regtest card, the route
fails:

- md-cli 0.20.3 `main.rs` `Descriptor` declares `#[arg(long,
  value_enum, default_value_t = CliNetwork::Mainnet)] network`, so
  `md descriptor` without `--network` prints mainnet xpubs.
- md-codec renders a key's version bytes for that network
  (`to_miniscript.rs` `to_miniscript_descriptor_with_network`, L90 to
  L110). The md1 itself stores no network.
- `md encode --network testnet --key @0=xpub…` is then refused by
  `parse/keys.rs` `parse_key` (L81 to L100): "expected testnet xpub
  version 043587CF, got 0488B21E".

The spec itself prints `md descriptor <md1 strings> --network <N>`
elsewhere (§4 `member --as md1`, L10711 and L10729). The build runs on
testnet (§5c test vector: "the build runs it on testnet at
`m/48'/1'/0'/2'`"). This is printed advice that fails when followed.

The keyed-seat refusal is also printed on a partly keyed md1, and there
the same source fails another way. `md descriptor` refuses an md1 that
keys only some seats ("missing xpub for @<i>; …", as the spec records
at L12725 to L12726), so XPUB_i has no source at all. M-7, which is
deferred, covers only the per-seat wording.

Fix: `mr` holds the md1 and knows the run's network, so it fills in
XPUB_i itself, as it already fills in FP_i. At L13836 ff., write:

> XPUB_i the xpub the md1 carries for seat @i, filled in by `mr` for
> the run's network (no `--key` for a seat the md1 does not key)

Alternatively, keep the md source but add the flag:

> (`md descriptor MD1_STRINGS --network <md-net>` prints them on an md1
> that keys every seat)

With the alternative, a partly keyed md1 still needs `mr` to fill in
the keys. Apply the change to items (4) and (5), build impact (4) and
(5), and FOLLOWUPS (4) and (5). Run build impact (5)'s `sh -c` test on
testnet as well as mainnet.

### I-2: At a keyed seat the md1 declares `00000000` for, a key with its real fingerprint matches both endings of the binding refusal, and the keyed ending says to replace `00000000` in the md1

Location: §7 `upgrade` *Keys*, L19790 to L19829. Status entry item (4)
(L7856 to L7866), build impact (4) (L7954 to L7963), FOLLOWUPS
`mr-jf8-cd-spec-items` (4).

Problem: the binding check now has two conditional endings:

- (a) "at a seat the md1 declares `00000000` for": "(the card declares
  fingerprint 00000000 for it): give it as `[00000000/<path>]XPUB` …";
- (b) "at a keyed seat whose declared fingerprint <C> differs from a
  fingerprint <F> the key carries, <F> present and not `00000000`": "…
  if <F> is the master fingerprint seat @i's signer shows, the md1 was
  encoded with a wrong one … re-encode it, giving <F> for seat @i …".

Condition (b) does not exclude <C> = `00000000`. Take a keyed seat that
an md1 declares `00000000` for, for privacy (§9 Q38), and bind it to
the co-signer's ordinary mk1 plate or device record, which carries the
real <F>. Both conditions hold. The spec gives two different endings
and two opposite remedies:

- (a) says to rewrite the key with `00000000`;
- (b) says the md1 is wrong and should be re-encoded with the real
  fingerprint.

Build impact (4) implements (b), since it compares any carried <F>
other than absent or `00000000`. So the build tells a holder that a
deliberate `00000000` is "a wrong one" and routes them to put the
seat's master fingerprint into a new md1. The privacy choice is undone
and the md1 changes.

This also contradicts the spec's own scope and the build:

- §7 `upgrade` applies §4's rule "for every seat the md1 does not key"
  (L19767 to L19768);
- §2 says a declared `00000000` is "no fingerprint" in `mr`'s own
  tests (L8640 to L8646);
- as built, a keyed seat is outside the binding check (`uprun.rs` L195
  `ruled`), so this input issues today, and the fold adds a refusal of
  a legitimate key.

Fix (L19800 ff.):

> and at a keyed seat whose declared fingerprint <C>, not `00000000`,
> differs from a fingerprint <F> the key carries, <F> present and not
> `00000000`, ends "…"

After "…checked by its xpub alone, as before", add:

> , and so is any key at a keyed seat the md1 declares `00000000` for
> (the card keeps that value; the seat is seated by its xpub, step
> (a0))

Make the same change in item (4), build impact (4) ("present and not
`00000000`, at a seat whose declared fingerprint is not `00000000`")
and FOLLOWUPS (4). Add a build-impact test: a keyed seat the md1
declares `00000000` for, bound to the co-signer's plate with its real
origin fingerprint, is issued and the card keeps `00000000`.

### I-3: §6's closing line for co-signers is one shared line, and the `00000000` record printed there is refused for every other co-signer who follows it

Location: §6 *Unengraved sets*, L16956 to L16965 ("but at a seat the
card declares `00000000` for, printed whatever the kit's values and in
§5c's form for it, `"[00000000/<path>]XPUB"` with its gloss, here and
in the passphrase line below"). Status entry item (2) (L7779 to
L7788), build impact (2) (`guard.rs` `unengraved_lines`, L2948 to
L2956), FOLLOWUPS `mr-jf8-cd-spec-items` (2).

Problem: §5c's "seat map unverified" line is printed per seat, so
<path> and the record form belong to one seat. §6's line is different.
"each co-signer, and each heir whose card is open, runs `mr verify
MR1_CARD … --seeds THEIR_OWN_SEED --keys THEIR_KIT_MK1_PLATES
"THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`" is one line for every
such holder. The build prints it once, with one `device_record` switch
(`guard.rs` L2946 to L2956).

The fold puts the `00000000` form "here", in place of
"THEIR_DEVICE_RECORD". Take a card that declares `00000000` for
co-signer B's seat and a real fingerprint for co-signer C's seat. This
is not a mixed md1, and `create` can mint it from B's `00000000` record
with a warning. The shared line then tells C to give
`"[00000000/<path>]XPUB"` with C's own xpub. Under BIP 48 the seats
share <path>, so the record sits at C's seat. `verify` is not a
recovery verb, so `seating.rs` `fingerprint_differs` (L3468 to L3488)
refuses it: "… carries fingerprint 00000000, but the card declares
<C's fp>: conflicting fingerprint".

Before the fold, C giving their real device record passed. The fold
turns a passing line into a refusal for every holder but B. The
reverse choice fails B, since their device record is refused at the
`00000000` seat, as I-1 of the prescription check showed. One shared
placeholder cannot serve both holders, and the text does not say which
form wins.

Fix (L16960 ff.), replacing "but at a seat the card declares
`00000000` for, printed whatever the kit's values and in §5c's form for
it, `"[00000000/<path>]XPUB"` with its gloss, here and in the
passphrase line below":

> and, for each seat the card declares `00000000` for that a
> co-signer's or an open heir's seed fills, a line of its own after it,
> "the holder of seat @<i>'s seed gives, in place of
> THEIR_DEVICE_RECORD and whatever their kit's values,
> `"[00000000/<path>]XPUB"`, XPUB the xpub their signer exports at
> <path>, the record written with 00000000 in place of its fingerprint,
> as the card declares", and in the passphrase line below the same form
> for such a seat (*default*, not yet built, review r262 I-1, r263 I-3:
> no seed and no kit value fills such a seat, §4 step (1), and the
> shared line serves holders of other seats, whose record with
> `00000000` is refused as a conflicting fingerprint)

In build impact (2), make `unengraved_lines` print that per-seat line
and leave the shared line's `device_record` switch as it is. Add a test:
on a card with one `00000000` co-signer seat and one co-signer seat
with a real fingerprint, each holder follows their own line, exit 0.

## Checked and found sound

- The "Cited by § and line" ranges of the new entry (23 ranges, and the
  ST-C7 erratum target L7272) all point at the text they name. Of the
  726 line citations renumbered in earlier entries, every one whose
  target line is unchanged maps exactly from `c7be00c5` to `0093d4e4`.
  The 12 whose target line was itself edited by the fold were checked by
  hand and are consistent.
- The build citations at `8dfd13b4` land on what they name: `error.rs`
  L1615/L1617, L3599, L3779; `seating.rs` L5168, L5550, L1844;
  `kits.rs` L2697, L2778, L2330 to L2336, L3450 to L3453; `guard.rs`
  L2867, L2948 to L2956, L3088; `uprun.rs` L195, L208 to L210, L233 to
  L241; `plates.rs` L1109, L1119 to L1123, and `satisfies` at L1096
  (cited as from L1095, its doc comment); `create.rs` L2458, L2941 to
  L2950; `upgrade.rs` `admit` L279; `parentage.rs` L368 to L385, L676
  to L691; `sibling.rs` L1510, L1534 to L1536; `seat.rs` L791;
  `verify.rs` L722; `history.rs` L1313; `member.rs` L726 to L730.
- The keyed-seat refusal cannot be used to accept a wrong key. The xpub
  check runs first, and the refusal and its carve-out decide only a
  fingerprint. Dropping the binding issues a card that declares <C>, and
  the refusal text says so.
- The parentage passphrase warning prints only fingerprints and never
  the passphrase. Its pass line reads "do not add it …", so a mistyped
  passphrase gives no "add this line". The R8-15(a) text matches
  `sibling.rs` L1534 to L1536.
- Q38 and R8-1 are respected. A seed and a `--seat-check` value are not
  counted as filling a `00000000` seat. At such an unkeyed seat,
  `--word1` no longer lifts the typed-letter refusal, which R8-1
  requires since a numbered input is no evidence of a seat.
- "Refuse mixed md1" (19:55) still stands. Under the rule that an item's
  highest rating from any review decides, R8-15(a) and R8-10 stay in the
  fold, and the deferred items agree with "Defer both".

r263: C/I = 0/3
