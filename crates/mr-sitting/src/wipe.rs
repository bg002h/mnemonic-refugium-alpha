//! The RAM folder, the session lock and the wipe (spec §3.5); the wipe's
//! signal and panic paths are built at S10-S11.

use std::fs::File;
use std::path::{Path, PathBuf};

/// `statfs` `f_type` of tmpfs and ramfs.
const TMPFS_MAGIC: i64 = 0x0102_1994;
const RAMFS_MAGIC: i64 = 0x8584_58f6;

/// `$XDG_RUNTIME_DIR` when it is set, absolute, an existing directory on
/// tmpfs or ramfs that holds no folder of another user at
/// `refugium-sitting` (the RAM folder's parent, E-SIT-45); else `None`.
pub fn runtime_dir() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    // SAFETY: `geteuid` has no preconditions.
    runtime_dir_as(p, unsafe { libc::geteuid() })
}

/// [`runtime_dir`] for the path `p` and the user `euid` (a seam: a test
/// cannot make a folder of another user).
pub fn runtime_dir_as(p: PathBuf, euid: u32) -> Option<PathBuf> {
    if !p.is_absolute() || !p.is_dir() {
        return None;
    }
    if foreign_folder(&p, euid) {
        return None;
    }
    ram_dir(p)
}

/// `p` when it is absolute, an existing directory and on tmpfs or ramfs (base §3.5's test
/// without E-SIT-45's folder check: the kit commands' K9 test), else `None`.
pub fn ram_dir(p: PathBuf) -> Option<PathBuf> {
    if !p.is_absolute() || !p.is_dir() {
        return None;
    }
    let c = std::ffi::CString::new(p.to_str()?).ok()?;
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c` is a NUL-terminated path and `st` a valid out-buffer.
    if unsafe { libc::statfs(c.as_ptr(), &mut st) } != 0 {
        return None;
    }
    // `f_type`'s type differs by target.
    #[allow(clippy::unnecessary_cast)]
    let t = st.f_type as i64;
    (t == TMPFS_MAGIC || t == RAMFS_MAGIC).then_some(p)
}

/// Whether `runtime/refugium-sitting` is a folder whose owner is not `euid`
/// (E-SIT-45: such a folder is neither wiped nor used; ST-RAM-01).
pub fn foreign_folder(runtime: &Path, euid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(runtime.join(Ram::NAME)).is_ok_and(|m| m.is_dir() && m.uid() != euid)
}

/// ST-LINK-01's text: `what` is `a link to <target>` or `a file`.
pub fn st_link_01(path: &Path, what: &str) -> String {
    format!(
        "warning: {} was {what}, and mr-sitting never makes one there: another program or person made it, as an attacker does to make mr-sitting overwrite or delete other files; mr-sitting deleted it without following or opening it, so no other file was changed",
        path.display()
    )
}

/// ST-LINK-01's `what` for an entry that is a link.
fn link_what(path: &Path) -> String {
    let target = std::fs::read_link(path).unwrap_or_default();
    format!("a link to {}", target.display())
}

/// E-SIT-45, E-SIT-46: a link at `path` is unlinked (never followed);
/// `Ok(Some(ST-LINK-01))` when one was there, `Ok(None)` when none was.
pub fn remove_link(path: &Path) -> std::io::Result<Option<String>> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => {
            let what = link_what(path);
            std::fs::remove_file(path)?;
            Ok(Some(st_link_01(path, &what)))
        }
        _ => Ok(None),
    }
}

/// The session lock: an exclusive `flock` on
/// `$XDG_RUNTIME_DIR/refugium-sitting.lock` (created 0600). The file is never
/// unlinked: dropping the lock only releases the `flock` (spec §3.5).
pub struct Lock {
    _file: File,
}

/// Why the lock was not taken.
#[derive(Debug)]
pub enum LockError {
    /// Held by another process (ST-START-02).
    Held,
    /// The file could not be opened or locked.
    Io(std::io::Error),
}

impl Lock {
    /// Takes the lock in `runtime`.
    pub fn take(runtime: &Path) -> Result<Lock, LockError> {
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::OpenOptionsExt;
        let path = runtime.join("refugium-sitting.lock");
        // O_NOFOLLOW: a link here (E-SIT-45 removes one first) is refused,
        // never followed.
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&path)
            .map_err(LockError::Io)?;
        // SAFETY: a valid open descriptor.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            let e = std::io::Error::last_os_error();
            return Err(if e.raw_os_error() == Some(libc::EWOULDBLOCK) {
                LockError::Held
            } else {
                LockError::Io(e)
            });
        }
        Ok(Lock { _file: file })
    }
}

/// The RAM folder `$XDG_RUNTIME_DIR/refugium-sitting/` (spec §3.5): made
/// mode 0700 when the session starts making keys, holds I3 as `plates`, and
/// is wiped (every file overwritten with zeros, `fsync`ed, unlinked, then
/// the folder removed) when the session ends.
pub struct Ram {
    dir: PathBuf,
}

impl Ram {
    /// The folder's name under the runtime folder.
    pub const NAME: &'static str = "refugium-sitting";

    /// Makes the folder (mode 0700) under `runtime`.
    pub fn create(runtime: &Path) -> std::io::Result<Ram> {
        use std::os::unix::fs::DirBuilderExt;
        let dir = runtime.join(Ram::NAME);
        std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
        register_dir(Some(dir.clone()));
        Ok(Ram { dir })
    }

    /// The path of `name` in the folder (ST-PL-01's `<path>`, E-SIT-54).
    pub fn file_path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Writes `bytes` as `name` atomically: `<name>.tmp` (0600), write,
    /// `fsync`, rename; `Some(ST-LINK-01)` as [`write_atomic`].
    pub fn put(&self, name: &str, bytes: &[u8]) -> std::io::Result<Option<String>> {
        write_atomic(&self.dir.join(name), bytes)
    }

    /// Wipes one file of the folder if it is there (zeros, `fsync`,
    /// unlink); a failure prints ST-HARD-02 through `say`. A link there is
    /// unlinked, never followed: `Some(ST-LINK-01)` (E-SIT-46).
    pub fn wipe_one(&self, name: &str, say: &mut dyn FnMut(&str)) -> Option<String> {
        let p = self.dir.join(name);
        let Ok(m) = std::fs::symlink_metadata(&p) else {
            return None;
        };
        if m.file_type().is_symlink() {
            return match remove_link(&p) {
                Ok(w) => w,
                Err(e) => {
                    say(&hard_02(&e, &p));
                    None
                }
            };
        }
        if let Err(e) = zero(&p).and_then(|()| std::fs::remove_file(&p)) {
            say(&hard_02(&e, &p));
        }
        None
    }

    /// The folder's path.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The wipe (§3.5): see [`wipe`]; `code` is the stop's exit code.
    pub fn wipe(self, code: u8, say: &mut dyn FnMut(&str)) -> u8 {
        // Held to the end: a signal that arrives meanwhile waits for it, so
        // the process never ends with this wipe half done.
        let _busy = WIPING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        register_dir(None);
        wipe(&self.dir, &remove_any, code, say)
    }
}

/// Removes a file or an empty folder.
pub fn remove_any(p: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(p)?.is_dir() {
        std::fs::remove_dir(p)
    } else {
        std::fs::remove_file(p)
    }
}

/// Overwrites the file with zeros of its length and `fsync`s it.
pub(crate) fn zero(p: &Path) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    // O_NOFOLLOW: a link swapped in for the file after the caller's check is
    // refused (ELOOP), never written through. O_NONBLOCK: a FIFO swapped in
    // fails the open (ENXIO) instead of blocking the wipe.
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)?;
    let m = f.metadata()?;
    if !m.is_file() {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let len = m.len();
    let zeros = [0u8; 4096];
    let mut left = len;
    while left > 0 {
        let n = usize::try_from(left.min(4096)).unwrap_or(4096);
        f.write_all(&zeros[..n])?;
        left -= n as u64;
    }
    f.sync_all()
}

/// `<path>.tmp` (mode 0600), write, `fsync`, rename onto `path`; the
/// `.tmp` is removed again if any step after its creation fails. Whatever
/// is at `<path>.tmp` first (E-SIT-46): a link is unlinked, never
/// followed, and its ST-LINK-01 is the `Some` of the result; any other
/// entry but a folder (an earlier write's leftover) is unlinked, never
/// opened; a folder fails as `<path>.tmp is a folder`. The `.tmp` is then
/// made with `O_EXCL`, so no existing file is ever written through.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<Option<String>> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut warning = None;
    match std::fs::symlink_metadata(&tmp) {
        Ok(m) if m.file_type().is_symlink() => warning = remove_link(&tmp)?,
        Ok(m) if m.is_dir() => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("{} is a folder", tmp.display()),
            ));
        }
        Ok(_) => std::fs::remove_file(&tmp)?,
        Err(_) => {}
    }
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    let go = || -> std::io::Result<()> {
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    };
    let r = go();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r.map(|()| warning)
}

/// ST-HARD-02's text.
fn hard_02(e: &std::io::Error, path: &Path) -> String {
    format!(
        "warning: the plates file could not be wiped ({e}): delete {} now",
        path.display()
    )
}

/// The wipe of a folder with `remove` as the removal of each file and then
/// of the folder (spec §3.5): every regular file is overwritten with zeros,
/// `fsync`ed, then removed; each failure prints ST-HARD-02 through `say`
/// (one text per file) and the wipe goes on. The result is `code`, the stop's exit code,
/// unchanged.
pub fn wipe(
    dir: &Path,
    remove: &dyn Fn(&Path) -> std::io::Result<()>,
    code: u8,
    say: &mut dyn FnMut(&str),
) -> u8 {
    let mut failed = false;
    let mut note = |p: &Path, e: &std::io::Error, folder: bool| {
        // A path already gone (the other wipe, the signal's or the stop's,
        // got there first) is wiped, not a failure.
        if e.kind() == std::io::ErrorKind::NotFound {
            return;
        }
        // Every surviving file is named, one text per file; the folder is
        // named only when no file was, since a folder that fails because a
        // named file stays adds nothing to the holder's list.
        if folder && failed {
            return;
        }
        failed = true;
        say(&hard_02(e, p));
    };
    // The folder is opened once, O_DIRECTORY|O_NOFOLLOW, and every entry is
    // reached through that descriptor (`/proc/self/fd/<n>`), so a swap of
    // `dir` for a link after the caller's check changes nothing: the wipe
    // never lists, zeroes or removes anything in the link's target. Where
    // there is no /proc, the path is used as before.
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(dir);
    let via = match &held {
        Ok(h) if Path::new("/proc/self/fd").is_dir() => {
            Some(PathBuf::from(format!("/proc/self/fd/{}", h.as_raw_fd())))
        }
        Ok(_) => Some(dir.to_path_buf()),
        Err(_) => None,
    };
    if let Some(Ok(rd)) = via.as_ref().map(std::fs::read_dir) {
        let via = via.as_deref().unwrap_or(dir);
        for e in rd.flatten() {
            let p = via.join(e.file_name());
            let shown = dir.join(e.file_name());
            if !std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file()) {
                continue;
            }
            let r = zero(&p).and_then(|()| remove(&p));
            if let Err(err) = r {
                note(&shown, &err, false);
            }
        }
    }
    if let Err(err) = remove(dir) {
        note(dir, &err, true);
    }
    code
}

/// What the stale check found at the RAM folder's path (§3.5, E-SIT-45).
pub enum Stale {
    /// Nothing there.
    None,
    /// A folder of this user, now wiped: ST-START-01.
    Folder,
    /// Anything else (a link, a file), now unlinked, never followed or
    /// opened: ST-LINK-01's text.
    Removed(String),
}

/// The stale check at start (E-SIT-45), failure texts through `say`. The
/// caller has made sure no folder of another user is there
/// ([`runtime_dir`]).
pub fn wipe_stale(dir: &Path, say: &mut dyn FnMut(&str)) -> Stale {
    let Ok(m) = std::fs::symlink_metadata(dir) else {
        return Stale::None;
    };
    if m.is_dir() {
        wipe(dir, &remove_any, 0, say);
        return Stale::Folder;
    }
    let what = if m.file_type().is_symlink() {
        link_what(dir)
    } else {
        "a file".to_owned()
    };
    match std::fs::remove_file(dir) {
        Ok(()) => Stale::Removed(st_link_01(dir, &what)),
        Err(e) => {
            say(&hard_02(&e, dir));
            Stale::None
        }
    }
}

/// Everything a signal or a stop must undo: the RAM folder
/// and (once written) the hand-back's path for ST-END-04.
struct Live {
    dir: Option<PathBuf>,
    hand_back: Option<PathBuf>,
    /// Every hand-back file this session renamed (§T7.4), in the order made.
    replaced: Vec<PathBuf>,
    /// What the closing-out path holds, for ST-END-04's `<check>`.
    check: Check,
    /// The SeedHammer may still hold this sitting's sealed payload (S3 K8:
    /// K7.2 step 4 to ST-SH-16, a device left holding it included).
    device: bool,
}

/// What the closing-out path holds (§T15.1's ST-END-04 `<check>`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Check {
    /// No I9 is there: the check was not run (or its result was renamed).
    NotRun,
    /// An I9 with `result fail` is there.
    Failed,
    /// An I9 with `result pass` is there.
    Passed,
}

/// Held by [`Ram::wipe`] for its whole run (see there).
static WIPING: std::sync::Mutex<()> = std::sync::Mutex::new(());

static LIVE: std::sync::Mutex<Live> = std::sync::Mutex::new(Live {
    dir: None,
    hand_back: None,
    replaced: Vec::new(),
    check: Check::NotRun,
    device: false,
});

fn live() -> std::sync::MutexGuard<'static, Live> {
    LIVE.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Records the RAM folder the signal path wipes (`None`: it is gone).
pub fn register_dir(d: Option<PathBuf>) {
    live().dir = d;
}

/// Records that the hand-back is written, for ST-END-04.
pub fn register_hand_back(p: PathBuf) {
    live().hand_back = Some(p);
}

/// §T7.4: the hand-back at `from` was renamed to `to`; no hand-back is at its
/// path until the next one is written (ST-Q-01 and ST-END-03 then apply).
pub fn register_replaced(to: PathBuf) {
    let mut l = live();
    l.hand_back = None;
    l.replaced.push(to);
}

/// The `<replaced>` fill of ST-Q-01 and ST-END-03 (§T8): empty unless a hand-back
/// was renamed and none is written since.
pub fn replaced_clause() -> String {
    clause_of(&live())
}

fn clause_of(l: &Live) -> String {
    if l.hand_back.is_some() || l.replaced.is_empty() {
        return String::new();
    }
    let files: Vec<String> = l.replaced.iter().map(|p| p.display().to_string()).collect();
    format!(
        ". Every file named {} is a hand-back of seeds that no longer exist: use none of them in mr-gui",
        files.join(", ")
    )
}

/// ST-END-03 with its `<replaced>` fill.
pub fn st_end_03() -> String {
    format!("{ST_END_03}{}", replaced_clause())
}

/// The hand-back's path once written, and what the closing-out path holds:
/// the state ST-Q-02 and ST-END-04 read.
pub fn written_state() -> Option<(PathBuf, Check)> {
    let l = live();
    l.hand_back.clone().map(|h| (h, l.check))
}

/// Records whether the SeedHammer may still hold the sealed payload (K8).
pub fn register_device(may_hold: bool) {
    live().device = may_hold;
}

/// K8's `<custody>`: what a SeedHammer out of the holder's custody means for the
/// seeds (K19 STOP-4), the tail ST-Q-02, ST-END-04 and ST-SH-22 share.
pub const CUSTODY_TAIL: &str = "your seeds stand while the plates password paper is in your custody; if that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it";

/// ST-Q-02's `<device>` (K11): empty unless the device may hold the payload.
pub fn device_q02() -> String {
    if live().device {
        format!(
            " The SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper. If the SeedHammer leaves your custody before that, {CUSTODY_TAIL}."
        )
    } else {
        String::new()
    }
}

/// ST-END-04's `<device>` (K11): empty unless the device may hold the payload.
pub fn device_end04() -> String {
    device_text(live().device)
}

/// ST-END-04's and ST-END-17's `<device>` (K11) for `device` (the device may hold the
/// payload); the caller reads `device` itself, so a caller already holding [`live`]'s lock
/// reads it under that lock.
fn device_text(device: bool) -> String {
    if device {
        format!(
            "; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper. If the SeedHammer leaves your custody before that, {CUSTODY_TAIL}"
        )
    } else {
        String::new()
    }
}

/// Records what the closing-out path holds.
pub fn register_check(check: Check) {
    live().check = check;
}

/// ST-END-03.
pub const ST_END_03: &str = "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";

/// ST-END-04.
pub fn st_end_04(path: &Path, check: Check) -> String {
    let clause = match check {
        Check::NotRun => {
            "; the wallet check was not run: run it before any deposit, as mr-gui lists it"
        }
        Check::Failed => "; the wallet check failed: mr-gui will not take deposits to this wallet",
        Check::Passed => "",
    };
    format!(
        "mr-sitting: the sitting stopped after the hand-back was written: the hand-back {} is kept (take it to mr-gui to make the wallet card, its mr1 strings), the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted{clause}{}",
        path.display(),
        device_end04()
    )
}

/// Set once the session printed its end text; the 5 s fallback then prints
/// [`ST_END_18`] only.
static END_PRINTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Records that the session printed its end text (ST-END-03 or ST-END-04).
pub fn mark_end_printed() {
    END_PRINTED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Test accessor: whether the end text was marked printed.
#[cfg(test)]
pub fn end_printed() -> bool {
    END_PRINTED.load(std::sync::atomic::Ordering::SeqCst)
}

/// Test accessor: clears the mark.
#[cfg(test)]
pub fn reset_end_printed() {
    END_PRINTED.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// ST-END-16: the fallback, no hand-back written yet (E-SIT-62).
pub const ST_END_16: &str = "mr-sitting: the session stopped before the hand-back was written: the plates file is wiped and nothing is kept, but mr-sitting ended before it could wipe the seeds in its memory: turn this computer off before you use it for anything else. The roots and seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";

/// ST-END-17: the fallback, hand-back written (E-SIT-62); the clause is the
/// phone wallet one when the check was not run, ST-END-04's failed clause when
/// it failed, none when it passed; then ST-END-04's `<device>` (K8, K11) for `device`.
pub fn st_end_17(path: &Path, check: Check, device: bool) -> String {
    let clause = match check {
        Check::NotRun => {
            "; the phone wallet check was not run: run it before any deposit, as mr-gui's list of checks for the card says"
        }
        Check::Failed => "; the wallet check failed: mr-gui will not take deposits to this wallet",
        Check::Passed => "",
    };
    format!(
        "mr-sitting: the session stopped after the hand-back was written: the hand-back {} is kept (take it to mr-gui to make the card) and the plates file is wiped, but mr-sitting ended before it could wipe the seeds in its memory: turn this computer off before you use it for anything else{clause}{}",
        path.display(),
        device_text(device)
    )
}

/// ST-END-18: the fallback after an end text was printed (E-SIT-62).
pub const ST_END_18: &str = "mr-sitting: a check was still running after the stop, so mr-sitting ended before it could wipe the seeds in its memory: turn this computer off before you use it for anything else";

/// The write end of the signal pipe.
static PIPE_W: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn on_signal(sig: libc::c_int) {
    let b = u8::try_from(sig).unwrap_or(0);
    let fd = PIPE_W.load(std::sync::atomic::Ordering::Relaxed);
    // SAFETY: `write` is async-signal-safe; `fd` is the pipe's write end.
    unsafe {
        libc::write(fd, std::ptr::addr_of!(b).cast(), 1);
    }
}

/// How long the watcher waits for the session to stop itself after the
/// first signal, before it falls back to wiping and exiting by itself.
pub const STOP_GRACE: std::time::Duration = std::time::Duration::from_secs(5);

/// Set by the watcher on the first signal: the session is to stop.
static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The stop pipe's ends: the read end is polled by the blocked reads, the
/// write end gets one byte on the first signal and is never read.
static STOP_R: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
static STOP_W: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

/// Where the stop stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    /// No signal has ended the grace.
    Running,
    /// `main` reported the worker joined.
    Done,
    /// The grace ran out: the watcher wipes and exits itself.
    Fallback,
}

static END: std::sync::Mutex<End> = std::sync::Mutex::new(End::Running);
static END_CV: std::sync::Condvar = std::sync::Condvar::new();

/// The closing-check run threads alive (see [`RunGuard`]).
static RUNS: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
static RUNS_CV: std::sync::Condvar = std::sync::Condvar::new();

/// Whether a signal asked the session to stop.
pub fn stop_requested() -> bool {
    STOP.load(std::sync::atomic::Ordering::SeqCst)
}

/// The stop pipe's read end for `poll`; negative while no signals are
/// installed (`poll` ignores a negative fd).
pub fn stop_fd() -> i32 {
    STOP_R.load(std::sync::atomic::Ordering::Relaxed)
}

/// Asks the session to stop: sets the flag and makes the stop pipe readable.
/// Idempotent.
pub(crate) fn request_stop() {
    STOP.store(true, std::sync::atomic::Ordering::SeqCst);
    let fd = STOP_W.load(std::sync::atomic::Ordering::Relaxed);
    if fd >= 0 {
        let b = 1u8;
        // SAFETY: `fd` is the stop pipe's write end; one valid byte.
        unsafe {
            libc::write(fd, std::ptr::addr_of!(b).cast(), 1);
        }
    }
}

/// A closing-check run thread that is alive: [`finished`] waits for it.
pub struct RunGuard(());

impl RunGuard {
    /// Counts one live run thread; dropping the guard uncounts it.
    pub fn start() -> Self {
        *RUNS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
        Self(())
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        let mut n = RUNS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *n = n.saturating_sub(1);
        RUNS_CV.notify_all();
    }
}

/// `main`'s call after the worker joined: waits up to [`STOP_GRACE`] for
/// live closing-check run threads (they own seeds), then tells the watcher
/// the session is done. If the watcher already fell back, parks for ever:
/// the watcher's `_exit` ends the process.
pub fn finished() {
    {
        let n = RUNS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = RUNS_CV
            .wait_timeout_while(n, STOP_GRACE, |n| *n > 0)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
    let mut e = END
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match *e {
        End::Running => {
            *e = End::Done;
            END_CV.notify_all();
        }
        End::Done => {}
        End::Fallback => {
            drop(e);
            loop {
                std::thread::park();
            }
        }
    }
}

/// SIGINT, SIGTERM and SIGHUP (§3.5): a watcher thread asks the session to
/// stop (the blocked reads return `None`, the worker takes its own stop path:
/// the wipe, ST-END-03 or ST-END-04, exit 1). Only if the session has not
/// finished within [`STOP_GRACE`] does the watcher wipe the RAM folder,
/// unlink the lock, print the text and exit 1 itself.
pub fn install_signals() {
    install_signals_with(&|f| {
        std::thread::Builder::new()
            .name("mr-sitting-signals".into())
            .stack_size(SIGNALS_STACK)
            .spawn(f)
            .map(drop)
    });
}

/// The watcher thread's stack: its deepest measured use is 44 kB (W1b).
pub const SIGNALS_STACK: usize = 64 << 10;

/// Spawns a thread running `f`.
pub type Spawn<'a> = &'a dyn Fn(Box<dyn FnOnce() + Send>) -> std::io::Result<()>;

/// `install_signals` with its spawn passed in: the handlers are installed
/// only once the watcher runs, so a failed spawn leaves each signal's
/// default action (the process ends; the next `sit`'s stale wipe takes the
/// plates file, §3.5) rather than a pipe nobody reads.
pub fn install_signals_with(spawn: Spawn<'_>) {
    use std::io::Read;
    use std::os::fd::FromRawFd;
    // Both pipes are non-blocking: a flood of signals cannot block a handler.
    let flags = libc::O_CLOEXEC | libc::O_NONBLOCK;
    let mut fds = [0i32; 2];
    // SAFETY: a valid two-int out-buffer.
    if unsafe { libc::pipe2(fds.as_mut_ptr(), flags) } != 0 {
        return;
    }
    let mut stop = [0i32; 2];
    // SAFETY: a valid two-int out-buffer.
    if unsafe { libc::pipe2(stop.as_mut_ptr(), flags) } != 0 {
        // SAFETY: both ends of the signal pipe are ours.
        unsafe {
            libc::close(fds[0]);
            libc::close(fds[1]);
        }
        return;
    }
    // SAFETY: `fds[0]` is the pipe's read end, owned by the thread.
    let rd = unsafe { std::fs::File::from_raw_fd(fds[0]) };
    let watcher = Box::new(move || {
        // The read end is non-blocking: wait for it with `poll`.
        let mut p = libc::pollfd {
            fd: std::os::fd::AsRawFd::as_raw_fd(&rd),
            events: libc::POLLIN,
            revents: 0,
        };
        loop {
            // SAFETY: one valid pollfd.
            let r = unsafe { libc::poll(&mut p, 1, -1) };
            if r > 0 {
                break;
            }
            if r < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                return;
            }
        }
        let mut rd = &rd;
        let mut b = [0u8; 1];
        if rd.read_exact(&mut b).is_err() {
            return;
        }
        request_stop();
        let e = END
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (mut e, _) = END_CV
            .wait_timeout_while(e, STOP_GRACE, |e| *e == End::Running)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *e == End::Done {
            return;
        }
        *e = End::Fallback;
        drop(e);
        stop_on_signal();
    });
    if spawn(watcher).is_err() {
        // SAFETY: the pipes' ends are ours; no handler writes to them.
        unsafe {
            libc::close(fds[1]);
            libc::close(stop[0]);
            libc::close(stop[1]);
        }
        return;
    }
    STOP_R.store(stop[0], std::sync::atomic::Ordering::Relaxed);
    STOP_W.store(stop[1], std::sync::atomic::Ordering::Relaxed);
    PIPE_W.store(fds[1], std::sync::atomic::Ordering::Relaxed);
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: a zeroed `sigaction` with a handler set is valid.
        unsafe {
            let mut sa: libc::sigaction = std::mem::zeroed();
            sa.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as usize;
            sa.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut sa.sa_mask);
            libc::sigaction(sig, &sa, std::ptr::null_mut());
        }
    }
}

fn stop_on_signal() -> ! {
    use std::io::Write;
    crate::tui::restore_terminal();
    crate::net::restore_echo();
    let (dir, hb, due, device, replaced) = {
        let mut l = live();
        let replaced = clause_of(&l);
        (
            l.dir.take(),
            l.hand_back.take(),
            l.check,
            l.device,
            replaced,
        )
    };
    let mut say = |t: &str| {
        let _ = writeln!(std::io::stderr(), "{t}");
    };
    if let Some(d) = dir {
        wipe(&d, &remove_any, 1, &mut say);
    }
    // A wipe the session began (the signal came during a stop) finishes first.
    let _busy = WIPING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if END_PRINTED.load(std::sync::atomic::Ordering::SeqCst) {
        say(ST_END_18);
    } else {
        match hb {
            Some(p) => say(&st_end_17(&p, due, device)),
            None => say(&format!("{ST_END_16}{replaced}")),
        }
    }
    // SAFETY: ends the process at once; nothing is left to run.
    unsafe { libc::_exit(1) }
}

#[cfg(test)]
mod tests {
    use super::wipe;
    use std::path::PathBuf;

    /// ST-HARD-02 (§3.5): a removal that fails prints the text naming the
    /// path, the file's bytes are zero, and the exit code is the stop's.
    #[test]
    fn ms_hard_wipe_failure_text() {
        let dir = PathBuf::from(format!(
            "/dev/shm/mr-sitting-unit-{}-wipe",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("make the folder");
        let file = dir.join("plates");
        std::fs::write(&file, b"secret bytes").expect("write");
        let mut said: Vec<String> = Vec::new();
        let code = wipe(
            &dir,
            &|_| Err(std::io::Error::from_raw_os_error(libc::EPERM)),
            1,
            &mut |t| said.push(t.to_owned()),
        );
        let bytes = std::fs::read(&file).expect("read back");
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::remove_dir(&dir);
        let err = std::io::Error::from_raw_os_error(libc::EPERM);
        assert_eq!(
            said,
            [format!(
                "warning: the plates file could not be wiped ({err}): delete {} now",
                file.display()
            )]
        );
        assert_eq!(code, 1);
        assert_eq!(bytes, vec![0u8; 12], "overwritten before the removal");
    }

    /// ST-HARD-02 (§3.5): a folder already gone (the signal's wipe got there
    /// first) is wiped: no text.
    #[test]
    fn ms_hard_wipe_gone_is_wiped() {
        let dir = shm("gone");
        std::fs::remove_dir(&dir).expect("remove the folder");
        let mut said: Vec<String> = Vec::new();
        let code = wipe(&dir, &super::remove_any, 1, &mut |t| {
            said.push(t.to_owned())
        });
        assert_eq!(said, Vec::<String>::new());
        assert_eq!(code, 1);
    }

    /// ST-HARD-02 (§3.5): every removal lost to the other wipe (the path is
    /// gone when this one tries) prints no text.
    #[test]
    fn ms_hard_wipe_lost_race_is_wiped() {
        let dir = shm("lost");
        std::fs::write(dir.join("plates"), b"secret bytes").expect("write");
        let mut said: Vec<String> = Vec::new();
        let code = wipe(
            &dir,
            &|p| {
                super::remove_any(p)?;
                Err(std::io::Error::from_raw_os_error(libc::ENOENT))
            },
            1,
            &mut |t| said.push(t.to_owned()),
        );
        let gone = std::fs::symlink_metadata(&dir).is_err();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(said, Vec::<String>::new());
        assert!(gone, "the folder is gone");
        assert_eq!(code, 1);
    }

    /// ST-HARD-02 (§3.5): a sibling gone mid-walk hides no real failure: the
    /// file that stays is named, with its error.
    #[test]
    fn ms_hard_wipe_gone_keeps_real_failure() {
        let dir = shm("keep");
        std::fs::write(dir.join("a"), b"secret bytes").expect("write");
        std::fs::write(dir.join("b"), b"secret bytes").expect("write");
        let mut said: Vec<String> = Vec::new();
        let code = wipe(
            &dir,
            &|p| match p.file_name().and_then(|n| n.to_str()) {
                Some("a") => {
                    super::remove_any(p)?;
                    Err(std::io::Error::from_raw_os_error(libc::ENOENT))
                }
                Some("b") => Err(std::io::Error::from_raw_os_error(libc::EPERM)),
                _ => super::remove_any(p),
            },
            1,
            &mut |t| said.push(t.to_owned()),
        );
        let b = dir.join("b");
        let bytes = std::fs::read(&b).expect("b stays");
        let _ = std::fs::remove_dir_all(&dir);
        let err = std::io::Error::from_raw_os_error(libc::EPERM);
        assert_eq!(
            said,
            [format!(
                "warning: the plates file could not be wiped ({err}): delete {} now",
                b.display()
            )]
        );
        assert_eq!(bytes, vec![0u8; 12], "b overwritten before the removal");
        assert_eq!(code, 1);
    }

    /// ST-HARD-02 (§3.5; secret defect w1-wipe-names-only-first-undeletable): after a
    /// failed wipe every surviving file is named, one text per file, and each stays zeroed.
    #[test]
    fn ms_hard_wipe_names_every_failed_file() {
        let dir = shm("every");
        for n in ["a", "b"] {
            std::fs::write(dir.join(n), b"secret bytes").expect("write");
        }
        let mut said: Vec<String> = Vec::new();
        let code = wipe(
            &dir,
            &|_| Err(std::io::Error::from_raw_os_error(libc::EPERM)),
            1,
            &mut |t| said.push(t.to_owned()),
        );
        let bytes: Vec<Vec<u8>> = ["a", "b"]
            .iter()
            .map(|n| std::fs::read(dir.join(n)).expect("stays"))
            .collect();
        let _ = std::fs::remove_dir_all(&dir);
        let err = std::io::Error::from_raw_os_error(libc::EPERM);
        let mut want: Vec<String> = ["a", "b"]
            .iter()
            .map(|n| {
                format!(
                    "warning: the plates file could not be wiped ({err}): delete {} now",
                    dir.join(n).display()
                )
            })
            .collect();
        want.sort();
        said.sort();
        assert_eq!(
            said, want,
            "one text per surviving file, the folder not named"
        );
        assert_eq!(bytes, vec![vec![0u8; 12]; 2], "both overwritten");
        assert_eq!(code, 1);
    }

    /// ST-HARD-02 (§3.5): a file gone first does not use up the one text: a
    /// folder that then fails to go is named.
    #[test]
    fn ms_hard_wipe_gone_then_folder_fails() {
        let dir = shm("then");
        std::fs::write(dir.join("plates"), b"secret bytes").expect("write");
        let mut said: Vec<String> = Vec::new();
        let code = wipe(
            &dir,
            &|p| {
                if std::fs::symlink_metadata(p)?.is_dir() {
                    return Err(std::io::Error::from_raw_os_error(libc::EBUSY));
                }
                super::remove_any(p)?;
                Err(std::io::Error::from_raw_os_error(libc::ENOENT))
            },
            1,
            &mut |t| said.push(t.to_owned()),
        );
        let _ = std::fs::remove_dir_all(&dir);
        let err = std::io::Error::from_raw_os_error(libc::EBUSY);
        assert_eq!(
            said,
            [format!(
                "warning: the plates file could not be wiped ({err}): delete {} now",
                dir.display()
            )]
        );
        assert_eq!(code, 1);
    }

    /// A fresh folder under /dev/shm for one unit test.
    fn shm(tag: &str) -> PathBuf {
        let d = PathBuf::from(format!(
            "/dev/shm/mr-sitting-unit-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("make the folder");
        d
    }

    /// FOLLOWUPS w1-fold-m4-wipe-fifo-hang: `zero` on a FIFO (no reader)
    /// returns an error at once; it never blocks the wipe.
    #[test]
    fn ms_hard_zero_fifo_no_hang() {
        let dir = shm("fifo");
        let fifo = dir.join("plates");
        let c = std::ffi::CString::new(fifo.to_str().expect("utf8")).expect("nul");
        // SAFETY: a NUL-terminated path.
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        let (tx, rx) = std::sync::mpsc::channel();
        let p = fifo.clone();
        std::thread::spawn(move || {
            let _ = tx.send(super::zero(&p).is_err());
        });
        let r = rx.recv_timeout(std::time::Duration::from_secs(5));
        let _ = std::fs::remove_file(&fifo);
        let _ = std::fs::remove_dir(&dir);
        assert_eq!(r, Ok(true), "zero on a FIFO fails at once, never blocks");
    }

    /// FOLLOWUPS w1-fold-m3-wipe-nofollow-unpinned: `zero` on a link is
    /// refused and the link's target keeps its bytes.
    #[test]
    fn ms_hard_zero_link_refused() {
        let dir = shm("zlink");
        let target = dir.join("precious");
        std::fs::write(&target, b"keep me").expect("write");
        let link = dir.join("plates");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        let r = super::zero(&link);
        let kept = std::fs::read(&target).expect("read back");
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_file(&target);
        let _ = std::fs::remove_dir(&dir);
        assert!(r.is_err(), "a link is refused, never written through");
        assert_eq!(kept, b"keep me");
    }

    /// FOLLOWUPS w1-s2-m3-lock-take-nofollow-row: `Lock::take` with a link at
    /// the lock path is `Err(LockError::Io)` and the link's target is not made.
    #[test]
    fn ms_hard_lock_take_link_refused() {
        let dir = shm("tlink");
        let target = dir.join("made-through-the-link");
        std::os::unix::fs::symlink(&target, dir.join("refugium-sitting.lock")).expect("symlink");
        let r = super::Lock::take(&dir);
        let made = std::fs::symlink_metadata(&target).is_ok();
        let _ = std::fs::remove_file(dir.join("refugium-sitting.lock"));
        let _ = std::fs::remove_dir(&dir);
        assert!(matches!(r, Err(super::LockError::Io(_))), "refused");
        assert!(!made, "nothing is made through the link");
    }

    /// §3.5 (secmn R12, architect 2026-11-24): dropping the lock releases the
    /// `flock` and never unlinks the lock file, so a later take works on the
    /// same file.
    #[test]
    fn ms_hard_lock_file_kept() {
        let dir = shm("keep");
        let path = dir.join("refugium-sitting.lock");
        let l = super::Lock::take(&dir).expect("take");
        drop(l);
        let kept = path.is_file();
        let again = super::Lock::take(&dir).is_ok();
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
        assert!(kept, "the lock file stays after the drop");
        assert!(again, "the flock was released");
    }

    /// E-SIT-46: a link at `plates.tmp` in the RAM folder is unlinked, never
    /// written through; the result names it (ST-LINK-01).
    #[test]
    fn ms_ram_put_tmp_link() {
        let rt = shm("put");
        let victim = rt.join("victim");
        std::fs::write(&victim, b"keep me").expect("write");
        let ram = super::Ram::create(&rt).expect("the RAM folder");
        std::os::unix::fs::symlink(&victim, ram.dir().join("plates.tmp")).expect("symlink");
        let r = ram.put("plates", b"payload");
        let kept = std::fs::read(&victim).expect("read");
        let said = format!("{r:?}");
        let _ = ram.wipe(0, &mut |_| {});
        let _ = std::fs::remove_dir_all(&rt);
        assert_eq!(kept, b"keep me", "the linked file is untouched");
        assert!(said.contains("plates.tmp was a link to "), "{said}");
    }

    /// E-SIT-46: a link at `plates` is unlinked by the one-file wipe, never
    /// followed: its target is not zeroed.
    #[test]
    fn ms_ram_wipe_one_link() {
        let rt = shm("one");
        let victim = rt.join("victim");
        std::fs::write(&victim, b"keep me").expect("write");
        let ram = super::Ram::create(&rt).expect("the RAM folder");
        let plates = ram.dir().join("plates");
        std::os::unix::fs::symlink(&victim, &plates).expect("symlink");
        let mut said: Vec<String> = Vec::new();
        let r = ram.wipe_one("plates", &mut |t| said.push(t.to_owned()));
        let kept = std::fs::read(&victim).expect("read");
        let gone = std::fs::symlink_metadata(&plates).is_err();
        let named = format!("{r:?}");
        let _ = ram.wipe(0, &mut |_| {});
        let _ = std::fs::remove_dir_all(&rt);
        assert_eq!(kept, b"keep me", "the linked file is not zeroed");
        assert!(gone, "the link is gone");
        assert!(said.is_empty(), "{said:?}");
        assert!(named.contains("plates was a link to "), "{named}");
    }

    /// E-SIT-45: a folder of another user at `refugium-sitting` makes the
    /// runtime folder unusable (ST-RAM-01); one of this user's does not.
    #[test]
    fn ms_runtime_foreign_folder() {
        let rt = shm("foreign");
        std::fs::create_dir(rt.join("refugium-sitting")).expect("mkdir");
        // SAFETY: `geteuid` has no preconditions.
        let me = unsafe { libc::geteuid() };
        let other = super::foreign_folder(&rt, me.wrapping_add(1));
        let own = super::foreign_folder(&rt, me);
        let _ = std::fs::remove_dir_all(&rt);
        assert!(other, "another user's folder");
        assert!(!own, "this user's folder");
    }

    /// E-SIT-45: the wipe of a path that has become a link (swapped in after
    /// the check) neither lists, zeroes nor removes anything in the target.
    #[test]
    fn ms_wipe_dir_swapped_for_link() {
        let rt = shm("swap");
        let decoy = rt.join("decoy");
        std::fs::create_dir(&decoy).expect("mkdir");
        std::fs::write(decoy.join("precious"), b"keep me").expect("write");
        let dir = rt.join("refugium-sitting");
        std::os::unix::fs::symlink(&decoy, &dir).expect("symlink");
        let mut said: Vec<String> = Vec::new();
        wipe(&dir, &super::remove_any, 0, &mut |t| {
            said.push(t.to_owned())
        });
        let kept = std::fs::read(decoy.join("precious"));
        let gone = std::fs::symlink_metadata(&dir).is_err();
        let _ = std::fs::remove_dir_all(&rt);
        assert_eq!(
            kept.ok().as_deref(),
            Some(&b"keep me"[..]),
            "target untouched"
        );
        assert!(gone, "the link is removed");
        assert!(said.is_empty(), "{said:?}");
    }

    /// E-SIT-45: `runtime_dir_as` refuses a runtime folder that holds a folder
    /// of another user at `refugium-sitting`, and takes it when the folder is
    /// this user's.
    #[test]
    fn ms_runtime_dir_foreign_folder_refused() {
        let rt = shm("rtdir");
        std::fs::create_dir(rt.join("refugium-sitting")).expect("mkdir");
        // SAFETY: `geteuid` has no preconditions.
        let me = unsafe { libc::geteuid() };
        let other = super::runtime_dir_as(rt.clone(), me.wrapping_add(1));
        let own = super::runtime_dir_as(rt.clone(), me);
        let _ = std::fs::remove_dir_all(&rt);
        assert_eq!(other, None, "another user's folder: no runtime folder");
        assert_eq!(own, Some(rt), "this user's folder: the runtime folder");
    }
}

#[cfg(test)]
mod w1b_signals_tests {
    /// The handler `sig` has now.
    fn handler(sig: libc::c_int) -> usize {
        // SAFETY: a query only (null new action).
        unsafe {
            let mut old: libc::sigaction = std::mem::zeroed();
            libc::sigaction(sig, std::ptr::null(), &mut old);
            old.sa_sigaction
        }
    }

    #[test]
    fn ms_w1b_signals_spawn_fails() {
        // A watcher that cannot start: SIGINT, SIGTERM and SIGHUP keep
        // their default action (nextest runs each test in its own process).
        super::install_signals_with(&|_| Err(std::io::Error::other("no thread")));
        for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            assert_eq!(handler(sig), libc::SIG_DFL, "signal {sig}");
        }
        // A watcher that starts: the handlers are set.
        super::install_signals_with(&|f| {
            std::thread::Builder::new()
                .stack_size(super::SIGNALS_STACK)
                .spawn(f)
                .map(drop)
        });
        for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            assert_ne!(handler(sig), libc::SIG_DFL, "signal {sig}");
        }
    }
}

#[cfg(test)]
mod signal_stop_tests {
    use std::time::Duration;

    /// SPEC_mr_sitting.md:195-196, SPEC_w1t:496: a SIGTERM wakes a blocked
    /// line read with `None` (the session's own stop), and a second SIGTERM
    /// changes nothing. It does not call `finished()`.
    #[test]
    fn ms_sig_term_ends_line_read() {
        let mut fds = [0i32; 2];
        // SAFETY: a valid two-int out-buffer.
        assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
        let r = fds[0];
        super::install_signals();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::net::read_line_z(r).is_none());
        });
        std::thread::sleep(Duration::from_millis(100));
        // SAFETY: signals to this process, whose handlers are installed.
        unsafe { libc::kill(libc::getpid(), libc::SIGTERM) };
        std::thread::sleep(Duration::from_millis(50));
        // SAFETY: as above.
        unsafe { libc::kill(libc::getpid(), libc::SIGTERM) };
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)),
            Ok(true),
            "read still blocked 2 s after SIGTERM"
        );
        // SAFETY: the write end is ours and unused.
        unsafe { libc::close(fds[1]) };
    }

    /// The worker that never returns: the inner test raises SIGTERM and
    /// sleeps; the watcher falls back after the grace.
    #[test]
    #[ignore = "run by ms_sig_term_stuck_worker_falls_back"]
    fn ms_sig_term_stuck_worker_inner() {
        match std::env::var("MR_FB_CASE").as_deref() {
            Ok("hb_notrun") => {
                super::register_hand_back(std::path::PathBuf::from("/x/hand-back.txt"));
                super::register_check(super::Check::NotRun);
            }
            Ok("hb_failed") => {
                super::register_hand_back(std::path::PathBuf::from("/x/hand-back.txt"));
                super::register_check(super::Check::Failed);
            }
            Ok("hb_passed") => {
                super::register_hand_back(std::path::PathBuf::from("/x/hand-back.txt"));
                super::register_check(super::Check::Passed);
            }
            Ok("hb_device") => {
                super::register_hand_back(std::path::PathBuf::from("/x/hand-back.txt"));
                super::register_check(super::Check::Passed);
                super::register_device(true);
            }
            Ok("hb_notrun_device") => {
                super::register_hand_back(std::path::PathBuf::from("/x/hand-back.txt"));
                super::register_check(super::Check::NotRun);
                super::register_device(true);
            }
            Ok("hb_failed_device") => {
                super::register_hand_back(std::path::PathBuf::from("/x/hand-back.txt"));
                super::register_check(super::Check::Failed);
                super::register_device(true);
            }
            Ok("printed") => super::mark_end_printed(),
            _ => {}
        }
        super::install_signals();
        // SAFETY: a signal to this process, whose handlers are installed.
        unsafe { libc::kill(libc::getpid(), libc::SIGTERM) };
        std::thread::sleep(Duration::from_secs(60));
    }

    /// SPEC_mr_sitting.md:195-196: a worker that does not finish within the
    /// grace is ended by the watcher's fallback; the last stderr line of the
    /// re-executed inner test for `case`, after the 5 s grace.
    fn fallback_last_line(case: &str) -> String {
        let exe = std::env::current_exe().expect("exe");
        let child = std::process::Command::new(exe)
            .env("MR_FB_CASE", case)
            .args([
                "--exact",
                "wipe::signal_stop_tests::ms_sig_term_stuck_worker_inner",
                "--ignored",
                "--nocapture",
            ])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("run the inner test");
        // No clock read: a thread waits for the child and `recv_timeout`
        // bounds both sides, so a slow host cannot shorten the lower bound.
        let pid = child.id();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(child.wait_with_output());
        });
        let early = rx.recv_timeout(Duration::from_millis(3500));
        assert!(early.is_err(), "fallback before the grace (under 3.5 s)");
        let Ok(out) = rx.recv_timeout(Duration::from_secs(12)) else {
            // SAFETY: SIGKILL to the child this test started.
            unsafe { libc::kill(i32::try_from(pid).expect("pid"), libc::SIGKILL) };
            panic!("fallback too late: still running after 15 s");
        };
        let out = out.expect("collect the inner test");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(1), "{err}");
        err.lines().last().expect("a last line").to_owned()
    }

    const FB_TAIL: &str = "turn this computer off before you use it for anything else";

    /// E-SIT-62, ST-END-16: the fallback with no hand-back written.
    #[test]
    fn ms_sig_term_stuck_worker_falls_back() {
        let want = "mr-sitting: the session stopped before the hand-back was written: the plates file is wiped and nothing is kept, but mr-sitting ended before it could wipe the seeds in its memory: turn this computer off before you use it for anything else. The roots and seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";
        assert_eq!(fallback_last_line("none"), want);
    }

    /// E-SIT-62, ST-END-17: the fallback with the hand-back written and the
    /// wallet check not run.
    #[test]
    fn ms_sig_term_stuck_worker_falls_back_handback() {
        let want = format!(
            "mr-sitting: the session stopped after the hand-back was written: the hand-back /x/hand-back.txt is kept (take it to mr-gui to make the card) and the plates file is wiped, but mr-sitting ended before it could wipe the seeds in its memory: {FB_TAIL}; the phone wallet check was not run: run it before any deposit, as mr-gui's list of checks for the card says"
        );
        assert_eq!(fallback_last_line("hb_notrun"), want);
    }

    /// E-SIT-62, ST-END-17: with an I9 at the closing-out path the phone
    /// wallet clause is left out; a failed check ends with ST-END-04's
    /// `the wallet check failed` clause, a passed one at `anything else`.
    #[test]
    fn ms_sig_term_stuck_worker_falls_back_handback_checked() {
        let head = format!(
            "mr-sitting: the session stopped after the hand-back was written: the hand-back /x/hand-back.txt is kept (take it to mr-gui to make the card) and the plates file is wiped, but mr-sitting ended before it could wipe the seeds in its memory: {FB_TAIL}"
        );
        assert_eq!(
            fallback_last_line("hb_failed"),
            format!(
                "{head}; the wallet check failed: mr-gui will not take deposits to this wallet"
            )
        );
        assert_eq!(fallback_last_line("hb_passed"), head);
    }

    /// K8, ST-END-17's `<device>` (K11): the fallback after the hand-back while
    /// the SeedHammer may hold the sealed payload names erase-sealed, as ST-END-04 does;
    /// with the wallet check not run or failed, its clause comes before `<device>`.
    #[test]
    fn ms_sig_term_stuck_worker_falls_back_device() {
        let head = format!(
            "mr-sitting: the session stopped after the hand-back was written: the hand-back /x/hand-back.txt is kept (take it to mr-gui to make the card) and the plates file is wiped, but mr-sitting ended before it could wipe the seeds in its memory: {FB_TAIL}"
        );
        let device = "; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper. If the SeedHammer leaves your custody before that, your seeds stand while the plates password paper is in your custody; if that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it";
        assert_eq!(
            fallback_last_line("hb_notrun_device"),
            format!(
                "{head}; the phone wallet check was not run: run it before any deposit, as mr-gui's list of checks for the card says{device}"
            )
        );
        assert_eq!(
            fallback_last_line("hb_failed_device"),
            format!(
                "{head}; the wallet check failed: mr-gui will not take deposits to this wallet{device}"
            )
        );
        let want = format!(
            "mr-sitting: the session stopped after the hand-back was written: the hand-back /x/hand-back.txt is kept (take it to mr-gui to make the card) and the plates file is wiped, but mr-sitting ended before it could wipe the seeds in its memory: {FB_TAIL}; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper. If the SeedHammer leaves your custody before that, your seeds stand while the plates password paper is in your custody; if that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it"
        );
        assert_eq!(fallback_last_line("hb_device"), want);
    }

    /// E-SIT-62, ST-END-18: the fallback after the session's end text was
    /// printed: its own text only, no second ST-END-03 or ST-END-04.
    #[test]
    fn ms_sig_term_stuck_worker_falls_back_after_end_text() {
        let want = format!(
            "mr-sitting: a check was still running after the stop, so mr-sitting ended before it could wipe the seeds in its memory: {FB_TAIL}"
        );
        assert_eq!(fallback_last_line("printed"), want);
    }

    /// `finished()` waits for a live closing-check run (its `RunGuard`)
    /// before it reports the session done.
    #[test]
    fn ms_finished_waits_for_live_run() {
        let dropped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let g = super::RunGuard::start();
        let d = dropped.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            d.store(true, std::sync::atomic::Ordering::SeqCst);
            drop(g);
        });
        super::finished();
        assert!(
            dropped.load(std::sync::atomic::Ordering::SeqCst),
            "finished() returned while a run was live"
        );
    }
}
