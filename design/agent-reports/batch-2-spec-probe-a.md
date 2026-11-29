probe a: 20 runs, 18 as expected, 2 differ

Setup: worktree /scratch/cache/batch2-probe-a at 3b84e918 (since removed), scratch test crates/mr-cli/tests/zz_probe_a.rs. All runs `mr` argv-style, network signet, tip `--height 323000 --time 1793000000`, `--preset none`. Heir card: carol's card OPEN in X, Y, Y+dave and PP (`--heir-card carol=open`, per the correction). An earlier exploratory X run with carol sealed (default) was only used to see the output format; no row below uses it. Nothing was committed. Raw stdout/stderr of every run: /scratch/cache/batch2-probe-a-out/<label>.{out,err}.
Seats: A fp 5436d724, H fp 0d9250da, I fp 61d264e9, P fp 244c267a, G fp 4a2af669, J fp 8a682d68 (A with passphrase pp-test: fp 0f395a67). Words are the brief's vectors (A = abandon x23 art, H = legal winner ... title, I = letter advice ... bless, P = zoo x23 vote, G = hamster ... length, J = panda ... inside).

## Fixtures (create argv, seeds by letter, rec(<L>@<path>), paths m/270028'/1'/<seat>')
- X: `create "wsh(multi(2,@0,@1,@2))" --network signet --height 323000 --time 1793000000 --seeds <A> <H> <I> --keys @0=rec(A@m/270028'/1'/0') @1=rec(H@m/270028'/1'/1') @2=rec(I@m/270028'/1'/2') --preset none --no-other-cards-on-these-paths --role alice=creator:A --role bob=cosigner:H --role carol=heir:I --heir-card carol=open` -> exit 0, set id 228fcfb56eafb25c, digest 6b22cefade83128f. Kits: alice mk1 plates @1,@2; bob @0,@2; carol @0,@1.
- Y: same template/tip, `--seeds <P> <G> <J> --keys @0=rec(P@..0') @1=rec(G@..1') @2=rec(J@..2') --preset none --sibling <X strings> --role alice=creator:P --role bob=cosigner:G --role carol=heir:J --heir-card carol=open` (no `--no-other-cards-on-these-paths`, the sibling answers it) -> exit 0, set id 18e7cbcb12f204e3, digest d4f03899a3daf80e (matches the expected digest). Kits: alice (seed P) mk1 plates @1,@2; bob (seed G) @0,@2; carol (seed J) @0,@1. bob's Y values: `18e7cbcb12f204e3:@0=sc:32aa-2ab9-f588-4385-565e-3c88-1997-8d7d`, `18e7cbcb12f204e3:@2=sc:20e6-b480-1cb8-b031-544c-71ad-d5d1-c5a4`.
- Y+dave: Y's argv plus `--role dave=helper` -> exit 0, same set id and digest as Y. dave's kit: ms1 plates none, mk1 plates @0,@1,@2, values for @0,@1,@2.
- A (addendum of Y): `create --shapes <file: template wsh(multi(2,@0,@2)) / slots none> --network signet <tip> --addendum-to <Y> --seat-map P,G,J --keys @0=rec(P@0) @2=rec(J@2) --role alice=creator:P --role bob=cosigner:G --role carol=heir:J --heir-card carol=open --no-other-addenda --no-other-cards-on-these-paths` -> exit 0, set id 78d2f1bcf28591f6, digest 0cd78edcf8257ffb.
  Changes needed to make A run (refusals): (1) with `--seeds <P> <G> <J>` and keys only for @0,@2: `mr: seed 2 (letter G, fp 4a2af669) has seat @1's fingerprint, but its key at m/270028'/1'/1' is not the one given for that seat: ...` -> replaced `--seeds` by `--seat-map P,G,J`; (2) without a sibling answer: `mr: the sibling question is mandatory: pass every existing mr1 or md1 card of yours on these origin paths with --sibling CARD, or attest there is none with --no-other-cards-on-these-paths` -> added `--no-other-cards-on-these-paths`.
  A's kits: alice/bob/carol each list `mk1 plates: none`, `ms1 plates: none` plus `if this kit is new to this set: mk1 plates: ...` lines; A's stdout has no `kit mk1 plate for seat` lines, so bob gets no new A plates. bob's A values: `78d2f1bcf28591f6:@0=sc:b3a9-a6a9-13d9-7986-169b-6516-46f7-55fd`, `78d2f1bcf28591f6:@2=sc:41d7-17da-7651-faa3-0569-6865-b7be-8cba`.
- E: `create "wsh(multi(2,@0,@1,@2))" --network signet <tip> --seat-map P,A,H --keys @0=rec(P@0) @1=rec(A@1) @2=rec(H@2) --preset none --no-other-cards-on-these-paths --role alice=creator:P,A --role bob=cosigner:H --role carol=heir:P --role dave=helper --heir-card carol=executor:dave` -> exit 0, set id e748cfb8e403e236, digest 917a2d111af2f3d1. Kits: alice (ms1 P, A) mk1 plate @2 only; bob (ms1 H) mk1 plates @0,@1; carol (ms1 P) mk1 plates none, card none (with executor dave); dave (helper) mk1 plates @0,@1,@2.
- E2: E plus `--role erin=heir:P` (erin sealed by default) -> exit 0, same set id and digest as E.
- E order check: dave listed BEFORE carol (`--role alice=... --role bob=... --role dave=helper --role carol=heir:P --heir-card carol=executor:dave`) -> exit 0, no refusal, identical set id and digest to E. Dave listed after carol (E itself): exit 0. So the order does not matter.
- PP: X's argv with `--passphrase 1=pp-test` and `@0=rec(A+pp-test@m/270028'/1'/0')` -> exit 0, set id 793a036f56d01325, digest ac654b344f0a844c. @0 carries fp 0f395a67. Plates: alice @1,@2; bob @0,@2; carol @0,@1. @0's plate is held by bob and carol; @0's value is held by bob and carol (alice's kit has no @0 plate and no @0 value).
  PP values: bob `793a036f56d01325:@0=sc:1ed1-4c9e-7b9e-6cdb-5d9b-a331-f0bd-3906`, `...:@2=sc:7253-83e7-2e70-1d05-3c56-bd6f-56e8-81e8`; alice `...:@1=sc:e01a-0311-5823-bf7f-79da-09c6-79db-1403`, `...:@2=sc:7253-83e7-2e70-1d05-3c56-bd6f-56e8-81e8`.

Note on stderr: every run that takes `--seeds` prints `seed N read as English: <words>` as its first stderr line; below I give that as 'line 1' only where it is the first line and then also the first `mr:`/error line, which is the refusal.

## Run 1: Y's stdout
EXPECTED (measured only). Line 189 of 205 stdout lines:
```
  (2) put the new card and its plates in every kit, with the kit's new set id and digest lines as its current ones, and its extra plates at their places, and run `mr verify MR1_CARD --network signet --digest d4f03899a3daf80e` and `mr verify MR1_CARD --network signet --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at each kit, THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes give
```
The closing-checklist line beginning "each co-signer, and each heir whose card is open, runs" is stdout line 199, i.e. printed AFTER the move order (the order is lines 187-192: header 187, steps (1)-(4) 188-191, 'at every kit' line 192; checklist header 197). The lines of the `closing checklist:` block (lines after `set id` read as that block; the whole stdout has `set id` on 11 lines), verbatim:
```
closing checklist:
  - this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network signet --set-id 18e7cbcb12f204e3 --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each
  - each co-signer, and each heir whose card is open, runs `mr verify MR1_CARD --network signet --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS` at their kit, THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments their kit notes give, each with its flag
  - record the set id 18e7cbcb12f204e3 and the card digest d4f03899a3daf80e in every kit, with the horizon and own-wallet marks printed beside them, and check each kit's card with `mr verify MR1_CARD --network signet --digest d4f03899a3daf80e` before the first deposit and before the old set is swept
  - `verify --keys` is part of minting for every card: it checks the plates against the card
  - a Jade holds at most 16 registrations: delete old members' registrations before registering new ones
  - a Coldcard signs as the first registered wallet with the same keys unless you start from the member's own wallet (Settings > Multisig/Miniscript > <wallet> > Sign PSBT, then load the PSBT from microSD, Virtual Disk, NFC or QR) or a host sends that wallet's name over USB; if it refuses ('spk mismatch') or shows another member's name, sign that way; one member per PSBT
  - before the first deposit, compare the seat check of every seat a plate fills with that seat's holder's (`mr verify MR1_CARD --network signet --seeds "SEEDS" --keys "KEY_1" "KEY_2"`, given a key for every seat, prints each plate's; a holder reads their own on their seed's line of the `mr verify` run with their own seed that their kit names, or, for a seed with a passphrase left out of that run, on their device record's line ("record K → seat @I, sc:X"); never keep your own seat's value beside your seed: with the seed it tests the passphrase)
  - before the first deposit to shape 0 (id 5ab89b61), register shape 0's policy on a signer and check its first `mr address --shape 0` on the screen
```

## Run 2: bob's Y kit (seed G; Y plates @0,@2; Y values @0,@2)
- r2a: `mr verify <Y> --network signet --seeds seed(G) --keys plate(Y@0) plate(Y@2) --seat-check value(Y@0) --seat-check value(Y@2)`: exit 0; stderr line 1: `seed 1 read as English: hamster diagram private dutch cause delay private meat slide toddler razor book happy fancy gospel tennis maple dilemma loan word shrug `
  - stdout: `verify: passed` -> EXPECTED
- r2b: `mr verify <Y> --network signet --keys plate(Y@0) plate(Y@2) --seat-check value(Y@0) --seat-check value(Y@2)` (Y's step-(2) second command, THEIR_KIT_PLATES and THEIR_KIT_SEAT_CHECKS filled): exit 1; stderr line 1: `no seat check printed: seat @1 has no key in this run, and a seat check covers every seat's key`
  - stderr: `no seat check printed: seat @1 has no key in this run, and a seat check covers every seat's key`
  - stderr: `mr: seat @1, letter G: no seed and no plate given: give seat @1's seed with `--seeds` or its mk1 plate with `--keys`; kits that do not hold seat @1's seed hold its mk1 plate; a set made without kits has an extra mk1 plate for seat @1, stored with another seed's ms1 plate (§1a): ask for a copy (an executor-mode heir's kit holds none: its executor's kit does)`
  - stdout:  -> DIFFERS (expected exit 1, "seat @1, letter G: no seed and no plate given"): the message the brief expects is stderr line 2 (the `mr:` line); stderr line 1 is `no seat check printed: seat @1 has no key in this run, and a seat check covers every seat's key`; stdout is empty
- r2c: `mr verify <Y> --network signet --seeds seed(G) --keys plate(Y@0) plate(Y@2) plate(X@0) plate(X@2) --seat-check value(Y@0) --seat-check value(Y@2)` (X@0, X@2 = bob's X kit's plates): exit 1; stderr line 1: `seed 1 read as English: hamster diagram private dutch cause delay private meat slide toddler razor book happy fancy gospel tennis maple dilemma loan word shrug `
  - stderr: `mr: the seating rule fails: plate 3 at seat @0's path m/270028'/1'/0' carries fingerprint 5436d724, but the card declares 244c267a for seat @0: most likely another wallet's plate, or the seat's seed exported without its passphrase; its seat check at seat @0 is sc:05e3-91f5-621c-7012-a25d-0c7f-adf7-570f; see "If a seat's key is in doubt" in `mr --help``
  - stdout:  -> EXPECTED
- r2d: `mr verify <Y> --network signet --digest d4f03899a3daf80e`: exit 0; stderr line 1: `<none>`
  - stdout: `verify: passed` -> EXPECTED
- r2b2 (extra, same as r2b without the values): exit 1, same two stderr lines as r2b.

## Run 3: Y+dave at dave's kit
- r3: `mr verify <Y+dave> --network signet --keys plate(Y+dave@0) plate(@1) plate(@2) --seat-check value(@0) --seat-check value(@1) --seat-check value(@2)`: exit 0; stderr: none; stdout: `verify: passed` -> EXPECTED.

## Run 4: E
E's seat lines (stdout lines 26-28), verbatim:
```
seat 0: letter P typed, not checked against a seed (block `useless` … `zoo`): the holder of that seed must run `mr verify MR1_CARD --network signet --seeds "THEIR_SEED" --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at their kit before the first deposit
seat 1: letter A typed, not checked against a seed (block `abandon` … `avocado`): the holder of that seed must run `mr verify MR1_CARD --network signet --seeds "THEIR_SEED" --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at their kit before the first deposit
seat 2: letter H typed, not checked against a seed (block `hybrid` … `lend`): the holder of that seed must run `mr verify MR1_CARD --network signet --seeds "THEIR_SEED" --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at their kit before the first deposit
```
(E2 prints the same three lines, see run 7.) Runs:
- r4 (the lines above): EXPECTED.
- r4a: `mr verify <E> --network signet --seeds seed(P) seed(A) --keys plate(E@2) --seat-check value(E@2 from alice's kit)`: exit 0; stderr line 1 `seed 1 read as English: zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo ...`; stdout `verify: passed`, plus `plate 1 → seat @2, sc:b302-db51-9994-3c20-0280-de35-c86c-2e9e`, `seed 1 → seat @0, sc:9da9-...`, `seed 2 → seat @1, sc:f12d-...`, `seat @2: filled by plate 1, tied by `--seat-check``. -> DIFFERS (expected "verify: passed, but seat @2 is only filled"; no such wording appears; the passing form is exactly this one, alice's kit holds one plate (@2) and one value (@2), and the value is what makes the seat 'tied'. Without the value I did not run it).
- r4b: `mr verify --network signet --seeds seed(P) --seat-lines <file: carol's kit's "seat key:" line (1 line, seat @0)>`: exit 0; stderr: none beyond the seed echo; stdout `seed 1 → seat @0 (agrees with its seat-key line)`, `verify: passed for the seeds these lines name` -> EXPECTED.
- r4c: `mr verify --network signet --seeds seed(P) --keys`: exit 2; stderr line 1: `error: a value is required for '--keys <mk1…|records>...' but none was supplied` -> EXPECTED.

carol's kit (E) notes, verbatim (`notes:` block; the kit header lines are `ms1 plates: seed P`, `mk1 plates: none`, `card: none (the card and the mk1 plates are with executor dave)`):
```
set id e748cfb8e403e236
card digest 917a2d111af2f3d1: the card with this digest is with executor dave; when you have it, run `mr verify MR1_CARD --network signet --digest 917a2d111af2f3d1` on it first; card length: 69 characters, `mr1` included, in 1 string
network: signet; every `mr` command for this card takes `--network signet`
member (0, 0), the first receivable at this run's tip: @0, @1, @2 any time
this kit's seat-key lines let a thief of this kit test passphrase guesses offline: use a strong passphrase and never store it with the kit
to put a seed on a signer, enter its words, never its ms1 string: decode the plate to its words offline (on the offline computer, in a shell started with history off, `ms decode -`, then type the plate's string and end with Ctrl-D on a line of its own (end of input); never the string on the command line, which ms-cli has refused since 0.17.0 after the shell has saved it; or by hand, below) and use the signer's import by words (a Coldcard takes 12, 18 or 24 English words; a 15- or 21-word seed, or one in another list, needs another signer). Never use a Coldcard's Import Codex32, or any codex32 import, on an ms1 plate: it reads an ms string as a raw master secret, not as words; Coldcard refuses these plates' lengths, and a string it took would restore another wallet. By hand: ignore spaces and hyphens, read upper and lower case alike, drop the first 9 characters (`ms10entrs`) and the last 13 (the checksum); read each other character as 5 bits by its place in `qpzry9x8gf2tvdw0s3jn54khce6mua7l` (q = 0, l = 31); join them, read bytes of 8 bits and drop the 0 to 4 bits left over (all 0s). A first byte of 00: the rest is the seed's entropy, read in the BIP-39 English list unless this kit's notes give a language for this plate's letter (then decode with `ms decode --language LANGUAGE -`, type the plate's string and end with Ctrl-D, LANGUAGE the language those notes give). A first byte of 02: the second byte names the list (0 English, 1 Japanese, 2 Korean, 3 Spanish, 4 Chinese simplified, 5 Chinese traditional, 6 French, 7 Italian, 8 Czech, 9 Portuguese) and the entropy starts at the third byte. Never write the words in another list. The entropy is 16, 20, 24, 28 or 32 bytes for 12, 15, 18, 21 or 24 words; read its bits 11 at a time, each a word's place in the list, counting from 0. The last word is short: its remaining 7, 6, 5, 4 or 3 bits are the start of its place, and the rest of its place is a checksum that needs a computer (the first 4 to 8 bits of the entropy's SHA-256); without one, use the signer's last-word tool where it has one: from a Coldcard's list of valid last words take the one word whose place starts with those bits, or, for 12 or 24 words, give a SeedSigner's Calc final word those bits. Checking the plate's own checksum also needs a computer. Where a plate carries a Standard SeedQR, a signer that scans one (SeedSigner, Coldcard Q) reads each English word as its place in the list, counting from 0, written as 4 digits ('12' as 0012).
if a seed in this kit has a passphrase of its own, rehearse it every year on the signer that holds the seed, never wiping or re-importing the seed for this check; check it against the master fingerprint this kit's seat-key line for its seat gives, never the card in the bag (or with the executor). If you cannot recall it: deposit nothing more to this card's shapes, and never power off or update a signer that still has it; see "Rehearsing a seed's passphrase" in `mr --help`
the card and the plates that find this set's funds are with executor dave: your seeds find and spend this set's funds only with that kit, or with the card of another kit and, unless the card carries every seat's xpub, its plates; with that kit, recovery is `mr verify MR1_CARD --network signet --digest 917a2d111af2f3d1`, then `mr export MR1_CARD --network signet --seeds "THEIR_OWN_SEED" --keys EXECUTOR_KIT_PLATES EXECUTOR_KIT_SEAT_CHECKS --height HEIGHT --time TIME`, MR1_CARD and EXECUTOR_KIT_PLATES the card and mk1 plates executor dave's kit holds for you, EXECUTOR_KIT_SEAT_CHECKS the `--seat-check` arguments executor dave's kit notes give for set e748cfb8e403e236, each with its flag, and HEIGHT and TIME the chain tip's height and time when you run it (a seed with a passphrase cannot fill its seats in `export` yet, as `mr` takes no passphrase: leave it out of `--seeds`, since that kit's plates fill its seats; when every seed you hold has one, give no `--seeds`: the plates still find this set's funds, and you spend them with your signer)
this kit alone cannot find this set's funds: the card is with executor dave
seat @0 (letter P): origin path m/270028'/1'/0'
seat @1 (letter A): origin path m/270028'/1'/1'
seat @2 (letter H): origin path m/270028'/1'/2'
this card is read by `mr`; its format is the `mr1` specification: keep a copy of both with the kits
seat key: seat @0 (letter P): origin path m/270028'/1'/0', xpub tpubDDo2Qo3oiq4c35g2uJUr4HtKkoQcNCnAE5CxxtyoePPR9F5dcj57TJRpmSDnyvhJwLhdZXkxcEi4j5A6EoRvRrTjD47MzxUh5U8WTMxcpZf, fingerprint 244c267a
this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set e748cfb8e403e236; keep every card of this set together in every kit and give each to `mr` with `--card`
If a shape shows no funds: it may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal
A: abandon … avocado
B: avoid … cable
C: cactus … copper
D: copy … divide
E: divorce … exit
F: exotic … garment
G: gas … husband
H: hybrid … lend
I: length … morning
J: mosquito … paper
K: parade … quiz
L: quote … say
M: scale … soup
N: source … that
O: theme … useful
P: useless … zoo
alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
```

## Run 5: PP at alice's kit
- r5a: `mr address <PP> --network signet --epoch 0 --slot 0 --index 0 --height 323000 --time 1793000000 --keys plate(PP@0) plate(PP@1) plate(PP@2) --seat-check value(PP@0, bob's) --seat-check value(PP@1, alice's) --seat-check value(PP@2, alice's)` (no `--seeds`): exit 0; stderr line 1: `this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set 793a036f56d01325; keep every card`
  - stderr: `before the first deposit to this shape, check this address on a signer's screen`
  - stdout: `address (receive, index 0, shape 0 (id a8eb8134)): tb1q6rsqqynkadlquy2mprvzuprhrjmp52lrtyw4wqmw78ant24lhd9sjq7mrn`
  -> EXPECTED (exit 0)
- r5b: same, `--keys` plates @0 @1 @2 but only alice's values @1 @2 (no value for @0): exit 1; stderr line 1: `this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set 793a036f56d01325; keep every card`
  - stderr: `mr: seat @0: filled by plate 1, but nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes give for set 793a036f56d01325, seat @0 (for an extra plate, the value on its label); if seat @0 is your own seed's, give the seed with `--seeds`, which ties it; otherwise, if the kit notes give no seat check for seat @0 nor for any other seat of set 793a036f56d01325, they predate seat checks: re-print them from the kit's re-mint note (`create` or `upgrade` again, which gives the same c`
  -> EXPECTED
- r5c: `mr address <PP> --network signet --epoch 0 --slot 0 --index 0 <tip> --seeds seed(A, no passphrase) --keys plate(PP@1) plate(PP@2) --seat-check value(PP@1) --seat-check value(PP@2)`: exit 1; stderr line 1: `seed 1 read as English: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon ab`
  - stderr: `mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 5436d724, not the card's 0f395a67: a wrong seed or a wrong passphrase? (`verify`, `member` and `address` take no passphrase yet: if seed 1 has one, leave it out and give seat @0's mk1 plate with `--keys` (kits that do not hold seat @0's seed hold its mk1 plate; a set made without kits has an extra mk1 plate for seat @0, stored with another seed's ms1 plate (§1a): ask for a copy (an executor-mode heir's kit holds none: its execut`
  -> EXPECTED
- Kit holdings for @0 in PP: plate held by bob and carol, value held by bob and carol (and none in alice's kit).

## Run 6: A, at bob's kit (Y plates @0,@2 + X marked old)
AT53 line, verbatim (identical in alice's, bob's and carol's A kit notes; stdout lines 84, 130, 176 at 4-space indent):
```
When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network signet --seeds "THEIR_SEEDS" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together), THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value: those this kit holds and any new seed of yours, or hot child's ms1 plate, that came with the new card, THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card (one quoted value each), and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the "seat @<i> (letter <L>): origin path" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each), leaving `--keys` out when there is none, and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit
```
A has no new plates for bob, so the fill is: `mr verify <A> --card <Y> --network signet --seeds seed(G) --keys plate(Y@0) plate(Y@2) --seat-check <bob's Y values @0 @2> --seat-check <bob's A values @0 @2>`.
- r6a: (a) as above: exit 0; stderr line 1: `seed 1 read as English: hamster diagram private dutch cause delay private meat slide toddler razor book happy `
  - stdout: `verify: passed`
  - stdout: `card 0cd78edcf8257ffb is an addendum of card d4f03899a3daf80e: it belongs to your set`
  -> EXPECTED
- r6b: (b) (a) plus seed H in `--seeds`: exit 0; stderr line 1: `seed 1 read as English: hamster diagram private dutch cause delay private meat slide toddler razor book happy `
  - stderr: `warning: seed 2 (letter H, fp 0d9250da) fills no seat of this card: not checked here; verify it with its own card`
  - stdout: `verify: passed`
  -> EXPECTED
- r6c: (c) (a) plus `--card <X>`: exit 1; stderr line 1: `mr: card 6b22cefade83128f names no card given: it is not a later card of this set; ask the sender`
  - stderr: `mr: card 6b22cefade83128f names no card given: it is not a later card of this set; ask the sender`
  -> EXPECTED
- r6d: (d) (a) plus plate(X@0) plate(X@2) in `--keys`: exit 1; stderr line 1: `seed 1 read as English: hamster diagram private dutch cause delay private meat slide toddler razor book happy `
  - stderr: `mr: the seating rule fails: plate 3 at seat @0's path m/270028'/1'/0' carries fingerprint 5436d724, but the card declares 244c267a for seat @0: most likely another wallet's plate, or the seat's seed exported without its passphrase; its seat check at seat @0 is sc:9c9d-2c40-5cf0-95c2-68a9-03a7-bba5-6746; see "If a seat's key is in doubt" in `mr --help``
  -> EXPECTED
- r6e: (e) `--card <Y's md1 string>` in place of `--card <Y>`: exit 2; stderr line 1: `error: a card argument is an md1 string (not echoed), not an mr1 string; a card is its mr1 strings`
  - stderr: `error: a card argument is an md1 string (not echoed), not an mr1 string; a card is its mr1 strings`
  -> EXPECTED

## Run 7: E2 (adds erin, sealed)
- r7: create exit 0 (same set id e748cfb8e403e236 and digest 917a2d111af2f3d1 as E). Its seat-0 line (stdout line 26), verbatim:
```
seat 0: letter P typed, not checked against a seed (block `useless` … `zoo`): the holder of that seed must run `mr verify MR1_CARD --network signet --seeds "THEIR_SEED" --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at their kit before the first deposit
```
  Identical to E's seat 0 line. -> EXPECTED (no expectation given).
