//! Brought seeds (plan S14/S15; spec §8.2, §10, §11.1, §11.3, §15's ST-BR-xx).

use crate::common::{self, Sat};
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback;

const ST_BR_01: &str = "type this seed's 12 or 24 words, or its ms1 string, on one line or several, then an empty line:";
const ST_BR_09: &str = "mr-sitting: dave's 12-word seed is not used. The session ends here, before any draw: bring a 24-word seed, or re-plan in mr-gui, and start a new session";
const ST_BR_08: &str = "this seed has 12 words. only for a seed whose word 1 came at random; a chosen word 1 leaves 117 random bits: make a 24-word seed instead Was word 1 of this seed random? (y/n)";
const ST_BR_07_B: &str = "mr-sitting: letter B is already Seed B (alice, creator)'s: two seeds of one card cannot share a letter. The session ends here, before any draw: re-plan in mr-gui (this brought seed's letter is B) and start a new session";
const ST_BR_10: &str = "warning: seed A: letter A is also a root's letter; this seed's plate is titled SEED A, a root's KEEP; DO NOT LOAD";
const ST_M_01: &str = "how are this seed's random bits drawn?";
const ST_PP_02_DAVE: &str = "passphrase. Only dave types it: exactly the passphrase this seed already uses, or nothing if it has none. A new passphrase here makes another wallet, not this seed's. It is not shown:";
const ST_PL_12: &str =
    "this seed was brought with its own backup. Engrave a new plate for it? (y/n)";
const ST_PL_14: &str = "check this seed's own backup: type it as you keep it, its words or its ms1 string, then an empty line:";

fn plates_file(rt: &common::RuntimeDir) -> std::path::PathBuf {
    rt.0.join("refugium-sitting").join("plates")
}

/// The Steel row's payload (a region image, S3 K4.3) opened with the plates password PW6.
fn opened(rt: &common::RuntimeDir) -> mr_codec::sitting::blob::Opened {
    let bytes = std::fs::read(plates_file(rt)).expect("plates");
    assert_eq!(bytes.len(), mr_codec::sitting::blob::REGION_LEN);
    mr_codec::sitting::blob::open(&bytes, common::PW6).expect("the payload opens with PW6")
}

/// The steel row's answers from ST-SH-02 on, for the one plate of the payload, typed back as `ms1`.
fn steel_one(ms1: &str) -> Vec<String> {
    ["", ms1, "", "", "", ""]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

/// The lines after a brought seed's passphrases: ST-PL-12 `y`, Enter at the plate, `y`, the plate's
/// words, its passphrase, the wallet check's `skip`, then the answers that cut no steel plate.
fn plate_tail(words: &str, plate_pass: &str) -> Vec<String> {
    ["y", "", "y"]
        .iter()
        .map(|s| (*s).to_owned())
        .chain([words.to_owned(), String::new(), plate_pass.to_owned()])
        .chain(["skip".to_owned()])
        .chain(common::AFTER_WALLET.iter().map(|s| (*s).to_owned()))
        .collect()
}

/// A run: Enter at the start screen, then `lines`.
fn sit(plan: &str, lines: &[String]) -> Sat {
    let mut refs: Vec<&str> = vec![""];
    refs.extend(lines.iter().map(String::as_str));
    common::sit_plan(plan, &common::script(&refs))
}

fn hand_back(s: &Sat) -> handback::HandBack {
    handback::parse(&std::fs::read(&s.hb).expect("the hand-back was written")).expect("parse")
}

#[test]
fn ms_sit_brought_24() {
    let words = common::k_words();
    let mut v: Vec<String> = vec![words.clone(), String::new(), "y".into(), "y".into()];
    v.extend(plate_tail(&words, "y"));
    let s = sit("plan-k.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_BR_01.to_owned(),
        "its letter is K (read from its words): it is seed K from now on".to_owned(),
        ST_PP_02_DAVE.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(
        !r.err.contains(ST_M_01),
        "a brought seed asks no method: {r:?}"
    );
    // Leg 1: the fingerprint and the record carry the typed passphrase.
    let seed =
        Seed::from_entropy(SeedLanguage::English, &common::entropy_of(&words), "y").expect("seed");
    let bare =
        Seed::from_entropy(SeedLanguage::English, &common::entropy_of(&words), "").expect("seed");
    let h = hand_back(&s);
    assert_eq!(h.keys.len(), 1);
    let k = &h.keys[0];
    assert_eq!(k.letter, 'K');
    assert_eq!(k.fingerprint, seed.master_fingerprint().to_string());
    assert_ne!(k.fingerprint, bare.master_fingerprint().to_string());
    let net: mr_codec::Network = "signet".parse().expect("network");
    let xpub = seed
        .xpub_at(&"m/270028h/1h/4h".parse().expect("path"), net)
        .expect("xpub");
    assert_eq!(k.records.len(), 1);
    assert_eq!(k.records[0].seat, 4);
    assert_eq!(k.records[0].xpub, xpub.to_string());
    assert!(k.verified);
}

#[test]
fn ms_sit_brought_12_yes() {
    let words = common::m_words();
    let (rt, hb, mut l) = common::live_plan("plan-k.txt");
    for line in ["", words.as_str(), "", "y", "", ""] {
        l.send(line);
    }
    l.wait_for(ST_PL_12, 1);
    l.send("y");
    l.wait_for("make plate \"SEED M\" now", 1);
    // The paper step writes no payload (K3 step 6).
    assert!(!plates_file(&rt).exists(), "no payload at the paper step");
    let ms1 = mr_codec::root::entropy_plate_string(&common::entropy_of(&words)).expect("ms1");
    for line in ["", "y", &words, "", "", "skip"] {
        l.send(line);
    }
    for line in common::PLATES {
        l.send(line);
    }
    // ST-SH-02: Enter; the Steel payload holds the 16-byte ms1 string, titled SEED M.
    l.send("");
    l.wait_for("steel plate 1 of 1", 1);
    let have = opened(&rt);
    assert_eq!(
        (have.secret.as_slice(), have.titles.as_deref()),
        (&[ms1.clone()][..], Some(&["SEED M".to_owned()][..]))
    );
    for line in [ms1.as_str(), "", "", "", ""] {
        l.send(line);
    }
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_BR_01.to_owned(),
        "its letter is M (read from its words): it is seed M from now on".to_owned(),
        ST_BR_08.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    let h = handback::parse(&std::fs::read(hb).expect("hand-back")).expect("parse");
    assert_eq!(h.keys[0].letter, 'M');
}

#[test]
fn ms_sit_brought_12_no() {
    let v: Vec<String> = vec![common::m_words(), String::new(), "n".into()];
    let s = sit("plan-k.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 1, "{r:?}");
    let want = [ST_BR_08.to_owned(), ST_BR_09.to_owned()];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!s.hb.exists(), "no hand-back after the refusal");
    assert!(
        !s.rt.0.join("refugium-sitting").exists(),
        "the RAM folder is left wiped"
    );
}

#[test]
fn ms_sit_brought_clash() {
    let v: Vec<String> = vec![common::b_words(), String::new()];
    let s = sit("plan-kb.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 1, "{r:?}");
    assert!(r.err.contains(ST_BR_07_B), "{r:?}");
    assert!(!r.err.contains(ST_M_01), "no draw prompt: {r:?}");
    assert!(!s.hb.exists());
}

#[test]
fn ms_sit_brought_first() {
    // K's passphrase follows its letter (E-SIT-50), before the root's method.
    let v: Vec<String> = vec![
        common::k_words(),
        String::new(),
        String::new(),
        String::new(),
    ];
    let s = sit("plan-kb.txt", &v);
    let r = &s.run;
    let want = [ST_BR_01.to_owned(), ST_M_01.to_owned()];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_brought_letter_a() {
    let entropy = [0x05u8; 32];
    let words = Seed::from_entropy(SeedLanguage::English, &entropy, "")
        .expect("seed")
        .words_text()
        .to_string();
    let mut v: Vec<String> = vec![words.clone(), String::new(), String::new(), String::new()];
    v.extend(plate_tail(&words, ""));
    let s = sit("plan-k.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        "its letter is A (read from its words): it is seed A from now on".to_owned(),
        ST_BR_10.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert_eq!(hand_back(&s).keys[0].letter, 'A');
}

#[test]
fn ms_sit_brought_plate_choice() {
    let words = common::k_words();
    // `y`: a SEED K plate, checked as §11.2.
    let (rt, _hb, mut l) = common::live_plan("plan-k.txt");
    for line in ["", words.as_str(), "", "", ""] {
        l.send(line);
    }
    l.wait_for(ST_PL_12, 1);
    l.send("y");
    l.wait_for("make plate \"SEED K\" now", 1);
    let ms1 = mr_codec::root::entropy_plate_string(&common::entropy_of(&words)).expect("ms1");
    for line in ["", "y", &words, "", "", "skip"] {
        l.send(line);
    }
    for line in common::PLATES {
        l.send(line);
    }
    // The steel set holds SEED K when ST-PL-12 is `y`.
    l.send("");
    l.wait_for("steel plate 1 of 1", 1);
    let have = opened(&rt);
    assert_eq!(
        (have.secret.as_slice(), have.titles.as_deref()),
        (&[ms1.clone()][..], Some(&["SEED K".to_owned()][..]))
    );
    for line in steel_one(&ms1).into_iter().skip(1) {
        l.send(&line);
    }
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.err.contains("checked: it matches"), "{r:?}");
    // `n`: its own backup is checked (ST-PL-14), no payload is ever written.
    let (rt, hb, mut l) = common::live_plan("plan-k.txt");
    for line in ["", words.as_str(), "", "", ""] {
        l.send(line);
    }
    l.wait_for(ST_PL_12, 1);
    l.send("n");
    l.wait_for(ST_PL_14, 1);
    assert!(
        !plates_file(&rt).exists(),
        "no payload for an unengraved plate"
    );
    // The steel set is empty: ST-SH-19, ST-UI-01, then the end.
    for line in [words.as_str(), "", "", "skip"] {
        l.send(line);
    }
    for line in common::PLATES {
        l.send(line);
    }
    for line in ["", ""] {
        l.send(line);
    }
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.err.contains("checked: it matches"), "{r:?}");
    assert!(!r.err.contains("make plate "), "{r:?}");
    assert!(
        r.err
            .contains("steel plates: no plate of this sitting goes to the SeedHammer"),
        "{r:?}"
    );
    // E-SIT-17: each check is a screen of its own, so ST-PL-14 is named.
    assert!(
        r.err_lines()
            .iter()
            .any(|l| l.ends_with(&format!(": {ST_PL_14}")) && !l.starts_with("check")),
        "{r:?}"
    );
    let h = handback::parse(&std::fs::read(hb).expect("hand-back")).expect("parse");
    assert!(h.keys[0].verified);
    // E-SIT-24: a seed typed at an own-backup check that is none of K's is
    // ST-PL-07 (never ST-PL-05 or ST-PL-06); there `e` makes the plate
    // (§11.2 from step 1, as ST-PL-12's `y`), without asking ST-PL-12 again.
    let (rt, _hb, mut l) = common::live_plan("plan-k.txt");
    for line in ["", words.as_str(), "", "", ""] {
        l.send(line);
    }
    l.wait_for(ST_PL_12, 1);
    l.send("n");
    l.wait_for(ST_PL_14, 1);
    for line in [common::c_words().as_str(), "", ""] {
        l.send(line);
    }
    l.wait_for(
        "this is not the seed of seed K's plate \"SEED K\": word 1 is not this seed's word 1 (the first that differs)",
        1,
    );
    l.wait_for(
        "type it again (a), engrave it again (e), or skip this check (s)?",
        1,
    );
    l.send("e");
    let seen = l.wait_for("make plate \"SEED K\" now", 1).to_owned();
    assert_eq!(seen.matches(ST_PL_12).count(), 1, "{seen}");
    assert!(!seen.contains("already checked") && !seen.contains("not engraved yet"));
    assert!(
        !plates_file(&rt).exists(),
        "the paper step writes no payload"
    );
    for line in ["", "y", &words, "", "", "skip"] {
        l.send(line);
    }
    for line in common::AFTER_WALLET {
        l.send(line);
    }
    let r = l.finish();
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.err.matches(ST_PL_12).count(), 1, "{r:?}");
    assert!(
        r.err
            .contains("seed K's plate \"SEED K\" is checked: it matches"),
        "{r:?}"
    );
}

#[test]
fn ms_sit_brought_refusals() {
    let words = common::k_words();
    let w: Vec<&str> = words.split(' ').collect();
    let mut zzzz = w.clone();
    zzzz[4] = "zzzz";
    // E-SIT-23: 23 words with a bad one is ST-BR-02 (word 5), not ST-BR-03.
    zzzz.truncate(23);
    let short = w[..23].join(" ");
    // The last word swapped for one that breaks the checksum.
    let swapped = ["abandon", "ability", "able", "about", "above"]
        .iter()
        .map(|c| format!("{} {c}", w[..23].join(" ")))
        .find(|t| mr_codec::root::words_entropy(t).is_none())
        .expect("a swap that fails the checksum");
    // An ms1 string with one character changed.
    let ms1 = mr_codec::root::entropy_plate_string(&common::entropy_of(&words)).expect("ms1");
    let at = ms1.len() - 8;
    let old = ms1.as_bytes()[at] as char;
    let new = if old == 'q' { 'p' } else { 'q' };
    let bad_ms1 = format!("{}{new}{}", &ms1[..at], &ms1[at + 1..]);
    // E-SIT-23: an ms1 string is read as one however it is cased and broken
    // with `-`: refused by ST-BR-05 only.
    let dashed = format!("MS-1{}", &bad_ms1[3..]);
    let mut v: Vec<String> = vec![
        zzzz.join(" "),
        String::new(),
        short,
        String::new(),
        swapped,
        String::new(),
        bad_ms1,
        String::new(),
        dashed,
        String::new(),
        words.clone(),
        String::new(),
        String::new(),
        String::new(),
    ];
    v.extend(plate_tail(&words, ""));
    let s = sit("plan-k.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_BR_01.to_owned(),
        "word 5 is not a word of the BIP-39 English list (mr-sitting reads English seeds only): type the seed again".to_owned(),
        ST_BR_01.to_owned(),
        "a seed has 12 or 24 words; this has 23: type the seed again".to_owned(),
        ST_BR_01.to_owned(),
        "the words' checksum fails: a word is mistyped or out of order: type the seed again".to_owned(),
        ST_BR_01.to_owned(),
        "this ms1 string does not read as a 12- or 24-word seed: type it again".to_owned(),
        ST_BR_01.to_owned(),
        "this ms1 string does not read as a 12- or 24-word seed: type it again".to_owned(),
        ST_BR_01.to_owned(),
        "its letter is K (read from its words)".to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!r.err.contains("zzzz"), "a refusal never echoes: {r:?}");
}

/// §15 order and names (E-SIT-17): the brought-seed input screen starts with
/// ST-NAME-03; ST-BR-06 is a line of that screen (unnamed); from there the
/// key is ST-NAME-02, and its passphrase screen and ST-PL-12 are named.
#[test]
fn ms_sit_transcript_brought() {
    let words = common::k_words();
    let mut v: Vec<String> = vec![words.clone(), String::new(), "y".into(), "y".into()];
    v.extend(plate_tail(&words, "y"));
    let s = sit("plan-k.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        "Brought seed (dave, heir): the plan needs no particular letter for this seed: its letter is read from its words (the first 4 bits of its entropy, A to P)".to_owned(),
        ST_BR_01.to_owned(),
        "its letter is K (read from its words): it is seed K from now on".to_owned(),
        format!("Seed K (dave, heir): {ST_PP_02_DAVE}"),
        format!("Seed K (dave, heir): {ST_PL_12}"),
    ];
    let lines = r.err_lines();
    let mut at = 0;
    for w in &want {
        let i = lines[at..].iter().position(|l| l == w);
        assert!(i.is_some(), "{w:?} not found in order: {r:?}");
        at += i.expect("found") + 1;
    }
}
