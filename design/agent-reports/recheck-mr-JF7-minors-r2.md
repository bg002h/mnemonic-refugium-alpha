C=0 I=0 M=4 N=3

Re-check r2 of the JF7 Minors re-check r1 fold: b81ed09b..0816fb59 (RED 5030c5dd, GREEN c653502e, docs f6efca13, fold report 0816fb59) and toolkit f7f9a0f4. Reviewer: independent, adversarial, read-only. Built at 0816fb59 in `/scratch/code/shibboleth/review-target-jf7-r2`. Probes were throwaway test files, now deleted. RED was built from `git archive 5030c5dd` in a separate directory, now deleted.

## Critical

None.

## Important

None. I-1 and I-2 are done as ruled. No path found where `mr` offers or confirms a record whose fingerprint it supplied (see Verified).

## Minor

**M-1. E57, the `number` doc comment and the fold report say a signed number keeps "invalid digit". The binary and the repo's own re-pinned row disagree.**
- Files: `design/SPEC_ERRATA_mr_v0_1.md:11541` ("a number with stray whitespace or a sign keeps clap's 'invalid digit'"), `:11660` ("a whitespace-padded or signed number keeps clap's 'invalid digit'"), and `crates/mr-cli/src/common.rs:373-374`.
- The code tests `s.parse::<i128>()`, which accepts a sign. Probed on the built `mr`:
  - `address … --index=-5` gives `not in 0 … 2,147,483,647 (an address index is an unhardened BIP 32 index)`;
  - `--index=+4294967296` gives the same range text;
  - `--index=+5` is accepted.
- `m13a_fold_r7_not_echoed_signed_padded` (re-pinned in this fold) asserts the range text for `+4294967296`. The manual says "however it was typed (a leading `+` or zeros included)", which is right.
- Only the whitespace half of the sentence is true (`--index=" 5"` gives "invalid digit").
- Scenario: a maintainer reads E57, writes a row expecting `-5` to give "invalid digit", and it fails; or a doc change follows E57 and contradicts the manual.
- Fix: drop "or a sign" in all three places.

**M-2. The M-1 extra-plate note still accuses right plates when a seed-filled seat is covered by something other than a plate or record.**
- File: `crates/mr-codec/src/seating.rs:1658-1666`. `given` counts only an `agrees_with` that starts with `plate ` or `record `. `agrees_with` can also be "the card's xpub" or "seed n" (a seed given twice, `seating.rs:2146-2151`).
- Probe P5d: MULTI3, `--seeds` for seats 0, 1, 0 (seed A repeated), plates for seats 0 and 1, seat @2 missing.
  - Output: `plate 1 is seat @0's, which seed 1 fills too …` and `plate 2 is seat @1's, which seed 2 fills too …`.
  - Every seat has its right plate, the same shape the new row says gets no note.
- Probe P5f: MULTI3 keyed at @0, seeds for 0 and 1, plate 1 only.
  - Seat @0 is filled by the card, so it needs no plate, but the note still names plate 1 as the extra plate.
- On the coordinator's question:
  - The predicate cannot go silent on a wrong plate. A plate engraved from another seat's line carries that seat's key, so with that seat's right plate also given, the run stops first with "plate 1 and plate 3 carry the same key: the same key is given twice; drop one" (P5a, P5b; with a record, P5c).
  - A plate from an unrelated line agrees with no seed and was never noted, before or after.
  - So the predicate's only defect is these false firings. The refusal still refuses.
- Fix: count every `agrees_with` as covered, or at least "the card's xpub" and "seed n".

**M-3. Upper-case seed words typed without quotes are refused as a "placeholder" when one of them is a listed word, and the word is echoed.**
- Files: `crates/mr-codec/src/guard.rs:2795-2815` (list) and `crates/mr-cli/src/seat.rs:307-319` (seed guard).
- BIP-39 English holds `address`, `card`, `height`, `time`, `slot`, `index`, `network`, `file`, `path`, `plate` and `device`. This fold added `ADDRESS` and `CARD`; the rest were listed before.
- Probe P6: a valid 12-word mnemonic starting `address card time index …`:
  - unquoted in capitals gives `--seeds value 1: \`ADDRESS\` is a placeholder from \`mr\`'s printed text: put your seed's words or its ms1 plate, in quotes there`;
  - unquoted in lower case gives the correct "the shell split one seed's words; quote each seed's words as one value";
  - quoted in capitals reads.
- The value is refused either way, and the text's "in quotes" leads to the fix, so no valid value is lost.
- But the refusal names a real seed word as `mr`'s placeholder and prints it. The echo is secret-handling: it does not gate and goes in a follow-up.
- E57 Choice 2 (`SPEC_ERRATA_mr_v0_1.md:11593-11595`, "A real value can never be … a bare listed word") is false for seed words.
- Fix: apply the bare-word test only to a lone `--seeds` value with no other value beside it, or keep it out of the seed guard (no seed is one word); and amend Choice 2.

**M-4. The unquoted R7-7 form (a line copied from "seat @" on) still gets the seed-words text that I-2 removed for the labelled form.**
- File: `crates/mr-cli/src/keys.rs:589-603` matches only `seat` followed by `key:`.
- Probe P4c: plate 0, then the words of `seat @1 (letter B): origin path m/270028'/1'/1', xpub tpub…, fingerprint …` unquoted.
- Output: `--keys value 2: key 2: this value looks like seed words (1 word, not echoed): seeds go in --seeds …`.
- `mr` recognises this form when quoted (`seatkey::unlabelled_line`, R7-7), so a user who copies from "seat @" and forgets the quotes is told the line is seed words.
- This is outside the letter of the I-2 ruling ("`seat … key:`"), but it is the same misdirection. The refusal still refuses.
- Fix: also treat `seat` followed by `@<n>` as the start of a seat-key line.

## Nit

**N-1.** `crates/mr-codec/src/guard.rs:2788-2791` and E57 (`SPEC_ERRATA_mr_v0_1.md:11534`) say `CARD` is listed for `--sibling CARD`. But `--sibling CARD` is refused by `SiblingCard::parse_ref` (`common.rs:822-848`) as `a card argument looks like seed words (1 word, not echoed)`, and never reaches the placeholder guard (probe P7). `--sibling MR1_CARD` is named as a placeholder further on. The refusal holds; only the text differs from what the comment implies.

**N-2.** `crates/mr-codec/src/plates.rs:540-549`: any lone alphabetic token is "looks like seed words … seeds go in `--seeds`". That covers a bare fingerprint (`deadbeef`) and a stray codex32 group (`qpzr`) after a complete plate (probe P4f). Harmless, since it still refuses, but the advice is wrong for those.

**N-3.** M-5's row asserts only the co-signer's kit (bob). The heir's kit shares the branch (`kits.rs:2153`, `Role::Cosigner | Role::Heir`) but no row exercises it. E57 (`:11669`) claims both.

## Verified

- **Suite:** `cargo nextest run --locked --workspace` at 0816fb59: 3042 run, 3042 passed, 31 skipped (one capture). `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo fmt --check` exit 0.
- **RED (5030c5dd, built separately):**
  - jf7_items, m13a_fold_r6, m13a_fold_r7 and jf3_items: 174 run, 7 FAIL. Exactly the 7 rows the fold report lists.
  - Each failed at an own-feature assertion: r7_6 at the `dave` text; r7_16 at the check line; r1_8 at the refusal text; r1_14 at the plate lines; r1_11 at `E`; r1_22 at the `--index` range; r1_9 at `[FINGERPRINT/]`.
- **RED, masked assertions:** re-run with every assert made soft, to reach the assertions after each row's first failure. Every new assertion fails at RED for its own feature:
  - r7_6: "seat-key line", "quote it" and "no seed words" all fail.
  - r1_8: the feed-back assertions fail at RED, with the wrong kit's offered record being "confirmed by record" and "verify: passed". So the I-1 feed-back row can catch the hole it targets.
  - r1_14: both "fills too" assertions fail.
  - r1_11: every letter, `I`, ADDRESS, DESCRIPTOR, LEAD and MR1_CARD fail.
  - r1_22: index and padded fail.
  - r1_9 fails.
  - Guards that pass at RED, as they should: the real-value row, the u32 range for `--height`, and the one-plate note.
  - The GREEN version of r1_11 (LEAD setup fixed) also fails its LEAD assertion on RED source.
  - `jf7_r7_8` passes at RED, as the report says.
- **I-1 funds (probes P1 and P2 fed back every offered record):**
  - Keyed seat @0, with the same seed at @0 and @2 (same fingerprint), the right cut line of @0 bound `@2=`. The offered `@2=[fp/…/0']xpub0` is refused, "record 2 is at m/…/0', not at seat @2's path … bind it `@0=`". Bound `@0=` it confirms by the card's xpub.
  - OH keyed @1, line of @1 bound `@0=`: refused by the path check.
  - On a fingerprinted card without xpubs, `member` refuses the cut line with the FAULT_CUT text (P3). `create`/`upgrade` without `--no-fingerprints` pass `None` and refuse.
  - The only other print of "give it as the record" is `keys.rs:107`.
  - No path offers or confirms a record with an `mr`-supplied fingerprint, except the `00000000` form on a `--no-fingerprints` card, which is "filled" only (row r1_8's tail).
- **I-2:** the unquoted labelled line is named "start of a seat-key line … quote it whole" as the first value, after a plate, bound `@1=seat`, and with `Seat Key:` capitalised (P4a, b, d, e). `dave` and `Dave` give "looks like seed words (1 word, not echoed)".
- **M-1:** plate lines print before a seating refusal (P5d, P5e). In `verify`, the later refusals (`verify.rs:624`, `:649`) follow the success-path lines at `:565`.
- **M-3:**
  - Letters only in their own flag: `--height E` gives "invalid digit"; `--index=i` gives "invalid digit".
  - Real values pass: an upper-case card, ms1 plate and mk1 plates, and numbers.
  - A second `MR1_CARD` is caught; `--sibling MR1_CARD` is caught.
  - `--lead LEAD`, `--funded-address ADDRESS` and `--witness-descriptor DESCRIPTOR` are named.
- **M-4:** `--index 4294967296` gives the 2,147,483,647 range; `" 5"` and `" 1000000"` give "invalid digit"; `--height 4294967296` keeps the u32 range.
- **M-5:** bob's kit carries the check line.
- **M-6:** `^fn jf7_r7_` counts are dc1293bc 19, c22fd4bd 20, 5030c5dd 25 and 0816fb59 25, matching E57.
- **N-2 (r1):** `[m]` and `[m/]` say `[FINGERPRINT]`.
- **Re-pins:** `m13a_fold_r6` and `m13a_fold_r7` change only the `--index` range text, per flag. `jf3_ml` moves `qzqzqz` to the seed-words text and keeps the old text pinned with `qzqz1qz`. No assertion is weakened.
- **TRACE:**
  - All 25 `jf7_r7_` names appear once as `fn` and once as a table row; `jf7_r7_19_parentage_form_…` is also named once in prose.
  - Recomputed by script: 22 phase rows, each summing to its Rows. The columns sum to 99 / 767 / 125 / 521 / 226 / 213 / 415 = 2366, and new = 14. Both equal the Total row.
- **Manual (f7f9a0f4):**
  - Tokenised the added lines. No double-backtick span starts or ends in a backtick, and no bare `<x>` sits outside a code span. Triple-run and unclosed-span counts are unchanged against the parent (35 vs 35).
  - The quoted texts match the binary: FAULT_CUT, the unquoted-line refusal, the seed-words text, the note condition, the `--index` range, and the kit check line.
  - Exception: the E57 and `common.rs` "sign" clause (M-1), which the manual itself gets right.
- **Cleanup:** the worktree is clean. Probe tests, the RED source and target, and the scratch logs are deleted.
