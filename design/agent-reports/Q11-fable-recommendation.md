# Q11 recommendation: the chunk layout, preset ids and row order of `mr1`

Date: 2026-09-29. Independent recommendation for the owner, read-only. Inputs:
spec `origin/master` (`eef1a62`) §3, §5b, §9 Q1 and Q11; errata E25;
`crates/mr-codec/src/layout.rs` and `chunked.rs`; md-codec 0.48.4 `chunk.rs`,
`codex32.rs`, `decode.rs` (auto-dispatch) and `header.rs`;
`agent-reports/Q11-size-measurements.md` and `/home/claude/scratch-q11/results.tsv`;
`whole-diff-mr-M8.md`. Nothing was edited but this file.

## 1. Verdict

| Element | Verdict | Change to | Why (short) |
|---|---|---|---|
| Cap 2,880 bytes | **keep**, restate as derived | "64 chunks × 45 bytes"; never the bare number | 2,560 would make md1's own maximum uncarriable (§3 promises `total_bits` ≤ 20,480 is carried). Nothing realistic reaches half of 2,880. |
| 45 bytes per chunk | **keep** | — | Fills the 80-symbol string exactly; 40 costs 2–3 extra strings on the largest realistic cards for no protection gain (BCH t = 4 is the same at 93 symbols). |
| Chunk header 37 bits, id 20 / count 6 / index 6 | **keep** | — | 6-bit count is needed (md1-max P needs 58 chunks) and sufficient (realistic max 31). 20-bit id is framing, checked twice. Do not spend the 3 slack bits. |
| Chunk-set id = SHA-256("mr1/chunks" ‖ content)[:20] | **keep** | — | Verifiable before decode; independent of Q1's hash; unique per content because the count is fixed. |
| count = max(2, ⌈len/45⌉), other counts refused | **keep** | — | One encoding per content; a 2-chunk framing of a small card stays legal (needed for the one-digest vector). |
| Slicing ⌈len/count⌉, last takes the rest | **keep** | — | md-codec's formula; brute-forced clean for 1 … 2,880 (M8 review). |
| Chunk vs card by string count | **keep the rule, close the hole** | see version below | The rule is right; the *bits* today let a legitimate single card and a chunk share their first symbol (`p`). |
| Chunk version value 0 | **change** | **15** (`1111`), with card version 7 reserved (Q1 coupling) | Makes every chunk begin with bits `1111 1` = symbol `l`, which no single-string card ever does. In-band self-identification at zero cost, one constant. |
| Chunked flag (redundant) | **keep**, fixed to 1 | — | Costs nothing (slack); with version 15 it pins the first symbol of every chunk to `l`. |
| Preset id 2 bits, `none` 0, `classic` 1 | **keep** | — | 2 spare ids; a new preset needs a new reader anyway, so the version field, not spare ids, is the extension path. |
| Row mask unit 0 first; opcode then argument per unit | **keep** | — | MSB-first like every other field; grouping opcodes buys nothing. |
| Anticipation | **add** to the up-front refusal | print the content budget and the two levers | The only realistic route to the cap is a keyed `upgrade` with a heavy table; the refusal should say which of P or H to shrink. |

Net change to the build: `PROVISIONAL_CHUNK_VERSION` 0 → 15, one spec sentence
reserving card version 7 (the all-ones value of Q1's 3-bit field), and a
regeneration of the Q11-tagged vectors. Everything else closes as built.

## 2. The cap: 2,880, derived, not 2,560

The question "writer (2,560) or reader (2,880)?" is a false pair. mr1 chunks
are never read by md-codec (other HRP, other residue: E25), so the only
alignment that matters is what a Go port copies: field widths and the slicing
formula. The cap is then whatever 64 × (bytes per chunk) gives.

What breaks at 2,560: the spec bounds P at 20,480 bits (`card.rs:83`, §3
"`total_bits` ≤ 20,480 … md1's maximum is 64 chunks") so that any md1 can be
carried and its (0, 0) card printed. An md1 at that bound needs, with the
smallest header (52 bits → 55 with alignment), ⌈(55 + 20,480)/8⌉ = 2,567
content bytes = 58 chunks. A 2,560 cap refuses it. The promise and the cap
would contradict each other on the one card the promise exists for.

What 2,880 gives at md1-max P: 313 bytes ≈ 2,500 bits of header. A typical
header (350–372 bits measured) fits with room; a worst-realistic one
(3,378–3,737 bits) does not. That is the right place for the line: an
`upgrade` of a maximal md1 cannot also carry 31 fully populated rows, and
`create`/`upgrade` already refuse it up front (r35 N-3). The measured realistic
maximum is 1,387 bytes (48 %, the keyed pathological vault with its hashlocks
kept, which is not even issuable); the largest card `create` can issue is 565
bytes (20 %).

Do not raise it either. The 3 slack bits would allow 7-bit count and index
(39 bits) and a 5,760-byte cap that covers even max-H + max-P (4,710 bytes,
105 chunks). That is 10,000 characters of steel and a 105-plate set whose
loss-of-one-plate risk is absurd. A card that needs more than 64 strings should
be refused, not engraved. Keep 6/6.

Spec wording: state the capacity as "64 chunks of at most 45 content bytes"
and let `create` compute 2,880 from the constants (the FOLLOWUPS entry already
says the check follows the constants).

## 3. Bytes per chunk: 45

A chunk costs 3 (HRP) + 13 (checksum) + 7.4 (header) ≈ 23.4 characters of
fixed overhead, so fewer chunks is fewer characters and fewer strings to
engrave, sort, and keep for decades. 45 fills the 80-symbol string exactly
(37 + 360 = 397 bits, 3 pad bits, 96 chars). 40 leaves 43 bits unused per
string (88 chars) for no reason but md-codec's writer having picked a lazy
320-bit budget "so the header fits" (`chunk.rs:217-225`), which is a
convenience bound, not a plate constraint; the engrave repo's codeword window
is 93 symbols (its FOLLOWUPS L3510).

Measured at 40 instead of 45: the keyed pathological upgrade goes 30 → 33
strings (2,819 → 2,904 chars), the pathological worst realistic 13 → 15
(1,211 → 1,275), 2of3-heir typical stays 2. The cost is small in characters
(3–5 %) but it is whole extra plates on the cards that already have the most.

Protection is identical: codex32's regular code is BCH(93, 80, 8), distance 9,
correcting 4 substitutions per codeword whether the codeword is 93 symbols or
shortened. A 45-byte chunk uses the code at full length; a 40-byte chunk is a
shortened codeword with the same t = 4. `mr repair` is per string and atomic
over the set either way. The only per-string effect of longer strings is that
each string has 8 more characters that could be misread, which is noise next
to the plate count.

md1 alignment: mr1's slicing formula, header widths and count semantics equal
md-codec's; only the per-chunk budget differs, and md-codec's reader accepts
45 anyway (`chunk.rs:402`). A Go port that has md1's chunk code needs one
constant changed. Keep 45.

## 4. The 37-bit header and its 3 slack bits

Keep 4 + 1 + 20 + 6 + 6 and leave the 3 bits as symbol padding. Reasons:

- **Count and index at 6 bits** are exactly right: needed (58 chunks for a
  maximal md1 with a minimal header) and not oversized (31 chunks is the
  realistic ceiling). 5 bits would strand md1s of 1,440–2,560 bytes; 7 bits
  invites cards no one should engrave (§2).
- **The 20-bit id is framing, not identity.** Reassembly checks it three
  ways: every chunk carries the same value, the count and the slice sizes
  must match the formula, and the value is recomputed from the reassembled
  content and refused on mismatch (`chunked.rs:382`). A wrong mix passes only
  on a 2⁻²⁰ content-hash collision *and* matching counts and sizes *and* then
  the full card checklist. Widening to 23 bits changes 2⁻²⁰ to 2⁻²³ on a
  check that is already behind the content hash. Among the ~20 chunk sets a
  bundle can put on one shelf, two sharing an id is ~2 × 10⁻⁴, and sharing an
  id only makes *sorting* ambiguous, never acceptance. Not worth breaking the
  md-codec width.
- Spending the slack on anything means a Go port can no longer copy md1's
  `ChunkHeader` read/write verbatim. The slack costs nothing: (400 − 40)/8 is
  still 45, so nothing is gained by shrinking below 37 either (a byte per
  chunk needs ≤ 32 bits, which would mean a 15-bit id or 5-bit counts, both
  worse).

Keep the content-derived id (not the card digest's first 20 bits). The digest
is over the *decoded* content with length prefixes, so a digest-derived id
could only be checked after a full decode, and `mr repair`/reassembly would
lose the pre-decode integrity check that E25 built deliberately. The id's
independence from Q1's hash is also a virtue while Q1 is open.

## 5. Chunk vs card by string count: keep the rule, fix the first symbol

The rule is correct and should be the normative one. It is what the user
physically does (hands over one plate or several), it is what the SeedHammer
UI does (scan N strings), and it makes every failure nameable: a missing plate
is `ChunkMissing {missing, count}`, a plate from another set is
`ChunkSetIdMismatch {index}`, a lone chunk is `LoneChunk {index, count}`, two
single cards fed together are `SeparateCards`. Reserved bits in the *card*
header would cost every card a bit for a distinction the string count already
makes. md1's in-band auto-dispatch (`decode.rs:165-192`, chunked flag in bit 0
of the first symbol) exists because md1's single-string header has that bit
free; mr1's does not, and the spec should say plainly that the dispatch
differs from md1 so a port does not copy md1's.

But the bits as built have a hole. A chunk begins `0000 1` (version 0,
chunked flag). A single-string card begins with Q1's 3-bit version (0) then
flag bit 0 (`delta_blocks`) and flag bit 1 (`delta_seconds`) (§3 "flag bits
0 … 11", `header.rs:769`). A card whose template has a time `after()` and no
height `after()` and no `--epochs` opt-in carries `delta_seconds` only, so its
first five bits are `000 0 1`: the same symbol `p` as every chunk. Such a card
is legal and ordinary. Consequences today:

- `decode_strings`'s `LoneChunk` fallback (E25, M8 review m2) can misname a
  *broken* time-only single card as "chunk i of n" whenever its next 32 bits
  happen to parse (they always do: any 20-bit id, any count ≥ 2, any index <
  count). Nothing is ever *accepted* wrongly (the content hash and the card
  checklist stand behind everything), but the one error the design added for
  humans sorting plates is unreliable for exactly the cards it is for.
- A person with a pile of plates from several sets and decades of distance
  has no visual way to tell a chunk from a card.

Fix at zero cost: write the chunk version as **15** (`1111`) and reserve card
version 7 (the all-ones value of Q1's 3-bit field; if Q1 widens the field,
reserve its all-ones value) as "never a single-string card". Then:

- every chunk's first five bits are `1111 1`: its first data character is
  always `l`, and no single-string card of any version ever begins `111`;
- a card reader that sees version 7 can say "this is a chunk of a set" at the
  first symbol, and `check_set` can say "string i is a single-string card, not
  a chunk" at the first symbol, without the fallback re-parse;
- a human can sort plates: `mr1l…` is always a chunk. On steel, for decades,
  that is worth more than the 3-bit slack ever could be.

Cost: one constant (`PROVISIONAL_CHUNK_VERSION`), a sentence in §3/Q1, and a
regeneration of vectors that are Q11-tagged already. md-codec's version
*values* (4, 8) were never shared (E25: mr writes 0, md-codec refuses 0), so
nothing in the md1 alignment changes; the widths stay.

Chunk-format evolution keeps two values with the `111` prefix (14 and 15), and
the now-fixed chunked flag doubles that to four if it is ever cleared for a
new layout. Chunk framing is dumb and has changed zero times in md1's life;
four is plenty. Card versions 0–6 remain for the card.

## 6. The redundant chunked flag and 4-bit version

Keep both. They are redundant as *information* (string count picks the form;
the card header carries the card's version) but they are free (inside the 3
bits of slack) and, with §5, they are what makes the first symbol fixed. The
version field is also the only versioning the chunk *framing* has: the slice
formula is part of chunk version (M8 review m3), and a future balanced-slice
or larger-header layout needs a value earlier readers refuse by name rather
than as `ChunkSizes`. Dropping them would save no capacity and would force the
port to diverge from md-codec's `ChunkHeader` layout.

## 7. The count formula and slicing

Keep `count = max(2, ⌈len/45⌉)` with any other count refused, and keep
md-codec's `⌈len/count⌉`-then-remainder slicing. One content, one chunk set:
that is what lets the chunk-set id be a content hash without an ordinal
(md's `#k` problem, §3 L3127) and what makes "two encoders, two cards, one id"
impossible (r36 N-5). The minimum of 2 is right: it keeps "one string is a
card" as a theorem rather than a check, and a 2-chunk framing of content that
would fit one string remains decodable, which the one-digest vector (§3
L1946, `m8_chunk_vec_digest_single_eq_chunked`) needs. The writer should keep
emitting the single form whenever the data fits 80 symbols; do not add an
md-style `--force-chunked`.

The last slice is never degenerate under this formula (with `per = ⌈len/count⌉`
and `count` minimal, the last slice is within `count − 1` bytes of `per`); the
M8 review brute-forced every length to 2,880.

## 8. Preset id and row order

**2-bit preset id, `none` 0, `classic` 1: keep.** The field exists only on
preset cards, where it is 2 bits of a ≥ 52-bit header; 3 or 4 bits would cost
1–2 bits and buy spare ids that cannot be used: a preset expands "by a rule
frozen per version", so a reader that does not know an id must refuse the card
(D), and an heir with an older tool is exactly the reader that matters. A new
preset is therefore a new card version whichever width the id has. Two spare
ids in the same version are enough for a same-version reader to be told "you
are too old" cleanly. The measurements confirm `classic` costs nothing on the
card (H identical to `none` at any S), so the width is not a size question.

**Row mask unit 0 first, opcode then argument per changed unit: keep.** Unit
0 first is MSB-first, which every preimage and field on the card already is
(r12 M1); a reversed mask would be the one LSB-first thing on the card. Putting
each argument after its opcode is what lets a reader parse a row with one
pass and no lookahead; grouping all opcodes before all arguments would let a
reader validate opcodes before reading varints, which is worth nothing because
a bad opcode and a bad varint are both refusals of the same card. The rows are
the dominant cost of large headers (2,835 of 3,453 bits on the RCW worst
case), but that cost is in the arguments (16-bit waits at ~18 bits each), not
in the layout; the mask and the 4-bit opcode are ~8 of 91 bits per row on
U = 4. There is nothing to squeeze here without changing what a row can say.

## 9. What the measurements say the layout should anticipate

1. **The cap is reachable only by `upgrade` of a fully keyed md1 with a heavy
   table.** Pubkeys cost ~65 bytes per seat (866 of the pathological card's
   1,319 bytes); the pathological wallet at worst-realistic is 46 % of the
   cap; a 32-seat fully keyed wallet with the maximal header would overflow.
   The up-front refusal (r35 N-3) should print the budget as three numbers,
   header bytes, payload bytes and the 2,880 bound, and name the levers: the
   slot table (rows or `classic`) is the only one an `upgrade` has, because
   its P is fixed by the promise that the template and keys are unchanged.
   `create` has a second lever, the Fingerprints TLV, which is the largest
   payload cost on multi-seat cards (~38 bits per seat, doubling P), but that
   is a §7 default, not a Q11 matter.
2. **The single-string boundary is where bytes matter, not the cap.** 3of5
   and RCW go from 1 string to 2 the moment the default TLV is on; any custom
   table pushes every template into chunks. A 2-bit preset id and the
   45-byte chunk are already the tightest choices at that boundary; nothing
   in Q11 can move it further.
3. **Typical cards are 2–4 strings; the largest issuable is 13.** Q11's job
   is to make 2–13 plates sortable and every loss nameable, which §5's fixed
   first symbol does, and to keep the 58 chunks a maximal md1 needs, which
   6-bit counts do.
4. **Ties to Q1.** Reserving the all-ones card version (§5) is the one place
   Q11 touches Q1; close them together, and state the reservation in terms of
   "the all-ones value of the version field" so it survives a width change.

## 10. Proposed closing text for Q11 (for the owner to adapt)

> A chunked `mr1` carries its content, the header symbols, P and zero bits to
> a byte boundary (0–7, exact), in 2 to 64 chunks; each chunk is `mr1`, a
> 37-bit chunk header, a whole-byte slice of at most 45 bytes, zero bits to a
> symbol boundary (0–4) and the 13-symbol checksum. The chunk header is a
> 4-bit chunk version **15**, a chunked flag (1), a 20-bit chunk-set id, the
> first 20 bits of SHA-256("mr1/chunks" ‖ content), count − 1 (6 bits) and
> index (6 bits). Every chunk therefore begins with the symbol `l`; card
> version 7 (the all-ones value) is reserved and never written on a
> single-string card, so a string beginning `111` is a chunk. The form is
> chosen by string count: one string is a card, two or more are one chunk
> set. count = max(2, ⌈len / 45⌉) and any other count is refused; slices are
> ⌈len / count⌉ bytes, the last taking the rest; the capacity is 64 × 45 =
> 2,880 content bytes, refused up front by `create` and `upgrade` with the
> header and payload sizes named. Preset id: 2 bits, `none` 0, `classic` 1.
> Rows: the U-bit mask unit 0 first, then for each changed unit in unit order
> its 4-bit opcode and its argument.

Build changes: `PROVISIONAL_CHUNK_VERSION = 15` (and the `const _` assert on
it); `ChunkHeader::read` already refuses any other value; add the card-version
7 refusal in `header.rs` beside `UnknownVersion`; regenerate the Q11-tagged
vectors (`mr vectors --out …`); update E25 and the M8 vectors' expected first
symbol. Go port: copy md-codec's `ChunkHeader` with the accepted version set
`{15}` and the 45-byte budget.
