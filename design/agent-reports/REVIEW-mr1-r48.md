# REVIEW mr1 r48: adversarial re-review of the r47 fold

- Commit under review: `d81d813` ("Spec: fold r47 findings on the Q11 layout"), diff vs
  `c5668ef`.
- File: `design/SPEC_refugium_mr1.md` (+99 / −33 in the spec; the r47 report itself added).
- Cross-checked against `REVIEW-mr1-r47.md`, the Q11 rationale
  (`Q11-fable-recommendation.md` on `origin/claude/project-thread-o0042a`, §5, §9, §10),
  and md-codec `crates/md-codec/src/chunk.rs` (`reassemble`, L342–363).

**Counts: 0 Critical, 1 Important, 5 Minor, 4 Nit.**

## Verified (no finding)

- **I-1, reason corrected.** The false reason "since P is fixed" is gone from normative
  text. It remains only in the fold logs, where it is quoted as corrected. The new
  condition matches `upgrade`'s own text. `upgrade` writes the TLV by default (L4996–4997).
  When it adds a TLV the md1 lacked, P and the policy id change (L7416–7418). With
  `--no-fingerprints` it refuses a wallet whose seeds share a letter (L4198, L7409–7411).
  So `--no-fingerprints` is a working lever exactly when the TLV is being added and no
  shared-letter seat depends on it. When the md1 already carries the TLV, P is the
  re-serialisation of the md1 payload (L7422–7424), so the flag is correctly not named.
  The four places agree: L1722–1725, L1739–1742, L7031–7038, L7404–7408 and L8820–8825.
  See m1 and m2 for the wording and ruling-status issues that remain.
- **m2, §4 step (0)** (L3009–3013). The rule order matches §3 *Chunked form*: string
  layer, then chunk header (version 15, flag), then the set rules, then the recomputed id,
  then the card version as the first field of (1). A lone chunk passes (0) (it is a valid
  single string) and is refused at (1) by version 7, which matches the m1 fix (L2823–2825).
  The chunked content pad (0–7, exact) falls in (2)'s "the pad". This is consistent. For
  gaps, see I-1 below and n1.
- **Version 7.** A lone chunk is refused at the card version (L2823–2825, L2873–2875). In
  a chunk set's reassembled content, version 7 is an unknown version (L2875–2876,
  L1718–1719). The header reservation now carries (D) (L2197). With the 3-bit field,
  11111 read as a card is version 7. There is no conflict with "string count decides the
  form": the version-7 refusal is a header-field refusal on the single-string path, and
  only its message differs.
- **m6, which side is right: the fold.** The card's first bits are the version (w bits),
  then data-dependent flag bits (L2194–2200). At w < 3, if the all-ones value is
  reserved, the first w bits are never all ones, so the first 3 bits are never `111`.
  The version field alone therefore meets the rule. r47's "cannot be met by the version
  field alone" was wrong, and the fold's correction stands. The fold's other claims also
  check out:
  - At w ≥ 3, every value whose top 3 bits are 111 must be reserved (2^(w−3) values; 14
    and 15 at w = 4).
  - If only the all-ones value is reserved, the first 5 bits are never 11111 for w ≤ 5,
    so the `l` rule holds. At w = 6 it fails (for example `111110`).
  - All-ones alone gives the `111` rule for w ≤ 3 and not for w > 3.
  - "2^w − 1 values, one at w = 1" is correct.
  - The §9 Q1 text (L8707–8715) agrees with §3 (L2861–2870).
- **m3.** The exception is stated in both places (L2486–2487, L2891–2893), and r36 N-5
  keeps the count canonical. See I-1 and n3.
- **m5** (L3896–3899): the reason is now the per-version freeze (L3870). Correct.
- **New vectors.** The version 15 vector with the flag clear, "first symbol `7`", is
  right: `11110` = 30 = `7` in `qpzry9x8gf2tvdw0s3jn54khce6mua7l`. The chunk-version-0 and
  version-7 vectors are unchanged.
- **Build item (4)** now reads "beyond (1)–(3), (6) and (7)", which matches the new items.

## Important

### I-1 A chunk's symbol padding has no length refusal, and md-codec's reader, which a port copies, admits 5–7 pad bits (L2830–2832, L2873–2881, L3009–3012; conflicts with the new "one non-canonical form" claim at L2486–2487 and L2891–2893)

§3 says each chunk carries "zero bits to a symbol boundary (0 to 4)" (L2831–2832), but
nothing refuses a chunk whose trailing pad is 5 to 7 bits: a chunk with one extra
all-zero data symbol and its checksum recomputed. The *Decode (D)* list (L2873–2881) and
the new step (0) (L3009–3012) name only the chunk version, the flag, the set rules and
the recomputed id. The general canonical-bytes rule refuses a **non-zero** padding bit
but not a padding **length**.

md-codec's `reassemble` (`chunk.rs` L352–362) computes the slice as
`(symbol_aligned_bit_count − 37) / 8` with a floor. It then discards the trailing bits
("Trailing ≤4 symbol-padding bits remain in r; discard") without checking their count
or their value. A chunk padded with an extra zero symbol therefore:

- gives the same slice,
- passes the slice-formula check,
- passes the recomputed chunk-set id,
- and decodes.

So a port that follows md-codec admits a second physical form of the same chunk, while
a port that reads "0 to 4" as normative refuses it. The §4 contract ("a port must give
the same refusal") and the §3 freeze are then broken on hand-crafted input. The fold
has just asserted that the 2-chunk framing is "the one non-canonical form decode
admits", and that claim is false unless this rule exists.

The single-string analogue is explicitly refused, with a vector (L2511–2516: 5 to 7
trailing zero bits "passes md-codec's reader but is refused"). The chunk case needs the
same treatment. This gap predates d81d813 and r47 missed it. It is Important because
it is a normative decode divergence against the reference implementation's behaviour.

Fix. In *Decode (D)*, after "or whose chunked flag is clear is refused;", insert:

> so is a chunk whose data after the chunk header is not a whole number of bytes
> followed by 0 to 4 zero bits (5 to 7 trailing bits pass md-codec's `reassemble`,
> which floors and discards them, but are refused, as on a single string, §3
> *Canonical bytes*);

In step (0) (L3010), change "each chunk's header (version 15, chunked flag)" to "each
chunk's header (version 15, chunked flag) and its symbol pad (0 to 4 zero bits)".
In Vectors (L2884–2886), add:

> a chunk with one extra all-zero data symbol after its slice (5 to 7 pad bits,
> checksum recomputed), refused.

## Minor

- **m1 (L7035–7036, L1724, L1741, L7406–7407, L8824)** "unless some seat is seated by
  fingerprint" is ambiguous. On any card with a Fingerprints TLV, §5c (b) seats every
  lettered seat by fingerprint (L4802–4805), so read literally the exception always
  applies and the lever is never printed. The intended case is the shared-letter
  admission (L4190–4198). Fix: "unless two of the wallet's seeds share a letter (their
  seats are then told apart only by the TLV, §5c, and `--no-fingerprints` refuses the
  wallet)". Apply the same wording at all five sites.
- **m2 (L1738–1739, L8796–8825)** The r47 fold log says "no owner ruling changed". But
  r47 records "slot table only" for `upgrade` as the owner's own words, and the ruled
  rationale (Q11-fable §9.1) says "the only one an `upgrade` has". Adding
  `--no-fingerprints` amends a ruled element. It is marked *default*, but §9 Q11 still
  reads "Closed" and names no open sub-item, which r47 I-1 asked for. Fix: in the log,
  "one ruled element amended as a *default* pending the owner (I-1)". In §9 Q11 after
  "r47 I-1)", add "*Open*, owner: whether the `upgrade` refusal names
  `--no-fingerprints` or keeps the ruled 'slot table only'".
- **m3 (L7031–7032 vs L7033–7036)** The levers are now asymmetric. `create`'s refusal
  names "fewer rows or the `classic` preset" but not `--no-fingerprints`, although
  `create` also writes the TLV by default (L4996–4997). The rationale calls the TLV
  `create`'s second and largest payload lever (~38 bits per seat, Q11-fable §9.1). If
  the flag is a lever for `upgrade`, it is one for `create`. Fix: name it for `create`
  too (as a *default*), or state why `create` omits it (for example, "`create`'s cap is
  not reachable with a realistic table", Q11-fable §9.1).
- **m4 (L2873–2881 vs L2838–2846, L3011)** Step (0) says "the set rules in §3 *Chunked
  form*'s order", but the *Decode (D)* list does not name the count rule (count =
  max(2, ⌈len/45⌉), `ChunkSizes`). It also does not name an index ≥ count, so the
  order between the count and slice checks, and the refusal for an out-of-range index,
  are not pinned. Fix: make the D list read "the same chunk-set id and count; every
  index < count, distinct, none missing; the count is max(2, ⌈len/45⌉); the slices
  are the formula's; the recomputed chunk-set id".
- **m5 (L2884–2893, L1719)** There is no vector for r47 m4, where version 7 inside
  reassembled content is refused as an unknown version, not named as a chunk. Build
  item (2)'s "add that vector" is singular and ambiguous. Fix: add "a chunk set whose
  reassembled content has card version 7, refused as an unknown version (not named as
  a chunk)", and make (2) say "add both vectors".

## Nit

- **n1 (L3009–3010)** "the string layer per string (case, length, checksum)" omits the
  HRP, the separator and the alphabet (L2752–2753). It also leaves unclear whether every
  string's string layer is checked before any chunk header. Fix: "every string's string
  layer (HRP `mr`, separator, alphabet, case, length, checksum), then every chunk's
  header".
- **n2 (L2887)** The vector still says "refused as a chunk", while the rule (L2874–2875)
  now says "names it as, most likely, one chunk". Fix: "refused, named as most likely
  one chunk of a chunk set".
- **n3 (L2486–2487)** "a chunk count's physical form" is garbled: the exception is the
  physical form, 2 chunks instead of one string, not the count, which is canonical.
  Also, "the one" is true only once I-1 above is fixed. Fix: "(the one exception, the
  physical form of content that fits one string, framed as 2 chunks, is in *Chunked
  form* below, r47 m3)".
- **n4 (L7031–7034, L7404–7406)** r47 n3 is only partly applied. `create` says "fewer
  rows or the `classic` preset", while `upgrade` says "the slot table" for the same
  lever. The fold log claims one wording. Fix: "the slot table (fewer rows or the
  `classic` preset)" at both sites.
