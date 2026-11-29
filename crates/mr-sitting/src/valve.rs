//! The W1b valve (spec §3.3 step 4): once memory is locked, an allocation
//! that fails (the lock limit) unlocks everything (`munlockall`) once and is
//! tried again, so the limit never ends a session in an abort that leaves
//! the RAM folder behind. The unlock is reported as ST-HARD-01 `lock its
//! memory in RAM`, once, before the next text.
//!
//! It also zeroes every block before it frees it, and resizes a block by
//! allocating the new one, copying, then zeroing and freeing the old one (no
//! resize in place), so a freed copy of a secret leaves no bytes in freed
//! memory on any kernel (FOLLOWUPS w1t-valve-zero-on-free).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// 0: never unlocked; else the errno of the allocation that failed.
static UNLOCKED: AtomicI32 = AtomicI32::new(0);

/// `System`, with the valve.
pub struct Valve;

fn again<F: Fn() -> *mut u8>(f: F) -> *mut u8 {
    let p = f();
    if !p.is_null() {
        return p;
    }
    let e = std::io::Error::last_os_error()
        .raw_os_error()
        .unwrap_or(libc::ENOMEM)
        .max(1);
    if UNLOCKED
        .compare_exchange(0, e, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        // SAFETY: no arguments.
        unsafe { libc::munlockall() };
        return f();
    }
    p
}

// SAFETY: every method defers to `System`, retrying a failed allocation once;
// `realloc` is `alloc`, a copy of the kept bytes and `dealloc`, and `dealloc`
// only writes zeros into the block it is given before freeing it.
unsafe impl GlobalAlloc for Valve {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        again(|| unsafe { System.alloc(l) })
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        again(|| unsafe { System.alloc_zeroed(l) })
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        // SAFETY: the caller guarantees `n` is non-zero and, rounded up to
        // `l.align()`, fits an isize; `l.align()` is a valid alignment.
        let nl = unsafe { Layout::from_size_align_unchecked(n, l.align()) };
        // SAFETY: `nl` has a non-zero size.
        let q = unsafe { self.alloc(nl) };
        if !q.is_null() {
            // SAFETY: `p` holds `l.size()` bytes and `q` holds `n`; both are
            // live, so they do not overlap.
            unsafe { std::ptr::copy_nonoverlapping(p, q, l.size().min(n)) };
            // SAFETY: `p` is a live block of this allocator with layout `l`.
            unsafe { self.dealloc(p, l) };
        }
        // A null `q` leaves `p` live and unchanged, as `GlobalAlloc` requires.
        q
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: `p` holds `l.size()` writable bytes until it is freed below.
        unsafe { libc::explicit_bzero(p.cast(), l.size()) };
        // SAFETY: `p` was allocated by `System` (through `alloc`) with `l`.
        unsafe { System.dealloc(p, l) }
    }
}

/// ST-HARD-01 `lock its memory in RAM` (with the failed allocation's OS
/// error) if the valve has fired and it has not been reported; `None` after
/// the first time. The caller shows it as a line of the current screen.
pub fn take_report() -> Option<String> {
    static DONE: AtomicBool = AtomicBool::new(false);
    let e = UNLOCKED.load(Ordering::SeqCst);
    if e == 0 || DONE.swap(true, Ordering::SeqCst) {
        return None;
    }
    let ok = || Ok(());
    let fail = || Err(std::io::Error::from_raw_os_error(e));
    let mut out = Vec::new();
    crate::hardening::harden_with(
        &crate::hardening::Steps {
            core: &ok,
            dumpable: &ok,
            mlock: &fail,
        },
        &mut out,
    );
    Some(String::from_utf8_lossy(&out).trim_end().to_owned())
}

/// The valve made to fire as if an allocation failed with `errno` (§T9.3's
/// third leg of `ms_w1t_wait_text_lock`; a test seam).
#[cfg(test)]
pub fn fire_for_test(errno: i32) {
    UNLOCKED.store(errno.max(1), Ordering::SeqCst);
}

/// Whether the valve has unlocked memory (§T9.3's lock test).
pub fn fired() -> bool {
    UNLOCKED.load(Ordering::SeqCst) != 0
}

/// The valve's zero-on-free rows (FOLLOWUPS w1t-valve-zero-on-free). The
/// unit-test binary's global allocator is this valve (main.rs), so plain
/// `Vec`s exercise it. Each freed block is read back through
/// `/proc/self/mem` (a file read, not a Rust read of freed memory) with a
/// live guard block after it, so it stays in the heap; bytes `[32, N)` are
/// checked, clear of the allocator's own bookkeeping words.
#[cfg(test)]
mod tests {
    use std::alloc::Layout;
    use std::fs::File;
    use std::hint::black_box;
    use std::os::unix::fs::FileExt;

    const N: usize = 4096;
    const MARK: u8 = 0xA5;

    /// Marker bytes left in `[32, N)` of the block that was at `addr`,
    /// read through /proc/self/mem (a file read, not a Rust read of freed memory).
    fn residue(mem: &File, addr: usize) -> usize {
        let mut buf = [0u8; N];
        mem.read_exact_at(&mut buf, addr as u64).unwrap();
        buf[32..].iter().filter(|&&b| b == MARK).count()
    }

    /// A freed block holds no byte of what it held.
    #[test]
    fn ms_valve_free_zeroes() {
        let mem = File::open("/proc/self/mem").unwrap();
        let block = black_box(vec![MARK; N]);
        let guard = black_box(vec![1u8; 64]);
        let addr = block.as_ptr() as usize;
        drop(block);
        let left = residue(&mem, addr);
        drop(guard);
        assert_eq!(left, 0, "freed block keeps {left} marker bytes");
    }

    /// A grown block moves, keeps its bytes, and its old block reads zero.
    #[test]
    fn ms_valve_realloc_grow_zeroes_old() {
        let mem = File::open("/proc/self/mem").unwrap();
        let mut v = black_box(vec![MARK; N]);
        let guard = black_box(vec![1u8; 64]);
        let addr = v.as_ptr() as usize;
        v.reserve_exact(16 * N);
        let v = black_box(v);
        let moved = v.as_ptr() as usize != addr;
        let left = residue(&mem, addr);
        drop(guard);
        assert!(moved, "the grown block did not move");
        assert!(v.iter().all(|&b| b == MARK), "contents not copied");
        assert_eq!(left, 0, "old block keeps {left} marker bytes");
    }

    /// A shrunk block keeps its head, and the old block's tail reads zero.
    #[test]
    fn ms_valve_realloc_shrink_zeroes_old() {
        let mem = File::open("/proc/self/mem").unwrap();
        let mut v = black_box(vec![MARK; N]);
        let guard = black_box(vec![1u8; 64]);
        let addr = v.as_ptr() as usize;
        v.truncate(100);
        v.shrink_to_fit();
        let v = black_box(v);
        let left = residue(&mem, addr);
        drop(guard);
        assert!(
            v.len() == 100 && v.iter().all(|&b| b == MARK),
            "contents not copied"
        );
        assert_eq!(left, 0, "old block keeps {left} marker bytes");
    }

    /// A realloc that cannot be met returns null, fires the valve, and leaves
    /// the old block live and unchanged (a guard row: GREEN before the fix).
    /// Run it under nextest (one process per test): `fired()` is process-wide.
    #[test]
    fn ms_valve_realloc_fail_keeps_block() {
        let l = Layout::from_size_align(N, 1).unwrap();
        // SAFETY: non-zero size; the block is freed below.
        let p = unsafe { std::alloc::alloc(l) };
        assert!(!p.is_null());
        // SAFETY: p is a live block of N bytes.
        unsafe { p.write_bytes(MARK, N) };
        // SAFETY: p was allocated with l; the size does not overflow isize when rounded to align 1.
        let q = unsafe { std::alloc::realloc(p, l, isize::MAX as usize - N) };
        assert!(q.is_null(), "an impossible realloc succeeded");
        // SAFETY: a failed realloc leaves p live and unchanged.
        let kept = unsafe { std::slice::from_raw_parts(p, N) }
            .iter()
            .all(|&b| b == MARK);
        assert!(super::fired(), "the valve did not fire");
        // SAFETY: p is live, allocated with l.
        unsafe { std::alloc::dealloc(p, l) };
        assert!(kept, "the block changed when realloc failed");
    }
}
