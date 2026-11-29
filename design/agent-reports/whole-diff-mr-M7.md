Verdict: GREEN. 0 Critical, 0 Important, 1 Minor, 3 Nit.

# Whole-diff review: mr M7 (identity: set id, card digest, kind-0 self-reference)

- **Scope:** `git diff 2464e88..m7-identity` in `/home/claude/wt/mr-m7`. That is three commits: `44c247b` (RED), `e6b7282` (GREEN) and `44b9bef` (docs). 32 files, +3968/-19.
- **Inputs:**
  - the plan, §0 D6, §3 M7 and M8, §4, §5 (Q1) and §6;
  - TRACE (11 `| M7 |` rows), FOLLOWUPS, and errata E20, E21 and E24;
  - the spec at `a3897e5`: §3 "Header fields, in order" (L1341-L1380), "Bundle list" (L1476-L1555), the `total_bits` cap (L1625-L1640), network independence (L1700), "Bit packing", "Identity" and "Card digest" (L1887-L1975), and Q1 (L6369).
  - md-codec at the vendored rev, `identity.rs`, to see how md1 computes its own ids.
- **Method:**
  - I read the whole source diff (`identity.rs`, the `header.rs` set-id form, `card.rs`, `layout.rs`, `error.rs`, `corpus.rs`, `corpus_m6.rs`), all of `tests/m7_common/mod.rs`, `tests/m7_props.rs` and most of `tests/m7_identity.rs`, and I skimmed `corpus_m7.rs`.
  - I wrote an independent Python oracle (`hashlib`, with its own bech32 symbol table, header walk, LP4-ext varint reader and MSB-first packer) from the spec text and the provisional widths. It does not use any Rust code. I ran it over every M7 vector.
  - I ran 3 mutation probes of my own in a scratch copy made with `tar`, with its own target directory.

## Gates (each run once in the worktree; output captured to a file and grepped)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. 300 passed, 0 failed, 2 ignored. The ignored tests are M11's `flag_coverage` placeholders, from before M7. All 15 `m7_` tests pass |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | OK: md-codec has 433 files grounded, miniscript has 98 |
| M7 TRACE rows by exact name | 11 of 11. Every row name in TRACE's M7 column shows `test <name> ... ok` in the log. The 4 extra tests are `m7_id_corpus_committed`, `m7_id_oracle_sweep` and the two `m7_props_*` tests, which matches the TRACE note |
| Earlier vectors | `git diff --stat` over `tests/vectors` shows only new `m7_id_vec_*` files and `manifest.json`. The manifest diff has no `-` lines and adds 12 entries, so every M1-M6 vector is byte-identical. The drift gate (`m6_pay_corpus_committed` and the earlier corpus tests) passes |
| CRLF | The one file read in the M7 tests (`m7_identity.rs:819`) applies `.replace("\r\n", "\n")`. `.gitattributes` also pins `tests/vectors/**` to `eol=lf` |
| Cleanup | I deleted `target/`, the scratch copy, my logs and the spec extract. `git status` shows the worktree clean |

## 1. The preimages against the spec text, byte for byte

- **Card digest.** The spec (L1924) gives `SHA-256("mr1/card" ‖ u32be(Lh) ‖ u32be(total_bits) ‖ H ‖ P ‖ pad)`, first 8 bytes. `identity::digest_preimage` builds exactly that:
  - the tag is written as 8 whole bytes;
  - both lengths are 32-bit big-endian;
  - H and P are appended bit-contiguously, and `BitWriter` zero-fills the last byte, which is the pad.
- **u16be vs u32be.** The difference is the spec's own. The digest says `u32be` twice (L1924). The set id says `u16be(total_bits)` (L1899), and L1636 confirms it ("so `total_bits` always fits the `u16be` of the set id"). `check_p` enforces the 20,480-bit cap before the write, so the 16-bit field cannot truncate.
- **What the set id excludes.** The spec (L1894-L1898) clears the horizon, own-wallet, bundle-list and seat-letter flags, and omits the horizon (with its floor flag), the own-wallet field, m, the seat map and the bundle list. The code matches:
  - `SET_ID_CLEARED_FLAGS` is `[HORIZON, OWN_WALLET, BUNDLE, SEAT_LETTER]`, which is flags 4, 7, 8 and 11 in the spec's order;
  - `encode_form(.., Form::SetId)` omits the horizon's 5 bits and the floor bit together;
  - it omits the own-wallet marks and consent bits;
  - the `SeatMap::Written` arm (m and the letters) is written only in the card's form;
  - the bundle list is written only in the card's form;
  - the path-convention flag and the rounds field stay in (L1902);
  - the reserved successor flag (always 0) stays in, and the spec does not list it for exclusion.
- **E24's readings.**
  - *No pad and no length prefix on H′.* The spec states a pad and prefix only for the digest's H, so E24 is a reasonable pinned reading. The preimage is injective under the set-id grammar, where flags 4, 7, 8 and 11 are always 0 and their fields are never present: every remaining field's presence and width follows from bits before it, and the row widths from U and S, which stay in. (See Nit-3 on how E24 phrases this.)
  - *The tag as whole bytes.* This mirrors the frozen digest's construction. `"mr1/set"` (7 bytes) and `"mr1/card"` (8 bytes) differ at byte 4 (`s` vs `c`), so the two hash domains cannot overlap.
  - *"Tagged SHA-256".* The spec never cites BIP 340 for the set id (grep: no "340" and no "tagged hash" in the spec). It says only "hash construction *open*" (L1901, Q1 L6369). The implementation is a plain prefix, `SHA-256("mr1/set" ‖ preimage)[..8]`, and it is **not** BIP-340's `SHA256(SHA256(tag)‖SHA256(tag)‖m)`. That is consistent with the frozen card digest, which is itself a plain prefix. md1's `WalletPolicyId` (`vendor/md-codec/src/identity.rs:286`) is plain SHA-256 with no tag at all. The construction is legitimate as a Q1-provisional choice, but the *name* invites a BIP-340 reading (Nit-2). My Python computes both: for example the round-0 card gives `f9853c5f4cfaad94` with the prefix and `3c98049a04efb96c` with the BIP-340 form, so a porter who guesses wrong fails every vector, loudly.
- **Width.** 8 bytes, the spec's minimum of 64 bits (L1911). A compile-time assertion checks it is at least 32 bits for `prefix32`, and `m7_id_setid_hash` asserts at least 64.

## 2. Oracle independence and my own computation

- **My Python oracle** reproduces `lh`, `digest_preimage`, `digest`, `set_id_preimage` and `set_id` exactly on all 9 decodable M7 vectors. The mainnet and signet identities are equal on each, and 0 differ. That covers `chunked_form` (7 pad bits after P), `three_seat_round2` (the rounds field `[(1,2)]`, Lh = 43), `flag_clear` (no path convention), `digest_lh_mod5` (Lh = 51), `digest_pad_empty` (46 + 58 = 104), `setid_excludes_fields` (Lh = 134: horizon, own-wallet, written map and bundle together, with the same set id as `lh_mod5`), `three_seat_round0`, `mutual_a` and `mutual_b`.
- **The refusal vectors, from their bits.** I parsed each card's bundle entry and brute-forced `total_bits` over the 0-4 pad candidates:
  - `bundle_self_ref_refused`: entry 1 = `f9853c5f`, equal to my set id of the card at `total_bits` = 58;
  - `bundle_self_ref_order_u`: `055c0b88`, equal to my set id at 58, including U = 2;
  - `bundle_self_ref_order_payload`: `5eacf9da`, equal to my set id at 72, over the P that carries the unknown TLV.

  So all three really do self-reference.
- **`tests/m7_common`** is independent of `identity.rs` and of `Header::encode`. It works from the carried bits (not a re-encoding), with its own cursor, varint reader, packer, flag indices (`[4, 7, 8, 11]`, hard-coded from the spec's order) and `sha2`. It shares only three things:
  1. the Q1/Q11 *constants* (the version width, the U encoding, the preset-id width, the set-id tag and width) from `layout`;
  2. `CardRows::read_row`, used only to find where a rows-form table ends; the row bits themselves are copied from the carried string;
  3. `total_bits` from the decoder.

  None of these reproduces an identity rule. The shared tag and width are pinned independently by the committed vectors (the drift gate) and by my literal `b"mr1/set"`.

## 3. Invariants

- **Lh ≡ 1 (mod 5) and Lh + total_bits ≡ 0 (mod 8)** are *vector requirements* in the spec ("a header whose…", "a card whose…", L1944-L1946), not properties of the format, and the tests treat them that way. `m7_id_vec_digest_lh_mod5` and `…_pad_empty` assert the exact values. `m7_id_oracle_sweep` covers the M6 and M7 families on every network. It asserts that Lh + h_pad ≡ 0 (mod 5), which *is* a format property, and it requires the sweep to *reach* Lh mod 5 = 1 and at least 4 distinct digest pad lengths, including 0. `lh_mod5` also shows that a pad left in changes the digest.
- **Network independence** is a format property, and it is tested as one. The writer's bytes are equal across `ALL_NETWORKS`, and every network's decode has equal P, set id and digest, while P⁺, the policy id and the md1 strings differ. `m7_id_setid_preimage` asserts that the set id uses P and not P⁺.
- **Single vs chunked** is checked on M6's unframed form only (the same content with a 7-bit pad). The digest and set id are equal. The framed re-assertion is correctly deferred to M8 (FOLLOWUPS `mr-m8-identity-framed-chunks`, and the plan's M8 bullet).

## 4. The self-reference

- **Placement.** `card.rs:730-731`, in step 3, after `check_bundle_child_seats` and before `check_seat_paths`, as E24 states.
- **No cycle.** The set-id form omits the bundle list and clears its flag, so the bundle's content cannot affect the id. `m7_id_setid_preimage` shows that a bundle-only variant has identical H′. The mutual vectors (A lists B's prefix and B lists A's; each has the same id as its bundle-less twin) show it end to end.
- **No panic.** `set_id` → `check_p` (already enforced in step 2) → `encode_set_id_form`, which runs `encode` and then the set-id form. Every failure is an `Err` (`HeaderEncode`, `Md`), and nothing unwraps. A decoded header re-encodes to its own bits (M4), and the sweep confirms this on every M6/M7 card through the digest-vs-oracle check. So in practice no decodable card gets a spurious `HeaderEncode`.
- **Scope.** Only kind 0 is refused. A kind-1 entry with the same 32 bits decodes, one bit off decodes, and the writer refuses what decode refuses (`m7_id_bundle_self_ref_refused`).

## 5. Set-id collisions

- The collision is the spec's intent. L1916-L1919 says "Two cards can share one set id and differ in the fields outside it". L1957-L1968 explains the horizon and the own-wallet field. L5714-L5718 says `export` never deduplicates by set id and labels by digest. L2237 says `create` refuses a sibling's set id. M7 does no deduplication and adds no kit logic, so it creates no new risk.
- One consequence to keep in view for M13a is spec-level, not a defect here. Two sets with the same keyless template and table but different seats share a set id. Card A can therefore never name set B by kind 0, because the entry equals A's own prefix and is refused. L2237 already forbids such siblings at `create`, so the two rules agree.

## 6. Changes to earlier phases

- `corpus_m6::card_json` is now `pub(crate)`: visibility only, and no public API change.
- The E21 edit is prose only. It now names `m13a_create_sibling_setid_refused` and `m13a_create_one_card_per_keyset`, and both are real TRACE rows (L400-L401). E20's step-3 list gains the new rule.
- `header.rs` refactors `encode` into `encode_form(.., Form::Card)`. Every `.filter(|_| card)` is a no-op in the card's form, and the drift gate proves every earlier vector byte-identical.

## 7. Property floors and mutation probes

- **Floors.** `m7_props_outside_fields` runs 1,000 cases with a fixed seed. It asserts at least 500 decoded, at least 150 with each of the 4 excluded fields, and at least 400 distinct digests; every decoded card matches the base set id and the oracle. `m7_props_rounds` runs 400 cases and asserts at least 350 decoded and at least 300 distinct set ids. Both floors are meaningful rather than vacuous.
- **My probes** (scratch copy, `cargo test -p mr-codec`):
  1. Refuse a kind-1 entry equal to the own prefix too (`identity.rs`): **killed** by `m7_id_bundle_self_ref_refused`.
  2. Drop a single-entry rounds field from the set-id form (`header.rs`): **killed** by 9 tests (`m7_id_rounds_in_setid`, `…_setid_hash`, `…_oracle_sweep`, `…_corpus_committed`, and others).
  3. Move `check_bundle_self_reference` after `check_seat_paths` (`card.rs`): **survives**. See Minor-1.

## Findings

### Minor-1: the self-reference's place inside step 3 is documented but not pinned

- **Where:** `crates/mr-codec/src/card.rs:730-732`; `design/SPEC_ERRATA_mr_v0_1.md:496-497` (E24: "right after the bundle child letter on two seats and before the same-letter paths").
- **Failure scenario:** swapping the self-reference check with `check_seat_paths` passes the whole suite (probe 3). Take a card that has both a kind-0 self-reference and two same-letter seats with an unhardened-extension path conflict: for example, a flag-clear card with a written map `[A, A, C]` and equal BIP 48 paths for seats 0 and 1. Such a card would be refused with `SameLetterPaths` rather than `BundleSelfReference`. The Go port copies the refusal *text* from the vectors, so an order E24 declares but no vector pins can silently diverge. The two order vectors only pin step 2 before step 3 and step 3 before step 4.
- **Fix:** add a third order vector, `m7_id_vec_bundle_self_ref_order_seat_paths`: a card with both refusals, expected to be refused with `BundleSelfReference`. Alternatively, E24 could say that the order within step 3 relative to the same-letter paths rule is unspecified.

### Nit-1: the payload-order vector's self-reference is not asserted

- **Where:** `crates/mr-codec/tests/m7_identity.rs:773-789`.
- **Failure scenario:** the comment says "the TLV card still [fails] for its TLV", but the test asserts only the `UnknownTlv` refusal text. If a later change to `corpus_m7.rs:183-187` computed the prefix over the wrong P, for example `p0` instead of `p_unk`, the vector would no longer contain a self-reference and would stop testing the order, yet still pass. I confirmed independently that today it *does* self-reference: `5eacf9da` at `total_bits` = 72.
- **Fix:** assert that `h_unk.bundle[0]`'s prefix equals `identity::set_id(&h_unk, &CardRows, &p_unk)?.prefix32()`, or equals the oracle's id over the vector's symbols at the decoder-free `total_bits`.

### Nit-2: the name `TaggedSha256` and the plan's "tagged SHA-256" suggest BIP 340

- **Where:** `crates/mr-codec/src/layout.rs:112-120`; E24 and the plan §3 M7 ("a tagged SHA-256"); FOLLOWUPS ("a new `SetIdHash` variant if it is not a tagged SHA-256").
- **Failure scenario:** in the Bitcoin ecosystem, "tagged hash" is BIP 340's `SHA256(SHA256(tag)‖SHA256(tag)‖m)`. When Q1 is decided, a reviewer or Go porter who reads "tagged SHA-256" may take it as BIP 340 and believe no change is needed. The variant's doc comment is correct (`SHA-256(tag ‖ preimage)`), so the mismatch fails loudly on the vectors and is not silent. It is still an avoidable ambiguity in exactly the place Q1 will be decided.
- **Fix:** rename the variant to `PrefixedSha256` (or `DomainPrefixedSha256`), and add "(a plain byte prefix, as the card digest's; not BIP 340's tagged hash)" to E24 and the plan.

### Nit-3: E24's "H′ is self-delimiting" is true only under the set-id grammar

- **Where:** `design/SPEC_ERRATA_mr_v0_1.md:471-472`.
- **Failure scenario:** in H′ the seat-letter flag is cleared, so a porter who parses H′ with the *card's* header grammar will expect m and a seat map after the rows or own-wallet position, and will read `u16be(total_bits)` as them. The preimage is injective, since the set-id grammar never has those fields. But "every field's presence and width is fixed by the bits before it" is literally false of a cleared flag 11 under the card's rules.
- **Fix:** "H′ is self-delimiting under the set id's own grammar, in which flags 4, 7, 8 and 11 are always 0 and their fields never appear (in particular, a clear seat-letter flag does *not* imply a written seat map here)".

## Summary

The implementation matches spec §3 byte for byte. My fully independent Python oracle reproduces every set id, digest and preimage in the M7 corpus, including the chunked, round-2 and flag-clear cards, and it confirms that the three refusal vectors genuinely self-reference.

The set-id form excludes exactly the flags and fields the spec names, keeps the path convention and the rounds, and has no cycle through the bundle list. The digest's `u32be` and the set id's `u16be` are both the spec's own text. The provisional hash is a plain domain prefix, consistent with the frozen digest. Only the name `TaggedSha256` invites a BIP-340 misreading.

The oracle in `tests/m7_common` is independent of `identity.rs`: it shares only provisional constants and a row-end reader. All gates pass, and 11 of 11 TRACE rows are present by exact name. Earlier vectors are byte-identical, and the property floors are meaningful.

One Minor: the self-reference's order against the same-letter-paths rule is declared in E24 but not pinned. Three Nits.
