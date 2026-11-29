//! `sit`'s and `verify`'s start (plan S6/S7; spec §3.1, §3.3, §3.5, §15
//! ST-START-*, ST-FILE-*).

use crate::common::{self, Opts, RuntimeDir};
use mr_codec::sitting::{handback, plan};

const ST_START_02: &str =
    "mr-sitting: another mr-sitting session is running on this computer: finish or stop it first";
const ST_UI_01: &str = "press Enter to go on";
const ST_END_03: &str = "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";

fn s(p: &std::path::Path) -> &str {
    p.to_str().expect("utf-8 path")
}

#[test]
fn ms_start_lock_held() {
    let rt = RuntimeDir::new();
    let _lock = common::Lock::take(&rt.0.join("refugium-sitting.lock"));
    let plan = common::fixture("plan-c.txt");
    let hb = rt.0.join("hb");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        "",
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(r.err_lines(), [ST_START_02], "{r:?}");
}

#[test]
fn ms_start_file_refusals() {
    let rt = RuntimeDir::new();
    let o = Opts::wrapped(&rt.0);
    let plan_c = common::fixture("plan-c.txt");
    let plan_full = common::fixture("plan-full.txt");
    let run = |args: &[&str]| common::run(&common::sitting_bin(), args, "", &o);
    // An existing hand-back.
    let there = rt.0.join("there");
    std::fs::write(&there, "x").unwrap();
    let r = run(&["sit", "--plan", s(&plan_c), "--hand-back", s(&there)]);
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: the hand-back {} already exists: mr-sitting never overwrites one; give a new path",
            there.display()
        )]
    );
    // A hand-back in a folder that does not exist.
    let lost = rt.0.join("nowhere").join("hb");
    let r = run(&["sit", "--plan", s(&plan_c), "--hand-back", s(&lost)]);
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: the hand-back's folder {} does not exist",
            rt.0.join("nowhere").display()
        )]
    );
    // An existing --closing-out.
    let hb = rt.0.join("hb");
    let cin = rt.0.join("closing-in");
    let r = run(&[
        "sit",
        "--plan",
        s(&plan_full),
        "--hand-back",
        s(&hb),
        "--closing-in",
        s(&cin),
        "--closing-out",
        s(&there),
    ]);
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: {} already exists: give a new --closing-out path",
            there.display()
        )]
    );
}

#[test]
fn ms_line_mode_history_off() {
    let rt = RuntimeDir::new();
    let plan = common::fixture("plan-c.txt");
    let hb = rt.0.join("hb");
    let first = common::first_err_line_with_tty_stdin(
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(first, mr_codec::error::HISTORY_OFF_LINE);
}

#[test]
fn ms_sit_start_screen_names() {
    let rt = RuntimeDir::new();
    let plan = common::fixture("plan-full.txt");
    let (hb, cin, cout) = (
        rt.0.join("hb"),
        rt.0.join("closing-in"),
        rt.0.join("closing-out"),
    );
    // Line mode, stdin a pipe that ends at once: the start screen, then the
    // stop of §3.5 at ST-UI-01.
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            s(&plan),
            "--hand-back",
            s(&hb),
            "--closing-in",
            s(&cin),
            "--closing-out",
            s(&cout),
        ],
        "",
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 1, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [
            "plan 3f9a0c1e on signet: this sitting makes or reads, in this order:",
            "Brought seed (dave, heir)",
            "Root 1 (alice, creator)",
            "Seed B (alice, creator), grown from root 1",
            "Seed D (carol, heir), grown from root 1",
            "Seed C (bob, cosigner)",
            "Phone wallet seed (alice), from seed B",
            ST_UI_01,
            ST_END_03,
        ],
        "{r:?}"
    );
}

/// `base` with the whole line `from` replaced by `to`.
fn swap(base: &str, from: &str, to: &str) -> String {
    let want = format!("{from}\n");
    assert!(base.contains(&want), "no line {from:?}");
    base.replacen(&want, &format!("{to}\n"), 1)
}

#[test]
fn ms_file_refusals_exit_2() {
    let rt = RuntimeDir::new();
    let o = Opts::wrapped(&rt.0);
    let text = |n: &str| std::fs::read_to_string(common::fixture(n)).expect("fixture");
    let (c, full, none2, hotq) = (
        text("plan-c.txt"),
        text("plan-full.txt"),
        text("plan-none2.txt"),
        text("plan-hotq.txt"),
    );
    let seat1 = |p: &str| swap(&c, "seat @1 m/270028h/1h/1h", &format!("seat @1 {p}"));
    let cases = [
        // ST-FILE-01 .. -04, -09
        c.replacen("make draws", "make\tdraws", 1),
        c.replacen("refugium-plan 1", "refugium-plans 1", 1),
        c.replacen("refugium-plan 1", "refugium-plan 2", 1),
        c.replacen("make draws", "mak draws", 1),
        c.replacen("plan-id 0000000c", "plan-id 0000000C", 1),
        // ST-PLAN: coin, hot parent, hot holder, hot floor, root numbering, grown letter A, letters, heir parent (hot ?, hot <L>)
        seat1("m/270028h/0h/1h"),
        swap(&full, "hot B 12", "hot E 12"),
        swap(&full, "hot-holder alice", "hot-holder carol"),
        swap(&full, "hot-floor none", "hot-floor 15"),
        swap(&none2, "root 2", "root 3"),
        swap(&none2, "key B", "key A"),
        swap(
            &hotq,
            "hot-parent dave cosigner",
            "hot-parent erin cosigner",
        ),
        swap(
            &swap(&hotq, "role cosigner", "role heir"),
            "hot-parent dave cosigner",
            "hot-parent dave heir",
        ),
        swap(
            &swap(&full, "hot B 12", "hot D 12"),
            "hot-holder alice",
            "hot-holder carol",
        ),
        format!("{c}\nkey C\nperson carol\nrole heir\nmake draws\nseat @2 m/270028h/1h/2h\n"),
    ];
    for (i, plan_text) in cases.iter().enumerate() {
        let e = plan::parse(plan_text.as_bytes()).expect_err("the case is refused by the codec");
        let p = rt.0.join(format!("plan-{i}"));
        std::fs::write(&p, plan_text).unwrap();
        let hb = rt.0.join(format!("hb-{i}"));
        let r = common::run(
            &common::sitting_bin(),
            &["sit", "--plan", s(&p), "--hand-back", s(&hb)],
            "",
            &o,
        );
        assert_eq!(r.code, 2, "case {i}: {r:?}");
        assert_eq!(
            r.err_lines(),
            [format!(
                "mr-sitting: plan {} line {}: {}",
                p.display(),
                e.line,
                e
            )],
            "case {i}"
        );
        assert!(!hb.exists(), "case {i}");
        assert!(!rt.0.join("refugium-sitting").exists(), "case {i}");
        // `verify` reads the same plan first.
        let r = common::run(
            &common::sitting_bin(),
            &["verify", "--plan", s(&p), "--hand-back", s(&hb)],
            "",
            &o,
        );
        assert_eq!(r.code, 2, "verify case {i}: {r:?}");
        assert_eq!(
            r.err_lines(),
            [format!(
                "mr-sitting: plan {} line {}: {}",
                p.display(),
                e.line,
                e
            )],
            "verify case {i}"
        );
    }
    // `verify` with a hand-back that has one bad line.
    let plan_c = common::fixture("plan-c.txt");
    let bad = "refugium-handback 2\n";
    let e = handback::parse(bad.as_bytes()).expect_err("the codec refuses it");
    let hbp = rt.0.join("bad-handback");
    std::fs::write(&hbp, bad).unwrap();
    let r = common::run(
        &common::sitting_bin(),
        &["verify", "--plan", s(&plan_c), "--hand-back", s(&hbp)],
        "",
        &o,
    );
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: hand-back {} line {}: {}",
            hbp.display(),
            e.line,
            e
        )]
    );
}

const ST_START_01: &str = "a session that did not finish left its plates file: it is now wiped (overwritten, then deleted); that session cannot be resumed: its plan is run again with new draws";
const ST_RAM_01: &str = "warning: no RAM-only folder was found (XDG_RUNTIME_DIR is not set): no plates file is written; engrave or write each plate from the screen";
const ST_PL_01B: &str = "make plate \"SEED C\" now: write these words and the ms1 string on paper, or engrave them on steel by typing them on the SeedHammer, under the title \"SEED C\". This sitting has no steel plates step: this computer has no RAM-only folder for the plates file. Press Enter when the plate is done";

/// §3.5: a plates file left in the runtime folder is overwritten with zeros
/// and unlinked, ST-START-01 first, before any input file is read.
#[test]
fn ms_start_stale_wipe() {
    use std::os::unix::fs::OpenOptionsExt;
    let rt = RuntimeDir::new();
    let stale = rt.0.join("refugium-sitting");
    std::fs::create_dir(&stale).expect("make the stale folder");
    let file = stale.join("plates");
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(&file)
        .expect("create");
    std::io::Write::write_all(&mut f, &[0xa5u8; 300]).expect("write");
    drop(f);
    let kept = rt.0.join("kept-link");
    std::fs::hard_link(&file, &kept).expect("hard link");
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        &common::c_answers(),
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(
        r.err_lines().first().map(String::as_str),
        Some(ST_START_01),
        "{r:?}"
    );
    assert_eq!(
        std::fs::read(&kept).expect("the link"),
        vec![0u8; 300],
        "zeros before the unlink"
    );
    assert!(!stale.exists(), "the folder is gone at the end");
}

/// §3.5 M13: no usable runtime folder: ST-RAM-01, ST-PL-01b in place of
/// ST-PL-01, no `refugium-sitting` folder anywhere.
#[test]
fn ms_ram_none_warns() {
    let dir = RuntimeDir::new();
    let hb = dir.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let o = Opts {
        env: Vec::new(),
        runtime: None,
        wrapped: true,
        memlock_8m: false,
    };
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        &common::c_answers(),
        &o,
    );
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let want = [ST_RAM_01.to_owned(), ST_PL_01B.to_owned()];
    assert_eq!(common::in_order(&lines, &want), Ok(()), "{r:?}");
    assert!(!lines.iter().any(|l| l == common::ST_PL_01_C), "{r:?}");
    for p in [
        "/dev/shm/refugium-sitting",
        "/tmp/refugium-sitting",
        "refugium-sitting",
    ] {
        assert!(!std::path::Path::new(p).exists(), "{p} exists");
    }
    assert!(!dir.0.join("refugium-sitting").exists());
}

/// §3.5: SIGTERM while a plate is shown: the folder is gone, ST-END-03,
/// exit 1, no I2.
#[test]
fn ms_sit_wipe_on_sigterm() {
    let (rt, hb, mut l) = common::live_c();
    common::to_plate_screen(&mut l);
    // S3 K3 step 6: the RAM folder exists and holds no `plates` entry (ST-PL-21 is withdrawn).
    let dir = rt.0.join("refugium-sitting");
    assert!(dir.exists());
    assert!(!dir.join("plates").exists());
    // SAFETY: a signal to the child this test started.
    let r = unsafe { libc::kill(i32::try_from(l.pid()).expect("pid"), libc::SIGTERM) };
    assert_eq!(r, 0);
    let run = l.finish();
    assert_eq!(run.code, 1, "{run:?}");
    assert!(!dir.exists(), "the folder remains");
    assert!(!hb.exists(), "no I2");
    assert_eq!(
        run.err_lines().last().map(String::as_str),
        Some(ST_END_03),
        "{run:?}"
    );
}

/// §15 ST-START-06, E-SIT-6: a `hot ?` plan's start screen names the parent
/// by its brought seed's person and role.
#[test]
fn ms_sit_start_screen_hotq() {
    let rt = RuntimeDir::new();
    let plan = common::fixture("plan-hotq.txt");
    let (hb, cin, cout) = (rt.0.join("hb"), rt.0.join("cin"), rt.0.join("cout"));
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            s(&plan),
            "--hand-back",
            s(&hb),
            "--closing-in",
            s(&cin),
            "--closing-out",
            s(&cout),
        ],
        "",
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 1, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [
            "plan 0000003a on signet: this sitting makes or reads, in this order:",
            "Brought seed (dave, cosigner)",
            "Phone wallet seed (dave), from brought seed (dave, cosigner)",
            ST_UI_01,
            ST_END_03,
        ],
        "{r:?}"
    );
}

/// §3.3 item 4, §3.5 Lock, E-SIT-15: ST-FILE-11 and ST-START-11.
#[test]
fn ms_start_unreadable_inputs() {
    let rt = RuntimeDir::new();
    let o = Opts::wrapped(&rt.0);
    let folder = rt.0.join("folder");
    std::fs::create_dir(&folder).unwrap();
    let hb = rt.0.join("hb");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&folder), "--hand-back", s(&hb)],
        "",
        &o,
    );
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: plan {}: cannot read the file: Is a directory (os error 21)",
            folder.display()
        )],
        "{r:?}"
    );
    let plan_c = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &["verify", "--plan", s(&plan_c), "--hand-back", s(&folder)],
        "",
        &o,
    );
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: hand-back {}: cannot read the file: Is a directory (os error 21)",
            folder.display()
        )],
        "{r:?}"
    );
    // The lock file a folder.
    let rt2 = RuntimeDir::new();
    let lock = rt2.0.join("refugium-sitting.lock");
    std::fs::create_dir(&lock).unwrap();
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan_c), "--hand-back", s(&hb)],
        "",
        &Opts::wrapped(&rt2.0),
    );
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: the session lock {} cannot be taken: Is a directory (os error 21)",
            lock.display()
        )],
        "{r:?}"
    );
}

/// ST-LINK-01 (E-SIT-45, E-SIT-46) for `path`, `what` its fill.
fn st_link_01(path: &std::path::Path, what: &str) -> String {
    format!(
        "warning: {} was {what}, and mr-sitting never makes one there: another program or person made it, as an attacker does to make mr-sitting overwrite or delete other files; mr-sitting deleted it without following or opening it, so no other file was changed",
        path.display()
    )
}

/// E-SIT-45: a link at the RAM folder's path is unlinked, never followed:
/// the folder it names keeps its files; ST-LINK-01 then ST-UI-01 first on
/// stderr, one line read; no ST-START-01; exit 0.
#[test]
fn ms_start_stale_link_removed() {
    let rt = RuntimeDir::new();
    let decoy = RuntimeDir::new();
    let precious = decoy.0.join("precious");
    std::fs::write(&precious, b"keep me").expect("write");
    let stale = rt.0.join("refugium-sitting");
    std::os::unix::fs::symlink(&decoy.0, &stale).expect("symlink");
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        &format!("\n{}", common::c_answers()),
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(
        std::fs::read(&precious).ok().as_deref(),
        Some(&b"keep me"[..]),
        "the linked folder's file is untouched: {r:?}"
    );
    let lines = r.err_lines();
    let want = st_link_01(&stale, &format!("a link to {}", decoy.0.display()));
    assert_eq!(
        lines.get(..2),
        Some(&[want, ST_UI_01.to_owned()][..]),
        "{r:?}"
    );
    assert!(
        !lines.iter().any(|l| l == ST_START_01),
        "no ST-START-01: {r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
    assert!(
        std::fs::symlink_metadata(&stale).is_err(),
        "the link is gone"
    );
}

/// E-SIT-45: the end of input at the link's ST-UI-01 is the stop: ST-END-03,
/// exit 1, no start screen; the link is gone and its target untouched.
#[test]
fn ms_start_stale_link_eof() {
    let rt = RuntimeDir::new();
    let decoy = RuntimeDir::new();
    let precious = decoy.0.join("precious");
    std::fs::write(&precious, b"keep me").expect("write");
    let stale = rt.0.join("refugium-sitting");
    std::os::unix::fs::symlink(&decoy.0, &stale).expect("symlink");
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        "",
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(
        std::fs::read(&precious).ok().as_deref(),
        Some(&b"keep me"[..]),
        "the linked folder's file is untouched: {r:?}"
    );
    let want = [
        st_link_01(&stale, &format!("a link to {}", decoy.0.display())),
        ST_UI_01.to_owned(),
        ST_END_03.to_owned(),
    ];
    assert_eq!(r.err_lines(), want, "{r:?}");
    assert_eq!(r.code, 1, "{r:?}");
    assert!(
        std::fs::symlink_metadata(&stale).is_err(),
        "the link is gone"
    );
}

/// E-SIT-45: a file (not a folder) at the RAM folder's path is unlinked,
/// never opened: a hard link to it keeps its bytes; ST-LINK-01 with
/// `a file`; no ST-START-01.
#[test]
fn ms_start_stale_file_removed() {
    let rt = RuntimeDir::new();
    let decoy = RuntimeDir::new();
    let precious = decoy.0.join("precious");
    std::fs::write(&precious, b"keep me").expect("write");
    let stale = rt.0.join("refugium-sitting");
    std::fs::hard_link(&precious, &stale).expect("hard link");
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        &format!("\n{}", common::c_answers()),
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(
        std::fs::read(&precious).ok().as_deref(),
        Some(&b"keep me"[..]),
        "the other name's bytes are untouched: {r:?}"
    );
    let lines = r.err_lines();
    assert_eq!(
        lines.get(..2),
        Some(&[st_link_01(&stale, "a file"), ST_UI_01.to_owned()][..]),
        "{r:?}"
    );
    assert!(
        !lines.iter().any(|l| l == ST_START_01),
        "no ST-START-01: {r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-45: a link at the lock file's path is unlinked before the lock is
/// taken: a dangling link's target is never created; ST-LINK-01, ST-UI-01.
#[test]
fn ms_start_lock_link_removed() {
    let rt = RuntimeDir::new();
    let decoy = RuntimeDir::new();
    let target = decoy.0.join("made-through-the-link");
    let lock = rt.0.join("refugium-sitting.lock");
    std::os::unix::fs::symlink(&target, &lock).expect("symlink");
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &["sit", "--plan", s(&plan), "--hand-back", s(&hb)],
        &format!("\n{}", common::c_answers()),
        &Opts::wrapped(&rt.0),
    );
    assert!(
        std::fs::symlink_metadata(&target).is_err(),
        "nothing is made through the link: {r:?}"
    );
    let want = st_link_01(&lock, &format!("a link to {}", target.display()));
    assert_eq!(
        r.err_lines().get(..2),
        Some(&[want, ST_UI_01.to_owned()][..]),
        "{r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}
