//! S22: `verify` (spec §12, §15 ST-V-01 to ST-V-09, ST-HB-02).

use crate::common::{self, Run, Sat};
use crate::sit_hot::{full_parent, full_stdin, full_taken, plan_text, sit_text};
use crate::sit_roots::{KEEP, root_session, root_words};
use mr_codec::header::ChildLength;
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::{handback, verify_code};
use std::path::{Path, PathBuf};

const ST_V_01: &str = "type the plate as recorded, from the steel or the paper: its 12 or 24 words or its ms1 string, then an empty line:";
const ST_BR_02_W5: &str = "word 5 is not a word of the BIP-39 English list (mr-sitting reads English seeds only): type the seed again";
const ST_BR_04: &str =
    "the words' checksum fails: a word is mistyped or out of order: type the seed again";
const ST_PL_15_C: &str =
    "Seed C (bob, cosigner): its passphrase, as bob types it to sign (empty for none; not shown):";
const ST_PL_15_ROOT: &str = "Root 1 (alice, creator): its passphrase, as alice types it to sign (empty for none; not shown):";
const ST_PL_16_B: &str = "Seed B (alice, creator), grown from root 1: its own passphrase, if it was given one (empty for none; not shown):";
const ST_PL_16_D: &str = "Seed D (carol, heir), grown from root 1: its own passphrase, if it was given one (empty for none; not shown):";

fn hand_back(path: &Path) -> handback::HandBack {
    handback::parse(&std::fs::read(path).expect("the hand-back was written")).expect("parse")
}

/// `verify` on `plan` and `hb` with the selector words and `stdin`.
fn verify(rt: &Path, plan: &Path, hb: &Path, sel: &[&str], stdin: &str) -> Run {
    let mut args = vec![
        "verify",
        "--plan",
        plan.to_str().expect("utf-8"),
        "--hand-back",
        hb.to_str().expect("utf-8"),
    ];
    args.extend_from_slice(sel);
    common::run(
        &common::sitting_bin(),
        &args,
        stdin,
        &common::Opts::wrapped(rt),
    )
}

fn script(v: &[&str]) -> String {
    common::script(v)
}

/// plan-c.txt's session with the C answers (empty passphrase).
fn c_session() -> Sat {
    let s = common::sit_plan("plan-c.txt", &common::c_answers());
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    s
}

fn plan_c() -> PathBuf {
    common::fixture("plan-c.txt")
}

fn c_fp(hb: &Path) -> String {
    hand_back(hb)
        .keys
        .iter()
        .find(|k| k.letter == 'C')
        .expect("key C")
        .fingerprint
        .clone()
}

/// plan-full.txt's session with the hot child found at once (hot plate
/// words typed); the plan copy it ran on is in its runtime folder.
fn full_session(plan: &str) -> (Sat, Seed) {
    let (_, child) = hot_child_of(plan);
    let words = child.words_text();
    let s = sit_text(plan, &full_stdin(&[], Some(words.as_str())));
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    (s, child)
}

/// The hot child `plan`'s session finds (`hot B <12 or 24>` with its floor).
fn hot_child_of(plan: &str) -> (u32, Seed) {
    let words: u8 = if plan.contains("hot B 24") { 24 } else { 12 };
    let floor = plan
        .lines()
        .find_map(|l| l.strip_prefix("hot-floor "))
        .and_then(|f| f.parse::<u32>().ok());
    let len = if words == 12 {
        ChildLength::Words12
    } else {
        ChildLength::Words24
    };
    mr_codec::history::search_above(&full_parent(), len, &full_taken(), floor)
        .expect("a free child")
}

fn letter_char(l: u8) -> char {
    char::from(b'A' + l)
}

/// The plan-full text with the first A-lettered child of seed B as the
/// phone wallet seed (12 words when one exists, else 24).
fn plan_letter_a() -> String {
    for (n, len) in [(12u8, ChildLength::Words12), (24, ChildLength::Words24)] {
        let at =
            (0..16u32).find(|&i| full_parent().bip85_child(len, i).expect("a child").letter() == 0);
        if let Some(i) = at {
            let mut t = plan_text("plan-full.txt").replace("hot B 12", &format!("hot B {n}"));
            if i > 0 {
                t = t.replace("hot-floor none", &format!("hot-floor {}", i - 1));
            }
            return t;
        }
    }
    panic!("seed B has no child of letter A at 12 or 24 words")
}

fn snapshot(dir: &Path, out: &mut Vec<String>) {
    let mut ents: Vec<_> = std::fs::read_dir(dir)
        .expect("read_dir")
        .map(|e| e.expect("entry"))
        .collect();
    ents.sort_by_key(std::fs::DirEntry::file_name);
    for e in ents {
        let m = e.metadata().expect("metadata");
        out.push(format!(
            "{} {} {:?}",
            e.path().display(),
            m.len(),
            m.modified().ok()
        ));
        if m.is_dir() {
            snapshot(&e.path(), out);
        }
    }
}

#[test]
fn ms_handback_pairing() {
    // The hand-back of plan-c.txt with one byte changed (bob -> bab).
    let changed = plan_text("plan-c.txt").replacen("bob", "bab", 1);
    let rt = common::RuntimeDir::new();
    let hb = rt.0.join("hb");
    let copy = rt.0.join("plan-copy.txt");
    std::fs::write(&copy, &changed).expect("write the plan");
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            copy.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &common::c_answers(),
        &common::Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 0, "{r:?}");
    let v = verify(
        &rt.0,
        &plan_c(),
        &hb,
        &[],
        &script(&[&common::c_words(), ""]),
    );
    assert_eq!(v.code, 2, "{v:?}");
    let want = format!(
        "mr-sitting: the hand-back {} is not this plan's: its plan-sha256 differs",
        hb.display()
    );
    assert!(v.err_lines().iter().any(|l| *l == want), "{v:?}");
    assert!(!v.err.contains(ST_V_01), "no prompt printed: {v:?}");
    assert_eq!(v.out, "");
}

#[test]
fn ms_verify_key_match() {
    let s = c_session();
    let words = common::c_words();
    // The good words with word 24 swapped for another word of the same top
    // 3 bits (the checksum fails), then with `zzzz` at word 5.
    let ws: Vec<&str> = words.split_whitespace().collect();
    let mut swapped = ws.clone();
    swapped[23] = "scale";
    let mut zzzz = ws.clone();
    zzzz[4] = "zzzz";
    let (swapped, zzzz) = (swapped.join(" "), zzzz.join(" "));
    let stdin = script(&[&swapped, "", &zzzz, "", &words, "", ""]);
    let v = verify(&s.rt.0, &plan_c(), &s.hb, &[], &stdin);
    assert_eq!(v.code, 0, "{v:?}");
    let fp = c_fp(&s.hb);
    let sha = hand_back(&s.hb).plan_sha256;
    let want_out = format!(
        "plate SEED C is key C (bob, cosigner): matches; its title must read \"SEED C\"\nverify code {}\n",
        verify_code(&sha, "key C", &fp)
    );
    assert_eq!(v.out, want_out, "{v:?}");
    let want: Vec<String> = [ST_V_01, ST_BR_04, ST_V_01, ST_BR_02_W5, ST_V_01, ST_PL_15_C]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(common::in_order(&v.err_lines(), &want), Ok(()), "{v:?}");
    assert!(!v.err.contains("zzzz"), "{v:?}");
}

#[test]
fn ms_verify_key_mismatch() {
    let s = c_session();
    let stdin = script(&[&common::c_words(), "", "x"]);
    let v = verify(&s.rt.0, &plan_c(), &s.hb, &[], &stdin);
    assert_eq!(v.code, 1, "{v:?}");
    let want = "this plate has letter C; key C (bob, cosigner) does not match it: a wrong passphrase, or another set's seed C. Next: (1) type the plate again from the steel; (2) check the passphrase; (3) if it still fails, this plate does not restore seed C, and no other plate rebuilds it. A forgotten passphrase cannot be rebuilt: the seat is lost and needs a new card";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
    assert!(!v.out.contains("verify code"), "{v:?}");
}

#[test]
fn ms_verify_root_match() {
    // Leg 1: root passphrase `r`, typed at ST-PL-15; ST-PL-16 for key B only.
    let s = root_session("r", "");
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let plan = common::fixture("plan-root.txt");
    let stdin = script(&[root_words(), "", "r", ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &[], &stdin);
    assert_eq!(v.code, 0, "{v:?}");
    let h = hand_back(&s.hb);
    let fps: Vec<String> = h.roots[0]
        .children
        .iter()
        .map(|c| c.fingerprint.clone())
        .collect();
    let want_out = format!(
        "plate {KEEP} is root 1 (alice, creator): matches; its title must read \"{KEEP}\"\nverify code {}\n",
        verify_code(&h.plan_sha256, "root 1", &fps.join(","))
    );
    assert_eq!(v.out, want_out, "{v:?}");
    let want: Vec<String> = [ST_V_01, ST_PL_15_ROOT, ST_PL_16_B]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(common::in_order(&v.err_lines(), &want), Ok(()), "{v:?}");
    assert!(!v.err.contains(ST_PL_16_D), "D is asked none: {v:?}");
}

#[test]
fn ms_verify_root_mismatch() {
    let s = root_session("", "");
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let plan = common::fixture("plan-root.txt");
    let stdin = script(&[root_words(), "", "r", ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &["--root", "1"], &stdin);
    assert_eq!(v.code, 1, "{v:?}");
    let want = "this plate has letter A and names letters B, D; root 1 does not match it: a wrong passphrase (the root's, or a grown seed's own), or another set's root. Next: (1) type the plate again from the steel; (2) check the passphrases; (3) if it still fails, this plate does not restore root 1's seeds";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
    assert!(!v.out.contains("verify code"), "{v:?}");
}

#[test]
fn ms_verify_selector_disagrees() {
    let (s, _) = full_session(&plan_text("plan-full.txt"));
    let plan = s.rt.0.join("plan-copy.txt");
    let stdin = script(&[&common::c_words(), ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &["--key", "D"], &stdin);
    assert_eq!(v.code, 1, "{v:?}");
    let want = "you named key D (carol, heir); this plate has letter C";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
    assert!(!v.err.contains("passphrase"), "no passphrase asked: {v:?}");
    assert_eq!(v.out, "");
}

#[test]
fn ms_verify_no_block() {
    let s = c_session();
    let stdin = script(&[&common::k_words(), ""]);
    let v = verify(&s.rt.0, &plan_c(), &s.hb, &[], &stdin);
    assert_eq!(v.code, 1, "{v:?}");
    let want = "this plate's letter, K, is on no plate of this plan";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
}

/// plan-none2.txt's session: two roots (letters none) and keys B (root 1,
/// creator) and D (root 2, heir), empty passphrases. Returns it with
/// root 1's words.
fn none2_session() -> (Sat, String) {
    let coins1 = common::root_coins();
    let mut coins2 = coins1.clone();
    let last = coins2.pop().expect("a flip");
    coins2.push(if last == 'H' { 'T' } else { 'H' });
    let words_of = |coins: &str| {
        let e = mr_codec::root::root_from_draws(mr_codec::root::Source::Coins, coins, 0)
            .expect("a root");
        Seed::from_entropy(SeedLanguage::English, &e[..], "")
            .expect("seed")
            .words_text()
            .to_string()
    };
    let (w1, w2) = (words_of(&coins1), words_of(&coins2));
    let e2: [u8; 32] = common::entropy_of(&w2).try_into().expect("32 bytes");
    let master2 = mr_codec::root::root_master(&e2, "").expect("master");
    let d = mr_codec::bip85::grown(&master2, 1, 3).expect("grown");
    let stdin = script(&[
        "",
        "3",
        &coins1,
        "",
        "",
        "",
        "3",
        &coins2,
        "",
        "",
        "",
        "",
        "",
        // the plates password, then root 1's plate (ST-PL-15; ST-PL-16 for B), root 2's (ST-PL-15; ST-PL-16 for D)
        "",
        "y",
        &w1,
        "",
        "",
        "",
        "",
        "y",
        &w2,
        "",
        "",
        "",
        // key B: ST-PL-13; key D's plate
        "",
        "",
        "y",
        &d.words,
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
    let s = common::sit_plan("plan-none2.txt", &stdin);
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    (s, w1.to_string())
}

#[test]
fn ms_verify_ambiguous() {
    let (s, w1) = none2_session();
    let plan = common::fixture("plan-none2.txt");
    let stdin = script(&[&w1, ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &[], &stdin);
    assert_eq!(v.code, 2, "{v:?}");
    let want = "mr-sitting: this plate could be root 1 (alice, creator) or root 2 (alice, creator): run again with one of --root 1, --root 2; the one that exits 0 is this plate's";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
    let v2 = verify(
        &s.rt.0,
        &plan,
        &s.hb,
        &["--root", "1"],
        &script(&[&w1, "", "", ""]),
    );
    assert_eq!(v2.code, 0, "{v2:?}");
}

#[test]
fn ms_verify_hot_letter_a() {
    let t = plan_letter_a();
    let (s, child) = full_session(&t);
    assert_eq!(child.letter(), 0, "the child's letter is A");
    let plan = s.rt.0.join("plan-copy.txt");
    let stdin = script(&[&child.words_text(), ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &[], &stdin);
    assert_eq!(v.code, 0, "{v:?}");
    assert!(
        v.out.starts_with(
            "plate HOT SEED A is the phone wallet seed (alice): matches; its title must read \"HOT SEED A\"\nverify code "
        ),
        "{v:?}"
    );
    assert!(!v.err.contains("is on no plate of this plan"), "{v:?}");
}

#[test]
fn ms_verify_selector_absent() {
    let s = c_session();
    let v = verify(&s.rt.0, &plan_c(), &s.hb, &["--hot"], "");
    assert_eq!(v.code, 2, "{v:?}");
    let want = "mr-sitting: this plan has no phone wallet seed";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
    assert!(!v.err.contains(ST_V_01), "{v:?}");
}

#[test]
fn ms_verify_hot_match() {
    let (s, child) = full_session(&plan_text("plan-full.txt"));
    let plan = s.rt.0.join("plan-copy.txt");
    let c = letter_char(child.letter());
    let stdin = script(&[&child.words_text(), ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &[], &stdin);
    assert_eq!(v.code, 0, "{v:?}");
    let h = hand_back(&s.hb);
    let key = &h.hot.as_ref().expect("a hot block").keys[0];
    let fp = key
        .strip_prefix('[')
        .and_then(|k| k.split('/').next())
        .expect("a fingerprint");
    let want_out = format!(
        "plate HOT SEED {c} is the phone wallet seed (alice): matches; its title must read \"HOT SEED {c}\"\nverify code {}\n",
        verify_code(&h.plan_sha256, "hot", fp)
    );
    assert_eq!(v.out, want_out, "{v:?}");
    assert!(!v.err.contains("passphrase"), "none asked: {v:?}");
}

#[test]
fn ms_verify_hot_mismatch() {
    let (s, child) = full_session(&plan_text("plan-full.txt"));
    let plan = s.rt.0.join("plan-copy.txt");
    // The same top 4 bits (its letter), another seed.
    let mut e = common::entropy_of(&child.words_text());
    *e.last_mut().expect("bytes") ^= 1;
    let other = Seed::from_entropy(SeedLanguage::English, &e, "")
        .expect("seed")
        .words_text();
    assert_eq!(
        Seed::from_entropy(SeedLanguage::English, &e, "")
            .expect("seed")
            .letter(),
        child.letter()
    );
    let v = verify(&s.rt.0, &plan, &s.hb, &[], &script(&[&other, ""]));
    assert_eq!(v.code, 1, "{v:?}");
    let l = letter_char(child.letter());
    let want = format!(
        "this plate has letter {l}; the phone wallet seed does not match it: a wrong passphrase, or another set's seed. Next: (1) type the plate again from the steel; (2) check the passphrase"
    );
    assert!(v.err_lines().iter().any(|x| *x == want), "{v:?}");
    assert!(!v.out.contains("verify code"), "{v:?}");
}

#[test]
fn ms_verify_writes_nothing() {
    let s = c_session();
    let mut before = Vec::new();
    snapshot(&s.rt.0, &mut before);
    let fixtures = common::fixture("plan-c.txt")
        .parent()
        .expect("a folder")
        .to_path_buf();
    snapshot(&fixtures, &mut before);
    let stdin = script(&[&common::c_words(), "", ""]);
    let v = verify(&s.rt.0, &plan_c(), &s.hb, &[], &stdin);
    assert_eq!(v.code, 0, "{v:?}");
    let mut after = Vec::new();
    snapshot(&s.rt.0, &mut after);
    snapshot(&fixtures, &mut after);
    assert_eq!(before, after);
}

/// E-SIT-44: key D (carol, heir) is a grown key with a plate. The session
/// grew it from root 1 with passphrase `r`; the plate typed is seed D grown
/// from root 1 with none (letter D, another seed): ST-V-04's grown form.
#[test]
fn ms_verify_grown_mismatch() {
    let s = root_session("r", "x");
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let plan = common::fixture("plan-root.txt");
    let other = crate::sit_roots::grown("", 3);
    assert_ne!(other.words, crate::sit_roots::grown("r", 3).words);
    let stdin = script(&[other.words.as_str(), ""]);
    let v = verify(&s.rt.0, &plan, &s.hb, &[], &stdin);
    assert_eq!(v.code, 1, "{v:?}");
    let want = "this plate has letter D; key D (carol, heir) does not match it: a wrong passphrase, or another set's seed D. Next: (1) type the plate again from the steel; (2) check the passphrase; (3) if it still fails, the plate may be mis-engraved: the creator regrows seed D from root 1's plate with mr-sitting child (with seed D's own passphrase, if it has one), engraves and checks a fresh plate, and destroys this one. A forgotten passphrase cannot be rebuilt: the seat is lost and needs a new card";
    assert!(v.err_lines().iter().any(|l| l == want), "{v:?}");
    assert!(!v.err.contains("not shown):"), "no passphrase asked: {v:?}");
    assert!(!v.out.contains("verify code"), "{v:?}");
}
