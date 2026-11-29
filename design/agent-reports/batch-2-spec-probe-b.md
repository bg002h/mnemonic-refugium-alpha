probe b: 33 briefed runs (+46 grid/extra runs), 28 as expected, 1 differ (SA' create as briefed exits 2; 12b's first stderr line is a `seed 1 read as English` line, its `mr:` line is as expected), 4 measurement-only (run 8: SA2 create exit 0; (a) exit 1 `seat @1, letter C: no seed and no plate given`; (b) exit 0; (c) exit 0)

Setup: worktree /scratch/cache/batch2-probe-b at 3b84e918, CARGO_TARGET_DIR=/scratch/cache/batch2-probe-b-target, scratch test crates/mr-cli/tests/zz_probe_b.rs (nothing committed). `mr` = the workspace build. All fixtures testnet, tip = fj1 tip (`--height 1000000 --time 1900000000`, from `tip_args`). Seeds are fj1 `own_seed(L, seat, "")` (NOT the BIP-39 vectors of common.md; that is what fj1_common uses).
Notation: rec(L@seat,round) = `fj1_common::rec`, plate(card@seat), value(card@seat) as the kits print them. Seeds: B@0 fp 8d8cd58a, C@1 fp b5120337, F@2 fp c022b94b, G@3 fp 2a3ed0c9, H@2 fp d07494bc, E@31 fp 7ac640da, B@0 with passphrase "pp-test" fp 1b2d827a.
Fixtures: N = n() set 90ecb16b70a1bf19 digest f79525197a3787c2 (2 strings); A = a(N) set dc872c589994621c digest dfb52d995e817f1e (1 string); S = s_(N) set 39bfa5f7e710d3fb digest 82436f12287f5fb4 (2 strings).

== ROW 3 ==
A order (stdout lines 1-3), then A AT4 line:
    1. Engrave this addendum and mint its new seats' plates (an ms1 plate for each new seed, mk1 plates as the kit sheets above list).
    2. Put this addendum and its plates in every kit. At each kit, run `mr verify --digest dfb52d995e817f1e` and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, add the kit's lines for set dc872c589994621c (its set id, card digest and `--seat-check dc872c589994621c:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal.
    3. Only then take addresses from this addendum, with `--kits-updated dfb52d995e817f1e`. The parent's funds are not touched.
    no address is printed for this card yet. Once every holder has told you that `mr verify --digest dfb52d995e817f1e` passed at their kit (mailing the card is not enough), take addresses with `mr address mr1q6fpm93ddc2r0ceqgypzzpqqgqccj2m6hkvsyppqqxppsg2z7zgmrx4322376rysc6x5vu4xu9l6m --network testnet --epoch E --slot S --index I --seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS --kits-updated dfb52d995e817f1e --height H --time T --card "mr1lsyarqsqzs3zzpqytqzzqqgqgsjtatmxgpqsgqpsgvzyxp0nzxce4v2d4fwut98pxxyqr2 mr1lsyarqsgjqvmmqz9w2typpqqxpxpgnxj4cqqqe4gqhsjxce4v2m2ysrxu7m7avak66nua8"`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each), KIT_PLATES this kit's mk1 plates, and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
S order (stdout lines 1-5), then S AT4 lines (S has two shapes: one line per shape, only `--shape` differs):
    1. Engrave this successor. Mint plates only for its changed seats, and the plates a kit new to this set needs, as the kit sheets above list.
    2. Put this successor and its new plates in every kit. At each kit, run `mr verify --digest 82436f12287f5fb4` and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, make the kit's lines for set 39bfa5f7e710d3fb its current ones (its set id, card digest and `--seat-check 39bfa5f7e710d3fb:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal.
    3. Only then take addresses from this successor, with `--kits-updated 82436f12287f5fb4`, and sweep every funded member of each shape this card reports as swept or dropped into the shape of this card that replaces it (or, for a dropped shape, a shape of this card), taking the destinations from `mr address` on this card. Carried shapes are not swept.
    4. Keep set 90ecb16b70a1bf19's card, its addenda and their plates (a replaced seed's plates included) in every kit, labelled as below, until `mr export` with every card of this set finds nothing in their swept or dropped shapes: a carried shape's funds are this card's, and the old card finds them too.
    5. Until step 2 holds, a migration (§7a) of a swept shape stays inside set 90ecb16b70a1bf19, never moving into this card.
    no address is printed for this card yet. Once every holder has told you that `mr verify --digest 82436f12287f5fb4` passed at their kit (mailing the card is not enough), take addresses with `mr address mr1l05m6qsq2mme2fge0gmc0s5sajckku9phuvjyggyq3vqggqpqpzzfl40veqqyxpqsgqpsgvqp64t00dq3k9xz mr1l05m6qs2yxp0nzxce4v2d4zgpn0dqay5hssyyqqcyc9zv62hqqqrx4qz7zgmrx43tdgjqvmstavdlzyuz52qj --network testnet --shape 0 --epoch E --slot S --index I --seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS --kits-updated 82436f12287f5fb4 --height H --time T --card "mr1lsyarqsqzs3zzpqytqzzqqgqgsjtatmxgpqsgqpsgvzyxp0nzxce4v2d4fwut98pxxyqr2 mr1lsyarqsgjqvmmqz9w2typpqqxpxpgnxj4cqqqe4gqhsjxce4v2m2ysrxu7m7avak66nua8"`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each), KIT_PLATES this kit's mk1 plates, and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
    no address is printed for this card yet. Once every holder has told you that `mr verify --digest 82436f12287f5fb4` passed at their kit (mailing the card is not enough), take addresses with `mr address mr1l05m6qsq2mme2fge0gmc0s5sajckku9phuvjyggyq3vqggqpqpzzfl40veqqyxpqsgqpsgvqp64t00dq3k9xz mr1l05m6qs2yxp0nzxce4v2d4zgpn0dqay5hssyyqqcyc9zv62hqqqrx4qz7zgmrx43tdgjqvmstavdlzyuz52qj --network testnet --shape 1 --epoch E --slot S --index I --seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS --kits-updated 82436f12287f5fb4 --height H --time T --card "mr1lsyarqsqzs3zzpqytqzzqqgqgsjtatmxgpqsgqpsgvzyxp0nzxce4v2d4fwut98pxxyqr2 mr1lsyarqsgjqvmmqz9w2typpqqxpxpgnxj4cqqqe4gqhsjxce4v2m2ysrxu7m7avak66nua8"`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each), KIT_PLATES this kit's mk1 plates, and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
Runs:
- verify <A strings> --network testnet --digest <A digest>: exit 0, stderr first line: (none). EXPECTED. stdout last line: "verify: passed" (it is exactly `verify: passed`; the line before it is `card digest: matches`).
- verify <S strings> --network testnet --digest <S digest>: exit 0, stderr first line: (none). EXPECTED. stdout last line: "verify: passed" (it is exactly `verify: passed`; the line before it is `card digest: matches`).
- verify --digest <A digest> (no card): exit 2. EXPECTED. first stderr line: "error: the following required arguments were not provided:" then "  <mr1>..." (clap).

== ROW 4, seedless (AHE = a_args(N, ["--role","erin=helper"])) ==
- create AHE: exit 0, accepted (set dc872c589994621c digest dfb52d995e817f1e, same set id and digest as A; its strings equal A). First stderr line: "warning: one epoch (no delta): this set never ends, and funds sent to it are found by scanning its 1 slot"
  erin kit (helper): `ms1 plates: none`; `mk1 plates: seat @3`; `if this kit is new to this set: a copy of card f79525197a3787c2 (set 90ecb16b70a1bf19)`; `if this kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat @1 (letter C, round 0), seat @2 (letter F, round 0)`.
  erin values (notes): dc872c589994621c:@0=sc:ecc3-97b8-eadd-70c6-1f0e-0776-3e0f-f8bc ; dc872c589994621c:@3=sc:064d-4e6e-6d42-40b7-a8d5-8670-5b23-e30a (no @1/@2 value). Plate lines: @3 "(kits alice, bob, carol, erin: one plate each)"; new-to-set @0 "(kits bob, carol, dan, erin)"; @1 "(kits alice, carol, dan, erin)"; @2 "(kits alice, bob, dan, erin)".
- address <AHE> --network testnet --epoch 0 --slot 0 --index 0 --keys plate(AHE@3) plate(AHE new-to-set @0) --seat-check value(erin@0) value(erin@3) --kits-updated dfb52d995e817f1e --height 1000000 --time 1900000000 --card <N> (no --seeds; the printed AT4 command with KIT_SEEDS left out): exit 0. EXPECTED. stderr: "this set may have more addenda: 15 slots of room are free; an additional addendum card, if one exists, names set 90ecb16b70a1bf19; keep every card of this set t..." and "before the first deposit to this shape, check this address on a signer's screen". stdout: address (receive, index 0, shape 0 (id 7bf08123)): tb1q34dej5tyeq370rjmfpa2n8a7u7aw3p44k0q5umv77ptpruht4npq0kcmk2
- same with plates for @3,@0,@1,@2 (plate(N@1), plate(N@2) added): exit 0, same address line: address (receive, index 0, shape 0 (id 7bf08123)): tb1q34dej5tyeq370rjmfpa2n8a7u7aw3p44k0q5umv77ptpruht4npq0kcmk2
- same as the first, `--seeds` given with no value (inserted before `--keys`): exit 2. EXPECTED. first stderr line: "error: a value is required for '--seeds <seeds>...' but none was supplied" (clap)

== ROW 4, passphrase ==
- create NPP = n_args + `--seeds "<B words>" --passphrase 1=pp-test`, @0 key = rec(own_seed(B,0,"pp-test") at m/270028'/1'/0'): exit 0 (no refusal). set a8d0b1af514afae4 digest 7efe56fbbb11dd61 (2 strings; this NPP has fingerprints: it is n_args, not np()). First stderr line: "seed 1 read as English: bicycle space sample core travel parrot iron fat response wealth consider dentist into boss term sugar once ripple cost record fence boost kiss snow" ; the passphrase warning "warning: passphrases are hard to remember over years. Forget this one and seed 1's plate restores nothing (another walle..."
- create APP = a_args(NPP) + same `--seeds`/`--passphrase`, @0 key likewise: exit 0. set 864452c4eac43386 digest e03bfa2c49c6215b (1 string).
  Kit holdings (mk1 plates / seat-check values per kit; "new to set" lists are separate):
    APP alice: mk1 @3; values @3 only; new-to-set plates @1,@2 and ms1 seed B | APP carol: mk1 @3; values @0,@3; new-to-set plates @0,@1 and ms1 seed F | APP bob: mk1 @3; values @0,@3 | APP dan: no mk1 plate; value @0
    NPP alice: ms1 B, mk1 @1,@2; values @1,@2 | NPP bob: mk1 @0,@2; values @0,@2 | NPP carol: ms1 F, mk1 @0,@1; values @0,@1
    @0 plate (APP "if new to this set, mk1 plate for seat @0 (letter B, round 0)") is in kits bob, carol, dan. NPP's own @0 plate is in kits bob, carol. Alice's kits hold NO @0 plate (she holds seed B). @0 value on APP: kits bob, carol, dan (value(APP@0) sc:ed9e-0772-bdb3-7ff5-76e7-d2f0-e47d-d7c2, from carol/bob/dan, not alice); alice's APP kit holds only value(APP@3) sc:2d2d-fee6-2b4d-c17c-8320-bc7c-9b16-d04a.
- address <APP> --network testnet --epoch 0 --slot 0 --index 0 --keys plate(APP new-to-set @0, from carol's kit) plate(APP@3) --seat-check value(APP@0 from carol) value(APP@3) --kits-updated e03bfa2c49c6215b --height 1000000 --time 1900000000 --card <NPP> (no --seeds): exit 0. EXPECTED. stderr first line: "this set may have more addenda: 15 slots of room are free; an additional addendum card, if one exists, names set a8d0b1af514afae4; keep every card of ..."; stdout: address (receive, index 0, shape 0 (id 59d8c1ce)): tb1q3xz8d303ph3xnlpyw2vw2c0nrlyu7whqzy8yl8qtxh6czgpx0jmqdneez0
- same plus `--seeds "<B words>"` (no passphrase): exit 1. first stderr line: "seed 1 read as English: bicycle space sample core travel parrot iron fat response wealth consider dentist into boss term sugar once ripple cost record fence boost kiss snow" ; first `mr:` line: "mr: seat 0: seed 1 and plate 1 give different keys: a wrong plate, a wrong seed or a wrong passphrase; drop one or fix it (seed 1 has fingerprint 8d8cd58a, not the card's 1b2d827a for seat @0; plate 1 carries 1b2d827a) (`verify`, `member` and `address` take no passphrase yet: if seed 1 has one, leave it out, and plate 1 fills the seat)"
- extra: `--seeds "<B words>"` with only alice's own APP plate(@3) and value(@3) (no @0 plate): exit 1. first `mr:` line: "mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp 8d8cd58a, not the card's 1b2d827a: a wrong seed or a wrong passphrase? (`verify`, `member` and `address` take no passphrase yet: if seed 1 has one, leave it out and give seat @0's mk1 plate with `--keys` (kits that do not hold seat @0's seed hold its mk1 plate; a set made without kits has an extra mk1 plate for seat @0, stored wit..."

== ROW 11 (AT81), HSP = hsp() set 7cd21a50d957968b digest 0c0b38be600fb60b, one string, hot entry (E,24,0,child_letter 6) ==
Base = `create --supersedes <HSP> --no-other-addenda --role alice=creator:B,D,E --role bob=heir:D --room 16 --shapes <HN shapes> --keys @0=rec(B@0,r1) @1=rec(D@1,r1) --network testnet <tip>` (+ create_output adds `--no-other-cards-on-these-paths`, stdin "Alice's phone"). E = own_seed(E,31) words "entire jazz people melody cheese logic name gym crystal dry bullet letter maximum tobacco high because sudden bacon range extend arrange jar avoid always".
- (a) base: exit 1. EXPECTED. stderr: mr: seat @2 is the hot seat: a room successor gives it a new round of the same child, E/24/0: give `--hot-child E:24`, with seed E in `--seeds`, or with that child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`; to give the hot seat a new child instead, add `--replace @2`
- (b) base + `--replace @2 --hot-child E:24 --seeds "<E words>"`: exit 0. EXPECTED. new set 118abb036185afa0 digest ebcb7405331a2613 (3 strings). hot_entry (letter,length,index,child letter) = (E,24,1,15). stdout names it:
    seat @2 (hot): child 24/1 of E (letter P) replaces child 24/0 of E (letter G), round 1: a new child of the same parent
    hot child: child 24/1 of seed E, path m/83696968'/39'/0'/24'/1', letter P, 24 words with no passphrase of their own, for the hot device (the words are printed on stderr)
    cheap hot wallet E/24/1:86:0: tr([24f407d0/86h/1h/0h]tpubDCVLFXDrwG6Z42z65GE3WtvEqGt6YMxdy4Knz5mfknKpnhcs1UbiHaZ9TwtaFF3yEaoN5iJpxyAidW3RLQeo7vRwbBf2g5N3NnacNaAi8hP/0/*)#770hvsya
    children of seed E retired by this create's inputs: E/24/0 (the hot child of compromised set 7cd21a50d957968b)
    old set 7cd21a50d957968b, replaced by ebcb7405331a2613: take no address from it; keep until `mr export` with the whole chain finds nothing in its swept or dropped shapes
  (stderr also: "hot child 24/1 of seed E (m/83696968'/39'/0'/24'/1'), for th..." and the device-name prompt line)
- (c) base + `--replace @2` alone: exit 1. EXPECTED (the seatless text). stderr: mr: `--replace @2`: seat @2 is the hot seat, and its parent E fills no seat of this card. If only the hot device was taken, give `--hot-child E:24`, with seed E in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`; give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too. If seed E may have been taken, never take another child of it: make a new parent seed at a free letter (below), list it in your creator role, and give `--hot-child LETTER:24 --first-hot-child LETTER`, LETTER its letter, with seed LETTER in `--seeds`, listed in your creator role, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`
- (d) same base on HS = hs() (set 4cbd5d585027792b digest cea3116f72d33481, with fingerprints): exit 1. EXPECTED. stderr: mr: seat @2 is the hot seat: a room successor gives it a new round of the same child, E/24/0: give `--hot-child E:24`, with seed E in `--seeds`, or with that child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`; to give the hot seat a new child instead, add `--replace @2`
  (d) text equals (a) character for character: True

== ROW 12 (NOFP note) ==
Fixtures (all exit 0): NPW = n_args + `--no-fingerprints --accept-typed-letter @0/@1/@2` with `--seat-map B,C,H`, `--role carol=cosigner:H` (key F at @2): set 81424ee4d48435b5 digest 2fd2259e1e97e436 (1 string). APW = a_args(NPW) with carol=cosigner:H: set a7b8e6ef825766bb digest d360136ec55f32fc (1 string). NPF = np(): set 81424ee4d48435b5 digest 9e73e208e741e0d2. APF = ap(NPF): set a7b8e6ef825766bb digest fe06872503b94780.
- (a) carol's APW kit notes (the same line is also in her NPW kit notes), NOFP verbatim:
    this card carries no fingerprints, so `mr` seats your seed by the letter the card gives your seat alone: if `mr verify` with your seed says of your seat "no seed and no plate given", of your seed "fills no seat of this card", "derives no seat's key" or "give different keys", or "no given seed fills a seat of this card", the card may give your seat a wrong letter: tell the creator, who mints the card again with the right `--seat-map` and replaces it in every kit; until then, recover with your seat's mk1 plate from another kit that holds one
- (b) verify <APW> --card <NPW> --network testnet --seeds "<F words>" --keys plate(NPW@0) plate(NPW@1) plate(APW@3) --seat-check value(APW carol @0,@3) value(NPW carol @0,@1): exit 1. EXPECTED except that the FIRST stderr line is not the `mr:` line. stderr in order:
    seed 1 read as English: flush labor upon fury mask electric long banner lava unusual marriage much dial place prize trumpet kiss symptom aerobic people act census blanket lucky
    warning: seed 1 (letter F, fp c022b94b) fills no seat of this card: not checked here; verify it with its own card; or the card's letter for seat @2 (H) is wrong: give that seat's device record beside the seed (`--keys`), and the seat-map text follows
    mr: no given seed fills a seat of this card or agrees with what fills it: a wrong seed, a wrong passphrase, or another card's seed? verify each card with the seeds of its own seats
- (c) APW's command with `--seat-map B,C,F,G`, carol=cosigner:F: exit 1. EXPECTED. stderr: mr: `--seat-map`: item 3 gives seat @2 letter F, but this set's cards give it H and this run does not replace it: give H there (only a `--replace` seat takes a new letter)
- (d) NPF.set_id == NPW.set_id: true (81424ee4d48435b5). APF.set_id == APW.set_id: true (a7b8e6ef825766bb). EXPECTED. Digests and strings differ (NPW 2fd2259e1e97e436 vs NPF 9e73e208e741e0d2; APW d360136ec55f32fc vs APF fe06872503b94780).
  Carol's mk1 plates: plate @0, @1, @2 of NPW == NPF (same `mk encode` strings), plate @3 of APW == APF: all identical. Carol's seat-check values (and alice's and bob's): identical on NPW/NPF and APW/APF. So no plate or value changes; what differs (stdout lines only in one of each pair), by kind: the card digest and every line quoting it (kit notes, re-mint lines, bag label, closing checklist, AT4/AT5 command lines on APW/APF), the card strings, the role-table line for @2 (letter H vs F, `fingerprint c022b94b` on NPW/NPF vs `fingerprint none` on APW/APF), the "seat 2: letter H typed, not checked against a seed (block `hybrid` … `lend`)" line vs the F block line, the carol kit's `ms1 plates: seed H` vs `seed F` and its "seat @2 (letter H): ms1 plate H" / "origin path" note lines, the "kit carol, ms1 plate of seed H/F" lines, and on APW/APF the "if this kit is new to this set" lines (letter and digest). Counts: NPW vs NPF 21 lines each way, APW vs APF 34 lines each way. Full per-line diff is in the log lines `ONLY-W|`/`ONLY-F|`.
- (e) verify <APF> --card <NPF> --network testnet --seeds "<F words>" --keys <OLD plates> --seat-check <OLD values>: exit 0. EXPECTED. stdout last line: "verify: passed". stderr: "seed 1 read as English: flush labor upon fury mask electric long banner lava unusual marriage much dial place ..." / "your seats' seat checks are printed for comparison where a kit asks for them; never keep them beside your seed..."
- (f) NPF with `--seat-map B,C,F` and role left `carol=cosigner:H`: exit 1. EXPECTED. stderr: mr: role carol lists seed H, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, C, F: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)

== RUN 6 (extra): `address --shape 1` with a key for a seat shape 1 does not use ==
N kits: alice mk1 @1,@2 values @1,@2; bob mk1 @0,@2 values @0,@2; carol mk1 @0,@1 values @0,@1. Keys = plate(N@0) plate(N@1) plate(N@2) (N's own "kit mk1 plate" lines); values = union of N's three kits (@0,@1,@2).
- 6a address <N strings> --network testnet --shape 1 --epoch 0 --slot 0 --index 0 --keys plate@0 plate@1 plate@2 --seat-check value@1 value@2 value@0 --height 1000000 --time 1900000000: exit 0. Neither refusal nor warning about @2. Every line:
    this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set 90ecb16b70a1bf19; keep every card of this set together in every kit and give each to `mr` with `--card`
    warning: key @0 alone spends now
    before the first deposit to this shape, check this address on a signer's screen
    shape 1: tip = 1,000,000, ≈ 2030-03-17; this must be the current tip
    shape 1: set id: 90ecb16b70a1bf19
    shape 1: card digest: f79525197a3787c2
    member (0, 0): chain 2, receive chain; shape 1 (id 8ab2d409)
    shape 1: minimum sensible deposit ≈ 79,500 sat
    shape 1 (id 8ab2d409) spending paths at (0, 0): B now; C 52,560 blocks after each deposit confirms
    address (receive, index 0, shape 1 (id 8ab2d409)): tb1q533yuvs3ngu56ylz0gshsddfn89p99zucjp4n28ec8zq5kvsp94sdcrhpj
- 6b same without the @2 key and value: exit 1. Every line:
    this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set 90ecb16b70a1bf19; keep every card of this set together in every kit and give each to `mr` with `--card`
    warning: key @0 alone spends now
    mr: seat @2, letter F: no seed and no plate given: give seat @2's seed with `--seeds` or its mk1 plate with `--keys`; kits that do not hold seat @2's seed hold its mk1 plate; a set made without kits has an extra mk1 plate for seat @2, stored with another seed's ms1 plate (§1a): ask for a copy (an executor-mode heir's kit holds none: its executor's kit does)
    tip = 1,000,000, ≈ 2030-03-17; this must be the current tip
    set id: 90ecb16b70a1bf19
    card digest: f79525197a3787c2
    member (0, 0): chain 2, receive chain; shape 1 (id 8ab2d409)
    minimum sensible deposit ≈ 79,500 sat

== RUN 7 (extra): successor then addendum, verify with the predecessor ==
S = s_(N) (roles alice=creator:B, bob=heir:C, carol=cosigner:H; @2 letter H round 1). SA' = a_args(S) with carol=cosigner:H.
- create SA' as briefed (no --card): exit 2. DIFFERS (expected 0). stderr: mr: `--addendum-to`: card 82436f12287f5fb4 replaced an earlier card, so this run needs every retired card of its chain with `--card` (each card it replaced, directly or through other successors, and each addendum of those), then `--no-other-retired-cards`: fresh letters and the rounds of new seats are read from every card of the chain
  Smallest change that runs: add `--card <N> --no-other-retired-cards`: exit 0. SA' set 9eacee60d0ddb33e digest b749db7a78269446 (1 string). Its notes record `--addendum-to` with card 82436f12287f5fb4, `--card` with card f79525197a3787c2, `--no-other-addenda`, `--no-other-retired-cards`.
- Kit holdings: N alice mk1 @1,@2, values @1,@2 | S alice mk1 @2, values @1,@2 (39bfa5f7e710d3fb:@1=sc:d3d7-92a5-c06e-7adf-f2ec-0a0a-b09d-bd2d, @2=sc:6366-b91e-0457-f790-9373-9052-48ce-6bbf) | SA' alice mk1 @3, value @3 only (9eacee60d0ddb33e:@3=sc:3312-f132-6806-c68a-a61c-b586-bc40-b72b).
- AT14 line (stdout of S, not a kit note): old set 90ecb16b70a1bf19, replaced by 82436f12287f5fb4: take no address from it; keep until `mr export` with the whole chain finds nothing in its swept or dropped shapes
- SA' prints NO "old set …, replaced by …" line (SA' is an addendum, not a replacement).
- Kit notes with an AT53 line (starts "When a newer card for this set reaches you"): present in alice, carol (and dan on SA'); ABSENT from bob (sealed heir) on N, S and SA'. Alice's SA' AT53 line verbatim:
    When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network testnet --seeds "THEIR_SEEDS" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together), THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value: those this kit holds and any new seed of yours, or hot child's ms1 plate, that came with the new card, THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card (one quoted value each), and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the "seat @<i> (letter <L>): origin path" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each), leaving `--keys` out when there is none, and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit
ALICE (seed B; --seeds "<B words>" in every run). q1 = plate(S@2 H r1) + plate(SA'@3) (alice's S and SA' kit plates); v1 = value(S alice @1,@2) + value(SA' alice @3). All 16 alice runs (cards {S | N,S} x plates {q1, q1+N@1, q1+N@1+N@2(F), q1+N@2(F)} x values {v1, v1+N values}) exit 0 with `verify: passed`:
- (a) verify <SA'> --card <S> --network testnet --seeds <B> --keys q1 --seat-check v1: exit 0. Lines:
    seed 1 read as English: bicycle space sample core travel parrot iron fat response wealth consider dentist into boss term sugar once ripple cost record fence boost kiss snow
    your seats' seat checks are printed for comparison where a kit asks for them; never keep them beside your seed: with the seed they test the passphrase
    warning: seat @1: nothing fills it, so `--seat-check` value 1 checks nothing
    warning: `--seat-check` value 2 checks nothing: seat @1 has no key in this run
    card b749db7a78269446 is an addendum of card 82436f12287f5fb4: it belongs to your set
    plate 1 → seat @2
    plate 2 → seat @3, sc:3312-f132-6806-c68a-a61c-b586-bc40-b72b
    seed 1 → seat @0, sc:c79b-b08c-781b-500a-03fc-79fc-5844-f728
    seat @0: confirmed by the Fingerprints TLV
    seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @3: filled by plate 2, tied by `--seat-check`
    seat @0 (letter B): sits in shape 0
    seat @2 (letter H): sits in no shape of this card
    seat @3 (letter G): sits in shape 0
    seat @0 (letter B): still live on card b749db7a78269446, in shape 0
    seat @0 (letter B): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @2 (letter H): still live on card 82436f12287f5fb4, in shape 0
    seat @3 (letter G): still live on card b749db7a78269446, in shape 0
    verify: passed
- (b) (a) with --card <N> before --card <S>: exit 0. Lines:
    seed 1 read as English: bicycle space sample core travel parrot iron fat response wealth consider dentist into boss term sugar once ripple cost record fence boost kiss snow
    your seats' seat checks are printed for comparison where a kit asks for them; never keep them beside your seed: with the seed they test the passphrase
    warning: seat @1: nothing fills it, so `--seat-check` value 1 checks nothing
    warning: `--seat-check` value 2 checks nothing: seat @1 has no key in this run
    card b749db7a78269446 is an addendum of card 82436f12287f5fb4: it belongs to your set
    card 82436f12287f5fb4 is the successor of card f79525197a3787c2: it belongs to your set
    plate 1 → seat @2
    plate 2 → seat @3, sc:3312-f132-6806-c68a-a61c-b586-bc40-b72b
    seed 1 → seat @0, sc:c79b-b08c-781b-500a-03fc-79fc-5844-f728
    seat @0: confirmed by the Fingerprints TLV
    seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @3: filled by plate 2, tied by `--seat-check`
    seat @0 (letter B): sits in shape 0
    seat @2 (letter H): sits in no shape of this card
    seat @3 (letter G): sits in shape 0
    seat @0 (letter B): still live on card b749db7a78269446, in shape 0
    seat @0 (letter B): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @2 (letter H): still live on card 82436f12287f5fb4, in shape 0
    seat @3 (letter G): still live on card b749db7a78269446, in shape 0
    verify: passed
- (c) (b) plus N@1 and N@2(F r0) plates: exit 0. Lines:
    seed 1 read as English: bicycle space sample core travel parrot iron fat response wealth consider dentist into boss term sugar once ripple cost record fence boost kiss snow
    your seats' seat checks are printed for comparison where a kit asks for them; never keep them beside your seed: with the seed they test the passphrase
    card b749db7a78269446 is an addendum of card 82436f12287f5fb4: it belongs to your set
    card 82436f12287f5fb4 is the successor of card f79525197a3787c2: it belongs to your set
    plate 1 → seat @2
    plate 2 → seat @3, sc:3312-f132-6806-c68a-a61c-b586-bc40-b72b
    plate 3 → seat @1
    seed 1 → seat @0, sc:c79b-b08c-781b-500a-03fc-79fc-5844-f728
    seat @0: confirmed by the Fingerprints TLV
    seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @3: filled by plate 2, tied by `--seat-check`
    seat @0 (letter B): sits in shape 0
    seat @1 (letter C): sits in no shape of this card
    seat @2 (letter H): sits in no shape of this card
    seat @3 (letter G): sits in shape 0
    seat @0 (letter B): still live on card b749db7a78269446, in shape 0
    seat @0 (letter B): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @1 (letter C): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @2 (letter H): still live on card 82436f12287f5fb4, in shape 0
    seat @2 (letter F): replaced on card 82436f12287f5fb4; your seed still spends card f79525197a3787c2's funds until they are swept: keep it
    seat @3 (letter G): still live on card b749db7a78269446, in shape 0
    verify: passed
  Note (a)/(b) q1 gives no plate for @1: (a) and (b) warn `seat @1: nothing fills it, so --seat-check value 1 checks nothing` and `--seat-check value 2 checks nothing: seat @1 has no key in this run`; (c) with the N@1 plate has no such warnings. In (c) four plates are given but only three are listed (`plate 1 → seat @2`, `plate 2 → seat @3`, `plate 3 → seat @1`): the N@2 (F r0) plate is silently not used. Still `verify: passed`.
  Extra (b7x): with the N@2 (F r0) plate given and no S@2 (H r1) plate, exit 0 and the F plate is NOT listed ("plate 1 → seat @3", "plate 2 → seat @1"); stderr: "warning: seat @2: nothing fills it, so `--seat-check` value 2 checks nothing" ; stdout: "seat @2 (letter F): replaced on card 82436f12287f5fb4; your seed still spends card f79525197a3787c2's funds until they are swept: keep it". With both H and F @2 plates (any order) the F plate is also not listed and no warning is given: a plate for a replaced seat letter is silently not used, exit 0.
BOB (seed C, sealed heir; earlier brief, kept as a supplement): bob's kits: N mk1 @0,@2 values @0,@2; S mk1 @2 values @0,@2; SA' mk1 @3 values @0,@3. Bob's S+SA' kit plates alone (S@2 H plate, SA'@3 plate) give no @0 plate: `verify` (cards S, or N and S) exits 1: "mr: seat @0, letter B: no seed and no plate given: give seat @0's seed with `--seeds` or its mk1 plate with `--keys`; …". Adding any @0 plate (N@0, S new-to-set @0, SA' new-to-set @0), with or without N@2 (F) plate and N values, exit 0 `verify: passed` in every variant (card S alone or N then S). 24 bob runs, logged in SUMMARY lines.

Not covered: nothing skipped. Fixture changes: SA' needed `--card <N> --no-other-retired-cards`; NPW/APW etc. ran as briefed.

== RUN 8: addendum of S whose shape uses the carried seat @1 (fresh worktree at 3b84e918, target /scratch/cache/batch2-probe-b8-target, scratch test crates/mr-cli/tests/zz_probe_b8.rs; both removed after) ==
SA2 = `create --addendum-to <S> --card <N> --no-other-retired-cards --no-other-addenda --shapes <wsh(multi(2,@1,@3))> --word1 @3=<G word 1> --keys key(C,1,0) key(G,3,0) --role alice=creator:B --role bob=heir:C --role carol=cosigner:H --role dan=cosigner:G` (+ create_output's `--network testnet --no-other-cards-on-these-paths` and the fj1 tip). Round 0 for C@1 was accepted (round 1 not tried). exit 0, only stderr line: "warning: one epoch (no delta): this set never ends, and funds sent to it are found by scanning its 1 slot". SA2 set 88ec826f170a8662 digest 5e0bffe7e8c9706d (1 string).
Alice's kit sheets (the non-note lines of her kit block, her values, and the plate lines that list kit alice):
- N: `ms1 plates: seed B`; `mk1 plates: seats @1, @2`. Values 90ecb16b70a1bf19:@1=sc:817f-2138-5a0b-fcaa-34f7-3559-f2ad-53b6, @2=sc:1478-d931-7b51-8631-cb9c-04a3-3c84-47c2. "kit mk1 plate for seat @1 … (kits alice, carol: one plate each)", "kit mk1 plate for seat @2 … (kits alice, bob: one plate each)".
- S: `ms1 plates: none`; `mk1 plates: seat @2`; `if this kit is new to this set: a copy of card f79525197a3787c2 (set 90ecb16b70a1bf19)`; `if this kit is new to this set: mk1 plates: seat @1 (letter C, round 0), seat @2 (letter F, round 0)`; `if this kit is new to this set: ms1 plates: seed B`. Values 39bfa5f7e710d3fb:@1=sc:d3d7-92a5-c06e-7adf-f2ec-0a0a-b09d-bd2d, @2=sc:6366-b91e-0457-f790-9373-9052-48ce-6bbf (so S gives her a value for @1 but no plate for it). Plate lines: "kit mk1 plate for seat @2 … (kits alice, bob: one plate each)" [H round 1, full command]; "if new to this set, mk1 plate for seat @1 (letter C, round 0) … (kits alice, carol: one plate each)" [full command]; "if new to this set, mk1 plate for seat @2 (letter F, round 0) … (kits alice, bob, carol: one plate each)" [copy-or-mint, XPUB placeholder].
  So S's kit sheet gives alice no new @1 plate of her own: S's @1 plate appears only under "if new to this set", and alice's kit is not new to the set. That "if new" @1 plate is byte-identical to N's @1 plate (same policy-id stubs 9229657a, 205fd1f3; plate strings equal).
- SA2: `ms1 plates: none`; `mk1 plates: seat @3`; `if this kit is new to this set: copies of cards 82436f12287f5fb4 (set 39bfa5f7e710d3fb), f79525197a3787c2 (set 90ecb16b70a1bf19)`; `if this kit is new to this set: mk1 plates: seat @1 (letter C, round 0), seat @2 (letter F, round 0), seat @2 (letter H, round 1)`; `if this kit is new to this set: ms1 plates: seed B`. Values 88ec826f170a8662:@1=sc:f8d0-d493-9977-3314-4519-28c3-292a-e001, @3=sc:5b47-aed1-ae03-7795-e515-41f1-d6d6-4dfd. Plate lines: "kit mk1 plate for seat @3 … (kits alice, bob, carol: one plate each)"; "if new to this set, mk1 plate for seat @1 (letter C, round 0) … (kits alice, carol, dan: one plate each)" [full command, stubs 9229657a, 205fd1f3, a235ee75, so NOT equal to N's @1 plate]; @0, @2 (F r0) and @2 (H r1) "if new" lines are copy-or-mint.
- Checked: of alice's kit plates (N: @1, @2; S: @2; SA2: @3), her N kit's @1 plate is the only @1 plate she holds. SA2 gives her a value for @1 but no plate for it.
Runs (all at alice's kit: `--seeds "<B words>"`; values = her S values + her SA2 values, 4 values; S plates = plate(S@2, H r1); SA2 plates = plate(SA2@3)):
- (a) verify <SA2> --card <S> --network testnet --seeds <B> --keys plate(S@2) plate(SA2@3) --seat-check <4 values> (no N plate): exit 1. First `mr:` line: "mr: seat @1, letter C: no seed and no plate given: give seat @1's seed with `--seeds` or its mk1 plate with `--keys`; kits that do not hold seat @1's seed hold its mk1 plate; a set made without kits has an extra mk1 plate for seat @1, stored with another seed's ms1 plate (§1a): ask for a copy (an executor-mode heir's kit holds none: its executor's kit does)". Its other lines: stderr "seed 1 read as English: bicycle space sample core travel par…" (seed echo), "no seat check printed: seat @1 has no key in this run, and a seat check covers every seat's key"; stdout ends "card 5e0bffe7e8c9706d is an addendum of card 82436f12287f5fb4: it belongs to your set", "plate 1 → seat @2", "plate 2 → seat @3".
- (b) (a) plus her N kit's @1 plate: exit 0. Last stdout line: "verify: passed". Plate/seat lines:
    card digest: 5e0bffe7e8c9706d
    card 5e0bffe7e8c9706d is an addendum of card 82436f12287f5fb4: it belongs to your set
    plate 1 → seat @2
    plate 2 → seat @3, sc:5b47-aed1-ae03-7795-e515-41f1-d6d6-4dfd
    plate 3 → seat @1, sc:f8d0-d493-9977-3314-4519-28c3-292a-e001
    seed 1 → seat @0
    seat @0: confirmed by the Fingerprints TLV
    seat @1: filled by plate 3, tied by `--seat-check`
    seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @3: filled by plate 2, tied by `--seat-check`
    seat @0 (letter B): sits in no shape of this card
    seat @1 (letter C): sits in shape 0
    seat @2 (letter H): sits in no shape of this card
    seat @3 (letter G): sits in shape 0
    seat @0 (letter B): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @1 (letter C): still live on card 5e0bffe7e8c9706d, in shape 0
    seat @1 (letter C): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @2 (letter H): still live on card 82436f12287f5fb4, in shape 0
    seat @3 (letter G): still live on card 5e0bffe7e8c9706d, in shape 0
- (c) (b) plus `--card <N>` (before `--card <S>`) and her N kit's other plate (@2, F r0): exit 0. Last stdout line: "verify: passed". Plate/seat lines:
    card digest: 5e0bffe7e8c9706d
    card 5e0bffe7e8c9706d is an addendum of card 82436f12287f5fb4: it belongs to your set
    card 82436f12287f5fb4 is the successor of card f79525197a3787c2: it belongs to your set
    plate 1 → seat @2
    plate 2 → seat @3, sc:5b47-aed1-ae03-7795-e515-41f1-d6d6-4dfd
    plate 3 → seat @1, sc:f8d0-d493-9977-3314-4519-28c3-292a-e001
    seed 1 → seat @0
    seat @0: confirmed by the Fingerprints TLV
    seat @1: filled by plate 3, tied by `--seat-check`
    seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
    seat @3: filled by plate 2, tied by `--seat-check`
    seat @0 (letter B): sits in no shape of this card
    seat @1 (letter C): sits in shape 0
    seat @2 (letter H): sits in no shape of this card
    seat @3 (letter G): sits in shape 0
    seat @0 (letter B): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @1 (letter C): still live on card 5e0bffe7e8c9706d, in shape 0
    seat @1 (letter C): still live on card 82436f12287f5fb4, in shapes 0 and 1
    seat @2 (letter H): still live on card 82436f12287f5fb4, in shape 0
    seat @2 (letter F): replaced on card 82436f12287f5fb4; your seed still spends card f79525197a3787c2's funds until they are swept: keep it
    seat @3 (letter G): still live on card 5e0bffe7e8c9706d, in shape 0
- Extra (c'): as (c) with `--card <N>` after `--card <S>`: exit 0, output identical to (c).
- Extra (d): (a) plus `--card <N>` (before S), still no N plate: exit 1, the same `mr: seat @1, letter C: no seed and no plate given: …` line. Giving N's card does not fill @1 for her.
- Extra (e): (a) plus SA2's "if new to this set" @1 plate (stubs 9229657a, 205fd1f3, a235ee75) in place of the N plate: exit 0, `verify: passed`, the same plate/seat lines as (b).
- Note on (b) and (c): stderr is only the seed echo and "your seats' seat checks are printed for comparison where a kit asks for them; never keep them beside your seed: with the seed they test the passphrase". The S values for @1 and @2 raise no "checks nothing" warning.
