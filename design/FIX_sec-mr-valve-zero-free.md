# FIX: sec-mr-valve-zero-free (mr-sitting's valve zeroes every block it frees)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Class: other (not a funds path). Track: small (no flag, type,
command or holder-visible text). Base: origin/master dd5bea698b8e484cfb29fb441c8acb28d3a975a6; every line number below
is at that base. Gate: `scripts/valve-zero-free-fix-gate.sh` (committed with this document; its header says what it
does not cover).

## 1. Rows this closes

| Row (coordinator `status/secret-criticals.md`) | Grade | What this FIX does |
|---|---|---|
| w1t-signal-heap-prefill-tui-intermittent | I | closes it: the stale freed seed-table copy is zeroed when it is freed (section 6 is the build-time proof) |
| w3-c1-heap-residue (mr half only) | C | the mr-sitting belt: freed copies are zeroed whatever the kernel's `init_on_free`. The kernel half (refugium-offline-os `image/kernel/sitting.config`, `CONFIG_INIT_ON_FREE_DEFAULT_ON`) stays open and is NOT this FIX's |
| w1t-heap-fragment-typed-line | M | closes it in the same way (a fragment in a freed chunk); the row did not reproduce on the base (section 6), so its close rests on the unit rows |

FOLLOWUPS lines this closes: `w1t-valve-zero-on-free` (design/FOLLOWUPS.md:9642-9644), `w1t-signal-heap-prefill-tui-intermittent`
(:9648, :9652), `w1t-heap-fragment-typed-line` (:9627). The three `owed-to-build` lines in the author report are direct-pushed before the build. After the merge, a direct
push appends for each of `w1t-valve-zero-on-free`, `w1t-signal-heap-prefill-tui-intermittent` and
`w1t-heap-fragment-typed-line` a line with the same keys and `status=closed@<merge commit sha>` (no FOLLOWUPS line in
this PR).

## 2. Defect

`crates/mr-sitting/src/valve.rs:47-49`: `Valve::dealloc` is `System.dealloc(p, l)`; `:44-46` `realloc` is
`System.realloc(p, l, n)`. glibc neither clears a freed chunk nor the old chunk a moving realloc leaves, nor the tail an
in-place shrink splits off. So any plain (non-`Zeroizing`) copy of a secret that the code makes and drops, and any
`Vec`/`String` that grows or shrinks while holding one (a `Zeroizing` value included: `Zeroizing` wipes only the buffer
it drops, not the old buffers its growth left behind), stays readable in freed heap until the chunk is reused. The
sitting stick's kernel does not set `init_on_free` (w3-c1). The heap-residue script's prefill TUI signal row reads such a
copy (`seed table 1 words 4-5`) after the cooperative stop: 44 of 100 runs FOUND on the base under host load
(section 6), against 1 in 21 when the row was filed.

## 3. Rule (spec delta)

`design/SPEC_mr_sitting.md` §3.3 step 4, after L122-124 ("A global allocator wraps the system one: ... so ST-HARD-01
may print once mid-session."), add three lines (block `docs` below, first hunk):

"The same allocator writes zeros over every block before it frees it, and resizes a block by allocating the new one,
copying the kept bytes, then zeroing and freeing the old one (never in place), so a block this allocator frees holds no
byte of what it held, whatever the kernel's `init_on_free`; a resize that cannot be met leaves the old block as it was."

Decided edge cases:
- Zeroing uses `libc::explicit_bzero(p, l.size())` (glibc and musl both export it; the vendored `libc` declares it for
  both), which the compiler may not elide. Bytes beyond `l.size()` in the chunk (malloc's rounding) were never written
  by Rust and are not zeroed.
- `realloc` always moves, grow or shrink, so no in-place shrink tail and no in-place-grow path stays unzeroed. The new
  block comes from `self.alloc` (so the valve's retry-after-`munlockall` applies to it as to any allocation); on null it
  returns null and leaves `p` live and unchanged (the `GlobalAlloc` contract); else it copies `min(l.size(), n)` bytes
  and frees `p` through `self.dealloc` (zeroed).
- `alloc` and `alloc_zeroed` are unchanged.
- No printed text, exit code or flag changes. No toolkit-manual lockstep (no `mr` or `md-cli` flag or text).

Block `docs` (the spec sentence and the four TRACE rows, after `ms_w1b_valve_tui_once`):

<!-- gate:diff docs -->
```diff
diff --git i/design/SPEC_mr_sitting.md w/design/SPEC_mr_sitting.md
index dc0820b56..d4212b439 100644
--- i/design/SPEC_mr_sitting.md
+++ w/design/SPEC_mr_sitting.md
@@ -122,6 +122,9 @@ public (I6); secrets come only from the TUI or stdin (note S6).
    (RS Q5: secret-handling defects never gate). A global allocator wraps the system one: an allocation that fails while
    locked calls `munlockall()` once and tries again; before the next text, ST-HARD-01 "lock its memory in RAM" prints once with
    that allocation's OS error (in the TUI a line of the current screen, §3.7), so ST-HARD-01 may print once mid-session.
+   The same allocator writes zeros over every block before it frees it, and resizes a block by allocating the new one,
+   copying the kept bytes, then zeroing and freeing the old one (never in place), so a block this allocator frees holds no
+   byte of what it held, whatever the kernel's `init_on_free`; a resize that cannot be met leaves the old block as it was.
 5. **Stick detection and the network test** (§3.4), with the network the plan or `--network`
    names.
 6. **Logging-terminal check** (§3.6).
diff --git i/design/TRACE_mr_sitting.md w/design/TRACE_mr_sitting.md
index e4e4d1253..a73e4dcd8 100644
--- i/design/TRACE_mr_sitting.md
+++ w/design/TRACE_mr_sitting.md
@@ -238,6 +238,10 @@ phase adds its rows.
 | ms_w1b_sit_locked_at_start | §3.3 step 4, W1b (plan row) | under `prlimit --memlock=8388608`: `sit --plan plan-k.txt` to the start screen ST-START-06 | `VmLck` of the process in `/proc/<pid>/status` above 0; every `rw-p` mapping in `/proc/<pid>/smaps` has `lo` in its `VmFlags`; no ST-HARD-01 |
 | ms_w1b_valve_unlocks | §3.3 step 4, the valve, W1b (plan row) | under `prlimit --memlock=3145728`: plan-full's session and the closing `ready` | exit 0; the closing check passes; ST-HARD-01 `lock its memory in RAM (Cannot allocate memory (os error 12))` exactly once, and the line after it is the next text (`its letter is K (read from its words)`) |
 | ms_w1b_valve_tui_once | §3.3 step 4, the valve, base §3.7, W1b (review r1 I-2) | TUI under `W1B_MEMLOCK=3000000`: start C's session to the ST-PL-04 screen | exactly one screen row holds ST-HARD-01 `could not lock its memory in RAM (` |
+| ms_valve_free_zeroes | §3.3 step 4, the valve's zero on free (unit; FOLLOWUPS w1t-valve-zero-on-free, w1t-signal-heap-prefill-tui-intermittent) | unit, through the global allocator: a 4096-byte `Vec` of 0xA5 with a live 64-byte guard allocated after it, dropped, then its range read through `/proc/self/mem` | bytes 32 to 4095 of the freed block hold no 0xA5 |
+| ms_valve_realloc_grow_zeroes_old | §3.3 step 4, the valve's resize (unit; FOLLOWUPS w1t-valve-zero-on-free) | unit: as ms_valve_free_zeroes, the `Vec` grown with `reserve_exact(65536)` instead of dropped | the block moved; the grown `Vec` holds the 4096 bytes 0xA5; bytes 32 to 4095 of the old block hold no 0xA5 |
+| ms_valve_realloc_shrink_zeroes_old | §3.3 step 4, the valve's resize (unit; FOLLOWUPS w1t-valve-zero-on-free) | unit: as ms_valve_free_zeroes, the `Vec` truncated to 100 bytes and `shrink_to_fit` instead of dropped | the `Vec` holds 100 bytes 0xA5; bytes 32 to 4095 of the old block hold no 0xA5 |
+| ms_valve_realloc_fail_keeps_block | §3.3 step 4, the valve's resize (unit; guard row) | unit: `std::alloc::realloc` of a live 4096-byte block of 0xA5 to `isize::MAX - 4096` bytes | null; the valve fired (`valve::fired()`); the block still holds its 4096 bytes 0xA5 |
 | ms_w1b_signals_spawn_fails | §3.5, W1b (plan row) | unit: `install_signals_with` with a spawn that fails, then one that works | after the failed spawn SIGINT, SIGTERM and SIGHUP keep the default action; after the good spawn each has a handler |
 | ms_w1t_hot_line_letter | §T11.1 (R6) | plan-full.txt to the end | I2 `hot B 12 <i> <C>`, `<C>` ST-HOT-04's letter; no token of I2 other than the first of its line is a BIP-39 English word (the phone wallet seed's word 1 is in no line; review r1 I-9's text) |
 | ms_w1t_hot_line_bad_letter | §T11.1 | `handback::parse` with `hot B 12 3 orbit`, `hot B 12 3 Q`; with `hot b 12 3 C`, `hot B 18 3 C`, `hot B 12 03 C`, `hot B 12 3` | ST-FILE-09 `the hot child's letter is one capital letter A to P`, both; ST-FILE-09 `hot is a letter A to P, 12 or 24, an index (0 to 2147483647, no leading zero) and the child's letter A to P`, all four |
```

## 4. Code delta

`crates/mr-sitting/src/valve.rs` module doc (after L5), the `GlobalAlloc` SAFETY comment (L36) and `realloc`/`dealloc`
(L44-49). Applied after the `tests` block:

<!-- gate:diff code -->
```diff
diff --git i/crates/mr-sitting/src/valve.rs w/crates/mr-sitting/src/valve.rs
index d4d1228db..5aeabac58 100644
--- i/crates/mr-sitting/src/valve.rs
+++ w/crates/mr-sitting/src/valve.rs
@@ -3,6 +3,11 @@
 //! tried again, so the limit never ends a session in an abort that leaves
 //! the RAM folder behind. The unlock is reported as ST-HARD-01 `lock its
 //! memory in RAM`, once, before the next text.
+//!
+//! It also zeroes every block before it frees it, and resizes a block by
+//! allocating the new one, copying, then zeroing and freeing the old one (no
+//! resize in place), so a freed copy of a secret leaves no bytes in freed
+//! memory on any kernel (FOLLOWUPS w1t-valve-zero-on-free).
 
 use std::alloc::{GlobalAlloc, Layout, System};
 use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
@@ -33,7 +38,9 @@ fn again<F: Fn() -> *mut u8>(f: F) -> *mut u8 {
     p
 }
 
-// SAFETY: every method defers to `System`, retrying a failed call once.
+// SAFETY: every method defers to `System`, retrying a failed allocation once;
+// `realloc` is `alloc`, a copy of the kept bytes and `dealloc`, and `dealloc`
+// only writes zeros into the block it is given before freeing it.
 unsafe impl GlobalAlloc for Valve {
     unsafe fn alloc(&self, l: Layout) -> *mut u8 {
         again(|| unsafe { System.alloc(l) })
@@ -42,9 +49,25 @@ unsafe impl GlobalAlloc for Valve {
         again(|| unsafe { System.alloc_zeroed(l) })
     }
     unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
-        again(|| unsafe { System.realloc(p, l, n) })
+        // SAFETY: the caller guarantees `n` is non-zero and, rounded up to
+        // `l.align()`, fits an isize; `l.align()` is a valid alignment.
+        let nl = unsafe { Layout::from_size_align_unchecked(n, l.align()) };
+        // SAFETY: `nl` has a non-zero size.
+        let q = unsafe { self.alloc(nl) };
+        if !q.is_null() {
+            // SAFETY: `p` holds `l.size()` bytes and `q` holds `n`; both are
+            // live, so they do not overlap.
+            unsafe { std::ptr::copy_nonoverlapping(p, q, l.size().min(n)) };
+            // SAFETY: `p` is a live block of this allocator with layout `l`.
+            unsafe { self.dealloc(p, l) };
+        }
+        // A null `q` leaves `p` live and unchanged, as `GlobalAlloc` requires.
+        q
     }
     unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
+        // SAFETY: `p` holds `l.size()` writable bytes until it is freed below.
+        unsafe { libc::explicit_bzero(p.cast(), l.size()) };
+        // SAFETY: `p` was allocated by `System` (through `alloc`) with `l`.
         unsafe { System.dealloc(p, l) }
     }
 }
```

## 5. RED rows (unit, `crates/mr-sitting/src/valve.rs` `mod tests`; TRACE rows in block `docs`)

The unit-test binary of `mr-sitting` is built from `main.rs`, whose `#[global_allocator]` is `valve::Valve`
(main.rs:200-201), so plain `Vec`s go through the real valve. Each row reads the freed block back through
`/proc/self/mem` (a file read, not a Rust read of freed memory), with a live 64-byte guard allocated after it so the
block stays a heap chunk (not merged into the top chunk, not trimmed), and counts 0xA5 bytes in `[32, 4096)`: the whole block
except glibc's free-list words (the first 16 or 32 bytes of a free chunk). Bytes 0 to 31 are not checked. A mutant that zeroes fewer bytes, or
starts later, leaves markers there and fails.

| Row | Base (seen) | After the fix (seen, prototype) |
|---|---|---|
| ms_valve_free_zeroes | FAIL `freed block keeps 4064 marker bytes` | PASS |
| ms_valve_realloc_grow_zeroes_old | FAIL `old block keeps 4064 marker bytes` | PASS |
| ms_valve_realloc_shrink_zeroes_old | FAIL `old block keeps 4024 marker bytes` | PASS |
| ms_valve_realloc_fail_keeps_block | PASS (guard row: a failed resize must leave the block) | PASS |

<!-- gate:diff tests -->
```diff
diff --git i/crates/mr-sitting/src/valve.rs w/crates/mr-sitting/src/valve.rs
index d4d1228db..2de5bb110 100644
--- i/crates/mr-sitting/src/valve.rs
+++ w/crates/mr-sitting/src/valve.rs
@@ -83,3 +83,101 @@ pub fn fire_for_test(errno: i32) {
 pub fn fired() -> bool {
     UNLOCKED.load(Ordering::SeqCst) != 0
 }
+
+/// The valve's zero-on-free rows (FOLLOWUPS w1t-valve-zero-on-free). The
+/// unit-test binary's global allocator is this valve (main.rs), so plain
+/// `Vec`s exercise it. Each freed block is read back through
+/// `/proc/self/mem` (a file read, not a Rust read of freed memory) with a
+/// live guard block after it, so it stays in the heap; bytes `[32, N)` are
+/// checked, clear of the allocator's own bookkeeping words.
+#[cfg(test)]
+mod tests {
+    use std::alloc::Layout;
+    use std::fs::File;
+    use std::hint::black_box;
+    use std::os::unix::fs::FileExt;
+
+    const N: usize = 4096;
+    const MARK: u8 = 0xA5;
+
+    /// Marker bytes left in `[32, N)` of the block that was at `addr`,
+    /// read through /proc/self/mem (a file read, not a Rust read of freed memory).
+    fn residue(mem: &File, addr: usize) -> usize {
+        let mut buf = [0u8; N];
+        mem.read_exact_at(&mut buf, addr as u64).unwrap();
+        buf[32..].iter().filter(|&&b| b == MARK).count()
+    }
+
+    /// A freed block holds no byte of what it held.
+    #[test]
+    fn ms_valve_free_zeroes() {
+        let mem = File::open("/proc/self/mem").unwrap();
+        let block = black_box(vec![MARK; N]);
+        let guard = black_box(vec![1u8; 64]);
+        let addr = block.as_ptr() as usize;
+        drop(block);
+        let left = residue(&mem, addr);
+        drop(guard);
+        assert_eq!(left, 0, "freed block keeps {left} marker bytes");
+    }
+
+    /// A grown block moves, keeps its bytes, and its old block reads zero.
+    #[test]
+    fn ms_valve_realloc_grow_zeroes_old() {
+        let mem = File::open("/proc/self/mem").unwrap();
+        let mut v = black_box(vec![MARK; N]);
+        let guard = black_box(vec![1u8; 64]);
+        let addr = v.as_ptr() as usize;
+        v.reserve_exact(16 * N);
+        let v = black_box(v);
+        let moved = v.as_ptr() as usize != addr;
+        let left = residue(&mem, addr);
+        drop(guard);
+        assert!(moved, "the grown block did not move");
+        assert!(v.iter().all(|&b| b == MARK), "contents not copied");
+        assert_eq!(left, 0, "old block keeps {left} marker bytes");
+    }
+
+    /// A shrunk block keeps its head, and the old block's tail reads zero.
+    #[test]
+    fn ms_valve_realloc_shrink_zeroes_old() {
+        let mem = File::open("/proc/self/mem").unwrap();
+        let mut v = black_box(vec![MARK; N]);
+        let guard = black_box(vec![1u8; 64]);
+        let addr = v.as_ptr() as usize;
+        v.truncate(100);
+        v.shrink_to_fit();
+        let v = black_box(v);
+        let left = residue(&mem, addr);
+        drop(guard);
+        assert!(
+            v.len() == 100 && v.iter().all(|&b| b == MARK),
+            "contents not copied"
+        );
+        assert_eq!(left, 0, "old block keeps {left} marker bytes");
+    }
+
+    /// A realloc that cannot be met returns null, fires the valve, and leaves
+    /// the old block live and unchanged (a guard row: GREEN before the fix).
+    /// Run it under nextest (one process per test): `fired()` is process-wide.
+    #[test]
+    fn ms_valve_realloc_fail_keeps_block() {
+        let l = Layout::from_size_align(N, 1).unwrap();
+        // SAFETY: non-zero size; the block is freed below.
+        let p = unsafe { std::alloc::alloc(l) };
+        assert!(!p.is_null());
+        // SAFETY: p is a live block of N bytes.
+        unsafe { p.write_bytes(MARK, N) };
+        // SAFETY: p was allocated with l; the size does not overflow isize when rounded to align 1.
+        let q = unsafe { std::alloc::realloc(p, l, isize::MAX as usize - N) };
+        assert!(q.is_null(), "an impossible realloc succeeded");
+        // SAFETY: a failed realloc leaves p live and unchanged.
+        let kept = unsafe { std::slice::from_raw_parts(p, N) }
+            .iter()
+            .all(|&b| b == MARK);
+        assert!(super::fired(), "the valve did not fire");
+        // SAFETY: p is live, allocated with l.
+        unsafe { std::alloc::dealloc(p, l) };
+        assert!(kept, "the block changed when realloc failed");
+    }
+}
```

The RED command (from the tree root; `JOBS` defaults to 2):

<!-- gate:red -->
```sh
cargo nextest run --locked -p mr-sitting --build-jobs "${JOBS:-2}" -j "${JOBS:-2}" --no-fail-fast -E 'test(/(^|::)ms_valve_(free_zeroes|realloc_grow_zeroes_old|realloc_shrink_zeroes_old|realloc_fail_keeps_block)$/)'
```

On the base with block `tests` applied it exits 100 and prints (seen 2026-11-22; 4064 = 4096 - 32, every checked byte; the shrink row's 4024 is that less the bytes glibc's own header and list words of the split-off free chunk overwrite):

<!-- gate:expect -->
```text
freed block keeps 4064 marker bytes
old block keeps 4064 marker bytes
old block keeps 4024 marker bytes
4 tests run: 1 passed, 3 failed
```

With block `code` applied too it exits 0 and prints:

<!-- gate:green -->
```text
4 tests run: 4 passed
```

## 6. Heap-residue evidence (build-time; gdb, about 18 s a run)

Binary: `cargo build --locked -p mr-sitting` (debug profile, opt-level 2), `target/debug/mr-sitting`.

Base (dd5bea698), run by the author 2026-11-22, host load 40-70:
- `python3 scripts/sitting-heap-residue.py --bin target/debug/mr-sitting --scenario prefill --mode tui --exit signal`
  100 times (four parallel loops of 25, each its own `--work /scratch/cache/<name>-heapw<k>`): 44 FOUND (each `5 hits`), 56 CLEAN, 0 NO DUMP.
- `python3 scripts/sitting-heap-residue.py --bin target/debug/mr-sitting --scenario typed --mode line --exit normal`
  once: CLEAN (exit 0, 0 hits). The M row w1t-heap-fragment-typed-line did not reproduce; its close rests on the
  unit rows.

Build-time acceptance on the fixed binary (the builder runs these and quotes the counts in the GREEN commit):
1. The same 100-run loop of the prefill TUI signal row, `bash scripts/valve-heap-loop.sh target/debug/mr-sitting`
   (committed with this FIX: four parallel loops of 25, each its own `--work`; it prints one count line
   `runs 100: FOUND <n> CLEAN <n> NO_DUMP <n>`, exit 0 only when it reads `FOUND 0 CLEAN 100 NO_DUMP 0`): 100 CLEAN. Any FOUND is a copy zero-on-free does not reach (a
   live block, a stack, or memory freed outside the Rust allocator): the builder STOPs and reports the hit lines; the
   row stays open.
2. `python3 scripts/sitting-heap-residue.py --bin target/debug/mr-sitting` once (both scenarios, both modes, every
   exit: 12 rows): no row FOUND, every row CLEAN except that a typed TUI row ending NO DUMP is re-run once and, if it
   ends NO DUMP again, is recorded as the script's known `heap-script-tui-typed-desync` (no dump, so neither CLEAN nor
   FOUND; the script then exits 2).

Author's pre-build run on a binary built from base + block `code` (2026-11-22, same loop, same host load): 100 CLEAN,
0 FOUND, 0 NO DUMP (base: 44 FOUND). The full 12-row set on the same binary: 11 rows CLEAN;
typed TUI normal NO DUMP (and a re-run timed out at 580 s): the known `heap-script-tui-typed-desync`, not a FOUND.

## 7. Tests that change

None of the existing rows changes. Rows to watch (they depend on how much memory the session locks), all GREEN in the
gate's `suite` stage with the fix: `ms_w1b_valve_unlocks`, `ms_w1b_valve_tui_once`, `ms_w1b_lock_holds_8m`,
`ms_w1b_sit_locked_at_start`, `ms_w1t_wait_text_lock`. Four new rows (section 5), four new TRACE rows (block `docs`).

## 8. Scope (what this does NOT close)

- Live allocations at a process end that frees nothing: the 5 s `STOP_GRACE` fallback `_exit(1)` (wipe.rs:567, 676,
  ST-END-18) and a panic that aborts. Zero-on-free acts only when a block is freed.
- The kernel half of w3-c1 (refugium-offline-os `init_on_free`), stacks, registers, kernel pty and pipe buffers, swap.
- Memory a C library allocates with `malloc` directly (not through the Rust allocator); mr-sitting's own code makes no
  such allocation holding a secret.
- Typed TUI residue: the typed TUI rows end `NO DUMP` on the base and on the fix (the script's known
  `heap-script-tui-typed-desync`, accepted in section 6 step 2), so w3-c1's mr-half evidence covers the prefill TUI
  and both line scenarios only; the typed TUI paths are unmeasured.
- Memlock: a resize of a glibc mmapped chunk (128 KiB and up) used `mremap` and now holds the old and the new block at
  once, so under a tight memlock limit the valve can fire earlier than before and print ST-HARD-01 where it did
  not. It fails closed (the valve unlocks, the session goes on). Only `root` is measured at 8 MiB
  (`ms_w1b_lock_holds_8m`); no full sitting is.
- A block freed by another allocator or by a thread glibc caches is not this allocator's: the spec sentence claims
  only the blocks the valve frees.
- Cost: every resize copies (a `Vec` that doubles copies O(total) bytes, as a moving realloc already did), and every
  free writes its size in zeros. mr-sitting's buffers are small (a sitting is kilobytes to a few MiB), so this is
  accepted; no timing row exists to change.

## 9. Gate

`bash scripts/valve-zero-free-fix-gate.sh` (stages text, red, green, docs, suite, lints, self-test) at the base: every
stage PASS. Run by the author 2026-11-22: text, red (exit 100, every expect line), green, docs
(spec-gate-mr-sitting.sh 0 misses), suite (`377 tests run: 377 passed, 1 skipped`), lints (fmt, clippy, doc) and self-test
all PASS. The build gate is still full CI on the build PR (every job of ci.yml and trace.yml).

## 10. Build order (one PR)

1. RED commit: block `tests`, block `docs` (spec sentence and TRACE rows). The RED command prints section 5's expect
   lines.
2. GREEN commit: block `code`. The RED command prints `4 tests run: 4 passed`; the full CI suite; section 6's runs on
   the fixed binary, counts quoted in the commit message.
3. After merge (direct push, not in the PR): the three `status=closed@<merge commit sha>` lines of section 1.
