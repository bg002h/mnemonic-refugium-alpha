# R0 review r2: `design/PLAN_mr_guard_sweep_speed.md`, revision 2 (path skeletons and the `open_somewhere` memo)

**Plan commit:** `5ca709b` (branch `claude/project-thread-rll0ki`; r1 was on `5293819` and its report is `bc1f933`).
**Date:** 2026-10-06.
**Reviewer:** R0 (plan correctness), read-only. No plan or code edits were committed. The scratch worktree used for the checks below was removed afterwards.
**Verdict:** **GREEN**.
**Counts:** Critical 0 / Important 0 / Minor 1 / Nit 3.

**What I read:**
- the diff `5293819..5ca709b` of the plan, and the whole "Fold r1" section;
- the code the fold cites: `tree.rs:32-46` (`minimum`, `in_range`), `tree.rs:136-143` and `327-398` (`ENode`, `children`, `path_to`, `at_mut`, `lock_ids`), `walk.rs:105-117`, `eval.rs:1218-1273` (the rewrite helpers, `take`'s `u32::MAX` placeholder), `m9_common/mod.rs`, `pe_items.rs:357-386`, `m9_guard.rs:1570-1590`, `Cargo.toml:21-67`, `Cargo.lock:398-400`.

## What I ran

The build env was the one requested:
- `CARGO_TARGET_DIR=/home/claude/cargo-target`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/claude/tmpdir`;
- dev profile at opt-level 2, never `--release`, nothing under `/tmp` except a scratchpad libtest probe.

I ran four checks:
1. **A throwaway library test.** It lived in a worktree at `/home/claude/gs-r2-check`, off `5ca709b`, in the file `crates/mr-codec/tests/zz_r2check.rs`. I deleted it with the worktree afterwards, and it was never committed.
2. **The `mr units` binary** in `/home/claude/cargo-target/debug/mr`.
3. **A libtest probe** built with `rustc +1.85.0`.
4. **`git fetch`** and a diff of `9df167e..origin/master`.

## Each r1 finding, re-checked

### I-1 (the `Err` memo fixture): fixed

- The `Err` case is now `ev(TWO_AFTERS, hx(D), &["keep keep off"])`, asserting exactly `InvalidMember { epoch: 1_303, slot: 0 }`. That is what `pe_items.rs:376-386` pins.
- `keep keep open` stays as the `Some(true)` "open, then errors" case (`pe_items.rs:357-370`).
- The literal "open: not decided (…)" line is asserted on the erring fixture, through `describe.rs:456`. `slot_lines(ev, 1, None)` reaches that arm: `member_paths(0, 1)` is `Ok`, and `open_somewhere` is `Err`.

### I-2 (oracle fixtures): fixed, and the arithmetic is verified by running it

Each fixture below was built through `m9_common::ev` (that is, `Evaluator::new`, strict), and I read its locks with `member_paths`.

- **`OWNER_HEIR` `keep shift:-6` at Δ 262,144.** The slot-1 lock runs:
  - (e = 0: clamped, value 1, unclamped −312,864);
  - (1: clamped, 1, −50,720);
  - (2: not clamped, 211,424);
  - (3: 473,568).

  It flips at e = 2 exactly, as the plan says (1,260,000 + (e − 6)·262,144 < 1 ⇔ e ≤ 1). `last_valid_epoch(1)` = 1,902.
- **Time kind, `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1800000000))))` on `tx(1_200_000)`.** E_0 = E_1 = 289, so a full sweep (the plan's ≤ 300 epochs rule).
  - With `keep shift:-1100` the slot-1 lock runs:
    - (15: clamped, value 500,000,000, unclamped 498,000,000);
    - (16: clamped, 500,000,000, 499,200,000);
    - (17: not clamped, 500,400,000);
    - (18: 501,600,000).

    It flips at e = 17 exactly (1,800,000,000 + (e − 1,100)·1,200,000 < 500,000,000 ⇔ e ≤ 16).
  - `keep shift:-1` values the lock at 1,798,800,000 at e = 0 (origin `Shift(-1)`).
  - `add-deadline-time:1 keep` builds (E = 288), with a `Deadline(1)` lock at 1,801,200,000.
  - `keep open` gives value = unclamped = 500,000,000, `clamped` false, origin `Open`. The time minimum is `LOCKTIME_THRESHOLD`, from `tree.rs:32-37`.
- **Equal-valued pair, two branches.** `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(1260000)),and_v(v:pkh(@2),after(1260000)))))` with `keep keep keep`, `keep shift:-6 keep` and `keep keep open` builds, with E = 1,902. `member(0, 0)` is valid.
- **Equal-valued pair, one path.** `wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(1260000),after(1260000)))))` builds under `Evaluator::new`. `member(0, 0)` is valid, and `mr units` lists it as two units, the second with "locks after(1260000), after(1260000)". `member_paths(3, ·)` gives one path holding **two** locks, `node: 8` and `node: 9`, both 2,046,432. So the row's precondition ("some path holds two locks with equal (kind, val) but different `node`s") can be met. See N-2.
- **`TWO_AFTERS` and `TRANSPOSED_WAIT`** are back in the fixture list. The latter really has an `after()` and an `older()` on one path (`m9_common/mod.rs:52-53`).
- **Preconditions.** The ones the row asserts (a clamp flip per kind, an equal-valued pair on one path) hold on these fixtures, as the measured values above show.

### I-3 (row count): fixed

The table lists 12 rows:
- 3 unit (`paths::tests::`);
- 6 library (`mr-codec/tests/gs_items.rs`);
- 3 CLI (`mr-cli/tests/gs_items.rs`).

That is P 9 / O 3. Docs, the Counts line and gate step 2 all say 12 (3 + 6 + 3).

The RED labels are consistent:
- **Rows 3, 4, 6 and 8 fail at RED.**
  - Row 3 reads `NotBuilt` where it wants `Fallback`.
  - Rows 4 and 6 count every enumeration.
  - Row 8 counts one extra sweep per bit-set row.
- **The other rows pass at RED by design.**
  - Row 1 asserts `!= Fallback`, which `NotBuilt` satisfies.
  - Row 2: `after_fields` is in the RED commit.
  - The rest pin unchanged behaviour.

### M-1 (duplicate ids): fixed, and the row is feasible as written

I built a `Walk` by hand. It was `m9_common::walk` of `wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(1260000),after(1300000)))))`, with lock ids `[8, 9]`, and I set node 9's id to 8 through the `pub` `path_to`/`at_mut`/`id`. `Evaluator::from_walk(w, hx(262_144), rows(&["keep keep"]))` returns `Ok`.

`member_paths(0, 0)`'s heir path then holds **one** lock, `node: 8`, value **1,300,000**. That is the later one, as the plan says (`Partial::merge`'s `locks.extend`). So:
- the r1 divergence was real;
- the planned "any id seen twice → `Fallback`" rule is needed;
- the row's "`member_paths` equals the direct enumeration" assertion has a concrete expected value.

Two more points:
- **No false fallbacks in rows' trees.** The all-nodes `BTreeSet` check refuses nothing that rows build. Every rewrite allocates with `Ids::fresh` (`tree.rs:177-181`), and `take`'s `u32::MAX` placeholder is replaced before the rewrite returns (`eval.rs:1250-1272`). The oracle row's "no fixture is `Fallback`" assertion would catch a false fallback anyway.
- **The fallback is no less exact.** Duplicate keys or leaves cannot make the skeleton wrong, because only lock values are re-valued. Refusing on any duplicate is therefore conservative and still exact.

### M-2 to M-7 and N-1 to N-3: fixed as stated in the fold table

- **M-2.** The doc-comment rule covers both cells and `open_somewhere`.
- **M-3.**
  - Row 8 names its fixture and asserts that slot 1's sweep runs.
  - Row 6 is labelled RED.
  - The "RED commit contents" paragraph lists the oracle fn, `after_fields`, both counters and the `skeleton_state` hook.
- **M-4.**
  - The gate uses `cargo test`.
  - The expiry clause names the spec head, the md-codec rev and the miniscript rev. I checked both revs: `6cf6599…` (`Cargo.toml:26`) and `ff4732e…` (`Cargo.toml:67`, `Cargo.lock:400`). The clause also names `describe.rs`.
  - Gate step 8 requires a cited green `regtest` job.
- **M-5.** Row 2 uses literal expected values.
- **M-6.** The epoch budget is ±3 around shape changes, a stride of 37 elsewhere, and a full sweep at ≤ 300 epochs.
- **M-7.** The snapshot paths are under `tests/snapshots/`, which `.gitattributes` keeps `eol=lf`.
- **N-1.** The call counts now match `decode.rs:131,176` and `verify.rs:653-656`.
- **N-2.** e = 0 and `last_valid_epoch(1)`.
- **N-3.** O1 keeps pre-order, and the reason given is correct.

### Gate step 2 (`--exact` with several names) on the pinned toolchain: works

`rust-toolchain.toml` pins `1.85.0`. A libtest binary built with `rustc +1.85.0 --test` has tests `gs_a` and `paths::tests::{gs_a, gs_ab, gs_b}`. Run as `--exact gs_a paths::tests::gs_b`, it ran exactly those 2 ("2 passed; … 2 filtered out"). So:
- several filters combine with `--exact`;
- the `paths::tests::` prefix matches the full name;
- a prefix such as `gs_a` does not pull in `gs_ab`.

Each `cargo test` invocation in the plan therefore matches 3, 6 and 3 tests when the rows exist.

## Minor

### M-1. The spec head has already moved past the plan's base, so the expiry clause fires at dispatch

`git fetch` shows `origin/master` at `a18bc66`, 16 commits past `9df167e` (PR 59: spec folds r233-r239 and "journeys round 7 wrong keys"). `git diff --stat 9df167e origin/master` over the plan's guarded inputs touches **only** `design/SPEC_refugium_mr1.md` (+1,022 / −246). These are unchanged:
- `guard.rs`, `paths.rs`, `eval.rs`, `par.rs`, `describe.rs`;
- `Cargo.toml`, `Cargo.lock`.

I searched the spec diff for the open test, the consent bit, the whole window, enumeration and clamping. The only hit is an unrelated `export.rs` seat-value note ("applies the values once, before enumeration"). So nothing in it bears on D1 or D2.

**Fix (at dispatch, not in the plan):** by the plan's own clause the GREEN expires because the spec head moved. Re-base the worktree on the current `origin/master` (or record why `9df167e` stays the base). Then re-run the clause's checks and note them in the GS build log:
- the spec diff;
- the unchanged code files and revs;
- the line numbers.

If the base moves to `a18bc66`, the `9df167e` baseline binary and the bench outputs stay valid, because no code changed. Say so.

## Nit

### N-1. The time fixture is not "the m9_guard.rs:1575 shape", and its row lacks a unit

- The template m9_guard actually uses (`m9_guard.rs:1586`) is `wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1800000000),older(1000)))))`. The plan's `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1800000000))))` is a simpler variant, and I verified that it works. Drop the "shape" reference or quote the right one.
- The `add-deadline-time:1` row has to sit on unit 0 (`add-deadline-time:1 keep`). Unit 1 has an `after()`, so `check_op_structure` refuses it there. Write the row out.

### N-2. The one-path equal-value variant is optional in the fixture list but required by the precondition

The fixture list says "where miniscript's sanity check allows it … if sanity refuses every one-path form, say so". Yet the row's precondition requires a path with two equal (kind, val) locks, and only the one-path variant supplies one. It does build (verified above), so:
- make it mandatory;
- give its rows, since it has two units, not three (e.g. `keep keep`, `keep shift:-6`, `keep open`);
- drop the hedge.

### N-3. `skeleton_state` reads `NotBuilt` until the first call

Row 3 checks `Fallback`, and its "a tree with unique ids reads `Skeleton`" leg checks `Skeleton`. Both need a `member_paths` call on that slot and form first. Say "after one `member_paths` call", so that a GREEN implementation is not mistaken for a RED one.
