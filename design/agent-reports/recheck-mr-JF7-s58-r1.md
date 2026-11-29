C=0 I=0 M=2 N=1

Reviewer: independent, read-only. Worktree `/scratch/code/shibboleth/mnemonic-refugium-recheck-s58` at 154fb4bc. Scope: merge fce45de5, spec PR 58 build (RED 69144728, GREEN b5454cde, docs 5d309183, report 154fb4bc), toolkit manual fffd4581.

## Critical

None.

## Important

None.

## Minor

M1. `mr repair mr1` (a lone `mr1`) takes the under-13 tail instead of keeping its own refusal.
- Where: `crates/mr-cli/src/repair.rs:35-38` calls `common::length_tail` on `TooFewSymbols`. `repair` has no lone-`mr1` check; that check sits only in `read_card_any_network` (`crates/mr-cli/src/common.rs:283-293`).
- Scenario: `mr repair mr1` prints "string 0: the string has 0 symbols after mr1; it needs at least the 13-symbol checksum; the string has 3 characters, `mr1` included, fewer than any card string has: ...". `mr decode mr1` prints "string 0 is `mr1` alone: ...". The brief says a lone `mr1` keeps its own refusal and `mr1-` gives N=3.
- Why Minor: before this build, `repair` gave the bare "0 symbols" line for `mr1`, so nothing regressed. The spec's "keeps its own refusal" can be read as covering only the readers. The new text is not harmful, since it tells the user to check that the whole string was given.
- Gap in the tests: the guard `jf7_s58_a_a_lone_mr1_keeps_its_own_refusal` runs only `decode`, so the `repair` behaviour is unpinned either way. Resolve it by one spec sentence, or by a `repair` row that pins whichever reading is meant.

M2. The row name `jf7_s58_a_over_93_names_the_count_in_every_reader` and its TRACE row L8191 claim "every reader", but the test loops only `decode`, `verify` and `units`.
- Where: `crates/mr-cli/tests/jf7_s58.rs:98-106`.
- The other readers share one code path. I checked each of the following by probe:
  - positional `member`, `address`, `current` and `export`;
  - `export --card`, which reads as "card N: ...";
  - `create --sibling` and `create --bundle-card`, which read as "`--sibling` value 1: ...".
- Failure scenario: a future reader that calls `decode_strings` directly, as `create.rs:2481` does for the re-mint, would skip the tail and no row would fail. `create --sibling` and `--bundle-card` have no row at all.
- The errata text lists them as covered.

## Nit

N1. TRACE quote for the `mr1-` row is cited at L8203 but sits at spec L8213-8214.
- Where: `design/TRACE_mr_v0_1.md`, the "Spec PR 58 build" table, row "such as `mr1-`, is no lone `mr1` to that check".
- The other three line cites (L8191, L8203, L8212, L8225) match their quotes. The cite names the sentence's start, so this is cosmetic.

## Verified

- Merge fce45de5:
  - Parent 1 to the merge changes exactly 5 files (spec, FOLLOWUPS, REVIEW-mr1-r230/231/232), with the same stat as `ca8a7c42..9df167e7` (949+/62-).
  - The `+`/`-` hunk lines of `design/SPEC_refugium_mr1.md` and `design/FOLLOWUPS.md` equal master's.
  - The spec file in the merge is identical to 9df167e7.
  - The merge touches no TRACE or errata line (0-line diff), so there is no lost hunk and no broken TRACE/errata merge.
- (a) Built text, by running a build of 154fb4bc with 94-symbol, 12-symbol, 1-symbol, `mr1-` and lone `mr1` strings:
  - Verbs and flags covered:
    - `decode`, `verify`, `units`, `member`, `address`, `current` and `repair`, positional;
    - `export` positional and `export --card`;
    - `create --sibling` and `create --bundle-card`.
  - Over 93 gives "97 characters" (m+3). Under 13 gives 15, 4 ("1 symbol") and 3 for `mr1-`.
  - Wording matches the spec: the over-93 tail has "a character added makes a string too long, and `mr repair` cannot correct it, so count the engraved characters and compare them with N, and with" plus the pointer "where it has one". The under-13 tail has "fewer than any card string has: check that the whole string was given, in one argument or quoted whole, and compare it with" plus the pointer.
  - In `repair`, the over-93 tail keeps "`mr repair` cannot correct it".
  - The chunked card is named "string 0:" or "card 1:", as the existing refusals are.
  - Not exercised by a live run: `upgrade --sibling` and `--bundle-card`. `upgrade` stops at its witness refusal first. Source check: `run_upgrade` and `create` both read through `sibling::read_all` (`create.rs:1793`), which calls `read_card_any_network` (`create/sibling.rs:515`).
- N counting: `refused_length` uses `strip_separators(..).chars().count()`, the same function as the existing checksum refusal and the spec's rule. Probe: 94 `q` typed whole, in groups of 4 with spaces, and with hyphens each gave 94 symbols / 97 characters.
- (b) Vectors:
  - `mr vectors --out DIR` followed by `diff -r DIR crates/mr-codec/tests/vectors` gave identical output (438 files each).
  - The new file has 3 cases (96; 61 chunks, 60x96+43 = 5,803; executor mode). The 96 line appears 6 times (cases 1 and 3, 3 kits each) and the 5,803 line 3 times.
  - Bob is open in cases 1 and 2 and executor-form in case 3.
  - The manifest entry is 7 inserted lines and the name matches.
- RED, building 69144728 from `git archive` into its own target dir:
  - `jf7_s58`: 7 run, 1 passed (the lone-`mr1` guard, by design), 6 failed. Each failed at its own assertion on "missing ...<tail>", with the old text "94 symbols after mr1; ... (80 data plus 13 checksum)" or "12 symbols after mr1; it needs at least the 13-symbol checksum" visible.
  - `m10a_kits`: only `m10a_kit_vec_card_length` failed (107 run, 106 passed); the others passed.
- TRACE, by script:
  - Every phase row's D..A columns sum to its Rows, the columns sum to the Total, and the Rows sum to 2,408 (JF7 67, P 809).
  - 8 new rows in the s58 table.
  - Each of the 8 names appears once as `fn` and once as a TRACE row.
- Toolkit manual fffd4581: the Checksums-row examples and the `repair` sentence ("exits 2", over-93 says "`mr repair` cannot correct it") match the binary byte for byte. The `mr1-` = 3 claim matches. The manual's lone-`mr1` text (line 842) is unchanged, and its "below" resolves to it.
- FOLLOWUPS: both slugs are `resolved b5454cde`.
- Full suite, once (`cargo nextest run --locked`, debug profile, `--no-fail-fast`): 3084 tests run, 3084 passed, 31 skipped.
- Cleanup: probe binary, vector output, RED source and logs deleted. The worktree is clean (`git status` empty). No commits, edits or stashes.
