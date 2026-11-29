# Whole-diff review: mr M8 (chunked cards, Q11-provisional)

- **Reviewer:** independent adversarial whole-diff review (plan §6 gate 4).
- **Diff:** worktree `/home/claude/wt/mr-m8`, branch `m8-chunks`, `e14a843..799c3cc`
  (`7a48fb7` RED, `9a2ad7e` GREEN, `799c3cc` docs). 56 files, +6053 / −211.
- **Inputs read:** plan §0 (D2, D3, D6, D9), §3 M2/M6/M7/M8, §4, §5, §6, §13;
  TRACE (10 `m8_` rows); FOLLOWUPS; errata E25; spec `a3897e5` (§3 L1325-1345,
  L1590-1645, L1815-1950, §9 Q11/Q17 L6440-6490, L6800-6815); vendored md-codec
  `chunk.rs` (`ChunkHeader`, `derive_chunk_set_id`, `split_with`,
  `reassemble_with_opts`, `correct_chunks`); md-cli `repair.rs`.

## Verdict

**GREEN: 0 Critical, 0 Important, 4 Minor, 6 Nit.** Two of the Minors (m1, m2)
are really owner decisions on Q11; a recommended default is given for each.

## Gates (each run once, output captured)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. Every binary passed. 2 tests ignored, both from earlier phases: `flag_coverage_every_synopsis_flag_has_a_row` (M11) and `m2_port_bch_sweep_full_two_error` (on demand). All 14 `m8_chunks` tests and both `m8_props` tests passed. |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | EXIT 0: md-codec (433 files) and miniscript (98 files) grounded |
| All 10 M8 TRACE rows by exact name | 10 of 10. Each row appears once in TRACE with `| M8 |`, and each has a `fn <row>()` in `tests/m8_chunks.rs`. |

The build ran inside the worktree. `target/` did not exist before the review and
has been deleted; the scratch worktree and scripts have also been removed.

## Independent verification

### 1. The E25 defaults against the spec

- **What the spec fixes.** The spec leaves the chunk layout open: §3 L1885
  (*"Open:* exact chunk-header layout over the combined payload (Q11)") and §9
  Q11 L6454. It fixes only these points about chunking:
  - chunking happens above 80 data symbols (L1337);
  - the chunked pad is "exactly the padding Q11's layout writes, which must be
    at most 7 bits" (L1599);
  - chunk headers and all padding are left out of the digest (L1932, L1943);
  - repair is atomic and exits 0/5/2 (L1861).

  E25 honours every one of them. Nothing in the spec fixes the header widths,
  the chunk-set id derivation or the per-chunk limit. The spec's
  "md-codec's chunk layout over the unadmitted bytes" (L1627) is about the
  **(0, 0) md1** card, not `mr1`. The old `layout.rs` doc misread it as the
  `mr1` layout, and M8 corrects that doc.
- **Content-derived chunk-set id.** This is consistent with "identity does not
  depend on chunking":
  - The id is a function of the content only, not of the count. The oracle and
    the vectors confirm the same id across 2 to 5 chunkings
    (`m8_chunk_vec_digest_single_eq_chunked`).
  - It is framing, and never enters `Card::set_id` or `Card::digest`.
  - It gives repair a content check that needs no card decode, which md-codec
    gets from the decoded md1 encoding id.
  - A probe put 5 substitutions into chunk 1, 3,000 times. All 3,000 were
    refused as `Uncorrectable`, and none was miscorrected into an accepted set.
- **Refusing slicings the writer would not produce.** This matches the spec's
  own pattern ("no release writes it", L1604). It does not strand existing
  cards: none exist while Q11 is provisional.
  - The strictness is only on the **slice formula**. Decode accepts **any**
    count from 2 to 64 whose slices are ceil(len/count) with the last taking
    the rest.
  - md-codec's `split` uses that same formula, only with a different count
    (a 40-byte budget), so an md-codec-style count is still accepted.
  - A brute-force check over every length from 1 to 2,880 bytes found that the
    writer's default count always frames. Explicit counts it cannot use are
    refused cleanly (`ChunkCountUnusable`).
  - A future writer or the Go port that changes the formula must bump the
    chunk version (see n5).
- **Count 1 refused, check order, atomic repair, other HRP refused.** Each is a
  sound default and each is pinned by a test and a vector.

### 2. The (0, 0) md1 through `split_unadmitted`

- `Card::md1_00` (`card.rs:688-705`, unchanged since M6) calls
  `wrap_payload` and falls back to `chunk::split_unadmitted` on
  `PayloadTooLongForSingleString`.
- `m8_chunk_vec_chunked_card` asserts the following:
  - the fallback is taken (`md1.strings.len() >= 2`);
  - the strings equal `split_unadmitted(c.descriptor())`;
  - stock `md_codec::chunk::reassemble` returns the card's descriptor.
- The mr1 "whole byte" pad has no bearing on md1 chunking. md-codec slices P's
  own bytes, and the md1's 0-7 trailing bits are md-codec's.

### 3. Oracle independence and hand checks

- **Oracle independence.** `tests/m8_common` imports nothing from `mr_codec`.
  It writes its own BIP 93 polymod, `hrp_expand`, residue, bit lists and
  framing, and takes SHA-256 from `sha2`. Its self-check anchors it to the
  spec's pinned `mr1qqqqqqqqqqqqqqqq5saqe93dj7z0t`.
  - Partial exception (n6): `oracle_content` takes the header bits from M4's
    encoder.
- **My own Python oracle**, written independently:
  - BIP 93 `ms32_polymod`;
  - the residue recomputed from `SHA-256("shibbolethnumsrefugium")`;
  - my own framing and chunk-set id.
- **Vectors checked bit for bit:**
  - **`m8_chunk_vec_digest_single_eq_chunked`**. I rebuilt the content from
    the single string's bits: H = 51 bits, 4 bits of alignment pad, P = 106
    bits, then 7 pad bits to a byte.
    - The content equals `decode.content`.
    - The chunk-set id is `ec192`.
    - `frame(content, 2)` equals the committed chunks exactly.
    - The digest I recomputed from the spec's preimage is `e98eeee448d7ce2c`,
      equal in both forms.
  - **`m8_chunk_vec_count_mismatch_refused`** (refusal):
    - all 4 checksums are valid;
    - the counts are `[5, 4, 4, 4]` with one set id;
    - chunks 1-3 equal my 4-chunk frame of the chunked card;
    - chunk 0 is my frame with its count field restamped, bit-identical.
  - **`m6_pay_vec_total_bits_cap_refused`** (59-chunk cap):
    - all 59 checksums are valid, with zero tails;
    - the content is 2,641 bytes, and the fewest chunks for it is 59;
    - `frame(content, 59)` equals the committed strings exactly;
    - every id equals SHA-256("mr1/chunks" ‖ content)[..20 bits].
    - The content is 21,128 bits against P = 21,091 bits, which leaves room
      for the header plus 7 or 2 pad bits.
  - **`m8_chunk_vec_repair_corrected`**: the corrections are exactly
    (0, 3, t→2), (0, 40, z→9) and (2, 10, 3→w), and the repaired strings are
    `m8_chunk_vec_chunked_card`.
  - **`m8_chunk_vec_repair_uncorrectable_refused`**: the chunks carry 2, 5, 1
    and 0 substitutions, and the refusal names string 1.
- **Field-level parse of all 28 `m8_chunk_vec_*` vectors.** Every refusal
  vector differs from the base set in exactly the field its refusal names:
  - version 1, a clear flag, count 1, index 6 of 4;
  - a 5-bit tail;
  - the `md1` prefix;
  - a set id changed by one bit, a foreign `0aaaa`, a mixed set `534b2`;
  - sizes `[42, 41, 41, 40]`;
  - five strings for a card of 4 chunks;
  - an 8-symbol chunk.

### 4. The T2e, T2f and T2g ports

These match md-codec's `bch_adversarial` cells in intent, and are stronger:

- **T2e (count mismatch):** chunk 0's count is one higher, and a lower count
  elsewhere is also tried.
- **T2f (index gap):** chunk 1 restamped to index 0, a middle chunk missing,
  two chunks missing, and the last chunk missing.
- **T2g (set-id mismatch):** a field mismatch, a foreign id that the content
  check catches, and mixed sets with equal counts.

`refuse_whole_set` checks each case in several ways:

- `decode_chunks` refuses the set;
- `repair_card` refuses the set;
- the set with a correctable substitution in chunk 0 is refused by both
  `repair_card` and `repair_chunks`;
- `repair` alone would correct that substitution, which proves the refusal is
  whole-set and not per-string.

Each `Err` carries no strings.

### 5. Atomic repair

- `repair_chunks` (`repair.rs:199-208`) returns `Err` on any string failure
  and on any `check_set` failure. It builds `Repair` only on full success, and
  it prints nothing: the library has no I/O. No path returns a partial set.
- The library has `exit_code()` giving 0 or 5, and `EXIT_FAILED` = 2 for
  errors. The CLI wiring is M11's, tracked in FOLLOWUPS
  `mr-m11-cli-chunked-cards`, which is correctly opened.
- **Mutation probe 1**, removing `check_set` from `repair_chunks`: caught by 5
  tests (`header_layout`, `corpus_committed`, and the three T2 rows).

### 6. Refusal completeness

`m8_chunk_corpus_refusal_kinds` requires a vector for 20 kinds.

- Duplicate, mixed sets, missing (middle and last), too many, wrong HRP (`md1`)
  and one string are each vectored.
- **Mixed case inside a chunk string has no M8 vector** (m4). My probe shows it
  is refused as `string 1: … mixes upper and lower case` in both decode and
  repair.
- An upper-case chunk among lower-case ones is accepted by a test but has no
  committed vector (m4).

### 7. Panic safety

- There is no `unwrap` or `expect` in `chunked.rs` or `repair.rs`. Every
  indexing site is guarded:
  - `chunks[0]` is reached only when there are at least 2 strings;
  - `seen[index]` is reached only after `index < count` is read and the counts
    are checked equal;
  - `content[at..at+n]` uses sizes that sum to the total;
  - `count as u8` is at most 64;
  - `chunk_sizes` uses `checked_mul`;
  - `count - 1` is reached only when the count is at least 2;
  - `BitRun::tail` uses `get(..).unwrap_or(&[])`.
- `decode_card_bits` on a header that runs into the zero fill yields an empty
  payload, which is refused.
- **Fuzz floors are meaningful:**
  - 3,000 cases;
  - at least 150 accepted, of which at least 100 were changed and still
    accepted;
  - at least half refused;
  - at least 100 repaired;
  - all 9 operations, each at least 150 times;
  - 13 named kinds reached, and at least 15 kinds in total;
  - every accepted set must have the seed's digest.
- **Mutation probes** (scratch worktree, all killed):
  - 1, drop `check_set` from repair: killed by 5 tests.
  - 2, drop the content chunk-set-id check: killed by `corpus_refusal_kinds`,
    `corpus_committed` and `repair_set_id_mismatch`.
  - 3, chunked pad `!=` changed to `>`: killed by `pad_le7`.
  - 4, drop the canonical-sizes check: killed by `corpus_refusal_kinds`,
    `corpus_committed` and `split_reassemble`.
- **Extra probe:** 1 to 3 extra zero bytes after the content on three cards
  (keyless and keyed) are always refused by md-codec's TLV reader. Keyless
  cards give "tag 0x00 has empty payload" and keyed cards give "ordering
  violation". This confirms E25's claim that `ChunkedPadding` is reachable only
  through `decode_card_bits`.

### 8. Earlier-phase changes

- The M6, M7 and M2 vectors outside the six named ones are
  **byte-identical**. `git diff --name-status` on `tests/vectors` shows only
  the six named files, `manifest.json` (additions only) and the new `m8_`
  files.
- For each regenerated vector, the JSON key-diff is:
  - `symbols` replaced by `chunks`;
  - the `form` and `note` text;
  - `pad_bits`, as expected under the exact pad (f217: 0→6; tlv_closed_set:
    2→1; m7 chunked form: 7→0);
  - the cap's P, from 35,683 to 21,091 bits.

  Every `ok` flag and refusal text is otherwise unchanged.
- **The cap vector** is still refused as `TotalBitsCap{which:"P"}` with more
  than 20,480 bits. `over_cap()` now picks the fewest path components that
  cross the cap. The assertion is `bits > MAX_TOTAL_BITS`, not weakened.
- **M7:** `m7_id_digest`'s literal `pad_bits == 7` became an independent
  formula, and the equality of single and chunked ids is kept. The pad-7 case
  moved to `m8_chunk_vec_pad7` and to the digest pair, whose chunked pad is 7.
  `decode_vec` now also asserts that the framed decode's digest equals the
  content decode's, which is stronger.
- **M6:** `m6_pay_single_pad_0to4` replaced "the chunked form admits pad+5" with
  "the same content as a chunk set carries the exact pad, and has the same
  digest". This is equivalent in strength, but it uses the crate's
  `chunked_pad` as its oracle (n2).

### 9. Windows

- `m8_chunk_corpus_committed` applies `.replace("\r\n", "\n")`.
- `.gitattributes` pins `tests/vectors/** text eol=lf`.
- No other M8 test reads files.

## Findings

### Minor

**m1: the chunk layout's capacity is smaller than what the decode checklist
admits. Owner decision on Q11.**

- **Where:**
  - `crates/mr-codec/src/chunked.rs:182` (`chunk_count_min`) and `:210-222`
    (`frame` → `ChunkCountOverMax`);
  - `design/SPEC_ERRATA_mr_v0_1.md:573` (E25 "Slicing").
- **Scenario:**
  - A chunk set holds at most 64 × 45 = 2,880 content bytes (23,040 bits).
  - The checklist caps only P at 20,480 bits. The header is uncapped: a custom
    table of 31 rows × 16 units × (4-bit opcode + varint), plus the seat map,
    bundle list and rounds, can reach roughly 15k bits.
  - A card can therefore pass every decode rule and still be unwritable as
    `mr1`. `create` or `upgrade` would then fail with `ChunkCountOverMax`.
  - The spec's own reason for the cap (L1633: "so that its (0, 0) md1 card can
    be printed: md1's maximum is 64 chunks") suggests the owner expects every
    legal card to be engravable. E25 does not record the new bound.
  - The limit is practical only for very large custom tables. The largest
    header in the corpus is 409 bits. The refusal is clean and never silent.
- **Fix / recommended default:** keep 64 × 45.
  - State in E25 that card content (H ‖ P ‖ pad) is at most 2,880 bytes under
    this layout.
  - Open a FOLLOWUP for M13a/M13b: `create` and `upgrade` refuse such a card up
    front, with its size in the message.
  - Raise the bound in the Q11 cost numbers the plan promises Brian (plan §5).

**m2: a single chunk and a single-string card cannot be told apart. Owner
decision on Q11.**

- **Where:**
  - `crates/mr-codec/src/chunked.rs:413` (`decode_strings`, `[one] =>
    decode_string`);
  - E25 "Chunk header".
- **Scenario:**
  - A chunk's first symbol is always `00001` (version 0, flag 1). A card's
    header is 3 version bits followed by flags, and can begin with the same
    symbol.
  - Classification is therefore by string count only. My probe showed:
    - a lone chunk gets "malformed: reserved flag set on a v1 card", which
      depends on the chunk-set id's bits;
    - two separate single-string cards passed together get "chunk format
      version 1 is not one this release reads".
  - An owner who has lost the other chunks, or who pastes two cards, gets a
    misleading diagnosis. md1 avoids this with its header's chunked bit.
  - Nothing is accepted wrongly: that would need a full canonical card decode.
- **Fix / recommended default:** while Q11 is open, give a chunk leading bits
  that no card header can have. For example, the chunk's first 3 bits could be
  a card-version value reserved to mean "chunk", with version 0 staying the
  only card version.
  - Failing that, when `decode_strings` gets one string whose card decode fails
    and `read_chunk` succeeds, report "this is chunk i of n; give all n
    strings".
  - When two or more strings all fail as chunks but each decodes as a card,
    say so.

**m3: E25 needs one sentence tying the strict slicing to the chunk version.**

- **Where:** E25 "Slicing", `SPEC_ERRATA_mr_v0_1.md:573-578`.
- **Scenario:** decode refuses any slicing other than
  ceil(len/count)-with-remainder. A later release or the Go port that
  "improves" the slicing, for example to balanced slices, would write cards
  every earlier reader refuses, with a `ChunkSizes` error rather than a version
  error.
- **Fix:** add to E25 that the slice formula is part of chunk version 0, and
  that any change to it needs a new `PROVISIONAL_CHUNK_VERSION`. Also say
  explicitly that every count from 2 to 64 with canonical slices is accepted,
  which md-codec-style counts satisfy.

**m4: no committed vector for the chunk-set rules on case.**

- **Where:** `crates/mr-codec/src/corpus_m8.rs` and the vectors.
- **Scenario:** the task asks for a vector for every refusal kind. The
  mixed-case refusal inside a chunk set (`InString{MixedCase}`) has none. Nor
  does E25's port-visible acceptance of an upper-case chunk among lower-case
  ones: a test covers it, but it is not in the corpus. A Go port that refuses
  mixed case across the set, or accepts it within a string, fails nothing in
  the corpus.
- **Fix:** add `m8_chunk_vec_mixed_case_refused` (one string with one
  upper-case character) and `m8_chunk_vec_upper_chunk_accepted`, both traced to
  `m8_chunk_split_reassemble`.

### Nit

- **n1, `crates/mr-codec/tests/m8_chunks.rs:839`.** The
  `Error::ChunkSetIdContent { .. }` alternative is dead: it sits under
  `in_string(e)`, which panics on any unwrapped error, and a content-id refusal
  from `check_set` is never wrapped. Either drop the alternative, or match on
  `e` before unwrapping.
- **n2, `crates/mr-codec/tests/m6_payload.rs:671`.** The test asserts
  `pad_bits == card::chunked_pad(..)`, so the crate is its own oracle. Use the
  formula, or `m8_common::pad_after_p`.
- **n3, `crates/mr-codec/src/chunked.rs:94`.** `ChunkHeader::write` reports a
  count out of range as `ChunkCountUnusable { bytes: 0, .. }`, which reads
  "a card of 0 bytes cannot be written in N chunks". Add a dedicated variant or
  a `HeaderEncode` message. This is reachable only by direct API use.
- **n4, `crates/mr-codec/src/card.rs:429`, `:745`.** `decode_payload_run` and
  `decode_card_symbols` still accept `PayloadForm::Chunked`, with an assumed
  offset or with symbol-aligned bits. Their docs say so, but they are public
  traps for a port reading the API. Consider making them `Single`-only, or
  `pub(crate)` for `Chunked`.
- **n5.** This is m3's version-bump sentence. Also: E25 does not say that
  md-codec's own chunk header refuses version 0 (it treats 0 as md1 v0.x),
  which is harmless here because of the separate HRP and residue. One clause
  avoids a reader's double take.
- **n6, `crates/mr-codec/tests/m8_chunks.rs:130-139`.** `oracle_content` takes
  H from M4's `Header::encode`, not from an independent writer. This is
  mitigated because the digest-pair vector derives H from the single string's
  bits through M7's oracle. Say so in the module doc, or build H with the M7
  oracle.

## Owner decisions on Q11, summarised

| Item | Recommended default |
|---|---|
| Capacity 64 × 45 bytes vs the uncapped header (m1) | Keep it. Document it in E25, and have create/upgrade refuse up front. |
| Chunk vs card discrimination (m2) | Reserve leading bits that mark a chunk, or at least give a lone-chunk diagnosis. |
| Content-derived 20-bit chunk-set id | Keep. It is consistent with identity not depending on form, and it gives repair a check without a decode. |
| Strict canonical slicing | Keep, tied to the chunk version (m3). |
| Count 1 refused | Keep. |
| Case per string | Keep, with vectors (m4). |
