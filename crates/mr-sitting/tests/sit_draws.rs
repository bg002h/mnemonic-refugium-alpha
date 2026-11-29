//! The other draw sources of a drawn key (plan S12/S13; spec §8.3, §9.2 to
//! §9.4, §9.1's character check).

use crate::common::{self, Sat};
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback;
use sha2::{Digest, Sha256};

const ST_M_01: &str = "how are this seed's random bits drawn? 1 dice, hand-checkable (selected): more rolls, and each word can be checked by hand from its rolls; 2 dice, hashed: fewer rolls, mixed by SHA-256, so no word can be checked by hand; 3 coin flips; 4 Entropia pills. Press Enter for 1, or type 2, 3 or 4:";
const ST_M_02: &str = "type 1, 2, 3 or 4, or press Enter for 1";
const ST_D_01: &str = "dice, hand-checkable: roll one die at a time and type each roll (1 to 6) as it lands, until it says stop. 1 gives 00, 2 gives 01, 3 gives 10, 4 gives 11, 5 gives 0, 6 gives 1; 252 bits are needed, about 151 rolls. A die that favours a number passes that bias straight into the bits. Then an empty line:";
const ST_D_09: &str = "dice, hashed: type your dice rolls (1 to 6; at least 98, 99 recommended), on as many lines as you like, then an empty line to end:";
const ST_D_10_97: &str = "dice: at least 98 rolls, you gave 97";
const ST_D_11: &str = "coin flips: type your 252 coin flips (H or T), on as many lines as you like, then an empty line to end:";
const ST_D_13A: &str = "Entropia pills: first, 7 coin flips (H or T), then an empty line:";
const ST_D_13B: &str = "then the 22 words that landed face up, one draw at a time, on as many lines as you like, then an empty line:";
const ST_D_13C: &str = "last, 3 coin flips (H or T), then an empty line:";
const TOSS_RULE: &str = "ONE DRAW = ONE PILL TOSSED: shake the bag, take one pill, toss it in your hand, type only the word facing up (never the other side), put the pill back; 22 draws";

fn hb_bytes(s: &Sat) -> Vec<u8> {
    std::fs::read(&s.hb).expect("the hand-back was written")
}

fn reference() -> Vec<u8> {
    let s = common::c_run("3", &[&common::c_coins(), ""]);
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    hb_bytes(&s)
}

#[test]
fn ms_sit_dice_hand_too_few() {
    let rolls = common::dice_hand();
    let s = common::c_run("1", &[&rolls[..125], "", &rolls, ""]);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_D_01.to_owned(),
        "dice: 125 rolls make 250 of the 252 bits needed: type them again with more rolls"
            .to_owned(),
        ST_D_01.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_dice_hand_too_many() {
    let rolls = common::dice_hand();
    let more = format!("{rolls}5");
    let s = common::c_run("1", &[&more, "", &rolls, ""]);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_D_01.to_owned(),
        "dice: roll 126 reached the 252 bits needed, but 127 rolls were given: rolls after roll 126 do not count; type them again".to_owned(),
        ST_D_01.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_drawn_dice_hand_equals_coins() {
    let rolls = common::dice_hand();
    let s = common::c_run("1", &[&rolls, ""]);
    assert_eq!(s.run.code, 0, "{:?}", s.run);
    assert_eq!(hb_bytes(&s), reference());
}

#[test]
fn ms_sit_drawn_dice_hashed() {
    let rolls = common::dice_hand();
    let used = &rolls[..99];
    let digest = Sha256::digest(used.as_bytes());
    let mut bits: Vec<bool> = vec![false, false, true, false];
    for i in 0..252 {
        bits.push(digest[i / 8] & (0x80 >> (i % 8)) != 0);
    }
    let entropy: Vec<u8> = bits
        .chunks(8)
        .map(|c| c.iter().fold(0u8, |a, b| (a << 1) | u8::from(*b)))
        .collect();
    let words = Seed::from_entropy(SeedLanguage::English, &entropy, "")
        .expect("seed")
        .words_text()
        .to_string();
    let mut v: Vec<String> = vec![
        String::new(),
        "2".into(),
        rolls[..97].into(),
        String::new(),
        used.into(),
        String::new(),
    ];
    v.extend(["", ""].map(String::from));
    v.extend(["", "y"].map(String::from));
    v.extend([words, String::new(), String::new(), "skip".to_owned()]);
    v.extend(common::AFTER_WALLET.map(String::from));
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let s = common::sit_plan("plan-c.txt", &common::script(&refs));
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    // Leg 1: ST-D-09, then ST-D-10 for 97 digits and the prompt again.
    let want = [
        ST_D_09.to_owned(),
        ST_D_10_97.to_owned(),
        ST_D_09.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    let h = handback::parse(&hb_bytes(&s)).expect("parse");
    let seed = Seed::from_entropy(SeedLanguage::English, &entropy, "").expect("seed");
    assert_eq!(h.keys[0].fingerprint, seed.master_fingerprint().to_string());
}

#[test]
fn ms_sit_drawn_pills_equals_coins() {
    let words = common::pill_words();
    let s = common::c_run("4", &["TTHHTHT", "", &words, "", "HHT", ""]);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(hb_bytes(&s), reference());
    // Leg 1: ST-D-13a, TOSS_RULE, ST-D-13b, ST-D-13c in that order.
    let want = [
        ST_D_13A.to_owned(),
        TOSS_RULE.to_owned(),
        ST_D_13B.to_owned(),
        ST_D_13C.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
}

#[test]
fn ms_sit_draws_bad_character() {
    // Coins with `X` at 10.
    let coins = common::c_coins();
    let bad = format!("{}X{}", &coins[..9], &coins[10..]);
    let s = common::c_run("3", &[&bad, "", &coins, ""]);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_D_11.to_owned(),
        "coins: character 10 is not H or T: type them again".to_owned(),
        ST_D_11.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!r.err.contains(&bad[..20]), "the input is echoed: {r:?}");
    // Rolls with `7` at 3.
    let rolls = common::dice_hand();
    let bad = format!("{}7{}", &rolls[..2], &rolls[3..]);
    let s = common::c_run("1", &[&bad, "", &rolls, ""]);
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_D_01.to_owned(),
        "dice: character 3 is not a digit 1 to 6: type them again".to_owned(),
        ST_D_01.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!r.err.contains(&bad[..20]), "the input is echoed: {r:?}");
}

#[test]
fn ms_sit_method_default() {
    let rolls = common::dice_hand();
    // `5`, then an empty answer.
    let mut v: Vec<String> = vec![
        String::new(),
        "5".into(),
        String::new(),
        rolls.clone(),
        String::new(),
    ];
    v.extend(common::c_tail());
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let s = common::sit_plan("plan-c.txt", &common::script(&refs));
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        format!("Seed C (bob, cosigner): {ST_M_01}"),
        ST_M_02.to_owned(),
        ST_M_01.to_owned(),
        ST_D_01.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert_eq!(hb_bytes(&s), reference());
}

#[test]
fn ms_sit_pills_counts_and_words() {
    let words = common::pill_words();
    let bad: String = words
        .split(' ')
        .enumerate()
        .map(|(i, w)| if i == 2 { "zzz" } else { w })
        .collect::<Vec<_>>()
        .join(" ");
    let s = common::c_run(
        "4",
        &["TTHHTH", "", "TTHHTHT", "", &bad, "", &words, "", "HHT", ""],
    );
    let r = &s.run;
    assert_eq!(r.code, 0, "{r:?}");
    let want = [
        ST_D_13A.to_owned(),
        "coins: give exactly 7 flips (H/T), you gave 6".to_owned(),
        ST_D_13A.to_owned(),
        ST_D_13B.to_owned(),
        "pills: draw 3 is not a word of the BIP-39 English list".to_owned(),
        ST_D_13B.to_owned(),
        ST_D_13C.to_owned(),
    ];
    assert_eq!(common::in_order(&r.err_lines(), &want), Ok(()), "{r:?}");
    assert!(!r.err.contains("zzz"), "the typed word is echoed: {r:?}");
    assert_eq!(hb_bytes(&s), reference());
}
