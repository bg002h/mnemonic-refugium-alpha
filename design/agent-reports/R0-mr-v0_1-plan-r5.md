Verdict: 0 Critical, 0 Important, 6 Minor, 2 Nit

# R0 r5: `design/IMPLEMENTATION_PLAN_mr_v0_1.md` + `design/TRACE_mr_v0_1.md` at `254edfb`

Scope: the re-anchor from spec `764aba8` to `a3897e5` (PR #1 head, confirmed
by `git ls-remote`: `refs/pull/1/head = a3897e5`). This review covers what
moved: coverage of the spec diff, the phases whose inputs moved, and the
new external facts. Earlier rounds' findings are not re-litigated.

## 1. Coverage of the spec diff (scripted)

- `git diff -U0 764aba8 a3897e5 -- design/SPEC_refugium_mr1.md` adds 797
  lines, 620 of them in the body (after the L3–L934 status preamble, which
  TRACE rightly leaves untraced).
- **Paragraph-level check:** every body paragraph that contains an added
  line has at least one TRACE row whose `Line` falls in it. **0 uncovered
  paragraphs.**
- **Line-level check:** I listed added lines more than 6 lines below the
  nearest TRACE row in the same paragraph (42 groups) and read each one.
  Every group turned out to be one of three things: the continuation of a
  rule traced at the paragraph's opening line (for example L3164 "*Scope*"
  goes with `m10a_kit_c1_extra_plates_minted` and the L3149 rehearsal row;
  L3387 `MissingPubkey` goes with L3391 `m10a_seat_a0_fill_every_placeholder`;
  L2832 CJK exact match goes with L2825 `m10a_words_language_match`); a
  citation or provenance clause (r-numbers, ms-codec version notes, the
  source list of signers); or §9 Q20 / §9 Q26 closure text, which restates
  rules traced in §1a/§5c. No normative rule in the diff is untraced.
- **Quotes:** all 1,101 line-anchored rows were re-checked against
  `git show a3897e5:design/SPEC_refugium_mr1.md` (whitespace, backticks and
  `**` normalised; `…` elisions split). Every quote is found at or after
  its stated line. The 35 rows my first pass flagged were all artefacts of
  escaped `\|` and `\"` in the table.
- **Counts:** 1,102 rows (1,101 plus the plan-D4 lexer row). The per-phase
  counts, Kind totals (77/186/40/217/193/130/259) and gate totals (Q1 33,
  Q11 20, Q25 note 72, Q35 16) all recompute exactly. Every prefix begins
  with its phase's lower-case tag, and no row carries Q20. There are 13
  new flag rows (`--seed-language`/`--accept-seed-language` × create,
  upgrade, verify, member, address, export, plus `current --min-lead`),
  which matches the 6 synopses at L4896, L5311, L5384, L5464, L5515 and
  L5607.
- **Row diff against `fabcadf`:** 94 new prefixes (84 new rules plus split
  halves) and 5 renamed out (4 `m13b_create_*` became `m13a_*`, and
  `m4_hdr_vec_card_string_set` was split). No rule was lost.

## 2. Phases whose inputs moved

Checked against spec text: (a0) at L3356–L3393; extra plates on partly
keyed cards at L3177–L3208; keep-old-extra-plates at L2264 and L5264;
Q20 at L1037–L1141 and L6491; the seed-language rules at L1052–L1121 and
L2807–L2849; `current --min-lead` at L5568–L5590; the §7a step texts at
L6050–L6090.

- **M10a** holds (a0) (7 A/P/W rows), the keyed-card kit-builder vector, the
  fully and partially keyed extra-plate prints, the ms1 kinds, the language
  consent, the typed-word matcher and the recovery hint. None of these
  needs a verb. The verb halves are in M11 (`verify`/`member`/`address`),
  M12 (`export`), M13a and M13b. I found **no new forward dependency**.
- **M11** covers `current`'s three refusals (L5581, L5584, L5589) and
  `address --compromised`'s retired/row-paths text (L5545, L5548). Both
  match the plan's M11 bullet word for word.
- **M12**: export set-aside in (a0), the keyed-letter no-collision rule and
  the seating count all sit in M12, which is correct (they are export-only).
- **M13a/M13b**: the `create` prints (keep-old line "on every run",
  per-seed rehearsal line, non-English checklist lines, the `0x00`
  refusal) are in M13a. The `upgrade`-only `0x00` refusal and the
  partial-keyed vector are in M13b. The plan text matches the spec,
  including "every `create` and `upgrade` prints" (L2262, L5264).
- **M14**: the three new §7a rows and the plan's M14 bullet match
  L6050–L6090. That includes `current --slot S --lead <horizon> --min-lead M`
  for the short-window rerun and `--lead M --min-lead M` for "has ended".
- **M9**: `m9_guard_set_end_override_print` matches L2349.
- **M2/M6**: the split halves land correctly (string layer vs payload).

## 3. External facts, checked against authoritative sources

| Fact the plan relies on | Source checked | Result |
|---|---|---|
| bip39 has an `all-languages` feature enabling all 9 non-English lists | `bip39-2.2.2/Cargo.toml` (registry source; also the version in descriptor-mnemonic's and mnemonic-secret's `Cargo.lock`) | **true**; also true in 2.3.0 and 3.0.0 |
| bip39 NFKD behaviour | `lib.rs` 2.2.2: `parse_in`/`parse` NFKD-normalise the input (`normalize_utf8_cow`); `to_seed` NFKD-normalises the passphrase; `to_seed_normalized` hashes `self.words()` (the list's canonical words) joined by `' '` (`pbkdf2.rs:61`) | matches spec L1082–L1086 (U+0020-joined NFKD sentence, NFKD passphrase). All 10 crate wordlists equal the `bitcoin/bips` `bip-0039/*.txt` files byte for byte, and both are already NFKD |
| Spec rule reproduces reference seeds | trezor `python-mnemonic/vectors.json` (linked from BIP-39 §Test vectors; now has 24 vectors per language, Spanish included) | **240/240** vectors across all 10 languages reproduce with entropy → list words → U+0020 join → NFKD → PBKDF2("mnemonic"+NFKD("TREZOR")). The Japanese and Spanish vectors therefore have an authoritative oracle |
| 1,275 words shared by simplified and traditional Chinese | `bip-0039/chinese_simplified.txt`, `chinese_traditional.txt` | **1,275**, every one at the **same index** (0 shared at different indices). So "same entropy spells the same sentence" is exactly "every word index lands in the shared set", as spec L3346 says |
| Latin-script accent-stripped words and 4-letter prefixes are unique per list | the 6 lists from `bitcoin/bips` | **true** for English, Spanish, French, Italian, Czech and Portuguese (2,048 distinct stripped words and 2,048 distinct stripped 4-prefixes each) |
| ms-codec 0.9.0 is the latest published; 0.10.0 unpublished | crates.io API | versions: 0.9.0, 0.8.0, …. The crate tarball matches the copy the recon read, byte for byte |
| `MNEM_LANGUAGE_NAMES` order | `ms-codec-0.9.0/src/consts.rs:56` | `english, japanese, korean, spanish, chinese-simplified, chinese-traditional, french, italian, czech, portuguese` |
| bip39 `Language` names/order | `bip39-2.2.2/src/language/mod.rs:31` | `English, SimplifiedChinese, TraditionalChinese, Czech, French, Italian, Japanese, Korean, Portuguese, Spanish`. The orders differ (D8 is right to map by name), and the **names differ in form** too (see m3) |
| ms-codec surface D8 uses | `lib.rs` re-exports `decode`, `inspect`, `InspectKind::{Entr,Mnem,Preimage,Unknown}`; `Error::{IsShareNotSingleString, UnexpectedStringLength, ReservedPrefixViolation, ReservedTagNotEmittedInV01, UnknownTag, MnemUnknownLanguage}` exist; `Mnem` payloads carry `Tag::ENTR` (`payload.rs:25`); `inspect` returns a report for any checksum-valid string, whatever its prefix or tag | **true**; bip39 is only a dev-dependency of ms-codec, so mr's own bip39 dependency and feature flag are what count |

## Findings

### Minor

**m1. M3 and M4 moved too, but the re-review list leaves them out.** The
status line and §6 step 2 list M2, M6, M9, M10a, M11, M12, M13a, M13b and
M14. Three things moved in M3's inputs. First, D11 changed:
`render_member` now "takes a **fully keyed** descriptor that mr assembles
first from the seated keys plus the card's Pubkeys TLV entries". Second,
`m3_eval_no_axis_e_ge1_refused` was relabelled D → P, which is
behaviour-relevant: the card is decodable and the verb refuses. Third, the
lexer row was relabelled D → P. M4 lost `m4_hdr_vec_card_string_set`, now
split into M2 and M6. **Fix:** add M3 and M4 to the list, or state that
they changed only in labels and API shape and give the one-line reason.
For M3, name the API: `render_member(fully_keyed_descriptor, e, s, …)`,
with M3's tests supplying the keys directly.

**m2. No stated route to a keyed card before `upgrade` exists.** Only
`upgrade` writes a Pubkeys TLV (spec L3178 "Pubkeys TLV (§7 `upgrade`)",
L5373), and the spec's keyed-card vectors (L3187–L3208) start from
"`upgrade` of a 2-of-3 md1 … keyed for `@0` only". The rows that use this
card sit in M10a (`m10a_seat_vec_a0_keyed_card`, the kit-builder
extras), M11 (`m11_verify_vec_*`, `m11_member_vec_a0_keyed_card`) and M12
(`m12_export_vec_a0_keyed_card`), all before M13b. The plan says only "at
the library level". **Fix:** in M10a, say the fixture is assembled
through the M4/M6 encoders, embedding md-codec's keyed md1 as P⁺ with its
Pubkeys TLV plus the header fields the vector implies. In M13b, add
(inside `m13b_upgrade_vec_partial_keyed_extras` or next to it) the check
that `upgrade` of the spec's md1 yields a card **byte-identical** to that
fixture. Otherwise the M10a–M12 vectors may pin a card that `upgrade`
never produces.

**m3. The Mnem→bip39 mapping test must cover all ten entries, not only
the two vectors.** bip39 2.2.2 `Language` has no `FromStr`, and its
`Display` is `Debug`, which gives `SimplifiedChinese` and
`TraditionalChinese`. ms-codec's names are `chinese-simplified` and
`chinese-traditional`, with the word order reversed. So a naive "by name"
mapping (lower-casing the Display name, say) breaks exactly the two
Chinese entries, and the spec's Japanese and Spanish vectors (bytes 1 and
3) never exercise them. **Fix:** D8(a) or M10a should pin a hand-written
10-entry table with a test over every byte 0…9. Better still, add one
`0x02` round-trip per language using `vectors.json`, which now has all
ten languages.

**m4. bip39's convenience parsers do not implement the spec's matcher;
say so before M10a codes it.** The plan's M10a bullet asks to "check
wordlist behaviour … before coding the matcher". The check is done
(table above), and the result has consequences the plan should record in
§1 or M10a:
- `Mnemonic::parse` / `language_of` pick a language without the checksum.
  They take the first word's list when that list has `unique_words()`,
  and otherwise return `AmbiguousLanguages`, for example on an all-shared
  Chinese sentence or on English/French overlaps. They also do no accent
  stripping and no prefix matching. The spec needs "the **one** list in
  which every word matches and the checksum holds" (L2836).
- `Language::words_by_prefix` in 2.2.2 returns only the first contiguous
  run of matches, so it misses matches in the unsorted lists (Spanish,
  French, Czech, Japanese, the Chinese pair). 2.3.0 deprecates it for that
  reason.
- `find_word` binary-searches English, Portuguese, Italian and Korean, so
  it wants NFKD canonical input.

  **Fix:** state that the matcher builds its own per-list index (stripped
  forms and 4-prefixes for the six Latin lists, exact NFKD for CJK). It
  then tries every list, keeps the ones where every word maps and the
  checksum holds, and derives through `Mnemonic::from_entropy_in(lang, e)`
  and `.to_seed(passphrase)`, never through `parse` or `words_by_prefix`.
  Record the verified facts (1,275 shared Chinese words, all at identical
  indices; Latin uniqueness; lists already NFKD; 240/240 trezor vectors)
  in §1 so the implementer does not re-derive them.

**m5. The plan puts `--try-seatings` in M10a, but its TRACE rows are in
M12.** M10a's bullet lists "`--try-seatings [K]` bound K! … covering
letter-collision and seed/plate disagreement seatings". TRACE assigns
those rules to M12 (`m12_export_try_seatings`,
`m12_export_flag_try_seatings`, and new at this anchor
`m12_export_seating_count_keyed_seat_excluded` and
`m12_export_keyed_letter_no_collision`). The implementer cannot tell
whether M10a must ship an enumeration API, with no rows to close it
against. **Fix:** move the phrase to M12, or say "M10a exposes the
enumeration API untested; its RED rows are M12's".

**m6. The plan names no M13b check for `upgrade`'s share of the joint
closing prints.** TRACE files every "`create` and `upgrade` print" in
M13a: the keep-old-extra-plates line (L2262 and L5264, "every `create`
and `upgrade`"), the per-seed `verify` rehearsal line, the fully and
partially keyed prints, and the non-English checklist lines. On the
`upgrade` side only the generic `m13b_upgrade_create_parity` remains.
**Fix:** in M13b, say the parity test asserts each of these prints on an
`upgrade` run, or add a golden `upgrade` closing-print row.

### Nit

**n1. Test-row prefixes overlap under nextest's substring match.**
`test(m9_guard_set_end)` also matches the new
`m9_guard_set_end_override_print`, and 13 older pairs overlap the same
way (for example `m9_guard_far_lock` ⊂ `…_tstar`/`_shift`/`_prints`, and
`m13b_upgrade_flag_hot` ⊂ `…_hot_child`/`_hot_on`/`_hot_cold_seed`). The
phase-close count "≥ TRACE rows" cannot catch a base row whose own test
is missing while a longer sibling exists. Suggest the phase-close script
checks each prefix separately against the set of test names, counting
tests that start with the prefix and are not claimed by a longer row
prefix.

**n2. Pin the bip39 version that was checked.** The plan names none.
descriptor-mnemonic's lock is at 2.2.2, and crates.io also has 2.3.0 and
3.0.0. The seed path (`to_seed_normalized`) and the wordlists are the
same in 3.0.0 and 2.3.0, and the `language/mod.rs` differences are the
prefix-helper fixes in m4. Record "bip39 2.2.2 (vendored), facts checked
there" in §1 so a later bump re-runs the check.

## Not findings (checked and fine)

- D8's ms-codec pin `"0.9"` (a registry dependency, MSRV 1.85) is
  consistent with spec L1041 "0.9.0 or later".
- D11's "fully keyed descriptor" matches L3389–L3392 (`MissingPubkey`
  otherwise).
- §2's Needs column still holds: no new row needs a later phase.
- The M11, M13a and M14 text for `--min-lead` matches L5581–L5590 and
  L6050–L6078.
- The M10a C1 text matches the keyed-seat exception (L3177–L3186),
  including "0 kit mk1 plates + 2 extra plates".
- The §5 Q20 row ("gates nothing") matches TRACE (0 rows with Q20).
