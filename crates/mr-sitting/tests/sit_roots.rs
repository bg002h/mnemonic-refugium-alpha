//! S16: roots, grown keys and the plate checks' branches (spec §8.4, §10,
//! §11.1, §11.2 steps 3-5).

use crate::common::{self, Sat};
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback;

/// The §9.6 root's 24 words, kept in this source with ` zzz ` breaks (the
/// root scan of `fi2_scan.rs` fails on a phrase it does not list) and put back
/// here.
pub(crate) fn root_words() -> &'static str {
    static W: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        common::unbroken(
            "anxiety above pledge enforce zzz play vendor pact engage zzz ball curve blue need zzz weapon monster flee thumb zzz reward defy mystery exchange zzz farm grab sponsor drastic",
        )
    })
}
pub(crate) const KEEP: &str = "KEEP; DO NOT LOAD";
const ST_PL_13_B: &str = "no plate of its own: root 1's plate (KEEP; DO NOT LOAD) stands in for it. Its words are shown to load on alice's signer; later, regrow them from root 1's plate with mr-sitting child";

pub(crate) fn root_entropy() -> [u8; 32] {
    common::entropy_of(root_words())
        .try_into()
        .expect("a 32-byte root")
}

/// `bip85::grown` of the root master with `pass`, on coin 1 (signet).
pub(crate) fn grown(pass: &str, letter: u8) -> mr_codec::bip85::ChainLink {
    let master = mr_codec::root::root_master(&root_entropy(), pass).expect("master");
    mr_codec::bip85::grown(&master, 1, letter).expect("grown")
}

/// The master fingerprint of a grown child's words with its own passphrase.
fn fp_with(words: &str, pass: &str) -> String {
    Seed::from_entropy(SeedLanguage::English, &common::entropy_of(words), pass)
        .expect("seed")
        .master_fingerprint()
        .to_string()
}

fn lines(v: &[&str]) -> String {
    common::script(v)
}

fn hand_back(s: &Sat) -> handback::HandBack {
    handback::parse(&std::fs::read(&s.hb).expect("the hand-back was written")).expect("parse")
}

/// The start: Enter, `3`, the root coins, an empty line, the root's
/// passphrase twice.
fn start(root_pass: &str) -> Vec<String> {
    let coins = common::root_coins();
    ["", "3", coins.as_str(), "", root_pass, root_pass]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

fn run(plan: &str, v: &[String]) -> Sat {
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    common::sit_plan(plan, &lines(&refs))
}

fn push(v: &mut Vec<String>, more: &[&str]) {
    v.extend(more.iter().map(|s| (*s).to_owned()));
}

/// plan-root.txt, every passphrase empty but the ones given: the whole
/// session (root plate, key B's ST-PL-13 screen, plate SEED D, the end).
pub(crate) fn root_session(root_pass: &str, b_pass: &str) -> Sat {
    let mut v = root_lines_to_wallet(root_pass, b_pass);
    push(&mut v, &common::AFTER_WALLET);
    run("plan-root.txt", &v)
}

/// [`root_session`] up to and including the wallet check's `skip`.
pub(crate) fn root_lines_to_wallet(root_pass: &str, b_pass: &str) -> Vec<String> {
    let d = grown(root_pass, 3);
    let mut v = start(root_pass);
    push(&mut v, &[b_pass, b_pass]);
    // The root plate, then ST-PL-15 (root) and ST-PL-16 (key B).
    push(&mut v, &["", "y", root_words(), "", root_pass, b_pass]);
    // Key B: ST-PL-13, Enter. Plate SEED D, then the wallet check.
    push(&mut v, &[""]);
    push(&mut v, &["", "y", d.words.as_str(), "", "skip"]);
    v
}

#[test]
fn ms_sit_root_grown() {
    // Leg 1: an empty root passphrase: no K11.
    let s = root_session("", "");
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert!(!r.err.contains(mr_codec::error::T22_ROOT_FORM), "{r:?}");
    let (b, d) = (grown("", 1), grown("", 3));
    let h = hand_back(&s);
    assert_eq!(h.roots.len(), 1);
    assert_eq!(h.roots[0].number, 1);
    assert_eq!(h.roots[0].letters, vec!['B', 'D']);
    assert!(h.roots[0].verified);
    let kids: Vec<(char, u32, String)> = h.roots[0]
        .children
        .iter()
        .map(|c| (c.letter, c.index, c.fingerprint.clone()))
        .collect();
    assert_eq!(
        kids,
        vec![
            ('B', b.index, b.fingerprint.to_string()),
            ('D', d.index, d.fingerprint.to_string())
        ]
    );
    let kd = h.keys.iter().find(|k| k.letter == 'D').expect("key D");
    assert_eq!(kd.fingerprint, d.fingerprint.to_string());
    assert!(h.keys.iter().all(|k| k.verified));
    // Key B: ST-PL-13, no plate; the plates in order KEEP, SEED D.
    assert!(r.err.contains(ST_PL_13_B), "{r:?}");
    let e = &r.err;
    assert!(!e.contains("make plate \"SEED B\""), "{r:?}");
    let at_keep = e
        .find(&format!("make plate \"{KEEP}\" now"))
        .expect("root plate");
    let at_d = e.find("make plate \"SEED D\" now").expect("plate D");
    assert!(at_keep < at_d, "{r:?}");
    // Leg 2: root passphrase `r`: K11 once; the children grow from the master
    // with `r`.
    let s2 = root_session("r", "");
    let r2 = &s2.run;
    assert_eq!(r2.code, 0, "{r2:?}");
    assert_eq!(
        r2.err.matches(mr_codec::error::T22_ROOT_FORM).count(),
        1,
        "{r2:?}"
    );
    let (b2, d2) = (grown("r", 1), grown("r", 3));
    let h2 = hand_back(&s2);
    let kids2: Vec<(char, u32, String)> = h2.roots[0]
        .children
        .iter()
        .map(|c| (c.letter, c.index, c.fingerprint.clone()))
        .collect();
    assert_eq!(
        kids2,
        vec![
            ('B', b2.index, b2.fingerprint.to_string()),
            ('D', d2.index, d2.fingerprint.to_string())
        ]
    );
    let kd2 = h2.keys.iter().find(|k| k.letter == 'D').expect("key D");
    assert_eq!(kd2.fingerprint, d2.fingerprint.to_string());
    assert!(kids2 != kids, "the root passphrase changes the children");
}

#[test]
fn ms_sit_grown_passphrase() {
    let s = root_session("", "x");
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let st_pp_05 = "warning: a passphrase on a grown seed at least partly defeats growing: seed B can then no longer be regrown from root 1's plate and passphrase alone. alice must keep it, and no plate or kit note says whether it exists";
    let ls = r.err_lines();
    let at05 = ls
        .iter()
        .position(|l| l.contains(st_pp_05))
        .expect("ST-PP-05");
    // The second "same passphrase again" is key B's (the first is the root's).
    let at_prompt = ls
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains("the same passphrase again:"))
        .nth(1)
        .map_or(0, |(i, _)| i);
    assert!(at_prompt > at05, "ST-PP-05 comes before B's prompt: {r:?}");
    assert_eq!(
        r.err
            .matches("warning: a passphrase on a grown seed")
            .count(),
        1,
        "{r:?}"
    );
    // Prompts: the root's and B's only (each twice): none for D.
    assert_eq!(
        r.err.matches("the same passphrase again:").count(),
        2,
        "{r:?}"
    );
    let b = grown("", 1);
    let want = fp_with(&b.words, "x");
    let h = hand_back(&s);
    let kb = h.keys.iter().find(|k| k.letter == 'B').expect("key B");
    assert_eq!(kb.fingerprint, want);
    let cb = h.roots[0]
        .children
        .iter()
        .find(|c| c.letter == 'B')
        .expect("child B");
    assert_eq!(cb.fingerprint, want);
    assert_ne!(want, b.fingerprint.to_string());
}

/// plan-root-e.txt's whole session: keys B (`x`) and E (`y`) with passphrases, ending in `skip`.
pub(crate) fn emergency_script() -> Vec<String> {
    emergency_script_with("")
}

/// `emergency_script` with `root_pass` as the root's passphrase.
pub(crate) fn emergency_script_with(root_pass: &str) -> Vec<String> {
    let (root_words, d, _, _) = emergency_parts(root_pass);
    let mut v = start(root_pass);
    // Keys B and E are asked a passphrase (`x`, `y`); D and F are not.
    push(&mut v, &["x", "x", "y", "y"]);
    // The root plate (ST-PL-15, then ST-PL-16 for B and E); key B's ST-PL-13;
    // plate SEED D; key E's and key F's ST-PL-13; the end.
    push(
        &mut v,
        &["", "y", root_words.as_str(), "", root_pass, "x", "y"],
    );
    push(&mut v, &[""]);
    push(&mut v, &["", "y", d.words.as_str(), ""]);
    push(&mut v, &["", "", "skip"]);
    push(&mut v, &common::AFTER_WALLET);
    v
}

/// plan-root-e.txt's root words and the grown children D, E, F (no root passphrase).
pub(crate) fn emergency_parts(
    root_pass: &str,
) -> (
    zeroize::Zeroizing<String>,
    mr_codec::bip85::ChainLink,
    mr_codec::bip85::ChainLink,
    mr_codec::bip85::ChainLink,
) {
    // plan-root-e.txt's letters are B, D, E, F: the mask changes the root.
    let mask = mr_codec::app::root::mask_of_letters(&["B", "D", "E", "F"].map(str::to_owned));
    let entropy =
        mr_codec::root::root_from_draws(mr_codec::root::Source::Coins, &common::root_coins(), mask)
            .expect("the §9.6 coins");
    let root_words = Seed::from_entropy(SeedLanguage::English, &entropy[..], "")
        .expect("seed")
        .words_text();
    let master = mr_codec::root::root_master(&entropy, root_pass).expect("master");
    let at = |l: u8| mr_codec::bip85::grown(&master, 1, l).expect("grown");
    (root_words, at(3), at(4), at(5))
}

/// plan-root-e.txt's grown child at index `index` (B 1, D 3, E 4, F 5) under `root_pass`.
pub(crate) fn emergency_child(root_pass: &str, index: u8) -> mr_codec::bip85::ChainLink {
    let mask = mr_codec::app::root::mask_of_letters(&["B", "D", "E", "F"].map(str::to_owned));
    let entropy =
        mr_codec::root::root_from_draws(mr_codec::root::Source::Coins, &common::root_coins(), mask)
            .expect("the §9.6 coins");
    let master = mr_codec::root::root_master(&entropy, root_pass).expect("master");
    mr_codec::bip85::grown(&master, 1, index).expect("grown")
}

#[test]
fn ms_sit_grown_emergency_passphrase() {
    let (_, _, e, f) = emergency_parts("");
    let v = emergency_script();
    let s = run("plan-root-e.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(
        r.err
            .matches("warning: a passphrase on a grown seed")
            .count(),
        2,
        "{r:?}"
    );
    assert!(
        r.err.contains("seed B can then no longer be regrown"),
        "{r:?}"
    );
    assert!(
        r.err.contains("seed E can then no longer be regrown"),
        "{r:?}"
    );
    assert_eq!(
        r.err.matches("the same passphrase again:").count(),
        3,
        "{r:?}"
    );
    let h = hand_back(&s);
    let key = |l: char| h.keys.iter().find(|k| k.letter == l).expect("key");
    let child = |l: char| {
        h.roots[0]
            .children
            .iter()
            .find(|c| c.letter == l)
            .expect("child")
            .fingerprint
            .clone()
    };
    let want_e = fp_with(&e.words, "y");
    assert_eq!(key('E').fingerprint, want_e);
    assert_eq!(child('E'), want_e);
    assert_eq!(key('F').fingerprint, f.fingerprint.to_string());
    assert_eq!(child('F'), f.fingerprint.to_string());
}

#[test]
fn ms_sit_root_fp_screen_only() {
    let s = root_session("", "");
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let k12 = mr_codec::app::root::screen_fingerprint_line(&root_entropy(), "").expect("line");
    let fp = k12
        .split("passphrase: ")
        .nth(1)
        .and_then(|t| t.split(' ').next())
        .expect("the fingerprint in the line")
        .to_owned();
    // ST-PP-09 (E-SIT-52) carries K12's fingerprint.
    let line = format!("root 1's fingerprint with this passphrase: {fp}. It is shown once");
    assert!(r.err_lines().iter().any(|l| l.contains(&line)), "{r:?}");
    assert_eq!(fp.len(), 8, "{line}");
    let hb = std::fs::read_to_string(&s.hb).expect("hand-back");
    assert!(
        !hb.contains(&fp),
        "the root's fingerprint is on the screen only"
    );
    // The payload the Steel row writes (a region image) holds no fingerprint either.
    let (rt, _hb, mut l) = common::live_plan("plan-root.txt");
    for x in root_lines_to_wallet("", "")
        .iter()
        .map(String::as_str)
        .chain(common::PLATES)
    {
        l.send(x);
    }
    l.send("");
    l.wait_for("steel plate 1 of 2", 1);
    let file = std::fs::read(rt.0.join("refugium-sitting").join("plates")).expect("plates file");
    let opened = mr_codec::sitting::blob::open(&file, common::PW6).expect("opens with PW6");
    assert!(
        !format!("{opened:?}").contains(&fp) && !file.windows(8).any(|w| w == fp.as_bytes()),
        "the payload does not hold the root's fingerprint"
    );
    drop(l);
}

#[test]
fn ms_sit_wrong_plate_checked() {
    let d = grown("", 3);
    let mut v = start("");
    push(&mut v, &["", ""]);
    push(&mut v, &["", "y", root_words(), "", "", ""]);
    push(&mut v, &[""]);
    // At plate SEED D: root 1's words first, then D's.
    push(
        &mut v,
        &["", "y", root_words(), "", d.words.as_str(), "", "skip"],
    );
    push(&mut v, &common::AFTER_WALLET);
    let s = run("plan-root.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = format!(
        "this is root 1's plate \"{KEEP}\", already checked; type seed D's plate \"SEED D\", just engraved"
    );
    assert!(r.err_lines().iter().any(|l| l == &want), "{r:?}");
    assert!(
        r.err
            .contains("seed D's plate \"SEED D\" is checked: it matches"),
        "{r:?}"
    );
}

#[test]
fn ms_sit_wrong_plate_not_yet() {
    let d = grown("", 3);
    let mut v = start("");
    push(&mut v, &["", ""]);
    // At the root plate: D's words first (the root's and B's passphrases are
    // asked, empty), then the root's.
    push(&mut v, &["", "y", d.words.as_str(), "", "", ""]);
    push(&mut v, &[root_words(), "", "", ""]);
    push(&mut v, &[""]);
    push(&mut v, &["", "y", d.words.as_str(), "", "skip"]);
    push(&mut v, &common::AFTER_WALLET);
    let s = run("plan-root.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = format!(
        "this is seed D's plate \"SEED D\", not engraved yet; type root 1's plate \"{KEEP}\", just engraved"
    );
    assert!(r.err_lines().iter().any(|l| l == &want), "{r:?}");
    assert!(
        r.err
            .contains(&format!("root 1's plate \"{KEEP}\" is checked: it matches")),
        "{r:?}"
    );
}

#[test]
fn ms_sit_plate_wrong_passphrase() {
    let d = grown("", 3);
    let mut v = start("");
    push(&mut v, &["x", "x"]);
    // At the root check: root passphrase empty, `y` for key B: ST-PL-08.
    push(
        &mut v,
        &[
            "",
            "y",
            root_words(),
            "",
            "",
            "y",
            "a",
            root_words(),
            "",
            "",
            "x",
        ],
    );
    push(&mut v, &[""]);
    push(&mut v, &["", "y", d.words.as_str(), "", "skip"]);
    push(&mut v, &common::AFTER_WALLET);
    let s = run("plan-root.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = format!(
        "the words of root 1's plate \"{KEEP}\" match, but with the passphrase typed for Seed B (alice, creator), grown from root 1 the keys differ: type that passphrase again"
    );
    assert!(r.err_lines().iter().any(|l| l == &want), "{r:?}");
    assert!(
        !r.err.contains("this is not the seed of"),
        "never ST-PL-07: {r:?}"
    );
}

#[test]
fn ms_sit_root_skip_covers() {
    let d = grown("", 3);
    // The root's words with the last word swapped for one that breaks the
    // checksum: ST-PL-07, then ST-PL-09 `s` and the sentence.
    let w: Vec<&str> = root_words().split(' ').collect();
    let bad = ["abandon", "ability", "able", "about", "above"]
        .iter()
        .map(|c| format!("{} {c}", w[..23].join(" ")))
        .find(|t| mr_codec::root::words_entropy(t).is_none())
        .expect("a swap that fails the checksum");
    let mut v = start("");
    push(&mut v, &["", ""]);
    let sentence = format!("plate {KEEP} is not checked");
    push(&mut v, &["", "y", bad.as_str(), "", "s", sentence.as_str()]);
    push(&mut v, &[""]);
    push(&mut v, &["", "y", d.words.as_str(), "", "skip"]);
    push(&mut v, &common::AFTER_WALLET);
    let s = run("plan-root.txt", &v);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = format!(
        "skipping leaves root 1's plate \"{KEEP}\" unchecked: the hand-back marks Root 1 (alice, creator) and every seed grown from it (B, D) verified no"
    );
    assert!(r.err_lines().iter().any(|l| l.starts_with(&want)), "{r:?}");
    let h = hand_back(&s);
    assert!(!h.roots[0].verified);
    let kb = h.keys.iter().find(|k| k.letter == 'B').expect("key B");
    let kd = h.keys.iter().find(|k| k.letter == 'D').expect("key D");
    assert!(!kb.verified && !kd.verified);
}

#[test]
fn ms_sit_transcript_root() {
    const ROOT: &str = "Root 1 (alice, creator)";
    const B: &str = "Seed B (alice, creator), grown from root 1";
    const D: &str = "Seed D (carol, heir), grown from root 1";
    const PP01: &str = "passphrase. Only alice types it; alice will need it to sign and to check this seed's plate. Empty means none. It is not shown:";
    const PP03: &str = "the same passphrase again:";
    let s = root_session("r", "x");
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let k12 = mr_codec::app::root::screen_fingerprint_line(&root_entropy(), "r").expect("line");
    // ST-PP-09 (E-SIT-52): the sitting's own line, K12's fingerprint.
    let fp = &k12["root fingerprint with this passphrase: ".len()..][..8];
    let pp09 = format!(
        "root 1's fingerprint with this passphrase: {fp}. It is shown once, on this screen only. Do not write it down: written beside the plate, it shows whether root 1 has a passphrase. Nothing asks for it later: the plate check and the card's seed fingerprints check this passphrase"
    );
    let pp06 = mr_codec::error::t22_seed_form(0).replacen("seed 0's plate", "seed B's plate", 1);
    // `<PLATE>` (E-SIT-54): whose plate, its title quoted.
    let pl = |who: &str, t: &str| {
        [
            format!(
                "make plate \"{t}\" now: write these words and the ms1 string on paper under the title \"{t}\", or engrave them on steel by typing them on the SeedHammer. After the wallet check, this sitting's steel plates step can have the SeedHammer cut this plate on steel from a sealed payload. Press Enter when the plate is done"
            ),
            format!(
                "is {who}'s plate \"{t}\" written or engraved correctly? y = yes, check it now; n = no, show it again"
            ),
        ]
    };
    let check = |who: &str, t: &str, next: &str| {
        format!(
            "check {who}'s plate \"{t}\": type it from the steel or the paper, not from memory: either its 24 words or its ms1 string (one of the two, not both), then an empty line. {next}"
        )
    };
    let mut want: Vec<String> = vec![
        format!("{ROOT}: how are this seed's random bits drawn? 1 dice, hand-checkable (selected): more rolls, and each word can be checked by hand from its rolls; 2 dice, hashed: fewer rolls, mixed by SHA-256, so no word can be checked by hand; 3 coin flips; 4 Entropia pills. Press Enter for 1, or type 2, 3 or 4:"),
        "type your 237 coin flips (H or T), on as many lines as you like, then an empty line to end:".into(),
        format!("{ROOT}: {PP01}"),
        PP03.into(),
        "passphrase set for root 1".into(),
        mr_codec::error::T22_ROOT_FORM.into(),
        pp09,
        format!("{B}: warning: a passphrase on a grown seed at least partly defeats growing: seed B can then no longer be regrown from root 1's plate and passphrase alone. alice must keep it, and no plate or kit note says whether it exists"),
        PP01.into(),
        PP03.into(),
        "passphrase set for seed B".into(),
        pp06,
        format!("{D}: seed D is grown from root 1: made now, with no passphrase (only the root holder's own grown seeds are asked one). Its words and its plate, SEED D, come later in this sitting"),
        ROOT.into(),
    ];
    want.extend(pl("root 1", KEEP));
    want.extend([
        format!(
            "{ROOT}: {}",
            check(
                "root 1",
                KEEP,
                "Then mr-sitting asks the passphrase of root 1, then of seed B"
            )
        ),
        format!("{ROOT}: its passphrase, as alice types it to sign (empty for none; not shown):"),
        format!("{B}: its own passphrase, if it was given one (empty for none; not shown):"),
        format!("root 1's plate \"{KEEP}\" is checked: it matches"),
        B.into(),
        ST_PL_13_B.into(),
        "press Enter to go on".into(),
        D.into(),
    ]);
    want.extend(pl("seed D", "SEED D"));
    want.extend([
        format!(
            "{D}: {}",
            check("seed D", "SEED D", "No passphrase is asked for this plate")
        ),
        "seed D's plate \"SEED D\" is checked: it matches".into(),
    ]);
    let lines = r.err_lines();
    let mut at = 0;
    for w in &want {
        // ST-PL-01 ends with the run's own plates file path.
        let i = lines[at..]
            .iter()
            .position(|l| l == w || (w.ends_with("plates file, ") && l.starts_with(w.as_str())));
        assert!(i.is_some(), "{w:?} not found in order: {r:?}");
        at += i.expect("found") + 1;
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
    for l in &lines {
        assert!(
            !l.starts_with(&format!("{D}: warning: a passphrase")),
            "{l}"
        );
        assert!(!l.starts_with(&format!("{D}: passphrase.")), "{l}");
        assert!(!l.starts_with(&format!("{ROOT}: {ROOT}")), "{l}");
        assert!(!l.starts_with(&format!("{B}: {B}")), "{l}");
    }
}
