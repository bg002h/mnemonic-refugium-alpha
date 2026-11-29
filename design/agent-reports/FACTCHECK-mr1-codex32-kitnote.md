# FACTCHECK: Coldcard Codex32 import, ms1 payload layout, SeedQR

Date: 2026-10-05. Method: fresh git clones of the source repos and reads of the source text (code and in-repo specs). Byte-level claims were checked by running Coldcard's own `shared/codex32.py` under CPython. No summaries or third-party docs were used.

Sources pinned:
- Coldcard/firmware `3e32e32a49c551b35e7bb3cecbf910241f553537` ("New release: 2026-09-30T2026-v5.6.3"). This is also the current `master` tip, so master and 3e32e32 are the same tree.
- bg002h/mnemonic-secret `8fef227170da46289c3a81ffe661916f33e022c3` (master, 2026-09-26)
- SeedSigner/seedsigner `b2199c68b475eab0035b863b156f149757a1b4a6` (default branch, 2026-10-03)

---

## 1. Coldcard "Import Codex32"

### Where it is in the menus (source text)
- `shared/flow.py:474-478`, `EmptyWallet` (has a PIN but no seed yet): `MenuItem('New Seed Words', ...)`, `MenuItem('Codex32', menu=make_codex32_menu, arg=False)`, `MenuItem('Import Existing', menu=ImportWallet)`.
- `shared/seed.py:1638-1645`, `make_codex32_menu`: `Generate`, `Import Codex32` (`f=import_codex32`), `Shamir Recover`, `Derive Shares`, `Calculate Checksum` / `Calc Checksum`.
- Temporary-seed path: `shared/seed.py:1595`, `MenuItem("Codex32", menu=make_codex32_menu, arg=True)`. This sits in the ephemeral/temporary seed menu next to `"Import Words"`.
- Docs: `docs/codex32.md:3`: "_(new in v5.6.3 for Mk4/Mk5 and v1.5.3Q for Q)_".

Menu paths are therefore: **Codex32 > Import Codex32** (blank wallet top menu) and the temporary-seed menu's **Codex32 > Import Codex32**.

### How the payload is interpreted: it depends on the HRP, and ms1 means a raw BIP-32 master secret
`shared/stash.py:64-83`, `SecretStash.encode`:
```python
if codex32 is not None:
    from codex32 import CX_HRP, CW_HRP
    assert codex32.is_secret_share()
    seed, _ = codex32.to_seed_and_pad()
    if codex32.hrp == CX_HRP:
        assert len(seed) == 64
        nv[0] = 1                      # xprv marker: chaincode||privkey
        nv[1:65] = seed
    elif codex32.hrp == CW_HRP:
        assert len(seed) in (16, 24, 32)
        nv[0] = 0x80 | ((len(seed) // 8) - 2)   # BIP-39 words marker
        nv[1:1+len(seed)] = seed
    else:                              # i.e. ms
        assert len(seed) in (16, 32, 64)
        nv[0] = len(seed)              # same marker as master_secret= branch
        nv[1:1+len(seed)] = seed
```
Compare with `stash.py:95-101`, the `master_secret` branch ("between 128 and 512 bits of master secret for BIP-32 key derivation"; `nv[0] = vlen`).

**Verdict:** an `ms1` string is stored as a **raw BIP-32 master secret**, which is BIP-93 semantics. It is not stored as BIP-39 entropy. BIP-39 entropy goes through Coldcard's own extension HRP **`cw`**. The `docs/codex32.md:42-52` table confirms this:

| Active wallet | Split format | Recovery restores | Share characters |
|---|---|---|---|
| English BIP-39 words (12, 18, 24) | `cw1` | Original words | 48, 61, 74 |
| Raw BIP-32 master seed (128, 256, 512 bits) | `ms1` | Master-seed bytes | 48, 74, 127 |
| Extended private key ... | `cx1` | Chain code and private key | 127 |

The same document says: "`ms1` is defined by BIP-93. `cw1` and `cx1` are COLDCARD extensions ... the same bytes interpreted as BIP-39 entropy, a BIP-32 master seed, or an extended key do not represent the same wallet." The `cw1`/`cx1` extensions are specified normatively in `docs/codex32-extensions.md`.

### Accepted HRPs: `ms`, `cw` and `cx`, with fixed lengths
`shared/codex32.py:10-12`:
```python
MS_HRP = "ms"
CW_HRP = "cw"                 # COLDCARD extension: English BIP-39 entropy
CX_HRP = "cx"                 # COLDCARD extension: chaincode + private key
```
`shared/codex32.py:185-203`, `Share.parse`:
```python
assert encoded[:3] in (MS_HRP + SEPARATOR, CX_HRP + SEPARATOR, CW_HRP + SEPARATOR), "unsupported HRP"
...
if hrp == MS_HRP:
    assert len(encoded) in (48, 74, 127), "ms codex32 length"
elif hrp == CW_HRP:
    assert len(encoded) in (48, 61, 74), "cw codex32 length"
else:
    assert len(encoded) == 127, "cx codex32 length"
```
Import also requires the secret share: `actions.py:1525`, `assert share.is_secret_share(), "Need secret share S. Use Shamir Recover"`. The identifier is not checked against any value, and the threshold may be `0` or `2`..`9` (`codex32.py:197-198`). Mixed case is rejected and spaces are stripped (`actions.py:1519`, `codex32.py:136-138`).

### CRITICAL CONSEQUENCE: Coldcard cannot import an mnemonic-secret ms1 plate (verified by execution)
I ran Coldcard's own `shared/codex32.py` under CPython:
```
ms-codec-style 12w zero entropy: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f 50
24w: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqcwugpdxtfme2w 75
CC rejects 50 ms codex32 length
CC rejects 75 ms codex32 length
CC rejects 51 ms codex32 length      (a 0x02 mnem-form string from ms-codec error.rs:359)
```
The 50-character string is byte-identical to the canonical ms-codec vector (`msrepo/design/IMPLEMENTATION_PLAN_ms_cli_v0_1.md:910`, `design/FOLLOWUPS.md:854`), so the encoding was reproduced correctly.

ms1-from-ms-codec lengths are {50, 56, 62, 69, 75} for entr and {51, 58, 64, 70, 77} for mnem. Coldcard's ms set is {48, 74, 127}, and the two sets do not overlap. Coldcard therefore rejects every ms-codec plate with "Unable to parse Codex32 share. ms codex32 length". Even if the length check were bypassed, Coldcard would treat the bytes `00‖entropy` as a BIP-32 master secret rather than BIP-39 entropy, giving a different wallet. **Do not tell users that "Coldcard Import Codex32" restores an ms1 (mnemonic-secret) plate.** The correct Coldcard route is to hand-decode to words and use Import Existing > 12/24 Words (see section 2). Coldcard's `cw1` and mnemonic-secret's `ms1 entr` are different encodings, so neither can be read as the other.

### Direct BIP-39 word import
`shared/flow.py:449-460`, `ImportWallet`:
```python
ImportWallet = [
    MenuItem("12 Words", menu=start_seed_import, arg=12),
    MenuItem("18 Words", menu=start_seed_import, arg=18),
    MenuItem("24 Words", menu=start_seed_import, arg=24),
    MenuItem('Scan QR Code', predicate=version.has_qr, ...),
    MenuItem("Restore Backup", ...), MenuItem("Clone Coldcard", ...),
    MenuItem("Import XPRV", ...), MenuItem("Tapsigner Backup", ...), MenuItem("Seed XOR", ...),
]
```
The path is **Import Existing > 12 Words / 18 Words / 24 Words**, reached from the blank-wallet top menu (`flow.py:478`). Temporary seeds use the **"Import Words"** item (`seed.py:1598`). Coldcard also decodes Standard SeedQR (`shared/decoders.py:23-27`, `parts = [data[pos:pos + 4] ...]; words = [bip39.wordlist_en[int(n)] ...]`) and exports it (`actions.py:714-741`).

---

## 2. mnemonic-secret ms1 payload layout (ms-codec)

### Header fields (single, unshared string)
`crates/ms-codec/src/consts.rs:11-36` sets HRP `"ms"`, separator `'1'`, `THRESHOLD_V01 = b'0'`, `SHARE_INDEX_V01 = b's'`, `CHECKSUM_LEN_SHORT = 13` and `TAG_ENTR = *b"entr"`. The 4-character BIP-93 **identifier field carries the type tag `entr`**. This also holds for the 0x02 mnem form: `payload.rs:23-27` `single_tag()` returns `Tag::ENTR` for both `Entr` and `Mnem`. `envelope.rs:291-299`:
```rust
// Delegate to rust-codex32. Always uses threshold=0, share=Fe::S.
Ok(Codex32String::from_seed(HRP, 0, tag.as_str(), Fe::S, &data[..])?)
```
SPEC `design/SPEC_ms_v0_1.md` §2.5 (lines 117-126) gives HRP `ms`, threshold `0`, id = type tag (`entr`), share-index `s`, "payload | `0x00` reserved-prefix byte ‖ entropy bytes (16/20/24/28/32 B)", checksum BCH(short) of 13 characters.

So every single starts with `ms10entrs`, i.e. `ms` + `1` + `0` + `entr` + `s`.

### Payload bytes
`envelope.rs:252-275`, `payload_wire_bytes`:
- `Payload::Entr(e)` gives `[0x00] ‖ e`, which is "[0x00 reserved-prefix] || entropy — BYTE-IDENTICAL to v0.1".
- `Payload::Mnem{language, entropy}` gives `[0x02] ‖ [language] ‖ entropy`. The language byte indexes `MNEM_LANGUAGE_NAMES` (`consts.rs:56-67`): 0 english, 1 japanese, 2 korean, 3 spanish, 4 chinese-simplified, 5 chinese-traditional, 6 french, 7 italian, 8 czech, 9 portuguese.
- `Payload::Preimage` gives `[0x03] ‖ 32 B` (hashlock; not a seed).

Decoder `envelope.rs:194-232` `dispatch_payload`: 0x00 → Entr, 0x02 → Mnem (`data[1]` = language, `data[2..]` = entropy), 0x03 → Preimage, anything else → `ReservedPrefixViolation`. Prefix 0x01 is unallocated (SPEC §5, line 224).

Valid entropy is 16/20/24/28/32 B (`consts.rs:29`). That makes the 12-word payload 17 B and the 24-word payload 33 B. **The Refugium claim "0x00 ‖ entropy, 17 B for 12 words, 33 B for 24" is CONFIRMED.** The 0x02 language form is 18 B / 34 B.

String lengths (`consts.rs:33,52`; SPEC table lines 102-108):

| words | entropy | entr data | payload symbols | total chars (entr) | total (mnem) |
|---|---|---|---|---|---|
| 12 | 16 | 17 | 28 | 50 | 51 |
| 24 | 32 | 33 | 53 | 75 | 77 |

The full sets are entr {50,56,62,69,75} and mnem {51,58,64,70,77}. Pad bits in the last symbol for entr are {4,2,0,3,1}, and decoders ignore them (SPEC line 112).

### K-of-N shares (v0.2)
Threshold `2`..`9` marks a share. Shares use a random id (not `entr`; the encoder blocklists `entr/seed/xprv/mnem/prvk`) and a non-`s` index. A share's first payload byte is meaningless, so it must be recombined first (SPEC §5 items 1-3, lines 216-220; `envelope.rs:136-153`). Hand decoding as described below applies only to a **single** (`ms10entrs...`).

### Hand-decode procedure (verified end to end)
1. Check the string. It must be all-lowercase or all-uppercase, with spaces removed. Verify the BIP-93 checksum (the BCH polymod over the expanded HRP and data must equal the codex32 constant `0x10ce0795c2fd1e62a`). This step is not practical by hand, but it is the only error detection available. If you skip it, the BIP-39 4-bit/8-bit checksum in step 6 is the only check left.
2. Split the string as `ms` | `1` | threshold `0` | id `entr` | index `s` | payload | 13-character checksum. In other words, drop the first 9 characters and the last 13.
3. Map each payload character to 5 bits using the alphabet `qpzry9x8gf2tvdw0s3jn54khce6mua7l`, where q=0 ... l=31. Concatenate the bits MSB-first.
4. Group the bits into bytes and discard the trailing <5 pad bits. For 12 words: 28 chars → 140 bits → 17 bytes + 4 pad bits. For 24 words: 53 → 265 → 33 + 1.
5. Byte 0 must be `0x00`, and the remaining bytes are the entropy. If byte 0 is `0x02`, then byte 1 is the language code and the remaining bytes are the entropy.
6. Apply BIP-39: append the first ENT/32 bits of SHA-256(entropy) as checksum bits, split into 11-bit groups, and use each group as a 0-based index into the wordlist. SHA-256 cannot reasonably be done by hand. Without it, the first 11 words (12-word) or 23 words (24-word) are fully determined, and the last word is known except for its checksum bits: 7 of its 11 bits for 12 words, 3 of 11 for 24 words. Wallet software then fixes or validates the last word.

Worked example (BIP-39 test vector entropy `7f`×16), produced with Coldcard's codex32 implementation:
```
ms10entrsqplh7lml0alh7lml0alh7lml0als5cclar2zmksh6   (50 chars)
hrp+sep ms1 | thr 0 | id entr | idx s | payload qplh7lml0alh7lml0alh7lml0als (28) | cksum 5cclar2zmksh6
bytes 00 7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f  pad 0000
→ legal winner thank year wave sausage worth useful legal winner thank yellow
```
This matches the official BIP-39 vector. The wordlist was checked as English, sha256 `2f5eed53...4dbda`.

---

## 3. SeedSigner Standard SeedQR

`docs/seed_qr/README.md`:
- Line 31: "...the index of "tomato" is actually `1824`. The GitHub wordlist and most other resources number the words ... starts counting from `1`. But for SeedQR you'll have to remember to subtract one..." This confirms the index is **0-based**.
- Line 51: "We take the indices of the mnemonic seed phrase and write them in order, one after the next as one long stream of digits. Each index must be exactly four digits, so shorter numbers must be zero-padded (`12` becomes `0012`)." This confirms **four digits per word, zero-padded**.
- Line 103: "Our SeedQR data will consist solely of numeric digits so that we can use the more efficient "Numeric" format." This confirms **numeric mode**.
- Lines 106-109: 12 words give 48 digits, which "won't fit in a 21x21 using the "L" (Low) error correction mode (max Numeric capacity is 41) but will easily fit in a 25x25".
- Lines 131-132: "12-word mnemonic (48 digits) = 25x25" and "24-word mnemonic (96 digits) = 29x29".
- CompactSeedQR (binary entropy, lines 200-202): 12 words → 16 bytes → 21x21, 24 words → 32 bytes → 25x25.
- Line 25: "SeedQR specifically assumes and recommends using the English BIP39 wordlist."
- Example (lines 56-61): `1924 0222 0235 1743 0631 1124 0378 1770 0641 1980 1290 1210` → `192402220235174306311124037817700641198012901210`.

Code: `src/seedsigner/models/encode_qr.py:96-100`:
```python
# Output as Numeric data format
for word in self.mnemonic:
    index = self.wordlist.index(word)
    self.data += str("%04d" % index)
```
The encoder takes a `wordlist_language_code` (default English). The spec, however, is English-only.

---

## Not verified / caveats
- I did not run ms-codec (Rust) itself. ms1 strings were generated with Coldcard's Python codex32. They match ms-codec's committed canonical vectors byte for byte for the zero-entropy 12- and 24-word cases, but the `7f`-entropy worked example was not cross-checked through `ms-cli decode`.
- I did not check Coldcard Q-specific UI labels beyond `flow.py`/`seed.py` (e.g. `has_qwerty` variants), or the published coldcard.com docs site.
- I did not check the QR error-correction level SeedSigner's encoder actually passes to the QR library. The README only says capacities assume "L".
