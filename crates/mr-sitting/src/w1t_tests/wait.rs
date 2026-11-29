//! W1T S27 rows (plan section 3): the `Hand-back` screen's Enter, the waiting
//! `Wallet check` screen, its lock, its poll and Skip (frame rows; the two
//! record-over-seat rows also run line mode in process).
use super::screen;
use super::steps::{PL_01, list, row_of, text};
use super::{C_COINS, C_WORDS, Driver, PLATES_ANSWERS, c_line_post, c_line_pre, seam_b, unbroken};
use std::path::{Path, PathBuf};

const HB_SCREEN: &str = "Press Enter to write the hand-back for mr-gui.";
const ST_T_03: &str = "Enter: go on  Esc: steps  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_T_04: &str = "Up/Down: choose a step  Enter: go to it  Esc: back to this screen";
const ST_T_08: &str = "s: skip the check  Esc: steps  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_T_13: &str = "locked: the hand-back is written for mr-gui. You can go back once the wallet check has a result, passed or failed.";
const ST_W_02: &str = "s = Skip: check later, retyping each seed's words from its plate";
const ST_W_L1_PRE: &str = "wallet check, before any deposit: in mr-gui, look the keys over";

const CLAUSE_NEVER: &str = "your secrets are never written to disk";
const CLAUSE_NO_FILE: &str = "this program writes them to no file";
const CLAUSE_PLATES: &str = "the only file this program writes them to is the plates file, encrypted with your plates password, which it wipes when it ends";

/// ST-W-01, ST-W-01b or ST-W-01c: `clause` is the first sentence's second clause.
fn st_w_01(clause: &str) -> String {
    format!(
        "Your seeds and their secret keys stay in this program's memory, and this program wipes its memory when it ends; {clause}. When you press Enter, this program (mr-sitting) gives mr-gui the PUBLIC keys made from your secrets, in the hand-back file: mr-gui needs them to make your Refugium wallet. After the Refugium wallet is made, this program confirms that your secrets can make the keys needed to sign the spending paths in your wallet. Press Enter to write the hand-back for mr-gui."
    )
}

fn st_hb_w4(path: &Path) -> String {
    format!(
        "Hand-back written: {}. In mr-gui, look the keys over and press Mint; this screen then finds the wallet by itself.",
        path.display()
    )
}

fn st_w_03(path: &Path) -> String {
    format!("waiting for the Refugium wallet file: {}", path.display())
}

fn st_w_09(path: &Path) -> String {
    format!(
        "New Refugium wallet found: {}. Press Enter to verify it.",
        path.display()
    )
}

/// ST-CI-09 (§T10.4).
fn st_ci_09(cin: &Path, j: u32, name: &str, hb: &Path) -> String {
    format!(
        "the closing file {} fills seat @{j} from a key record typed in mr-gui, but this sitting's hand-back gives that seat to {name}: in mr-gui, read the hand-back {} again and make the wallet card (its mr1 strings) again",
        cin.display(),
        hb.display()
    )
}

/// The body region as one string with every run of white space a single space.
fn body_text(d: &Driver) -> String {
    text(d).split_whitespace().collect::<Vec<_>>().join(" ")
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has(d: &Driver, needle: &str) -> bool {
    // A path longer than the 50-column text is cut between characters (spec T3.5 r2 R1): the
    // second form compares with all white space dropped.
    let squash = |t: &str| t.split_whitespace().collect::<String>();
    body_text(d).contains(&norm(needle)) || squash(&body_text(d)).contains(&squash(needle))
}

/// A `/proc/swaps` stand-in in the driver's runtime folder.
fn swaps_file(d: &Driver, name: &str, content: &str) -> PathBuf {
    let p = d.runtime.join(name);
    std::fs::write(&p, content).expect("write the swaps file");
    p
}

const SWAPS_HEADER: &str = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n";
const SWAPS_DEVICE: &str =
    "/dev/sda2                               partition\t8388604\t\t0\t\t-2\n";

/// plan-c to the `Hand-back` screen (the lock result and swap file are the
/// caller's, set before this).
fn to_hb(d: &mut Driver) {
    to_hb_with(d, |_| {});
}

/// [`to_hb`], calling `mid` once the first plate screen shows (the RAM folder exists then).
fn to_hb_with(d: &mut Driver, mid: impl FnOnce(&Driver)) {
    d.rng(seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", C_COINS, "", "", ""],
    );
    let mut lines: Vec<&str> = Vec::new();
    // The plates password row is after the wallet check (S3 K3), so the plate screen comes
    // straight after the passphrase, with a RAM folder or without.
    if d.ram {
        d.enter_until(PL_01, 4);
        mid(d);
    } else {
        lines.push("");
    }
    lines.extend(["", "y", C_WORDS]);
    d.walk_lines(HB_SCREEN, &lines);
}

/// A driver on plan-c whose swap probe reads the header only and whose
/// closing paths are set.
fn c_driver() -> Driver {
    c_driver_plan("plan-c.txt")
}

fn c_driver_plan(plan: &str) -> Driver {
    let mut d = Driver::new(plan);
    d.closing();
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    d
}

// ---- cards and I8 (the tests' own copies of tests/w1t_line.rs's) ----

/// `mr` built once (`cargo build -p mr-cli --bin mr`), as `tests/common`'s `mr_bin`.
fn mr_bin() -> &'static Path {
    use std::sync::OnceLock;
    static MR: OnceLock<PathBuf> = OnceLock::new();
    MR.get_or_init(|| {
        let out = std::process::Command::new(env!("CARGO"))
            .args([
                "build",
                "--locked",
                "-p",
                "mr-cli",
                "--bin",
                "mr",
                "--message-format=json",
            ])
            .output()
            .expect("run cargo");
        assert!(
            out.status.success(),
            "building mr failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if !(line.contains("\"compiler-artifact\"") && line.contains("\"name\":\"mr\"")) {
                continue;
            }
            if let Some(at) = line.find("\"executable\":\"") {
                let rest = &line[at + "\"executable\":\"".len()..];
                if let Some(end) = rest.find('"') {
                    return PathBuf::from(&rest[..end]);
                }
            }
        }
        panic!("cargo built no mr executable");
    })
}

fn mr_create(args: &[String]) -> Vec<String> {
    let o = std::process::Command::new(mr_bin())
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("mr create");
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(
        o.status.success(),
        "mr create: {text}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    text.split_whitespace()
        .filter(|w| w.starts_with("mr1") && w.len() > 8)
        .map(str::to_owned)
        .collect()
}

fn practice_bits(x: &str) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"mr-sitting practice 1");
    h.update([0u8]);
    h.update(x.as_bytes());
    h.finalize().to_vec()
}

fn seed_of(words: &str, pass: &str) -> mr_codec::seeds::Seed {
    mr_codec::seeds::Seed::from_entropy(
        mr_codec::seeds::SeedLanguage::English,
        &mr_codec::root::words_entropy(words).expect("the words are a seed"),
        pass,
    )
    .expect("seed")
}

/// A seed's record for the seat path `m/270028h/1h/<j>h` (signet).
fn record_for(seed: &mr_codec::seeds::Seed, j: u32) -> String {
    let path = format!("270028h/1h/{j}h");
    let x = seed
        .xpub_at(
            &format!("m/{path}").parse().expect("a path"),
            mr_codec::Network::Signet,
        )
        .expect("derives");
    format!("[{}/{path}]{x}", seed.master_fingerprint())
}

/// §T12.6's extra seed X(`j`): its letter and its seat @j's record.
fn extra(j: u32) -> (char, String) {
    let seed = mr_codec::seeds::Seed::from_entropy(
        mr_codec::seeds::SeedLanguage::English,
        &practice_bits(&format!("extra {j}")),
        "",
    )
    .expect("seed");
    (char::from(b'A' + seed.letter()), record_for(&seed, j))
}

const M_WORDS: &str =
    "soup spatial fix turkey zzz legend carbon vessel giraffe zzz donor math enhance undo";

/// `wsh(sortedmulti(2,@0,@1))` by §T12.6's Cards rule for plan-c: seat @0 extra 0's record
/// (role `creator`), seat @1 `rec1` of the key lettered `letter1` (role `cosigner`).
fn mint_c(rec1: &str, letter1: char) -> Vec<String> {
    let (letter, rec0) = extra(0);
    let mut args: Vec<String> = [
        "create",
        "wsh(sortedmulti(2,@0,@1))",
        "--network",
        "signet",
        "--keys",
    ]
    .iter()
    .map(|x| (*x).to_owned())
    .collect();
    args.push(format!("@0={rec0}"));
    args.push(format!("@1={rec1}"));
    for x in [
        "--role".to_owned(),
        format!("bob=cosigner:{letter1}"),
        "--role".to_owned(),
        format!("extra0=creator:{letter}"),
        "--seat-map".to_owned(),
        format!("{letter},{letter1}"),
        "--preset".to_owned(),
        "none".to_owned(),
        "--height".to_owned(),
        "1000000".to_owned(),
        "--time".to_owned(),
        "1900000000".to_owned(),
        "--no-other-cards-on-these-paths".to_owned(),
    ] {
        args.push(x);
    }
    mr_create(&args)
}

/// plan-c's card (seat @1 is seed C's, no passphrase) and the I8's `record @0` line.
fn c_card() -> (Vec<String>, Vec<String>) {
    let c = seed_of(C_WORDS, "");
    let letter = char::from(b'A' + c.letter());
    (
        mint_c(&record_for(&c, 1), letter),
        vec![format!("@0={}", extra(0).1)],
    )
}

/// `ms_w1t_wide_check_record_over_seat`'s card (seat @1 holds M's key, not C's) and its
/// I8's `record @0` and `record @1` lines.
fn over_seat_card() -> (Vec<String>, Vec<String>) {
    let m = seed_of(&unbroken(M_WORDS), "");
    let letter = char::from(b'A' + m.letter());
    let rec_m = record_for(&m, 1);
    (
        mint_c(&rec_m, letter),
        vec![format!("@0={}", extra(0).1), format!("@1={rec_m}")],
    )
}

/// An I8 at `cin` for the hand-back at `hb`.
fn put_i8(hb: &Path, cin: &Path, cards: &[String], records: &[String]) {
    use mr_codec::sitting::{closing, handback};
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let bytes = std::fs::read(hb).expect("the hand-back");
    let h = handback::parse(&bytes).expect("parse");
    let mut sha = String::new();
    for b in Sha256::digest(&bytes) {
        write!(sha, "{b:02x}").expect("write to a string");
    }
    let i8 = closing::ClosingIn {
        network: h.network,
        plan_id: h.plan_id,
        plan_sha256: h.plan_sha256,
        handback_sha256: sha,
        cards: cards.to_vec(),
        records: records.to_vec(),
        args: Vec::new(),
    };
    std::fs::write(cin, closing::write_i8(&i8)).expect("write I8");
}

/// Sets the modification time of `p` one second past `earlier`'s (no clock is read: the
/// time comes from the file's own metadata).
fn set_mtime_after(p: &Path, earlier: &std::fs::Metadata) {
    let t = earlier.modified().expect("mtime") + std::time::Duration::from_secs(1);
    std::fs::File::options()
        .write(true)
        .open(p)
        .and_then(|f| f.set_modified(t))
        .expect("set mtime");
}

// ---- the rows ----

/// §T9.3, §T5.3 (W1T Q1, Q3, Q4): nothing is written before Enter; Enter writes the
/// hand-back and the same body goes on as the waiting screen.
#[test]
fn ms_w1t_handback_enter_writes() {
    let mut d = c_driver();
    to_hb(&mut d);
    assert!(has(&d, &st_w_01(CLAUSE_NEVER)), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_03, "{}", d.rows_text());
    d.advance(1000);
    assert!(!d.hand_back().exists(), "a hand-back before Enter");
    assert!(
        !body_text(&d).contains("Hand-back written"),
        "{}",
        d.rows_text()
    );
    d.keys(b"\r");
    assert!(d.hand_back().exists(), "no hand-back after Enter");
    let want = format!(
        "{} {} {} {}",
        st_w_01(CLAUSE_NEVER),
        st_hb_w4(&d.hand_back()),
        ST_W_02,
        st_w_03(&d.closing_in())
    );
    // The whole body, taller than the 20 rows of 80 x 24: at 80 x 40.
    d.size(80, 40);
    let whole = body_text(&d);
    d.size(80, 24);
    assert_eq!(whole, norm(&want), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_08, "{}", d.rows_text());
    assert_eq!(
        list(&d),
        [
            "= Start",
            "= Seed C",
            "=   random bits",
            "=   passphrase",
            "= Plate seed C",
            "= Hand-back",
            "> Wallet check",
            "  Plates password",
            "  Steel plates",
            "  End"
        ]
    );
}

/// §T3.3 item 7: ST-T-13 is a centred, titled box with its key inside.
#[test]
fn ms_w1t_overlay_box_locked() {
    let mut d = c_driver();
    to_hb(&mut d);
    d.keys(b"\r");
    d.esc();
    let to = row_of(&d, "Plate seed C", 0);
    d.choose(to);
    d.keys(b"\r");
    let t = super::look::check_box(&d, "Locked", "any key: close");
    assert!(
        t.join(" ").starts_with("locked: the hand-back is written"),
        "{t:?}"
    );
    d.up();
    assert!(
        !screen(&d.frame(), 80, 24)
            .iter()
            .any(|r| r.contains("Locked")),
        "box left open"
    );
}

/// §T5.3 (W1T Q11, Q14): the rows before `Wallet check` are locked while the hand-back
/// waits; Skip lifts the lock.
#[test]
fn ms_w1t_locked_while_waiting() {
    let mut d = c_driver();
    to_hb(&mut d);
    d.keys(b"\r");
    let marks: Vec<String> = list(&d)
        .iter()
        .map(|r| r.chars().take(1).collect())
        .collect();
    assert_eq!(
        marks,
        ["=", "=", "=", "=", "=", "=", ">", " ", " ", " "],
        "{:?}",
        list(&d)
    );
    d.esc();
    assert_eq!(d.key_line(), ST_T_04, "{}", d.rows_text());
    let to = row_of(&d, "Plate seed C", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(has(&d, ST_T_13), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_04, "{}", d.rows_text());
    assert_eq!(d.chosen().expect("focus kept").0, to);
    d.up(); // closes the overlay and is read as the list reads it
    assert!(!has(&d, ST_T_13), "{}", d.rows_text());
    assert_eq!(d.chosen().expect("focus kept").0, to - 1);
    let hb = row_of(&d, "Hand-back", 0);
    d.choose(hb);
    d.keys(b"\r");
    assert!(has(&d, ST_T_13), "{}", d.rows_text());
    d.esc(); // closes the overlay; read as the list reads Esc: back to the waiting screen
    assert!(!has(&d, ST_T_13), "{}", d.rows_text());
    assert!(has(&d, &st_w_03(&d.closing_in())), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_08, "{}", d.rows_text());
    d.keys(b"s");
    assert!(
        !list(&d).iter().any(|r| r.starts_with('=')),
        "a row marked = after Skip: {:?}",
        list(&d)
    );
    d.esc();
    let to = row_of(&d, "Plate seed C", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(!has(&d, ST_T_13), "{}", d.rows_text());
    // The screen's first line scrolls off the body; its plate sentence is on the last rows.
    assert!(has(&d, "make plate \"SEED C\" now"), "{}", d.rows_text());
    let renamed = d.runtime.join("hb.replaced-1");
    assert!(!renamed.exists(), "a .replaced-1 file");
    assert!(!d.closing_out().exists(), "an I9");
}

/// §T10.3: `s` at the waiting screen: `End` with ST-CL-02 above ST-END-01 (skipped), no I9.
#[test]
fn ms_w1t_skip() {
    let mut d = c_driver();
    to_hb(&mut d);
    d.keys(b"\r");
    d.keys(b"s");
    to_end(
        &mut d,
        "Wallet check: skipped: make no deposit until it is done",
    );
    // The whole body, taller than the 20 rows of 80 x 24: at 80 x 40.
    d.size(80, 40);
    let t = body_text(&d);
    d.size(80, 24);
    assert!(
        t.contains("wallet check skipped: make no deposit until it is done."),
        "{}",
        d.rows_text()
    );
    assert!(!t.contains(&norm(ST_W_02)), "{}", d.rows_text());
    let at_cl02 = t.find("wallet check skipped").expect("ST-CL-02");
    let at_end = t
        .find("Wallet check: skipped: make no deposit until it is done")
        .expect("ST-END-01");
    assert!(at_cl02 < at_end, "{}", d.rows_text());
    assert!(!d.closing_out().exists(), "an I9");
    d.keys(b"\r");
    assert_eq!(d.finals().1, Some(0), "{:?}", d.finals());
}

/// Asserts the `Hand-back` screen shows exactly the text `clause` makes, no file is at the
/// hand-back path, and (after Enter) the waiting screen keeps the same text above ST-HB-W4.
fn check_leg(d: &mut Driver, clause: &str, others: &[&str], leg: &str) {
    check_leg_with(d, clause, others, leg, |_| {});
}

/// [`check_leg`] with [`to_hb_with`]'s `mid`.
fn check_leg_with(
    d: &mut Driver,
    clause: &str,
    others: &[&str],
    leg: &str,
    mid: impl FnOnce(&Driver),
) {
    d.closing();
    // ST-W-01c and the wait lines are taller than the 21 body rows of 80 x 24.
    d.size(80, 40);
    to_hb_with(d, mid);
    assert!(has(d, &st_w_01(clause)), "{leg}:\n{}", d.rows_text());
    for o in others {
        assert!(
            !body_text(d).contains(o),
            "{leg}: {o:?}:\n{}",
            d.rows_text()
        );
    }
    assert!(!d.hand_back().exists(), "{leg}: a file before Enter");
    d.keys(b"\r");
    let t = body_text(d);
    let at = t
        .find(&norm(&st_w_01(clause)))
        .unwrap_or_else(|| panic!("{leg}:\n{}", d.rows_text()));
    let w4 = t
        .find("Hand-back written:")
        .unwrap_or_else(|| panic!("{leg}:\n{}", d.rows_text()));
    assert!(at < w4, "{leg}:\n{}", d.rows_text());
}

/// S3 K14: after a Steel write (the plates file exists) going back to `Hand-back` shows `clause`'s
/// text again: ST-W-01c when the plates file is the file the program writes.
fn hb_again_after_steel_write(d: &mut Driver, clause: &str, leg: &str) {
    d.closing();
    d.size(80, 40);
    super::kit::to_steel_plate_skip(d, "s");
    super::kit::go_to(d, "Hand-back");
    d.keys(b"y");
    d.keys(b"\r");
    d.keys(b"\r");
    // The going back erased the device first (K7.6): the fake's calls 4 to 6.
    assert_eq!(d.fake_log().len(), 6, "{leg}: {:?}", d.fake_log());
    assert!(has(d, &st_w_01(clause)), "{leg}:\n{}", d.rows_text());
    assert!(
        body_text(d).contains(CLAUSE_PLATES),
        "{leg}: ST-W-01c:\n{}",
        d.rows_text()
    );
}

/// §T9.3 (STOP-T1, STOP-T6, W1b text 4): ST-W-01 when memory is locked, ST-W-01c when it is
/// not (a plates file was written), and again when W1b's valve unlocked it.
#[test]
fn ms_w1t_wait_text_lock() {
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "locked",
    );
    drop(d);
    let mut d = Driver::new_hardened("plan-c.txt");
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NO_FILE,
        &[CLAUSE_PLATES, "never written to disk"],
        "lock failed",
    );
    drop(d);
    // Locked at start, then W1b's valve unlocks memory before the `Hand-back` screen.
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    crate::valve::fire_for_test(12);
    check_leg(
        &mut d,
        CLAUSE_NO_FILE,
        &[CLAUSE_PLATES, "never written to disk"],
        "valve unlocked",
    );
    drop(d);
    // Hand-back again after a Steel write: the plates file exists, memory is not locked.
    let mut d = Driver::new_hardened("plan-c.txt");
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    hb_again_after_steel_write(&mut d, CLAUSE_PLATES, "steel write, not locked");
}

/// §T9.3 (STOP-T4, STOP-T6): the swap probe's eight legs.
#[test]
fn ms_w1t_wait_text_swap() {
    let one = format!("{SWAPS_HEADER}{SWAPS_DEVICE}");
    // (1) a swap device, a plates file.
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", &one);
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "(1)",
    );
    drop(d);
    // (2) the read fails.
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o0)).expect("chmod");
    }
    assert!(
        std::fs::read(&p).is_err(),
        "the swaps file is readable (running as root?)"
    );
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "(2)",
    );
    drop(d);
    // (3) an empty file.
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", "");
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "(3)",
    );
    drop(d);
    // (4) no RAM folder, the swap device: no plates file, so ST-W-01.
    let mut d = Driver::new_in("plan-c.txt", false);
    let p = swaps_file(&d, "swaps", &one);
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "(4)",
    );
    drop(d);
    // (5) no RAM folder, the read fails.
    let mut d = Driver::new_in("plan-c.txt", false);
    let p = d.runtime.join("no-such-swaps");
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "(5)",
    );
    drop(d);
    // (6) every I3 write fails after plates.tmp is created (a folder is at `plates`).
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", &one);
    d.swaps(&p);
    // The folder is made once the session has made its RAM folder (the plates password screen).
    check_leg_with(
        &mut d,
        CLAUSE_NEVER,
        &[CLAUSE_PLATES, CLAUSE_NO_FILE],
        "(6)",
        |d| std::fs::create_dir_all(d.plates_file()).expect("a folder at plates"),
    );
    drop(d);
    // (7) the lock fails, no RAM folder, no plates file.
    let mut d = Driver::new_hardened_in("plan-c.txt", false);
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NO_FILE,
        &["never written to disk", CLAUSE_PLATES],
        "(7)",
    );
    drop(d);
    // (8) the lock fails, a plates file, no swap.
    let mut d = Driver::new_hardened("plan-c.txt");
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    check_leg(
        &mut d,
        CLAUSE_NO_FILE,
        &[CLAUSE_PLATES, "never written to disk"],
        "(8)",
    );
    drop(d);
    // (9) a swap device, then Hand-back again after a Steel write: ST-W-01c.
    let mut d = Driver::new("plan-c.txt");
    let p = swaps_file(&d, "swaps", &one);
    d.swaps(&p);
    hb_again_after_steel_write(&mut d, CLAUSE_PLATES, "(9)");
}

/// To the waiting screen (Enter on `Hand-back`) on a [`c_driver`].
fn c_waiting() -> Driver {
    let mut d = c_driver();
    to_hb(&mut d);
    d.keys(b"\r");
    d
}

/// §T10.3 (W1T Q6): the poll under ST-W-09: a deleted file brings ST-W-02 and ST-W-03
/// back; a refused file shows ST-CI-09 in the status line and ST-W-09 stays away.
#[test]
fn ms_w1t_found_prompt_poll() {
    let mut d = c_waiting();
    let (cin, hb) = (d.closing_in(), d.hand_back());
    let (cards, recs) = c_card();
    put_i8(&hb, &cin, &cards, &recs);
    d.advance(1000);
    assert!(has(&d, &st_w_09(&cin)), "{}", d.rows_text());
    assert_eq!(
        d.key_line(),
        "Enter: verify  Ctrl-G: glossary  Ctrl-Q: quit",
        "{}",
        d.rows_text()
    );
    std::fs::remove_file(&cin).expect("delete the I8");
    d.advance(1000);
    assert!(!has(&d, "New Refugium wallet found"), "{}", d.rows_text());
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    let (cards, recs) = over_seat_card();
    put_i8(&hb, &cin, &cards, &recs);
    d.advance(1000);
    assert!(
        has(&d, &st_ci_09(&cin, 1, "Seed C (bob, cosigner)", &hb)),
        "{}",
        d.rows_text()
    );
    assert!(!has(&d, "New Refugium wallet found"), "{}", d.rows_text());
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    assert!(!d.closing_out().exists(), "an I9");
}

type PutI8 = dyn Fn(&Path, &Path);

/// An answer that turns the worker-start seam off and answers with an empty line.
const SEAM_OFF: &str = "<seam off>";

thread_local! {
    /// The hand-back's bytes at each line-mode prompt of `line_wide_check`.
    static HB_SNAPS: std::cell::RefCell<Vec<Vec<u8>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A line-mode run of plan-c to ST-W-L1 with the I8 of `cards` and `recs` written when
/// ST-W-L1 is first asked; `answers` after it. The lines said, the exit code and whether
/// an I9 exists.
fn line_wide_check(
    plan: &str,
    answers: &[String],
    table: &[(&str, Vec<String>)],
    put: &PutI8,
    rng: fn(&mut [u8]) -> std::io::Result<()>,
) -> (Vec<String>, u8, bool) {
    use super::Ui;
    struct HookUi<'a> {
        answers: std::collections::VecDeque<String>,
        /// Answers by the newest prompt said (when `answers` is not used).
        table: Vec<(String, std::collections::VecDeque<String>)>,
        said: Vec<String>,
        put: Option<&'a PutI8>,
        hb: &'a Path,
        cin: &'a Path,
    }
    impl Ui for HookUi<'_> {
        fn say(&mut self, text: &str) {
            self.said.extend(text.split('\n').map(str::to_owned));
        }
        fn ask(&mut self) -> Option<String> {
            if self.said.last().is_some_and(|l| l.starts_with(ST_W_L1_PRE)) {
                if let Some(p) = self.put.take() {
                    p(self.hb, self.cin);
                }
            }
            if let Ok(b) = std::fs::read(self.hb) {
                HB_SNAPS.with(|s| s.borrow_mut().push(b));
            }
            if self.answers.front().is_some_and(|a| a == SEAM_OFF) {
                self.answers.pop_front();
                crate::session::FAIL_SPAWN.store(false, std::sync::atomic::Ordering::SeqCst);
                return Some(String::new());
            }
            if !self.table.is_empty() {
                let all = self.said.join("\n");
                let newest = self
                    .table
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (m, _))| all.rfind(m.as_str()).map(|p| (p, i)))
                    .max();
                return Some(
                    newest
                        .and_then(|(_, i)| self.table[i].1.pop_front())
                        .unwrap_or_default(),
                );
            }
            self.answers.pop_front()
        }
    }
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(plan),
    )
    .expect("plan");
    let plan: &'static mr_codec::sitting::plan::Plan = Box::leak(Box::new(
        mr_codec::sitting::plan::parse(&bytes).expect("parse"),
    ));
    let sha = {
        use sha2::Digest;
        format!("{:x}", sha2::Sha256::digest(&bytes))
    };
    let runtime = PathBuf::from(format!("/dev/shm/mr-w1t-wait-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&runtime);
    std::fs::create_dir_all(&runtime).expect("runtime");
    let hb: &'static Path = Box::leak(runtime.join("hb").into_boxed_path());
    let cin: &'static Path = Box::leak(runtime.join("closing-in.txt").into_boxed_path());
    let cout: &'static Path = Box::leak(runtime.join("closing-out.txt").into_boxed_path());
    let mut ui = HookUi {
        answers: answers.iter().cloned().collect(),
        table: table
            .iter()
            .map(|(m, a)| ((*m).to_owned(), a.iter().cloned().collect()))
            .collect(),
        said: Vec::new(),
        put: Some(put),
        hb,
        cin,
    };
    let inp = crate::session::Inputs {
        plan,
        plan_sha256: sha,
        hand_back: hb,
        networked: false,
        retest: None,
        network: plan.network.clone(),
        runtime: Some(runtime.clone()),
        closing_in: Some(cin),
        closing_out: Some(cout),
        rng,
        start_warnings: &[],
        locked: true,
        swaps: Path::new("/proc/swaps"),
        rename: &crate::session::os_rename,
        hold: None,
    };
    let code = crate::session::run(inp, &mut ui);
    let i9 = cout.exists();
    let _ = std::fs::remove_dir_all(&runtime);
    (ui.said, code, i9)
}

/// The line-mode legs of the two record-over-seat rows: ST-CI-09, ST-W-L1 again, no run's
/// lines, no I9; after `skip`: ST-CL-02 and ST-END-01 `skipped`, exit 0.
fn line_leg(
    plan: &str,
    answers: &[String],
    table: &[(&str, Vec<String>)],
    put: &PutI8,
    rng: fn(&mut [u8]) -> std::io::Result<()>,
    ci09: &str,
) {
    let (lines, code, i9) = line_wide_check(plan, answers, table, put, rng);
    let all = lines.join("\n");
    let at09 = lines
        .iter()
        .position(|l| l.contains(ci09))
        .unwrap_or_else(|| panic!("ST-CI-09:\n{all}"));
    assert!(
        lines[at09 + 1..].iter().any(|l| l.starts_with(ST_W_L1_PRE)),
        "ST-W-L1 again:\n{all}"
    );
    assert!(!all.contains("Refugium wallet file read"), "a run:\n{all}");
    assert!(!i9, "an I9");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("wallet check skipped: make no deposit")),
        "ST-CL-02:\n{all}"
    );
    assert!(
        all.contains("Wallet check: skipped: make no deposit until it is done"),
        "ST-END-01:\n{all}"
    );
    assert_eq!(code, 0, "{all}");
}

/// §T10.4 (C-1): a record over a seat the hand-back fills is refused (ST-CI-09), in the
/// TUI's status line (the screen keeps polling, no run) and in line mode.
#[test]
fn ms_w1t_wide_check_record_over_seat() {
    let mut d = c_waiting();
    let (cin, hb) = (d.closing_in(), d.hand_back());
    let (cards, recs) = over_seat_card();
    put_i8(&hb, &cin, &cards, &recs);
    d.advance(1000);
    let ci09 = st_ci_09(&cin, 1, "Seed C (bob, cosigner)", &hb);
    assert!(has(&d, &ci09), "{}", d.rows_text());
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    assert!(!has(&d, "New Refugium wallet found"), "{}", d.rows_text());
    d.advance(1000);
    assert!(!d.closing_out().exists(), "an I9 (a run was made)");
    assert!(has(&d, &ci09), "{}", d.rows_text());
    drop(d);
    let mut answers: Vec<String> = c_line_pre();
    // ST-UI-01 after `skip` is the plates answers' first empty line.
    answers.extend(["".to_owned(), "skip".to_owned()]);
    answers.extend(c_line_post(&PLATES_ANSWERS));
    let put = |hb: &Path, cin: &Path| {
        let (cards, recs) = over_seat_card();
        put_i8(hb, cin, &cards, &recs);
    };
    line_leg(
        "plan-c.txt",
        &answers,
        &[],
        &put,
        seam_b,
        "fills seat @1 from a key record typed in mr-gui, but this sitting's hand-back gives that seat to Seed C (bob, cosigner)",
    );
}

// ---- plan-root-e ----

/// plan-root-e's seats: (seat, letter, grown index, person, role, seed passphrase).
const ROOT_E_SEATS: [(u32, char, u8, &str, &str, &str); 4] = [
    (0, 'B', 1, "alice", "creator", "x"),
    (1, 'E', 4, "alice", "creator", "y"),
    (2, 'D', 3, "carol", "heir", ""),
    (3, 'F', 5, "alice", "creator", ""),
];

/// plan-root-e's root entropy (letters B, D, E, F; the §9.6 coins).
fn root_e_entropy() -> zeroize::Zeroizing<[u8; 32]> {
    let mask = mr_codec::app::root::mask_of_letters(&["B", "D", "E", "F"].map(str::to_owned));
    mr_codec::root::root_from_draws(
        mr_codec::root::Source::Coins,
        &unbroken(super::bk::ROOT_COINS),
        mask,
    )
    .expect("the §9.6 coins")
}

fn root_e_child(root_pass: &str, index: u8) -> mr_codec::bip85::ChainLink {
    let master = mr_codec::root::root_master(&root_e_entropy(), root_pass).expect("master");
    mr_codec::bip85::grown(&master, 1, index).expect("grown")
}

/// plan-root-e's card by §T12.6's Cards rule, `--keys` only; with `other_at_2`, seat @2 holds
/// the record of the seed `extra 2` instead of D's (a key no seed of this sitting gives).
fn mint_root_e(root_pass: &str, other_at_2: bool) -> (Vec<String>, String) {
    let mut keys = Vec::new();
    let mut letters = Vec::new();
    let mut other = String::new();
    for (j, (_, letter, index, _, _, pass)) in ROOT_E_SEATS.iter().enumerate() {
        let j = u32::try_from(j).expect("seat");
        let rec = if j == 2 && other_at_2 {
            other = extra(2).1;
            other.clone()
        } else {
            record_for(&seed_of(&root_e_child(root_pass, *index).words, pass), j)
        };
        keys.push(format!("@{j}={rec}"));
        letters.push(letter.to_string());
    }
    let mut args: Vec<String> = [
        "create",
        "wsh(sortedmulti(2,@0,@1,@2,@3))",
        "--network",
        "signet",
        "--keys",
    ]
    .iter()
    .map(|x| (*x).to_owned())
    .collect();
    args.extend(keys);
    for x in [
        "--role",
        "alice=creator:B,E,F",
        "--role",
        "carol=heir:D",
        "--seat-map",
        &letters.join(","),
        "--preset",
        "none",
        "--height",
        "1000000",
        "--time",
        "1900000000",
        "--no-other-cards-on-these-paths",
    ] {
        args.push(x.to_owned());
    }
    (mr_create(&args), other)
}

/// §T10.4 (C-1): a record over seat @2, which the hand-back fills with seed D, is refused
/// (ST-CI-09) whatever the card holds: in the status line (no run) and in line mode.
#[test]
fn ms_w1t_wide_check_record_over_seat_only_filled() {
    let mut d = Driver::new("plan-root-e.txt");
    d.closing();
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    d.rng(seam_b);
    root_e_walk(&mut d, "r");
    d.keys(b"\r");
    let (cin, hb) = (d.closing_in(), d.hand_back());
    let (cards, other) = mint_root_e("r", true);
    put_i8(&hb, &cin, &cards, &[format!("@2={other}")]);
    d.advance(1000);
    let want = "fills seat @2 from a key record typed in mr-gui, but this sitting's hand-back gives that seat to Seed D (";
    assert!(has(&d, want), "{}", d.rows_text());
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    assert!(!has(&d, "New Refugium wallet found"), "{}", d.rows_text());
    d.advance(1000);
    assert!(!d.closing_out().exists(), "an I9 (a run was made)");
    assert!(has(&d, want), "{}", d.rows_text());
    drop(d);
    // Line mode has no ST-UI-01 holds: answers by prompt, as the TUI walk's, then the closing.
    let mut table = root_e_table("r");
    table.push((
        "wallet check, before any deposit",
        vec![String::new(), "skip".to_owned()],
    ));
    table.push(("Press Enter to end", vec![String::new()]));
    let put = |hb: &Path, cin: &Path| {
        let (cards, other) = mint_root_e("r", true);
        put_i8(hb, cin, &cards, &[format!("@2={other}")]);
    };
    line_leg("plan-root-e.txt", &[], &table, &put, seam_b, want);
}

/// Answers by the newest prompt on screen: each table row is a prompt marker and the
/// answers it gets, in order (an empty line when they run out), until a body row holds
/// `needle`.
fn answer_by_prompt(d: &mut Driver, table: &[(&str, Vec<String>)], needle: &str) {
    let mut queues: Vec<std::collections::VecDeque<String>> = table
        .iter()
        .map(|(_, a)| a.iter().cloned().collect())
        .collect();
    for _ in 0..300 {
        let t = body_text(d);
        if t.contains(&norm(needle)) {
            return;
        }
        let newest = table
            .iter()
            .enumerate()
            .filter_map(|(i, (m, _))| t.rfind(&norm(m)).map(|p| (p, i)))
            .max();
        let line = newest
            .and_then(|(_, i)| queues[i].pop_front())
            .unwrap_or_default();
        d.keys(format!("{line}\r").as_bytes());
    }
    panic!("the session never showed {needle:?}:\n{}", d.rows_text());
}

/// plan-root-e's TUI answers by prompt, to the hand-back screen (Start Enter included),
/// root passphrase `root_pass`, B `x`, E `y`, F none.
fn root_e_walk(d: &mut Driver, root_pass: &str) {
    answer_by_prompt(d, &root_e_table(root_pass), HB_SCREEN);
}

/// The prompt table of [`root_e_walk`].
fn root_e_table(root_pass: &str) -> Vec<(&'static str, Vec<String>)> {
    let coins = unbroken(super::bk::ROOT_COINS);
    let pw = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<String>>();
    let root_words = mr_codec::seeds::Seed::from_entropy(
        mr_codec::seeds::SeedLanguage::English,
        &root_e_entropy()[..],
        "",
    )
    .expect("seed")
    .words_text();
    let d_words = root_e_child(root_pass, 3).words;
    let secrets = pw(&[root_pass, "x", "y", ""]);
    let table: Vec<(&str, Vec<String>)> = vec![
        ("press Enter to go on", Vec::new()),
        ("Press Enter when", Vec::new()),
        ("Press Enter for 1, or type 2, 3 or 4:", pw(&["3"])),
        ("type your 237 coin flips", vec![coins]),
        ("It is not shown:", secrets.clone()),
        ("the same passphrase again:", secrets),
        ("Press Enter for 0, or type 1, 2, 3 or 4:", pw(&["3"])),
        ("type your 66 coin flips", pw(&[super::PW_FLIPS])),
        ("type word 1 and word 5", pw(&["huge holiday"])),
        // S3 K7.1: the Steel plates row after the wallet check, declined.
        ("or type none to cut no", pw(&["none"])),
        ("then keep only their paper copy", pw(&["y"])),
        ("engraved correctly? y = yes", pw(&["y", "y", "y", "y"])),
        (
            "No passphrase is asked for this plate",
            vec![d_words.to_string()],
        ),
        (
            "words or its ms1 string (one of the two, not both), then an empty line",
            vec![
                root_words.to_string(),
                String::new(),
                root_pass.to_owned(),
                "x".to_owned(),
                "y".to_owned(),
            ],
        ),
    ];
    table
}

// ---- S29 rows: the run in flight and the result screens ----

const ST_W_04: &str = "Refugium wallet file read: verifying it against every seed of this sitting";
const ST_W_07: &str = "Go back to mr-gui, read the hand-back again and press Mint again. This screen then asks you to verify again.";
const ST_CL_04: &str = "mr-gui will not take deposits to this wallet.";
const ST_CL_06: &str = "closing result written:";
const ST_CL_03: &str = "wallet check passed: on the wallet card (its mr1 strings), each seat the hand-back gives a seed of this sitting holds that seed's key";
const ST_UI_01: &str = "press Enter to go on";
const ST_T_14: &str = "verifying the Refugium wallet  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_T_15: &str = "Enter: verify  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_T_02: &str = "make this window at least 80 columns wide and 24 rows high: the sitting shows again when it is";
const ST_W_08_C: &str = "ERROR! Seat @1 does not hold Seed C (bob, cosigner)'s key!";
const ST_END_01_FAILED: &str = "Wallet check: failed: mr-gui will not take deposits to this wallet";
const ST_END_05: &str = "SUCCESS! Your secrets can sign for this Refugium wallet: each seat marked proved below holds the key your seed makes.";
const NEXT_PASSED: &str = "in mr-gui, finish the wallet card (its mr1 strings) and run its other checks before any deposit";

/// ST-END-02 with no skipped plate.
fn st_end_02(next: &str) -> String {
    st_end_02_with(next, "")
}

/// [`st_end_02`] after a sitting whose plates password row ran (S3 K11's `<pw>`).
fn st_end_02_pw(next: &str) -> String {
    st_end_02_with(next, "; (4) destroy the paper with the plates password")
}

fn st_end_02_with(next: &str, pw: &str) -> String {
    format!(
        "session over: the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted. Next, in order: (1) {next}; (2) keep every plate (steel or paper) that passed its check, each in its own safe place; (3) only once the wallet check has passed, destroy every other copy of words or of an ms1 string (a note, a print, a photo; not a plate), and every plate engraved again after a failed check{pw}. mr-sitting glossary explains each term"
    )
}

/// plan-c to the `Hand-back` screen with seed C's passphrase `pass` (its plate check types it again).
fn to_hb_pass(d: &mut Driver, pass: &str) {
    d.rng(seam_b);
    d.walk_lines(
        "passphrase set for seed C",
        &["", "3", C_COINS, "", pass, pass, ""],
    );
    d.enter_until(PL_01, 4);
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(["", "y", C_WORDS, "", pass]);
    d.walk_lines(HB_SCREEN, &lines);
}

/// A driver on plan-c, closing paths set, 80 x 100 (a result screen is taller than 24 rows), to
/// the waiting screen with seed C's passphrase `pass` (`None`: none), the run held iff `hold`.
fn s29_waiting(pass: Option<&str>, hold: bool) -> Driver {
    let mut d = c_driver();
    if hold {
        d.hold();
    }
    d.size(80, 100);
    match pass {
        None => to_hb(&mut d),
        Some(p) => to_hb_pass(&mut d, p),
    }
    d.keys(b"\r");
    d
}

/// plan-c's card with seat @1 minted from C's key under `pass`, and its `record @0` line.
fn c_card_pass(pass: &str) -> (Vec<String>, Vec<String>) {
    let c = seed_of(C_WORDS, pass);
    let letter = char::from(b'A' + seed_of(C_WORDS, "").letter());
    (
        mint_c(&record_for(&c, 1), letter),
        vec![format!("@0={}", extra(0).1)],
    )
}

/// An I8 written as mr-gui writes it: a new file renamed over the path (a new inode).
fn put_atomic(d: &Driver, card: &(Vec<String>, Vec<String>)) {
    let (hb, cin) = (d.hand_back(), d.closing_in());
    let tmp = cin.with_file_name("closing-in.new");
    put_i8(&hb, &tmp, &card.0, &card.1);
    std::fs::rename(&tmp, &cin).expect("rename the new I8 into place");
}

/// The I8 at the poll: `put_atomic`, 1 s, ST-W-09 shown.
fn found(d: &mut Driver, card: &(Vec<String>, Vec<String>)) {
    put_atomic(d, card);
    d.advance(1000);
    assert!(has(d, &st_w_09(&d.closing_in())), "{}", d.rows_text());
}

fn failed_path(d: &Driver) -> PathBuf {
    d.closing_in().with_file_name("closing-in.txt.failed")
}

fn i9(d: &Driver) -> String {
    std::fs::read_to_string(d.closing_out()).unwrap_or_default()
}

/// Where `needles` appear in the body, in order (each after the one before).
fn in_order_body(d: &Driver, needles: &[String]) {
    // Whitespace is dropped: the overlay breaks a long path between characters.
    let squash = |t: &str| t.split_whitespace().collect::<String>();
    let t = squash(&body_text(d));
    let mut from = 0;
    for n in needles {
        let n = squash(n);
        let at = t[from..]
            .find(&n)
            .unwrap_or_else(|| panic!("{n:?} not in order after {from}:\n{t}"));
        from += at + n.len();
    }
}

/// After the wallet check's result (S3 K3) the sitting goes on to `Plates password` and `Steel plates`
/// before `End`: answer them (no steel plate) until the End screen shows `needle`.
fn to_end(d: &mut Driver, needle: &str) {
    // With no RAM folder there are neither rows (K3, K7.1): the End screen is already up.
    if !d.ram {
        assert!(has(d, needle), "{}", d.rows_text());
        return;
    }
    let mut lines: Vec<&str> = PLATES_ANSWERS.to_vec();
    lines.extend(["", "none", "y"]);
    d.walk_lines(needle, &lines);
}

fn marked_eq(d: &Driver) -> bool {
    list(d).iter().any(|r| r.starts_with('='))
}

/// §T10.2 (W1T Q8, Q9): a card minted under passphrase `a` for a session whose C has `b`:
/// ST-W-08 (a), ST-CL-04, ST-W-07; I9 fail; the I8 renamed `.failed`; the screen stays open.
#[test]
fn ms_w1t_wide_check_wrong_seat() {
    let mut d = s29_waiting(Some("b"), false);
    found(&mut d, &c_card_pass("a"));
    d.keys(b"\r");
    let (cin, hb) = (d.closing_in(), d.hand_back());
    in_order_body(
        &d,
        vec![
            ST_W_08_C.to_owned(),
            ST_CL_04.to_owned(),
            ST_W_07.to_owned(),
        ]
        .as_slice(),
    );
    assert!(i9(&d).contains("result fail"), "{}", i9(&d));
    assert!(failed_path(&d).exists(), "no .failed I8");
    assert!(!cin.exists(), "the I8 at the closing-in path");
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    assert!(
        !has(&d, ST_END_01_FAILED),
        "an End screen:\n{}",
        d.rows_text()
    );
    d.keys(b"s");
    to_end(&mut d, ST_END_01_FAILED);
    assert!(
        !has(&d, "wallet check skipped"),
        "ST-CL-02:\n{}",
        d.rows_text()
    );
    assert!(hb.exists());
    d.keys(b"\r");
    assert_eq!(d.finals().1, Some(0), "{:?}", d.finals());
}

/// §T10.2 (W1T Q9): a second failed I8 replaces the first `.failed`.
#[test]
fn ms_w1t_failed_i8_replaced() {
    let mut d = s29_waiting(Some("b"), false);
    let card = c_card_pass("a");
    found(&mut d, &card);
    d.keys(b"\r");
    assert!(failed_path(&d).exists(), "no .failed after the first fail");
    // The same bytes again, as a new file.
    put_atomic(&d, &card);
    let want = std::fs::read(d.closing_in()).expect("the second I8");
    d.advance(1000);
    assert!(has(&d, &st_w_09(&d.closing_in())), "{}", d.rows_text());
    d.keys(b"\r");
    assert_eq!(std::fs::read(failed_path(&d)).expect(".failed"), want);
    assert!(!d.closing_in().exists(), "a file at the closing-in path");
    assert!(
        !d.closing_in()
            .with_file_name("closing-in.txt.failed-2")
            .exists(),
        "a numbered .failed-2"
    );
    assert!(i9(&d).contains("result fail"), "{}", i9(&d));
}

/// §T10.2, §T4 (W1T Q9): ST-W-10 when the rename fails; `s` and Esc dropped; Enter tries again.
#[test]
fn ms_w1t_fail_rename_fails() {
    let mut d = s29_waiting(Some("b"), false);
    found(&mut d, &c_card_pass("a"));
    d.rename_fails(true);
    d.keys(b"\r");
    let (cin, failed) = (d.closing_in(), failed_path(&d));
    assert!(has(&d, ST_CL_06), "{}", d.rows_text());
    assert!(i9(&d).contains("result fail"), "{}", i9(&d));
    let st_w_10 = format!(
        "the Refugium wallet file {} could not be renamed {} (",
        cin.display(),
        failed.display()
    );
    assert!(has(&d, &st_w_10), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_15, "{}", d.rows_text());
    d.keys(b"s");
    d.esc();
    assert!(has(&d, &st_w_10), "{}", d.rows_text());
    assert!(!has(&d, "Wallet check: "), "End:\n{}", d.rows_text());
    assert_ne!(d.key_line(), ST_T_04, "the list took the focus");
    d.advance(1000);
    assert!(has(&d, &st_w_10) && cin.exists(), "{}", d.rows_text());
    d.rename_fails(false);
    d.keys(b"\r");
    assert!(failed.exists() && !cin.exists(), "no rename");
    in_order_body(
        &d,
        &[
            ST_W_02.to_owned(),
            st_w_03(&cin),
            ST_W_08_C.to_owned(),
            ST_CL_04.to_owned(),
            ST_W_07.to_owned(),
        ],
    );
}

/// §T10.4 (R10): a wrong `handback-sha256` is ST-CI-06 in the status line; the right one runs.
#[test]
fn ms_w1t_handback_sha_mismatch() {
    let mut d = s29_waiting(None, false);
    let (cards, recs) = c_card();
    let (hb, cin) = (d.hand_back(), d.closing_in());
    put_i8(&hb, &cin, &cards, &recs);
    let text = std::fs::read_to_string(&cin).expect("I8");
    let line = text
        .lines()
        .find(|l| l.starts_with("handback-sha256"))
        .expect("the sha line")
        .to_owned();
    std::fs::write(
        &cin,
        text.replace(&line, &format!("handback-sha256 {}", "0".repeat(64))),
    )
    .expect("write");
    let zeros = std::fs::metadata(&cin).expect("stat");
    d.advance(1000);
    let st_ci_06 = format!(
        "the closing file {} was made from another hand-back than the one this sitting wrote last ({}): in mr-gui, read the hand-back {} again and make the wallet card (its mr1 strings) again; mr-gui then writes the closing file again, and this screen goes on by itself",
        cin.display(),
        hb.display(),
        hb.display()
    );
    assert!(has(&d, &st_ci_06), "ST-CI-06:\n{}", d.rows_text());
    assert!(!has(&d, "New Refugium wallet found"), "{}", d.rows_text());
    assert!(has(&d, ST_W_02), "{}", d.rows_text());
    put_i8(&hb, &cin, &cards, &recs);
    // The poll compares (inode, size, mtime) (§T10.3); the sha line is as long as the zeros,
    // so a rewrite within one coarse timestamp tick would look unchanged. Make the tick certain.
    set_mtime_after(&cin, &zeros);
    d.advance(1000);
    assert!(has(&d, &st_w_09(&cin)), "{}", d.rows_text());
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
}

/// §T10.4: an I8 whose plan-id, plan-sha256 or network is not the plan's is refused
/// ("is not this plan's: its <what> differs") and the screen goes on waiting.
#[test]
fn ms_w1t_closing_plan_fields_differ() {
    for (field, other) in [
        ("plan-id", "ffffffff"),
        ("plan-sha256", &"0".repeat(64)),
        ("network", "regtest"),
    ] {
        let mut d = s29_waiting(None, false);
        let (cards, recs) = c_card();
        let (hb, cin) = (d.hand_back(), d.closing_in());
        put_i8(&hb, &cin, &cards, &recs);
        let text = std::fs::read_to_string(&cin).expect("I8");
        let line = text
            .lines()
            .find(|l| l.starts_with(&format!("{field} ")))
            .unwrap_or_else(|| panic!("no {field} line"))
            .to_owned();
        std::fs::write(&cin, text.replace(&line, &format!("{field} {other}"))).expect("write");
        d.advance(1000);
        let want = format!(
            "the closing file {} is not this plan's: its {field} differs",
            cin.display()
        );
        assert!(has(&d, &want), "{field}:\n{}", d.rows_text());
        assert!(
            !has(&d, "New Refugium wallet found"),
            "{field}: {}",
            d.rows_text()
        );
    }
}

/// §T10.3 (W1T Q6, Q7): at ST-W-09 `s`, `n`, `y`, Esc do nothing; Enter runs.
#[test]
fn ms_w1t_found_prompt_keys() {
    let mut d = s29_waiting(None, true);
    found(&mut d, &c_card());
    let before = d.rows_text();
    assert_eq!(d.key_line(), ST_T_15, "{}", d.rows_text());
    for k in [&b"s"[..], b"n", b"y"] {
        d.keys(k);
    }
    d.esc();
    assert_eq!(d.rows_text(), before, "the frame changed");
    assert!(!has(&d, ST_W_02) && !has(&d, ST_W_04), "{}", d.rows_text());
    assert!(!d.closing_out().exists(), "an I9");
    d.keys(b"\r");
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    assert!(!d.closing_out().exists(), "an I9 while held");
    d.release();
    to_end(&mut d, ST_END_05);
    assert!(d.closing_out().exists(), "no I9 after Enter");
}

/// §T9.5 (STOP-S29-B, Brian: build per spec): ST-END-05 is drawn in reverse video across
/// the body's width, on every row it wraps over, and nothing else of the body is.
#[test]
fn ms_w1t_x_success_end_05_reverse() {
    let mut d = s29_waiting(None, false);
    found(&mut d, &c_card());
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    let rev: Vec<(usize, String)> = d.reversed().into_iter().filter(|(r, _)| *r >= 2).collect();
    let joined = norm(
        &rev.iter()
            .map(|(_, t)| t.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    );
    assert_eq!(joined, norm(ST_END_05), "{rev:?}");
    assert!(rev.len() > 1, "wraps over several rows: {rev:?}");
    for (r, t) in &rev {
        assert_eq!(
            t.chars().count(),
            80 - 28 - 2,
            "row {r} not padded to the body's width: {t:?}"
        );
    }
}

/// §T9.5 (W1T Q10, Q12): a record seat gets ST-END-13 … ST-END-15; no `mr verify`, no `KEY`.
#[test]
fn ms_w1t_success_record_seat() {
    let mut d = s29_waiting(None, false);
    let card = c_card();
    let rec = card.1[0].clone();
    found(&mut d, &card);
    d.keys(b"\r");
    let (fp, path) = {
        let inner = rec.trim_start_matches("@0=[");
        let (origin, _) = inner.split_once(']').expect("record");
        let (fp, path) = origin.split_once('/').expect("fp/path");
        (fp.to_owned(), path.to_owned())
    };
    to_end(&mut d, ST_END_05);
    in_order_body(
        &d,
        &[
            ST_END_05.to_owned(),
            "  seat @1: proved: its key is made from the words of Seed C (bob, cosigner)".to_owned(),
            "  seat @0: not proved here: only its holder's public key was given to mr-gui, so this sitting cannot check the seed behind it. Before any deposit, its holder checks it on their signer:".to_owned(),
            "    1. load the seed's words on your Coldcard, with its passphrase if it has one".to_owned(),
            format!("    2. check that the Coldcard's main screen shows the fingerprint {fp} (in either case): another fingerprint means the wrong words or the wrong passphrase"),
            format!("    3. from mr-gui, register this Refugium wallet on the Coldcard, with its Skip Checks setting off (Skip Checks turns every check off): the Coldcard registers it only if the key it makes at m/{path} is in the wallet, and otherwise refuses it with a message such as \"my key not included\", \"My key … missing in descriptor.\" or \"… wrong pubkey\""),
            "    4. make no deposit to this wallet until the Coldcard has registered it".to_owned(),
            format!("    Registering proves only that this wallet holds the key your Coldcard makes at m/{path}; it does not check the other seats' keys, or that this key is the one at seat @0."),
            "Next: in mr-gui, finish the Refugium wallet and run its other checks before any deposit".to_owned(),
            "Press Enter to wipe your secrets from memory and end.".to_owned(),
        ],
    );
    let t = body_text(&d);
    assert!(
        !t.contains("mr verify") && !t.contains("KEY"),
        "{}",
        d.rows_text()
    );
}

/// §T10.3, §T4 (r3 I-4): no run under the step list's focus; Esc gives it back; Enter runs.
#[test]
fn ms_w1t_no_run_under_step_list() {
    let mut d = s29_waiting(None, true);
    d.esc();
    put_atomic(&d, &c_card());
    d.advance(1500);
    assert!(!has(&d, ST_W_04), "{}", d.rows_text());
    assert!(!d.closing_out().exists(), "an I9");
    assert_eq!(d.key_line(), ST_T_04, "{}", d.rows_text());
    d.esc();
    d.advance(1000);
    assert!(has(&d, &st_w_09(&d.closing_in())), "{}", d.rows_text());
    assert!(!has(&d, ST_W_04), "a run without Enter:\n{}", d.rows_text());
    d.keys(b"\r");
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    d.release();
    to_end(&mut d, ST_END_05);
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
}

/// §T10.6 (rw#144 s1 I-1): I9's `closing-in-sha256` is the hash of the I8 bytes the run
/// checked, on a pass and on a fail, even when the file changes under the held run.
#[test]
fn ms_w1t_i9_names_the_checked_i8() {
    for (pass, card_pass, want) in [(None, "", "pass"), (Some("b"), "a", "fail")] {
        let mut d = s29_waiting(pass, true);
        if card_pass.is_empty() {
            found(&mut d, &c_card());
        } else {
            found(&mut d, &c_card_pass(card_pass));
        }
        let checked = crate::session::sha256_hex(&std::fs::read(d.closing_in()).expect("I8"));
        d.keys(b"\r");
        assert!(has(&d, ST_W_04), "{}", d.rows_text());
        std::fs::write(d.closing_in(), b"changed under the run\n").expect("change the I8");
        d.release();
        let t = i9(&d);
        assert!(t.contains(&format!("result {want}")), "{t}");
        assert!(
            t.contains(&format!("closing-in-sha256 {checked}\n")),
            "{want}: {t}"
        );
    }
}

/// §T10.3, §T4 (r3 I-4; W1T Q4): keys in flight are dropped; the pass opens `End` and
/// only a later Enter ends the session.
#[test]
fn ms_w1t_keys_during_run_pass() {
    let mut d = s29_waiting(None, true);
    found(&mut d, &c_card());
    d.keys(b"\r");
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_14, "{}", d.rows_text());
    for k in [&b"s"[..], b"\r", b"\r"] {
        d.keys(k);
    }
    d.esc();
    assert!(!has(&d, "SUCCESS!"), "{}", d.rows_text());
    assert!(!d.closing_out().exists(), "an I9 while held");
    assert_ne!(d.key_line(), ST_T_04, "the list took the focus");
    d.release();
    to_end(&mut d, ST_END_05);
    assert!(!has(&d, "wallet check skipped"), "{}", d.rows_text());
    assert_eq!(d.finals().1, None, "the session ended");
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
    d.keys(b"\r");
    let (finals, code) = d.finals();
    assert_eq!(code, Some(0), "{finals:?}");
    assert!(
        finals.join("\n").contains(&st_end_02_pw(NEXT_PASSED)),
        "{finals:?}"
    );
}

/// §T10.3 (r3 I-4; W1T Q8): `s` in flight is dropped; after the fail the next `s` skips.
#[test]
fn ms_w1t_keys_during_run_fail() {
    let mut d = s29_waiting(Some("b"), true);
    found(&mut d, &c_card_pass("a"));
    d.keys(b"\r");
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    d.keys(b"s");
    d.release();
    in_order_body(
        &d,
        &[
            ST_W_08_C.to_owned(),
            ST_CL_06.to_owned(),
            ST_CL_04.to_owned(),
            ST_W_07.to_owned(),
        ],
    );
    assert!(has(&d, ST_W_02), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_08, "{}", d.rows_text());
    assert!(!has(&d, ST_END_01_FAILED), "{}", d.rows_text());
    assert!(i9(&d).contains("result fail"), "{}", i9(&d));
    d.keys(b"s");
    to_end(&mut d, ST_END_01_FAILED);
    assert!(!has(&d, "wallet check skipped"), "{}", d.rows_text());
    d.keys(b"\r");
    assert_eq!(d.finals().1, Some(0), "{:?}", d.finals());
}

/// §T3.2, §T10.3 (r3 I-4): the run goes on under a small window.
#[test]
fn ms_w1t_resize_during_run() {
    let mut d = s29_waiting(None, true);
    found(&mut d, &c_card());
    d.keys(b"\r");
    d.size(79, 24);
    let g = d.frame();
    let rows = screen(&g, 79, 24);
    assert!(
        format!("{} {}", rows[0].trim(), rows[1].trim()).contains(ST_T_02),
        "{rows:?}"
    );
    d.keys(b"s");
    d.size(80, 100);
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    assert_eq!(d.key_line(), ST_T_14, "{}", d.rows_text());
    d.release();
    to_end(&mut d, ST_END_05);
    assert!(!has(&d, "wallet check skipped"), "{}", d.rows_text());
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
}

/// §T8 (r3 I-4): a quit in flight stops the run and writes no result.
#[test]
fn ms_w1t_quit_during_run() {
    let q02 = |hb: &Path, check: &str| {
        format!(
            "quit the sitting? The hand-back {} stays, for mr-gui; mr-sitting wipes your secrets from its memory and deletes the plates file. {check}; the check now running stops, and no result of it is written",
            hb.display()
        )
    };
    let mut d = s29_waiting(None, true);
    found(&mut d, &c_card());
    d.keys(b"\r");
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    d.keys(b"\x11");
    assert!(
        has(
            &d,
            &q02(
                &d.hand_back(),
                "The wallet check is not done: run it before any deposit, as mr-gui lists it"
            )
        ),
        "{}",
        d.rows_text()
    );
    d.keys(b"n");
    assert_eq!(d.key_line(), ST_T_14, "{}", d.rows_text());
    d.keys(b"\x03");
    d.keys(b"y");
    let (finals, code) = d.finals();
    assert_eq!(code, Some(1), "{finals:?}");
    assert!(
        finals.join("\n").contains(
            "; the wallet check was not run: run it before any deposit, as mr-gui lists it"
        ),
        "{finals:?}"
    );
    d.release();
    assert!(!d.closing_out().exists(), "an I9");
    assert!(!d.closing_out().with_extension("txt.tmp").exists());
    assert!(d.hand_back().exists(), "the hand-back");
    drop(d);
    // Second leg: a failed run's I9 stays after a quit in a later run.
    let mut d = s29_waiting(Some("b"), true);
    found(&mut d, &c_card_pass("a"));
    d.keys(b"\r");
    d.release();
    let first = std::fs::read(d.closing_out()).expect("the failed run's I9");
    put_atomic(&d, &c_card_pass("b"));
    d.advance(1000);
    d.keys(b"\r");
    assert!(has(&d, ST_W_04), "{}", d.rows_text());
    d.keys(b"\x11");
    assert!(
        has(
            &d,
            &q02(
                &d.hand_back(),
                "The wallet check failed: mr-gui will not take deposits to this wallet"
            )
        ),
        "{}",
        d.rows_text()
    );
    d.keys(b"y");
    let (finals, code) = d.finals();
    assert_eq!(code, Some(1), "{finals:?}");
    assert!(
        finals
            .join("\n")
            .contains("; the wallet check failed: mr-gui will not take deposits to this wallet"),
        "{finals:?}"
    );
    d.release();
    assert_eq!(std::fs::read(d.closing_out()).expect("I9"), first);
}

/// §T8, §T10.3 (r3 I-4): the run ends under the open quit overlay; I9 is written, the
/// overlay is redrawn with `passed`.
#[test]
fn ms_w1t_run_ends_under_quit() {
    let mut d = s29_waiting(None, true);
    found(&mut d, &c_card());
    d.keys(b"\r");
    d.keys(b"\x11");
    d.release();
    assert!(has(&d, "The wallet check passed"), "{}", d.rows_text());
    assert!(!has(&d, "the check now running stops"), "{}", d.rows_text());
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
    d.keys(b"n");
    to_end(&mut d, ST_END_05);
    assert!(!marked_eq(&d), "{:?}", list(&d));
}

/// §T10.2, §T10.3 (r3 I-4; W1T Q9): no poll in flight; the newer I8 is found after the run.
#[test]
fn ms_w1t_no_poll_during_run() {
    let mut d = s29_waiting(Some("b"), true);
    found(&mut d, &c_card_pass("a"));
    let first = std::fs::read(d.closing_in()).expect("the first I8");
    d.keys(b"\r");
    put_atomic(&d, &c_card_pass("b"));
    d.advance(1500);
    assert_eq!(
        body_text(&d).matches(&norm(ST_W_04)).count(),
        1,
        "{}",
        d.rows_text()
    );
    d.release();
    in_order_body(
        &d,
        &[
            ST_W_08_C.to_owned(),
            ST_CL_06.to_owned(),
            ST_CL_04.to_owned(),
            ST_W_07.to_owned(),
        ],
    );
    assert!(d.closing_in().exists(), "the new I8 is gone");
    // The spec row: the new file is not the one read, so nothing is renamed.
    assert!(!failed_path(&d).exists(), "the new I8 was renamed");
    assert_ne!(
        std::fs::read(d.closing_in()).expect("the new I8"),
        first,
        "the first I8 is still at the closing-in path"
    );
    d.advance(1000);
    assert!(has(&d, &st_w_09(&d.closing_in())), "{}", d.rows_text());
    d.keys(b"\r");
    d.release();
    to_end(&mut d, ST_END_05);
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
}

/// §T5.3, §T10.2, §T10.3 (W1T Q6 … Q9, Q11): a fail, then a retry that passes.
#[test]
fn ms_w1t_fail_then_retry() {
    let mut d = s29_waiting(Some("b"), false);
    found(&mut d, &c_card_pass("a"));
    assert!(!has(&d, ST_W_04), "a run before Enter");
    d.keys(b"\r");
    in_order_body(
        &d,
        &[
            ST_W_04.to_owned(),
            ST_CL_06.to_owned(),
            ST_CL_04.to_owned(),
            ST_W_07.to_owned(),
        ],
    );
    assert!(has(&d, ST_W_08_C), "{}", d.rows_text());
    let first = std::fs::read(failed_path(&d)).expect("the first I8 at .failed");
    assert!(!d.closing_in().exists());
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&d.closing_in())),
        "{}",
        d.rows_text()
    );
    assert_eq!(d.key_line(), ST_T_08, "{}", d.rows_text());
    assert!(!marked_eq(&d), "{:?}", list(&d));
    d.advance(1000);
    found(&mut d, &c_card_pass("b"));
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    assert!(
        !has(&d, ST_W_08_C),
        "the first run's lines kept:\n{}",
        d.rows_text()
    );
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
    assert_eq!(std::fs::read(failed_path(&d)).expect(".failed"), first);
    assert!(!marked_eq(&d), "{:?}", list(&d));
    d.esc();
    let to = row_of(&d, "Plate seed C", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(!has(&d, "SUCCESS!"), "{}", d.rows_text());
    assert!(
        has(&d, "make plate \"SEED C\" now") || has(&d, "plate"),
        "{}",
        d.rows_text()
    );
}

/// §T10.3, §T9.5 (W1T Q10): a pass shown at once on `End`; ST-END-10 names the skipped plate.
#[test]
fn ms_w1t_success_screen_plate_skipped() {
    let mut d = c_driver();
    d.size(80, 100);
    d.rng(seam_b);
    d.walk_lines(
        "no passphrase: seed C has none",
        &["", "3", C_COINS, "", "", ""],
    );
    d.enter_until(PL_01, 4);
    let mut lines: Vec<&str> = PLATES_ANSWERS.to_vec();
    let wrong = C_WORDS.replacen("swear", "swim", 1);
    lines.extend(["", "", "y", &wrong, "", "s", "plate SEED C is not checked"]);
    d.walk_lines(HB_SCREEN, &lines);
    d.keys(b"\r");
    found(&mut d, &c_card());
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    assert!(
        has(
            &d,
            "Next: in mr-gui, finish the Refugium wallet and run its other checks before any deposit; check seed C's plate \"SEED C\" before anything else, as mr-gui lists it, and keep it until then (its check was skipped)"
        ),
        "{}",
        d.rows_text()
    );
    d.keys(b"\r");
    let (finals, code) = d.finals();
    assert_eq!(code, Some(0), "{finals:?}");
    let all = finals.join("\n");
    assert!(
        all.contains("(2) keep every plate (steel or paper) that passed its check, each in its own safe place; check seed C's plate \"SEED C\" before anything else"),
        "{all}"
    );
    assert!(
        all.contains(", but only once every skipped plate check has passed"),
        "{all}"
    );
}

const ROOT_PP: &str = "r";

fn root_e_pass_lines() -> Vec<String> {
    let sd = |j: u32, pp: &str, name: &str| {
        format!(
            "  seat @{j}: proved: its key is made from the words{pp} of {name}, grown from root 1"
        )
    };
    vec![
        sd(0, " and the passphrase", "Seed B (alice, creator)"),
        sd(1, " and the passphrase", "Seed E (alice-emergency, creator)"),
        sd(2, "", "Seed D (carol, heir)"),
        sd(3, "", "Seed F (bob-emergency, creator)"),
        "  Root 1 (alice, creator): fills no seat itself; seats @0, @1, @2, @3 above are proved from seeds this sitting grew from its words and its passphrase".to_owned(),
    ]
}

/// §T9.5 (W1T Q10): a pass shows the success screen at once (no Enter, no ST-CL-03, no
/// ST-UI-01, no ST-END-01); line mode says ST-CL-03 and the same lines.
#[test]
fn ms_w1t_success_screen() {
    let mut d = Driver::new_in("plan-root-e.txt", false);
    d.closing();
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    d.rng(seam_b);
    d.size(80, 100);
    root_e_walk(&mut d, ROOT_PP);
    d.keys(b"\r");
    found(&mut d, &(mint_root_e(ROOT_PP, false).0, Vec::new()));
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    // (ST-END-05 in reverse video: no plan step builds it; see the report's STOP-S29-B.)
    let mut order = vec![ST_END_05.to_owned()];
    order.extend(root_e_pass_lines());
    order.push(
        "Next: in mr-gui, finish the Refugium wallet and run its other checks before any deposit"
            .to_owned(),
    );
    order.push("Press Enter to wipe your secrets from memory and end.".to_owned());
    to_end(&mut d, ST_END_05);
    in_order_body(&d, &order);
    let t = body_text(&d);
    assert!(!t.contains("not proved here"), "ST-END-13:\n{t}");
    assert!(!t.contains("check seed"), "an <unchecked>:\n{t}");
    assert!(!t.contains("the sitting is done"), "ST-END-01:\n{t}");
    assert!(!t.contains(&norm(ST_CL_03)) && !t.contains(ST_UI_01), "{t}");
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
    assert_eq!(d.finals().1, None, "the session ended without Enter");
    d.keys(b"\r");
    let (finals, code) = d.finals();
    assert_eq!(code, Some(0), "{finals:?}");
    assert!(
        finals.join("\n").contains(&st_end_02(NEXT_PASSED)),
        "{finals:?}"
    );
    drop(d);
    // Line mode.
    let mut table = root_e_table(ROOT_PP);
    table.push(("wallet check, before any deposit", vec![String::new()]));
    table.push(("Press Enter to end", vec![String::new()]));
    let put = |hb: &Path, cin: &Path| {
        put_i8(hb, cin, &mint_root_e(ROOT_PP, false).0, &[]);
    };
    let (lines, code, i9) = line_wide_check("plan-root-e.txt", &[], &table, &put, seam_b);
    let all = lines.join("\n");
    assert_eq!(code, 0, "{all}");
    assert!(i9, "no I9");
    let mut order = vec![ST_CL_03.to_owned(), ST_END_05.to_owned()];
    order.extend(root_e_pass_lines());
    order.push(
        "Next: in mr-gui, finish the Refugium wallet and run its other checks before any deposit"
            .to_owned(),
    );
    order.push("Press Enter to wipe your secrets from memory and end.".to_owned());
    let mut from = 0;
    for n in &order {
        let at = all[from..]
            .find(n.as_str())
            .unwrap_or_else(|| panic!("{n:?} not in order after {from}:\n{all}"));
        from += at + n.len();
    }
    assert!(!all.contains("not proved here"), "ST-END-13:\n{all}");
}

/// §T10.2 step 1 (secret defect w1t-s5): the card form's `seed <n> read as <language>: <words>`
/// lines are dropped at receipt: no seed's words reach the waiting screen (TUI) or stderr (line
/// mode), while the other lines of the check stay.
#[test]
fn ms_w1t_wide_check_no_seed_words() {
    let mut d = Driver::new_in("plan-root-e.txt", false);
    d.closing();
    let p = swaps_file(&d, "swaps", SWAPS_HEADER);
    d.swaps(&p);
    d.rng(seam_b);
    d.size(80, 100);
    root_e_walk(&mut d, ROOT_PP);
    d.keys(b"\r");
    found(&mut d, &(mint_root_e(ROOT_PP, false).0, Vec::new()));
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    let t = body_text(&d);
    assert!(
        t.contains("seat @0: proved"),
        "the check's other lines stay:\n{t}"
    );
    assert!(
        !t.contains("read as"),
        "a `seed <n> read as` line on the screen:\n{t}"
    );
    drop(d);
    // A failed run keeps its lines on the waiting screen: the same.
    let mut d = s29_waiting(Some("b"), false);
    found(&mut d, &c_card_pass("a"));
    d.keys(b"\r");
    in_order_body(&d, &[ST_W_08_C.to_owned(), ST_W_07.to_owned()]);
    let t = body_text(&d);
    assert!(
        !t.contains("read as"),
        "a `seed <n> read as` line on the waiting screen:\n{t}"
    );
    drop(d);
    let mut table = root_e_table(ROOT_PP);
    table.push(("wallet check, before any deposit", vec![String::new()]));
    table.push(("Press Enter to end", vec![String::new()]));
    let put = |hb: &Path, cin: &Path| {
        put_i8(hb, cin, &mint_root_e(ROOT_PP, false).0, &[]);
    };
    let (lines, code, _) = line_wide_check("plan-root-e.txt", &[], &table, &put, seam_b);
    let all = lines.join("\n");
    assert_eq!(code, 0, "{all}");
    let at = lines
        .iter()
        .position(|l| l.starts_with("Refugium wallet file read"))
        .unwrap_or_else(|| panic!("no ST-W-05:\n{all}"));
    let after = lines[at..].join("\n");
    assert!(after.contains("seat @0: proved"), "{after}");
    assert!(
        !after.contains("read as"),
        "a `seed <n> read as` line said:\n{after}"
    );
}

/// plan-full's `mr create` as mr-gui makes it from the hand-back at `hb` (the tests' copy of
/// tests/closing.rs's `mr_create_seats`, five seats): the I8's `arg` words by its parentage line.
fn full_card_args(hb: &Path, hot_seat: bool) -> Vec<String> {
    use mr_codec::sitting::handback;
    use std::io::Write;
    let h = handback::parse(&std::fs::read(hb).expect("the hand-back")).expect("parse");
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
    let mut map: Vec<String> = seats.iter().map(|(_, l, _)| l.to_string()).collect();
    let n = seats.len();
    let list = (0..n)
        .map(|j| format!("@{j}"))
        .collect::<Vec<_>>()
        .join(",");
    let template = if hot_seat {
        // The hot seat lies in a branch (hot-seat test, rule 2): `mr create` refuses it in the root unit.
        map.push("hot".to_owned());
        format!("wsh(or_d(multi(3,{list}),and_v(v:pkh(@{n}),older(144))))")
    } else {
        format!("wsh(sortedmulti(3,{list}))")
    };
    let mut a: Vec<String> = [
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
        hb.to_str().expect("utf-8"),
        "--root-first-card",
        "--same-seed",
        "--keys",
    ]
    .iter()
    .map(|x| (*x).to_owned())
    .collect();
    for (j, _, r) in &seats {
        a.push(format!("@{j}={r}"));
    }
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
    if hot_seat {
        a.push("--hot".into());
        a.push(format!("@{n}"));
    }
    for x in [
        "--hot-child",
        &format!("{}:{}", hot.letter, hot.words),
        "--first-hot-child",
        &hot.letter.to_string(),
        "--hot-record",
        &format!("{}/{}/{}={}", hot.letter, hot.words, hot.index, hot.word1),
        "--hot-key",
    ] {
        a.push(x.to_owned());
    }
    a.extend(hot.keys.iter().map(|k| {
        let (origin, xpub) = k.split_once(']').expect("a record");
        format!("{}]{xpub}", origin.replace('h', "'"))
    }));
    for x in [
        "--hot-parent-passphrase",
        if hot.parent_passphrase { "yes" } else { "no" },
        "--hot-parent-fp",
        &parent.fingerprint,
    ] {
        a.push(x.to_owned());
    }
    let mut child = std::process::Command::new(mr_bin())
        .args(&a)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn mr");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"Alice's phone\n")
        .expect("stdin");
    let o = child.wait_with_output().expect("mr create");
    let created = format!(
        "{}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.status.success(), "mr create failed:\n{created}");
    let line = created
        .lines()
        .find(|l| l.contains("'s parentage with seed "))
        .unwrap_or_else(|| panic!("no parentage step:\n{created}"));
    let cmd = line.split('`').nth(1).expect("the command");
    let (mut words, mut w, mut quoted) = (Vec::new(), String::new(), false);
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
    let mut recs: Vec<(u32, String)> = seats.iter().map(|(j, _, r)| (*j, r.clone())).collect();
    recs.sort();
    let mut v = Vec::new();
    for w in &words[2..] {
        if w == "MR1_CARD" {
            v.extend(card.iter().cloned());
        } else if let Some(n) = w.strip_prefix("KEY_") {
            let n: usize = n.parse().expect("a number");
            v.push(recs[n - 1].1.clone());
        } else {
            v.push(w.clone());
        }
    }
    v
}

/// The I8 of base `ms_sit_closing_ready_pass` (`card` lines and `arg` words), written as mr-gui does.
fn put_full_i8(hb: &Path, cin: &Path, args: &[String]) {
    use mr_codec::sitting::{closing, handback};
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let bytes = std::fs::read(hb).expect("the hand-back");
    let h = handback::parse(&bytes).expect("parse");
    let mut sha = String::new();
    for b in Sha256::digest(&bytes) {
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
    std::fs::write(cin, closing::write_i8(&i8)).expect("write I8");
}

/// §T9.3, §T10.2, §T10.3 (W1T Q4, Q7): the waiting screen goes on by itself to ST-W-09; only
/// Enter runs the check; a hot plan's run and its success screen with form (e).
#[test]
fn ms_w1t_waiting_goes_on() {
    let mut d = c_driver_plan("plan-full.txt");
    d.size(80, 100);
    d.rng(seam_b);
    super::bk::auto_to(&mut d, |d| has(d, HB_SCREEN));
    d.keys(b"\r");
    let (hb, cin) = (d.hand_back(), d.closing_in());
    assert!(has(&d, &st_hb_w4(&hb)), "{}", d.rows_text());
    assert!(
        has(&d, ST_W_02) && has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    let args = full_card_args(&hb, false);
    put_full_i8(&hb, &cin, &args);
    d.advance(1000);
    d.advance(2000);
    assert!(has(&d, &st_w_09(&cin)), "{}", d.rows_text());
    assert!(
        !has(&d, ST_W_02) && !has(&d, &st_w_03(&cin)),
        "{}",
        d.rows_text()
    );
    assert_eq!(d.key_line(), ST_T_15, "{}", d.rows_text());
    assert!(!has(&d, ST_W_04), "a run without Enter:\n{}", d.rows_text());
    assert!(!d.closing_out().exists(), "an I9 before Enter");
    // The run's own lines (ST-W-04 to ST-CL-06) are replaced by `End`'s success screen on a
    // pass: whether they stay above it is not decided (the report's STOP-S29-C), so only the
    // success screen is read here.
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    in_order_body(
        &d,
        &[
            ST_END_05.to_owned(),
            "  the phone wallet seed: proved: it is seed B's BIP-85 child, as the wallet card records it".to_owned(),
        ],
    );
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
}

/// §T9.5 item 2, ST-END-07 (b) (STOP-S29-A ruled, option a): plan-full-hot-seat.txt, whose
/// `hot-seat @5` the card fills in a branch; form (b), then (d), then (e).
#[test]
fn ms_w1t_x_success_hot_seat() {
    let mut d = c_driver_plan("plan-full-hot-seat.txt");
    d.size(80, 100);
    d.rng(seam_b);
    super::bk::auto_to(&mut d, |d| has(d, HB_SCREEN));
    d.keys(b"\r");
    let (hb, cin) = (d.hand_back(), d.closing_in());
    let hbt = std::fs::read_to_string(&hb).expect("hand-back");
    assert!(hbt.contains("hot-seat @5"), "{hbt}");
    put_full_i8(&hb, &cin, &full_card_args(&hb, true));
    d.advance(1000);
    assert!(has(&d, &st_w_09(&cin)), "{}", d.rows_text());
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
    let seat5 = "  seat @5: proved: its key is made from the words of the phone wallet seed";
    assert_eq!(
        body_text(&d).matches(&norm(seat5)).count(),
        1,
        "{}",
        d.rows_text()
    );
    in_order_body(
        &d,
        &[
            "  seat @4: proved: its key is made from the words".to_owned(),
            seat5.to_owned(),
            "  Root 1 (alice, creator): fills no seat itself; seats @0, @2, @3 above are proved from seeds this sitting grew from its words".to_owned(),
            "  the phone wallet seed: proved: it is seed B's BIP-85 child, as the wallet card records it".to_owned(),
        ],
    );
    assert!(
        !body_text(&d).contains("not proved here"),
        "ST-END-13:\n{}",
        d.rows_text()
    );
    assert!(i9(&d).contains("result pass"), "{}", i9(&d));
}

/// §T5.3, §T7.3, §T7.4 (W1T Q11, Q11b): a change after a pass costs ST-BK-04 then
/// ST-BK-07; `n` renames nothing; `y` renames the I9, the I8 and the hand-back.
#[test]
fn ms_w1t_back_after_pass() {
    let mut d = s29_waiting(None, false);
    found(&mut d, &c_card());
    d.keys(b"\r");
    assert!(i9(&d).contains("result pass"), "{}", d.rows_text());
    let (hb, cin, cout) = (d.hand_back(), d.closing_in(), d.closing_out());
    let (hb_r, cin_r, cout_r) = (
        hb.with_file_name("hb.replaced-1"),
        cin.with_file_name("closing-in.txt.replaced-1"),
        cout.with_file_name("closing-out.txt.replaced-1"),
    );
    d.esc();
    assert!(!marked_eq(&d), "{:?}", list(&d));
    let to = row_of(&d, "  passphrase", 0);
    d.choose(to);
    d.keys(b"\r");
    assert!(
        !has(&d, "take the new answer for"),
        "an overlay on going back:\n{}",
        d.rows_text()
    );
    let change = |d: &mut Driver| {
        d.keys(b"c");
        d.keys(b"d\r");
        d.keys(b"d\r");
    };
    change(&mut d);
    assert!(
        has(
            &d,
            "take the new answer for Seed C, passphrase, in place of the one kept from before? That costs:"
        ),
        "no ST-BK-01:\n{}",
        d.rows_text()
    );
    let bk04 = format!(
        "- the hand-back {0} is already written: mr-sitting renames it {0}.replaced-1 now, so that mr-gui cannot use it by mistake, and writes a new one when you press Enter at the Hand-back step. mr-gui reads the new one by itself: look the keys over there and press Mint again",
        hb.display()
    );
    let bk07 = "- the wallet check passed for the wallet as it was; this change makes that wallet wrong. mr-sitting marks the passed result as replaced, mr-gui stops taking deposits to that wallet, and you press Mint again and verify again";
    in_order_body(
        &d,
        &[
            "take the new answer for Seed C".to_owned(),
            bk04,
            bk07.to_owned(),
        ],
    );
    d.keys(b"n");
    assert!(hb.exists() && cin.exists() && cout.exists());
    assert!(!hb_r.exists() && !cin_r.exists() && !cout_r.exists());
    change(&mut d);
    d.keys(b"y");
    assert!(cout_r.exists() && i9_of(&cout_r).contains("result pass"));
    assert!(cin_r.exists() && hb_r.exists());
    assert!(!cout.exists() && !cin.exists() && !hb.exists());
    let l = list(&d);
    for row in ["Hand-back", "Wallet check", "End"] {
        let at = row_of(&d, row, 0);
        assert!(l[at].starts_with('!'), "{row} not marked !: {l:?}");
    }
}

fn i9_of(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

fn st_bk_04(hb: &Path, k: u32) -> String {
    format!(
        "- the hand-back {0} is already written: mr-sitting renames it {0}.replaced-{k} now, so that mr-gui cannot use it by mistake, and writes a new one when you press Enter at the Hand-back step. mr-gui reads the new one by itself: look the keys over there and press Mint again",
        hb.display()
    )
}

fn st_bk_05(cout: &Path) -> String {
    format!(
        "- the closing result {} (result fail) is for that hand-back: mr-sitting renames it {}.replaced-1 now",
        cout.display(),
        cout.display()
    )
}

const ST_BK_01_C_PASS: &str =
    "take the new answer for Seed C, passphrase, in place of the one kept from before? That costs:";

/// From a screen that shows the step list: go to row `label`, open it.
fn go_to(d: &mut Driver, label: &str) {
    let to = row_of(d, label, 0);
    d.choose(to);
    d.keys(b"\r");
}

/// Plate seed C's check, typed: `words`, skipped (ST-PL-09 `s`, ST-PL-10's sentence) iff `skip`.
fn plate_check(d: &mut Driver, words: &str, skip: bool, until: &str) {
    if skip {
        d.walk_lines(
            until,
            &["", "y", words, "", "s", "plate SEED C is not checked"],
        );
    } else {
        d.walk_lines(until, &["", "y", words]);
    }
}

fn hb_text(d: &Driver) -> String {
    std::fs::read_to_string(d.hand_back()).unwrap_or_default()
}

/// §T5.3, §T7.3, §T7.4, §T9.3 (W1T Q3, Q11): going back after the hand-back costs nothing; a
/// taken change renames the hand-back at `y` (`.replaced-1`, then `-2`), and the new one is
/// written at Enter on `Hand-back` (ST-HB-W3).
#[test]
fn ms_w1t_back_handback_replaced() {
    let mut d = c_driver();
    d.size(80, 100);
    to_hb(&mut d);
    d.keys(b"\r");
    let hb = d.hand_back();
    let (r1, r2) = (
        hb.with_file_name("hb.replaced-1"),
        hb.with_file_name("hb.replaced-2"),
    );
    d.keys(b"s");
    d.esc();
    go_to(&mut d, "Plate seed C");
    assert!(
        !has(&d, "take the new answer for"),
        "an overlay on going back:\n{}",
        d.rows_text()
    );
    let swap = C_WORDS.replacen("swear", "swim", 1);
    plate_check(&mut d, &swap, true, "in place of the one kept from before?");
    in_order_body(
        &d,
        &["take the new answer for".to_owned(), st_bk_04(&hb, 1)],
    );
    assert!(!has(&d, "result fail") && !has(&d, "the wallet check passed"));
    d.keys(b"y");
    assert!(r1.exists() && !hb.exists(), "no rename at y");
    d.walk_lines(HB_SCREEN, &[]);
    assert!(!hb.exists(), "a hand-back written on entering Hand-back");
    d.keys(b"\r");
    assert!(hb.exists(), "no new hand-back at Enter");
    let w3 = format!(
        "Hand-back written again: {}. The one before is now {}.replaced-1. In mr-gui, look the keys over and press Mint again; this screen then finds the wallet by itself.",
        hb.display(),
        hb.display()
    );
    assert!(has(&d, &w3), "no ST-HB-W3:\n{}", d.rows_text());
    assert!(hb_text(&d).contains("verified no"), "{}", hb_text(&d));
    d.keys(b"s");
    d.esc();
    go_to(&mut d, "Plate seed C");
    plate_check(
        &mut d,
        C_WORDS,
        false,
        "in place of the one kept from before?",
    );
    in_order_body(
        &d,
        &["take the new answer for".to_owned(), st_bk_04(&hb, 2)],
    );
    d.keys(b"y");
    assert!(r2.exists() && r1.exists() && !hb.exists());
    d.walk_lines(HB_SCREEN, &[]);
    d.keys(b"\r");
    assert!(hb_text(&d).contains("verified yes"), "{}", hb_text(&d));
}

/// §T7.4 (I-2): the hand-back rename fails after the I9's: the I9 is renamed back first
/// (ST-BK-06, nothing changed); with the undo failing too, ST-BK-06b names the stuck I9.
#[test]
fn ms_w1t_back_rename_fails_second() {
    for (undo_fails, by_esc) in [(false, false), (true, false), (true, true)] {
        let mut d = s29_waiting(Some("b"), false);
        found(&mut d, &c_card_pass("a"));
        d.keys(b"\r");
        let (hb, cout) = (d.hand_back(), d.closing_out());
        let cout_r = cout.with_file_name("closing-out.txt.replaced-1");
        let hb_r = hb.with_file_name("hb.replaced-1");
        assert!(i9(&d).contains("result fail"), "{}", i9(&d));
        d.esc();
        go_to(&mut d, "  passphrase");
        d.keys(b"c");
        d.keys(b"d\r");
        d.keys(b"d\r");
        assert!(has(&d, ST_BK_01_C_PASS), "no ST-BK-01:\n{}", d.rows_text());
        let to: Vec<&Path> = if undo_fails { vec![&cout] } else { vec![] };
        d.rename_paths(&[&hb], &to);
        d.keys(b"y");
        let st_bk_06 = format!("{} could not be renamed (", hb.display());
        let st_bk_06b = format!("{} could not be renamed (", hb.display());
        // STOP-S32-A ruling: ST-BK-06/06b replace the cost lines under ST-BK-01's question.
        assert!(
            has(&d, ST_BK_01_C_PASS),
            "ST-BK-01 gone:\n{}",
            d.rows_text()
        );
        for cost in [
            "is already written: mr-sitting renames it",
            "(result fail) is for that hand-back",
            "the wallet check passed for the wallet as it was",
        ] {
            assert!(
                !has(&d, cost),
                "cost line `{cost}` shows:\n{}",
                d.rows_text()
            );
        }
        if undo_fails {
            assert!(has(&d, &st_bk_06b), "no ST-BK-06b:\n{}", d.rows_text());
            assert!(
                has(&d, "these renames made before it could not be undone: "),
                "{}",
                d.rows_text()
            );
            // A long path is cut mid-word at the body's width: compare without spaces.
            let squeeze = |t: &str| t.split_whitespace().collect::<String>();
            let stuck = format!("{} is now {}.replaced-1 (", cout.display(), cout.display());
            assert!(
                squeeze(&body_text(&d)).contains(&squeeze(&stuck)),
                "{}",
                d.rows_text()
            );
            // STOP-S32-B ruling: ST-T-09 without its `y` part; Esc is `n`.
            assert!(
                d.key_line().contains("n or Esc: no") && !d.key_line().contains("y:"),
                "key line: {}",
                d.key_line()
            );
            d.keys(b"y");
            assert!(has(&d, "could not be undone"), "y was not ignored");
            if by_esc {
                d.esc();
            } else {
                d.keys(b"n");
            }
            assert!(!has(&d, "could not be undone"), "the overlay stayed");
            assert!(cout_r.exists() && !cout.exists() && hb.exists() && !hb_r.exists());
        } else {
            assert!(has(&d, &st_bk_06), "no ST-BK-06:\n{}", d.rows_text());
            assert!(
                has(
                    &d,
                    ": nothing is changed; fix the drive, then press y to try again, or n to keep the answer from before"
                ),
                "{}",
                d.rows_text()
            );
            assert!(!has(&d, "could not be undone"), "{}", d.rows_text());
            assert!(
                d.key_line().contains("y: yes"),
                "key line: {}",
                d.key_line()
            );
            assert!(cout.exists() && !cout_r.exists(), "the I9 not renamed back");
            assert!(hb.exists() && !hb_r.exists());
            d.keys(b"n");
        }
    }
}

/// §T6, §T7.3 (STOP-T3): going back and keeping every answer asks and writes nothing.
#[test]
fn ms_w1t_back_browse_free() {
    let mut d = c_driver();
    d.size(80, 100);
    to_hb(&mut d);
    d.keys(b"\r");
    let hb = d.hand_back();
    let before = (
        std::fs::read(&hb).expect("hb"),
        std::fs::metadata(&hb)
            .expect("meta")
            .modified()
            .expect("mtime"),
    );
    d.keys(b"s");
    d.esc();
    go_to(&mut d, "  random bits");
    d.keys(b"\r");
    d.esc();
    go_to(&mut d, "Plate seed C");
    plate_check(
        &mut d,
        C_WORDS,
        false,
        "Press Enter to write the hand-back for mr-gui.",
    );
    assert!(
        !has(&d, "in place of the one kept from before"),
        "{}",
        d.rows_text()
    );
    d.keys(b"\r");
    assert!(
        !hb.with_file_name("hb.replaced-1").exists(),
        "a .replaced-1 made"
    );
    let after = (
        std::fs::read(&hb).expect("hb"),
        std::fs::metadata(&hb)
            .expect("meta")
            .modified()
            .expect("mtime"),
    );
    assert!(before.0 == after.0, "the hand-back's bytes changed");
    assert!(
        before.1 == after.1,
        "the hand-back was written again (mtime)"
    );
}

/// §T10.3, §T9.3: returning to `Wallet check` after a pass polls nothing and runs nothing.
#[test]
fn ms_w1t_return_after_pass() {
    let mut d = s29_waiting(None, false);
    found(&mut d, &c_card());
    d.keys(b"\r");
    let (cin, cout) = (d.closing_in(), d.closing_out());
    let snap = |p: &Path| {
        (
            std::fs::read(p).expect("file"),
            std::fs::metadata(p)
                .expect("meta")
                .modified()
                .expect("mtime"),
        )
    };
    let (i9_before, i8_before) = (snap(&cout), snap(&cin));
    d.esc();
    go_to(&mut d, "Hand-back");
    d.advance(1000);
    assert!(
        has(&d, &st_hb_w4(&d.hand_back())),
        "no ST-HB-W4:\n{}",
        d.rows_text()
    );
    assert!(
        !has(&d, &st_w_09(&cin)),
        "ST-W-09 after a pass:\n{}",
        d.rows_text()
    );
    assert!(!has(&d, ST_W_04), "a run:\n{}", d.rows_text());
    assert_eq!(snap(&cout), i9_before);
    assert_eq!(snap(&cin), i8_before);
    d.keys(b"\r");
    to_end(&mut d, ST_END_05);
}

/// §T7.4, §T9.5 (W1T Q9, Q11): a change after a fail renames the hand-back and the failed I9
/// (ST-BK-04, ST-BK-05); the `.failed` I8 stays.
#[test]
fn ms_w1t_fail_then_change() {
    let mut d = s29_waiting(Some("b"), false);
    found(&mut d, &c_card_pass("a"));
    d.keys(b"\r");
    let (hb, cout) = (d.hand_back(), d.closing_out());
    let (hb_r, cout_r) = (
        hb.with_file_name("hb.replaced-1"),
        cout.with_file_name("closing-out.txt.replaced-1"),
    );
    let failed = std::fs::read(failed_path(&d)).expect(".failed");
    assert!(i9(&d).contains("result fail"), "{}", i9(&d));
    d.esc();
    go_to(&mut d, "  passphrase");
    d.keys(b"c");
    d.keys(b"d\r");
    d.keys(b"d\r");
    assert!(has(&d, ST_BK_01_C_PASS), "no ST-BK-01:\n{}", d.rows_text());
    in_order_body(&d, &[st_bk_04(&hb, 1), st_bk_05(&cout)]);
    d.keys(b"y");
    assert!(hb_r.exists() && cout_r.exists(), "no renames");
    assert!(!hb.exists() && !cout.exists());
    assert_eq!(std::fs::read(failed_path(&d)).expect(".failed"), failed);
    d.walk_lines(HB_SCREEN, &["", "", "", "y", C_WORDS, "", "d"]);
    d.keys(b"\r");
    let w3 = format!(
        "Hand-back written again: {}. The one before is now {}.replaced-1.",
        hb.display(),
        hb.display()
    );
    assert!(has(&d, &w3), "no ST-HB-W3:\n{}", d.rows_text());
    assert!(has(&d, ST_W_02) && has(&d, &st_w_03(&d.closing_in())));
    d.keys(b"s");
    to_end(
        &mut d,
        "Wallet check: skipped: make no deposit until it is done",
    );
    in_order_body(
        &d,
        &[
            "wallet check skipped: make no deposit until it is done.".to_owned(),
            "Wallet check: skipped: make no deposit until it is done".to_owned(),
        ],
    );
    assert!(!has(&d, "closing result"), "{}", d.rows_text());
    d.keys(b"\r");
    assert_eq!(d.finals().1, Some(0), "{:?}", d.finals());
}

/// §T10.2 (Brian 2026-11-19, P4 / I-1): the wallet check's worker thread cannot start
/// (a seam): the locks stay, the hand-back is as written, ST-W-12 shows on the Wallet
/// check screen, no I9 is written, and Enter tries the check again.
#[test]
fn ms_w1t_check_spawn_fails() {
    let mut d = s29_waiting(Some("a"), false);
    let hb_before = std::fs::read(d.hand_back()).expect("the hand-back");
    found(&mut d, &c_card_pass("a"));
    crate::session::FAIL_SPAWN.store(true, std::sync::atomic::Ordering::SeqCst);
    d.keys(b"\r");
    assert!(
        has(&d, "The wallet check did not run."),
        "no ST-W-12:\n{}",
        d.rows_text()
    );
    assert!(!has(&d, "internal error"), "{}", d.rows_text());
    // Brian 2026-11-19: Enter and quit only, no skip (the file is gone and found again).
    assert!(!d.key_line().contains("skip"), "key line: {}", d.key_line());
    std::fs::remove_file(d.closing_in()).expect("remove the I8");
    d.advance(1000);
    d.keys(b"s");
    assert!(
        !has(&d, "wallet check skipped"),
        "s skipped:\n{}",
        d.rows_text()
    );
    assert!(!d.key_line().contains("skip"), "key line: {}", d.key_line());
    put_atomic(&d, &c_card_pass("a"));
    d.advance(1000);
    assert_eq!(std::fs::read(d.hand_back()).expect("hb"), hb_before);
    assert!(!d.closing_out().exists(), "an I9 was written");
    assert!(d.rows_text().contains("Wallet check"), "{}", d.rows_text());
    crate::session::FAIL_SPAWN.store(false, std::sync::atomic::Ordering::SeqCst);
    d.advance(1000);
    d.keys(b"\r");
    assert!(i9(&d).contains("result pass"), "{}", d.rows_text());
    drop(d);
    spawn_fails_line_mode();
}

const ST_W_L2: &str = "press Enter to try the wallet check again, or type quit to stop:";

/// The line-mode legs of `ms_w1t_check_spawn_fails` (architect os-memlock M7/M8/I-2, 2026-11-19).
fn spawn_fails_line_mode() {
    use std::sync::atomic::Ordering::SeqCst;
    let put = |hb: &Path, cin: &Path| {
        let (cards, recs) = c_card_pass("");
        put_i8(hb, cin, &cards, &recs);
    };
    let base = || c_line_pre();
    // Leg 1: the seam on; at ST-W-L2 `skip`, then `QUIT`.
    let mut answers = base();
    answers.extend(["", "skip", "QUIT"].map(str::to_owned));
    HB_SNAPS.with(|s| s.borrow_mut().clear());
    crate::session::FAIL_SPAWN.store(true, SeqCst);
    let (lines, code, i9) = line_wide_check("plan-c.txt", &answers, &[], &put, seam_b);
    crate::session::FAIL_SPAWN.store(false, SeqCst);
    let all = lines.join("\n");
    let at12 = lines
        .iter()
        .position(|l| l == "The wallet check did not run.")
        .unwrap_or_else(|| panic!("no ST-W-12:\n{all}"));
    assert_eq!(lines[at12 + 1], ST_W_L2, "ST-W-L2 after ST-W-12:\n{all}");
    assert!(
        !lines[at12..].iter().any(|l| l.starts_with(ST_W_L1_PRE)),
        "ST-W-L1 after ST-W-12:\n{all}"
    );
    let l2s = lines[at12..].iter().filter(|l| *l == ST_W_L2).count();
    assert!(l2s >= 2, "ST-W-L2 again after `skip` ({l2s}):\n{all}");
    assert!(
        !all.contains("wallet check skipped") && !all.contains("Wallet check: skipped"),
        "skip was taken:\n{all}"
    );
    assert_eq!(code, 1, "QUIT is the stop:\n{all}");
    assert!(!i9, "an I9");
    let snaps = HB_SNAPS.with(|s| s.borrow().clone());
    assert!(
        snaps.len() >= 2 && snaps.first() == snaps.last(),
        "hand-back changed"
    );
    // Leg 2: the seam off before the empty line at ST-W-L2: the check runs and passes.
    let mut answers = base();
    answers.extend(["", SEAM_OFF].map(str::to_owned));
    answers.extend(c_line_post(&PLATES_ANSWERS));
    crate::session::FAIL_SPAWN.store(true, SeqCst);
    let (lines, code, i9) = line_wide_check("plan-c.txt", &answers, &[], &put, seam_b);
    crate::session::FAIL_SPAWN.store(false, SeqCst);
    let all = lines.join("\n");
    let at12 = lines
        .iter()
        .position(|l| l == "The wallet check did not run.")
        .unwrap_or_else(|| panic!("no ST-W-12:\n{all}"));
    assert_eq!(lines[at12 + 1], ST_W_L2, "ST-W-L2:\n{all}");
    assert!(i9, "no I9:\n{all}");
    assert_eq!(code, 0, "{all}");
}
