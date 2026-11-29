C=0 I=1 M=2 N=0

# Whole-diff re-check, JF6 A+B review fold (fold-ab r2)

Delta `4e7884b1..a44ff4cd` (5c4d50ab RED, a44ff4cd GREEN plus docs), plus toolkit `e5699478`. Read-only. Both r1 Minors are fixed for every case where the damaged string's header is intact. The fold's prose claims more than the code does for a damaged header, and that is the one Important.

## Critical

None.

## Important

**I-1. The manual says another plate's later chunk is "never drawn in" and that a header-damaged string 1 reads "unquoted as quoted". Both are false when the header is damaged. E56 states only one of the two gaps.**
- Location: toolkit `docs/manual/src/40-cli-reference/45-mr.md` (the sentence in e5699478 ending "and another plate's later chunk is never drawn in"). E56, `design/SPEC_ERRATA_mr_v0_1.md` subsection "A+B fold review r1 fold" (from line 11339), states the residual only as "a damaged header that reads as a plausible chunk of another set is trusted".
- Gap 1 (stated nowhere). A header left unreadable joins any later chunk, because `joins_damaged` (`crates/mr-cli/src/keys.rs`, the `None => true` arm and the "total < 2 or index >= total" arm) treats such a string as naming no set.
  - Repro: A.s1 (OH6 plate) with a character deleted at any of positions 3..=9, then B.s2, then B.s1 (or B.s2 alone).
  - Result: `key 1, string 1 of 2`. The correct count is "of 1". B's string 2 is counted as A's, and B.s1 is left as a key of its own. This is r1's M-1 symptom, still present for a header-deleted string 1.
  - All 13 forms joined at each of those 7 positions (groups 0, 1, 2, 3, 5, quoted, bound, upper case).
  - Five random substitutions that hit a header position (3..8) joined B.s2 too: 3 of the 31 damage variants of A.s1, and the same for the 4-string plate's string 1.
- Gap 2 (the stated residual, but the manual omits it). A substitution that makes the header read as a plausible chunk of another set leaves the string alone.
  - Repro: five substitutions with one in the header (for example at 8), then A.s2 as the next unquoted value.
  - Result: `string 1 of 1` where the quoted form reads "of 2".
  - It also hits a damaged string 2 of a 4-string plate: a deletion at 6 or 9 in string 2 reads `string 2 of 2`, not "of 4". The old build did the same, so it is not a regression, but E56 says "string 1" only.
- Scale. Header intact (every deletion position and 30 random five-substitution variants, in A.s1, A.s2 and each string of the 4-string plate): all counts correct. Header hit: chance, about 3 of 31 random-substitution variants read differently from the quoted form, and every deletion at 3..9 reads "of 2" beside another plate's chunk.
- Consequence. No wrong key is accepted: the damaged plate refuses either way. Only the "string j of n" count, and where the other plate's strings land in later diagnostics, is wrong. The failure is a manual claim ("never", "as quoted") that the binary does not meet, so I rate it Important.
- Fix. Reword the manual to "when the damaged string's header is intact" and name the header-damaged ambiguity. Add Gap 1 to E56's Residual, and say Gap 2 applies to any string of a plate, not only string 1.

## Minor

**M-1. "A damaged string reading as Single blocks the join" has no row.** The `Some(_) => false` arm of `joins_damaged` in `crates/mr-cli/src/keys.rs`. I could not build a one-string plate with the test helpers (`long_plate(&fx, 0)` gives 2 strings), so neither the RED rows nor my probes reach the arm. By reading it is correct, but changing it to `true` would leave the suite green.

**M-2. For header-substituted damage the new rule is worse than the old one.** Under the pre-fold rule a header-substituted string 1 joined its own string 2 (old build: all 1,807 own-string cases read "of 2"). Now 40 of those cases (the header-hit ones) read "of 1". E56 states this residual openly and no wrong key is accepted, but E56 and the commit message frame the fold as narrowing only. The trade is not stated as a trade in E56.

## Nit

None.

## Verified

- **Probe method.** A throwaway test (deleted) ran `verify --network testnet --keys` over 13,351 cases, 24 threads, on the fold head and on 4e7884b1 (`git archive` into the target dir).
  - Damage: every single deletion at positions 3..end of A.s1 and of A.s2, 30 random five-substitution variants each, and the spec's six substitutions.
  - Forms: groups 0 (unbroken), 1, 2, 3, 5, quoted, bound `@0=`, upper case.
  - Sequences: damaged string then its own string then a valid plate starting at chunk 0, then a junk value; B.s2 then B.s1; B.s2 alone.
  - 4-string plate: damage in each of its strings, then a valid plate; and string 1 damaged then another plate's chunks.
- **Header intact: correct.** Every case with all damage at positions >= 10 reads the right count: own strings counted ("of 2", "of 4"), another plate's chunk not joined, junk not joined. The 4-string plate unquoted, groups 1 and 2, reads "of 4" (the old build read it wrong in 100 string-1 cases and 30 string-3 cases). The two new rows match this.
- **No intact plate reads differently.** All INTACT cases (the 24 orderings of A.s1, A.s2, B.s1, B.s2 as separate values; a 4-string plate and a reordered one; 13 forms each) and all CORR cases (three correctable substitutions in A.s1) are identical in stdout, stderr and exit status between 4e7884b1 and the fold head: 0 diff lines. The valid two-plate run `[A.s1, A.s2, B.s1, B.s2]` passed `verify` with exit 0 in all 13 forms. The code agrees: `joins_damaged` returns false at once when every piece verifies.
- **Following valid plate (chunk 0), record or bound `@1=` value, junk.** Not joined. Junk after a damaged plate read correctly in all 1,807 cases. Chunk 0 is excluded by `add.contains(&0)`. An `@` value returns false before the join (by reading, not probed bound-after).
- **RED-ness (5c4d50ab).** Built from `git archive`. Both new rows fail for the stated reason. M-1 row: `key 1, string 1 of 2: the mk1 checksum does not verify`, groups of 0, where "of 1" is expected. M-2 row: `unquoted: ... key 1, string 1 of 2`, where "of 4" is expected. `jf6_m_ab_m3` passes at RED and at the fold head.
- **TRACE.** A script over "Counts per phase": every row's D..A sum to its Rows, and the columns sum to 2333, 99, 734, 125, 521, 226, 213, 415, equal to the Total row. Each `jf6_m_ab_r1` name appears once as a `fn` and once in TRACE.
- **m13a bans.** No match for any listed token in the added `crates/mr-cli/src` lines.
- **Docs.** No double-backtick span ends in a backtick (regex over the added toolkit lines). E56's M-1 and M-2 wording holds for a readable header. The manual's "never" and "as quoted" do not hold otherwise (I-1). E56's N-1 amendment matches r1's measurements (I did not re-run the N-1 sites).
- **Not done.** I did not re-run the full suite or clippy (the author's gate is settled). My probe files and extra build dirs (the old-commit target, the archive trees, the probe output) were removed. `git status` in the worktree is clean.
