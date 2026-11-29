C=0 I=2 M=6 N=2

Recheck of the JF7 Minors batch (R7-6 to R7-22), diff dfd61e7a..fcec449c, plus toolkit manual cb197ef4. Reviewer: independent, adversarial. Built at fcec449c; probes were run on the built `mr` through throwaway test files, which are deleted.

## Critical

None.

## Important

**I-1. R7-8 can bind a wrong xpub as "confirmed" on a card with fingerprints but no xpubs.**
- Files: `crates/mr-codec/src/seatkey.rs:121-129` (the fingerprint comes from `card_fps` in place of the line's own); `crates/mr-cli/src/seat.rs:143-155` (`card_fingerprints`); `crates/mr-cli/src/keys.rs:100-110`.
- Scenario, probed on the built binary:
  - Card `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` has declared fingerprints and no Pubkeys TLV.
  - The user pastes a seat-key line for seat @1 from the wrong kit (a different seed, same path), cut before `, fingerprint`.
  - `mr verify CARD --keys PLATE0 "@1=<cut wrong line>"` exits 1 and prints `give it as the record "@1=[59ead534/270028'/1'/1']tpubDDYy…"`. `59ead534` is the card's declared fingerprint for seat @1, not the line's.
  - Pasting that record gives `record 2 → seat @1, sc:15c7-…` (the right key's check is `a31d-…`), `seat @1: confirmed by record 2`, `verify: passed`, exit 0.
- Before this change the offered record carried `00000000`, which `verify` refused. This is R7-1's open hole (a record with the card's fingerprint is confirmed whatever its xpub). R7-8 makes the tool print the matching fingerprint itself, so an operator slip (the wrong kit's line) becomes a pass. FIXLIST R7-8 "Expected" asked for the card's declared fingerprint, but it did not weigh R7-1.
- Not affected: a card with xpubs (A6: `the card carries its xpub and record 2 derives another`) and a `--no-fingerprints` card (A9: only "filled", with the "nothing ties" text).
- Test gap: `jf7_r7_8_…` (`jf7_items.rs:250`) only asserts that the offered text carries the card's fingerprint and not `00000000`. It never feeds the offered record back, so it passes while the wrong xpub is accepted.
- Fix options: land R7-1 first, or have R7-8 take the card's fingerprint only when the line's xpub can be checked against something.

**I-2. R7-6 "Expected" is unmet for the unquoted seat-key line and for `dave`.**
- FIXLIST R7-6: value 4 refused on its own, "`dave` as 'looks like seed words', the unquoted seat-key line as a seat-key line (quote it)".
- Probed, with two complete plates before the value:
  - Unquoted line: `--keys value 3: key 3: this value looks like seed words (1 word, not echoed)`. The value is the lone token `seat`. Nothing says "seat-key line" or "quote it".
  - `dave`: `neither an mk1 plate nor a [fingerprint/path]xpub record`, not "looks like seed words".
  - The same holds with grouped plates (B1, B2) and with `@1=` bound plates (B4).
- The main defect is fixed: the intact plate reads, and nothing damaged gets through. The refusal still refuses, but it names a seed-words problem for text the user knows is a seat-key line. FIXLIST calls this the likeliest way in.
- Test gap: `jf7_items.rs:211-231` asserts only `!contains("cannot be corrected")` and `!contains("key 2, string")` for the line case. It cannot fail on the unmet clause.
- Fix: recognise a value `seat` followed by `key:` as the start of an unquoted line (look ahead in `merged`), or say "if this is a seat-key line, quote it" in the 1-word refusal.

## Minor

**M-1. R7-14: the `verify` plate lines are not printed before the refusal, and the note fires on ordinary confirming plates.**
- FIXLIST Expected: "In `verify`, print the 'plate k → seat @j' lines before a refusal too."
- Probe G1 (MULTI card, `--seeds` for seats 0 and 1, plates 0 and 1, seat @2 missing) prints no plate lines.
- The new note then reads `plate 1 is seat @0's, which seed 1 fills too: seat @2's extra plate is labelled "seat @2, seed C"`, twice. These plates are the right plates, not wrong ones, so the note reads as an accusation.
- `seating.rs:1645-1658`: `seed_plate_notes` emits a note for every plate that agrees with a seed. It is not limited to a plate of the wrong seat.
- The information is in the note, so only the Expected clause is unmet and the text is noisy.

**M-2. The manual and E57 describe R7-8's no-fingerprints behaviour wrongly.**
- Manual `45-mr.md` (new text, "never given an invented `00000000`"), E57 R7-8 and Choice 3 say a cut line with no fingerprint to take is refused: "no card in the run, or a card made with `--no-fingerprints`".
- The binary on a `--no-fingerprints` card (probe A7) offers `give it as the record "@1=[00000000/270028'/1'/1']tpub…"`. `seat.rs:143-149` fills every seat with `00000000` there. That matches R7-9 and the test, but not the prose.
- Only "no card in the run" (`create` on a card with fingerprints) is refused.

**M-3. R7-11's placeholder list misses placeholders `mr` prints.**
- `mr` prints these bare in command lines:
  - `--height H --time T` (`create.rs:1727`, `export.rs:815`);
  - `--epoch E --slot S` (`common.rs:755`, `:767`, `:769`);
  - `--index I` (`uprun.rs:648`, `plates.rs:929`, `error.rs:3272`);
  - `ADDRESS`, `LEAD`, `DESCRIPTOR`.
- Probed: `--epoch E` and `--index I` give `invalid digit found in string`, the unrelated refusal R7-11 meant to remove.
- A second `MR1_CARD` value is not caught either: `verify MR1_CARD MR1_CARD` gives `string 0: a character is not in the codex32 alphabet`.
- E57 Choice 2 ("a placeholder `mr` never prints is not caught") and the manual's "any other word … that holds a `_`" understate this.
- No false refusal found:
  - uppercase ms1 plate in `--seeds`, uppercase mk1 plates, uppercase card (single value and several), and multi-word uppercase seeds all pass (D1, D2, D2b, C4);
  - numbers cannot start with a capital;
  - the card guard needs a lone value.
- Placeholder refusals confirmed on every flag listed: `--height`, `--time`, `--epoch`, `--slot`, `--index` in `member`, `address`, `export`, `current`, `create` and `upgrade`, plus `--seeds`, `--keys`, `@0=KEY_1`, and the card.

**M-4. The numeric range text is misleading.**
- `common.rs:370-385` (`number`) and `parse_index`.
- `address --index 4294967296` says `not in 0 … 4,294,967,295`, which implies 4,294,967,295 is accepted. That value is refused one step later with `0 … 2,147,483,647`.
- Any value with stray whitespace is called out of range: `--index "5 "` and `--height " 1000000"` both say `not in 0 … 4,294,967,295`. Before, clap said "invalid digit".
- The cause is `s.trim().parse::<i128>().is_ok()`, which treats a whitespace-padded number as in-range-but-too-big.

**M-5. R7-16 is partial for the kit notes.**
- `kits.rs:2152-2166` adds the "your own seat is confirmed only by your device record: export it from your signer at m/270028'/1'/1'…" note.
- FIXLIST Expected: the co-signer's and heir's kit notes carry the check line with `"THEIR_DEVICE_RECORD"`. In bob's kit (probe K) the note says where the record comes from, but the `mr verify … "THEIR_DEVICE_RECORD"` line appears only in the creator's block.
- The `verify` refusal half is done and its flow works: seed plus record gives "confirmed by record 3", with a real or `00000000` fingerprint (H2, H3).

## Nit

**N-1.** `jf6_items.rs:4968` has an unrelated comment edit ("said 86 for 69" to "85"); no assertion changed.

**N-2.** `[m/]` and `[m]` records get "write `[FINGERPRINT/]`" (R7-9, `plates.rs:691-707`); harmless.

## Process finding (counts toward M-6 below)

**M-6. E57 says the RED had 20 rows; it had 19.**
- E57 (`SPEC_ERRATA_mr_v0_1.md:11496`) says "20 rows … RED `dc1293bc`, every row failing for its own reason".
- `dc1293bc` has 19 `jf7_r7_` functions. `jf7_r7_19_parentage_form_warns…` was added at GREEN. TRACE L4367 says so; E57 does not.
- The RED version of R7-16's second half was a conditional assert (`if t.contains("is not confirmed")`), strengthened at GREEN. The R7-18 and R7-19 rows were also strengthened at GREEN.
- I ran the GREEN `jf7_items.rs` against the pre-fix source tree (dc1293bc `src`): 20 of 20 fail, each at an assertion about its own feature. No row fails for a setup reason.

## Verified

- Built fcec449c: `jf7_items`, `jf2`, `jf4`, `jf6` and `m11_verify` give 433/433 PASS under nextest `--locked`.
- RED run: dc1293bc as archived gives 19/19 FAIL. GREEN tests on the RED source give 20/20 FAIL at own-feature assertions.
- R7-6, damaged plates: a correctable-damaged last string, with or without a trailing word, is refused (B5, B6). A 6-error plate is "cannot be corrected" (B7). Grouped plates in groups of 4 and 5 and bound plates still read (B0, B10). The merge change cannot let a damaged plate through: a trailing word is always its own refused value, and only a string that verifies stops accepting groups.
- R7-12: a record at a card seat path still prints the ready `mk encode` line, in `member --for-spend` and `export` (E1, E2, E3). The 499' and later-set forms are covered by the row.
- R7-10: the character counts are right (`b` at index 3 gives character 4, `1` gives character 11, uppercase `B`, `é`, and a bad character inside grouped values). A valid uppercase plate and a dashed plate are not refused.
- R7-13, R7-15, R7-17 to R7-22: the rows pass. `address --index` 2147483647 passes; 2147483648 and 4294967295 exit 2 with the new text; `abc`, empty and `0x10` are clap errors.
- Re-pins: jf2, jf4, jf6, m11_verify and m10a_seating only change the expected text to the new texts, or strengthen. The `m10a_seating` `mk1notaplate` case moves from `PlateChecksum` to `PlateCharacter`. The unusable-length checksum refusal is still covered by `jf3_mm_unusable_length_is_the_checksum_refusal`. The pe snapshot differs only by the new typed-numbering clause. No assertion is weakened.
- Manual `45-mr.md` (cb197ef4): the new `` ``…`` `` spans are balanced. The multiset of triple-backtick runs and unclosed spans is unchanged against the old file (40 vs 40). There is no new bare `<x>` in prose; the new `<id>`, `<L>`, `<j>` and `<fp>` all sit inside code spans, including "set <id>'s seat".
- Manual and E57 texts match the binary for R7-6, 7, 10, 12, 13, 14, 17, 20, 21 and 22, apart from M-2.
- TRACE: the Counts-per-phase table sums by script (Rows 2361, D 99, P 762, W 125, O 521, F 226, V 213, A 415, new 14; the JF7 row 20/0/20). Each of the 20 `jf7_r7_` names appears exactly once as `fn` and once as a table row. One of them is also named in the section's prose (L4367, the "added at GREEN" note).
- The worktree is clean; probe files, the RED build and scratch logs are removed.
