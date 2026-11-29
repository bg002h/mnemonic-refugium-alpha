Verdict: GREEN. 0 Critical, 0 Important, 4 Minor, 3 Nit

# Whole-diff review: mr M4 (the epoch header codec)

- **Scope:** `git diff 63813e8..m4-header` in `/home/claude/wt/mr-m4`. That is three commits: `4aa9f45` (RED), `963592b` (GREEN) and `78f84d4` (docs). 31 files, +5036/-1.
- **Inputs:** the plan (§0, §3 M4, §4, §5, §6); TRACE (the 46 `m4_` rows); errata E7-E12; and the spec at `a3897e5`, especially §3 "The card" (L1313-L1978), the §4 D rules (L2009-L2017, L2214-L2216) and §9 Q1 and Q11.
- **Method:** I read `header.rs`, `corpus_m4.rs`, the error variants, `tests/m4_common`, `m4_header.rs` and `m4_props.rs` in full, and I read md-codec's `varint.rs` and `bitstream.rs` at the vendored rev. I checked the vector bits with my own parser, written in Python from the spec text; it shares no code with the crate. I also ran my own mutation probes and a RED check.

## Gates (each run once in the worktree; output saved to a file and grepped)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. **185 passed**, 0 failed, 2 ignored (both from earlier phases) |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --all --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | OK (md-codec 433 files and miniscript 98 files grounded) |
| M4 TRACE rows by exact name | 46 distinct `\| M4 \| m4_…` names, and all 46 ran and passed. There are 6 extra `m4_` tests with no TRACE row: `corpus_family`, 2 props, `rows_form_needs_codec`, `symbols_and_truncation` and `unknown_preset_refused`. Total 52 |
| RED genuine | I extracted `4aa9f45` and ran it: m4_header 0/50 passed and m4_props 0/2 passed. Between RED and GREEN the diff under `tests/` adds vector files only; no assertion changed |
| Corpus | The diff adds 19 `m4_hdr_vec_*.json` files. `manifest.json` changes are additive only: no `-` lines except the diff header. No M1-M3 vector file is touched. `corpus_drift_gate` (m1_cli) regenerates the whole tree and compares it byte for byte, so it covers M4. Probe 2 below confirmed that the drift gate fails when the decoder changes |
| Windows / CRLF | `.gitattributes` sets `crates/mr-codec/tests/vectors/** text eol=lf`. No M4 test reads a text file: the corpus test calls the generator in memory |
| Cleanup | I deleted `target/` and my two scratch copies (`mr-m4-probe`, `mr-m4-red`). `git status` shows the worktree clean |

## Verification items

**1. Independent writer.** `tests/m4_common::Raw` and `Bits` are independent of `header.rs`:
- They have their own MSB-first bit vector.
- They have their own LP4-ext writer, written from the definition. It does not call md-codec's `write_varint`.
- They hard-code the widths (5/4/32/2) and do not import `header::*_BITS`.
- They apply no validation.

They share with the crate only the `PROVISIONAL_*` constants and the E7 flag order, which is the interpretation under test and cannot be avoided.

The positive corpus vectors are produced by the encoder under test (`corpus_m4::vector_json`), so on their own they would be circular. The unit tests pin the same layouts against `Raw`, and I checked five vectors bit for bit with my own parser:

| Vector | Fields my parser decoded |
|---|---|
| `minimal` | `000 \| 000000100001 \| 00001 \| 00000 \| 00` gives flags 6 and 11, U = 1, S = 1 and preset 0, 27 bits. The pad of 3 gives symbols `qpppqq` |
| `all_fields` | All 261 bits consumed. delta_blocks 52560 uses the ext varint `1111 0010 00110101010000 11`. delta_seconds 31,536,000 and anchor_time 1,800,000,000 are 32 bits MSB-first. anchor_height 900000 uses Lh = 6. Horizon 25 with floor 0; U = 3; S − 1 = 16; preset 1. Then 16 marks (rows 15 and 16 set) followed by consents `10`; m − 1 = 2 with map B, A, C; a bundle with 2 entries (kind 0 `3f2a9c41`, then a child A/24/0 with child letter K, purpose 86, account 0); and rounds with 1 entry, seat 1 at round 2 |
| `seatflag_written_acbd` | 72 bits: flags 0 and 6, then delta, U = 4, S = 1, preset 0, m − 1 = 3 and letters 0, 2, 1, 3 |
| `rounds_three_seats` | Flags 6, 9, 10 and 11. The rounds field is 35 bits (5 + 3 × 10), matching the spec's "35" |
| `bundle_two_cards_hot` | 95 bits = 4 + 34 + 34 + 23, matching the spec's figure |

I also decoded two refusal vectors by hand. `round_overflow_refused` has Lh = 11 and a high part of 2^10, so it encodes round 2^24. `bundle_two_children_refused` holds A/24/1:86:0 with child letter K, then A/12/0:84:0 with child letter M.

**2. Varints and time fields.** `read_varint_minimal` compares the bits consumed with `varint_len(v)`. I checked this against md-codec's reader:
- The minimal length for each value is unique: short form 4 + needed for 14 bits or fewer, extension form 8 + needed.
- So every non-minimal encoding differs in length and is refused. That covers a longer short form, the extension form for a short value, and an L_high larger than needed.
- The largest value the extension form can hold is 2^29 − 1, so the reader cannot overflow u32: `payload_high < 2^15` shifted left by 14.
- A truncated read maps to `HeaderTruncated(field)`. md-codec's `read_varint` only errors on truncation.
- `2^29 − 1` round-trips, and 2^29 is refused by the writer.

The time fields are 32 bits with no prefix. `delta_seconds` 0xFFFF_FFFF is accepted (the spec does not bound delta). `anchor_time` 0x8000_0000 and 0xFFFF_FFFF are refused, as the spec's 0x7FFF_FFFF bound requires, and so are 100 and 499,999,999.

**3. Seat map.**
- `is_identity` requires 1 to 16 letters with letter i at seat i. A written identity map is refused after the map is read, and the writer turns it into the flag.
- A written map of more than 16 seats can never be the identity (letters are 4 bits), so it is accepted.
- "Flag with n > 16" cannot be decided from the header alone, since m is not written under the flag. TRACE assigns it to M6 (`m6_pay_seatflag_n_gt16_refused`), which is correct.

**4. Bundle list.**
- Kinds 0-2 are laid out as the spec's `kind(2) | held(1) | …` line says.
- Kind 3 is refused as `BundleKind(3)`.
- A repeated entry is refused as `BundleRepeat`. A child letter equal to the parent's letter is refused, and so is a second child entry.
- Self-reference needs the set id and is M7's by TRACE (`m7_id_bundle_self_ref_refused`).

**5. Rounds.**
- The rounds flag without the convention flag is refused as flag bit 10 is read.
- A round of 0 is refused.
- A seat not strictly above the one before it is refused.
- A value of 32·r + i above 2^29 − 1 is refused, in u64 arithmetic. 16,777,215 is accepted at seats 0, 1 and 31, and 16,777,216 is refused.
- Seats not below n are M6's.

**6. Other header rules.**
- Delta 0 is refused for both kinds.
- anchor_height 1 … 499,999,999 is enforced.
- A horizon of 0 … 10 is refused before the floor bit is read, and a set floor bit is refused.
- Own-wallet on a card with S = 1 is refused before the marks are read, and own-wallet with no mark set is refused after the marks.
- U outside 1 … 16 is refused (E10).
- Preset ids 2 and 3 are refused (E11).

**7. Panics and arithmetic.** I checked every read and operation that decode can reach:
- **Indexing:** `entries[i]` has i < len. `bytes[i/8]` in `HeaderBits::bit` is guarded by `i < bit_len`.
- **Subtractions:** `slots − 1` has slots ≥ 1. The writer's `len − 1` sits behind empty checks, and `h.units − 1` and `h.slots − 1` sit behind range checks. `save_position() − start` is monotone.
- **Casts:** every `as u8` takes a read of 8 bits or fewer, and `as u32` takes 32 bits.
- **u8 arithmetic:** `u_field + 1` is at most 32.
- **BitReader:** `debug_assert(count ≤ 64)` holds, because every width is a constant of 32 or less. `with_bit_limit` is given `len×5 ≤ bytes×8`.
- **unwrap/expect:** none in `header.rs`. The one `expect` in `corpus_m4::B::varint` is in the generator only.
- **Fuzz:** 4,000 cases, and no panic.

**8. Test strength.**

- **Floors from my own run:**
  - The decoder fuzz accepted 538 of 4,000 cases, 533 of them from the valid-header-with-flips source (floor 150), and hit 18 distinct refusal kinds (floor 12).
  - The round-trip test encoded 2,728 headers, 2,072 of them with 5 or more flags (floor 100), and 1,272 were refused (floor 400).
  - Every floor has at least 2× headroom.
- **Why the fuzz is strong:** it checks that every accepted header re-encodes to exactly the symbols it was read from. That catches any non-canonical acceptance the generator reaches.
- **My mutation probes** (each run in a scratch copy, which was then discarded):

| Probe | What I disabled | What failed |
|---|---|---|
| 1 | The minimality check | `m4_hdr_nonminimal_varint_refused` and the fuzz (bijection) |
| 2 | The written-identity refusal | 4 m4_header tests and `corpus_drift_gate`. The fuzz did **not** catch it (n-2) |
| 3 | The decode-side rounds-without-convention check | `m4_hdr_rounds_without_convention_refused` |
| 4 | The successor check, moved to after all 12 flags (the E8 order) | `m4_hdr_reserved_successor_flag` |

**9. Corpus.** See the Gates table.

## Judgement of the listed choices

- **E7 (flag bits 0-3 are delta_blocks, delta_seconds, anchor_height, anchor_time): defensible.** Nothing in the spec fixes it more precisely. Three things support the choice:
  - §3 L1341 reads "each delta, each anchor", and the fields are written in the same order.
  - §5b L2768 counts "4 flag bits" for the bundle fold. With the preset flag, path convention, rounds and seat-letter, that gives twelve flags and puts seat-letter at bit 11.
  - §9 Q1 leaves the layout open.

  The suggested fold, numbering the flags, is right.
- **E8 (a rule fires when its field is read, in header order): defensible.** It agrees with the one order the spec does fix (reserved flags) and makes negative vectors deterministic. Probe 4 shows the test pins it.
- **E9 ("repeated" means equal in every field): defensible** as the natural reading. However, its errata text is inaccurate (m-2).
- **E10 (U outside 1-16 refused; S = 0 and S > 32 refused by the writer): correct.** It follows the spec literally ("5 bits, 1…16") and the §4 D rule. S > 32 cannot be encoded.
- **E11 (preset ids 2 and 3 refused): correct.** Presets are frozen per version, so refusing an unassigned id is consistent with "never parses a newer card as an older one".
- **E12 (child letter M in the two-children vector): fine.** Any letter other than A gives the same refusal. It is recorded for the spec fold.
- **Format v1 written as version value 0: acceptable.** The version is Q1-provisional, 3 bits wide. The error text names both forms ("version 0 (format v1)"), and the value is a single constant.
- **Reserved-flag refusal text: slightly off the pinned text** (m-1).
- **All 19 vectors tagged Q1 and Q11: correct.** Every header's bits begin with the Q1 version field and include a Q11 preset id. The corpus test asserts it.
- **`RowCodec` hand-off, with `PresetOnly` refusing rows: sound.** Rows are self-delimiting given U (a change mask, then opcodes that determine their arguments), so M5 can parse them without the template. The structural row rules land later, with the walk. `RowCodecMissing` makes a preset-only reader fail loudly instead of misreading, and FOLLOWUPS `mr-m5-row-codec` is a v0.1-blocker.
- **Two header-decidable rules left to M6 (a horizon without an epoch axis, and an anchor without its delta): acceptable, low risk, but the docs overclaim** (m-3).
  - Nothing downstream relies on header decode refusing them today. The M3 evaluator only uses an anchor where the delta for that kind exists, has no panic path for a stray anchor, and treats `EpochAxis` as public input. M7 (set id) and M11 do not exist yet.
  - The risk is a future caller that trusts `header::decode` as canonical and hashes a set id from a header M6 would refuse. The anchor case would give a second encoding for the same members.
  - FOLLOWUPS `mr-m6-header-decidable-rules` is a v0.1-blocker and asks for a vector that pins the order.
- **Plan not edited: correct under the brief.** One plan inaccuracy remains for the next fold (n-1).

## Findings

### Critical
None.

### Important
None.

### Minor

- **m-1: the refusal text goes beyond the spec's pinned string.** `crates/mr-codec/src/error.rs:330`.
  - **What happens:** the spec (§3 L1445) says such a card is refused "as 'malformed: reserved flag set on a v1 card'". mr prints "malformed: reserved flag set on a v1 card (the successor flag)" and "(the floor flag)", and both corpus vectors (`m4_hdr_vec_successor_flag_refused`, `m4_hdr_vec_floor_flag_refused`) carry the suffix.
  - **Failure scenario:** a Go port that emits exactly the spec's string fails the corpus's `refusal` comparison. A port that copies the corpus diverges from the spec text. The Rust test only checks `starts_with`, but the corpus is the port's contract.
  - **Fix:** either drop the suffix, or record it in the errata as a *default* ("the pinned text, then the flag's name in parentheses") and have the corpus README say that refusal texts are compared by prefix.

- **m-2: E9's errata text is wrong for two identical child entries.** `design/SPEC_ERRATA_mr_v0_1.md:187` and `crates/mr-codec/src/header.rs:879-888`.
  - **What happens:** the errata says "Two child entries are refused by the one-child rule whatever they hold". `check_bundle_entry` tests repetition first, so two *identical* child entries give `BundleRepeat(1)` ("bundle entry 1 repeats an earlier entry"), not `BundleTwoChildEntries`.
  - **Failure scenario:** a port that follows the errata puts the one-child check first and gives a different refusal text for the same bytes. Under E8 that text is part of the contract.
  - **Fix:** reword E9 ("two child entries that differ are refused by the one-child rule; identical ones as a repeat, which is checked first"). Add a test or vector that pins the order for identical child entries.

- **m-3: the docs claim more canonicality than decode delivers, and the reason given for deferring is wrong.**
  - **Where:**
    - `crates/mr-codec/src/header.rs:9-14`. The module doc lists "the horizon on a card with no epoch axis" and "the delta and anchor presence rules" among rules "that need the payload".
    - `header.rs:23-27`: "Decode refuses every encoding no release writes".
    - `header.rs:659-661`: `decode` is "applying every header-only decode rule".
  - **What is wrong:** a horizon with no delta, and an anchor without its delta, both need only the flags. FOLLOWUPS says so itself. `header::decode` accepts both, so the second and third claims are false.
  - **Failure scenario:** M7 or M11 code, or a port, trusts `header::decode` as the canonical gate and computes a set id or digest for a card that M6 would refuse. For the anchor case, that is a second encoding of the same members.
  - **Fix:** make the docs accurate and name the two deferred rules and their FOLLOWUP. Better, since both rules are decidable here and E8 already orders refusals by field, apply them in `read_header` right after the flags (or after the anchors) when M6 lands, with a vector. Either way, M6 must pin the order.

- **m-4: spec-enumerated rounds refusal vectors are missing from the corpus.** `crates/mr-codec/src/corpus_m4.rs:164` onward.
  - **What is missing:** spec §3 L1741-L1746 lists, as test vectors, "a rounds flag without the convention flag, a zero round, unsorted seats, … a round of 16,777,216". Of these, M4 decides everything except "a seat not below n", but the corpus carries only the overflow case. The others exist only as Rust unit tests.
  - **Also missing** (not spec-enumerated, but decode rules M4 owns): kind 3, a non-minimal varint, a non-zero pad, a repeated entry, child letter = parent, own-wallet with S = 1 or with no marks, and an anchor_height outside its range. None has a corpus vector.
  - **Failure scenario:** plan §4 makes the corpus the Go port's contract. A Go port can pass the whole corpus and still accept a zero round or unsorted seats.
  - **Fix:** add a raw-bits `Input::Bits` vector for each of these (the generator already supports raw bits).

### Nit

- **n-1: the plan's M4 bullet lists a rule M4 cannot decide.** `design/IMPLEMENTATION_PLAN_mr_v0_1.md:188` lists "seat-letter flag with n > 16" among the rules "that need only the header". Under the flag, m is not written, so it needs the payload's n. TRACE correctly gives it to M6. Correct the plan at the next fold, not in this phase.
- **n-2: the fuzz never produces a written identity map, unsorted rounds or a round overflow.** `crates/mr-codec/tests/m4_props.rs:169-240` and `:246-284`. Probe 2 (removing the written-identity refusal) left both property tests green. The unit tests cover all three, so this is only a strength note. A `corrupt` arm that writes `SeatMap::Written((0..m).collect())` through `Raw`, or a raw-bits source, would let the bijection check reach it.
- **n-3: the property runs are not reproducible.** `m4_props.rs:296-302` and `:348-354` use `Config::default()`'s random RNG seed and `failure_persistence: None`. Floors on a random run can in principle flake, although the headroom is at least 2×. A shrunk failure is not persisted either. Consider pinning `rng_seed`, or printing the seed on failure.

## Summary

The header codec follows the spec's field order and widths. I confirmed this bit for bit, with a parser that shares no code with the crate, on five positive vectors and two refusal vectors. It never panics on arbitrary input, and all 46 TRACE rows pass under their exact names. The second writer in the tests is independent of `header.rs`. The fuzz enforces a real canonical bijection, and four of my own mutation probes each broke a test.

The E7-E12 choices are defensible. The four Minor findings are about the port contract and the docs, not wire-format bugs:
- m-1: the reserved-flag refusal text carries a suffix.
- m-2: E9's wording on two identical child entries.
- m-3: docs that overclaim canonicality for the two deferred rules.
- m-4: missing corpus vectors for spec-listed refusals.
