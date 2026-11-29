#### Edit T1: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
     TEMPLATE the template `md inspect MD1_STRINGS` prints with each
     `@i` followed by its origin path without `m/`
````

````
     NETWORK `mainnet`, `testnet`, `signet` or `regtest` (md's names:
     md refuses `mr`'s `main`), TEMPLATE the template
     `md inspect MD1_STRINGS` prints with each `@i` followed by its
     origin path without `m/`
````

#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
does not key). A seat the md1 does not key is refused without a key even when a seed is given: ``@1 has no key: the md1 card carries no xpub for it, so give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at m/48'/1'/1'/2'; a seed given in `--seeds` checks a key's letter and supplies no key: `upgrade` keeps the md1's keys`` (with no seed given, the refusal ends "`mr` never generates a seed"). At a seat the md1 declares `00000000` for, KEY reads ``its mk1 plate or the record its signer exports at m/48'/1'/1'/2', written `[00000000/48'/1'/1'/2']XPUB` with 00000000 in place of its fingerprint, as the md1 declares``; a record with its real fingerprint there is refused ``…: its key does not satisfy seat @1 (the card declares fingerprint 00000000 for it): give it as `[00000000/48'/1'/1'/2']XPUB`, the record its signer exports at m/48'/1'/1'/2' with 00000000 in place of its fingerprint``, and the `00000000` record that passes draws no "give a record with the seed's real fingerprint" warning there, since the card keeps the md1's `00000000`. For each seed given with `--passphrase`, the closing
````

````
does not key). A seat the md1 does not key is refused without a key even when a seed is given: ``@1 has no key: the md1 card carries no xpub for it, so give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at m/48'/1'/1'/2'; a seed given in `--seeds` checks a key's letter and supplies no key: `upgrade` keeps the md1's keys`` (with no seed given, the refusal ends "`mr` never generates a seed"). At a seat the md1 declares `00000000` for, KEY reads ``its mk1 plate minted with `--origin-fingerprint 00000000`, or the record `[00000000/48'/1'/1'/2']XPUB`, XPUB the xpub its signer exports at m/48'/1'/1'/2' or its mk1 plate carries, written with 00000000 in place of its fingerprint, as the md1 declares``; a record with its real fingerprint there is refused ``…: its key does not satisfy seat @1 (the card declares fingerprint 00000000 for it): give it as `[00000000/48'/1'/1'/2']XPUB`, the record its signer exports at m/48'/1'/1'/2' with 00000000 in place of its fingerprint``, and the `00000000` record that passes draws no "give a record with the seed's real fingerprint" warning there, since the card keeps the md1's `00000000`. For each seed given with `--passphrase`, the closing
````

#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
wrong letter: tell the creator, who mints the card again with the right
`--seat-map` and replaces it in every kit; until then, recover with your
````

````
wrong letter: tell the creator, who mints this set's cards again in order from its
first card, with the right letter in `--seat-map` and in its holder's
`--role`, each later card from its own inputs with the cards minted
before it in place of the old ones, and replaces every card in every kit
with its new digest line (the set id, plates and seat checks stay the
same); until then, recover with your
````

#### Edit T4: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
check. A passphrase seed's step is per holder: held only by such heirs
````

````
check; one held by an open holder's kit (the creator's, a co-signer's
or an open heir's) and by such heirs keeps its command and ends ``; heir
<name>, whose card is sealed or with an executor, checks this seat
instead with the seat-key lines their kit notes give`` (for two or more,
``; heirs <names>, whose cards are sealed or with an executor, check
this seat instead with the seat-key lines their kit notes give``, the
names in `--role` order, ``heirs carol and erin``). A passphrase seed's step is per holder: held only by such heirs
````

#### Edit T5: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
its current ones, and its extra plates at their places, and run `mr verify
MR1_CARD --network <net> --digest <d>` and `mr verify MR1_CARD --network
<net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at each kit,
THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes
give", its
````

````
its current ones, and its extra plates at their places, and at each kit run `mr verify
MR1_CARD --network <net> --digest <d>` and, at a kit that holds a seed,
the `mr verify` line the closing checklist below gives its holder, or,
at a kit that holds none (an executor's or a helper's), `mr verify
MR1_CARD --network <net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`,
each with the new card's plates only (never those step (4) keeps for the
old set) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the
kit's new notes give", its
````

#### Edit T6: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
test network: rerun with …`` and the keys do not repeat the remedy (with a mix of causes each coin-type key keeps its own). A declared fingerprint of `00000000` on a seat
````

````
test network: if this card is for one, rerun with `--network signet`,
`--network testnet` or `--network regtest` and that network's tip in
`--height` and `--time`; if not, export each key again at the seat's path
this line names for it; …`` (or ``every key is at its seat's path on
mainnet: if this card is for mainnet, rerun with `--network main` and a
mainnet tip in `--height` and `--time`; if not, export each key again at
the seat's path this line names for it; …``) and the keys do not repeat the remedy (with a mix of causes each coin-type key keeps its own). A declared fingerprint of `00000000` on a seat
````

#### Edit T7: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
account", since the wallet was funded under another seating. Other
seatings are searched up to 6 seats; past that the refusal says
````

````
account", since the wallet was funded under another seating. When a seat's key
came from `--keys` (a plate or a record), a `--witness-md1` or
`--witness-descriptor` witness's remedy first checks the keys, since an
export made without the wallet's passphrase is another key: ``check that
`--keys` holds this wallet's keys (an export made without the wallet's
passphrase, or with a wrong one, is another key: see "If a seat's key is
in doubt" in `mr --help`); if it does, `upgrade` works only when the
funded seating is the one the rule gives: the fix is a new md1 card or
`create` on a new account (§4)``, and past the searched seats ``other
seatings of these keys were not searched (more than 6 seats): check
that `--keys` holds this wallet's keys (…) and its `@i=` bindings; if
they are right, …``. Other seatings are searched up to 6 seats; past that the refusal says
````

#### Edit T8: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in your
kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted
value each, a chunked card's strings together), NET the network your
kit notes name, THEIR_SEEDS your seeds, each its words or its ms1
plate in one quoted value: those this kit holds and any new seed of
yours, or hot child's ms1 plate, that came with the new card,
THEIR_KIT_MK1_PLATES your kit's mk1 plates and those that came with
````

````
THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every mr1 card in
your kit as `--card` except one a move marked (its set id and digest
lines marked just 'old set <set id>', or the card "old set <set id>:
keep until …": a set this one replaced, §4) and one marked "old set
…, replaced by D", on the card or its lines, when card D, the card
with that digest, is neither the new card nor given here (an earlier
card of a set a move replaced; any other card so marked is this
set's, and is given) (one `--card MR1_CARD` each, MR1_CARD one quoted
value each, a chunked card's strings together; never an md1 card),
NET the network your
kit notes name, THEIR_SEEDS your seeds, each its words or its ms1
plate in one quoted value: those this kit holds and any new seed of
yours, or hot child's ms1 plate, that came with the new card,
THEIR_KIT_MK1_PLATES your kit's mk1 plates, except those a move
marked "old …: keep until …" and those kept with a card left out
above, and those that came with
````

#### Edit T9: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
no address is printed for this card yet. Once every holder has told you that `mr verify --digest <d>` passed at their kit (mailing the card is not enough), take addresses with `mr address <card strings> --network <net> --shape <k> --epoch E --slot S --index I --seeds "KIT_SEEDS" --keys KIT_PLATES "HOT_RECORD" KIT_SEAT_CHECKS --kits-updated <d> --height H --time T <chain cards>`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it), KIT_PLATES this kit's mk1 plates, HOT_RECORD the `[fingerprint/path]xpub` record the hot device exports at <hot path>, and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
````

````
no address is printed for this card yet. Once every holder has told you that `mr verify --digest <d>` passed at their kit (mailing the card is not enough), take addresses with `mr address <card strings> --network <net> --shape <k> --epoch E --slot S --index I --seeds "KIT_SEEDS" --keys KIT_PLATES "HOT_RECORD" KIT_SEAT_CHECKS --kits-updated <d> --height H --time T <chain cards>`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it), KIT_PLATES this kit's mk1 plates, HOT_RECORD the `[fingerprint/path]xpub` record the hot device exports at <hot path>, and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--seeds "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below) and `--keys` out when it holds no plate and no record; a seed with a passphrase cannot be given here (`mr address` takes no passphrase yet): leave it out of KIT_SEEDS; the seats whose master fingerprint this card declares, where a record's passphrase is checked, are <FP_SEATS>; for each seat with that seed's letter and, where that seed is the hot child's parent and this kit holds no hot child's ms1 plate, for the hot seat: if it is not among them, take no address here with that seed, since nothing checks its passphrase and `mr address` takes none yet; otherwise add "SEAT=RECORD" to `--keys`, SEAT the seat (`@0`, `@1`, …) and RECORD the `[fingerprint/path]xpub` record its signer, or for the hot seat the hot device, exports at the seat's origin path (for the hot seat in place of "HOT_RECORD"), then run `mr verify <card strings> --network <net> <chain cards>` with this command's `--seeds` and `--keys`, which must say "verify: passed" (a record it refuses for its fingerprint was exported with a wrong passphrase or from another wallet: export it again), and add `--seat-check SEAT=sc:X` for each such seat, X from that run's "record K → seat SEAT, sc:X" line; this command then refuses, exit 1, naming one such seat and printing the `mk encode` command that mints its mk1 plate: run that, give the plate in place of that seat's "SEAT=RECORD", and run this command again until it prints the address; keep none of these with this kit's seeds once the addresses are taken, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
````

#### Edit T10: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--shape <k>` is printed only on a card with two or more shapes. The hot-seat parts (`"HOT_RECORD"` and its clause; ", the hot child's own ms1 plate among them where this kit holds it"; AT5's last clause from "where that seed is the hot child's parent") are printed only when shape `<k>` uses the hot seat. `<chain cards>` is `--card <strings>` for each card the `create` run was given.
````

````
`--shape <k>` is printed only on a card with two or more shapes. The hot-seat parts (`"HOT_RECORD"` and its clause; ", the hot child's own ms1 plate among them where this kit holds it"; AT5's last clause from "where that seed is the hot child's parent") are printed only when shape `<k>` uses the hot seat; the passphrase clause, from "a seed with a passphrase", is printed on every shape, its hot-seat parts included. `<FP_SEATS>` is the new card's seats whose Fingerprints entry is a fingerprint other than `00000000`, in order (`@0`, `@0 and @2`, `@0, @1 and @2`), or `none`. `<chain cards>` is `--card <strings>` for each card the `create` run was given.
````

