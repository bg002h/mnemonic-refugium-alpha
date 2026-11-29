C=0 I=0 M=0 N=2

# Whole-diff review: JF8 Part A re-check r3 fold, round 4

**Scope.**
- Refugium `1c59fc0f..a7298ec5` (RED `d286fb60`, GREEN `3f4bd7f5`, docs `4312f21b`, report `a7298ec5`).
- Toolkit `125d1f68` (`45-mr.md`).
- It folds `whole-diff-mr-JF8-A-r3.md` (C=0 I=0 M=2 N=3).

**Environment.**
- Worktree `mnemonic-refugium-recheck-jf8a-r4`, detached at `a7298ec5`.
- Build, RED tree (a `git archive` of `d286fb60`, so the worktree stayed untouched) and probe all ran under `review-target-jf8a-r4`. That directory is deleted.
- A throwaway probe row was appended to `jf8_items.rs` and restored with `git checkout`. `git status` shows 0 lines.

**Bottom line.** The M-2 fold closes the gap. The generic off-path refusal reached from the tie refusals' "bind it there" cause now ends with the digest check, from one source. No swapped card passes `--digest` on any path I enumerated. The check does not appear on an in-order template.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

- **N-1. "whichever it is" has no antecedent in the generic refusal.**
  - The tie refusals print "either the map counts the seats in the other order, or the key belongs at typed @x: …; whichever it is, check …".
  - The generic refusal now ends "…(`mr units` labels each key …); whichever it is, check the card the corrected run mints: …". It lists no either/or, only a rebind per line.
  - The meaning is still clear and the same string is reused deliberately. It is a wording nit only; changing it would split the single source.
- **N-2. `dash` is not installed on this box.**
  - The shell check used bash, zsh, fish and `bash --posix`. `/bin/sh` here is bash.
  - The command has no non-POSIX construct, only words and flags, so a dash difference is not expected. It was not run in dash itself.

## Advice table (standing advice lens, J2, `--word1`, all seeds)

I followed the `--word1` tie refusal's cause 2 ("bind it there") into the generic off-path refusal. The follow-the-text path is the RED row's: kit plates bound by stored number, `--word1` stored-numbered, then the keys of typed @0 and @1 exchanged.

| Case | Refusal reached | Check printed | Evidence |
|---|---|---|---|
| J2 out-of-order, all seeds, `--word1` stored; keys at typed @0/@1 exchanged | generic off-path | YES, last clause | row `jf8_a_r3_…` asserts `ends_with` |
| J2 out-of-order, all 120 key permutations bound by typed number, with and without `--word1` (240 runs) | 232 generic off-path | 232 of 232 YES, 0 without | probe |
| Those 240 runs, non-refused | 1 minted, and it is the honest card | n/a | probe |
| J2 out-of-order, no seeds, kit plates exchanged | generic off-path | YES | probe |
| In-order template, no `--word1`, keys @0/@1 exchanged | generic off-path | NO (correct) | probe |
| In-order template, `--word1`, same | generic off-path | NO (correct) | probe |

Following the check:

| Step | Result |
|---|---|
| All 120 owner permutations minted on their paths without `--word1` | 119 minted swapped cards, 1 honest |
| `mr verify <card> --network testnet --digest D` on those 119 swapped cards | 119 of 119 refused (exit 1, "the card digest is …, not D: this is not that engraving") |
| The same on the honest card | passes (exit 0, "card digest: matches") |
| The command in bash | swapped exit 1, honest exit 0 |
| The command in zsh | swapped exit 1, honest exit 0 |
| The command in fish | swapped exit 1, honest exit 0 (`$status`) |
| The command in `bash --posix` and `/bin/sh` | swapped exit 1, honest exit 0 (dash unavailable, see N-2) |

**Settled by the above.** Every followed rebind ends in a refusal, the honest card, or a swapped card that `--digest` refuses. The 240-run permutation sweep is a superset of the r3 report's 15 cases.

## Verified

1. **Q1: advice lens.** See the tables above. The check is printed on the out-of-order case, its command runs in bash, zsh, fish and `bash --posix`, and `--digest` refuses every swapped card. It is not printed on in-order templates. The in-order cases have `rebind_named` true but `stored_to_typed` is the identity, so the guard `rebind_named && (0..n).any(stored != typed)` correctly suppresses it.
2. **Q2: one source.**
   - `mr_codec::seating::check_tail()` (`seating.rs:5336`) is the single definition, built from the `CHECK` const at `seating.rs:5332`.
   - It is called from `seating.rs` at three tie-refusal sites (lines 5369, 5391, 5400) and now `create.rs:1385`. Nothing is copied.
   - The test file's own `CHECK` and `refusal_check()` are independent pins of the expected text, which is the right design for a test.
3. **Q3: RED fails for its own reason.**
   - `d286fb60`'s row, run against `1c59fc0f`'s code, fails at `jf8_items.rs:1612`, the `g.ends_with(…refusal_check())` assertion.
   - The panic message shows the generic refusal ending after the second rebind line with no check.
   - Every earlier assertion in the row passes, including the `belongs at typed @0: bind it there` step and the `bind it \`@2=\`` line.
4. **Q4: the re-pinned row changes only the parentheses.**
   - `jf8_a_r2_one_plate_lead_reads_in_the_singular`: `bind it \`@4=\` only once typed @4's own key is moved` became `(bind it \`@4=\` only once typed @4's own key is moved)`. Nothing else changed in the row.
   - It is the only test containing "only once". The GREEN message names the wrong row, as noted in the brief; that is cosmetic.
   - The `platelead.rs` change matches: the parentheses wrap the deferred form only, and `bind_now` keeps the bare form.
5. **Q5: scripts.**
   - **Bare `<…>`.** Of 161 added lines in design and docs plus the toolkit diff, 2 hits, both `<d>` in the E58 item-12 wrapped code span. The span opens on the previous line, so they are inside a code span (false positives of a per-line scan). 0 real.
   - **TRACE counts.** The 25 phase rows each have Rows equal to the sum of their columns, and the columns sum to the Total: 2510 = D 99 + P 906 + W 125 + O 524 + F 226 + V 215 + A 415. JF8 is 38 rows. This matches the fold report and the fold's own TRACE note.
   - **Every jf8 fn is a row.** 47 `jf8_` test fns exist, 47 unique, all present in TRACE. 38 are phase-JF8 rows with no JF8 row lacking a fn. The other 9 (`jf8_check_tip_…`, `jf8_export_…`, `jf8_current_…`, `jf8_address_…`, `jf8_member_create_…`, in `mr-codec/tests/jf_items.rs`) are rows of earlier phases, one or two mentions each.
6. **Fold-report items.**
   - M-1 (E58 correction) and N-1 (parentheses) are recorded in E58, FOLLOWUPS (b) and the TRACE row.
   - N-2 (escaped tokens) holds; see Q5.
   - N-3 (fallback texts) is recorded as FOLLOWUPS (d) and (e).
   - The toolkit manual line carries the same text as `create.rs` (the generic refusal ends with the tie refusals' check on an out-of-order template), and its deferred-bind example now has the parentheses.
