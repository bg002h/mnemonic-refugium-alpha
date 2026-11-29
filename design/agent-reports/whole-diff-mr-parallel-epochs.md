# Whole-diff adversarial review: phase PE (parallel epoch sweeps)

- **Worktree / branch:** `/home/claude/mr-pe` (`pe-impl`)
- **Diff:** `a8619f1..HEAD`: `6b85d11` RED, `7eaa299` GREEN, `087beed` docs. 10 files, +2049/−35.
- **Plan:** `design/PLAN_mr_parallel_epochs.md` rev 3 (R0 r1 and r2 GREEN)
- **Base binary:** `/home/claude/mr-base-f407627`
- **Reviewer:** independent whole-diff reviewer. Read-only: nothing in the repo was edited. The probes ran in a throwaway copy under the scratchpad, which has since been deleted.

## Verdict: **GREEN**, with 0 Critical, 0 Important, 3 Minor and 6 Nit findings

All four call sites behave exactly like the base serial loops. Specifically:

- Errors are returned in the same order.
- Early exits happen at the same item.
- Lines come out in the same order.
- Lock-up grouping and its dedupe are unchanged.

`par.rs` is sound. I re-ran every gate myself, and output is byte-identical to the base at 4 cores and at 1 CPU. The Minors are about test coverage and TRACE labels, not correctness.

## Gates re-run independently (4-core container, shared `CARGO_TARGET_DIR`, opt-level 2)

| Gate | Result |
|---|---|
| `cargo nextest run --locked --workspace --no-fail-fast` (captured once) | **2197 passed, 0 failed, 31 skipped**, 530 s. This matches the build log. |
| PE rows by exact name (`test(=par::tests::<row>)` ×9 and `test(=<row>)` ×6) | **15 of 15**. TRACE PE has 15 rows, each name appearing exactly once. |
| `cargo test --locked -p mr-codec --lib par::`, 5 times in one shared process | 9/9 every time. No flakiness from the panic-hook swap or the thread-local counters. |
| `cargo test --locked -p mr-codec --test pe_items` (shared process) | 5/5 |
| `cargo test --locked --workspace --doc` | 1 passed |
| `cargo fmt --all --check` | clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` (CI's command) | clean. A public-only `cargo doc -p mr-codec` is also free of warnings. |
| Dependencies | No change to `Cargo.lock` or `vendor/`. `vendor-freshness.sh` was not re-run because it needs the network, and no dependency moved. |
| TRACE Counts arithmetic | Recomputed from the table: the column sums equal the Total row (1698 / 95 / 427 / 73 / 343 / 196 / 192 / 372). |

### Perf repros (stdout and stderr compared byte-for-byte with `cmp`)

| Repro | base `f407627` | head | Speed-up | Identical |
|---|---|---|---|---|
| h8 (8 rows, Δ 65,536) | 7.58 s | 2.84 s | 2.7× | yes |
| h31 (31 rows, Δ 65,536) | 25.60 s | 9.25 s | 2.8× | yes |
| h31_16384 (31 rows, Δ 16,384) | 103.07 s | 39.71 s | 2.6× | yes |
| t31 (time axis) | 0.28 s | 0.28 s | — | yes |
| h8, head under `taskset -c 0` | — | 7.29 s | 1.0× | yes (against base) |
| h31, head under `taskset -c 0` | — | 25.81 s | 1.0× | yes (against base) |

- **The serial path is really taken under one CPU.** I counted syscalls with `strace -f -c`. At 4 cores, h8 makes 749 `clone3` calls (the workers). Under `taskset -c 0` it makes 1 `clone3` (the `mr` verb thread) and 19 `sched_getaffinity`, so `available_parallelism()` is read and the code falls back to the serial loop.
- **The core count is checked at run time, as Brian asked.** `threads()` reads `available_parallelism()` once per sweep. The per-sweep cost is negligible: `openat` calls were 62 in both runs, so there are no repeated cgroup reads.
- **The CLI snapshot really is the base's output.** `pe__create_height8_out.txt` is identical to `/tmp/claude-0/perf/h8.old.out` once the rows path is normalised. `pe__create_height8_err.txt` is identical to `h8.old.err`.

## Semantic equivalence of the four call sites (`crates/mr-codec/src/guard.rs`)

- **`open_verdict` Marked (guard.rs:864-873)**
  - `row_epochs(...)?` is still evaluated first, before any epoch is tested.
  - `visit` does `found.extend(o)` in epoch order.
  - The first `Err` in epoch order is returned (`try_for_each_ordered`, par.rs:257-272).
  - This is the same as the base `found.extend(open_over_range(..)?)`.
- **`open_somewhere` (guard.rs:1010-1024)**
  - The guards before the sweep (refusal, `last_valid_epoch`, `MAX_GUARD_EPOCHS`) are unchanged.
  - The sweep stops at the first `Err` or the first non-empty result, whichever comes first in epoch order.
  - The return values `Some(true)` and `Some(false)` match the base.
- **`reorder_verdict_uncached` (guard.rs:1232-1241)**
  - Same fold as the base.
  - The memo is touched only by `reorder_verdict` (guard.rs:1196-1222), outside the sweep. Workers never lock it.
  - `ReorderMemo` is `Arc<Mutex<…>>`, so `Evaluator: Sync` holds.
- **`lockup_window_verdict` (guard.rs:1473-1494)**
  - `f` returns `(e, ws)`, and the grouping body runs in `visit` on the caller in epoch order. It is the base loop body, moved without change.
  - So `g.1.last() != Some(&e)` dedupes exactly as before.
  - The base's `?` on `lockup_window` now ends the fold, and the groups already built are discarded, exactly as before.
- **Panics**
  - A panic at a later item is caught per item (`run_chunk`, par.rs:143-152). It is re-raised only after its chunk's earlier results have been visited, and never after a break (par.rs:240-248).
  - `resume_unwind` does not run the hook again, so a panic the serial loop would reach prints the same single `mr: internal error` line and exits 101.
  - The `mr` hook (`out::panic`) only prints, so a worker panic past an earlier error does not change the exit code. It adds one stderr line, which is the divergence the plan documents and accepts (only on a bug).
- **No panic-strategy surprise.** There is no `panic = "abort"` in any profile, so `catch_unwind` works.

## `par.rs` correctness

- **`layout` (par.rs:106-131)**
  - Empty input gives no batch. When `k ≤ 1` or `len < 32`, it gives one serial chunk.
  - Batches double from `k·16` up to `k·256`. Each batch has `w = min(k, ⌈n/16⌉)` balanced chunks from `start + n·i/w` to `start + n·(i+1)/w`. These are contiguous, cover the batch exactly, and contain no empty chunk because `n ≥ w`.
  - Overflow: `n·(i+1) ≤ k·256·k`, which is at most 2²⁰ when `k ≤ 64`. `saturating_mul` guards the arbitrary `k` this hidden hook accepts.
  - Edge cases checked by hand:
    - `len = 32`, `k = 2`: chunks 0..16 and 16..32.
    - `len = 33`, `k = 2`: [16,16], then a 1-item remainder run serially.
    - `len = 32`, `k = 64`: `w = 2`.
    - `len = 40`, `k = 8`: `w = 3`, chunks of 13, 13 and 14 (implementer deviation 2; accepted, and the doc says so).
- **`for_each_ordered` (par.rs:186-251)**
  - `threads()` is read once.
  - Every spawn is attempted before any join.
  - Fallback chunks run on the caller under `with_threads(1)` while the workers run (deviation 5's second half). This is harmless: the chunk is pure, its panics are caught, and the result is placed by chunk index.
  - Every handle is then joined in chunk order inside the scope, so `scope` never sees an unjoined panicked thread.
  - `visit` runs after the scope returns, so a panic inside `visit` behaves as in the base.
  - A join error (only reachable if a worker panics outside `catch_unwind`) maps to that chunk's payload.
- **`AssertUnwindSafe`**
  - `f` is a shared `Fn`, and the per-epoch functions have no interior mutability apart from the memo, which the sweep never touches. After a caught panic, other workers can only observe immutable state.
- **`with_threads`**
  - The `Restore` drop guard also runs on unwind, which the test covers.
  - `clamp(1, MAX_THREADS)` is correct.
  - Workers start with no override, and the guard puts back `None`.
  - Nested sweeps inside a worker are serial. The final single-chunk batch on the caller runs without `with_threads(1)`, which the plan calls "as today". None of the four `f`s nests a sweep anyway.
- **`SPAWNED`**
  - It is a per-caller thread-local, incremented only after a successful spawn. It is exact under `cargo test`, where each test runs on its own thread.
- **Spawn failure**
  - A failed spawn costs speed, not correctness. This covers `io::Error` from strict overcommit, `RLIMIT_NPROC`, 32-bit address-space exhaustion from 64 × 64 MiB, and Windows reservations.
  - On Windows, std passes `STACK_SIZE_PARAM_IS_A_RESERVATION`, so the doc claim is accurate. macOS is fine as well.
- **Stack size**
  - Workers get the same 64 MiB the `mr` thread had, so recursion headroom is unchanged.
  - Stack overflow still aborts, as in the base.
- **Determinism**
  - Results reach `visit` only in input order, and nothing in production code reads a clock or a thread id. Confirmed empirically at 1, 2, 3, 8 and 4 (machine) threads.

## Implementer deviations, verified

1. **Unit rows named `par::tests::<row>`.** Confirmed: the exact-name filter matches all 9. Accepted.
2. **`layout` hook, and chunks that can hold fewer than 16 items.** Confirmed. The `MIN_PER_THREAD` doc (par.rs:36-40) is accurate. Accepted.
3. **`open_somewhere` case (a) argued impossible.**
   - I checked the argument against `open_test` (guard.rs:2854-2930) and `Deposits::Window` (deposits from 0 to `window_end`, with an open-ended upper bound).
   - "Short" depends only on the lock structure once a deposit passes the affine values, so it does not depend on `e`.
   - "Earlier" is maximised at deposit 0. There, slot 0's affine opening `H + eΔ` against the row's relative wait (`r ≤ 65,535`) or `open` constant first exceeds the threshold at `e* ≈ (r + thr − H)/Δ`. Getting `e* ≥ 512` needs `Δ ≲ 151` blocks, and then `E_s` is far above `MAX_GUARD_EPOCHS`, so `open_somewhere` returns `None`.
   - Affine-against-affine gaps of the same kind are constant in `e`.
   - The argument holds for same-kind comparisons. It does not treat comparisons that mix kinds through the 540-660 s rate. I did not find such a fixture and did not search exhaustively.
   - Because `for_each_ordered` is generic and the converse is pinned at the `par` level (`pe_error_before_later_open_wins`), this is accepted (see N-6).
4. **Stronger spawn check (`grew >= n`).** Correct: the first batch at `n` threads has exactly `n` chunks (48 items gives `w = 3`; 128 gives `w = 8`). Accepted.
5. **Lock-up verdict not reached by the error fixture.**
   - True for the two rows chosen, but a lock-up row that outlives slot 0 exists (see M-2).
   - I probed it: the outcome is equal at every thread count, so this is coverage only. The fallback-while-workers-run behaviour is discussed above.
6. **TRACE `Spec §` labels.** Inconsistent; see M-1.

## Findings

### Critical
None.

### Important
None.

### Minor

**M-1. TRACE PE's `Spec §` column contradicts its own intro and the plan.**
- **Evidence:** `design/TRACE_mr_v0_1.md:3979-3980` says "no spec text, so every row cites '—'", and the plan (Docs) says spec "—". But the six integration and CLI rows cite `§6`, `§3` and `§7 create` (TRACE:4000-4005).
- **Why it matters:** `§3` (The card) is also a doubtful anchor for `open_somewhere`, whose own doc cites §7 `decode` and §6 (guard.rs:995-999).
- **Fix:** either set all 15 rows to "—", or keep the § labels and reword the intro to "unit rows cite '—'; equivalence rows cite the section of the guardrail they pin". In the second case, relabel the `open_somewhere` row `§6`/`§7 decode`.

**M-2. The lock-up call site's error path is never tested for thread-count equivalence.**
- **Evidence:** `crates/mr-codec/tests/pe_items.rs:240` and `:275`, and TRACE build-log adjustment 5 ("neither fixture row is a lock-up"). A lock-up row that outlives slot 0 exists for the same template.
- **Probe:** `TWO_AFTERS` with row `add-wait:4320 keep open` (also `… keep off` and `add-wait:4320 open open`) gives `is_lockup == true`, `last_valid_epoch(0) = 1302` and `last_valid_epoch(1) = 1902`. `lockup_window_verdict` returns `Err("member (1303, 0) is invalid …")` at 1, 2, 3 and 8 threads, with 0, 12, 15 and 32 workers spawned. Equal, so this is a coverage gap and not a bug.
- **Fix:** add `"add-wait:4320 keep open"` to the row loop in `pe_sweep_returns_the_first_error_in_epoch_order`. Assert `is_lockup`, and run `same_at_every_count` on `lockup_window_verdict` with the same `want` text. Then amend adjustment 5 and the TRACE row text ("the reorder, marked open and lock-up window sweeps").

**M-3. `pe_lockup_window_verdict_same_at_every_thread_count` never exercises cross-epoch grouping.**
- **Evidence:** `pe_items.rs:193-207`.
- **Probe:** at tip 1,251,500 the verdict's only epoch line is "slot 1, epoch 0: …". At 1,200,000 there is only the deposit note. So the `g.1.last() != Some(&e)` dedupe and the merging of `lo`/`hi` across epochs are never fed results that span chunk boundaries. The CLI snapshot prints "lock-up: no" for every row, so it doesn't help either.
- **Why only Minor:** equivalence still follows from the generic order guarantee, which is well tested.
- **Fix:** add a lock-up case whose window is short at many epochs (for example a larger `min-lead` in `ctx`, or a tip and row that keep the pair short across the range). Assert that a line's epoch range spans at least two chunks of `par::layout(len, 8)`, then compare across counts.

### Nit

- **N-1:** `par.rs:504`: `r.expect_err("fail {fail}: the panic is raised")`. `expect_err` takes a literal, so `{fail}` is never formatted. Use `unwrap_or_else(|_| panic!("fail {fail}: …"))`, or drop the placeholder.
- **N-2:** `par.rs` `pe_threads_is_available_parallelism_capped` repeats the implementation's own formula, so it is close to tautological. It is acceptable as a pin of the cap and the never-0 rule. Optionally also assert `threads() <= available_parallelism()` and `threads() == 1` inside `with_threads(1, …)` on the same thread.
- **N-3:** `par.rs:10`: "nothing here reads a clock or a thread id". The test module does read `thread::current().id()`. Say "no non-test code here …".
- **N-4:** `par.rs:294-304`: `quiet` swaps the process-wide panic hook. Under `cargo test`'s shared process, another test failing at the same moment would have its panic message silenced, although its result is still reported. This is low risk and only affects messages. A doc line noting it would be enough.
- **N-5:** `design/FOLLOWUPS.md:910-911`: the new entry is preceded by two blank lines (the existing trailing blank plus an added one). Drop one.
- **N-6:** Build-log adjustment 3's no-first-open-at-512 argument covers same-kind lock arithmetic only. It does not address mixed height/time comparisons through the 540-660 s rate, and it says itself that it is not exhaustive. Add half a sentence naming that limit; coverage of the case at the `par` level makes it moot.

## Other checks (no finding)

- **Source scans pass in the full run:** `m9_tip`'s clock scan (par.rs uses no `Instant` or `SystemTime`), `m13a_fold_r5_single_writer_source_scan` (scans mr-cli only, and `set_hook` is still only at `main.rs:290`), and `m1_layout`.
- **The panic line is atomic per write.** `Sink::stderr().line` does a single `write_all` on unbuffered stderr, so concurrent worker panics cannot interleave inside a line.
- **Thread nesting:** no per-epoch `f` calls another sweep, and the four verdicts are called only from serial row loops (`create/policy.rs:133-149`, `kits.rs:1765-1779`, `describe.rs:369`, `export.rs:1846`, `corpus_m9.rs`).
- **Work past an early stop** is bounded by one batch (at most `k·256` items). For `open_somewhere` open at epoch 0, that is about 16 extra epochs per worker, roughly 0.5 ms, which is negligible.
- **Windows and macOS:**
  - The CLI snapshot test normalises `\r\n`, the rows path and `CARGO_TARGET_TMPDIR`.
  - `pe_worker_stack_is_large` relies on the 2 MiB test-thread default, which is the same on Windows.
  - With 64 threads (1024 items in the first batch) the run reserves 4 GiB of stack. That is fine on 64-bit, and a spawn failure falls back safely.
- **Test strength:**
  - The equivalence rows really spawn: `grew >= n` is asserted per count, and is 0 at 1.
  - Errors are checked to land in different chunks via `layout`. The first error is at sweep index ≥ 512.
  - The open-verdict row's line spans epochs 1-1902, which crosses many chunks.
  - The tr16 reorder row asserts `changed > 0`.
- **The CLI baseline mode** (`MR_PE_BASELINE_BIN`) follows `m13a_fold_r5`'s convention.

## Verdict

**GREEN: 0 Critical, 0 Important.** M-1 to M-3 and the Nits can be folded before merge or tracked. None of them blocks: there is no behaviour or output difference at any thread count, which I verified empirically (byte-identical repros at 4 cores and 1 CPU, 15/15 PE rows, 2197/2197 workspace tests).
