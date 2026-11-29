//! The step list and `Start` rows (spec §T5.1, §T9.1, §T16). RED at S17:
//! they fail until S18 gives the list its plates rows and the `Start` body its
//! kept texts.
use super::{Draw, Driver, line_run_in, line_start, screen};
use std::sync::atomic::{AtomicUsize, Ordering};

const ST_T_03: &str = "Enter: go on  Esc: steps  Ctrl-G: glossary  Ctrl-Q: quit";
const START_HEAD: &str = "plan 0000000c on signet: this sitting makes or reads, in this order:";

/// The step list's rows (the mark and label, columns 2 to 25, the pane's border off).
pub(super) fn list(d: &Driver) -> Vec<String> {
    let f = d.frame();
    let rows = screen(&f, 80, 24);
    rows[2..22]
        .iter()
        .map(|r| {
            r.chars()
                .skip(1)
                .take(24)
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .take_while(|r| !r.is_empty())
        .collect()
}

#[test]
fn ms_w1t_layout_80x24() {
    let d = Driver::new("plan-c.txt");
    let f = d.frame();
    assert!(
        f.contains("\u{1b}[7mmr-sitting: plan 0000000c on signet"),
        "the banner is not in reverse video"
    );
    let rows = screen(&f, 80, 24);
    assert_eq!(rows[0], "mr-sitting: plan 0000000c on signet");
    // Row 2: the panes' top edges, `Steps` in the left one's, 26 + 54 columns.
    let top: Vec<char> = rows[1].chars().collect();
    assert_eq!(top.len(), 80, "row 2: {:?}", rows[1]);
    assert_eq!(rows[1].chars().take(8).collect::<String>(), "┌ Steps ");
    assert_eq!(
        (top[25], top[26], top[79]),
        ('┐', '┌', '┐'),
        "{:?}",
        rows[1]
    );
    assert!(
        rows[1].contains("┌ Start "),
        "the body pane's title: {:?}",
        rows[1]
    );
    // Rows 3 to 22: the borders at columns 1, 26, 27 and 80.
    for (i, r) in rows.iter().enumerate().take(22).skip(2) {
        let cs: Vec<char> = r.chars().collect();
        assert_eq!(cs.len(), 80, "row {} is not full: {r:?}", i + 1);
        assert_eq!(
            (cs[0], cs[25], cs[26], cs[79]),
            ('│', '│', '│', '│'),
            "row {}: {r:?}",
            i + 1
        );
    }
    // Row 23: the bottom edges; row 24 the key line.
    assert_eq!(
        rows[22],
        format!("└{}┘└{}┘", "─".repeat(24), "─".repeat(52))
    );
    assert_eq!(rows[23], ST_T_03);
    // The body is padded one column inside the pane (spec T3.5 r2 R1): its first row starts at column 29.
    assert_eq!(rows[2].chars().nth(27), Some(' '), "{:?}", rows[2]);
    assert_eq!(rows[2].chars().nth(28), Some('p'), "{:?}", rows[2]);
    // A blank row between the paragraphs and before the input line: no two text rows of the
    // body touch where a paragraph ends (the screen has at least one blank body row).
    assert!(
        rows[2..22]
            .iter()
            .any(|r| r.chars().skip(27).take(52).all(|c| c == ' ')),
        "no blank row inside the body pane:\n{}",
        rows.join("\n")
    );
    assert_eq!(
        list(&d),
        [
            "> Start",
            "  Seed C",
            "    random bits",
            "    passphrase",
            "  Plate seed C",
            "  Hand-back",
            "  Wallet check",
            "  Plates password",
            "  Steel plates",
            "  End"
        ]
    );
}

#[test]
fn ms_w1t_step_marks() {
    let mut d = Driver::new("plan-root.txt");
    d.walk_to("passphrase. Only", Draw::Dice);
    d.keys(b"\r\r\r"); // root 1's passphrase, its repeat, ST-UI-01
    assert_eq!(
        list(&d)[1..],
        [
            "+ Root 1",
            "+   random bits",
            "+   passphrase",
            "> Seed B",
            ">   passphrase",
            "  Seed D",
            "  Plate root 1",
            "  Words seed B",
            "  Plate seed D",
            "  Hand-back",
            "  Wallet check",
            "  Plates password",
            "  Steel plates",
            "  End"
        ]
    );
}

#[test]
fn ms_w1t_start_no_record_seats() {
    let d = Driver::new("plan-c.txt");
    assert!(
        !d.rows().iter().any(|r| r.contains("not seen here")),
        "{:?}",
        d.rows()
    );
}

#[test]
fn ms_w1t_start_record_seats() {
    let mut d = Driver::new("plan-c-rec.txt");
    // With the paragraph spacing this screen is taller than 20 rows: read it at 80x50.
    d.size(80, 50);
    let rows = d.rows();
    let h = rows
        .iter()
        .position(|r| r.ends_with("in this order:"))
        .unwrap_or_else(|| panic!("the head line's last row: {rows:?}"));
    assert!(
        rows[..=h]
            .join(" ")
            .starts_with("plan 0000000c on signet: this sitting makes or reads, in this order:"),
        "{rows:?}"
    );
    // A blank row (the paragraph spacing) between the head and the seats.
    assert_eq!(rows[h + 1], "");
    assert_eq!(rows[h + 2], "Seed C (bob, cosigner)");
    assert_eq!(rows[h + 3], "");
    let rest = rows[h + 4..].join(" ");
    assert!(
        rest.starts_with("not seen here: seat @0 (extra0, creator). Each is filled"),
        "{rest:?}"
    );
    assert!(
        rest.contains("less well tested and is not recommended"),
        "{rest:?}"
    );
    assert!(
        rest.trim_end().ends_with("press Enter to go on"),
        "{rest:?}"
    );

    let lines = line_start("plan-c-rec.txt");
    let h = lines
        .iter()
        .position(|l| l == START_HEAD)
        .expect("line head");
    assert_eq!(lines[h + 1], "Seed C (bob, cosigner)");
    assert_eq!(lines[h + 2], "");
    assert!(
        lines[h + 3].starts_with("not seen here: seat @0 (extra0, creator). Each is filled")
            && lines[h + 3].contains("less well tested and is not recommended"),
        "{:?}",
        lines[h + 3]
    );
    assert_eq!(lines[h + 4], "press Enter to go on");
}

static SALTS: AtomicUsize = AtomicUsize::new(0);

#[test]
fn ms_w1t_plates_password_no_ram() {
    let d = Driver::new_in("plan-c.txt", false);
    assert!(
        !list(&d).iter().any(|r| r.contains("Plates password")),
        "{:?}",
        list(&d)
    );
    let run = line_run_in(
        "plan-c.txt",
        &[
            "3",
            super::C_COINS,
            "",
            "",
            "",
            "",
            "y",
            super::C_WORDS,
            "",
            "",
            "",
        ],
        |b| {
            SALTS.fetch_add(1, Ordering::SeqCst);
            b.fill(5);
            Ok(())
        },
        false,
    );
    // ST-RAM-01 is said by `sit::run` (unchanged by W1T), outside `session::run`.
    assert!(
        !run.lines
            .iter()
            .any(|l| l.contains("plates password. The plates file holds")),
        "ST-PW-01 shown"
    );
    assert_eq!(
        SALTS.load(Ordering::SeqCst),
        0,
        "the seam was asked for bytes"
    );
}

const ST_T_04: &str = "Up/Down: choose a step  Enter: go to it  Esc: back to this screen";
const ST_T_07: &str = "that step comes later: finish the ones before it first";
const ST_T_10: &str = "Up/Down, PgUp/PgDn: scroll  Esc: close";
pub(super) const ST_T_11_BITS: &str =
    "kept from before: the random bits drawn. Press Enter to keep it, or c to change it";
const ST_T_11_PASS: &str =
    "kept from before: the passphrase. Press Enter to keep it, or c to change it";
pub(super) const PW_01: &str = "plates password. The SeedHammer cuts";
/// The first plate screen's ST-PL-01 head (the draws are done, S3 K3 step 6).
pub(super) const PL_01: &str = "make plate \"";
pub(super) const HB_ENTER: &str = "Press Enter to write the hand-back"; // the Hand-back screen (the End screen is after the plates rows, S3 K3)

pub(super) fn text(d: &Driver) -> String {
    d.rows().join(" ")
}

/// The list row `n` (0-based) whose text after its mark is `label`.
pub(super) fn row_of(d: &Driver, label: &str, n: usize) -> usize {
    list(d)
        .iter()
        .enumerate()
        .filter(|(_, r)| r.chars().skip(2).collect::<String>() == label)
        .nth(n)
        .unwrap_or_else(|| panic!("no list row {label:?} (#{n}): {:?}", list(d)))
        .0
}

/// plan-c.txt at `Seed C`'s random bits (coin flips chosen, none typed).
fn c_at_bits() -> Driver {
    let mut d = Driver::new("plan-c.txt");
    d.keys(b"\r");
    d.keys(b"3\r");
    assert!(
        text(&d).contains("coin flips: type your 252"),
        "{}",
        text(&d)
    );
    d
}

fn padded(row: &str) -> String {
    format!("{row:<24}")
}

#[test]
fn ms_w1t_forward_limit() {
    let mut d = c_at_bits();
    d.esc();
    let to = row_of(&d, "Plate seed C", 0);
    d.choose(to);
    assert_eq!(d.chosen().expect("chosen").1, padded("  Plate seed C"));
    d.keys(b"\r");
    assert_eq!(d.key_line(), ST_T_07, "first leg:\n{}", d.rows_text());
    assert_eq!(d.chosen().expect("focus kept").1, padded("  Plate seed C"));
    // The next key puts ST-T-04 back and is read by the list: Up moves.
    d.up();
    assert_eq!(d.key_line(), ST_T_04);
    // Second leg: 40 coins typed, then Esc, Down to `passphrase`, Enter.
    d.esc();
    let mut d = c_at_bits();
    let forty = "HTHHTTHT".repeat(5);
    d.keys(forty.as_bytes());
    d.esc();
    let to = row_of(&d, "  passphrase", 0);
    d.choose(to);
    assert_eq!(d.chosen().expect("chosen").1, padded("    passphrase"));
    d.keys(b"\r");
    assert_eq!(d.key_line(), ST_T_07, "second leg:\n{}", d.rows_text());
    assert!(d.chosen().is_some(), "the list lost its focus");
    d.esc();
    assert!(
        text(&d).contains(&forty),
        "the 40 coins were dropped:\n{}",
        d.rows_text()
    );
}

/// SPEC_mr_sitting.md:195-196: a stop a signal asked for takes no pending
/// goto: the row the holder chose is not re-run, the session stops (exit 1).
#[test]
fn ms_w1t_signal_stop_takes_no_goto() {
    let mut d = Driver::new("plan-c.txt");
    d.rng(super::seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", super::C_COINS, "", "", ""],
    );
    d.esc();
    let to = row_of(&d, "  random bits", 0);
    d.choose(to);
    // The signal came as the holder chose a step: both the stop and a goto
    // are pending when the read returns `None`.
    crate::wipe::request_stop();
    d.keys(b"\r");
    let (_, code) = d.finals();
    assert_eq!(
        code,
        Some(1),
        "the session did not stop:\n{}",
        d.rows_text()
    );
}

#[test]
fn ms_w1t_back_keeps_answers() {
    let mut d = Driver::new("plan-c.txt");
    d.rng(super::seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", super::C_COINS, "", "", ""],
    );
    d.esc();
    let to = row_of(&d, "  random bits", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_BITS), "{}", d.rows_text());
    assert!(!text(&d).contains("take the new answer for"));
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_PASS), "{}", d.rows_text());
    assert!(!text(&d).contains("take the new answer for"));
    d.keys(b"\r");
    d.enter_until(PL_01, 4);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["", "y", super::C_WORDS]);
    d.walk_lines(HB_ENTER, &lines);
    d.keys(b"\r");
    let kept = std::fs::read(d.hand_back()).expect("the hand-back");
    // Base `ms_sit_drawn_coins`'s run, in line mode with the same seam.
    let plain = super::line_run(
        "plan-c.txt",
        &super::c_line(&super::PLATES_ANSWERS)
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        super::seam_b,
    );
    assert_eq!(plain.code, 0, "{:?}", plain.lines);
    let base = std::fs::read(plain.hand_back()).expect("the base hand-back");
    assert_eq!(kept, base, "the hand-back differs from the base run's");
}

/// `bip85::grown` of the dice-hand root with `pass`, coin 1.
fn grown(pass: &str, letter: u8) -> mr_codec::bip85::ChainLink {
    let m = mr_codec::root::root_master(&super::root_entropy(), pass).expect("master");
    mr_codec::bip85::grown(&m, 1, letter).expect("grown")
}

#[test]
fn ms_w1t_back_change_redo() {
    let mut d = Driver::new("plan-root.txt");
    d.walk_to("passphrase. Only", Draw::Dice);
    // root 1's pass, repeat, ST-UI-01; B's; D's ST-UI-01: stopped before any plate.
    d.keys(b"\r\r\r\r\r\r");
    d.esc();
    let to = row_of(&d, "  passphrase", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_PASS), "{}", d.rows_text());
    d.keys(b"c");
    d.keys(b"r\r");
    d.keys(b"r\r");
    let l = list(&d);
    let b = row_of(&d, "Seed B", 0);
    assert!(
        l[b].starts_with('!') && l[b + 1].starts_with('!') && l[b + 1].ends_with("passphrase"),
        "Seed B and its passphrase are not marked !: {l:?}"
    );
    d.enter_until(ST_T_11_PASS, 4);
    assert!(text(&d).contains("Seed B"), "{}", d.rows_text());
    d.keys(b"\r");
    d.enter_until(PL_01, 4);
    let dwords = grown("r", 3).words;
    let mut lines: Vec<&str> = Vec::new();
    lines.extend([
        "",
        "y",
        super::root_words(),
        "",
        "r",
        "",
        "",
        "",
        "",
        "",
        "",
        "y",
        dwords.as_str(),
    ]);
    d.walk_lines(HB_ENTER, &lines);
    d.keys(b"\r");
    let h = mr_codec::sitting::handback::parse(&std::fs::read(d.hand_back()).expect("hand-back"))
        .expect("parse");
    for (letter, n) in [('B', 1u8), ('D', 3u8)] {
        let c = h.roots[0]
            .children
            .iter()
            .find(|c| c.letter == letter)
            .expect("child");
        assert_eq!(
            c.fingerprint,
            grown("r", n).fingerprint.to_string(),
            "child {letter} was made with the old root passphrase"
        );
    }
}

#[test]
fn ms_w1t_hard_on_start() {
    const NEXT: &str = crate::hardening::NEXT;
    let hard = format!(
        "warning: could not lock its memory in RAM (nope): this computer can write the seeds in mr-sitting's memory to its disk (swap). {NEXT}"
    );
    const ST_T_12: &str = "read the warning above before any seed is made: for real funds, quit now (Ctrl-Q) and run mr-sitting from the mr-sitting-stick on an offline computer";
    let d = Driver::new_hardened("plan-c.txt");
    assert_eq!(
        d.stderr(),
        "",
        "ST-HARD-01 was printed to stderr before the alternate screen"
    );
    let rows = d.rows();
    let end = rows
        .iter()
        .position(|r| r.ends_with("goes on"))
        .unwrap_or_else(|| panic!("no ST-HARD-01 on the Start body: {rows:?}"));
    assert!(rows[..=end].join(" ").ends_with(&hard), "{rows:?}");
    assert_eq!(rows[end + 1], "");
    let t12: Vec<&str> = rows[end + 2..]
        .iter()
        .take_while(|r| !r.is_empty())
        .map(String::as_str)
        .collect();
    assert_eq!(t12.join(" "), ST_T_12);
    assert_eq!(rows[end + 2 + t12.len()], "");
    assert!(
        rows[end + 3 + t12.len()].starts_with("plan 0000000c on signet: this sitting"),
        "{rows:?}"
    );
    // Plan leg L5 (build readings 5): `Start` gone to again from the list
    // shows the same body, the kept ST-HARD-01 and ST-T-12 included (§T6, §T9.1).
    let mut d = d;
    d.keys(b"\r");
    d.esc();
    let to = row_of(&d, "Start", 0);
    d.choose(to);
    d.keys(b"\r");
    assert_eq!(
        d.rows(),
        rows,
        "`Start` gone to again is not the body first shown"
    );
    // Line mode (the same seam): ST-HARD-01 on stderr, as the base says.
    let ok = || Ok(());
    let fail = || Err(std::io::Error::other("nope"));
    let mut err = Vec::new();
    crate::hardening::harden_with(
        &crate::hardening::Steps {
            core: &ok,
            dumpable: &ok,
            mlock: &fail,
        },
        &mut err,
    );
    assert_eq!(String::from_utf8(err).expect("utf-8"), format!("{hard}\n"));
}

#[test]
fn ms_w1t_refusal_stays() {
    let mut d = Driver::new("plan-root.txt");
    d.walk_to("passphrase. Only", Draw::Dice);
    d.keys(b"\r\r\r\r\r\r\r");
    let bad = super::root_words().replacen("wool", "zzzz", 1);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["", "y", bad.as_str(), ""]);
    for l in &lines {
        d.keys(format!("{l}\r").as_bytes());
    }
    let t = text(&d);
    let at20 = t
        .find("word 5 is not a word of the BIP-39 English list")
        .unwrap_or_else(|| panic!("ST-PL-20 not on the body:\n{}", d.rows_text()));
    let at09 = t.find("type it again (a)").expect("ST-PL-09");
    assert!(at20 < at09, "{t}");
}

#[test]
fn ms_w1t_dice_live_nav() {
    let mut d = Driver::new("plan-root.txt");
    d.keys(b"\r\r");
    assert!(text(&d).contains("bits: 0 of 237"), "{}", d.rows_text());
    d.esc();
    assert_eq!(d.key_line(), ST_T_04, "Esc did not open the step list");
    d.esc();
    assert!(d.key_line().starts_with("Enter: go on"), "{}", d.key_line());
    d.ctrl_g();
    assert_eq!(d.key_line(), ST_T_10, "Ctrl-G did not open the glossary");
    d.esc();
    assert!(d.key_line().starts_with("Enter: go on"), "{}", d.key_line());
    d.keys(b"1");
    let t = text(&d);
    assert!(t.contains("bits: 2 of 237; last rolls: 1"), "{t}");
    assert!(
        !t.contains("only the digits 1 to 6 count"),
        "ST-D-03 shown: {t}"
    );
}

/// §T5.1's labels: one of ST-T-20's with `<L>` (A to P) and `<n>` filled
/// (`Plate brought seed` for a brought seed's plate before its letter is read,
/// build readings 4), or a sub-step of ST-T-21; the first character one of
/// ST-T-22's marks.
fn label_ok(row: &str) -> bool {
    let mut cs = row.chars();
    if !matches!(cs.next(), Some('>' | '+' | '!' | '=' | ' ')) || cs.next() != Some(' ') {
        return false;
    }
    let rest: String = cs.collect();
    if let Some(sub) = rest.strip_prefix("  ") {
        return matches!(sub, "words" | "random bits" | "passphrase");
    }
    let one = |s: &str| s.len() == 1 && matches!(s.as_bytes()[0], b'A'..=b'P');
    let num = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    matches!(
        rest.as_str(),
        "Start"
            | "Brought seed"
            | "Phone wallet"
            | "Plates password"
            | "Steel plates"
            | "Plate brought seed"
            | "Plate phone wallet"
            | "Words phone wallet"
            | "Hand-back"
            | "Wallet check"
            | "End"
    ) || rest.strip_prefix("Root ").is_some_and(num)
        || rest.strip_prefix("Plate root ").is_some_and(num)
        || rest.strip_prefix("Plate seed ").is_some_and(one)
        || rest.strip_prefix("Words seed ").is_some_and(one)
        || rest
            .strip_prefix("Seed ")
            .is_some_and(|s| one(s) || s.strip_suffix(" (brought)").is_some_and(one))
}

#[test]
fn ms_w1t_x_step_labels() {
    // plan-k.txt first: its brought seed's plate row before and after the read
    // (§T5.1, build readings 4).
    let mut d = Driver::new("plan-k.txt");
    let l = list(&d);
    assert!(l.iter().any(|r| r.ends_with("Brought seed")), "{l:?}");
    assert!(!l.iter().any(|r| r.contains("(brought)")), "{l:?}");
    assert!(
        l.iter().any(|r| r.ends_with("  Plate brought seed")),
        "plan-k.txt: no `Plate brought seed` before the read: {l:?}"
    );
    assert!(
        !l.iter().any(|r| r.contains("Plate seed ")),
        "plan-k.txt: a `Plate seed` row before the read: {l:?}"
    );
    d.keys(b"\r");
    let words = "point day chuckle bottom maze lady security inside proud arm immense original twist fiber bundle sting balance nation mix pluck able goose siren scrap";
    d.keys(format!("{words}\r\r").as_bytes());
    let e = mr_codec::root::words_entropy(words).expect("the brought words");
    let letter = char::from(b'A' + (e[0] >> 4));
    let l = list(&d);
    let at = l
        .iter()
        .position(|r| r.chars().skip(2).collect::<String>() == format!("Seed {letter} (brought)"))
        .unwrap_or_else(|| panic!("no `Seed {letter} (brought)` after the words: {l:?}"));
    assert!(
        l[at + 1].ends_with("  words") && l[at + 2].ends_with("  passphrase"),
        "{l:?}"
    );
    assert!(!l.iter().any(|r| r.ends_with("Brought seed")), "{l:?}");
    assert!(
        l.iter()
            .any(|r| r.ends_with(&format!("  Plate seed {letter}"))),
        "no `Plate seed {letter}` after the words: {l:?}"
    );
    for r in &l {
        assert!(label_ok(r), "plan-k.txt after the read: row {r:?}: {l:?}");
    }
    for plan in ["plan-full.txt", "plan-root.txt", "plan-k.txt"] {
        let d = Driver::new(plan);
        let l = list(&d);
        for r in &l {
            assert!(label_ok(r), "{plan}: row {r:?} is not a §T5.1 label: {l:?}");
        }
        let hot = l.iter().position(|r| r.ends_with("Phone wallet"));
        assert_eq!(hot.is_some(), plan == "plan-full.txt", "{plan}: {l:?}");
        // S3 K3, K6: `Plates password` and `Steel plates` stand after `Wallet check`, before `End`
        // (the frame shows 20 rows, so the whole list is read from the step list itself).
        use crate::steps::{Id, Steps};
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(plan),
        )
        .expect("plan");
        let parsed = mr_codec::sitting::plan::parse(&bytes).expect("parse");
        let st = Steps::new(&parsed, true);
        let w = st.pos(Id::Wallet).expect("Wallet check");
        assert_eq!(st.pos(Id::PlatesPw), Some(w + 1), "{plan}");
        assert_eq!(st.pos(Id::SteelPlates), Some(w + 2), "{plan}");
        assert_eq!(st.pos(Id::End), Some(w + 3), "{plan}");
    }
}

/// Brief item 1 (resume 9): a plate's state is not carried to a seed whose
/// words changed. Plan row name chosen by the implementer (no plan row yet).
#[test]
fn ms_w1t_x_plate_state_by_words() {
    let mut d = Driver::new("plan-c.txt");
    d.rng(super::seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", super::C_COINS, "", "", ""],
    );
    d.keys(b"\r");
    d.enter_until(PL_01, 4);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["", "y", super::C_WORDS]);
    d.walk_lines("is checked: it matches", &lines);
    d.enter_until(HB_ENTER, 3);
    d.keys(b"\r");
    d.esc();
    let to = row_of(&d, "  random bits", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_BITS), "{}", d.rows_text());
    d.keys(b"c");
    let other: String = super::C_COINS
        .chars()
        .map(|c| if c == 'H' { 'T' } else { 'H' })
        .collect();
    d.keys(b"\r");
    d.keys(other.as_bytes());
    d.keys(b"\r\r");
    // From S20: the draw changes after the hand-back is written, so ST-BK-01
    // asks (ST-BK-02 (a); ST-BK-04 is S31's): `y`.
    assert!(
        text(&d).contains("take the new answer for Seed C, random bits"),
        "no ST-BK-01:\n{}",
        d.rows_text()
    );
    d.keys(b"y");
    let l = list(&d);
    let p = row_of(&d, "Plate seed C", 0);
    assert!(
        l[p].starts_with('!'),
        "the plate of the changed seed is not marked !: {l:?}\n{}",
        d.rows_text()
    );
    d.enter_until("written or engraved correctly? y = yes", 12);
    // Its check is asked again: the old words do not match the new seed.
    d.keys(b"y\r");
    d.keys(format!("{}\r\r\r", super::C_WORDS).as_bytes());
    assert!(
        text(&d).contains("this is not the seed of") && !text(&d).contains("it matches"),
        "the old words were taken as checked:\n{}",
        d.rows_text()
    );
}

/// Plan row (build readings 5): a row marked `!` is never skipped (§T5.2), and
/// an answer taken on a row the holder then leaves by the list is kept with its
/// result (§T7.1, §T6).
#[test]
fn ms_w1t_x_no_skip_past_stale() {
    const D_PL: &str = "is seed D's plate";
    let dwords = grown("", 3).words;
    let b_ent = mr_codec::root::words_entropy(grown("", 1).words.as_str()).expect("B's words");
    let b_q =
        mr_codec::seeds::Seed::from_entropy(mr_codec::seeds::SeedLanguage::English, &b_ent, "q")
            .expect("B's seed")
            .master_fingerprint()
            .to_string();
    // plan-root: root 1's plate checked, seed B's words shown, at D's ST-PL-02;
    // back to `Seed B`, `passphrase`, `c`, `q` twice (C is empty: no `hot`).
    let start = || {
        let mut d = Driver::new("plan-root.txt");
        d.walk_to("passphrase. Only", Draw::Dice);
        d.keys(b"\r\r\r\r\r\r");
        d.enter_until(PL_01, 4);
        let mut lines: Vec<&str> = Vec::new();
        lines.extend(["", "y", super::root_words(), "", "", ""]);
        d.walk_lines(D_PL, &lines);
        d.esc();
        let b = row_of(&d, "Seed B", 0);
        d.choose(b + 1);
        d.keys(b"\r");
        assert!(text(&d).contains(ST_T_11_PASS), "{}", d.rows_text());
        d.keys(b"c");
        d.keys(b"q\r");
        d.keys(b"q\r");
        d.esc();
        let l = list(&d);
        let p = row_of(&d, "Plate root 1", 0);
        assert!(
            l[p].starts_with('!') && l[p + 1].starts_with('!'),
            "`Plate root 1` and `Words seed B` are not marked !: {l:?}"
        );
        d
    };
    // On from here: root 1's plate checked again with B's `q`, B's words, D's
    // plate; the hand-back's key B is made with `q`, root 1 `verified yes`.
    let finish = |d: &mut Driver, leg: &str| {
        d.enter_until("is root 1's plate", 8);
        d.keys(b"y\r");
        d.keys(format!("{}\r\r", super::root_words()).as_bytes());
        d.keys(b"\r");
        d.keys(b"q\r");
        assert!(
            text(d).contains("it matches"),
            "{leg}: root 1's plate with B's new passphrase:\n{}",
            d.rows_text()
        );
        d.enter_until(D_PL, 8);
        d.keys(b"y\r");
        d.keys(format!("{}\r\r", dwords.as_str()).as_bytes());
        d.enter_until(HB_ENTER, 6);
        d.keys(b"\r");
        let h =
            mr_codec::sitting::handback::parse(&std::fs::read(d.hand_back()).expect("hand-back"))
                .expect("parse");
        let kb = h.keys.iter().find(|k| k.letter == 'B').expect("key B");
        assert_eq!(
            kb.fingerprint, b_q,
            "{leg}: key B is not made with its new passphrase"
        );
        let l = list(d);
        assert!(
            !l.iter().any(|r| r.starts_with('!')),
            "{leg}: a row is still ! at the hand-back: {l:?}"
        );
    };
    // Leg 1: Enter on `Words seed B` (!) and on `Plate seed D`, both after
    // `Plate root 1` (!): ST-T-07 and nothing else; Esc goes on from B.
    let mut d = start();
    for label in ["Words seed B", "Plate seed D"] {
        let to = row_of(&d, label, 0);
        d.choose(to);
        d.keys(b"\r");
        assert_eq!(
            d.key_line(),
            ST_T_07,
            "leg 1, Enter on {label}:\n{}",
            d.rows_text()
        );
        assert_eq!(
            d.chosen().map(|c| c.0),
            Some(to),
            "leg 1: the list lost its focus"
        );
    }
    d.esc();
    finish(&mut d, "leg 1");
    // Leg 2: to `Seed D` (+, before any !): going on keeps B's new passphrase.
    let mut d = start();
    let to = row_of(&d, "Seed D", 0);
    d.choose(to);
    d.keys(b"\r");
    finish(&mut d, "leg 2");
    // Leg 3: before any plate, root 1's passphrase changed to `r` (C is empty),
    // Esc at its screen's ST-UI-01, to `Seed B` (the first `!` row), on: the
    // root and its grown seeds are made with `r`.
    let mut d = Driver::new("plan-root.txt");
    d.walk_to("passphrase. Only", Draw::Dice);
    d.keys(b"\r\r\r\r\r\r");
    d.esc();
    let to = row_of(&d, "  passphrase", 0);
    d.choose(to);
    d.keys(b"\r");
    d.keys(b"c");
    d.keys(b"r\r");
    d.keys(b"r\r");
    d.esc();
    let to = row_of(&d, "Seed B", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until(ST_T_11_PASS, 4);
    d.keys(b"\r");
    d.enter_until(PL_01, 4);
    let dwords = grown("r", 3).words;
    let mut lines: Vec<&str> = Vec::new();
    lines.extend([
        "",
        "y",
        super::root_words(),
        "",
        "r",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "y",
        dwords.as_str(),
    ]);
    d.walk_lines(HB_ENTER, &lines);
    d.keys(b"\r");
    let h = mr_codec::sitting::handback::parse(&std::fs::read(d.hand_back()).expect("hand-back"))
        .expect("parse");
    for (letter, n) in [('B', 1u8), ('D', 3u8)] {
        let c = h.roots[0]
            .children
            .iter()
            .find(|c| c.letter == letter)
            .expect("child");
        assert_eq!(
            c.fingerprint,
            grown("r", n).fingerprint.to_string(),
            "leg 3: child {letter} was made with the old root passphrase"
        );
    }
}

/// E-SIT-62: the session's stop (`Session::stopped`) marks the end text
/// printed, with no hand-back written (no answers) and with one written
/// (`line_run` on plan-c, `c_line(PLATES_ANSWERS)` cut to its first
/// `CUT_WRITTEN` answers: found by trial, 15 stops at the passphrase check
/// of the plate, 16 is the first cut after the hand-back is written, 17
/// ends the session another way); the answers then run out and the session
/// stops.
#[test]
fn ms_sig_term_end_printed_marked_session_stop() {
    let run = |cut: usize| {
        crate::wipe::reset_end_printed();
        let all = super::c_line(&super::PLATES_ANSWERS);
        let ans: Vec<&str> = all.iter().take(cut).map(String::as_str).collect();
        let r = super::line_run("plan-c.txt", &ans, super::seam_b);
        let marked = crate::wipe::end_printed();
        crate::wipe::reset_end_printed();
        (r, marked)
    };
    let (r, marked) = run(0);
    assert_eq!(r.code, 1, "{:?}", r.lines);
    assert!(
        r.lines.iter().any(|l| l
            .starts_with("mr-sitting: the sitting stopped before the hand-back was written")
            || l.contains("before the hand-back was written")),
        "{:?}",
        r.lines
    );
    assert!(marked, "written false: END_PRINTED not set");
    let (r, marked) = run(CUT_WRITTEN);
    assert_eq!(r.code, 1, "{:?}", r.lines);
    assert!(
        r.lines
            .iter()
            .any(|l| l.contains("the sitting stopped after the hand-back was written")),
        "{:?}",
        r.lines
    );
    assert!(marked, "written true: END_PRINTED not set");
}

/// The cut of `c_line(PLATES_ANSWERS)` after which the hand-back is written.
const CUT_WRITTEN: usize = 16;

/// E-SIT-62: the end of input at the start screen marks the end text printed.
#[test]
fn ms_sig_term_end_printed_marked_end_of_input() {
    crate::wipe::reset_end_printed();
    let mut ui = super::ScriptUi {
        answers: std::collections::VecDeque::new(),
        said: Vec::new(),
    };
    assert_eq!(crate::sit::end_of_input_stop(&mut ui), 1);
    assert_eq!(ui.said, vec![crate::wipe::ST_END_03.to_owned()]);
    assert!(crate::wipe::end_printed());
    crate::wipe::reset_end_printed();
}
