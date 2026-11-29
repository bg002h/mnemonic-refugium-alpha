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

