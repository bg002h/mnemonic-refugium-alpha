# REVIEW mr1 r47: adversarial review of the Q11 owner-ruling fold

- Commit under review: `c5668ef` ("Spec: fold Q11 owner ruling ..."), diff vs `eef1a62`.
- File: `design/SPEC_refugium_mr1.md` (1 file, +191 / −52).
- Ruling (Brian, 2026-09-29, "Take it"); rationale read from the scratchpad copies of
  `Q11-fable-recommendation.md` and `Q11-size-measurements.md` (both also present on
  `origin/claude/project-thread-o0042a` under `design/agent-reports/`, as the fold cites).
- Cross-checked against md-codec at `/home/claude/descriptor-mnemonic`
  (`chunk.rs` `ChunkHeader::write/read`, `split`; `codex32.rs`
  `REGULAR_DATA_SYMBOLS_MAX = 80`; `decode.rs` auto-dispatch) and the build branch's
  `layout.rs` / `header.rs` (3-bit version read first, `UnknownVersion`).

**Counts: 0 Critical, 1 Important, 6 Minor, 3 Nit.**

## Verified (no finding)

- **Faithful to the ruling.** Every ruled element is present with the ruled values:
  2-bit preset id (`none` 0, `classic` 1); row mask unit 0 first, argument after its
  opcode (§5b L3844–3851); 37-bit chunk header 4+1+20+6+6 in md-codec's order
  (`chunk.rs` writes version(4), 1, id(20), count−1(6), index(6)); id = first 20 bits of
  `SHA-256("mr1/chunks" ‖ content)`; ≤45 bytes, 2..64 chunks; capacity stated as
  "64 chunks × 45 bytes" (2,880), derived; count = max(2, ⌈len/45⌉), others refused;
  form by string count; chunk version 15; card version 7 reserved; refusal prints header
  bytes, payload bytes, bound, lever, upgrade slot-table only.
- **Arithmetic.** 37 + 8·45 = 397 bits → ⌈397/5⌉ = 80 symbols, 3 pad bits (L2809–2810).
  For every slice length 1..45 the pad to a symbol is 0..4 (all five values occur), and
  the string is at most 80 data symbols. The mr1 string layer (L2723–2724, 2754) is the
  regular BCH(93,80,8): 80 data + 13 checksum = 93-symbol data part. `hrp_expand("mr")`
  (5 symbols) goes into the polymod but those symbols are fixed and known, so errors
  stay within the 93 data-part positions. md1 does the same, and `mr repair`'s 93-symbol
  bound is on the data part. A full 45-byte chunk therefore fits exactly.
  64 × 45 = 2,880. I brute-forced count = max(2, ⌈len/45⌉) with slices of ⌈len/count⌉:
  for len 2..2,880, per-slice ≤ 45, count ≤ 64 and the last slice is ≥ 1. The only
  failure is len = 1, which cannot happen because the header alone is ≥ 52 bits
  (≥ 7 bytes). Content that fits one string is ≤ 400 bits = 50 bytes, so its count is 2
  (the 2-chunk digest vector is well formed).
- **`mr1l` / `111` claims.** 1111‖1 = 31 = `l` in `qpzry9x8gf2tvdw0s3jn54khce6mua7l`.
  The symbols with top bits 111 are exactly `u a 7 l` (28–31), so L2821–2826 are
  correct. The build reads the 3-bit card version first (`header.rs:769`), so with
  version 7 never written, no single-string card begins with 111. A lone chunk read as a
  card reads version 7 at the first field.
- **"Told apart by string count" vs "a single string with version 7 is refused and named
  as a chunk".** No conflict. The count chooses the form before anything is read. The
  version-7 refusal is an ordinary header-field refusal on the single-string path, and
  only its message is diagnostic. It never re-routes the string into reassembly, which
  is exactly the md1 dispatch the spec forbids (md-codec `decode.rs:165–192`, verified).
  See Minor m1 for one sentence that muddies this.
- **§3 padding/digest.** The chunked pad, 0–7 bits exact to a byte (L2470–2472, 2796), is
  consistent with the digest (L2900–2902, padding excluded) and with md-codec's ≤7-bit
  TLV tolerance. The single-string 5–7-bit refusal is unchanged. The 2,880 cap carries
  the §3 promise `total_bits` ≤ 20,480 (2,560 B + a ≥52-bit header < 2,880).
- **§9 Q1/Q11, the follow-ups list, the §5b size paragraph.** These are consistent with
  each other. There is no leftover "*provisional*" or "once Q11 closes" in normative
  text. The remaining hits are historical fold logs (L954–967, L1091–1119) and the
  intended "the build's provisional 0" at L2831/L2841.

## Important

### I-1 `upgrade`'s "only lever … since P is fixed" contradicts §7's own `upgrade` text (L6981–6983, L7349–7350, L8758–8759, fold log L1702/L1720)

§7 `create` says: "For `upgrade` the slot table is the **only** lever, and the refusal
says so, since P is fixed by the promise that the template and keys are unchanged."
Twelve lines into the `upgrade` entry, the spec says the opposite: "When `upgrade` adds a
Fingerprints TLV the md1 lacked, P and the `WalletPolicyId` change" (L7360). `upgrade`
also takes `--no-fingerprints` (L7337) and writes the Fingerprints TLV by default. So for
an md1 without that TLV, `upgrade`'s P is not fixed. The TLV costs about 38 bits per seat
(the measurements note it roughly doubles P on multi-seat cards), which makes it a real
lever, the same one the rationale (§9.1) credits to `create`. The header fields other
than the table (bundle list up to 16 entries, own-wallet field, horizon) are also
`upgrade` options. They are smaller, but the claim "only" is false for them too.

The words "slot table only" are the owner's. The **reason** "since P is fixed" was
added by the fold and is wrong as stated. A port or a CLI author following L6982 will
print a refusal that hides the lever the spec itself documents 20 lines later.

Fix: keep the ruling's intent and correct the reason, flagged for the owner.

> For `upgrade` the slot table is the lever the refusal names, since the template and
> keys are fixed (§7 `upgrade`); when the md1 lacked a Fingerprints TLV that `upgrade`
> is adding, the refusal also names `--no-fingerprints`, unless some seat is seated by
> fingerprint.

Apply the same to L7349–7350 and L8758–8759. If the owner prefers the literal "only
lever", drop the words "since P is fixed …" and add at L7360 that the refusal still
names only the table. Either way, record it as an owner question rather than leaving
the contradiction in place.

## Minor

- **m1 (L2792)** "A chunk set of one string is refused" cannot happen under the rule
  two sentences earlier ("One string is a single-string card"), and it reads like the
  first-symbol dispatch the bullet forbids. Replace it with: "A lone chunk, given alone,
  is read as a single-string card and refused when its card version (7) is read
  (*Decode*, below)."
- **m2 (L2961–2976, §4 decode order)** The fold adds normative, port-visible chunk
  refusals (chunk version ≠ 15, flag clear, id/count/index/slicing/id recompute), but
  the "a port must give the same refusal, in this layer order" list starts at the
  header. Add step (0): "(0) the string layer per string (case, length, checksum); for a
  chunk set, each chunk's header (version 15, chunked flag), then the set rules in §3
  *Chunked form*'s order, then the recomputed chunk-set id; the card version (7
  refused) is the first field of (1)."
- **m3 (L2844–2846 vs L2448–2456 and L2482)** The spec's canonical principle refuses
  forms "no release writes" (preset expansion written out, 5–7 pad bits). A 2-chunk
  framing of content that fits one string is also never written, yet it is admitted.
  That is intentional, for the digest's form independence, but not called out as an
  exception. Add at L2846: "This is the one non-canonical form decode admits: the
  physical form is not canonicalised, only the count is (r36 N-5)."
- **m4 (L2165–2168, L2829–2833)** Version 7 inside **reassembled chunked content** has
  no stated refusal. The chunked-form rule speaks only of a *single string* with version
  7, and the header bullet says "reserved and never written" without a (D). Add at
  L2833: "In a chunk set's reassembled content, card version 7 is refused as an unknown
  version (not named as a chunk)." Add "(D)" to the L2167 reservation.
- **m5 (L3846–3848)** "A new preset needs a new card version, since a reader that does
  not know an id must refuse the card" is a fold addition, not part of the ruling, and
  its reason does not entail its conclusion: the old reader refuses either way. The
  real reason is §3's frozen rule ("a decoder never refuses a card that any release of
  the same version could issue", L2702–2703) together with "a rule frozen per version"
  (L3819). Reword: "Presets are frozen per version (above; §3), so ids 2 and 3 are never
  assigned in this version: a new preset needs a new card version."
- **m6 (L2826–2828, L8649–8651, Q1 width caveat)** "If Q1 changes the width, it must
  keep a single-string card from beginning with `111`" is correct but understates the
  cost, and it conflicts with the rationale's advice to "reserve the all-ones value"
  (Q11-fable §5, §9.4). At width w ≥ 3 the property requires reserving every value
  whose top 3 bits are 111 (2^(w−3) values: 14 and 15 at w = 4, not only 15). At w < 3
  it cannot be met by the version field alone. Add: "(at width w ≥ 3, every value whose
  top three bits are `111`; reserving only the all-ones value keeps chunks and cards
  apart by first symbol (`l`), but not the `111` rule)". Let the owner decide at Q1
  which property is the binding one.

## Nit

- **n1 (L2840–2847)** Vectors: add "a chunk with chunk version 15 and the chunked flag
  clear (first symbol `7`), refused". The rule is at L2830–2831 but has no vector.
- **n2 (L2832–2833)** "the refusal names it as one chunk of a chunk set": a
  checksum-valid garbage string beginning `111` is named the same way. Consider "names
  it as, most likely, one chunk of a chunk set".
- **n3 (L1683–1725, fold log)** "the lever (rows or `classic`)" (L1701) and §7's "the
  slot table, fewer rows or the `classic` preset" (L6980–6981) say the same thing in two
  shapes. Pick one wording.
