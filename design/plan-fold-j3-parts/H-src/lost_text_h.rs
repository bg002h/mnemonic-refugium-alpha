
// ---- step H: AT48, the older-epoch line and "E and S" ----

/// §5f *The triage, in this order* (its preamble): a shape as \<shape\>,
/// "shape \<k\>" on a run given one card, "shape \<k\> of card \<d\>" on a run
/// given several (`digest` the card's digest, 16 hex digits, `None` on a
/// run given one card).
pub fn h_shape(k: usize, digest: Option<&str>) -> String {
    match digest {
        None => format!("shape {k}"),
        Some(d) => format!("shape {k} of card {d}"),
    }
}

/// §5f *AT48*, "\<path\> is that path's keys in summary words" (§7
/// `address`, *A path in words* and *Lists and groups*: "B", "2 of {B, C,
/// F}", "1 of {B, D} and E"): the path's keys only, read from the shape's
/// template tree `root` over the path's leaves `leaves` (node ids), each
/// key by the letter of its card seat (`map` the shape's mapping, `letters`
/// the card's seat map, the hot seat's child letter at the hot seat). A key
/// is its letter; a `multi` (any of its four forms) "\<k\> of {…}" with its
/// keys' letters; a `thresh` "\<k\> of {…}" with each of its branches on
/// the path, a branch of two or more parts in parentheses; a `tr()` key
/// path its internal key's letter; any other node its parts on the path
/// (an `and` both, an `or` the branch on the path); locks and hashes add
/// no word. The parts are joined by " and ".
pub fn h_path_words(
    root: &crate::tree::ENode,
    leaves: &std::collections::BTreeSet<u32>,
    map: &crate::paths::CardSeatMap,
    letters: &[u8],
) -> String {
    h_parts(root, leaves, map, letters).join(" and ")
}

/// [`h_path_words`]' parts of node `n` on the path.
fn h_parts(
    n: &crate::tree::ENode,
    leaves: &std::collections::BTreeSet<u32>,
    map: &crate::paths::CardSeatMap,
    letters: &[u8],
) -> Vec<String> {
    use crate::tree::EBody;
    let letter = |j: u8| {
        letters
            .get(usize::from(map.to_card(j)))
            .map_or('?', |x| crate::header::letter_char(*x))
            .to_string()
    };
    let on = leaves.contains(&n.id);
    match &n.body {
        EBody::KeyArg { index } if on => vec![letter(*index)],
        EBody::MultiKeys { k, indices } if on => {
            let keys: Vec<String> = indices.iter().map(|j| letter(*j)).collect();
            vec![format!("{k} of {{{}}}", keys.join(", "))]
        }
        EBody::Tr { internal_key, tree } => {
            let mut v = Vec::new();
            if let (true, md_codec::tree::InternalKey::Slot(i)) = (on, internal_key) {
                v.push(letter(*i));
            }
            if let Some(t) = tree {
                v.extend(h_parts(t, leaves, map, letters));
            }
            v
        }
        EBody::Variable { k, children } => {
            let members: Vec<String> = children
                .iter()
                .map(|c| h_parts(c, leaves, map, letters))
                .filter(|p| !p.is_empty())
                .map(|p| {
                    if p.len() >= 2 {
                        format!("({})", p.join(" and "))
                    } else {
                        p.join(" and ")
                    }
                })
                .collect();
            if members.is_empty() {
                Vec::new()
            } else {
                vec![format!("{k} of {{{}}}", members.join(", "))]
            }
        }
        EBody::Children(c) => c
            .iter()
            .flat_map(|x| h_parts(x, leaves, map, letters))
            .collect(),
        _ => Vec::new(),
    }
}

/// §5f *AT48*, \<letters\>: "the fewest such seats that, with \<U\>, sign a
/// path whose opening is now, in card seats, in the form `member
/// --for-spend`'s shortfall text uses: one set's letters joined as a list,
/// several alternatives joined by " or "" (`letters` the card's seat map).
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    alternatives
        .iter()
        .map(|v| {
            let w: Vec<char> = v
                .iter()
                .map(|i| {
                    letters
                        .get(usize::from(*i))
                        .map_or('?', |x| crate::header::letter_char(*x))
                })
                .collect();
            crate::seeds::and_list(&w)
        })
        .collect::<Vec<String>>()
        .join(" or ")
}

/// §5f *Paths*, a relative part's words: "\<n\> blocks" (n without
/// separators, as §5f's texts write it) or "\<d\> days" (`v · 512 s` rounded
/// down to days).
pub fn h_relative(rel: crate::lost::Rel) -> String {
    match rel {
        crate::lost::Rel::Blocks(n) => format!("{n} blocks"),
        crate::lost::Rel::Time { days, .. } => format!("{days} days"),
    }
}

/// §5f *AT48*, \<opening\> "as AT38's, and here always has an absolute
/// part" (*Paths*: "at height \<h\>", "at time \<t\> (≈ \<date\>)", each with ",
/// and \<n\> blocks after each deposit" when the path has a relative lock
/// too); \<h\> and \<t\> with thousands separators, \<date\> the UTC date of
/// \<t\> as YYYY-MM-DD.
pub fn h_opening(abs: crate::lost::Abs, rel: Option<crate::lost::Rel>) -> String {
    let a = match abs {
        crate::lost::Abs::Height(h) => format!("at height {}", crate::tip::fmt_int(i128::from(h))),
        crate::lost::Abs::Time(t) => format!(
            "at time {} (≈ {})",
            crate::tip::fmt_int(i128::from(t)),
            crate::tip::format_date(t)
        ),
    };
    match rel {
        None => a,
        Some(r) => format!("{a}, and {} after each deposit", h_relative(r)),
    }
}

/// §5f *AT48* and *Paths* (the older-epoch line): the `mr member` command
/// both print, without its backticks: "mr member \<c's strings\> --network
/// \<net\> --shape \<k\> --epoch E --slot S --for-spend [--compromised]
/// --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES
/// KIT_SEAT_CHECKS \<chain cards\>", \<c's strings\> bare, `--shape <k>` only
/// when `shape` is `Some` (a card with two or more shapes), \<chain cards\>
/// `--card <strings>` for each card of `chain`, in order (each as one flag
/// value, `chain_text::card_value`).
pub fn h_member_command(
    strings: &[String],
    net: &str,
    shape: Option<usize>,
    compromised: bool,
    chain: &[Vec<String>],
) -> String {
    let shape = shape.map_or(String::new(), |k| format!("--shape {k} "));
    let comp = if compromised { " --compromised" } else { "" };
    let mut cmd = format!(
        "mr member {} --network {net} {shape}--epoch E --slot S --for-spend{comp} --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS",
        strings.join(" ")
    );
    for c in chain {
        cmd.push_str(" --card ");
        cmd.push_str(&crate::chain_text::card_value(c));
    }
    cmd
}

/// §5f *AT48*, the first form (\<U\>'s opening on the shape is now to old
/// deposits): `age` is "\<n\> blocks" or "\<d\> days" ([`h_relative`]),
/// `command` [`h_member_command`]'s.
pub fn at48_old_deposits(shape: &str, age: &str, path: &str, command: &str) -> String {
    format!(
        "you can sweep every deposit to {shape} older than {age} now with the seeds you hold, by its {path} path, and each younger deposit once it is {age} old: sweep with `{command}`."
    )
}

/// §5f *AT48*, the second form's sentence.
pub fn at48_cannot(shape: &str) -> String {
    format!("you cannot sweep {shape} now with the seeds you hold.")
}

/// §5f *AT48*, the second form's clause when \<U\> has an opening on the
/// shape (`opening` [`h_opening`]'s), with its leading space.
pub fn at48_opens(path: &str, opening: &str, command: &str) -> String {
    format!(" Its {path} path opens to you {opening}; then sweep it with `{command}`.")
}

/// §5f *AT48*, the "With \<letters\>" clause, with its leading space: "sweep
/// all of it now" on the first form (`all`), "sweep it now" on the second.
pub fn at48_with(letters: &str, path: &str, all: bool) -> String {
    let what = if all { "all of it" } else { "it" };
    format!(
        " With {letters} as well (from their holders or the estate), you can sweep {what} now by its {path} path."
    )
}

/// §5f *AT48*, the second form's clause when neither other clause printed,
/// with its leading space.
pub const AT48_NO_PATH: &str =
    " No path of it opens to the seeds you hold: tell the holders of its seats.";

/// §5f *Paths*, the older-epoch line (review r1 I-5; review r2 I-2, I-3;
/// J3-OPEN-R3 Q1, option B): `command` [`h_member_command`]'s, with
/// `--compromised` when the shape of the line it follows is compromised.
pub fn older_epoch_line(command: &str) -> String {
    format!(
        "a deposit at another epoch may open sooner or later: run `{command}` on its member for its paths"
    )
}

/// §5f *AT48*, the "E and S" line, after the first line that printed the
/// `mr member` command (the older-epoch line included; review r2 I-2;
/// review r3 I-4).
pub const E_AND_S: &str = "E and S: the epoch and slot of a member that holds funds (`mr export` with every card of this set finds them); THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value (for the hot seat: its parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate (one quoted value each) for every seat whose seed is not in THEIR_SEEDS: your kit holds one for each seat whose seed your role does not list, and for a seat whose seed you no longer hold, any kit whose role does not list its letter holds one; leave `--keys` out when THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag; H and T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli getblockchaininfo` when you run it; sweep what is in a shape of the sweep order only to a destination `mr procedure a-seed-plate-or-signer-is-stolen` step 3 names, never to a card this run names in its sweep order";
