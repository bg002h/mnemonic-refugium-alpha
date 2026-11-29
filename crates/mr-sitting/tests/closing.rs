//! S20: the closing check (spec §7, §8.7, §15 ST-CI-xx, ST-CL-xx, ST-END-04).

use crate::common::{self, Live, Opts, RuntimeDir};
use crate::sit_hot::{full_child, full_lines};
use mr_codec::sitting::{closing, handback};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::w1t_line::{ST_CL_04_W, ST_W_07_LINE, ST_W_11, ST_W_L1, st_cl_02};

const ST_CL_03_B: &str = "wallet check passed: on the wallet card (its mr1 strings), each seat the hand-back gives a seed of this sitting holds that seed's key, and the phone wallet seed is seed B's BIP-85 child";
const ST_CL_02_B_REGROW: &str = " (seed B has no plate of its own: regrow its words from root 1's plate with mr-sitting child --network signet --letters B)";
const CARD: &str = "mr1qzsqs5wysg027ejqyzpqqxpy6u5rff9g97v0gg44h3fduaj6vm22pw8s6s3cf5lpagfdj";

/// What follows the wallet check (S3 K3): the plates password row, a declined Steel row, the end.
fn send_after_wallet(live: &mut Live) {
    for x in common::AFTER_WALLET {
        live.send(x);
    }
}

/// A live `sit` of plan-full.txt, answered up to ST-HB-W1 (the hand-back
/// is written; ST-CL-01 is next).
pub(crate) struct Sitting {
    pub(crate) rt: RuntimeDir,
    pub(crate) hb: PathBuf,
    pub(crate) closing_in: PathBuf,
    pub(crate) closing_out: PathBuf,
    pub(crate) live: Live,
}

pub(crate) fn start() -> Sitting {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = rt.0.join("plan-copy.txt");
    let closing_in = rt.0.join("closing-in");
    let closing_out = rt.0.join("closing-out");
    std::fs::copy(common::fixture("plan-full.txt"), &plan).expect("copy the plan");
    let (_, child) = full_child();
    let words = child.words_text();
    let mut live = Live::start(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
            "--closing-in",
            closing_in.to_str().expect("utf-8"),
            "--closing-out",
            closing_out.to_str().expect("utf-8"),
        ],
        &Opts::wrapped(&rt.0),
    );
    for l in full_lines(&[], Some(words.as_str())) {
        live.send(&l);
    }
    live.wait_for("hand-back written: ", 1);
    Sitting {
        rt,
        hb,
        closing_in,
        closing_out,
        live,
    }
}

impl Sitting {
    pub(crate) fn hand_back(&self) -> handback::HandBack {
        handback::parse(&std::fs::read(&self.hb).expect("the hand-back")).expect("parse")
    }

    /// Writes §T10.1's I8: the plan's id, sha and network, the SHA-256 of the hand-back's bytes,
    /// every `mr1` word of `args` as a `card` line, `args` as the `arg` lines.
    fn write_i8(&self, args: &[String]) {
        use sha2::{Digest, Sha256};
        use std::fmt::Write;
        let h = self.hand_back();
        let mut sha = String::new();
        for b in Sha256::digest(std::fs::read(&self.hb).expect("the hand-back")) {
            write!(sha, "{b:02x}").expect("write to a string");
        }
        let i8 = closing::ClosingIn {
            network: h.network,
            plan_id: h.plan_id,
            plan_sha256: h.plan_sha256,
            handback_sha256: sha,
            cards: args
                .iter()
                .filter(|a| a.starts_with("mr1"))
                .cloned()
                .collect(),
            records: Vec::new(),
            args: args.to_vec(),
        };
        std::fs::write(&self.closing_in, closing::write_i8(&i8)).expect("write I8");
    }

    /// Sends an empty line (read the closing file) and waits for ST-W-L1 to be printed `n` times.
    fn empty_then_l1(&mut self, n: usize) {
        self.live.send("");
        self.live.wait_for(ST_W_L1, n);
    }

    /// Ends the session: `skip` (ASCII case folded, spaces and tabs cut) at ST-W-L1, then the
    /// end's Enter.
    fn end_skip(mut self) -> (Run2, PathBuf, PathBuf, RuntimeDir) {
        self.live.send(" \tSKIP\t ");
        send_after_wallet(&mut self.live);
        let r = self.live.finish();
        (r, self.closing_out, self.hb, self.rt)
    }
}

type Run2 = common::Run;

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn ms_sit_closing_bad_command() {
    let mut s = start();
    s.write_i8(&strings(&[
        CARD,
        "--network",
        "signet",
        "--seeds",
        "-",
        "--bogus",
    ]));
    s.live.wait_for(ST_W_L1, 1);
    s.empty_then_l1(2);
    let (r, out, _, _rt) = s.end_skip();
    assert_eq!(r.code, 0, "{r:?}");
    let want =
        "the closing file's command does not read: error: unexpected argument '--bogus' found";
    let lines = r.err_lines();
    assert_eq!(lines.iter().filter(|l| *l == want).count(), 1, "{r:?}");
    let at = lines.iter().position(|l| l == want).expect("ST-CI-05");
    assert_eq!(lines[at + 1], ST_W_L1, "{r:?}");
    assert!(!out.exists(), "no I9");
}

#[test]
fn ms_sit_closing_bad_files() {
    let mut s = start();
    s.live.wait_for(ST_W_L1, 1);
    // E-SIT-37: only spaces and tabs are cut at the ends of the answer; a
    // no-break space makes it another answer: ST-W-L1 again, no ST-UI-02.
    s.live.send("\u{a0}skip");
    s.live.wait_for(ST_W_L1, 2);
    // I8 missing: an empty line reads it.
    s.empty_then_l1(3);
    // `--passphrase` in the middle of the words.
    s.write_i8(&strings(&[
        CARD,
        "--passphrase",
        "x",
        "--network",
        "signet",
        "--seeds",
        "-",
    ]));
    s.empty_then_l1(4);
    // No `--seeds -`.
    s.write_i8(&strings(&[CARD, "--network", "signet"]));
    s.empty_then_l1(5);
    let path = s.closing_in.display().to_string();
    let (r, out, _, _rt) = s.end_skip();
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        format!("the closing file {path} cannot be used: cannot read the file: No such file or directory (os error 2)"),
        ST_W_L1.to_owned(),
        "the closing file gives --passphrase: mr-sitting gives seed B's passphrase itself; mr-gui leaves it out".to_owned(),
        ST_W_L1.to_owned(),
        "the closing file has no --seeds -".to_owned(),
        ST_W_L1.to_owned(),
    ];
    let lines = r.err_lines();
    let at = lines
        .iter()
        .position(|l| *l == want[0])
        .unwrap_or_else(|| panic!("ST-CI-01 missing: {r:?}"));
    assert_eq!(&lines[at..at + want.len()], &want[..], "{r:?}");
    assert!(
        !lines.iter().any(|l| l == "answer y or n"),
        "no ST-UI-02 at ST-CL-01: {r:?}"
    );
    assert!(!out.exists(), "no I9");
}

#[test]
fn ms_sit_closing_later() {
    let mut s = start();
    s.live.wait_for(ST_W_L1, 1);
    let (r, out, hb, _rt) = {
        let (r, out, hb, rt) = s.end_skip();
        (r, out, hb, rt)
    };
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    assert_eq!(lines.iter().filter(|l| *l == ST_W_L1).count(), 1, "{r:?}");
    assert!(
        lines.iter().any(|l| *l == st_cl_02(ST_CL_02_B_REGROW)),
        "ST-CL-02 missing: {r:?}"
    );
    assert!(!out.exists(), "no I9 for `later`");
    assert!(hb.exists(), "the hand-back is kept");
}

#[test]
fn ms_sit_closing_later_no_plate() {
    let mut s = start();
    s.live.wait_for(ST_W_L1, 1);
    let (r, out, _, _rt) = s.end_skip();
    assert_eq!(r.code, 0, "{r:?}");
    let want = st_cl_02(ST_CL_02_B_REGROW);
    assert!(r.err_lines().iter().any(|l| *l == want), "{r:?}");
    assert!(!out.exists(), "no I9");
}

/// `mr create` from the hand-back's fields, as mr-gui would (§14.2, the
/// shipped hot record route): the seat records as `--keys`, the roles from
/// the key blocks, the seat map from the plan's seat lines, and the hot
/// block's flags. Its stdout and stderr; the exit code.
fn mr_create(s: &Sitting) -> (i32, String) {
    mr_create_seats(s, 5)
}

/// `mr_create` for the card of the hand-back's first `n` seats only (template
/// `sortedmulti(3,@0..@n-1)`): the seats from @n up are left off the card.
pub(crate) fn mr_create_seats(s: &Sitting, n: usize) -> (i32, String) {
    let h = s.hand_back();
    let hot = h.hot.as_ref().expect("a hot block");
    let mut seats: Vec<(u32, char, String)> = Vec::new();
    for k in &h.keys {
        for r in &k.records {
            seats.push((
                r.seat,
                k.letter,
                format!("[{}/{}]{}", r.fingerprint, r.path, r.xpub),
            ));
        }
    }
    seats.sort();
    seats.truncate(n);
    let map: Vec<String> = seats.iter().map(|(_, l, _)| l.to_string()).collect();
    let template = format!(
        "wsh(sortedmulti(3,{}))",
        (0..n)
            .map(|j| format!("@{j}"))
            .collect::<Vec<_>>()
            .join(",")
    );
    let mut a = strings(&[
        "create",
        &template,
        "--network",
        &h.network,
        "--height",
        "1000000",
        "--time",
        "1900000000",
        "--preset",
        "none",
        "--no-other-cards-on-these-paths",
        "--seat-map",
        &map.join(","),
        "--root-record",
        s.hb.to_str().expect("utf-8"),
        "--root-first-card",
        "--same-seed",
    ]);
    a.push("--keys".into());
    for (j, _, r) in &seats {
        a.push(format!("@{j}={r}"));
    }
    // A key whose letter fills no seat of this card gets no role (create refuses a role naming
    // an unused seed).
    for k in h
        .keys
        .iter()
        .filter(|k| seats.iter().any(|(_, l, _)| *l == k.letter))
    {
        a.push("--role".into());
        a.push(format!("{}={}:{}", k.person, k.role, k.letter));
    }
    let parent = h
        .keys
        .iter()
        .find(|k| k.letter == hot.letter)
        .expect("parent");
    a.extend(strings(&[
        "--hot-child",
        &format!("{}:{}", hot.letter, hot.words),
        "--first-hot-child",
        &hot.letter.to_string(),
        "--hot-record",
        &format!("{}/{}/{}={}", hot.letter, hot.words, hot.index, hot.word1),
        "--hot-key",
    ]));
    a.extend(hot.keys.iter().map(|k| {
        let (origin, xpub) = k.split_once(']').expect("a record");
        format!("{}]{xpub}", origin.replace('h', "'"))
    }));
    a.extend(strings(&[
        "--hot-parent-passphrase",
        if hot.parent_passphrase { "yes" } else { "no" },
        "--hot-parent-fp",
        &parent.fingerprint,
    ]));
    let mut child = Command::new(common::mr_bin())
        .args(&a)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mr");
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(b"Alice's phone\n")
            .expect("stdin");
    }
    let o = child.wait_with_output().expect("mr create");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    (o.status.code().unwrap_or(-1), text)
}

/// I8's `arg` words from create's parentage line: the words after `mr
/// verify`, quotes removed, `MR1_CARD` the card's strings and each `KEY_n`
/// the record of seat n-1; `-` kept (errata E92).
pub(crate) fn parentage_args(s: &Sitting, created: &str) -> Vec<String> {
    let line = created
        .lines()
        .find(|l| l.contains("'s parentage with seed "))
        .unwrap_or_else(|| panic!("no parentage step:\n{created}"));
    let cmd = line.split('`').nth(1).expect("the command");
    let mut words = Vec::new();
    let (mut w, mut quoted) = (String::new(), false);
    for ch in cmd.chars() {
        match ch {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !w.is_empty() {
                    words.push(std::mem::take(&mut w));
                }
            }
            _ => w.push(ch),
        }
    }
    if !w.is_empty() {
        words.push(w);
    }
    assert_eq!(words[..2], ["mr", "verify"], "{words:?}");
    let card: Vec<String> = created
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("mr1"))
        .map(str::to_owned)
        .collect();
    let h = s.hand_back();
    let mut records: Vec<(u32, String)> = Vec::new();
    for k in &h.keys {
        for r in &k.records {
            records.push((r.seat, format!("[{}/{}]{}", r.fingerprint, r.path, r.xpub)));
        }
    }
    records.sort();
    let mut v = Vec::new();
    for w in &words[2..] {
        if w == "MR1_CARD" {
            v.extend(card.iter().cloned());
        } else if let Some(n) = w.strip_prefix("KEY_") {
            let n: usize = n.parse().expect("a number");
            v.push(records[n - 1].1.clone());
        } else {
            v.push(w.clone());
        }
    }
    v
}

#[test]
fn ms_sit_closing_ready_pass() {
    let mut s = start();
    let (code, created) = mr_create(&s);
    assert_eq!(code, 0, "mr create failed:\n{created}");
    let args = parentage_args(&s, &created);
    s.write_i8(&args);
    s.live.send("");
    s.live.wait_for(ST_CL_03_B, 1);
    let out = s.closing_out.clone();
    let h = s.hand_back();
    send_after_wallet(&mut s.live);
    let r = s.live.finish();
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let want = [
        ST_W_L1.to_owned(),
        format!("closing result written: {}", out.display()),
        ST_CL_03_B.to_owned(),
    ];
    assert_eq!(common::in_order(&lines, &want), Ok(()), "{r:?}");
    assert!(
        r.err.contains("verify: passed for hot child"),
        "the parentage form's lines: {r:?}"
    );
    let i9 = closing::parse_i9(&std::fs::read(&out).expect("I9")).expect("parse I9");
    assert!(i9.pass, "{i9:?}");
    // rw#144 s1 I-1: I9 names the I8 bytes this run checked.
    use sha2::Digest as _;
    let i8_sha = sha2::Sha256::digest(std::fs::read(&s.closing_in).expect("I8"))
        .iter()
        .fold(String::new(), |mut h, b| {
            use std::fmt::Write as _;
            let _ = write!(h, "{b:02x}");
            h
        });
    assert_eq!(i9.closing_in_sha256, i8_sha, "I9's closing-in-sha256");
    assert_eq!(
        (i9.plan_id, i9.plan_sha256, i9.network),
        (h.plan_id, h.plan_sha256, h.network)
    );
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(&out)
        .expect("I9 metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn ms_sit_closing_ready_fail() {
    let mut s = start();
    let (code, created) = mr_create(&s);
    assert_eq!(code, 0, "mr create failed:\n{created}");
    let mut args = parentage_args(&s, &created);
    // Another seed's fingerprint (key D's) where seed B's parent
    // fingerprint is named: the form names another seed's words.
    let h = s.hand_back();
    let own = h
        .keys
        .iter()
        .find(|k| k.letter == 'B')
        .expect("B")
        .fingerprint
        .clone();
    let other = h
        .keys
        .iter()
        .find(|k| k.letter == 'D')
        .expect("D")
        .fingerprint
        .clone();
    let mut changed = false;
    for a in &mut args {
        if *a == own {
            *a = other.clone();
            changed = true;
        }
    }
    assert!(changed, "the form names seed B's fingerprint: {args:?}");
    s.write_i8(&args);
    s.live.send("");
    s.live.wait_for(ST_CL_04_W, 1);
    let out = s.closing_out.clone();
    s.live.send("skip");
    send_after_wallet(&mut s.live);
    let r = s.live.finish();
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_W_L1.to_owned(),
        format!("closing result written: {}", out.display()),
        ST_W_11.to_owned(),
        ST_CL_04_W.to_owned(),
        ST_W_07_LINE.to_owned(),
        ST_W_L1.to_owned(),
        "the sitting is done. It made or read: ".to_owned(),
        "session over: the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted. Next, in order: (1) mr-gui will not take deposits to this wallet: ".to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!r.err.contains(ST_CL_03_B), "{r:?}");
    let i9 = closing::parse_i9(&std::fs::read(&out).expect("I9")).expect("parse I9");
    assert!(!i9.pass, "{i9:?}");
}

#[test]
fn ms_sit_stop_after_handback() {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = rt.0.join("plan-copy.txt");
    let closing_in = rt.0.join("closing-in");
    let closing_out = rt.0.join("closing-out");
    std::fs::copy(common::fixture("plan-full.txt"), &plan).expect("copy the plan");
    let (_, child) = full_child();
    let words = child.words_text();
    let stdin = {
        let v = full_lines(&[], Some(words.as_str()));
        let refs: Vec<&str> = v.iter().map(String::as_str).collect();
        common::script(&refs)
    };
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
            "--closing-in",
            closing_in.to_str().expect("utf-8"),
            "--closing-out",
            closing_out.to_str().expect("utf-8"),
        ],
        &stdin,
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 1, "{r:?}");
    let want = format!(
        "mr-sitting: the sitting stopped after the hand-back was written: the hand-back {} is kept (take it to mr-gui to make the wallet card, its mr1 strings), the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted; the wallet check was not run: run it before any deposit, as mr-gui lists it",
        hb.display()
    );
    assert_eq!(
        r.err_lines().last().map(String::as_str),
        Some(want.as_str()),
        "{r:?}"
    );
    assert!(r.err_lines().iter().any(|l| l == ST_W_L1), "{r:?}");
    assert!(hb.exists(), "the hand-back is kept");
    assert!(
        !rt.0.join("refugium-sitting").exists(),
        "the plates folder is gone"
    );
    assert!(!closing_out.exists(), "no I9");
}

/// E-SIT-46: a link at `<closing-out>.tmp` is unlinked, never written
/// through: its target keeps its bytes and I9 is a file of its own;
/// ST-CL-06, ST-LINK-01, ST-UI-01 and one line read, then ST-CL-03.
#[test]
fn ms_sit_closing_tmp_link_removed() {
    let mut s = start();
    let decoy = RuntimeDir::new();
    let victim = decoy.0.join("victim");
    std::fs::write(&victim, b"keep me").expect("write");
    let mut tmp = s.closing_out.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::os::unix::fs::symlink(&victim, &tmp).expect("symlink");
    let (code, created) = mr_create(&s);
    assert_eq!(code, 0, "mr create failed:\n{created}");
    let args = parentage_args(&s, &created);
    s.write_i8(&args);
    s.live.send("");
    s.live.wait_for("closing result written: ", 1);
    let out = s.closing_out.clone();
    // The ST-UI-01 line, then ST-END-01's.
    s.live.send("");
    send_after_wallet(&mut s.live);
    let r = s.live.finish();
    assert_eq!(
        std::fs::read(&victim).ok().as_deref(),
        Some(&b"keep me"[..]),
        "the linked file is untouched: {r:?}"
    );
    let m = std::fs::symlink_metadata(&out).expect("I9");
    assert!(m.is_file(), "I9 is a file of its own: {r:?}");
    let want = [
        format!("closing result written: {}", out.display()),
        format!(
            "warning: {} was a link to {}, and mr-sitting never makes one there: another program or person made it, as an attacker does to make mr-sitting overwrite or delete other files; mr-sitting deleted it without following or opening it, so no other file was changed",
            tmp.display(),
            victim.display()
        ),
        "press Enter to go on".to_owned(),
        ST_CL_03_B.to_owned(),
    ];
    let lines = r.err_lines();
    let at = lines
        .iter()
        .position(|l| l.starts_with("closing result written: "))
        .expect("ST-CL-06");
    assert_eq!(lines.get(at..at + 4), Some(&want[..]), "{r:?}");
    assert_eq!(r.code, 0, "{r:?}");
}

/// W1b R2: a session whose heap outgrows the lock limit after the lock
/// (3 MiB: the closing check) finishes: memory is unlocked, ST-HARD-01
/// `lock its memory in RAM` prints once, the check passes, exit 0.
#[test]
fn ms_w1b_valve_unlocks() {
    // SAFETY: nextest runs this test alone in its process.
    unsafe { std::env::set_var("W1B_MEMLOCK", "3145728") };
    let mut s = start();
    let (code, created) = mr_create(&s);
    assert_eq!(code, 0, "mr create failed:\n{created}");
    let args = parentage_args(&s, &created);
    s.write_i8(&args);
    s.live.send("");
    s.live.wait_for(ST_CL_03_B, 1);
    send_after_wallet(&mut s.live);
    let r = s.live.finish();
    assert_eq!(r.code, 0, "{r:?}");
    let lock: Vec<&str> = r
        .err
        .lines()
        .filter(|l| {
            l.starts_with(
                "warning: could not lock its memory in RAM (Cannot allocate memory (os error 12))",
            )
        })
        .collect();
    assert_eq!(lock.len(), 1, "{r:?}");
    // RV-2 (review): ST-HARD-01 comes before the text that follows the unlock.
    let ls: Vec<&str> = r.err.lines().collect();
    let at = ls
        .iter()
        .position(|l| l.starts_with("warning: could not lock"))
        .unwrap();
    assert!(
        ls[at + 1].starts_with("its letter is K (read from its words)"),
        "{r:?}"
    );
}

/// E-SIT-61: an I8 an older mr-gui wrote, `--seeds SEEDS_YOU_HOLD`, is still
/// taken in the place of `--seeds -`.
#[test]
fn ms_sit_closing_ready_pass_old_seeds_word() {
    let mut s = start();
    let (code, created) = mr_create(&s);
    assert_eq!(code, 0, "mr create failed:\n{created}");
    let mut args = parentage_args(&s, &created);
    let at = args.iter().position(|a| a == "--seeds").expect("--seeds") + 1;
    assert_eq!(args[at], "-");
    args[at] = "SEEDS_YOU_HOLD".to_owned();
    s.write_i8(&args);
    s.live.send("");
    s.live.wait_for(ST_CL_03_B, 1);
    let out = s.closing_out.clone();
    send_after_wallet(&mut s.live);
    let r = s.live.finish();
    assert_eq!(r.code, 0, "{r:?}");
    let i9 = closing::parse_i9(&std::fs::read(&out).expect("I9")).expect("parse I9");
    assert!(i9.pass, "{i9:?}");
}
