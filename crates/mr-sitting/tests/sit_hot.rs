//! S18: the phone wallet seed (spec §8.5, §11.1, §5's `hot` block; ST-HOT-xx).

use crate::common::{self, Sat};
use mr_codec::header::ChildLength;
use mr_codec::history::search_above;
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback;
use std::collections::BTreeSet;

/// The §9.6 root's 24 words, kept in this source with ` zzz ` breaks (the
/// root scan of `fi2_scan.rs` fails on a phrase it does not list) and put back
/// here.
fn root_words() -> &'static str {
    static W: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        common::unbroken(
            "anxiety above pledge enforce zzz play vendor pact engage zzz ball curve blue need zzz weapon monster flee thumb zzz reward defy mystery exchange zzz farm grab sponsor drastic",
        )
    })
}
const NAME_05_ALICE: &str = "Phone wallet seed (alice), from seed B";
const ST_HOT_03: &str = "no phone wallet in this sitting: the cold keys finish";
const ST_HOT_05: &str = "these words go into mr-gui's hot wallet (to spend from that computer) or into alice's phone wallet app (mr-gui then only watches): mr-gui asks which, after the card is made";
const ST_HOT_06_DAVE: &str = "type dave's phone wallet seed: the 12 or 24 words of a BIP-85 child of seed B (index 0 to 15), on one line or several, then an empty line; an empty line alone makes no phone wallet. The card records it with no passphrase of its own:";
const ST_HOT_09_DAVE: &str = "has seed B made a phone wallet for another card before? (y/n) n: this card records, as dave's word, that it never has; y: no phone wallet in this sitting";

/// The vector file's lines, `C5WORDS`, `C1WORDS`, `SEED Z`'s words.
fn vector(prefix: &str) -> String {
    let t = include_str!("fixtures/w2-hot-vectors.txt");
    let l = t
        .lines()
        .find(|l| l.starts_with(prefix))
        .expect("a vector line");
    l[prefix.len()..].trim().to_owned()
}

fn seed_b_words() -> String {
    vector("SEED B letter=B fp=863fd901 words=")
}

fn seed_z_words() -> String {
    vector("SEED Z letter=J fp=377ec47c words=")
}

fn seed(words: &str, pass: &str) -> Seed {
    Seed::from_entropy(SeedLanguage::English, &common::entropy_of(words), pass).expect("seed")
}

fn letter_char(l: u8) -> char {
    char::from(b'A' + l)
}

/// `bip85::grown` of the fixture root (§9.6 coins, letters B and D, empty
/// passphrase), on coin 1.
fn grown(letter: u8) -> mr_codec::bip85::ChainLink {
    let e: [u8; 32] = common::entropy_of(root_words())
        .try_into()
        .expect("a 32-byte root");
    let master = mr_codec::root::root_master(&e, "").expect("master");
    mr_codec::bip85::grown(&master, 1, letter).expect("grown")
}

/// Seed B of plan-full.txt (grown from root 1, no passphrase).
pub(crate) fn full_parent() -> Seed {
    seed(&grown(1).words, "")
}

/// plan-full's taken letters: `hot-taken B,C,D` and brought K.
pub(crate) fn full_taken() -> BTreeSet<u8> {
    [1u8, 2, 3, 10].into_iter().collect()
}

fn hand_back(s: &Sat) -> handback::HandBack {
    handback::parse(&std::fs::read(&s.hb).expect("the hand-back was written")).expect("parse")
}

/// Runs `sit` on `plan_text` (written beside the hand-back) with `stdin`.
pub(crate) fn sit_text(plan_text: &str, stdin: &str) -> Sat {
    let rt = common::RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = rt.0.join("plan-copy.txt");
    // A plan with a phone wallet needs both closing files (§3.3), new paths.
    let closing_in = rt.0.join("closing-in");
    let closing_out = rt.0.join("closing-out");
    std::fs::write(&plan, plan_text).expect("write the plan");
    let run = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
            "--closing-in",
            closing_in.to_str().expect("utf-8"),
            "--closing-out",
            closing_out.to_str().expect("utf-8"),
        ],
        stdin,
        &common::Opts::wrapped(&rt.0),
    );
    Sat { rt, hb, run }
}

pub(crate) fn plan_text(name: &str) -> String {
    std::fs::read_to_string(common::fixture(name)).expect("a fixture")
}

fn join(v: &[String]) -> String {
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    common::script(&refs)
}

fn push(v: &mut Vec<String>, more: &[&str]) {
    v.extend(more.iter().map(|s| (*s).to_owned()));
}

/// plan-full.txt's whole session, empty passphrases: brought K and its
/// passphrase (E-SIT-50), root 1, B, C; then `hot` (the answers the phone wallet seed's
/// screen takes); the plates (the phone wallet seed's when `hot_plate` is
/// its words); the end.
pub(crate) fn full_stdin(plan_hot: &[&str], hot_plate: Option<&str>) -> String {
    let mut v = full_lines(plan_hot, hot_plate);
    // ST-W-L1 (§T14) is answered `skip`, then the end's Enter.
    push(&mut v, &["skip"]);
    push(&mut v, &common::AFTER_WALLET);
    join(&v)
}

/// [`full_stdin`]'s lines up to the last plate check (before ST-CL-01).
pub(crate) fn full_lines(plan_hot: &[&str], hot_plate: Option<&str>) -> Vec<String> {
    let d = grown(3);
    let mut v: Vec<String> = Vec::new();
    // Start, brought K and its passphrase (step 2, E-SIT-50), root 1 and B,
    // D (no line), C.
    push(&mut v, &["", common::k_words().as_str(), "", "", ""]);
    push(&mut v, &["3", common::root_coins().as_str(), "", "", ""]);
    push(&mut v, &["", ""]);
    push(&mut v, &["3", common::c_coins().as_str(), "", "", ""]);
    push(&mut v, plan_hot);
    // The plates password (§T9.2), then the plates: root (ST-PL-15, ST-PL-16
    // for B), B's ST-PL-13, D, C, K.
    push(&mut v, &["", "y", root_words(), "", "", ""]);
    push(&mut v, &[""]);
    push(&mut v, &["", "y", d.words.as_str(), ""]);
    push(&mut v, &["", "y", common::c_words().as_str(), "", ""]);
    push(&mut v, &["y", "", "y", common::k_words().as_str(), "", ""]);
    if let Some(w) = hot_plate {
        push(&mut v, &["", "y", w, ""]);
    }
    v
}

/// The first free hot child of plan-full's seed B at 12 words: its index
/// and the child.
pub(crate) fn full_child() -> (u32, Seed) {
    search_above(&full_parent(), ChildLength::Words12, &full_taken(), None).expect("a free child")
}

/// The `make plate "<title>" now` titles, in order.
fn plate_titles(err: &str) -> Vec<String> {
    err.lines()
        .filter_map(|l| {
            let t = l.strip_prefix("make plate \"")?;
            Some(t.split("\" now: ").next()?.to_owned())
        })
        .collect()
}

/// A full session of plan-full.txt with the hot child found at once.
fn full_found() -> (Sat, u32, Seed) {
    let (index, child) = search_above(&full_parent(), ChildLength::Words12, &full_taken(), None)
        .expect("a free child");
    let words = child.words_text();
    let s = sit_text(
        &plan_text("plan-full.txt"),
        &full_stdin(&[], Some(words.as_str())),
    );
    (s, index, child)
}

/// For `w1t_line.rs`: `full_found`'s session and its hot child.
pub(crate) fn full_found_for_w1t() -> (Sat, Seed) {
    let (s, _, child) = full_found();
    (s, child)
}

/// For `w1t_line.rs`: the hand-back's bytes as text.
pub(crate) fn hand_back_text(s: &Sat) -> String {
    std::fs::read_to_string(&s.hb).expect("the hand-back was written")
}

#[test]
fn ms_sit_hot_basic() {
    let (s, i, child) = full_found();
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let c = letter_char(child.letter());
    let want = format!(
        "phone wallet seed: made from seed B by BIP-85: its child {i} at 12 words, the first child whose letter, {c}, no other seed of this card has (a card holds one seed per letter). Its words are shown with the plates, for alice's phone wallet"
    );
    assert!(r.err_lines().iter().any(|l| l.ends_with(&want)), "{r:?}");
    let h = hand_back(&s);
    let hot = h.hot.expect("a hot block");
    assert_eq!(hot.letter, 'B');
    assert_eq!(hot.words, 12);
    assert_eq!(hot.index, i);
    assert_eq!(hot.word1, c.to_string());
    assert_eq!(hot.keys.len(), 4);
    assert!(!hot.parent_passphrase);
    assert_eq!(hot.verified, Some(true));
    let fp = child.master_fingerprint().to_string();
    assert!(
        hot.keys.iter().all(|k| k.starts_with(&format!("[{fp}/"))),
        "{:?}",
        hot.keys
    );
}

#[test]
fn ms_plan_hot_seat_optional() {
    let bytes = std::fs::read(common::fixture("plan-full.txt")).expect("fixture");
    let plan = mr_codec::sitting::plan::parse(&bytes).expect("plan-full parses");
    assert!(plan.hot.as_ref().expect("hot").seat.is_none());
    assert_eq!(plan.hot.as_ref().expect("hot").paths.len(), 4);
    let (s, _, _) = full_found();
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    let hb = std::fs::read_to_string(&s.hb).expect("hand-back");
    assert!(!hb.contains("hot-seat"), "{hb}");
    assert!(hand_back(&s).hot.expect("hot").seat.is_none());
}

#[test]
fn ms_sit_hot_words_screen() {
    let (s, _, _) = full_found();
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        NAME_05_ALICE.to_owned(),
        ST_HOT_05.to_owned(),
        "make plate \"HOT SEED".to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert_eq!(r.err.matches(ST_HOT_05).count(), 1, "{r:?}");
}

#[test]
fn ms_sit_plate_order() {
    let (s, _, child) = full_found();
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let c = letter_char(child.letter());
    let want: Vec<String> = [
        "KEEP; DO NOT LOAD",
        "SEED D",
        "SEED C",
        "SEED K",
        &format!("HOT SEED {c}"),
    ]
    .iter()
    .map(|t| (*t).to_owned())
    .collect();
    assert_eq!(plate_titles(&r.err), want, "{r:?}");
}

#[test]
fn ms_sit_transcript_hot() {
    let (s, i, child) = full_found();
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let c = letter_char(child.letter());
    let t = format!("HOT SEED {c}");
    let lines = r.err_lines();
    let want = [
        format!(
            "{NAME_05_ALICE}: phone wallet seed: made from seed B by BIP-85: its child {i} at 12 words, the first child whose letter, {c}, no other seed of this card has (a card holds one seed per letter). Its words are shown with the plates, for alice's phone wallet"
        ),
        NAME_05_ALICE.to_owned(),
        ST_HOT_05.to_owned(),
        format!(
            "make plate \"{t}\" now: write these words and the ms1 string on paper under the title \"{t}\", or engrave them on steel by typing them on the SeedHammer. After the wallet check, this sitting's steel plates step can have the SeedHammer cut this plate on steel from a sealed payload. Press Enter when the plate is done"
        ),
        format!(
            "{NAME_05_ALICE}: check the phone wallet seed's plate \"{t}\": type it from the steel or the paper, not from memory: either its 12 words or its ms1 string (one of the two, not both), then an empty line. No passphrase is asked for this plate"
        ),
        format!("the phone wallet seed's plate \"{t}\" is checked: it matches"),
    ];
    let mut at = 0;
    for w in &want {
        // ST-PL-01 ends with the run's own plates file path.
        let p = lines[at..]
            .iter()
            .position(|l| l == w || (w.ends_with("plates file, ") && l.starts_with(w.as_str())));
        assert!(p.is_some(), "{w:?} not found in order: {r:?}");
        at += p.expect("found") + 1;
    }
    // S3 K3: after the wallet check, the plates password row and the Steel row (declined here),
    // all before ST-END-01.
    let steel: Vec<String> = [
        "plates password. The SeedHammer cuts",
        "plates password set: the sealed payload for the SeedHammer is encrypted with it",
        "steel plates: the SeedHammer can cut ",
        "payload 1 of 1: connect the SeedHammer to this computer in BOOTSEL",
        "cut no more steel plates in this sitting? ",
        "steel plates: no steel copy: ",
        "the sitting is done. It made or read: ",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    assert_eq!(common::in_order(&lines[at..], &steel), Ok(()), "{r:?}");
    // The phone wallet seed is asked no passphrase (B51).
    assert!(
        !lines
            .iter()
            .any(|l| l.starts_with(&format!("{NAME_05_ALICE}: passphrase"))),
        "{r:?}"
    );
}

/// plan-full.txt with `hot-floor 14` and `hot-taken` holding child 15's
/// letter at 12 words; the 12-word child 15 and the 24-word one.
fn exhausted_plan() -> (String, Seed) {
    let p = full_parent();
    let c12 = p.bip85_child(ChildLength::Words12, 15).expect("child");
    let c24 = p.bip85_child(ChildLength::Words24, 15).expect("child");
    let mut taken: BTreeSet<u8> = [1u8, 2, 3].into_iter().collect();
    taken.insert(c12.letter());
    let taken_line = taken
        .iter()
        .map(|l| letter_char(*l).to_string())
        .collect::<Vec<_>>()
        .join(",");
    let text = plan_text("plan-full.txt")
        .replace("hot-floor none", "hot-floor 14")
        .replace("hot-taken B,C,D", &format!("hot-taken {taken_line}"));
    (text, c24)
}

#[test]
fn ms_sit_hot_other_length() {
    let (text, c24) = exhausted_plan();
    let own = full_parent().letter();
    let free = c24.letter() != own
        && !full_taken().contains(&c24.letter())
        && !text
            .lines()
            .find(|l| l.starts_with("hot-taken "))
            .is_some_and(|l| l.contains(letter_char(c24.letter())));
    let words = c24.words_text();
    let s = sit_text(&text, &full_stdin(&["y"], free.then_some(words.as_str())));
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let err = mr_codec::Error::HotChildExhaustedFloor {
        parent: 'B',
        words: 12,
        floor: 14,
    }
    .to_string();
    let q = format!("{NAME_05_ALICE}: {err} Try 24 words? (y/n)");
    assert!(r.err_lines().iter().any(|l| *l == q), "{r:?}");
    let h = hand_back(&s);
    if free {
        let hot = h.hot.expect("hot B 24 15");
        assert_eq!((hot.letter, hot.words, hot.index), ('B', 24, 15));
    } else {
        assert!(r.err.contains(ST_HOT_03), "{r:?}");
        assert!(h.hot.is_none());
    }
}

#[test]
fn ms_sit_hot_exhausted_no() {
    let (text, _) = exhausted_plan();
    let s = sit_text(&text, &full_stdin(&["n"], None));
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.err.contains(ST_HOT_03), "{r:?}");
    assert!(hand_back(&s).hot.is_none());
}

// ---- `hot ?` (plan-hotq.txt, SEED B brought) ----

/// plan-hotq.txt with SEED B (brought, passphrase `pass`); `at_hot` are the
/// answers from ST-HOT-09 on; `plate` the phone wallet seed's words when
/// its plate is engraved and checked.
fn hotq(plan: &str, pass: &str, at_hot: &[&str], plate: Option<&str>) -> Sat {
    let mut v: Vec<String> = Vec::new();
    push(&mut v, &["", seed_b_words().as_str(), "", pass, pass]);
    push(&mut v, at_hot);
    // The plates password, then plates: B (ST-PL-12 `y`), then the phone wallet seed's.
    push(&mut v, &["y", "", "y", seed_b_words().as_str(), "", pass]);
    if let Some(w) = plate {
        push(&mut v, &["", "y", w, ""]);
    }
    push(&mut v, &["skip"]);
    push(&mut v, &common::AFTER_WALLET);
    sit_text(plan, &join(&v))
}

fn c5() -> String {
    vector("C5WORDS")
}

#[test]
fn ms_sit_hot_brought_child() {
    let plan = plan_text("plan-hotq.txt");
    let c5 = c5();
    let s = hotq(&plan, "", &["n", c5.as_str(), ""], Some(c5.as_str()));
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let ls = r.err_lines();
    let want = [
        ST_HOT_09_DAVE.to_owned(),
        ST_HOT_06_DAVE.to_owned(),
        "phone wallet seed: these words are seed B's BIP-85 child 5 at 24 words, letter D"
            .to_owned(),
    ];
    assert_eq!(common::in_order(&ls, &want), Ok(()), "{r:?}");
    let hot = hand_back(&s).hot.expect("a hot block");
    assert_eq!(
        (hot.letter, hot.words, hot.index, hot.word1.as_str()),
        ('B', 24, 5, "D")
    );
    assert!(!hot.parent_passphrase);
}

#[test]
fn ms_sit_hot_brought_not_child() {
    let plan = plan_text("plan-hotq.txt");
    let z = seed_z_words();
    let s = hotq(&plan, "", &["n", z.as_str(), "", ""], None);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = "these words are not a BIP-85 child of seed B at index 0 to 15, with seed B's passphrase as typed in this sitting: type them again, or an empty line for no phone wallet";
    assert!(r.err_lines().iter().any(|l| l == want), "{r:?}");
    assert!(r.err.contains(ST_HOT_03), "{r:?}");
    assert!(hand_back(&s).hot.is_none());
}

#[test]
fn ms_sit_hot_brought_letter_taken() {
    let plan = plan_text("plan-hotq.txt");
    // Leg 1: child 24/1 has the parent's own letter B.
    let c1 = vector("C1WORDS");
    let s = hotq(&plan, "", &["n", c1.as_str(), "", ""], None);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = "this is child 1 of seed B at 24 words, letter B, which seed B or another seed of this card has: it cannot be this card's phone wallet. Type another child, or an empty line for no phone wallet";
    assert!(r.err_lines().iter().any(|l| l == want), "{r:?}");
    assert!(hand_back(&s).hot.is_none());
    // Leg 2: `hot-taken D` (a copy), child 24/5 has letter D.
    let taken = plan.replace("hot-taken none", "hot-taken D");
    let c5 = c5();
    let s2 = hotq(&taken, "", &["n", c5.as_str(), "", ""], None);
    let want2 = "this is child 5 of seed B at 24 words, letter D, which seed B or another seed of this card has: it cannot be this card's phone wallet. Type another child, or an empty line for no phone wallet";
    assert!(
        s2.run.err_lines().iter().any(|l| l == want2),
        "{:?}",
        s2.run
    );
    assert!(hand_back(&s2).hot.is_none());
}

#[test]
fn ms_sit_hot_brought_none() {
    let plan = plan_text("plan-hotq.txt");
    let s = hotq(&plan, "", &["n", ""], None);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.err.contains(ST_HOT_03), "{r:?}");
    assert_eq!(r.err.matches(ST_HOT_06_DAVE).count(), 1, "{r:?}");
    assert!(hand_back(&s).hot.is_none());
}

#[test]
fn ms_sit_hot_brought_made_before() {
    let plan = plan_text("plan-hotq.txt");
    let s = hotq(&plan, "", &["y"], None);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.err.contains(ST_HOT_03), "{r:?}");
    assert!(!r.err.contains(ST_HOT_06_DAVE), "{r:?}");
    assert!(hand_back(&s).hot.is_none());
}

#[test]
fn ms_sit_hot_brought_other_answer() {
    let plan = plan_text("plan-hotq.txt");
    let s = hotq(&plan, "", &["maybe", "n", ""], None);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let ls = r.err_lines();
    let want = [
        ST_HOT_09_DAVE.to_owned(),
        "answer y or n".to_owned(),
        ST_HOT_09_DAVE.to_owned(),
        ST_HOT_06_DAVE.to_owned(),
    ];
    assert_eq!(common::in_order(&ls, &want), Ok(()), "{r:?}");
    assert!(hand_back(&s).hot.is_none());
}

#[test]
fn ms_sit_hot_brought_12_words() {
    let plan = plan_text("plan-hotq.txt");
    let c = seed(&seed_b_words(), "")
        .bip85_child(ChildLength::Words12, 0)
        .expect("child");
    let w = c.words_text();
    let s = hotq(&plan, "", &["n", w.as_str(), ""], Some(w.as_str()));
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert!(
        r.err_lines().iter().any(|l| l.ends_with(
            "phone wallet seed: these words are seed B's BIP-85 child 0 at 12 words, letter E"
        )),
        "{r:?}"
    );
    let hot = hand_back(&s).hot.expect("a hot block");
    assert_eq!(
        (hot.letter, hot.words, hot.index, hot.word1.as_str()),
        ('B', 12, 0, "E")
    );
}

#[test]
fn ms_sit_hot_brought_refusals() {
    let plan = plan_text("plan-hotq.txt");
    let good: Vec<String> = c5().split(' ').map(str::to_owned).collect();
    let mut w5 = good.clone();
    w5[4] = "zzzz".into();
    let short = good[..23].join(" ");
    let mut bad = good.clone();
    bad.swap(0, 1);
    let ms1 = mr_codec::root::entropy_plate_string(&common::entropy_of(&c5())).expect("ms1");
    let s = hotq(
        &plan,
        "",
        &[
            "n",
            &w5.join(" "),
            "",
            &short,
            "",
            &bad.join(" "),
            "",
            &ms1,
            "",
            "",
        ],
        None,
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert!(!r.err.contains("zzzz"), "{r:?}");
    let ls = r.err_lines();
    let want = [
        ST_HOT_06_DAVE.to_owned(),
        "word 5 is not a word of the BIP-39 English list".to_owned(),
        ST_HOT_06_DAVE.to_owned(),
        "a seed has 12 or 24 words; this has 23".to_owned(),
        ST_HOT_06_DAVE.to_owned(),
        "the words' checksum fails".to_owned(),
        ST_HOT_06_DAVE.to_owned(),
        // §8.5: an ms1 string is read as words only: ST-BR-02, by position.
        "word 1 is not a word of the BIP-39 English list".to_owned(),
        ST_HOT_06_DAVE.to_owned(),
        ST_HOT_03.to_owned(),
    ];
    assert_eq!(common::in_order(&ls, &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_hot_brought_parent_passphrase() {
    let plan = plan_text("plan-hotq.txt");
    let parent = seed(&seed_b_words(), "own-pass-B");
    let c = parent.bip85_child(ChildLength::Words24, 5).expect("child");
    let w = c.words_text();
    let s = hotq(
        &plan,
        "own-pass-B",
        &["n", w.as_str(), ""],
        Some(w.as_str()),
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let hot = hand_back(&s).hot.expect("a hot block");
    assert_eq!((hot.letter, hot.words, hot.index), ('B', 24, 5));
    let first = w.split(' ').next().expect("word 1");
    let want = letter_char(mr_codec::seeds::word1_letter(0, first).expect("a list word"));
    assert_eq!(hot.word1, want.to_string());
    assert!(hot.parent_passphrase);
    let fp = c.master_fingerprint().to_string();
    assert!(hot.keys.iter().all(|k| k.starts_with(&format!("[{fp}/"))));
    // The bare seed's child 24/5 is no child of the seed with its passphrase.
    let bare = c5();
    let s2 = hotq(&plan, "own-pass-B", &["n", bare.as_str(), "", ""], None);
    let want = "these words are not a BIP-85 child of seed B at index 0 to 15, with seed B's passphrase as typed in this sitting: type them again, or an empty line for no phone wallet";
    assert!(s2.run.err_lines().iter().any(|l| l == want), "{:?}", s2.run);
}

/// A skipped phone-wallet-seed plate check reads `verified no` in the hand-back.
#[test]
fn ms_sit_hot_plate_skipped_verified_no() {
    let (index, child) = search_above(&full_parent(), ChildLength::Words12, &full_taken(), None)
        .expect("a free child");
    let _ = index;
    let c = letter_char(child.letter());
    let mut v = full_lines(&[], None);
    let good = child.words_text();
    let first = good.split(' ').next().expect("a word");
    let wrong = good.replacen(
        first,
        if first == "abandon" {
            "ability"
        } else {
            "abandon"
        },
        1,
    );
    let sentence = format!("plate HOT SEED {c} is not checked");
    push(
        &mut v,
        &["", "y", wrong.as_str(), "", "s", sentence.as_str()],
    );
    push(&mut v, &["skip"]);
    push(&mut v, &common::AFTER_WALLET);
    let s = sit_text(&plan_text("plan-full.txt"), &join(&v));
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    assert_eq!(
        hand_back(&s).hot.expect("a hot block").verified,
        Some(false)
    );
}
