C=0 I=1 M=2 N=1

One Important finding: the length the refusals report counts the separators the user typed, so it can't be compared with the kit's card length. Everything else in item (c), the card length line and the kit digest lines, matches spec PR 55.

## Critical
None.

## Important
**I-1. The checksum and `repair` refusals count separators, so the number they report doesn't match the card length on the kit.**
- **Where:** `crates/mr-cli/src/common.rs` `refused_length` (~L205-217), which counts `strings.get(index).map(|s| s.trim().chars().count())`.
- **Why it's wrong:** `codex32::parse` drops spaces and hyphens inside a string (`strip_separators`). `card_strings` also joins unquoted groups typed after an `mr1` start into one string with spaces. So a user who types the string in groups, as engraved, gets a count that includes the separators.
- **Reproduced on the built binary:**
  - Chunk 0 of the 3of5-2heirs card is 85 characters (kit: "in 2 chunks: 1 of 85 and 1 of 83"). I dropped one character, which leaves 84, and typed it in groups of 4.
  - `mr decode` says "the string has 104 characters … compare them with 104, and with the card length on your kit notes' digest line".
  - `mr repair` says "the string has 104 characters".
  - With hyphens between the groups the count is 105.
  - The user compares 104 with the kit's 85 and concludes about 19 extra characters, when one is missing.
- **Scope:** the counting predates this PR (E56). PR 55 makes it worse: it now tells the user to compare <N> with the kit's length, and adds the same count to `repair`, which is new.
- **Fix:** count `mr_codec::codex32::strip_separators(s).chars().count()`, the characters the codeword reads. Add a test where the dropped-character string is typed in groups, and mention it in the manual's Checksums row.

## Minor
**M-1. No codec vector pins the digest line with the length.**
- The `mr-codec` kit vectors (e.g. `tests/vectors/m10a_kit_vec_roles_basic.json`, `m10a_c1_vec_creator_ABH.json`, `m10a_hot_vec_*`) still carry the digest line without the length, because `corpus_m10a::with_card` leaves `card_length: None`.
- The spec's build note says to re-pin "every kit-notes snapshot and vector that carries a digest line". Only the CLI snapshots were re-pinned.
- So the vectors pin only the "kit written before this" form. The form every run now writes is pinned only through CLI snapshots and tests.
- **Fix:** add an optional `card_length` (or the card strings) to the kit-case manifest, pin at least one vector with it, and check the length in one vector of each form (every-kit and executor).

**M-2. The new oracle can't catch a bug in `card_length_words`.**
- `KitCard::card_length` is an `Option` that defaults to `None` (`kits.rs` L674, L841). A future caller of `build_kits` can drop the length without any test failing. Today the only call is `create.rs` L2773, so nothing is wrong now.
- The test helper `length_words` (`crates/mr-cli/tests/jf6_items.rs` ~L4205) re-implements the same run-length logic, so it only catches drift if the two disagree.
- The literal snapshot values (`168 … 1 of 85 and 1 of 83`, `5,803 … 60 of 96 and 1 of 43`, `320 … 4 of 80`, `362 … 3 of 91 and 1 of 89`) do pin the real output, so this is acceptable. A unit test of `card_length_words` with literal inputs (1 string, 2 runs, 1 run of 4, more than 999 total) would make it independent.

## Nit
**N-1. I could not check the manual's `upgrade` example length.** `45-mr.md` L2662 shows "card length: 78 characters, `mr1` included, in 1 string" for `upgrade`. No snapshot or test pins an upgrade length, and the test (`jf6_s55_3_upgrade_…`) checks the line against its own strings only. If it is meant as real output, pin an upgrade length or mark it as an example.

## Outside my area (seen, not reviewed)
- `repair.rs` `card_check`: the `if truncated { … PRE_RELEASE_REMINT … }` branch was removed. I assume this is item 7 (the truncated purpose in every verb); the item-7 reviewer should confirm the truncated card's warning text in `repair`.

## Verified
- **Formula:** `card_length_words` (`kits.rs` L2501) gives "<n> characters, `mr1` included, in 1 string" or "… in <k> chunks: <runs>". It groups digits with `tip::fmt_int` (5,803), counts runs in chunk order (at most two from `chunk_sizes`, shown as "4 of 80" when all chunks are equal), and joins them with `and_list`. That matches spec §3 *Card length*.
- **Matches the plate:** the count is the sum of the exact strings `create` prints under "card:", `mr1` included in each chunk, with no headers or separators. In the 3of5 snapshot the printed strings are 85 and 83 characters, matching "1 of 85 and 1 of 83".
- **Placement:** the line is printed just before "set id:" (`create.rs` L2888). It is computed once from `strings` (L2589), and the same `strings` are printed and set into `kc` (L2773).
- **Every kit gets it:** `digest_line` is called from exactly one place (`kit_notes`, `kits.rs` L2095), and `build_kits` is called from exactly one place in the CLI (`create.rs` L2774, in `run_numbered`). `upgrade` uses the same function, so every role and heir mode in both `create` and `upgrade` gets the suffix on both forms (every-kit and executor). I found no route that writes a digest line without it.
- **Not on the bag label:** the sealed heir's bag label (`kits.rs` ~L2545) doesn't carry the length, as the spec requires.
- **Re-pinned files changed only the intended lines:**
  - The 11 snapshots each change exactly the "card length" line and their one kit digest line.
  - `m13a_create_guard.rs` changes only the two length assertions plus the executor and kept digest strings.
  - `pr37_build_readings.rs` changes only the digest-line string.
  - No other snapshot carries "card length", and no stale "symbols in" text is left in the source, tests or manual.
- **Tests pass:** all six `jf6_s55_3_*` tests pass on the current test binary.
- **Manual matches the binary:** the create length examples (L1521), the executor and every-kit digest lines (L2174-2178), the checksum refusal row (L31) and the `repair` addition match the binary's wording.
- **Clean-up:** scratch files removed; the tree is clean.
