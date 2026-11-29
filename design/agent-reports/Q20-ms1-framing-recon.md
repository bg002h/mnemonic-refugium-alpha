Q20 verdict: DIFFERS (core framing CONFIRMED — `0x00 ‖ entropy`, 17/21/25/29/33 B, id `entr`, threshold `0`, share `s`; but ms-codec has NO "BIP-93 master seed" label or error to refuse by name, current ms1 also carries `0x02` Mnem (non-English BIP-39) and `0x03` hashlock preimages plus K-of-N shares, and the crate is v0.10.0, not "v0.1")

# Q20 recon — ms1 framing vs. SPEC_refugium_mr1 @ 764aba8

Recon date 2026-09-28. Sources: `mnemonic-refugium` spec at commit `764aba8`;
ms-codec source tree at `/home/claude/bg002h/mnemonic-secret` (HEAD `8fef227`).
Paths below are relative to `/home/claude/bg002h/mnemonic-secret/` unless
prefixed `SPEC_mr1:` (= `git show 764aba8:design/SPEC_refugium_mr1.md`).

## 1. What the Refugium spec claims

- SPEC_mr1:856-867 (§1a "ms1 is not BIP 93's `ms`"): a Refugium ms1 plate
  "(ms-codec v0.1) holds BIP-39 entropy behind a `0x00` prefix byte, so its
  payload is 17, 21, 25, 29 or 33 bytes"; `--seeds` refuses by name "this is a
  BIP 93 master seed, not a Refugium ms1 BIP-39 entropy plate"; a BIP-93 seed
  of those lengths starting `0x00` "cannot be told apart by the string".
  Explicitly sourced from md-codec's FOLLOWUPS, pending Q20.
- SPEC_mr1:2935-2937 (§5c): "A string that is a BIP 93 master seed rather than
  an ms1 entropy plate is refused by name (§1a)."
- SPEC_mr1:5883-5886 (§9 Q20) and SPEC_mr1:6155: confirm before `--seeds`
  names the refusal.
- The spec does not state the id field explicitly; the Q20 brief assumes `entr`.

## 2. What ms-codec actually does

### 2.1 Wire framing (single string) — CONFIRMED
- HRP `ms`: `crates/ms-codec/src/consts.rs:11`.
- Threshold char `'0'`: `consts.rs:20`; share index `'s'`: `consts.rs:23`.
  Encoder always calls `Codex32String::from_seed(HRP, 0, tag.as_str(), Fe::S, data)`:
  `crates/ms-codec/src/envelope.rs:293-298`.
- Entr prefix byte `0x00` (`RESERVED_PREFIX`): `consts.rs:17`; entropy lengths
  {16,20,24,28,32}: `consts.rs:29`; so the payload is 17/21/25/29/33 bytes
  (formula test `consts.rs` bijection test, ~line 94-104: `(entropy_bytes + 1) * 8`).
- String lengths for entr singles {50,56,62,69,75}: `consts.rs:33`.
- id field = type tag `entr` for singles: `consts.rs:36` (`TAG_ENTR`),
  `crates/ms-codec/src/tag.rs:16` (`Tag::ENTR`); SPEC table
  `design/SPEC_ms_v0_1.md:114-126` ("id | the type tag ... v0.1 emits `entr` only";
  payload "`0x00` reserved-prefix byte ‖ entropy bytes").
- Decode dispatch `0x00` → `Payload::Entr(rest)` then `validate()`:
  `envelope.rs:196-206`; `Payload::Entr(Vec<u8>)`: `crates/ms-codec/src/payload.rs:60`.

### 2.2 Other payload kinds that exist TODAY (spec omits them) — DIFFERS
| prefix | kind | id (single) | payload bytes | str len | source |
|---|---|---|---|---|---|
| `0x00` | `Payload::Entr` | `entr` | 17/21/25/29/33 | 50/56/62/69/75 | consts.rs:17,29,33; envelope.rs:196 |
| `0x01` | unallocated | — | — | — | design/SPEC_ms_v0_1.md:226 |
| `0x02` | `Payload::Mnem{language,entropy}` (BIP-39 entropy + wordlist-language byte 0..9) | `entr` (same tag!) | 18/22/26/30/34 | 51/58/64/70/77 | consts.rs:39,52,56; payload.rs:67; envelope.rs:207-216; payload.rs single_tag (`Entr|Mnem => Tag::ENTR`) |
| `0x03` | `Payload::Preimage` (32-B hashlock preimage) | `hash` | 33 | 75 | consts.rs:42,45,48; payload.rs:46; envelope.rs:217-226 |
| other | → `Error::ReservedPrefixViolation{got}` | | | | envelope.rs:228 |

- ms-cli emits **Mnem for any non-English `--phrase`** and Entr for English /
  `--hex`: `crates/ms-cli/src/cmd/encode.rs:107-109,180-192`. So a genuine
  Refugium-eligible BIP-39 ms1 plate can have payload `0x02 ‖ lang ‖ entropy`;
  mr must accept it (and honour the wire language for mnemonic/seed derivation —
  ms-cli treats the wire language byte as authoritative: `crates/ms-cli/src/cmd/derive.rs:490`).
  Note that the Payload API hands back entropy either way (`Payload::as_bytes`,
  payload.rs ~line 121-127), and BIP-39 seed derivation depends on the wordlist
  language's mnemonic string, so mr must render the mnemonic in `language`.
- A `0x03`/`hash` preimage decodes successfully via `decode` (decode.rs:96-99);
  mr must refuse `Payload::Preimage` itself.
- Reserved-but-not-emitted ids `seed`, `xprv`, `prvk` → `Error::ReservedTagNotEmittedInV01`:
  `consts.rs:71`, `decode.rs:71-75`, `error.rs:57`. (`mnem` was dropped from
  that set; `consts.rs:69-71` comment.) SPEC_ms_v0_1.md:152-163 table.
- Tag/kind cross-check (e.g. `hash` id over `0x00`): `Error::TagKindMismatch`,
  `decode.rs:88-95`, `error.rs:67`.
- Any other alphabet-valid id → `Error::UnknownTag`: `decode.rs:125-129`, `error.rs:51`.

### 2.3 Threshold / K-of-N shares
- Threshold `'0'` requires share index `'s'` else `ShareIndexNotSecret`
  (`envelope.rs:137-142`); threshold `'2'..'9'` → `Error::IsShareNotSingleString`
  (`envelope.rs:144-149`, `error.rs:133`); anything else → `ThresholdNotZero`
  (`envelope.rs:151`, `error.rs:36`).
- K-of-N shares use a **random per-set id** (never `entr`; blocklist
  `consts.rs:80-81`), recombined by `combine_shares(&[String]) -> Result<(Tag, Payload)>`
  (`crates/ms-codec/src/shares.rs:207`; `encode_shares` at shares.rs:101;
  SPEC_ms_v0_1.md:216-222). The recovered secret carries the same 0x00/0x02
  prefix. Spec is silent on whether `--seeds` accepts share sets.

### 2.4 BIP-93 master seed — no label exists
- ms-codec has **no variant, kind or message naming a "BIP-93 master seed"**.
  Error enum is `error.rs:19-150`; no such variant. `InspectKind` is
  {Entr, Mnem, Preimage, Unknown} (`crates/ms-codec/src/inspect.rs:13-22`).
- A 64-B master seed was deliberately excluded: SPEC_ms_v0_1.md:26 (overflows
  BIP-93's 127-char long code with the prefix byte), :159 (`seed` id rejected),
  :276, :396; lib.rs:31-37.
- What a genuine BIP-93 `ms1` master-seed string (e.g. Core Lightning's 32-B
  `hsm_secret`, 74 chars) actually hits in `decode()`:
  1. length gate first — any length outside {50,51,56,58,62,64,69,70,75,77}
     → `Error::UnexpectedStringLength` (`decode.rs:48-53`). A 32-B BIP-93 seed
     (9 + 52 + 13 = 74 chars) and a 16-B one (48 chars) and all long-code
     (>93) seeds stop here.
  2. codex32 parse/checksum → `Error::Codex32` (`decode.rs:56`, `error.rs:27`).
  3. threshold/share gate (2.3 above).
  4. prefix byte not 0x00/0x02/0x03 → `ReservedPrefixViolation` (envelope.rs:228).
  5. id `seed`/`xprv`/`prvk` → `ReservedTagNotEmittedInV01`; any other id
     (BIP-93 ids are user-chosen, e.g. `leet`, CLN's) → `UnknownTag`.
  So mr must **compose** the "this is a BIP 93 master seed ..." refusal
  itself — e.g. from `inspect()` (`inspect.rs:100`; lenient, still needs a
  valid BIP-93 parse, reports hrp/threshold/tag/prefix_byte/payload length)
  or by mapping the decode error class — rather than surface an ms-codec label.
- **Ambiguity window is narrower than §1a says.** A BIP-93 seed passes
  `decode` only if its id is literally `entr` (or `hash` with a 0x03/32-B
  shape) AND byte 0 is 0x00 (length 17/21/25/29/33) or 0x02 with a byte-1
  language 0..9 (length 18/22/26/30/34). "Starts with 0x00 and one of five
  lengths" alone is not sufficient; the id must also be `entr`.

## 3. Public decode API mr would call
- `pub fn decode(s: &str) -> Result<(Tag, Payload)>` — decode.rs:46;
  re-exported lib.rs:56.
- `pub fn decode_with_correction(s: &str) -> Result<(Tag, Payload, Vec<CorrectionDetail>)>`
  — decode.rs:266 (BCH t=4 repair; `Error::TooManyErrors{bound:8}` error.rs:108).
- `pub fn inspect(s: &str) -> Result<InspectReport>` — inspect.rs:100
  (lib.rs:59); `InspectReport` fields hrp/threshold/tag/share_index/
  prefix_byte/payload_bytes (Zeroizing)/checksum_valid/kind/language
  (inspect.rs:48-73), `#[non_exhaustive]`.
- `combine_shares(&[String]) -> Result<(Tag, Payload)>` — shares.rs:207.
- Types: `Tag` (tag.rs:12, consts `ENTR` :16, `HASH` :19), `Payload`
  `#[non_exhaustive]` {Preimage, Entr, Mnem} (payload.rs:44-73),
  `PayloadKind` (payload.rs:10). `Error` is `#[non_exhaustive]` (error.rs:18-19),
  so mr's match needs a `_` arm; error Display is sanitized no-echo (error.rs:1-17).
- Caller-wrap contract: `Payload::Entr` bytes are bare `Vec<u8>`; callers must
  wrap in `Zeroizing` (payload.rs doc, ~lines 31-42, 57-59).

## 4. Version, publication, dependencies
- Workspace version: `ms-codec` **0.10.0** (`crates/ms-codec/Cargo.toml:3`),
  released 2026-09-15 per root `CHANGELOG.md:151`. (The crate-local
  `crates/ms-codec/CHANGELOG.md:7` stops at 0.7.0 — stale.) 0.8.0 added the
  0x03/hash kind (CHANGELOG.md:306-311); 0.10.0 is source-breaking in the
  hashlock API only (CHANGELOG.md:170-182), not the decode path.
- No `publish = false` and no `[patch]` in `Cargo.toml` / `crates/*/Cargo.toml`
  (grep empty). crates.io API (queried 2026-09-28): `max_version` = **0.9.0**;
  0.10.0 is **not yet published**. 0.9.0 has the same decode surface
  (Entr/Mnem/Preimage).
- **No longer depends on rust-codex32**: codex32 0.1.0 is vendored inline as
  `ms_codec::codex32` since 0.7.0 (`crates/ms-codec/Cargo.toml:16-17`,
  workspace `Cargo.toml:12-15`, `crates/ms-codec/CHANGELOG.md:7-24`,
  lib.rs:43). The mnemonic-refugium/md CLAUDE.md "uses rust-codex32 directly"
  description is outdated.
- ms-codec runtime deps: getrandom 0.3, pbkdf2 0.12, sha2 0.10, ripemd 0.1,
  zeroize 1.8 (`crates/ms-codec/Cargo.toml:18-27`). **No `bitcoin` and no
  `bip39` runtime dependency**; `bip39 = "2"` is a dev-dependency only
  (Cargo.toml:31). So no version conflict with bitcoin 0.32 / bip39 2.2.2 is
  possible from ms-codec itself.
- ms-cli (not needed by mr) uses `bitcoin = "0.32"` and `bip39 = "2"`
  (`crates/ms-cli/Cargo.toml:32-33`); lockfile resolves bitcoin 0.32.100
  (`Cargo.lock:139-140`) and bip39 2.2.2 (`Cargo.lock:113-114`) — the same
  versions Refugium targets.
- MSRV 1.85 (workspace `Cargo.toml:10`).

## 5. Recommended spec edits (for the Q20 closure)
1. §1a: replace "(ms-codec v0.1)" with the current crate (0.10.x / crates.io 0.9.0)
   and state the id: singles carry id `entr`, threshold `0`, share `s`.
2. §1a/§5c: accept both `Payload::Entr` (0x00, 17-33 B) and `Payload::Mnem`
   (0x02 ‖ language ‖ entropy, 18-34 B; derive the mnemonic in the wire
   language); refuse `Payload::Preimage` ("a hashlock preimage plate, not a
   seed") and decide on K-of-N share sets (`IsShareNotSingleString` /
   `combine_shares`).
3. §5c refusal: ms-codec provides no master-seed label; mr composes the
   "BIP 93 master seed" message from a valid BIP-93 parse (`inspect`, or a
   codex32 checksum-valid string with HRP `ms`) that `decode` rejects with
   `UnexpectedStringLength` / `UnknownTag` / `ReservedTagNotEmittedInV01` /
   `ReservedPrefixViolation`.
4. §1a ambiguity sentence: the undetectable case additionally requires id `entr`
   (or 0x02 + valid language byte at the Mnem lengths).
