//! W1T §T8: quitting on the TUI (pty rows). Each row reads what a terminal
//! would show (`common::Term`) or the bytes written.

use crate::common;
use crate::tui::{after_restore, has, plates_row, start_c, to_method};

const ST_Q_01: &str = "quit the sitting? Nothing is kept: mr-sitting wipes every seed it made or read from its memory and deletes the plates file; the seeds it made are never used (a brought seed stays as it was). Destroy any plate or paper copy made in this sitting";
/// ST-END-03, §T15.1's text (it replaces the base text).
pub const ST_END_03: &str = "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";
const ENTER: &str = "\r";
const CTRL_C: &str = "\x03";
const CTRL_Q: &str = "\x11";

/// `plan-c.txt`'s TUI up to seed C's plate screen (ST-PL-01).
fn to_plate_screen(p: &mut common::Pty) {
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
    p.wait_body("ST-PP-07", |r| has(r, "no passphrase: seed C has none"));
    p.send(ENTER);
    p.wait_body("the plate screen", |r| has(r, common::ST_PL_01_C));
}

/// §T8: Ctrl-C and Ctrl-Q ask ST-Q-01; `n` closes it; `y` stops as base §3.5.
#[test]
fn ms_w1t_quit_before_handback() {
    let (rt, mut p) = start_c();
    to_plate_screen(&mut p);
    p.send(CTRL_C);
    p.wait_body("ST-Q-01 after Ctrl-C", |r| has(r, ST_Q_01));
    p.send("n");
    p.wait_body("the plate screen as before", |r| {
        has(r, common::ST_PL_01_C) && !has(r, ST_Q_01)
    });
    p.send(CTRL_Q);
    p.wait_body("ST-Q-01 after Ctrl-Q", |r| has(r, ST_Q_01));
    p.send("y");
    let code = p.finish();
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    let alt_off = out
        .rfind("\x1b[?1049l")
        .unwrap_or_else(|| panic!("no ESC[?1049l in {out:?}"));
    assert!(
        after_restore(&p).contains(ST_END_03),
        "no ST-END-03 after the restore: {out:?}"
    );
    assert!(
        alt_off < out.rfind(ST_END_03).expect("ST-END-03"),
        "{out:?}"
    );
    assert_eq!(code, 1, "{out:?}");
    assert!(
        !rt.0.join("refugium-sitting").exists(),
        "the runtime folder is left"
    );
    assert!(!rt.0.join("hb").exists(), "a hand-back was written");
}

/// §T8: SIGTERM stops at once, with no question (base `ms_sit_wipe_on_sigterm`'s rule).
#[test]
fn ms_w1t_sigterm_stops_at_once() {
    let (rt, mut p) = start_c();
    to_plate_screen(&mut p);
    // SAFETY: a signal to the child this test started.
    let r = unsafe { libc::kill(i32::try_from(p.pid()).expect("pid"), libc::SIGTERM) };
    assert_eq!(r, 0);
    let code = p.finish();
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    assert!(!out.contains(ST_Q_01), "a quit question: {out:?}");
    assert!(
        after_restore(&p).contains(ST_END_03),
        "no ST-END-03 after the restore: {out:?}"
    );
    assert_eq!(code, 1, "{out:?}");
    assert!(
        !rt.0.join("refugium-sitting").exists(),
        "the runtime folder is left"
    );
    assert!(!rt.0.join("hb").exists(), "a hand-back was written");
}

/// `plan-c.txt`'s TUI from seed C's plate screen to the waiting screen (Enter on
/// `Hand-back`, the hand-back written, no closing file).
fn to_waiting_screen(p: &mut common::Pty) {
    to_plate_screen(p);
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
    p.wait_body("ST-PL-04 and ST-UI-01", |r| {
        has(r, "seed C's plate \"SEED C\" is checked: it matches") && has(r, "press Enter to go on")
    });
    p.send(ENTER);
    p.wait_body("the Hand-back screen", |r| {
        has(r, "Press Enter to write the hand-back for mr-gui.")
    });
    p.send(ENTER);
    p.wait_body("the Wallet check screen", |r| {
        has(r, "Hand-back written:") && has(r, "s = Skip")
    });
}

/// §T8: after the hand-back ST-Q-02 asks; `y` stops with ST-END-04, the hand-back kept.
#[test]
fn ms_w1t_quit_after_handback() {
    let (rt, mut p) = start_c();
    to_waiting_screen(&mut p);
    let hb = rt.0.join("hb");
    p.send(CTRL_Q);
    let q02 = format!(
        "quit the sitting? The hand-back {} stays, for mr-gui; mr-sitting wipes your secrets from its memory and deletes the plates file. The wallet check is not done: run it before any deposit, as mr-gui lists it",
        hb.display()
    );
    p.wait_body("ST-Q-02", |r| has(r, &q02));
    p.send("y");
    let code = p.finish();
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    let end04 = format!(
        "mr-sitting: the sitting stopped after the hand-back was written: the hand-back {} is kept (take it to mr-gui to make the wallet card, its mr1 strings), the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted; the wallet check was not run: run it before any deposit, as mr-gui lists it",
        hb.display()
    );
    assert!(after_restore(&p).contains(&end04), "no ST-END-04: {out:?}");
    assert_eq!(code, 1, "{out:?}");
    assert!(hb.exists(), "the hand-back was removed");
}

/// §T8, §T7.4: after the hand-back is renamed at a change, ST-Q-01 asks, with the
/// `<replaced>` clause naming `.replaced-1`; `y` stops with ST-END-03 and the same clause.
#[test]
fn ms_w1t_quit_after_replaced() {
    let (rt, mut p) = start_c();
    to_plate_screen(&mut p);
    p.send(ENTER);
    p.wait_body("engraved correctly?", |r| {
        has(r, "y or n") || has(r, "(y/n)") || has(r, "correctly")
    });
    p.send("y\r");
    p.wait_body("ST-PL-03", |r| {
        has(r, "check seed C's plate \"SEED C\": type it from the steel")
    });
    let wrong = common::c_words().replacen("swear", "swim", 1);
    p.send(&format!("{wrong}\r\r"));
    p.wait_body("ST-PL-09", |r| has(r, "or skip this check (s)?"));
    p.send("s\r");
    p.send("plate SEED C is not checked\r");
    p.wait_body("the Hand-back screen", |r| {
        has(r, "Press Enter to write the hand-back for mr-gui.")
    });
    p.send(ENTER);
    p.wait_body("the Wallet check screen", |r| {
        has(r, "Hand-back written:") && has(r, "s = Skip")
    });
    p.send("s");
    plates_row(&mut p);
    p.wait_body("ST-SH-02", |r| {
        has(r, "payload 1 of 1: connect the SeedHammer")
    });
    // Back to `Plate seed C` (four rows up from `Steel plates`), its check passed, `y`.
    p.send("\x1b");
    p.send("\x1b[A\x1b[A\x1b[A\x1b[A\r");
    p.wait_body("the plate screen", |r| has(r, common::ST_PL_01_C));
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
    p.wait_body("ST-BK-04", |r| {
        has(r, "is already written: mr-sitting renames it")
    });
    p.send("y");
    p.settle();
    p.send(CTRL_Q);
    let hb = rt.0.join("hb");
    let rep = format!("{}.replaced-1", hb.display());
    p.wait_body("ST-Q-01 with the replaced clause", |r| {
        has(r, ST_Q_01) && has(r, &rep)
    });
    p.send("y");
    let code = p.finish();
    let out = String::from_utf8_lossy(p.bytes()).into_owned();
    assert!(
        after_restore(&p).contains(ST_END_03) && after_restore(&p).contains(&rep),
        "no ST-END-03 with the clause: {out:?}"
    );
    assert_eq!(code, 1, "{out:?}");
    assert!(!hb.exists(), "the hand-back is at its path");
    assert!(std::path::Path::new(&rep).exists(), "no .replaced-1");
}
