#### Edit H1: `crates/mr-codec/src/lost_text.rs` (append)
````rust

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
````

#### Edit H2: `crates/mr-codec/src/lost.rs` (append)
````rust

// ---- step H: AT48's reads at one member (spec §5f *Paths*, *AT48*) ----

/// Step H: the [`Shortfall`] of \<U\> `u` on shape `k` of `card`, drawing
/// on the card seats `draw`, over member (e, s) alone, by [`shortfall`]'s
/// rule (the paths whose opening is now, the one needing the fewest seats
/// of `draw`, ties by the path's order). The older-epoch line's test
/// (spec §5f *Paths*: "a valid member (e, s), e ≠ e_s, could change a line
/// when that line, computed with (e, s) in place of (e_s, s), would read
/// otherwise or not print") reads AT48's "With \<letters\>" clause member by
/// member with it. `None` when member (e, s) is not valid, or no path of
/// it whose opening is now can be signed with `u` and `draw`.
pub fn shortfall_at(
    card: &Card,
    k: usize,
    u: &BTreeSet<u8>,
    draw: &BTreeSet<u8>,
    e: u64,
    s: usize,
    tip: Tip,
) -> Option<Shortfall> {
    let shape = card.shape(k).ok()?;
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    if !ev.member_valid(e, s) {
        return None;
    }
    let sets = ev.member_key_sets(e, s).ok()?;
    let mut best: Option<Shortfall> = None;
    for (path_index, (path, quorum)) in map.key_sets_to_card(&sets).into_iter().enumerate() {
        if form_of(&path.locks, tip).0 != Form::Now {
            continue;
        }
        let Some(alternatives) = fewest_with(ev, &map, s, &path, &quorum, u, draw) else {
            continue;
        };
        let d = alternatives.first().map_or(0, BTreeSet::len);
        if best
            .as_ref()
            .is_none_or(|b| d < b.alternatives.first().map_or(0, BTreeSet::len))
        {
            best = Some(Shortfall {
                alternatives,
                epoch: e,
                slot: s,
                path_index,
                path,
                quorum,
            });
        }
    }
    best
}
````

#### Edit H3: `crates/mr-cli/src/lost_or_stolen/sweep.rs` (replace)
````rust
use super::{Out, Run};

/// Step H: AT48 (spec §5f *AT48, a compromised shape the runner cannot
/// sweep in full now*).
pub(crate) fn at48(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step H: the older-epoch line, once, and AT48's "E and S" line, once
/// (spec §5f *Paths*), after a line of shape `shape` of card `card` (step
/// G calls it after an AT43 line that a member at another epoch could
/// change).
#[allow(dead_code)]
pub(crate) fn older_epoch(run: &Run, out: &mut Out, card: usize, shape: usize) {
    let _ = (run, out, card, shape);
}
````
````rust
use mr_codec::lost::{self, At, Form, Opening, Shortfall};
use mr_codec::lost_text;

use super::{Out, Run};

/// Step H: AT48 (spec §5f *AT48, a compromised shape the runner cannot
/// sweep in full now*; J3-OPEN Q2, option C′): for each compromised shape,
/// in the sweep order, on which \<U\> (the runner's seats on its card) has
/// no opening that is now, one line; after it, the older-epoch line when a
/// valid member (e, s), e ≠ e_s, could change it and the line has not
/// printed yet, then the "E and S" line once a `mr member` command has
/// printed.
pub(crate) fn at48(run: &Run, out: &mut Out) {
    for &(c, k) in &run.analysis.sweep_order {
        let base = es_pieces(run, c, k);
        let Some(line) = at48_line(run, c, k, &base) else {
            continue;
        };
        out.push(line.text.clone());
        if line.command {
            out.member_command_printed = true;
        }
        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {
            older_epoch(run, out, c, k);
        }
        e_and_s(out);
    }
}

/// Step H: the older-epoch line, once, and AT48's "E and S" line, once
/// (spec §5f *Paths*), after a line of shape `shape` of card `card` (step
/// G calls it after an AT43 line that a member at another epoch could
/// change; [`at48`] after an AT48 line): `--for-spend --compromised` when
/// that shape is a compromised shape of its card, else `--for-spend`
/// alone (J3-OPEN-R3 Q1, option B).
pub(crate) fn older_epoch(run: &Run, out: &mut Out, card: usize, shape: usize) {
    if !out.older_epoch_printed {
        let compromised = run
            .analysis
            .cards
            .get(card)
            .is_some_and(|ca| ca.compromised.contains(&shape));
        out.push(lost_text::older_epoch_line(&command(
            run,
            card,
            shape,
            compromised,
        )));
        out.older_epoch_printed = true;
        out.member_command_printed = true;
    }
    e_and_s(out);
}

/// AT48's "E and S" line, once, after the first line that printed the `mr
/// member` command (spec §5f *AT48*; the older-epoch line included).
fn e_and_s(out: &mut Out) {
    if out.member_command_printed && !out.e_and_s_printed {
        out.push(lost_text::E_AND_S);
        out.e_and_s_printed = true;
    }
}

/// The `mr member` command AT48 and the older-epoch line print for shape
/// `k` of card `c` (spec §5f *AT48*): card `c`'s strings as given, bare;
/// `--shape <k>` on a card with two or more shapes; `--card` with every
/// other card this run was given (the positional card included when `c`
/// is not it), in the order given.
fn command(run: &Run, c: usize, k: usize, compromised: bool) -> String {
    let shape = (run.cards[c].shape_count() >= 2).then_some(k);
    let chain: Vec<Vec<String>> = run
        .strings
        .iter()
        .enumerate()
        .filter(|(j, _)| *j != c)
        .map(|(_, v)| v.clone())
        .collect();
    lost_text::h_member_command(
        &run.strings[c],
        &run.network.to_string(),
        shape,
        compromised,
        &chain,
    )
}

/// One slot's part of an AT48 line: the slot, its member's epoch, \<U\>'s
/// opening on the shape at that member, and the "With \<letters\>"
/// shortfall there.
#[derive(Clone)]
struct Piece {
    slot: usize,
    epoch: u64,
    opening: Option<Opening>,
    short: Option<Shortfall>,
}

/// Slot `s`'s [`Piece`] at member (e, s).
fn piece(run: &Run, c: usize, k: usize, e: u64, s: usize) -> Piece {
    let card = &run.cards[c];
    let u = run
        .analysis
        .cards
        .get(c)
        .map(|ca| ca.runner.clone())
        .unwrap_or_default();
    let draw = run.analysis.at48_draw(c);
    Piece {
        slot: s,
        epoch: e,
        opening: lost::openings(card, k, &u, At::Member { e, s }, run.tip),
        short: lost::shortfall_at(card, k, &u, &draw, e, s, run.tip),
    }
}

/// The pieces at the members (e_s, s), s each slot of shape `k` of card
/// `c` with a valid member (spec §5f *Paths*: \<U\> is read there).
fn es_pieces(run: &Run, c: usize, k: usize) -> Vec<Piece> {
    let card = &run.cards[c];
    let Ok(shape) = card.shape(k) else {
        return Vec::new();
    };
    (0..shape.evaluator().slot_count())
        .filter_map(|s| lost::slot_epochs(card, k, s, run.tip).map(|x| piece(run, c, k, x.e_s, s)))
        .collect()
}

/// An AT48 line and whether it printed the `mr member` command.
struct Line {
    text: String,
    command: bool,
}

/// The AT48 line of shape `k` of card `c` from its slots' pieces, `None`
/// when \<U\>'s opening on the shape is now (spec §5f *AT48*). \<U\>'s
/// opening is the least of the pieces' (*Paths*' ties: the least wait, no
/// relative lock first, the lower slot, the path's order); the shortfall
/// the one needing the fewest seats (ties: the lower slot).
fn at48_line(run: &Run, c: usize, k: usize, pieces: &[Piece]) -> Option<Line> {
    let card = &run.cards[c];
    let opening = pieces
        .iter()
        .filter_map(|p| p.opening.as_ref())
        .min_by_key(|o| (o.wait, o.has_relative(), o.slot, o.path_index));
    if opening.is_some_and(|o| o.form == Form::Now) {
        return None;
    }
    let short = pieces
        .iter()
        .filter_map(|p| p.short.as_ref())
        .min_by_key(|x| (x.alternatives.first().map_or(0, |a| a.len()), x.slot));
    let letters = &card.seat_letters;
    let shape = card.shape(k).ok()?;
    let map = shape.card_seat_map();
    let root = &shape.evaluator().walk().root;
    let words = |p: &mr_codec::paths::Path| lost_text::h_path_words(root, &p.leaves, &map, letters);
    let digest = (run.cards.len() > 1).then(|| card.digest().to_hex());
    let name = lost_text::h_shape(k, digest.as_deref());
    let mut command_printed = false;
    let first = matches!(opening.map(|o| o.form), Some(Form::Relative(_)));
    let mut text = match opening {
        Some(o) if first => {
            let Form::Relative(r) = o.form else {
                return None;
            };
            command_printed = true;
            lost_text::at48_old_deposits(
                &name,
                &lost_text::h_relative(r),
                &words(&o.path),
                &command(run, c, k, true),
            )
        }
        _ => lost_text::at48_cannot(&name),
    };
    if let Some(o) = opening.filter(|_| !first) {
        let when = match o.form {
            Form::Absolute(a) => lost_text::h_opening(a, None),
            Form::Both(a, r) => lost_text::h_opening(a, Some(r)),
            Form::Now | Form::Relative(_) => return None,
        };
        command_printed = true;
        text.push_str(&lost_text::at48_opens(
            &words(&o.path),
            &when,
            &command(run, c, k, true),
        ));
    }
    match short {
        Some(x) => text.push_str(&lost_text::at48_with(
            &lost_text::h_letters(&x.alternatives, letters),
            &words(&x.path),
            first,
        )),
        None if opening.is_none() => text.push_str(lost_text::AT48_NO_PATH),
        None => {}
    }
    Some(Line {
        text,
        command: command_printed,
    })
}

/// Whether a valid member (e, s), e ≠ e_s, could change the AT48 line
/// `line` of shape `k` of card `c` (spec §5f *Paths*; J3-OPEN-R1 Q4,
/// option A): the line computed with (e, s) in place of (e_s, s) reads
/// otherwise or does not print. Each slot's epochs are tried from e_s − 1
/// down to 0, then from e_s + 1 up to E_s; the first that changes the
/// line answers.
fn could_change(run: &Run, c: usize, k: usize, base: &[Piece], line: &str) -> bool {
    let card = &run.cards[c];
    for (i, p) in base.iter().enumerate() {
        let Some(se) = lost::slot_epochs(card, k, p.slot, run.tip) else {
            continue;
        };
        for e in (0..p.epoch).rev().chain(p.epoch + 1..=se.last) {
            let mut v = base.to_vec();
            v[i] = piece(run, c, k, e, p.slot);
            if at48_line(run, c, k, &v).map(|x| x.text).as_deref() != Some(line) {
                return true;
            }
        }
    }
    false
}
````

