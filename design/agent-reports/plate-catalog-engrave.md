# Plate catalog: engrave group (me, seedhammer fork, mnemonic-gui)
Model: Claude Sonnet 5.5 (claude-sonnet-5-5)
Heads read: me 88298859, seedhammer a41e9195, mnemonic-gui 336e5443 (toolkit 9069ad83 for card-id lines). Cite form file:line@sha; fork files = seedhammer@a41e9195, me = mnemonic-engrave@88298859.
Run: me 0.13.0, mnemonic 0.106.0, ms 0.20.4, mk, md (installed). Scratch: /scratch/cache/plate-catalog/engrave/ (bundle1.txt, manifest1.json, wc.txt, plates/*.svg, sh/ = `git archive` copy of the fork, built with nix go 1.27.3; plateview + a size probe were RUN).
**Honesty note**: the firmware screens/plate text are NOT run on a device or emulator (no hardware). Fork "labels" below are string literals read from the cited lines; host-tool texts are pasted from real runs. mnemonic-gui is a generic form front-end over the CLIs' `gui-schema` (src/schema/*.rs); it lays out, names and verifies no plate (grep of src for "plate": only help strings; its only plate-ish text is the CLI "engraving card" help, src/schema/md.rs:92,1017). So no GUI-owned plate entry.

## Test input (signet, BIP-39 test vector) and the real bundle
`echo "abandon x11 about" | mnemonic bundle --network signet --template bip84 --slot '@0.phrase=-'` rc=0 gives ms1 `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f`, 2 mk1 chunks, 3 md1 chunks and trailer lines `# ms1: 444be / # mk1: 444be / # fingerprint: 73c5da0a / # origin path: m/84'/1'/0' / # Template: bip84 / # md1: 444b`.
`md inspect` of its md1: `md1-encoding-id: b3a1cedfde2ef44801396a6c8df75557`, `wallet-descriptor-template-id: 45775d4d6561625de6efadaad70a1e9b`, `wallet-policy-id: 444be2c90797d4a6770ac697579a5f27`, `wallet-policy-id-fingerprint: 0x444be2c9`. `mk inspect`: `policy_id_stubs: 444be2c9`, `chunk_set_id: 444be (stamped)`, `xpub_fingerprint: e99b8628`, `origin_fingerprint: 73c5da0a`.

## Physical budget (RUN: scratch Go probe against backup.CharsPerLine/LinesPerPlate with sh2.Params and the sh font)
Plate 85mm square (backup/backup.go:82), outer margin 3mm (:78), 10mm corner screw-hole bands (passphrase.go comment ~:190). Metadata lines are capped at 64mm (the 32-char `FINGERPRINTS TYPED, NOT VERIFIED` sits exactly at the cap). Title/footer cap MaxTitleLen=18 (backup.go:76).
| font mm | 6.0 | 5.0 | 4.4 | 3.8 | 3.4 | 3.0 |
|---|---|---|---|---|---|---|
| chars/line | 22 | 26 | 30 | 34 | 38 | 44 |
| lines/plate | 13 | 15 | 17 | 20 | 23 | 26 |
Fixed fonts: seed/ms1 words 4.1mm (backup.go:297), title/MFP rows 3.0mm (:299), mk1/md1 body default 3.8mm (:298). Constant-time face fits 39x26 at 3.0mm (plateview textproof/bothproof run). Bundle trial-fit reserves 18 W's as title and footer (gui/bundle_flow.go:448), costing an unmarked plate 1 row of 20. One side only: EngraveSeed returns the front side (backup.go:130-140); passphrase/hashlock/text are single-face. No back-side content found in any plate type.

## Plate types (12 entries; 3 non-plate artifacts after)
Common: all SHIPPED on the fork default branch unless stated. Holder after cutting = creator unless noted (the engrave layer never hands a plate to anyone; handing out is outside the code).

### 1. BIP-39 word plate (`backup.Seed`, "Seed" plate) SHIPPED
- Producer: device `New > Input Seed` -> gui.go:2865-2895 `engraveSeed` (gui.go:844-865); also BIP-85 child (bip85.go:137-141), sealed unlock (unlock_session.go:300-316). Step: after seed entry; first plate.
- Encodes SECRET: 12/24 BIP-39 words numbered 1..N, uppercase, plus SeedQR (qr.M, gui.go:845). Refugium build: QR still cut for BIP-39 (ms1 QR is what is removed, profile_refugium.go header section 4.4).
- Ids: MFP only, 8 uppercase hex, centered above the word block, 3.0mm (backup.go:333 `%.8X`, no grouping). MFP = BIP-32 master fp of the seed WITH an empty passphrase by default (gui.go:2865 `masterFingerprintFor(m, Mainnet, "")` -> bip32.MasterFingerprint = Fingerprint(pubkey) of the master key, bip32/master.go:42-48); with a typed passphrase the operator picks on screen `Engrave fingerprint`: `No passphrase XXXXXXXX` (default) or `Passphrase XXXXXXXX` (gui.go:2880-2888). Not secret-derived beyond seed-derived; LINKS this plate to the mk1/md1 `SEED FP:` footer, the mk1 origin fp and the passphrase plate.
- Label: title row empty (engraveSeed sets no Title, gui.go:853-861). Plate text = `MFP / 1 ABANDON ... 12 ABOUT / (blank title)`. Rendered preview (plateview -plate seed) shows words+QR only (MFP 0 in preview, gui/preview.go:206).
- Verify: `Verify Plate` (gui/plate_verify.go:201): menu `every word / even words / odd words / 6 words / 3 words / read only / skip`; result lines `device-compared (every word)`, `device-compared (N of M)`, `operator-asserted`, `not verified` (plate_verify.go:50-62); mismatch `<noun> <labels> did not match the plate.` (:323). Compared against the words the operator types fresh; file is name-locked to never read the payload (:11-17). Not run (device).
- Gaps: no title, so a bare-fp plate and a passphrase-fp plate look identical (MFP label unlabelled: no "SEED"/"COMB" word); 12-word plate carries no wallet/policy id.

### 2. codex32 / ms1 seed-string plate (`backup.SeedString`) SHIPPED
- Producers: (a) on-device `Input Seed > CODEX32` -> gui/codex32_polish.go:247-249; (b) sealed unlock gui/unlock_session.go:352-360 (Refugium: text only, F7 4.4); (c) host `ms encode` makes the string; the ms1 in a bundle engraved through bundleEngrave is a DIFFERENT layout (entry 2b). Creation step: typed on the device after `me bundle`/`mnemonic bundle` (me checklist: `ms1 secret  -> TYPE ON DEVICE (New > Input Seed > CODEX32); never via this tool`).
- Encodes SECRET. Format: HRP `ms`, 50 chars for 12-word entropy (ms verify: `OK: valid v0.1 entr (12 words, 50 chars)`), BIP-93 BCH. Engraved UPPERCASE, groups of 10, col1 up to 16 groups, col2 up to 4 (+bottom) (backup.go:301-373); optional SeedQR scale 3, max 33 modules (backup.go:158-160).
- Ids: title = codex32 identifier (4 chars) from `scan.Split()` (codex32_polish.go:247). For `ms encode` entropy cards the id is the constant `entr` (RUN `ms inspect`: `tag: entr`), so it is not secret-derived and does not distinguish seeds; for `ms split` shares it is the share-set id. MasterFingerprint field exists but callers leave 0 (no fp printed).
- Label: `ENTR` (title) above `MS10ENTRSQ QQQQQQQQQQ ...` groups (code, not run).
- Verify: host: `ms verify --in f` rc=0 `OK: valid v0.1 entr (12 words, 50 chars)`; corrupt last char rc=1 `error: BCH checksum invalid (short code); engraving error or transcription typo`; `ms repair --in` prints `# ms1 chunk 0: 1 correction at position 46: 'q' -> 'f'` and `repair: correction UNVERIFIED ...`. Device: singleSigVerifyFlow asks the operator to hand-type the ms1 (singlesig_verify.go:188-196) and compares recovered entropy, not the string (bundle/verify.go:23-26).
- Gaps: two seeds with `entr` give identical titles; the plate has no fp/wallet id; Refugium cannot read back (see Verify gap below).
### 2b. ms1 string inside the bundle path (`bundleEngrave`, cardMS1) SHIPPED
- validateMdmkStrings -> EngraveText, ms1 forced TEXT ONLY (`noMS1QR`, gui.go:2724), lowercase verbatim, NEVER titled/footed (bundle_flow.go:575-580: a secret share must not carry a wallet fp). Label: none. Same verify as 2.

### 3. md1 descriptor/policy plate (`backup.Text`) SHIPPED
- Producers: `New > Engrave Bundle/Single-Sig/Multisig/Wallet Policy/Build Policy` (bundleEngrave callers: bundle_flow.go:57, singlesig.go:263, multisig.go:300, multisig_build.go:503, composer_flow.go:498, wallet_policy.go:159); NFC push of `me`/NDEF strings. Step 3 of 3 after ms1/mk1 (card order card-then-plate). Not Refugium-NFC.
- Encodes PUBLIC. md1 bech32-ish chunks (run: 3 chunks, 66 chars each, `md1fkwsupq...`), BCH checked on read (bundle gatherer) per chunk.
- Ids carried: the chunk-set id (20 bit, 5 hex, `b3a1c`) is INSIDE the string = top 20 bits of md1-encoding-id = SHA256(canonical payload)[0:16] (md/identity.go:11-33). Printed beside it by me: manifest `"chunk_set_id": "0xb3a1c"`; toolkit card prints `# md1: 444b` (stub bytes, a different id, see catalog). Optional engraved marks (single-sig FULL only, singlesig.go:367-374): title `PASSWORD REQUIRED` (when a passphrase was used) and footer `COMB FP: XXXX XXXX` or `SEED FP: XXXX XXXX`; composer plates: title `PREIMAGE REQUIRED` when any path is hashlocked (composer_preimage_plate.go:505-509). Multisig/other flows pass "" "" (marking "R-B, a later phase", multisig.go:300).
- Label verbatim: standalone/multisig = NO header (title "" footer ""); the `TEXT + QR`/`TEXT ONLY`/`QR ONLY` strings are chooser labels, not cut (gui.go:2725-2740). On-screen guidance only: `Card %d of %d | Plate %d of %d` (bundle_flow.go:630); packing puts several chunk strings per plate as separate paragraphs, within a card never across (:462-466).
- Verify: `me bundle --in pub.txt` rc=0, manifest `integrity: set-verified` per set, checklist `plate 1/5  md1 policy  -> push via NFC & engrave`. `mnemonic verify-bundle ... --bundle-json` rc=0 rows `md1_decode: ok`, `md1_wallet_policy: ok wallet-policy mode confirmed`, `md1_xpub_match: ok ...`, `result: ok`; wrong seed rc=4 `md1_xpub_match: fail md1 xpub differs from expected`, `result: mismatch`. Corrupt chunk: `mnemonic inspect` rc=1 `error: md1 codex32 decode: BCH checksum verification failed`. Device: bundle.Verify compares fp, xpub, path, md1 EXACT strings and the mk1<->md1 stub binding (bundle/verify.go:32-60,113); `Verify OK` / `Verify Failed` screens (singlesig_verify.go:232-244). Reads plates back over NFC only.
- Gaps: md1 has no cut label naming the wallet (only single-sig FULL footer carries an fp); the `me` md1 id (b3a1c) and the toolkit card md1 id (444b) disagree for the same md1; keyless templates vs keyed not distinguishable by label (template flag only in on-screen consent).

### 4. mk1 key-card plate (`backup.Text`) SHIPPED
- Same producers as 3 plus `Derive Xpub` (derive_xpub.go:571-598, `Plate %d of %d` chooser). Encodes PUBLIC xpub+origin+stubs. Run: 2 chunks (`mk1qpg397pq...`, long then regular BCH variant); `mk inspect`: `origin_fingerprint 73c5da0a`, `origin_path 84'/1'/0'`, `policy_id_stubs: 444be2c9`.
- Ids: chunk_set_id 20 bit in each chunk (stamped `444be`; toolkit derives it from policy stub XOR slot, mnemonic-toolkit bundle.rs:1404-1421; content-derived would be `7fa49`); policy_id_stub 4 bytes (`444be2c9`) = top 4 bytes of WalletPolicyId for keyed policies, of WalletDescriptorTemplateId for keyless (md/template_id.go:112-117); origin fp 73c5da0a. The stub is what binds mk1 to md1. A derive-xpub card with stub `00000000` shows screen `Unbound Key Card ... placeholder policy stub (00000000) and is NOT bound to a wallet policy` (derive_xpub.go:548-551).
- Label: identical rules to md1 (same title/footer marks; me checklist names it `mk1 [73c5da0a/84'/1'/0'] chunk 1/2`, privacy cards omit fp).
- Verify: as 3; `me bundle` warns (rc=0, stderr, RUN): `warning: this key card's stamped chunk-set id (444be) was not derived from its content, which computes 7fa49. ... To fix it, re-mint: run mk encode again without --chunk-set-id ...`. Device shows ` [csid 444be!7fa49]` markers + same warning text (gui/bundle.go:61-84,98), `Note: mk1 key [csid ..] -- chunk-set id mismatch; see Inspect key for detail.` on verify screens (bundle.go:99-110). mk1 fp/xpub/path mismatch rows: `mk1_xpub_match: fail xpub does not match`, `mk1_fingerprint_match: fail fingerprint does not match`.
- Gaps: a stock toolkit 0.106 bundle triggers the me and device csid warning (observed rc=0 with warning); mk1 plate of cosigner N carries no slot label; privacy-preserving cards drop the fp.

### 5. BIP-39 passphrase plate (`backup.Passphrase`) SHIPPED fork-side, hidden in Refugium
- Producer: start-screen `BIP-39 Password` program, and offered after a passphrase single-sig engrave (singlesig.go:~400 `singleSigPassphrasePlateOffer`). Refugium build takes no passphrase at all (profile_refugium.go header D4). Holder: creator.
- SECRET passphrase VERBATIM, spaces drawn as SpaceMark `0x1f` glyph, legend `<mark> = SPACE` (passphrase.go:18-21,168). Optional QR (passphrase only).
- Ids: SeedFP, CombinedFP (8 hex, grouped `XXXX XXXX` by GroupFingerprint, passphrase/passphrase.go:90-95), PolicyID 8 hex. Lines (passphrase.go:256-259): `SEED FP: XXXX XXXX`, `EXPECTED COMB FP: XXXX XXXX`. Footer is one of: typed `FINGERPRINTS TYPED, NOT VERIFIED` (:175) or derived `POLICY XXXX XXXX  DERIVED` (:211-234, 25 chars). Links to word/mk1/md1 plates via fp and policy id. Passphrase plate is NOT counted in the backup plate set (multisig_build_census.go:345-364 text).
- Verify: none for the plate. Fingerprints are "typed, not verified" or derived this session; no read-back of the passphrase. Rendered check: plateview -plate passphrase (visual only).
- Gaps: no verify path; passphrase plate carries no title naming itself except the legend; footer `FINGERPRINTS TYPED...` is the only provenance statement.

### 6. Hashlock preimage plate, string form (`backup.Hashlock`, HashlockString) SHIPPED
- Producer: composer `Preimage plate > preimage string` (composer_preimage_plate.go:121-131); host `ms hashlock`. Holder: creator; not a seed, does not travel with the policy set (hashlock.go:24-28). SECRET (spend preimage).
- Format: ms1 kind-0x03 string, 75 chars, lowercase, UNGROUPED, verbatim (hashlock.go:~26-35); `ms inspect` accepts 75 for preimage.
- Label: title `HASHLOCK PREIMAGE`, footer `NOT A SEED` (hashlock.go:58-60), locator rows: `path N`; `hash  <kind token> <first8..last8>`; `mk1 stub (template): <8hex>` or `mk1 stub (policy): <8hex>`; `matches hash N in the payload` (composer_preimage_plate.go:243-262).
- Ids: digest first-8/last-8 hex (public; binds plate to the md1 lock, kind token sha256/hash256/ripemd160/hash160), mk1 stub (links to key cards), path index. Verify: composer self-check at cut (composer_selfcheck.go) is the only check I found; not run; no host command reads the plate back except `ms inspect`/`ms verify`.
### 7. Hashlock phrase plate (HashlockPhrase) SHIPPED
- Same producer, rows `phrase + method` / `phrase + method + QR`. Title `HASHLOCK PHRASE`, footer `NOT A SEED`; body = phrase with SpaceMark + method line; QR scale 2 (opt-in, hashlock.go:~70) encodes the section 8.6 text, never the ms1 string. Same locator rows and ids as 6.

### 8. SLIP-39 share plate (Seed layout, verbatim) SHIPPED
- Producer: SLIP-39 recovery > `Engrave shares` (slip39_polish.go:497-512). SECRET share words uppercase. Title `<identifier> #<member>/<threshold>`, e.g. max `32767 #16/16` (slip39_polish.go:502). No MFP. Verify: none found beyond word-plate verify style; share id is the only link between shares.

### 9. Transaction TEXT plates (mt1) and 10. QR plates (`tx:`) SHIPPED
- Producer: `me sysw pack` builds the flash image; device `Engrave Transaction` (gui/transaction.go:347,925). Choices `TEXT PLATES`/`QR PLATES`. PUBLIC-ish (signed tx is a bearer instrument: me refuses `tx:` on argv).
- Title row (transaction.go:1134-1142): `TX XXXXXXXX n/m` (first 8 hex of txid, uppercase) or `SET XXXXX n/m` (5-hex mt1 set id) for unconfirmed sets. Picker rows `TX XXXXXXXX | N B | k strings`, `UNSIGNED ...`, `SET XXXXX | UNCONFIRMED | ...` (:380-396). Unsigned legend substitution `UNSIGNED INPUT - CANNOT BE BROADCAST - RE-EXPORT` (:173).
- Verify: device cannot read back (no camera); post-cut screen `N plate(s) cut. TEST THEM NOW, before you file them.` then `Type one string into mt verify, then mt decode the whole set.` or `Scan every QR with a phone, join the hex, and run mt inspect on it.` (transaction.go:1017-1045). Order does not matter.

### 11. Free-text plate (`backup.FreeText`) SHIPPED
- Producer: free-text program (gui/freetext_flow.go). User-typed title (<=18, ftMaxLineLen=backup.MaxTitleLen, :28) and footer, VERBATIM, never uppercased/truncated (freetext.go:14); body at one of 6 rungs, optional QR scale 2. Ids: none. Verify: `Test Pattern` plate (freetext_proof.go:541, ftProofFooter exactly 18 chars) is a legibility check, not a content check.

### 12. Word Card (BIP-39 words of an mk1/md1, optional RAID) SHIPPED in toolkit, no fork engrave path found
- `mnemonic word-card --from <mk1 chunks>` rc=0 prints `# solo plate [0] (mk1, 88 words)` then 88 BIP-39 words (run, wc.txt). Decode: `--decode -` prints `source_kind: mk1 / truncated: false / erasures_filled: 0 / xpub: ... / mk1: mk1qp96g8pq...` rc=0; a corrupted first word: rc=2 `error: word-card: header-CRC mismatch (corrupt geometry) — refuse`. Ids: none on the card besides the header `[0]` index and integrity tag (default 44 bits, 4 words). Observation: decoded mk1 re-mints the chunk-set id (`mk1qp96g8p...` vs original `mk1qpg397p...`), after which `me bundle` raises no csid warning.
- Gap: grep of the fork (gui/, backup/) finds no Word Card reader or engraver; how the 88 words get cut is not a coded path (would use the BIP-39 Seed layout by hand: undecided, open question).

## Non-plate artifacts in this group
| Artifact | Producer | Content | Verify |
|---|---|---|---|
| `me bundle` manifest+checklist | `me bundle --in f [--manifest f]` (manifest.rs, run) | JSON `plates[]` kind md1/mk1-chunk/ms1, chunk_set_id, chunk_index, card_fingerprint, card_path, integrity `set-verified`/`n/a`; stderr checklist lines (above) | exit 0/2; `--preview` rc=2 `me: me-preview version mismatch: sidecar is "0.10.0", expected "0.13.0"; refusing to render.` (installed sidecar stale) |
| Public-data hash `me hash --unsealed <records>` | me/hash | RUN `175f d4dd de4b bb42 d2bb 0af0 75b8 3e42` = first 16 bytes, lowercase hex, 8 groups of 4 (SPEC_encrypted_payload_delivery.md section 6.6) | compared by eye against the value the device shows on payload load |
| Device restore document / plate census (screen only, read-only paging) | after single-sig/multisig/composer engrave | `Master fp: %08x`, `Descriptor:`, `First receive:`/`First change:`, `This engraves N plates.`, `This backup is N plates:` ... `If any of them is missing, this backup is incomplete.`, passphrase sentences (singlesig_restore.go:107; multisig_build_census.go:66,106-112,345-364) | verify status lines `These plates were not fully checked...` / `A verification check ran and did not pass...` (verify_status.go:140-150) |
| Sealed/systemwide payload (flash image) | `me seal`, `me sysw pack` | records list; device plate list labels `md1 1/3`, `mk1 2/3 | 1/2` (card then plate), else `record N` (unlock_platelist.go:32-65) | n/a (device shows hash above) |

## Verify gap that governs all public plates (Refugium build)
Under the Refugium tag the device reads no NFC, so bundle verify refuses before asking for the seed: `This build reads no cards over NFC, so it cannot read these plates back. Verify on another build.` (gui/nfc_scan.go:208; gates singlesig_verify.go:106, multisig_verify.go:777). Only the word-plate verify (entry 1) and host tools check md1/mk1/ms1 plates there.

## ID catalog (engrave group)
| Id | Len | Derivation (cite) | Printed where | Carried by |
|---|---|---|---|---|
| master fingerprint (MFP, seed fp, comb fp) | 8 hex (4 B) | Fingerprint(pubkey of BIP-32 master key), bare or with passphrase (bip32/master.go:42-56; gui.go:887-902) | above words; `SEED FP:`/`EXPECTED COMB FP:`; footer `SEED FP:`/`COMB FP:`; mk1 origin fp; toolkit `# fingerprint` | plates 1,3(single-sig),4,5 |
| codex32 id / tag | 4 chars | share identifier from codex32 header; `entr` constant for entropy cards (run) | title of ms1 seed-string plate | 2 |
| SLIP-39 identifier + member/threshold | <=5 digits + #i/k | share header | title `32767 #16/16` | 8 |
| md1 chunk_set_id | 20 bit, 5 hex | top 20 bits of md1-encoding-id (md/identity.go:31-33) | inside md1 chunks; me manifest `0xb3a1c` | 3 |
| md1-encoding-id | 16 B | SHA256(canonical payload)[0:16] (md/identity.go:11-21) | `md inspect` only | not on a plate |
| wallet-policy-id | 16 B | SHA256 of canonical template + per-@N records [0:16] (md/walletpolicyid.go:5-30) | `md inspect` (`444be2c9...`) | not on a plate |
| wallet-descriptor-template-id (WDT-Id) | 16 B | SHA256(use-site path, tree, TLV)[0:16] (md/template_id.go:21-39) | `md inspect`; device template consent screen | not on a plate |
| policy_id_stub / "mk1 stub" | 4 B (8 hex) | top 4 B of WalletPolicyId (keyed) or WDT-Id (keyless) (md/template_id.go:112-117) | inside mk1; hashlock locator `mk1 stub (policy\|template): xxxxxxxx`; passphrase footer `POLICY xxxx xxxx  DERIVED` | 4,6,7,5 |
| mk1 chunk_set_id | 20 bit, 5 hex | stamped by toolkit = stub-derived XOR slot (toolkit bundle.rs:1404-1421); content-derived value is mk.DerivedChunkSetID | inside mk1 chunks; me manifest; device `[csid a!b]` | 4 |
| toolkit card ids `# ms1: 444be`, `# mk1: 444be`, `# md1: 444b` | 5/5/4 hex | ms1 and mk1 share the slot-aware id; md1 shows stub prefix (format.rs:313,347; bundle.rs:1380) | host engraving card only; ms1 string itself carries `entr` | 2,3,4 (link ms1<->mk1) |
| hashlock digest short form | first8..last8 hex + kind token | md.HashLock digest (composer_preimage_plate.go:252) | hashlock locator `hash  <kind> ...` | 6,7 |
| path index | int | composer path order | locator `path N` | 6,7 |
| txid8 | 8 hex | first 8 of TxidDisplay (transaction.go:394,1135) | `TX XXXXXXXX n/m` | 9,10 |
| mt1 set id | 5 hex | mt1 chunk-set id | `SET XXXXX n/m` | 9 |
| public-data hash | 16 B, 8x4 hex | section 6.6 hash of public records | `me hash`, device payload screen | payload |
| plate/card position | n/N | counters | me `plate 4/5`; device `Card X of Y | Plate X of Y`, plate list `mk1 2/3 | 1/2` | all public plates |
| xpub_fingerprint | 8 hex | mk inspect | host only | none |
Linking (privacy/deniability): the MFP printed on the word plate equals the mk1 origin fp and md1 footer fp, so word plate, key card and descriptor plate are mutually linkable by one 8-hex id; stub ties every mk1 to its md1 and to a hashlock plate; the passphrase plate repeats SEED FP and COMB FP, linking the passphrase to the seed plate. ms1 plates deliberately carry no fp (bundle_flow.go:567-580) and a constant `entr` tag.

## Gaps (facts only)
1. Plates unlabelled: md1, mk1 (standalone/multisig/composer-without-hash), ms1 in the bundle path carry no engraved title/footer; two mk1 plates of different cosigners or an md1 vs mk1 plate differ only by their string prefix (`mk1`/`md1`) and chunk body.
2. Two plates indistinguishable by label: BIP-39 plate with bare fp vs passphrase fp (MFP has no tag); all `entr` ms1 seed-string plates (title `ENTR`); multiple SLIP-39 shares differ only by index.
3. Ambiguous ids: same md1 shows `b3a1c` (me chunk-set id) vs `444b` (toolkit `# md1:`) vs stub `444be2c9`; mk1 stamped `444be` vs content `7fa49` raises a warning on a stock bundle (me and device); ms1 card id `444be` printed by toolkit is not inside the ms1 string.
4. No verify path: passphrase plate (typed/derived footers only), SLIP-39 plate, hashlock plate, free-text plate, tx plates (device has no camera; says test with mt), Word Card in the device; in the Refugium build all md1/mk1 read-back (NFC off).
5. `me bundle --preview` unusable here: stale `me-preview` 0.10.0 vs me 0.13.0.
6. Restore document and plate census are screen-only, never engraved or saved.
7. Word Card has no fork engrave/decode path found.
8. No PROPOSED plate types found in this group's design docs (searched FOLLOWUPS/IDEA/DoNextList for plate-type proposals); the fork and me contain no `mr1` or kit awareness (grep empty).

## Open questions (product, not decided here)
- Which fp does the BIP-39 plate print by default in a Refugium kit (bare vs combined), and should the label say so? (Refugium takes no passphrase, so bare only.)
- How should Word Card words be cut (BIP-39 word layout vs text)? No coded path.

Essential files
- /scratch/cache/plate-catalog/engrave/sh/backup/backup.go:76-130,296-375 (geometry, seed/ms1 layouts)
- /scratch/cache/plate-catalog/engrave/sh/backup/passphrase.go:18-260; backup/hashlock.go:55-62
- /scratch/cache/plate-catalog/engrave/sh/gui/bundle_flow.go:434-470,560-660; gui/singlesig.go:355-375
- /scratch/cache/plate-catalog/engrave/sh/gui/gui.go:844-903,2713-2760,2862-2900
- /scratch/cache/plate-catalog/engrave/sh/gui/plate_verify.go:50-110,201-335; gui/singlesig_verify.go:100-244; gui/nfc_scan.go:150-210
- /scratch/cache/plate-catalog/engrave/sh/gui/transaction.go:380-396,1010-1146; gui/unlock_platelist.go:32-65
- /scratch/cache/plate-catalog/engrave/sh/md/identity.go:11-35; md/template_id.go:21-117
- /scratch/cache/plate-catalog/engrave/manifest.rs:99-240 (me bundle checklist); mnemonic-toolkit crates/mnemonic-toolkit/src/cmd/bundle.rs:1380-1421
- /scratch/cache/plate-catalog/engrave/bundle1.txt, manifest1.json, wc.txt (real run outputs)
(The sh/ tree is `git archive a41e9195`; same paths exist at seedhammer@a41e9195.)

Counts: plate types 12 (+2b variant) and 4 non-plate artifacts; ids 16; Critical 0, Important 0, gaps 8 (Minor/Nit not graded; no product decisions taken).
