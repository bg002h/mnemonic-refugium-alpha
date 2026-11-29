#!/usr/bin/env python3
"""J3 plan review r1 L I-2: the six legs, appended to their rows' bodies.
Usage: l_i2_legs.py <dir holding the row files>  (a dev tree's crates/mr-cli/tests)"""
import pathlib, sys
T = pathlib.Path(sys.argv[1])
LEGS = {
 ("fj3_los.rs", "fj3_verdict_at40_forms"): '''    // AT40 through plain `root` with the hot parent root-made (J3 plan
    // review r1 L I-2, row 1): HN, `root --root-letters B --held @1`.
    let o = los_on(&[&hn], "root --root-letters B --held @1");
    exit(&o, 0);
    has_line(
        &out(&o),
        "your hot wallet's seed is a child of B: sweep it first; it needs no other key",
    );
''',
 ("fj3_at47.rs", "fj3_held_hot_seat"): '''    // `--held @<h>` counts only on a card whose hot entry is the positional
    // card's child (J3 plan review r1 L I-2, row 2): HN with `--card <HN1>`,
    // `ms1@0 --held @2` (HN1's hot child is another).
    let hn = hn();
    let hn1 = hn1(&hn);
    let o = los_on(&[&hn, &hn1], "ms1@0 --held @2");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "you cannot sweep shape 1 of card {} now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.",
            hn1.digest
        ),
    );
''',
 ("fj3_los.rs", "fj3_addendum_needs_base"): '''    // The live chain leaves out a retired addendum (J3 plan review r1 L I-2,
    // row 3): AH positional with `--card <HN> --card <HN1>`, `ms1@3 --held
    // @0`: AH's new seat @3 is on no live card, so no successor.
    let hn1 = hn1(&hn);
    let o = los_on(&[&ah, &hn, &hn1], "ms1@3 --held @0");
    exit(&o, 0);
    assert!(
        out_lines(&o).iter().any(|l| l.starts_with("Treat as stolen (recommended): ")
            && l.ends_with("; no seat of the live chain uses the ms1 plate of G, so no successor is needed")),
        "AT41's empty-<list> form:\\n{}",
        out(&o)
    );
''',
 ("fj3_at47.rs", "fj3_at47_chain_flags"): '''    // A card given twice is read once in the sweep order and AT48 too (J3
    // plan review r1 L I-2, row 4).
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(&out(&o), &format!("sweep order: shape 0 of card {}", n.digest));
    assert_eq!(
        out_lines(&o)
            .iter()
            .filter(|l| l.starts_with("you cannot sweep shape 0"))
            .count(),
        1,
        "one AT48 line:\\n{}",
        out(&o)
    );
''',
 ("fj3_los.rs", "fj3_hot_gone_three_conditions"): '''    // `--destroyed hot` makes the hot seat gone only on a card whose hot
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
''',
 ("fj3_los.rs", "fj3_destroyed_root"): '''    // A named `ms1@` is a plate of a root-made seed (Q4 D; J3 plan review r1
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
''',
}
for (f, name), leg in LEGS.items():
    p = T / f
    s = p.read_text()
    head = f"fn {name}() {{\n"
    assert s.count(head) == 1, (f, name)
    a = s.index(head)
    b = s.index("\n}\n", a)
    s = s[: b + 1] + leg + s[b + 1:]
    p.write_text(s)
print("ok", len(LEGS))
