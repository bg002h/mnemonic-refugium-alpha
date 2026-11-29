C=0 I=0 M=1 N=1

# Whole-diff re-check, JF6 A+B review fold (fold-ab r3)

Delta `27b26dea..43df6e51` (one commit), plus toolkit `9f4d0476`. Read-only. All three r2 findings are resolved. Every behaviour sentence in E56 and in the manual matches the binary on its stated repro. The one Minor is a summary verb in E56 Gap 2 that does not fit its own string-2 example. The figures quoted beside it are correct.

## Critical

None.

## Important

None.

## Minor

**M-1. E56 Gap 2 says "the string stands alone", which is wrong for the string-2 case it then cites.**
- Location: `design/SPEC_ERRATA_mr_v0_1.md:11364-11370`.
- Scenario: in a 4-string plate, delete the character at 6 (or 5, 7, 8 or 9) of string 2, then give the strings unquoted.
  - The damaged string 2 does not stand alone. It joins string 1, which verifies and so names its set, and key 1 reads `string 2 of 2`. Strings 3 and 4 are the ones left out.
  - So the trusted bad header stops the plate *at* that string; it does not isolate it.
- The concrete outputs in the same sentence ("string 2 of 2" for "of 4", and "string 1 of 1" for "of 2") are correct, and the manual's wording ("leaving out the plate's own") is accurate. That is why this is Minor and not a false claim about the counts.
- Fix: "so the plate's later strings are not joined to it".

## Nit

**N-1. The JF6 "What" cell in TRACE was not extended.** `design/TRACE_mr_v0_1.md:4535` still ends "A+B review fold and its review r1 fold", although the 174th row comes from the review r2 fold. Counts are right.

## Verified

- **Probe method.** I ran `git archive 43df6e51` into the target dir and appended throwaway tests to that copy's `jf6_items.rs`, using Fx, OH6, plate, bump, drop_at, words_of and long_plate. They run `verify --network testnet --keys` in groups of 0, 1 and 2, plus quoted where relevant. They print the "string j of n" line, the exit code, and the header as `keys.rs::header` reads it (the same ALPHABET lookup and `StringLayerHeader::from_5bit_symbols`).
- **Gap 1 (E56 11360-11363): true.**
  - Repro: `drop_at(A.s1, at)` for each `at` in 3..=9, followed by B.s2, or by B.s2 then B.s1.
  - All 42 runs read `key 1, string 1 of 2` and exit 1.
  - The header is unreadable (None) at 3 and 4, and reads `total_chunks: 1` at 5..9. That matches "unreadable, or reading as no possible chunk", and the existing "deletions at 5 to 9 read '1 chunk'".
- **Gap 2, own string 2 (E56 11364-11368): true where the header turns plausible.**
  - Repro: bump at h, then at 30, 40, 50 and 60, with h in 3..=9, followed by A.s2.
  - h=5..9: the header reads as a chunk of another set (for example h=8 gives set 89310, 2 chunks, index 0). Unquoted, groups 1 and 2 read `string 1 of 1`; quoted reads `string 1 of 2`.
  - h=3 and 4: the header is unreadable, so the string joins and correctly reads "of 2". E56 conditions Gap 2 on "plausible", so it does not overclaim.
- **Gap 2, 4-string plate's string 2 (E56 11368-11370): true.**
  - Repro: `drop_at(s2, at)` for each `at` in 3..=12, then a valid plate.
  - at 6 and at 9: unquoted, groups 1 and 2 read `string 2 of 2`; quoted reads `string 2 of 4`. The same holds at 5, 7 and 8.
  - at 3, 4 and 10..12: "of 4", correct.
  - Every run exits 1.
- **Manual (`9f4d0476`): true.**
  - Header intact: "of 4" and "not drawn in". This is r2's verified set, and the r1 rows still pass.
  - Header damaged: the count "can be wrong, counting another plate's later chunk [Gap 1] or leaving out the plate's own [Gap 2], while the plate is still refused". Every probe exited 1.
- **M-2 figures: quoted correctly from r2.** r2 says "all 1,807 own-string cases read 'of 2'" and "Now 40 of those cases ... read 'of 1'". E56 11376-11382 says "about 40 of 1,807 ... read 'of 1' where the old rule read 'of 2'". E56 also states the trade as a trade.
- **M-1 row: it reaches the arm, and the mutation kills it.**
  - Position 4 of A.s1 is `p`, so the `assert_ne` holds. With `q` there, the header reads `Some(SingleString { version: 0 })`. After the bumps at 30, 40, 50 and 60 it still reads SingleString, and `decode_string` fails.
  - Through `joins_damaged`: not every piece verifies, `add=[1]`, and 1+1 is not more than 2, so the call reaches `Some(_) => false`.
  - The row passes as built. In the archive copy I flipped only the arm inside `fn joins_damaged` (a script asserted exactly one match inside that function's body; `starts_plate`'s arm at line 311 was untouched).
  - With the flip, the row fails: `groups of 0: ... key 1, string 1 of 2: the mk1 checksum does not verify`. Both r1 rows still pass under the mutation.
- **No single-string mk1 plate.** `mk_codec::KeyCard::new` with one stub encodes to 2 strings (Chunked, total 2) in every case I tried:
  - no fingerprint;
  - with a fingerprint;
  - path `m` with the master xpub.
  With zero stubs it returns `InvalidPolicyIdStubCount`. The claim holds for the test plate's descriptor and seed.
- **TRACE.** A script parsed the 22 rows of "Counts per phase":
  - Every row's D..A columns sum to its Rows.
  - The column sums are [2334, 99, 735, 125, 521, 226, 213, 415], equal to the Total row.
  - The new row name appears once as `fn` (`jf6_items.rs:5108`) and once in TRACE (`:4509`); its third mention is in E56.
  - `#[test]` count in `jf6_items.rs` went from 176 to 177 (+1, consistent with JF6 173 to 174).
- **Manual markup.** In the added lines of `9f4d0476` there is 1 double-backtick span, and it neither starts nor ends with a backtick. No `<placeholder>` appears in the added manual lines or in the added design lines of the delta.
- **Not done.** I did not re-run the full suite, clippy, fmt or rustdoc; the author's gate is settled. My probe copy, its build dir and the logs were removed, and `git status` in the worktree was clean before this report was written.
