# R0 r1 — phase RB plan (re-anchor `5a12acd` → `e69c7f1`)

Reviewer: independent R0 (plan correctness). Date: 2026-09-29.
Worktree `/home/claude/wt/mr-rb`, branch `rb-reanchor`. Author commits `5f05659` (merge) and `cc6c320` (RB docs).
Inputs read: `git diff 5a12acd e69c7f1 -- design/SPEC_refugium_mr1.md` (all of it); `git diff 5f05659 cc6c320 -- design/` (plan §3 RB and §15, TRACE, errata, FOLLOWUPS); code in `crates/mr-codec/src` and `tests/` at `cc6c320`.

**Verdict: NOT GREEN. 0 Critical, 2 Important, 7 Minor, 3 Nit.**

Both Importants are plan-text fixes. Neither needs a spec change or an owner ruling.

---

## What was checked, and holds

- **Spec file.** `design/SPEC_refugium_mr1.md` is byte-identical to `git show e69c7f1`.
- **TRACE mechanics (checked by script).**
  - 1,316 rows parsed and 1,311 active. No duplicate names.
  - All 1,304 quoted rows match at their cited line of `e69c7f1`, with 0 misses. 7 rows are marked `—`.
  - 51 rows were added against `5f05659`'s TRACE. By phase: M3 5, M4 2, M6 2, M8 14, M9 12, M10a 9, M11 3, M13a 1, M13b 3.
  - 3 rows are newly retired. No row vanished.
  - 19 rows are marked **RB (behaviour changes)** and 56 are marked *RB confirm*. Changed rows by phase: M1 1, M3 3, M8 2, M9 2, M10a 11. Confirm rows: M3 2, M4 2, M5 2, M6 1, M8 7, M9 5, M10a 37.
  - The stage totals reconcile with the plan: 37 new (4 + 15 + 10 + 8), 19 changed, 56 confirm, for 112 in total. The 7 new rows marked confirm account for 44 − 37.
  - Per-phase kinds and the gate totals (Q1 36, Q11 2, Q35 18; 54 gated rows) match the Counts table.
  - In the merged phases, no row outside the marked set changed its quote, kind or phase. The only other change is the Q11 gate dropped from 14 rows. The 10 unmarked rule-text changes are all in unbuilt phases (M11–M13b), as the log says.
- **Completeness against the spec diff.** Every build impact of PR 6 is traced:
  - Items (1)–(9), with (7) carried by `m8_chunk_vec_flag_clear_v15_refused`.
  - Status list (a)–(i) of PR 5.
  - The r43–r46 texts: the repeated placeholder as a §4 step (4) D rule, hash fragments, the E34 texts, the whole-policy display-only rule, the two-letter words text, "≈ 102.4 days", separators, and `verify` failing on a stub mismatch.
  - I found no spec change to merged code that is missing from the plan, except the untraced `00000000` rule (m-5), which the build already follows.
- **Stage semantics against spec text.**
  - The counting reading (§6 L6626–L6689): key 0/∞, hash ∞, lock rates 660/600/540, `and` = max, alternative = min, `thresh` = k-th smallest, `multi` = 0 with at least k keys and never split, wrappers pass through, ties go to script text order including a lock a row adds.
  - The quorum definition, and the linear read-once test with T = {0} ∪ lock values at 660 s (L6714–L6750).
  - "Within" and "under" are both closed. The template warning fires at 2016 and 2015 and not at 2017 (L6538–L6542, L6068–L6074).
  - Step (0) order and the "fewer than 8 data symbols" rule (L2961–L2968, L3107–L3112).
  - The set-rule order and naming (L2955–L2961).
  - Chunk version 15 and card version 7 (L2266–L2269, L2906, L2926–L2953).
  - `verify` fails on a stub mismatch with no override, except a surplus plate that is set aside (L2181–L2188, L7588–L7593). `verify`'s synopsis has no `--accept-stub-mismatch`.
- **E37.** The quotes at L4426 and L4668 are exact. The description of `kits.rs` `heir_tests` (L1127–L1184, per role) is accurate. The fix, all first-pass tests before any rerun, follows L4432–L4435.
- **External facts (plan §15), rechecked against source.**
  - BIP 388 `scripts/factcheck/sources/bip-0388.mediawiki`: L193 says pubkeys are pairwise distinct; L195 says `<M;N>` sets are disjoint for the same placeholder.
  - md-codec `validate.rs` `validate_placeholder_usage` checks only the order of first occurrences, so a repeated index passes. `tag.rs` has `Sha256`, `Hash160`, `Hash256` and `Ripemd160`.
  - miniscript `decode.rs` L113–L119 has the four hash terminals.
  - md-codec `chunk.rs` L394–L402 floors `(bits − 37) / 8` and never reads the rest.
  - Alphabet, by script: index 31 is `l`, index 30 is `7`, and indices 28–31 are `ua7l`.
- **The CI rustdoc gate** matches `.github/workflows/ci.yml` L73 and L78 exactly.
- **Confirm spot-checks (15).** 13 hold and 2 fail. The 2 failures are I-1 and I-2.
  - `m10a_bip85_child_ge16_all_taken_refused` holds: `bip85.rs:92`, where `16..16+4096` exclusive is indexes 16…4,111, matching L2104–L2106.
  - `m10a_c1_total_print` holds: `kits.rs:642` and `913` always print, including "+ 0".
  - `m10a_kitnote_digest` holds: `kits.rs:1296–1300` prints two lines, "set id", then the digest.
  - `m10a_kit_role_grammar` holds: `kits.rs:207` (the `,:#=` and whitespace check), `218` (`co-signer`) and `228` (`helper:`).
  - `m10a_bindings_invalid_refused` holds: `BindingRefused`.
  - `m10a_stub_mismatch_refused` holds: its test uses `Verify` only for records.
  - `m10a_hot_open_slot_warn` holds: `hot.rs:681`. Under hot-seat rules 3 and 4 the collapsed paths give v({hot}).
  - `m10a_kit_vec_heir_older2000_refused` holds.
  - `m9_cost_thresh_subsets` holds: `paths.rs` `thresh` with `collapse = false` gives one path per choice of exactly k subs.
  - `m8_chunk_pad_le7` holds.
  - `m8_chunk_symbol_pad_refused` holds: `parse_chunk` L257–L285 refuses 5–7 tail bits and a non-zero pad bit.
  - `m5_row_preset_id_unassigned_refused` and `m5_row_mask_layout` hold: layout unchanged.
  - `m8_chunk_split_reassemble` **fails** (I-1).
  - `m9_guard_readings_paths` **holds only if the 4,096 bound survives** (I-2).
- **RA whole-diff fold.** Findings m-1…m-6 and n-1…n-5 are all carried (n-4 is mis-scoped; see m-3).

---

## Important

### I-1. Stage B changes the asserted behaviour of M8 tests the plan calls confirm or leaves unmarked, and does not name the test oracle it must rewrite

Plan §3 RB says "Every other earlier row must still pass". Stage B's own items (6) and (9) break these tests:

- **`m8_chunk_split_reassemble` (marked *RB confirm*)** breaks in two places.
  - `tests/m8_chunks.rs:559–569` asserts `ChunkTooMany { given: n+1, count: n }` for `big + big[1]`. Under item (9) and spec L2955–L2958, a surplus string repeats an index, so the refusal becomes `ChunkDuplicate(1)`. The committed vector `m8_chunk_vec_too_many_refused` (L658) changes the same way.
  - The test's hand-framed "odd slicing" set (L640–L656) is built with `o::header_bits(0, true, …)`, which is chunk version 0. After item (1), that set is refused at `ChunkVersion(0)` in step (0), not `ChunkSizes`.
- **`m8_chunk_repair_index_gap` (unmarked)** asserts `ChunkMissing { missing: vec![0, 2], count: 4 }` and the text "lacks chunk 0, 2 of 4" (L1100–L1122). Item (9) names only the lowest missing index, so this assertion must change.
- **`m8_chunk_header_layout` (changed)** has a TRACE note that covers only version 15. The same test (L391–L416) also asserts three refusals that change:
  - `m8_chunk_vec_too_short_refused` is `ChunkTooShort(8)`, built from `chunk_string(&[0u8; 8])` in `corpus_m8.rs:305`. At 8 symbols it is no longer too short, and its all-zero header now reads version 0, so it becomes `ChunkVersion(0)`. The vector must be rebuilt at 7 symbols.
  - `m8_chunk_vec_count_one_refused` expects "string 0: the chunk header says the card has 1 chunk". That refusal leaves `ChunkHeader::read`, so this becomes a count mismatch at string 1.
  - `m8_chunk_vec_index_out_of_range_refused` moves to the set's index rule, after the id and count checks.
- **The independent test oracle** `tests/m8_common/mod.rs` must be rewritten, and the plan never mentions it.
  - It writes chunk version 0 (`frame`, L200–L211) and requires at least 45 bits in `parse` (L236–L240), which is 9 symbols.
  - `m8_chunk_count_canonical_refused` (confirm), `m8_chunk_split_reassemble` and the `m8_chunk_vec_chunked_card` check all compare the writer against `o::frame`.
  - Because the oracle is the independence guard, the plan should say it is rewritten from §3 *Chunked form*, not from the build.
- **Tests outside TRACE** that list the moved errors: `m8_chunk_corpus_refusal_kinds` (L1329–L1375: `ChunkCountOne`, `ChunkTooMany`, `ChunkMissing`, `LoneChunk`), `m8_props.rs:345–350` and `m8_chunk_form_diagnosed`.

**Fix:**
- Mark `m8_chunk_split_reassemble` and `m8_chunk_repair_index_gap` **RB (behaviour changes)**. That gives 21 changed and 54 confirm; the total stays 112.
- Extend `m8_chunk_header_layout`'s note to the three vectors above.
- Add to stage B's Code and Vectors: rewrite the `m8_common` oracle (version 15, 8-symbol minimum); regenerate `too_short` at 7 symbols; regenerate `count_one`, `index_out_of_range`, `too_many` and `index_gap` with their new refusals; update the non-TRACE error lists.
- Optionally add a rule for the reverse of "a RED row that passes at once": a confirm row that fails is reclassified in the stage commit, with the count unchanged.

### I-2. Stage C removes `TooManyPaths` and its work bound, but the spec keeps the 4,096-path bound for lock-set and cost paths

Stage C's Code says "`TooManyPaths` and its work bound go (`signer_paths` stays only for the lock-set comparisons it serves)". Both halves are wrong against the spec and the code:

- **The spec keeps the bound.** §6 L6622–L6625 says "More than 4,096 spending paths in one member is refused as a work bound". §7 L7486 cites the "4,096-path bound (§6)" for costing.
- **r43 M-8 removes only E29's refusal of a split `multi`** (L6664–L6667). TRACE's own log (L2014) says exactly that: "E29's `TooManyPaths` refusal goes".
- **A confirm row depends on the bound.** `m9_guard_readings_paths` (TRACE L1659, *RB confirm*) includes "the 4,096-path work bound".
- **The code shares the bound.** `check_count` (`paths.rs:197`) serves every enumeration: `tree_paths`, `subset_paths` and `signer_paths`.
- **`signer_paths` is misdescribed.** It is the split-multi enumerator (`split_multi: true`), behind `member_subset_paths`, which the six key-set callers in `kits.rs` use (L669, L748, L1140, L1232, L1566, L1608). It serves no lock-set comparison. Those comparisons use `tree_paths`/`member_paths`.
- **Ordering hazard.** Stage C runs before stage D moves those `kits.rs` callers to v(S). The two retired `m10a_signer_paths_*` tests are not assigned to a stage. If C removes the split-multi bound first, C's GREEN, which runs every earlier row, either still carries the retired tests or leaves the M10a key-set tests enumerating unbounded C(n, k).

**Fix:** reword stage C:
- The split-multi enumerator (`split_multi`, `signer_paths`, `member_subset_paths`) and its binomial pre-check go once stage D has moved every key-set caller to v(S). Delete them in stage D, together with the two retired `m10a_signer_paths_*` tests.
- `TooManyPaths` and `MAX_PATHS` **stay** for `tree_paths` and `subset_paths` (§6 L6623, §7 L7486).
- `m9_paths_counting_multi_not_enumerated` pins that v(S) never enumerates.

---

## Minor

- **m-1. `verify`'s stub failure reuses a message that names flags `verify` lacks.** `SeatVerb::Verify` "joins the refusing verbs" (stage D). But `Error::StubMismatch`'s text (`m10a_seating.rs:216–221`) says "pass `--accept-stub-mismatch` … or confirm the keys with `--funded-address`", and `verify` has neither. The spec's reason is "re-mint that plate before engraving" (L7588–L7589). **Fix:** pin a `verify` form of the failure (or a variant), say that `accept` and `witness` do not apply to `Verify`, and assert the text in `m10a_stub_mismatch_verify_fails`.
- **m-2. The version-7 error on a single string is under-pinned.** Item (2) says "with its own error … (the build's `LoneChunk` naming can serve it)". The spec rule (L2950–L2953, L3113) applies to **every** single string whose version is 7, at the version read, from `card::decode_string` too. Today `LoneChunk { index, count }` exists only in `decode_strings`' fallback, and only when `read_chunk` succeeds. **Fix:** the header reader, given `PayloadForm::Single`, returns the new error at the version field. `decode_strings` may enrich it with the index and count when the string also reads as a chunk. `m4_hdr_vec_version7_single_refused` asserts the `decode_string` refusal.
- **m-3. RA whole-diff n-4 is attached to the wrong error.**
  - The "written in 0 chunks as []" text is `ChunkSizes` (`error.rs:1841`), a **decode** refusal.
  - It is unreachable, because the string layer caps a chunk at 80 data symbols, so at most 45 bytes, and the count at 64, so total ≤ 2,880 bytes and the canonical count ≤ 64.
  - The `create`/`upgrade` capacity refusal (item (3), M13a/M13b) is `ChunkCountOverMax` from `frame` (`error.rs:1635–1644`).
  - **Fix:** either record n-4 as unreachable and add a debug assertion, or give `ChunkSizes` the guard, and keep the capacity print on `ChunkCountOverMax`.
- **m-4. Stage C's `guard.rs` text names a change that is not there.** It says "`Tie::Strict` goes from every threshold test (`hot.rs` `Tie` … the other caller)". `Tie` lives in `hot.rs`, and its only `Strict` use is `hot.rs:641` (stage D). `guard.rs`'s template warning uses its own strict `<` at L1857 (blocks) and L1859 (time, `512·v < 2016·660`). **Fix:** stage C changes those two comparisons to `≤`; stage D deletes `Tie::Strict`.
- **m-5. The spec's `00000000` record-fingerprint rule has no TRACE row.** §2 L2209 says "A record whose origin fingerprint is `00000000` carries that fingerprint, not none (*default*, E29)"; this is E29's bullet at errata L1173, folded by PR 5. The build conforms: `plates.rs` record parsing gives `fingerprint: Some(fingerprint)`. But no row or test pins it. **Fix:** add an *RB confirm* row (M10a) with a test. Also scan E29's other bullets against the 33 E29 confirm rows for any other folded default without a row.
- **m-6. E37 leaves the order inside the first pass unstated.** The plan says "every heir's every-seat rule and test without `hot`, then every rerun". It does not say whether the first pass runs per role (every-seat then spends-today for each role) or per check (every-seat over all roles, then spends-today over all roles). E37's suggested fold says "each over **every** heir role", which is per check, and the spec's list at L4667–L4668 reads per check. Both refusals have no override, so this changes only which refusal is reported, but it is still role-order dependent. **Fix:** pin per check in stage D and E37, and make `m10a_kit_heir_tests_all_before_rerun` assert it with a two-heir, role-swapped pair.
- **m-7. The reserved card version is tied to a width that is still open.** Item (2) adds "a constant beside the card version". Spec L2929–L2941 makes the reserved set depend on Q1's width w: at w ≥ 3 it is every value whose top three bits are `111`, and the choice is an open owner question. **Fix:** derive the reserved set from `PROVISIONAL_VERSION_BITS`, or add a test asserting that `PROVISIONAL_VERSION_BITS == 3` gives exactly {7}, so a Q1 change fails loudly.

## Nit

- **n-1.** Stage B's Vectors say "every committed chunk set is regenerated". Name the chunk sets outside M8 as well: the five framed M6 vectors (`m6_pay_vec_f217_decode`, `_tlv_0x00_refused`, `_tlv_closed_set`, `_total_bits_cap_refused`, `_units_gt16_refused`, which today begin `mr1p`) and `m7_id_vec_chunked_form`. Their decode results are unchanged.
- **n-2.** Stage C's v(S) list omits the descriptor layer (L6640–L6643): `wsh`/`sh` pass through; `wpkh`/`pkh` and a key-path-only `tr()` are a key; an unspendable `tr()` internal key is ∞; the key path and the leaves are alternatives.
- **n-3.** Stage B's Code list numbers (1), (2), (4), (5), (6), (8), (9). Item (3) appears only inside n-4's sentence and item (7) only in the vectors. List all nine, even as "(3) M13a/M13b" and "(7) vector only", so the mapping to PR 6's items is one to one.

---

## Summary of fixes

1. **I-1:**
   - Reclassify `m8_chunk_split_reassemble` and `m8_chunk_repair_index_gap` as changed (21 changed, 54 confirm, 112 in total).
   - Extend `m8_chunk_header_layout`'s note.
   - Name the `m8_common` oracle rewrite and the regenerated M8 refusal vectors (too-short at 7 symbols).
2. **I-2:**
   - Keep `TooManyPaths` and `MAX_PATHS` for lock-set and cost enumeration.
   - Remove only the split-multi enumerator, in stage D after its callers move, together with the two retired tests.
   - Correct the `signer_paths` description.
3. **m-1 … m-7, n-1 … n-3** as stated.

GREEN at r2 needs I-1 and I-2 folded. The Minors may be folded or recorded with a reason.
