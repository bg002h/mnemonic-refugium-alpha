# RECOVERY-ENCODING-mr1-r4: recovery completeness and encoding/determinism, round 4 (scoped re-review)

Target: `design/SPEC_refugium_mr1.md` at `a08e332`. This commit folds `RECOVERY-ENCODING-mr1-r3.md` and adds two operator changes: signed `shift` / `to-deadline` j, and signed `scale` k in place of halve. Diff reviewed: `git diff 7a8f0d2 a08e332`. I read §3, §4, §5–§5c and §7 in full, and §6 and §9 for cross-references. Source checked: `md-codec/src/{varint.rs,encode.rs,decode.rs,bitstream.rs,nums.rs}`.

Counts for new findings: **Critical 0, Important 3, Minor 9.**

## Part 1: RE3 findings, one by one

| id | fixed? | notes |
|---|---|---|
| RE3-C1 header not self-delimiting | **yes** | U is written before S and the rows, and m before the seat map. The D rules tie U to the walk and m to md1's `n`. The row layout is a U-bit mask, then per set bit a 3-bit opcode and its argument, so every row can be parsed. The version width and preset-id width are still open (Q1, Q11), but they are fixed-width fields, which a later layout choice can settle without circularity. See N-M4 for the opcode space. |
| RE3-I1 shift clamp / overflow | **yes** | Shift is now an epoch offset `H + (e+j)·Δ`, with the only clamp in step 3. Arithmetic is signed 64-bit. \|j\| ≤ 65,535 (D). Bound: (e + j)·Δ < 2²⁹·2²⁹ = 2⁵⁸, which fits in i64. |
| RE3-I2 open vs epoch shift | **yes** | "A lock set by `open`: its kind's minimum, and it is not shifted by the epoch." An e = 5 vector is listed. |
| RE3-I3 add-wait insertion point | **yes** | Descent goes through `a: s: n: v:` only, never through `c: d: j:`. On an `andor` pair, Y is wrapped. The rewrite for each position is given, and I type-checked each one. Vectors for `c:`, `v:c:`, `j:`, the `andor` pair, the X of `or_d` and an `or_b` refusal are listed. |
| RE3-I4 Liana chain code after leaf removal | **yes** | Stated in both §4 and §5a: computed once, over the leaf occurrences of the template as written. A vector is listed. |
| RE3-I5 seeds search | **partly** | (1) The 8-label cap (D) and the collision budget are in. However, "8 labels" is ambiguous, see N-I2. (2) The key check is now its own construction with no fingerprint records, but its "embedded md1 payload bytes" is not well-defined, see N-I1. (3) The rule "same label needs origins that differ in a hardened step" is added (D), but the phrase is imprecise, see N-M6. (4) k < n seeds with plates, and dedupe, are defined. k > n seeds (an extra seed) is not, see N-M7. (5) Unspecified origin with a seat map is refused (D). |
| RE3-I6 e_hi for an anchor-only kind | **yes** | e_k is defined over `D_k` for every kind whose delta the header carries. A kind whose e_k does not exist counts as the last valid epoch. |
| RE3-I7 `current --lead 10y` crossing e_hi | **yes** | The heir adds 180 days and the owner computes at tip − 180 days, so the owner's threshold is exactly the real tip plus the horizon. `current` at slot 0 needs `D(e) ≥ T+H`, which is at or below the first `D(e) > T+H`, so it is always inside. `current` caps at e_hi and prints the lead achieved. Per-slot e_hi was not adopted, and it is not needed, because coverage is by epoch (Part 3). |
| RE3-I8 "lockless" / open question | **yes** | "Lockless" is gone. The §4 open question and Q2 are restated as "admit a producer-less delta/anchor". |
| RE3-I9 sanity as a D rule | **yes** | Validity is P with an explicit predicate list. Recovery verbs skip and name the member that fails. "Script limits" is not pinned per context, which is acceptable because the rule is P. |
| RE3-I10 guardrail skipping shifted locks | **yes** | "Every absolute lock, however produced (epoch, shift or to-deadline)". Only `open` is excluded. A clamp from shift or to-deadline needs `--accept-clamped`. |
| RE3-I11 upgrade flags | **yes** (nit) | `upgrade` now has the slot-table, anchor and seat-map flags. It lacks `--accept-anchor`, which `create` has, see N-M8. |
| RE3-I12 set id / canonical bytes | **partly** | The preset form is canonical, and the seat map and key check are excluded from the set id. Non-minimal varints and non-zero padding are D refusals. Three gaps remain: whether the seat-map *flag* and `m` enter the set id (N-M3); whether the non-minimal-varint rule reaches the embedded md1 payload (N-I1); and a no-op `open` that gives two encodings of one member set (N-M2). |
| RE3-M1 sizes in symbols | **yes** (nit) | Figures are in symbols and the U-bit mask was adopted. The low end is slightly overstated, see N-M9. |
| RE3-M2 argument ranges | **yes** | scale, the waits, shift and to-deadline ranges, S and the preset's S, and the restricted-growth labels are all D. |
| RE3-M3 open on a lockless unit / constant units | **partly** | `open` on a lockless unit is allowed, and a constant `0`/`1` alternative takes only keep (D). Not handled: `off` on the *sibling* of a constant `0`, which leaves a bare `0` survivor, see N-M1. |
| RE3-M4 key check seats plates | **yes** | |
| RE3-M5 passphrase / account-level ms1 | **yes** | |
| RE3-M6 `current` for a lockless slot | **yes** | |
| RE3-M7 table immutable | **yes** | |
| RE3-M8 classic indexing | **yes** | 0-based, root included, all-keep when there is no `older()`, duplicates kept. |
| RE3-M9 `older()` reserved bits | **yes** | D refusal of bits 16–21 and 23–31, and of a zero value field. |
| RE3-M10 frozen list | **partly** | The items were added, but an inserted sentence inverts the list's meaning, see N-I3. |

## Part 2: new findings

### Important

#### N-I1: "The embedded md1 payload bytes" in the key check is not a well-defined byte string, so two ports can compute different key checks.

md1 payloads are bit-aligned. md-codec's `canonical_payload_bytes` returns `(bytes zero-padded to a byte, total_bits)` (`encode.rs:109`). From a card, however, a decoder sees the symbol-aligned bit run: 5 × (symbols) minus the header, with up to 4 trailing pad bits (`decode.rs:170`, the "TLV-rollback tolerance"). The exact `total_bits` is not known without re-encoding.

The two natural readings differ whenever the pad crosses a byte boundary. Example: a payload with `total_bits = 96`.
- md-codec gives 12 bytes.
- The card's symbol run is 100 bits, which packs to 13 bytes.

SHA-256 over these gives a different key check. A second divergence: md-codec's `read_varint` accepts non-minimal varints (`varint.rs:45`). A hand-written or foreign card can therefore carry a non-canonical md1 payload, and "raw bits from the card" and "re-encoded bytes" disagree there too. §3's "non-minimal varint … refused" rule sits in the header description, so it is unclear whether it covers the embedded payload.

Consequence: a seeds-only heir gets "no match" from a port that hashes the other reading. Worse, `--try-seatings` filtered by key check keeps nothing, and `verify --keys` fails on correct plates. The keyed-card case has the same ambiguity, because the Pubkeys and Fingerprints TLVs are inside the same bytes.

Fix:
- Define the preimage as `"mr1/keycheck" ‖ u16be(total_bits) ‖ md-codec's canonical re-encoding of the decoded payload` (the `encode_payload_unadmitted` bytes, zero-padded to a byte) ‖ per-`@i` 65-byte records.
- Add a D rule: the embedded payload bits must equal that re-encoding, followed by fewer than 5 zero bits. This extends §3's canonical-bytes rule into the payload.
- Use the same definition for the set id's "plus the template" (Q1).
- Separately, correct §5c's "the key check hashes xpubs only, never fingerprints". A card with a Fingerprints TLV puts them in the preimage via the payload. This is harmless, because the heir has the payload, but the statement is false.
- Add a vector whose `total_bits` is a multiple of 8.

#### N-I2: "At most 8 labels (D)" is ambiguous: 8 distinct labels, or 8 seat-map entries. The label field width is unpinned.

§5c counts the search as n!/(n−k)! over *n labels* (distinct seeds), so the cap is meant as ≤ 8 distinct label values. But "the seat map … one label per `@i` … holds at most 8 labels" can also be read as m ≤ 8 entries, and m is written in 5 bits (up to 32).

Scenario: a 3-seed, 10-placeholder card (e.g. three seeds each holding several role-distinct accounts, which §5c "Accounts" recommends).
- A port reading "8 labels" as distinct labels issues it.
- A port reading it as entries refuses to decode it.

That violates "a decoder never refuses a card any release could issue". The per-label bit width is also no longer stated (r3 had ⌈log₂ m⌉; with a cap on distinct labels, 3 bits suffices). Q11 lists "the seat-map field" as open, but the D rule's meaning must not be.

Fix:
- Say "at most 8 distinct labels (label values 0…7); the seat map has m entries, m ≤ 32".
- Pin the entry width: either 3 bits, or ⌈log₂ min(m, 8)⌉.
- Make values above the restricted-growth bound D.

#### N-I3: The frozen-per-version list in §3 now reads as saying the e_hi function, the seeds rules, the seating rule and the decode rules are *not* frozen.

The fold inserted "The row sanity checks of §5a are owner policy, not frozen." into the middle of a chain of "So is …" sentences. Every following "So is / So are" now grammatically attaches to "owner policy, not frozen":
- the e_hi function, the horizon and its 180-day margin, and the 9-minute conversion;
- the seat-map semantics, the key-check construction and the seeds search;
- the §4 seating rule;
- the decode rules.

These are exactly the items whose cross-release stability recovery completeness depends on. An implementer who reads the text literally may treat them as changeable per release.

Fix: move the sanity-check sentence after "Changing any of these requires a new version.", or rephrase it as "Frozen are also: …". The fix is one line.

### Minor

**N-M1: The surviving constant `0` after `off`.**
- The keep-only rule protects the constant itself, but `off` on its sibling (the (X, Y) pair of `and_n` = `andor(X,Y,0)`, or the X of `or_i(0,X)` from `l:`) leaves `0` as the "surviving alternative".
- By the removal rules that `0` then stands alone: `or_d(pk(A),0)` inside a larger script, a valid but unsatisfiable alternative, rather than a cascading removal.
- It is deterministic, but it is not what "removed" means, and the result differs from removing the enclosing alternative.
- Fix: treat a survivor that is the constant `0` as removed, and cascade by the "all alternatives removed" rule. Add a vector.

**N-M2: A no-op `open` gives two encodings of one member set, so the "preset form is canonical" rule is only syntactic.**
- `open` is allowed on a lockless unit, where it changes nothing. So in rows form, "open" and "keep" on such a unit encode identical members with different bytes and set ids.
- The classic expansion's row 15 ("open on every unit") needs the same pinning: does its mask set the bits of lockless units? The D check "rows equal to a preset expansion are refused" is decidable (after payload decode, compute U, L and the expansion, then compare row by row), but only once this is fixed.
- Fix: D-refuse `open` on a unit with no lock in explicit rows. Define classic row 15 as `open` on every lock-holding unit. Then equality with the expansion is syntactic and semantic at once.
- Also state that `create` writes a zero-row table as preset `none`. With S = 1, rows form is always refused.

**N-M3: The set id's exclusion of the seat map is incomplete.**
- "Canonical header fields except the seat map and key check" leaves open the seat-map presence flag (in the leading flags) and `m`.
- If either is hashed, adding a seat map changes the set id, contradicting "neither enters the set id".
- Fix: the set id hashes the header re-encoded with the seat-map flag cleared, and with `m`, the seat map and the key check omitted.

**N-M4: The opcode space and the zigzag mapping are unpinned.**
- Without keep there are exactly 8 non-keep operations, which fill 3 bits with no reserved code. So §4's "an unknown opcode" D refusal is vacuous. That is fine, since a new operation means a new version, but say so.
- Pin the opcode numbering.
- Pin zigzag as `(n << 1) ^ (n >> 63)` (0 → 0, −1 → 1, 1 → 2), encoded with md1's LP4-ext varint.
- State that `scale` also uses the zigzag varint; r3's 4-bit field is gone.

**N-M5: Zero valid epochs.**
- With `--accept-set-end`, a positive shift or to-deadline j can make epoch 0 itself invalid (e.g. a height `after` + j·Δ ≥ 5·10⁸, or a time to-deadline past 2038). The last valid epoch is then −1.
- The default scan, "capped at the last valid epoch", then scans nothing, not even member (0, 0), which on an `upgrade` holds the funds.
- Fix: P-refuse, with no override, a table whose last valid epoch is below the first receivable epoch. Also say that the scan always includes epoch 0, or that an invalid member invalidates only its slot at that epoch.

**N-M6: "Origins that differ in a hardened step" is imprecise.**
- A prefix pair `a/b'` and `a/b'/c'` differs by an extra step, not "in" a step.
- `a/b'` and `a/b'/0` differs only in an unhardened step, and the second key is publicly derivable from the first.
- Fix: two paths are admissible for one label iff neither equals the other followed only by unhardened steps.

**N-M7: Seeds edge cases.**
- k > n (an extra, unrelated seed) is undefined. The search should cover injective maps of labels into seeds, n!/(n−k)! with the roles swapped.
- With k < n and fingerprint-declared cards, the plate half follows §4's recovery path, which tries seatings. Say whether the seeds × plate-seatings product is bounded by the same K! refusal.

**N-M8: `upgrade` lacks `--accept-anchor`.**
- `create` refuses an anchor whose `D_k(0)` is before the tip or beyond the horizon unless `--accept-anchor` is given. `upgrade` takes `--anchor-*` but has no such override.
- As a result, `upgrade`'s anchor check is either absent or cannot be overridden. Add the flag.

**N-M9: Size and scan-count nits.**
- §5b: a one-unit row costs 4 (mask) + 3 (opcode) + an argument of 5–18 bits, i.e. 12–25 bits. So 8 rows add about 32–48 symbols, not "40–50". The figure is conservative, so this is harmless.
- §4's "10-year horizon is 37 epochs" at Δ = 16,384 depends on an unstated tip. At tip 900,000 with the new +28,800 margin, e_hi = ⌈(1,513,200 − 952,560)/16,384⌉ = 35, i.e. 36 epochs.
- State the tip, or restate the figure as horizon / Δ.
- §7's example (e_hi = 22, 1,472 and 276 descriptors, about 4.5 min) checks out with the margin.

## Part 3: questions from the brief

- **Self-delimiting header and field order.** The order is: version, the 6 flags (delta blocks, delta seconds, anchor height, anchor time, preset form, seat map), deltas as varints, anchors as varints, U (5 bits), S − 1 (5 bits), then either a preset id or S − 1 rows (U-bit mask, then per set bit a 3-bit opcode and an argument whose presence and type the opcode decides), then, if flagged, m − 1 (5 bits), m labels and a 32-bit key check, then padding to 5 bits.
  - Every field is fixed-width, a self-delimiting varint, or counted by an earlier field, so the md1 start is found without looking ahead.
  - All consistency checks (U against the walk, m against `n`, flags against lock kinds, preset S against 16 + L, rows against the expansion) run after the payload decode, and each is decidable.
  - Open: the version and preset-id widths, and the label width (N-I2).
- **Signed arguments.** Ranges are pinned (scale 1 ≤ \|k\| ≤ 15; shift 1 ≤ \|j\| ≤ 65,535; to-deadline \|j\| ≤ 65,535) and encoded as zigzag varints. The mapping itself should be written down (N-M4). The non-minimal rule covers zigzag values.
- **The preset-expansion canonical rule.** It is decidable and consistent with classic's slot numbering (S = 16 + L ≤ 32 because L ≤ U ≤ 16, and scale k = −1…−14 is in range), once no-op `open` is pinned (N-M2).
- **Set id.** It works once the flag and `m` exclusion is stated (N-M3) and the template bytes are defined as in N-I1.
- **Key check.** The construction works for both keyless cards (the keys enter only through the 65-byte records) and keyed cards (redundant with the Pubkeys TLV, but harmless). It works only once "payload bytes" is pinned, because md1 payloads are bit-aligned and the card carries up to 4 pad bits (N-I1).
- **Seeds, k < n.** Restricting a monotone canonical-order seating to the plate-filled slots stays monotone, so the §4 rule on the leftover slots reproduces the owner's seating. The search is n!/(n−k)! ≤ 40,320 with a false-match chance of about 10⁻⁵. It is sound, apart from N-M7.
- **e_hi coverage.** Let the owner's funding tip be T_o = T + δ, with δ ≤ 180 days. The owner computes e_hi at T_o − 180 days, using the same function as the heir, which adds 180 days. The owner's bound is therefore the first e with `D(e) > T + δ + H`, and an heir scanning at any real tip ≥ T + δ gets at least that e. Coverage is by epoch, and every slot is scanned at every epoch in 0…e_hi, so positive and negative shifts and to-deadline j never escape the scan. The recovery holes that remain are all explicit:
  - `--beyond-horizon`;
  - an owner tip more than 180 days ahead. This is warned about but not refused between 180 days and the tolerance cap of up to 365 days. Consider refusing above 180 days in the funding verbs, or widening both margins to the cap.
  - N-M5 (zero valid epochs).
- **Can the default scan become unbounded?** No. Every `D_k` is linear with Δ ≥ 1 (a zero delta is D-refused), so e_k exists or is replaced by the last valid epoch, which is finite (at most 2²⁸/S − 1, or earlier from the 5·10⁸ and 2³¹ − 1 ranges). A pathological Δ (a small delta under `--small-delta`) can make the scan huge but finite, and `create` prints that cost. Time kinds whose deadlines run past 2038 fall back to the last valid epoch, which the time range already limits.
