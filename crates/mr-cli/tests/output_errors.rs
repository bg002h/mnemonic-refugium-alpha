//! A stdout that cannot be written (opened read-only, `1</dev/null`, or with
//! Linux's access mode 3) fails the run like any other write error: "mr:
//! cannot write the output: <error>" on stderr, exit 1 (FOLLOWUPS
//! `mr-output-sink-read-only-stdout`; the rule of ms, mk and md). std's
//! stdout reports EBADF as a successful write, so without the probe in
//! `src/out.rs` the output is lost and the run exits 0.
#![cfg(target_os = "linux")]

use std::os::fd::{FromRawFd, OwnedFd};
use std::process::{Command, Output, Stdio};

const BADF: &str = "mr: cannot write the output: Bad file descriptor (os error 9)";

fn mr() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mr"))
}

fn on_read_only(a: &[&str]) -> Output {
    let ro = std::fs::File::open("/dev/null").unwrap();
    mr().args(a)
        .stdout(Stdio::from(ro))
        .stderr(Stdio::piped())
        .output()
        .unwrap()
}

/// std's stdout reports EBADF as a successful write, so a stdout opened
/// read-only (`mr procedure 1</dev/null`) lost the output and exited 0.
#[test]
fn read_only_stdout_exits_1_with_the_line() {
    for a in [&["procedure"][..], &["--help"], &["--version"]] {
        let o = on_read_only(a);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{a:?}: {err}");
        assert_eq!(err.lines().last(), Some(BADF), "{a:?}: {err}");
    }
    // A run that writes nothing to stdout keeps its code and prints no line:
    // a verb that writes its files, and a verb that fails.
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("output_errors_ro");
    let _ = std::fs::remove_dir_all(&dir);
    let o = on_read_only(&["vectors", "--out", dir.to_str().unwrap()]);
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{err}");
    assert!(!err.contains("cannot write"), "{err}");
    let o = on_read_only(&["procedure", "no-such-page"]);
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "{err}");
    assert!(!err.contains("cannot write"), "{err}");
}

/// Linux accepts access mode 3 (`O_WRONLY | O_RDWR`): the fd can neither read
/// nor write, and a write gets EBADF, which std reports as a success.
#[test]
fn no_access_mode_stdout_exits_1_with_the_line() {
    let fd = unsafe { libc::open(c"/dev/null".as_ptr(), libc::O_ACCMODE) };
    assert!(fd >= 0);
    let o = mr()
        .arg("procedure")
        .stdout(Stdio::from(unsafe { OwnedFd::from_raw_fd(fd) }))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert_eq!(err.lines().last(), Some(BADF), "{err}");
}

/// A stdout opened read-write (a terminal, `1<>file`) is writable: the probe
/// must not treat it as read-only.
#[test]
fn read_write_stdout_keeps_the_output_and_exits_0() {
    let p = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("output_errors_rw");
    let rw = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&p)
        .unwrap();
    let o = mr()
        .arg("procedure")
        .stdout(Stdio::from(rw))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{err}");
    assert!(!err.contains("cannot write"), "{err}");
    assert!(std::fs::metadata(&p).unwrap().len() > 0, "output lost");
}
