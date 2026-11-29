# Section G: RED blocks (step 1)

Rows of section G, all in `crates/mr-cli/tests/fj3_los.rs` (row table:
author G), appended in two blocks: R501 the rows homed at G (TRACE's 15
and the 11 rows this section adds, each also in `G-planowned.md`), R502
the three rows homed at S (`fj3_destroyed_at43`,
`fj3_destroyed_root_signer_gone`, `fj3_addendum_alone_gone_seat`: AT47
follows their AT43 lines), written whole from TRACE. R500 appends the
section's helpers and fixture GT to `fj3_common` (`g_in_order`,
`g_count`, `g_no_line_starting`, `g_line`, `g_spans`, `g_words_of`,
`g_replace`, `G_GT_BLOCKS`, `g_gt`, `G_GW_BLOCKS`, `g_gw`), each with a
`///` line naming its rows. No E block: every TRACE row of this section measured as written
(*Machine checks* in `G-green.md`).

New rows (homed G; their TRACE text in `G-planowned.md`):
`fj3_destroyed_at43_time_forms`, `fj3_destroyed_gone_why_forms`,
`fj3_hot_gone_three_conditions`, `fj3_at50_forms_order`,
`fj3_destroyed_at44_at46_forms`, `fj3_at46_both_kinds_order`,
`fj3_destroyed_lines_order`, `fj3_destroyed_at43_several_cards`,
`fj3_destroyed_remedies_run`, `fj3_destroyed_at43_path_words`,
`fj3_destroyed_successor_line_empty`. The lead adds each to `rows.md` (file
`fj3_los.rs`, home G, author G).

Every expected text is a literal from its TRACE row (or, for a new row,
from `G-planowned.md`'s row), `<x>` filled from the fixtures (digests
and set ids from a `Made`, the hot child's letter from `hot_letters`);
no row calls `mr_codec::lost_text` or `mr_codec::lost`. A row that runs a
printed command takes it from the run's own output (`g_spans` of the
printed line, split by `shell_words`). At RED every row fails: `mr
lost-or-stolen` is clap's "unrecognized subcommand" (exit 2), and every
row asserts exit 0 before any text (`g_in_order`, `g_line`) or pins a
printed line (measured: *Machine checks* in `G-green.md`).

#### Edit R500: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section G's helpers (plan step 1, section G) --------------------------

/// Rows of section G (`fj3_destroyed_*`, `fj3_carriers_*`, `fj3_at50_*`,
/// `fj3_at46_*`, `fj3_hot_*`, `fj3_held_hot_seat_not_parent`,
/// `fj3_addendum_alone_gone_seat`): asserts `o` exited 0 and that stdout
/// has each line of `want`, exactly, in that order (each after the line
/// before it; other lines may come between).
pub fn g_in_order(o: &Output, want: &[&str]) {
    crate::fj1_common::exit(o, 0);
    let ls = out_lines(o);
    let mut at = 0usize;
    for w in want {
        match ls[at..].iter().position(|l| l == w) {
            Some(p) => at += p + 1,
            None => panic!("no line {w:?} after line {at} in:\n{}", ls.join("\n")),
        }
    }
}

/// Rows of section G: how many stdout lines of `o` are exactly `line`.
pub fn g_count(o: &Output, line: &str) -> usize {
    out_lines(o).iter().filter(|l| *l == line).count()
}

/// Rows of section G: asserts no stdout line of `o` starts with `prefix`.
pub fn g_no_line_starting(o: &Output, prefix: &str) {
    let ls = out_lines(o);
    assert!(
        !ls.iter().any(|l| l.starts_with(prefix)),
        "a line starts with {prefix:?} in:\n{}",
        ls.join("\n")
    );
}

/// Rows of section G (run what you print): asserts `o` exited 0 and
/// returns its one stdout line that starts with `prefix`.
pub fn g_line(o: &Output, prefix: &str) -> String {
    crate::fj1_common::exit(o, 0);
    let ls: Vec<String> = out_lines(o)
        .into_iter()
        .filter(|l| l.starts_with(prefix))
        .collect();
    assert_eq!(ls.len(), 1, "one line starting {prefix:?} in:\n{}", out(o));
    ls[0].clone()
}

/// Rows of section G (run what you print): the text of every backtick pair
/// of `line`, in order.
pub fn g_spans(line: &str) -> Vec<String> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Rows of section G (run what you print): the words of the backtick pair
/// of `line` at `index` among those whose text starts with `prefix`,
/// split by `fj1_common::shell_words`.
pub fn g_words_of(line: &str, prefix: &str, index: usize) -> Vec<String> {
    let v: Vec<String> = g_spans(line)
        .into_iter()
        .filter(|x| x.starts_with(prefix))
        .collect();
    assert!(
        index < v.len(),
        "no backtick pair {index} starting {prefix:?} in {line:?}"
    );
    crate::fj1_common::shell_words(&v[index])
}

/// Rows of section G (run what you print): `args` with the run of words
/// `old` (it occurs exactly once) replaced by `new`.
pub fn g_replace(args: &[String], old: &[String], new: &[String]) -> Vec<String> {
    let at: Vec<usize> = (0..=args.len().saturating_sub(old.len()))
        .filter(|&i| args[i..].starts_with(old))
        .collect();
    assert_eq!(at.len(), 1, "{old:?} once in {args:?}");
    let mut v = args[..at[0]].to_vec();
    v.extend(new.iter().cloned());
    v.extend(args[at[0] + old.len()..].iter().cloned());
    v
}

/// Fixture GT's three blocks (rows `fj3_destroyed_at43_time_forms`): the C
/// path frozen until a time (shape 0), after a relative time lock of 60,750
/// units, 360 days (shape 1), and frozen until a height, then a relative
/// lock in blocks (shape 2).
pub const G_GT_BLOCKS: [&str; 3] = [
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1950000000))))\nslots none\ndelta-seconds 31536000",
    "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(4255054))))",
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(1001000),older(52560)))))\nslots none\ndelta-blocks 52560",
];

/// Fixture GT (row `fj3_destroyed_at43_time_forms`): `mr create --network
/// testnet --shapes GT.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0 --role
/// alice=creator:B --role bob=heir:C --accept-set-end
/// --no-other-cards-on-these-paths` with the tip, `GT.shapes`
/// [`G_GT_BLOCKS`] (`--accept-set-end`: shape 0's time delta ends before
/// the tip plus the horizon). Asserts that `create` prints "slot 0: the @1
/// path opens at time 1,950,000,000 (≈ 2031-10-17)".
pub fn g_gt() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&G_GT_BLOCKS),
        "--seat-map",
        "B,C",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N2_ROLES));
    a.push("--accept-set-end".to_owned());
    let m = create(&a);
    let want = "slot 0: the @1 path opens at time 1,950,000,000 (≈ 2031-10-17)";
    assert!(
        m.lines().iter().any(|l| l.trim() == want),
        "GT: no line {want:?} in:\n{}",
        m.stdout
    );
    m
}
/// Fixture GW's four blocks (row `fj3_destroyed_at43_path_words`): an
/// `and` of two keys or F after a relative lock (shape 0), a `thresh` of
/// three keys (shape 1), a key and a `multi` (shape 2), and a `thresh` of
/// two keys and a relative lock (shape 3).
pub const G_GW_BLOCKS: [&str; 4] = [
    "wsh(or_i(and_v(v:pk(@0),pk(@1)),and_v(v:pkh(@2),older(52560))))",
    "wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2)))",
    "wsh(and_v(v:pk(@0),multi(1,@1,@2)))",
    "wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))",
];

/// Fixture GW (row `fj3_destroyed_at43_path_words`): `mr create --network
/// testnet --shapes GW.shapes --seat-map B,C,F --keys @0=B0r0 @1=C1r0
/// @2=F2r0 --role alice=creator:B --role bob=heir:C --role
/// carol=cosigner:F --no-other-cards-on-these-paths` with the tip,
/// `GW.shapes` [`G_GW_BLOCKS`].
pub fn g_gw() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&G_GW_BLOCKS),
        "--seat-map",
        "B,C,F",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N3_ROLES));
    create(&a)
}

/// Fixture HB (J3 plan review r1 OG I-1): the hot seat @0 below its parent
/// B's seat @2: `--seat-map hot,D,B --hot @0 --hot-child B:24
/// --first-hot-child B`, one shape
/// `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, HN's
/// roles. Row `fj3_at50_hot_seat_below_parent`.
pub fn g_hb() -> Made {
    let mut v = s(&[
        "--shapes",
        &crate::fj1_common::shapes(&[
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))",
        ]),
        "--seat-map",
        "hot,D,B",
        "--hot-child",
        "B:24",
        "--hot",
        "@0",
        "--first-hot-child",
        "B",
        "--seeds",
        &crate::fj1_common::words('B', 2),
        "--keys",
    ]);
    v.extend([
        crate::fj1_common::key('D', 1, 0),
        crate::fj1_common::key('B', 2, 0),
    ]);
    v.extend(crate::fj1_common::roles(&crate::fj1_common::HN_ROLES));
    create(&v)
}
````

#### Edit R501: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

// ---- section G's rows: the destroyed items, carriers and gone seats -------

/// TRACE's `no seat is left …` line (spec §5f item 5).
const G_NO_SEAT_GONE: &str =
    "no seat is left without a plate or signer: every shape spends as before";

#[test]
fn fj3_destroyed_never() {
    let n1p = n1p();
    let o = los_on(
        &[&n1p],
        "--destroyed ms1@0 --destroyed signer@0 --held none",
    );
    g_in_order(
        &o,
        &[
            "shape 0: never spendable again: its funds are lost",
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
        ],
    );
    g_no_line_starting(&o, "sweep shape ");
}

#[test]
fn fj3_destroyed_plate_only() {
    let n = n();
    let o = los_on(&[&n], "--destroyed ms1@0 --held @0");
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    has_line(
        &out(&o),
        "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now",
    );
    has_line(
        &out(&o),
        "journal: DATE: the ms1 plate of B destroyed; seats @0 left only on signers",
    );
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
    let o = los_on(&[&n], "--destroyed ms1@2 --held @0");
    g_in_order(
        &o,
        &["F now exists only on its holder's signer: tell them to engrave a plate now"],
    );
}

#[test]
fn fj3_destroyed_root() {
    let rn = rn();
    let o = los_on(&[&rn], "--destroyed root --root-letters B,D --held @0");
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    lacks(&out(&o), "counted as gone");
    has_line(
        &out(&o),
        "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now",
    );
    has_line(
        &out(&o),
        "D now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists D does): tell them to engrave a plate now if not",
    );
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
    // A named `ms1@` is a plate of a root-made seed (Q4 D; J3 plan review r1
    // L I-2, row 6): RN, `ms1@0` plain with B's root and signer destroyed:
    // B keeps its own ms1 plate, so no seat is gone.
    let o = los_on(
        &[&rn],
        "ms1@0 --destroyed root --destroyed signer@0 --root-letters B,D --held @1",
    );
    exit(&o, 0);
    has_line(
        &out(&o),
        "no seat is left without a plate or signer: every shape spends as before",
    );
    lacks(&out(&o), "counted as gone");
}

#[test]
fn fj3_destroyed_signer_only() {
    let n = n();
    let o = los_on(&[&n], "--destroyed signer@1 --held @0");
    g_in_order(
        &o,
        &["C's signer is gone: restore a new signer from C's ms1 plate"],
    );
    let rn = rn();
    let o = los_on(&[&rn], "--destroyed signer@0 --root-letters B,D --held @0");
    g_in_order(
        &o,
        &[
            "B's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`), or its own ms1 plate where a kit other than the creator's holds one",
        ],
    );
}

#[test]
fn fj3_destroyed_rerun_adding_held() {
    let rn = rn();
    let args = los_args(
        &[&rn],
        "--destroyed root --destroyed signer@0 --root-letters B,D --held @1",
    );
    let o = los(&args);
    // Run what you print: the counted-as-gone line's <rerun>, "adding
    // `--held @0`", appended as a second flag.
    let line = g_line(&o, "seat @0 (letter B): counted as gone: ");
    let add = g_words_of(&line, "--held", 0);
    assert_eq!(add, s(&["--held", "@0"]), "the printed re-run's flag");
    let mut again = args.clone();
    again.extend(add);
    let o = los(&again);
    g_in_order(&o, &["you hold seats @0 and @1", G_NO_SEAT_GONE]);
    lacks(&out(&o), "counted as gone");
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
}

#[test]
fn fj3_destroyed_root_letters_clause() {
    let rn = rn();
    let o = los_on(&[&rn], "--destroyed ms1@1 --destroyed signer@1 --held none");
    g_in_order(
        &o,
        &[
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
    );
}

#[test]
fn fj3_destroyed_held_is_carrier() {
    let rn = rn();
    let o = los_on(
        &[&rn],
        "--destroyed root --destroyed signer@0 --root-letters B,D --held @0",
    );
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    lacks(&out(&o), "counted as gone");
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
    has_line(
        &out(&o),
        "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now",
    );
    has_line(
        &out(&o),
        "D now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists D does): tell them to engrave a plate now if not",
    );
}

#[test]
fn fj3_carriers_held_signer() {
    let n1p = n1p();
    let args = los_args(
        &[&n1p],
        "--destroyed ms1@0 --destroyed signer@0 --held none",
    );
    let o = los(&args);
    // Run what you print: `fj3_destroyed_never`'s <rerun>, "with `--held
    // @0` in place of `--held none`".
    let line = g_line(&o, "seat @0 (letter B): counted as gone: ");
    let new = g_words_of(&line, "--held", 0);
    let old = g_words_of(&line, "--held", 1);
    assert_eq!(new, s(&["--held", "@0"]), "the re-run's flag");
    assert_eq!(old, s(&["--held", "none"]), "the flag it replaces");
    let o = los(&g_replace(&args, &old, &new));
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    lacks(&out(&o), "never spendable again");
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
    has_line(
        &out(&o),
        "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now",
    );
    // The same command with `--held @0` appended after `--held none`.
    let mut both = args.clone();
    both.extend(new);
    v_refused(
        &los(&both),
        2,
        "`--held none` names no seat: give it alone, or only the seats you hold",
    );
}

#[test]
fn fj3_at50_source_root_plate() {
    let rn = rn();
    let o = los_on(
        &[&rn],
        "--destroyed ms1@0 --destroyed signer@0 --root-letters B,D --held @1",
    );
    g_in_order(
        &o,
        &[
            G_NO_SEAT_GONE,
            "B's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)",
            "seat @1 (letter D): assumed safe, since you did not name it",
        ],
    );
    lacks(&out(&o), ", or its own ms1 plate");
}

#[test]
fn fj3_destroyed_item_lines() {
    let hn = hn();
    for items in ["--destroyed hot --held @0", "hot --held @0,@1"] {
        let o = los_on(&[&hn], items);
        exit(&o, 0);
        lacks(
            &out(&o),
            "seat @2 (hot): assumed safe, since you did not name it",
        );
    }
    let o = los_on(&[&hn], "--destroyed hot --held @0");
    g_in_order(
        &o,
        &[
            "`--destroyed`: if anyone could have reached the hot device before it was destroyed, run again without `--destroyed`",
            "the hot device is gone: set up the hot wallet again on a new device from B's same child",
        ],
    );
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
    let n = n();
    let o = los_on(&[&n], "--destroyed card --held @0");
    g_in_order(
        &o,
        &[
            "`--destroyed`: if anyone could have reached a card copy before it was destroyed, run again without `--destroyed`",
            "`card`: make a copy from another kit",
        ],
    );
    let o = los_on(&[&n], "--destroyed journal --held @0");
    g_in_order(
        &o,
        &[
            "`--destroyed`: if anyone could have reached the journal before it was destroyed, run again without `--destroyed`",
            "`journal`: rewrite it from your kit notes and cards",
        ],
    );
}

#[test]
fn fj3_destroyed_hot_parent_compromised() {
    let hn = hn();
    let o = los_on(&[&hn], "signer@0 --destroyed hot --held @1");
    g_in_order(
        &o,
        &[
            "`--destroyed`: if anyone could have reached the hot device before it was destroyed, run again without `--destroyed`",
            "the hot device is gone: the successor's new hot child replaces it (below)",
        ],
    );
    lacks(&out(&o), "same child");
}

#[test]
fn fj3_held_hot_seat_not_parent() {
    let hn = hn();
    let o = los_on(&[&hn], "--destroyed root --root-letters B,D --held @2");
    g_in_order(
        &o,
        &[
            G_NO_SEAT_GONE,
            "B now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists B does): tell them to engrave a plate now if not",
            "D now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists D does): tell them to engrave a plate now if not",
        ],
    );
    assert_eq!(
        g_count(
            &o,
            "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now"
        ),
        0,
        "`@2` held is not B held:\n{}",
        out(&o)
    );
}

#[test]
fn fj3_carriers_held_hot_seat() {
    let hs = hs();
    let o = los_on(
        &[&hs],
        "--destroyed ms1@E --destroyed signer@E --destroyed hot --held @2",
    );
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    g_no_line_starting(&o, "seat @2 (hot): counted as gone");
    g_no_line_starting(&o, "shape 0:");
    g_no_line_starting(&o, "shape 1:");
}

#[test]
fn fj3_hot_counted_as_gone_line() {
    let hs = hs();
    let args = los_args(
        &[&hs],
        "--destroyed ms1@E --destroyed signer@E --destroyed hot --held none",
    );
    let o = los(&args);
    g_in_order(
        &o,
        &[
            "you hold no seat of this card",
            "shape 1: still spendable now by B (its B path)",
            "sweep shape 1 now by its B path",
            "then make a successor replacing seats @2",
            "seat @2 (hot): counted as gone: its parent E's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone",
        ],
    );
    g_no_line_starting(&o, "shape 0:");
    let gone_lines = out_lines(&o)
        .iter()
        .filter(|l| l.contains("counted as gone"))
        .count();
    assert_eq!(gone_lines, 1, "only the hot seat's line:\n{}", out(&o));
    // Its printed re-run is `fj3_carriers_held_hot_seat`'s command.
    let line = g_line(&o, "seat @2 (hot): counted as gone: ");
    let new = g_words_of(&line, "--held", 0);
    let old = g_words_of(&line, "--held", 1);
    assert_eq!(new, s(&["--held", "@2"]), "the re-run's flag");
    let o = los(&g_replace(&args, &old, &new));
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    g_no_line_starting(&o, "seat @2 (hot): counted as gone");
}

#[test]
fn fj3_destroyed_root_letters_rerun() {
    let rn = rn();
    let args = los_args(&[&rn], "--destroyed ms1@1 --destroyed signer@1 --held none");
    let o = los(&args);
    // Run what you print: the clause's "adding `--root-letters`", filled
    // with RN's root letters, B,D.
    let line = g_line(&o, "seat @1 (letter D): counted as gone: ");
    let flag = g_words_of(&line, "--root-letters", 0);
    assert_eq!(flag, s(&["--root-letters"]), "the clause's flag");
    let mut again = args.clone();
    again.extend(flag);
    again.push("B,D".to_owned());
    let o = los(&again);
    g_in_order(
        &o,
        &[
            G_NO_SEAT_GONE,
            "D's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)",
        ],
    );
    lacks(&out(&o), "counted as gone");
    lacks(&out(&o), ", or its own ms1 plate");
    assert_eq!(g_count(&o, "next:"), 0, "no AT47:\n{}", out(&o));
}

#[test]
fn fj3_destroyed_at43_time_forms() {
    let gt = g_gt();
    let o = los_on(&[&gt], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    g_in_order(
        &o,
        &[
            "shape 0: frozen until time 1,950,000,000 (≈ 2031-10-17), then spendable by C (its C path)",
            "shape 1: spendable by C 360 days after each deposit (its C path)",
            "shape 2: frozen until height 1,001,000, then spendable by C 52560 blocks after each deposit (its C path)",
            "then make a successor replacing seats @0",
        ],
    );
    g_no_line_starting(&o, "sweep shape ");
    // AT43 reads the surviving seats at the members (e_s, s): on OD, e_0 =
    // 1, whose C path opens at height 1,051,560 (member (0, 0)'s is open).
    let od = od();
    let o = los_on(&[&od], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    g_in_order(
        &o,
        &["shape 0: frozen until height 1,051,560, then spendable by C (its C path)"],
    );
}

#[test]
fn fj3_destroyed_gone_why_forms() {
    let rn = rn();
    // A root-made seed whose own ms1 plate an `ms1@` item names: the ms1
    // form, and no `--root-letters` clause (the run has `--root-letters`).
    let o = los_on(
        &[&rn],
        "--destroyed root --destroyed ms1@0 --destroyed signer@0 --root-letters B,D --held @1",
    );
    g_in_order(
        &o,
        &[
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
        ],
    );
    // A seed that is not root-made on a run with `--root-letters`: no
    // clause.
    let o = los_on(
        &[&rn],
        "--destroyed ms1@1 --destroyed signer@1 --root-letters B --held none",
    );
    g_in_order(
        &o,
        &[
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
    );
}

#[test]
fn fj3_hot_gone_three_conditions() {
    let hs = hs();
    // The parent E keeps a carrier (its signer): the hot seat is not gone.
    let o = los_on(&[&hs], "--destroyed ms1@E --destroyed hot --held none");
    g_in_order(
        &o,
        &[
            G_NO_SEAT_GONE,
            "the hot device is gone: set up the hot wallet again on a new device from E's same child",
            "E now exists only on its holder's signer: tell them to engrave a plate now",
        ],
    );
    g_no_line_starting(&o, "seat @2 (hot): counted as gone");
    // `hot` not destroyed: the hot seat is not gone, no AT43 line, no
    // successor line (r2 M-1), and no AT50 line for E (no carrier left).
    let o = los_on(&[&hs], "--destroyed ms1@E --destroyed signer@E --held none");
    g_in_order(&o, &[G_NO_SEAT_GONE]);
    g_no_line_starting(&o, "seat @2 (hot): counted as gone");
    g_no_line_starting(&o, "shape 0:");
    g_no_line_starting(&o, "shape 1:");
    g_no_line_starting(&o, "then make a successor");
    g_no_line_starting(&o, "E now exists only");
    // `--destroyed hot` makes the hot seat gone only on a card whose hot
    // entry is the positional card's child (J3 plan review r1 L I-2, row 5):
    // HN with `--card <HN1>`, B's plate and signer and the hot device
    // destroyed: HN1's hot seat (child F) still spends.
    let hn = hn();
    let hn1 = hn1(&hn);
    let o = los_on(
        &[&hn, &hn1],
        "--destroyed hot --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "shape 1 of card {}: still spendable now by F (its F path)",
            hn1.digest
        ),
    );
    has_line(
        &out(&o),
        &format!("sweep shape 1 of card {} now by its F path", hn1.digest),
    );
}

#[test]
fn fj3_at50_forms_order() {
    let hn = hn();
    // B fills seats @0 and @2 (the hot parent): its line prints once, at
    // @0, before seat @1's.
    let o = los_on(&[&hn], "--destroyed ms1@0 --held @1");
    let b = "B now exists only on its holder's signer: tell them to engrave a plate now";
    g_in_order(
        &o,
        &[
            b,
            "seat @1 (letter D): assumed safe, since you did not name it",
        ],
    );
    assert_eq!(g_count(&o, b), 1, "B's line once:\n{}", out(&o));
    g_no_line_starting(&o, "seat @2 (hot)");
    // A seat named plain prints no AT50 line, though its seed has no plate
    // left.
    let n = n();
    let o = los_on(&[&n], "signer@0 --destroyed ms1@0 --held @1");
    g_in_order(
        &o,
        &["seat @1 (letter C): assumed safe, since you did not name it"],
    );
    g_no_line_starting(&o, "B now exists");
    g_no_line_starting(&o, "seat @0 (letter B)");
    // A root-made seed whose own ms1 plate an `ms1@` item names: the plain
    // form; B, held, the "your signer" form.
    let rn = rn();
    let o = los_on(
        &[&rn],
        "--destroyed root --destroyed ms1@1 --root-letters B,D --held @0",
    );
    g_in_order(
        &o,
        &[
            "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now",
            "D now exists only on its holder's signer: tell them to engrave a plate now",
        ],
    );
    lacks(&out(&o), "whose role lists D does");
}

#[test]
fn fj3_destroyed_at44_at46_forms() {
    let n = n();
    let o = los_on(
        &[&n],
        "--destroyed ms1@0 --destroyed signer@0 --destroyed card --held @1",
    );
    g_in_order(
        &o,
        &[
            "`--destroyed`: if anyone could have reached the ms1 plate of B, the signer holding B and a card copy before it was destroyed, run again without `--destroyed`",
            "`card`: make a copy from another kit",
            "journal: DATE: the ms1 plate of B, the signer holding B and a card copy destroyed; seats none left only on signers; seats @0 left with no plate or signer",
        ],
    );
    let o = los_on(&[&n], "--destroyed card --held @0");
    g_in_order(
        &o,
        &[
            G_NO_SEAT_GONE,
            "journal: DATE: a card copy destroyed; seats none left only on signers",
        ],
    );
    let hn = hn();
    let o = los_on(&[&hn], "--destroyed ms1@0 --held @1");
    g_in_order(
        &o,
        &["journal: DATE: the ms1 plate of B destroyed; seats @0 left only on signers"],
    );
    let o = los_on(&[&n], "--destroyed mk1@1 --held @0");
    g_in_order(
        &o,
        &[
            "`--destroyed`: if anyone could have reached an mk1 plate of seat @1 before it was destroyed, run again without `--destroyed`",
            "`mk1@1`: make a copy from another kit",
        ],
    );
}

#[test]
fn fj3_at46_both_kinds_order() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --destroyed card --held @0");
    crate::fj1_common::exit(&o, 0);
    let ls = out_lines(&o);
    let plain = ls
        .iter()
        .position(|l| l.starts_with("journal: DATE: the ms1 plate of F reported missing or taken"))
        .unwrap_or_else(|| panic!("no plain AT46 line in:\n{}", ls.join("\n")));
    let destroyed = ls
        .iter()
        .position(|l| l == "journal: DATE: a card copy destroyed; seats none left only on signers")
        .unwrap_or_else(|| panic!("no destroyed AT46 line in:\n{}", ls.join("\n")));
    assert!(
        plain < destroyed,
        "the plain line first:\n{}",
        ls.join("\n")
    );
}

#[test]
fn fj3_destroyed_lines_order() {
    let hn = hn();
    let o = los_on(
        &[&hn],
        "--destroyed ms1@0 --destroyed signer@0 --destroyed ms1@1 --destroyed signer@1 --destroyed hot --held none",
    );
    g_in_order(
        &o,
        &[
            "shape 0: never spendable again: its funds are lost",
            "shape 1: never spendable again: its funds are lost",
            "then make a successor replacing seats @0, @1 and @2",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
            "seat @2 (hot): counted as gone: its parent B's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device before it was destroyed, run again without `--destroyed`",
            "the hot device is gone: the successor's new hot child replaces it (below)",
            "journal: DATE: the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device destroyed; seats none left only on signers; seats @0, @1 and @2 left with no plate or signer",
        ],
    );
    let n = n();
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    g_in_order(
        &o,
        &[
            "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)",
            "shape 1: spendable by C 52560 blocks after each deposit (its C path)",
            "sweep shape 0 now by its 2 of {B, C, F} path",
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`",
        ],
    );
}

#[test]
fn fj3_destroyed_at43_several_cards() {
    let hn = hn();
    let ah = ah(&hn);
    let (x0, _, _) = hot_letters();
    let o = los_on(
        &[&hn, &ah],
        "--destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    let d = &hn.digest;
    let da = &ah.digest;
    g_in_order(
        &o,
        &[
            &format!(
                "shape 0 of card {d}: spendable by D 52560 blocks after each deposit (its D path)"
            ),
            &format!("shape 1 of card {d}: still spendable now by {x0} (its {x0} path)"),
            &format!("shape 0 of card {da}: never spendable again: its funds are lost"),
            &format!("sweep shape 1 of card {d} now by its {x0} path"),
            "then make a successor replacing seats @0 and @2",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
        ],
    );
    g_no_line_starting(&o, "shape 0:");
    g_no_line_starting(&o, "seat @2 (hot): counted as gone");
}

#[test]
fn fj3_destroyed_remedies_run() {
    // AT50's <source>: `mr procedure restoring-from-the-root-plate` runs.
    let rn = rn();
    let o = los_on(&[&rn], "--destroyed signer@0 --root-letters B,D --held @0");
    let line = g_line(&o, "B's signer is gone: ");
    let cmd = g_words_of(&line, "mr procedure", 0);
    assert_eq!(cmd[0], "mr", "a `mr` command: {cmd:?}");
    let p = mr(&cmd[1..]);
    exit(&p, 0);
    assert!(!out(&p).trim().is_empty(), "the page prints:\n{}", all(&p));
    // AT44's "run again without `--destroyed`" (r2 M-5): each `--destroyed
    // ITEM` given as the plain ITEM.
    let n = n();
    let args = los_args(&[&n], "--destroyed ms1@2 --held @0");
    let o = los(&args);
    let line = g_line(&o, "`--destroyed`: if anyone could have reached ");
    let flag = g_words_of(&line, "--destroyed", 1);
    assert_eq!(flag, s(&["--destroyed"]), "the flag AT44 says to drop");
    let again: Vec<String> = args.iter().filter(|x| **x != flag[0]).cloned().collect();
    let o = los(&again);
    g_in_order(
        &o,
        &[
            "seat @0 (letter B): assumed safe, since you did not name it",
            "seat @1 (letter C): assumed safe, since you did not name it",
        ],
    );
    g_no_line_starting(&o, "`--destroyed`:");
    lacks(&out(&o), "F now exists only");
    assert!(
        !out_lines(&o)
            .iter()
            .any(|l| l.starts_with("journal: DATE: ") && l.contains(" destroyed;")),
        "no destroyed journal line:\n{}",
        out(&o)
    );
}
#[test]
fn fj3_destroyed_at43_path_words() {
    let gw = g_gw();
    let o = los_on(&[&gw], "--destroyed ms1@2 --destroyed signer@2 --held @0");
    g_in_order(
        &o,
        &[
            "shape 0: still spendable now by B and C (its B and C path)",
            "shape 1: still spendable now by B and C (its 2 of {B, C, F} path)",
            "shape 2: still spendable now by B and C (its B and 1 of {C, F} path)",
            "sweep shape 0 now by its B and C path",
            "sweep shape 1 now by its 2 of {B, C, F} path",
            "sweep shape 2 now by its B and 1 of {C, F} path",
            "then make a successor replacing seats @2",
        ],
    );
    g_no_line_starting(&o, "shape 3:");
    let o = los_on(&[&gw], "--destroyed ms1@1 --destroyed signer@1 --held @0");
    g_in_order(
        &o,
        &[
            "shape 0: spendable by F 52560 blocks after each deposit (its F path)",
            "shape 3: spendable by B 52560 blocks after each deposit (its 1 of {B, C} path)",
        ],
    );
}

#[test]
fn fj3_destroyed_successor_line_empty() {
    let n = n();
    let sc = s_(&n);
    let o = los_on(
        &[&n, &sc],
        "--destroyed ms1@2 --destroyed signer@2 --held @0",
    );
    let d = &n.digest;
    g_in_order(
        &o,
        &[
            &format!(
                "shape 0 of card {d}: still spendable now by B and C (its 2 of {{B, C, F}} path)"
            ),
            &format!("sweep shape 0 of card {d} now by its 2 of {{B, C, F}} path"),
            "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone",
        ],
    );
    g_no_line_starting(&o, "then make a successor");
    g_no_line_starting(&o, &format!("shape 1 of card {d}"));
    g_no_line_starting(&o, &format!("shape 0 of card {}", sc.digest));
}
````

#### Edit R502: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

// ---- section G's rows homed at step S (AT47 follows) ----------------------

#[test]
fn fj3_destroyed_at43() {
    let n = n();
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    g_no_line_starting(&o, "EMERGENCY");
    g_no_line_starting(&o, "Not an emergency today");
    g_in_order(
        &o,
        &[
            "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)",
            "shape 1: spendable by C 52560 blocks after each deposit (its C path)",
            "sweep shape 0 now by its 2 of {B, C, F} path",
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`",
            "journal: DATE: the ms1 plate of B and the signer holding B destroyed; seats none left only on signers; seats @0 left with no plate or signer",
            "next:",
        ],
    );
    // AT47 follows with <R> = @0.
    let ls = out_lines(&o);
    let next = ls.iter().position(|l| l == "next:").expect("next:");
    assert!(
        ls[next..].iter().any(|l| l.starts_with("seat @0: ")),
        "AT47's seat @0 line:\n{}",
        ls.join("\n")
    );
    g_no_line_starting(&o, "seat @1: ");
    g_no_line_starting(&o, "seat @2: ");
}

#[test]
fn fj3_destroyed_root_signer_gone() {
    let rn = rn();
    let o = los_on(
        &[&rn],
        "--destroyed root --destroyed signer@0 --root-letters B,D --held @1",
    );
    g_in_order(
        &o,
        &[
            "shape 0: spendable by D 52560 blocks after each deposit (its D path)",
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its root plate and a signer holding it are destroyed, and `mr` cannot see whether a kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists B does); whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the root plate and the signer holding B before it was destroyed, run again without `--destroyed`",
            "next:",
            "D now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now",
        ],
    );
    // AT47 follows with <R> = @0.
    let ls = out_lines(&o);
    let next = ls.iter().position(|l| l == "next:").expect("next:");
    assert!(
        ls[next..].iter().any(|l| l.starts_with("seat @0: ")),
        "AT47's seat @0 line:\n{}",
        ls.join("\n")
    );
    g_no_line_starting(&o, "seat @1: ");
}

#[test]
fn fj3_addendum_alone_gone_seat() {
    let hn = hn();
    let ah = ah(&hn);
    let o = los_on(&[&ah], "--destroyed ms1@3 --destroyed signer@3 --held @0");
    let at47 = format!(
        "card {} is an addendum of set {}: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command",
        ah.digest, hn.set_id
    );
    g_in_order(
        &o,
        &[
            "shape 0: never spendable again: its funds are lost",
            "then make a successor replacing seats @3",
            "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone",
            "next:",
            &at47,
        ],
    );
    // AT47 prints nothing else: AT50's first line follows.
    let ls = out_lines(&o);
    let at = ls.iter().position(|l| *l == at47).expect("AT47's line");
    assert!(
        ls.get(at + 1)
            .is_some_and(|l| l == "seat @0 (letter B): assumed safe, since you did not name it"),
        "AT50 right after AT47's line:\n{}",
        ls.join("\n")
    );
}
````

#### Edit R503: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

/// TRACE `fj3_at50_hot_seat_below_parent` (spec §5f item 12, "Each seed's
/// line prints once, at the lowest seat it fills"; plan decision G-D7; J3
/// plan review r1 OG I-1). Mutation it kills: AT50 taking a seed's lowest
/// seat with the hot seat counted (`s.fills.first().and_then(|f|
/// f.first())`), which drops B's line when the hot seat @0 is below B's seat
/// @2 and is skipped (named plain), and prints it at @0 otherwise.
#[test]
fn fj3_at50_hot_seat_below_parent() {
    let hb = g_hb();
    let b = "B now exists only on its holder's signer: tell them to engrave a plate now";
    let d = "seat @1 (letter D): assumed safe, since you did not name it";
    for run in [
        "hot --destroyed ms1@2 --held @1",
        "--destroyed ms1@2 --held @1",
    ] {
        let o = los_on(&[&hb], run);
        exit(&o, 0);
        assert_eq!(g_count(&o, b), 1, "{run}: B's line once:\n{}", out(&o));
        let lines = out_lines(&o);
        let at = lines.iter().position(|l| l == d).expect("seat @1's line");
        assert_eq!(
            lines.get(at + 1).map(String::as_str),
            Some(b),
            "{run}: B's line right after seat @1's:\n{}",
            out(&o)
        );
    }
}
````
