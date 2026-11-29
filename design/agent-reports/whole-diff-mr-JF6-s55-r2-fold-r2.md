C=0 I=1 M=0 N=1

Re-check of the fold a311b091..1793ebef (187872ac RED, de298dfa GREEN, 1793ebef E56 shas), against `whole-diff-mr-JF6-s55-r2-fold-r1.md`. Tree: detached 1793ebef. No code was edited. Probe trees and extra build dirs were removed.

## Critical

None.

## Important

**I-1. The new FOLLOWUP describes a split that a valid card cannot trigger, and its "1 in 32,768" figure is false.**
- Where: design/FOLLOWUPS.md:837 (heading) and :841 ("A string typed in groups whose data has a group beginning `mr1` (about 1 in 32,768 per group) is split there"). E56 (SPEC_ERRATA_mr_v0_1.md:11313) files N-3 there.
- Evidence: the data alphabet is `qpzry9x8gf2tvdw0s3jn54khce6mua7l` (crates/mr-codec/src/codex32.rs:33). It has no `1`, in either case. So no group of a card's data can begin `mr1`. The figure 32,768 = 32^3 assumes that `1` is a data symbol. The r1 report's N-3 already said it was "not demonstrated", and the fold copied the claim without checking it against the alphabet.
- Scenario: someone burning down the ownerless residue spends a fix cycle on a split that cannot happen. Or a reader concludes that grouped `--card` values fail about once in 32,768 groups. The only real trigger is a typo: the user types `1` for `l` straight after `mr` at the start of a group. That string is already invalid, so the only effect is which strings the refusal names.
- Fix: reword the entry to describe that typo case, or close it as not a defect. Either way, drop the probability.

## Minor

None.

## Nit

**N-1. With only another other-network key's note left, the head says "of this set".**
- Where: crates/mr-cli/src/seat.rs:561-565.
- Probe: plate 1 (seed A) and plate 2 (seed B, a different key) are both at m/270028'/0'/32'. Output: "seat @0, letter A: no seed and no plate of this set given; plate 1 at m/270028'/0'/32' is this seat's path on mainnet: … (plate 2 at m/270028'/0'/32' is this seat's path on mainnet: …)".
- Plate 2 is this set's key on the other network, so "of this set" fits it loosely. The library's rule (notes non-empty, error.rs:3526) gives the same word, so this is consistent with E56's claim.
- The case is contrived: two different keys at one seat's other-coin path.

## Verified

1. **M-1 filter (seat.rs:539-548).** Probed at a HEAD build with `address`, `member` and `verify` each. The fixture was `both_earlier`, `round1` and `plate_nb`, plus the variants below.
   - The head and the library note share their text. Both are `format!("{} at {} is this seat's path", k.label(), plates::show_path(&k.path))` (seating.rs:3784, same `mr_codec::plates` functions). The library note is that text plus " " plus the remedy. The CLI's `k` is the first stray key, in input order, at this seat's other-coin path. The library emits its note for the same key: `stray` and the library's `!paths.contains` have the same membership.
   - base (p0, p1, odd): the sentence appears once. The head is "of this set". Plate 1's earlier-set note and seat @1's tail are kept.
   - odd alone, and odd with this set's p1 (the jf6_r6_3 shape): "no seed and no plate given", with no parenthesis. The old duplicate is gone. The jf6_r6_3 rows pass.
   - p0 + odd; odd given first (odd, p0, p1): "of this set". Only the earlier-set note is kept, and the lead is intact.
   - Two odd keys, one at each seat's other path: seat @0's repeat is dropped. Seat @1's other-network note stays in the "missing too" tail.
   - The same key twice at one path is refused earlier ("carry the same key"), so the filter is never reached.
   - 12+ keys: plate 1 is the odd key, plates 2 to 11 are later-set plates of seat @0, and plate 12 is a different key at the same other-coin path. "plate 12 at m/270028'/0'/32' is this seat's path …" is kept. Only plate 1's repeat is dropped. "plate 12 at" cannot start with "plate 1 at" (the next character is `2`, not a space). With p0 first, the head is plate 2 and "plate 12 …" is still kept.
   - `export` does not go through this rewrite. It prints its own warnings, so it is unaffected.
2. **N-2.** "of this set" appears exactly when another note remains, in every probe above. That matches seat_missing_text's rule (error.rs:3526-3530) for the same notes. A lone repeated note gives "no seed and no plate given", unchanged from a311b091 apart from the dropped duplicate parenthesis.
3. **M-2 differential.** Built a311b091 in a separate target dir and diffed against HEAD: 15 values, each given as `export --card` and as `create --sibling`, plus the positional card.
   - Changed, now "the string has 0 symbols after mr1", the same as the positional card for the same text: `mr1-`, `mr1 -`, `MR1-`, `mr1--`, ` mr1- `, `mr1-<TAB>`, `mr1- mr1-` ("string 0: …"), `mr1- <valid>` ("string 0: …") and `<valid> mr1-` ("string 1 (strings count from 0 …): …").
   - Unchanged, still "`mr1` alone", the same as the positional card: `mr1 `, `mr1`, `mr1 mr1`, `<valid> mr1` and `mr1 <valid>`.
   - `-mr1` is exit 2 at both commits (clap).
   - No value reads worse than at a311b091 or than the positional card.
4. **RED on 187872ac.** Built in a fresh target dir.
   - f_m1 failed on the count assert: "left: 2, right: 1", the duplicated sentence.
   - f_m2 failed: "missing \"the string has 0 symbols after mr1\"", with the output "card 2: string 0 is `mr1` alone …".
   - The `--sibling` half of f_m2 was not reached at RED. The a311b091 probe shows it would have failed: "`--sibling` value 1: string 0 is `mr1` alone …".
   - r1_d_m2 still passed at RED on its old wording. It is re-pinned at GREEN.
5. **TRACE, by script.**
   - Every row of "Counts per phase" (20 phases): D..A sums to Rows.
   - The columns sum to 2341 / 99 / 742 / 125 / 521 / 226 / 213 / 415 / 14, which equals the Total row.
   - Each new name appears once as a `fn` and once as a TRACE Test cell, and nowhere else.
   - TRACE test rows matching `jf6_*`: 200 at a311b091, 202 at HEAD.
6. **E56, FOLLOWUPS and the jf4 comment.**
   - `a4e761a`, `76df2b4` and `3958b9a` resolve to the RED, GREEN and speedup commits. `76df2b4` touches no corpus or jf4 file, so I-1 of r1 is fixed.
   - `187872a` is RED, and "GREEN the commit after it" (de298dfa) is accurate.
   - Run alone at HEAD, jf4 calls took 0.412 s and history imports took 6.662 s. That matches "0.4 s and 6.7 s" and "the `--history` run is the slower one". The "full-suite run" attribution of 26 to 29 s was not re-measured.
   - The quoted texts match the binary.
   - The added lines contain no double-backtick span, `$(`, heredoc or `<placeholder>`.
   - FOLLOWUPS' "--sibling/--bundle-card through card_value_strings" is right: sibling.rs:498 `read_one` serves both flags. Its alphabet claim is wrong (I-1).
7. **m13a bans.** No hit in the added src lines.
8. **Tests.** At HEAD, `jf6_items`: 183 passed, 0 failed (one capture).
