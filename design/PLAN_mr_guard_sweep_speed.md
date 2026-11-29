# Plan: guard-sweep speed — path skeletons per slot and an `open_somewhere` memo (perf, no behaviour change)

Follow-up `mr-guard-sweep-speed` (`design/FOLLOWUPS.md`), items **(1)** and
**(2)** only, both flagged high priority by the owner (2026-10-05). Item (3),
the guard-range horizon, shipped as spec PR 32 ("Two horizons") and is not
touched here.

Base: `origin/master` at `9df167e`. Branch: `claude/project-thread-rll0ki`
(the implementer works in its own worktree off this base, never under
`/tmp`). TRACE phase label: **GS**. Revision 2: folds R0 r1
(`agent-reports/R0-mr-guard-sweep-speed.md`, RED 0 C / 3 I / 7 M / 3 N), every
Important, Minor and Nit; see "Fold r1" at the end.

## Why

`create`, `upgrade`, `decode`, `verify` and `export` run per-epoch tests whose
cost is mostly the **re-enumeration of the same spending paths at every
epoch**. `Evaluator::member_paths_as` (crates/mr-codec/src/paths.rs:762-795)
walks the slot's tree with `tree_paths`/`subset_paths` → `enumerate`
(paths.rs:367-403) every time it is called. Every per-epoch test calls it at
least twice per epoch, once for the row and once for slot 0:
- `open_test` (guard.rs:3479-3480);
- `reorder_at` (guard.rs:1482-1483);
- `lockup_window` (guard.rs:1891-1892);
- `far_delays` (guard.rs:2072-2073).

Yet nothing in the enumeration depends on the epoch except the three
epoch-valued fields of each `after()` lock (D1 below).

Since spec PR 32 the reorder and lock-up window sweeps stop at
`sweep_cap` (guard.rs:1006-1015, `swept_epochs` guard.rs:952-959). The open
scan is not capped. `open_somewhere` (guard.rs:1419-1444) runs `open_test`
at every epoch 0 … E_s (spec §3/§7 `decode`). `create` runs it once per slot,
slot 0 included, through `policy::table_lines` → `describe::slot_lines`
(crates/mr-cli/src/create/policy.rs:268-276, create.rs:2881,
describe.rs:453-457). So on today's tree **the uncapped open scan is the
dominant cost of a default `create` and of `decode`** (callgrind below).

`decode` also runs `open_somewhere` **twice** for each row marked
`Marked { open_consent: true }` (a row with the open-consent bit set; a
marked row with the bit clear is scanned once):
- once in `describe::slot_lines` (decode.rs:131), for every slot;
- once in `guard::unneeded_consent_warning` (guard.rs:1398, called at
  decode.rs:176), only for rows whose bit is set.

`verify` has no `slot_lines` call: it runs `open_somewhere` only through
`unneeded_consent_warning` (verify.rs:653-656), so once per row whose
open-consent bit is set. `export` (export.rs:2710) runs it once per slot.

### Baseline (measured on `9df167e`, this box: 4 cores, `nproc` = 4)

Build: `dev` profile (workspace `opt-level = 2`, debug assertions on; never
`--release`):

```
mkdir -p /home/claude/tmpdir
export CARGO_TARGET_DIR=/home/claude/cargo-target CARGO_INCREMENTAL=0 \
       CARGO_PROFILE_DEV_DEBUG=0 TMPDIR=/home/claude/tmpdir
cargo build --locked -p mr-cli            # 5 m 17 s cold
cp "$CARGO_TARGET_DIR/debug/mr" /home/claude/tmpdir/mr-9df167e
```

The workloads are the evaluation's `tr16` repro
(`/mnt/project-files/perf/create-speedup-evaluation.md` §Workload) on
today's CLI. The argv is the PE snapshot's (`pe_create_height_table_output_unchanged`,
crates/mr-cli/tests/pe_items.rs:59-148), captured by pointing
`MR_PE_BASELINE_BIN` at a wrapper that logs `"$@"` and execs `mr`. That run
rewrote the two snapshots with identical bytes: `git status` stayed clean.
The tables:
- h8: 8 rows, `add-deadline-height:1` on unit r of row r;
- r31: 31 rows, `add-deadline-height:1` (rows 1-16) or `:2` (rows 17-31)
  on unit r mod 16;
- r1: one row, `add-deadline-height:1` on unit 1.

Δ 16,384 is the smallest Δ allowed without `--small-delta`. Δ 5,100 with
`--small-delta` is the worst case near `MAX_GUARD_EPOCHS` (guard.rs:95), at
about 98,000 epochs. `-all` runs pass `--check-all-epochs` (no cap). The
`decode-*` runs decode the card that run printed.

The script, verbatim (`gs-bench.sh <mr-binary> <out-dir>`; keep it in the
scratchpad, not in the repo):

```bash
#!/bin/bash
set -u
MR=$1; OUT=$2; mkdir -p "$OUT"
TPL='tr(UNSPENDABLE(liana),{{{{and_v(v:pk(@1),older(1000)),and_v(v:pk(@2),older(1010))},{and_v(v:pk(@3),older(1020)),and_v(v:pk(@4),older(1030))}},{{and_v(v:pk(@5),older(1040)),and_v(v:pk(@6),older(1050))},{and_v(v:pk(@7),older(1060)),and_v(v:pk(@8),older(1070))}}},{{{and_v(v:pk(@9),older(1080)),and_v(v:pk(@10),older(1090))},{and_v(v:pk(@11),older(1100)),and_v(v:pk(@12),older(1110))}},{{and_v(v:pk(@13),older(1120)),and_v(v:pk(@14),older(1130))},{and_v(v:pk(@15),older(1140)),pk(@0)}}}})'
KEYS=(
  "@0=[f422b5bc/270028'/1'/15']tpubDCDUUaCzmJGzHvJB4wLVqJELcXdTs8Dubk4D6FPyh3tqfVMNdX9hmL4Ss7didGXtLmcwPaDQ7RiiuBGzXFqf7RJ2hRtTU7NJCu1y1p9d11c"
  "@1=[4b79d969/270028'/1'/0']tpubDCMLKeDRw9ZHAkxPnrLfV86QyWg3ecZ6MecLNfm68a2fmJ6bQYzP51ojrufawEtiU1hKGAGm4gKosJ3QGABx9bmjyvSRTtartxHKPBguXZN"
  "@2=[6d4a0b8f/270028'/1'/1']tpubDC3DV4CeBBemJ5p4FSKG3xNiR7VAkP3XtEFkdgRBbu3QEU2hQrzuWLBznFz8EoCT9vW7aQNuL4mr54i8rBxSEKLsiGkNDMc9y6mJe9kK959"
  "@3=[994b64df/270028'/1'/2']tpubDCrZ2L47LUxKe1BnYe9xSTAxRnH2DpXbgVGcVk1hSR1MSoS1amDNS9nB4sNHFUrVyjTjdkijdJHRF3PbBsc5ngYu2Pg4U6tCxr1xsEWyGDX"
  "@4=[c54303d1/270028'/1'/3']tpubDDMjX4f7Neaw9EczUwpZxpJARYCduzHdLMkgk6f3pRhp2Kkmt96kdxZUPUuoM5Ke24hLZ3AE9hinYz4wxrifFdVaFHY1TES6ZfoUXDUBH1M"
  "@5=[0d9dbf98/270028'/1'/4']tpubDCytpUXawMApQmw2EMQMtK6zD76Fz8SkEdUneEA78tVaR7m7Q4gqyY5gUvRp1cGhWnKJSMLGvW325ZRnUVC5ucwpMt4k3SVMBzseVVBQ5sq"
  "@6=[7a997d51/270028'/1'/5']tpubDCAvgwvWQS5c3esj6CQx6M3hVUwsszoAfbSFCopQ4Bsf4ScjYknMtokGpm4bYJ2Uxi1X1oZ89SNij4djm2kMcANoSFTpRhJctfAfXVDaUSd"
  "@7=[8024c60f/270028'/1'/6']tpubDCBT9Zz8pY3fdzoMpkX7KqVxLqvesPnTJfrv4SYkCgF2o5RhjHXCMNzyTuSx4YeKZc9E23C59kd4qrjzmqgjjAPE9FDvH8fd9c8Kdsfm7tw"
  "@8=[a0871242/270028'/1'/7']tpubDDoZx85pFW4YEWLmnCX7HvQ8CqRbKHU4mBwFiMXWEKtqgccbGWkYatdAwrZ6CNjDYcaA1oaid1xEz3x7jABgHcv8gwY9Dj6f8qrRkU48SgZ"
  "@9=[c5f3d274/270028'/1'/8']tpubDDWhJLPyXijv2EMEQCuZPv1RmxXksT1hiq1uXqtFoZfri1CrsAwg3GwFENau3ZrbRKAbd9XK9zYcNEuivRaofrjRvCTJDJGo8vARPwzMNGu"
  "@10=[cabd80f9/270028'/1'/9']tpubDD98AsRUVLVg3JL6A1DTkSiV2kxSjmeob4FNekxi41wALqqoGr2uEeXgXFDbhVq9Ci6CtAQ7ri5X9miDdqRdZ3BZdQaeH8HXpxGEc2fTSpB"
  "@11=[833aa921/270028'/1'/10']tpubDDCfwEBioveJY77z2KySTNrV8xQFfxCM9HR7vLhGz1Rgomc7RKgeP8dpfYPHEphQCEC9MpsfuS3w8UV22UyFVhCXWauKoePGhy44RBZUgFJ"
  "@12=[c49e1007/270028'/1'/11']tpubDDrwHP74715UH2F1Q8jVcLUFUV3P9WKW2xdKRBmjeEv79N6YFm1tWgeNioYGHHQRUuTKLoactxKp2hpQ5VH8MxVz9fL9hPTpHm7nCpbjScK"
  "@13=[00df6b0d/270028'/1'/12']tpubDDWNg9n1QHAMv3S7MB4ipC4H9uvw8DWYQbq1uKyTaKi4DZ5G3zyKKEWjbQG8QL5TBaceDDD8m38WwxGvQyv4zfRQhZiohURuorDcyC22Ysx"
  "@14=[c7449271/270028'/1'/13']tpubDDZqJpLDgeFKgXuHrt82Ud43LNbEDcgYV5vXE6Q3gpKoHiGuHz7f1HX8zt9GTdDMGsHnj7HER3op8ZB9Grf2t5ejk8yoYpXgaq2Sq7stUvZ"
  "@15=[ec95be67/270028'/1'/14']tpubDDkJoQMYoixuEzrJX3o27P8h2jQSpYBQsjmzQ6YM8yRKLwD5i1RJ6VoPPb2HfcqsrS9Bsiuj3PFsh2fHrffXryT4Mr6hHwbaxTKZMv6KJaU"
)
COMMON=(--network testnet --height 1000000 --time 1900000000 --keys "${KEYS[@]}"
  --no-other-cards-on-these-paths --seat-map B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,A
  --role alice=creator:A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P
  --accept-set-end --reorder-slot --far-slot --lockup-slot --lockup-no-window --accept-deadline
  --anchor-height 1300000)
row() { # row <unit> <j>: add-deadline-height:<j> on <unit>, keep on the other 15 units
  local l="" u; for u in $(seq 0 15); do
    if [ "$u" -eq "$1" ]; then l="$l${l:+ }add-deadline-height:$2"; else l="$l${l:+ }keep"; fi; done; echo "$l"; }
for r in 0 1 2 3 4 5 6 7; do row "$r" 1; done > "$OUT/h8.rows"
for r in $(seq 1 31); do row $((r % 16)) $([ "$r" -le 16 ] && echo 1 || echo 2); done > "$OUT/r31.rows"
row 1 1 > "$OUT/r1.rows"
run() { # run <name> <rows> <delta> [flags...]
  local name=$1 rf=$2 d=$3; shift 3
  local t0 t1 rc; t0=$(date +%s.%N)
  "$MR" create "$TPL" "${COMMON[@]}" --slots "$rf" --delta-blocks "$d" "$@" </dev/null >"$OUT/$name.out" 2>"$OUT/$name.err"; rc=$?
  t1=$(date +%s.%N); printf '%-18s rc=%s %8.2fs\n' "$name" "$rc" "$(echo "$t1 - $t0" | bc)"; }
dec() { # dec <name>: decode the card that run <name> printed
  awk '/^card \(/{on=1;next} on && /^  mr1/{print $1; next} on{exit}' "$OUT/$1.out" > "$OUT/$1.card"
  local t0 t1 rc; t0=$(date +%s.%N)
  "$MR" decode --network testnet $(cat "$OUT/$1.card") </dev/null >"$OUT/$1.dec.out" 2>"$OUT/$1.dec.err"; rc=$?
  t1=$(date +%s.%N); printf '%-18s rc=%s %8.2fs\n' "decode-$1" "$rc" "$(echo "$t1 - $t0" | bc)"; }
run h8-all       "$OUT/h8.rows"  65536 --check-all-epochs
run h31          "$OUT/r31.rows" 65536
run h31-all      "$OUT/r31.rows" 65536 --check-all-epochs
run h31-d16k     "$OUT/r31.rows" 16384
run h31-d16k-all "$OUT/r31.rows" 16384 --check-all-epochs
run r1-d16k-all  "$OUT/r1.rows"  16384 --check-all-epochs
run r1-d5100     "$OUT/r1.rows"  5100  --small-delta
run r1-d5100-all "$OUT/r1.rows"  5100  --small-delta --check-all-epochs
dec h31
dec h31-d16k
```

Baseline wall times. `mr` was built at `9df167e`, with 4 runs of the
workloads (the first two decodes ad hoc, same commands). Every run exited 0.
Every run's stdout and stderr were byte-identical across the 4 runs (`cmp`).

| run | 1 | 2 | 3 | 4 | median |
|---|---|---|---|---|---|
| h8-all (8 rows, Δ 65,536, uncapped) | 3.55 | 3.47 | 3.52 | 3.25 | **3.5 s** |
| h31 (31 rows, Δ 65,536, capped) | 3.66 | 3.29 | 3.07 | 2.77 | **3.2 s** |
| h31-all (uncapped) | 12.20 | 10.58 | 11.55 | 11.54 | **11.5 s** |
| h31-d16k (31 rows, Δ 16,384, capped) | 11.04 | 11.00 | 11.83 | 13.16 | **11.4 s** |
| h31-d16k-all (uncapped) | 45.11 | 47.75 | 45.66 | 46.03 | **45.8 s** |
| r1-d16k-all | 2.78 | 2.28 | 2.28 | 1.94 | **2.3 s** |
| r1-d5100 (`--small-delta`, capped) | 2.72 | 2.47 | 2.84 | 2.05 | **2.6 s** |
| r1-d5100-all (worst case, ~98,000 epochs) | 7.15 | 6.35 | 7.30 | 6.98 | **7.1 s** |
| decode-h31 | 2.67 | 3.00 | 2.78 | 3.47 | **2.9 s** |
| decode-h31-d16k | 10.54 | 12.55 | 11.00 | 11.71 | **11.4 s** |

Run-to-run noise is about ±15 %. Note the capped h31-d16k: its time is
almost entirely the uncapped open scan. Its card decodes in the same time.

**Where the time goes now.** Callgrind on the base binary (`valgrind
--tool=callgrind`), inclusive instructions, r1 at Δ 65,536.

Default (capped), 4.60 G instructions:
- `open_test` 86 %;
- `member_paths_as` 63 %, of which `enumerate` 61 % and `afters_in_range`
  15 %;
- `BTreeMap` equality (`correspond`) 7 %;
- malloc/free about 40 % (overlapping).

`--check-all-epochs`, 12.38 G instructions:
- `reorder_at` 60 %;
- `member_paths_as` 35 % (`enumerate` 34 %);
- `open_test` 32 %;
- `span`/`span_any` 28 %;
- `BTreeMap` equality 8 %;
- `afters_in_range` 8.5 %;
- `drop_in_place<Error>` 2.3 % (the eager `ok_or`, Optional stage O2).

**Expected (an estimate, not a gate):**
- Stage 1 removes most of `enumerate`, but each call still clones the
  skeleton's paths (`BTreeSet`s), so expect about 1.5-2× on the
  open-scan-bound runs (h31, h31-d16k, decode) and about 1.3-1.5× on the
  `-all` runs. The prototype measured 28.0 s → 18.4 s on the serial
  31-row table (evaluation §3).
- Stage 2 halves `decode`'s open scan only for consent-marked rows. The
  bench cards carry no marks, so their timings do not move; Stage 2's
  saving is shown by its counter row, not by the bench.

## Design

### D1. A path skeleton per (slot, form), behind a per-slot `OnceLock`

**Why it is exact.** Enumeration depends on the epoch only through the
`value` closure. That closure is read in exactly one place,
`Walker::lock`'s `Lock::After` arm (paths.rs:218-245). There it sets the
lock's:
- `value` (`unclamped.max(kind.minimum())`);
- `unclamped`;
- `clamped` (`unclamped < kind.minimum()`).

Nothing else in the result depends on the epoch:
- **The lock's `origin`.** It depends on `val` only (paths.rs:222-227).
- **`older()` locks.** They take their value from the node
  (paths.rs:246-262).
- **The path set and its order.**
  - `cross`/`check_count` (paths.rs:194-208) count partials, never
    values.
  - `thresh` groups by **lock node ids** and leaves, never values
    (paths.rs:328-361).
  - `Partial::merge` unions sets and maps keyed by node id
    (paths.rs:164-171).
  - `into_path` orders locks by node id (paths.rs:173-180).
  - The final sort is by `(keys, leaves)` (paths.rs:402).

Enumeration's errors (`TooManyPaths`, the `Md("no spending paths for …")`
arm, paths.rs:320) are therefore also the same at every epoch. So
enumeration at epoch e equals a fixed **skeleton** with each absolute lock's
three fields re-valued at e. The skeleton is the enumeration with every
`after()` valued by a placeholder, so it holds no epoch's values.

**Types** (crate-private; `paths.rs`):

```rust
pub(crate) struct Skeleton {
    /// The enumeration with every after() valued by the placeholder 0.
    paths: Vec<Path>,
    /// Each absolute lock's position (path index, lock index) and the
    /// (kind, val) of its node, in path then lock order.
    afters: Vec<(usize, usize, AbsKind, AfterVal)>,
}
```

`afters` is filled after enumeration. One walk of the tree collects each
`Lock::After` node's `(id, kind, val)` into a map; then every lock of every
path with `kind.is_absolute()` is looked up by `node`. The skeleton is
usable only if ids are unique. The same walk inserts **every** node's id
(not only the `After` nodes) into a `BTreeSet`, and if any id is seen twice
the skeleton is refused (R0 M-1). Every walk this crate builds has unique
ids, but `Evaluator::from_walk` is public and `Walk`'s fields are `pub`
(walk.rs:105-117), so a caller could pass duplicate ids. Direct
enumeration would then keep the *later* of two same-id locks
(`Partial::merge`'s `locks.extend`), and a lookup map might not. So the cell
records **no skeleton** (`None`) in either of two cases:
- an id appears twice in the tree;
- an absolute lock has no `After` node (only a bug can cause this).

That slot's calls then fall back to the direct enumeration, exactly as
today. The fallback adds no new text, error or panic.
`gs_skeleton_fallback_on_duplicate_ids` pins it, and the oracle row
asserts that none of its fixtures takes it.

Re-valuing uses **one** formula shared with `Walker::lock`. A new private
`fn after_fields(kind: AbsKind, unclamped: i64) -> (i64, bool)` returns
`(value, clamped)`, and `Walker::lock` is rewritten to call it. So the two
can never drift. Because the oracle (the direct fn, through `Walker::lock`)
then shares `after_fields` with the code under test, a mistake in it would
show in both. `gs_after_fields_matches_inline_formula` therefore pins
`after_fields` against today's inline expressions (R0 M-5).

**Storage** (`eval.rs`):
- A new field `caches: Arc<SlotCaches>` on `Evaluator` (struct at
  eval.rs:373-394).
- `SlotCaches { skeletons: Box<[[OnceLock<Result<Option<Skeleton>, Error>>; 2]]>, open: Box<[OnceLock<Result<Option<bool>, Error>>]>, enumerations: AtomicU64, open_sweeps: AtomicU64 }`.
  - `skeletons` is indexed `[s][collapse as usize]`.
  - `open` is D2's memo.
- `build` (eval.rs:481-576) creates it with an empty `Arc` in the
  initialiser (eval.rs:528-537). It replaces that with
  `Arc::new(SlotCaches::new(shapes.len()))` **at the same point as
  `ev.shapes = shapes`** (eval.rs:574), so no cell exists before the
  shapes are final.
- `OnceLock` is std since 1.70 (toolchain 1.85.0), so there is no new
  dependency and no re-vendor.
- **Not a `Mutex`, not a shared `HashMap`** (the follow-up's rule; the
  prototype's `PathsMemo` was `Arc<Mutex<HashMap>>`). After its one
  initialisation a cell is read with `OnceLock::get`, which is a lock-free
  acquire load, so the PE workers (`par::try_for_each_ordered`,
  par.rs:254) read it without serialising.

**`member_paths_as` after GS** (paths.rs:762-795):
- The checks run in their current order:
  1. slot range;
  2. `NoEpochAxis`;
  3. `epoch_gone`;
  4. `shape_tree` (a refused slot's error);
  5. `afters_in_range` → `InvalidMember`.
- **Then**, and only then, it reads the cell:
  `self.caches.skeletons[s][c].get_or_init(|| build_skeleton(…))`. The
  `opened` set and the enumeration move inside the initialiser, and the
  initialiser increments `enumerations` (Relaxed).
- `Err(x)` → `Err(x.clone())`.
- `Ok(Some(sk))` → clone `sk.paths`, then for each `afters` entry set
  `unclamped = self.after_unclamped(kind, val, e)` and
  `(value, clamped) = after_fields(kind, unclamped)`.
- `Ok(None)`, or a slot index with no cell (unreachable after the range
  check), → the current direct code.

The direct code stays as one private fn. It is both the fallback and the
oracle of the unit rows.

**Not cached:**
- `shape_paths` (paths.rs:1235-1239) enumerates with an **empty** `opened`
  set, which changes `older()` origins, so the key (s, form) would not
  cover its input. It runs once per slot per `is_lockup` call
  (guard.rs:1789-1791), which is cheap.
- `member_count` (paths.rs:709-734) does not enumerate.

**No new panic.** `after_unclamped`'s unchecked i64 arithmetic
(eval.rs:1198-1207) runs on the same (kind, val, e) that `afters_in_range`
has already valued at that epoch, before the skeleton is read. The
placeholder valuation in the initialiser does no arithmetic.

### D2. A per-slot memo of `open_somewhere`

`open_somewhere(ev, s)` (guard.rs:1419-1444) is a pure function of the
evaluator and s. It reads:
- `slot_refusal(s)`;
- `last_valid_epoch(s)`;
- the constants `MAX_GUARD_EPOCHS` and `GENESIS`;
- `open_test(ev, e, s, GENESIS, Deposits::Window)`.

It takes no tip, lead or context. The thread count does not change its
result (PE, pinned by `pe_open_somewhere_same_at_every_thread_count`).

The body moves unchanged into a private `open_somewhere_uncached`, which
increments `open_sweeps` (Relaxed) just before the sweep, after its three
early returns. Then:
- `open_somewhere` returns
  `ev.caches.open[s].get_or_init(|| open_somewhere_uncached(ev, s)).clone()`.
- For `s ≥ slot_count` (no cell) it returns `open_somewhere_uncached`
  directly, which gives `Ok(None)`, as today (`slot_refusal` and
  `last_valid_epoch` both answer for any s, eval.rs:587-589, 812-818).

The signature is unchanged, and so are every caller and the order of the
checks in `unneeded_consent_warning` (guard.rs:1379-1411). There the
`MAX_GUARD_EPOCHS` line comes before the `open_somewhere` call.

**Errors are memoised too**, unlike the reorder memo (guard.rs, `reorder_row`,
which stores only `Ok`).
- **Why it is exact.** The function is deterministic and `Error: Clone +
  PartialEq` (error.rs:9), so a second call returning the clone of the
  first `Err` is indistinguishable from re-running it.
- **What callers see.** `describe` prints the `Err` ("open: not decided
  (…)", describe.rs:456), and `unneeded_consent_warning` propagates it with
  `?`. Both get the same value as today.
- **Panics.** A panic inside the initialiser propagates, a worker's panic
  is re-raised by `par`, and the cell stays empty (std `OnceLock` contract).
- **Only pure results may be stored (R0 M-2).** Today every error that
  `open_somewhere` and the enumeration return is a pure function of
  (evaluator, s[, form]). FOLLOWUPS `mr-gui-m0-library-api` (M0b) plans a
  cancel flag for long runs, and a cancellation error memoised in a cell
  would be returned forever after. So doc comments on `SlotCaches::open`,
  `SlotCaches::skeletons` and `open_somewhere` say that only results that
  are pure functions of (evaluator, s[, form]) may be stored. Anything that
  depends on context (cancel, progress, a tip) must bypass the cell, as
  `s ≥ slot_count` does.

### D3. Thread safety, and why no clone sees a stale entry

- **Key coverage, skeletons.** A skeleton's inputs are:
  - `shape_tree(s)`;
  - `template_id_limit()` (`walk.next_id`);
  - the `opened` set (from `row(s)` and `units()`);
  - `collapse`.

  The first three are functions of fields that `build` fixes. The fourth is
  the cell's second index.
- **Key coverage, the open memo.** Its inputs are the evaluator and s (D2).
- **Nothing mutates an evaluator after `build`.** `Evaluator` has only
  private fields and no `&mut self` method:
  - none in `eval.rs`;
  - none in the `impl Evaluator` blocks of paths.rs (705, 747, 797, 1064,
    1230).

  A doc comment on `caches` will say that any future `&mut self` method
  must replace the `Arc`.
- **Clones and the cache.** A clone shares the `Arc` (as the reorder memo
  does, eval.rs:416-419), and it has the same inputs, so every entry is
  correct for it.
- **Concurrency.** `get_or_init` runs exactly one initialiser per cell. A
  concurrent caller blocks until that initialiser finishes, then reads the
  stored value.
- **Re-entrancy.** An initialiser never re-enters its own cell:
  - enumeration does not call `member_paths`;
  - the open memo's initialiser runs `par` workers that reach only
    **skeleton** cells, never an open cell;
  - so there is no cycle, and no deadlock.
- **Send and Sync.** Every new type is plain data (`Path`, `AbsKind`,
  `AfterVal`, `Error`, atomics), so `Evaluator` stays `Send + Sync`. A
  compile-time row asserts this.
- **Determinism.** No new code reads a clock, a thread id or the thread
  count. The source scans of `m9_tip` (clock reads) and `m13a_fold_r5`
  (printing outside `out.rs`) are unaffected, because the hooks print
  nothing.

### D4. Output, error order, secrets

- **Output.**
  - No printed text, flag, exit code or refusal changes.
  - No `Error` variant or message is added.
  - So the toolkit manual's `mr` chapter (`45-mr.md`) needs **no change**.
- **Error order.** It is unchanged:
  - D1 keeps `member_paths_as`'s checks before the cache, and the cached
    `Err` equals the one the enumeration returns at every epoch;
  - D2 memoises the whole `Result` of a pure function;
  - `par`'s first-error-in-epoch-order rule is untouched.
- **Debug output.** `impl Debug for Evaluator` (eval.rs:397-411) uses
  `finish_non_exhaustive` and does not name `caches`, so `{:?}` is
  byte-identical and no cache contents can leak.
- **Secrets.** The caches hold only node ids, key indices, lock values and
  errors that callers already receive. An evaluator holds no seed or
  private key.
- **Hooks.** The new `#[doc(hidden)] pub fn path_enumerations(&self) -> u64`
  and `pub fn open_sweeps(&self) -> u64` are test hooks. Nothing in output
  code reads them, as with `reorder_memo_len` (eval.rs:436-441) and
  `par::spawned`.

## Byte-identity pins

Existing pins that must pass unchanged:
- `pe_create_height_table_output_unchanged` (h8, uncapped, Δ 65,536;
  snapshots by `f407627`, one line re-pinned at PR 31);
- the `m11_golden`/`m12_golden` snapshots;
- the journey and vector corpora (drift gate);
- every `m9_guard` text row;
- the PE thread-count equivalence rows (crates/mr-codec/tests/pe_items.rs).
  These build a fresh evaluator per thread count, so the new caches start
  empty for each count.

New golden rows. Each snapshot is written by `mr` built at **`9df167e`**,
with `MR_GS_BASELINE_BIN` set to that binary (the PE convention: without
the variable the row compares). They pass at RED by design. The snapshots
live at `crates/mr-cli/tests/snapshots/gs__{create_height31,decode_marked,verify_marked}_{out,err}.txt`
(R0 M-7). `.gitattributes` keeps `crates/mr-cli/tests/snapshots/** text
eol=lf`, so the files stay LF on the Windows CI leg.
- `gs_create_height31_output_unchanged`: h31 (capped) as in the bench.
- `gs_decode_marked_card_output_unchanged` and
  `gs_verify_marked_card_output_unchanged`: one card on a height axis
  (Δ 65,536, so each open scan runs thousands of epochs), built with
  `m11_common::Fx` with these rows:
  - a consent-marked row that is never open (it prints §3's warning);
  - a consent-marked row that is open;
  - a marked row with the bit clear;
  - an unmarked row.

  The file's doc comment says, as PE's does, that these cards are minted
  at test time by the head library (`m11_common::Fx`). So the decode and
  verify goldens pin the output *for that card*, not the card's bytes;
  the corpus drift gate pins those.

Every new test that reads a file (snapshots, rows) applies
`.replace("\r\n", "\n")` to the text it reads **and** to the process
output before comparing. PE's row normalises only the output. Paths and
the scratch directory are normalised as `crates/mr-cli/tests/pe_items.rs`
`normal` does.

The bench (not a gate) adds a check. At each stage's close every bench
output, `.out`, `.err`, `.dec.out` and `.dec.err`, is compared with `cmp`
against the `9df167e` run, and every one must be identical.

## Tests (RED first, then GREEN; names = TRACE rows, prefix `gs_`)

Fixtures reuse the PE ones where they fit:
- `pe_items.rs`'s `tr16`, `tr16_rows`, `hxa`, and `TWO_AFTERS` (the
  outlives-slot-0 case, whose `member_paths(e, 0)` errs past E_0);
- `m9_common`'s `OWNER_HEIR` and `TRANSPOSED_WAIT`.

Library fixtures use a coarse Δ (≈ 262,144) so the files run in seconds.

**RED commit contents (R0 M-3).** Each stage's RED commit must compile.
Stage 1's RED therefore already contains:
- the extracted private direct fn (the oracle; at RED it is the only
  path);
- `after_fields`, with `Walker::lock` calling it;
- both counting hooks (`path_enumerations`, `open_sweeps`), counting every
  enumeration and every sweep;
- a `#[cfg(test)] fn skeleton_state(&self, s, collapse) -> SkelState`
  hook (`NotBuilt`, `Skeleton`, `Fallback`), which returns `NotBuilt` at
  RED.

So RED means "every row compiles, and the rows labelled RED fail", never
"rows do not compile". Rows that are not labelled RED pass at RED by
design: they pin behaviour that must not change.

**Stage 1, skeletons.** Unit rows live in `paths.rs` `#[cfg(test)]` (test
name `paths::tests::<row>`); library rows live in
`crates/mr-codec/tests/gs_items.rs`.

- `gs_paths_enumerated_once_per_slot` (library, **RED**). It uses a fresh
  tr16 height evaluator with 4 rows at Δ 262,144, under
  `par::with_threads(4)`:
  - run `guard::open_somewhere(ev, s)` for every s;
  - assert `ev.path_enumerations() == S` (one collapsed skeleton per slot,
    slot 0 included);
  - then call `member_key_sets(e, 1)`, which reads the per-subset form
    through `member_leaf_paths`, at e = 0 and at e =
    `last_valid_epoch(1)`, both valid for slot 1 (R0 N-2), and assert
    `S + 1`.

  At RED the hook counts every enumeration, about 2 × epochs × S, so the
  row fails.
- `gs_skeleton_paths_equal_direct_enumeration` (unit). For every fixture,
  slot and form (collapsed and per-subset), the cached `member_paths_as`
  equals the direct enumeration. Equality covers path order and every
  `PathLock` field; an `Err` must be equal too.
  - **Epochs** (R0 M-6, a bounded budget). Visit them in a scrambled order,
    so that the first call to build the cell is at a late epoch:
    - every epoch within ±3 of each point where the shape changes: each
      clamp flip, E_0, E_s, and E_s + 1 … E_s + 2 (`InvalidMember`);
    - every 37th epoch elsewhere in 0 … E_s;
    - one past the last existing epoch (`epoch_gone`);
    - an epochless evaluator at e = 1 (`NoEpochAxis`).

    Fixtures with at most 300 epochs are swept at every epoch. The row
    should run in a few seconds at opt-level 2.
  - **Fixtures** (R0 I-2):
    - tr16 rows (`add-deadline-height`, `Deadline`), Δ 262,144;
    - `OWNER_HEIR` with `keep shift:-6` at Δ 262,144. Its after() is
      1,260,000 + (e − 6) · 262,144, which is < 1 exactly for e ≤ 1, so it
      is clamped at e = 0 and 1 and flips at e = 2. Also `keep shift:+1`;
    - a time-kind `after()`: `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1800000000))))`
      on a `tx(1_200_000)` axis (the m9_guard.rs:1575 shape). Rows:
      - `keep shift:-1`;
      - `keep shift:-1100`. Its after() is 1,800,000,000 +
        (e − 1,100) · 1,200,000, which is < 500,000,000 exactly for
        e ≤ 16, so it is clamped at e ≤ 16 and flips at e = 17. The
        implementer re-checks this arithmetic against the time minimum
        (tree.rs:32-37) and adjusts the shift if the axis' epochs differ;
      - an `add-deadline-time:1` row;
      - an `open` row on the `after()` unit (time kind, origin `Open`);
    - two `after()`s with the **same** (kind, val):
      `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(1260000)),and_v(v:pkh(@2),after(1260000)))))`,
      with rows `keep keep keep`, `keep shift:-6 keep` and `keep keep open`.
      Where miniscript's sanity check allows it, add a variant with both
      locks on one path (`and_v(v:pkh(@1),and_v(v:after(1260000),after(1260000)))`
      or similar). If sanity refuses every one-path form, say so in the
      build log;
    - `TWO_AFTERS` (two height `after()`s in different units; a slot that
      outlives slot 0), with `keep keep open` and `keep keep off`;
    - `TRANSPOSED_WAIT` (an `after()` and an `older()` on one path), on
      the axis m9_guard uses for it;
    - an `open` row on an `older()` unit (origin `Open` for a relative
      lock);
    - `add-wait` (`Added`);
    - `to-deadline` (`Deadline`);
    - a `thresh` with locks, where the two forms differ;
    - a `multi`;
    - a `tr()` key path.
  - **Preconditions asserted in the row**, so the fixtures cannot rot:
    - for each kind (height and time), some lock is `clamped` at one
      epoch and not at another, with `value != unclamped` at the clamped
      epoch;
    - some path holds two locks with equal (kind, val) but different
      `node`s.
  - **An `Err` skeleton:** a `thresh(8, …)` of 15 single keys whose
    per-subset form exceeds `MAX_PATHS` while its collapsed form does not
    (jf2_items.rs:913-916). The library may refuse this template before
    enumeration; if so, the implementer shows that and covers the cached
    `Err` with a synthetic tree in the unit test.
  - The row also asserts that no fixture's cell is in the `Fallback` state
    (`skeleton_state != Fallback`, so the row passes at RED, where it
    reads `NotBuilt`).
- `gs_after_fields_matches_inline_formula` (unit; R0 M-5, I-3).
  `after_fields(kind, u)` equals today's inline `(u.max(kind.minimum()),
  u < kind.minimum())` for both kinds, at u ∈ {i64::MIN / 4, −1, 0,
  minimum − 1, minimum, minimum + 1, 499,999,999, 500,000,000, 2³¹ − 1}.
  The expected values are written out as literals, not computed by the
  formula under test.
- `gs_skeleton_fallback_on_duplicate_ids` (unit; R0 M-1). A `Walk` built
  by hand with two `after()` nodes that share one id, of different values,
  on one path, goes through `Evaluator::from_walk`. If miniscript or the
  walk refuses it there, the implementer builds the evaluator through a
  `#[cfg(test)]` constructor and says so. The row checks:
  - its cell is in the `Fallback` state (`skeleton_state == Fallback`;
    at RED it reads `NotBuilt`, so the row fails);
  - at every epoch, `member_paths` equals the direct enumeration
    (`Partial::merge` keeps the later lock);
  - a tree with unique ids reads `Skeleton`.
- `gs_member_paths_errors_unchanged_and_build_nothing` (library). It
  checks five refusals:
  - slot out of range;
  - `NoEpochAxis`;
  - epoch gone;
  - a refused slot, through `Evaluator::from_walk` with a no-path row;
  - `InvalidMember`.

  Each returns the same `Err` (by `==` and by text) on a cold evaluator
  and on one whose caches are warm. On the cold one,
  `path_enumerations()` stays 0 after the five refusals.
- `gs_skeleton_one_build_under_contention` (library, **RED**: 8
  enumerations against 1; R0 M-3). Eight scoped threads behind a
  `Barrier` call `member_paths(e_i, 1)` at eight different valid epochs on
  a cold evaluator. Each result equals a fresh evaluator's serial result,
  and `path_enumerations() == 1`. A clone taken before warming and a clone
  taken after give equal results, and the clone shares the count.
- `gs_evaluator_send_sync_and_debug_unchanged` (library). The row does two
  things:
  - asserts `fn assert_send_sync<T: Send + Sync>()` on `Evaluator` at
    compile time;
  - checks that `format!("{ev:?}")` is equal before and after warming both
    caches.

**Stage 2, the open memo** (library rows in `gs_items.rs`):

- `gs_open_somewhere_sweeps_once_per_slot` (library, **RED**). The fixture
  is tr16 with three rows at Δ 262,144 (slots 0-3) and marks
  `[Marked{open_consent: true}, Marked{open_consent: false}, Unmarked]`.
  The row first asserts the preconditions that make it fail at RED (R0
  M-3), for slot 1:
  - no refusal;
  - `last_valid_epoch(1)` is `Some`;
  - fewer than `MAX_GUARD_EPOCHS` epochs.

  If tr16's slot 1 is open at epoch 0, the scan is short but still runs
  once per call, which is enough. The implementer may use `OWNER_HEIR`
  `keep shift:+1` instead (never open, pe_items.rs:372-375), with marks
  `[Marked{open_consent: true}]`. The row then runs decode's sequence:
  - `describe::slot_lines(ev, s, Some(&marks))` for every s;
  - then `guard::unneeded_consent_warning(ev, &marks)`.

  `ev.open_sweeps()` must equal the number of slots whose sweep runs (no
  refusal, a valid epoch 0, fewer than `MAX_GUARD_EPOCHS` epochs). At RED
  it is one more per row whose open-consent bit is set.
- `gs_open_somewhere_memo_same_answers` (library). For each answer below,
  the first and second calls on one evaluator are equal to each other and
  to a fresh evaluator's call at `with_threads(1)`, an `Err` by `==` and
  by text (R0 I-1):
  - `Some(true)`: `ev(TWO_AFTERS, hx(D), &["keep keep open"])` ("open, then
    errors": open at epoch 0, erring from 1,303 on, pe_items.rs:357-370).
    This pins that the memo stores the early `Break`, not a later error;
  - `Some(false)`: `ev(OWNER_HEIR, hx(D), &["keep shift:+1"])`;
  - `None` for a refused slot, for a slot with ≥ `MAX_GUARD_EPOCHS`
    epochs, and for `s ≥ slot_count`;
  - `Err`: `ev(TWO_AFTERS, hx(D), &["keep keep off"])`. It must be exactly
    `Err(Error::InvalidMember { epoch: 1_303, slot: 0 })` (pe_items.rs:376-386)
    on the first call, on the second, and on a fresh evaluator at
    `with_threads(1)`.

  On that erring fixture the row also checks that
  `describe::slot_lines(ev, 1, None)` is equal line by line on a cold and
  on a warm evaluator. It contains the line `"  open: not decided ({e})"`
  (describe.rs:456), with `{e}` the `InvalidMember { 1303, 0 }` text, and
  the line is asserted literally.

**CLI goldens** (`crates/mr-cli/tests/gs_items.rs`, **O** rows):
`gs_create_height31_output_unchanged`, `gs_decode_marked_card_output_unchanged`,
`gs_verify_marked_card_output_unchanged`. Byte-identity pins (above) has the
details.

**The rows, exactly (R0 I-3): 12** (P 9, O 3).

| # | Row | Where | Kind | RED? |
|---|---|---|---|---|
| 1 | `gs_skeleton_paths_equal_direct_enumeration` | unit `paths::tests` | P | no |
| 2 | `gs_after_fields_matches_inline_formula` | unit `paths::tests` | P | no |
| 3 | `gs_skeleton_fallback_on_duplicate_ids` | unit `paths::tests` | P | yes (`skeleton_state` reads `NotBuilt` at RED, not `Fallback`) |
| 4 | `gs_paths_enumerated_once_per_slot` | `mr-codec/tests/gs_items.rs` | P | yes |
| 5 | `gs_member_paths_errors_unchanged_and_build_nothing` | `mr-codec/tests/gs_items.rs` | P | no |
| 6 | `gs_skeleton_one_build_under_contention` | `mr-codec/tests/gs_items.rs` | P | yes |
| 7 | `gs_evaluator_send_sync_and_debug_unchanged` | `mr-codec/tests/gs_items.rs` | P | no |
| 8 | `gs_open_somewhere_sweeps_once_per_slot` | `mr-codec/tests/gs_items.rs` | P | yes |
| 9 | `gs_open_somewhere_memo_same_answers` | `mr-codec/tests/gs_items.rs` | P | no |
| 10 | `gs_create_height31_output_unchanged` | `mr-cli/tests/gs_items.rs` | O | no (by design) |
| 11 | `gs_decode_marked_card_output_unchanged` | `mr-cli/tests/gs_items.rs` | O | no (by design) |
| 12 | `gs_verify_marked_card_output_unchanged` | `mr-cli/tests/gs_items.rs` | O | no (by design) |

That is 3 unit, 6 library integration and 3 CLI rows. Any optional-stage
row is added to this table and to the counts in Docs and the Gate.

## Optional stages (separate commits after Stage 2, each exact; take or leave)

These are cheap exact wins seen while reading the code. Each one:
- keeps the pins above green;
- re-runs the bench with the `cmp` check;
- is dropped if its measured gain is within noise.

- **O1. `afters_in_range` from a cached list.** `afters_in_range`
  (paths.rs:738-745) walks the whole tree at every epoch: 15 % of
  instructions on the default run, 8.5 % on the uncapped one. It can
  iterate a per-slot `Vec<(AbsKind, AfterVal)>` of the tree's `After`
  nodes instead. The list is collected by the same `children()`
  traversal (tree.rs:337-343), lives in the same `SlotCaches`, and is
  shared by `member_paths_as` and `member_count`. The list keeps tree
  pre-order (the order `afters_in_range` visits today). The order would
  matter only if a valuation could panic, since a short-circuiting
  conjunction stops at the first `false`. None can: e < 2²⁸, |shift| ≤
  65,535 and Δ < 2³², so every product in `Values::after_value` is below
  2⁶¹ (R0 N-3).
  Row `gs_afters_in_range_from_list_same` (unit, all fixtures and epochs
  above).
- **O2. No eager `Error` on checked arithmetic.**
  `ok_or(Error::GuardArithmetic)` builds and drops an `Error` on every
  call, which is 2.3 % `drop_in_place<Error>` on the uncapped run. The
  sites:
  - paths.rs:1441, 1450, 1491, 1590 (`diff`), 1610 (`ck`), 1708-1709,
    1791;
  - guard.rs:3328 (`plus`), 3461-3466.

  Rewrite each with `match`/`let … else` (or `ok_or_else` **only** if
  `clippy::unnecessary_lazy_evaluations`, which is denied under `-D
  warnings`, stays quiet). The `NoReceivableEpoch` and `Epoch0Invalid`
  sites in guard.rs (651-653, 966, 1012, 1116, 1131, 1856, 2138) run once
  per sweep, not per epoch, so leave them. The same values are returned,
  so there is no new row; the existing `GuardArithmetic` rows and goldens
  pin it.
- **O3. Per-slot correspondence.** `correspond(&mp, &sp)` (paths.rs:1246-1266)
  matches on `leaves`, which are epoch-free (D1). `BTreeMap` equality costs
  7-8 %. The index pairs, or the `Err`, for (s, collapsed) against
  (0, collapsed) could be computed once per slot from the two skeletons.
  - Its callers: `open_test` (guard.rs:3482), `reorder_at`, and
    `lockup_window`/`far_delays` via `removed`.
  - What the change needs: an index-returning variant and a row
    `gs_correspondence_cached_same`.
  - Its catch: unlike O1 and O2, it changes call shapes in `guard.rs`, so
    take it only if Stages 1-2 leave the open scan dominant.

**Not proposed:**
- Skipping `open_test` for slot 0 (it compares slot 0 with itself), or any
  breakpoint analysis: both need an exactness proof or a spec reading.
- Capping the open scan: that is a spec change (§3/§7). For the owner,
  after GS the uncapped open scan is likely still the largest cost of a
  default `create` and of `decode`.

## Docs

- TRACE: a "GS (guard sweep speed)" section after "PE (parallel epoch
  sweeps)" (TRACE_mr_v0_1.md:4365), with:
  - the 12 rows of the table above (spec "—", except the goldens: §7
    create / decode / verify);
  - a "GS build log";
  - the "Counts per phase" table (TRACE_mr_v0_1.md:4533) updated (GS 12:
    P 9, O 3), plus any optional-stage rows, its sums checked by script.
- FOLLOWUPS `mr-guard-sweep-speed`:
  - (1) and (2) are marked resolved at the GREEN commits;
  - its `Where` and `What` are kept;
  - an untaken optional stage is filed as its own `v0.1-nice-to-have`
    entry.
- No spec change. No manual change (no flag or text).

## Gate (phase close; env as in Baseline, `/home/claude/tmpdir` as `TMPDIR`)

nextest is **not installed** on the cloud box (`cargo nextest --version`
prints nothing; R0 M-4), so the gate uses `cargo test`. Where nextest is
installed, `cargo nextest run --locked --workspace --no-fail-fast` plus
`cargo test --locked --workspace --doc` may replace step 1, with the same
counts quoted.

1. `cargo test --locked --workspace --no-fail-fast > /home/claude/tmpdir/gs-test.log 2>&1`.
   Captured **once** (this run includes the doc tests); counts and
   failures are grepped from the log (`grep -E '^test result|FAILED|panicked'`),
   never from a second run.
2. The GS rows by exact name, one invocation per test binary (libtest
   takes several filters with `--exact`):
   ```
   cargo test --locked -p mr-codec --lib -- --exact \
     paths::tests::gs_skeleton_paths_equal_direct_enumeration \
     paths::tests::gs_after_fields_matches_inline_formula \
     paths::tests::gs_skeleton_fallback_on_duplicate_ids
   cargo test --locked -p mr-codec --test gs_items -- --exact \
     gs_paths_enumerated_once_per_slot gs_member_paths_errors_unchanged_and_build_nothing \
     gs_skeleton_one_build_under_contention gs_evaluator_send_sync_and_debug_unchanged \
     gs_open_somewhere_sweeps_once_per_slot gs_open_somewhere_memo_same_answers
   cargo test --locked -p mr-cli --test gs_items -- --exact \
     gs_create_height31_output_unchanged gs_decode_marked_card_output_unchanged \
     gs_verify_marked_card_output_unchanged
   ```
   Each invocation's `running N tests` and `test result: ok. N passed`
   lines are summed. The phase-close commit quotes the matched count
   against TRACE: **3 + 6 + 3 = 12**, plus any optional-stage rows. A short
   or empty count is a FAIL, and so is a count that matches but has a
   failure.
3. `cargo fmt --all --check`.
4. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`.
5. `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace --document-private-items --all-features`.
6. `bash ci/repro/vendor-freshness.sh` (no dependency change expected).
7. `bash scripts/signet-rehearsal/selftest.sh`.
8. The `#[ignore]`d Bitcoin Core rows (repo `CLAUDE.md`, from M14 on). The
   cloud cannot fetch Core, so the phase-close commit cites a **green CI
   `regtest` job on the branch head** (its run URL or id), or Brian's
   `scripts/regtest-spend/run.sh <core-bin-dir>` result. "Unaffected" is
   not enough on its own (R0 M-4).
9. Timing (reported, not a gate): `gs-bench.sh` with the head binary
   (copied out of `$CARGO_TARGET_DIR` as above), 3 runs. Report medians
   beside the baseline table, plus the `cmp` result against the `9df167e`
   outputs. Any bench output difference is a FAIL. A median slower than
   the baseline by more than the noise is reported and explained before
   close.

## Process

1. R0 on this plan to GREEN. Report: `agent-reports/R0-mr-guard-sweep-speed.md`.
2. One implementer in a worktree (TDD):
   - Stage 1: RED (hooks, rows and `9df167e` snapshots), then GREEN.
   - Stage 2: RED, then GREEN.
   - Then any optional stage taken.
3. The mandatory whole-diff adversarial review,
   `agent-reports/whole-diff-mr-guard-sweep-speed-r1.md`, folded to 0
   Critical / 0 Important.
4. Hand the branch to the build thread.

Before dispatch, re-check the inputs as repo `CLAUDE.md` requires (R0 M-4).
The GREEN expires if any of these has moved:
- the spec head (`design/SPEC_refugium_mr1.md`);
- the md-codec rev (`6cf6599`, workspace `Cargo.toml`) and the miniscript
  rev it patches (`Cargo.lock`);
- `guard.rs`, `paths.rs`, `eval.rs`, `par.rs` or `describe.rs` (D2 depends
  on `slot_lines`).

If any has moved, re-check the line numbers and re-run the baseline.

## Fold r1

R0 r1 (`agent-reports/R0-mr-guard-sweep-speed.md`, commit `bc1f933`): RED,
0 Critical / 3 Important / 7 Minor / 3 Nit. Every finding is folded here.

| Finding | Folded as |
|---|---|
| **I-1** The `Err` case of the memo row used `TWO_AFTERS` `keep keep open`, which returns `Ok(Some(true))` | `gs_open_somewhere_memo_same_answers` now takes its `Err` from `keep keep off`. It asserts exactly `InvalidMember { epoch: 1_303, slot: 0 }` on the first call, the second call and a fresh evaluator at one thread (pe_items.rs:376-386). The same fixture covers the literal "open: not decided (…)" line, cold and warm. `keep keep open` is kept as the "open, then errors" `Some(true)` case. |
| **I-2** The oracle row's fixtures never clamp; there is no time kind and no equal-valued pair | New fixtures: `OWNER_HEIR` `keep shift:-6` at Δ 262,144 (clamped at e ≤ 1, flips at e = 2); a time-kind `after(1800000000)` on `tx(1_200_000)` with `shift:-1`, `shift:-1100` (flips at e = 17, re-checked by the implementer), `add-deadline-time:1` and `open`; two `after(1260000)`s with equal values in different branches, plus a one-path variant where sanity allows. `TWO_AFTERS` and `TRANSPOSED_WAIT` are back in the list. Preconditions are asserted in the row: a clamp flip per kind, and an equal-valued pair on one path. |
| **I-3** 11 rows were claimed but 10 listed | A table of exactly 12 rows (3 unit, 6 library, 3 CLI; P 9, O 3). The two added rows are `gs_after_fields_matches_inline_formula` (M-5) and `gs_skeleton_fallback_on_duplicate_ids` (M-1). Docs, the Counts line and gate step 2 all say 12. |
| **M-1** Duplicate node ids would make the skeleton and the direct path disagree | D1 records ids from every node. Any duplicate makes the cell `Fallback` (direct enumeration). New unit row `gs_skeleton_fallback_on_duplicate_ids`. |
| **M-2** Memoising an `Err` is exact only while errors are deterministic | D2 adds doc comments on `SlotCaches::open`/`skeletons` and on `open_somewhere`: only pure results may be stored, and a cancel, progress or tip outcome must bypass the cell (FOLLOWUPS `mr-gui-m0-library-api` M0b). |
| **M-3** RED preconditions and labels | `gs_open_somewhere_sweeps_once_per_slot` names its fixture and asserts that slot 1's sweep runs. `gs_skeleton_one_build_under_contention` is labelled RED. A "RED commit contents" paragraph covers the oracle fn, `after_fields`, both counters and the `skeleton_state` hook, so every row compiles at RED. The table gives each row's RED status. |
| **M-4** nextest is absent; the dispatch re-check is incomplete; the Core rows | The gate uses `cargo test`, with per-binary `--exact` invocations whose counts are summed (3 + 6 + 3 = 12). The expiry clause adds the spec head, the md-codec and miniscript revs, and `describe.rs`. Gate step 8 requires a cited green CI `regtest` job (or Brian's run) on the branch head. |
| **M-5** The oracle shares `after_fields` with the code under test | New unit row `gs_after_fields_matches_inline_formula`, against literal expected values at the boundary points R0 lists. |
| **M-6** The oracle row's runtime is unbounded | The epoch budget is ±3 around every shape change (clamp flips, E_0, E_s, E_s + 1 … + 2), a stride of 37 elsewhere, and a full sweep for fixtures of ≤ 300 epochs. |
| **M-7** The snapshot paths were not named | `crates/mr-cli/tests/snapshots/gs__{create_height31,decode_marked,verify_marked}_{out,err}.txt` (LF by `.gitattributes`). The doc comment says the decode and verify cards are minted at test time, so the goldens pin output given that card. |
| **N-1** The call counts in "Why" | Corrected: `decode` scans twice only for rows with `open_consent: true`. `verify` scans only through `unneeded_consent_warning` (verify.rs:653-656). `export` scans once per slot. |
| **N-2** `member_key_sets` epochs must be valid for slot 1 | The row names e = 0 and e = `last_valid_epoch(1)`. |
| **N-3** O1's order claim | O1 keeps tree pre-order and says why order is moot: no valuation can overflow (e < 2²⁸, \|shift\| ≤ 65,535, Δ < 2³², so every product is below 2⁶¹). |
