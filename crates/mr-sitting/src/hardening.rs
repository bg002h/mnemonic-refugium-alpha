//! Hardening (spec §3.3 step 4, E-SIT-48): no core dump, not dumpable,
//! memory locked, after the refusals that read no secret and before the
//! first that can. A failure prints ST-HARD-01 once and the run goes on.

use std::io::{self, Write};

/// The three steps, each `Ok` or the OS error; a test passes its own.
pub struct Steps<'a> {
    /// `setrlimit(RLIMIT_CORE, 0)`.
    pub core: &'a dyn Fn() -> io::Result<()>,
    /// `prctl(PR_SET_DUMPABLE, 0)`.
    pub dumpable: &'a dyn Fn() -> io::Result<()>,
    /// `lock_writable` (W1b): `mlock2` of every private writable mapping, then
    /// `mlockall(MCL_FUTURE | MCL_ONFAULT)`.
    pub mlock: &'a dyn Fn() -> io::Result<()>,
}

/// One hardening step: `Ok` or the OS error.
type Step<'a> = &'a dyn Fn() -> io::Result<()>;

/// ST-HARD-01's end: the next step, and that the run goes on (E-SIT-47).
pub const NEXT: &str = "For real funds, stop now (Ctrl-C) and run mr-sitting from the mr-sitting-stick on an offline computer; mr-sitting goes on";

/// Runs `steps`; each failure writes ST-HARD-01 to `err`.
pub fn harden_with(steps: &Steps<'_>, err: &mut dyn Write) {
    // ST-HARD-01's `<what>` and `<risk>` (E-SIT-47).
    let all: [(&str, &str, Step<'_>); 3] = [
        (
            "turn core dumps off",
            "if mr-sitting crashes, this computer can write its memory, seeds included, to a file on its disk",
            steps.core,
        ),
        (
            "mark this process undumpable",
            "other programs of this user can read the seeds in mr-sitting's memory",
            steps.dumpable,
        ),
        (
            "lock its memory in RAM",
            "this computer can write the seeds in mr-sitting's memory to its disk (swap)",
            steps.mlock,
        ),
    ];
    for (what, risk, step) in all {
        if let Err(e) = step() {
            let _ = writeln!(err, "warning: could not {what} ({e}): {risk}. {NEXT}");
        }
    }
}

/// §T9.1: the TUI keeps each ST-HARD-01 for the `Start` screen instead of
/// writing it to stderr; set before [`harden`] when the run will open the TUI.
static KEEP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static KEPT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// The run will open the TUI: keep the warnings (§T9.1).
pub fn keep_for_tui() {
    KEEP.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// The warnings kept so far, one per ST-HARD-01, in the order they were said.
pub fn kept() -> Vec<String> {
    KEPT.lock().map(|k| k.clone()).unwrap_or_default()
}

/// The real steps, ST-HARD-01 on stderr; once per process (E-SIT-48).
pub fn harden() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(harden_now);
}

fn harden_now() {
    fn check(r: libc::c_int) -> io::Result<()> {
        if r == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
    let core = || {
        let zero = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `zero` is a valid rlimit that outlives the call.
        check(unsafe { libc::setrlimit(libc::RLIMIT_CORE, &zero) })
    };
    // SAFETY: PR_SET_DUMPABLE takes one integer argument.
    let dumpable = || check(unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) });
    let mlock = lock_writable;
    let steps = Steps {
        core: &core,
        dumpable: &dumpable,
        mlock: &mlock,
    };
    if KEEP.load(std::sync::atomic::Ordering::SeqCst) {
        let mut buf: Vec<u8> = Vec::new();
        harden_with(&steps, &mut buf);
        if let Ok(mut k) = KEPT.lock() {
            k.extend(String::from_utf8_lossy(&buf).lines().map(str::to_owned));
        }
    } else {
        harden_with(&steps, &mut io::stderr());
    }
}

/// W1b (spec §3.3 step 4): `mlock2(MLOCK_ONFAULT)` of every private writable
/// mapping (`rw` and `p` in `/proc/self/maps`: heap, stacks, `.data`, `.bss`),
/// then `mlockall(MCL_FUTURE | MCL_ONFAULT)` for what is mapped later.
/// Read-only file pages (code, rodata) hold no secret and are never written
/// to swap, so they stay unlocked. The first error is the one returned.
fn lock_writable() -> io::Result<()> {
    let maps = std::fs::read_to_string("/proc/self/maps")?;
    let mut first_err = None;
    for l in maps.lines() {
        let mut it = l.split_whitespace();
        let (Some(range), Some(perms)) = (it.next(), it.next()) else {
            continue;
        };
        if !perms.starts_with("rw") || !perms.ends_with('p') {
            continue;
        }
        let Some((a, b)) = range.split_once('-') else {
            continue;
        };
        let (Ok(a), Ok(b)) = (usize::from_str_radix(a, 16), usize::from_str_radix(b, 16)) else {
            continue;
        };
        // SAFETY: a range of this process's own mapping.
        let r = unsafe { libc::mlock2(a as *const libc::c_void, b - a, libc::MLOCK_ONFAULT) };
        if r != 0 && first_err.is_none() {
            first_err = Some(io::Error::last_os_error());
        }
    }
    if let Some(e) = first_err {
        return Err(e);
    }
    // SAFETY: mlockall takes flags only.
    if unsafe { libc::mlockall(libc::MCL_FUTURE | libc::MCL_ONFAULT) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Steps, harden_with};
    use std::io;

    #[test]
    fn ms_start_hardening_warning() {
        // ST-HARD-01's end, spelled out (E-SIT-47).
        const N: &str = "For real funds, stop now (Ctrl-C) and run mr-sitting from the mr-sitting-stick on an offline computer; mr-sitting goes on";
        let ok = || Ok(());
        let fail = || Err(io::Error::other("nope"));
        let mut err = Vec::new();
        harden_with(
            &Steps {
                core: &ok,
                dumpable: &ok,
                mlock: &fail,
            },
            &mut err,
        );
        assert_eq!(
            String::from_utf8(err).unwrap(),
            format!(
                "warning: could not lock its memory in RAM (nope): this computer can write the seeds in mr-sitting's memory to its disk (swap). {}\n",
                N
            )
        );
        // Each step names its own `<what>`; the run goes on after each.
        let mut err = Vec::new();
        harden_with(
            &Steps {
                core: &fail,
                dumpable: &fail,
                mlock: &ok,
            },
            &mut err,
        );
        assert_eq!(
            String::from_utf8(err).unwrap(),
            format!(
                "warning: could not turn core dumps off (nope): if mr-sitting crashes, this computer can write its memory, seeds included, to a file on its disk. {n}\n\
                 warning: could not mark this process undumpable (nope): other programs of this user can read the seeds in mr-sitting's memory. {n}\n",
                n = N
            )
        );
        // Nothing failed: nothing printed.
        let mut err = Vec::new();
        harden_with(
            &Steps {
                core: &ok,
                dumpable: &ok,
                mlock: &ok,
            },
            &mut err,
        );
        assert!(err.is_empty());
    }
}
