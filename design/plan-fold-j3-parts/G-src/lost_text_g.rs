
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
