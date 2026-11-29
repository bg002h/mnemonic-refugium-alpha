# M10a external-fact checks

Phase M10a (branch `m10a-seats`), 2026-09-28. CLAUDE.md and plan §6 ask that
external protocol facts be checked against their authoritative source text,
not against the spec draft. This file records what was fetched, what each
source was used for, and what the checks found. The sources were fetched
into the implementer's scratch directory. They are not committed. The
SHA-256 of each file is given so that a re-fetch can be compared.

## Sources fetched

| Source | Where from | SHA-256 |
|---|---|---|
| `bip-0039.mediawiki` | bitcoin/bips master | `afcbcbed36fe9eb734bd607398a8c124683ded2a75c3830e1b16c47b043a9134` |
| `bip-0039/bip-0039-wordlists.md` | bitcoin/bips master | `363a51bc4748d95541bb156e0439de7b51f28b260433c09874e5891dd3b0f883` |
| `english.txt` | bitcoin/bips master `bip-0039/` | `2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda` |
| `japanese.txt` | same | `2eed0aef492291e061633d7ad8117f1a2b03eb80a29d0e4e3117ac2528d05ffd` |
| `korean.txt` | same | `9e95f86c167de88f450f0aaf89e87f6624a57f973c67b516e338e8e8b8897f60` |
| `spanish.txt` | same | `46846a5a0139d1e3cb77293e521c2865f7bcdb82c44e8d0a06a2cd0ecba48c0b` |
| `chinese_simplified.txt` | same | `5c5942792bd8340cb8b27cd592f1015edf56a8c5b26276ee18a482428e7c5726` |
| `chinese_traditional.txt` | same | `417b26b3d8500a4ae3d59717d7011952db6fc2fb84b807f3f94ac734e89c1b5f` |
| `french.txt` | same | `ebc3959ab7801a1df6bac4fa7d970652f1df76b683cd2f4003c941c63d517e59` |
| `italian.txt` | same | `d392c49fdb700a24cd1fceb237c1f65dcc128f6b34a8aacb58b59384b5c648c2` |
| `czech.txt` | same | `7e80e161c3e93d9554c2efb78d4e3cebf8fc727e9c52e03b83b94406bdcc95fc` |
| `portuguese.txt` | same | `2685e9c194c82ae67e10ba59d9ea5345a23dc093e92276fc5361f6667d79cd3f` |
| `vectors.json` | trezor/python-mnemonic master | `fa3b937b7cff9c9b8ecd3aa011faeb8d6dd67993174b72326e83f4de8fdb30f8` |
| `test_JP_BIP39.json` | bip32JP/bip32JP.github.io master (linked from BIP-39) | `780d6a5f21827e5b455fdad35703e2c60ed9dfd47c625daaf50c01600dc4c9e2` |
| `bip-0085.mediawiki` | bitcoin/bips master | `dcbeb97709eba4751f4af7dc582c35dff37dc831abb5adc5e2e975d708d1cf7e` |
| `bip-0093.mediawiki` | bitcoin/bips master | `c847c6e513b64ee6ab10975690757d64a875f77c0e75866a86b733f3985784ec` |
| `mk-cli-0.12.1.crate` | crates.io | `92fe31b37e3095ef4decc7c6015b792b2fc04bb0aa9a0db7e8a907aef6c0c794` |

## What was checked

### BIP-39

- **Letters.** A letter is the top 4 bits of the entropy. Word 1's index
  is also the first 11 bits of the entropy. So letter L is exactly word 1's
  index range 128·L … 128·L + 127 in every list. The English block table
  (`seeds::block_table`, from `abandon` … `avocado` to `useless` … `zoo`)
  was checked against `english.txt`.
- **Seed derivation.** The seed is PBKDF2-HMAC-SHA512 over the NFKD
  sentence, with salt "mnemonic" + NFKD passphrase and 2,048 rounds. The
  Japanese sentence is joined with U+3000 as published, and NFKD folds
  that to a space. This was checked against Trezor's `vectors.json` for
  `japanese[23]`, `spanish[23]`, `english[23]`, `english[0]` and
  `chinese_simplified[0]` = `chinese_traditional[0]`, all with passphrase
  TREZOR. The seeds and master xprvs match. The independent oracle in
  `tests/m10a_common` (the `pbkdf2`, `hmac` and `sha2` crates, not bip39)
  reproduces the same values.
- **Accent-less and 4-letter matching.** `bip-0039-wordlists.md` notes
  that the Spanish and French lists identify a word by its accent-stripped
  form and by its first 4 letters. For all six Latin lists it was checked
  that the stripped words and their 4-letter prefixes are unique within
  each list. The spec's r34 M-6 vector (`ES_TYPED`) derives the same seed
  as `spanish[23]`.
- **Shared words.** The simplified and traditional Chinese lists share
  1,275 words at identical indices. English and French share 100 words
  at different indices. Both counts were computed from the fetched lists.

### BIP-85

- **The BIP39 application.** It uses the path
  `m/83696968'/39'/{language}'/{words}'/{index}'`, HMAC-SHA512 keyed
  `bip-entropy-from-k` over the derived private key, and the entropy
  truncated to 16 or 32 bytes for 12 or 24 words. `mr` uses language 0
  (English) only.
- **Test vectors.** The published BIP39-application vectors derive from
  BIP-85's test xprv, and `bip85.rs` reproduces them.
- **Child letters of the synthetic seeds.** An independent Python
  implementation computed these from the BIP-39 PBKDF2, the BIP-32
  hardened CKDpriv (only private-key addition mod n, no curve arithmetic)
  and the BIP-85 HMAC, using only `hashlib` and `hmac`. It reproduces
  BIP-85's vectors. It gives:
  - `A13`: child 24/0 has letter K;
  - `A139`: 24/0 has B and 24/1 has K;
  - `A214`: 24/0 has A, the parent's own letter, and 24/1 has K. The
    oracle was re-run at stage D and gives `[0, 10]`, which matches
    `m10a_hot_vec_parent_own_letter`: index 1, seat map `K,H`, entry
    `A/24/1:86:0`;
  - `A32`: 24/0 has H;
  - `A2`: 24/1 has H.

### BIP-93 (codex32)

- The fetched text was checked for vectors 1, 3 and 4 (`ms10test…`,
  `ms13cash…` and `ms10leet…`).
- A share (threshold not 0) is refused by name. So is a master seed that
  is not a BIP-39 entropy plate.
- An ms1 seed plate's id is always `entr` (ms-codec). The letter comes
  from the entropy, never from the id.

### mk-cli 0.12.1: the policy-id stub

`src/cmd/mod.rs`, `derive_stub_from_md1`, in the published crate:

```rust
let descriptor = md_codec::decode_md1_string(md1_str)?;
let id_bytes = if descriptor.is_wallet_policy() {
    *md_codec::compute_wallet_policy_id(&descriptor)?.as_bytes()
} else {
    *md_codec::compute_wallet_descriptor_template_id(&descriptor)?.as_bytes()
};
stub.copy_from_slice(&id_bytes[..4]);
```

`fmt_stub` prints the stub as 8 lower-case hex digits (`hex::encode`).
`plates::card_stub` and `plates::stub_hex` implement the same form-aware
rule on the card's (0, 0) md1: the `WalletPolicyId` when the md1 is keyed,
else the `WalletDescriptorTemplateId`. The mk1 plates in the seating
fixtures are minted through mk-codec 0.5 with that stub.

## English/French one-sentence phrases (whole-diff fold, AB M-2)

Checked with an independent Python oracle over the vendored rust-bip39
word lists (`vendor/bip39/src/language/english.rs` SHA-256
`3f4d2e39…d29693`, `french.rs` `b51846bb…dcc36d`), recomputing the
BIP-39 entropy and 4-bit checksum of 12 words in each list:

- The two lists share exactly **100** words (exact spelling).
- `phrase minute stable question rival cycle dragon mobile palace nature
  voyage simple` has a valid checksum in both lists. Word 1 `phrase` is
  English index 1310 (block K, 1310 >> 7 = 10) and French index 1476
  (block L, 11). Entropies: English `a3d1ab4f57cbaa6d9084739f326fd864`,
  French `b8939b88e2cd0e7b52b4ebb0745bfbee`. One sentence, two letters:
  the fold's refusal vector (`m10a_refuse_words_letter_ambiguous`,
  `m10a_refuse_seeds_merge_letters`).
- `correct valve ozone animal essence source relief wagon impact panda
  dragon amateur` has a valid checksum in both lists. Word 1 `correct`
  is English index 388 and French 451, both block D (3). Entropies:
  English `309e227a0484d5a02d57b271d3ed0803`, French
  `387ecac086e5abc272d7f97f36212b05`. One sentence, one letter: still
  accepted.

## Not checked here

- **Signer behaviour** (Ledger's and BitBox02's registration comparisons,
  Jade's and SeedSigner's English-only words). These are the spec's
  source-checked facts. M10a only keeps what they need, the full seated
  xpubs (`Seating::render_seats`), and M11/M15 test them on the devices.
- **Bitcoin Core RPCs.** None are used in M10a.
