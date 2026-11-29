# Re-check of the PE Minors/Nits fold (`pe-minors`, `2c42c18..4a5e684`)

**Verdict: GREEN (0 Critical, 0 Important, 0 Minor, 1 Nit).**

## Checks run
- The 15 PE rows, by exact name: the 9 unit rows as `par::tests::<row>` and the other 6 bare. **15 run, 15 passed, 2213 skipped**, which matches the TRACE PE section ("15 rows: 9 unit, 5 library integration, 1 CLI (P 14, O 1)").
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` is clean.
- `cargo fmt --check` is clean.
- Both ran with `CARGO_TARGET_DIR=/home/claude/mnemonic-refugium/target`, no `--release`.
- The diff touches four files: `par.rs` (docs and test asserts only), `tests/pe_items.rs`, `FOLLOWUPS.md` (one blank line removed) and `TRACE_mr_v0_1.md`. There is no behaviour change in non-test code.

## Per-finding assessment

| Finding | Fixed as asked? | Evidence |
|---|---|---|
| **M-1** TRACE `§` labels | Yes | The intro (TRACE ~3979) now says unit rows cite "—" and equivalence rows cite the section they pin. The `open_somewhere` row reads `§6 / §7 decode` (TRACE:4005). The doubtful `§3` is gone. |
| **M-2** lock-up error path | Yes, and not vacuous | `pe_items.rs` adds the row `add-wait:4320 keep open` to the loop. It asserts `is_lockup == row.starts_with("add-wait")`, so the lock-up row must be a lock-up and the other two must not be. It then runs `same_at_every_count` on `lockup_window_verdict` and requires the same `want` text (error at epoch 1,303). The shared per-row asserts also apply to it: `last_valid_epoch` 1302/1902, first error at index ≥ 512, and first and last errors in different chunks at every thread count. `lockup_window_verdict` returns early with `Pass` unless `is_lockup`, so the assert on `is_lockup` is what makes the error path reachable. The error comes from the per-epoch `lockup_window`, because `row_epochs` succeeds in `long_sweep`. TRACE row text and adjustment 5 are amended consistently. |
| **M-3** cross-epoch grouping | Yes, and not vacuous | The new fixture has two heirs with deadlines 100 blocks apart, Δ 16, tip 499,980,000 and `add-wait:4320 keep keep`. It asserts `is_lockup`, that there are at least 256 short epochs (computed directly from `guard::lockup_window`), and that those short indices fall in at least two distinct `(batch, chunk)` pairs of `par::layout(len, n)` for every count in `COUNTS` (the TRACE log names 2, 3 and 8). `layout` and `chunk_of` are the real chunker, and `MIN_PER_THREAD` is 16. `same_at_every_count` requires at least n workers spawned at n threads and compares the verdict text with the serial one. Two positive assertions pin the line text, `slot 1, epochs 20-289:` and `slot 1, epochs 20-283:`, so the merged-range and dedupe code is fed multi-epoch groups spanning chunks. The test passed, and those two assertions would fail if the lines collapsed to single-epoch lines. |
| **N-1** `expect_err` literal | Yes | The `{fail}` placeholder is dropped from the message (`par.rs` ~511). |
| **N-2** cap row | Yes | It now also asserts `threads() <= available_parallelism()` and `with_threads(1, threads) == 1`. Both can fail, and the row passes. |
| **N-3** "no non-test code" | Yes | `par.rs:10-11`. |
| **N-4** `quiet` doc | Yes | The doc on `quiet` now names the process-wide hook and says a concurrent failing test's message would be silenced. |
| **N-5** double blank line | Yes | The FOLLOWUPS diff removes exactly one blank line. |
| **N-6** adjustment 3 limit | Yes | Adjustment 3 now states it covers same-kind comparisons only, does not treat mixed height/time comparisons through the 540-660 s rate, and that the whole-diff review checked the same-kind argument. |

## Counts and consistency
- The PE row count is unchanged at 15 (P 14, O 1), and the fold's build-log note says so. The "Counts per phase" PE figures were not touched, and they still match the 15 names in the TRACE table.
- Every TRACE row's test name matches an existing test, and the exact-name filter matched all 15.

## Findings

### Critical
None.

### Important
None.

### Minor
None.

### Nit
- **N-A:** The new TRACE fold note says the M-3 case has "974 epochs" and short ranges "20-289 and 20-283". The test asserts the two ranges and `short.len() >= 256`, but not the 974 count. The figure is informational and not pinned, so it could drift if the fixture changes. No action is needed.

**GREEN: 0 Critical, 0 Important.**
