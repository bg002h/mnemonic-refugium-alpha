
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
