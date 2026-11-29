//! The W1 walk fold (Brian's walk 2026-11-18, spec E-SIT-47 … E-SIT-58):
//! the texts and defaults the walk changed, each row through the binary.

use crate::common::{self, Opts, RuntimeDir};
use crate::sit_hot::{full_child, full_lines, full_stdin, plan_text, sit_text};

fn has(lines: &[String], want: &str) -> bool {
    lines.iter().any(|l| l.contains(want))
}

fn pos(lines: &[String], want: &str) -> usize {
    lines
        .iter()
        .position(|l| l.contains(want))
        .unwrap_or_else(|| panic!("no line holds {want:?}:\n{}", lines.join("\n")))
}

/// The C answers with the plate check typed as `plate` (lines), then `rest`.
fn c_with_plate(plate: &[&str], rest: &[&str]) -> common::Sat {
    let coins = common::c_coins();
    let mut v: Vec<&str> = vec!["", "3", &coins, "", "", "", "", "y"];
    v.extend_from_slice(plate);
    v.extend_from_slice(rest);
    v.extend_from_slice(&common::AFTER_WALLET);
    common::sit_plan("plan-c.txt", &common::script(&v))
}

/// E-SIT-47, E-SIT-48 (divergences 2, 3): under an 8 MiB memlock limit,
/// `--help`, a refused plan and `root` print no ST-HARD-01 (W1b: the lock
/// holds).
#[test]
fn ms_walk_hardening_secret_paths() {
    let rt = RuntimeDir::new();
    let mut o = Opts::wrapped(&rt.0);
    o.memlock_8m = true;
    let help = common::run(&common::sitting_bin(), &["--help"], "", &o);
    assert_eq!(help.code, 0, "{help:?}");
    assert!(!help.err.contains("warning: could not"), "{help:?}");
    let missing = rt.0.join("no-such-plan");
    let hb = rt.0.join("hb");
    let refused = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            missing.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        "",
        &o,
    );
    assert_eq!(refused.code, 2, "{refused:?}");
    assert!(!refused.err.contains("warning: could not"), "{refused:?}");
    let root = common::run(
        &common::sitting_bin(),
        &[
            "root",
            "--network",
            "signet",
            "--letters",
            "B,D",
            "--from",
            "coins",
        ],
        &format!("{}\n\n", common::root_coins()),
        &o,
    );
    assert_eq!(root.code, 0, "{root:?}");
    // W1b: the lock holds at 8 MiB, so `root` prints no ST-HARD-01 either.
    assert!(!root.err.contains("warning: could not"), "{root:?}");
}

/// plan-full's session (the hot child found at once), `later`.
fn full() -> common::Sat {
    let (_, child) = full_child();
    let w = child.words_text();
    sit_text(
        &plan_text("plan-full.txt"),
        &full_stdin(&[], Some(w.as_str())),
    )
}

/// E-SIT-49, E-SIT-50 (divergences 4, 4+, 5, 11): the brought seed's screen
/// says which letters end the session; its passphrase follows its letter,
/// before root 1's method.
#[test]
fn ms_walk_brought_letter_and_passphrase() {
    let s = full();
    let r = &s.run;
    let l = r.err_lines();
    let br12 = pos(
        &l,
        "the plan needs no particular letter for this seed: its letter is read from its words (the first 4 bits of its entropy, A to P), and any letter is fine but B, C or D, which this card's other seeds have: one of those ends the session, before any draw",
    );
    let br01 = pos(&l, "type this seed's 12 or 24 words, or its ms1 string");
    let br06 = pos(&l, "its letter is K (read from its words)");
    let pp02 = pos(
        &l,
        "passphrase. Only dave types it: exactly the passphrase this seed already uses, or nothing if it has none. A new passphrase here makes another wallet, not this seed's. It is not shown:",
    );
    let pp07 = pos(&l, "no passphrase: seed K has none");
    let m01 = pos(&l, "how are this seed's random bits drawn?");
    assert!(
        br12 < br01 && br01 < br06 && br06 < pp02 && pp02 < pp07 && pp07 < m01,
        "{r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-50, ST-BR-12 (reviewer I-1, I-2): two brought seeds. The first's
/// passphrase comes before the second's screen, and the second's ST-BR-12
/// names the first's letter (one letter: "but K").
#[test]
fn ms_walk_two_brought_order() {
    let k = common::k_words();
    let b = common::b_words();
    let s = common::sit_plan(
        "plan-kk.txt",
        &common::script(&["", &k, "", "", "", &b, "", "", ""]),
    );
    let r = &s.run;
    let l = r.err_lines();
    let br12_1 = pos(
        &l,
        "Brought seed (dave, heir): the plan needs no particular letter for this seed: its letter is read from its words (the first 4 bits of its entropy, A to P)",
    );
    assert!(!l[br12_1].contains("any letter is fine"), "{r:?}");
    let after = |from: usize, want: &str| -> usize { from + 1 + pos(&l[from + 1..], want) };
    let br01 = after(br12_1, "type this seed's 12 or 24 words, or its ms1 string");
    let letter = after(br01, "its letter is K (read from its words)");
    let pp02 = after(
        letter,
        "passphrase. Only dave types it: exactly the passphrase this seed already uses, or nothing if it has none. A new passphrase here makes another wallet, not this seed's. It is not shown:",
    );
    let pp07 = after(pp02, "no passphrase: seed K has none");
    let br12_2 = after(
        pp07,
        "Brought seed (erin, heir): the plan needs no particular letter for this seed: its letter is read from its words (the first 4 bits of its entropy, A to P), and any letter is fine but K, which this card's other seeds have: one of those ends the session, before any draw",
    );
    assert!(br12_2 > pp07, "{r:?}");
}

/// E-SIT-52, E-SIT-53, E-SIT-57 (divergences 6-10): the method's meanings,
/// every passphrase's outcome, root 1's own fingerprint line, seed D's line.
#[test]
fn ms_walk_passphrase_and_grown_lines() {
    let s = full();
    let r = &s.run;
    let l = r.err_lines();
    assert!(
        has(
            &l,
            "how are this seed's random bits drawn? 1 dice, hand-checkable (selected): more rolls, and each word can be checked by hand from its rolls; 2 dice, hashed: fewer rolls, mixed by SHA-256, so no word can be checked by hand; 3 coin flips; 4 Entropia pills. Press Enter for 1, or type 2, 3 or 4:"
        ),
        "{r:?}"
    );
    for who in ["root 1", "seed B", "seed C", "seed K"] {
        assert!(
            has(&l, &format!("no passphrase: {who} has none")),
            "{who}: {r:?}"
        );
    }
    let fp = l
        .iter()
        .find_map(|x| {
            x.split("root 1's fingerprint with this passphrase: ")
                .nth(1)
        })
        .unwrap_or_else(|| panic!("no ST-PP-09: {r:?}"));
    assert!(fp[..8].chars().all(|c| c.is_ascii_hexdigit()), "{fp}");
    assert_eq!(
        &fp[8..],
        ". It is shown once, on this screen only. Do not write it down: written beside the plate, it shows whether root 1 has a passphrase. Nothing asks for it later: the plate check and the card's seed fingerprints check this passphrase"
    );
    assert!(!r.err.contains("compare it with what `mr child`"), "{r:?}");
    let d = pos(
        &l,
        "seed D is grown from root 1: made now, with no passphrase (only the root holder's own grown seeds are asked one). Its words and its plate, SEED D, come later in this sitting",
    );
    assert!(
        l[d - 1].ends_with("Seed D (carol, heir), grown from root 1")
            || l[d].starts_with("Seed D (carol, heir), grown from root 1"),
        "{r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-56 (divergence 12): ST-HOT-04's form (a).
#[test]
fn ms_walk_hot_found_text() {
    let s = full();
    let r = &s.run;
    let (i, child) = full_child();
    let c = char::from(b'A' + child.letter());
    assert!(
        has(
            &r.err_lines(),
            &format!(
                "phone wallet seed: made from seed B by BIP-85: its child {i} at 12 words, the first child whose letter, {c}, no other seed of this card has (a card holds one seed per letter). Its words are shown with the plates, for alice's phone wallet"
            )
        ),
        "{r:?}"
    );
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-54 (divergences 13a-13e, 13g): root 1's plate screen.
#[test]
fn ms_walk_root_plate_screen() {
    let s = full();
    let r = &s.run;
    let l = r.err_lines();
    let p18 = pos(
        &l,
        "the 24 words above are root 1's seed; the ms1 string under them is the same seed, written another way (codex32): either one alone restores root 1. Root 1 is never loaded on a signer: its plate is kept to make again the seeds grown from it (B and D), with mr-sitting child",
    );
    let p19 = pos(
        &l,
        "these are secrets: anyone who reads the words or the ms1 string can make root 1 and the seeds grown from it again (with root 1's passphrase, if it has one) and sign with them. Show them to no one, and photograph neither",
    );
    let p01 = pos(
        &l,
        "make plate \"KEEP; DO NOT LOAD\" now: write these words and the ms1 string on paper under the title \"KEEP; DO NOT LOAD\", or engrave them on steel by typing them on the SeedHammer. After the wallet check, this sitting's steel plates step can have the SeedHammer cut this plate on steel from a sealed payload. Press Enter when the plate is done",
    );
    let p02 = pos(
        &l,
        "is root 1's plate \"KEEP; DO NOT LOAD\" written or engraved correctly? y = yes, check it now; n = no, show it again",
    );
    let p03 = pos(
        &l,
        "check root 1's plate \"KEEP; DO NOT LOAD\": type it from the steel or the paper, not from memory: either its 24 words or its ms1 string (one of the two, not both), then an empty line. Then mr-sitting asks the passphrase of root 1, then of seed B",
    );
    let p04 = pos(
        &l,
        "root 1's plate \"KEEP; DO NOT LOAD\" is checked: it matches",
    );
    assert!(
        p18 < p19 && p19 < p01 && p01 < p02 && p02 < p03 && p03 < p04,
        "{r:?}"
    );
    // E-SIT-59 (divergence 13f): the ms1 string, 10 groups, then the rest.
    let m = l[..p18]
        .iter()
        .rposition(|x| x.starts_with("ms1"))
        .expect("the ms1 line");
    assert_eq!(l[m].split(' ').count(), 10, "{}", l[m]);
    assert_eq!(m + 2, p18, "{r:?}");
    assert!(l[m + 1].split(' ').count() <= 10, "{}", l[m + 1]);
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-54, E-SIT-55 (divergence 14b): a refused plate names its reason
/// and place; another seed names the first word that differs.
#[test]
fn ms_walk_plate_refusal_reasons() {
    let words = common::c_words();
    let ws: Vec<&str> = words.split(' ').collect();
    let short = ws[..23].join(" ");
    let k = common::k_words();
    let s = c_with_plate(
        &[&short, "", "a", &k, "", "", "a", &words, "", "", "skip"],
        &[],
    );
    let r = &s.run;
    let l = r.err_lines();
    let a = pos(
        &l,
        "seed C's plate \"SEED C\" was not read: it has 23 words; this plate has 24",
    );
    let b = pos(
        &l,
        "this is not the seed of seed C's plate \"SEED C\": word 1 is not this seed's word 1 (the first that differs): it is mistyped or mis-engraved. Type it again from the steel or the paper; if it fails again, engrave it again",
    );
    let c = pos(&l, "seed C's plate \"SEED C\" is checked: it matches");
    assert!(a < b && b < c, "{r:?}");
    assert!(!r.err.contains(&short), "the typed words are echoed: {r:?}");
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-51 (divergence 14c): a plate typed by prefixes (4 letters, 3 when
/// unique, letters after the 4th mistyped) checks; 3 letters that begin
/// several words are refused naming the word.
#[test]
fn ms_walk_word_prefixes() {
    let words = common::c_words();
    let typed: Vec<String> = words
        .split(' ')
        .enumerate()
        .map(|(i, w)| match i + 1 {
            3 => "negaxyz".to_owned(),
            6 | 9 | 15 | 16 | 19 | 21 => w[..3].to_owned(),
            _ => w.chars().take(4).collect(),
        })
        .collect();
    let typed = typed.join(" ");
    let amb = words.replacen("cash", "cas", 1);
    let s = c_with_plate(&[&amb, "", "a", &typed, "", "", "skip"], &[]);
    let r = &s.run;
    let l = r.err_lines();
    let a = pos(
        &l,
        "seed C's plate \"SEED C\" was not read: word 1 is the start of more than one BIP-39 English word: give at least its first 4 letters",
    );
    let b = pos(&l, "seed C's plate \"SEED C\" is checked: it matches");
    assert!(a < b, "{r:?}");
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-58 (divergences 17, 18): ST-W-L1, ST-CL-02 (`skip`) and the end.
#[test]
fn ms_walk_closing_and_end_texts() {
    let s = full();
    let r = &s.run;
    let l = r.err_lines();
    let l1 = pos(&l, crate::w1t_line::ST_W_L1);
    let cl02 = pos(
        &l,
        &crate::w1t_line::st_cl_02(
            " (seed B has no plate of its own: regrow its words from root 1's plate with mr-sitting child --network signet --letters B)",
        ),
    );
    let hb = s.hb.display().to_string();
    let end1 = pos(
        &l,
        &format!(
            ". It wrote the hand-back {hb} (public keys only, for mr-gui). Wallet check: skipped: make no deposit until it is done. Press Enter to end: mr-sitting then wipes the seeds and passphrases from this computer's memory, deletes the plates file"
        ),
    );
    assert!(
        l[end1].starts_with("the sitting is done. It made or read: "),
        "{r:?}"
    );
    assert!(
        !r.err.contains("clears this screen"),
        "line mode clears no screen: {r:?}"
    );
    assert_eq!(
        l.last().map(String::as_str),
        Some(common::st_end_02(common::NEXT_SKIPPED).as_str()),
        "{r:?}"
    );
    assert!(l1 < cl02 && cl02 < end1, "{r:?}");
    assert_eq!(r.code, 0, "{r:?}");
}

/// E-SIT-58: ST-END-03 (stopped at the start screen) and ST-END-04 (stopped
/// at the end prompt after `later`, with the phone wallet clause).
#[test]
fn ms_walk_stop_texts() {
    let early = common::sit_plan("plan-c.txt", "");
    assert_eq!(early.run.code, 1, "{:?}", early.run);
    assert_eq!(
        early.run.err_lines().last().map(String::as_str),
        Some(
            "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)"
        ),
        "{:?}",
        early.run
    );
    let (_, child) = full_child();
    let w = child.words_text();
    let mut v = full_lines(&[], Some(w.as_str()));
    v.push("skip".to_owned());
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let s = sit_text(&plan_text("plan-full.txt"), &common::script(&refs));
    assert_eq!(s.run.code, 1, "{:?}", s.run);
    assert_eq!(
        s.run.err_lines().last().map(String::as_str),
        Some(common::st_end_04_no_check(&s.hb.display().to_string()).as_str()),
        "{:?}",
        s.run
    );
}
