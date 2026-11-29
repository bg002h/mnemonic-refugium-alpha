//! The drawn-key session (plan S8/S9; spec §8.1, §9.1, §9.5, §10, §11.2,
//! §5, §6, §15): one drawn key on coins (`plan-c.txt`).

use crate::common::{self, Opts, Run, RuntimeDir, Sat};
use mr_codec::Network;
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback;

const NAME: &str = "Seed C (bob, cosigner)";
const ST_M_01: &str = "how are this seed's random bits drawn? 1 dice, hand-checkable (selected): more rolls, and each word can be checked by hand from its rolls; 2 dice, hashed: fewer rolls, mixed by SHA-256, so no word can be checked by hand; 3 coin flips; 4 Entropia pills. Press Enter for 1, or type 2, 3 or 4:";
const ST_D_11: &str = "coin flips: type your 252 coin flips (H or T), on as many lines as you like, then an empty line to end:";
const ST_PP_01: &str = "passphrase. Only bob types it; bob will need it to sign and to check this seed's plate. Empty means none. It is not shown:";
const ST_PP_03: &str = "the same passphrase again:";
const ST_PP_04: &str = "the two passphrases differ: type it again, twice";
const ST_PL_01: &str = common::ST_PL_01_C;
const ST_PL_02: &str = "is seed C's plate \"SEED C\" written or engraved correctly? y = yes, check it now; n = no, show it again";
const ST_PL_03: &str = "check seed C's plate \"SEED C\": type it from the steel or the paper, not from memory: either its 24 words or its ms1 string (one of the two, not both), then an empty line. Then mr-sitting asks the passphrase of seed C";
const ST_PL_04: &str = "seed C's plate \"SEED C\" is checked: it matches";
const ST_PL_07: &str = "seed C's plate \"SEED C\" was not read: the words' checksum fails: a word is mistyped, or two are swapped";
const ST_PL_09: &str = "type it again (a), engrave it again (e), or skip this check (s)?";
const ST_PL_10: &str = "skipping leaves seed C's plate \"SEED C\" unchecked: the hand-back marks Seed C (bob, cosigner) verified no, and mr-gui warns until it is checked. To skip, type exactly: plate SEED C is not checked";
const ST_PL_11: &str = "the sentence does not match: the check is not skipped";
const ST_UI_02: &str = "answer y or n";
const ST_D_12_251: &str = "coins: give exactly 252 flips (H/T), you gave 251";
const Q9: &str = "every source gives mixed bits: this input is a test pattern or a mistake";
const ST_D_17: &str = "these draws are a published test vector's: the seed's words are guessable from the spec; draw again";
const ST_END_01: &str = "the sitting is done. It made or read: ";
const ST_END_03: &str = "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)";

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn numbered_words() -> String {
    common::c_words()
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| format!("{} {w}", i + 1))
        .collect::<Vec<_>>()
        .join(" ")
}

fn ms1_grouped() -> String {
    let s = mr_codec::root::entropy_plate_string(&common::c_entropy()).expect("ms1");
    s.as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).expect("ascii"))
        .collect::<Vec<_>>()
        .chunks(10)
        .map(|row| row.join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn hex8(fp: impl std::fmt::Display) -> String {
    fp.to_string()
}

fn seed_c(pass: &str) -> Seed {
    Seed::from_entropy(SeedLanguage::English, &common::c_entropy(), pass).expect("seed")
}

fn mutated_words() -> String {
    let w = common::c_words();
    let bad = w.replacen("cash", "dog", 1);
    assert!(
        mr_codec::root::words_entropy(&bad).is_none(),
        "the mistyped word must break the checksum"
    );
    bad
}

fn read_hb(s: &Sat) -> handback::HandBack {
    let bytes = std::fs::read(&s.hb).expect("the hand-back was written");
    handback::parse(&bytes).expect("a valid hand-back")
}

fn happy() -> Sat {
    common::sit_plan("plan-c.txt", &common::c_answers())
}

#[test]
fn ms_sit_drawn_coins() {
    let s = happy();
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let err = squash(&r.err_text());
    assert!(err.contains(&numbered_words()), "{r:?}");
    assert!(r.err_text().contains(&ms1_grouped()), "{r:?}");
    let h = read_hb(&s);
    assert_eq!(h.keys.len(), 1);
    let k = &h.keys[0];
    let seed = seed_c("");
    let fp = hex8(seed.master_fingerprint());
    assert_eq!(
        (k.letter, k.person.as_str(), k.role.as_str()),
        ('C', "bob", "cosigner")
    );
    assert_eq!(k.fingerprint, fp);
    assert_eq!(k.records.len(), 1);
    let rec = &k.records[0];
    let tpub = seed
        .xpub_at(&"m/270028h/1h/1h".parse().expect("path"), Network::Signet)
        .expect("xpub")
        .to_string();
    assert_eq!(
        (rec.seat, rec.fingerprint.as_str(), rec.path.as_str()),
        (1, fp.as_str(), "270028h/1h/1h")
    );
    assert_eq!(rec.xpub, tpub);
    assert!(k.verified);
    assert!(h.roots.is_empty() && h.hot.is_none());
    assert_eq!(
        (h.network.as_str(), h.plan_id.as_str()),
        ("signet", "0000000c")
    );
    let end2 = common::st_end_02(common::NEXT_SKIPPED);
    assert_eq!(
        r.err_lines().last().map(String::as_str),
        Some(end2.as_str()),
        "{r:?}"
    );
    // Leg 1 (§11.2 steps 1-4): ST-PL-03, then after the check ST-PL-04.
    let want = [ST_PL_03.to_owned(), ST_PL_04.to_owned()];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

#[test]
fn ms_handback_roundtrip() {
    let s = happy();
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let bytes = std::fs::read(&s.hb).expect("hand-back");
    let h = handback::parse(&bytes).expect("parse");
    assert_eq!(handback::write(&h), bytes);
    let text = String::from_utf8(bytes).expect("utf-8");
    let order: Vec<&str> = text
        .lines()
        .filter(|l| {
            ["refugium-handback", "root ", "key ", "hot "]
                .iter()
                .any(|p| l.starts_with(p))
        })
        .collect();
    assert_eq!(order, ["refugium-handback 1", "key C"]);
}

#[test]
fn ms_sit_handback_atomic() {
    let s = happy();
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(&s.hb).expect("meta").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let mut tmp = s.hb.as_os_str().to_owned();
    tmp.push(".tmp");
    assert!(!std::path::Path::new(&tmp).exists(), "a .tmp is left");
    let text = std::fs::read_to_string(&s.hb).expect("hand-back");
    assert_eq!(text.lines().next(), Some("refugium-handback 1"));
    let made = text
        .lines()
        .find(|l| l.starts_with("made-by "))
        .expect("made-by");
    let rest = made
        .strip_prefix(&format!(
            "made-by mr-sitting {} (",
            env!("CARGO_PKG_VERSION")
        ))
        .unwrap_or_else(|| panic!("made-by: {made}"));
    let commit = rest.strip_suffix(')').expect("closing paren");
    assert!(
        commit.len() == 8
            && commit
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "{made}"
    );
}

fn plates_file(rt: &RuntimeDir) -> std::path::PathBuf {
    rt.0.join("refugium-sitting").join("plates")
}

#[test]
fn ms_sit_engrave_no_resends() {
    let (rt, _hb, mut l) = common::live_c();
    common::to_plate_screen(&mut l);
    assert!(
        !plates_file(&rt).exists(),
        "no plates file at the paper step"
    );
    l.send("");
    l.wait_for(ST_PL_02, 1);
    l.send("n");
    l.wait_for(ST_PL_01, 2);
    assert!(!plates_file(&rt).exists(), "no plates file after `n`");
    for line in ["", "y", &common::c_words(), "", "", "skip"] {
        l.send(line);
    }
    for line in common::AFTER_WALLET {
        l.send(line);
    }
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(
        squash(&r.err).matches(&numbered_words()).count(),
        2,
        "{r:?}"
    );
}

#[test]
fn ms_sit_all_equal() {
    let coins = common::c_coins();
    let h252 = "H".repeat(252);
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &h252,
            "",
            &coins,
            "",
            "",
            "",
            "",
            "y",
            &common::c_words(),
            "",
            "",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    assert_eq!(
        lines.iter().filter(|l| l.as_str() == Q9).count(),
        1,
        "{r:?}"
    );
    assert_eq!(
        lines.iter().filter(|l| l.as_str() == ST_D_11).count(),
        2,
        "{r:?}"
    );
    let want = [Q9.to_owned(), ST_D_11.to_owned()];
    assert_eq!(common::in_order(&lines, &want), Ok(()));
}

#[test]
fn ms_sit_bad_yn_answer() {
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &coins,
            "",
            "",
            "",
            "",
            "x",
            "y",
            &common::c_words(),
            "",
            "",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    assert_eq!(
        lines.iter().filter(|l| l.as_str() == ST_PL_02).count(),
        2,
        "{r:?}"
    );
    let want = [
        ST_PL_02.to_owned(),
        ST_UI_02.to_owned(),
        ST_PL_02.to_owned(),
        ST_PL_03.to_owned(),
    ];
    assert_eq!(common::in_order(&lines, &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_coins_count() {
    let coins = common::c_coins();
    let short = &coins[..251];
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            short,
            "",
            &coins,
            "",
            "",
            "",
            "",
            "y",
            &common::c_words(),
            "",
            "",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let want = [
        ST_D_11.to_owned(),
        ST_D_12_251.to_owned(),
        ST_D_11.to_owned(),
    ];
    assert_eq!(common::in_order(&lines, &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_eof_stops() {
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&["", "3", &coins, "", "", "", "", "y"]),
    );
    let r = &s.run;
    assert_eq!(r.code, 1, "{r:?}");
    assert_eq!(
        r.err_lines().last().map(String::as_str),
        Some(ST_END_03),
        "{r:?}"
    );
    assert!(!s.hb.exists(), "no hand-back");
    assert!(
        !s.rt.0.join("refugium-sitting").exists(),
        "the RAM folder is wiped"
    );
}

#[test]
fn ms_sit_published_drawn() {
    let published = format!("{}{}T", "T".repeat(15), "TH".repeat(118));
    assert_eq!(published.len(), 252);
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &published,
            "",
            &coins,
            "",
            "",
            "",
            "",
            "y",
            &common::c_words(),
            "",
            "",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [ST_D_11.to_owned(), ST_D_17.to_owned(), ST_D_11.to_owned()];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_passphrase_prompts() {
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &coins,
            "",
            "a",
            "b",
            "x",
            "x",
            "",
            "y",
            &common::c_words(),
            "",
            "x",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let p1 = format!("{NAME}: {ST_PP_01}");
    let st_pp_06 =
        mr_codec::error::t22_seed_form(0).replacen("seed 0's plate", "seed C's plate", 1);
    let want = [
        p1.clone(),
        ST_PP_03.to_owned(),
        ST_PP_04.to_owned(),
        ST_PP_01.to_owned(),
        ST_PP_03.to_owned(),
        st_pp_06.clone(),
    ];
    assert_eq!(common::in_order(&lines, &want), Ok(()), "{r:?}");
    // Leg 1: ST-PP-03 follows ST-PP-01 each time (twice after the
    // mismatch); ST-PP-06 only for a non-empty passphrase.
    assert_eq!(
        lines.iter().filter(|l| l.contains(ST_PP_01)).count(),
        2,
        "{r:?}"
    );
    assert_eq!(
        lines.iter().filter(|l| l.as_str() == ST_PP_03).count(),
        2,
        "{r:?}"
    );
    assert_eq!(lines.iter().filter(|l| **l == st_pp_06).count(), 1, "{r:?}");
    // The typed passphrases are never shown.
    assert!(
        !r.err_lines()
            .iter()
            .any(|l| l == "x" || l == "a" || l == "b"),
        "{r:?}"
    );
    // The fingerprint is the one with the passphrase.
    let h = read_hb(&s);
    assert_eq!(
        h.keys[0].fingerprint,
        hex8(seed_c("x").master_fingerprint())
    );
}

#[test]
fn ms_sit_plate_mistyped() {
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &coins,
            "",
            "",
            "",
            "",
            "y",
            &mutated_words(),
            "",
            "a",
            &common::c_words(),
            "",
            "",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_PL_03.to_owned(),
        ST_PL_07.to_owned(),
        ST_PL_09.to_owned(),
        ST_PL_03.to_owned(),
        ST_PL_04.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(read_hb(&s).keys[0].verified);
}

#[test]
fn ms_sit_skip_ack() {
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &coins,
            "",
            "",
            "",
            "",
            "y",
            &mutated_words(),
            "",
            "s",
            "PLATE  seed c is NOT checked",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_PL_09.to_owned(),
        ST_PL_10.to_owned(),
        ST_END_01.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!read_hb(&s).keys[0].verified);
}

#[test]
fn ms_sit_skip_ack_wrong() {
    let coins = common::c_coins();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&[
            "",
            "3",
            &coins,
            "",
            "",
            "",
            "",
            "y",
            &mutated_words(),
            "",
            "s",
            "plate SEED C",
            "s",
            "plate SEED C is not checked",
            "skip",
            "",
            "3",
            common::PW_FLIPS,
            "",
            "",
            common::PW_CHECK,
            "none",
            "y",
            "",
            "",
        ]),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_PL_10.to_owned(),
        ST_PL_11.to_owned(),
        ST_PL_09.to_owned(),
        ST_PL_10.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!read_hb(&s).keys[0].verified);
}

#[test]
fn ms_sit_handback_write_failure() {
    let (rt, hb, mut l) = common::live_c();
    common::to_plate_screen(&mut l);
    for line in ["", "y", &common::c_words(), ""] {
        l.send(line);
    }
    l.wait_for("its passphrase, as bob types it to sign", 1);
    let dir = hb.parent().expect("dir").to_owned();
    std::fs::remove_dir(&dir).expect("remove the hand-back's folder");
    l.send("");
    let seen = l
        .wait_for("fix the drive and press Enter to try again", 1)
        .to_owned();
    assert!(
        !seen.contains("hand-back written:"),
        "ST-HB-W1 before the write: {seen}"
    );
    let w2 = seen
        .lines()
        .find(|l| l.starts_with("the hand-back could not be written to "))
        .expect("ST-HB-W2")
        .to_owned();
    assert!(
        w2.starts_with(&format!(
            "the hand-back could not be written to {} (",
            hb.display()
        )) && w2.contains("No such file or directory"),
        "{w2}"
    );
    std::fs::create_dir(&dir).expect("re-create the folder");
    l.send("");
    l.send("skip");
    for line in &common::AFTER_WALLET[..9] {
        l.send(line);
    }
    l.wait_for(ST_END_01, 1);
    l.send("");
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let w1 = format!("hand-back written: {}", hb.display());
    assert_eq!(lines.iter().filter(|l| **l == w1).count(), 1, "{r:?}");
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.starts_with("the hand-back could not be written"))
            .count(),
        1,
        "{r:?}"
    );
    let want = [w2, w1, ST_END_01.to_owned()];
    assert_eq!(common::in_order(&lines, &want), Ok(()), "{r:?}");
    assert!(handback::parse(&std::fs::read(&hb).expect("hand-back")).is_ok());
    drop(rt);
}

#[test]
fn ms_sit_transcript_drawn() {
    let s = happy();
    let r: &Run = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        format!("{NAME}: {ST_M_01}"),
        ST_D_11.to_owned(),
        format!("{NAME}: {ST_PP_01}"),
        ST_PP_03.to_owned(),
        ST_PL_01.to_owned(),
        ST_PL_02.to_owned(),
        ST_PL_03.to_owned(),
        ST_PL_04.to_owned(),
        format!("hand-back written: {}", s.hb.display()),
    ];
    let want: Vec<String> = want
        .into_iter()
        .chain(common::STEEL_DECLINED_C.iter().map(|s| (*s).to_owned()))
        .chain([
            ST_END_01.to_owned(),
            common::st_end_02(common::NEXT_SKIPPED),
        ])
        .collect();
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

/// §4.3 item 4: a plan with `key A` prints ST-PLAN-W1 (not a refusal), the
/// session runs to exit 0.
#[test]
fn ms_plan_letter_a_warns() {
    let rt = RuntimeDir::new();
    let plan_text = std::fs::read_to_string(common::fixture("plan-c.txt"))
        .expect("plan-c")
        .replace("key C", "key A");
    let plan = rt.0.join("plan-a.txt");
    std::fs::write(&plan, plan_text).expect("write the plan");
    let hb = rt.0.join("hb");
    // The coins give letter A: its entropy is the C seed's with nibble 0.
    let mut e = common::c_entropy();
    e[0] &= 0x0f;
    let words = Seed::from_entropy(SeedLanguage::English, &e, "")
        .expect("seed")
        .words_text()
        .to_string();
    let coins = common::c_coins();
    let stdin = common::script(&[
        "",
        "3",
        &coins,
        "",
        "",
        "",
        "",
        "y",
        &words,
        "",
        "",
        "skip",
        "",
        "3",
        common::PW_FLIPS,
        "",
        "",
        common::PW_CHECK,
        "none",
        "y",
        "",
        "",
    ]);
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().unwrap(),
            "--hand-back",
            hb.to_str().unwrap(),
        ],
        &stdin,
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 0, "{r:?}");
    let w1 = format!(
        "warning: plan {} line 5: key A: letter A is a root's by convention; this seed's plate is titled SEED A, a root's KEEP; DO NOT LOAD",
        plan.display()
    );
    let lines = r.err_lines();
    assert_eq!(lines.first(), Some(&w1), "{r:?}");
    assert!(
        !lines.iter().any(|l| l.starts_with("warning: seed A")),
        "{r:?}"
    );
    let h = handback::parse(&std::fs::read(&hb).expect("hand-back")).expect("parse");
    assert_eq!(h.keys[0].letter, 'A');
}

// ---- architect RED rows (readings 18-28 ruling, E-SIT-17, -20, -21) ----

/// E-SIT-17: §11.2 step 3 starts a screen, so in line mode ST-PL-03 is
/// preceded by the key's ST-NAME and `: `.
#[test]
fn ms_sit_check_screen_named() {
    let s = happy();
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = format!("{NAME}: {ST_PL_03}");
    let lines = r.err_lines();
    assert!(lines.iter().any(|l| *l == want), "{r:?}");
    // E-SIT-17's layout (a pin: the S9 code already prints it): the
    // ST-NAME alone, then words 1-4 on the first grid line.
    let grid = common::unbroken(" 1 cash       2 dog        3 negative   4 stem");
    let at = lines
        .iter()
        .position(|l| *l == grid)
        .expect("the first grid line");
    assert_eq!(lines[at - 1], NAME, "{r:?}");
}

/// E-SIT-20: end of input at ST-END-01 (the hand-back written, no `hot`
/// block): ST-END-04 without its closing-check clause; exit 1.
#[test]
fn ms_sit_stop_at_end_prompt() {
    let coins = common::c_coins();
    let words = common::c_words();
    let s = common::sit_plan(
        "plan-c.txt",
        &common::script(&["", "3", &coins, "", "", "", "", "y", &words, "", ""]),
    );
    let r = &s.run;
    assert_eq!(r.code, 1, "{r:?}");
    let want = common::st_end_04_no_check(&s.hb.display().to_string());
    assert_eq!(
        r.err_lines().last().map(String::as_str),
        Some(want.as_str()),
        "{r:?}"
    );
    assert!(s.hb.exists(), "the hand-back is kept");
}

/// E-SIT-21, S3 K7.2 step 3: a plates-file write that fails (a RAM folder with no inode left) is
/// the Steel row's: ST-HARD-03, then ST-SH-02 again; the paper step shows ST-PL-01, never ST-PL-01b.
#[test]
fn ms_sit_plates_write_failure() {
    let rt = RuntimeDir::new();
    let hbdir = RuntimeDir::new();
    let hb = hbdir.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let fake = common::default_fake_dir(Some(&rt.0));
    let mut cmd = std::process::Command::new("unshare");
    cmd.args([
        "-rnm",
        "sh",
        "-c",
        "mount -t sysfs sysfs /sys && mount -t tmpfs -o nr_inodes=3,mode=0700 tmpfs \"$XDG_RUNTIME_DIR\" && exec \"$0\" \"$@\"",
    ]);
    cmd.arg(common::sitting_bin());
    cmd.args([
        "sit",
        "--plan",
        plan.to_str().expect("utf-8"),
        "--hand-back",
        hb.to_str().expect("utf-8"),
    ]);
    let path = format!(
        "{}:{}",
        common::fake_picotool_dir().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    cmd.env("XDG_RUNTIME_DIR", &rt.0)
        .env("PATH", path)
        .env("FAKE_PICOTOOL_DIR", &fake)
        .env_remove("TMUX")
        .env_remove("STY");
    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    {
        use std::io::Write;
        let mut si = child.stdin.take().expect("stdin");
        let mut v = common::c_to_wallet();
        v.extend(common::plates_answers());
        // ST-SH-02: Enter (the write fails), then `none` and `y`, ST-UI-01 and the end.
        v.extend(["", "none", "y", "", ""].map(String::from));
        let refs: Vec<&str> = v.iter().map(String::as_str).collect();
        let _ = si.write_all(common::script(&refs).as_bytes());
    }
    let out = child.wait_with_output().expect("wait");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let lines: Vec<&str> = err.lines().collect();
    assert!(lines.contains(&ST_PL_01), "{err}");
    let at = lines
        .iter()
        .position(|l| {
            l.starts_with("warning: the plates file could not be written (")
                && l.ends_with("): the SeedHammer was not written")
        })
        .unwrap_or_else(|| panic!("ST-HARD-03: {err}"));
    assert!(
        lines[at + 1].starts_with("payload 1 of 1: connect the SeedHammer"),
        "{err}"
    );
    assert_eq!(
        common::fake_log(&fake),
        vec!["version".to_owned(), "version".to_owned()],
        "no load: {err}"
    );
    assert_eq!(out.status.code(), Some(0), "{err}");
    let _ = std::fs::remove_dir_all(&fake);
}

/// ST-LINK-01 (E-SIT-45, E-SIT-46) for `path`, `what` its fill.
fn st_link_01(path: &std::path::Path, what: &str) -> String {
    format!(
        "warning: {} was {what}, and mr-sitting never makes one there: another program or person made it, as an attacker does to make mr-sitting overwrite or delete other files; mr-sitting deleted it without following or opening it, so no other file was changed",
        path.display()
    )
}

/// The C session with `extra` lines after the C answers, the hand-back at
/// `<stick>/hb`.
fn run_c_to(hb: &std::path::Path, rt: &RuntimeDir, extra: &str) -> Run {
    let tail = format!("skip\n{}", common::script(&common::AFTER_WALLET));
    run_c_to_tail(hb, rt, extra, &tail)
}

/// `run_c_to` with the lines after `extra` given: the C answers up to the wallet check's `skip`
/// (left out), then `extra` (the acknowledgement's line), then `tail`.
fn run_c_to_tail(hb: &std::path::Path, rt: &RuntimeDir, extra: &str, tail: &str) -> Run {
    let plan = common::fixture("plan-c.txt");
    common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &format!("{}{extra}{tail}", {
            let mut v = common::c_to_wallet();
            v.pop();
            let refs: Vec<&str> = v.iter().map(String::as_str).collect();
            common::script(&refs)
        }),
        &Opts::wrapped(&rt.0),
    )
}

/// E-SIT-46: a link at `<hand-back>.tmp` is unlinked, never written
/// through: its target keeps its bytes, the hand-back is a file of its own;
/// ST-HB-W1, ST-LINK-01, ST-UI-01 and one line read, then ST-END-01.
#[test]
fn ms_sit_hand_back_tmp_link_removed() {
    let rt = RuntimeDir::new();
    let stick = RuntimeDir::new();
    let decoy = RuntimeDir::new();
    let victim = decoy.0.join("victim");
    std::fs::write(&victim, b"keep me").expect("write");
    let hb = stick.0.join("hb");
    let tmp = stick.0.join("hb.tmp");
    std::os::unix::fs::symlink(&victim, &tmp).expect("symlink");
    let r = run_c_to(&hb, &rt, "\n");
    assert_eq!(
        std::fs::read(&victim).ok().as_deref(),
        Some(&b"keep me"[..]),
        "the linked file is untouched: {r:?}"
    );
    let m = std::fs::symlink_metadata(&hb).expect("the hand-back");
    assert!(m.is_file(), "the hand-back is a file of its own: {r:?}");
    handback::parse(&std::fs::read(&hb).expect("read")).expect("I2 parses");
    let want = [
        format!("hand-back written: {}", hb.display()),
        st_link_01(&tmp, &format!("a link to {}", victim.display())),
        "press Enter to go on".to_owned(),
    ];
    let lines = r.err_lines();
    let at = lines
        .iter()
        .position(|l| l.starts_with("hand-back written: "))
        .expect("ST-HB-W1");
    assert_eq!(lines.get(at..at + 3), Some(&want[..]), "{r:?}");
    let end1 = format!(
        ". It wrote the hand-back {} (public keys only, for mr-gui). Wallet check: skipped: make no deposit until it is done. Press Enter to end: mr-sitting then wipes the seeds and passphrases from this computer's memory, deletes the plates file",
        hb.display()
    );
    assert!(
        lines[at + 3..]
            .iter()
            .any(|l| l.starts_with(ST_END_01) && l.ends_with(&end1)),
        "ST-END-01: {r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-46: ST-LINK-01's ST-UI-01 reads one answer line of its own (the end
/// of input there is the stop, §3.5): with none to spare the run stops, exit 1.
#[test]
fn ms_sit_hand_back_tmp_link_eof() {
    let rt = RuntimeDir::new();
    let stick = RuntimeDir::new();
    let decoy = RuntimeDir::new();
    let victim = decoy.0.join("victim");
    std::fs::write(&victim, b"keep me").expect("write");
    let hb = stick.0.join("hb");
    let tmp = stick.0.join("hb.tmp");
    std::os::unix::fs::symlink(&victim, &tmp).expect("symlink");
    let r = run_c_to_tail(&hb, &rt, "", "skip\n");
    assert_eq!(
        std::fs::read(&victim).ok().as_deref(),
        Some(&b"keep me"[..]),
        "{r:?}"
    );
    let lines = r.err_lines();
    let link = st_link_01(&tmp, &format!("a link to {}", victim.display()));
    let at = lines.iter().position(|l| *l == link).expect("ST-LINK-01");
    assert_eq!(
        lines.get(at + 1).map(String::as_str),
        Some("press Enter to go on"),
        "{r:?}"
    );
    // The input ends with `skip` (no end Enter): with no line of its own the
    // acknowledgement takes that one and the next read meets the end of input:
    // the stop (ST-END-04, hand-back kept), exit 1. Were the acknowledgement not
    // read, the `skip` would be read by the end prompt and exit 0.
    assert!(
        lines.last().is_some_and(|l| l.starts_with(
            "mr-sitting: the sitting stopped after the hand-back was written: the hand-back "
        )),
        "{r:?}"
    );
    assert_eq!(r.code, 1, "{r:?}");
}

/// E-SIT-46 (I3): a link at `plates.tmp` in the RAM folder is unlinked, never
/// written through; its ST-LINK-01, then ST-UI-01 and one answer line, come
/// before the Steel row's ST-SH-06 (S3 K7.2 step 3).
#[test]
fn ms_sit_plates_tmp_link_removed() {
    let (rt, _hb, mut l) = common::live_c();
    let decoy = RuntimeDir::new();
    let victim = decoy.0.join("victim");
    std::fs::write(&victim, b"keep me").expect("write");
    let coins = common::c_coins();
    for line in ["", "3", &coins, "", ""] {
        l.send(line);
    }
    l.wait_for("the same passphrase again", 1);
    let tmp = rt.0.join("refugium-sitting").join("plates.tmp");
    std::os::unix::fs::symlink(&victim, &tmp).expect("symlink");
    l.send("");
    l.wait_for(common::ST_PL_01_C, 1);
    for line in ["", "y", &common::c_words(), "", "", "skip"] {
        l.send(line);
    }
    for line in common::PLATES {
        l.send(line);
    }
    // ST-SH-02: Enter writes the payload; the link is unlinked first.
    l.send("");
    let link = st_link_01(&tmp, &format!("a link to {}", victim.display()));
    let seen = l.wait_for(&link, 1).to_owned();
    assert!(
        !seen.contains("is written to the SeedHammer and read back the same"),
        "ST-SH-06 comes after the acknowledgement: {seen}"
    );
    assert!(seen.lines().any(|x| x == link), "ST-LINK-01: {seen}");
    l.send("");
    l.wait_for("steel plate 1 of 1", 1);
    for line in ["skip", "", "y", "", "", ""] {
        l.send(line);
    }
    l.wait_for(ST_END_01, 1);
    l.send("");
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(
        std::fs::read(&victim).ok().as_deref(),
        Some(&b"keep me"[..]),
        "{r:?}"
    );
    drop(rt);
}

/// E-SIT-46: any other entry at `<hand-back>.tmp` but a folder (here a hard
/// link to another file, as an earlier write's leftover would be) is
/// unlinked, never opened: the other name keeps its bytes; no ST-LINK-01.
#[test]
fn ms_sit_hand_back_tmp_file_unlinked() {
    let rt = RuntimeDir::new();
    let stick = RuntimeDir::new();
    let victim = stick.0.join("victim");
    std::fs::write(&victim, b"keep me").expect("write");
    let hb = stick.0.join("hb");
    std::fs::hard_link(&victim, stick.0.join("hb.tmp")).expect("hard link");
    let r = run_c_to(&hb, &rt, "");
    assert_eq!(
        std::fs::read(&victim).ok().as_deref(),
        Some(&b"keep me"[..]),
        "the other name's bytes are untouched: {r:?}"
    );
    assert!(!r.err.contains("mr-sitting never makes one there"), "{r:?}");
    handback::parse(&std::fs::read(&hb).expect("read")).expect("I2 parses");
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-46: a folder at `<hand-back>.tmp` is ST-HB-W2 with `<os error>`
/// `<hand-back>.tmp is a folder`; the folder is left as it is.
#[test]
fn ms_sit_hand_back_tmp_folder() {
    let rt = RuntimeDir::new();
    let stick = RuntimeDir::new();
    let hb = stick.0.join("hb");
    let tmp = stick.0.join("hb.tmp");
    std::fs::create_dir(&tmp).expect("mkdir");
    std::fs::write(tmp.join("inside"), b"keep me").expect("write");
    let r = run_c_to(&hb, &rt, "");
    let want = format!(
        "the hand-back could not be written to {} ({} is a folder): fix the drive and press Enter to try again",
        hb.display(),
        tmp.display()
    );
    assert_eq!(
        r.err_lines()
            .iter()
            .find(|l| l.starts_with("the hand-back could not")),
        Some(&want),
        "{r:?}"
    );
    assert_eq!(
        std::fs::read(tmp.join("inside")).ok().as_deref(),
        Some(&b"keep me"[..]),
        "{r:?}"
    );
    assert_eq!(r.code, 1, "{r:?}");
}
