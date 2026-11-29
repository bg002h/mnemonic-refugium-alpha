# Section O: RED blocks (step 1)

Rows of section O, all in `crates/mr-cli/tests/fj3_los.rs` (row table:
author O), appended in one block, R401: TRACE's 17 rows section O
authors (16 homed O; `fj3_out_at49_at50_at51` homed G, its AT50 legs
step G's) and the 13 rows this section adds (each also in
`O-planowned.md`, all homed O). R400 appends the section's helpers to
`fj3_common` (the fixtures NB, BO, NAB, NT and NR as `o_nb`, `o_bo`,
`o_nab`, `o_nt`, `o_nr`, their blocks `O_BOTH_BLOCK`, `O_TIME_BLOCK`,
`O_RELT_BLOCK`; `o_line`, `o_none`, `o_after`, `o_order`; the literals
`O_AT51_TAIL`, `O_AT49` and `o_signer_form`), each with a `///` line
naming its rows. E400 fixes TRACE row
`fj3_compute_same_seed_across_cards` (measured: the sweep order the rule
gives, and step L computes, is shape 1 of card <dS>, shape 1 of card
<dN>, shape 0 of card <dS>, shape 0 of card <dN>: B alone spends each
card's shape 1 now and neither shape 0; the row as written lists the
four shapes in another order "in the sweep order", which no build of the
rule prints).

New rows (homed O; their TRACE text in `O-planowned.md`):
`fj3_verdict_letters_tie`, `fj3_verdict_opening_forms`,
`fj3_verdict_sweep_order_ties`, `fj3_verdict_at40_forms`,
`fj3_out_list_joins`, `fj3_out_two_compromised_seats`,
`fj3_out_privacy_forms`, `fj3_out_at45_two_cards`, `fj3_out_at46_clauses`,
`fj3_out_at42_root_rerun`, `fj3_out_at42_item_kinds`, `fj3_out_o_order`,
`fj3_out_plain_and_destroyed_words`. The lead adds each to `rows.md`
(file `fj3_los.rs`, home O, author O).

Every expected text is a literal from its TRACE row (or, for a new row,
from `O-planowned.md`'s row), `<x>` filled from the fixtures (`ids`,
`Made::digest`, `hot_letters`, `DATE`); no row calls
`mr_codec::lost_text`. At RED every row fails: `mr lost-or-stolen` is
clap's "unrecognized subcommand" (exit 2) and every row first asserts
exit 0, then a text; at V's stubs (`c54b294f`) every row fails on its
first triage line (measured: *Machine checks* in `O-green.md`).
`fj3_refuse_both_forms` (V's R302) is not changed.

#### Edit R400: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section O's helpers (plan step 1, section O) --------------------------

/// Fixture NB (row `fj3_verdict_opening_forms`, section O): NA's command
/// over NA's first block alone (member (0, 0)'s C path opens at height H +
/// 1000).
pub fn o_nb() -> Made {
    create(&two_seats(&[NA_BLOCKS[0]]))
}

/// The block of fixtures BO and NAB (row `fj3_verdict_opening_forms`,
/// section O): C's path has an absolute lock at H + 1000 and a relative
/// lock of 52560 blocks.
pub const O_BOTH_BLOCK: &str = "template wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1001000),older(52560)))))\nslots none\ndelta-blocks 52560";

/// Fixture BO (row `fj3_verdict_opening_forms`, section O): NA's command
/// over [`O_BOTH_BLOCK`] alone.
pub fn o_bo() -> Made {
    create(&two_seats(&[O_BOTH_BLOCK]))
}

/// Fixture NAB (row `fj3_verdict_opening_forms`, section O): NA's command
/// over [`O_BOTH_BLOCK`] (shape 0) and NA's second block (shape 1).
pub fn o_nab() -> Made {
    create(&two_seats(&[O_BOTH_BLOCK, NA_BLOCKS[1]]))
}

/// The block of fixture NT (row `fj3_verdict_opening_forms`, section O):
/// C's path opens at time 1,950,000,000.
pub const O_TIME_BLOCK: &str = "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1950000000))))\nslots none\ndelta-seconds 31536000";

/// Fixture NT (row `fj3_verdict_opening_forms`, section O): NA's command
/// over [`O_TIME_BLOCK`] alone, with `--accept-set-end` (its time delta
/// ends before the tip plus the horizon).
pub fn o_nt() -> Made {
    let mut a = two_seats(&[O_TIME_BLOCK]);
    a.push("--accept-set-end".to_owned());
    create(&a)
}

/// The block of fixture NR (row `fj3_verdict_opening_forms`, section O):
/// C's path has a relative time lock of 675 units of 512 s (4 days).
pub const O_RELT_BLOCK: &str =
    "template wsh(or_d(pk(@0),and_v(v:pk(@1),older(4194979))))\nslots none";

/// Fixture NR (row `fj3_verdict_opening_forms`, section O): NA's command
/// over [`O_RELT_BLOCK`] alone, with `--role carol=cosigner:C` in place of
/// `--role bob=heir:C` (an heir's path never spends today).
pub fn o_nr() -> Made {
    let mut a = two_seats(&[O_RELT_BLOCK]);
    let at = a
        .iter()
        .position(|x| x == "bob=heir:C")
        .expect("NA's heir role");
    a[at] = "carol=cosigner:C".to_owned();
    create(&a)
}

/// Rows of section O (`fj3_verdict_*`, `fj3_out_*`): the one stdout line
/// of `o` starting with `prefix` (asserts exactly one).
pub fn o_line(o: &Output, prefix: &str) -> String {
    let v: Vec<String> = out_lines(o)
        .into_iter()
        .filter(|l| l.starts_with(prefix))
        .collect();
    assert_eq!(v.len(), 1, "one line starting {prefix:?} in:\n{}", out(o));
    v[0].clone()
}

/// Rows of section O: asserts no stdout line of `o` starts with any of
/// `prefixes`.
pub fn o_none(o: &Output, prefixes: &[&str]) {
    for p in prefixes {
        assert!(
            !out_lines(o).iter().any(|l| l.starts_with(p)),
            "a line starts {p:?} in:\n{}",
            out(o)
        );
    }
}

/// Rows of section O: the stdout line of `o` right after the line `line`.
pub fn o_after(o: &Output, line: &str) -> String {
    crate::fj1_common::line_after(&out(o), line)
}

/// Rows `fj3_out_o_order`, `fj3_verdict_at39_no_opening` (section O):
/// asserts the first stdout lines of `o` starting with each of `prefixes`
/// exist and stand in that order.
pub fn o_order(o: &Output, prefixes: &[&str]) {
    let ls = out_lines(o);
    let mut last = 0;
    for p in prefixes {
        let at = ls
            .iter()
            .position(|l| l.starts_with(p))
            .unwrap_or_else(|| panic!("no line starting {p:?} in:\n{}", out(o)));
        assert!(at >= last, "{p:?} is out of order in:\n{}", out(o));
        last = at;
    }
}

/// Rows `fj3_out_at49_at50_at51`, `fj3_out_list_joins`, `fj3_out_o_order`,
/// `fj3_out_plain_and_destroyed_words` (section O): AT51's text after "Was anything else stored with <what>? ".
pub const O_AT51_TAIL: &str = "Name it too: plain if it is missing or may have been taken, with `--destroyed` if you know it was destroyed: `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`. Anything you do not name is assumed safe";

/// Rows `fj3_out_at49_at50_at51`, `fj3_out_o_order` (section O): AT49's
/// text.
pub const O_AT49: &str = "Everything stored with a stolen item is suspect: name too, plain, every plate or signer that was at the same place. Never load a replacement seed on a signer that was there: set it aside, powered off, for inspection";

/// Rows `fj3_out_at42_forms`, `fj3_out_at42_item_kinds` (section O): AT42's
/// `signer@<i>` form for letter `l`, after "If you are certain no
/// one has the signer holding <l>: ".
pub fn o_signer_form(l: char) -> String {
    format!(
        "restore a new signer from {l}'s ms1 plate, or, if a root made {l} (your kit notes' line \"root <n> made letters …\" lists {l}), from the root plate on the offline computer: see `mr procedure restoring-from-the-root-plate`"
    )
}
````

#### Edit R401: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

// ---- section O's rows: the verdict and the plain-item lines --------------

#[test]
fn fj3_verdict_at39_no_opening() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    assert!(
        out_lines(&o)[0].starts_with("tip = "),
        "the tip line first:\n{}",
        out(&o)
    );
    in_order(
        &out(&o),
        &[
            "this verdict covers only the cards given; this set may have addenda: give every card with `--card`".to_owned(),
            "you hold seats @0".to_owned(),
            "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone.".to_owned(),
            "sweep order: shape 0".to_owned(),
        ],
    );
    o_none(&o, &["EMERGENCY"]);
}

#[test]
fn fj3_verdict_at38_one_letter() {
    let n = n();
    let o = los_on(&[&n], "signer@0 --held @1");
    exit(&o, 0);
    has_line(
        &out(&o),
        "EMERGENCY. Whoever holds the signer holding B can spend shape 1 now without anyone else: B alone meets its threshold. Sweep shape 1 first.",
    );
    has_line(&out(&o), "sweep order: shape 1 and shape 0");
    lacks(&out(&o), "opens to them");
}

#[test]
fn fj3_verdict_at38_two_items() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 signer@1 --held @0");
    exit(&o, 0);
    let first = "EMERGENCY. Whoever holds the ms1 plate of F or the signer holding C can spend shape 0 now without anyone else: C and F together meet its threshold. Sweep shape 0 first.";
    has_line(&out(&o), first);
    assert_eq!(
        o_after(&o, first),
        "Whoever holds the ms1 plate of F or the signer holding C can also spend every deposit to shape 1 older than 52560 blocks now: C alone meets its threshold."
    );
    lacks(&out(&o), "opens to them");
    has_line(&out(&o), "sweep order: shape 0 and shape 1");
}

#[test]
fn fj3_verdict_relative_clause() {
    let n = n();
    let o = los_on(&[&n], "@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "EMERGENCY. Whoever holds seed C can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first.",
    );
    o_none(&o, &["Not an emergency", "A deposit to"]);
    has_line(&out(&o), "sweep order: shape 1 and shape 0");
}

#[test]
fn fj3_verdict_relative_before_absolute() {
    let na = na();
    let o = los_on(&[&na], "@1 --held @0");
    exit(&o, 0);
    let first = "EMERGENCY. Whoever holds seed C can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first.";
    // <h> = H + 1000, as the tip line writes a height.
    assert_eq!(H + 1000, 1_001_000);
    assert_eq!(
        o_after(&o, first),
        "Shape 0 opens to them at height 1,001,000."
    );
    in_order(
        &out(&o),
        &[
            first.to_owned(),
            "Shape 0 opens to them at height 1,001,000.".to_owned(),
            "sweep order: shape 1 and shape 0".to_owned(),
        ],
    );
    o_none(&o, &["Not an emergency"]);
}

#[test]
fn fj3_verdict_sweep_order_now_first() {
    let ns = ns();
    let o = los_on(&[&ns], "ms1@2 signer@1 --held @0");
    exit(&o, 0);
    let first = "EMERGENCY. Whoever holds the ms1 plate of F or the signer holding C can spend shape 1 now without anyone else: C and F together meet its threshold. Sweep shape 1 first.";
    has_line(&out(&o), first);
    assert_eq!(
        o_after(&o, first),
        "Whoever holds the ms1 plate of F or the signer holding C can also spend every deposit to shape 0 older than 52560 blocks now: C alone meets its threshold."
    );
    has_line(&out(&o), "sweep order: shape 1 and shape 0");
}

#[test]
fn fj3_verdict_at40() {
    let hn = hn();
    let (x0, _, _) = hot_letters();
    let at40 = "your hot wallet's seed is a child of B: sweep it first; it needs no other key";
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    in_order(
        &out(&o),
        &[
            format!(
                "EMERGENCY. Whoever holds the hot device can spend shape 1 now without anyone else: {x0} alone meets its threshold. Sweep shape 1 first."
            ),
            at40.to_owned(),
            "sweep order: shape 1".to_owned(),
        ],
    );
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    has_line(&out(&o), at40);
    has_line(&out(&o), "sweep order: shape 0 and shape 1");
    let o = los_on(&[&hn], "signer@1 --held @0");
    exit(&o, 0);
    o_none(&o, &["your hot wallet's seed"]);
}

#[test]
fn fj3_verdict_root() {
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "EMERGENCY. Whoever holds the root plate can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first.",
    );
}

#[test]
fn fj3_held_values() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0 @1");
    exit(&o, 0);
    has_line(&out(&o), "you hold seats @0 and @1");
    has_line(
        &out(&o),
        "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone.",
    );
    lacks(&out(&o), "seed C");
}

#[test]
fn fj3_out_at41_at42() {
    let n = n();
    let id = ids(&n);
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    let at41 = format!(
        "Treat as stolen (recommended): take no address from shapes {}, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats @2",
        id[0]
    );
    has_line(&out(&o), &at41);
    assert_eq!(
        o_after(&o, &at41),
        "If you are certain no one has the ms1 plate of F: engrave a new ms1 plate of F from a signer that shows its words, or make a successor when convenient"
    );
}

#[test]
fn fj3_out_at42_forms() {
    let n = n();
    let o = los_on(&[&n], "signer@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "If you are certain no one has the signer holding C: {}",
            o_signer_form('C')
        ),
    );
    let hn = hn();
    let o = los_on(&[&hn], "hot --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "If you are certain no one has the hot device: set up the hot wallet again on a new device from B's same child",
    );
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "If you are certain no one has the root plate: keep the root plate as lost only if you saw it destroyed: then run again with `--destroyed root`, and act now",
    );
}

#[test]
fn fj3_out_privacy_only() {
    let n = n();
    let o = los_on(&[&n], "card --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "This is privacy only: whoever holds a card copy sees the templates; no key that spends is exposed.",
    );
    lacks(&out(&o), "Optionally");
    has_line(
        &out(&o),
        "If you are certain no one has a card copy: nothing moves; write it in the journal",
    );
    o_none(
        &o,
        &[
            "Treat as stolen",
            "COMPROMISED SEAT",
            "next:",
            "you can sweep",
            "you cannot sweep",
        ],
    );
    // (review r2 I-4) AT46's empty-<ids> form.
    has_line(
        &out(&o),
        "journal: DATE: a card copy reported missing or taken; treated as stolen (or: not treated as stolen, because REASON)",
    );
    lacks(&out(&o), "shapes  stopped");
    let o = los_on(&[&n], "mk1@2 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "This is privacy only: whoever holds an mk1 plate of seat @2 sees seat @2's xpub, and with a card every address and balance of the shapes that use it; no key that spends is exposed. Optionally make a successor with new rounds for seats @2: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`",
    );
}

#[test]
fn fj3_out_at45_at46() {
    let n = n();
    let id = ids(&n);
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    let at45 = format!(
        "COMPROMISED SEAT @2 (letter F) {DATE}: take no address from shapes {}",
        id[0]
    );
    has_line(&out(&o), &at45);
    assert_eq!(
        o_after(&o, &at45),
        format!(
            "journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @2 compromised; shapes {} stopped",
            id[0]
        )
    );
    let hn = hn();
    let hid = ids(&hn);
    let (x0, _, _) = hot_letters();
    let o = los_on(&[&hn], "hot --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "COMPROMISED SEAT @2 (letter {x0}) {DATE}: take no address from shapes {}",
            hid[1]
        ),
    );
}

#[test]
fn fj3_compute_same_seed_across_cards() {
    let n = n();
    let s1 = s_(&n);
    let (ds, dn) = (&s1.digest, &n.digest);
    let o = los_on(&[&s1, &n], "ms1@0 --held @1");
    exit(&o, 0);
    // `T` holds @0 on both cards: all four shapes in the sweep order, by
    // its rule (B alone spends each card's shape 1 now and no shape 0).
    has_line(
        &out(&o),
        &format!(
            "sweep order: shape 1 of card {ds}, shape 1 of card {dn}, shape 0 of card {ds} and shape 0 of card {dn}"
        ),
    );
    // Seed H: only S's shape 0 (N's @2 is F).
    let o = los_on(&[&s1, &n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(&out(&o), &format!("sweep order: shape 0 of card {ds}"));
}

#[test]
fn fj3_compute_hot_child_match() {
    let hn = hn();
    let hn1 = hn1(&hn);
    let (_, x1, _) = hot_letters();
    let o = los_on(&[&hn1, &hn], "hot --held @0,@1");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "EMERGENCY. Whoever holds the hot device can spend shape 1 of card {} now without anyone else: {x1} alone meets its threshold. Sweep shape 1 of card {} first.",
            hn1.digest, hn1.digest
        ),
    );
    has_line(
        &out(&o),
        &format!("sweep order: shape 1 of card {}", hn1.digest),
    );
    for k in 0..2 {
        lacks(&out(&o), &format!("shape {k} of card {}", hn.digest));
    }
}

#[test]
fn fj3_at42_hot_successor_child() {
    let hn = hn();
    let successor = "If you are certain no one has the hot device: set up the hot wallet on a new device from the successor's new hot child (below), never B's same child";
    for items in [
        "hot signer@0 --held @1",
        "hot --destroyed ms1@0 --destroyed signer@0 --held @1",
    ] {
        let o = los_on(&[&hn], items);
        exit(&o, 0);
        has_line(&out(&o), successor);
        lacks(&out(&o), "again on a new device from B's same child");
    }
    let o = los_on(&[&hn], "hot --held @1");
    exit(&o, 0);
    has_line(
        &out(&o),
        "If you are certain no one has the hot device: set up the hot wallet again on a new device from B's same child",
    );
}

#[test]
fn fj3_out_at49_at50_at51() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    in_order(
        &out(&o),
        &[
            O_AT49.to_owned(),
            "seat @0 (letter B): assumed safe, since you did not name it".to_owned(),
            "seat @1 (letter C): assumed safe, since you did not name it".to_owned(),
        ],
    );
    // No AT50 line for @2 (AT47's "seat @2: …" line is not AT50's).
    o_none(&o, &["seat @2 (letter F)"]);
    assert_eq!(
        out_lines(&o).last().map(String::as_str),
        Some(format!("Was anything else stored with the ms1 plate of F? {O_AT51_TAIL}").as_str()),
        "AT51 last:\n{}",
        out(&o)
    );
    let hn = hn();
    let o = los_on(&[&hn], "signer@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "seat @2 (hot): assumed safe, since you did not name it",
    );
    // (r1 M-10) the item names the hot parent B, so it names the hot seat.
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    // No AT50 line for the hot seat (AT47's "seat @2 is the hot seat …"
    // line is not AT50's).
    o_none(&o, &["seat @2 (hot)"]);
}

#[test]
fn fj3_verdict_letters_tie() {
    let n = n();
    let o = los_on(&[&n], "signer@2 signer@1 signer@0 --held none");
    exit(&o, 0);
    let what = "the signer holding F or the signer holding C or the signer holding B";
    let first = format!(
        "EMERGENCY. Whoever holds {what} can spend shape 0 now without anyone else: B and C together meet its threshold. Sweep shape 0 first."
    );
    has_line(&out(&o), &first);
    assert_eq!(
        o_after(&o, &first),
        format!("Whoever holds {what} can also spend shape 1 now: B alone meets its threshold.")
    );
}

#[test]
fn fj3_out_list_joins() {
    let n = n();
    let id = ids(&n);
    let o = los_on(&[&n], "signer@2 signer@1 signer@0 --held none");
    exit(&o, 0);
    let what = "the signer holding F, the signer holding C and the signer holding B";
    has_line(
        &out(&o),
        &format!(
            "Treat as stolen (recommended): take no address from shapes {} and {}, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats @0, @1 and @2",
            id[0], id[1]
        ),
    );
    has_line(
        &out(&o),
        &format!(
            "journal: DATE: {what} reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @0, @1 and @2 compromised; shapes {} and {} stopped",
            id[0], id[1]
        ),
    );
    has_line(
        &out(&o),
        &format!("Was anything else stored with {what}? {O_AT51_TAIL}"),
    );
}

#[test]
fn fj3_out_two_compromised_seats() {
    let n = n();
    let id = ids(&n);
    let o = los_on(&[&n], "signer@2 ms1@0 --held @1");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "Treat as stolen (recommended): take no address from shapes {} and {}, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats @0 and @2",
            id[0], id[1]
        ),
    );
    let at45_0 = format!(
        "COMPROMISED SEAT @0 (letter B) {DATE}: take no address from shapes {} and {}",
        id[0], id[1]
    );
    let at45_2 = format!(
        "COMPROMISED SEAT @2 (letter F) {DATE}: take no address from shapes {}",
        id[0]
    );
    assert_eq!(o_after(&o, &at45_0), at45_2, "AT45 ascending:\n{}", out(&o));
    assert_eq!(
        o_after(&o, &at45_2),
        format!(
            "journal: DATE: the signer holding F and the ms1 plate of B reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @0 and @2 compromised; shapes {} and {} stopped",
            id[0], id[1]
        )
    );
}

#[test]
fn fj3_verdict_opening_forms() {
    let what = "the signer holding C";
    let o = los_on(&[&o_nb()], "signer@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "Not an emergency today. Whoever holds {what} cannot spend any shape alone until height 1,001,000 (shape 0)."
        ),
    );
    let o = los_on(&[&o_bo()], "signer@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "Not an emergency today. Whoever holds {what} cannot spend any shape alone until height 1,001,000, and 52560 blocks after each deposit (shape 0)."
        ),
    );
    let o = los_on(&[&o_nt()], "signer@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "Not an emergency today. Whoever holds {what} cannot spend any shape alone until time 1,950,000,000 (≈ 2031-10-17) (shape 0)."
        ),
    );
    let o = los_on(&[&o_nab()], "signer@1 --held @0");
    exit(&o, 0);
    let first = format!(
        "EMERGENCY. Whoever holds {what} can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first."
    );
    assert_eq!(
        o_after(&o, &first),
        "Shape 0 opens to them at height 1,001,000, and 52560 blocks after each deposit."
    );
    let o = los_on(&[&o_nr()], "signer@1 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "EMERGENCY. Whoever holds {what} can spend every deposit to shape 0 older than 4 days now without anyone else: C alone meets its threshold. Sweep shape 0 first."
        ),
    );
}

#[test]
fn fj3_verdict_sweep_order_ties() {
    let hn = hn();
    let hn1 = hn1(&hn);
    let (d1, d0) = (&hn1.digest, &hn.digest);
    let o = los_on(&[&hn1, &hn], "signer@0 --held @1");
    exit(&o, 0);
    let w = "Whoever holds the signer holding B";
    in_order(
        &out(&o),
        &[
            format!(
                "EMERGENCY. {w} can spend shape 0 of card {d1} now without anyone else: B alone meets its threshold. Sweep shape 0 of card {d1} first."
            ),
            format!("{w} can also spend shape 1 of card {d1} now: B alone meets its threshold."),
            format!("{w} can also spend shape 0 of card {d0} now: B alone meets its threshold."),
            format!("{w} can also spend shape 1 of card {d0} now: B alone meets its threshold."),
        ],
    );
    has_line(
        &out(&o),
        &format!(
            "sweep order: shape 0 of card {d1}, shape 1 of card {d1}, shape 0 of card {d0} and shape 1 of card {d0}"
        ),
    );
}

#[test]
fn fj3_verdict_at40_forms() {
    let hs = hs();
    let o = los_on(&[&hs], "signer@E --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "your hot wallet's seed is a child of E: sweep it first; it needs no other key",
    );
    let hn = hn();
    let at40 = "your hot wallet's seed is a child of B: sweep it first; it needs no other key";
    let o = los_on(&[&hn], "hot signer@0 --held @1");
    exit(&o, 0);
    assert_eq!(o_line(&o, "your hot wallet's seed"), at40, "AT40 once");
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    assert_eq!(
        o_after(
            &o,
            "Whoever holds the signer holding B can also spend shape 1 now: B alone meets its threshold."
        ),
        at40
    );
    assert_eq!(o_after(&o, at40), "sweep order: shape 0 and shape 1");
    // AT40 through plain `root` with the hot parent root-made (J3 plan
    // review r1 L I-2, row 1): HN, `root --root-letters B --held @1`.
    let o = los_on(&[&hn], "root --root-letters B --held @1");
    exit(&o, 0);
    has_line(
        &out(&o),
        "your hot wallet's seed is a child of B: sweep it first; it needs no other key",
    );
}

#[test]
fn fj3_out_privacy_forms() {
    let uk = uk();
    let o = los_on(&[&uk], "card --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "This is privacy only: whoever holds a card copy sees the templates and every seat's xpub, so every address and balance; no key that spends is exposed. Optionally make a successor with new rounds for seats @0, @1 and @2: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`",
    );
    let n = n();
    let o = los_on(&[&n], "card mk1@2 journal --held @0");
    exit(&o, 0);
    let privacy = "This is privacy only: whoever holds a card copy, an mk1 plate of seat @2 and the journal sees the templates, seat @2's xpub, and with a card every address and balance of the shapes that use it and your kits and funds as you wrote them; no key that spends is exposed. Optionally make a successor with new rounds for seats @2: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`";
    in_order(
        &out(&o),
        &[
            privacy.to_owned(),
            "If you are certain no one has a card copy: nothing moves; write it in the journal".to_owned(),
            "If you are certain no one has an mk1 plate of seat @2: nothing moves; write it in the journal".to_owned(),
            "If you are certain no one has the journal: nothing moves; write it in the journal".to_owned(),
        ],
    );
}

#[test]
fn fj3_out_at45_two_cards() {
    let n = n();
    let s1 = s_(&n);
    let (is, inn) = (ids(&s1), ids(&n));
    // The fixture's measured ids: S's shape 1 is N's shape 1 (carried
    // over), S's shape 0 is not N's (seat @2 is H).
    assert_eq!(is[1], inn[1], "S's shape 1 has N's shape 1's id");
    assert_ne!(is[0], inn[0], "S's shape 0 differs from N's");
    let o = los_on(&[&s1, &n], "ms1@0 --held @1");
    exit(&o, 0);
    let list = format!("{}, {} and {}", is[0], is[1], inn[0]);
    has_line(
        &out(&o),
        &format!("COMPROMISED SEAT @0 (letter B) {DATE}: take no address from shapes {list}"),
    );
    has_line(
        &out(&o),
        &format!(
            "Treat as stolen (recommended): take no address from shapes {list}, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats @0"
        ),
    );
    // HN1 with HN: shape 0's id is on both cards, once.
    let hn = hn();
    let hn1 = hn1(&hn);
    let (i1, i0) = (ids(&hn1), ids(&hn));
    assert_eq!(i1[0], i0[0], "HN1's shape 0 has HN's shape 0's id");
    let o = los_on(&[&hn1, &hn], "signer@0 --held @1");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "COMPROMISED SEAT @0 (letter B) {DATE}: take no address from shapes {}, {} and {}",
            i1[0], i1[1], i0[1]
        ),
    );
    // The hot seat: the shapes on each card that use that card's hot seat.
    let (_, x1, _) = hot_letters();
    has_line(
        &out(&o),
        &format!(
            "COMPROMISED SEAT @2 (letter {x1}) {DATE}: take no address from shapes {} and {}",
            i1[1], i0[1]
        ),
    );
}

#[test]
fn fj3_out_at46_clauses() {
    let n = n();
    let id = ids(&n);
    let head = "treated as stolen (or: not treated as stolen, because REASON)";
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "journal: DATE: the ms1 plate of F reported missing or taken; {head}; seats @2 compromised; shapes {} stopped",
            id[0]
        ),
    );
    let s1 = s_(&n);
    let o = los_on(&[&n, &s1], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "journal: DATE: the ms1 plate of F reported missing or taken; {head}; shapes {} stopped",
            id[0]
        ),
    );
    // AT41's empty-<list> form, on the same run (review r1 I-3).
    has_line(
        &out(&o),
        &format!(
            "Treat as stolen (recommended): take no address from shapes {} and sweep in the order above; no seat of the live chain uses the ms1 plate of F, so no successor is needed",
            id[0]
        ),
    );
    let o = los_on(&[&n], "card --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("journal: DATE: a card copy reported missing or taken; {head}"),
    );
}

#[test]
fn fj3_out_at42_root_rerun() {
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    let line = o_line(&o, "If you are certain no one has the root plate: ");
    let spans = v_spans(&line);
    assert_eq!(spans, ["--destroyed root"], "AT42's one command part");
    let add = shell_words(&spans[0]);
    // Appended, as printed: the both-forms refusal (fails closed).
    let mut v = los_args(&[&rn], "root --root-letters B,D --held @0");
    v.extend(add.iter().cloned());
    v_refused(
        &los(&v),
        2,
        "`root` is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed",
    );
    // In place of `root`: the run goes on, and no plain-item line prints.
    let mut v = los_args(&[&rn], "--root-letters B,D --held @0");
    v.extend(add);
    let o = los(&v);
    exit(&o, 0);
    o_none(
        &o,
        &[
            "EMERGENCY",
            "Not an emergency",
            "Treat as stolen",
            "If you are certain",
            "COMPROMISED SEAT",
        ],
    );
}

#[test]
fn fj3_out_at42_item_kinds() {
    let n = n();
    let o = los_on(&[&n], "@1 journal mk1@1 --held @0");
    exit(&o, 0);
    in_order(
        &out(&o),
        &[
            "If you are certain no one has seed C: engrave a new ms1 plate of C from a signer that shows its words, or make a successor when convenient".to_owned(),
            "If you are certain no one has the journal: nothing moves; write it in the journal".to_owned(),
            "If you are certain no one has an mk1 plate of seat @1: nothing moves; write it in the journal".to_owned(),
        ],
    );
    o_none(&o, &["This is privacy only"]);
    let hs = hs();
    let o = los_on(&[&hs], "ms1@E signer@E --held @0");
    exit(&o, 0);
    in_order(
        &out(&o),
        &[
            "If you are certain no one has the ms1 plate of E: engrave a new ms1 plate of E from a signer that shows its words, or make a successor when convenient".to_owned(),
            format!("If you are certain no one has the signer holding E: {}", o_signer_form('E')),
        ],
    );
    // (run what you print) the signer form's procedure page.
    let line = o_line(&o, "If you are certain no one has the signer holding E: ");
    let spans = v_spans(&line);
    assert_eq!(spans, ["mr procedure restoring-from-the-root-plate"]);
    let cmd = shell_words(&spans[0]);
    assert_eq!(cmd[0], "mr");
    let page = mr(&cmd[1..]);
    exit(&page, 0);
    assert!(!out(&page).is_empty(), "the page prints");
}

#[test]
fn fj3_out_o_order() {
    let hn = hn();
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    o_order(
        &o,
        &[
            "EMERGENCY.",
            "Whoever holds the signer holding B can also spend",
            "your hot wallet's seed",
            "sweep order:",
            "Treat as stolen",
            "If you are certain",
            "COMPROMISED SEAT @0",
            "COMPROMISED SEAT @2",
            "journal: DATE: the signer holding B reported missing or taken",
            O_AT49,
            "Was anything else stored with",
        ],
    );
    assert_eq!(
        out_lines(&o).last().map(String::as_str),
        Some(format!("Was anything else stored with the signer holding B? {O_AT51_TAIL}").as_str()),
        "AT51 last:\n{}",
        out(&o)
    );
}

#[test]
fn fj3_out_plain_and_destroyed_words() {
    let n = n();
    // `--destroyed` items alone: no plain-item line; AT51 names them.
    let o = los_on(&[&n], "--destroyed ms1@0 --held @0");
    exit(&o, 0);
    o_none(
        &o,
        &[
            "EMERGENCY",
            "Not an emergency",
            "Treat as stolen",
            "This is privacy only",
            "If you are certain",
            "COMPROMISED SEAT",
            "Everything stored",
            "sweep order:",
        ],
    );
    lacks(&out(&o), "reported missing or taken");
    assert_eq!(
        out_lines(&o).last().map(String::as_str),
        Some(format!("Was anything else stored with the ms1 plate of B? {O_AT51_TAIL}").as_str()),
    );
    // Both kinds: the plain lines read the plain items alone; AT51 reads
    // the plain items, then the `--destroyed` ones.
    let o = los_on(&[&n], "ms1@2 --destroyed ms1@0 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone.",
    );
    let id = ids(&n);
    has_line(
        &out(&o),
        &format!(
            "journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @2 compromised; shapes {} stopped",
            id[0]
        ),
    );
    assert_eq!(
        out_lines(&o).last().map(String::as_str),
        Some(format!("Was anything else stored with the ms1 plate of F and the ms1 plate of B? {O_AT51_TAIL}").as_str()),
    );
    // A gone seat (B: its ms1 plate and a signer destroyed, B not held) is
    // not a compromised seat: AT41's and AT46's <list> hold @2 alone.
    let o = los_on(
        &[&n],
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "Treat as stolen (recommended): take no address from shapes {}, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats @2",
            id[0]
        ),
    );
    has_line(
        &out(&o),
        &format!(
            "journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @2 compromised; shapes {} stopped",
            id[0]
        ),
    );
}
````

#### Edit E400: `design/TRACE_mr_v0_1.md` (replace)

````text
| §5f | L22880 | "On each card given, that seed **fills** every card seat with the same letter" | S positional with `--card <N's strings>`, `ms1@0 --held @1`: `T` holds @0 on both cards; stdout names "shape 0 of card <dS>", "shape 1 of card <dS>", "shape 0 of card <dN>" and "shape 1 of card <dN>" in the sweep order; S with `--card N`, `ms1@2 --held @0` (seed H): only S's shape 0 is compromised (N's @2 is F) | A | FJ3 | fj3_compute_same_seed_across_cards | |
````

````text
| §5f | L22880 | "On each card given, that seed **fills** every card seat with the same letter" | S positional with `--card <N's strings>`, `ms1@0 --held @1`: `T` holds @0 on both cards; the sweep order line is "sweep order: shape 1 of card <dS>, shape 1 of card <dN>, shape 0 of card <dS> and shape 0 of card <dN>" (B alone spends each card's shape 1 now and neither shape 0, so the shapes 1 come first, each tie by the card's order); S with `--card N`, `ms1@2 --held @0` (seed H): only S's shape 0 is compromised (N's @2 is F) | A | FJ3 | fj3_compute_same_seed_across_cards | |
````
