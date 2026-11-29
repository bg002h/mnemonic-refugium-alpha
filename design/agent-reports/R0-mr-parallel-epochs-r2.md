# R0 review, round 2: `design/PLAN_mr_parallel_epochs.md` (revision 2)

**Reviewer:** R0 (plan correctness), read-only.
**Repo:** `/home/claude/mnemonic-refugium`, branch `claude/project-thread-15gou7`, base `f407627`. The plan file is untracked.
**Scope:** check each round-1 finding is closed. Then attack the new design: `for_each_ordered` with doubling batches, join-all-then-walk, the spawn-failure fallback, `with_threads(1)` inside workers, the `spawned()` counter. Then confirm against code that the "row that outlives slot 0" error fixture can be built.

## Summary

Revision 2 closes I-1, I-3 and I-4 fully, closes I-2 in substance, and closes every round-1 Minor and Nit. The batching design is correct. Each call-site fold matches its serial loop exactly. Panic ordering is right at chunk granularity.

The "row that outlives slot 0" fixture can be built, but only on a template with **two** height `after()`s (details below). No existing `m9_common` fixture qualifies.

One new Important: integration case (b) of `pe_open_somewhere_same_at_every_thread_count` cannot be built with any guard fixture. Every error past E_0 recurs at every later epoch, so no open epoch can come after an erring one. That makes it a RED row that can never pass. The fix is small: move it to the `par` unit level.

**Counts: Critical 0, Important 1, Minor 6, Nit 3. Verdict: RED.** One edit away from GREEN.

---

## Round-1 findings: status

| R1 | Status | Evidence in revision 2 |
|---|---|---|
| I-1 memo makes the equivalence test vacuous | **Closed** | "a fresh `Evaluator` per thread count (clones share the memo), and `reorder_memo_len() == 0` asserted before each `reorder_verdict` call". The hook exists at eval.rs:386-389. |
| I-2 error fixture impossible; order/early exit not proven | **Closed in substance** | The fixture is now "a row that outlives slot 0", with asserted preconditions: serial result is `Err`, at least 2 erring epochs, first erring index ≥ 512, sweep ≥ 256 epochs, spawns checked via `spawned()`. See r2 I-1 and r2 M-1/M-2 for the remaining gaps. |
| I-3 no TRACE rows | **Closed** | PE label; `pe_` names equal the TRACE rows; spec "—", kinds P/O; Counts table updated; exact-name run with the count quoted in Gates. |
| I-4 snapshot baseline | **Closed** | Written by `mr` at `f407627` via `MR_PE_BASELINE_BIN`, following the `m13a_fold_r5` convention; the doc comment names the commit. See r2 M-5 on keeping paths deterministic. |
| M-1 panic precedence / payload | **Closed at chunk level** | Every handle is joined in order; `resume_unwind` is used only if no earlier item broke the sweep; the double hook line is documented. See r2 M-3 for the remaining divergence inside one chunk. |
| M-2 single core / early open | **Closed** | `k == 1` or `len < 2·MIN_PER_THREAD` runs as a plain serial loop; batches start at `k·16` and double. |
| M-3 `available_parallelism` doc and call frequency | **Closed** | Described as an "estimate" with the Linux, Windows-job-object and VM caveats; called once per sweep. |
| M-4 nested sweeps | **Closed** | Worker bodies run inside `with_threads(1, …)`, tested by `pe_worker_runs_with_one_thread`. |
| M-5 stack test | **Closed** | Every chunk runs on a worker when `w ≥ 2`. `4·16·4 = 256` items at `k = 4` give batches of 64, 128 and 64, all with `w = 4`, so every item runs on a worker. `black_box`; 8 × 1 MiB. |
| M-6 clock scan | **Closed** | "no `Instant`/`SystemTime`". An `AtomicU64` and `std::time::Duration` both pass `m9_tip`'s scan (m9_tip.rs:67-81, 211-224). |
| M-7 gates match CI | **Closed** | `cargo doc` and `cargo clippy` now match ci.yml:144-154 and CI's clippy command exactly. `div_ceil`, `missing_docs` and the module doc are all noted. |
| M-8 prove call sites go parallel | **Closed** | The equivalence preconditions check `spawned()`. See r2 M-4 on how robust the counter is. |
| M-9 buffering memory | **Closed** | Results are held one batch at a time; extra work after an early stop is at most one batch. |
| N-1 to N-4 | **Closed** | 28 s → 8-10 s expectation; fallback after all spawns, results placed by chunk index; `MAX_THREADS = 64`; `OnceLock` skeleton cache and `open_somewhere` memo recorded in FOLLOWUPS. |

## The "row that outlives slot 0" fixture, verified against code

1. **The anchor is the smallest template `after()` of its kind.** It overrides the header anchor (eval.rs:432-455), and a header anchor beside a template `after()` of the same kind is refused (card.rs:1241-1243, `AnchorBesideTemplateAfter`).
2. **An epoch exists while `D_k(e) = A_k + e·Δ_k` is in range** (eval.rs:581-605). So the last existing epoch is set by the smallest template `after()`.
3. **A template `after(H)` evaluates to `H + (e + shift)·Δ`** (eval.rs:1052-1057). A member is invalid when any `after()` leaves `1..500,000,000` (tree.rs:41-45, eval.rs:1064-1074). E_s is the last epoch where all of slot s's members are valid, and validity is monotone (eval.rs:681-690).
   - **Consequence for single-`after()` templates** (`OWNER_HEIR`, `LONG_SLEEP`, `EXACT`, `NARROW`, `TRANSPOSED*`, m9_common/mod.rs:28-58): slot 0's only `after()` is the anchor, so **E_0 equals the last existing epoch**. No row can outlive slot 0 on any of these templates.
4. **With two height `after()`s, H1 < H2, in different units,** the anchor is H1. Slot 0 dies at E_0 = ⌊(499,999,999 − H2)/Δ⌋, before the last existing epoch ⌊(499,999,999 − H1)/Δ⌋. Three row ops make slot s outlive it:
   - `open` on H2's unit sets `AfterVal::Open`, which is the kind's minimum, independent of epoch and always in range (eval.rs:858-862, 1059);
   - `off` removes the branch;
   - `shift:-j` moves H2 j epochs earlier (eval.rs:850-857, 1055).
5. **All three sweeps then fail on slot 0.** `reorder_at` (guard.rs:1047-1048), `lockup_window` (guard.rs:1384-1385) and `open_test` (guard.rs:2834-2835) each call `ev.member_paths(e, 0)`. Past E_0 that returns `Error::InvalidMember { epoch: e, slot: 0 }` (paths.rs:775-777). It errs at **every** e in E_0+1 … E_s, and the epoch appears in the error text.

`Evaluator::new` does not refuse two height `after()`s (eval.rs:413-500). `m9_common::ev` goes through `Evaluator::new` (mod.rs:107-111).

A concrete instance:
- `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(1260000)),and_v(v:pkh(@2),after(H2)))))`
- Δ = 262,144 and H2 = 1,260,000 + 600·Δ = 158,546,400.
- Row: `open` on H2's unit.
- E_0 = ⌊341,453,599 / 262,144⌋ = 1,302; last existing epoch = ⌊498,739,999 / 262,144⌋ = 1,902.
- So about 600 erring epochs, the first at sweep index about 1,300 (≥ 512), within `MAX_GUARD_EPOCHS` (guard.rs:94).

Before writing the test, the implementer should confirm which unit H2 belongs to with `ev.units()`.

---

## Critical

None.

## Important

### r2 I-1. Integration case (b) of `pe_open_somewhere_same_at_every_thread_count` cannot be built

Case (b) asks for "an erring epoch past index 512 before a later open one". `open_somewhere`'s sweep (guard.rs:1003-1007) can only err in these ways:
- slot 0's member past E_0 (paths.rs:775-777);
- the row's own member, which is valid on `0..=E_s` by definition;
- structural errors (`correspond`, `MAX_PATHS`), which are the same at every epoch;
- arithmetic overflow.

Each of these, once it occurs, recurs at every later epoch. In particular slot 0 stays invalid from E_0 + 1 through E_s, by monotonicity (eval.rs:681-690). So no epoch after an erring one can return a non-empty open result.

As written this is a TRACE row that can never go GREEN. The implementer would have to break the plan, or weaken the case until it tests nothing.

**Fix:** drop (b) from the integration case and cover the property at the `par` level. `pe_earlier_break_wins_over_later_panic` or `pe_for_each_ordered_keeps_order` can carry it: items where the first "error" sits in a later chunk of a batch and a later "open" item follows, with a `visit` that mirrors `open_somewhere`'s. Keep (a) and (c). For (a), allow an equivalent `par`-level case if the implementer shows that no fixture is open first at an epoch ≥ 512 and also outlives slot 0. `TRANSPOSED_WAIT`'s later opening (m9_common/mod.rs:46-53) plus a second height `after()` is a plausible start, but I did not verify it.

## Minor

### r2 M-1. Name the fixture's template and size it so erring epochs span several chunks

The plan's example, "a row that `open`s or removes the unit whose `after()` runs out first", fails on every existing fixture (point 3 above). The preconditions would catch that, but the plan should name the shape: two height `after()`s in different units, H2 ≥ H1 + 600·Δ.

The width matters too. Inside a chunk the walk is a plain serial loop, so a wrong ordering *between* chunks shows up only if erring epochs fall in at least two chunks. Batches double to `k·256`, so at 8 threads a chunk can hold up to 256 epochs. Require the first and last erring epochs to fall in different chunks at every thread count, and assert it.

### r2 M-2. Test runtime: use a coarse Δ in the library integration tests

At Δ = 16,384 a sweep is about 30,000 epochs, and at Δ = 65,536 about 7,600. Each verdict runs at 4 thread counts, the serial one included, at roughly 0.2-0.7 ms per epoch (evaluation §2). That is minutes per test file.

The library `Evaluator` enforces no minimum Δ (that is a `create` guard), so Δ ≈ 262,144 (about 1,900 epochs) meets every precondition at a tenth of the cost. Leave the slow height table only to the one CLI snapshot.

### r2 M-3. A panic in the same chunk as an earlier `Err` still beats the `Err`

The walk raises "a chunk whose worker panicked … at that point". If item i < j of chunk c would have returned `Err` (or broken the sweep) and item j panics, the serial loop returns item i's `Err`, but the new code re-raises the panic. Item i's result is lost with the worker's unwound stack.

Also, the hook prints `mr: internal error (a bug)…` (out.rs:120-133) for any worker panic, including one the serial build would never have reached because an earlier epoch erred. stderr then differs from the serial run even when the walk returns the `Err`.

Both happen only on a bug. Two ways to close them:
- **Exact:** the worker wraps each `f(item)` in `catch_unwind`, returns its partial results plus `Option<payload>`, and the walk visits the partial results before raising.
- **Cheaper:** say in the plan that "earlier `Err` wins over a later panic" holds across chunks, not within one.

The second is acceptable. The hook line cannot be avoided without suppressing the hook, so document it next to the two-panics note.

The fallback path needs the same care. A chunk run on the caller after a failed spawn can panic straight through the scope closure, ahead of an earlier chunk's `Break`. Run it under `catch_unwind` and store it like a worker's result. Also run it under `with_threads(1)`, as a worker would be.

### r2 M-4. A process-wide `spawned()` counter is flaky under `cargo test`

A process-global relaxed `AtomicU64` is exact under nextest, which runs one process per test (as CI and the CLAUDE.md gate do). Under the CLAUDE.md fallback, `cargo test --workspace`, tests in one binary run concurrently on threads. Then two things go wrong:
- `pe_for_each_ordered_spawns_workers`' "under `with_threads(1)`, `spawned()` does not grow" can fail when another test's sweep spawns workers at the same moment;
- the equivalence preconditions' "`spawned()` grew" can pass even when this test spawned nothing.

**Fix:** count per calling thread. The caller increments a thread-local each time it successfully spawns, and `spawned()` reads the caller's own count. This is exact under any runner. Count only successful spawns.

### r2 M-5. CLI snapshot: keep paths and temp names out of the snapshotted bytes

`pe_create_height_table_output_unchanged` compares stdout and stderr byte-for-byte across two builds and two runs. If `create` prints the `--slots` file path or an output directory, and the test's helper (`rows_file`, as in jf3_items.rs:2533) uses a per-run temp path, the snapshot cannot match. Use a fixed path under the test's target dir, or normalise the path before comparing, as the `m13a_fold_r5` baseline tests do. State which in the plan.

### r2 M-6. The spawn-failure fallback has no test

The fallback is the one branch that runs a chunk on the caller when `w ≥ 2`. Nothing exercises it, and a real commit-limit failure cannot be produced in CI.

Either add a `#[cfg(test)]` fault hook (a thread-local "fail the next n spawns" read by `for_each_ordered`) with a row checking that order, `Break` and the panic payload are unchanged when some or all spawns fail, or record in the plan that the branch is covered by review only.

## Nit

- **r2 N-1.** Say what happens to a batch whose `w` comes out as 1 (a short final remainder): it runs serially on the caller. That is fine, since it is today's behaviour on the `mr` thread's 64 MiB stack, but say it so `pe_worker_stack_is_large`'s sizing (256 items, no `w = 1` batch) is seen to be deliberate.
- **r2 N-2.** `pe_for_each_ordered_keeps_order`: "a `Break` at item 5,000 visits exactly 5,000 items" is ambiguous, since the breaking item is itself visited. Write "visits items 0 … 4,999, then breaks; no later item is visited".
- **r2 N-3.** `with_threads` does not cap at `MAX_THREADS`, so a test override of 1,000 would spawn up to `ceil(batch / 16)` workers. Cap the override at `MAX_THREADS` too, or document that it is uncapped.

## Checks that passed (new design)

- **Each call-site fold matches its serial loop.**
  - reorder: `visit` stores the `Err` and breaks; otherwise it is `all.extend`.
  - open-marked: `found.extend`.
  - `open_somewhere`: `visit` breaks on the first `Err` or the first non-empty result, which is exactly the serial early exit.
  - lock-up: `f` returns `(e, result)`, and `visit` runs the grouping step in epoch order, so the `g.1.last() != Some(&e)` de-duplication (guard.rs:1458-1460) still sees ascending epochs.
  - The `?`s before each loop (`row_epochs`, `is_lockup`) are unchanged.
- **Batches bound the waste.** `k` is read once and batches are taken in order, so a `Break` at any item costs at most the rest of its batch (≤ `k·256` items). With k = 1, or fewer than 32 items, there is no spawn and no extra work.
- **Panic payloads survive.** Joining every handle in chunk order consumes each payload, so `scope` never substitutes "a scoped thread panicked" (Rust 1.85 `thread/mod.rs:1692-1717`, `thread/scoped.rs:151-164`). `resume_unwind` from inside the scope closure is re-raised with its payload once all threads finish. `resume_unwind` does not run the hook a second time.
- **The nested-sweep guard holds.** Under `with_threads(1)` inside each worker, a nested sweep takes the serial path, so threads never multiply. The drop guard needs no cleanup at thread exit.
- **Thread-count equivalence preconditions are reachable.** At k = 8 the first batch is 128 items with `w = 8`, so a sweep of 256 or more epochs really spawns.
- **Sources and scans.** `STACK_BYTES`, `MAX_THREADS`, `MIN_PER_THREAD` and the counter `static` trip neither `m1_layout`'s `PROVISIONAL_` scan nor `m9_tip`'s clock scan. `main.rs`'s `use mr_codec::par::STACK_BYTES` trips no `BANNED` spelling (m13a_fold_r5.rs:549-611).
- **Gates and docs.** The gates match CLAUDE.md and ci.yml. TRACE and FOLLOWUPS follow repo convention, as with the precedent memo rows at TRACE_mr_v0_1.md:3957 and 3964-3965.

## Verdict

**RED** (Critical 0, Important 1). Move case (b) of `pe_open_somewhere_same_at_every_thread_count` to the `par` unit level (r2 I-1). After that the plan is GREEN with no need for another round, provided r2 M-1 to M-6 are folded or explicitly accepted in the plan.
