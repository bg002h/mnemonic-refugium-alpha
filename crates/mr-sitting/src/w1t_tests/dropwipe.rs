//! A session dropped by a panic wipes its RAM folder and still prints
//! ST-HARD-02 (spec §3.5; FOLLOWUPS mr-sitting-panic-wipe-drops-st-hard-02).
//! Each test is its own process under nextest, so stderr is redirected here.
use super::{PLATES_ANSWERS, c_line, line_run};
use std::os::fd::AsRawFd;
use std::path::PathBuf;

fn runtime() -> PathBuf {
    PathBuf::from(format!("/dev/shm/mr-w1t-line-{}", std::process::id()))
}

/// The seam of the plates write (salt, 16 bytes): plants a folder in the RAM
/// folder, so the wipe cannot remove it, then panics.
fn seam_panics(buf: &mut [u8]) -> std::io::Result<()> {
    if buf.len() == 16 {
        let ram = runtime().join("refugium-sitting");
        std::fs::create_dir(ram.join("blocker")).expect("plant a folder");
        panic!("a panic after the RAM folder was made");
    }
    buf.fill(0x07);
    Ok(())
}

#[test]
fn ms_hard_panic_drop_prints_st_hard_02() {
    let log = std::env::temp_dir().join(format!("mr-dropwipe-{}", std::process::id()));
    let f = std::fs::File::create(&log).expect("stderr capture file");
    // SAFETY: fd 2 becomes the capture file; this test is its own process.
    assert!(unsafe { libc::dup2(f.as_raw_fd(), 2) } >= 0);
    let a = c_line(&PLATES_ANSWERS);
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        line_run("plan-c.txt", &refs, seam_panics)
    }));
    let ram = runtime().join("refugium-sitting");
    let _ = std::fs::remove_dir(ram.join("blocker"));
    let _ = std::fs::remove_dir(&ram);
    let _ = std::fs::remove_dir_all(runtime());
    let err = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = std::fs::remove_file(&log);
    assert!(r.is_err(), "the seam panicked");
    assert!(
        err.contains("the plates file could not be wiped") && err.contains("refugium-sitting"),
        "ST-HARD-02 on stderr: {err:?}"
    );
}
