//! `mr-sitting root` and `child` (spec §13): `mr`'s own bodies, plus
//! `root --from dice-hand`.

use mr_cli::common::{Failure, Report, ask_until_empty};
use mr_cli::root::{From as RootFrom, RootArgs};
use mr_codec::Network;
use mr_codec::root::Source;
use zeroize::Zeroizing;

/// `mr-sitting root`'s `--from`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum From {
    /// 237 coin flips.
    Coins,
    /// Dice, hashed (at least 92 rolls).
    Dice,
    /// 22 Entropia pill draws.
    Pills,
    /// Dice, hand-checkable (§9.2): 237 bits from the rolls, no hash.
    DiceHand,
}

/// ST-R-01.
pub const ST_R_01: &str = "type your dice rolls (1 to 6) as they land, on as many lines as you like, then an empty line to end: 1 gives 00, 2 gives 01, 3 gives 10, 4 gives 11, 5 gives 0, 6 gives 1; 237 bits are needed, about 142 rolls";

/// The bits of a root's tail.
const N: usize = 237;

/// Runs `mr-sitting root`.
pub fn root(
    letters: &[String],
    from: From,
    network: Network,
    r: &mut Report,
) -> Result<u8, Failure> {
    let args = |from| RootArgs {
        letters: letters.to_vec(),
        from,
    };
    match from {
        From::Coins => mr_cli::root::run(&args(RootFrom::Coins), network, r),
        From::Dice => mr_cli::root::run(&args(RootFrom::Dice), network, r),
        From::Pills => mr_cli::root::run(&args(RootFrom::Pills), network, r),
        From::DiceHand => {
            mr_cli::root::preamble(letters)?;
            let rolls = ask_until_empty(ST_R_01)?.unwrap_or_else(|| Zeroizing::new(String::new()));
            let coins = dice_hand_coins(&rolls)?;
            mr_cli::root::run_with_input(letters, Source::Coins, coins, r)
        }
    }
}

/// §9.2 with N = 237: the rolls as a coins string (`1` -> `H`, `0` -> `T`).
/// Refusals (exit 1): ST-D-16 by position, ST-D-07, ST-D-08, and `mr
/// root`'s all-one-digit refusal.
pub(crate) fn dice_hand_coins(rolls: &str) -> Result<Zeroizing<String>, Failure> {
    let chars: Zeroizing<Vec<char>> =
        Zeroizing::new(rolls.chars().filter(|c| !c.is_whitespace()).collect());
    if let Some(i) = chars.iter().position(|c| !('1'..='6').contains(c)) {
        return Err(Failure::fail(format!(
            "dice: character {} is not a digit 1 to 6: type them again",
            i + 1
        )));
    }
    let mut bits: Zeroizing<Vec<bool>> = Zeroizing::new(Vec::new());
    let mut reached = None;
    for (i, c) in chars.iter().enumerate() {
        match c {
            '1' => bits.extend([false, false]),
            '2' => bits.extend([false, true]),
            '3' => bits.extend([true, false]),
            '4' => bits.extend([true, true]),
            '5' => bits.push(false),
            _ => bits.push(true),
        }
        if bits.len() >= N {
            reached = Some(i + 1);
            break;
        }
    }
    let Some(k) = reached else {
        return Err(Failure::fail(format!(
            "dice: {} rolls make {} of the {N} bits needed: type them again with more rolls",
            chars.len(),
            bits.len()
        )));
    };
    if chars.len() > k {
        return Err(Failure::fail(format!(
            "dice: roll {k} reached the {N} bits needed, but {} rolls were given: rolls after roll {k} do not count; type them again",
            chars.len()
        )));
    }
    if chars.iter().all(|c| *c == chars[0]) {
        return Err(Failure::from(mr_codec::Error::RootDrawsNotMixed));
    }
    bits.truncate(N);
    Ok(Zeroizing::new(
        bits.iter().map(|b| if *b { 'H' } else { 'T' }).collect(),
    ))
}
