# R0 review: `design/PLAN_mr_guard_sweep_speed.md` (path skeletons and the `open_somewhere` memo)

**Plan commit:** `5293819` (branch `claude/project-thread-rll0ki`, base `9df167e`).
**Date:** 2026-10-06.
**Reviewer:** R0 (plan correctness), read-only. No code or plan edits.
**Verdict:** **RED**.
**Counts:** Critical 0 / Important 3 / Minor 7 / Nit 3.

**What I read:**
- the repo `CLAUDE.md` and the plan, in full;
- `crates/mr-codec/src/paths.rs`: the Walker, `enumerate`, `member_paths_as`, `member_count`, `afters_in_range`, `shape_paths`, `correspond`;
- `eval.rs`: the struct, `build`, `apply_row`, `insert_lock`, the removals, `Values`, `epoch_gone`, `last_valid_epoch`;
- `guard.rs`: `open_somewhere`, `unneeded_consent_warning`, `open_test`, `reorder_at`, `is_lockup`, `sweep_cap`, `swept_epochs`;
- `par.rs` and `describe.rs` `slot_lines`;
- the CLI callers: `decode.rs:125-180`, `verify.rs:648-660`, `export.rs:2700-2715`, `create/policy.rs:268-276`;
- `tree.rs` (`children`, `find`, `lock_ids`, `AbsKind::minimum`/`in_range`), `walk.rs:105-117`, `error.rs:9`;
- the fixtures: `crates/mr-codec/tests/pe_items.rs`, `m9_common`, `crates/mr-cli/tests/pe_items.rs`, `m11_common`, `jf2_items.rs:905-935`;
- `.gitattributes`, `.github/workflows/ci.yml`;
- FOLLOWUPS `mr-guard-sweep-speed`, and the model reports `R0-mr-parallel-epochs{,-r2}.md`.

**External fact checked against source:** the `OnceLock` semantics in Rust 1.85.0 std (`library/std/src/sync/once_lock.rs` at tag `1.85.0`, fetched):
- "If `f` panics, the panic is propagated to the caller, and the cell remains uninitialized".
- Re-entrant initialisation "is an error … Current implementation deadlocks".
- Initialisation goes through `Once::call_once_force`, so after a panic a waiter re-runs the initialiser rather than hanging.

## Summary

**The design is exact.** I re-derived D1's claim independently and found no value-dependent behaviour in enumeration:
- `(self.value)` is read only at `paths.rs:221`.
- `origin` depends on `val` alone (`paths.rs:222-227`).
- `older()` origins depend on `id_limit` and `opened` (`paths.rs:246-262`).
- `cross` and `check_count` count partials (`paths.rs:186-200`).
- The `thresh` group key is lock **node ids** (plus leaf ids when not collapsing), never values (`paths.rs:337-341`). On a collision only leaves and keys are extended, and both carry the same lock ids.
- `Partial.locks` is a `BTreeMap` keyed by node id, so two `after()` leaves with equal values never dedup.
- `into_path` orders locks by id.
- The final sort is a **stable** `sort_by` on `(keys, leaves)` (`paths.rs:402`), so ties keep the enumeration order, which does not depend on values.
- `EBody::Empty` (False) prunes by tag, never by value.
- `TooManyPaths` and `Md("no spending paths …")` depend only on counts and tags.
- Rows keep node ids unique. `apply_row`, `insert_lock` and `survivor_node` allocate fresh ids, and removals move subtrees rather than copying them (`eval.rs:880-1520`).
- `afters_in_range` short-circuits only on `false`. So when it passes, every `after()` in the tree has been valued at e, and the re-valuation adds no new arithmetic and no new panic.
- No overflow is reachable in `Values::after_value` anyway: e < 2²⁸, |shift| ≤ 65,535 and Δ < 2³², so every product is below 2⁶¹.

**Thread safety and keys are sound:**
- Fields are private to `eval.rs`, and the only post-construction write is `ev.shapes = shapes` (`eval.rs:574`). Nothing in the crate mutates an evaluator afterwards, and there is no struct-update clone.
- There is no global or thread-local state that changes results. A grep for `thread_local!`, `OnceLock`, `static … Atomic` and `env::var` in `mr-codec/src` finds only `par.rs` and `seeds.rs`.
- The open memo's initialiser reaches only skeleton cells, so no cycle exists.
- A panic leaves a cell empty, and the panic is re-raised by `par::run_chunk`'s `catch_unwind` path as today.
- `Error: Clone + PartialEq` holds (`error.rs:9`), and `Debug` uses `finish_non_exhaustive`.

**What makes this RED is the test plan:**
- the `Err`-memo fixture is wrong;
- the oracle row's fixtures do not exercise the risky shapes the plan says they do;
- the TRACE row count does not add up.

---

## Critical

None.

## Important

### I-1. The `Err` case of `gs_open_somewhere_memo_same_answers` uses a fixture that returns `Ok(Some(true))`

The plan (Tests, Stage 2) gives the `Err` answer as "`Err` (`TWO_AFTERS`, open on H2's unit)". The fixture's own documentation says otherwise:
- unit 2 is H2's, so "open on H2's unit" is the row `keep keep open`;
- `crates/mr-codec/tests/pe_items.rs:357-370` pins that row as "open at epoch 0 and fails from 1,303 on" and asserts `open_somewhere(e, 1) == Ok(Some(true))`. The `Break` at epoch 0 wins over the later errors.

The erring fixture is `keep keep off`. `pe_items.rs:376-386` asserts that it returns `Err(InvalidMember { epoch: 1_303, slot: 0 })`.

So, as written, the one behaviour that is new relative to the reorder-memo precedent, memoising an `Err`, has no row. So does the row's check that `describe::slot_lines` prints the same "open: not decided (…)" line cold and warm (describe.rs:456): with `keep keep open`, slot 1 prints "open: yes".

**Fix:** use `ev(TWO_AFTERS, hx(D), &["keep keep off"])` for the `Err` case. Assert the exact value, `Err(InvalidMember { epoch: 1_303, slot: 0 })`, on the first call, the second call and a fresh evaluator at `with_threads(1)`. Use the same fixture for the "open: not decided" line. Keep `keep keep open` as an extra `Some(true)` case: it is "open, then errors", which pins that the memo stores the early `Break` rather than a later error.

### I-2. The oracle row's fixtures do not cover clamped flips, the time kind, or equal-valued `after()`s

`gs_skeleton_paths_equal_direct_enumeration` is the row that proves the skeleton is exact. Its fixture list misses the shapes most likely to expose a re-valuation bug.

- **The "clamped flip" fixture never clamps.** The plan: "`OWNER_HEIR` with `shift:-2` (a lock clamped at early epochs, so `clamped` flips across the range)". `OWNER_HEIR` is `after(1260000)` (`m9_common/mod.rs:28`), and the height minimum is 1 (`tree.rs:32-37`).
  - At the plan's coarse Δ 262,144, e = 0 gives 1,260,000 − 2·262,144 = 735,712, which is not clamped. A height lock clamps only when (e + shift)·Δ < −1,259,999, which needs shift ≤ −5 at this Δ.
  - At m11's Δ 52,560 it never clamps either.
  - So `clamped == true` and `value != unclamped` never occur in the row. A skeleton that kept the placeholder's `clamped`, or forgot to re-apply `.max(minimum)`, would get through it.
- **No time-kind `after()` anywhere.** Every named fixture is a height axis: tr16 with `add-deadline-height`, `OWNER_HEIR`, TWO_AFTERS. The time kind is the one where the placeholder's valuation (0 → `value` 500,000,000, `clamped` true) differs most from real values. It is also where `LockKind::Time` must be mapped. The user's question lists "time vs height axes" explicitly.
- **No equal-valued pair.** No fixture has two `after()` nodes with the same (kind, val). That pins that lookup and re-valuation go by node id and never by value.

**Fix:** replace and extend the fixture list.
- `OWNER_HEIR` with `keep shift:-6` at Δ 262,144. That gives 1,260,000 + (e − 6)·262,144 < 1 exactly for e ≤ 1, so it is clamped at e = 0, 1 and flips at e = 2. Alternatively use `m9_guard.rs:760-765`'s `shift:-9000` at Δ 52,560, which flips at e = 8,977, but that means far more epochs.
- Add a row asserting that some lock in the fixture has `clamped` true at one epoch and false at another, so the precondition cannot rot.
- A time-axis template, e.g. `m9_guard.rs:1575`'s `after(1800000000)` shape with a `tx(…)` axis and `shift:-1`, plus an `add-deadline-time` row and an `open` on an `after()` of the time kind.
- A template with two `after()`s of the same value: e.g. `or_i(and_v(v:pkh(@1),after(H)),and_v(v:pkh(@2),after(H)))`, and, where sanity allows, both in one path.
- `TWO_AFTERS` itself, which has two `after()`s in different units and a slot that outlives slot 0.
- `TRANSPOSED_WAIT`, which the plan's preamble names but the row's list drops.

### I-3. The TRACE row count does not add up (11 claimed, 10 listed)

The plan says "That is 11 rows: 2 unit, 6 library integration, 3 CLI (P 8, O 3)", and step 2 of the gate quotes 11. The rows it names are:
- **Stage 1:** 1 unit (`gs_skeleton_paths_equal_direct_enumeration`) and 4 library (`gs_paths_enumerated_once_per_slot`, `gs_member_paths_errors_unchanged_and_build_nothing`, `gs_skeleton_one_build_under_contention`, `gs_evaluator_send_sync_and_debug_unchanged`).
- **Stage 2:** 2 library (`gs_open_somewhere_sweeps_once_per_slot`, `gs_open_somewhere_memo_same_answers`).
- **CLI:** 3.

That is **10** rows: 1 unit, 6 library, 3 CLI (P 7, O 3).

The second unit row seems to be D1's "a unit row asserts that no fixture takes it [the fallback]". The Tests section folded that into the oracle row ("The row also asserts that no fixture's cell recorded `None`").

The repo's gate makes this binding: "the matched count quoted against TRACE … A short or empty count is a FAIL" (`CLAUDE.md`). As written, the phase close either fails or the implementer invents a row.

**Fix:** either name an 11th unit row, or correct the count to 10 (P 7, O 3) everywhere: the Tests summary, the Docs "Counts per phase" line and gate step 2. Good candidates for an 11th row:
- `gs_skeleton_fallback_never_taken`;
- better, `gs_after_fields_matches_inline_formula`, which also answers M-5.

## Minor

### M-1. Duplicate node ids would make the skeleton differ from direct enumeration, and the planned fallback does not catch them

D1 detects only "a lock with no `After` node" and assumes "ids are unique in a working tree". That holds for every walk this crate builds. But `Evaluator::from_walk` is public and takes a `Walk` whose fields are all `pub` (`walk.rs:105-117`), so a caller can pass duplicate ids. The two code paths would then disagree:
- **Direct enumeration.** `Partial::merge`'s `locks.extend` keeps the *later* of two same-id locks.
- **The skeleton.** Its "one walk collects each `Lock::After` node's (id, kind, val)" lookup returns whichever entry it stores.

**Fix:** collect into a map and record `None` (the direct fallback) when any id appears twice among the tree's nodes. One `BTreeSet` insert per node is enough. State this in D1, and add a case to the oracle row's fallback assertion.

### M-2. Memoising `Err` is exact only while every error is deterministic: say so where a future cancel flag would break it

Today every error that `open_somewhere` and the enumeration return is a pure function of (evaluator, s[, form]), so D2's argument holds. FOLLOWUPS `mr-gui-m0-library-api` (M0b) plans that "long runs take a cancel flag". The open sweep is exactly such a long run. A cancellation error memoised in the cell would then be returned forever after.

**Fix:** a doc comment on `SlotCaches::open` and on `open_somewhere`. It should say that only results that are pure functions of (evaluator, s) may be stored, and that a context-dependent outcome (cancel, progress, a tip) must bypass the cell, as `s ≥ slot_count` does.

### M-3. RED rows: preconditions and labels

- **`gs_open_somewhere_sweeps_once_per_slot` can pass vacuously at RED.** RED differs from GREEN only if slot 1's open sweep actually runs. That needs:
  - no refusal;
  - `last_valid_epoch(1)` is `Some`;
  - fewer than `MAX_GUARD_EPOCHS` epochs.

  The plan names no fixture. Name one, and assert those preconditions in the row. I suggest tr16 with three rows at Δ 262,144, or `OWNER_HEIR` `keep shift:+1`, which is never open: `pe_items.rs:372-375`.
- **`gs_skeleton_one_build_under_contention` also fails at RED** (8 enumerations against 1), but only one Stage 1 row is labelled RED. Label it RED, or say that it is.
- **The RED commit must compile the unit row.** It must therefore already contain the extracted private direct fn (the oracle) and both counting hooks. Say so, so that RED is "rows compile and the RED rows fail", not "rows do not compile".

### M-4. Gate and process against `CLAUDE.md`

- **nextest is not installed on this box.** `cargo nextest --version` prints nothing and `cargo-nextest` is not on `PATH`, so gate step 2's `-E 'test(=…)'` cannot run here as written. Either give the exact-name `cargo test` equivalent and say how its count is quoted, or install nextest first. For the equivalent, use one invocation per test binary with `-- --exact <names…>`, then sum the `running N tests` lines.
- **The dispatch re-check is incomplete.** `CLAUDE.md` says: "Before dispatching a phase: re-check the spec head and the baseline (md-codec rev, miniscript rev); a GREEN expires when its inputs move." The plan's expiry clause covers only four source files. Add the spec head, the md-codec and miniscript revs, and `describe.rs`, which D2 depends on.
- **The Core rows are a gate step.** `CLAUDE.md` makes the `#[ignore]`d Core rows a gate step from M14 on. Gate step 8 says "unaffected; CI's `regtest` job". Make it require a green `regtest` job on the branch head, cited in the phase-close commit, rather than an assertion that it is unaffected.

### M-5. The oracle shares `after_fields` with the code under test

D1 rewrites `Walker::lock` to call the new `after_fields`, and the direct fn, the unit row's oracle, uses `Walker::lock`. A mistake in `after_fields` therefore shows in the cached path and in the oracle alike, and `gs_skeleton_paths_equal_direct_enumeration` cannot see it. The existing goldens see only the kinds and values they happen to print.

**Fix:** add a unit row (this can be the 11th row of I-3). It should pin `after_fields(kind, u)` against the old inline expressions (`u.max(kind.minimum())`, `u < kind.minimum()`) for both kinds at these points:
- u ∈ {i64::MIN/4, −1, 0, minimum − 1, minimum, minimum + 1, 499,999,999, 500,000,000, 2³¹ − 1}.

Alternatively, keep a test-only copy of today's `Walker::lock` as the oracle.

### M-6. The oracle row's runtime is unbounded in the plan

The oracle row runs "every fixture, slot and form … at every epoch 0 … E_s + 2", calling both the cached and the direct path:
- tr16 at Δ 262,144 has about 1,900 epochs;
- with ~5 slots, 2 forms and both paths, that is about 38,000 tr16 enumerations for that fixture alone, and more with the added fixtures (I-2).

**Fix:** state a budget. Sweep every epoch where the shape changes (around every clamp flip and E_s), and a fixed stride elsewhere. Alternatively, keep the full sweep only for small fixtures.

### M-7. Where the new snapshots live

The plan does not name the snapshot paths. `.gitattributes` keeps `crates/mr-cli/tests/snapshots/** text eol=lf`, so a file elsewhere would CRLF-convert on the Windows CI leg (`ci.yml:59-61`). The plan's `.replace("\r\n", "\n")` on both sides covers the comparison, but not a hand-edited snapshot.

**Fix:** name them `crates/mr-cli/tests/snapshots/gs__{create_height31,decode_marked,verify_marked}_{out,err}.txt`. Note in the file's doc comment, as PE's does, that the decode and verify cards are minted at test time by the head library (`m11_common::Fx`). So the goldens pin decode and verify *given that card*, not the card's bytes. The corpus drift gate pins those.

## Nit

### N-1. The call counts in "Why" are a little off

- `verify` calls `open_somewhere` only through `unneeded_consent_warning` (`verify.rs:653-656`), so once per row whose open-consent bit is set, not "once per slot". `verify` has no `describe::slot_lines` call.
- `decode` runs it twice only for rows with `Marked { open_consent: true }`, not for every consent-marked row.

### N-2. `gs_paths_enumerated_once_per_slot`'s two `member_key_sets` epochs must be valid for slot 1

At an epoch past E_1, `InvalidMember` returns before the cell is read, and the count stays S instead of S + 1. Name the epochs, e.g. 0 and `last_valid_epoch(1)`.

### N-3. O1's "the order of the list does not matter" is true only because no valuation can panic

A short-circuiting conjunction with a panicking term is order-sensitive. Overflow cannot occur (Summary), so the claim holds. Say why, or simply keep tree pre-order, which the plan already does.

## Checks that passed

- **Line references.** I checked every `file:line` the plan cites in `paths.rs`, `guard.rs`, `eval.rs`, `describe.rs`, `decode.rs` and `create/policy.rs` against `9df167e`, and all are accurate. `after_unclamped`'s arithmetic lives in `Values::after_value`, `eval.rs:1194-1206`.
- **Check order in `member_paths_as`.** The five refusals run in order before the cell is read. The cached `Err` (only `TooManyPaths` or `Md`) equals the direct result at every epoch past those checks. `member_key_sets`'s `Err(TooManyPaths(_)) => None` arm still matches.
- **D2's purity.** `open_somewhere` reads only `slot_refusal`, `last_valid_epoch`, two constants and `open_test`. `s ≥ slot_count` returns `Ok(None)` through the uncached path, with no sweep counted.
- **PE pins and memo hooks.** The PE equivalence rows build a fresh evaluator per thread count (`pe_items.rs:116-124`), so the new caches cannot make them vacuous. They still spawn workers, because the sweeps remain parallel. `jf3`'s `reorder_memo_len` rows are untouched.
- **Source scans.** `m9_guard.rs:5574`'s error-variant audit and the output and clock scans are unaffected: no variant is added and nothing prints.
- **Send and Sync.** `OnceLock<T>`, atomics and `Arc` keep `Evaluator` `Send + Sync` and `RefUnwindSafe`.
- **Printed text.** No printed text, flag or manual chapter changes.
