<!-- The lead's step-1 edits (letter D): the skeleton every section built on. -->
#### Edit D1: `crates/mr-codec/src/paths.rs` (insert-before)

Q1's one mapping helper (§3.1 D1): `CardSeatMap`.

````rust
/// Keys as text, `@0, @2` (`no key` for none).
````

````rust
/// A shape's mapping from its own `@j` to card seats, and back (J3 plan
/// must-decide `mr-fold-j3-r4-renumbered-shape-mapping`, review r4 I-1;
/// spec §3 *Shapes*: "shape k ≥ 1 carries a mapping from its local `@j`
/// to card seats"). Every reader that compares a shape's
/// [`crate::eval::Evaluator::member_key_sets`] or `member_paths` with card
/// seats maps through this one helper, by one rule: compare in card seats,
/// call the shape's evaluator in its local seats, print card seats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardSeatMap {
    /// The card seat of each local `@j`, by j.
    seats: Vec<u8>,
}

impl CardSeatMap {
    /// The map whose local `@j` is card seat `seats[j]` (a shape's
    /// [`crate::card::CardShape::seats`]).
    pub fn new(seats: Vec<u8>) -> CardSeatMap {
        CardSeatMap { seats }
    }

    /// Whether every local `@j` is card seat j.
    pub fn is_identity(&self) -> bool {
        self.seats
            .iter()
            .enumerate()
            .all(|(j, &i)| usize::from(i) == j)
    }

    /// The card seat of local `@j` (a `j` past the map is kept, as
    /// [`crate::card::in_card_seats`] keeps it).
    pub fn to_card(&self, j: u8) -> u8 {
        self.seats.get(usize::from(j)).copied().unwrap_or(j)
    }

    /// The local `@j` of card seat `i`, `None` when the shape does not use
    /// that seat.
    pub fn to_local(&self, i: u8) -> Option<u8> {
        self.seats
            .iter()
            .position(|&x| x == i)
            .and_then(|j| u8::try_from(j).ok())
    }

    /// Each local seat of `s` as its card seat.
    pub fn set_to_card(&self, s: &BTreeSet<u8>) -> BTreeSet<u8> {
        s.iter().map(|&j| self.to_card(j)).collect()
    }

    /// Each card seat of `s` that the shape uses, as its local seat (a card
    /// seat the shape does not use is left out).
    pub fn set_to_local(&self, s: &BTreeSet<u8>) -> BTreeSet<u8> {
        s.iter().filter_map(|&i| self.to_local(i)).collect()
    }

    /// `p` with its keys in card seats (its leaves and locks are node ids,
    /// unchanged).
    pub fn path_to_card(&self, p: &Path) -> Path {
        Path {
            keys: self.set_to_card(&p.keys),
            ..p.clone()
        }
    }

    /// `q` in card seats; [`Quorum::Sets`] sorted again by size, then by
    /// card seats.
    pub fn quorum_to_card(&self, q: &Quorum) -> Quorum {
        match q {
            Quorum::Sets(v) => {
                let mut w: Vec<BTreeSet<u8>> = v.iter().map(|s| self.set_to_card(s)).collect();
                w.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
                Quorum::Sets(w)
            }
            Quorum::Groups { mand, groups } => Quorum::Groups {
                mand: self.set_to_card(mand),
                groups: groups
                    .iter()
                    .map(|(k, g)| (*k, self.set_to_card(g)))
                    .collect(),
            },
            Quorum::Over => Quorum::Over,
        }
    }

    /// [`crate::eval::Evaluator::member_key_sets`]' output in card seats,
    /// each path in its order.
    pub fn key_sets_to_card(&self, v: &[(Path, Quorum)]) -> Vec<(Path, Quorum)> {
        v.iter()
            .map(|(p, q)| (self.path_to_card(p), self.quorum_to_card(q)))
            .collect()
    }
}

````

#### Edit D2: `crates/mr-codec/src/card.rs` (insert-after)

````rust
    pub fn in_card_seats(&self, text: &str) -> String {
        in_card_seats(text, &self.seats())
    }
````

````rust

    /// The shape's [`crate::paths::CardSeatMap`] (its [`CardShape::seats`]):
    /// the one mapping every reader of its key sets uses (J3 plan
    /// must-decide `mr-fold-j3-r4-renumbered-shape-mapping`).
    pub fn card_seat_map(&self) -> crate::paths::CardSeatMap {
        crate::paths::CardSeatMap::new(self.seats())
    }
````

#### Edit D3: `crates/mr-codec/src/lib.rs` (insert-after)

````rust
pub mod layout;
````

````rust
pub mod lost;
pub mod lost_text;
````

#### Edit D4: `crates/mr-codec/src/lost.rs` (append)

````rust
//! Fold J slice J3: what `mr lost-or-stolen` reads and computes (spec §5f
//! *ITEMs*, *What it computes*). The input types and [`Item::parse`] are
//! the J3 plan's lead skeleton (step 1, edit D4); [`Analysis`] and
//! [`analyse`] are step L's.

use std::collections::BTreeSet;

use crate::card::Card;
use crate::chain::Chain;
use crate::eval::Tip;

/// A seat ITEM's target: card seat `@<i>` of the positional card, or a
/// letter `@<L>` (0 = A … 15 = P). After the verb's step 7 a letter names
/// only the positional card's hot entry's parent, when that parent fills
/// no seat (spec §5f *ITEMs*, the letter forms).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SeatRef {
    /// `@<i>`: card seat i.
    Seat(u8),
    /// `@<L>`: letter L (0 = A … 15 = P).
    Letter(u8),
}

impl SeatRef {
    /// `@<i>`, or `@<L>` with the letter a capital.
    pub fn text(&self) -> String {
        match self {
            SeatRef::Seat(i) => format!("@{i}"),
            SeatRef::Letter(l) => format!("@{}", (b'A' + l) as char),
        }
    }
}

/// One ITEM (spec §5f *ITEMs*, its table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    /// `@<i>` or `@<L>`: some carrier of that seed.
    Seed(SeatRef),
    /// `ms1@<i>` or `ms1@<L>`: its ms1 plate.
    Ms1(SeatRef),
    /// `signer@<i>` or `signer@<L>`: a signer holding it.
    Signer(SeatRef),
    /// `hot`: the hot device, any device or backup synced with it, or the
    /// hot child's own ms1 plate.
    Hot,
    /// `root`: the root plate.
    Root,
    /// `mk1@<i>`: an mk1 plate of seat i.
    Mk1(u8),
    /// `card`: a card copy.
    Card,
    /// `journal`: the journal.
    Journal,
}

/// `<i>` as the verb reads it (J3 plan decision D7): one to three ASCII
/// digits, no leading zero but "0" itself, at most 255.
fn seat_number(s: &str) -> Option<u8> {
    if s.is_empty() || s.len() > 3 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if s.len() > 1 && s.starts_with('0') {
        return None;
    }
    s.parse::<u8>().ok()
}

/// `<i>` or `<L>` after an `@`: a seat number, or one letter A … P in
/// either case.
fn seat_ref(s: &str) -> Option<SeatRef> {
    if let Some(i) = seat_number(s) {
        return Some(SeatRef::Seat(i));
    }
    let mut cs = s.chars();
    match (cs.next(), cs.next()) {
        (Some(c), None) if ('A'..='P').contains(&c.to_ascii_uppercase()) => {
            Some(SeatRef::Letter(c.to_ascii_uppercase() as u8 - b'A'))
        }
        _ => None,
    }
}

impl Item {
    /// Reads one ITEM (spec §5f *ITEMs*): the words `root`, `hot`, `card`
    /// and `journal` and the prefixes `ms1@`, `signer@` and `mk1@` in lower
    /// case, `<i>` a card seat number in decimal (plan decision D7), `<L>`
    /// one letter A … P in either case; `mk1@` takes `<i>` only. `None`:
    /// not an item.
    pub fn parse(s: &str) -> Option<Item> {
        match s {
            "root" => return Some(Item::Root),
            "hot" => return Some(Item::Hot),
            "card" => return Some(Item::Card),
            "journal" => return Some(Item::Journal),
            _ => {}
        }
        if let Some(rest) = s.strip_prefix("ms1@") {
            return seat_ref(rest).map(Item::Ms1);
        }
        if let Some(rest) = s.strip_prefix("signer@") {
            return seat_ref(rest).map(Item::Signer);
        }
        if let Some(rest) = s.strip_prefix("mk1@") {
            return seat_number(rest).map(Item::Mk1);
        }
        if let Some(rest) = s.strip_prefix('@') {
            return seat_ref(rest).map(Item::Seed);
        }
        None
    }

    /// The item as `mr` prints it in a refusal or warning: "root", "hot",
    /// "card", "journal", "@2", "ms1@2", "signer@B", "mk1@1" (a letter a
    /// capital).
    pub fn text(&self) -> String {
        match self {
            Item::Seed(r) => r.text(),
            Item::Ms1(r) => format!("ms1{}", r.text()),
            Item::Signer(r) => format!("signer{}", r.text()),
            Item::Hot => "hot".to_owned(),
            Item::Root => "root".to_owned(),
            Item::Mk1(i) => format!("mk1@{i}"),
            Item::Card => "card".to_owned(),
            Item::Journal => "journal".to_owned(),
        }
    }

    /// Whether it is a privacy item (`mk1@<i>`, `card`, `journal`): it
    /// names no seat and compromises nothing.
    pub fn is_privacy(&self) -> bool {
        matches!(self, Item::Mk1(_) | Item::Card | Item::Journal)
    }

    /// The seat or letter a seat ITEM (`@`, `ms1@`, `signer@`) names.
    pub fn seat_ref(&self) -> Option<SeatRef> {
        match self {
            Item::Seed(r) | Item::Ms1(r) | Item::Signer(r) => Some(*r),
            _ => None,
        }
    }
}

/// `--held` (spec §5f *`--held`*): `none`, or seats of the positional card
/// (the hot seat `@<h>` may be among them), each once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// `--held none`.
    None,
    /// `--held @<i>,@<j>…`, merged over every value and flag.
    Seats(BTreeSet<u8>),
}

/// What `mr lost-or-stolen` computes from, once its steps 1 to 7 pass.
#[derive(Debug, Clone, Copy)]
pub struct Input<'a> {
    /// Every card given: the positional card first, then each `--card`, in
    /// the order given.
    pub cards: &'a [Card],
    /// Their chain (read at step 6; the not-linked refusal has refused).
    pub chain: &'a Chain,
    /// The plain items, in the order given, each once.
    pub plain: &'a [Item],
    /// The `--destroyed` items, in the order given, each once.
    pub destroyed: &'a [Item],
    /// `--held`.
    pub held: &'a Held,
    /// `--root-letters` (letters 1 … 15), `None` when not given.
    pub root_letters: Option<&'a BTreeSet<u8>>,
    /// The tip (`--height`, `--time`).
    pub tip: Tip,
}

/// What the verb computes (spec §5f *What it computes*): step L's.
#[derive(Debug, Clone, Default)]
pub struct Analysis {}

/// Computes [`Analysis`] from `input` (step L).
pub fn analyse(input: &Input<'_>) -> Analysis {
    let _ = input;
    Analysis::default()
}
````

#### Edit D5: `crates/mr-codec/src/lost_text.rs` (append)

````rust
//! Fold J slice J3: every text `mr lost-or-stolen` prints (spec §5f), as
//! pure functions and constants, each citing its spec paragraph; no "mr: "
//! and no "warning: " in front. Each GREEN step of the J3 plan appends its
//! own section (a `// ---- step X: … ----` comment).
````

#### Edit D6: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust
//! Fold J slice J3's CLI fixtures: TRACE section "Fold J, slice J3",
//! **Fixtures** (plan `design/PLAN_build_fold-j3.md`, step 1, edit D2).
//! Every card is made by `mr create` exactly as TRACE writes its command;
//! J1's fixtures (N, A, AX, S, S′, X, N1P, S1P, HN, HN1, HS, U, AH, LX and
//! their notations) are `fj1_common`'s, J2's (RN, N0, the roots)
//! `fj2_common`'s. `mr lost-or-stolen` runs go through [`los`] (the
//! network and the tip appended) or [`los_raw`] (exactly as given).

#![allow(dead_code)]

pub use crate::fj1_common::Made;
use crate::fj1_common::{all, create, err, key, mr, out, roles, s, shapes};
use crate::root_fixtures::tip_args;
use mr_codec::seeds::Seed;
use std::process::Output;

/// TRACE's H, the tip's height (`root_fixtures::tip_args("testnet")`).
pub const H: i64 = 1_000_000;

/// TRACE's T, the tip's time.
pub const T: i64 = 1_900_000_000;

/// TRACE's `<date>`: the UTC date of T, as YYYY-MM-DD.
pub const DATE: &str = "2030-03-17";

/// `mr lost-or-stolen` with `args`, then `--network testnet` and the tip
/// (TRACE: "every `mr lost-or-stolen` run below passes `--network testnet
/// --height H --time T`"); the output, unchecked.
pub fn los(args: &[String]) -> Output {
    let mut a = vec!["lost-or-stolen".to_owned()];
    a.extend(args.iter().cloned());
    a.extend(s(&["--network", "testnet"]));
    a.extend(tip_args("testnet"));
    mr(&a)
}

/// `mr lost-or-stolen` with exactly `args` (a row that leaves out or
/// changes the network or the tip); the output, unchecked.
pub fn los_raw(args: &[String]) -> Output {
    let mut a = vec!["lost-or-stolen".to_owned()];
    a.extend(args.iter().cloned());
    mr(&a)
}

/// The arguments of a run over `cards`: the first card's strings bare (the
/// positional card), then `items` (each one argument, split on spaces),
/// then `--card <value>` for each other card, in order.
pub fn los_args(cards: &[&Made], items: &str) -> Vec<String> {
    let mut a = cards[0].strings.clone();
    a.extend(items.split_whitespace().map(str::to_owned));
    for c in &cards[1..] {
        a.push("--card".to_owned());
        a.push(c.value());
    }
    a
}

/// [`los`] over [`los_args`]`(cards, items)`.
pub fn los_on(cards: &[&Made], items: &str) -> Output {
    los(&los_args(cards, items))
}

/// Stdout's lines.
pub fn out_lines(o: &Output) -> Vec<String> {
    out(o).lines().map(str::to_owned).collect()
}

/// Stderr's lines.
pub fn err_lines(o: &Output) -> Vec<String> {
    err(o).lines().map(str::to_owned).collect()
}

/// The UTC date of a unix time, as YYYY-MM-DD (civil-from-days).
pub fn utc_date(t: i64) -> String {
    let z = t.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// The display ids `mr decode <m> --network testnet` prints, in shape
/// order (TRACE's `<idN0>`, `<idN1>`, …): each line `shape <k> (id <id>)`.
pub fn ids(m: &Made) -> Vec<String> {
    let mut a = vec!["decode".to_owned()];
    a.extend(m.strings.iter().cloned());
    a.extend(s(&["--network", "testnet"]));
    let o = mr(&a);
    assert_eq!(o.status.code(), Some(0), "decode:\n{}", all(&o));
    let mut v = Vec::new();
    for l in out(&o).lines() {
        let l = l.trim_start();
        if let Some(rest) = l.strip_prefix("shape ") {
            if let Some(at) = rest.find("(id ") {
                let id = &rest[at + 4..at + 12];
                if !v.contains(&id.to_owned()) {
                    v.push(id.to_owned());
                }
            }
        }
    }
    assert!(!v.is_empty(), "no display id in decode's output");
    v
}

/// Seed A's seat-`i` seed. TRACE: "seed A is `root_fixtures::own_seed('A',
/// i, "")` for its seat i", and "a collision fails the fixture: the build
/// then changes `own_seed`'s label for that seed, never a row". Measured
/// for the J3 plan: child 24/0 of `own_seed('A', 0, "")` has letter E, a
/// collision (HS's hot parent), so seed A is built as `own_seed` builds a
/// seed (sha256 of its label, the first four bits the letter's) from the
/// label "root_fixtures own seed A @<i> (fold J slice J3, 0)": child 24/0
/// of seat 0's then has letter M (plan §3.1, decision D6).
pub fn seed_a(i: usize) -> Seed {
    use bitcoin::hashes::{Hash, sha256};
    let mut e = sha256::Hash::hash(
        format!("root_fixtures own seed A @{i} (fold J slice J3, 0)").as_bytes(),
    )
    .to_byte_array();
    e[0] &= 0x0f;
    Seed::from_entropy(mr_codec::seeds::SeedLanguage::English, &e, "").expect("seed A")
}

/// Seed A's seat-`i` words (TRACE `<seed A's words>`; the H-N row's seed
/// A, which fills no seat, is seat 0's: plan decision D6).
pub fn awords(i: usize) -> String {
    seed_a(i).words_text().to_string()
}

/// TRACE `A1` for seat `i`: seed A's first word.
pub fn aword1(i: usize) -> String {
    seed_a(i).word1().to_owned()
}

/// TRACE `A<i>r<r>`: seed A's record at seat `i`'s path at round `r`.
pub fn arec(i: u8, r: u32) -> String {
    crate::fj1_common::record_at(&seed_a(usize::from(i)), i, r)
}

/// `@<i>=A<i>r<r>`, as a `--keys` value.
pub fn akey(i: u8, r: u32) -> String {
    format!("@{i}={}", arec(i, r))
}

/// TRACE's `<XA>`: the letter of child 24/0 of seed A (seat 0's, decision
/// D6), with the fixture's assertions: X0, Y0 and `<XA>` are not A, and
/// `<XA>` is none of B, D, E, X0 and Y0.
pub fn xa() -> char {
    let (x0, _x1, y0) = crate::fj1_common::hot_children();
    let xa = crate::fj1_common::child(&seed_a(0), 0);
    let l = |x: &Seed| (b'A' + x.letter()) as char;
    assert_ne!(l(&x0), 'A', "X0 is A");
    assert_ne!(l(&y0), 'A', "Y0 is A");
    assert_ne!(l(&xa), 'A', "<XA> is A");
    for o in ['B', 'D', 'E', l(&x0), l(&y0)] {
        assert_ne!(l(&xa), o, "<XA> collides with {o}");
    }
    l(&xa)
}

/// The letter of a seed, as a capital.
pub fn letter_of(x: &Seed) -> char {
    (b'A' + x.letter()) as char
}

/// TRACE's X0, X1 and Y0 (the hot children's letters).
pub fn hot_letters() -> (char, char, char) {
    let (x0, x1, y0) = crate::fj1_common::hot_children();
    (letter_of(&x0), letter_of(&x1), letter_of(&y0))
}

/// The roles RV, NS and OM share (N's).
pub const N3_ROLES: [&str; 3] = ["alice=creator:B", "bob=heir:C", "carol=cosigner:F"];

/// The roles NA and OD share.
pub const N2_ROLES: [&str; 2] = ["alice=creator:B", "bob=heir:C"];

/// A three-seat fixture over `blocks` (`--seat-map B,C,F`, records B0r0,
/// C1r0, F2r0, N's roles, `--hot-cold-seed`).
fn three_seats(blocks: &[&str]) -> Vec<String> {
    let mut a = s(&["--shapes", &shapes(blocks), "--seat-map", "B,C,F", "--keys"]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N3_ROLES));
    a.push("--hot-cold-seed".to_owned());
    a
}

/// A two-seat fixture over `blocks` (`--seat-map B,C`, records B0r0, C1r0,
/// roles alice creator B and bob heir C).
fn two_seats(blocks: &[&str]) -> Vec<String> {
    let mut a = s(&["--shapes", &shapes(blocks), "--seat-map", "B,C", "--keys"]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N2_ROLES));
    a
}

/// RV's two blocks (review r4 I-1).
pub const RV_BLOCKS: [&str; 2] = [
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))\nslots none\ndelta-blocks 52560",
    "template wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))\nslots none\ndelta-blocks 52560",
];

/// RV's command's arguments.
pub fn rv_args() -> Vec<String> {
    three_seats(&RV_BLOCKS)
}

/// Fixture RV (review r4 I-1; J3 plan must-decide
/// `mr-fold-j3-r4-renumbered-shape-mapping`): shape 1 stores the card's
/// `multi(2,@0,@2) … pkh(@1)` as `multi(2,@0,@1) … pkh(@2)`. Asserts that
/// `mr member <RV> --shape 1` prints "member @1 = card @2" and "member @2 =
/// card @1".
pub fn rv() -> Made {
    let m = create(&rv_args());
    let mut a = vec!["member".to_owned()];
    a.extend(m.strings.iter().cloned());
    a.extend(s(&[
        "--network",
        "testnet",
        "--shape",
        "1",
        "--epoch",
        "0",
        "--slot",
        "0",
        "--for-spend",
        "--seeds",
    ]));
    a.push(crate::fj1_common::words('B', 0));
    a.push("--keys".to_owned());
    a.push(m.plate(1));
    a.push(m.plate(2));
    a.extend(tip_args("testnet"));
    let o = mr(&a);
    assert_eq!(o.status.code(), Some(0), "RV's member run:\n{}", all(&o));
    let t = all(&o);
    for l in ["member @1 = card @2", "member @2 = card @1"] {
        assert!(
            t.lines().any(|x| x.trim() == l),
            "RV: no line {l:?} in:\n{t}"
        );
    }
    m
}

/// NA's two blocks (J3-OPEN Q3's sweep-order rows): member (0, 0)'s lock is
/// height H + 1000.
pub const NA_BLOCKS: [&str; 2] = [
    "template wsh(or_d(pk(@0),and_v(v:pk(@1),after(1001000))))\nslots none\ndelta-blocks 52560",
    "template wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))\nslots none",
];

/// Fixture NA.
pub fn na() -> Made {
    create(&two_seats(&NA_BLOCKS))
}

/// NS's two blocks: N's two blocks in the other order.
pub const NS_BLOCKS: [&str; 2] = [
    "wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))",
    "wsh(multi(2,@0,@1,@2))",
];

/// Fixture NS.
pub fn ns() -> Made {
    create(&three_seats(&NS_BLOCKS))
}

/// OD's one block (review r1 I-5; J3-OPEN-R1 Q4, option A).
pub const OD_BLOCK: &str =
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))\nslots none\ndelta-blocks 52560";

/// The `create` line OD and OM print for the C path's opening.
pub const OD_C_LINE: &str = "slot 0: the @1 path opens at height 1,051,560 (≈ 2031-02-02)";

/// Fixture OD: e_0 = 1. Asserts that `create` prints [`OD_C_LINE`].
pub fn od() -> Made {
    let m = create(&two_seats(&[OD_BLOCK]));
    assert!(
        m.lines().iter().any(|l| l.trim() == OD_C_LINE),
        "OD: no line {OD_C_LINE:?} in:\n{}",
        m.stdout
    );
    m
}

/// OM's shape 1 block (J3-OPEN-R3 Q1, option B).
pub const OM_BLOCK_1: &str = "template wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))\nslots none\ndelta-blocks 52560";

/// The `create` line OM prints for shape 1's F path.
pub const OM_F_LINE: &str = "slot 0: the @2 path opens at height 1,051,560 (≈ 2031-02-02)";

/// Fixture OM. Asserts that `create` prints [`OD_C_LINE`] after its line
/// starting "shape 0" and [`OM_F_LINE`] after its line starting "shape 1".
pub fn om() -> Made {
    let m = create(&three_seats(&[OD_BLOCK, OM_BLOCK_1]));
    let ls: Vec<String> = m.lines().iter().map(|l| l.trim().to_owned()).collect();
    let at = |p: &str| {
        ls.iter()
            .position(|l| l.starts_with(p))
            .unwrap_or_else(|| panic!("OM: no line starting {p:?} in:\n{}", m.stdout))
    };
    let s0 = at("shape 0");
    let s1 = at("shape 1");
    let c = ls
        .iter()
        .position(|l| l == OD_C_LINE)
        .expect("OM: the C path's line");
    let f = ls
        .iter()
        .position(|l| l == OM_F_LINE)
        .expect("OM: the F path's line");
    assert!(
        s0 < c && s1 < f && c < s1,
        "OM's opening lines out of place:\n{}",
        m.stdout
    );
    m
}

/// Fixture AY (J1's, `fj1_succ_overlap_with_new_seats_refused`):
/// `--addendum-to N --no-other-addenda` over `wsh(multi(2,@1,@3))`, @3 seed
/// K, roles as A with K for G.
pub fn ay(n: &Made) -> Made {
    let mut v = s(&[
        "--addendum-to",
        &n.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@1,@3))"]),
        "--word1",
        &format!("@3={}", crate::fj1_common::word1('K', 3)),
        "--keys",
    ]);
    v.extend([key('C', 1, 0), key('K', 3, 0)]);
    v.extend(roles(&[
        "alice=creator:B",
        "bob=heir:C",
        "carol=cosigner:F",
        "dan=cosigner:K",
    ]));
    create(&v)
}
````

#### Edit D7: `crates/mr-cli/tests/all.rs` (insert-after)

````rust
mod fj2_common;
````

````rust
mod fj3_common;
````

#### Edit D8: `crates/mr-cli/tests/all.rs` (insert-after)

````rust
#[path = "fj2_t21.rs"]
mod fj2_t21;
````

````rust
#[path = "fj3_at47.rs"]
mod fj3_at47;
#[path = "fj3_kits.rs"]
mod fj3_kits;
#[path = "fj3_los.rs"]
mod fj3_los;
#[path = "fj3_lost.rs"]
mod fj3_lost;
#[path = "fj3_member.rs"]
mod fj3_member;
#[path = "fj3_pages.rs"]
mod fj3_pages;
````

#### Edit D9: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust
//! Fold J slice J3 rows (TRACE section "Fold J, slice J3"; plan
//! `design/PLAN_build_fold-j3.md` §4.3).

#[allow(unused_imports)]
use crate::fj1_common::*;
#[allow(unused_imports)]
use crate::fj2_common::*;
#[allow(unused_imports)]
use crate::fj3_common::*;
````

#### Edit D10: `crates/mr-cli/tests/fj3_kits.rs` (append)

````rust
//! Fold J slice J3 rows (TRACE section "Fold J, slice J3"; plan
//! `design/PLAN_build_fold-j3.md` §4.3).

#[allow(unused_imports)]
use crate::fj1_common::*;
#[allow(unused_imports)]
use crate::fj2_common::*;
#[allow(unused_imports)]
use crate::fj3_common::*;
````

#### Edit D11: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust
//! Fold J slice J3 rows (TRACE section "Fold J, slice J3"; plan
//! `design/PLAN_build_fold-j3.md` §4.3).

#[allow(unused_imports)]
use crate::fj1_common::*;
#[allow(unused_imports)]
use crate::fj2_common::*;
#[allow(unused_imports)]
use crate::fj3_common::*;
````

#### Edit D12: `crates/mr-cli/tests/fj3_lost.rs` (append)

````rust
//! Fold J slice J3 rows (TRACE section "Fold J, slice J3"; plan
//! `design/PLAN_build_fold-j3.md` §4.3).

#[allow(unused_imports)]
use crate::fj1_common::*;
#[allow(unused_imports)]
use crate::fj2_common::*;
#[allow(unused_imports)]
use crate::fj3_common::*;
````

#### Edit D13: `crates/mr-cli/tests/fj3_member.rs` (append)

````rust
//! Fold J slice J3 rows (TRACE section "Fold J, slice J3"; plan
//! `design/PLAN_build_fold-j3.md` §4.3).

#[allow(unused_imports)]
use crate::fj1_common::*;
#[allow(unused_imports)]
use crate::fj2_common::*;
#[allow(unused_imports)]
use crate::fj3_common::*;
````

#### Edit D14: `crates/mr-cli/tests/fj3_pages.rs` (append)

````rust
//! Fold J slice J3 rows (TRACE section "Fold J, slice J3"; plan
//! `design/PLAN_build_fold-j3.md` §4.3).

#[allow(unused_imports)]
use crate::fj1_common::*;
#[allow(unused_imports)]
use crate::fj2_common::*;
#[allow(unused_imports)]
use crate::fj3_common::*;
````

