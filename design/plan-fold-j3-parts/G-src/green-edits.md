#### Edit G1: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step G: the destroyed items, carriers and gone seats (§5f *The triage*, items 5, 9 and 12) ----

/// §5f *The triage*: \<shape\>, "shape \<k\>" on a run given one card,
/// "shape \<k\> of card \<d\>" on a run given several (`digest` the card's
/// digest, `Some` on a run given several cards).
pub fn gone_shape(k: usize, digest: Option<&str>) -> String {
    match digest {
        Some(d) => format!("shape {k} of card {d}"),
        None => format!("shape {k}"),
    }
}

/// §5f *The triage*: an item's words in \<what\> (AT44, AT46's destroyed
/// form): `root` "the root plate", `@<i>` "seed \<L\>", `ms1@<i>` "the ms1
/// plate of \<L\>", `signer@<i>` "the signer holding \<L\>", `hot` "the hot
/// device", `mk1@<i>` "an mk1 plate of seat @\<i\>", `card` "a card copy",
/// `journal` "the journal"; `letter` the seed's letter (a seat item's, or a
/// letter item's own), read only by the seat and letter forms.
pub fn gone_item_words(item: &crate::lost::Item, letter: char) -> String {
    use crate::lost::Item;
    match item {
        Item::Root => "the root plate".to_owned(),
        Item::Seed(_) => format!("seed {letter}"),
        Item::Ms1(_) => format!("the ms1 plate of {letter}"),
        Item::Signer(_) => format!("the signer holding {letter}"),
        Item::Hot => "the hot device".to_owned(),
        Item::Mk1(i) => format!("an mk1 plate of seat @{i}"),
        Item::Card => "a card copy".to_owned(),
        Item::Journal => "the journal".to_owned(),
    }
}

/// §5f *The triage*, item 5, AT43: the until form of an absolute part on
/// the height axis, "height \<h\>" (thousands separators).
pub fn at43_until_height(h: i64) -> String {
    format!("height {}", crate::tip::fmt_int(i128::from(h)))
}

/// §5f item 5, AT43: the until form on the time axis, "time \<t\> (≈
/// \<date\>)" (\<t\> with thousands separators, \<date\> its UTC date).
pub fn at43_until_time(t: i64) -> String {
    format!(
        "time {} (≈ {})",
        crate::tip::fmt_int(i128::from(t)),
        crate::tip::format_date(t)
    )
}

/// §5f item 5, AT43: a relative part in blocks, "\<n\> blocks after each
/// deposit" (\<n\> bare, as TRACE's rows print it).
pub fn at43_after_blocks(n: i64) -> String {
    format!("{n} blocks after each deposit")
}

/// §5f item 5, AT43: a relative time lock, "\<d\> days after each deposit"
/// (`v · 512 s` rounded down to days).
pub fn at43_after_days(d: i64) -> String {
    format!("{d} days after each deposit")
}

/// §5f item 5, AT43's first form: "\<shape\>: still spendable now by
/// \<letters\> (its \<path\> path)".
pub fn at43_now(shape: &str, letters: &str, path: &str) -> String {
    format!("{shape}: still spendable now by {letters} (its {path} path)")
}

/// §5f item 5, AT43: "\<shape\>: frozen until \<until\>, then spendable by
/// \<letters\> (its \<path\> path)" (`until` [`at43_until_height`] or
/// [`at43_until_time`]).
pub fn at43_frozen(shape: &str, until: &str, letters: &str, path: &str) -> String {
    format!("{shape}: frozen until {until}, then spendable by {letters} (its {path} path)")
}

/// §5f item 5, AT43: "\<shape\>: spendable by \<letters\> \<after\> (its
/// \<path\> path)" (`after` [`at43_after_blocks`] or [`at43_after_days`]).
pub fn at43_relative(shape: &str, letters: &str, after: &str, path: &str) -> String {
    format!("{shape}: spendable by {letters} {after} (its {path} path)")
}

/// §5f item 5, AT43, a path with both: "\<shape\>: frozen until \<until\>,
/// then spendable by \<letters\> \<after\> (its \<path\> path)".
pub fn at43_both(shape: &str, until: &str, letters: &str, after: &str, path: &str) -> String {
    format!("{shape}: frozen until {until}, then spendable by {letters} {after} (its {path} path)")
}

/// §5f item 5, AT43: "\<shape\>: never spendable again: its funds are lost".
pub fn at43_never(shape: &str) -> String {
    format!("{shape}: never spendable again: its funds are lost")
}

/// §5f item 5, AT43: "sweep \<shape\> now by its \<path\> path", for each
/// shape that printed the first form.
pub fn at43_sweep(shape: &str, path: &str) -> String {
    format!("sweep {shape} now by its {path} path")
}

/// §5f item 5, AT43: "then make a successor replacing seats \<list\>"
/// (`list` the seats, ascending, joined as a list; printed only when not
/// empty, review r1 I-3).
pub fn at43_successor(list: &str) -> String {
    format!("then make a successor replacing seats {list}")
}

/// §5f item 5, the counted-as-gone line's \<why\> for a root-made seed
/// whose own ms1 plate no `ms1@` item named (J3-OPEN Q4, option D).
pub fn gone_why_root(letter: char) -> String {
    format!(
        "its root plate and a signer holding it are destroyed, and `mr` cannot see whether a kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists {letter} does)"
    )
}

/// §5f item 5, the counted-as-gone line's \<why\> for any other seed.
pub const GONE_WHY_MS1: &str = "its ms1 plate and a signer holding it are destroyed";

/// §5f item 5, what follows \<why\> when the run was given no
/// `--root-letters` (review r1 I-6).
pub fn gone_why_root_letters(letter: char) -> String {
    format!(
        "; if a root made {letter}, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards"
    )
}

/// §5f item 5, the counted-as-gone line's \<rerun\>: "with `--held
/// <seat>` in place of `--held none`" when the run's `--held` is `none`,
/// else "adding `--held <seat>`" (`seat` "@\<i\>" or "@\<h\>").
pub fn gone_rerun(held_none: bool, seat: &str) -> String {
    if held_none {
        format!("with `--held {seat}` in place of `--held none`")
    } else {
        format!("adding `--held {seat}`")
    }
}

/// §5f item 5 (J3-OPEN Q4): a gone card seat of the positional card,
/// "seat @\<i\> (letter \<L\>): counted as gone: \<why\>; whoever still
/// holds \<L\>, on a signer or its own ms1 plate, runs this again
/// \<rerun\>, and \<L\> is not gone" (`why` with its `--root-letters`
/// clause when the run has one).
pub fn counted_as_gone(i: u8, letter: char, why: &str, rerun: &str) -> String {
    format!(
        "seat @{i} (letter {letter}): counted as gone: {why}; whoever still holds {letter}, on a signer or its own ms1 plate, runs this again {rerun}, and {letter} is not gone"
    )
}

/// §5f item 5 (review r1 I-1): a gone hot seat, "seat @\<h\> (hot): counted
/// as gone: its parent \<P\>'s plates and a signer holding it, and the hot
/// device, are destroyed; whoever still holds the hot child's own ms1 plate
/// runs this again \<rerun\>, and the hot seat is not gone".
pub fn hot_counted_as_gone(h: u8, parent: char, rerun: &str) -> String {
    format!(
        "seat @{h} (hot): counted as gone: its parent {parent}'s plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again {rerun}, and the hot seat is not gone"
    )
}

/// §5f item 5: a `--destroyed` item is given and no seat is gone.
pub const NO_SEAT_GONE: &str =
    "no seat is left without a plate or signer: every shape spends as before";

/// §5f item 5, AT44: under any `--destroyed` item (`what` the
/// `--destroyed` items' words, joined as a list).
pub fn at44(what: &str) -> String {
    format!(
        "`--destroyed`: if anyone could have reached {what} before it was destroyed, run again without `--destroyed`"
    )
}

/// §5f item 5, `--destroyed hot` when `@<h>` is not in \<R\> (`parent`
/// \<P\>, the hot entry's parent letter).
pub fn hot_gone_same_child(parent: char) -> String {
    format!(
        "the hot device is gone: set up the hot wallet again on a new device from {parent}'s same child"
    )
}

/// §5f item 5, `--destroyed hot` when `@<h>` is in \<R\> (review r1 I-2).
pub const HOT_GONE_SUCCESSOR: &str =
    "the hot device is gone: the successor's new hot child replaces it (below)";

/// §5f item 5, `--destroyed mk1@<i>`.
pub fn mk1_gone(i: u8) -> String {
    format!("`mk1@{i}`: make a copy from another kit")
}

/// §5f item 5, `--destroyed card`.
pub const CARD_GONE: &str = "`card`: make a copy from another kit";

/// §5f item 5, `--destroyed journal`.
pub const JOURNAL_GONE: &str = "`journal`: rewrite it from your kit notes and cards";

/// §5f item 9, AT46's destroyed form: "journal: DATE: \<what\> destroyed;
/// seats \<list\> left only on signers" (`list` the seats, or "none"),
/// followed, when a seat is gone (`gone` `Some`), by "; seats \<list\> left
/// with no plate or signer".
pub fn at46_destroyed(what: &str, list: &str, gone: Option<&str>) -> String {
    match gone {
        Some(g) => format!(
            "journal: DATE: {what} destroyed; seats {list} left only on signers; seats {g} left with no plate or signer"
        ),
        None => format!("journal: DATE: {what} destroyed; seats {list} left only on signers"),
    }
}

/// §5f item 12, AT50: a cold seat not named.
pub fn at50_safe(i: u8, letter: char) -> String {
    format!("seat @{i} (letter {letter}): assumed safe, since you did not name it")
}

/// §5f item 12, AT50: the hot seat not named.
pub fn at50_hot_safe(h: u8) -> String {
    format!("seat @{h} (hot): assumed safe, since you did not name it")
}

/// §5f item 12, AT50 (review r1 M5): no plate left, a seat it fills, other
/// than the hot seat, in `--held`.
pub fn at50_only_your_signer(letter: char) -> String {
    format!(
        "{letter} now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now"
    )
}

/// §5f item 12, AT50: no plate left, not held, a root-made seed whose own
/// ms1 plate no `ms1@` item named.
pub fn at50_holder_root(letter: char) -> String {
    format!(
        "{letter} now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists {letter} does): tell them to engrave a plate now if not"
    )
}

/// §5f item 12, AT50: no plate left, not held, any other seed.
pub fn at50_holder(letter: char) -> String {
    format!("{letter} now exists only on its holder's signer: tell them to engrave a plate now")
}

/// §5f item 12, AT50: its `signer@` carrier destroyed, a plate left
/// (`source` [`AT50_SOURCE_ROOT`], with [`AT50_SOURCE_OWN_MS1`] after it
/// unless its own ms1 plate is destroyed, or [`at50_source_ms1`]).
pub fn at50_signer_gone(letter: char, source: &str) -> String {
    format!("{letter}'s signer is gone: restore a new signer from {source}")
}

/// §5f item 12, AT50's \<source\> for a root-made seed.
pub const AT50_SOURCE_ROOT: &str =
    "the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)";

/// §5f item 12, what follows [`AT50_SOURCE_ROOT`] unless the seed's own ms1
/// plate is given with `--destroyed`.
pub const AT50_SOURCE_OWN_MS1: &str =
    ", or its own ms1 plate where a kit other than the creator's holds one";

/// §5f item 12, AT50's \<source\> for any other seed: "\<L\>'s ms1 plate".
pub fn at50_source_ms1(letter: char) -> String {
    format!("{letter}'s ms1 plate")
}
````

#### Edit G2: `crates/mr-codec/src/lost.rs` (append)

````rust

// ---- step G: a path's keys in the shape summary's words (spec §5f AT43's <path>) ----

/// Step G (spec §5f *The triage*, item 5: AT43's \<path\>, "that path's
/// keys in the shape summary's words (§7 `address`, *A path in words*:
/// "B", "2 of {B, C, F}")"): the keys of `path`, a path of slot `slot` of
/// shape `k` of `card` as [`openings`] or [`shortfall`] gives it (its leaves
/// are node ids of the slot's tree), each key a card seat's letter (the hot
/// seat's: its child letter). A key is its letter; a `multi` "\<k\> of {B,
/// C, F}" (its keys in the order written); a hash "a hash preimage"; the
/// parts of an `and` joined by " and "; the branches an `or` keeps joined by
/// " or "; a `thresh` the path collapses (spec §7: one path) is the parts
/// of its children that every signing set of the path needs (each holding
/// one of the path's locks), then, of its other children, "\<k′\> of {…}"
/// with k′ its threshold less those, or their parts when k′ is their number;
/// an `or` within an `and`, and an `and` or an `or` within a list, in
/// parentheses (§7 `address`, *Lists and groups*); locks are left out.
/// "no key" when the path needs none.
pub fn path_key_words(card: &Card, k: usize, slot: usize, path: &Path) -> String {
    let Ok(shape) = card.shape(k) else {
        return "no key".to_owned();
    };
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    let Ok(tree) = ev.shape_tree(slot) else {
        return "no key".to_owned();
    };
    let letter = |j: u8| -> String {
        let i = map.to_card(j);
        match card.seat_letters.get(usize::from(i)) {
            Some(l) => char::from(b'A' + l).to_string(),
            None => format!("@{i}"),
        }
    };
    let locks: BTreeSet<u32> = path.locks.iter().map(|l| l.node).collect();
    match key_words(tree, path, &locks, &letter) {
        Some(w) if !w.text.is_empty() => w.text,
        _ => "no key".to_owned(),
    }
}

/// How a part of [`path_key_words`] is formed, for its parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordsKind {
    /// A key, a `multi`, a list or a hash: never in parentheses.
    Atom,
    /// Parts joined by " and ".
    And,
    /// Branches joined by " or ".
    Or,
}

/// A part of [`path_key_words`]: its words and how they are formed.
#[derive(Debug, Clone)]
struct KeyWords {
    text: String,
    kind: WordsKind,
}

/// `parts` joined by `sep` as a part of kind `kind`, each part of kind
/// `wrap` in parentheses; empty parts (a lock) left out; one part as it is.
fn joined(parts: Vec<KeyWords>, sep: &str, kind: WordsKind, wrap: WordsKind) -> KeyWords {
    let mut v: Vec<KeyWords> = parts.into_iter().filter(|p| !p.text.is_empty()).collect();
    if v.len() <= 1 {
        return v.pop().unwrap_or(KeyWords {
            text: String::new(),
            kind: WordsKind::Atom,
        });
    }
    let text = v
        .iter()
        .map(|p| {
            if p.kind == wrap {
                format!("({})", p.text)
            } else {
                p.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(sep);
    KeyWords { text, kind }
}

/// The parts joined as an `and` (an `or` part in parentheses).
fn and_of(parts: Vec<KeyWords>) -> KeyWords {
    joined(parts, " and ", WordsKind::And, WordsKind::Or)
}

/// The branches joined as an `or` (an `and` branch in parentheses).
fn or_of(parts: Vec<KeyWords>) -> KeyWords {
    joined(parts, " or ", WordsKind::Or, WordsKind::And)
}

/// The words of the part of `path` within node `n` ([`path_key_words`]);
/// `None` when no leaf or lock of the path is in `n`'s subtree.
fn key_words(
    n: &crate::tree::ENode,
    path: &Path,
    locks: &BTreeSet<u32>,
    letter: &dyn Fn(u8) -> String,
) -> Option<KeyWords> {
    use crate::tree::EBody;
    use md_codec::tag::Tag;
    let here = path.leaves.contains(&n.id);
    let atom = |text: String| KeyWords {
        text,
        kind: WordsKind::Atom,
    };
    match &n.body {
        EBody::KeyArg { index } => here.then(|| atom(letter(*index))),
        EBody::MultiKeys { k, indices } => here.then(|| {
            let keys: Vec<String> = indices.iter().map(|j| letter(*j)).collect();
            atom(format!("{k} of {{{}}}", keys.join(", ")))
        }),
        EBody::Hash256(_) | EBody::Hash160(_) => here.then(|| atom("a hash preimage".to_owned())),
        EBody::Lock(_) => (here || locks.contains(&n.id)).then(|| atom(String::new())),
        EBody::Empty => None,
        EBody::Tr { internal_key, tree } => {
            if path.key_path {
                if let md_codec::tree::InternalKey::Slot(i) = internal_key {
                    return here.then(|| atom(letter(*i)));
                }
                return None;
            }
            tree.as_deref()
                .and_then(|t| key_words(t, path, locks, letter))
        }
        EBody::Variable { k, children } => {
            let mut mand: Vec<KeyWords> = Vec::new();
            let mut rest: Vec<KeyWords> = Vec::new();
            for c in children {
                let Some(w) = key_words(c, path, locks, letter) else {
                    continue;
                };
                if locks.iter().any(|id| c.find(*id).is_some()) {
                    mand.push(w);
                } else {
                    rest.push(w);
                }
            }
            if mand.is_empty() && rest.is_empty() {
                return None;
            }
            let k_rest = usize::from(*k).saturating_sub(mand.len());
            let rest_words: Vec<KeyWords> =
                rest.into_iter().filter(|p| !p.text.is_empty()).collect();
            if k_rest > 0 && rest_words.len() > k_rest {
                let members: Vec<String> = rest_words
                    .iter()
                    .map(|p| {
                        if p.kind == WordsKind::Atom {
                            p.text.clone()
                        } else {
                            format!("({})", p.text)
                        }
                    })
                    .collect();
                mand.push(atom(format!("{k_rest} of {{{}}}", members.join(", "))));
            } else if k_rest > 0 {
                mand.extend(rest_words);
            }
            Some(and_of(mand))
        }
        EBody::Children(c) => {
            let parts = |v: &[crate::tree::ENode]| -> Vec<KeyWords> {
                v.iter()
                    .filter_map(|x| key_words(x, path, locks, letter))
                    .collect()
            };
            match n.tag {
                Tag::AndV | Tag::AndB => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| and_of(v))
                }
                Tag::TapTree | Tag::OrB | Tag::OrC | Tag::OrD | Tag::OrI => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| or_of(v))
                }
                Tag::AndOr if c.len() == 3 => {
                    let left = parts(&c[..2]);
                    let right = parts(&c[2..]);
                    if left.is_empty() && right.is_empty() {
                        return None;
                    }
                    let mut v = Vec::new();
                    if !left.is_empty() {
                        v.push(and_of(left));
                    }
                    v.extend(right);
                    Some(or_of(v))
                }
                _ => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| and_of(v))
                }
            }
        }
    }
}
````

#### Edit G3: `crates/mr-cli/src/lost_or_stolen/gone.rs` (replace)

````rust
use super::{Out, Run};

/// Step G: AT43 per shape, with the counted-as-gone lines (spec §5f *The
/// triage*, item 5).
pub(crate) fn at43(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT44 and the destroyed item lines (spec §5f *The triage*).
pub(crate) fn at44(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT46's destroyed form (spec §5f *The triage*).
pub(crate) fn at46(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT50 (spec §5f *The triage*).
pub(crate) fn at50(run: &Run, out: &mut Out) {
    let _ = (run, out);
}
````

````rust
use std::collections::BTreeSet;

use mr_codec::card::Card;
use mr_codec::lost::{Abs, At, Form, Held, Item, Opening, Rel, SeatRef, SeedAnalysis};
use mr_codec::lost_text;
use mr_codec::seeds::and_list;

use super::{Out, Run};

/// Step G: AT43 per shape, with the counted-as-gone lines (spec §5f *The
/// triage*, item 5): on a run with a `--destroyed` item, when a seat of a
/// card given is gone, each shape of each card that uses a gone seat (the
/// cards' order, then shape order) by the opening of its card's surviving
/// seats at the members (e_s, s), the older-epoch line (step H's) after the
/// first such line that a valid member (e, s), e ≠ e_s, could change, the
/// sweep lines, the successor line when its list is not empty, then the
/// counted-as-gone lines; when no seat is gone, "no seat is left …".
pub(crate) fn at43(run: &Run, out: &mut Out) {
    if run.destroyed.is_empty() {
        return;
    }
    let a = &run.analysis;
    let input = run.input();
    if a.cards.iter().all(|ca| ca.gone.is_empty()) {
        out.push(lost_text::NO_SEAT_GONE);
        return;
    }
    let mut sweeps: Vec<String> = Vec::new();
    for (c, ca) in a.cards.iter().enumerate() {
        if ca.copy {
            continue;
        }
        let survivors = a.survivors(c);
        for (k, seats) in ca.shape_seats.iter().enumerate() {
            if seats.is_disjoint(&ca.gone) {
                continue;
            }
            let shape = shape_name(run, c, k);
            let o = a.opening(&input, c, k, &survivors, At::Es);
            let line = at43_line(&run.cards[c], k, &shape, o.as_ref());
            out.push(line.clone());
            if let Some(o) = &o {
                if o.form == Form::Now {
                    let path = mr_codec::lost::path_key_words(&run.cards[c], k, o.slot, &o.path);
                    sweeps.push(lost_text::at43_sweep(&shape, &path));
                }
            }
            if !out.older_epoch_printed && could_change(run, c, k, &survivors, &shape, &line) {
                super::sweep::older_epoch(run, out, c, k);
            }
        }
    }
    for s in sweeps {
        out.push(s);
    }
    if !a.at43_seats.is_empty() {
        out.push(lost_text::at43_successor(&seats_text(&a.at43_seats)));
    }
    let pos = &a.cards[0];
    let hot = pos.hot.map(|h| (h.seat, h.entry.parent));
    let held_none = run.held == Held::None;
    for &i in pos.gone.iter().filter(|i| Some(**i) != hot.map(|h| h.0)) {
        let Some(seed) = a.seed_of(&input, SeatRef::Seat(i)) else {
            continue;
        };
        let l = super::letter(seed.key.letter);
        let mut why = if seed.root_made && !seed.ms1_named {
            lost_text::gone_why_root(l)
        } else {
            lost_text::GONE_WHY_MS1.to_owned()
        };
        if run.root_letters.is_none() {
            why.push_str(&lost_text::gone_why_root_letters(l));
        }
        let rerun = lost_text::gone_rerun(held_none, &format!("@{i}"));
        out.push(lost_text::counted_as_gone(i, l, &why, &rerun));
    }
    if let Some((h, parent)) = hot {
        if pos.gone.contains(&h) {
            let rerun = lost_text::gone_rerun(held_none, &format!("@{h}"));
            out.push(lost_text::hot_counted_as_gone(
                h,
                super::letter(parent),
                &rerun,
            ));
        }
    }
}

/// Step G: AT44 and the destroyed item lines (spec §5f *The triage*, item
/// 5): under any `--destroyed` item, AT44 with the destroyed items' words,
/// then, in the order given, the line of each `hot`, `mk1@<i>`, `card` and
/// `journal` among them.
pub(crate) fn at44(run: &Run, out: &mut Out) {
    if run.destroyed.is_empty() {
        return;
    }
    out.push(lost_text::at44(&destroyed_words(run)));
    let a = &run.analysis;
    for item in &run.destroyed {
        match item {
            Item::Hot => {
                let h = a.live_hot.or(a.cards[0].hot);
                let Some(h) = h else { continue };
                let parent = a.cards[0].hot.map_or(h.entry.parent, |p| p.entry.parent);
                if a.replaced.contains(&h.seat) {
                    out.push(lost_text::HOT_GONE_SUCCESSOR);
                } else {
                    out.push(lost_text::hot_gone_same_child(super::letter(parent)));
                }
            }
            Item::Mk1(i) => out.push(lost_text::mk1_gone(*i)),
            Item::Card => out.push(lost_text::CARD_GONE),
            Item::Journal => out.push(lost_text::JOURNAL_GONE),
            _ => {}
        }
    }
}

/// Step G: AT46's destroyed form (spec §5f *The triage*, item 9): the seats
/// of the positional card, other than its hot seat, whose seed has no plate
/// left but a carrier, or "none", then, when a seat of it is gone, its gone
/// seats.
pub(crate) fn at46(run: &Run, out: &mut Out) {
    if run.destroyed.is_empty() {
        return;
    }
    let a = &run.analysis;
    let pos = &a.cards[0];
    let hot = pos.hot.map(|h| h.seat);
    let mut signers_only: BTreeSet<u8> = BTreeSet::new();
    for s in a
        .seeds
        .iter()
        .filter(|s| s.no_plate_left && !s.no_carrier_left)
    {
        if let Some(f) = s.fills.first() {
            signers_only.extend(f.iter().copied().filter(|j| Some(*j) != hot));
        }
    }
    let list = if signers_only.is_empty() {
        "none".to_owned()
    } else {
        seats_text(&signers_only)
    };
    let gone = (!pos.gone.is_empty()).then(|| seats_text(&pos.gone));
    out.push(lost_text::at46_destroyed(
        &destroyed_words(run),
        &list,
        gone.as_deref(),
    ));
}

/// Step G: AT50 (spec §5f *The triage*, item 12): for each card seat of the
/// positional card, ascending, the first form that applies: not named, the
/// "assumed safe" line; gone or named plain, no line; else the line of each
/// seed whose lowest seat on the positional card it is ([`seed_line`]).
pub(crate) fn at50(run: &Run, out: &mut Out) {
    let a = &run.analysis;
    let Some(pos) = a.cards.first() else { return };
    let card = &run.cards[0];
    let hot = pos.hot.map(|h| h.seat);
    for i in 0..pos.seat_count {
        if !a.named.contains(&i) {
            if Some(i) == hot {
                out.push(lost_text::at50_hot_safe(i));
            } else if let Some(l) = card.seat_letters.get(usize::from(i)) {
                out.push(lost_text::at50_safe(i, super::letter(*l)));
            }
            continue;
        }
        if pos.gone.contains(&i) || pos.thief.contains(&i) {
            continue;
        }
        for seed in a
            .seeds
            .iter()
            .filter(|s| s.fills.first().and_then(|f| f.first()) == Some(&i))
        {
            if let Some(line) = seed_line(run, seed) {
                out.push(line);
            }
        }
    }
}

/// AT50's line for `seed` at its lowest seat (spec §5f item 12, its third
/// to fifth forms; plan decision G-D7: none for a seed with no carrier
/// left, whose seat is then the hot seat its device keeps).
fn seed_line(run: &Run, seed: &SeedAnalysis) -> Option<String> {
    let l = super::letter(seed.key.letter);
    if seed.no_carrier_left {
        return None;
    }
    if seed.no_plate_left {
        return Some(if seed.held {
            lost_text::at50_only_your_signer(l)
        } else if seed.root_made && !seed.ms1_named {
            lost_text::at50_holder_root(l)
        } else {
            lost_text::at50_holder(l)
        });
    }
    if !seed.signer_destroyed {
        return None;
    }
    let source = if seed.root_made {
        let input = run.input();
        let own_destroyed = run.destroyed.iter().any(|it| match it {
            Item::Ms1(r) => run
                .analysis
                .seed_of(&input, *r)
                .is_some_and(|s| s.key == seed.key),
            _ => false,
        });
        if own_destroyed {
            lost_text::AT50_SOURCE_ROOT.to_owned()
        } else {
            format!(
                "{}{}",
                lost_text::AT50_SOURCE_ROOT,
                lost_text::AT50_SOURCE_OWN_MS1
            )
        }
    } else {
        lost_text::at50_source_ms1(l)
    };
    Some(lost_text::at50_signer_gone(l, &source))
}

/// \<shape\> (spec §5f *The triage*): "shape \<k\>" on a run given one
/// card, "shape \<k\> of card \<d\>" on a run given several.
fn shape_name(run: &Run, c: usize, k: usize) -> String {
    if run.cards.len() > 1 {
        lost_text::gone_shape(k, Some(&run.cards[c].digest().to_hex()))
    } else {
        lost_text::gone_shape(k, None)
    }
}

/// Seats as "@0, @1 and @2", ascending.
fn seats_text(seats: &BTreeSet<u8>) -> String {
    let v: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
    and_list(&v)
}

/// The `--destroyed` items' words, in the order given, joined as a list
/// (AT44's and AT46's \<what\>).
fn destroyed_words(run: &Run) -> String {
    let pos = &run.cards[0];
    let v: Vec<String> = run
        .destroyed
        .iter()
        .map(|it| {
            let l = it
                .seat_ref()
                .and_then(|r| mr_codec::lost::seed_key(pos, r))
                .map_or('?', |k| super::letter(k.letter));
            lost_text::gone_item_words(it, l)
        })
        .collect();
    and_list(&v)
}

/// AT43's line of shape `k` of `card` from the surviving seats' opening `o`
/// (spec §5f item 5): \<letters\> the opening's signers' letters, joined as
/// a list; \<path\> [`mr_codec::lost::path_key_words`].
fn at43_line(card: &Card, k: usize, shape: &str, o: Option<&Opening>) -> String {
    let Some(o) = o else {
        return lost_text::at43_never(shape);
    };
    let letters: Vec<String> = o
        .signers
        .iter()
        .map(|j| {
            card.seat_letters
                .get(usize::from(*j))
                .map_or_else(|| format!("@{j}"), |l| super::letter(*l).to_string())
        })
        .collect();
    let letters = and_list(&letters);
    let path = mr_codec::lost::path_key_words(card, k, o.slot, &o.path);
    let until = |a: Abs| match a {
        Abs::Height(h) => lost_text::at43_until_height(h),
        Abs::Time(t) => lost_text::at43_until_time(t),
    };
    let after = |r: Rel| match r {
        Rel::Blocks(n) => lost_text::at43_after_blocks(n),
        Rel::Time { days, .. } => lost_text::at43_after_days(days),
    };
    match o.form {
        Form::Now => lost_text::at43_now(shape, &letters, &path),
        Form::Absolute(a) => lost_text::at43_frozen(shape, &until(a), &letters, &path),
        Form::Relative(r) => lost_text::at43_relative(shape, &letters, &after(r), &path),
        Form::Both(a, r) => lost_text::at43_both(shape, &until(a), &letters, &after(r), &path),
    }
}

/// *Paths*' order of two openings: the least wait, then no relative lock
/// first, then the lower slot, then the path's order.
fn order(o: &Opening) -> (i64, bool, usize, usize) {
    (o.wait, o.has_relative(), o.slot, o.path_index)
}

/// The least of `v` by [`order`].
fn least(v: impl IntoIterator<Item = Option<Opening>>) -> Option<Opening> {
    v.into_iter().flatten().min_by_key(order)
}

/// Whether two openings read the same at every member between them: both
/// none, or the same path (slot and place) with the same form.
fn same(a: &Option<Opening>, b: &Option<Opening>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.slot == y.slot && x.path_index == y.path_index && x.form == y.form,
        _ => false,
    }
}

/// Whether a valid member (e, s), e ≠ e_s, could change AT43's line `line`
/// of shape `k` of card `c` (spec §5f *Paths*: that line, computed with (e,
/// s) in place of (e_s, s), would read otherwise; J3-OPEN-R1 Q4, option A).
/// Plan decision G-D4: each lock value is non-decreasing in e (spec §5), so
/// a path's wait is too, and when the opening read with (0, s) (or (E_s,
/// s)) in place of (e_s, s) is the same path with the same form as at (e_s,
/// s), every member between reads the same; otherwise the line is computed
/// at that end and, when it reads the same, at every member of the range.
fn could_change(
    run: &Run,
    c: usize,
    k: usize,
    survivors: &BTreeSet<u8>,
    shape: &str,
    line: &str,
) -> bool {
    let a = &run.analysis;
    let input = run.input();
    let Ok(sh) = run.cards[c].shape(k) else {
        return false;
    };
    let slots = sh.evaluator().slot_count();
    let eps: Vec<_> = (0..slots).map(|s| a.slot_epochs(&input, c, k, s)).collect();
    let at = |e: u64, s: usize| a.opening(&input, c, k, survivors, At::Member { e, s });
    let per: Vec<Option<Opening>> = (0..slots)
        .map(|s| eps[s].and_then(|x| at(x.e_s, s)))
        .collect();
    let base = least(per.iter().cloned());
    let with = |s: usize, o: Option<Opening>| -> Option<Opening> {
        least(
            per.iter()
                .enumerate()
                .filter(|(t, _)| *t != s)
                .map(|(_, x)| x.clone())
                .chain(std::iter::once(o)),
        )
    };
    let reads = |o: &Option<Opening>| at43_line(&run.cards[c], k, shape, o.as_ref());
    for (s, x) in eps.iter().enumerate() {
        let Some(x) = x else { continue };
        let mut ranges: Vec<(u64, u64, u64)> = Vec::new();
        if x.e_s > 0 {
            ranges.push((0, x.e_s - 1, 0));
        }
        if x.e_s < x.last {
            ranges.push((x.e_s + 1, x.last, x.last));
        }
        for (lo, hi, end) in ranges {
            let o = with(s, at(end, s));
            if same(&o, &base) {
                continue;
            }
            if reads(&o) != line {
                return true;
            }
            if (lo..=hi).any(|e| reads(&with(s, at(e, s))) != line) {
                return true;
            }
        }
    }
    false
}
````
