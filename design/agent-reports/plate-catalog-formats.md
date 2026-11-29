**⚠ Important findings present (see section 6 Gaps).**
# Plate catalog: formats group (ms, mk, md, toolkit, mt)
Model: Sonnet 5.5 (claude-sonnet-5-5). Date 2026-11-15. Read-only; scratch output in /scratch/cache/plate-catalog/formats/ (ms*.txt etc.).
Cites are repo:path:line@sha (ms 9b3332e0, mk 95d70a5a, md 62280dd9, toolkit 9069ad83, mt 61c66a46). Installed binaries: ms 0.20.4, mk 0.16.0, md 0.20.7, mnemonic 0.106.0, mt 0.2.0. Test seed: BIP-39 "abandon x11 about" (all-zero entropy; public vector, not a signet wallet).

## 1. ms1 single seed card ("entr")
1. ms1 seed card, v0.1; SHIPPED (ms main 9b3332e0). Tag const `TAG_ENTR=b"entr"` ms:crates/ms-codec/src/consts.rs:36@9b3332e0.
2. `ms encode --phrase -|--hex|--in` (ms:crates/ms-cli/src/cmd/encode.rs). Step: seed backup, first. Holder: creator (engrave on steel).
3. SECRET (spends). Codex32 string: hrp `ms`, sep `1`, threshold `0`, id `entr`, share index `s`, payload = prefix byte 0x00 + entropy (16/20/24/28/32 B), BCH checksum (short code). Valid lengths 50,56,62,69,75 (consts.rs:33). 12 words = 50 chars.
4. Ids: (a) `entr` = fixed type tag, 4 chars, not derived, same on every seed card (no link). (b) NO fingerprint is printed on the card; `ms derive` prints master fingerprint (4 B, 8 hex, BIP-32 hash160(master pubkey)[0..4]; secret-derived, public-safe, links to mk1/md1 plates and wallets; depends on language and passphrase). 
5. Verbatim (`echo $P | ms encode --phrase -`):
```
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
engraving card: ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qqcj9 sxraq 34v7f
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
```
(encode.rs:427 for the passphrase line.) No kit-note / label carrying a fingerprint.
6. `ms verify <ms1>` rc0: `OK: valid v0.1 entr (12 words, 50 chars)`. With `--phrase -`: `OK: round-trip valid (12 words, language=english)` (checked against the typed phrase). Bad char (q->r at pos 9): `error: BCH checksum invalid (short code); engraving error or transcription typo` rc1. `ms inspect` rc0 prints `OK: would decode v0.1` + hrp/threshold/tag/share_index/prefix_byte/payload_bytes/checksum_valid/kind. `ms repair --ms1 BAD` prints `# Repair report / #   ms1 chunk 0: 1 correction at position 9: 'r' -> 'q'`, the corrected string, then `repair: correction UNVERIFIED — a corrected seed card cannot be self-verified; confirm the derived address/xpub against a known-good copy before use`, rc4 (repair.rs:198). `ms derive <ms1>` prints `master_fingerprint:  73c5da0a` (+ account xpub with `--template bip84`: path m/84'/0'/0'), notes `--language defaulted to english; the master fingerprint and xpub depend on the wordlist language (record it alongside the backup)`.
7. Gaps: card carries no fingerprint, so verifying "is this the right seed" needs a separate derive; language and passphrase are not on the plate; ms verify of a plate against a wallet is phrase-only, not against an mk1/md1 or fingerprint (`ms verify` has no `--fingerprint`; `--phrase`/`--hex` only); repair is explicitly "UNVERIFIED".

## 2. ms1 K-of-N share (codex32 shares)
1. ms1 share; SHIPPED (ms v0.2 shares: ms:crates/ms-codec/src/shares.rs, cli cmd/split.rs, cmd/combine.rs).
2. `ms split --phrase - -k 2 -n 3` (split.rs:255 prints `share i of n:` on stderr); also `mnemonic ms-shares`. Step: seed backup distribution; holders: creator + custodians/heirs (each holds one share).
3. SECRET (K shares spend; fewer reveal nothing). hrp `ms`, threshold `2..9`, id 4 chars, share index (one of 31 non-`s`), BCH checksum. 12-word 2-of-3 share = 48 chars.
4. Ids: `id` = random 4 codex32 chars via getrandom, re-rolled if in RESERVED_ID_BLOCKLIST (shares.rs:36-50, consts.rs:80@9b3332e0). NOT secret-derived. Same on all shares of a set (links the set; says nothing about the seed; does not link to mk1/md1). Share index: from fixed pool (shares.rs:25-30), identifies which share. Threshold digit printed in the string.
5. Verbatim (stdout lines; labels on stderr, interleaved at the end):
```
ms127 tf0qx t35ap lvmc0 s4jfd kvy3r 8e88a gs3he 9l29e wcc80
ms127 tf0pf vxl5h njadz 3gkt9 cjwxs 76775 u3cdq seh35 wm8cf
ms127 tf0zc 9kz0y 8ehm4 jx6da 2eskv uluu0 fjr2z xneyr w70sr
share 1 of 3:   (x3, on stderr)
```
(id `7tf0`, indices q,p,z, threshold 2.) Labels `share i of n:` carry no id.
6. `ms inspect <share>` rc0: `OK: K-of-N share (would combine: needs 2 shares)` + `threshold: 2 / id: 7tf0 / index: q / checksum_valid: true / kind: share`. `ms verify <share>` rc2: `error: this is one share of a K-of-N set (threshold '2', index 'q'); use `ms combine` to recombine K shares` (also with `--phrase -`, rc2: a share cannot be verified against a phrase). `ms combine s1 s2` rc0 prints entropy/phrase/`kind: entr`; `combine s1` rc1 `error: not enough shares: have 1, need 2`.
7. Gaps: no per-share verify against the phrase (only full combine); `ms verify` refuses shares; share-set id is not shown by `split` text labels.

## 3. ms1 hashlock preimage plate ("hash")
1. ms1 preimage plate, SHIPPED (ms v0.8 format, `TAG_HASH=b"hash"` consts.rs:48; hashlock.rs).
2. `ms hashlock --hashlock-phrase-stdin|--hex|--in|--random --out FILE`; step: composing a hashlock policy (before `md compose --path ...sha256=`). Holder: the spender (secret until spend; a spend publishes it).
3. SECRET (preimage). `ms10hash` + 0x03 prefix + 32 B preimage = 75 chars (length measured: `tr -d "\n" | wc -c` = 75, in VALID_STR_LENGTHS). Digest `hash:<sha256 hex 64>` is public.
4. Ids: tag `hash` (fixed); digest `hash:` 32 B sha256 (public, appears in the descriptor, links plate to the wallet; for ripemd160/hash256/hash160 kinds different digests); method = PBKDF2-HMAC-SHA256(salt "ms-hashlock-v1", 100000 iters, dkLen 32) (hashlock.rs:378).
5. Verbatim (phrase "correct horse battery staple"):
```
hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12
THIS CARD CARRIES THE PREIMAGE -- the secret. stdout carries only the public digest.
preimage (ms1):  ms10h ashsq 0p7ja f9gsj jpkjv ll2l2 74w8a 388xg qzlew p73sc ptwxg tjugs pvs8t klufg 89hqj
method:          preimage = PBKDF2-HMAC-SHA256(password = phrase, salt = "ms-hashlock-v1", iterations = 100000, dkLen = 32)
phrase:          28 characters -- write the method line AND the hash line (sha256) next to your phrase unless the phrase is cut on a HASHLOCK PHRASE plate, which carries both; ...version named on this card (ms-cli 0.20.4)
```
(hashlock.rs:515, 565, 598). The text also names a "HASHLOCK PHRASE plate" (phrase + method + hash lines) -- section 12.
6. `ms inspect <h>` rc0 `OK: would decode v0.8` + tag: hash, prefix_byte 0x03, kind: preimage. `ms decode <h>` rc0 `kind: preimage (hashlock, 32 bytes / 64 hex characters)` + four digests (`a preimage carries no hash kind; match the one your wallet uses`). `ms verify <h>` / `ms derive <h>` rc1: `this is a hashlock preimage plate, not a seed backup; use `ms hashlock --in FILE` (or `ms hashlock -` on stdin) to re-derive its digest` (payload_lang.rs:46).
7. Gaps: preimage plate carries no hash kind or digest (user must write the `hash:` line beside it); the "HASHLOCK PHRASE plate" is only described in a warning, no command prints it; no verify of the plate against a descriptor (only digest list to eyeball).

## 4. mk1 key card (xpub + origin), chunked or single
1. mk1 card; SHIPPED (mk 95d70a5a; mk-codec, mk-cli cmd/encode.rs).
2. `mk encode --xpub X --origin-fingerprint FP|--privacy-preserving --origin-path P --policy-id-stub HEX|--from-md1 MD1...` (encode.rs:28,87,214; a stub or md1 is REQUIRED: rc64 `error: at least one of --policy-id-stub or --from-md1 is required`). Also made inside `mnemonic bundle`. Step: public-key backup, after the md1 policy exists (stub binds to it). Holder: creator and each cosigner; watch-only, shareable.
3. PUBLIC. hrp `mk`, codex32-style BCH; a long-code chunk + regular chunk(s) (inspect shows `long (BCH variant)` / `regular (BCH variant)`); payload = bytecode header + origin fingerprint (4 B, omitted in privacy mode, header bit 2) + origin path + policy_id_stubs (n x 4 B) + compact xpub (key_card.rs:34, consts ORIGIN_FINGERPRINT_BYTES/POLICY_ID_STUB_BYTES).
4. Ids: (a) origin_fingerprint 4 B = master fingerprint, supplied by caller (secret-derived from seed, links to ms1 seed and any wallet using that seed; omittable with --privacy-preserving). (b) xpub_fingerprint 4 B = BIP-32 fingerprint of the card's own xpub (`fd13aac9`, computed on inspect, inspect.rs:73; not stored). (c) policy_id_stubs 4 B each = first 4 B of an md1 id: standalone `--policy-id-stub` is user-supplied; `--from-md1` takes it from the md1; in toolkit bundles it is `bundle_binding_stub` = wallet-policy-id[0..4] (keyed policy) or wallet-descriptor-template-id[0..4] (keyless form) (toolkit bundle.rs:1336-1345@9069ad83). Links mk1 to its md1 (and to every mk1 of the same policy). (d) chunk_set_id 20 bits, 5 hex: standalone `mk encode` = top 20 bits of SHA-256(canonical bytecode) (mk-codec string_layer/chunk.rs:45-54@95d70a5a), so it is content-derived, public, not secret. In toolkit bundles it is STAMPED = stub top 20 bits XOR slot index (toolkit synthesize.rs:77, 95-97@9069ad83), e.g. `444be`; `mk verify`/`mk inspect` stay silent on it because `is_bundle_stamped` exempts any declared id whose XOR with the stub's top 20 bits is < 32 (mk-cli cmd/mod.rs:140-152, 168-176@95d70a5a). A hand-stamped id (`mk encode ... --chunk-set-id 12345`) DOES warn, verbatim: `warning: this key card's stamped chunk-set id (12345) was not derived from its content, which computes 33917. The card decodes fine, but diagnostics that name plates by id will call it 12345. To fix it, re-mint: run mk encode again without --chunk-set-id ...` (rc0, run).
5. Verbatim (`mk encode ... --policy-id-stub 11223344`, rc0): two strings `mk1qpxwghpqqsq3z...sg6` (long) and `mk1qpxwghpp0f30m...n8f` (regular); `mk inspect` prints
```
xpub: xpub6CatWd...  origin_fingerprint: 73c5da0a  xpub_fingerprint: fd13aac9  origin_path: 84'/0'/0'
policy_id_stubs:     11223344
chunks:              2  (chunk[0] long, chunk[1] regular)
chunk_set_id:        33917 (stamped)
note: stdout is watch-only — public keys only, cannot spend
```
No kit note / label is printed by mk itself (only `group size: 5 / separator: space`). In a toolkit bundle the engraving-card block labels it `# mk1: 444be` (section 6).
6. `mk verify S...` rc0: `OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --policy-id-stub / --from-md1 inputs match)` (only checks the inputs you pass). Mismatch: `--origin-fingerprint deadbeef` rc4 `error: verify mismatch on origin_fingerprint: expected deadbeef, got 73c5da0a`. Missing chunk rc1 `error: chunked-header malformed: received 1 chunks, header declares total_chunks = 2`. One typo: verify rc0 with `note: BCH error-correction repaired this card while decoding -- chunk 1: 1 correction(s). ... run mk repair`; `mk repair` rc5 prints `# Repair report / #   mk1 chunk 1: 1 correction at position 18: 'q' -> '5'` + corrected strings. `mnemonic inspect` on the same card prints only `policy_id_stub_count: 1`, origin fp, path, xpub (no stub value, no chunk id).
7. Gaps: two chunks of one card are not individually labelled; chunk_set_id derivation differs between `mk encode` (hash of bytecode) and the toolkit (stub XOR slot); mk exempts the toolkit form by a < 32 XOR window, so any id near the stub prefix is silent; `mnemonic inspect` hides the stub/chunk id that the bundle card prints; origin fingerprint links the card to the seed (privacy mode exists but is mutually exclusive with `--origin-fingerprint`).

## 5. md1 wallet-policy card, keyless template form
1. md1 template card; SHIPPED (md 62280dd9; md-cli encode; also `mnemonic bundle --md1-form template`, bundle help: "Keyless, origin-elided single-sig template md1 (shareable per type)").
2. `md encode 'wpkh(@0/<0;1>/*)'` (md-cli cmd/encode.rs). Step: policy backup; holders: anyone (public, no keys).
3. PUBLIC, keyless. hrp `md`, BCH; 24 chars for `wpkh`. Single-chunk strings have no chunk-set-id; `--force-chunked` adds one.
4. Ids (all from `md inspect`, md-codec identity.rs): `md1-encoding-id` 16 B = SHA-256(canonical payload)[0..16] (identity.rs:40-49); `wallet-descriptor-template-id` 16 B = SHA-256(tree bytes || per-@N path records) [0..16] (identity.rs:76); `wallet-policy-id` 16 B = same shape but also hashes fingerprints/xpubs when present (identity.rs:191-290; keyless = 3ace1082..., keyed = 1c0170fe...); `wallet-policy-id-fingerprint` = wallet-policy-id[0..4] (printed as `0x3ace1082`, `--policy-id-fingerprint`, encode.rs:233); `chunk-set-id` 20 bits = top 20 bits of md1-encoding-id (chunk.rs:177). Identical keyless templates give identical ids on every wallet (no secret, no link to a wallet); Library also offers a 12-word BIP-39 rendering of the wallet-policy-id (`to_phrase`, identity.rs:140; no md-cli verb exposes it).
5. Verbatim: `md encode 'wpkh(@0/<0;1>/*)'` -> `md1yqpqqxqq8xtwhw4xwn4qh` / `md1yq pqqxq q8xtw hw4xw n4qh` / `note: stdout is a keyless descriptor template (no keys)`; with `--policy-id-fingerprint`: `policy-id-fingerprint: 0x3ace1082`. Chunked: `chunk-set-id: 0x9e422` plus `warning: this keyless template's slots cannot be told apart — @0, @1 all declare m. ...`.
6. `md verify --template T S...` rc0 `OK`; wrong template rc1 `md: MISMATCH: expected 42-bit payload, got 36-bit (6 vs 5 bytes)`; same-size content diff rc1 `md: MISMATCH: expected 622-bit payload, got 622-bit (78 vs 78 bytes)` + `First byte that differs: offset 6 (template 0x1b, card 0x0e)`. `md verify` REQUIRES `--template` (rc2 `the following required arguments were not provided: --template`). `md repair` rc5: `# Repair report / #   md1 chunk 0: 1 correction at position 18: '5' -> '4'`. `md inspect` prints all ids above. Incomplete set rc1 `md: codec error: chunk set incomplete: got 1 chunks, expected 2`.
7. Gaps: verify compares only to a typed template (no id compare flag; `--policy-id-fingerprint` exists on encode only); verify mismatch text gives bit counts, not ids; the same template, by design, yields the same plate for everyone, so it cannot say whose it is.

## 6. md1 keyed wallet-policy card + toolkit engraving-card block (kit note)
1. md1 keyed card (md "wallet-policy-mode: true"): SHIPPED (md encode `--key @i=XPUB --fingerprint @i=HEX`; `mnemonic bundle` default `--md1-form policy`). Engraving-card block: SHIPPED, toolkit format.rs:225-350@9069ad83 (`engraving_card_unified`), SPEC §5.5.
2. `mnemonic bundle --slot '@0.phrase=-' --template bip84 --network signet` (3 cards: ms1, mk1 x2, md1 x3) + card on stderr. Holders: ms1 = creator only (secret); mk1/md1 = creator + cosigners/heirs (public).
3. md1 keyed: PUBLIC, contains fingerprint + 65-byte xpub per slot, 3 chunks (`md1fkwsu...`). ms1 and mk1 as sections 1, 4.
4. Ids: md1 chunk-set-id = md1-encoding-id top 20 bits (`b3a1c`); md1 wallet-policy-id 16 B `444be2c90797d4a6770ac697579a5f27` (hashes the fingerprint and xpub; therefore secret-derived-linkable, identifies this wallet; fingerprint `0x444be2c9`); mk1 stub `444be2c9` = same 4 B; mk1 chunk-set-id `444be`; the card block's "ms1: 444be" id is the mk1 chunk-set-id (bundle.rs:1394-1415: `ms1_card_id = slot_csi_5hex` when ms1 non-empty) NOT an id found on the ms1 string (`ms10entrs...` carries tag `entr`, nothing else); the block's "md1: 444b" is `wallet-policy-id[0..2]` as 4 hex (bundle.rs:1376-1380), NOT the md1 string's own chunk-set-id (`b3a1c`). Multisig slots XOR the slot index into the mk1 id (synthesize.rs:95-97). All derive from the same hash, so one 4-hex prefix links md1 to every mk1 and (by label) ms1 of the wallet. Fingerprint `73c5da0a` printed on the block links to the seed.
5. Verbatim card block (stderr, single-sig):
```
# === Wallet bundle: bip84, signet ===
# ms1: 444be
# mk1: 444be
# fingerprint: 73c5da0a
# origin path: m/84'/1'/0'
# Template: bip84
# md1: 444b
```
Multisig layout (format.rs:291-310): `# Threshold: K of N`, `# Cosigners:`, `#   @i: ms1:<id>,mk1:<id> (<fp>|anon @ <path>)`, `# md1: <4hex>`, then a recovery hint (not run). stdout section headers: `# ms1 (entropy, BCH-checksummed)`, `# mk1 (xpub + origin)`, `# md1 (wallet policy)`.
6. `mnemonic verify-bundle --ms1 S --mk1 .. --md1 .. --template bip84 --network signet --slot '@0.phrase=-'` rc0, lines `ms1_decode: ok`, `ms1_entropy_match: ok ms1 byte-identical`, `mk1_xpub_match`, `mk1_fingerprint_match`, `mk1_path_match`, `md1_wallet_policy: ok wallet-policy mode confirmed`, `md1_xpub_match`, `md1_origin_match`, `result: ok`. Wrong `--template bip44` rc4 `mk1_xpub_match: fail xpub does not match`, `md1_origin_match: fail the card declares a DIFFERENT key origin than expected ... (@0: expected "44'/1'/0'", card declares "84'/1'/0'")`, `result: mismatch`. It is checked against the phrase+template YOU re-supply (ids on the cards are not compared). Watch-only (`--slot @0.xpub=`) prints `warning: watch-only verify-bundle does not verify --slot @0.xpub= is actually at the claimed BIP path` and `ms1_decode: ok skipped: watch-only slot`, rc0. Without `--slot`: rc1 `error: slot count 0 out of range 1..=16`; md1 without ms1/--template: rc2 `error: --template is required (the supplied md1 is not a keyless single-sig template that carries its own type)`. `--expect-wallet-id HEX` exists (verify_bundle.rs:86) but my watch-only run ended `slot count 0` first (not exercised). `mnemonic inspect MK1..` rc0 (kind, stub count, fp, path, xpub); `mnemonic inspect MS1` rc0 hides entropy (`entropy_hex: <suppressed; pass --reveal-secret to print>`); `mnemonic repair BADMS1` rc4 `repair: correction UNVERIFIED`; mk1 repair rc5. `mnemonic restore --from phrase=- --template bip84 --network signet` rc0 prints `master fingerprint: 73c5da0a  (passphrase: none)`, `CONFIRM: this fingerprint matches the wallet you are restoring before importing any descriptor.`, descriptor + first address, `UNVERIFIED: no --expect-fingerprint/--expect-xpub supplied`.
7. Gaps: (i) ids on the card are labels not recoverable from the plates they name (ms1 carries none; md1's own chunk-set-id differs from the card's `md1:` id); (ii) the three "ids" are one hash prefix at three lengths (4, 4, 5 hex); (iii) card is stderr only, `--no-engraving-card` suppresses, nothing saves it as a kit file; (iv) verify-bundle never reads ids from the cards, so an mk1 from another wallet with a matching xpub passes; (v) fingerprint on the card is optional (`--privacy-preserving` prints `anon`), but the md1 keyed card still carries it.

## 7. BIP-39 Word Card (mk1/md1 encoded as words, optional RAID plates)
1. `word-card` plate; SHIPPED (toolkit `mnemonic word-card`, v0.106.0).
2. `mnemonic word-card --from MK1 --from MK2 [--parity-words N|--parity-pct P] [--raid 1|2]`; step: optional re-encoding of public cards for a word-based engraving; holder as mk1/md1 (public).
3. PUBLIC. BIP-39 English words, 88 words for the 2-chunk mk1 above; RS parity words optional; integrity tag default 44 bits (4 words) (`--integrity-bits`); header with geometry CRC.
4. Ids: no printed id other than the label index; header CRC and integrity tag are internal.
5. Verbatim: `# solo plate [0] (mk1, 88 words)` then one line `abandon actor airport gas forest thing ...`.
6. `mnemonic word-card --decode WORDS` rc0: `source_kind: mk1 / truncated: false / erasures_filled: 0 / xpub: tpub... / policy_id_stub_count: 1 / mk1: ... / mk1: ...` (decodes back to the full strings). A one-word change (`actor`->`actress`, `actual`) rc2: `error: word-card: header-CRC mismatch (corrupt geometry) — refuse` (zero parity budget; no repair). Checks only internal CRC/tag, not against a wallet.
7. Gaps: label says mk1 and word count only (no stub, fingerprint or chunk-set id); not covered by verify-bundle.

## 8. mt1 transaction set (signed-tx plate) and `tx:` QR record
1. `mt1` set (hrp `mt`) and `tx:` record; SHIPPED (mt 61c66a46, mt-cli `mt encode`).
2. `mt encode --in tx.hex [--from ID --to ID --to-label T --input-value I:AMT --qr]`; step: post-signing, after a wallet's PSBT is finalized (not part of wallet creation). Holder: the sender or an heir/hot device; BEARER (anyone holding can broadcast).
3. Public-structure but spend-authorising (bearer). mt1 strings 87 chars each x6 (37 B per chunk; payload ceiling 40 B, mt1_v1.json); `--qr` makes one `tx:<hex>` record, 447 chars. Header 55 bits = version(5)|chunk_set_id(20)|count-1(15)|index(15) (header.rs:4).
4. Ids: set id (chunk_set_id) 20 bits = top 20 bits of the txid in display form (pipeline.rs:17-27, header.rs:31); printed `0x2dcf2` = txid `2dcf2b97...`; `PREFIX mt1p9h8jqq9` (first 8 chars after `mt1`: version + set id + count; same on all strings); chunk index `1/6..6/6` to be engraved by hand. Not secret-derived; ties plate to the txid (public on-chain once broadcast). `--from`/`--to` are free text.
5. Verbatim legend (`mt encode --from deadbeef --to 11223344`, stderr):
```
    BEARER - ANYONE HOLDING THIS CAN BROADCAST IT
    FORMAT: mt1 codex32
    FROM WALLET deadbeef
    TO 11223344
    LOCKED TO BLOCK 96
  ...and on EACH plate, its number:  1/6, 2/6, … 6/6
```
Without flags: `FROM WALLET ????????        <-- NOT SUPPLIED` and `TO ????????   <-- NOT SUPPLIED`. QR legend: `FORMAT: raw transaction, QR — scan it, then broadcast`. Also `PREFIX    all 6 strings begin mt1p9h8jqq9 — strings sharing that prefix belong together` (main.rs:763) and `CUT       6 strings, 522 characters`.
6. `mt verify < typed.txt` rc0 `mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.` (main.rs:1412; re-derives txid against the set id, no node); 1 wrong char: rc0 same OK plus `CORRECTION APPLIED. 1 chunk needed repair: chunk 2 1 of 4 symbols pos 17 read q, corrected to d` (main.rs:1077; exit code 0, unlike ms 4/mk 5/md 5); missing chunk rc1 `mt verify: REFUSED — §1.1, the set does not verify / chunk 2 of 6 is missing`. `mt decode` prints BROADCASTABLE hex on stdout; `mt inspect` adds `STATUS PENDING` (queries a node if reachable). QR: `mt inspect --in scanned.hex`.
7. Gaps: FROM/TO are free text, not a wallet id (`????????` placeholder suggests 8 hex but any text is accepted); no redundancy (all 6 required); repair is reported in text but exit 0; `mt` has no link to md1/mk1 ids.

## 9. Other toolkit share/word plates (brief; not engraved by this repo's ms/mk/md)
| Plate | Cmd | Secret? | Ids / label observed | Verify path |
|---|---|---|---|---|
| SLIP-39 shares (20 words each) | `mnemonic slip39 split --from phrase=- --group 2,2 --group-threshold 1` | secret | 15-bit random identifier is inside the first words (every share began `western lunch academic`); no label printed, only `note: each share is secret material ... SLIP-39 shares have no authentication tag` | `slip39 combine` only (needs K shares) |
| Seed XOR shares (12 words each) | `mnemonic seed-xor split --from phrase=- --shares 2` | secret, each a valid BIP-39 phrase | no id; output `during bus slogan ...` twice (all-zero test entropy => equal shares); `warning: Seed XOR shares ... each of the N=2 lines is independently a complete BIP-39 phrase; ALL N shares are required` | combine only; a share is indistinguishable from a normal seed phrase |
| SeedQR digits | `mnemonic seedqr encode/decode` | secret | 48/96 digits, no id | decode only (not run) |
| `ms-shares` | `mnemonic ms-shares` | secret | same as section 2 (wrapper) | not run separately |

## 10. BIP-39 seed words, passphrase, account xpub (artifacts the tools print or imply)
`ms encode` states `passphrase: not stored in ms1 (record separately if used)`; `ms derive` states `language: english (DEFAULT)` and the notes that fingerprint/xpub depend on the wordlist language. Neither passphrase nor language is on any plate; `mnemonic restore` prints `(passphrase: none)` beside the fingerprint. Fingerprint `73c5da0a` is the only id tying the seed to public plates (mk1 origin_fingerprint, md1 keyed fingerprint, card block).

## 11. Hashlock sidecar: `hash:` record and `md compose` line
`ms hashlock` prints `hash:<64 hex>` (public digest) and `for md compose:  --wrapper wsh --path <your other paths> --path keyless,sha256=<digest> --experimental --md-only` (hashlock.rs, record line). This digest, not an ms1 id, is the only link between the preimage plate and the md1 policy; the preimage plate itself carries no digest, so checking a plate means re-running `ms decode` and matching one of 4 digest lines by eye.

## 12. PROPOSED / named only
- "HASHLOCK PHRASE plate" (phrase + method line + hash line): named in `ms hashlock` stderr (hashlock.rs:565, 598); no producing command or format found in the CLI. Status: named only.
- md1 12-word wallet-policy phrase (`WalletPolicyId::to_phrase`, identity.rs:140; spec §8.4): library function SHIPPED, no md-cli or toolkit verb prints it in my runs.

## ID catalog
| Id | Length | Derivation | Printed where | Plate types carrying it |
|---|---|---|---|---|
| ms1 tag `entr` / `hash` | 4 chars | fixed constant (consts.rs:36,48) | in the ms1 string, `ms inspect tag:` | ms1 seed, ms1 preimage |
| ms1 share-set id | 4 chars | getrandom, re-rolled vs blocklist (shares.rs:36-50); not secret-derived | in string, `ms inspect id: 7tf0` | ms1 shares |
| ms1 threshold / share index | 1 char each | chosen k; index from pool (shares.rs:25) | in string; `inspect threshold/index` | ms1 shares (threshold `0`, index `s` on singles) |
| master fingerprint (origin_fingerprint) | 4 B / 8 hex | BIP-32 hash160(master pubkey)[0..4]; depends on language+passphrase; secret-derived | `ms derive`, `mk inspect`, `mnemonic restore`, bundle card `# fingerprint:`, md1 keyed `origins` | mk1, md1 keyed, bundle card (not on ms1) |
| xpub_fingerprint | 4 B | fingerprint of the card's xpub (inspect.rs:73) | `mk inspect` only | mk1 (computed) |
| policy_id_stub | 4 B | standalone: user/`--from-md1`; toolkit: wallet-policy-id[0..4] or template-id[0..4] (bundle.rs:1336) | `mk inspect policy_id_stubs: 444be2c9` | mk1 |
| mk1 chunk_set_id | 20 bits / 5 hex | standalone: SHA-256(bytecode) top 20 (chunk.rs:45); toolkit: stub top 20 XOR slot (synthesize.rs:77,95) | `mk inspect chunk_set_id: 444be (stamped)`; card `# mk1:`, `# ms1:` | mk1 chunks, bundle card labels for mk1 and ms1 |
| md1 chunk-set-id | 20 bits / 5 hex | md1-encoding-id top 20 (chunk.rs:177) | `md encode chunk-set-id: 0x5bdd9` | chunked md1 |
| md1-encoding-id | 16 B | SHA-256(canonical payload)[0..16] (identity.rs:40) | `md inspect` | md1 |
| wallet-descriptor-template-id | 16 B | SHA-256(tree + path records)[0..16] (identity.rs:76) | `md inspect` | md1 (keyless or keyed) |
| wallet-policy-id | 16 B | as above plus fps/xpubs when present (identity.rs:191) | `md inspect`; hex used by `--expect-wallet-id` | md1 |
| wallet-policy-id-fingerprint | 4 B | wallet-policy-id[0..4] | `md encode --policy-id-fingerprint`, `md inspect` | md1 (encode output) |
| bundle card `md1:` id | 4 hex | policy-id[0..2] (or template id) (bundle.rs:1376) | card line `# md1: 444b` | bundle card only (not on md1 string) |
| hashlock digest `hash:` | 32 B / 64 hex | sha256 (or hash256/ripemd160/hash160) of preimage; preimage = PBKDF2(salt "ms-hashlock-v1", 100000, 32 B) | `ms hashlock`, `ms decode` | preimage plate sidecar, md compose line |
| mt1 set id | 20 bits / 5 hex | top 20 bits of display txid (pipeline.rs:17) | `mt verify set 0x2dcf2`, in every mt1 string | mt1 strings |
| mt1 invariant prefix | 8 chars | version+set id+count | `PREFIX mt1p9h8jqq9` | mt1 strings |
| mt1 chunk index | 15 bits | position in set | in string; user hand-engraves `1/6` | mt1 strings |
| SLIP-39 identifier | 15 bits | random (SLIP-39 spec; not read from code here) | first words of each share | SLIP-39 shares |
| Word-card header CRC / integrity tag | CRC; 44-bit tag default | internal | not printed | word-card |
| mk1/md1 BCH checksum | (not measured) | codex32-style BCH | in string | all |

## Essential files
- mnemonic-toolkit crates/mnemonic-toolkit/src/format.rs:225-350@9069ad83; src/cmd/bundle.rs:1336-1450@9069ad83; src/synthesize.rs:77-97@9069ad83
- mnemonic-key crates/mk-codec/src/string_layer/chunk.rs:45-54@95d70a5a; crates/mk-cli/src/cmd/mod.rs:120-176@95d70a5a
- descriptor-mnemonic crates/md-codec/src/identity.rs:40-290@62280dd9; chunk.rs:177@62280dd9
- mnemonic-secret crates/ms-codec/src/shares.rs:25-50@9b3332e0; crates/ms-cli/src/cmd/hashlock.rs:505-600@9b3332e0
- mnemonic-transaction crates/mt-codec/src/string_layer/pipeline.rs:17-27@61c66a46; crates/mt-cli/src/main.rs:750-770,1060-1080,1400-1415@61c66a46

Counts: plate types 14 (ms1 seed, ms1 share, ms1 hash preimage, mk1, md1 keyless, md1 keyed, bundle card block, word card, mt1 set, mt tx: record, SLIP-39, seed-XOR, SeedQR, hashlock phrase plate [named only]); ids 19; Critical 0, Important 2 (bundle-card ids `ms1:`/`md1:` are not found on the plates they label; verify-bundle never compares ids), Minor 4 (mt repair exits 0; mk1 chunk_set_id two derivations; word-card label lacks ids; hashlock preimage plate carries no digest).
