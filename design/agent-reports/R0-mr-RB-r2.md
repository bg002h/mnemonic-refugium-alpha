# R0 r2 — phase RB plan (re-anchor `5a12acd` → `e69c7f1`)

Reviewer: independent R0 (plan correctness). Date: 2026-09-29.
Worktree `/home/claude/wt/mr-rb`, branch `rb-reanchor`.

- Fold under review: `eca846b`, with the r1 report committed at `48426f3`.
- Diff read: `git diff cc6c320 eca846b -- design/`.
- Checked against spec `e69c7f1`, which is byte-identical to the worktree spec, and the code at `eca846b`.

**Verdict: GREEN. 0 Critical, 0 Important, 0 Minor, 3 Nit.**

---

## TRACE mechanics (re-run by script)

- **Rows.** 1,318 table rows and 1,313 active. Names are unique.
- **Quotes.** 1,306 quoted rows match at their cited line of `e69c7f1`, with 0 misses. 7 rows are marked `—`.
- **Marks.**
  - 21 rows are **RB (behaviour changes)**. The list now includes `m8_chunk_split_reassemble` and `m8_chunk_repair_index_gap`.
  - 57 rows are *RB confirm*: 48 in the main table and 9 in the added table.
  - 3 rows are retired.
- **Added rows.** There are 53: 46 in M3–M10a (37 new, 9 confirm) and 7 in M11–M13b.
- **Kinds and gates.** Totals are A 322, O 249, P 223, F 195, V 179, D 95 and W 50. Gates are Q1 36, Q11 2 and Q35 18. Both match the Counts table, where M10a is 249 and the total is 1,313.
- **Stage arithmetic.** It reconciles to 115 names:

  | Stage | New | Changed | Confirm | Total |
  |---|---|---|---|---|
  | A | 4 | 3 | 2 | 9 |
  | B | 15 | 5 | 11 | 31 |
  | C | 10 | 2 | 5 | 17 |
  | D | 8 | 11 | 39 | 58 |
  | Total | 37 | 21 | 57 | 115 |

  Marking the previously unmarked row as changed adds one name, as the author says.

## Each r1 finding, checked against the spec and the code

- **I-1 (M8 tests and oracle): folded.**
  - Both rows are reclassified to changed, and their TRACE notes state the new assertions.
  - `m8_chunk_header_layout`'s note names its three vectors. I checked each outcome against the corpus generator (`corpus_m8.rs:304–315`):
    - `too_short` at 7 symbols is 35 bits, fewer than 37, so it is refused `ChunkTooShort`.
    - `count_one` (chunk 0's count field set to 0) passes step (0) and is then a count mismatch at string 1, against the first string. This matches L2955–L2957.
    - `index_high` is refused at the index rule.
    - `too_many` (`big + big[1]`) is refused `ChunkDuplicate(1)`.
  - Stage B names the `m8_common` rewrite from §3 *Chunked form* (version 15, 8-symbol minimum) and the tests outside TRACE.
  - The reverse reclassification rule (a confirm row that fails moves to Changed) is added.
- **I-2 (work bound): folded correctly.**
  - `TooManyPaths` and `MAX_PATHS` stay for `tree_paths` and `subset_paths` (§6 L6623, §7 L7486), and the confirm row `m9_guard_readings_paths` stays valid.
  - The split-multi enumerator (`split_multi`, `signer_paths`, `member_subset_paths` and its binomial pre-check) goes in stage D, after its six `kits.rs` callers (L669, L748, L1140, L1232, L1566, L1608) move to v(S). The two retired tests are deleted in the same stage.
  - Stage C only adds v(S), so stage C's GREEN still passes the M10a key-set tests.
  - The TRACE log (L2024, L2049) and FOLLOWUPS now say "E29's split-`multi` refusal goes; `TooManyPaths` stays".
- **m-1 (`verify` stub text): folded.** `Verify` gets its own text naming the plate, both stubs and "re-mint that plate before engraving" (§2 L2185, §7 L7588). `accept` and `witness` do not apply to it.
  - This is feasible as written. `seating.rs:563–593` sets surplus plates aside **before** `check_stubs`, so the surplus exception (L7590–L7593) already holds.
  - The set-aside requires another **plate** carrying the card's stub at the same path, as §2 L2211–L2214 says.
- **m-2 (version-7 refusal): folded.**
  - The header reader refuses version 7 at the version field given `PayloadForm::Single`, so `card::decode_string` refuses it.
  - `decode_strings` may add the index and count.
  - In `Chunked` content, version 7 stays `UnknownVersion` (L2950–L2954).
- **m-3 (the "0 chunks as []" text): folded.**
  - The text is re-scoped to `ChunkSizes` and recorded as unreachable: a chunk carries at most 45 bytes and the count field allows at most 64 chunks, so the total is at most 2,880 bytes and the canonical count is at most 64.
  - The capacity print stays on `ChunkCountOverMax` (item (3), M13a/M13b).
- **m-4 (strict threshold comparisons): folded.** `guard.rs` L1857 and L1859 become `≤`, and stage D deletes `Tie::Strict` in `hot.rs`.
- **m-5 (untraced E29 defaults): folded, with two new *RB confirm* rows.**
  - `m10a_plate_record_fp_00000000_carried` (L2209). The quote was verified. The code is `plates.rs` record parsing, which gives `Some(fingerprint)`.
  - `m10a_kitnote_cheap_wallet_helper_no_clause` (L7240, "A helper's note omits that clause too"). The quote was verified. The code is `kits.rs:1469`, where `r.role == Role::Helper` gives an empty `list`, so the claim holds.
- **m-6 (heir refusal order, E37): folded.**
  - Stage D, E37 and the TRACE row now run per check: the every-seat rule over every heir role, then the test without `hot` over every role, then every rerun.
  - The row adds a role-swapped every-seat versus spends-today pair.
  - This is consistent with L4426 and L4668.
- **m-7 (reserved version vs width): folded.** The reserved set is derived from `PROVISIONAL_VERSION_BITS`, and a test asserts that width 3 gives exactly {7}. The row stays gated on Q1.
- **n-1, n-2, n-3: folded.**
  - Stage B's Vectors name the five framed M6 vectors and `m7_id_vec_chunked_form`.
  - Stage C's v(S) list starts at the descriptor layer (L6640–L6643).
  - Stage B's Code lists items (1)–(9) one to one.

## New problems introduced by the fold

The fold introduced no Critical, Important or Minor problem. Three Nits follow.

## Nit

- **n-1. The plan's status line is stale.** `IMPLEMENTATION_PLAN_mr_v0_1.md` L3 still says "1,311 active rows". It should be 1,313.
- **n-2. The E37 row slightly overclaims.** `m10a_kit_heir_tests_all_before_rerun`'s Rule says "the refusal reported does not depend on role order". That holds for *which check* refuses. When two heirs fail the **same** check, the one named is still the first in role order. Either say "which rule refuses does not depend on role order", or pin that the first failing role in the given order is named.
- **n-3. The n-4 debug assertion is in an odd place.** It goes "in `ChunkSizes`'s display path". It would fit better where `check_set` builds `ChunkSizes`, as `debug_assert!(want.is_some())`. Display then stays free of panics, including under `m8_chunk_prop_reassembly_never_panics`.

GREEN: the plan may be dispatched. The three Nits can be folded at stage A's RED commit, or left.
