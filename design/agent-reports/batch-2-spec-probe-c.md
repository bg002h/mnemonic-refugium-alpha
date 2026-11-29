probe c: 32 runs (2 fixture builds, 28 brief runs, 2 extras), 20 as expected, 0 differ, 12 observations with no stated expectation
Measured on `mr` at 3b84e918 (detached worktree /scratch/cache/batch2-probe-c, test `zz_probe_c.rs`), `md` 0.20.3 on PATH. Nothing committed.
Tip signet `--height 323000 --time 1793000000` unless stated. Argv runs (no shell). `--seeds` takes ms1 plates as separate argv values (tests join them with commas; the help says words/ms1, commas between seeds). I passed separate values for upgrade (accepted, so both forms work there) and for create.

## Seeds (public vectors; mr's letter = index shown)
A fp 5436d724 letter A; H fp 0d9250da letter H; I fp 61d264e9 letter I; P fp 244c267a letter P; H+passphrase "stray" fp 79c5e693 (letter H).
So the brief's capitals coincide with `mr`'s own letters; `--role ...:P,A` and `--seat-map P,A,H` ran as written.

## Fixtures (real `md encode`, argv, `--network signet`; no in-process encode needed)
- U: `md encode "wsh(multi(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/1'/2'/<0;1>/*,@2/48'/1'/2'/2'/<0;1>/*))" --key @0=<tpub P@m/48'/1'/0'/2'> --key @1=<tpub A@m/48'/1'/1'/2'> --fingerprint @0=244c267a --fingerprint @1=5436d724 --fingerprint @2=00000000 --network signet` exit 0, 5 md1 strings. stub (printed, template) = (496ab8f2, 9229657a).
- W: same plus `--key @2=<tpub H@m/48'/1'/2'/2'>`, exit 0, 6 md1 strings. stub (db585176, 9229657a).
- Plates (row 7): stub 496ab8f2 = `mr_codec::plates::card_stubs(reassemble(U)).printed` computed in process (`mr decode` takes only mr1 cards: "error: a card argument is an md1 string (not echoed), not an mr1 string"; `mr upgrade` base run prints no stub). Minted with `fj1_common::plate_of("mk encode --xpub <H> --origin-fingerprint F --origin-path \"m/48'/1'/2'/2'\" --policy-id-stub 496ab8f2")`; checked equal to the real `mk encode` output for F=0d9250da (3 mk1 strings).
- Base upgrade argv: `mr upgrade U(5 strings) --witness-md1 "W(6 strings, one value)" --network signet --height 323000 --time 1793000000 --no-other-cards-on-these-paths --preset none --role alice=creator:P,A --role bob=cosigner:H --seat-map P,A,H --accept-typed-letter @2 --seeds ms1(P) ms1(A)`.

## Row 6 (md's network names)
- 6a `md encode "wsh(multi(2,@0,@1))" --network main`: exit 2. stderr 1: `error: invalid value 'main' for '--network <NETWORK>'` then `  [possible values: mainnet, testnet, signet, regtest]` and `  tip: a similar value exists: 'mainnet'`. EXPECTED.
- 6b same `--network mainnet`: exit 0 (stdout `md1ypqqscy9l4avsew0h7hah`). EXPECTED.
- 6c `md encode "wsh(multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*))" --key @0=xpub(P@m/48'/0'/0'/2') --key @1=xpub(A@m/48'/0'/1'/2') --fingerprint @0=244c267a --fingerprint @1=5436d724 --network mainnet`: exit 0, 4 md1 strings (chunk-set-id 0x7ad89). EXPECTED. Same with `--network main`: exit 2, `error: invalid value 'main' for '--network <NETWORK>'`. EXPECTED.
- 6d `md descriptor <6c's 4 strings> --network mainnet`: exit 0 (stdout `wsh(multi(2,[244c267a/48'/0'/0'/2']xpub6DXuQW1Q2JpZxHFnizmSqtKYEkdJcAdSxVazg6kFf5GZxNHSuzy2vVTv61M89jySgVJEbRV6dNii32pkM4PRf6xk2iwpXdes197zuqRpZFz/<0;1>/*,[5436d724/48'/0'/1'/2']xpub6DXuQW1Q2JpZwMJ4AgQdaxrhmubiHqJYHuf5bvfW3bqv1rDMihekT1yN9LBvjSXYjLxv9rDPdUgrF1HZYqWXrqiBNX4bTrtx4uLDyAWkqPr/<0;1>/*))#crmrmcup`). EXPECTED. `--network main`: exit 2, same clap error. EXPECTED.
- 6e `fh_items::md_encode_in_process` on 6c's line: `--network mainnet` -> Ok(4 strings). `--network main` -> Err, verbatim: `--network main is not md's: md encode "wsh(multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*))" --key @0=xpub6Da6wLpZUC4a9vRZHGxzgMiFNp7nbhDwQ3HsdV1qATPc6yktt3o6A9U2Nh7YYZnwRG1prgFGeKPGMa8gA4XGjdWGuounnWSaNp5HcWCjrPh --key @1=xpub6DpyWrXE3rniBaesePU6FQ6Tg3KrPfnwJ2xidUueKh5ktrdn8QHB6uKs51reFrmzstEpfHjko8R8Rpp5YnYLZAaYbWX7A5nkyExNZzVr4Em --fingerprint @0=244c267a --fingerprint @1=5436d724 --network main`. (observation)
- 6f `mr --help`, exit 0, the md-route bullet verbatim (indent as printed):
```
an md1 whose fingerprint for the seat is missing or differs from
     the export's: encode the md1 again with md, `md encode "TEMPLATE"
     --key @i=XPUB_i --fingerprint @i=FP_i … --network NETWORK`,
     TEMPLATE the template `md inspect MD1_STRINGS` prints with each
     `@i` followed by its origin path without `m/`
     (`@0/48'/0'/0'/2'/<0;1>/*`), in double quotes, one `--key` for
     each seat the md1 keys, XPUB_i, for the seat being fixed, the
     xpub of its holder's export (where its holder cannot export, a
     lost or sealed seed, the md1's own, and then no `--fingerprint`
     at all), and for every other seat the md1 keys the md1's own as
     `md descriptor MD1_STRINGS --network NETWORK` prints it (on an
     md1 that keys only some seats, which md prints no xpub of, each
     such seat's holder's export; the check below proves each export
     is the md1's key), and each FP_i from that seat's holder's export
     (a declared `00000000` kept), or no `--fingerprint` at all.
```
Note: the bullet says `--network NETWORK` without naming md's spellings; md accepts mainnet|testnet|signet|regtest only, `mr` accepts `main`.

## Row 7 (upgrade "has no key" at a 00000000 seat), exit/first stderr line
- 7a base: exit 1. `mr: @2 has no key: the md1 card carries no xpub for it, so give it as `--keys @2=KEY`, KEY its mk1 plate or the record its signer exports at m/48'/1'/2'/2', written `[00000000/48'/1'/2'/2']XPUB` with 00000000 in place of its fingerprint, as the md1 declares; a seed given in `--seeds` checks a key's letter and supplies no key: `upgrade` keeps the md1's keys`. EXPECTED.
- 7b base + `--keys "@2=plate(U@2, fp 0d9250da)"`: exit 1. `mr: `@2=plate 1`: its key does not satisfy seat @2 (the card declares fingerprint 00000000 for it): give it as `[00000000/48'/1'/2'/2']XPUB`, the record its signer exports at m/48'/1'/2'/2' with 00000000 in place of its fingerprint`. EXPECTED.
- 7c base + plate minted with `--origin-fingerprint 00000000`: exit 0; set id 3714dd7f2ed4f8b3, card digest 0a6e7d16f6b66581; stderr: `letter P: word 1 `zoo`, block `useless` … `zoo``, `letter A: word 1 `abandon`, block `abandon` … `avocado``, `warning: one epoch (no delta): this set never ends, and funds sent to it are found by scanning its 1 slot`. EXPECTED.
- 7d base + `--keys "@2=[00000000/48'/1'/2'/2']<H's tpub>"`: exit 0; same set id and digest as 7c; same 3 stderr lines. EXPECTED.
- 7e base + `--keys "@2=<H's bare tpub>"`: exit 1. `mr: `--keys` value 1: key 1: this value is an xpub without its `[fingerprint/path]` origin: give the device's full record, or its mk1 plate`. (observation)

## Row 9 (S5-e, witness remedy)
- base + `--keys "@2=[00000000/48'/1'/2'/2']<tpub of H+passphrase 'stray' at m/48'/1'/2'/2'>"`: exit 1, whole line:
`mr: the witness (`--witness-md1`) is not member (0, 0) under the heir's seating rule: witnessed seating no seating of the given keys; the rule's seating @0=the md1 card's xpub @1=the md1 card's xpub @2=record 1; `upgrade` works only when the funded seating is the one the rule gives: the fix is a new md1 card or `create` on a new account (§4)`. EXPECTED.
- Labels printed: @0 `the md1 card's xpub`, @1 `the md1 card's xpub`, @2 `record 1`. (Stray xpub tpubDEsk8tAtwCUcHAygX7wszABxnqT9kZ5V1chmPmYR3raP9gZCNYg9uuzzyQzwyNMYyJGpz7ZRB1MvmHEeDeXrNM8MovneewUCJjtnTp7RjW3; H's real tpubDFL9qKGfZR4WyZa6oxy38gkCkACR3HWZ3zZ354A8TjAv8oLnKy6BegbswYQHcHbm6gQ6ERzwKtPpvci7CRRYNbJ2CQ1FaM39usWLhQrPG8Q.) Stderr has only this line.

## Row 8 (`create`'s coin lead)
Common argv: `mr create "wsh(multi(2,@0,@1,@2))" --network N --seeds ms1(A) ms1(H) ms1(I) --keys @0=rec(A@m/270028'/C'/0') @1=rec(H@m/270028'/C'/1') @2=rec(I@m/270028'/C'/2') --role alice=creator:A --role bob=cosigner:H --role carol=heir:I --preset none --height Hh --time 1793000000 --no-other-cards-on-these-paths` (stdin empty).
- 8a N=signet, C=0, records in the MAINNET xpub form, tip 323000: exit 1; stderr is ONE line: `mr: every key is at its seat's path on mainnet: rerun with `--network main`; seat @0: record 1 is at m/270028'/0'/0', not at this seat's path m/270028'/1'/0'; seat @1: record 2 is at m/270028'/0'/1', not at this seat's path m/270028'/1'/1'; seat @2: record 3 is at m/270028'/0'/2', not at this seat's path m/270028'/1'/2'; see "If a seat's key is in doubt" in `mr --help``. EXPECTED.
- 8b same, N=main, tip unchanged (323000): exit 1; stderr ONE line: `mr: tip height 323,000 is below this release's anchor height 840,000, which is impossible for a current tip`. EXPECTED (the anchor refusal).
- 8c N=main, tip 972000/1793000000: exit 0; set id 228fcfb56eafb25c, digest 6b22cefade83128f; stderr 4 lines (3 `letter X: word 1 ...` + `warning: one epoch (no delta): ...1 slot`). EXPECTED.
- 8d N=main, C=1, records = signet xpubs, tip 972000: exit 1; stderr ONE line: `mr: every key is at its seat's path on a test network: rerun with `--network signet`, `--network testnet` or `--network regtest`; seat @0: record 1 is at m/270028'/1'/0', not at this seat's path m/270028'/0'/0'; seat @1: record 2 is at m/270028'/1'/1', not at this seat's path m/270028'/0'/1'; seat @2: record 3 is at m/270028'/1'/2', not at this seat's path m/270028'/0'/2'; see "If a seat's key is in doubt" in `mr --help``. EXPECTED.
- 8e N=signet, C=1 signet records, mainnet tip 972000: exit 0 (same set id and digest as 8c); stderr 6 lines, the 2 tip warnings + others:
  - `letter A: word 1 `abandon`, block `abandon` … `avocado``, `letter H: word 1 `legal`, block `hybrid` … `lend``, `letter I: word 1 `letter`, block `length` … `morning``
  - `warning: tip height 972,000 and time 1,793,000,000 disagree by 4,503 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days`
  - `warning: this release's anchor is 2,246 days old at this tip, which does not explain a gap of 4,503 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) or `--accept-tip``
  - `warning: one epoch (no delta): this set never ends, and funds sent to it are found by scanning its 1 slot`
  (observation: a signet run on a mainnet tip is a warning, not a refusal.)
- 8f N=signet, C=1, signet tip 323000: exit 0; set id 228fcfb56eafb25c, digest 6b22cefade83128f; 4 stderr lines (3 letters + the one-epoch warning). EXPECTED.
  (8c, 8e, 8f give the same set id and digest although their keys differ in coin; seeds were given, so I did not investigate.)

## Row 5 (`--hot-key` at the other coin; jf8_pr64_14 copied)
Run: `mr create --template-preset owner-heir --network testnet --height 1000000 --time 1900000000 --keys @1=<heir record, B round 1, m/270028'/1'/33'> --round @1=1 --preset none --no-other-cards-on-these-paths --role alice=creator:A --role bob=heir:B --delta-blocks 52560 --hot @0 --hot-child A:24 --seeds ms1(B) --first-hot-child A --hot-record A/24/1=<word 1> --hot-key REC1 REC2 REC3 REC4 REC5 --hot-parent-passphrase no`, stdin "Alice's phone\n". Records are the hot child's (A/24/1), testnet xpub form.
- 5a REC1..5 = rec(m/86'/0'/0') rec(m/84'/1'/0') rec(m/49'/1'/0') rec(m/44'/1'/0') rec(m/270028'/1'/0'): exit 1, line whole (as the test asserts): `mr: `--hot-key` record 1 is at m/86'/0'/0', a path the record does not use: give the hot child's records at m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', m/270028'/1'/0' only: m/86'/0'/0' is this record's path on mainnet: rerun with `--network main``. EXPECTED.
- 5b the same run with only `--network main` (tip still 1000000/1900000000): exit 1. First stderr line: `mr: tip height 1,000,000 and time 1,900,000,000 disagree by 1,046 days with this release's anchor (height 840,000, 2024-04-20) extrapolated at 10 minutes per block, more than 180 days`; then `this release's anchor is 2,157 days old at this tip, which does not explain a gap of 1,046 days: check `--height` and `--time` ... or `--accept-tip``, `tip = 1,000,000, ≈ 2030-03-17; this must be the current tip`, `why: a wrong tip moves every deadline and date the tool prints`, `override: --accept-tip`. The hot-key check is not reached.
- 5b' (extra; smallest change: tip 972000/1793000000 so the tip check passes): exit 1. `mr: every key is at its seat's path on a test network: rerun with `--network signet`, `--network testnet` or `--network regtest`; seat @1: record 1 is at m/270028'/1'/33', not at this seat's path m/270028'/0'/33'; see "If a seat's key is in doubt" in `mr --help``. Cause: the heir's @1 record is a coin-1 record. So 5a's "rerun with `--network main`" leads to "rerun with `--network signet`, `--network testnet` or `--network regtest`" (a loop) when a coin-1 key sits at another seat.
- 5c ALL FIVE at mainnet paths, testnet network: REC = rec(m/86'/0'/0') rec(m/84'/0'/0') rec(m/49'/0'/0') rec(m/44'/0'/0') rec(m/270028'/0'/0') (hot seat's path with coin 0), tpub form: exit 1, whole refusal (stderr's first/only `mr:` line, identical to 5a): `mr: `--hot-key` record 1 is at m/86'/0'/0', a path the record does not use: give the hot child's records at m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', m/270028'/1'/0' only: m/86'/0'/0' is this record's path on mainnet: rerun with `--network main``. It names record 1 only.
- 5d 5c with only `--network main` (tip 1000000/1900000000): exit 1, first line = the same anchor line as 5b. 5d' (extra, tip 972000): exit 1, first line = the same "every key is at its seat's path on a test network ... seat @1: record 1 is at m/270028'/1'/33' ..." as 5b'. (The records here are tpub-form on a main run; that refusal came first, so no hot-key line was reached either way.)

## Row 10 (S5-f, the row-paths line) on L-b1
L-b1 = `hot_card(J1_TEMPLATE, "wsh(or_d(pk(@2),thresh(2,pk(@0),s:pk(@1),sln:1)))", "off keep\n", "B,D,hot", ["--hot-cold-seed","--lockup-slot","--reorder-slot"])` copied from b1_items (FX1 children, testnet, tip 1000000/1900000000, seeds B and D as words). `create` exit 0; set id 250c031eef25829f, card digest d2b36a323f72766f; 2 mr1 strings; shape ids 543232c7 (shape 0), 53e9dcf0 (shape 1).
- `compromised(&card, 1)` argv: `mr address --shape 1 <mr1 string 1> <mr1 string 2> --epoch 0 --slot 1 --index 0 --network testnet --compromised --height 1000000 --time 1900000000 --seeds "<B words>,<D words>"`. Exit 1. Full stderr verbatim (3 lines; the test helper strips line 1):
```
this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set 250c031eef25829f; keep every card of this set together in every kit and give each to `mr` with `--card`
mr: this card is retired: its xpubs are the thief's, and §7a's recipe moves every fund off it; take the destination from a new set or another card (§7a)
this row leaves these paths: path 1: 2 of {B, D, (nobody)}; funds here pass to whoever can satisfy one of them
```
EXPECTED (the row-paths line is present as the brief predicts). Stdout: `tip = 1,000,000, ≈ 2030-03-17; this must be the current tip`.
- Role-table lines in `create`'s stdout:
```
role table (stored @i, typed @j, letter, fingerprint, pubkey, path, spending paths at (0, 0)):
  @0 (typed @0): letter B, fingerprint b38db19b, pubkey 036b759c9306…, path m/270028'/1'/0': shape 0: alone; shape 1: 1 of @0, @1
  @1 (typed @1): letter D, fingerprint fef1645d, pubkey 024785e0e8ba…, path m/270028'/1'/1': shape 0: alone after `older(52560)`; shape 1: 1 of @0, @1
  @2 (typed @2): letter I, fingerprint 1cc2aed1, pubkey 03c83a025ade…, path m/270028'/1'/2': shape 1: alone
```
- `address --shape 1 <card> --epoch 0 --slot 0 --index 0 --network testnet --height 1000000 --time 1900000000 --seeds ...` (not compromised): exit 0. Stdout:
```
shape 1: tip = 1,000,000, ≈ 2030-03-17; this must be the current tip
shape 1: set id: 250c031eef25829f
shape 1: card digest: d2b36a323f72766f
member (0, 0): chain 2, receive chain; shape 1 (id 53e9dcf0)
shape 1: minimum sensible deposit ≈ 90,500 sat
shape 1 (id 53e9dcf0) spending paths at (0, 0): I now; 1 of {B, D} now
address (receive, index 0, shape 1 (id 53e9dcf0)): tb1q0c4x3c0fr2xrlsu79gcjwugrupueyk2j5lzmfckhc9aqk4uc6azq74m5w8
```
Stderr (observation): two `seed N read as English` lines, the "may have addenda" line, `warning: key @2 alone spends now`, `warning: key @0 alone spends now`, `warning: key @1 alone spends now`, `before the first deposit to this shape, check this address on a signer's screen`, `hot child 24/0 of seed B: if its device was ever lost, rerun with `--compromised` (§7a)`.
