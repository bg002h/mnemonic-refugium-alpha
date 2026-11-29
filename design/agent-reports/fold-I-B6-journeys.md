# fold-I-binary-B6.md §5, lines 2023–2124: "Journeys"

> Copied verbatim from `handoffs/seed-set-card/fold-I-binary-B6.md` in the
> project's shared folder, as relayed by the coordinator session on
> 2026-10-07 23:23 UTC (HTML entities of the relay decoded: `&lt;` → `<`,
> `&gt;` → `>`). J3c is inside the J3b bullet. Where B6 and the merged spec
> (11b3cdde) disagree, the spec wins.

-----
## 5. Journeys (inside scope, walked end to end)

Alice (creator), heirs Bob and Carol, co-signers Dan and Eve. Letters: root 1 =
A; Alice B, C (E, F, H in J3); Bob D; Carol G.

- **J1 First card, owner + heir.** Letters settled (B hers, D Bob's); `mr root
  --letters B,D --from dice` (99 rolls) on paper, its passphrase chosen first; `mr child --network mainnet`
  (words at its prompt) prints B's and D's words; B on her signer, D on a sitting
  signer, both keys exported; on the offline computer, `create
  wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560)))) --root - --keys @0=REC_B
  @1=REC_D --role alice=creator:B,D --role bob=heir:D --seat-map B,D`: T20c
  passes both keys. Prints: the ms1 string for Bob's plate of D and root 1's
  ms1 string, both on stderr (WF9-I2, RF9-I1); the heir plate check; the
  kit lines (card, root plate apart, notes, no mk1 plate, two extras at the
  extras' place); the bag label; the passphrase line. Root plate engraved from
  the ms1 string `create` printed for root 1; T8 (`--check`, the string typed) from it: exit 0;
  Bob's plate, the mk1 plates and extras engraved; on the offline computer, in
  the history-off shell (the words prefix), T20 on keys exported again:
  exit 0, `record 1 → seat @0`; the extras lines and Bob's heir plate check
  pass; the signer-screen line for shape 0; the bag sealed, the sitting signer
  wiped; only then papers and draw record destroyed and the offline computer
  wiped. Deposit. Had T8 failed twice: nothing
  deposited, words removed, card, plate D, extras and papers destroyed, J1 run
  again from the plate.
- **J1x Wrong signer.** Alice's signer took a passphrase out of habit: `create`
  refuses with T20c at step 5 (no card exists yet); had the passphrase slipped
  in only when she reloaded after `create`, T20, given the key she exports
  again from that signer, exits 1 with the seating-rule line (probe, §3.3).
  Had she typed one passphrase into `mr child` and another into `create`,
  T20r's fingerprint (with its T23 sentence) differs from the one `mr child`
  showed: P1 §4's cause (a); had she run `mr child` on signet, T20r's
  network and base index differ: cause (b). With mask {B} only (one child
  seat), every failure of that seat gets T20r too (JF7-I1, SF7-I3): a `mr
  child --network signet` slip stops at cause (b), two passphrases at cause
  (a), a signer passphrase at cause (c), each told apart by the values T20r
  prints and P1 §4's order. Had she written `create`'s printed
  fingerprint by hand over a reloaded signer's export that took a passphrase,
  T20 exits 1 with the `same_fp` line and its new clause, which ends with
  fold H's seat-key pointer (WF7-I1, §3.3; P1 §5 has the root child's branch).
- **J2 2-of-3 + heir.** Seats @0 B (Alice), @1 Dan, @2 Eve, @3 D (Bob); `--keys
  @0= @1= @2= @3=`, `--role dan=cosigner:<L>`, `creator:B,D`, `--seat-map
  B,<Dan>,<Eve>,D`. Dan's letter A: the labels line, nothing refuses. Dan's
  letter C (in no mask): a plain seat, unchecked by T8. Dan's letter B: T6
  with the root-refusal tail; P1 §4 leads to a new root with another mask,
  Dan's seed untouched. Report: "after 52560 blocks,
  root 1 alone spends the heir path". T20 with Dan's and Eve's records (probe:
  exit 0, `record 1 → seat @0`, "passed, but seats @1, @2 are only filled"); T8.
  Alice's kit: root plate, card, notes, mk1 plates for @1, @2.
- **J3 3-of-5 + two heirs across shapes.** Shape 0
  `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(52560))))`, shape 1 `…
  multi(3,@0,@1,@2,@4,@5) … pkh(@6)`, shape 2 `… multi(2,@4,@5) … pkh(@3)`; `mr
  root --letters B,C,D,E,F,G,H --from pills`; `--keys` for all seven (five of
  her signers, two sitting signers for D and G); `--role
  alice=creator:B,C,D,E,F,G,H --role bob=heir:D --role carol=heir:G --seat-map
  B,C,E,D,F,H,G`. Seven children, 7 xpubs, ~5 chunks, seven extras at the
  extras' place. Report: "root 1's children alone spend shapes 0, 1 and 2 at
  once"; every printed `member` and `address` line names its `--shape`. Two heir
  plate checks; T8; T20 ×5; three signer-screen lines, one per shape.
- **J3b Two roots.** `--root - --root -` (two prompts), masks {B, C, D, G, H} and
  {E, F}: the notes say which made which; a letter in both masks is refused; T8
  runs once per root over its own mask, and the destroy line keeps, for each
  root, the plate that passed it (B3, WB2-I1). **J3c Mask mismatch.** Root 1's mask
  lists C but Alice brings her old C as `--seeds` with its own key: refused
  ("seed … is not root 1's child C: one letter is one seed", the tail; P1 §4:
  drop the seed or make a new root without C); root 1's mask lists I, which
  no seat takes: T11m; Carol decides on a passphrase after the root was made
  and brings her own G with `--keys @6=`: T20c, whose tail says "never wipe a
  signer that holds someone else's seed" and which prints no "wipe" or
  "load" remedy; P1 §4 then leaves Carol's signer untouched and makes a new
  root without G (RF9-I3) (JF4-I1's trap, now refused before any card
  exists; the root was on paper, so nothing is destroyed but the paper).
- **J4 Hot child.** J1's template plus `@2` in a second shape that uses it:
  `--shapes FILE --hot-child B:24 --hot @2 --first-hot-child B --seat-map
  B,D,hot`. The search is today's; the notes print the run's `--first-hot-child B`
  for the re-mint as today. A hot child with letter A is allowed and labelled by
  its parent (two letter-A plates: the kit line of §2.2).
- **J5 Spending over time.** `address --shape k`, `member --shape k`, `current
  --shape k`, epochs and rounds as today; the weaker-shape warning on `address`.
  Nothing new is needed.
- **J7 Heir sweep from a sealed bag.** Bob opens his bag, runs `verify
  --digest`, then `export --seeds BOB_PLATE --keys <bag's mk1 plates>`; his
  plate D seats by letter and fingerprint; `--shape` is in every printed spend
  stem. The root is nowhere in his kit.
- **J8 Heir with a passphrase.** Carol brings her own seed, letter K (in no
  mask): `--keys @6=` from her signer, `--seat-map … K`, `carol=heir:K`, not in
  Alice's list; no words printed, no seed step; today's bag text. Her
  passphrase is in no kit (18:21 (2)); `create` prints T22 for it only if it
  is given to `create`. Had her T20 export slipped without her passphrase,
  T20's line says never to wipe a signer that holds someone else's seed, and
  P1 §5's branch for someone's own seed has her export again with it
  (RF9-I4).
- **J11 Recovery from plates only** → §4.2 (her own letters only; the
  load, the destroy clause and the wipe line are P1 §7).
- **J12 Every card copy lost.** The re-mint sheet (§4.3): the shapes file and
  `--room` as printed, `mr child --letters …` (no card) for the words, each
  seat's extra plate (or a sitting signer) for the key, the hot-child input as
  the sheet says; the digest matches the kit's or the re-mint is wrong (retype
  the root's passphrase first).
- **Any later card** (a move, a new shape, a dropped or added person): later
  cards follow today's rules; root-made seeds are ordinary seeds given by their
  words or keys; anything about rotation, replacement or loss is fold J.
-----
