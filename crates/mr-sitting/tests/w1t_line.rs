//! W1T line-mode rows (`ms_w1t_*` that run the real `mr-sitting` binary in line mode).

use crate::common;
use crate::sit_hot::{full_found_for_w1t, hand_back_text};

/// §T11.1: I2's `hot` line ends with the child's letter, and no token of I2 but the
/// first of its line is a BIP-39 English word.
#[test]
fn ms_w1t_hot_line_letter() {
    let (s, child) = full_found_for_w1t();
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let text = hand_back_text(&s);
    let line = text
        .lines()
        .find(|l| l.starts_with("hot "))
        .expect("a hot line");
    let c = char::from(b'A' + child.letter());
    assert!(
        line.ends_with(&format!(" {c}")) && line.split(' ').count() == 5,
        "{line}"
    );
    let en = mr_codec::seeds::SeedLanguage::English.words();
    for l in text.lines() {
        for tok in l.split(' ').skip(1) {
            assert!(!en.contains(&tok), "a word of the English list in I2: {l}");
        }
    }
    let _ = common::fixture("plan-full.txt");
}

const ST_PW_01: &str = "plates password. The SeedHammer cuts this sitting's seed plates on steel from a sealed payload, encrypted with this password: you type its words on the SeedHammer to open it. The password is words from the BIP-39 English list, drawn at random: you do not choose them, and you will write them down. It is not a seed passphrase and goes on no plate. mr-sitting erases the payload from the SeedHammer before the sitting ends; then destroy the paper. How many words, from 6 to 12? More words are stronger. Press Enter for 6, or type 6 to 12:";
const ST_PW_02: &str = "type a number from 6 to 12, or press Enter for 6";

/// The letter-C session's answers up to the `Plates password` row (after the wallet check, K3),
/// then `rest`.
fn to_pw(rest: &[&str]) -> common::Sat {
    let mut v: Vec<String> = common::c_to_wallet();
    v.extend(rest.iter().map(|s| (*s).to_owned()));
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    common::sit_plan("plan-c.txt", &common::script(&refs))
}

/// The words of the screen ST-PW-06 opens, from the lines said.
fn pw_words(lines: &[String]) -> Vec<String> {
    let at = lines
        .iter()
        .position(|l| l.starts_with("plates password, "))
        .expect("ST-PW-06");
    let mut out = Vec::new();
    for l in &lines[at + 1..] {
        if l == "press Enter to go on" {
            break;
        }
        let t: Vec<&str> = l.split_whitespace().collect();
        for pair in t.chunks(2) {
            if let [n, w] = pair {
                if n.parse::<usize>().is_ok() {
                    out.push((*w).to_owned());
                }
            }
        }
    }
    out
}

/// §T9.2 step 1: a count of 5, 13, `06` or `x` is ST-PW-02 then ST-PW-01 again; empty
/// is 6; plan leg L3: ` 7 ` is 7.
#[test]
fn ms_w1t_plates_count() {
    let s = to_pw(&["5", "13", "06", "x", ""]);
    let l = common::lines(&s.run);
    let at = l.iter().position(|x| x == ST_PW_01).expect("ST-PW-01");
    let want: Vec<&str> = vec![
        ST_PW_01, ST_PW_02, ST_PW_01, ST_PW_02, ST_PW_01, ST_PW_02, ST_PW_01, ST_PW_02, ST_PW_01,
    ];
    let have: Vec<&str> = l[at..at + 9].iter().map(String::as_str).collect();
    assert_eq!(have, want, "{l:?}");
    assert_eq!(
        l[at + 9],
        "how are the 6 words drawn? 0 this computer's random source (selected); 1 dice, hand-checkable; 2 dice, hashed; 3 coin flips; 4 Entropia pills. Press Enter for 0, or type 1, 2, 3 or 4:"
    );
    let s = to_pw(&[" 7 "]);
    let l = common::lines(&s.run);
    let at = l.iter().position(|x| x == ST_PW_01).expect("ST-PW-01");
    assert!(
        l[at + 1].starts_with("how are the 7 words drawn? 0 this"),
        "{l:?}"
    );
}

/// §T9.2 step 3, coins: the 65-flip refusal, base Q9's refusal, then PW6.
#[test]
fn ms_w1t_plates_source_coins() {
    let mixed = "H".repeat(66);
    let s = to_pw(&[
        "",
        "3",
        &"H".repeat(65),
        "",
        &mixed,
        "",
        common::PW_FLIPS,
        "",
    ]);
    let l = common::lines(&s.run);
    assert!(
        l.iter().any(|x| x.contains("type your 66 coin flips")),
        "{l:?}"
    );
    assert!(
        l.iter()
            .any(|x| x == "coins: give exactly 66 flips (H/T), you gave 65"),
        "{l:?}"
    );
    assert!(
        l.iter().any(
            |x| x == "every source gives mixed bits: this input is a test pattern or a mistake"
        ),
        "{l:?}"
    );
    assert_eq!(pw_words(&l).join(" "), common::PW6, "{l:?}");
}

/// §T9.2 step 3, dice hashed: 25 rolls is refused (at least 26), then 27 give the words.
#[test]
fn ms_w1t_plates_source_dice_hashed() {
    let s = to_pw(&[
        "",
        "2",
        &"6".repeat(25),
        "",
        "623651134332156664621114441",
        "",
    ]);
    let l = common::lines(&s.run);
    assert!(
        l.iter().any(|x| x.contains("at least 26, 27 recommended")),
        "{l:?}"
    );
    assert!(
        l.iter()
            .any(|x| x == "dice: at least 26 rolls, you gave 25"),
        "{l:?}"
    );
    assert_eq!(
        pw_words(&l).join(" "),
        "coyote exercise alter magnet vivid icon",
        "{l:?}"
    );
}

/// §T9.2 step 3, pills: TOSS_RULE with `6 draws`, ST-PW-05, the count and the word
/// refusals (never echoing the draw), base Q9's, then PW6.
#[test]
fn ms_w1t_plates_source_pills() {
    let s = to_pw(&[
        "",
        "4",
        "huge eye agree please holiday",
        "",
        "huge eye agree please holiday cottonx",
        "",
        "huge huge huge huge huge huge",
        "",
        common::PW6,
        "",
    ]);
    let l = common::lines(&s.run);
    let toss = l
        .iter()
        .position(|x| {
            x.starts_with("ONE DRAW = ONE PILL TOSSED") && x.ends_with("put the pill back; 6 draws")
        })
        .unwrap_or_else(|| panic!("{l:?}"));
    assert!(l[toss + 1].contains("type the 6 words"), "{l:?}");
    assert!(
        l.iter()
            .any(|x| x == "pills: give exactly 6 draws, you gave 5"),
        "{l:?}"
    );
    assert!(
        l.iter()
            .any(|x| x == "pills: draw 6 is not a word of the BIP-39 English list"),
        "{l:?}"
    );
    assert!(!l.iter().any(|x| x.contains("cottonx")), "{l:?}");
    assert!(
        l.iter().any(
            |x| x == "every source gives mixed bits: this input is a test pattern or a mistake"
        ),
        "{l:?}"
    );
    assert_eq!(pw_words(&l).join(" "), common::PW6, "{l:?}");
}

/// §T14, §T9.2, S3 K3: the end of input at ST-PW-01 (after the wallet check) is ST-END-04, exit 1,
/// the RAM folder wiped.
#[test]
fn ms_w1t_line_plates_password_eof() {
    let s = to_pw(&[]);
    let l = common::lines(&s.run);
    assert_eq!(s.run.code, 1, "{:?}", s.run);
    assert_eq!(
        l.last().map(String::as_str),
        Some(common::st_end_04_no_check(&s.hb.display().to_string()).as_str()),
        "{l:?}"
    );
    assert!(l.iter().any(|x| x == ST_PW_01), "{l:?}");
    assert!(
        !s.rt.0.join("refugium-sitting").exists(),
        "the RAM folder is wiped"
    );
}

/// ST-G-E01 … ST-G-E21, one per line, as the spec's table gives them.
fn glossary_entries() -> Vec<String> {
    std::fs::read_to_string(common::fixture("glossary-entries.txt"))
        .expect("glossary-entries.txt")
        .lines()
        .map(str::to_owned)
        .collect()
}

const ST_G_01: &str =
    "mr-sitting glossary: each term and what it means (mr-sitting glossary <term> shows one):";

/// §T13.1: every entry in order after ST-G-01, exit 0, none of the hardening, network or
/// logging texts; the printed `mr-sitting glossary card` prints ST-G-E01 alone.
#[test]
fn ms_w1t_glossary_all() {
    let entries = glossary_entries();
    assert_eq!(entries.len(), 22);
    let r = common::sitting(&["glossary"], "");
    assert_eq!(r.code, 0, "{r:?}");
    let mut want = vec![ST_G_01.to_owned()];
    want.extend(entries.iter().cloned());
    let got: Vec<String> = r.out.lines().map(str::to_owned).collect();
    assert_eq!(got, want, "{r:?}");
    assert_eq!(r.err, "", "no ST-HARD, ST-NET or ST-LOG text: {r:?}");
    // The printed form of ST-G-01 with `<term>` = `card`.
    let one = common::sitting(&["glossary", "card"], "");
    assert_eq!(one.code, 0, "{one:?}");
    assert_eq!(one.out, format!("{}\n", entries[0]), "{one:?}");
}

/// §T13.1: one entry alone; case folded, a space read as `-`, words joined by a space.
#[test]
fn ms_w1t_glossary_one() {
    let entries = glossary_entries();
    for (args, at) in [
        (vec!["glossary", "Phone Wallet"], 15),
        (vec!["glossary", "MS1"], 12),
        (vec!["glossary", "phone", "wallet"], 15),
        (vec!["glossary", "BOOTSEL"], 21),
    ] {
        let r = common::sitting(&args, "");
        assert_eq!(r.code, 0, "{args:?}: {r:?}");
        assert_eq!(r.out, format!("{}\n", entries[at]), "{args:?}: {r:?}");
        assert_eq!(r.err, "", "{args:?}: {r:?}");
    }
}

/// §T13.1: an unknown term is ST-G-02 on stderr naming it, exit 2, nothing on stdout.
#[test]
fn ms_w1t_glossary_unknown() {
    let r = common::sitting(&["glossary", "gloss"], "");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(r.out, "", "{r:?}");
    assert_eq!(
        r.err_text(),
        "mr-sitting: there is no glossary entry gloss: mr-sitting glossary lists them\n",
        "{r:?}"
    );
}

pub(crate) const ST_W_L1: &str = "wallet check, before any deposit: in mr-gui, look the keys over and press Mint; when mr-gui says the Refugium wallet file is written, press Enter here to verify it, or type skip to check later:";
pub(crate) const ST_CL_02_PRE: &str = r#"wallet check skipped: make no deposit until it is done. With the wallet card (its mr1 strings), mr-gui lists the checks to run before any deposit: run them on an offline computer that has mr, typing each seed's words from its plate"#;
const ST_CL_02_POST: &str = r#"; a seed with a passphrase is checked as that list says for it (mr verify's wallet card check takes no passphrase: its holder loads the seed with its passphrase on their Coldcard, checks the fingerprint on the Coldcard's main screen, then, from mr-gui, registers this Refugium wallet on the Coldcard with its Skip Checks setting off), never by typing the seed without its passphrase"#;

/// ST-CL-02 with `<regrow>` = `regrow`.
pub(crate) fn st_cl_02(regrow: &str) -> String {
    format!("{ST_CL_02_PRE}{regrow}{ST_CL_02_POST}")
}

/// plan-c's answers up to the end of the hand-back (no `skip`, nothing after it).
fn c_to_wallet_check() -> String {
    let mut v = common::c_to_wallet();
    assert_eq!(v.pop().as_deref(), Some("skip"));
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    common::script(&refs)
}

/// What a sitting says after the wallet check's last answer, S3 K3 (the plates password row, a
/// declined Steel row, the end), as one script.
fn after_wallet() -> String {
    common::script(&common::AFTER_WALLET)
}

/// Sends the answers `a` at ST-W-L1, the last of which is the end's Enter: that Enter is
/// replaced by what follows the wallet check (S3 K3).
fn send_to_end(live: &mut common::Live, a: &[&str]) {
    for x in &a[..a.len() - 1] {
        live.send(x);
    }
    for x in common::AFTER_WALLET {
        live.send(x);
    }
}

/// §T10.3: closing flags are legal for any plan (ST-START-09 is withdrawn): plan-c with
/// `--closing-in` and `--closing-out` runs, and the empty line at ST-W-L1 reads the given path.
#[test]
fn ms_w1t_closing_flags_any_plan() {
    let rt = common::RuntimeDir::new();
    let dir = rt.0.join("d");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let (hb, cin, cout) = (dir.join("hb"), dir.join("in.txt"), dir.join("out.txt"));
    std::fs::write(&cin, "not an I8\n").expect("write");
    let plan = common::fixture("plan-c.txt");
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
            "--closing-in",
            cin.to_str().expect("utf-8"),
            "--closing-out",
            cout.to_str().expect("utf-8"),
        ],
        &format!("{}\nskip\n{}", c_to_wallet_check(), after_wallet()),
        &common::Opts::wrapped(&rt.0),
    );
    let l = r.err_lines();
    assert!(
        !l.iter()
            .any(|x| x.contains("are for a plan with a phone wallet")),
        "ST-START-09: {r:?}"
    );
    let want = format!("the closing file {} cannot be used: ", cin.display());
    assert!(
        l.iter().any(|x| x.starts_with(&want)),
        "ST-CI-01 on the given path: {r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}

/// §T10.3: with no closing flags the session runs (no ST-START-08) and waits on
/// `<hand-back folder>/refugium-closing-in-<plan-id>.txt`; an existing default closing-out
/// file is ST-START-07 naming it, exit 2.
#[test]
fn ms_w1t_closing_default_paths() {
    let rt = common::RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-full.txt");
    let args = [
        "sit",
        "--plan",
        plan.to_str().expect("utf-8"),
        "--hand-back",
        hb.to_str().expect("utf-8"),
    ];
    let cin = rt.0.join("refugium-closing-in-3f9a0c1e.txt");
    let cout = rt.0.join("refugium-closing-out-3f9a0c1e.txt");
    let (_, child) = crate::sit_hot::full_child();
    let words = child.words_text();
    let mut live =
        common::Live::start(&common::sitting_bin(), &args, &common::Opts::wrapped(&rt.0));
    for l in crate::sit_hot::full_lines(&[], Some(words.as_str())) {
        live.send(&l);
    }
    live.wait_for("hand-back written: ", 1);
    std::fs::write(&cin, "not an I8\n").expect("write");
    live.send("");
    live.wait_for(
        &format!("the closing file {} cannot be used: ", cin.display()),
        1,
    );
    send_to_end(&mut live, &["skip", ""]);
    let r = live.finish();
    assert!(
        !r.err
            .contains("this plan has a phone wallet: give --closing-in"),
        "ST-START-08: {r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
    std::fs::write(&cout, "x\n").expect("write");
    // A new hand-back path in the same folder (the first run's `hb` exists, and base §3.3 step 3
    // refuses it, ST-START-03, before ST-START-07); the default closing-out path is the same.
    let hb2 = rt.0.join("hb2");
    let mut args2 = args;
    args2[4] = hb2.to_str().expect("utf-8");
    let r = common::run(
        &common::sitting_bin(),
        &args2,
        "",
        &common::Opts::wrapped(&rt.0),
    );
    assert_eq!(
        r.err_lines(),
        [format!(
            "mr-sitting: {} already exists: give a new --closing-out path",
            cout.display()
        )],
        "{r:?}"
    );
    assert_eq!(r.code, 2, "{r:?}");
}

/// §T14: at ST-W-L1 an empty line with no I8 is ST-CI-01 then ST-W-L1; `ready` is not an
/// answer (ST-W-L1 again); `SKIP` (case folded) is ST-CL-02; exit 0.
#[test]
fn ms_w1t_line_mode_closing() {
    let stdin = format!("{}\nready\nSKIP\n{}", c_to_wallet_check(), after_wallet());
    let s = common::sit_plan("plan-c.txt", &stdin);
    let l = common::lines(&s.run);
    let cin = s.rt.0.join("refugium-closing-in-0000000c.txt");
    let at = l.iter().position(|x| x == ST_W_L1).expect("ST-W-L1");
    let ci = format!(
        "the closing file {} cannot be used: cannot read the file: ",
        cin.display()
    );
    assert!(l[at + 1].starts_with(&ci), "ST-CI-01: {:?}", s.run);
    assert_eq!(l[at + 2], ST_W_L1, "{:?}", s.run);
    assert_eq!(l[at + 3], ST_W_L1, "{:?}", s.run);
    assert_eq!(l[at + 4], st_cl_02(""), "{:?}", s.run);
    assert_eq!(s.run.code, 0, "{:?}", s.run);
}

/// A live line-mode sitting of plan-c (or another plan), answered to the wallet check.
struct CSit {
    rt: common::RuntimeDir,
    hb: std::path::PathBuf,
    cin: std::path::PathBuf,
    live: common::Live,
}

/// plan-c's answers to the wallet check with `pass` as seed C's passphrase.
fn c_lines(pass: &str) -> Vec<String> {
    let coins = common::c_coins();
    let words = common::c_words();
    let v: Vec<&str> = vec![
        "",
        "3",
        &coins,
        "",
        pass,
        pass,
        "",
        "3",
        common::PW_FLIPS,
        "",
        "",
        common::PW_CHECK,
        "",
        "y",
        &words,
        "",
        pass,
    ];
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// Starts plan-c with `--closing-in` and `--closing-out` under the runtime folder, answers it
/// up to "hand-back written: ".
fn c_sit(pass: &str) -> CSit {
    plan_sit("plan-c.txt", &c_lines(pass))
}

/// Starts the fixture `plan` with `--closing-in` and `--closing-out` under the runtime folder,
/// sends `lines`, waits for "hand-back written: ".
fn plan_sit(plan: &str, lines: &[String]) -> CSit {
    let rt = common::RuntimeDir::new();
    let hb = rt.0.join("hb");
    let cin = rt.0.join("closing-in.txt");
    let cout = rt.0.join("closing-out.txt");
    let plan = common::fixture(plan);
    let mut live = common::Live::start(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
            "--closing-in",
            cin.to_str().expect("utf-8"),
            "--closing-out",
            cout.to_str().expect("utf-8"),
        ],
        &common::Opts::wrapped(&rt.0),
    );
    for l in lines {
        live.send(l);
    }
    live.wait_for("hand-back written: ", 1);
    CSit { rt, hb, cin, live }
}

/// §T12.3's B(X): SHA-256 of `mr-sitting practice 1`, a zero byte and X.
fn practice_bits(x: &str) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"mr-sitting practice 1");
    h.update([0u8]);
    h.update(x.as_bytes());
    h.finalize().to_vec()
}

/// A seed's record for the seat path `m/270028h/1h/<j>h`, `[<fp>/<path>]<xpub>` (signet).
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

/// §T12.6: extra seed X(`j`) (B(`extra <j>`), 24 words, no passphrase): its letter and the
/// record of its seat @j.
fn extra(j: u32) -> (char, String) {
    let seed = mr_codec::seeds::Seed::from_entropy(
        mr_codec::seeds::SeedLanguage::English,
        &practice_bits(&format!("extra {j}")),
        "",
    )
    .expect("seed");
    (char::from(b'A' + seed.letter()), record_for(&seed, j))
}

/// Seed C (the §9.6 words) under `pass`: its record for seat @1.
fn c_record(pass: &str) -> String {
    let seed = mr_codec::seeds::Seed::from_entropy(
        mr_codec::seeds::SeedLanguage::English,
        &common::c_entropy(),
        pass,
    )
    .expect("seed");
    record_for(&seed, 1)
}

/// `mr create` through `mr_bin()` with §T12.6's Cards rule for plan-c: template
/// `wsh(sortedmulti(2,@0,@1))`, seat @0 extra 0's record (role `creator`: no plan key of the
/// shape is one), seat @1 `c_rec`. The card's `mr1` strings.
fn mint_c(c_rec: &str) -> Vec<String> {
    mint_c_with(c_rec, "C")
}

/// `mint_c` with seat @1 filled by the record `rec1` of the key lettered `letter1`.
fn mint_c_with(c_rec: &str, letter1: &str) -> Vec<String> {
    let (letter, rec0) = extra(0);
    let (seat_map, keys0, keys1) = (
        format!("{letter},{letter1}"),
        format!("@0={rec0}"),
        format!("@1={c_rec}"),
    );
    let role0 = format!("extra0=creator:{letter}");
    let role1 = format!("bob=cosigner:{letter1}");
    let args = [
        "create",
        "wsh(sortedmulti(2,@0,@1))",
        "--network",
        "signet",
        "--keys",
        &keys0,
        &keys1,
        "--role",
        &role1,
        "--role",
        &role0,
        "--seat-map",
        &seat_map,
        "--preset",
        "none",
        "--height",
        "1000000",
        "--time",
        "1900000000",
        "--no-other-cards-on-these-paths",
    ];
    let o = std::process::Command::new(common::mr_bin())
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

const ST_W_05: &str = "each seat of the Refugium wallet, against this sitting's seeds:";
const ST_W_06_PRE: &str = "the phone wallet seat, against seed ";
pub(crate) const ST_W_07_LINE: &str =
    "Go back to mr-gui, read the hand-back again and press Mint again.";
pub(crate) const ST_W_11: &str = "ERROR! This Refugium wallet does not match this sitting's seeds! The lines above say which check failed.";
const ST_CL_03_C: &str = "wallet check passed: on the wallet card (its mr1 strings), each seat the hand-back gives a seed of this sitting holds that seed's key";
pub(crate) const ST_CL_04_W: &str = "mr-gui will not take deposits to this wallet.";
const ST_END_05: &str = "SUCCESS! Your secrets can sign for this Refugium wallet: each seat marked proved below holds the key your seed makes.";

/// §T10.1's I8 at the session's closing-in path: its plan, the hand-back's SHA-256, the
/// card's strings, the `record` values.
fn put_i8(s: &CSit, cards: &[String], records: &[String]) {
    put_i8_at(&s.hb, &s.cin, cards, records, &[]);
}

/// `put_i8` for any hand-back and closing-in path, with `args` as `arg` lines.
fn put_i8_at(
    hb: &std::path::Path,
    cin: &std::path::Path,
    cards: &[String],
    records: &[String],
    args: &[String],
) {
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
        args: args.to_vec(),
    };
    std::fs::write(cin, closing::write_i8(&i8)).expect("write I8");
}

fn rec0() -> String {
    format!("@0={}", extra(0).1)
}

/// The closing-out file's text after the session.
fn i9(s: &CSit) -> String {
    std::fs::read_to_string(s.cin.with_file_name("closing-out.txt")).unwrap_or_default()
}

/// plan-c with passphrase `pass`, `cards` as its I8's card written before ST-W-L1, then
/// `answers` at ST-W-L1; the whole run.
fn c_closing(
    pass: &str,
    cards: &[String],
    records: &[String],
    answers: &[&str],
) -> (CSit, common::Run) {
    let s = c_sit(pass);
    put_i8(&s, cards, records);
    finish_with(s, answers)
}

/// Sends `answers` to the session and waits for its end.
fn finish_with(mut s: CSit, answers: &[&str]) -> (CSit, common::Run) {
    send_to_end(&mut s.live, answers);
    let live = std::mem::replace(
        &mut s.live,
        common::Live::start(
            std::path::Path::new("/bin/true"),
            &[],
            &common::Opts::wrapped(&s.rt.0),
        ),
    );
    let r = live.finish();
    (s, r)
}

/// §T10 (R5): a plan with no `hot` runs the card form once, no ST-W-06, passes.
#[test]
fn ms_w1t_wide_check_no_hot() {
    let (s, r) = c_closing("", &mint_c(&c_record("")), &[rec0()], &["", ""]);
    let l = common::lines(&r);
    assert_eq!(l.iter().filter(|x| *x == ST_W_05).count(), 1, "{r:?}");
    assert!(!l.iter().any(|x| x.starts_with(ST_W_06_PRE)), "{r:?}");
    assert!(l.iter().any(|x| x == ST_CL_03_C), "{r:?}");
    assert!(i9(&s).contains("result pass"), "{}", i9(&s));
    assert_eq!(r.code, 0, "{r:?}");
}

/// §T14 (r3 I-4): an empty line, `skip`, an empty line: the `skip` is read after the passing
/// run, so it only goes on (ST-CL-02 is not printed; ST-W-L1 once).
#[test]
fn ms_w1t_line_skip_during_pass() {
    let (s, r) = c_closing("", &mint_c(&c_record("")), &[rec0()], &["", "skip", ""]);
    let l = common::lines(&r);
    let cl06 = l
        .iter()
        .position(|x| x.starts_with("closing result written: "))
        .expect("ST-CL-06");
    let cl03 = l.iter().position(|x| x == ST_CL_03_C).expect("ST-CL-03");
    let end5 = l.iter().position(|x| x == ST_END_05).expect("ST-END-05");
    assert!(cl06 < cl03 && cl03 < end5, "{r:?}");
    assert!(!l.iter().any(|x| x.starts_with(ST_CL_02_PRE)), "{r:?}");
    assert_eq!(l.iter().filter(|x| *x == ST_W_L1).count(), 1, "{r:?}");
    assert!(i9(&s).contains("result pass"), "{}", i9(&s));
    assert_eq!(r.code, 0, "{r:?}");
}

/// §T10.2 step 3 (ST-W-08 (a)), §T14: a wrong seat (C's key under another passphrase) fails;
/// the lines in order, ST-W-L1 again, then `skip` is no ST-CL-02 after a fail; ST-END-01 says
/// `failed`.
#[test]
fn ms_w1t_line_skip_after_fail() {
    let (s, r) = c_closing("b", &mint_c(&c_record("a")), &[rec0()], &["", "skip", ""]);
    let l = common::lines(&r);
    let at = |t: &str| {
        l.iter()
            .position(|x| x == t || x.starts_with(t))
            .unwrap_or_else(|| panic!("{t}: {r:?}"))
    };
    let w08 = at("ERROR! Seat @1 does not hold Seed C (bob, cosigner)'s key!");
    let cl06 = at("closing result written: ");
    let cl04 = at(ST_CL_04_W);
    let w07 = at(ST_W_07_LINE);
    assert!(w08 < cl06 && cl06 < cl04 && cl04 < w07, "{r:?}");
    assert_eq!(l[w07 + 1], ST_W_L1, "{r:?}");
    assert!(!l.iter().any(|x| x.starts_with(ST_CL_02_PRE)), "{r:?}");
    assert!(
        l.iter().any(|x| x.contains(
            "Wallet check: failed: mr-gui will not take deposits to this wallet. Press Enter"
        )),
        "{r:?}"
    );
    assert!(
        s.cin.with_extension("txt.failed").exists() && !s.cin.exists(),
        "the failed I8 renamed"
    );
    assert!(i9(&s).contains("result fail"), "{}", i9(&s));
    assert_eq!(r.code, 0, "{r:?}");
}

/// §T10.2 step 3 (C-1): a card whose seat @1 is another key's: the card form's warning and
/// refusal, then ST-W-08 for seat @1 naming seed C, ST-CL-04, a fail.
#[test]
fn ms_w1t_wide_check_seat_other_letter() {
    let m = mr_codec::seeds::Seed::from_entropy(
        mr_codec::seeds::SeedLanguage::English,
        &common::entropy_of(&common::m_words()),
        "",
    )
    .expect("seed");
    let letter = char::from(b'A' + m.letter()).to_string();
    let (s, r) = c_closing(
        "",
        &mint_c_with(&record_for(&m, 1), &letter),
        &[rec0()],
        &["", "skip", ""],
    );
    let l = common::lines(&r);
    assert!(
        l.iter().any(|x| x.contains("fills no seat of this card")),
        "{r:?}"
    );
    assert!(
        l.iter().any(|x| x.starts_with(
            "mr: no given seed fills a seat of this card or agrees with what fills it: "
        )),
        "{r:?}"
    );
    assert!(
        l.iter()
            .any(|x| x == "ERROR! Seat @1 does not hold Seed C (bob, cosigner)'s key!"),
        "{r:?}"
    );
    assert!(l.iter().any(|x| x == ST_CL_04_W), "{r:?}");
    assert!(i9(&s).contains("result fail"), "{}", i9(&s));
}

/// §T10.2 step 3 (ii): plan-c's card with a third seat @2 that no seed of the sitting fills and
/// no `record` line of the I8 names: ST-W-08 (b) for seat @2, ST-CL-04, a fail.
#[test]
fn ms_w1t_wide_check_seat_filled_by_nothing() {
    let (l0, rec0_) = extra(0);
    let (l2, rec2) = extra(2);
    let c = c_record("");
    let seat_map = format!("{l0},C,{l2}");
    let (k0, k1, k2) = (
        format!("@0={rec0_}"),
        format!("@1={c}"),
        format!("@2={rec2}"),
    );
    let (r0, r1, r2) = (
        format!("extra0=creator:{l0}"),
        "bob=cosigner:C".to_owned(),
        format!("extra2=heir:{l2}"),
    );
    let o = std::process::Command::new(common::mr_bin())
        .args([
            "create",
            "wsh(sortedmulti(2,@0,@1,@2))",
            "--network",
            "signet",
            "--keys",
            &k0,
            &k1,
            &k2,
            "--role",
            &r1,
            "--role",
            &r0,
            "--role",
            &r2,
            "--seat-map",
            &seat_map,
            "--preset",
            "none",
            "--height",
            "1000000",
            "--time",
            "1900000000",
            "--no-other-cards-on-these-paths",
        ])
        .stdin(std::process::Stdio::null())
        .output()
        .expect("mr create");
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(
        o.status.success(),
        "mr create: {text}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let cards: Vec<String> = text
        .split_whitespace()
        .filter(|w| w.starts_with("mr1") && w.len() > 8)
        .map(str::to_owned)
        .collect();
    let (s, r) = c_closing("", &cards, &[rec0()], &["", "skip", ""]);
    let l = common::lines(&r);
    assert!(
        l.iter().any(|x| x
            == "ERROR! Seat @2 is filled by no seed of this sitting and by no key record typed in mr-gui!"),
        "{r:?}"
    );
    assert!(l.iter().any(|x| x == ST_CL_04_W), "{r:?}");
    assert!(i9(&s).contains("result fail"), "{}", i9(&s));
}

/// §T10.2, §T10.4's last sentence: a card that does not decode fails with the card form's own
/// lines, ST-W-11, ST-CL-04, ST-W-07 and ST-W-L1 again; no ST-W-08 line.
#[test]
fn ms_w1t_x_fail_no_seat_line() {
    let mut card = mint_c(&c_record(""));
    let last = card.last_mut().expect("a card string");
    let c = last.pop().expect("a character");
    last.push(if c == 'q' { 'p' } else { 'q' });
    let (s, r) = c_closing("", &card, &[rec0()], &["", "skip", ""]);
    let l = common::lines(&r);
    let at = |t: &str| {
        l.iter()
            .position(|x| x == t)
            .unwrap_or_else(|| panic!("{t}: {r:?}"))
    };
    let (w11, cl04, w07) = (at(ST_W_11), at(ST_CL_04_W), at(ST_W_07_LINE));
    assert!(w11 < cl04 && cl04 < w07 && l[w07 + 1] == ST_W_L1, "{r:?}");
    assert!(!l.iter().any(|x| x.starts_with("ERROR! Seat @")), "{r:?}");
    assert!(s.cin.with_extension("txt.failed").exists(), "renamed");
    assert!(i9(&s).contains("result fail"), "{}", i9(&s));
}

/// §T10.4: an I8 with `arg` lines for a plan with no phone wallet is ST-CI-07; one with none for
/// a plan with a phone wallet is ST-CI-08.
#[test]
fn ms_w1t_closing_hot_mismatch() {
    let mut s = c_sit("");
    put_i8_at(
        &s.hb,
        &s.cin,
        &mint_c(&c_record("")),
        &[rec0()],
        &["verify".to_owned(), "x".to_owned()],
    );
    send_to_end(&mut s.live, &["", "skip", ""]);
    let want = format!(
        "the closing file {} holds a phone wallet check, but this sitting's hand-back has no phone wallet: in mr-gui, read the hand-back {} again and make the wallet card (its mr1 strings) again",
        s.cin.display(),
        s.hb.display()
    );
    let r = s.live.finish();
    assert!(common::lines(&r).contains(&want), "ST-CI-07: {r:?}");

    let rt = common::RuntimeDir::new();
    let (hb, cin, cout) = (rt.0.join("hb"), rt.0.join("in.txt"), rt.0.join("out.txt"));
    let plan = common::fixture("plan-full.txt");
    let (_, child) = crate::sit_hot::full_child();
    let words = child.words_text();
    let mut live = common::Live::start(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
            "--closing-in",
            cin.to_str().expect("utf-8"),
            "--closing-out",
            cout.to_str().expect("utf-8"),
        ],
        &common::Opts::wrapped(&rt.0),
    );
    for l in crate::sit_hot::full_lines(&[], Some(words.as_str())) {
        live.send(&l);
    }
    live.wait_for("hand-back written: ", 1);
    // No `record` line: plan-full's hand-back fills seat @0, so a record for it is ST-CI-09, which
    // §T10.4 checks before ST-CI-07 and ST-CI-08.
    put_i8_at(&hb, &cin, &mint_c(&c_record("")), &[], &[]);
    send_to_end(&mut live, &["", "skip", ""]);
    let want = format!(
        "the closing file {} holds no phone wallet check, but this sitting's hand-back has a phone wallet: in mr-gui, read the hand-back {} again and make the wallet card (its mr1 strings) again",
        cin.display(),
        hb.display()
    );
    let r = live.finish();
    assert!(common::lines(&r).contains(&want), "ST-CI-08: {r:?}");
}

/// §T15.1 ST-CL-02 (I-6, STOP-T7): plan-root-e (B `x`, E `y`), `skip`: the passphrased-seed
/// clause names the Coldcard route, not a key record nor `--keys`.
#[test]
fn ms_w1t_skip_passphrased() {
    let v = crate::sit_roots::emergency_script();
    // ST-W-L1's `skip` is the entry before what follows the wallet check (S3 K3).
    assert_eq!(v[v.len() - 1 - common::AFTER_WALLET.len()], "skip");
    let s = common::sit_plan("plan-root-e.txt", &format!("{}\n", v.join("\n")));
    let l = common::lines(&s.run);
    let cl02 = l
        .iter()
        .find(|x| x.starts_with(ST_CL_02_PRE))
        .unwrap_or_else(|| panic!("ST-CL-02: {:?}", s.run));
    assert!(
        cl02.contains("takes no passphrase: its holder loads the seed with its passphrase on their Coldcard, checks the fingerprint on the Coldcard's main screen, then, from mr-gui, registers this Refugium wallet on the Coldcard with its Skip Checks setting off)"),
        "{cl02}"
    );
    assert!(
        !cl02.contains("key record") && !cl02.contains("--keys"),
        "{cl02}"
    );
    assert_eq!(s.run.code, 0, "{:?}", s.run);
}

/// §T15.1 ST-CL-02: plan-full, `skip`: the regrow clause for seed B, and the printed
/// `mr-sitting child` command prints the 24 words ST-PL-13 showed for seed B.
#[test]
fn ms_w1t_skip_regrow() {
    let (_, child) = crate::sit_hot::full_child();
    let words = child.words_text();
    let rt = common::RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-full.txt");
    let stdin = format!(
        "{}\nskip\n{}",
        crate::sit_hot::full_lines(&[], Some(words.as_str())).join("\n"),
        after_wallet()
    );
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &stdin,
        &common::Opts::wrapped(&rt.0),
    );
    let regrow = " (seed B has no plate of its own: regrow its words from root 1's plate with mr-sitting child --network signet --letters B)";
    assert!(common::lines(&r).contains(&st_cl_02(regrow)), "{r:?}");
    let root = crate::sit_roots::root_words();
    let rt2 = common::RuntimeDir::new();
    let c = common::run(
        &common::sitting_bin(),
        &["child", "--network", "signet", "--letters", "B"],
        &format!("{root}\n\n\n\n"),
        &common::Opts::wrapped(&rt2.0),
    );
    assert_eq!(c.code, 0, "{c:?}");
    let b = crate::sit_roots::grown("", 1).words;
    assert!(
        c.out.contains(b.as_str()) || c.err.contains(b.as_str()),
        "{c:?}"
    );
}

/// §T15.1, §T9.5: the end texts of a pass, a skip and a fail (line mode throughout).
#[test]
fn ms_w1t_end_texts() {
    let passed = "(1) in mr-gui, finish the wallet card (its mr1 strings) and run its other checks before any deposit; (2) keep every plate";
    let skipped = "(1) in mr-gui, finish the wallet card (its mr1 strings) and run the wallet check before any deposit, as mr-gui lists it; (2) keep every plate";
    let (_, r) = c_closing("", &mint_c(&c_record("")), &[rec0()], &["", ""]);
    let l = common::lines(&r);
    assert!(l.iter().any(|x| x == ST_END_05), "{r:?}");
    assert!(
        !l.iter().any(|x| x.starts_with("the sitting is done. ")),
        "{r:?}"
    );
    assert!(l.iter().any(|x| x.contains(passed)), "{r:?}");
    assert_eq!(r.code, 0, "{r:?}");

    let s = common::sit_plan(
        "plan-c.txt",
        &format!("{}\nskip\n{}", c_to_wallet_check(), after_wallet()),
    );
    let l = common::lines(&s.run);
    assert!(
        l.iter().any(|x| x.starts_with("the sitting is done. ")
            && x.contains(
                "Wallet check: skipped: make no deposit until it is done. Press Enter to end"
            )),
        "{:?}",
        s.run
    );
    assert!(l.iter().any(|x| x.contains(skipped)), "{:?}", s.run);
    assert_eq!(s.run.code, 0, "{:?}", s.run);

    let (s, r) = c_closing("b", &mint_c(&c_record("a")), &[rec0()], &["", "skip", ""]);
    let l = common::lines(&r);
    assert!(
        l.iter().any(|x| x.starts_with("the sitting is done. ")
            && x.contains("Wallet check: failed: mr-gui will not take deposits to this wallet. Press Enter to end")),
        "{r:?}"
    );
    let failed = format!(
        "(1) mr-gui will not take deposits to this wallet: the wallet card (its mr1 strings) does not match this sitting's seeds; in mr-gui, read the hand-back {} again, press Mint again, and run the wallet check; (2) keep every plate",
        s.hb.display()
    );
    assert!(l.iter().any(|x| x.contains(&failed)), "{r:?}");
    assert!(!l.iter().any(|x| x.starts_with(ST_CL_02_PRE)), "{r:?}");
    assert_eq!(r.code, 0, "{r:?}");
}

/// plan-root-e's seats (the card's persons: one creator, alice, holds B and E): (seat, letter, grown index, person, role, seed passphrase).
const ROOT_E_SEATS: [(u32, char, u8, &str, &str, &str); 4] = [
    (0, 'B', 1, "alice", "creator", "x"),
    (1, 'E', 4, "alice", "creator", "y"),
    (2, 'D', 3, "carol", "heir", ""),
    (3, 'F', 5, "alice", "creator", ""),
];

/// plan-root-e with root passphrase `root_pass` (B `x`, E `y`), live to "hand-back written: ".
fn root_e_sit(root_pass: &str) -> CSit {
    let v = crate::sit_roots::emergency_script_with(root_pass);
    plan_sit(
        "plan-root-e.txt",
        &v[..v.len() - 1 - common::AFTER_WALLET.len()],
    )
}

/// plan-root-e's card by §T12.6's Cards rule: seat `j` of `ROOT_E_SEATS[k]` is filled by the
/// record of that seed (its own passphrase) at seat path `j`; `swap` puts D's record and
/// letter at seat @1 and E's at seat @2. `mr create` through `mr_bin()` with `--keys` only, as
/// mr-gui mints: `--root-record` and `--root -` refuse a seat whose key is not its hand-back's.
fn mint_root_e(root_pass: &str, swap: bool) -> Vec<String> {
    let mut seats = ROOT_E_SEATS.to_vec();
    if swap {
        seats.swap(1, 2);
    }
    let mut keys = Vec::new();
    let mut letters = Vec::new();
    for (j, (_, letter, index, _, _, pass)) in seats.iter().enumerate() {
        let words = crate::sit_roots::emergency_child(root_pass, *index).words;
        let seed = mr_codec::seeds::Seed::from_entropy(
            mr_codec::seeds::SeedLanguage::English,
            &common::entropy_of(&words),
            pass,
        )
        .expect("seed");
        keys.push(format!(
            "@{j}={}",
            record_for(&seed, u32::try_from(j).expect("seat"))
        ));
        letters.push(letter.to_string());
    }
    let seat_map = letters.join(",");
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
    for r in ["alice=creator:B,E,F", "carol=heir:D"] {
        args.push("--role".to_owned());
        args.push(r.to_owned());
    }
    for x in [
        "--seat-map",
        seat_map.as_str(),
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
    mr_create(&args)
}

/// Runs `mr` with `args`; the `mr1` strings of its output.
fn mr_create(args: &[String]) -> Vec<String> {
    let o = std::process::Command::new(common::mr_bin())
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

/// §T10.2 step 1 (R5), §T19.4: plan-root-e (root passphrase `r`, B `x`, E `y`), a card minted
/// with `--keys` only: the card form is given B, D, E and F's words (passphrases `1=x`, `3=y`),
/// no key; it ends `verify: passed`, then ST-CL-03, a pass.
#[test]
fn ms_w1t_wide_check_passphrased() {
    let s = root_e_sit("r");
    put_i8(&s, &mint_root_e("r", false), &[]);
    let (s, r) = finish_with(s, &["", ""]);
    let l = common::lines(&r);
    assert!(l.iter().any(|x| x == "verify: passed"), "{r:?}");
    assert!(!l.iter().any(|x| x.contains("only filled")), "{r:?}");
    assert!(l.iter().any(|x| x == ST_CL_03_C), "{r:?}");
    assert!(i9(&s).contains("result pass"), "{}", i9(&s));
    assert_eq!(r.code, 0, "{r:?}");
}

/// §T10.2 step 3 (C-1): the same card with D's and E's records and letters swapped (seat @1
/// D's, seat @2 E's): ST-W-08 for both seats, ST-CL-04, a fail.
#[test]
fn ms_w1t_wide_check_seat_swapped() {
    let s = root_e_sit("r");
    put_i8(&s, &mint_root_e("r", true), &[]);
    let (s, r) = finish_with(s, &["", "skip", ""]);
    let l = common::lines(&r);
    assert!(
        l.iter().any(|x| x.starts_with(
            "ERROR! Seat @1 does not hold Seed E (alice-emergency, creator), grown from root 1"
        )),
        "{r:?}"
    );
    assert!(
        l.iter().any(|x| x
            .starts_with("ERROR! Seat @2 does not hold Seed D (carol, heir), grown from root 1")),
        "{r:?}"
    );
    assert!(l.iter().any(|x| x == ST_CL_04_W), "{r:?}");
    assert!(i9(&s).contains("result fail"), "{}", i9(&s));
}

/// §T10.2 step 3 (iv) (I-4): plan-full, a card of seats @0-@3 only: the card form's lines, then
/// ST-W-08 for seat @4 naming dave's seed, ST-CL-04, a fail.
#[test]
fn ms_w1t_wide_check_card_missing_seat() {
    let mut s = crate::closing::start();
    let (code, created) = crate::closing::mr_create_seats(&s, 4);
    assert_eq!(code, 0, "mr create failed:\n{created}");
    let args = crate::closing::parentage_args(&s, &created);
    let cards: Vec<String> = args
        .iter()
        .filter(|a| a.starts_with("mr1"))
        .cloned()
        .collect();
    put_i8_at(&s.hb, &s.closing_in, &cards, &[], &args);
    send_to_end(&mut s.live, &["", "skip", ""]);
    let r = s.live.finish();
    let l = common::lines(&r);
    assert!(
        l.iter()
            .any(|x| x.starts_with("ERROR! Seat @4 does not hold Seed K (dave, heir)")),
        "{r:?}"
    );
    assert!(l.iter().any(|x| x == ST_CL_04_W), "{r:?}");
    let out = std::fs::read_to_string(&s.closing_out).unwrap_or_default();
    assert!(out.contains("result fail"), "{out}");
    // §T10.2 step 3 (v) (build readings 8): plan-c, the I8 of `ms_w1t_wide_check_no_hot` and
    // `record @5` (a seat its 2-seat card lacks): the card form refuses it, no ST-W-08, a fail.
    let stray = format!("@5={}", extra(5).1);
    let (c, r) = c_closing(
        "",
        &mint_c(&c_record("")),
        &[rec0(), stray],
        &["", "skip", ""],
    );
    let l = common::lines(&r);
    assert!(
        l.iter()
            .any(|x| x == "mr: `@5=` is refused: this card has 2 seats"),
        "{r:?}"
    );
    assert!(!l.iter().any(|x| x.starts_with("ERROR! Seat @")), "{r:?}");
    assert!(l.iter().any(|x| x == ST_W_11), "{r:?}");
    assert!(l.iter().any(|x| x == ST_CL_04_W), "{r:?}");
    assert!(!l.iter().any(|x| x == ST_END_05), "{r:?}");
    assert!(i9(&c).contains("result fail"), "{}", i9(&c));
}

// ---- S33: practice mode (§T12) ----

use std::io::Write as _;

/// `mr-sitting args` wrapped, in the folder `dir`, with `stdin`.
fn sitting_in(dir: &std::path::Path, args: &[&str], stdin: &str) -> common::Run {
    let rt = common::RuntimeDir::new();
    let mut cmd = common::command(&common::sitting_bin(), args, &common::Opts::wrapped(&rt.0));
    cmd.current_dir(dir);
    let mut child: std::process::Child = cmd.spawn().expect("spawn");
    let mut si = child.stdin.take().expect("stdin");
    let _ = si.write_all(stdin.as_bytes());
    drop(si);
    let out = child.wait_with_output().expect("wait");
    common::Run {
        code: out.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn temp_folder(tag: &str) -> std::path::PathBuf {
    let d = std::path::PathBuf::from(format!(
        "/dev/shm/mr-w1t-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("make the folder");
    d
}

const PR_CASES: [&str; 7] = [
    "full-1",
    "full-2",
    "full-3",
    "full-4",
    "brought-phone-1",
    "brought-phone-2",
    "one-seed",
];

#[test]
fn ms_w1t_practice_list() {
    let dir = temp_folder("plist");
    let r = sitting_in(&dir, &["practice"], "");
    assert_eq!(r.code, 0, "{r:?}");
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "practice cases (run one with mr-sitting practice <case>):"
    );
    assert_eq!(lines.len(), 8, "{r:?}");
    for (l, c) in lines[1..].iter().zip(PR_CASES) {
        assert!(l.starts_with(&format!("  {c}: ")), "{l}");
    }
    assert!(
        lines[7].ends_with("one drawn seed, no phone wallet"),
        "{}",
        lines[7]
    );
    assert!(!r.err.contains("warning"), "no ST-HARD text: {r:?}");
    let r = sitting_in(&dir, &["practice", "one-seed"], "");
    assert_eq!(r.code, 1, "stdin closed at the first prompt: {r:?}");
    assert!(
        r.err.contains("practice files go into practice-one-seed"),
        "{r:?}"
    );
    assert!(r.err.contains("press Enter"), "{r:?}");
    assert!(
        !r.err.contains("Practice: every answer"),
        "no ST-PF text in line mode"
    );
}

#[test]
fn ms_w1t_practice_unknown() {
    let dir = temp_folder("punk");
    let r = sitting_in(&dir, &["practice", "full-9"], "");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_text(),
        "mr-sitting: there is no practice case full-9: mr-sitting practice lists them\n"
    );
}

#[test]
fn ms_w1t_practice_dirs() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_folder("pdirs");
    for _ in 0..2 {
        let r = sitting_in(&dir, &["practice", "one-seed"], "skip\n");
        assert!(r.code == 0 || r.code == 1, "{r:?}");
    }
    for n in ["practice-one-seed", "practice-one-seed-2"] {
        let m = std::fs::metadata(dir.join(n))
            .expect(n)
            .permissions()
            .mode();
        assert_eq!(m & 0o777, 0o700, "{n}");
    }
    let have = temp_folder("pdirs-have");
    std::fs::write(have.join("refugium-handback-70000007.txt"), "x").expect("write");
    let r = sitting_in(
        &dir,
        &[
            "practice",
            "one-seed",
            "--dir",
            have.to_str().expect("utf8"),
        ],
        "",
    );
    assert_eq!(r.code, 2, "{r:?}");
    assert!(
        r.err_text().starts_with(&format!(
            "mr-sitting: {}/refugium-handback-70000007.txt already exists: practice writes",
            have.display()
        )),
        "{r:?}"
    );
    let r = sitting_in(&dir, &["practice", "one-seed", "--dir", "nowhere"], "");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.err_text(),
        "mr-sitting: the folder nowhere does not exist\n"
    );
    // K14: a folder holding `refugium-emulator-70000007.bin` is not a practice file (K7.8; E-KD-8
    // withdrawn): no ST-PR-05, ST-PR-08 printed, the file still holds `abc` after the exit.
    let emu = temp_folder("pdirs-emu");
    let f = emu.join("refugium-emulator-70000007.bin");
    std::fs::write(&f, "abc").expect("write");
    let r = sitting_in(
        &dir,
        &["practice", "one-seed", "--dir", emu.to_str().expect("utf8")],
        "",
    );
    assert!(!r.err.contains("already exists"), "no ST-PR-05: {r:?}");
    assert!(
        r.err.contains(&format!(
            "practice files go into {}: the plan refugium-plan-70000007.txt now",
            emu.display()
        )),
        "ST-PR-08: {r:?}"
    );
    assert_eq!(std::fs::read(&f).expect("the file"), b"abc");
}

#[test]
fn ms_w1t_exit_codes() {
    let dir = temp_folder("pexit");
    let have = temp_folder("pexit-have");
    std::fs::write(have.join("refugium-plan-70000007.txt"), "x").expect("write");
    let h = have.to_str().expect("utf8");
    for (args, text) in [
        (vec!["practice", "one-seed", "--dir", h], "already exists"),
        (
            vec!["practice", "one-seed", "--dir", "nowhere"],
            "does not exist",
        ),
        (vec!["practice", "nope"], "there is no practice case nope"),
        (vec!["glossary", "no-such-term"], "no-such-term"),
    ] {
        let r = sitting_in(&dir, &args, "");
        assert_eq!(r.code, 2, "{args:?}: {r:?}");
        assert!(r.err.contains(text), "{args:?}: {r:?}");
    }
    let r = sitting_in(&dir, &["practice", "one-seed"], "");
    assert_eq!(r.code, 1, "quitting: {r:?}");
}
