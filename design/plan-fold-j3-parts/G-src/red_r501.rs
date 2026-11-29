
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
    g_no_line_starting(&o, "sweep ");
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
    g_no_line_starting(&o, "shape ");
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
    g_no_line_starting(&o, "sweep ");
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
    g_no_line_starting(&o, "shape ");
    g_no_line_starting(&o, "then make a successor");
    g_no_line_starting(&o, "E now exists only");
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
    g_no_line_starting(&o, "seat @2");
    // A seat named plain prints no AT50 line, though its seed has no plate
    // left.
    let n = n();
    let o = los_on(&[&n], "signer@0 --destroyed ms1@0 --held @1");
    g_in_order(
        &o,
        &["seat @1 (letter C): assumed safe, since you did not name it"],
    );
    g_no_line_starting(&o, "B now exists");
    g_no_line_starting(&o, "seat @0 (");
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
