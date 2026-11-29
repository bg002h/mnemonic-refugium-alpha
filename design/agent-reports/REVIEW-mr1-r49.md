# REVIEW mr1 r49: adversarial re-review of the r48 fold

- Commit under review: `5388133` ("Spec: fold r48 findings on the Q11 layout (chunk pad
  refusal, set rule order)"), diff vs `d81d813`.
- File: `design/SPEC_refugium_mr1.md` (+105 / −46 in the spec; the r48 report itself added).
- Cross-checked against `REVIEW-mr1-r48.md`, spec §3 *Chunked form*, §3 *Canonical bytes*,
  §4 *Decode order*, §5c (admission, `upgrade` of a shared-letter wallet, fingerprints
  default), §7 `create` / `upgrade`, §9 Q11, and md-codec
  `crates/md-codec/src/chunk.rs` (`ChunkHeader::read` L69–87, `split` L241–, `reassemble_with_opts`
  L329–).

**Counts: 0 Critical, 0 Important, 4 Minor, 3 Nit.**

## Verified (no finding)

- **r48 I-1, chunk symbol pad arithmetic.** A chunk's data is 37 + 8s bits for a slice of
  s bytes. 37 ≡ 2 and 8 ≡ 3 (mod 5), so the pad to a symbol boundary is
  (−(2 + 3s)) mod 5 ∈ {0, …, 4} for every s. Enumerated for s = 0 … 45: pads cycle
  3, 0, 2, 4, 1 (s ≡ 0, 1, 2, 3, 4 mod 5); s = 45 gives 3, matching "80 data symbols
  with 3 pad bits" (L2880). No legitimate chunk ever needs 5 or more pad bits.
- **The rule is well-defined.** Any post-header bit count splits uniquely as 8q + r with
  r ∈ 0 … 7; "a whole number of bytes followed by 0 to 4 zero bits" is exactly "r ≤ 4 and
  those bits zero", which is equivalent to "the chunk uses the minimal number of
  symbols and a zero pad". It also refuses a non-zero bit inside a 0–4 pad, which
  md-codec's `reassemble` discards unchecked (L362). The md-codec description in the
  parenthetical (floors `(symbol_aligned_bit_count − 37) / 8`, discards the rest) is
  accurate.
- **Placement.** Decode (D) (L2911–2915) and §4 step (0) (L3056–3060) both place the pad
  check with the chunk header, after every string's string layer and before the set
  rules. §3 *Canonical bytes* (L2523–2525) and the *Chunked form* vector text
  (L2936–2940) now name the 2-chunk framing as the one non-canonical form; with the pad
  rule in force, that claim holds (see m1 for a vector subtlety).
- **Set rules (r48 m4) against md-codec.** md-codec checks version/id/count against the
  first string (ChunkSetInconsistent), then strings-given = count (ChunkSetIncomplete),
  then sorted indexes = 0 … count − 1 (ChunkIndexGap); `ChunkHeader::read` does not
  bound index by count. The spec's order (same id and count; index < count, distinct,
  none missing; count formula; slices; recomputed id) is a strict superset: a set with
  more strings than count has either an index ≥ count or a duplicate (pigeonhole), and
  fewer has a missing index, so md-codec's ChunkSetIncomplete is subsumed. Version is
  checked earlier, in step (0). A 2-string set whose count field is 1 is refused at the
  index rule (both indexes 0). Consistent.
- **Count and slice formulas.** Brute-forced len = 1 … 2880 with count = max(2, ⌈len/45⌉)
  and md-codec's `split` slicing: every slice is 1 … 45 bytes and the slices sum to len,
  except len = 1 (slices 1, 0), which cannot occur (content = header symbols ‖ P, P a
  multi-byte md1 payload). "The last taking the rest (at least 1 byte)" holds.
- **`--no-fingerprints` lever (r48 m1, m3).** §5c (L4238–4250) confirms: `create` keeps
  its refusal of two different seeds with one letter (L4222–4228), `upgrade` admits them
  only with the Fingerprints TLV, and `upgrade --no-fingerprints` refuses such a wallet
  (L4246, L7465–7466). With fingerprints on, every seat's fingerprint must be known
  (L5047–5052), so `create` sees and refuses every shared-letter pair. The §7 claim "only
  `upgrade` admits seeds that share a letter, so for `create` the exception never
  applies" (L7083–7085) is therefore true. The condition reads the same at every site
  (L1725–1728, L1754–1756, L7080–7090, L7459–7462, L8877–8880). The old "no seat is
  seated by fingerprint" wording is gone from normative text.
- **§9 Q11 open sub-item (r48 m2).** Present (L8880–8884) and recorded in the r48 log
  (L1773–1777) and at §7 (L7090–7091); it covers both `upgrade` and `create`.
- **New vectors.** Chunk with extra zero symbol (L2929–2930), version-7 single string
  "named as most likely one chunk" (L2931–2932), version 7 in reassembled content as an
  unknown version (L2932–2934). Build item (2) says "add both vectors".
- **Step (0) string-layer list (r48 n1).** HRP `mr`, separator, alphabet, case, length,
  checksum, every string before any chunk header; matches the string layer (L2785–2808).
- Build item (4) "beyond (1)–(3) and (6)–(9)" matches items (8) and (9), which change
  behaviour. The r48 log's counts (1 / 5 / 4) match the r48 report.

## Minor

- **m1 (L2929–2930)** The pad vector's parenthetical "(5 to 7 pad bits)" holds only when
  the chunk's canonical pad is 0 to 2 bits, i.e. slice length s ≡ 1, 2 or 4 (mod 5). If
  the canonical pad is 3 or 4 (s ≡ 0 or 3 mod 5), one extra zero symbol gives 8 or 9
  trailing bits. The reader then sees one extra 0x00 byte with a 0 or 1 bit pad, which
  **passes** the pad rule and is refused later, at the slice formula or the recomputed
  id. On a full 45-byte chunk (pad 3) the extra symbol makes 81 data symbols and is
  refused at the string layer's length instead. A vector built on a full chunk, the
  natural choice, therefore tests the wrong rule, and a port without the pad rule would
  pass it. Fix: "a chunk whose slice length is 1, 2 or 4 mod 5 (canonical pad 0 to 2
  bits), with one extra all-zero data symbol after its slice (5 to 7 pad bits, checksum
  recomputed), refused at its symbol pad in step (0)". Optionally add the companion case:
  "the same on a chunk with pad 3 or 4, read as one extra zero byte, refused at the
  slices (`ChunkSizes`) or the recomputed id".
- **m2 (L2911–2915, L2929–2930)** There is no vector for a non-zero bit inside a chunk's
  0–4 pad. That is the same divergence class as r48 I-1: md-codec discards the bits
  unchecked (`chunk.rs` L362), so a port copying `reassemble` admits it. The rule's
  "zero bits" covers it, but the parenthetical names only the 5–7 case. Fix: add "(a
  non-zero bit in the 0 to 4 bits is refused too; md-codec discards them unchecked)"
  to the parenthetical, and the vector "a chunk whose symbol pad has a non-zero bit
  (checksum recomputed), refused".
- **m3 (L3056–3060, L2909–2915)** Step (0)'s order within the chunk layer is not pinned.
  "Every chunk's header (version 15, chunked flag) and its symbol pad" can be read as
  chunk by chunk (header, then pad) or as all headers, then all pads. The two readings
  give different refusals when chunk 1 has a bad pad and chunk 2 a bad version. Also,
  neither step (0) nor Decode (D) names the refusal of a chunk too short to hold its
  37-bit header (fewer than 8 data symbols). Fix: "then, for a chunk set, each chunk in
  the order given: its header (too short for 37 bits, version 15, chunked flag), then its
  symbol pad (0 to 4 zero bits)".
- **m4 (L2919–2924)** "Every chunk carries the same chunk-set id and count" does not say
  what the reference is. md-codec compares against the first string given (`chunk.rs`
  L367–378). "Naming the chunk" also has no chunk to name for "none missing". Two ports
  can therefore name different chunks for one set, which strains §4's "same refusal".
  Fix: "the same chunk-set id and count as the first string given (the refusal names the
  first string that differs); … none missing (the refusal names the lowest missing
  index)".

## Nit

- **n1 (L1720)** Build item (2) still says "the single string refused as a chunk",
  though r48 n2 changed the vector to "named as most likely one chunk of a chunk set".
  Fix: "(the single string refused, named as most likely one chunk, and …)".
- **n2 (L7081–7085)** `create`'s lever applies "under the same condition as for
  `upgrade` below", but `upgrade`'s condition has two parts (the md1 lacked the TLV, and
  the shared-letter exception), and the same sentence then says the exception never
  applies to `create`. Fix: "and, when the card is to carry a Fingerprints TLV (the
  default), `--no-fingerprints` (*default*, r48 m3: …; `upgrade`'s shared-letter
  exception, below, cannot arise in `create`, which refuses such seeds, §5c)".
- **n3 (L3059–3060)** Step (0) lists "then the recomputed chunk-set id" after "the set
  rules in §3 *Chunked form*'s order", but §3's ordered list (L2919–2923) now ends with
  the recomputed id. The duplication is harmless but reads as two checks. Fix: "then the
  set rules in §3 *Chunked form*'s order (ending with the recomputed chunk-set id)".
