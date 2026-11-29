//! The three device subcommands (spec S3 K9): `kit-write`, `kit-wipe` and
//! `erase-sealed`. None reads a secret: no lock, hardening, network test or
//! mode; one file in `$XDG_RUNTIME_DIR` for picotool, unlinked before the exit.

use std::io::Write;
use std::path::{Path, PathBuf};

use mr_codec::sitting::sealed;

use crate::picotool::{self, Erase, Runner};

/// The characters of an `mr1`, `mk1` or `md1` record after its HRP.
const ALPHABET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
/// The most bytes a kit payload's records hold, joined by one LF.
const RECORDS_MAX: usize = 32_734;

/// A plan the grammar accepted.
#[derive(Debug)]
struct Plan {
    x: u32,
    y: u32,
    digest: String,
    records: Vec<String>,
}

/// Set by the kit commands' signal handler (K9): a signal arrived.
static SIGNALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

extern "C" fn on_signal(_sig: libc::c_int) {
    SIGNALLED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// K9: SIGINT, SIGTERM and SIGHUP only note the signal, so the device file is still overwritten
/// and unlinked before the exit. A handler (not `SIG_IGN`) is reset by `exec`: picotool keeps
/// each signal's default action, so a terminal's Ctrl-C still ends it.
fn catch_signals() {
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: a zeroed `sigaction` with a handler set is valid; the handler only stores an
        // atomic, which is async-signal-safe.
        unsafe {
            let mut sa: libc::sigaction = std::mem::zeroed();
            sa.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as usize;
            sa.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut sa.sa_mask);
            libc::sigaction(sig, &sa, std::ptr::null_mut());
        }
    }
}

/// ST-KIT-14 and exit 1 when a signal arrived before the first device step (K9).
fn stopped(done: &str) -> Option<u8> {
    if !SIGNALLED.load(std::sync::atomic::Ordering::SeqCst) {
        return None;
    }
    let _ = writeln!(
        std::io::stderr(),
        "mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not {done}"
    );
    Some(1)
}

fn err(msg: String) -> u8 {
    let _ = writeln!(std::io::stderr(), "{msg}");
    2
}

/// `<n>`: a decimal with no leading zero (`0` is not one here: every bound is 1 or more).
fn number(s: &str) -> Option<u32> {
    if s.is_empty() || s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn hex_digits(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// S4 E6-5's grammar, read strictly (K9.1): the plan, or `(line, reason)` of the first failure.
fn parse_plan(bytes: &[u8]) -> Result<Plan, (usize, String)> {
    const R1: &str = "the plan is ASCII text, each line ended by one line feed, with no empty line";
    // r1: the first offending line among a bad byte, an empty line and a missing final LF.
    let mut line = 1usize;
    let mut r1_at: Option<usize> = None;
    let mut prev_lf = true; // a line start
    for &b in bytes {
        if b == b'\n' {
            if prev_lf {
                r1_at = Some(line);
                break;
            }
            line += 1;
            prev_lf = true;
        } else if (0x20..=0x7e).contains(&b) {
            prev_lf = false;
        } else {
            r1_at = Some(line);
            break;
        }
    }
    if r1_at.is_none() && (bytes.is_empty() || *bytes.last().expect("non-empty") != b'\n') {
        r1_at = Some(line);
    }
    if let Some(n) = r1_at {
        return Err((n, R1.to_owned()));
    }
    let text = std::str::from_utf8(bytes).expect("ASCII");
    let lines: Vec<&str> = text.split_terminator('\n').collect();
    let at = |i: usize| lines.get(i).copied().unwrap_or("");
    // The line number of line index i, the missing line of a short plan included.
    let n = |i: usize| i + 1;
    if at(0) != "refugium-kit-payload 1" {
        return Err((n(0), "line 1 must be refugium-kit-payload 1".into()));
    }
    if !at(1)
        .strip_prefix("set ")
        .is_some_and(|v| hex_digits(v, 16))
    {
        return Err((n(1), "expected set and 16 lower-case hex digits".into()));
    }
    let xy = at(2)
        .strip_prefix("payload ")
        .and_then(|r| r.split_once(" of "))
        .and_then(|(x, y)| Some((number(x)?, number(y)?)))
        .filter(|(x, y)| x <= y);
    let Some((x, y)) = xy else {
        return Err((n(2), "expected payload <x> of <y>, with 1 <= x <= y".into()));
    };
    let digest = at(3).strip_prefix("digest ").filter(|d| {
        let g: Vec<&str> = d.split(' ').collect();
        g.len() == 8 && g.iter().all(|g| hex_digits(g, 4))
    });
    let Some(digest) = digest else {
        return Err((
            n(3),
            "expected digest and 8 groups of 4 lower-case hex digits".into(),
        ));
    };
    let declared = at(4)
        .strip_prefix("records ")
        .and_then(number)
        .filter(|r| (1..=255).contains(r));
    let Some(declared) = declared else {
        return Err((n(4), "expected records and a number from 1 to 255".into()));
    };
    // Cards from line 6.
    let mut i = 5usize;
    let mut records: Vec<String> = Vec::new();
    let mut k = 0u32;
    loop {
        // A card line is due.
        k += 1;
        let kind = at(i)
            .strip_prefix("card ")
            .and_then(|r| r.split_once(' '))
            .filter(|(kk, kind)| number(kk) == Some(k) && ["mr1", "mk1", "md1"].contains(kind))
            .map(|(_, kind)| kind);
        let Some(kind) = kind else {
            return Err((
                n(i),
                format!("expected card {k} mr1, card {k} mk1 or card {k} md1"),
            ));
        };
        let card_line = i;
        i += 1;
        let mut held = 0;
        while let Some(rec) = lines.get(i).and_then(|l| l.strip_prefix("record ")) {
            let ok = rec
                .strip_prefix(kind)
                .is_some_and(|t| !t.is_empty() && t.chars().all(|c| ALPHABET.contains(c)));
            if !ok {
                return Err((
                    n(i),
                    format!(
                        "a record of an {kind} card starts {kind} and then holds only the characters {ALPHABET}"
                    ),
                ));
            }
            records.push(rec.to_owned());
            held += 1;
            i += 1;
        }
        let next_is_card = lines.get(i).is_some_and(|l| l.starts_with("card "));
        let next_is_end = lines.get(i) == Some(&"end");
        if held == 0 && (next_is_card || next_is_end) {
            return Err((n(card_line), format!("card {k} holds no record")));
        }
        if next_is_card {
            continue;
        }
        if next_is_end {
            i += 1;
            break;
        }
        // Neither a record, a card nor end: that line, or the last line when end is missing.
        return Err((
            n(i.min(lines.len() - 1)),
            "expected a record line, the next card or end".into(),
        ));
    }
    if i < lines.len() {
        return Err((n(i), "nothing may follow end".into()));
    }
    if records.len() != declared as usize {
        return Err((
            5,
            format!(
                "records says {declared} but the plan holds {} record lines",
                records.len()
            ),
        ));
    }
    let joined = records.iter().map(String::len).sum::<usize>() + records.len() - 1;
    if joined > RECORDS_MAX {
        return Err((
            5,
            format!(
                "the records joined by line feeds are {joined} bytes; a kit payload holds at most {RECORDS_MAX}"
            ),
        ));
    }
    Ok(Plan {
        x,
        y,
        digest: digest.to_owned(),
        records,
    })
}

/// The one file picotool reads or writes: `$XDG_RUNTIME_DIR/refugium-device-<pid>.bin`
/// (0600, `O_EXCL`), overwritten with zeros and unlinked when dropped.
struct DeviceFile {
    path: PathBuf,
}

impl DeviceFile {
    /// Creates it holding `bytes`; `Err(ST-KIT-13)` on any failure.
    fn create(runtime: &Path, bytes: &[u8]) -> Result<DeviceFile, String> {
        use std::os::unix::fs::OpenOptionsExt;
        let path = runtime.join(format!("refugium-device-{}.bin", std::process::id()));
        let bad = |e: std::io::Error| {
            format!(
                "mr-sitting: the file {} cannot be written: {e}",
                path.display()
            )
        };
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(bad)?;
        let me = DeviceFile { path: path.clone() };
        f.write_all(bytes)
            .and_then(|()| f.sync_all())
            .map_err(|e| {
                format!(
                    "mr-sitting: the file {} cannot be written: {e}",
                    path.display()
                )
            })?;
        Ok(me)
    }

    fn arg(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for DeviceFile {
    fn drop(&mut self) {
        let _ = crate::wipe::zero(&self.path);
        let _ = std::fs::remove_file(&self.path);
    }
}

/// ST-KIT-05's check, then K5.1 (ST-KIT-09): the RAM folder and the runner.
fn ready() -> Result<(PathBuf, Runner), u8> {
    // K9: base §3.5's tmpfs or ramfs test only (these commands never use `refugium-sitting`,
    // so E-SIT-45's check of it is not theirs); an empty value is not set.
    let var = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty());
    let Some(rt) = var
        .clone()
        .and_then(|v| crate::wipe::ram_dir(PathBuf::from(v)))
    else {
        let why = if var.is_none() {
            "is not set"
        } else {
            "is not on tmpfs or ramfs"
        };
        return Err(err(format!(
            "mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR {why}): this command needs one for the file picotool reads"
        )));
    };
    let runner = Runner::current();
    if let Err(why) = runner.usable() {
        return Err(err(format!(
            "mr-sitting: picotool, the program that writes the SeedHammer, cannot be used: {why}"
        )));
    }
    Ok((rt, runner))
}

/// ST-KIT-07 and exit 1 for a failed `load` or erase step.
fn failed(done: &str, why: &str) -> u8 {
    let _ = writeln!(
        std::io::stderr(),
        "mr-sitting: the SeedHammer was not {done} ({why}): check that it is the only board plugged into this computer and that it is in BOOTSEL, then run this command again"
    );
    1
}

/// `mr-sitting kit-write --kit <FILE>` (K9.1).
pub fn kit_write(kit: &Path) -> u8 {
    catch_signals();
    let p = kit.display();
    let bytes = match std::fs::read(kit) {
        Ok(b) => b,
        Err(e) => {
            return err(format!(
                "mr-sitting: the kit payload plan {p} cannot be read: {e}"
            ));
        }
    };
    let plan = match parse_plan(&bytes) {
        Ok(plan) => plan,
        Err((line, reason)) => {
            return err(format!(
                "mr-sitting: kit payload plan {p} line {line}: {reason}"
            ));
        }
    };
    let refs: Vec<&str> = plan.records.iter().map(String::as_str).collect();
    let computed = sealed::format_hash(&sealed::public_data_hash(&refs, false));
    if computed != plan.digest {
        return err(format!(
            "mr-sitting: kit payload plan {p}: its digest line says {}, but its records give {computed}: the plan changed after mr-gui wrote it; save it again from mr-gui",
            plan.digest
        ));
    }
    let packed = match sealed::pack_public(&refs) {
        Ok(b) => b,
        Err(e) => return pack_failed(&format!("the packer refused them: {e:?}")),
    };
    match sealed::open_public(&packed) {
        Err(e) => return pack_failed(&format!("the packer refused them: {e:?}")),
        Ok(back) => {
            if back.len() != plan.records.len() {
                return pack_failed(&format!(
                    "{} records, not {}",
                    back.len(),
                    plan.records.len()
                ));
            }
            if let Some(i) = back.iter().zip(&plan.records).position(|(a, b)| a != b) {
                return pack_failed(&format!("record {i} differs"));
            }
            let backs: Vec<&str> = back.iter().map(String::as_str).collect();
            if sealed::format_hash(&sealed::public_data_hash(&backs, false)) != plan.digest {
                return pack_failed("the digest of the records read back differs");
            }
        }
    }
    let (rt, runner) = match ready() {
        Ok(v) => v,
        Err(code) => return code,
    };
    if let Some(code) = stopped("written") {
        return code;
    }
    let mut image = packed;
    image.resize(picotool::REGION_LEN, 0xff);
    let file = match DeviceFile::create(&rt, &image) {
        Ok(f) => f,
        Err(m) => return err(m),
    };
    match runner.load(&file.arg(), picotool::KIT) {
        Ok(o) if o.ok() => {
            let _ = writeln!(
                std::io::stderr(),
                "kit payload {} of {} ({} records, Payload Digest {}) is written to the SeedHammer and read back the same. Unplug it, connect it to its power supply, and compare the Payload Digest it shows with this one, all 8 groups, before you engrave",
                plan.x,
                plan.y,
                plan.records.len(),
                plan.digest
            );
            0
        }
        Ok(o) => failed("written", &o.exit_and_last()),
        Err(e) => failed("written", &e.to_string()),
    }
}

fn pack_failed(why: &str) -> u8 {
    err(format!(
        "mr-sitting: the packed kit payload did not read back as the plan's records ({why}): nothing was written"
    ))
}

/// `mr-sitting kit-wipe` (K9.2).
pub fn kit_wipe() -> u8 {
    catch_signals();
    let (rt, runner) = match ready() {
        Ok(v) => v,
        Err(code) => return code,
    };
    if let Some(code) = stopped("written") {
        return code;
    }
    let mut image = vec![0u8; picotool::REGION_LEN];
    if getrandom::fill(&mut image).is_err() {
        return err("mr-sitting: the random bytes for the wipe could not be drawn".to_owned());
    }
    let file = match DeviceFile::create(&rt, &image) {
        Ok(f) => f,
        Err(m) => return err(m),
    };
    match runner.load(&file.arg(), picotool::KIT) {
        Ok(o) if o.ok() => {
            let _ = writeln!(
                std::io::stderr(),
                "the SeedHammer's kit payload region is overwritten with random bytes and read back the same: the kit payload is gone from it"
            );
            0
        }
        Ok(o) => failed("written", &o.exit_and_last()),
        Err(e) => failed("written", &e.to_string()),
    }
}

/// `mr-sitting erase-sealed` (K9.3).
pub fn erase_sealed() -> u8 {
    catch_signals();
    let (rt, runner) = match ready() {
        Ok(v) => v,
        Err(code) => return code,
    };
    if let Some(code) = stopped("erased") {
        return code;
    }
    let file = match DeviceFile::create(&rt, &[]) {
        Ok(f) => f,
        Err(m) => return err(m),
    };
    match picotool::erase_and_check(&runner, Path::new(&file.arg())) {
        Erase::Picotool(why) => failed("erased", &why),
        Erase::Read(detail) => {
            let _ = writeln!(
                std::io::stderr(),
                "mr-sitting: the SeedHammer's sealed payload region could not be read back: {detail}"
            );
            1
        }
        Erase::NotBlank(b) => {
            let _ = writeln!(
                std::io::stderr(),
                "mr-sitting: the SeedHammer's sealed payload region did not read back blank ({b} of 65536 bytes are not erased): run this command again"
            );
            1
        }
        Erase::Blank => {
            let _ = writeln!(
                std::io::stderr(),
                "the SeedHammer's sealed payload region is erased and reads back blank"
            );
            0
        }
    }
}
