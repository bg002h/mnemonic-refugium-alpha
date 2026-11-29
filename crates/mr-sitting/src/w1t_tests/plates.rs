//! The `Plates password` row's seam and frame rows (spec §T9.2, §T16): the
//! RNG seam is a `fn` pointer; each test is its own process under nextest, so
//! the seams below keep their counters in statics.
use super::{Draw, Driver, LineRun, PLATES_ANSWERS, PW6, c_line, line_run, seam_b};
use mr_codec::sitting::blob;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

const PW_01: &str = "plates password. The SeedHammer cuts";
/// §9.6's letter-C seed entropy.
fn c_entropy() -> Vec<u8> {
    let hex = "2348124feaa7270929eedf857da35e729bf1bd3790789276f24b92e86770f6b6";
    (0..32)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}
fn text(d: &Driver) -> String {
    d.rows().join(" ")
}

fn has(d: &Driver, needle: &str) -> bool {
    text(d).contains(needle)
}

/// The plan-c session to the first screen of the `Plates password` row.
fn to_row(seam: fn(&mut [u8]) -> io::Result<()>) -> Driver {
    let mut d = Driver::new("plan-c.txt");
    d.rng(seam);
    d.walk_to(PW_01, Draw::Standard);
    d
}

/// ... through the words, the check and ST-PW-09 to the `Steel plates` row's ST-SH-02 (S3 K3).
fn to_steel(seam: fn(&mut [u8]) -> io::Result<()>) -> Driver {
    let mut d = to_row(seam);
    d.keys(b"\r"); // count: 6
    d.keys(b"\r"); // source: this computer's
    d.keys(b"\r"); // ST-UI-01 after the words
    d.keys(b"huge holiday\r");
    assert!(
        has(
            &d,
            "plates password set: the sealed payload for the SeedHammer is encrypted with it"
        ),
        "{}",
        text(&d)
    );
    d.keys(b"\r"); // ST-PW-09's ST-UI-01
    assert!(
        has(&d, "payload 1 of 1: connect the SeedHammer"),
        "{}",
        text(&d)
    );
    d
}

#[test]
fn ms_w1t_plates_source_os() {
    let mut d = to_row(seam_b);
    d.keys(b"12\r");
    d.keys(b"\r");
    let t = text(&d);
    assert!(t.contains("plates password, 12 words:"), "{t}");
    let rows = d.rows();
    let want = " 1 huge       2 eye        3 agree      4 please";
    assert!(rows.iter().any(|r| r == want), "{rows:?}");
    // The 11 x 12 bits are the first 132 bits (17 bytes) of B(plates): no checksum.
    assert!(rows.iter().any(|r| r.starts_with(" 9 problem")), "{rows:?}");
    d.keys(b"\r");
    assert!(has(&d, "type word 4 and word 11"), "{}", text(&d));
}

#[test]
fn ms_w1t_plates_source_dice_hand() {
    let mut d = to_row(seam_b);
    d.keys(b"\r");
    d.keys(b"1\r");
    assert!(
        has(&d, "66 bits are needed, about 40 rolls"),
        "{}",
        text(&d)
    );
    let rolls = "234333331321122122141423414123123";
    for r in rolls[..32].chars() {
        d.keys(&[r as u8]);
    }
    assert!(!has(&d, "stop: 66 bits reached"), "{}", text(&d));
    d.keys(&[rolls.as_bytes()[32]]);
    assert!(has(&d, "stop: 66 bits reached"), "{}", text(&d));
    d.keys(b"\r");
    let rows = d.rows();
    assert!(has(&d, "plates password, 6 words:"), "{}", text(&d));
    assert!(
        rows.iter()
            .any(|r| r == " 1 huge       2 eye        3 agree      4 please"),
        "{rows:?}"
    );
    assert!(
        rows.iter().any(|r| r == " 5 holiday    6 cotton"),
        "{rows:?}"
    );
}

#[test]
fn ms_w1t_plates_check() {
    let mut d = to_row(seam_b);
    d.keys(b"\r");
    d.keys(b"\r");
    d.keys(b"\r");
    assert!(has(&d, "type word 1 and word 5"), "{}", text(&d));
    // Wrong words, then the right two in the wrong order (plan leg L4).
    for wrong in [&b"huge please\r"[..], &b"holiday huge\r"[..]] {
        d.keys(wrong);
        let rows = d.rows();
        assert!(
            rows[..2]
                .join(" ")
                .contains("those are not words 1 and 5 of the plates password"),
            "{rows:?}"
        );
        let t = text(&d);
        let at8 = t.find("those are not words 1 and 5").expect("ST-PW-08");
        let at6 = t.find("plates password, 6 words:").expect("ST-PW-06");
        assert!(at8 < at6, "{t}");
        assert!(
            rows.iter()
                .any(|r| r == " 1 huge       2 eye        3 agree      4 please"),
            "{rows:?}"
        );
        d.keys(b"\r");
        assert!(has(&d, "type word 1 and word 5"), "{}", text(&d));
    }
    d.keys(b"HUGE   holiday\r");
    assert!(
        has(
            &d,
            "plates password set: the sealed payload for the SeedHammer is encrypted with it"
        ),
        "{}",
        text(&d)
    );
}

#[test]
fn ms_w1t_plates_rng_fail() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    fn seam(buf: &mut [u8]) -> io::Result<()> {
        // 0: the words draw (fails); 1: the words; 2: the salt; 3: the first payload's iv
        // (fails); then everything works.
        match CALLS.fetch_add(1, Ordering::SeqCst) {
            0 => Err(io::Error::other("seam words")),
            3 => Err(io::Error::other("seam iv")),
            _ => seam_b(buf),
        }
    }
    let mut d = to_row(seam);
    d.keys(b"\r");
    d.keys(b"\r");
    let t = text(&d);
    assert!(
        t.contains("this computer's random source failed (seam words): choose another way to draw the words"),
        "{t}"
    );
    assert!(t.contains("how are the 6 words drawn?"), "{t}");
    d.keys(b"\r");
    d.keys(b"\r");
    d.keys(b"huge holiday\r");
    d.keys(b"\r");
    // K7.2 step 3: the iv draw fails at ST-SH-02's Enter: ST-HARD-03, then ST-SH-02 again.
    d.keys(b"\r");
    let t = text(&d);
    assert!(
        t.contains("warning: the plates file could not be written (seam iv): the SeedHammer was not written"),
        "{t}"
    );
    let at_hard = t
        .find("the plates file could not be written")
        .expect("ST-HARD-03");
    let at_sh02 = t
        .rfind("payload 1 of 1: connect the SeedHammer")
        .expect("ST-SH-02");
    assert!(at_hard < at_sh02, "{t}");
    assert!(
        !d.plates_file().exists(),
        "a plates file after a failed iv draw"
    );
    assert!(
        !d.fake_log().iter().any(|l| l.starts_with("load")),
        "{:?}",
        d.fake_log()
    );
    d.keys(b"\r");
    let t = text(&d);
    assert!(
        t.contains("is written to the SeedHammer and read back the same"),
        "{t}"
    );
    let file = std::fs::read(d.plates_file()).expect("the next write's file");
    let opened = blob::open(&file, PW6).expect("opens with PW6");
    assert_eq!(opened.titles.as_deref(), Some(&["SEED C".to_owned()][..]));
}

fn line(plates: &[&str]) -> LineRun {
    let a = c_line(plates);
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    line_run("plan-c.txt", &refs, seam_b)
}

#[test]
fn ms_w1t_line_plates_password() {
    let r = line(&["", "", "", "huge holiday"]);
    let at = |needle: &str| {
        r.lines
            .iter()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("no line holds {needle:?}: {:?}", r.lines))
    };
    let pl01 = at(
        "After the wallet check, this sitting's steel plates step can have the SeedHammer cut this plate",
    );
    let order = [
        pl01,
        at("plates password. The SeedHammer cuts"),
        at("how are the 6 words drawn?"),
        at("plates password, 6 words:"),
        at(" 1 huge       2 eye        3 agree      4 please"),
        // the ST-UI-01 after the words
        r.lines[at("plates password, 6 words:")..]
            .iter()
            .position(|l| l == "press Enter to go on")
            .expect("ST-UI-01")
            + at("plates password, 6 words:"),
        at("check: type word 1 and word 5 of the plates password"),
        at("plates password set: the sealed payload for the SeedHammer is encrypted with it"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    assert_ne!(
        r.lines[order[7] + 1],
        "press Enter to go on",
        "{:?}",
        r.lines
    );
    let _ = PLATES_ANSWERS;
}

#[test]
fn ms_w1t_plates_password_back() {
    static IVS: AtomicUsize = AtomicUsize::new(0);
    fn seam(buf: &mut [u8]) -> io::Result<()> {
        match buf.len() {
            12 => buf.fill(0x09 + IVS.fetch_add(1, Ordering::SeqCst) as u8),
            _ => seam_b(buf)?,
        }
        Ok(())
    }
    let mut d = to_steel(seam);
    // Write the first payload: ST-SH-02's Enter.
    d.keys(b"\r");
    assert!(
        has(&d, "is written to the SeedHammer and read back the same"),
        "{}",
        text(&d)
    );
    let before = std::fs::read(d.plates_file()).expect("the plates file");
    // Region `10E00000.bin` opens with PW6 by `blob::open` (the fake's copy of the region).
    let region = std::fs::read(d.fake_dir().join("10E00000.bin")).expect("the fake's region");
    assert_eq!(
        &region[..before.len().min(region.len())],
        &before[..],
        "the region is the file"
    );
    assert_eq!(
        blob::open(&region, PW6)
            .expect("opens with PW6")
            .titles
            .as_deref(),
        Some(&["SEED C".to_owned()][..])
    );
    d.esc();
    let at = super::steps::list(&d)
        .iter()
        .position(|r| r.ends_with("Plates password"))
        .unwrap_or_else(|| panic!("no `Plates password` row:\n{}", d.rows_text()));
    d.choose(at);
    d.keys(b"\r");
    let rows = d.rows();
    // ST-PW-10 is 65 characters: wrapped at spaces in the body's 53 columns.
    assert_eq!(
        rows[..2].join(" "),
        "the plates password is set for this session and cannot be changed",
        "{rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r == " 1 huge       2 eye        3 agree      4 please"),
        "{rows:?}"
    );
    assert!(
        rows.iter().any(|r| r == " 5 holiday    6 cotton"),
        "{rows:?}"
    );
    assert!(rows.iter().any(|r| r == "press Enter to go on"), "{rows:?}");
    assert!(
        !super::steps::list(&d).iter().any(|r| r.starts_with('!')),
        "a row is marked !: {:?}",
        super::steps::list(&d)
    );
}
