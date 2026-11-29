# FACTCHECK mr1 Q43: BIP-85 BIP-39 children, signer menus, BIP 86

Date: 2026-10-05. Read-only fact check. Sources were fetched live from
raw.githubusercontent.com or shallow-cloned from github.com at the
commits listed below. Line numbers refer to those commits. Items not
confirmed against source text are marked UNVERIFIED.

Source commits:

- bitcoin/bips                   927b6de (BIP 32, 39, 44, 85, 86)
- Coldcard/firmware              3e32e32
- Blockstream/Jade               9432657
- SeedSigner/seedsigner          b2199c6
- selfcustody/krux               2b20e33
- cryptoadvance/specter-diy      b9c85b9
- diybitcoinhardware/embit       master (raw fetch, 2026-10-05)
- Foundation-Devices/passport2   000d4d73
- BitBoxSwiss/bitbox02-firmware  e5755430
- KeystoneHQ/keystone3-firmware  0c0ae46
- trezor/trezor-firmware         4fb3fda
- LedgerHQ/app-bitcoin-new       dab93a1
- LedgerHQ/app-seed-tool         0a527ad

## 1. BIP-85, application 39' (BIP-39)

Source: bip-0085.mediawiki.

- Path. `m/83696968'/39'/{language}'/{words}'/{index}'` (L117).
  Example `m/83696968'/39'/0'/12'/0'`, next `.../12'/1'` (L119).
  Every level is hardened. CONFIRMED.
- Entropy. A fully hardened derivation gives private key k; then
  `HMAC-SHA512(key="bip-entropy-from-k", msg=k)` gives 512 bits
  (L56, L60). For app 39', trailing (least significant) bytes are
  truncated (L115). Words table (L159-185):
    12 words = 128 bits (16 bytes), code 12'
    15 words = 160 bits, code 15'
    18 words = 192 bits (24 bytes), code 18'
    21 words = 224 bits, code 21'
    24 words = 256 bits (32 bytes), code 24'
  Note: the L115 prose names only 12 and 24; the table is normative
  for 18. Test vectors exist for 12, 18 and 24 English (L187-225).
- Language codes (L121-157): English 0', Japanese 1', Korean 2',
  Spanish 3', Chinese Simplified 4', Chinese Traditional 5',
  French 6', Italian 7', Czech 8', Portuguese 9'. English = 0'.
- Index range. BIP-85 does NOT state an explicit numeric range for
  {index}; it says only that the index is a path element (L108) and
  that the path is fully hardened (L56). A hardened BIP-32 element
  i' encodes i in 0 .. 2^31-1 (bip-0032 L66). So the allowed range
  is 0 .. 2147483647, by inheritance from BIP 32. CONFIRMED (derived).
- Public proof of descent: NOT POSSIBLE from public data. Reasons,
  all from source text:
  (a) Hardened CKDpriv needs the parent private key k_par:
      `I = HMAC-SHA512(c_par, 0x00 || ser256(k_par) || ser32(i))`
      (bip-0032 L76). CKDpub returns failure for hardened i
      (bip-0032 L87-89). The path is all hardened (bip-0085 L56).
  (b) The child entropy is HMAC-SHA512 keyed by a constant over the
      derived private key k (bip-0085 L56); without k it cannot be
      recomputed, and HMAC output reveals nothing linkable to the
      parent xpub.
  (c) The child mnemonic is then stretched by PBKDF2 into an
      unrelated BIP-32 seed (bip-0039 L94-96) and a fresh master
      `HMAC-SHA512("Bitcoin seed", S)` (bip-0032 L148-149). The
      child's xpub therefore has no algebraic relation to any parent
      public key.
  Consequence for Refugium: the online app can only record the
  claim (parent letter, length, index, child letter, xpub); the
  check must be done where the parent seed is present (the offline
  closing sitting), by re-deriving the child and comparing.

## 2. Signer BIP-85 menus

Language: every implementation below that has BIP-85 hard-codes
English (0'). Coldcard drv_entro.py L64 `"39h/0h/%dh/%dh"`; Jade
mnemonic.c L1714 "only the English wordlist is supported"; SeedSigner
seed.py L162-164 (TODO for other languages; embit default English);
Passport bip85_seed_task.py L20 `"m/83696968'/39'/0'/..."`; BitBox02
keystore.rs L819 `0 + HARDENED`; Krux and Specter call embit
`derive_mnemonic` with the default `LANGUAGES.ENGLISH` (embit
bip85.py L29). embit also rejects any path element >= 2^31 (L20).

### Coldcard (Mk4 / Q; EDGE shares the same shared/ tree, UNVERIFIED)
- Menu: "Derive Seed B85" (Mk4) or "Derive Seeds (BIP-85)" (Q),
  flow.py L428-429 -> drv_entro.py `drv_entro_start`.
- Word counts: 12, 18, 24 (drv_entro.py L51-52; stash.py L18
  `SEED_LEN_OPTS = [12, 18, 24]`). Also WIF, XPRV, hex, passwords.
- Index entry: numeric entry `ux_enter_bip32_index("Index Number?")`
  (drv_entro.py L125-126). Range 0..9999 by default; 0..2^31-1 only
  if setting "B85 Idx Values" = "Unlimited" (ux.py L352-358;
  flow.py L376-379, which warns that a forgotten index becomes "a
  difficult search problem").
- Output: shows child words, path used with index (L162-163, L202),
  and the child's master XFP as the story title (L215-219). Export
  via QR, SD/virtual disk (signed file), NFC, USB keystrokes.
- Load as temporary seed: YES. Key "0" "to switch to derived
  secret" (L210) calls `seed.set_ephemeral_seed(...)` with origin
  "BIP85 Derived from [xfp], index=N" (L255-266). The normal xpub
  export menus then apply to the child. CONFIRMED.

### Blockstream Jade
- Menu: "BIP85" in a settings submenu beside "Export Xpub"
  (ui/dashboard.c L347-349;
  process/dashboard.c L2369-2370 -> `handle_bip85_mnemonic`).
- Word counts on device: 12 or 24 only (ui/mnemonic.c L118-119;
  process/mnemonic.c L1748-1760). No 18.
- Index entry: PIN-style digit-entry screen "Index #:", then a
  confirm screen "BIP85 index selected: N" (mnemonic.c L1765-1789).
  Range 0..999999 (`BIP85_INDEX_MAX 1000000`, L31, asserted L1781).
- Output: shows the child words and runs a confirm quiz
  (`display_confirm_mnemonic`, L1804). No option to load the child
  as the active wallet and no child xpub/fingerprint shown in this
  flow. CONFIRMED (from the flow code; no load call present).
- Separately, an RPC/QR method `get_bip85_bip39_entropy` returns the
  child entropy ENCRYPTED to a companion app's pubkey (12/24 words,
  index up to 2^31-1; process/get_bip85_entropy.c L162-177).

### SeedSigner
- Off by default: advanced setting "BIP-85 child seeds", default
  DISABLED (settings_definition.py L662-667). When enabled, Seed
  options shows "BIP-85 child seed" (seed_views.py L534, L584-585).
- Word counts: 12 or 24 (seed_views.py L1112-1137).
- Index entry: digits keyboard "BIP-85 Index" (seed_screens.py
  L541-553); accepted 0 <= i < 2^31, else "Invalid Child Index"
  (seed_views.py L1162-1173, L1181-1196).
- Output: shows words titled "Child #N" (L1057-1060), optional
  backup test. No direct load: afterwards the flow returns to the
  PARENT seed's options (L1235-1239, L1402-1405). To export the
  child's xpub the user must re-enter the child words as a new seed.

### Krux
- Menu: Home "BIP85" -> "BIP39 Mnemonic" (home.py L155-163, L193;
  bip85.py L179-188).
- Word counts: 12 or 24 (`choose_len_mnemonic`,
  pages/__init__.py L625-636).
- Index entry: keypad digits; range 0..2^31-1, out-of-range flashes
  an error (pages/utils.py L134-159).
- Output: words plus the child fingerprint (bip85.py L66-74), then
  "Load?" makes the child the active wallet (L76-81), after which
  normal xpub export applies. CONFIRMED.

### Specter DIY
- App "bip85" (src/apps/__init__.py L10; src/apps/bip85.py).
- Word counts: 12, 18, 24 (bip85.py L67-71, L106).
- Index entry: NumericScreen "Enter derivation index", blank means
  0 (L93-100). No cap in the app; embit raises for >= 2^31.
- Output: words with "index: N", QR, SD file named with parent
  fingerprint, words and index (L110-135), and "Use now (load to
  device)" which sends `set_mnemonic <child>` (L30-31, L137-141).
  Xpub export then applies to the child. CONFIRMED.

### Passport (Foundation, passport2)
- Derived keys: "12 Word Seed" (tn 1), "24 Word Seed" (tn 0)
  (derived_key.py L13-25; tasks/bip85_seed_task.py L7-26). No 18.
- Index entry: numeric text input "Key Number", max 10 digits,
  pre-filled with the next unused index (new_derived_key_flow.py
  L67-86). No explicit 2^31 check found in that flow (behaviour for
  larger values UNVERIFIED). At most 20 stored keys per wallet
  (constants.py L72).
- Output: view words / export QR (export_derived_key_flow.py L45-
  96). Load as temporary seed: YES, `use_child_seed`
  (temporary_seed_flow.py L57-94); xpub export then applies.

### BitBox02
- Triggered from the host (BitBoxApp) API, not a device menu
  (hww/api/bip85.rs L16-33). UNVERIFIED which app screen exposes it.
- Word counts on device: 12 or 24 (L55-63); keystore supports 18
  internally (keystore.rs L809-814) but the UI never offers it.
- Index entry: quick menu 0,1,2,3,4 or "More" -> number keyboard;
  must be < 2^31 (bip85.rs L67-97). Device shows the full keypath
  `m/83696968'/39'/0'/{n}'/{i}'` for confirmation (L101-108).
- Output: shows and quizzes the words (L111-115). No load, no child
  xpub. CONFIRMED.

### Keystone (keystone3-firmware)
- No match for bip85 / bip-85 / 83696968 anywhere in the tree at
  0c0ae46 (submodules external/ctaes and the release submodule not
  fetched). Treat as NO BIP-85 menu. Partly UNVERIFIED (submodules,
  and older Keystone/Cobo firmware not checked).

### Trezor (trezor-firmware)
- No match for bip85 / 83696968 in the monorepo at 4fb3fda. NO.

### Ledger
- Bitcoin app (app-bitcoin-new dab93a1): no BIP-85. NO.
- Seed Tool app (LedgerHQ/app-seed-tool 0a527ad) lists "BIP85
  Generate" but the button shows "Under Construction / Coming soon"
  (src/nbgl/ui.c L102-104; README.md L111). No derivation code.
  NO.

### Summary table

  Device     words      index at entry        load child/xpub
  Coldcard   12/18/24   0..9999 (2^31-1 opt)  yes (ephemeral)
  Jade       12/24      0..999999             no (words only)
  SeedSigner 12/24      0..2^31-1             no (re-enter)
  Krux       12/24      0..2^31-1             yes ("Load?")
  Specter    12/18/24   0..2^31-1 (embit)     yes ("Use now")
  Passport   12/24      <=10 digits, see note yes (temp seed)
  BitBox02   12/24      0..2^31-1             no
  Keystone   none       -                     -
  Trezor     none       -                     -
  Ledger     none       (Seed Tool stub)      -

### Mistype risk (supports "try several indexes")
On every device the index is free numeric entry, and the word count
is a menu choice; nothing binds either to the child that was
written down. Only Jade and BitBox02 show an explicit index confirm
screen; Coldcard and Specter show the path or index with the words;
Passport pre-fills the next free index, so a child may sit at an
index the user never typed. Coldcard itself warns that a lost index
is "a difficult search problem" (flow.py L377-379). An 18-word child
can only come from Coldcard or Specter among these signers. So a
child read from a signer's BIP-85 menu may plausibly be at a nearby
or default index (0, the recorded index +/- small, Passport's next
index) or at a different length than recorded; trying a small set
of indexes and lengths at the closing sitting is justified.

## 3. BIP 86 account path; child fingerprint

- BIP 86 path: `m / purpose' / coin_type' / account' / change /
  address_index` with purpose 86' (bip-0086 L42-45); levels as in
  BIP 44/49/84. Account node: `m/86'/0'/0'` for Bitcoin mainnet,
  account 0 (bip-0086 L90). Coin type 0 = Bitcoin, 1 = testnet (all
  coins) per SLIP-0044 L33-34, referenced by bip-0044 L48-57.
- Fingerprint: the BIP-32 key identifier is Hash160 of the public
  key; its first 32 bits are the fingerprint (bip-0032 L124-126).
  A BIP-85 child mnemonic yields a new BIP-39 seed (bip-0039
  L94-96) and a new master key (bip-0032 L148-149), so the child's
  master fingerprint differs from the parent's (equal only by a
  ~2^-32 chance collision; BIP 32 L140 says software must tolerate
  fingerprint collisions). Signers display it: Coldcard title
  (drv_entro.py L218), Krux (bip85.py L66-74).
- BIP-85 vs BIP-32: an xpub of the parent at any path (e.g.
  m/86'/0'/0') is NOT the child's xpub; the child's m/86'/0'/0'
  xpub carries the child's own master fingerprint in its key
  origin. BIP-85's separate XPRV application (app 32') yields an
  xprv with depth and parent fingerprint forced to zero
  (bip-0085 L253), which is a different object from a BIP-39 child.
