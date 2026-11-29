# Section L: RED edit blocks (plan step 1, letter R; range R200-R299)

Two blocks. R201 appends to `crates/mr-codec/src/lost.rs` the types of
step L's opening API and a stub `openings` that returns `None` (so the
codec rows `fj3_compute_openings_epoch0` (L) and
`fj3_compute_renumbered_shape`'s codec leg (H) compile at RED and fail
there: the stub finds no opening). Step L's GREEN (edit L2) replaces the
stub's body. R202 appends the row `fj3_compute_openings_epoch0` to
`crates/mr-cli/tests/fj3_lost.rs` (plan decision D8: the codec rows live
in mr-cli's tests). No helper is added to `fj3_common`; no existing test
is rewritten; no TRACE row-text fix (E block) is needed (*Machine
checks* in `L-green.md`: every value of TRACE's verdict, AT43, AT48,
AT50 and AT47 rows that step L computes was measured to agree).

#### Edit R201: `crates/mr-codec/src/lost.rs` (append)

````rust

// ---- step L: what `mr lost-or-stolen` computes (spec §5f *What it computes*) ----

use crate::paths::{Path, Quorum};

/// Which members a seat set's opening on a shape is read at (spec §5f
/// *Paths*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// Members (0, s), s each slot of the shape: the thief's keys `T_c`
    /// (the verdict, the sweep order), "the least over the members (0, s)".
    Zero,
    /// Members (e_s, s), s each slot of the shape, e_s each slot's lowest
    /// epoch whose absolute locks are all unreached at the tip, else its
    /// last valid epoch E_s: the surviving seats (AT43) and \<U\> (AT48).
    Es,
    /// One member (e, s) alone (the older-epoch line's "a valid member (e,
    /// s), e ≠ e_s, could change a line").
    Member {
        /// The epoch e.
        e: u64,
        /// The slot s.
        s: usize,
    },
}

/// An opening's absolute part (spec §5f *Paths*): its path's latest
/// absolute lock, unreached at the tip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abs {
    /// "at height \<h\>": the lock's height.
    Height(i64),
    /// "at time \<t\> (≈ \<date\>)": the lock's unix time.
    Time(i64),
}

/// An opening's relative part (spec §5f *Paths*): its path's longest
/// relative lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rel {
    /// "\<n\> blocks after each deposit": n.
    Blocks(i64),
    /// "\<d\> days after each deposit": its value field (units of 512 s)
    /// and d, `v · 512 s` rounded down to days.
    Time {
        /// The lock's value field v (units of 512 s).
        units: i64,
        /// d = ⌊v · 512 / 86,400⌋.
        days: i64,
    },
}

/// A path's opening (spec §5f *Paths*: "A path's **opening** is …").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// **now**: every absolute lock reached, no relative lock.
    Now,
    /// Every absolute lock reached and a relative lock: "\<n\> blocks after
    /// each deposit", which a verdict reads as **now to old deposits**
    /// (wait 0; J3-OPEN Q3, option D).
    Relative(Rel),
    /// **at height \<h\>** (or at time \<t\>): the latest absolute lock
    /// unreached, no relative lock.
    Absolute(Abs),
    /// **at height \<h\>, and \<n\> blocks after each deposit**: both, the
    /// absolute one unreached.
    Both(Abs, Rel),
}

/// A seat set's opening on a shape (spec §5f *Paths*): the path it signs
/// with the least wait, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    /// The path's opening.
    pub form: Form,
    /// Its wait, in blocks from the tip: its absolute part's (height − tip
    /// height, or (time − tip time) / 600 rounded up), 0 when every
    /// absolute lock is reached; a relative part adds nothing.
    pub wait: i64,
    /// The member's epoch e.
    pub epoch: u64,
    /// The member's slot s.
    pub slot: usize,
    /// The path's place in `member_key_sets(e, s)`, from 0.
    pub path_index: usize,
    /// The path, its keys in card seats (`CardSeatMap::path_to_card`).
    pub path: Path,
    /// What signs it, in card seats (`CardSeatMap::quorum_to_card`).
    pub quorum: Quorum,
    /// The smallest minimal signing set of the path within the seat set,
    /// card seats (ties: the lowest seat numbers, as `member_key_sets`
    /// orders its sets: by size, then by seats).
    pub signers: BTreeSet<u8>,
}

/// The opening on shape `k` of `card` of the card seats `seats`, read at
/// the members `at` (spec §5f *Paths*): the opening of the path the set
/// signs with the least wait (ties: a path with no relative lock first,
/// then the lower slot, then the path's order in `member_key_sets`);
/// `None` when it signs no path of the shape (or `k` is past the card's
/// shapes). Step L's.
pub fn openings(card: &Card, k: usize, seats: &BTreeSet<u8>, at: At, tip: Tip) -> Option<Opening> {
    let _ = (card, k, seats, at, tip);
    None
}
````

#### Edit R202: `crates/mr-cli/tests/fj3_lost.rs` (append)

````rust

/// TRACE `fj3_compute_openings_epoch0` (spec §5f *Paths*, "at **every
/// member (0, s), s each slot of the shape**"; plan decision D8: a codec
/// row, in mr-cli's tests because its fixture is a card `mr create`
/// makes): `lost::openings` of N's shape 1 for {@1} is the earliest
/// opening over `member_key_sets(0, s)` for every slot s of the shape (the
/// C path, `older(52560)`: now to old deposits), for {@0} it is now (the B
/// path), and for N's shape 0 and {@2} there is none (F alone signs no
/// path of `multi(2,@0,@1,@2)`).
#[test]
fn fj3_compute_openings_epoch0() {
    use mr_codec::lost::{At, Form, Rel, openings};
    use mr_codec::paths::Quorum;
    use std::collections::BTreeSet;
    let n = n();
    let card = n.card();
    let tip = mr_codec::eval::Tip { height: H, time: T };
    let set = |v: &[u8]| v.iter().copied().collect::<BTreeSet<u8>>();
    // N's shape 1 numbers its seats as the card does, so the oracle reads
    // `member_key_sets` as card seats.
    let shape = card.shape(1).expect("N's shape 1");
    assert_eq!(shape.seats(), vec![0, 1], "N's shape 1's mapping");
    let ev = shape.evaluator();
    // The oracle: each path of each member (0, s) that {@1} signs, with its
    // wait (its absolute locks' blocks from the tip) and whether it has a
    // relative lock; the earliest by (wait, relative, slot, path order).
    let mut found = Vec::new();
    for s in 0..ev.slot_count() {
        if !ev.member_valid(0, s) {
            continue;
        }
        for (i, (p, q)) in ev
            .member_key_sets(0, s)
            .expect("key sets")
            .into_iter()
            .enumerate()
        {
            let Quorum::Sets(sets) = &q else {
                panic!("N's shape 1: a quorum past the cap");
            };
            if !sets.iter().any(|x| x.is_subset(&set(&[1]))) {
                continue;
            }
            let wait = p
                .locks
                .iter()
                .filter(|l| l.kind.is_absolute())
                .map(|l| (l.value - H).max(0))
                .max()
                .unwrap_or(0);
            let relative = p.locks.iter().any(|l| !l.kind.is_absolute());
            found.push((wait, relative, s, i, p));
        }
    }
    found.sort_by_key(|(w, r, s, i, _)| (*w, *r, *s, *i));
    let (wait, _, slot, index, path) = found.into_iter().next().expect("a path {@1} signs");
    let o = openings(&card, 1, &set(&[1]), At::Zero, tip).expect("{@1}'s opening on shape 1");
    assert_eq!(o.form, Form::Relative(Rel::Blocks(52560)), "{o:?}");
    assert_eq!(
        (o.wait, o.epoch, o.slot, o.path_index),
        (wait, 0, slot, index),
        "{o:?}"
    );
    assert_eq!(o.path, path, "{o:?}");
    assert_eq!(o.signers, set(&[1]), "{o:?}");
    // {@0}: the B path, open now.
    let b = openings(&card, 1, &set(&[0]), At::Zero, tip).expect("{@0}'s opening on shape 1");
    assert_eq!((b.form, b.wait, b.epoch), (Form::Now, 0, 0), "{b:?}");
    assert_eq!(b.path.keys, set(&[0]), "{b:?}");
    assert_eq!(b.signers, set(&[0]), "{b:?}");
    // {@2} on shape 0: F alone signs no path.
    assert_eq!(openings(&card, 0, &set(&[2]), At::Zero, tip), None);
}
````
