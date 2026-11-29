# Plan: parallel epoch sweeps in the guardrails (perf, no behaviour change)

Owner ask (Brian, 2026-10-04, thread "Create speed-up evaluation"): add
parallelism to `create`'s per-epoch work before the guard-range horizon spec
proposal; "the code should check for number of cores available".

Base: build branch `claude/project-thread-o0042a` at `f407627`. Branch:
`claude/project-thread-15gou7` (handed to the build thread to merge). TRACE
phase label: **PE**.

Revision 2 folds R0 (`agent-reports/R0-mr-parallel-epochs.md`, RED 0C/4I/9M/4N):
all four Importants, all Minors and Nits. Revision 3 folds R0 round 2
(`agent-reports/R0-mr-parallel-epochs-r2.md`, RED 0C/1I/6M/3N): r2 I-1 and
every Minor and Nit (R0 r2: GREEN once r2 I-1 is moved and r2 M-1..M-6 folded).

## Why

`create` and `upgrade` run four guardrails at **every** epoch of a row's range
(spec §6: first receivable epoch … E_s; the consent-bit scan 0 … E_s). A height
axis reaches height 499,999,999, so Δ = 65,536 gives 7,608 epochs per row and
Δ = 16,384 about 30,000. Measured on `640a9aa` (4 cores, opt-level 2): 31 rows
at Δ 65,536 = 28 s, at Δ 16,384 = 111 s; about 96 % of it is these sweeps
(`/mnt/project-files/perf/create-speedup-evaluation.md`). Each epoch's test is a
pure function of `&Evaluator`, the epoch, the slot and the tip/lead
(R0 confirmed: no `Cell`/`RefCell`/`Mutex` in the per-epoch functions; the
reorder memo is touched only in `reorder_verdict`, outside the sweep).
Expected for this change alone (no path-skeleton cache): 31 rows at Δ 65,536
about 28 s → 8-10 s on 4 cores (R0 N-1).

## Design

**D1. New module `mr_codec::par`** (`pub mod par`, with a `//!` module doc;
std only, no new dependency, so no re-vendor).

- `pub const STACK_BYTES: usize = 64 << 20` — every worker's stack. Moves here
  from `mr-cli/src/main.rs`, which uses `mr_codec::par::STACK_BYTES` (one
  value). On 64-bit Linux the stack is lazily backed; on Windows Rust reserves
  it (`STACK_SIZE_PARAM_IS_A_RESERVATION`), not commits it.
- `pub const MAX_THREADS: usize = 64` — cap on workers (R0 N-3).
- `pub const MIN_PER_THREAD: usize = 16` — the least items a worker gets.
- `pub fn threads() -> usize`: the per-calling-thread override when set
  (`with_threads`), else `std::thread::available_parallelism()` capped at
  `MAX_THREADS`, else 1 when std cannot say. Never 0. Its doc says it is std's
  **estimate** (it honours the affinity mask and cgroup quota on Linux when
  they can be queried; it can overcount under sandboxing, Windows job objects
  or an overcommitted VM), not a promise (R0 M-3). Each sweep calls it **once**.
- `#[doc(hidden)] pub fn with_threads<R>(n: usize, f: impl FnOnce() -> R) -> R`:
  runs `f` with the override `min(max(n, 1), MAX_THREADS)` set on the calling thread, restored
  afterwards by a drop guard, so also on unwind. Test hook only: no CLI flag
  or environment variable (no flag change, no manual change).
- `#[doc(hidden)] pub fn spawned() -> u64`: how many workers **the calling
  thread** has successfully spawned (a thread-local `Cell<u64>` incremented by
  the caller after each successful spawn; nothing in output code reads it), so
  it is exact under `cargo test`'s shared process too (R0 M-8, r2 M-4).
- `#[cfg(test)]` fault hook: a thread-local "fail the next n spawns" read by
  `for_each_ordered` before each spawn, for the fallback row (r2 M-6).
- `pub(crate) fn for_each_ordered<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync, visit: impl FnMut(R) -> ControlFlow<()>)`:
  calls `visit` on `f(item)` **in input order**, stopping when `visit` breaks.
  - `k = threads()` read once. When `k == 1` or `items.len() < 2 · MIN_PER_THREAD`:
    a plain serial loop on the calling thread, `visit` right after each `f`,
    with no spawn and no extra work (R0 M-2).
  - Otherwise items are taken in successive **batches**. The first batch is
    `k · MIN_PER_THREAD` items; each next batch doubles, up to
    `k · 256`. Each batch is split into `w = min(k, ceil(len / MIN_PER_THREAD))`
    contiguous chunks (`usize::div_ceil`); when `w ≥ 2`, **every** chunk runs
    on a spawned worker (`std::thread::Builder::new().stack_size(STACK_BYTES).spawn_scoped`
    in `std::thread::scope`) and the caller only joins (R0 M-5). Each worker
    body runs inside `with_threads(1, …)`, so any nested sweep is serial by
    construction (R0 M-4).
  - A chunk is computed by `run_chunk`: each `f(item)` under
    `std::panic::catch_unwind(AssertUnwindSafe(..))`, stopping at the first
    panic; it returns the results before the panic plus `Option<payload>`
    (r2 M-3, the exact form). The caller joins **every** handle of the batch
    in chunk order (never leaving one for `scope` to join, R0 M-1), then walks
    the chunks in order: each chunk's results go to `visit` one by one; a
    `Break` ends the sweep; after a chunk's results, its payload (if any) is
    re-raised with `std::panic::resume_unwind`. So an `Err` or early exit at
    any earlier item, in the same chunk or an earlier one, wins over a panic
    at a later item, exactly as in the serial loop. Documented divergence,
    accepted: the panic hook runs when a worker panics, so a panic the serial
    build would never have reached (an earlier epoch erred), or a second
    panic, still prints its `mr: internal error` line on stderr. Only on a bug.
  - A spawn that fails (`io::Error`, e.g. a commit limit) does not abort: the
    remaining chunks are still spawned, and each failed chunk is then run by
    `run_chunk` on the calling thread inside `with_threads(1, …)` (as a worker
    would be) before the in-order walk, its results and payload placed by
    chunk index (R0 N-2, r2 M-3). A resource limit costs speed, never
    correctness.
  - A batch whose `w` comes out as 1 (a short final remainder) runs serially
    on the caller, as today on the `mr` thread's 64 MiB stack (r2 N-1).
  - Batching bounds memory to one batch of results (R0 M-9) and limits the
    extra work after an early stop to one batch.

**D2. Call sites**, all through `for_each_ordered`, each folding exactly as the
serial loop does (the `?`s before the loop, `row_epochs` and `is_lockup`,
are unchanged):

1. `guard::reorder_verdict_uncached`: over `row_epochs`; `visit` does
   `all.extend(r?)`-equivalent (on `Err` it stores the error and breaks).
2. `guard::open_verdict`, `OwnMark::Marked`: over `row_epochs`, `found.extend`.
3. `guard::open_somewhere`: over `0..=last` (a `Vec<u64>` or a range slice);
   `visit` breaks on the first `Err` (returned) or the first non-empty result
   (`Some(true)`).
4. `guard::lockup_window_verdict`: over `row_epochs`; `visit` runs the existing
   grouping step for that epoch (needs the epoch: `f` returns `(e, result)`).

A small helper may wrap "map to `Result`, stop on the first `Err`, return it"
so each site stays one call. Not parallelised: loops over `first_epochs` /
`window_first_epochs` (one or two epochs), `row_check` (`[0, last]`), rows,
and the memo.

**D3. Determinism.** `visit` sees results in epoch order in every case;
nothing reads a clock or a thread id; workers never touch the memo or the
output. Output is byte-identical for every thread count.

## Tests (RED first, then GREEN; names = TRACE rows, prefix `pe_`)

Library unit (`par.rs`, `#[cfg(test)]`; no `Instant`/`SystemTime`, the
`m9_tip` clock scan covers `src/`, R0 M-6):

- `pe_threads_is_available_parallelism_capped`: without an override,
  `threads()` = `min(available_parallelism(), MAX_THREADS)`, or 1 when it
  errors; never 0.
- `pe_with_threads_overrides_and_restores`: override seen inside, previous
  value after; restored after a panic in `f` (`catch_unwind`); `0` reads as 1.
- `pe_for_each_ordered_keeps_order`: 10,000 items under thread counts 1, 2, 3,
  7 and 64: the visited sequence equals the serial map; empty input; one item;
  a `visit` that breaks on item 4,999 visits items 0 … 4,999 and no later item
  (r2 N-2).
- `pe_error_before_later_open_wins` (moved from the integration level, r2
  I-1): items where an "error" item sits in a later chunk of a batch and an
  "open" item follows it, with a `visit` mirroring `open_somewhere`'s (break
  on the first error or open): the error is what is returned at every thread
  count; and the converse (open first, error later) returns open.
- `pe_spawn_failure_keeps_order` (r2 M-6): with the fault hook failing one,
  then all, spawns of a batch: visited sequence, a `Break`, and a panic's
  payload are the same as with no failure.
- `pe_for_each_ordered_spawns_workers`: under `with_threads(4)` and 1,000
  items, `spawned()` grows and more than one distinct worker thread id is seen;
  under `with_threads(1)` `spawned()` does not grow and only the caller's id
  is seen.
- `pe_earlier_break_wins_over_later_panic`: an item that breaks in the first
  chunk and an item that panics in a later chunk of the same batch → returns
  normally; the same with both in **one** chunk (break item before panic
  item) → returns normally (r2 M-3); a panicking item with no earlier break →
  the caller unwinds with the original payload (`catch_unwind`, downcast to
  the `&str` message). The test sets a no-op panic hook for its duration.
- `pe_worker_stack_is_large`: under `with_threads(4)` with
  `4 · MIN_PER_THREAD · 4` items, each `f` recurses through frames holding a
  `std::hint::black_box`ed 1 MiB array, 8 deep (8 MiB in all): it completes,
  which a 2 MiB thread could not.
- `pe_worker_runs_with_one_thread`: inside `f`, `threads()` is 1.

Library integration (`crates/mr-codec/tests/pe_items.rs`): **thread-count
equivalence**. For each case, a **fresh `Evaluator` per thread count**
(clones share the memo), and `reorder_memo_len() == 0` asserted before each
`reorder_verdict` call (R0 I-1). Each verdict under `with_threads(1)` equals
the same under `with_threads(2)`, `(3)` and `(8)`: `Ok` by `==`, `Err` by
`to_string()`. Every case asserts its own preconditions: the sweep has at
least `8 · 2 · MIN_PER_THREAD = 256` epochs, so 8 threads really spawn
(checked via `spawned()`). Library fixtures use a coarse Δ ≈ 262,144 (about
1,900 epochs; the library enforces no minimum Δ) so the file runs in seconds;
the slow height table is left to the one CLI snapshot (r2 M-2).

- `pe_reorder_verdict_same_at_every_thread_count`: a 16-unit height-axis
  table (a few rows) with inversions, and the owner/heir fixture.
- `pe_open_verdict_marked_same_at_every_thread_count`: a marked row that is
  open at some epochs.
- `pe_lockup_window_verdict_same_at_every_thread_count`: a lock-up row.
- `pe_sweep_returns_the_first_error_in_epoch_order` (R0 I-2, r2 M-1): a
  row that outlives slot 0. Single-`after()` templates cannot have one (their
  only `after()` is the anchor, so E_0 is the last existing epoch). The
  fixture has **two height `after()`s in different units**, H1 < H2 with
  H2 ≥ H1 + 600·Δ, and the row `open`s (or `off`s, or `shift:-j`s) H2's unit
  (confirm the unit via `ev.units()`). R0 r2's instance:
  `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(1260000)),and_v(v:pkh(@2),after(158546400)))))`,
  Δ = 262,144, row `open` on H2's unit: E_0 = 1,302, the row valid to 1,902,
  and `member_paths(e, 0)` fails with `InvalidMember { epoch: e, slot: 0 }`
  at every e in 1,303 … 1,902. Preconditions asserted: the serial result is
  `Err`; at least two epochs err; the first erring epoch's index in the sweep
  is ≥ 512; and the first and last erring epochs fall in **different chunks**
  at every thread count tested (computed from the batch rule). The error text
  (it names the epoch) is equal at every count. Run for each verdict that the
  case reaches.
- `pe_open_somewhere_same_at_every_thread_count`: (a) an open epoch past
  index 512 followed by erring epochs → `Some(true)` at every count (if no
  fixture is first open at an epoch ≥ 512 and also outlives slot 0, the
  implementer shows that and covers (a) by `pe_error_before_later_open_wins`'s
  converse instead, keeping an integration case open first at a smaller
  epoch); (b) never open → `Some(false)`; (c) the outlives-slot-0 fixture
  above → its first `Err` at every count. (An error followed by a later open
  epoch cannot occur: every sweep error recurs at every later epoch, r2 I-1;
  it is covered at the `par` level.)

CLI (`crates/mr-cli/tests/pe_items.rs`):

- `pe_create_height_table_output_unchanged` (R0 I-4): `create` over the 8-row
  16-unit height table (Δ 65,536, the M6 repro flags), stdout and stderr
  equal to `tests/snapshots/pe__create_height8_{out,err}.txt`, **written by
  `mr` built at the base `f407627`** with `MR_PE_BASELINE_BIN` set to it
  (the `m13a_fold_r5` convention; without the variable the test compares). The
  doc comment names the commit. It runs with the machine's cores. The rows
  file has a fixed name under the test's scratch dir, and any path or
  temp name `create` prints is normalised (as `m13a_fold_r5` does) before
  comparing, so the bytes do not depend on the run (r2 M-5).

The existing snapshot, journey and corpus tests must pass unchanged.

## Docs

- TRACE: a "PE (parallel epoch sweeps)" section, rows as above with spec "—"
  and kinds P/O, the Counts table updated (R0 I-3).
- FOLLOWUPS: an entry for this change; next steps: the path-skeleton cache
  (per-slot `OnceLock`, never a shared `Mutex`, so workers do not serialise,
  R0 N-4); a per-slot memo of `open_somewhere` (`decode`/`verify` run it twice
  per consent-marked row); the guard-range horizon spec proposal.
- No spec text changes; no manual change (no flag).

## Gates (repo CLAUDE.md, matching CI)

- `cargo nextest run --locked --workspace` (captured once to a file).
- The PE rows by exact name: `cargo nextest run --locked --workspace -E '<test(=row) | …>'`,
  matched count quoted against TRACE in the phase-close commit (short = FAIL).
- `cargo test --locked --workspace --doc`, `cargo fmt --all --check`,
  `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
  (`missing_docs` and `clippy::all` are warn → deny; use `div_ceil`).
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features`
  (CI's exact command, R0 M-7).
- `bash ci/repro/vendor-freshness.sh` (no dependency change expected).
- The `#[ignore]`d Core rows: unaffected (no text change); CI's regtest job.
- Timing (reported, not a gate): the 31-row Δ 65,536 and Δ 16,384 repros at
  base and head, stdout and stderr compared byte-for-byte.

## Process

R0 GREEN at revision 3 (r2 verdict: GREEN after these folds, no further round) → one implementer in a worktree (TDD) → mandatory
whole-diff adversarial review → fold to 0 Critical / 0 Important → push the
branch, hand to the build thread. Reports in `design/agent-reports/`
(`R0-mr-parallel-epochs.md`, `R0-mr-parallel-epochs-r2.md`, `whole-diff-mr-parallel-epochs.md`).
