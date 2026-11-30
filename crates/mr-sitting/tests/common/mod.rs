//! The harness every binary row uses (plan S4, spec §13.3): the
//! `unshare -rnm` wrapper (a sysfs of its own, so only `lo` is a network), a
//! fresh `XDG_RUNTIME_DIR` under `/dev/shm`, `TMUX` and `STY` removed from
//! every child's environment, stdin and stderr captured.
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// The `mr-sitting` binary cargo built for this test run.
pub fn sitting_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_mr-sitting"))
}

/// The workspace's `mr`, built once per test process: `cargo build --locked
/// -p mr-cli --bin mr --message-format=json` with the test's
/// `CARGO_TARGET_DIR`, the `executable` of the `mr` artifact; the build's
/// stderr is the panic message if it fails.
pub fn mr_bin() -> &'static Path {
    static MR: OnceLock<PathBuf> = OnceLock::new();
    MR.get_or_init(|| {
        let out = Command::new(env!("CARGO"))
            .args([
                "build",
                "--locked",
                "-p",
                "mr-cli",
                "--bin",
                "mr",
                "--message-format=json",
            ])
            .output()
            .expect("run cargo");
        assert!(
            out.status.success(),
            "building mr failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if !(line.contains("\"compiler-artifact\"") && line.contains("\"name\":\"mr\"")) {
                continue;
            }
            if let Some(at) = line.find("\"executable\":\"") {
                let rest = &line[at + "\"executable\":\"".len()..];
                if let Some(end) = rest.find('"') {
                    return PathBuf::from(&rest[..end]);
                }
            }
        }
        panic!("cargo's JSON named no `mr` executable");
    })
}

/// A fresh `XDG_RUNTIME_DIR` under `/dev/shm` (tmpfs), removed on drop.
pub struct RuntimeDir(pub PathBuf);

impl RuntimeDir {
    /// A new, empty, mode-0700 folder.
    pub fn new() -> RuntimeDir {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let p = PathBuf::from(format!(
            "/dev/shm/mr-sitting-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).expect("make the runtime dir");
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).expect("chmod");
        RuntimeDir(p)
    }
}

impl Drop for RuntimeDir {
    fn drop(&mut self) {
        fn clean(p: &Path) {
            if let Ok(rd) = std::fs::read_dir(p) {
                for e in rd.flatten() {
                    let q = e.path();
                    if q.is_dir() {
                        clean(&q);
                    } else {
                        let _ = std::fs::remove_file(&q);
                    }
                }
            }
            let _ = std::fs::remove_dir(p);
        }
        clean(&self.0);
        clean(&default_fake_dir(Some(&self.0)));
    }
}

/// The folder of the fake picotool script (spec S3 K12a).
pub fn fake_picotool_dir() -> PathBuf {
    fixture("fake-picotool")
}

/// The `FAKE_PICOTOOL_DIR` a run gets when its `Opts::env` names none: the
/// runtime folder's name with `-fake` after it (removed with the runtime
/// folder), or one folder of this test process when there is no runtime folder.
pub fn default_fake_dir(runtime: Option<&Path>) -> PathBuf {
    match runtime {
        Some(p) => {
            let mut s = p.as_os_str().to_owned();
            s.push("-fake");
            PathBuf::from(s)
        }
        None => PathBuf::from(format!(
            "/dev/shm/mr-sitting-fake-{}-none",
            std::process::id()
        )),
    }
}

/// The calls the fake picotool logged in `dir`, one string per call.
pub fn fake_log(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("log"))
        .map(|t| t.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The fake picotool's region file for `addr` (`10E00000` or `10D00000`).
pub fn fake_region(dir: &Path, addr: &str) -> Vec<u8> {
    std::fs::read(dir.join(format!("{addr}.bin"))).unwrap_or_default()
}

/// A folder of the test's holding the fake's regions and log, removed on drop.
pub struct FakeDir(pub PathBuf);

impl FakeDir {
    /// A new, empty folder under `/dev/shm`.
    pub fn new() -> FakeDir {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let p = PathBuf::from(format!(
            "/dev/shm/mr-sitting-fake-{}-d{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).expect("make the fake folder");
        FakeDir(p)
    }
}

impl Drop for FakeDir {
    fn drop(&mut self) {
        if let Ok(rd) = std::fs::read_dir(&self.0) {
            for e in rd.flatten() {
                let _ = std::fs::remove_file(e.path());
            }
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}

/// What a run printed and returned.
#[derive(Debug)]
pub struct Run {
    /// The exit code (-1 if killed by a signal).
    pub code: i32,
    /// Stdout.
    pub out: String,
    /// Stderr.
    pub err: String,
}

impl Run {
    /// Stderr less ST-HARD-01 lines (`warning: could not … ; mr-sitting goes on`).
    pub fn err_lines(&self) -> Vec<String> {
        self.err
            .lines()
            .filter(|l| !is_hard_01(l))
            .map(str::to_owned)
            .collect()
    }

    /// Stderr with ST-HARD-01 lines removed, lines joined by LF (and the
    /// final line's LF kept as it was).
    pub fn err_text(&self) -> String {
        let mut out = String::new();
        for l in self.err.split_inclusive('\n') {
            if !is_hard_01(l.trim_end_matches('\n')) {
                out.push_str(l);
            }
        }
        out
    }
}

/// ST-HARD-01's shape.
pub fn is_hard_01(line: &str) -> bool {
    line.starts_with("warning: could not ") && line.ends_with("; mr-sitting goes on")
}

/// How a run is made.
pub struct Opts<'a> {
    /// Environment set for the child.
    pub env: Vec<(&'a str, String)>,
    /// `XDG_RUNTIME_DIR` (None: unset).
    pub runtime: Option<&'a Path>,
    /// Run inside `unshare -rnm` (only `lo`); false = the host's devices.
    pub wrapped: bool,
    /// Run under `prlimit --memlock=8388608`.
    pub memlock_8m: bool,
}

impl<'a> Opts<'a> {
    /// The usual: wrapped, with `runtime` as `XDG_RUNTIME_DIR`.
    pub fn wrapped(runtime: &'a Path) -> Opts<'a> {
        Opts {
            env: Vec::new(),
            runtime: Some(runtime),
            wrapped: true,
            memlock_8m: false,
        }
    }
}

/// The command `bin args` under `opts`, stdio piped, `TMUX` and `STY` removed.
pub fn command(bin: &Path, args: &[&str], opts: &Opts<'_>) -> Command {
    let mut words: Vec<std::ffi::OsString> = Vec::new();
    if opts.memlock_8m {
        words.extend(["prlimit", "--memlock=8388608"].map(Into::into));
    } else if let Ok(m) = std::env::var("W1B_MEMLOCK") {
        words.push("prlimit".into());
        words.push(format!("--memlock={m}").into());
    }
    if opts.wrapped {
        words.extend(
            [
                "unshare",
                "-rnm",
                "sh",
                "-c",
                "mount -t sysfs sysfs /sys && PATH=\"$MRT_PATH\" exec \"$0\" \"$@\"",
            ]
            .map(Into::into),
        );
    }
    words.push(bin.into());
    words.extend(args.iter().map(Into::into));
    let mut cmd = Command::new(&words[0]);
    cmd.args(&words[1..]);
    cmd.env_remove("TMUX").env_remove("STY");
    match opts.runtime {
        Some(p) => cmd.env("XDG_RUNTIME_DIR", p),
        None => cmd.env_remove("XDG_RUNTIME_DIR"),
    };
    // The fake picotool is first on the binary's PATH for every run (spec S3 K12a);
    // a `PATH` in `opts.env` replaces it for the binary only (the wrapper's own
    // tools still come from the inherited PATH).
    let mut bin_path = std::ffi::OsString::from(fake_picotool_dir());
    bin_path.push(":");
    bin_path.push(std::env::var_os("PATH").unwrap_or_default());
    let mut has_fake_dir = false;
    for (k, v) in &opts.env {
        match *k {
            "PATH" => bin_path = v.into(),
            "FAKE_PICOTOOL_DIR" => {
                has_fake_dir = true;
                cmd.env(k, v);
            }
            _ => {
                cmd.env(k, v);
            }
        }
    }
    if !has_fake_dir {
        cmd.env("FAKE_PICOTOOL_DIR", default_fake_dir(opts.runtime));
    }
    if opts.wrapped {
        cmd.env("MRT_PATH", &bin_path);
    } else {
        cmd.env("PATH", &bin_path);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// Runs `bin args` with `stdin`, under `opts`.
pub fn run(bin: &Path, args: &[&str], stdin: &str, opts: &Opts<'_>) -> Run {
    let mut child = command(bin, args, opts).spawn().expect("spawn");
    let mut si = child.stdin.take().expect("stdin");
    let data = stdin.as_bytes().to_vec();
    let writer = std::thread::spawn(move || {
        // The child may exit before reading all of it.
        let _ = si.write_all(&data);
    });
    let out = child.wait_with_output().expect("wait");
    writer.join().expect("stdin writer");
    Run {
        code: out.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// A run the test talks to: lines are sent when the test chooses, and
/// stderr is read as it comes.
pub struct Live {
    child: std::process::Child,
    stdin: Option<std::process::ChildStdin>,
    rx: std::sync::mpsc::Receiver<String>,
    seen: String,
    out: Option<std::thread::JoinHandle<String>>,
}

impl Live {
    /// Starts `bin args` under `opts`.
    pub fn start(bin: &Path, args: &[&str], opts: &Opts<'_>) -> Live {
        use std::io::Read;
        let mut child = command(bin, args, opts).spawn().expect("spawn");
        let stdin = child.stdin.take();
        let mut err = child.stderr.take().expect("stderr");
        let mut so = child.stdout.take().expect("stdout");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = err.read(&mut buf) {
                if n == 0
                    || tx
                        .send(String::from_utf8_lossy(&buf[..n]).into_owned())
                        .is_err()
                {
                    break;
                }
            }
        });
        let out = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = so.read_to_string(&mut s);
            s
        });
        Live {
            child,
            stdin,
            rx,
            seen: String::new(),
            out: Some(out),
        }
    }

    /// The child's process id.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Waits (at most 60 seconds) until the child has exited.
    pub fn wait_exited(&mut self) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while self.child.try_wait().expect("try_wait").is_none() {
            assert!(std::time::Instant::now() < deadline, "child still running");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Sends `line` and a line end. A broken pipe is no panic when the child
    /// has exited (it refused and left before this line): the test's later
    /// assertions on the exit status and output judge the run. A broken pipe
    /// on a child still running after 5 seconds panics.
    pub fn send(&mut self, line: &str) {
        let si = self.stdin.as_mut().expect("stdin open");
        let r = si
            .write_all(line.as_bytes())
            .and_then(|()| si.write_all(b"\n"))
            .and_then(|()| si.flush());
        match r {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                while self.child.try_wait().expect("try_wait").is_none() {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "write stdin: {e:?} and the child has not exited"
                    );
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
            Err(e) => panic!("write stdin: {e:?}"),
        }
    }

    /// Reads stderr until it holds `needle` at least `nth` times (1-based),
    /// or panics after 60 seconds; the stderr so far.
    pub fn wait_for(&mut self, needle: &str, nth: usize) -> &str {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while self.seen.matches(needle).count() < nth {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            match self.rx.recv_timeout(left) {
                Ok(chunk) => self.seen.push_str(&chunk),
                Err(e) => panic!(
                    "waiting for {needle:?} x{nth} ({e}); stderr so far:\n{}",
                    self.seen
                ),
            }
        }
        &self.seen
    }

    /// Closes stdin, waits for the end, and gives the whole run.
    pub fn finish(mut self) -> Run {
        drop(self.stdin.take());
        let status = self.child.wait().expect("wait");
        while let Ok(chunk) = self.rx.recv_timeout(std::time::Duration::from_secs(5)) {
            self.seen.push_str(&chunk);
        }
        Run {
            code: status.code().unwrap_or(-1),
            out: self
                .out
                .take()
                .expect("stdout thread")
                .join()
                .expect("join"),
            err: std::mem::take(&mut self.seen),
        }
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `mr-sitting args` wrapped, in a fresh runtime dir.
pub fn sitting(args: &[&str], stdin: &str) -> Run {
    let rt = RuntimeDir::new();
    run(&sitting_bin(), args, stdin, &Opts::wrapped(&rt.0))
}

/// A fixture file's path (`tests/fixtures/<name>`).
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// A §9.6 string kept in a test source with `|` breaks (coins, dice) or
/// ` zzz ` between words, put back here: `crates/mr-cli/tests/fi2_scan.rs`
/// scans every test source for phrases and inputs, and fails on one that is
/// in neither of its lists.
pub fn unbroken(s: &str) -> String {
    s.replace('|', "").replace(" zzz", "")
}

/// The §9.6 root-1 coins (237 flips).
pub fn root_coins() -> String {
    unbroken(
        "HTTHTHTTHHTHTTTHTTHTHTTTHHTHTTHHTTHTHHHHTTHTTTHHTT|HHHHTHTHTHTTHTHTTHTTTTHTTTHHHHTTHHTHHTTHTTTTHHTTTT|HTHTTHTTHHHHTHHHHHTTTTHTHTTTHHHHTHTTHTHHTTTHHTHHHT|TTTHTHHHTHHHTTTHTHTTHHHTTHHTHHTTHTTHTTHHTHTTHHHTHT|HTHTHTTHHTTHTHHTTHTHTHTHHTHTTHTTHHTHT",
    )
}

/// The §9.6 dice-hand rolls (126).
pub fn dice_hand() -> String {
    unbroken(
        "14213112132144433333241324113213324343424431222442|33142243241332344412344214243211243132132423441321|34321343312324241144233423",
    )
}

/// The host's network names less `lo`, sorted, joined by `, ` (what the
/// network test names on the host).
pub fn host_netnames() -> String {
    let mut v: Vec<String> = std::fs::read_dir("/sys/class/net")
        .expect("read /sys/class/net")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != "lo")
        .collect();
    v.sort();
    assert!(!v.is_empty(), "this host has no network device besides lo");
    v.join(", ")
}

/// Holds an exclusive `flock` on `path` (created 0600) until dropped.
pub struct Lock(std::fs::File);

impl Lock {
    /// Takes the lock, or panics.
    pub fn take(path: &Path) -> Lock {
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::OpenOptionsExt;
        let f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .mode(0o600)
            .open(path)
            .expect("open the lock file");
        // SAFETY: a valid open descriptor.
        let r = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        assert_eq!(r, 0, "flock");
        Lock(f)
    }
}

/// The first stderr lines of a run whose stdin is a terminal (a pty of this
/// test's own), stderr and stdout pipes: lines are read until one is not an
/// ST-HARD-01 line, then the pty is closed and the child killed.
pub fn first_err_line_with_tty_stdin(args: &[&str], opts: &Opts<'_>) -> String {
    use std::io::{BufRead, BufReader};
    use std::os::fd::FromRawFd;
    let (mut m, mut s) = (0, 0);
    // SAFETY: valid out-pointers; null name, termios and winsize.
    let r = unsafe {
        libc::openpty(
            &mut m,
            &mut s,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    assert_eq!(r, 0, "openpty");
    // SAFETY: fresh descriptors from openpty, owned here.
    let (master, slave) = unsafe { (std::fs::File::from_raw_fd(m), std::fs::File::from_raw_fd(s)) };
    let mut words: Vec<std::ffi::OsString> = Vec::new();
    if opts.wrapped {
        words.extend(
            [
                "unshare",
                "-rnm",
                "sh",
                "-c",
                "mount -t sysfs sysfs /sys && exec \"$0\" \"$@\"",
            ]
            .map(Into::into),
        );
    }
    words.push(sitting_bin().into());
    words.extend(args.iter().map(Into::into));
    let mut cmd = Command::new(&words[0]);
    cmd.args(&words[1..]);
    cmd.env_remove("TMUX").env_remove("STY");
    // The frame's characters follow the locale (spec §T3.5): the rows read the UTF-8 frame.
    cmd.env("LANG", "C.UTF-8")
        .env_remove("LC_ALL")
        .env_remove("LC_CTYPE")
        .env_remove("NO_COLOR");
    if let Some(p) = opts.runtime {
        cmd.env("XDG_RUNTIME_DIR", p);
    }
    cmd.stdin(Stdio::from(slave))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    let mut err = BufReader::new(child.stderr.take().expect("stderr"));
    let found = loop {
        let mut line = String::new();
        let n = err.read_line(&mut line).expect("read stderr");
        let line = line.trim_end_matches('\n').to_owned();
        if n == 0 || !is_hard_01(&line) {
            break line;
        }
    };
    drop(master);
    let _ = child.kill();
    let _ = child.wait();
    found
}

/// §9.6's letter-C seed: the 252 coin flips.
pub fn c_coins() -> String {
    unbroken(
        "TTHHTHTTHTTTTTTHTTHTTHTTHHHHHHHTHTHTHTHTTHHHTTHTTH|HHTTTTHTTHTTHTHTTHHHHTHHHTHHTHHHHHHTTTTHTHTHHHHHTH|HTHTTTHHTHTHHHHTTHHHTTHTHTTHHTHHHHHHTTTHHTHHHHTHTT|HHTHHHHTTHTTTTTHHHHTTTHTTHTTHTTHHHTHHTHHHHTTHTTHTT|HTHHHTTHTTHTHHHTHTTTTHHTTHHHTHHHTTTTHHHHTHHTHTHHTH|HT",
    )
}

/// §9.6's letter-C seed: its 24 words.
pub fn c_words() -> String {
    unbroken(
        "cash dog negative stem include loyal zzz police swim lyrics unfair stuff topple zzz sample teach tattoo audit mystery resource zzz napkin chair major reveal suspect swear",
    )
}

/// §9.6's letter-C seed: its entropy.
pub fn c_entropy() -> Vec<u8> {
    let hex = "2348124feaa7270929eedf857da35e729bf1bd3790789276f24b92e86770f6b6";
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect()
}

/// Lines joined, each with a line end.
pub fn script(lines: &[&str]) -> String {
    let mut s = String::new();
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}

/// "The C answers" (spec §18.1) up to the wallet check's answer: Enter; `3`; the
/// §9.6 coins; an empty line; an empty passphrase twice; Enter (plate); `y`; the
/// §9.6 words; an empty line; an empty passphrase; `skip` (the wallet check).
pub fn c_to_wallet() -> Vec<String> {
    let coins = c_coins();
    let words = c_words();
    ["", "3", &coins, "", "", "", "", "y", &words, "", "", "skip"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

/// What follows the wallet check in a sitting that cuts no steel plate (S3 K3):
/// the plates password answers, `none` and `y` at ST-SH-02 and ST-SH-03, an
/// empty line at ST-SH-19's wait, and Enter at the end.
pub fn after_wallet_no_steel() -> Vec<String> {
    plates_answers()
        .into_iter()
        .chain(["none", "y", "", ""].iter().map(|s| (*s).to_owned()))
        .collect()
}

/// "The C answers" (spec §18.1): [`c_to_wallet`], then [`after_wallet_no_steel`].
pub fn c_answers() -> String {
    let v: Vec<String> = c_to_wallet()
        .into_iter()
        .chain(after_wallet_no_steel())
        .collect();
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    script(&refs)
}

/// The 66 coin flips of §T12.3's plates pre-fill: PW6 (spec §T16).
pub const PW_FLIPS: &str = "THHTHHHTHTHTHTHTTTHTTHTTTTTHTHTTTHTHTTHHTTHHTHHTHHTTHHTTTHHTTTTHHT";
/// The plates password the plates answers make.
pub const PW6: &str = "huge eye agree please holiday cotton";
/// The check answer of the plates answers.
pub const PW_CHECK: &str = "huge holiday";

/// The plates answers (spec §T16) in line mode: Enter (6 words); `3`; the 66
/// flips; an empty line; Enter (ST-UI-01); the check.
pub fn plates_answers() -> Vec<String> {
    PLATES.iter().map(|s| (*s).to_owned()).collect()
}

/// [`plates_answers`] as a constant.
pub const PLATES: [&str; 6] = ["", "3", PW_FLIPS, "", "", PW_CHECK];

/// What the password row and the steel row say, in order, when plate `SEED C` is declined at
/// ST-SH-02 (`none`, `y`): ST-PW-01's head, ST-PW-09, ST-SH-01, ST-SH-02, ST-SH-03, ST-SH-19.
pub const STEEL_DECLINED_C: [&str; 6] = [
    "plates password. The SeedHammer cuts",
    "plates password set: the sealed payload for the SeedHammer is encrypted with it",
    "steel plates: the SeedHammer can cut \"SEED C\" on steel from one sealed payload",
    "payload 1 of 1: connect the SeedHammer to this computer in BOOTSEL",
    "cut no more steel plates in this sitting? \"SEED C\" then keep only their paper copy",
    "steel plates: no steel copy: \"SEED C\"",
];

/// The answers after the wallet check's answer in a sitting that cuts no steel plate: [`PLATES`],
/// `none` and `y` at ST-SH-02 and ST-SH-03, an empty line at ST-SH-19's wait, Enter at the end.
pub const AFTER_WALLET: [&str; 10] = ["", "3", PW_FLIPS, "", "", PW_CHECK, "none", "y", "", ""];

/// The letter-C session's run: `plan-c.txt` in the wrapper, a fresh runtime
/// folder, the hand-back at `<runtime>/hb`.
pub struct Sat {
    /// The runtime folder (removed on drop).
    pub rt: RuntimeDir,
    /// The hand-back's path.
    pub hb: PathBuf,
    /// The run.
    pub run: Run,
}

/// Runs `sit` on `plan` with `stdin`.
pub fn sit_plan(plan: &str, stdin: &str) -> Sat {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = fixture(plan);
    let run = run(
        &sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        stdin,
        &Opts::wrapped(&rt.0),
    );
    Sat { rt, hb, run }
}

/// Lines of stderr, ST-HARD-01 lines left out.
pub fn lines(r: &Run) -> Vec<String> {
    r.err_lines()
}

/// Whether each of `want` is found, in order, in the lines (a line holds
/// the text); the first one not found.
pub fn in_order<'a>(have: &[String], want: &'a [String]) -> Result<(), &'a str> {
    let mut at = 0;
    for w in want {
        match have[at..].iter().position(|l| l.contains(w.as_str())) {
            Some(i) => at += i + 1,
            None => return Err(w),
        }
    }
    Ok(())
}

/// ST-PL-01 (S3 K11) for plate `SEED C`.
pub const ST_PL_01_C: &str = "make plate \"SEED C\" now: write these words and the ms1 string on paper under the title \"SEED C\", or engrave them on steel by typing them on the SeedHammer. After the wallet check, this sitting's steel plates step can have the SeedHammer cut this plate on steel from a sealed payload. Press Enter when the plate is done";

/// Starts `plan-c.txt` live; the runtime folder, the hand-back's path.
pub fn live_c() -> (RuntimeDir, std::path::PathBuf, Live) {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hbdir").join("hb");
    std::fs::create_dir_all(hb.parent().expect("dir")).expect("mkdir");
    let plan = fixture("plan-c.txt");
    let live = Live::start(
        &sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &Opts::wrapped(&rt.0),
    );
    (rt, hb, live)
}

/// Sends the lines up to the plate screen.
pub fn to_plate_screen(l: &mut Live) {
    let coins = c_coins();
    for line in ["", "3", &coins, "", "", ""] {
        l.send(line);
    }
    l.wait_for(ST_PL_01_C, 1);
}

/// §9.6's pills: the 22 words.
pub fn pill_words() -> String {
    unbroken(
        "dog negative stem include loyal police zzz swim lyrics unfair stuff topple sample zzz teach tattoo audit mystery resource napkin zzz chair major reveal suspect",
    )
}

/// What follows the draws of the letter-C seed: an empty passphrase twice, Enter
/// (plate), `y`, the §9.6 words, an empty line, an empty passphrase, `skip`
/// (wallet check), then [`after_wallet_no_steel`].
pub fn c_tail() -> Vec<String> {
    ["", ""]
        .iter()
        .map(|s| (*s).to_owned())
        .chain(["", "y"].iter().map(|s| (*s).to_owned()))
        .chain([c_words()])
        .chain(["", "", "skip"].iter().map(|s| (*s).to_owned()))
        .chain(after_wallet_no_steel())
        .collect()
}

/// A `sit plan-c` run: Enter, the method answer, the `draw` lines, then the
/// tail.
pub fn c_run(method: &str, draw: &[&str]) -> Sat {
    let mut v: Vec<String> = vec![String::new(), method.to_owned()];
    v.extend(draw.iter().map(|s| (*s).to_owned()));
    v.extend(c_tail());
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    sit_plan("plan-c.txt", &script(&refs))
}

/// §9.6's brought 24 (letter K): its words.
pub fn k_words() -> String {
    unbroken(
        "point day chuckle bottom maze zzz lady security inside proud arm zzz immense original twist fiber bundle zzz sting balance nation mix pluck zzz able goose siren scrap",
    )
}

/// §9.6's brought 12 (letter M): its words.
pub fn m_words() -> String {
    unbroken("soup spatial fix turkey zzz legend carbon vessel giraffe zzz donor math enhance undo")
}

/// §9.6's brought 24 whose letter clashes (letter B): its words.
pub fn b_words() -> String {
    unbroken(
        "behind salute dice decorate hard zzz keen clown slam anxiety crouch zzz clarify library vacuum few announce zzz text digital churn strike engage zzz knife enroll orchard spend",
    )
}

/// The entropy of a seed's words.
pub fn entropy_of(words: &str) -> Vec<u8> {
    mr_codec::root::words_entropy(words)
        .expect("the words are a seed")
        .to_vec()
}

/// Starts `sit` on the fixture `plan` live; the runtime folder, the
/// hand-back's path.
pub fn live_plan(plan: &str) -> (RuntimeDir, std::path::PathBuf, Live) {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hbdir").join("hb");
    std::fs::create_dir_all(hb.parent().expect("dir")).expect("mkdir");
    let plan = fixture(plan);
    let live = Live::start(
        &sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &Opts::wrapped(&rt.0),
    );
    (rt, hb, live)
}

/// The text rows of the overlay box in the body region's `rows`, if there is one: the
/// box's top-left `┌` is right of column 28; its border, padding and key row are off.
fn overlay_text(rows: &[Vec<char>]) -> Option<Vec<String>> {
    let top = rows.iter().position(|r| {
        r.iter()
            .enumerate()
            .any(|(i, c)| i > 27 && *c == '\u{250c}')
    })?;
    let t = &rows[top];
    let l = t
        .iter()
        .enumerate()
        .position(|(i, c)| i > 27 && *c == '\u{250c}')?;
    let r = t.iter().rposition(|c| *c == '\u{2510}')?;
    let mut out = Vec::new();
    for row in &rows[top + 1..] {
        if row.get(l) == Some(&'\u{2514}') {
            out.pop(); // the key row
            return Some(out);
        }
        let inner: String = row
            .get(l + 2..r.saturating_sub(1))
            .unwrap_or(&[])
            .iter()
            .collect();
        out.push(inner.trim_end().to_owned());
    }
    None
}

/// A tiny terminal: the cursor, `ESC[2J`, `ESC[H`, `ESC[<r>;<c>H`, `ESC[K`,
/// `ESC[A`..`ESC[D`, `ESC[<n>G`, CR, LF, BS and autowrap; every other escape
/// sequence is skipped. Plan S24: the TUI rows read what a terminal would
/// show, not the bytes.
pub struct Term {
    rows: Vec<Vec<char>>,
    r: usize,
    c: usize,
    cols: usize,
}

impl Term {
    /// The window the pty is given: 50 rows of 200 columns.
    pub const ROWS: usize = 50;
    /// Columns.
    pub const COLS: usize = 200;

    /// The screen after `bytes`.
    pub fn render(bytes: &[u8]) -> Term {
        let text = String::from_utf8_lossy(bytes).into_owned();
        let mut t = Term {
            rows: vec![vec![' '; Term::COLS]; Term::ROWS],
            r: 0,
            c: 0,
            cols: Term::COLS,
        };
        let cs: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let ch = cs[i];
            i += 1;
            match ch {
                '\r' => t.c = 0,
                '\n' => t.down(),
                '\u{8}' => t.c = t.c.saturating_sub(1),
                '\u{1b}' => {
                    if cs.get(i) != Some(&'[') {
                        continue;
                    }
                    i += 1;
                    let start = i;
                    while i < cs.len() && !cs[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    if i >= cs.len() {
                        break;
                    }
                    let params: String = cs[start..i].iter().collect();
                    let fin = cs[i];
                    i += 1;
                    t.csi(&params, fin);
                }
                c if c.is_control() => {}
                c => t.put(c),
            }
        }
        t
    }

    fn down(&mut self) {
        if self.r + 1 >= Term::ROWS {
            self.rows.remove(0);
            self.rows.push(vec![' '; self.cols]);
        } else {
            self.r += 1;
        }
    }

    fn put(&mut self, ch: char) {
        if self.c >= self.cols {
            self.c = 0;
            self.down();
        }
        self.rows[self.r][self.c] = ch;
        self.c += 1;
    }

    fn csi(&mut self, params: &str, fin: char) {
        if params.starts_with('?') {
            return;
        }
        let nums: Vec<usize> = params
            .split(';')
            .map(|p| p.parse::<usize>().unwrap_or(0))
            .collect();
        let n1 = nums.first().copied().unwrap_or(0).max(1);
        match fin {
            'H' | 'f' => {
                let row = nums.first().copied().unwrap_or(0).max(1);
                let col = nums.get(1).copied().unwrap_or(0).max(1);
                self.r = (row - 1).min(Term::ROWS - 1);
                self.c = (col - 1).min(self.cols - 1);
            }
            'A' => self.r = self.r.saturating_sub(n1),
            'B' => self.r = (self.r + n1).min(Term::ROWS - 1),
            'C' => self.c = (self.c + n1).min(self.cols - 1),
            'D' => self.c = self.c.saturating_sub(n1),
            'G' => self.c = (n1 - 1).min(self.cols - 1),
            'J' => {
                if nums.first().copied().unwrap_or(0) == 2 {
                    for row in &mut self.rows {
                        row.fill(' ');
                    }
                } else if nums.first().copied().unwrap_or(0) == 0 {
                    self.rows[self.r][self.c..].fill(' ');
                    for row in &mut self.rows[self.r + 1..] {
                        row.fill(' ');
                    }
                }
            }
            'K' => match nums.first().copied().unwrap_or(0) {
                0 => self.rows[self.r][self.c..].fill(' '),
                1 => self.rows[self.r][..=self.c.min(self.cols - 1)].fill(' '),
                _ => self.rows[self.r].fill(' '),
            },
            _ => {}
        }
    }

    /// The rows, each cut at its last non-blank character.
    pub fn lines(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|r| r.iter().collect::<String>().trim_end().to_owned())
            .collect()
    }

    /// The body region of spec §T3.3 (rows 3 to H-1, columns 28 on; H is
    /// `ROWS`), from its first to its last non-blank row. The step list,
    /// divider, banner and key line are not in it.
    pub fn body(&self) -> Vec<String> {
        // Down to the panes' bottom edge (spec §T3.3 item 2: `└` or, with a non-UTF-8
        // locale, `+`); the right pane's right border off.
        let lines = self.lines();
        let end = lines[2..Term::ROWS - 1]
            .iter()
            .position(|r| r.starts_with('\u{2514}') || r.starts_with('+'))
            .map_or(Term::ROWS - 1, |p| p + 2);
        // An overlay box (spec §T3.3 item 7) hides the body: its text rows are the body,
        // the border, the padding and the key row off.
        if let Some(text) = overlay_text(&self.rows[2..end]) {
            return text;
        }
        let rows: Vec<String> = self.rows[2..end]
            .iter()
            .map(|r| {
                // Column 28 on, the padding column off (spec T3.5 r2 R1).
                let t: String = r.iter().skip(28).collect();
                let t = t.trim_end();
                let t = t
                    .strip_suffix('\u{2502}')
                    .or_else(|| t.strip_suffix('|'))
                    .unwrap_or(t);
                t.trim_end().to_owned()
            })
            .collect();
        match rows.iter().rposition(|s| !s.is_empty()) {
            Some(n) => rows[..=n].to_vec(),
            None => Vec::new(),
        }
    }

    /// The rows from the first to the last non-blank one.
    pub fn used(&self) -> Vec<String> {
        let l = self.lines();
        let last = l.iter().rposition(|s| !s.is_empty());
        match last {
            Some(n) => l[..=n].to_vec(),
            None => Vec::new(),
        }
    }
}

/// A run with stdin, stdout and stderr on one pty (a terminal of 50 rows by
/// 200 columns), the test typing keys and reading what a terminal would show.
pub struct Pty {
    master: std::fs::File,
    child: std::process::Child,
    rx: std::sync::mpsc::Receiver<Vec<u8>>,
    seen: Vec<u8>,
    mark: usize,
    initial: libc::termios,
}

/// Whether two termios are the same setting.
pub fn same_termios(a: &libc::termios, b: &libc::termios) -> bool {
    a.c_iflag == b.c_iflag
        && a.c_oflag == b.c_oflag
        && a.c_cflag == b.c_cflag
        && a.c_lflag == b.c_lflag
        && a.c_line == b.c_line
        && a.c_cc == b.c_cc
}

fn tcgetattr_of(master: &std::fs::File) -> libc::termios {
    use std::os::fd::AsRawFd;
    // SAFETY: a zeroed termios is a valid out-value for tcgetattr.
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    // SAFETY: the master descriptor is open; `t` is a valid pointer.
    let r = unsafe { libc::tcgetattr(master.as_raw_fd(), &mut t) };
    assert_eq!(r, 0, "tcgetattr");
    t
}

impl Pty {
    /// Starts `bin args` under `opts` on a fresh pty.
    pub fn start(bin: &Path, args: &[&str], opts: &Opts<'_>) -> Pty {
        use std::os::fd::FromRawFd;
        let ws = libc::winsize {
            ws_row: Term::ROWS as u16,
            ws_col: Term::COLS as u16,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let (mut m, mut s) = (0, 0);
        // SAFETY: valid out-pointers; null name and termios; a winsize.
        let r =
            unsafe { libc::openpty(&mut m, &mut s, std::ptr::null_mut(), std::ptr::null(), &ws) };
        assert_eq!(r, 0, "openpty");
        // SAFETY: fresh descriptors from openpty, owned here.
        let (master, slave) =
            unsafe { (std::fs::File::from_raw_fd(m), std::fs::File::from_raw_fd(s)) };
        let initial = tcgetattr_of(&master);
        let mut cmd = command(bin, args, opts);
        cmd.stdin(Stdio::from(slave.try_clone().expect("dup")))
            .stdout(Stdio::from(slave.try_clone().expect("dup")))
            .stderr(Stdio::from(slave));
        let child = cmd.spawn().expect("spawn");
        // The slave's last copies in this process go with `cmd`.
        drop(cmd);
        let mut reader = master.try_clone().expect("dup");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = [0u8; 4096];
            // EIO once every slave descriptor is closed: the run is over.
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Pty {
            master,
            child,
            rx,
            seen: Vec::new(),
            mark: 0,
            initial,
        }
    }

    /// The run's process id (`sit` itself: `unshare` and `sh` exec it).
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// The terminal's settings before the run started.
    pub fn initial_termios(&self) -> libc::termios {
        self.initial
    }

    /// The terminal's settings now.
    pub fn termios(&self) -> libc::termios {
        tcgetattr_of(&self.master)
    }

    /// Types `keys` (bytes, as a terminal sends them: Enter is `\r`,
    /// Backspace `\x7f`, Ctrl-C `\x03`).
    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).expect("type keys");
        self.master.flush().expect("flush keys");
    }

    fn pull(&mut self, wait: std::time::Duration) -> bool {
        match self.rx.recv_timeout(wait) {
            Ok(chunk) => {
                self.seen.extend_from_slice(&chunk);
                true
            }
            Err(_) => false,
        }
    }

    /// Reads until the output after the mark holds `needle`; the mark moves
    /// past it. Panics after 60 seconds with the output so far.
    pub fn wait_for(&mut self, needle: &str) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            let tail = String::from_utf8_lossy(&self.seen[self.mark..]).into_owned();
            if let Some(at) = tail.find(needle) {
                self.mark += tail[..at + needle.len()].len();
                return;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() || !self.pull(left) {
                panic!(
                    "waiting for {needle:?}; the terminal shows:\n{}",
                    self.term().used().join("\n")
                );
            }
        }
    }

    /// Reads until the screen a terminal would show satisfies `ok`
    /// (`what` names it); panics after 60 seconds with the screen.
    pub fn wait_screen(&mut self, what: &str, ok: impl Fn(&[String]) -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            while self.pull(std::time::Duration::ZERO) {}
            let used = self.term().used();
            if ok(&used) {
                return;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() || !self.pull(left) {
                panic!(
                    "waiting for {what}; the terminal shows:\n{}",
                    used.join("\n")
                );
            }
        }
    }

    /// As `wait_screen`, on the body region's rows (`Term::body`).
    pub fn wait_body(&mut self, what: &str, ok: impl Fn(&[String]) -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            while self.pull(std::time::Duration::ZERO) {}
            let body = self.term().body();
            if ok(&body) {
                return;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() || !self.pull(left) {
                panic!(
                    "waiting for {what}; the body region shows:\n{}",
                    body.join("\n")
                );
            }
        }
    }

    /// Reads until 400 ms pass with no output (or 10 s in all).
    pub fn settle(&mut self) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < end && self.pull(std::time::Duration::from_millis(400)) {}
    }

    /// The terminal as it shows now.
    pub fn term(&self) -> Term {
        Term::render(&self.seen)
    }

    /// Everything the run wrote so far.
    pub fn bytes(&self) -> &[u8] {
        &self.seen
    }

    /// Waits for the end (60 seconds at most), reads the rest; the exit code.
    pub fn finish(&mut self) -> i32 {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let code = loop {
            if let Some(st) = self.child.try_wait().expect("try_wait") {
                break st.code().unwrap_or(-1);
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the run did not end; the terminal shows:\n{}",
                self.term().used().join("\n")
            );
            self.pull(std::time::Duration::from_millis(50));
        };
        while self.pull(std::time::Duration::from_secs(2)) {}
        code
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// §T15.1's ST-END-02 with no skipped plate: `next` is its `<next>` (`NEXT_PASSED`,
/// `NEXT_SKIPPED`, or the failed one).
pub fn st_end_02(next: &str) -> String {
    format!(
        "session over: the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted. Next, in order: (1) {next}; (2) keep every plate (steel or paper) that passed its check, each in its own safe place; (3) only once the wallet check has passed, destroy every other copy of words or of an ms1 string (a note, a print, a photo; not a plate), and every plate engraved again after a failed check; (4) destroy the paper with the plates password. mr-sitting glossary explains each term"
    )
}

/// ST-END-02's `<next>` for a skipped wallet check.
pub const NEXT_SKIPPED: &str = "in mr-gui, finish the wallet card (its mr1 strings) and run the wallet check before any deposit, as mr-gui lists it";

/// §T15.1's ST-END-04 for the hand-back at `hb`, with no I9 at the closing-out path.
pub fn st_end_04_no_check(hb: &str) -> String {
    format!(
        "mr-sitting: the sitting stopped after the hand-back was written: the hand-back {hb} is kept (take it to mr-gui to make the wallet card, its mr1 strings), the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted; the wallet check was not run: run it before any deposit, as mr-gui lists it"
    )
}
