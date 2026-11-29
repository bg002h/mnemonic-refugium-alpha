//! S24: the TUI (spec §3.7, §9.2, §15 ST-D-02..06, ST-PL-17, E-SIT-36,
//! E-SIT-39..41). Each row types keys to a pty and reads what a terminal
//! would show (`common::Term`), except `ms_tui_restores_terminal`, which
//! reads the bytes.

use crate::common::{self, Opts, Pty, RuntimeDir};
use sha2::{Digest, Sha256};

const ST_UI_03: &str = "Ctrl-C stops the session and wipes its plates file";
const ST_END_03: &str = "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";
const NAME_C: &str = "Seed C (bob, cosigner)";
const ST_M_01_HEAD: &str = "how are this seed's random bits drawn?";
const ST_D_01_HEAD: &str = "dice, hand-checkable: roll one die at a time";
const ST_D_03: &str = "only the digits 1 to 6 count: that key was not counted";
const ST_D_04: &str =
    "stop: 252 bits reached. Press Enter to go on, or Backspace to take back the last roll";
const ST_D_05: &str = "no more rolls count: 252 bits are reached";
const ENTER: &str = "\r";
const BACKSPACE: &str = "\x7f";
const CTRL_C: &str = "\x03";

/// `sit plan-c.txt` on a pty (the wrapper, stdin, stdout and stderr one
/// terminal); the runtime folder goes with the run.
pub(crate) fn start_c() -> (RuntimeDir, Pty) {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let p = Pty::start(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &Opts::wrapped(&rt.0),
    );
    (rt, p)
}

/// Spec §T3.3: a text is looked for in the body region's rows joined with spaces.
pub(crate) fn has(rows: &[String], needle: &str) -> bool {
    rows.join(" ").contains(needle)
}

/// Answers the start screen; the method screen is up.
pub(crate) fn to_method(p: &mut Pty) {
    p.wait_body("the start screen's ST-UI-01", |r| {
        has(r, "press Enter to go on")
    });
    p.send(ENTER);
    p.wait_body("the method screen", |r| has(r, ST_M_01_HEAD));
}

/// The `Plates password` row on the TUI (§T9.2), after the wallet check (S3 K3): the plates
/// answers, with the Enter on ST-PW-09's ST-UI-01. Starts at ST-PW-01, ends on the next screen.
pub(crate) fn plates_row(p: &mut Pty) {
    p.wait_body("ST-PW-01", |r| {
        has(r, "plates password. The SeedHammer cuts")
    });
    p.send(ENTER);
    p.wait_body("ST-PW-03", |r| has(r, "how are the 6 words drawn?"));
    p.send("3\r");
    p.wait_body("the plates coin flips", |r| {
        has(r, "type your 66 coin flips")
    });
    p.send(&format!("{}\r\r", common::PW_FLIPS));
    p.wait_body("the plates words", |r| has(r, "plates password, 6 words:"));
    p.send(ENTER);
    p.wait_body("the check", |r| has(r, "type word 1 and word 5"));
    p.send(&format!("{}\r", common::PW_CHECK));
    p.wait_body("ST-PW-09", |r| has(r, "plates password set"));
    p.send(ENTER);
}

/// The `Steel plates` row, declined (S3 K7.2): `none` at ST-SH-02, `y` at ST-SH-03, Enter at
/// ST-SH-19's wait. Starts at ST-SH-02, ends on the next screen.
pub(crate) fn steel_decline(p: &mut Pty) {
    p.wait_body("ST-SH-02", |r| {
        has(r, "payload 1 of 1: connect the SeedHammer")
    });
    p.send("none\r");
    p.wait_body("ST-SH-03", |r| {
        has(r, "cut no more steel plates in this sitting?")
    });
    p.send("y\r");
    p.wait_body("ST-SH-19", |r| has(r, "steel plates: no steel copy:"));
    p.send(ENTER);
}

/// Types method 1 and waits for the live dice screen.
fn to_dice(p: &mut Pty) {
    to_method(p);
    p.send(ENTER);
    p.wait_body("the live dice screen", |r| has(r, ST_D_01_HEAD));
}

/// The ST-D-02 line a screen shows, if any: the last row holding `bits: `.
fn d02(rows: &[String]) -> Option<String> {
    rows.iter()
        .rev()
        .find(|r| r.contains("bits: "))
        .map(|r| r.trim().to_owned())
}

fn last_rolls(rolls: &str, n: usize) -> String {
    let all: Vec<String> = rolls.chars().map(|c| c.to_string()).collect();
    all[all.len().saturating_sub(n)..].join(" ")
}

#[test]
fn ms_tui_restores_terminal() {
    let (_rt, mut p) = start_c();
    let before = p.initial_termios();
    p.wait_body("the screen", |r| has(r, "press Enter to go on"));
    p.send(ENTER);
    p.wait_body("the screen", |r| has(r, ST_M_01_HEAD));
    p.send("3\r");
    p.wait_body("the screen", |r| has(r, "type your 252 coin flips"));
    p.send(&format!("{}\r\r", common::c_coins()));
    p.wait_body("the screen", |r| has(r, "passphrase. Only bob types it"));
    p.send(ENTER);
    p.wait_body("the screen", |r| has(r, "the same passphrase again"));
    p.send(ENTER);
    // ST-PP-07 and its ST-UI-01 (E-SIT-52).
    p.wait_body("the screen", |r| has(r, "no passphrase: seed C has none"));
    p.send(ENTER);
    p.wait_body("the screen", |r| has(r, common::ST_PL_01_C));
    p.send(CTRL_C);
    p.send("y");
    let code = p.finish();
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    let at = |needle: &str| {
        out.find(needle)
            .unwrap_or_else(|| panic!("no {needle:?} in {out:?}"))
    };
    let alt_on = at("\x1b[?1049h");
    let mouse_on = at("\x1b[?1000h");
    let clear3 = out
        .rfind("\x1b[3J")
        .unwrap_or_else(|| panic!("no ESC[3J in {out:?}"));
    let alt_off = out
        .rfind("\x1b[?1049l")
        .unwrap_or_else(|| panic!("no ESC[?1049l in {out:?}"));
    assert!(alt_on < clear3 && mouse_on < clear3, "{out:?}");
    assert!(clear3 < alt_off, "{out:?}");
    let end = out
        .rfind(ST_END_03)
        .unwrap_or_else(|| panic!("no ST-END-03 in {out:?}"));
    assert!(
        alt_off < end,
        "ST-END-03 inside the alternate screen: {out:?}"
    );
    assert!(
        common::same_termios(&before, &p.termios()),
        "termios not restored"
    );
    assert_eq!(code, 1, "{out:?}");
}

#[test]
fn ms_tui_screen_layout() {
    // Line mode has no ST-UI-03.
    let s = common::sit_plan("plan-c.txt", &common::c_answers());
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    assert!(!s.run.err_text().contains(ST_UI_03), "{:?}", s.run);

    let (_rt, mut p) = start_c();
    // No screen ends with ST-UI-03 (withdrawn, spec §T15.2).
    let no_ui03 = |r: &[String]| !has(r, ST_UI_03);
    // The start screen has no name.
    p.wait_body("the start screen", |r| has(r, "press Enter to go on"));
    p.settle();
    let rows = p.term().body();
    assert!(no_ui03(&rows), "start screen:\n{}", rows.join("\n"));
    p.send(ENTER);
    // The method screen: line 1 its ST-NAME.
    p.wait_body("the method screen", |r| has(r, ST_M_01_HEAD));
    p.settle();
    let rows = p.term().body();
    assert_eq!(rows[0], NAME_C, "method screen:\n{}", rows.join("\n"));
    assert!(no_ui03(&rows), "method screen:\n{}", rows.join("\n"));
    p.send("3\r");
    p.wait_body("the coin flips prompt", |r| {
        has(r, "type your 252 coin flips")
    });
    p.send(&format!("{}\r\r", common::c_coins()));
    // The passphrase screen: a typed passphrase shows no character.
    p.wait_body("the passphrase screen", |r| {
        has(r, "passphrase. Only bob types it") && !has(r, "type your 252 coin flips")
    });
    p.send("zq9");
    p.settle();
    let rows = p.term().body();
    assert_eq!(rows[0], NAME_C, "passphrase screen:\n{}", rows.join("\n"));
    assert!(no_ui03(&rows), "passphrase screen:\n{}", rows.join("\n"));
    assert!(
        !has(&rows, "zq9") && !has(&rows, "*"),
        "a typed passphrase shows something:\n{}",
        rows.join("\n")
    );
    p.send(ENTER);
    p.wait_body("the second passphrase prompt", |r| {
        has(r, "the same passphrase again")
    });
    p.send("zq9\r");
    p.settle();
    let rows = p.term().body();
    assert!(
        !has(&rows, "zq9") && !has(&rows, "*"),
        "a typed passphrase shows something:\n{}",
        rows.join("\n")
    );
}

#[test]
fn ms_tui_dice_keys() {
    let rolls = common::dice_hand();
    let (_rt, mut p) = start_c();
    to_dice(&mut p);
    let zero = "bits: 0 of 252; last rolls:";
    p.wait_body("ST-D-02 with no roll", |r| d02(r).as_deref() == Some(zero));
    // `7` is not counted: ST-D-03, the count unchanged.
    p.send("7");
    p.wait_body("ST-D-03", |r| has(r, ST_D_03));
    assert_eq!(d02(&p.term().body()).as_deref(), Some(zero));
    // `1` counts (two bits); Backspace takes it back.
    p.send("1");
    p.wait_body("one roll counted", |r| {
        d02(r).as_deref() == Some("bits: 2 of 252; last rolls: 1") && !has(r, ST_D_03)
    });
    p.send(BACKSPACE);
    p.wait_body("the roll taken back", |r| d02(r).as_deref() == Some(zero));
    // Every roll to 252 bits: ST-D-02 shows the last ten rolls, then ST-D-04.
    p.send(&rolls);
    let full = format!("bits: 252 of 252; last rolls: {}", last_rolls(&rolls, 10));
    p.wait_body("ST-D-04 at 252 bits", |r| {
        has(r, ST_D_04) && d02(r).as_deref() == Some(full.as_str())
    });
    // A digit after it: ST-D-05, not counted.
    p.send("3");
    p.wait_body("ST-D-05", |r| has(r, ST_D_05));
    p.settle();
    let rows = p.term().body();
    assert_eq!(
        d02(&rows).as_deref(),
        Some(full.as_str()),
        "{}",
        rows.join("\n")
    );
    // Backspace after the stop takes the last roll back.
    p.send(BACKSPACE);
    let back = format!(
        "bits: 250 of 252; last rolls: {}",
        last_rolls(&rolls[..125], 10)
    );
    p.wait_body("a roll taken back after the stop", |r| {
        d02(r).as_deref() == Some(back.as_str())
    });
    drop(p);

    // A second run: Enter before 252 bits shows ST-D-06.
    let (_rt, mut p) = start_c();
    to_dice(&mut p);
    p.send("1");
    p.wait_body("one roll counted", |r| {
        d02(r).as_deref() == Some("bits: 2 of 252; last rolls: 1")
    });
    p.send(ENTER);
    p.wait_body("ST-D-06", |r| has(r, "2 of 252 bits so far: keep rolling"));
    p.settle();
    let rows = p.term().body();
    assert_eq!(
        d02(&rows).as_deref(),
        Some("bits: 2 of 252; last rolls: 1"),
        "{}",
        rows.join("\n")
    );
}

/// ST-PL-17's lines for letter C and `rolls` (E-SIT-41): bits are the
/// letter's `0010`, then each roll's bits.
fn pl17(rolls: &str) -> Vec<String> {
    let mut bits = String::from("0010");
    for c in rolls.chars() {
        bits.push_str(match c {
            '1' => "00",
            '2' => "01",
            '3' => "10",
            '4' => "11",
            '5' => "0",
            '6' => "1",
            other => panic!("not a roll: {other}"),
        });
    }
    assert_eq!(bits.len(), 256);
    let bytes: Vec<u8> = (0..32)
        .map(|i| u8::from_str_radix(&bits[8 * i..8 * i + 8], 2).expect("bits"))
        .collect();
    let sum = Sha256::digest(&bytes)[0];
    bits.push_str(&format!("{sum:08b}"));
    let mut out = Vec::new();
    for w in 1..=24usize {
        let start = 11 * (w - 1);
        let word = &bits[start..start + 11];
        // Roll-bit positions of the word's drawn bits (the letter takes the
        // first four bits of the entropy; the checksum follows it).
        let rs = start.saturating_sub(4);
        let re = (start + 11 - 4).min(252);
        let first = rs / 2 + 1;
        let last = (re - 1) / 2 + 1;
        let span = if rs % 2 == 1 {
            format!("rolls {first} (2nd bit)-{last}")
        } else {
            format!("rolls {first}-{last}")
        };
        let src = match w {
            1 => format!("letter C and {span}"),
            24 => format!("{span} and the checksum"),
            _ => span,
        };
        out.push(format!("word {w}: {word} from {src}"));
    }
    out
}

#[test]
fn ms_tui_dice_hand_bits_toggle() {
    let rolls = common::dice_hand();
    let want = pl17(&rolls);
    let shown = |r: &[String]| want.iter().all(|w| r.iter().any(|row| row.trim() == w));
    let none = |r: &[String]| !r.iter().any(|row| row.trim_start().starts_with("word 1:"));

    // Line mode never prints them.
    let s = common::c_run("1", &[&rolls, ""]);
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    assert!(!s.run.err_text().contains("word 1: "), "{:?}", s.run);

    let (_rt, mut p) = start_c();
    to_dice(&mut p);
    p.send(&rolls);
    p.wait_body("ST-D-04", |r| has(r, ST_D_04));
    p.send(ENTER);
    p.wait_body("the passphrase screen", |r| {
        has(r, "passphrase. Only bob types it")
    });
    p.send(ENTER);
    p.wait_body("the second passphrase prompt", |r| {
        has(r, "the same passphrase again")
    });
    p.send(ENTER);
    // ST-PP-07 and its ST-UI-01 (E-SIT-52).
    p.wait_body("ST-PP-07's wait", |r| {
        has(r, "no passphrase: seed C has none")
    });
    p.send(ENTER);
    // The words screen: its lines shown when it opens, after the ms1 line
    // and before ST-PL-01.
    p.wait_body("the words screen with ST-PL-17", |r| {
        has(r, common::ST_PL_01_C) && shown(r)
    });
    p.settle();
    let rows = p.term().body();
    assert_eq!(rows[0], NAME_C, "{}", rows.join("\n"));
    assert!(!has(&rows, ST_UI_03), "{}", rows.join("\n"));
    let ms1 = rows
        .iter()
        .position(|r| r.starts_with("ms1"))
        .expect("ms1 line");
    let plate = rows
        .iter()
        .position(|r| common::ST_PL_01_C.starts_with(r.trim_end()) && r.starts_with("make plate"))
        .expect("ST-PL-01");
    let w1 = rows
        .iter()
        .position(|r| r.trim() == want[0])
        .expect("word 1 line");
    let w24 = rows
        .iter()
        .position(|r| r.trim() == want[23])
        .expect("word 24 line");
    assert!(ms1 < w1 && w1 < w24 && w24 < plate, "{}", rows.join("\n"));
    // `b` hides them, `b` shows them again; ST-PL-01 stays.
    p.send("b");
    p.wait_body("ST-PL-17 hidden", |r| none(r) && has(r, common::ST_PL_01_C));
    p.send("b");
    p.wait_body("ST-PL-17 shown again", |r| {
        shown(r) && has(r, common::ST_PL_01_C)
    });
}

/// What a run wrote after it left the alternate screen for the last time
/// (`Term` does not model the alternate screen: what a real terminal shows
/// once `ESC[?1049l` restores the main screen is this tail).
pub(crate) fn after_restore(p: &Pty) -> String {
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    let at = out
        .rfind("\x1b[?1049l")
        .unwrap_or_else(|| panic!("no ESC[?1049l in {out:?}"));
    out[at + "\x1b[?1049l".len()..].to_owned()
}

/// `verify` on a pty: `plan` and `hb`, no selector.
fn start_verify(rt: &std::path::Path, plan: &std::path::Path, hb: &std::path::Path) -> Pty {
    Pty::start(
        &common::sitting_bin(),
        &[
            "verify",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &Opts::wrapped(rt),
    )
}

const ST_V_01_HEAD: &str = "type the plate as recorded";
const ST_V_09: &str = "mr-sitting: stopped: the plate was not checked";

#[test]
fn ms_tui_verify_after_restore() {
    let s = common::sit_plan("plan-c.txt", &common::c_answers());
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let plan = common::fixture("plan-c.txt");

    // A match: ST-V-02 and ST-V-03 on the terminal after the restore.
    let mut p = start_verify(&s.rt.0, &plan, &s.hb);
    p.wait_screen("ST-V-01", |r| has(r, ST_V_01_HEAD));
    p.send(&format!("{}\r\r", common::c_words()));
    p.wait_screen("ST-PL-15", |r| has(r, "its passphrase, as bob types it"));
    p.send(ENTER);
    let code = p.finish();
    let all = String::from_utf8_lossy(p.bytes()).into_owned();
    let tail = after_restore(&p);
    assert!(
        tail.contains(
            "plate SEED C is key C (bob, cosigner): matches; its title must read \"SEED C\""
        ) && tail.contains("verify code "),
        "ST-V-02/ST-V-03 not after the restore: {all:?}"
    );
    assert!(!all.contains(ST_UI_03), "ST-UI-03 in verify: {all:?}");
    assert!(
        common::same_termios(&p.initial_termios(), &p.termios()),
        "termios not restored"
    );
    assert_eq!(code, 0, "{all:?}");

    // A mismatch (passphrase `x`): ST-V-04 after the restore, exit 1.
    let mut p = start_verify(&s.rt.0, &plan, &s.hb);
    p.wait_screen("ST-V-01", |r| has(r, ST_V_01_HEAD));
    p.send(&format!("{}\r\r", common::c_words()));
    p.wait_screen("ST-PL-15", |r| has(r, "its passphrase, as bob types it"));
    p.send("x\r");
    let code = p.finish();
    let all = String::from_utf8_lossy(p.bytes()).into_owned();
    assert!(
        after_restore(&p)
            .contains("this plate has letter C; key C (bob, cosigner) does not match it"),
        "ST-V-04 not after the restore: {all:?}"
    );
    assert_eq!(code, 1, "{all:?}");

    // Ctrl-C at ST-V-01: ST-V-09 after the restore, exit 1.
    let mut p = start_verify(&s.rt.0, &plan, &s.hb);
    p.wait_screen("ST-V-01", |r| has(r, ST_V_01_HEAD));
    p.send(CTRL_C);
    let code = p.finish();
    let all = String::from_utf8_lossy(p.bytes()).into_owned();
    assert!(
        after_restore(&p).contains(ST_V_09),
        "ST-V-09 not after the restore: {all:?}"
    );
    assert_eq!(code, 1, "{all:?}");
}

#[test]
fn ms_tui_session_end() {
    let (_rt, mut p) = start_c();
    to_method(&mut p);
    p.send("3\r");
    p.wait_body("the coin flips prompt", |r| {
        has(r, "type your 252 coin flips")
    });
    p.send(&format!("{}\r\r", common::c_coins()));
    p.wait_body("the passphrase screen", |r| {
        has(r, "passphrase. Only bob types it") && !has(r, "type your 252 coin flips")
    });
    p.send(ENTER);
    p.wait_body("the second passphrase prompt", |r| {
        has(r, "the same passphrase again")
    });
    p.send(ENTER);
    // ST-PP-07 and its ST-UI-01 (E-SIT-52).
    p.wait_body("ST-PP-07's wait", |r| {
        has(r, "no passphrase: seed C has none")
    });
    p.send(ENTER);
    p.wait_body("the words screen", |r| has(r, common::ST_PL_01_C));
    p.send(ENTER);
    p.wait_body("engraved correctly?", |r| {
        has(r, "y or n") || has(r, "(y/n)") || has(r, "correctly")
    });
    p.send("y\r");
    p.wait_body("ST-PL-03", |r| {
        has(r, "check seed C's plate \"SEED C\": type it from the steel")
    });
    p.send(&format!("{}\r\r", common::c_words()));
    p.wait_body("ST-PL-15", |r| has(r, "its passphrase, as bob types it"));
    p.send(ENTER);
    // ST-PL-04, then ST-UI-01: the screen waits for Enter.
    p.wait_body("ST-PL-04 and ST-UI-01", |r| {
        has(r, "seed C's plate \"SEED C\" is checked: it matches") && has(r, "press Enter to go on")
    });
    p.settle();
    let rows = p.term().body();
    assert!(
        has(&rows, "seed C's plate \"SEED C\" is checked: it matches")
            && !has(&rows, "hand-back written: "),
        "ST-PL-04 not held:\n{}",
        rows.join("\n")
    );
    p.send(ENTER);
    // W1T §T9.3: `Hand-back` is its own screen (ST-W-01), written at its Enter; the
    // continuing `Wallet check` takes `s` (Skip, §T10.3); `End` shows ST-CL-02 above ST-END-01.
    p.wait_body("the Hand-back screen", |r| {
        has(r, "Press Enter to write the hand-back for mr-gui.")
    });
    p.settle();
    let rows = p.term().body();
    assert!(
        !has(&rows, "Hand-back written:") && !has(&rows, "hand-back written: "),
        "a hand-back before Enter:\n{}",
        rows.join("\n")
    );
    p.send(ENTER);
    p.wait_body("the Wallet check screen", |r| {
        has(r, "Hand-back written:") && has(r, "s = Skip")
    });
    p.send("s");
    plates_row(&mut p);
    steel_decline(&mut p);
    p.wait_body("the end screen", |r| {
        has(r, "wallet check skipped: make no deposit until it is done.")
            && has(r, "Wallet check: skipped: make no deposit until it is done")
    });
    p.settle();
    let rows = p.term().body();
    let t = rows.join(" ");
    assert!(
        t.find("wallet check skipped").expect("ST-CL-02")
            < t.find("Wallet check: skipped: make no deposit until it is done")
                .expect("ST-END-01"),
        "end screen:\n{}",
        rows.join("\n")
    );
    assert!(
        !has(&rows, "is checked: it matches"),
        "end screen:\n{}",
        rows.join("\n")
    );
    p.send(ENTER);
    let code = p.finish();
    let all = String::from_utf8_lossy(p.bytes()).into_owned();
    assert!(
        after_restore(&p).contains("session over: the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted. Next, in order: (1) "),
        "ST-END-02 not after the restore: {all:?}"
    );
    assert!(
        common::same_termios(&p.initial_termios(), &p.termios()),
        "termios not restored"
    );
    assert_eq!(code, 0, "{all:?}");
}

#[test]
fn ms_tui_signal_restores() {
    let (_rt, mut p) = start_c();
    to_method(&mut p);
    // SAFETY: a signal to the child this test started.
    let r = unsafe { libc::kill(i32::try_from(p.pid()).expect("pid"), libc::SIGTERM) };
    assert_eq!(r, 0);
    let code = p.finish();
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    let alt_on = out
        .find("\x1b[?1049h")
        .unwrap_or_else(|| panic!("no ESC[?1049h in {out:?}"));
    let leave = out
        .rfind("\x1b[2J\x1b[3J\x1b[?1000l\x1b[?1006l\x1b[?1049l")
        .unwrap_or_else(|| panic!("no leaving sequence in {out:?}"));
    assert!(alt_on < leave, "{out:?}");
    assert!(
        after_restore(&p).contains(ST_END_03),
        "ST-END-03 not after the restore: {out:?}"
    );
    assert!(
        common::same_termios(&p.initial_termios(), &p.termios()),
        "termios not restored"
    );
    assert_eq!(code, 1, "{out:?}");
}

/// ST-PL-17's lines for root 1 of plan-root.txt (letters B, D) drawn from
/// `rolls` (each giving 2 bits): `0000`, the mask's 15 bits, the first 237
/// roll bits, the checksum (E-SIT-41's root forms).
fn pl17_root(rolls: &str) -> Vec<String> {
    let mask = mr_codec::app::root::mask_of_letters(&["B", "D"].map(str::to_owned));
    let mut bits = format!("0000{mask:015b}");
    for c in rolls.chars() {
        bits.push_str(match c {
            '1' => "00",
            '2' => "01",
            '3' => "10",
            '4' => "11",
            other => panic!("not a 2-bit roll: {other}"),
        });
    }
    bits.truncate(256);
    assert_eq!(bits.len(), 256);
    let bytes: Vec<u8> = (0..32)
        .map(|i| u8::from_str_radix(&bits[8 * i..8 * i + 8], 2).expect("bits"))
        .collect();
    let sum = Sha256::digest(&bytes)[0];
    bits.push_str(&format!("{sum:08b}"));
    let mut out = Vec::new();
    for w in 1..=24usize {
        let start = 11 * (w - 1);
        let word = &bits[start..start + 11];
        let src = if w == 1 {
            "letter A and the mask".to_owned()
        } else {
            let rs = start.max(19) - 19;
            let re = (start + 11).min(256) - 19;
            let (first, last) = (rs / 2 + 1, (re - 1) / 2 + 1);
            let span = if rs % 2 == 1 {
                format!("rolls {first} (2nd bit)-{last}")
            } else {
                format!("rolls {first}-{last}")
            };
            match w {
                2 => format!("the mask and {span}"),
                24 => format!("{span} and the checksum"),
                _ => span,
            }
        };
        out.push(format!("word {w}: {word} from {src}"));
    }
    out
}

#[test]
fn ms_tui_root_dice_hand_bits() {
    let rolls: String = common::dice_hand().chars().take(119).collect();
    let want = pl17_root(&rolls);
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-root.txt");
    let mut p = Pty::start(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &Opts::wrapped(&rt.0),
    );
    to_method(&mut p);
    p.send(ENTER);
    p.wait_body("the root's live dice screen", |r| has(r, "bits: 0 of 237"));
    p.send(&rolls);
    p.wait_body("ST-D-04 at 237", |r| has(r, "stop: 237 bits reached"));
    p.send(ENTER);
    // Every passphrase empty: the root's two, its K11/K12 hold, key B's two.
    let first = |r: &[String], name: &str| r.first().is_some_and(|l| l.starts_with(name));
    p.wait_body("root 1's passphrase", |r| {
        first(r, "Root 1 (alice, creator)") && has(r, "passphrase. Only alice types it")
    });
    p.send(ENTER);
    p.wait_body("root 1's second passphrase", |r| {
        has(r, "the same passphrase again")
    });
    p.send(ENTER);
    p.wait_body("root 1's K12 hold", |r| has(r, "press Enter to go on"));
    p.send(ENTER);
    p.wait_body("key B's passphrase", |r| {
        first(r, "Seed B (alice, creator)") && has(r, "passphrase. Only alice types it")
    });
    p.send(ENTER);
    p.wait_body("key B's second passphrase", |r| {
        first(r, "Seed B (alice, creator)") && has(r, "the same passphrase again")
    });
    p.send(ENTER);
    // ST-PP-07's wait, then seed D's ST-GR-01 screen (E-SIT-52, E-SIT-53).
    p.wait_body("ST-PP-07 for seed B", |r| {
        has(r, "no passphrase: seed B has none")
    });
    p.send(ENTER);
    p.wait_body("ST-GR-01 for seed D", |r| {
        has(r, "seed D is grown from root 1")
    });
    p.send(ENTER);
    p.wait_body("the root's words screen with ST-PL-17", |r| {
        first(r, "Root 1 (alice, creator)") && has(r, "make plate ")
    });
    p.settle();
    let rows = p.term().body();
    for w in &want {
        assert!(
            rows.iter().any(|row| row.trim() == w),
            "no {w:?} on the root's words screen:\n{}",
            rows.join("\n")
        );
    }
}

/// Drives `plan-c.txt`'s TUI to its plate check (ST-PL-03), the words
/// typed, ST-PL-15 up.
fn to_plate_pass(p: &mut Pty) {
    to_method(p);
    p.send("3\r");
    p.wait_body("the coin flips prompt", |r| {
        has(r, "type your 252 coin flips")
    });
    p.send(&format!("{}\r\r", common::c_coins()));
    p.wait_body("the passphrase screen", |r| {
        has(r, "passphrase. Only bob types it") && !has(r, "type your 252 coin flips")
    });
    p.send(ENTER);
    p.wait_body("the second passphrase prompt", |r| {
        has(r, "the same passphrase again")
    });
    p.send(ENTER);
    p.wait_body("ST-PP-07's wait", |r| {
        has(r, "no passphrase: seed C has none")
    });
    p.send(ENTER);
    p.wait_body("the words screen", |r| {
        has(r, "Press Enter when the plate is done")
    });
    p.send(ENTER);
    p.wait_body("engraved correctly?", |r| has(r, "correctly"));
    p.send("y\r");
    p.wait_body("ST-PL-03", |r| {
        has(r, "ms1 string") && has(r, "not from memory")
    });
}

/// E-SIT-54 / walk 15a: ST-PL-15 says "not shown", and the TUI shows
/// nothing as the passphrase is typed.
#[test]
fn ms_walk_tui_plate_pass_hidden() {
    let (_rt, mut p) = start_c();
    to_plate_pass(&mut p);
    p.send(&format!("{}\r\r", common::c_words()));
    p.wait_body("ST-PL-15", |r| has(r, "its passphrase, as bob types it"));
    p.send("zq9hidden");
    p.settle();
    let rows = p.term().body();
    p.send(CTRL_C);
    p.send("y");
    let _ = p.finish();
    assert!(
        !has(&rows, "zq9hidden"),
        "the plate check's passphrase is shown:\n{}",
        rows.join("\n")
    );
}

/// Walk 14a (not reproduced at 69fca21dc): a refused plate's reason stays
/// on the screen with ST-PL-09 (E-SIT-55's ST-PL-20).
#[test]
fn ms_walk_tui_plate_refusal_visible() {
    let (_rt, mut p) = start_c();
    to_plate_pass(&mut p);
    let words = common::c_words();
    let short: Vec<&str> = words.split(' ').take(23).collect();
    p.send(&format!("{}\r\r", short.join(" ")));
    p.wait_body("ST-PL-09", |r| has(r, "or skip this check (s)?"));
    p.settle();
    let rows = p.term().body();
    p.send(CTRL_C);
    p.send("y");
    let _ = p.finish();
    assert!(
        has(
            &rows,
            "seed C's plate \"SEED C\" was not read: it has 23 words; this plate has 24"
        ),
        "the refusal's reason is not on the screen:\n{}",
        rows.join("\n")
    );
}

/// RV-1 (review): the valve's ST-HARD-01 shows once on a TUI screen. W1T S13
/// (STOP-B3, build readings 3): the body region (§T3.3) is read at every
/// screen the row waits on, so the row holds wherever the valve fires: no
/// screen shows the text on two rows, some screen shows it, and the screens
/// that show it are one run (shown once, never shown again). SIGTERM ends it.
#[test]
fn ms_w1b_valve_tui_once() {
    const HARD: &str = "warning: could not lock its memory in RAM (";
    fn at(
        p: &mut Pty,
        seen: &mut Vec<(String, usize)>,
        what: &str,
        ok: impl Fn(&[String]) -> bool,
    ) {
        p.wait_body(what, ok);
        p.settle();
        let n = p.term().body().iter().filter(|r| r.contains(HARD)).count();
        seen.push((what.to_owned(), n));
    }
    // SAFETY: nextest runs this test alone in its process.
    unsafe { std::env::set_var("W1B_MEMLOCK", "3000000") };
    let (_rt, mut p) = start_c();
    let mut seen = Vec::new();
    at(&mut p, &mut seen, "the start screen's ST-UI-01", |r| {
        has(r, "press Enter to go on")
    });
    p.send(ENTER);
    at(&mut p, &mut seen, "the method screen", |r| {
        has(r, ST_M_01_HEAD)
    });
    p.send("3\r");
    at(&mut p, &mut seen, "the coin flips prompt", |r| {
        has(r, "type your 252 coin flips")
    });
    p.send(&format!("{}\r\r", common::c_coins()));
    at(&mut p, &mut seen, "the passphrase screen", |r| {
        has(r, "passphrase. Only bob types it") && !has(r, "type your 252 coin flips")
    });
    p.send(ENTER);
    at(&mut p, &mut seen, "the second passphrase prompt", |r| {
        has(r, "the same passphrase again")
    });
    p.send(ENTER);
    at(&mut p, &mut seen, "ST-PP-07's wait", |r| {
        has(r, "no passphrase: seed C has none")
    });
    p.send(ENTER);
    at(&mut p, &mut seen, "the words screen", |r| {
        has(r, common::ST_PL_01_C)
    });
    p.send(ENTER);
    at(&mut p, &mut seen, "engraved correctly?", |r| {
        has(r, "correctly")
    });
    p.send("y\r");
    at(&mut p, &mut seen, "ST-PL-03", |r| {
        has(r, "check seed C's plate \"SEED C\": type it from the steel")
    });
    p.send(&format!("{}\r\r", common::c_words()));
    at(&mut p, &mut seen, "ST-PL-15", |r| {
        has(r, "its passphrase, as bob types it")
    });
    p.send(ENTER);
    at(&mut p, &mut seen, "ST-PL-04", |r| {
        has(r, "is checked: it matches") && has(r, "press Enter to go on")
    });
    // SAFETY: a signal to the child this test started.
    let r = unsafe { libc::kill(i32::try_from(p.pid()).expect("pid"), libc::SIGTERM) };
    assert_eq!(r, 0);
    let _ = p.finish();
    let shown: Vec<usize> = (0..seen.len()).filter(|&i| seen[i].1 > 0).collect();
    assert!(
        seen.iter().all(|(_, n)| *n <= 1)
            && !shown.is_empty()
            && shown.last().expect("one") - shown[0] + 1 == shown.len(),
        "body rows holding ST-HARD-01, per screen: {seen:?}"
    );
}
