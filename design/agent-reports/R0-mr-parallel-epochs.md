# R0 review: `design/PLAN_mr_parallel_epochs.md` (parallel epoch sweeps)

**Reviewer:** R0 (plan correctness), read-only. **Repo:** `/home/claude/mnemonic-refugium`, branch `claude/project-thread-15gou7` at base `f407627` (plan file untracked).
**Read:** the plan, the repo `CLAUDE.md`, `/mnt/project-files/perf/create-speedup-evaluation.md`, `/mnt/project-files/perf/create-speedup-prototype.patch`, and in the code: `guard.rs`, `eval.rs`, `paths.rs`, `describe.rs`, `kits.rs`, `create/policy.rs`, `mr-cli/src/main.rs`, `out.rs`, `noecho.rs`, the source-scan tests (`m13a_fold_r5.rs`, `m9_tip.rs`, `m1_layout.rs`, `m6_payload.rs`), `.github/workflows/ci.yml`, and `TRACE_mr_v0_1.md`. I checked the `available_parallelism`, `thread::scope` and Windows stack-reservation facts against Rust 1.85.0's std source (`library/std/src/thread/mod.rs`, `thread/scoped.rs`, `sys/pal/windows/thread.rs`), which matches the pinned toolchain.

## Summary

The design itself is sound:
- **Call sites.** The four sites are correct and complete. `row_epochs` has exactly three users (guard.rs:864, :1217, :1444), plus the `0..=last` loop in `open_somewhere` (guard.rs:1003). Every other epoch loop covers one or two epochs (`first_epochs`, `window_first_epochs`, `row_check` at `[0, last]`) or a range the user picks (`export`).
- **Thread safety.** `Evaluator` is `Sync`. Its only interior mutability is the `Arc<Mutex<…>>` reorder memo (eval.rs:339-367), and that is touched only in `reorder_verdict` (guard.rs:1194-1206), outside the per-epoch functions. The prototype's `par_map` compiled against `640a9aa`, and `guard.rs` is unchanged between `640a9aa` and `f407627`.
- **Ordering.** Map in order, then fold in order. This returns the same first `Err`, the same values and the same line order as each serial loop.

What makes this RED is the test plan and the process. The thread-count equivalence test is vacuous for the dominant call site (the reorder memo). Its error fixture cannot exist as described. The CLI snapshot has no stated baseline. The plan has no TRACE rows, which the repo's phase-close gate requires.

**Counts: Critical 0, Important 4, Minor 9, Nit 4. Verdict: RED.**

---

## Critical

None.

## Important

### I-1. The equivalence test is vacuous for `reorder_verdict` because the memo answers every call after the first

`reorder_verdict` reads the memo before computing (guard.rs:1194-1201). The key is `(s, marked, is_upgrade, tip.height, tip.time, lead.blocks, lead.seconds)` and does not include the thread count. Under the plan's test, "each of the four verdicts … computed under `with_threads(1)` equals the same under `with_threads(2)`, `(3)` and `(8)`":
- the first call stores the verdict;
- the calls under 2, 3 and 8 threads return the stored clone without running `reorder_verdict_uncached`.

So the most important call site (71 % of the time per the evaluation) is compared with itself. A clone does not help: clones share the memo through the `Arc` (eval.rs:362, "shared by clones").

**Fix:** build a fresh `Evaluator` for every thread count. Before each `reorder_verdict` call, assert `ev.reorder_memo_len() == 0` (the existing `#[doc(hidden)]` hook, eval.rs:386-389). Say this in the plan so the implementer cannot miss it.

### I-2. The error-ordering fixture cannot exist as described, and the test does not prove it covers order or early exit

The plan's fixture is "a row whose member goes invalid partway so a sweep returns an error". Within `row_epochs` that cannot happen:
- the range ends at E_s = `last_valid_epoch(s)`;
- validity is monotone in e (eval.rs:681-690: "the largest e for which members (0, s) … (e, s) are all valid … validity is monotone").

The realistic per-epoch error is slot 0's member. Every per-epoch test calls `ev.member_paths(e, 0)` (for example guard.rs:2835, the `lockup_window` body, and `reorder_at`). Past E_0, that returns `Error::InvalidMember { epoch: e, slot: 0 }` (paths.rs:775-777). This happens whenever a row outlives slot 0, for example a row that opens or removes the unit whose `after()` runs out first. It gives a different error text at every epoch past E_0, which is exactly what is needed to catch a wrong "first `Err`".

With `MIN_PER_THREAD = 16`, a short fixture never spawns at all (k ≤ 1), so the test can pass without exercising anything. The plan should require these preconditions, asserted inside the test:
1. The `with_threads(1)` result is `Err`.
2. At least two epochs err, so "first" is actually tested.
3. The first erring epoch lies past the first worker's chunk under every N tested.
4. The sweep is long enough that `ceil(len / 16) ≥ N` for every N used (8 needs 128 epochs or more).

For `open_somewhere` (guard.rs:1003-1007), add two cases:
- an open epoch that is not in the first chunk, followed by erring epochs (early exit must win);
- an erring epoch before a later open one (the `Err` must win).

The plan's chunk is `max(threads × 64, 64)` epochs. That is 128 at 2 threads and 512 at 8, so the epochs that matter must lie past index 512.

### I-3. No TRACE rows, but the phase-close gate requires them

Repo `CLAUDE.md`: "A phase's RED rows are its TRACE rows; test functions carry the row name exactly", and phase close runs "the phase's TRACE rows run by exact name (`-E 'test(=<row>)'`), with the matched count quoted against TRACE in the phase-close commit. A short or empty count is a FAIL."

The repo already gives non-spec performance work TRACE rows: the reorder memo has `jf3_r1_mz_reorder_verdict_is_computed_once` and `jf3_r2_memo_tells_tip_time_and_lead_apart`, with spec line "—" and the "(library)" kind (TRACE_mr_v0_1.md:3957, 3964-3965). The plan names its tests `par_*` but adds no TRACE rows, no phase label, no Counts-per-phase update, and nothing in its Gates section about running the rows by exact name with the count quoted.

**Fix:**
- Add a TRACE section for this change: spec "—", Kind P/O, a phase label such as `PE`.
- Name every new test exactly as its row, with a phase prefix like the rest of the corpus.
- Update the Counts table.
- Add the exact-name run with the quoted count to the Gates.

### I-4. The CLI snapshot has no stated baseline, so it pins the new build against itself

The new `create` test over the 16-unit height table compares stdout and stderr against "a stored snapshot", but the plan does not say which build writes it. If the parallel build writes it, the test proves nothing about "no behaviour change".

The existing CLI coverage does not close the gap:
- `jf3_mz_large_table_says_it_is_checking` (jf3_items.rs:2510ff) asserts substrings only;
- most snapshot and journey tables have few epochs, so they never reach the k ≥ 2 path.

The repo already has a convention for this. `m13a_fold_r5.rs:14-19` stores outputs of a named earlier build and documents how they were written (`MR_R5_BASELINE_BIN`).

**Fix:** state that the snapshot is written by `mr` built at base `f407627`, and record that commit in the test's doc comment. The plan's timing repro compares byte-for-byte too, but it is "not a gate".

---

## Minor

### M-1. A panic now takes precedence over an earlier `Err`, and two panics print two lines

The serial loops stop at the first `Err` (or the first open epoch). Parallel workers also compute later epochs. If one of those panics, the plan re-raises the panic where the serial build returned the `Err`. Two workers that both panic run the panic hook twice: `out::panic` prints `panic_line` per panic (out.rs:120-133, hook installed at main.rs:296). The serial build prints one line.

This shows up only on a bug, and per-epoch code uses checked arithmetic, with `debug_assert!(chain < MAX_CHAIN)` in `member` (eval.rs:644). It should still be decided and written down. Either:
- accept it ("a panic is a bug; which bug is reported may differ"), or
- re-raise only the first panicking chunk in chunk order, and only when no earlier chunk returned an `Err`.

Also, `resume_unwind` does not call the hook again; I verified that std's `scope` runs the closure under `catch_unwind` and re-raises its payload (scoped.rs:151-161). So the "original payload" claim holds, provided every handle is joined explicitly. An unjoined panicking scoped thread makes `scope` panic with "a scoped thread panicked" (scoped.rs:162-163) and the payload is lost. The plan should say "join every handle in chunk order".

### M-2. `open_somewhere` gets slower on one core and on rows that open early

With `threads() == 1` the plan still maps chunks of 64 epochs, then scans them. A row open at epoch 0 now costs 64 open tests instead of 1. At 24 cores the chunk is 1,536 epochs, so the early-open case costs about 64 tests of wall time instead of 1. `describe` calls `open_somewhere` for every slot (describe.rs:369), as does `unneeded_consent_warning` (guard.rs:972), so `decode` and `verify` pay this too.

**Suggest:** when `threads() == 1`, keep the plain serial loop with its immediate exit. Optionally make the first parallel chunk smaller (for example `threads()` epochs) and grow it from there.

### M-3. `threads()`: tighten the doc claim and call it once per sweep

Rust 1.85 std docs for `available_parallelism`, quoted from the source:
- Purpose: "Returns an estimate of the default amount of parallelism a program should use." It "does not … account for … current system load".
- Linux: "It may overcount the amount of parallelism available when limited by a process-wide affinity mask or cgroup quotas and `sched_getaffinity()` or cgroup fs can't be queried, e.g. due to sandboxing." Also: "It may undercount the amount of parallelism if the current thread's affinity mask does not reflect the process' cpuset, e.g. due to pinned threads." And cgroup v1 "may need to scan mountpoints … which may take time".
- Windows: "It may overcount the amount of parallelism available on systems limited by process-wide affinity masks, or job object limitations", and it may undercount above 64 logical CPUs.
- All targets: it may overcount "when running in a VM with CPU usage limits (e.g. an overcommitted host)".
- Errors: it returns an error "If the amount of parallelism is not known for the target platform" or "If the program lacks permission to query".
- Cost: "the value is not cached and instead recomputed every time this function is called. It should not be called from hot code."

The plan says it "honours the process's CPU affinity mask and Linux cgroup quotas". That is true on Linux when the query succeeds. It is not guaranteed on Windows, and there is a sandbox caveat. The doc comment on `threads()` should say "an estimate (std's `available_parallelism`)" and should not promise more.

Make `open_somewhere` read `threads()` once and pass the count down, instead of re-querying per chunk. `map_ordered` runs about 4 times per row plus once per slot in `describe`, which is not hot. A process-wide `OnceLock` cache under the thread-local override would also do.

### M-4. Nested parallelism: workers should run with the override set to 1

`with_threads` is per calling thread, and workers do not inherit it. No per-epoch function calls `map_ordered` today. If a later change nests one (the planned skeleton cache, or parallelism across rows, which the plan names as "a later step"), each worker would spawn `available_parallelism()` more workers at 64 MiB each, roughly k² threads.

**Suggest:** each worker body runs inside the override set to 1. This is cheap and makes nesting serial by construction. Document it beside `MIN_PER_THREAD`.

### M-5. `par_worker_stack_is_large`: specify the design it relies on

The test's premise is that every chunk runs on a spawned 64 MiB worker. If the implementation runs one chunk on the caller (a common optimisation) or falls back to the caller after a failed spawn, the test overflows the 2 MiB test thread. A stack overflow aborts the whole test process with SIGSEGV; it is not a clean assertion failure.

The plan should state:
1. When k ≥ 2, every chunk runs on a spawned worker and the caller only joins.
2. The test passes at least k × `MIN_PER_THREAD` items, so it really spawns.
3. The deep frame uses `std::hint::black_box` so opt-level 2 cannot elide it, and it needs comfortably more than 2 MiB (for example 8 MiB in total).

### M-6. Source scans: `par.rs`'s own `#[cfg(test)]` code is scanned for clock reads

`m9_tip.rs:380-404` scans every file under every crate's `src/`, test modules included, for clock identifiers (`clock_idents`, m9_tip.rs:67-81) and for `std::time::<anything but Duration>`.

So the unit tests in `par.rs` may not use `Instant` or `SystemTime`, for example to time a thread test. `std::time::Duration` with `thread::sleep` is allowed.

`m13a_fold_r5`'s single-writer scan covers only `mr-cli/src` (m13a_fold_r5.rs:505-529). `use mr_codec::par::STACK_BYTES` in `main.rs` trips no `BANNED` spelling (m13a_fold_r5.rs:549-611), and neither does any `std::thread` spelling. A `println!` or `dbg!` left in `par.rs` would not be caught by that scan, since the scan does not cover `mr-codec`. It is still wrong for the library and is worth a reviewer check. `m1_layout`'s `PROVISIONAL_` scan is unaffected: `STACK_BYTES` and `MIN_PER_THREAD` do not start with `PROVISIONAL_`.

### M-7. Gates: the doc command does not match CI, and lint requirements are unstated

**Doc command.** CI's doc job runs `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` (ci.yml:144-154). The plan's gate drops `--document-private-items`, `--workspace` and `--all-features`. A broken intra-doc link in a private item, such as `MIN_PER_THREAD` linking `map_ordered`, would pass locally and fail CI. Use CI's exact command.

**Lints.** The workspace sets `missing_docs = "warn"` and `clippy::all = "warn"` (Cargo.toml:14-18), and clippy runs with `-D warnings`. So:
- `pub mod par` needs a `//!` module doc;
- `threads`, `with_threads`, `STACK_BYTES` and `MIN_PER_THREAD` each need a doc comment;
- chunk sizes should use `usize::div_ceil` (MSRV 1.85 has it), not `(n + d - 1) / d`, which triggers clippy's `manual_div_ceil`.

The clippy gate should match CI's `--workspace --all-features` too.

### M-8. Nothing checks that the call sites actually go parallel

If the implementer forgets to route a call site through `map_ordered`, the equivalence test still passes, because the serial path equals itself. Only the timing repro would notice, and it is not a gate.

**Suggest:** a test that runs one long-range verdict under `with_threads(4)` and observes more than one worker. Either use a `#[doc(hidden)]` worker-spawn counter (a test-only atomic, never read by output code), or accept this explicitly as a review matter.

### M-9. Peak memory: `lockup_window_verdict` and `open_verdict` now buffer every epoch's result

The serial lock-up loop streams results into `groups` (guard.rs:1449-1466). The plan buffers `Vec<Result<Vec<ShortWindow>, Error>>` for up to `MAX_GUARD_EPOCHS = 100,000` epochs, each `ShortWindow` holding two `BTreeSet`s. That is bounded and modest (tens of MB at worst), but it can be avoided.

**Suggest:** use the same ordered-chunk scheme as `open_somewhere` for all four sites: map a chunk, then fold it in order before the next. This also stops early on the first `Err`, which removes most of M-1's divergence and the extra work after an early error.

## Nit

- **N-1.** The "Why" section cites the prototype's 18.4 s → 7.4 s. That figure includes the path-skeleton cache, which this plan leaves out. From the evaluation's table, the expectation for this change alone is about 28 s → 8-10 s on 4 cores (31 rows, Δ 65,536). Quote that so the timing report is judged against the right number.
- **N-2.** Spawn-failure fallback: state that a failed spawn's chunk runs on the caller only after the remaining spawns are attempted, with results placed by chunk index. That keeps order without serialising the spawns that succeed. Under Linux `vm.overcommit_memory=2`, 24 × 64 MiB = 1.5 GiB of commit charge could make spawns fail. The fallback covers that, so this is only about clarity. On Windows, Rust passes `STACK_SIZE_PARAM_IS_A_RESERVATION` to `CreateThread` (Rust 1.85 `sys/pal/windows/thread.rs:36`), so 64 MiB is reserved address space, not committed memory. On 64-bit Linux the stack is lazily backed.
- **N-3.** Consider capping the worker count, for example at 64. Beyond the core count the gain is nil, and 128 × 64 MiB of reserved stack is noise but pointless.
- **N-4.** The plan's FOLLOWUPS entry lists the path skeleton cache as the next step. If that cache is shared by workers, the evaluation's `OnceLock`-per-slot note (§4, "so parallel readers take no mutex") should carry over; the prototype's `Mutex<HashMap>` would serialise the workers. Also, `open_somewhere` runs twice per consent-marked row on `decode`/`verify` (describe.rs:369 and guard.rs:972). A per-slot memo, like the reorder memo, would halve that. That is out of scope for this plan; note it in FOLLOWUPS.

---

## Checks that passed

- **Semantic equivalence of each site.** In each case the order of `?` before the loop is unchanged: `row_epochs` errors first, and `is_lockup` comes first in the lock-up verdict. A fold over ordered results with `?` returns the same first `Err` as the serial loop. Per-epoch results are concatenated in epoch order (`all.extend`, `found.extend`, the lock-up grouping), so lines, epoch ranges and `min`/`max` windows are identical. `open_somewhere`'s ordered scan returns `Err` or `Some(true)`, whichever comes first, as the serial loop does.
- **No shared state in workers.** `reorder_at`, `open_test`, `open_over_range` and `lockup_window` read only `&Evaluator` plus `Copy` arguments. They take no `Mutex`, `Cell` or `RefCell`, and the only other statics in the crate are `OnceLock`s in `seeds.rs`, which these paths do not call. The memo stays outside the parallel region.
- **Determinism.** No clock, no thread id and no output from the library. Output stays on the `mr` thread via `Report`/`Sink`.
- **CLI worker.** Moving `STACK_BYTES` to `mr_codec::par` keeps one value. `main.rs`'s worker (main.rs:336-377) and the join-to-101 path are unchanged.
- **Signals.** `noecho`'s handlers use `raise`, which in a threaded process targets the calling thread with `SIG_DFL` and still ends or stops the whole process. The process already has two threads, so nothing new arises.
- **The threads-used test is not flaky.** With `with_threads(4)` and 1,000 items, k = min(4, 63) = 4 and each chunk runs on its own spawned thread, so it sees several distinct ids deterministically. The only exception is a spawn failure under resource limits.
- **Toolchain.** `spawn_scoped` and `scope` (1.63) and `div_ceil` (1.73) are all within the 1.85 MSRV.
- **No dependency change.** So `vendor-freshness` is a formality, as the plan says.

## Verdict

**RED** (Critical 0, Important 4). Fold I-1 to I-4 into the plan, preferably also M-1, M-2, M-5, M-7 and M-9, then re-run R0.
