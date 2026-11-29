//! ---- S19: the cost set and the confirmation (§T7.3, §T7.4). RED until S20. ----
use super::steps::{HB_ENTER, PL_01, ST_T_11_BITS, list, row_of, text};
use super::{C_COINS, C_WORDS, Driver, root_words, seam_b, unbroken};

/// ST-PL-12 (a brought seed is the first plate).
const ST_PL_12: &str = "Engrave a new plate for it? (y/n)";
const ST_BK_01_C: &str = "take the new answer for Seed C, random bits, in place of the one kept from before? That costs:";
const ST_BK_02_C: &str = "- Seed C (bob, cosigner) gets new words: its words were already shown, so its plate \"SEED C\" and any paper copy of its words is then wrong. Destroy it (grind or cut through every character of a plate; burn paper) and make the new one when this sitting shows it";
const ST_T_09: &str = "y: yes  n or Esc: no";

/// `C_COINS` with every flip turned over: a draw whose entropy differs.
fn other_coins() -> String {
    C_COINS
        .chars()
        .map(|c| if c == 'H' { 'T' } else { 'H' })
        .collect()
}

/// §T3.3 item 7: the change confirmation (§T7.3) is a centred, titled box with its keys inside.
#[test]
fn ms_w1t_overlay_box_change() {
    let mut d = Driver::new("plan-c.txt");
    d.rng(seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", C_COINS, "", "", ""],
    );
    d.keys(b"\r");
    d.enter_until(PL_01, 4);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend([""]);
    d.walk_lines("written or engraved", &lines);
    d.keys(b"y\r");
    d.keys(format!("{C_WORDS}\r\r\r").as_bytes());
    d.esc();
    let to = row_of(&d, "  random bits", 0);
    d.choose(to);
    d.keys(b"\r");
    let other = other_coins();
    d.keys(b"c");
    d.keys(b"\r");
    d.keys(other.as_bytes());
    d.keys(b"\r\r");
    let text = super::look::check_box(&d, "Change", ST_T_09);
    assert!(
        text.join(" ").starts_with("take the new answer for Seed C"),
        "{text:?}"
    );
    d.keys(b"n");
    assert!(
        !super::screen(&d.frame(), 80, 24)
            .iter()
            .any(|r| r.contains("Change")),
        "box left open"
    );
}

#[test]
fn ms_w1t_back_words_shown_confirm() {
    let mut d = Driver::new("plan-c.txt");
    d.rng(seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", C_COINS, "", "", ""],
    );
    d.keys(b"\r");
    d.enter_until(PL_01, 4);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend([""]);
    // ST-PL-01 shown, then ST-PL-02 `y`: the plate's words were shown (E1).
    d.walk_lines("written or engraved", &lines);
    d.keys(b"y\r");
    d.keys(format!("{C_WORDS}\r\r\r").as_bytes());
    assert!(text(&d).contains("it matches"), "{}", d.rows_text());
    let before = list(&d);
    d.esc();
    let to = row_of(&d, "  random bits", 0);
    d.choose(to);
    d.keys(b"\r");
    let t = text(&d);
    assert!(t.contains(ST_T_11_BITS), "{}", d.rows_text());
    assert!(
        !t.contains("take the new answer for"),
        "an overlay on going back:\n{}",
        d.rows_text()
    );
    let other = other_coins();
    let new_draw = |d: &mut Driver| {
        d.keys(b"c");
        d.keys(b"\r");
        d.keys(other.as_bytes());
        d.keys(b"\r\r");
    };
    new_draw(&mut d);
    let t = text(&d);
    assert!(t.contains(ST_BK_01_C), "no ST-BK-01:\n{}", d.rows_text());
    assert!(
        t.contains(ST_BK_02_C),
        "no ST-BK-02 (a):\n{}",
        d.rows_text()
    );
    assert_eq!(d.key_line(), ST_T_09, "{}", d.rows_text());
    d.keys(b"n");
    assert!(
        text(&d).contains(ST_T_11_BITS),
        "after n, ST-T-11 again:\n{}",
        d.rows_text()
    );
    d.esc();
    let after = list(&d);
    assert!(
        !after.iter().any(|r| r.starts_with('!')),
        "a row was marked ! after n: {after:?} (before: {before:?})"
    );
    d.esc();
    new_draw(&mut d);
    assert!(text(&d).contains(ST_BK_01_C), "{}", d.rows_text());
    d.keys(b"y");
    let l = list(&d);
    let pass = row_of(&d, "  passphrase", 0);
    let plate = row_of(&d, "Plate seed C", 0);
    assert!(
        l[pass].starts_with('!') && l[plate].starts_with('!'),
        "passphrase and Plate seed C are not marked !: {l:?}"
    );
    d.esc();
    assert_eq!(d.chosen().expect("focus").0, pass);
    d.esc();
    d.enter_until("written or engraved correctly? y = yes", 12);
    assert!(
        !text(&d).contains(C_WORDS),
        "the plate shows the first words:\n{}",
        d.rows_text()
    );
}

/// A hot-vector line's value (`C5WORDS`, `C1WORDS`, `SEED B`'s words).
fn vector(prefix: &str) -> String {
    let t = include_str!("../../tests/fixtures/w2-hot-vectors.txt");
    let l = t
        .lines()
        .find(|l| l.starts_with(prefix))
        .expect("a vector line");
    l[prefix.len()..].trim().to_owned()
}

#[test]
fn ms_w1t_back_hot_words_kept() {
    const ST_T_11_HOT: &str =
        "kept from before: the phone wallet words typed. Press Enter to keep it, or c to change it";
    let seed_b = vector("SEED B letter=B fp=863fd901 words=");
    let c5 = vector("C5WORDS");
    let c1 = vector("C1WORDS");
    let mut d = Driver::new("plan-hotq.txt");
    d.rng(seam_b);
    // Base `hotq`: start, seed B's words, ST-BR-06, passphrase pair, then
    // ST-HOT-09 `n`, the 24 words, ST-HOT-04; the plates; B's plate (ST-PL-12
    // `y`, its check), the phone wallet seed's plate and check.
    d.walk_lines(
        "has seed B made a phone wallet",
        &["", seed_b.as_str(), "", "", ""],
    );
    d.walk_lines(ST_PL_12, &["n", c5.as_str(), ""]);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["y", "", "y", seed_b.as_str(), "", ""]);
    lines.extend(["", "", "y", c5.as_str(), ""]);
    d.walk_lines(HB_ENTER, &lines);
    d.keys(b"\r");
    d.esc();
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until(ST_T_11_HOT, 3);
    let t = text(&d);
    assert!(
        !t.contains("crash couch drum"),
        "the 24 words are on the kept screen:\n{}",
        d.rows_text()
    );
    d.keys(b"\r");
    assert!(
        !text(&d).contains("take the new answer for"),
        "an overlay on keeping:\n{}",
        d.rows_text()
    );
    // Go on from ST-HOT-04's hold: Enter on the current row only returns
    // to its screen (§T6), so the second visit is a goto from the next row.
    d.keys(b"\r");
    d.esc();
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until(ST_T_11_HOT, 3);
    d.keys(b"c");
    d.keys(format!("{c1}\r\r").as_bytes());
    let t = text(&d);
    assert!(
        t.contains("this is child 1 of seed B at 24 words, letter B"),
        "no ST-HOT-08:\n{}",
        d.rows_text()
    );
    assert!(
        !t.contains("take the new answer for"),
        "ST-BK-01 on a refused child:\n{}",
        d.rows_text()
    );
    // Esc leaves the kept phone wallet seed as it was.
    d.esc();
    let l = list(&d);
    assert!(
        !l.iter().any(|r| r.starts_with('!')),
        "a row marked ! after ST-HOT-08: {l:?}"
    );
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    // The screen holds the refusals and prompts of this visit: with the paragraph spacing it is
    // taller than the 20 body rows, so the kept line is read at 80x40 (spec T3.5 r2).
    d.size(80, 40);
    d.enter_until(ST_T_11_HOT, 3);
    d.size(80, 24);
    // Readings 7, session 1. `y` at ST-HOT-09 after the kept child.
    const BK01: &str = "take the new answer for";
    // The row still asks ST-HOT-06 after the refusal: type the kept child
    // again, go past ST-HOT-04, then go back to the row from a later one.
    d.keys(format!("{c5}\r\r\r").as_bytes());
    d.esc();
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until("has seed B made a phone wallet", 2);
    d.keys(b"\x7fy\r");
    assert!(
        text(&d).contains(BK01),
        "y: no ST-BK-01:\n{}",
        d.rows_text()
    );
    d.keys(b"n");
    // An empty ST-HOT-06 line after the kept child.
    d.esc();
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until(ST_T_11_HOT, 3);
    d.keys(b"c");
    d.keys(b"\r");
    assert!(
        text(&d).contains(BK01),
        "empty: no ST-BK-01:\n{}",
        d.rows_text()
    );
    d.keys(b"n");
    // Seed B's passphrase changed: the kept words are no child now.
    d.esc();
    let to = row_of(&d, "  passphrase", 0);
    d.choose(to);
    d.keys(b"\r");
    d.keys(b"c");
    d.keys(b"x\rx\r");
    assert!(
        text(&d).contains(BK01),
        "pass: no ST-BK-01:\n{}",
        d.rows_text()
    );
    d.keys(b"y");
    d.esc();
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until(ST_T_11_HOT, 3);
    d.keys(b"\r");
    assert!(
        text(&d).contains("these words are not a BIP-85 child of seed B"),
        "no ST-HOT-07:\n{}",
        d.rows_text()
    );

    // Second session (plan-hotq2.txt: erin, heir, seat @5): erin's new words
    // take the letter of the kept child.
    const ST_T_11_WORDS: &str =
        "kept from before: the words typed. Press Enter to keep it, or c to change it";
    let seed_p = vector("SEED P letter=P fp=02a5d8bf words=");
    let two = || {
        let mut d = Driver::new("plan-hotq2.txt");
        d.rng(seam_b);
        d.walk_lines("its letter is B", &["", seed_b.as_str(), ""]);
        d.keys(b"\r");
        d.walk_lines("Brought seed (erin", &["", ""]);
        d.walk_lines("its letter is P", &[seed_p.as_str(), ""]);
        d.walk_lines("has seed B made a phone wallet", &["", "", ""]);
        d.walk_lines(ST_PL_12, &["n", c5.as_str(), ""]);
        d.esc();
        d
    };
    // A seed of letter D (top nibble 3), as the phone wallet child C5's.
    let e: Vec<u8> = (0..32u32)
        .map(|i| {
            if i == 0 {
                0x35
            } else {
                ((i * 53 + 7) % 256) as u8
            }
        })
        .collect();
    let seed_d =
        mr_codec::seeds::Seed::from_entropy(mr_codec::seeds::SeedLanguage::English, &e, "")
            .expect("seed")
            .words_text()
            .to_string();
    let mut d = two();
    let to = row_of(&d, "  words", 1);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_WORDS), "{}", d.rows_text());
    d.keys(b"c");
    d.keys(format!("{seed_d}\r\r").as_bytes());
    for _ in 0..8 {
        if text(&d).contains(ST_T_11_HOT) {
            break;
        }
        d.keys(b"\r");
    }
    assert!(
        text(&d).contains(ST_T_11_HOT),
        "never ST-T-11 hot:\n{}",
        d.rows_text()
    );
    assert!(
        list(&d).iter().any(|r| r.starts_with("! Phone wallet")),
        "Phone wallet not marked !: {:?}",
        list(&d)
    );
    d.keys(b"\r");
    let t = text(&d);
    assert!(
        t.contains("this is child 5 of seed B at 24 words, letter D, which seed B or another seed of this card has"),
        "no ST-HOT-08 for a kept child whose letter is now taken:\n{}",
        d.rows_text()
    );
    assert!(
        !t.contains("make the phone wallet seed's plate") && !t.contains("ST-HOT-04"),
        "ST-HOT-04 after a taken letter:\n{}",
        d.rows_text()
    );

    // Third session: seed B's words retyped as SEED P's, the letter of the
    // later brought seed: a clash (ST-BR-07; the test port keeps the finals).
    let mut d = two();
    let to = row_of(&d, "  words", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_WORDS), "{}", d.rows_text());
    d.keys(b"c");
    // ST-BR-12 names the letter of the later brought seed too (M-1).
    assert!(
        d.rows()
            .join(" ")
            .contains("any letter is fine but P, which this card's other seeds have"),
        "{}",
        d.rows_text()
    );
    d.keys(format!("{seed_p}\r\r").as_bytes());
    assert!(
        d.sh.lock().done,
        "the session went on after a clash with a later brought seed:\n{}",
        d.rows_text()
    );
    let (finals, code) = d.finals();
    assert!(
        finals
            .iter()
            .any(|t| t.contains("letter P is already Seed P (erin, heir)'s")),
        "no ST-BR-07: {finals:?}"
    );
    assert_eq!(code, Some(1));

    // Fourth session: a kept "no phone wallet" (`n`, an empty line), then a
    // child typed on the row again is a change (§T7.2): `Hand-back` is marked !.
    // The hand-back is written: ST-BK-01 with ST-BK-04 comes before C5 is taken (S32).
    let mut d = Driver::new("plan-hotq.txt");
    d.rng(seam_b);
    d.walk_lines(
        "has seed B made a phone wallet",
        &["", seed_b.as_str(), "", "", ""],
    );
    d.walk_lines(ST_PL_12, &["n", ""]);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["y", "", "y", seed_b.as_str(), "", ""]);
    d.walk_lines(HB_ENTER, &lines);
    d.keys(b"\r");
    d.esc();
    let to = row_of(&d, "Phone wallet", 0);
    d.choose(to);
    d.keys(b"\r");
    d.enter_until("type dave's phone wallet seed", 3);
    d.keys(format!("{c5}\r\r").as_bytes());
    let t = text(&d);
    assert!(
        t.contains("take the new answer for Phone wallet")
            && t.contains("the hand-back")
            && t.contains("is already written: mr-sitting renames it"),
        "no ST-BK-01 with ST-BK-04:\n{}",
        d.rows_text()
    );
    d.keys(b"y");
    assert!(
        list(&d).iter().any(|r| r == "! Hand-back"),
        "Hand-back not marked after a child replaced a kept empty line:\n{}",
        d.rows_text()
    );
}

/// The brought seed the row types after K's: 32 bytes, `(i * 37 + 11) mod
/// 256` for byte i (an arbitrary choice made at S19, no published
/// pattern); its first byte is 11, so its letter is A (not K).
fn other_brought() -> String {
    let e: Vec<u8> = (0..32u32).map(|i| ((i * 37 + 11) % 256) as u8).collect();
    mr_codec::seeds::Seed::from_entropy(mr_codec::seeds::SeedLanguage::English, &e, "")
        .expect("seed")
        .words_text()
        .to_string()
}

#[test]
fn ms_w1t_x_bk03_brought_plate() {
    const K: &str = "point day chuckle bottom maze lady security inside proud arm immense original twist fiber bundle sting balance nation mix pluck able goose siren scrap";
    const ST_BK_01_K: &str = "take the new answer for Seed K (brought), words, in place of the one kept from before? That costs:";
    const ST_BK_03_K: &str = "- Seed K (dave, heir) now has other words: its plate \"SEED K\", made in this sitting, is wrong. Destroy it (grind or cut through every character; burn paper)";
    const ST_T_11_WORDS: &str =
        "kept from before: the words typed. Press Enter to keep it, or c to change it";
    let other = other_brought();
    assert_ne!(
        mr_codec::root::words_entropy(&other)
            .expect("entropy")
            .to_vec(),
        mr_codec::root::words_entropy(K).expect("entropy").to_vec()
    );
    let mut d = Driver::new("plan-k.txt");
    d.rng(seam_b);
    d.walk_lines(ST_PL_12, &["", K, "", "", ""]);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["y"]);
    d.walk_lines("make plate \"SEED K\" now", &lines);
    d.esc();
    let to = row_of(&d, "  words", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_WORDS), "{}", d.rows_text());
    d.keys(b"c");
    d.keys(format!("{other}\r\r").as_bytes());
    let t = text(&d);
    assert!(t.contains(ST_BK_01_K), "no ST-BK-01:\n{}", d.rows_text());
    assert!(t.contains(ST_BK_03_K), "no ST-BK-03:\n{}", d.rows_text());
    assert!(
        !t.contains("gets new words"),
        "ST-BK-02 for seed K:\n{}",
        d.rows_text()
    );
    d.keys(b"y");
    let l = list(&d);
    let own = |r: &String| r.chars().skip(2).collect::<String>();
    assert!(
        l.iter().any(|r| own(r) == "Seed A (brought)")
            && l.iter().any(|r| own(r) == "Plate seed A")
            && !l
                .iter()
                .any(|r| r.contains("seed K") || r.contains("Seed K")),
        "{l:?}"
    );
}

/// Root 1's dice rolls of the driver's `Draw::Dice` script (119 of them).
const ROLLS: &str = "14213112132144433333241324113213324343424431222442|33142243241332344412344214243211243132132423441321|3432134331232424114";

const ROOT_PASS: &str =
    "kept from before: the passphrase. Press Enter to keep it, or c to change it";

#[test]
fn ms_w1t_back_root_pass_grown_words() {
    const ST_BK_01_P: &str = "take the new answer for Root 1, passphrase, in place of the one kept from before? That costs:";
    const B_A: &str = "- Seed B (alice, creator), grown from root 1 gets new words: its words were already shown, so any paper copy of its words is then wrong.";
    const D_A: &str = "- Seed D (carol, heir), grown from root 1 gets new words: its words were already shown, so its plate \"SEED D\" and any paper copy of its words is then wrong.";
    let mut d = Driver::new("plan-root.txt");
    d.rng(seam_b);
    // Dice for root 1, then root 1's
    // plate and check, seed B's ST-PL-13 screen, up to seed D's plate.
    let rolls = unbroken(ROLLS);
    let mut lines: Vec<&str> = vec!["", "", &rolls, "", "", "", "", "", "", ""];
    lines.extend([
        "",
        "",
        "",
        "y",
        root_words(),
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
    ]);
    d.walk_lines("make plate \"SEED D\" now", &lines);
    d.esc();
    let to = row_of(&d, "  passphrase", 0);
    d.choose(to);
    d.keys(b"\r");
    let t = text(&d);
    assert!(t.contains(ROOT_PASS), "{}", d.rows_text());
    assert!(
        !t.contains("take the new answer for"),
        "an overlay on going back:\n{}",
        d.rows_text()
    );
    d.keys(b"c");
    d.keys(b"r\r");
    d.keys(b"r\r");
    let t = text(&d);
    assert!(t.contains(ST_BK_01_P), "no ST-BK-01:\n{}", d.rows_text());
    let (b, dd) = (t.find(B_A), t.find(D_A));
    assert!(
        b.is_some() && dd.is_some() && b < dd,
        "ST-BK-02 for B then D:\n{}",
        d.rows_text()
    );
    assert_eq!(
        t.matches("gets new words").count(),
        2,
        "a line for root 1 itself:\n{}",
        d.rows_text()
    );

    // plan-full.txt at 80 x 24, every plate row done, back to Root 1's draw.
    let mut d = Driver::new("plan-full.txt");
    d.rng(seam_b);
    auto_to(&mut d, |d| {
        let t = text(d);
        t.contains("HOT SEED") && t.contains("is checked: it matches")
    });
    d.esc();
    let to = row_of(&d, "  random bits", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(text(&d).contains(ST_T_11_BITS), "{}", d.rows_text());
    let other: String = unbroken(ROOT_COINS)
        .chars()
        .map(|c| if c == 'H' { 'T' } else { 'H' })
        .collect();
    d.keys(b"c");
    // §T7.1: the kept ST-M-01 digit is already typed; Backspace clears it.
    d.keys(b"\x7f3\r");
    d.keys(other.as_bytes());
    d.keys(b"\r\r");
    let r = d.rows();
    assert!(
        r[0].starts_with("take the new answer for Root 1, random bits"),
        "the overlay does not open at ST-BK-01:\n{}",
        d.rows_text()
    );
    let kl = d.key_line();
    assert_eq!(kl, format!("{ST_T_09}  PgUp/PgDn: scroll"));
    // The whole overlay, taller than the box of 80 x 24: at 80 x 50.
    d.size(80, 50);
    let t = text(&d);
    d.size(80, 24);
    let at = |m: &str| t.find(m);
    let (r1, b, dd) = (
        at("- Root 1 (alice, creator) gets new words"),
        at("- Seed B (alice, creator), grown from root 1 gets new words"),
        at("- Seed D (carol, heir), grown from root 1 gets new words"),
    );
    assert!(
        r1.is_some() && b.is_some() && dd.is_some() && r1 < b && b < dd,
        "ST-BK-02 (a) for root 1, B, D:\n{}",
        d.rows_text()
    );
    d.keys(b"\x1b[6~");
    assert!(
        text(&d).contains("- the phone wallet seed gets new words"),
        "PgDn does not show (b):\n{}",
        d.rows_text()
    );
}

/// Root 1's 237 coin flips (base `common::root_coins`).
pub(super) const ROOT_COINS: &str = "HTTHTHTTHHTHTTTHTTHTHTTTHHTHTTHHTTHTHHHHTTHTTTHHTT|HHHHTHTHTHTTHTHTTHTTTTHTTTHHHHTTHHTHHTTHTTTTHHTTTT|HTHTTHTTHHHHTHHHHHTTTTHTHTTTHHHHTHTTHTHHTTTHHTHHHT|TTTHTHHHTHHHTTTHTHTTHHHTTHHTHHTTHTTHTTHHTHTTHHHTHT|HTHTHTTHHTTHTHHTTHTHTHTHHTHTTHTTHHTHT";

const K_WORDS: &str = "point day chuckle bottom maze lady security inside proud arm immense original twist fiber bundle sting balance nation mix pluck able goose siren scrap";

/// plan-full.txt's words for the plate checks: root 1 (the root coins),
/// seed D (grown, no passphrase) and the phone wallet seed (the first free
/// child of seed B at 12 words, taken letters B, C, D and K).
fn full_words() -> [String; 3] {
    use mr_codec::header::ChildLength;
    use mr_codec::seeds::{Seed, SeedLanguage};
    let root = &unbroken(
        "anxiety above pledge enforce zzz play vendor pact engage zzz ball curve blue need zzz weapon monster flee thumb zzz reward defy mystery exchange zzz farm grab sponsor drastic",
    );
    let e: [u8; 32] = mr_codec::root::words_entropy(root)
        .expect("root words")
        .to_vec()
        .try_into()
        .expect("32 bytes");
    let m = mr_codec::root::root_master(&e, "").expect("master");
    let seed = |l: u8| {
        let w = mr_codec::bip85::grown(&m, 1, l).expect("grown").words;
        let e = mr_codec::root::words_entropy(&w).expect("words").to_vec();
        Seed::from_entropy(SeedLanguage::English, &e, "").expect("seed")
    };
    let taken: std::collections::BTreeSet<u8> = [1u8, 2, 3, 10].into_iter().collect();
    let (_, child) = mr_codec::history::search_above(&seed(1), ChildLength::Words12, &taken, None)
        .expect("a free child");
    [
        root.to_owned(),
        mr_codec::bip85::grown(&m, 1, 3)
            .expect("grown")
            .words
            .to_string(),
        child.words_text().to_string(),
    ]
}

/// Answers whatever the newest prompt on screen asks, until `stop` holds:
/// brought K, coin flips for every draw, plate checks from `full_words`,
/// `y` for every plate question, empty lines for the rest.
pub(super) fn auto_to(d: &mut Driver, stop: impl Fn(&Driver) -> bool) {
    let [root, dw, hot] = full_words();
    let table: Vec<(&str, String)> = vec![
        ("type this seed's 12 or 24 words", K_WORDS.to_owned()),
        ("how are this seed's random bits drawn", "3".to_owned()),
        ("how are the 6 words drawn", "3".to_owned()),
        ("type your 237 coin flips", unbroken(ROOT_COINS)),
        ("type your 252 coin flips", C_COINS.to_owned()),
        ("type your 66 coin flips", super::PW_FLIPS.to_owned()),
        ("type word 1 and word 5", "huge holiday".to_owned()),
        ("written or engraved correctly? y = yes", "y".to_owned()),
        ("Engrave a new plate for it? (y/n)", "y".to_owned()),
        ("check root 1's plate", root),
        ("check seed D's plate", dw),
        ("check seed C's plate", C_WORDS.to_owned()),
        ("check seed K's plate", K_WORDS.to_owned()),
        ("check the phone wallet seed's plate", hot),
    ];
    let mut last: Option<usize> = None;
    for _ in 0..200 {
        if stop(d) {
            return;
        }
        let t = text(d);
        if t.contains("this is not the seed") || t.contains("the keys differ") {
            panic!("a check failed:\n{}", d.rows_text());
        }
        let mut best: Option<(usize, usize)> = None;
        for (i, (m, _)) in table.iter().enumerate() {
            if let Some(p) = t.rfind(m) {
                if best.is_none_or(|(q, _)| p > q) {
                    best = Some((p, i));
                }
            }
        }
        // A secret answer is not echoed: answer each prompt once, then
        // empty lines until another prompt of the table is the newest.
        let line: &str = match best {
            Some((_, i)) if last != Some(i) => {
                last = Some(i);
                &table[i].1
            }
            _ => "",
        };
        d.keys(format!("{line}\r").as_bytes());
    }
    panic!("the stop never held:\n{}", d.rows_text());
}
