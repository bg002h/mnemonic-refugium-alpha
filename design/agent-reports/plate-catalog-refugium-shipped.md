# Plate catalog: refugium-shipped (mr CLI, mr-gui, refugium-view, refugium-node)
Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Read-only; uncommitted. Date 2026-11-15.
Bins run: `mr 0.1.0-alpha.1 (4e927cc7)`, ms 0.20.4, mk 0.16.0, md 0.20.7, mnemonic 0.106.0. Network signet. Seeds: BIP-39 test vectors (`abandon x23 art` = seed A; `legal winner thank year wave sausage worth useful x2 ... title` = seed H; `zoo x23 vote` = P) and a throwaway root from seeded dice. Raw runs: `/scratch/cache/plate-catalog/refugium-shipped/` (c1.* = non-root card, r1.* = root card, h1.* = hot child, chk*.* = `mr child --check`). Cites: mr = mnemonic-refugium@4e927cc7, rw = refugium-wallet@02fa78ac, tk = mnemonic-toolkit@9069ad83.

## 0. Creation sequence as shipped
Holder-facing order is printed by `mr procedure the-first-sitting` (md5 573d883c...; mirrored word for word at tk:docs/manual/src/40-cli-reference/45-mr.md:638 "3. The first sitting"; storage table :1027). Root-mode steps: 1 settle seat map (no artifact); 2 `mr root --letters L --from coins|dice|pills` (prints 24 root words on stderr, paper); 3 `mr child --network N --letters L` (24 words per letter, paper); 4 load each child on a signer, export key at seat path; 5 `mr create ... --root - --root-first-card --keys ... --role ... --seat-map ... > report.txt` (stdout report: card, kit notes, checklist; stderr: ms1 strings); 6 engrave root plate (ms1 from stderr); 7 `mr child --check ... MR1_CARD` on the plate (exit 0); 8 engrave card, heir plates, mk1 plates, extras; print kit notes; closing-checklist `verify` lines; 9 close: seal bags, destroy paper root/children/draws, wipe computer. Non-root create (c1) has no steps 2-3,6-7: seeds typed to `create`, closing checklist (c1.out "closing checklist:") is the order: engrave card -> `mr verify MR1_CARD --set-id ... --seeds ... --keys ...` -> co-signer/heir verify lines -> digest check in every kit -> signer-screen line before first deposit.
GUI order (rw:crates/refugium-view/src/wizard/step.rs, 9 steps): Setup, People and roles, Seeds and keys, Check and mint, Plate plan, Engrave, Closing sitting, Register signers, First address. The GUI shows mr's text as tiles (rw:crates/refugium-view/src/create/kits.rs:1-60 reads mr's `  ms1 plates:` / kit lines); it invents no plate label of its own.
Order facts: the card (and so set id/digest) exists only after keys are exported (step 4), so the root plate is engraved after `create` accepts (step 6, "engrave this ms1 string" is printed by `create` on stderr). `mr root` prints "engrave this root only after `create` accepts it".

## 1. Plate entries
### 1.1 mr1 card (SHIPPED)
2. `mr create` (step 5; c1.out line 239-240 "card:"); `mr upgrade` (md1 -> mr1), `--addendum-to`/`--supersedes` for later cards. Holders: every kit holds a copy (creator kit; heir bag; second copy at extras' place in root runs, proc "Where each item is stored").
3. Mixed, public-ish: template, deltas, slot table, seat map, seat fingerprints (Fingerprints TLV), room; no keys. Format `mr1` + codex32-style BCH, bech32 chars; c1 card is 75 chars ("card length: 75 characters, `mr1` included, in 1 string"); same card without fingerprints (`--no-fingerprints`, c2) is 59 chars. Chunked when long.
4. Ids carried: set id (16 hex = SHA-256("mr1/set"||B) first 8 B, mr:crates/mr-codec/src/identity.rs:256, layout.rs:159,162); card digest (16 hex, SHA-256("mr1/card"||len||H||shapes), identity.rs:189, layout.rs:272); shape id (8 hex, first 4 B of SHA-256("mr1/shape"||B_k), identity.rs:312, layout.rs:204); stub; (0,0) policy id. Neither id is printed on the plate itself; they are recomputed. Secret-derived: yes when fingerprints are on the card (run: same inputs with/without `--no-fingerprints` give set id 0d4f4472703a2d29 vs 430f46ed9da19146, digest 0c066fbb321c19f9 vs 7d59ebf72279d206); fingerprints depend on the seed passphrase, so set id/digest "move with the passphrase" (kit-note text, kit alice). Linking: set id names every kit note, extra-plate label, bag label, seat check; r1 vs r2 (`--root-label-set-id` on/off) gave identical ids.
5. Verbatim (c1.out:240): `mr1q2qgyter2sc5zzpl40veqyppqqxpxpgnxjakqqn88sqhs32rd4eysmyjsmgxejn0u5kdffuw` under heading `card:`. No engraving label is printed for the card; kit notes line: `card digest 0c066fbb321c19f9: this kit must hold the engraving with this digest; card length: 75 characters, `mr1` included, in 1 string`. Bag label (heir): `sealed: the mr1 card of set f540e17bea93f855 (digest a10042ff6bf16bad) and 1 mk1 plate, for heir bob: open it only to recover this set's funds; ...` (r1.out:427).
6. `mr verify CARD --network signet --digest 0c066fbb321c19f9` exit 0 prints set id, digest, policy id, horizon, own wallet. Wrong digest: exit 1, stderr `mr: the card digest is 0c066fbb321c19f9, not 0c066fbb321c19f0: this is not that engraving`. Wrong `--set-id`: exit 1 `mr: the set id is 0d4f..2d29, not 0d4f..2d28: this card is not that set`. One char changed: exit 1 `mr: the mr1 checksum does not verify (mr repair corrects up to 4 substituted characters); the string has 75 characters, ...`. `mr repair BAD`: exit 5, `# Repair report / #   mr1 string 0: 1 correction at position 17: 'q' -> '0'`, prints corrected string and `next: check it against the digest recorded for this card, ...`. `mr decode`: exit 0, prints everything (shape 0 (id 46eb9eda), seat map, fingerprints, origin paths, stub, md1).
7. Gaps: the card has no printed label of its own; set id and digest are shown only in kit notes (a bare card is identified by recomputation). Digest verify needs the digest from the kit notes (not on the plate).

### 1.2 md1 "(0,0) md1 card" (SHIPPED, mr prints; md-codec format)
2. Printed by `mr create`/`mr decode` as `(0, 0) md1 card:` (c1.out:242-243); `mr member --as md1` prints the member's md1. Producer of the format: md; consumed by `mr upgrade`. Holder: not assigned to a kit by create (no kit line lists it).
3. Template + origins incl. fingerprints, keyless: `md inspect` shows `@0: [5436d724/270028'/1'/0']`, "keyless descriptor template (no keys)". HRP `md1`, 71 chars here.
4. Ids: md1-encoding-id 32 hex (745c8c42...), wallet-descriptor-template-id 32 hex (0aeaa2ea...; first 8 hex = the stub), wallet-policy-id 32 hex (247c46d2... = mr's `(0, 0) policy id`). Policy id is secret-derived via fingerprints (r1 policy id 421b329c.. differs from c1 247c46d2.. at the same stub). Template id is identical for both cards (0aeaa2ea) so it links all cards of one template.
5. `(0, 0) md1 card:\n  md15p874anyywql6hkvs3cuqqcyc9zv6tkcqzvu7qz7z9gdkhyjrvj2rdqhwzv8trzhwrqv`. No kit label.
6. `mr` has no verify for a bare md1; `md verify --template T md1...` (md tool). `mr verify` checks mk1 plates against the card's stub only.
7. Gap: md1 card is printed but no kit/closing-checklist line says who holds it or whether to engrave it.

### 1.3 mk1 plate, kit (SHIPPED)
2. `create` prints a command, not the string: `kit mk1 plate for seat @0: `mk encode --xpub tpub... --origin-fingerprint 5436d724 --origin-path "m/270028'/1'/0'" --policy-id-stub 0aeaa2ea` (kit bob)` (c1.out:100-101). Run by the person (mk). Holder: the OTHER party's kit (seat @0's plate goes to kit bob; @1's to kit alice, not the key's own holder); heir bag holds it sealed.
3. Public (xpub + origin fingerprint + path + stub). HRP `mk1`, 2 strings of ~100 chars (my run: mk0.out), BCH checksum.
4. Ids: origin fingerprint (8 hex, master fp with passphrase: secret-derived, links to seed/card/ms1 plate of same seed), policy-id stub (8 hex = first 4 B of md template id or WalletPolicyId, mr:crates/mr-codec/src/plates.rs:858,1037; run shows stub = template id 0aeaa2ea), origin path. Seat check `sc:` is not on the plate.
5. Label: none from create for kit mk1 plates (only the command and `2 kit mk1 plates + 0 extra plates`). Storage note: `never store an mk1 plate with its own seed's ms1 plate: they burn together, and together they give an offline test of that seed's passphrase`.
6. `mr verify CARD --network signet --set-id ID --seeds "..." --keys "<mk1 strings>"` exit 0: `plate 1 -> seat @0, sc:aed3-46ee-bcaa-fd43-baab-8391-6dbf-03ed ... seat @0: confirmed by seed 1 (plate 1 agrees) ... verify: passed`. Plate with wrong stub (00000000): exit 1 `mr: verify fails: the mk1 plates are not bound to this card: its (0, 0) stub is 0aeaa2ea; plate 1 carries 00000000: re-mint that plate before engraving`. Seed that fits no seat (zoo...vote, letter P): exit 1 `mr: no given seed fills a seat of this card or agrees with what fills it: ...`. Only one plate, other seat unfilled: exit 1 `mr: seat @1, letter H: no seed and no plate given: ...`. Plate alone (no seed): exit 0 but `verify: passed, but seat @1 is only filled: nothing on this card ties its key to this wallet; compare its seat check ...`. `mk verify` (separate tool): exit 0 `OK: mk1 string(s) decode cleanly`.
7. Gaps: no label text for kit mk1 plates (the extra-plate type has one, see 1.4). Stub is not per set (same on two cards with one template).

### 1.4 extra mk1 plate (root runs) (SHIPPED)
2. `create` root run, step 5; engraved step 8; at the "extras' place", apart from root plates (r1.out:484-487). Holder: creator (extras place).
3. Same as mk1.
4. Ids on its label: set id, seat @j, seed letter, seat check (sc:, 32 hex in 8 groups of 4: first 8 B SHA-256("mr1/sc-key"||set id||i||cc||key) then first 8 B of SHA-256("mr1/sc-wallet"||set id||i||n||all seat keys), mr:crates/mr-codec/src/render.rs:624). Public-derived but set-id-bound; set id is secret-derived (1.1). The label links the plate to the card/set.
5. Verbatim (r1.out:484): `extra plate, set f540e17bea93f855, seat @0, seed B (root 1's child), sc:5ddb-89db-08b0-f41b-156e-9f30-eafd-b118: keep away from root 1's plate` and `extra mk1 plate for seat @0 (seed B): store it at the extras' place, apart from every root plate and every ms1 plate of yours`.
6. `mr verify MR1_CARD --seeds "EVERY_SEED_BUT_B" --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` (checklist r1.out:513): my run exit 0, `plate 1 -> seat @0, sc:5ddb-...` + `verify: passed, but seat @0 is only filled: ... for an extra plate, the value on its label`; the check against the label is a human compare.
7. Gap: the seat check is compared by eye with the label; `verify` takes it only through `--seat-check` (not prompted).

### 1.5 ms1 plate, creator's own seed, non-root (SHIPPED)
2. `create` does NOT print it when seeds are given as words: `kit alice, ms1 plate of seed A: to mint it, run `ms encode --phrase -`, type seed A's words ...` (c1.out:94). Run `ms encode`. Holder: creator; co-signer/heir keep their own.
3. Secret. HRP `ms`, 24 words -> `ms10entrs` + 32 B payload, codex32 checksum, 74 chars (ms-cli output: `ms10entrsqqqq...cwugpdxtfme2w`, word count 24, "passphrase: not stored in ms1").
4. Ids: tag `entr` (fixed, not an id), threshold 0, share index `s`; no set id. Master fingerprint is not on the plate. Letter (word-1 block A..P) is the seed's first word, printed as a plain label.
5. `kit alice, ms1 plate of seed A: engrave letter A as a plain label next to this ms1 plate` (c1.out:93). Hot child: `kit alice: label the plate "hot child 24/0 of seed A: also restorable from seed A (with no passphrase, as it was given when this card was made) at that index; the child has no passphrase of its own"` (h1.out:136).
6. `mr verify ... --seeds "<ms1 or words>"`: see mk1 rows (seed 1 -> seat @0 ... sc:...). `ms verify`/`ms decode` check the string alone. Wrong ms1 characters: `ms repair` (exit 4 candidate); `mr repair` is mr1-only.
7. Gaps: `create` does not print the string (words in, no ms1 out) so the printed text names the plate but no id ties it to the card except the letter; a root child's, a root's and an ordinary seed's ms1 are byte-format identical (proc "Plates that look ordinary").

### 1.6 ms1 plate, root child (heir plate) (SHIPPED)
2. `create --root -` step 5 stderr: `kit bob, ms1 plate of D: engrave this ms1 string: ms10entrsqqus3h9...` (r1.err); heir D's plate only (creator's B has no plate: the root plate stands in). Holder: heir, beside the sealed bag.
3. Secret, same format as 1.5 (24 words/32 B).
4. Ids: letter D (child's own seed letter, = first nibble of the BIP-85 output); BIP-85 index 274124 (printed in kit notes only), fingerprint on mk1/card. Index derivation: first index from BASE(coin)=270028+4096*coin whose child has the letter, mr:crates/mr-codec/src/bip85.rs:200-231 (run: B 274127, D 274124 on signet). Secret-derived from root+passphrase.
5. `kit bob, ms1 plate of seed D: engrave letter D as a plain label next to this ms1 plate` and `for bob's kit: letter D, no passphrase` (r1.out:479-480); `seed D is in two kits: each copy is a theft target`.
6. `mr verify CARD --seeds "<ms1>" --keys ...` exit 0 (hv run) `seed 1 -> seat @1, sc:614b-...`. Root-side: `mr child --check` (1.7). Checklist: "before sealing bob's bag: `mr verify ... --seeds "BOB_PLATES" --keys "BOB_BAG_MK1_PLATE_1"...`".
7. Gap: label is only the letter; nothing on the plate says it is a root child.

### 1.7 Root plate (SHIPPED)
2. `mr root` (step 2) makes the words; `create --root -` prints `root 1's plate: engrave this ms1 string: ms10entrsqq9qqr3d...` (r1.err); step 6. Holder: creator, at a place of its own; nobody else.
3. Secret, ms1 of 32 B entropy (24 words, `ms inspect`: tag entr, prefix 0x00, checksum_valid). The root's words 1-2 encode the named letters (mask), the root's own letter is A: mr:crates/mr-codec/src/root.rs:193 `plate_letters`, :234 `root_plate_string`.
4. Ids: none on the plate; "root N" number appears only in kit notes ("no plate shows it"). Root fingerprint with passphrase (8 hex, e4c6da57) printed on screen only ("never write it down"); base index 274124 (`mr child` stderr, not a secret id); letters named (B and D).
5. Default: `kit alice: label root 1's plate "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device"` (r1.out:481). With `--root-label-set-id` (r2.out:481): `"root 1, letter A, of seed set f540e17bea93f855: a seed-set root; it holds no coins itself and rebuilds the set's seeds, by `mr child` on the offline computer; keep it while any card uses them; ..."` plus stderr warning that this destroys deniability.
6. `mr child --check --network signet --letters B,D MR1_CARD` with plate typed: exit 0, `this plate names letters B and D / seat @0 letter B: child of this root at index 274127: matches / seat @1 letter D: child of this root at index 274124: matches / letter B: matched / letter D: matched`. Wrong passphrase: exit 1 `seat @0 letter B: not a child of this root`, `mr: the root words or passphrase given differ from those used for `mr child` at the sitting, or the network: this root made no seat of this card; ...`. An heir plate given instead: exit 1 same final line (no per-seat lines).
7. Gaps: two roots carry the identical label (proc step 7: "the two plates carry the same label and nothing else tells them apart"); default label does not say "root" or give a letter/set id; a root, a child and an ordinary seed plate are indistinguishable by format; `--check` needs the card.

### 1.8 Hot child plate + cheap hot wallet lines (SHIPPED, h1)
2. `create ... --hot @1 --hot-child A:24 --first-hot-child A` (device name read on stdin). Prints hot child words on stderr, ms1 via `ms encode`, and `cheap hot wallet A/24/0:86:0: tr([2a275f00/86h/1h/0h]tpub.../0/*)#x9z8jy2x` (h1.out:68). Holder: hot device (plate also in creator's kit: `ms1 plates: seed A, hot child 24/0 of seed A`).
3. Secret (child words) / public (descriptor lines).
4. Ids: parent letter A, length 24, index 0 (`24/0`, BIP-85 path m/83696968'/39'/0'/24'/0'), child letter P, child master fingerprint 2a275f00, set id 9e2f58e82829f9ec, digest 2b665705a12890b6.
5. Quoted in 1.5. Also `hot child: child 24/0 of seed A, path m/83696968'/39'/0'/24'/0', letter P, 24 words with no passphrase of their own, for the hot device (the words are printed on stderr)`.
6. Only a first-receive-address compare in the checklist (`check that the hot device's first receive address is one of tb1p4lae6... (BIP 86), ...`); no `mr` command verifies the hot plate itself except `verify --seeds`.
7. Gap: the hot plate's label names parent seed and index, which links it to seed A's plate.

### 1.9 Kit notes (creator, each other kit) (SHIPPED)
2. `create` stdout, per kit, headed `kit alice (creator):` with sub-lines `ms1 plates:`, `mk1 plates:`, `root plates:`, `notes:` (c1.out:244). Printed from `report.txt`, kept with the card (root runs: apart from root plate).
3. Mixed. Ids printed: set id, card digest, card length, network, per-seat origin path/letter/fingerprint, seat check `--seat-check 0d4f...:@1=sc:196c-...`, shape ids, stub, horizon, room, root index list ("root 1: its plate names letters B and D; it has grown letters B (index 274127...), D (index 274124...)").
5. First lines: `set id 0d4f4472703a2d29` / `card digest 0c066fbb321c19f9: this kit must hold the engraving with this digest; card length: 75 characters, `mr1` included, in 1 string` / `network: signet; every `mr` command for this card takes `--network signet``. Warnings: `this kit's card lets a thief of this kit test passphrase guesses offline: ...`.
6. No `mr` command reads the kit-notes file; its numbers are inputs to `verify --digest/--set-id/--seat-check`, `child --letters`, `lost-or-stolen --root-letters`. The kit-notes re-mint line: "check the re-minted card with `mr verify MR1_CARD --network signet --digest 0c066fbb321c19f9`".
7. Gap: kit notes are the only place set id/digest/index/letters are recorded; they are not engraved; no check that a stored kit-note copy is intact.

### 1.10 Heir bag label and bag sheet; re-mint sheet; Recovery-without-mr sheet; journal (SHIPPED, paper)
2. Heir kit (`kit bob (heir):`): `sealed in a tamper-evident bag: the card, the mk1 plates above and a sheet of the re-mint lines`, `bag label: "sealed: the mr1 card of set ... "`, `sheet in the bag: ... seat check ...`. Creator's kit: "Recovery without mr" sheet (r1.out kit alice :23) and journal (`alice's journal is kept with alice's kit notes and a card copy`, `mr procedure the-journal`). Holder: creator/heir/executor.
4. Ids: set id, digest, seat check of the heir's seat, tip height.
6. Bag sheet is read by `mr verify --network signet --seeds "THEIR_OWN_SEED" --seat-lines "THEIR_KIT_SEAT_LINES"` (cardless; "prints no seat check"). `mr verify --seeds THEIR --keys <plates> --seat-check` for open cards.
7. Gap: bag serial is a blank to fill (`write its serial here (________)`), not tool-generated.

### 1.11 Paper words: `mr root` root words, `mr child` child words (SHIPPED, transient)
2. `mr root` (stderr: 24 words + `root fingerprint with this passphrase: e4c6da57`); `mr child` (stderr, 24 words per letter). Holder: nobody after step 9 (destroyed).
5. Verbatim `mr child` stderr (child.err): two bare lines of 24 words, each followed by `these words carry no passphrase: load them with none, and export their keys with none`; no letter printed beside them (order follows `--letters B,D`).
6. `mr child --check` (1.7).
7. Gap: child words are not labelled with their letter; the user maps by order.

### 1.12 Seat check `sc:` and seat-lines (SHIPPED, string)
Format `sc:` + 32 hex in 8 groups (render.rs:624). Printed by `verify`, `member`, kit notes, extra-plate labels, bag sheet. Given to commands via `--seat-check SET:@I=sc:HEX`. Gap: set-id-bound, so changes when passphrase changes (fingerprints), per 1.1.

### 1.13 Hand-out artifacts (SHIPPED)
- Heir file `mr export --heir-file F` (exit 0; heir.txt 596 lines): first line `mr export heir file: a pre-exported fallback: the scan calls need no `mr` tool, the spend lines run `mr member``; carries card ids, descriptors, card strings and plates; stderr `warning: privacy: this file holds every descriptor, and so every address, of these sets, ... whoever reads it can watch all these funds forever`. Verify: none (consumer is Core scan).
- `mr member --as policy|md1|descriptor`: prints `policy template: wsh(or_d(pk(@0/<0;1>/*),...))`, `policy key @0: [5436d724/270028'/1'/0']tpub...`, seat lines; `this output carries your seeds' keys: never keep it beside your seeds`. `mr address` needs `--epoch --slot` (exit 2 otherwise).
- `mr lost-or-stolen ... mk1@0` (exit 0): prints `Not an emergency today. ...`, a journal line `journal: DATE: an mk1 plate of seat @0 reported missing or taken; ...`.
- GUI files (rw): save file v0, 4,194,336 bytes, items Create draft/Restore draft/Finished setup, records name, card text, card digest, plate, seat check, step, kit notes (rw:crates/refugium-view/src/saveload/format.rs:23-68, items.rs:11-13); item id 16 random bytes (saveload/file.rs:409). Sitting files `in/root-1.letters`, `in/root-1.draws`, `in/root-1.passphrase`, `out/root-1.words`, mode 0600 (rw:crates/mr-gui/src/sitting/files.rs:14-33). "Save as text file..." writes the kit notes text. refugium-node: no plate.

### 1.14 PROPOSED (design note only)
`DESIGN_refugium_os.md` (mr worktree wt-mr-refugium-os/design): I1 key-set plan file (`refugium-plan 1`, `plan-id 3f9a0c1e`, §2.11 line 428), I2 hand-back file (`refugium-handback 1`, `plan-id`, `plan-sha256`, per-letter `child B 274141 <fp>`, §2.12 line 521), I3 plate payload file (`refugium-plates 1`, secret, `label default|<L>`, §2.13 line 567). None exist in shipped code. Ids proposed: plan-id (8 hex), plan-sha256 (64 hex).

## 2. Top observed gaps (facts)
1. A root plate, a root-child plate and an ordinary seed plate are the same ms1 format; default label carries no "root", no letter and no set id (r1.out:481); two root plates carry identical labels.
2. The card, md1 card and kit mk1 plates carry no printed label; only the extra plate and the root plate have a printed label text; set id/digest/stub exist only in kit notes and are recomputed from the card.
3. `mr child` prints child words without their letter; `create` prints no ms1 string for seeds given as words (it tells the user to run `ms encode`).
4. The md1 card is printed (c1.out:242) but no kit line or checklist line says who holds it.
5. Passphrase-independent id: stub (template id) is shared by all cards of one template; passphrase-dependent ids: set id, digest, policy id, seat check, fingerprints.

## 3. ID catalog
| id | length | derivation (cite) | secret-derived | where printed | carried by |
|---|---|---|---|---|---|
| set id | 16 hex (8 B) | SHA-256("mr1/set"||B), mr:identity.rs:256, layout.rs:159 | yes via fingerprints (run: 0d4f.. vs 430f..) | create/decode/verify, kit notes, bag label, extra label | kit notes, extras, bag, seat check inputs; links all |
| card digest | 16 hex | SHA-256("mr1/card"||...), identity.rs:189, layout.rs:272 | yes (same) | create, verify, kit notes, bag label | kit notes, bag label; names an engraving |
| shape id | 8 hex (4 B) | SHA-256("mr1/shape"||B_k), identity.rs:312 | yes (includes P_k) | decode, member, signer-screen lines | card (not printed on it) |
| stub | 8 hex | first 4 B of md template id (keyless) or WalletPolicyId, plates.rs:858,1037 | no (same on both cards, 0aeaa2ea) | create, decode | kit mk1 plates (inside string) |
| (0,0) policy id / wallet-policy-id | 32 hex | md-codec WalletPolicyId | yes (fingerprints) | decode, verify | md1 (derived) |
| md1 encoding id / template id | 32 hex | md-codec | encoding id: yes; template id: no | `md inspect` | md1 card |
| seat check `sc:` | 32 hex, 8x4 | render.rs:624 | via set id, yes | verify, member, kit notes, extra labels, bag sheet | extra plates, kit notes, bag sheet |
| master/origin fingerprint | 8 hex | BIP-32 | yes (passphrase) | card (TLV), mk1 string, kit notes, mr child/root stderr | card, mk1, md1, hot lines |
| root fingerprint | 8 hex | BIP-32 root with passphrase | yes | screen only (mr root/child/create) | none (not printed on any plate) |
| seed letter A..P | 1 char | first word's 128-word block (word-1), seeds.rs:1414 | yes (seed) | plain label, kit notes, seat map | ms1 label, card seat map |
| root-child letter / index | char / 6 digits | BIP-85 walk 2b, bip85.rs:200-231 | yes | kit notes, `mr child --check`, `mr child` stderr (base only) | kit notes; not on plates |
| base index | 6 digits (274124 signet) | 270028+4096*coin, root.rs:266 | no | `mr root/child` stderr | none |
| root number "root N" | 1 digit | order given to `create` | no | kit notes only | none ("no plate shows it") |
| hot child id `A/24/0` | letter/len/index | BIP-85 m/83696968'/39'/0'/24'/0' | yes | hot lines, hot plate label | hot plate label, kit notes |
| plate-names letters mask | 15 bits | words 1-2 of root entropy, root.rs:193 | yes (inside the secret) | `this plate names letters B and D` | root plate (inside) |
| card length | integer chars | count | no | create, kit notes | kit notes |
| save-file item id | 16 B random | saveload/file.rs:409 | no | GUI list | GUI save file |
| ms1 tag/threshold/share index | `entr`/0/`s` | fixed | no | ms inspect | every ms1 plate |
| plan-id (PROPOSED) | 8 hex | DESIGN_refugium_os.md:2.11 | n/a | plan file | proposed only |

## Essential files
- mr:crates/mr-codec/src/identity.rs:189-330; layout.rs:159-272; render.rs:600-660; plates.rs:855-1040; root.rs:150-270; bip85.rs:129-231
- mr:crates/mr-codec/src/app/create/kitrun.rs:280-620, rootrun.rs:1080-1140 (label/kit lines)
- tk:docs/manual/src/40-cli-reference/45-mr.md:638-785, 1027-1118
- rw:crates/refugium-view/src/wizard/step.rs; saveload/format.rs:23-68; mr-gui/src/sitting/files.rs:14-33

Counts: 14 plate-type entries (1.1-1.14, some grouped), 18 distinct ids in catalog, Critical 0, Important 0.
